//! GitHub release downloads. Validate every hop before sending a request,
//! cap the body while reading, and never include signed URLs in errors.
use super::{Duration, Result};
use ureq::{
    http::Uri,
    tls::{Certificate, RootCerts, TlsConfig},
    Agent,
};
pub(super) fn digest(data: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(64);
    for byte in crate::sha256::sha256(data) {
        write!(&mut s, "{byte:02x}").unwrap();
    }
    s
}
fn allowed(url: &str) -> Result<Uri> {
    let uri = url.parse::<Uri>().map_err(|_| "redirect_rejected")?;
    let authority = uri
        .authority()
        .ok_or("redirect_rejected")?
        .as_str()
        .to_ascii_lowercase();
    if uri.scheme_str() != Some("https")
        || !matches!(
            authority.strip_suffix(":443").unwrap_or(&authority),
            "github.com" | "release-assets.githubusercontent.com" | "objects.githubusercontent.com"
        )
    {
        return Err("redirect_rejected");
    }
    Ok(uri)
}
fn redirect(uri: &Uri, location: &str) -> Result<String> {
    let url = if location.starts_with("//") {
        format!("https:{location}")
    } else if location.starts_with('/') {
        format!(
            "https://{}{location}",
            uri.authority().ok_or("redirect_rejected")?
        )
    } else {
        location.to_owned()
    };
    allowed(&url)?;
    Ok(url)
}
fn error(e: ureq::Error) -> &'static str {
    match e {
        ureq::Error::Timeout(_) => "timeout",
        ureq::Error::BodyExceedsLimit(_) => "too_large",
        _ => "connection_failed",
    }
}
pub(in crate::macos) fn fetch(url: &str, limit: usize) -> Result<Vec<u8>> {
    let tls = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(rustls::crypto::aws_lc_rs::default_provider().into())
        .root_certs(RootCerts::from(
            rustls_native_certs::load_native_certs()
                .certs
                .iter()
                .map(|cert| Certificate::from_der(cert).to_owned()),
        ))
        .build();
    let agent: Agent = Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(180)))
        .timeout_connect(Some(Duration::from_secs(10)))
        .build()
        .into();
    let mut current = url.to_owned();
    for _ in 0..=5 {
        let uri = allowed(&current)?;
        let mut response = agent
            .get(&current)
            .header("User-Agent", "nmd-geodata")
            .header("Accept-Encoding", "identity")
            .call()
            .map_err(error)?;
        let headers = response.headers();
        match response.status().as_u16() {
            301 | 302 | 303 | 307 | 308 => {
                let location = headers
                    .get("location")
                    .and_then(|h| h.to_str().ok())
                    .ok_or("redirect_rejected")?;
                current = redirect(&uri, location)?;
                continue;
            }
            429 | 502..=504 => return Err("http_unavailable"),
            200 => {}
            _ => return Err("http_rejected"),
        }
        if let Some(kind) = headers
            .get("content-type")
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.split(';').next())
        {
            if matches!(
                kind.trim().to_ascii_lowercase().as_str(),
                "text/html" | "application/xhtml+xml"
            ) {
                return Err("html_body");
            }
        }
        let size = headers
            .get("content-length")
            .map(|h| {
                h.to_str()
                    .ok()
                    .and_then(|s| s.parse::<usize>().ok())
                    .ok_or("truncated")
            })
            .transpose()?;
        if size.is_some_and(|n| n > limit) {
            return Err("too_large");
        }
        let bytes = response
            .body_mut()
            .with_config()
            .limit(limit as u64)
            .read_to_vec()
            .map_err(error)?;
        if bytes.is_empty() {
            return Err("empty");
        }
        if size.is_some_and(|n| n != bytes.len()) {
            return Err("truncated");
        }
        return Ok(bytes);
    }
    Err("redirect_rejected")
}

#[test]
fn validates_every_release_host_before_redirect() {
    let uri = allowed("https://github.com/a").unwrap();
    for bad in [
        "http://github.com/x",
        "https://evil@github.com/x",
        "//github.com.bad/x",
        "https://github.com:80/x",
        "https://github.com:99999/a",
    ] {
        assert!(redirect(&uri, bad).is_err(), "{bad}")
    }
    assert!(redirect(
        &uri,
        "https://release-assets.githubusercontent.com/x?foo=bar"
    )
    .is_ok());
}

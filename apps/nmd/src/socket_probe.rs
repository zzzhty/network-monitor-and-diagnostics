//! Re-exec the collector for a single probe so the parent can reap even a
//! blocked system resolver. The worker prints cumulative timings only.
use crate::jsonutil::{dumps, Json};
use rustls::{pki_types::ServerName, ClientConfig, ClientConnection, RootCertStore};
use std::ffi::OsString;
use std::io;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

pub(super) const WORKER: &str = "--nmd-socket-probe";

// Preserve the monitor's error mapping (also shared with curl).
const DNS: i32 = 6;
const CONNECT: i32 = 7;
const TIMEOUT: i32 = 28;
const TLS: i32 = 35;
const CERTIFICATE: i32 = 60;

pub(super) fn worker(args: &[OsString]) -> i32 {
    let [kind, host, port, timeout] = args else {
        return 2;
    };
    let (Some(kind), Some(host), Some(port), Some(timeout)) = (
        kind.to_str(),
        host.to_str(),
        port.to_str(),
        timeout.to_str(),
    ) else {
        return 2;
    };
    let Ok(seconds) = timeout.parse::<f64>() else {
        return 2;
    };
    if !(1.0..=30.0).contains(&seconds) || host.is_empty() || host.len() > 1024 {
        return 2;
    }
    let port = match (kind, port.parse::<u16>()) {
        ("dns", _) if port.is_empty() => 0,
        ("tcp" | "tls", Ok(n)) if n > 0 => n,
        _ => return 2,
    };
    let start = Instant::now();
    let deadline = start + Duration::from_secs_f64(seconds);
    let measured = measure(host, kind, start, deadline, || {
        (host, port).to_socket_addrs().map_err(|_| DNS)
    });
    match measured {
        Ok(timings) => match dumps(&timings, None) {
            Ok(text) => crate::output::print_line(&text),
            Err(()) => 1,
        },
        Err(code) => code,
    }
}

fn remaining(deadline: Instant) -> Result<Duration, i32> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        Err(TIMEOUT)
    } else {
        Ok(left)
    }
}

fn measure<I: Iterator<Item = SocketAddr>>(
    host: &str,
    kind: &str,
    start: Instant,
    deadline: Instant,
    resolve: impl FnOnce() -> Result<I, i32>,
) -> Result<Json, i32> {
    let addresses = resolve()?;
    let elapsed = || Json::Float(start.elapsed().as_secs_f64());
    let mut timings = vec![("dns".into(), elapsed())];
    remaining(deadline)?;
    if kind != "dns" {
        let stream = connect(addresses, deadline, |addr, time| {
            TcpStream::connect_timeout(&addr, time)
        })?;
        timings.push(("connect".into(), elapsed()));
        if kind == "tls" {
            let mut roots = RootCertStore::empty();
            roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
            handshake(stream, host, roots, deadline)?;
            timings.push(("tls".into(), elapsed()));
        }
        timings.push(("total".into(), elapsed()));
    }
    Ok(Json::Object(timings))
}

fn connect<T>(
    addresses: impl Iterator<Item = SocketAddr>,
    deadline: Instant,
    mut attempt: impl FnMut(SocketAddr, Duration) -> io::Result<T>,
) -> Result<T, i32> {
    let mut last = CONNECT;
    for addr in addresses {
        let result = attempt(addr, remaining(deadline)?);
        remaining(deadline)?;
        match result {
            Ok(stream) => return Ok(stream),
            Err(e) => last = if timed_out(&e) { TIMEOUT } else { CONNECT },
        }
    }
    Err(last)
}

fn timed_out(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
    )
}

fn handshake(
    mut stream: TcpStream,
    host: &str,
    roots: RootCertStore,
    deadline: Instant,
) -> Result<(), i32> {
    let name = ServerName::try_from(host.to_owned()).map_err(|_| CERTIFICATE)?;
    let config =
        ClientConfig::builder_with_provider(rustls::crypto::aws_lc_rs::default_provider().into())
            .with_safe_default_protocol_versions()
            .map_err(|_| TLS)?
            .with_root_certificates(roots)
            .with_no_client_auth();
    let mut client = ClientConnection::new(config.into(), name).map_err(|_| TLS)?;
    let budget = remaining(deadline)?;
    stream.set_read_timeout(Some(budget)).map_err(|_| TLS)?;
    stream.set_write_timeout(Some(budget)).map_err(|_| TLS)?;
    while client.is_handshaking() {
        let result = client.complete_io(&mut stream);
        remaining(deadline)?;
        if let Err(error) = result {
            if timed_out(&error) {
                return Err(TIMEOUT);
            }
            return Err(
                match error
                    .get_ref()
                    .and_then(|e| e.downcast_ref::<rustls::Error>())
                {
                    Some(rustls::Error::InvalidCertificate(_)) => CERTIFICATE,
                    _ => TLS,
                },
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::{ServerConfig, ServerConnection};
    use std::net::TcpListener;

    #[test]
    fn resolver_failure_and_exhausted_time_are_distinct() {
        let start = Instant::now();
        let limit = start + Duration::from_secs(1);
        let failure = || Err::<std::iter::Empty<SocketAddr>, _>(DNS);
        assert_eq!(measure("localhost", "tcp", start, limit, failure), Err(DNS));
        let empty = || Ok(std::iter::empty());
        assert_eq!(
            measure("localhost", "tcp", start, limit, empty),
            Err(CONNECT)
        );
        assert_eq!(
            measure("localhost", "dns", start, start, empty),
            Err(TIMEOUT)
        );
    }

    #[test]
    fn fall_back_to_ipv4_only_with_time_remaining() {
        let candidates: [SocketAddr; 2] = [
            "[::1]:443".parse().unwrap(),
            "127.0.0.1:443".parse().unwrap(),
        ];
        let limit = Instant::now() + Duration::from_secs(1);
        let mut previous = Duration::from_secs(1);
        let result = connect(candidates.into_iter(), limit, |addr, left| {
            assert!(left <= previous);
            previous = left;
            if addr.is_ipv6() {
                Err(io::ErrorKind::TimedOut.into())
            } else {
                Ok(addr)
            }
        });
        assert_eq!(result, Ok(candidates[1]));
        let expired = connect(
            candidates.into_iter(),
            Instant::now(),
            |_, _| -> io::Result<()> { panic!("late connection") },
        );
        assert_eq!(expired, Err(TIMEOUT));
    }

    #[test]
    fn tls_checks_server_identity_trust_and_sni() {
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec!["loop.test".into()]).unwrap();
        let config = ServerConfig::builder_with_provider(
            rustls::crypto::aws_lc_rs::default_provider().into(),
        )
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![cert.der().clone()],
            rustls::pki_types::PrivatePkcs8KeyDer::from(signing_key.serialize_der()).into(),
        )
        .unwrap();
        let config = std::sync::Arc::new(config);
        for (name, trusted, expected) in [
            ("loop.test", true, Ok(())),
            ("other.test", true, Err(CERTIFICATE)),
            ("loop.test", false, Err(CERTIFICATE)),
        ] {
            let mut roots = RootCertStore::empty();
            if trusted {
                roots.add(cert.der().clone()).unwrap();
            }
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let stream = TcpStream::connect(addr).unwrap();
            let mut server = ServerConnection::new(config.clone()).unwrap();
            let peer = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let _ = server.complete_io(&mut stream);
                assert_eq!(server.server_name(), Some(name));
            });
            assert_eq!(
                handshake(stream, name, roots, Instant::now() + Duration::from_secs(3)),
                expected
            );
            peer.join().unwrap();
        }
    }

    #[test]
    fn stalled_server_exhausts_tls_budget() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (_peer, _) = listener.accept().unwrap();
        let result = handshake(
            stream,
            "localhost",
            RootCertStore::empty(),
            Instant::now() + Duration::from_millis(100),
        );
        assert_eq!(result, Err(TIMEOUT));
    }
}

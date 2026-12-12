//! Stdout and stderr the way CPython's text-mode `print` writes them.
//!
//! Unix keeps LF. Windows text mode used to turn each LF into CRLF when
//! `nmd.ps1` ran Python. Phase 6 launches `nmd.exe` from that script, and
//! this binary still writes CRLF on Windows so those bytes stay the same.
//! Management failures are exit 1 and start with `ERROR: `.

use std::io::{self, Write};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// `ERROR:` on stderr. Used by `version` and other manager failures.
    Version,
    /// Compact diagnostic JSON on stdout. Used by monitor and machine reads.
    Diag,
}

#[derive(Debug)]
pub enum Fail {
    Message(String),
    Command { code: i32, argv: Vec<String> },
    Diagnostic { class: String, detail: String },
}

impl Fail {
    pub fn value(detail: impl Into<String>) -> Self {
        Self::diagnostic("ValueError", detail)
    }

    pub fn diagnostic(class: &str, detail: impl Into<String>) -> Self {
        Self::Diagnostic {
            class: class.to_string(),
            detail: detail.into(),
        }
    }

    pub fn render(self) -> i32 {
        match self {
            Self::Message(message) => error_line(&message),
            Self::Command { code, argv } => command_failed(code, &argv),
            // observability.main catches ValueError, OSError, RuntimeError, and
            // sqlite3.Error. TypeError escapes that handler, so the CLI has no
            // diagnostic JSON for it.
            Self::Diagnostic { class, detail } if class == "TypeError" => {
                let _ = write_stderr(&format!("TypeError: {detail}\n"));
                1
            }
            Self::Diagnostic { class, .. } => diagnostic_json(&class),
        }
    }
}

pub fn current_euid() -> Option<u32> {
    #[cfg(unix)]
    {
        // SAFETY: geteuid(2) only reads the calling process's effective uid.
        Some(unsafe { libc::geteuid() })
    }
    #[cfg(not(unix))]
    {
        None
    }
}

pub fn error_line(message: &str) -> i32 {
    let _ = write_stderr(&format!("ERROR: {message}\n"));
    1
}

pub fn command_failed(code: i32, argv: &[String]) -> i32 {
    let _ = write_stderr(&format!("ERROR: 命令失败 ({code}): {}\n", shlex_join(argv)));
    if code > 0 {
        code
    } else {
        1
    }
}

pub fn diagnostic_json(class: &str) -> i32 {
    let body = format!(
        "{{\"schema_version\": 1, \"error\": \"{class}\", \"message\": \"diagnostics operation failed; check config, state permissions, or collector lock\"}}\n"
    );
    let _ = write_stdout(&body);
    1
}

pub fn print_line(text: &str) -> i32 {
    write_stdout(&format!("{text}\n"))
}

pub fn write_stdout(text: &str) -> i32 {
    write_text(&mut io::stdout(), text)
}

pub fn write_stderr(text: &str) -> i32 {
    write_text(&mut io::stderr(), text)
}

fn write_text(target: &mut impl Write, text: &str) -> i32 {
    #[cfg(windows)]
    let owned = text.replace('\n', "\r\n");
    #[cfg(windows)]
    let text = owned.as_str();
    match target
        .write_all(text.as_bytes())
        .and_then(|()| target.flush())
    {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

pub fn shlex_join(args: &[String]) -> String {
    args.iter()
        .map(|arg| shlex_quote(arg))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn shlex_quote(text: &str) -> String {
    if text.is_empty() {
        return "''".to_string();
    }
    let safe = |ch: char| {
        ch.is_ascii_alphanumeric()
            || matches!(
                ch,
                '_' | '@' | '%' | '+' | '=' | ':' | ',' | '.' | '/' | '-'
            )
    };
    if text.chars().all(safe) {
        text.to_string()
    } else {
        format!("'{}'", text.replace('\'', r#"'"'"'"#))
    }
}

pub fn python_strip(text: &str) -> String {
    text.trim().to_string()
}

pub fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    #[cfg(windows)]
    {
        text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
    }
    #[cfg(not(windows))]
    {
        text.into_owned()
    }
}

pub fn io_class(err: &io::Error) -> &'static str {
    match err.kind() {
        io::ErrorKind::NotFound => "FileNotFoundError",
        io::ErrorKind::PermissionDenied => "PermissionError",
        io::ErrorKind::AlreadyExists => "FileExistsError",
        io::ErrorKind::IsADirectory => "IsADirectoryError",
        _ => "OSError",
    }
}

pub fn errno_text(err: &io::Error, program: &str) -> String {
    match err.raw_os_error() {
        Some(code) => {
            let detail = io::Error::from_raw_os_error(code).to_string();
            let detail = detail.split(" (os error").next().unwrap_or(&detail).trim();
            format!("[Errno {code}] {detail}: '{program}'")
        }
        None => err.to_string(),
    }
}

pub fn spawn_error(program: &str, err: &io::Error, channel: Channel) -> Fail {
    if err.kind() == io::ErrorKind::NotFound && channel == Channel::Version {
        return Fail::Message(format!("[Errno 2] No such file or directory: '{program}'"));
    }
    match channel {
        Channel::Version => Fail::Message(errno_text(err, program)),
        Channel::Diag => Fail::diagnostic(io_class(err), err.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::shlex_join;

    #[test]
    fn shlex_quotes_only_unsafe_characters() {
        assert_eq!(
            shlex_join(&[
                "git".into(),
                "-C".into(),
                "/opt/nmd".into(),
                "rev-parse".into()
            ]),
            "git -C /opt/nmd rev-parse"
        );
        assert_eq!(shlex_join(&["echo".into(), "a b".into()]), "echo 'a b'");
    }
}

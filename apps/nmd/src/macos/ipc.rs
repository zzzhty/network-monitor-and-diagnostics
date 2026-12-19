//! Single request per connection. Bound the full reply, including fragments.
use crate::jsonutil::{dumps, parse_json, Json};
use std::io::{self, Read, Write};
use std::os::unix::{fs::FileTypeExt, net::UnixStream};
use std::path::Path;
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq)]
pub(crate) enum Failure {
    Absent,
    Timeout,
    Unavailable,
    Invalid,
}
impl From<io::Error> for Failure {
    fn from(e: io::Error) -> Self {
        #[cfg(test)]
        eprintln!(
            "daemon IPC failed with {:?} (errno {:?})",
            e.kind(),
            e.raw_os_error()
        );
        match e.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => Self::Absent,
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Self::Timeout,
            _ => Self::Unavailable,
        }
    }
}
pub(crate) fn call(socket: &Path, message: &Json, timeout: Duration) -> Result<Json, Failure> {
    if !socket.symlink_metadata()?.file_type().is_socket() {
        return Err(Failure::Unavailable);
    }
    let text = dumps(message, None).map_err(|_| Failure::Invalid)?;
    let deadline = Instant::now() + timeout;
    let mut stream = UnixStream::connect(socket)?;
    stream.set_write_timeout(Some(timeout))?;
    writeln!(stream, "{text}")?;
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let mut data = Vec::new();
    let mut buf = [0; 1024];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(Failure::Timeout);
        }
        stream.set_read_timeout(Some(remaining))?;
        let count = stream.read(&mut buf)?;
        if count == 0 {
            break;
        }
        if data.len() + count > 4096 {
            return Err(Failure::Invalid);
        }
        data.extend_from_slice(&buf[..count]);
        if buf[..count].contains(&b'\n') {
            break;
        }
    }
    let text = std::str::from_utf8(&data).map_err(|_| Failure::Invalid)?;
    let reply = parse_json(text.trim(), true).map_err(|_| Failure::Invalid)?;
    if reply.as_object().is_none() {
        return Err(Failure::Invalid);
    }
    Ok(reply)
}

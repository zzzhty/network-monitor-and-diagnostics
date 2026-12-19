//! Single request per connection. Bound the full reply, including fragments.
use crate::jsonutil::{dumps, parse_json, Json};
use std::io::{self, Read, Write};
use std::os::unix::{fs::FileTypeExt, io::AsRawFd, net::UnixStream};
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
    read_reply(stream, deadline)
}

fn read_reply(mut stream: UnixStream, deadline: Instant) -> Result<Json, Failure> {
    // macOS can reject SO_RCVTIMEO with EINVAL after the daemon has
    // replied and closed, even with a full frame still in the receive buffer.
    // Poll to the original deadline and drain readable bytes even on HUP.
    stream.set_nonblocking(true)?;
    let mut fd = libc::pollfd {
        fd: stream.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let mut data = Vec::new();
    let mut buf = [0; 1024];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(Failure::Timeout);
        }
        let millis = remaining.as_millis().clamp(1, i32::MAX as u128) as i32;
        // SAFETY: one valid pollfd, owned by stream for the whole call.
        match unsafe { libc::poll(&mut fd, 1, millis) } {
            -1 => {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(err.into());
            }
            0 => continue,
            _ => {}
        }
        let count = match stream.read(&mut buf) {
            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
                ) =>
            {
                continue
            }
            result => result?,
        };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_a_buffered_reply_after_the_daemon_has_closed_its_socket() {
        let (client, mut server) = UnixStream::pair().unwrap();
        let expected = Json::object([
            ("phase", Json::String("starting".into())),
            ("payload", Json::String("x".repeat(1800))),
        ]);
        writeln!(server, "{}", dumps(&expected, None).unwrap()).unwrap();
        drop(server);
        assert_eq!(
            read_reply(client, Instant::now() + Duration::from_millis(1500)),
            Ok(expected)
        );
    }

    #[test]
    fn partial_and_oversized_replies_remain_bounded() {
        let (client, mut server) = UnixStream::pair().unwrap();
        server.write_all(b"{").unwrap();
        assert_eq!(
            read_reply(client, Instant::now() + Duration::from_millis(25)),
            Err(Failure::Timeout)
        );
        let (client, mut server) = UnixStream::pair().unwrap();
        server.write_all(&[b' '; 4097]).unwrap();
        assert_eq!(
            read_reply(client, Instant::now() + Duration::from_secs(1)),
            Err(Failure::Invalid)
        );
    }
}

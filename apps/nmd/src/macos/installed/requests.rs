//! The socket reader never touches the supervisor, session, or network.
//! A control request keeps its socket until the controller has its real result.
use super::{authorize, peer_uid, Json, UnixListener, UnixStream};
use crate::jsonutil::{dumps, parse_json};
use std::io::{Read, Write};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(super) enum Gate {
    Open,
    Starting,
    Restoring,
}

pub(super) struct Request {
    pub message: Json,
    pub uid: i32,
    stream: UnixStream,
}

impl Request {
    pub fn reply(self, response: Json) {
        reply(self.stream, response);
    }
}

pub(super) struct Server<'a> {
    view: &'a Mutex<(Json, Gate)>,
    pending: mpsc::Receiver<Request>,
}

impl Server<'_> {
    pub fn publish(&self, status: Json, gate: Gate) {
        *self.view.lock().unwrap() = (status, gate);
    }

    pub fn next(&self) -> Result<Request, mpsc::RecvTimeoutError> {
        self.pending.recv_timeout(Duration::from_millis(200))
    }
}

pub(super) fn serve(listener: &UnixListener, initial: Json, controller: impl FnOnce(&Server<'_>)) {
    let view = Mutex::new((initial, Gate::Open));
    // At most one queued control operation while the owner is busy. A
    // waiting stop must never stall the next read-only status request.
    let (tx, pending) = mpsc::sync_channel(1);
    std::thread::scope(|scope| {
        let (done, wait) = mpsc::channel::<()>();
        let shared = &view;
        scope.spawn(move || {
            while wait.try_recv() == Err(mpsc::TryRecvError::Empty) {
                match listener.accept() {
                    Ok((stream, _)) => route(stream, shared, &tx),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        if wait.recv_timeout(Duration::from_millis(20))
                            != Err(mpsc::RecvTimeoutError::Timeout)
                        {
                            break;
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        });
        controller(&Server {
            view: &view,
            pending,
        });
        drop(done);
    });
}

fn route(mut stream: UnixStream, view: &Mutex<(Json, Gate)>, tx: &mpsc::SyncSender<Request>) {
    let Some(message) = read_frame(&mut stream) else {
        return;
    };
    let uid = peer_uid(&stream);
    let error = match authorize(&message, uid) {
        Err(error) => error,
        Ok("status") => {
            let status = view.lock().unwrap().0.clone();
            return reply(stream, status);
        }
        Ok(cmd) => {
            let gate = view.lock().unwrap().1;
            match gate {
                Gate::Restoring => "rollback_pending",
                Gate::Starting if cmd != "takeover.stop" => "takeover_starting",
                _ => match tx.try_send(Request {
                    message,
                    uid,
                    stream,
                }) {
                    Ok(()) => return,
                    Err(mpsc::TrySendError::Full(request)) => {
                        stream = request.stream;
                        "takeover_busy"
                    }
                    Err(mpsc::TrySendError::Disconnected(_)) => return,
                },
            }
        }
    };
    reply(
        stream,
        Json::object([("error", Json::String(error.into()))]),
    );
}

pub(super) fn read_frame(stream: &mut UnixStream) -> Option<Json> {
    let budget = Duration::from_millis(200);
    let deadline = Instant::now() + budget;
    // Accepted sockets can inherit nonblocking mode. Bound the whole frame,
    // including fragments, so one stalled client cannot stall the reader.
    stream.set_nonblocking(false).ok()?;
    stream.set_write_timeout(Some(budget)).ok()?;
    let mut buf = [0u8; 4097];
    let mut used = 0;
    while used < buf.len() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        stream.set_read_timeout(Some(left)).ok()?;
        let count = stream.read(&mut buf[used..]).ok()?;
        used += count;
        if count == 0 || buf[..used].contains(&b'\n') {
            break;
        }
    }
    if used <= 4096 {
        let text = String::from_utf8_lossy(&buf[..used]);
        if let Ok(message) = parse_json(text.trim(), false) {
            return Some(message);
        }
    }
    let _ = stream.write_all(b"{\"error\":\"invalid_payload\"}\n");
    None
}

pub(super) fn reply(mut stream: UnixStream, response: Json) {
    if let Ok(mut text) = dumps(&response, None) {
        text.push('\n');
        let _ = stream.write_all(text.as_bytes());
    }
}

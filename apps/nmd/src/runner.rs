//! Fixed-argv probes. Unix scrubs the environment and starts a new session so
//! Ctrl-C does not kill a probe mid-flight. Windows keeps the small env list
//! `nmd_monitor._run_windows` keeps.

use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub struct Captured {
    pub code: Option<i32>,
    pub output: String,
    pub error: Option<&'static str>,
}

pub fn run(argv: &[String], timeout_seconds: f64) -> Captured {
    if argv.is_empty() {
        return Captured {
            code: None,
            output: String::new(),
            error: Some("launch_error"),
        };
    }
    #[cfg(unix)]
    let built = unix_command(argv);
    #[cfg(windows)]
    let built = windows_command(argv);
    #[cfg(not(any(unix, windows)))]
    let built = Err(io::Error::new(io::ErrorKind::Unsupported, "platform"));
    let mut child = match built.and_then(|mut command| command.spawn()) {
        Ok(child) => child,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Captured {
                code: None,
                output: String::new(),
                error: Some("tool_missing"),
            };
        }
        Err(_) => {
            return Captured {
                code: None,
                output: String::new(),
                error: Some("launch_error"),
            };
        }
    };
    let mut stdout = child.stdout.take();
    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(pipe) = stdout.as_mut() {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });
    let limit = Duration::from_secs_f64(timeout_seconds.max(0.0));
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let bytes = reader.join().unwrap_or_default();
                return finish(status.code().or(Some(-1)), bytes);
            }
            Ok(None) if started.elapsed() >= limit => {
                kill_child(&mut child);
                let _ = reader.join();
                return Captured {
                    code: None,
                    output: String::new(),
                    error: Some("timeout"),
                };
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(_) => {
                kill_child(&mut child);
                let _ = reader.join();
                return Captured {
                    code: None,
                    output: String::new(),
                    error: Some("launch_error"),
                };
            }
        }
    }
}

fn finish(code: Option<i32>, bytes: Vec<u8>) -> Captured {
    if bytes.len() > 65536 {
        return Captured {
            code: None,
            output: String::new(),
            error: Some("output_too_large"),
        };
    }
    Captured {
        code,
        output: decode(&bytes),
        error: None,
    }
}

#[cfg(unix)]
fn decode(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| {
            if byte.is_ascii() {
                *byte as char
            } else {
                '\u{FFFD}'
            }
        })
        .collect()
}

#[cfg(not(unix))]
fn decode(bytes: &[u8]) -> String {
    decode_windows(bytes)
}

#[cfg(not(unix))]
fn decode_windows(data: &[u8]) -> String {
    if data.starts_with(&[0xff, 0xfe]) {
        return utf16(data, false);
    }
    if data.starts_with(&[0xfe, 0xff]) {
        return utf16(data, true);
    }
    if data.starts_with(&[0xef, 0xbb, 0xbf]) {
        return String::from_utf8_lossy(&data[3..]).into_owned();
    }
    if data.len() >= 4 && data.len().is_multiple_of(2) && data[1] == 0 && data[3] == 0 {
        return utf16(data, false);
    }
    String::from_utf8_lossy(data).into_owned()
}

#[cfg(not(unix))]
fn utf16(data: &[u8], big: bool) -> String {
    let data = if data.len() >= 2
        && (data.starts_with(&[0xff, 0xfe]) || data.starts_with(&[0xfe, 0xff]))
    {
        &data[2..]
    } else {
        data
    };
    let units: Vec<u16> = data
        .chunks(2)
        .map(|pair| {
            if pair.len() < 2 {
                0
            } else if big {
                u16::from_be_bytes([pair[0], pair[1]])
            } else {
                u16::from_le_bytes([pair[0], pair[1]])
            }
        })
        .collect();
    String::from_utf16_lossy(&units)
}

#[cfg(unix)]
fn unix_command(argv: &[String]) -> io::Result<Command> {
    use std::os::unix::process::CommandExt;
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    Ok(command)
}

#[cfg(unix)]
fn kill_child(child: &mut std::process::Child) {
    unsafe {
        libc::killpg(child.id() as i32, libc::SIGKILL);
    }
    let _ = child.wait();
}

#[cfg(windows)]
fn windows_command(argv: &[String]) -> io::Result<Command> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let root = std::env::var("SystemRoot")
        .or_else(|_| std::env::var("SYSTEMROOT"))
        .unwrap_or_else(|_| r"C:\Windows".to_string());
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    for key in [
        "SYSTEMROOT",
        "WINDIR",
        "TEMP",
        "TMP",
        "USERPROFILE",
        "HOMEDRIVE",
        "HOMEPATH",
        "LOCALAPPDATA",
        "APPDATA",
        "USERNAME",
        "USERDOMAIN",
        "SYSTEMDRIVE",
    ] {
        if let Ok(value) = std::env::var(key) {
            command.env(key, value);
        }
    }
    command
        .env("PATH", format!(r"{root}\System32"))
        .env("SYSTEMROOT", &root)
        .env("WINDIR", &root)
        .env("COMSPEC", format!(r"{root}\System32\cmd.exe"))
        .env("PATHEXT", ".COM;.EXE;.BAT;.CMD")
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8");
    Ok(command)
}

#[cfg(windows)]
fn kill_child(child: &mut std::process::Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(not(any(unix, windows)))]
fn kill_child(child: &mut std::process::Child) {
    let _ = child.kill();
    let _ = child.wait();
}

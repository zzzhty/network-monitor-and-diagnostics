//! macOS daemon, takeover checks, and rollback.
//!
//! The root-owned installed binary runs the supervisor and user agent.
//! Unprivileged CLI commands use the socket or private configuration.
//! Independent rollback also enters through the fixed installed binary.

#[cfg(unix)]
mod accept_evidence;
mod allow;
#[cfg(target_os = "macos")]
pub(crate) mod arguments;
#[cfg(unix)]
mod authority;
#[cfg(target_os = "macos")]
pub(crate) mod cli;
#[cfg(target_os = "macos")]
mod control;
#[cfg(target_os = "macos")]
mod deploy;
#[cfg(target_os = "macos")]
mod desktop;
#[cfg(target_os = "macos")]
pub(crate) mod events;
#[cfg(target_os = "macos")]
pub(crate) mod foreground;
#[cfg(target_os = "macos")]
pub(crate) mod foreground_resources;
#[cfg(target_os = "macos")]
mod setup;
#[cfg(target_os = "macos")]
pub(crate) mod user_agent;

/// A macOS path is absolute when it starts with `/`.
///
/// `Path::is_absolute` follows the host: on Windows a leading slash is only
/// a root, so the same plist and allowlist strings would be rejected in CI.
pub(crate) fn mac_absolute(path: &std::path::Path) -> bool {
    path.as_os_str()
        .to_str()
        .is_some_and(|text| text.starts_with('/'))
}
#[cfg(unix)]
mod boot;
mod dns;
#[cfg(unix)]
pub(crate) mod exits;
#[cfg(unix)]
mod installed;
#[cfg(unix)]
pub(crate) mod ipc;
#[cfg(unix)]
pub(crate) mod settings;
#[cfg(unix)]
pub(crate) use installed::bounded_output;
#[cfg(target_os = "macos")]
pub(crate) use installed::collector_state_dir;
#[cfg(unix)]
mod live;
#[cfg(unix)]
mod mihomo;
#[cfg(unix)]
mod owner;
mod phase;
mod plist;
#[cfg(unix)]
mod power;
#[cfg(unix)]
mod preflight_snapshot;
#[cfg(unix)]
pub(crate) mod prepare;
#[cfg(unix)]
mod profile;
#[cfg(unix)]
mod rollback;
#[cfg(unix)]
mod routes;
#[cfg(unix)]
mod session;
#[cfg(unix)]
pub(crate) mod trust;
#[cfg(unix)]
mod watch;
#[cfg(unix)]
mod watch_controller;

pub fn try_execute(args: &[std::ffi::OsString]) -> Option<i32> {
    #[cfg(unix)]
    {
        installed::try_execute(args)
    }
    #[cfg(not(unix))]
    {
        let _ = args;
        None
    }
}

// Trusted fixtures must be private even when the developer builds with umask 0002.
#[cfg(all(test, unix))]
fn write_fixture(path: impl AsRef<std::path::Path>, data: impl AsRef<[u8]>) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?
        .write_all(data.as_ref())
}

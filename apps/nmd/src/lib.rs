//! NMD product binary.
//!
//! Phase 1 answers exact `machine capabilities`. Phase 2 also answers `version`,
//! `help`, `monitor status` (including `--dry-run`), `monitor config-check`, and
//! `machine status`. Phase 3 serves `gui` and `monitor run` in this process.
//! Phase 4 answers the Linux install scope, `update`, and `apply` / `refresh`.
//! `local-setup.sh` is still executed for apply. Phase 5 runs the macOS
//! daemon only when this process is the root-owned installed binary.
//! Linux handles the remaining CLI in linux/. Other platforms still delegate.
//! Phase 6 points source `nmd.ps1` at `nmd.exe` when that file is acceptable.
//! The Unix shell still does not exec a checkout binary as root.
//! `native_desktop` stays false. See `docs/rust-single-binary.md`.

#[cfg(any(not(target_os = "linux"), test))]
mod bridge;
#[cfg(all(target_os = "linux", not(test)))]
mod bridge {
    use crate::jsonutil::Json;
    pub enum BridgeError {
        Source(String),
        Unavailable,
    }
    pub fn call(_: &std::path::Path, _: &str, _: &Json) -> Result<Json, BridgeError> {
        Err(BridgeError::Unavailable)
    }
}
mod capabilities;
mod checkout;
mod collect;
mod configcheck;
mod diagnostics;
mod dispatch;
mod egress;
mod helptext;
mod jsonutil;
#[cfg(unix)]
mod lifecycle;
#[cfg(target_os = "linux")]
mod linux;
mod localobs;
mod macos;
mod managed;
mod output;
mod panel;
#[cfg(target_os = "linux")]
mod release;
mod runner;
#[cfg(unix)]
mod scope_install;
mod service;
mod sha256;
mod snapshot;
mod socket_probe;
#[cfg(target_os = "linux")]
mod tailscale;

pub use dispatch::execute;

#[cfg(test)]
mod phase3_tests;

pub fn execute_from_env() -> i32 {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|arg| arg == socket_probe::WORKER) {
        if output::current_euid() == Some(0) {
            return 1;
        }
        return socket_probe::worker(&args[1..]);
    }
    execute(&args)
}

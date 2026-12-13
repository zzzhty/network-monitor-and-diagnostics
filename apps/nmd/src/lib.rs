//! NMD product binary.
//!
//! Phase 1 answers exact `machine capabilities`. Phase 2 also answers `version`,
//! `help`, `monitor status` (including `--dry-run`), `monitor config-check`, and
//! `machine status`. Phase 3 serves `gui` and `monitor run` in this process.
//! Phase 4 answers the Linux install scope, `update`, and `apply` / `refresh`.
//! `local-setup.sh` is still executed for apply. Phase 5 runs the macOS
//! daemon only when this process is the root-owned installed binary.
//! A checkout build still delegates commands this binary does not answer.
//! Phase 6 points source `nmd.ps1` at `nmd.exe` when that file is acceptable.
//! The Unix shell still does not exec a checkout binary as root.
//! `native_desktop` stays false. See `docs/rust-single-binary.md`.

mod bridge;
mod capabilities;
mod checkout;
mod collect;
mod configcheck;
mod diagnostics;
mod dispatch;
mod helptext;
mod jsonutil;
#[cfg(unix)]
mod lifecycle;
mod localobs;
mod macos;
mod managed;
mod output;
mod panel;
mod runner;
#[cfg(unix)]
mod scope_install;
mod service;
mod sha256;
mod snapshot;

pub use dispatch::execute;

#[cfg(test)]
mod phase3_tests;

pub fn execute_from_env() -> i32 {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    execute(&args)
}

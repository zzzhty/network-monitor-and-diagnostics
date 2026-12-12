//! NMD product binary.
//!
//! Phase 1 answers exact `machine capabilities`. Phase 2 also answers `version`,
//! `help`, `monitor status` (including `--dry-run`), `monitor config-check`, and
//! `machine status`. Phase 3 serves `gui` and `monitor run` in this process.
//! Phase 4 answers the Linux install scope, `update`, and `apply` / `refresh`.
//! `local-setup.sh` is still executed for apply. Phase 5 runs the macOS
//! daemon only when this process is the root-owned installed binary.
//! A checkout build still delegates to Python, and Windows install stays
//! on Python. The shell still does not exec this binary as root.
//! See `docs/rust-single-binary.md`.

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

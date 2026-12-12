//! NMD product binary.
//!
//! Phase 1 answers exact `machine capabilities`. Phase 2 also answers `version`,
//! `help`, `monitor status` (including `--dry-run`), `monitor config-check`, and
//! `machine status`. Phase 3 serves `gui` and `monitor run` in this process.
//! Root, install, apply, and the macOS daemon stay on Python.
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
mod localobs;
mod managed;
mod output;
mod panel;
mod runner;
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

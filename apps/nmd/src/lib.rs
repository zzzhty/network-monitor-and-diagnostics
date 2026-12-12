//! NMD product binary.
//!
//! Phase 1 answers exact `machine capabilities`. Phase 2 also answers `version`,
//! `help`, `monitor status` (including `--dry-run`), `monitor config-check`, and
//! `machine status`. Root, writes, install, apply, and macos stay on Python.
//! See `docs/rust-single-binary.md`.

mod capabilities;
mod checkout;
mod configcheck;
mod diagnostics;
mod dispatch;
mod helptext;
mod jsonutil;
mod managed;
mod output;
mod snapshot;

pub use dispatch::execute;

pub fn execute_from_env() -> i32 {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    execute(&args)
}

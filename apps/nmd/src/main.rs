//! NMD product front door (phase 1).
//!
//! Non-root `machine capabilities` with no other arguments is answered here.
//! Every other command replaces this process with the Python manager through
//! the same `python3 -c` trampoline the shell wrapper uses. Root delegates
//! immediately. Takeover, rollback, and the launchd supervisor are not
//! implemented in this binary. See `docs/rust-single-binary.md`.

mod capabilities;
mod checkout;
mod dispatch;

fn main() {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let code = dispatch::execute(&args);
    std::process::exit(code);
}

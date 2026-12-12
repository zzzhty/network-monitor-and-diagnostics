//! macOS daemon, takeover checks, and rollback.
//!
//! The native path runs only when this process image is the root-owned
//! file `/Library/Application Support/nmd/nmd`. A checkout build product
//! still delegates to Python. Python `sudo nmd macos rollback` stays the
//! operator step when this rollback cannot restore the network.

mod allow;
mod dns;
#[cfg(unix)]
mod installed;
mod phase;
mod plist;
#[cfg(unix)]
mod rollback;
#[cfg(unix)]
mod trust;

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

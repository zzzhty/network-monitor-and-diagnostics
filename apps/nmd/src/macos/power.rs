//! Compare elapsed wall and awake clocks. Wake handling observes or restores
//! the current session; it cannot initialize a new takeover.

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy)]
pub(super) struct Sample {
    wall_ns: i128,
    awake_ns: i128,
}

pub(super) fn sample() -> Option<Sample> {
    let wall_ns = i128::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_nanos(),
    )
    .ok()?;
    let mut awake: libc::timespec = unsafe { std::mem::zeroed() };
    #[cfg(target_os = "macos")]
    let id = libc::CLOCK_UPTIME_RAW;
    #[cfg(not(target_os = "macos"))]
    let id = libc::CLOCK_MONOTONIC;
    if unsafe { libc::clock_gettime(id, &mut awake) } != 0 {
        return None;
    }
    Some(Sample {
        wall_ns,
        awake_ns: i128::from(awake.tv_sec) * 1_000_000_000 + i128::from(awake.tv_nsec),
    })
}

pub(super) fn woke(previous: Sample, current: Sample) -> bool {
    let wall = current.wall_ns - previous.wall_ns;
    let awake = current.awake_ns - previous.awake_ns;
    wall >= 0 && awake >= 0 && wall - awake >= 2_000_000_000
}

pub(super) fn boot_id() -> Option<i64> {
    #[cfg(target_os = "macos")]
    {
        let mut boot: libc::timeval = unsafe { std::mem::zeroed() };
        let mut size = std::mem::size_of::<libc::timeval>();
        let status = unsafe {
            libc::sysctlbyname(
                c"kern.boottime".as_ptr(),
                (&mut boot as *mut libc::timeval).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        (status == 0 && size == std::mem::size_of::<libc::timeval>() && boot.tv_sec > 0)
            .then_some(boot.tv_sec)
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

pub(super) fn valid_boot_session(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
        && id.bytes().any(|b| b != b'0' && b != b'-')
}

// The wall clock can be corrected without rebooting. A one-use grant
// additionally requires a change in the kernel's boot session UUID.
pub(super) fn boot_session() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let mut buf = [0u8; 37];
        let mut len = buf.len();
        let status = unsafe {
            libc::sysctlbyname(
                c"kern.bootsessionuuid".as_ptr(),
                buf.as_mut_ptr().cast(),
                &mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        if status != 0 || !(36..=37).contains(&len) || buf[36] != 0 {
            return None;
        }
        let id = std::str::from_utf8(&buf[..36]).ok()?;
        valid_boot_session(id).then(|| id.to_ascii_lowercase())
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(wall: i128, awake: i128) -> Sample {
        Sample {
            wall_ns: wall * 1_000_000_000,
            awake_ns: awake * 1_000_000_000,
        }
    }

    #[test]
    fn wall_gap_wakes_but_parallel_clocks_and_backward_wall_do_not() {
        assert!(woke(at(100, 10), at(160, 12)));
        assert!(!woke(at(100, 10), at(160, 70)));
        assert!(!woke(at(100, 10), at(98, 12)));
        assert!(!woke(at(100, 10), at(160, 9)));
    }
}

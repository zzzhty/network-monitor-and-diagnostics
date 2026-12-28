//! Coalesce native hints without turning them into probe cycles.
use crate::jsonutil::{object_get, Json};
use crate::output::Fail;
use crate::snapshot::now_unix;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

type Publish = extern "C" fn(*const c_void, bool, bool, bool, bool) -> bool;

extern "C" {
    fn nmd_observe_macos(context: *const c_void, publish: Publish);
    fn nmd_has_primary(ipv6: bool) -> i32;
}

const SETTLE: Duration = Duration::from_millis(500);

#[derive(Default, Clone, Copy)]
struct Observation {
    network: bool,
    power: bool,
    changed: bool,
    woke: bool,
}

impl Observation {
    fn report(self, read: impl Fn(bool) -> Json) -> Json {
        Json::object([
            ("observed_at", Json::Float(now_unix())),
            ("network_notifications", Json::Bool(self.network)),
            ("wake_notifications", Json::Bool(self.power)),
            ("network_changed", Json::Bool(self.changed)),
            ("woke", Json::Bool(self.woke)),
            ("ipv4_primary", read(false)),
            ("ipv6_primary", read(true)),
        ])
    }
}

#[derive(Default)]
struct Pending {
    latest: Option<Observation>,
    due: Option<Instant>,
}

impl Pending {
    fn update(&mut self, mut event: Observation, now: Instant) -> bool {
        if let Some(previous) = self.latest {
            if !event.changed
                && !event.woke
                && event.network == previous.network
                && event.power == previous.power
            {
                return false;
            }
            event.changed |= previous.changed;
            event.woke |= previous.woke;
            // Keep the first deadline even if the link keeps flapping.
            self.due.get_or_insert(now + SETTLE);
        } else {
            self.due = Some(now);
        }
        self.latest = Some(event);
        true
    }

    fn take(&mut self, now: Instant) -> Option<Observation> {
        if self.due? > now {
            return None;
        }
        self.due = None;
        let latest = self.latest.as_mut()?;
        let snapshot = *latest;
        latest.changed = false;
        latest.woke = false;
        Some(snapshot)
    }
}

#[derive(Default)]
struct Inbox {
    pending: Mutex<Pending>,
    ready: Condvar,
    stop: AtomicBool,
}

extern "C" fn publish(
    ctx: *const c_void,
    network: bool,
    power: bool,
    changed: bool,
    woke: bool,
) -> bool {
    // SAFETY: the worker holds the Arc throughout nmd_observe_macos and
    // the bridge never uses this pointer after returning.
    let inbox = unsafe { &*ctx.cast::<Inbox>() };
    let Ok(mut pending) = inbox.pending.lock() else {
        return false;
    };
    if pending.update(
        Observation {
            network,
            power,
            changed,
            woke,
        },
        Instant::now(),
    ) {
        inbox.ready.notify_one();
    }
    !inbox.stop.load(Ordering::Relaxed)
}

pub(crate) struct Events {
    inbox: Arc<Inbox>,
    worker: Option<JoinHandle<()>>,
    read_primary: fn(bool) -> Json,
}

fn enabled(config: &Json, once: bool, uid: Option<u32>) -> bool {
    !once
        && uid.is_some_and(|id| id != 0)
        && object_get(config, "macos_readonly").and_then(|v| object_get(v, "enabled"))
            == Some(&Json::Bool(true))
}

impl Events {
    pub(crate) fn start(config: &Json, once: bool) -> Option<Self> {
        if !enabled(config, once, crate::output::current_euid()) {
            return None;
        }
        let inbox = Arc::new(Inbox::default());
        let sender = Arc::clone(&inbox);
        let worker = thread::Builder::new()
            .name("nmd-macos-events".into())
            .spawn(move || {
                // SAFETY: the synchronous bridge removes its run loop sources
                // before returning and only passes the opaque pointer to publish.
                unsafe { nmd_observe_macos(Arc::as_ptr(&sender).cast(), publish) };
            })
            .ok();
        if worker.is_none() {
            inbox
                .pending
                .lock()
                .unwrap()
                .update(Observation::default(), Instant::now());
        }
        Some(Self {
            inbox,
            worker,
            read_primary: primary,
        })
    }

    #[cfg(test)]
    pub(crate) fn synthetic() -> Self {
        let inbox = Arc::new(Inbox::default());
        publish(Arc::as_ptr(&inbox).cast(), true, true, true, true);
        Self {
            inbox,
            worker: None,
            read_primary: |ipv6| if ipv6 { Json::Null } else { Json::Bool(true) },
        }
    }

    pub(crate) fn wait(
        &self,
        delay: f64,
        stop: &AtomicBool,
        mut save: impl FnMut(Json) -> Result<(), Fail>,
    ) -> Result<(), Fail> {
        let end = Instant::now() + Duration::from_secs_f64(delay.max(0.0));
        while !stop.load(Ordering::SeqCst) {
            let mut pending = self.inbox.pending.lock().unwrap();
            let now = Instant::now();
            if now >= end {
                break;
            }
            if let Some(event) = pending.take(now) {
                // Neither the system query nor SQLite may delay sleep acknowledgement.
                drop(pending);
                save(event.report(self.read_primary))?;
                if Instant::now() >= end {
                    break;
                }
            } else {
                let next = pending.due.unwrap_or(end).min(end);
                let timeout = (next - now).min(Duration::from_millis(200));
                drop(self.inbox.ready.wait_timeout(pending, timeout).unwrap());
            }
        }
        Ok(())
    }
}

impl Drop for Events {
    fn drop(&mut self) {
        self.inbox.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn primary(ipv6: bool) -> Json {
    // SAFETY: returns a scalar and releases its own CF objects.
    match unsafe { nmd_has_primary(ipv6) } {
        0 => Json::Bool(false),
        1 => Json::Bool(true),
        _ => Json::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdk_callbacks_acknowledge_sleep_and_classify_primary_interfaces_offline() {
        use std::process::Command;
        let dir = tempfile::tempdir().unwrap();
        let fixture = dir.path().join("macos_events");
        let build = Command::new("/usr/bin/clang")
            .args(["-Wall", "-Wextra", "-Werror", "tests/macos_events.c"])
            .args(["-framework", "CoreFoundation", "-framework", "IOKit"])
            .args(["-framework", "SystemConfiguration", "-o"])
            .arg(&fixture)
            .status()
            .unwrap();
        assert!(build.success());
        assert!(Command::new(fixture).status().unwrap().success());
    }

    #[test]
    fn only_opted_in_continuous_user_collectors_subscribe() {
        let config = Json::object([(
            "macos_readonly",
            Json::object([("enabled", Json::Bool(true))]),
        )]);
        assert!(enabled(&config, false, Some(501)));
        assert!(!enabled(&config, true, Some(501)));
        assert!(!enabled(&config, false, Some(0)));
        assert!(!enabled(&config, false, None));
        assert!(!enabled(&Json::Null, false, Some(501)));
        let disabled = crate::configcheck::normalize(&Json::object([])).unwrap();
        assert!(!enabled(&disabled, false, Some(501)));
    }

    #[test]
    fn link_burst_and_wake_share_a_fixed_window_then_reset() {
        let mut pending = Pending::default();
        let now = Instant::now();
        let active = Observation {
            network: true,
            power: true,
            ..Default::default()
        };
        pending.update(active, now);
        let initial = pending.take(now).unwrap();
        assert!(!initial.changed && !initial.woke);
        let link = Observation {
            changed: true,
            ..active
        };
        pending.update(link, now);
        pending.update(
            Observation {
                woke: true,
                ..active
            },
            now + SETTLE / 2,
        );
        pending.update(link, now + SETTLE / 2);
        assert!(pending.take(now + SETTLE / 2).is_none());
        let both = pending.take(now + SETTLE).unwrap();
        assert!(both.changed && both.woke);
        assert!(!pending.update(active, now + SETTLE));
        assert!(pending.take(now + SETTLE * 2).is_none());
        pending.update(link, now + SETTLE * 2);
        let next = pending.take(now + SETTLE * 3).unwrap();
        assert!(next.changed && !next.woke);
    }

    #[test]
    fn missing_sources_are_explicit_and_do_not_imply_network_failure() {
        let mut pending = Pending::default();
        let now = Instant::now();
        pending.update(
            Observation {
                power: true,
                ..Default::default()
            },
            now,
        );
        let partial = pending.take(now).unwrap().report(|_| Json::Null);
        assert_eq!(
            object_get(&partial, "network_notifications"),
            Some(&Json::Bool(false))
        );
        assert_eq!(
            object_get(&partial, "wake_notifications"),
            Some(&Json::Bool(true))
        );
        assert_eq!(object_get(&partial, "ipv4_primary"), Some(&Json::Null));
        pending.update(Observation::default(), now);
        let lost = pending.take(now + SETTLE).unwrap();
        assert!(!lost.network && !lost.power && !lost.changed && !lost.woke);
    }
}

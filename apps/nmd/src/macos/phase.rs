//! Daemon phase gate. A restore that did not put the snapshot back stays
//! `needs_rollback` and the next `takeover.start` is refused.
//!
//! `guarantees_restore_if_watchdog_dies` stays false. Sleep/wake on a real
//! Mac is not decided here.

#![cfg_attr(not(unix), allow(dead_code))]

pub const GUARANTEES_RESTORE_IF_WATCHDOG_DIES: bool = false;
pub const GUARANTEES_RESTORE_IF_WATCHDOG_AND_SAMPLER_DIE: bool = false;

pub const PHASE_DIRECT: &str = "direct";
pub const PHASE_STARTING: &str = "starting";
pub const PHASE_ACTIVE: &str = "active";
pub const PHASE_NEEDS_ROLLBACK: &str = "needs_rollback";
pub const PHASE_ROLLED_BACK: &str = "rolled_back";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supervisor {
    pub phase: String,
    pub result: Option<String>,
    pub last_rollback: Option<String>,
    pub health_failure: Option<String>,
    pub rollback_checks: Vec<String>,
    pub boot_rearm_pending: bool,
}

impl Supervisor {
    pub fn new(phase: &str) -> Self {
        Self {
            phase: phase.to_string(),
            result: None,
            last_rollback: None,
            health_failure: None,
            rollback_checks: Vec::new(),
            boot_rearm_pending: false,
        }
    }

    pub fn finish(&mut self, outcome: &str, rollback_result: &str) {
        self.result = Some(outcome.to_string());
        self.last_rollback = Some(rollback_result.to_string());
        self.phase = if rollback_result == "rollback_restored" {
            PHASE_ROLLED_BACK.to_string()
        } else {
            PHASE_NEEDS_ROLLBACK.to_string()
        };
    }

    /// A new takeover does not run while a restore is unfinished.
    ///
    /// The closure is the only mutation path. `needs_rollback` returns
    /// before calling it. Any other non-active phase also returns before
    /// calling it: this binary does not clear the exit node until prepare
    /// is able to finish, and prepare is still the Python takeover.
    pub fn start(&mut self, mutate: &mut dyn FnMut()) -> Result<&'static str, &'static str> {
        if self.phase == PHASE_NEEDS_ROLLBACK {
            return Err("rollback_pending");
        }
        if self.phase == PHASE_ACTIVE {
            return Ok("already_active");
        }
        let _ = mutate;
        Err("prepare_unavailable")
    }

    /// Stop while `needs_rollback` retries the restore and does not report
    /// `not_active`, so a caller must not bootout a supervisor that is
    /// still restoring. The prior result (for example `critical_failures`)
    /// stays, so a later successful restore does not look like a fresh boot
    /// that should start another takeover.
    pub fn stop(&mut self, rollback_result: &str) -> (&'static str, String) {
        let result = if rollback_result.is_empty() {
            "rollback_incomplete".to_string()
        } else {
            rollback_result.to_string()
        };
        if self.phase == PHASE_NEEDS_ROLLBACK {
            self.last_rollback = Some(result.clone());
            if rollback_result == "rollback_restored" {
                self.phase = PHASE_ROLLED_BACK.to_string();
            }
            return ("manual_stop", result);
        }
        if self.phase == PHASE_ACTIVE || self.phase == PHASE_STARTING {
            self.finish("manual_stop", rollback_result);
            return ("manual_stop", result);
        }
        ("manual_stop", "not_active".to_string())
    }
}

pub fn guarantees() -> (bool, bool) {
    (
        GUARANTEES_RESTORE_IF_WATCHDOG_DIES,
        GUARANTEES_RESTORE_IF_WATCHDOG_AND_SAMPLER_DIE,
    )
}

pub fn recoverable(phase: &str) -> bool {
    matches!(phase, PHASE_ACTIVE | PHASE_STARTING | PHASE_NEEDS_ROLLBACK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarantees_stay_false() {
        let (watchdog, sampler) = guarantees();
        assert!(!watchdog);
        assert!(!sampler);
    }

    #[test]
    fn incomplete_rollback_refuses_the_next_start_without_mutating() {
        let mut supervisor = Supervisor::new(PHASE_ACTIVE);
        supervisor.finish("critical_failures", "rollback_incomplete");
        assert_eq!(supervisor.phase, PHASE_NEEDS_ROLLBACK);
        assert_eq!(supervisor.result.as_deref(), Some("critical_failures"));
        let mut mutated = false;
        assert_eq!(
            supervisor.start(&mut || mutated = true).unwrap_err(),
            "rollback_pending"
        );
        assert!(!mutated);
        let (reason, result) = supervisor.stop("rollback_blocked_dirty_dns");
        assert_eq!(reason, "manual_stop");
        assert_eq!(result, "rollback_blocked_dirty_dns");
        assert_ne!(result, "not_active");
        assert_eq!(supervisor.phase, PHASE_NEEDS_ROLLBACK);
        assert_eq!(supervisor.result.as_deref(), Some("critical_failures"));
    }

    #[test]
    fn a_direct_phase_does_not_clear_the_exit_node() {
        let mut supervisor = Supervisor::new(PHASE_DIRECT);
        let mut mutated = false;
        assert_eq!(
            supervisor.start(&mut || mutated = true).unwrap_err(),
            "prepare_unavailable"
        );
        assert!(!mutated);
    }

    #[test]
    fn restored_rollback_leaves_rolled_back() {
        let mut supervisor = Supervisor::new(PHASE_ACTIVE);
        supervisor.finish("manual_stop", "rollback_restored");
        assert_eq!(supervisor.phase, PHASE_ROLLED_BACK);
    }
}

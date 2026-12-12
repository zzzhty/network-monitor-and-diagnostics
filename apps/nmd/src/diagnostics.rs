//! Read-only monitor and machine commands.
//!
//! `monitor status` and `machine status` share one snapshot. Linux system scope
//! still requires the `nmd-monitor` uid before the read. Config check uses that
//! same install gate, then validates the file. Dry-run never touches it.

use crate::configcheck;
use crate::jsonutil::Json;
use crate::managed::prepare_state_dir;
use crate::output::Fail;
use crate::snapshot::{self, emit};
use std::path::Path;

pub fn status(root: &Path) -> i32 {
    let generated_at = snapshot::now_unix();
    let freshness_at = snapshot::now_unix();
    match read_status(root, generated_at, freshness_at) {
        Ok(json) => emit(&json),
        Err(err) => err.render(),
    }
}

fn read_status(root: &Path, generated_at: f64, freshness_at: f64) -> Result<Json, Fail> {
    let state_dir = prepare_state_dir(root)?;
    snapshot::read_snapshot(&state_dir, generated_at, freshness_at)
}

pub fn config_check(root: &Path, config: &Path) -> i32 {
    if let Err(err) = prepare_state_dir(root) {
        return err.render();
    }
    match configcheck::load(config) {
        Ok(count) => {
            let body = Json::object([
                ("schema_version", Json::Int(1)),
                ("valid", Json::Bool(true)),
                ("probe_count", Json::Int(count as i64)),
            ]);
            emit(&body)
        }
        Err(err) => err.render(),
    }
}

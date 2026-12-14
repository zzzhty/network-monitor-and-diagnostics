//! User-owned daemon settings. Never start a service or run an elevation
//! helper while editing the next session's inputs.
use super::{prepare, profile, session, trust};
use crate::jsonutil::{dumps, object_get, sort_keys, upsert, Json};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

fn check(path: &Path) -> Result<(), &'static str> {
    let meta = path.symlink_metadata().map_err(|_| "config_unreadable")?;
    if !meta.is_file() || meta.nlink() != 1 {
        return Err("config_not_regular");
    }
    if Some(meta.uid()) != crate::output::current_euid() {
        return Err("config_owner_changed");
    }
    trusted_path(path)
}

pub(super) fn trusted_path(path: &Path) -> Result<(), &'static str> {
    trust::assert_private_ancestors(path, &trust::RealFs, trust::default_aliases()).map_err(
        |e| {
            if e.code == "unsafe_path_parent" {
                "config_group_or_world_writable"
            } else {
                "config_not_regular"
            }
        },
    )?;
    Ok(())
}
pub(crate) fn load(path: &Path) -> Result<Json, &'static str> {
    check(path)?;
    let doc = prepare::load_config_for_uid(path, crate::output::current_euid())?;
    let takeover = prepare::takeover_config(&doc)?;
    let inputs = prepare::inputs(object_get(takeover, "inputs").ok_or("invalid_inputs")?)
        .map_err(|_| "invalid_inputs")?;
    if let Some(custom) = object_get(takeover, "profile").filter(|v| **v != Json::Null) {
        profile::for_settings(custom, inputs.name).map_err(|_| "invalid_profile")?;
    }
    Ok(doc)
}
pub(super) fn replace(
    path: &Path,
    before: &Json,
    key: &str,
    value: Json,
) -> Result<(), &'static str> {
    let mut next = before.clone();
    let Json::Object(top) = &mut next else {
        return Err("invalid_daemon_config");
    };
    let Some((_, Json::Object(fields))) = top.iter_mut().find(|(k, _)| k == "takeover") else {
        return Err("invalid_takeover");
    };
    upsert(fields, key, value);
    store(path, before, &next)
}

pub(super) fn store(path: &Path, before: &Json, next: &Json) -> Result<(), &'static str> {
    let text = dumps(&sort_keys(next), Some(2)).map_err(|_| "invalid_daemon_config")?;
    if text.len() >= 65536 {
        return Err("config_too_large");
    }
    if load(path)? != *before {
        return Err("config_changed");
    }
    session::write_private(
        path.parent().ok_or("config_not_regular")?,
        path,
        &text,
        true,
    )
    .map_err(|_| "config_unavailable")?;
    if sort_keys(&load(path)?) != sort_keys(next) {
        return Err("config_changed");
    }
    Ok(())
}

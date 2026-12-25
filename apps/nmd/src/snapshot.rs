//! Read a monitor snapshot and build the synthetic `--dry-run` database.
//!
//! The directory walk matches `nmd_monitor._directory`: no symlink follow, a
//! private leaf, and safe ancestors. JSON keeps SQLite's column order and
//! Python's float text. The clock is an argument so tests can freeze it; the
//! CLI passes `time.time()`.

use crate::capabilities::host_platform;
use crate::jsonutil::{dumps, format_float, parse_json, upsert, Json, ParseError};
use crate::output::{io_class, Fail};
use rusqlite::{types::ValueRef, Connection, OpenFlags};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_unix() -> f64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            duration.as_secs() as f64 + (duration.subsec_nanos() as f64) / 1_000_000_000.0
        }
        Err(_) => 0.0,
    }
}

pub fn dry_run() -> i32 {
    let dir = match private_temp() {
        Ok(dir) => dir,
        Err(err) => return err.render(),
    };
    let result = (|| {
        let written = now_unix();
        write_demo(&dir, written, host_platform())?;
        // Python records with one clock and reads with a later one.
        read_snapshot(&dir, now_unix(), now_unix())
    })();
    let _ = fs::remove_dir_all(&dir);
    match result {
        Ok(json) => emit(&json),
        Err(err) => err.render(),
    }
}

pub fn emit(value: &Json) -> i32 {
    match dumps(value, Some(2)) {
        Ok(text) => crate::output::write_stdout(&format!("{text}\n")),
        Err(()) => crate::output::diagnostic_json("ValueError"),
    }
}

pub fn read_snapshot(state_dir: &Path, generated_at: f64, freshness_at: f64) -> Result<Json, Fail> {
    let Some(opened) = open_state(state_dir)? else {
        return Ok(no_data(generated_at));
    };
    read_opened(&opened, generated_at, freshness_at)
}

pub fn demo_directory(now: f64, platform: &str) -> Result<PathBuf, Fail> {
    let dir = private_temp()?;
    if let Err(err) = write_demo(&dir, now, platform) {
        let _ = fs::remove_dir_all(&dir);
        return Err(err);
    }
    Ok(dir)
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn synthetic_snapshot(now: f64, platform: &str) -> Result<Json, Fail> {
    let dir = private_temp()?;
    let result = (|| {
        write_demo(&dir, now, platform)?;
        read_snapshot(&dir, now, now)
    })();
    let _ = fs::remove_dir_all(&dir);
    result
}

fn no_data(now: f64) -> Json {
    Json::object([
        ("schema_version", Json::Int(1)),
        ("generated_at", Json::Float(now)),
        (
            "collector",
            Json::object([
                ("state", Json::String("no_data".into())),
                ("last_sample_at", Json::Null),
            ]),
        ),
        ("samples", Json::Array(Vec::new())),
        ("incidents", Json::Array(Vec::new())),
        ("gaps", Json::Array(Vec::new())),
        ("auto_events", Json::Array(Vec::new())),
    ])
}

fn private_temp() -> Result<PathBuf, Fail> {
    // The macOS clock ticks in microseconds, so parallel callers can read the same time.
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "nmd-demo-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).map_err(io_fail)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).map_err(io_fail)?;
    }
    Ok(path)
}

fn write_demo(dir: &Path, now: f64, platform: &str) -> Result<(), Fail> {
    let db_path = dir.join("monitor.sqlite3");
    let conn = Connection::open(&db_path).map_err(sql_fail)?;
    conn.execute_batch(
        "PRAGMA journal_mode=DELETE;
         CREATE TABLE samples(id INTEGER PRIMARY KEY, ts REAL, payload TEXT);
         CREATE TABLE incidents(
            id INTEGER PRIMARY KEY, probe TEXT, first_failure REAL, confirmed_at REAL,
            last_success REAL, recovery_first REAL, recovered_at REAL, end_reason TEXT);
         CREATE TABLE gaps(id INTEGER PRIMARY KEY, start REAL, end REAL, reason TEXT);
         CREATE TABLE auto_events(id INTEGER PRIMARY KEY, ts REAL, kind TEXT, detail TEXT);
         CREATE TABLE metadata(key TEXT PRIMARY KEY, value TEXT);",
    )
    .map_err(sql_fail)?;
    setmeta(&conn, "schema_version", &Json::Int(1))?;
    setmeta(&conn, "data_origin", &Json::String("demo".into()))?;
    let mut failures = 0;
    let mut first = now;
    for offset in [60.0_f64, 30.0, 0.0] {
        let at = now - offset;
        insert_sample(&conn, at, &http_failure(at))?;
        failures += 1;
        if failures == 1 {
            first = at;
        }
        if failures == 3 {
            conn.execute(
                "INSERT INTO incidents(probe, first_failure, confirmed_at, last_success) VALUES(?1, ?2, ?3, NULL)",
                rusqlite::params!["demo-http", first, at],
            )
            .map_err(sql_fail)?;
        }
        write_cycle(&conn, at)?;
    }
    insert_sample(&conn, now, &passive_sample(now, platform))?;
    write_cycle(&conn, now)?;
    drop(conn);
    lockdown(dir)
}

fn setmeta(conn: &Connection, key: &str, value: &Json) -> Result<(), Fail> {
    let text = dumps(value, None).map_err(|()| Fail::value("invalid_json"))?;
    conn.execute(
        "INSERT OR REPLACE INTO metadata VALUES(?1, ?2)",
        rusqlite::params![key, text],
    )
    .map_err(sql_fail)?;
    Ok(())
}

fn write_cycle(conn: &Connection, at: f64) -> Result<(), Fail> {
    setmeta(conn, "last_sample_at", &Json::Float(at))?;
    setmeta(conn, "interval_seconds", &Json::Int(30))?;
    setmeta(conn, "expected_cycle_seconds", &Json::Int(30))?;
    setmeta(conn, "auto_event_id", &Json::Int(0))?;
    Ok(())
}

fn insert_sample(conn: &Connection, at: f64, payload: &Json) -> Result<(), Fail> {
    let text = dumps(payload, None).map_err(|()| Fail::value("invalid_json"))?;
    conn.execute(
        "INSERT INTO samples(ts, payload) VALUES(?1, ?2)",
        rusqlite::params![at, text],
    )
    .map_err(sql_fail)?;
    Ok(())
}

fn http_failure(at: f64) -> Json {
    Json::object([
        ("id", Json::String("demo-http".into())),
        ("type", Json::String("http".into())),
        ("path", Json::String("system".into())),
        ("status", Json::String("failure".into())),
        ("error", Json::String("synthetic_timeout".into())),
        ("timings", Json::Object(Vec::new())),
        ("observed_at", Json::Float(at)),
        ("synthetic", Json::Bool(true)),
    ])
}

fn passive_sample(at: f64, platform: &str) -> Json {
    Json::object([
        ("id", Json::String("local".into())),
        ("type", Json::String("passive".into())),
        ("path", Json::String("local".into())),
        ("platform", Json::String(platform.into())),
        ("status", Json::String("unknown".into())),
        ("error", Json::String("synthetic_demo".into())),
        (
            "interfaces",
            Json::Array(vec![Json::String("demo0".into())]),
        ),
        (
            "interface_states",
            Json::object([("demo0", Json::String("unknown".into()))]),
        ),
        ("services", Json::Object(Vec::new())),
        (
            "service_observation_error",
            Json::String("synthetic_demo".into()),
        ),
        ("timings", Json::Object(Vec::new())),
        ("observed_at", Json::Float(at)),
        ("synthetic", Json::Bool(true)),
    ])
}

#[cfg(unix)]
fn lockdown(dir: &Path) -> Result<(), Fail> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(io_fail)?;
    for entry in fs::read_dir(dir).map_err(io_fail)? {
        let entry = entry.map_err(io_fail)?;
        if entry
            .file_type()
            .map(|kind| kind.is_file())
            .unwrap_or(false)
        {
            fs::set_permissions(entry.path(), fs::Permissions::from_mode(0o600))
                .map_err(io_fail)?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn lockdown(_dir: &Path) -> Result<(), Fail> {
    Ok(())
}

struct Opened {
    #[cfg(unix)]
    fd: OwnedFd,
    #[cfg(windows)]
    directory: PathBuf,
}

#[cfg(unix)]
pub(crate) struct OwnedFd(libc::c_int);

#[cfg(unix)]
impl Drop for OwnedFd {
    fn drop(&mut self) {
        if self.0 >= 0 {
            unsafe { libc::close(self.0) };
            self.0 = -1;
        }
    }
}

#[cfg(unix)]
impl OwnedFd {
    pub(crate) fn raw(&self) -> libc::c_int {
        self.0
    }
}

fn open_state(path: &Path) -> Result<Option<Opened>, Fail> {
    #[cfg(unix)]
    {
        open_unix(path)
    }
    #[cfg(windows)]
    {
        open_windows(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(Fail::value("unsupported_platform"))
    }
}

#[cfg(unix)]
fn open_unix(path: &Path) -> Result<Option<Opened>, Fail> {
    Ok(open_dir_fd(path, false)?.map(|fd| Opened { fd }))
}

#[cfg(unix)]
pub(crate) fn open_dir_fd(path: &Path, create: bool) -> Result<Option<OwnedFd>, Fail> {
    open_owned_dir(path, create, unsafe { libc::getuid() })
}

#[cfg(unix)]
pub(crate) fn open_owned_dir(
    path: &Path,
    create: bool,
    owner: u32,
) -> Result<Option<OwnedFd>, Fail> {
    let parts = state_parts(path_parts(path)?)?;
    let root = unsafe {
        libc::open(
            c"/".as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC,
        )
    };
    if root < 0 {
        return Err(io_fail(io::Error::last_os_error()));
    }
    let mut fd = OwnedFd(root);
    check_directory(fd.raw(), parts.len() == 1, owner)?;
    for (index, name) in parts.iter().enumerate().skip(1) {
        let child = match open_child(fd.raw(), name) {
            Ok(child) => child,
            Err(Walk::Missing) if create => {
                mkdir_child(fd.raw(), name)?;
                match open_child(fd.raw(), name) {
                    Ok(child) => child,
                    Err(Walk::Missing) => {
                        return Err(io_fail(io::Error::new(
                            io::ErrorKind::NotFound,
                            "state directory",
                        )))
                    }
                    Err(Walk::Bad(err)) => return Err(err),
                }
            }
            Err(Walk::Missing) => return Ok(None),
            Err(Walk::Bad(err)) => return Err(err),
        };
        fd = OwnedFd(child);
        check_directory(fd.raw(), index + 1 == parts.len(), owner)?;
    }
    Ok(Some(fd))
}

#[cfg(unix)]
fn mkdir_child(dir: libc::c_int, name: &std::ffi::OsStr) -> Result<(), Fail> {
    let c_name =
        unix_cstring(name).map_err(|()| Fail::value("unsafe_state_directory_component"))?;
    let rc = unsafe { libc::mkdirat(dir, c_name.as_ptr(), 0o700) };
    if rc == 0 {
        return Ok(());
    }
    let err = io::Error::last_os_error();
    if err.raw_os_error() == Some(libc::EEXIST) {
        return Ok(());
    }
    Err(match err.raw_os_error() {
        Some(libc::ELOOP) | Some(libc::ENOTDIR) => {
            Fail::value("symlink_or_invalid_state_directory")
        }
        _ => io_fail(err),
    })
}

#[cfg(unix)]
enum Walk {
    Missing,
    Bad(Fail),
}

#[cfg(unix)]
fn open_child(dir: libc::c_int, name: &std::ffi::OsStr) -> Result<libc::c_int, Walk> {
    let c_name = match unix_cstring(name) {
        Ok(name) => name,
        Err(()) => return Err(Walk::Bad(Fail::value("unsafe_state_directory_component"))),
    };
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    let fd = unsafe { libc::openat(dir, c_name.as_ptr(), flags) };
    if fd >= 0 {
        return Ok(fd);
    }
    let err = io::Error::last_os_error();
    Err(match err.raw_os_error() {
        Some(libc::ENOENT) => Walk::Missing,
        Some(libc::ELOOP) | Some(libc::ENOTDIR) => {
            Walk::Bad(Fail::value("symlink_or_invalid_state_directory"))
        }
        _ => Walk::Bad(io_fail(err)),
    })
}

#[cfg(unix)]
fn unix_cstring(name: &std::ffi::OsStr) -> Result<std::ffi::CString, ()> {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(name.as_bytes()).map_err(|_| ())
}

#[cfg(unix)]
fn check_directory(fd: libc::c_int, leaf: bool, me: u32) -> Result<(), Fail> {
    let mut info: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut info) } != 0 {
        return Err(io_fail(io::Error::last_os_error()));
    }
    let mode = info.st_mode;
    let uid = info.st_uid;
    if leaf {
        if uid != me || mode & 0o077 != 0 {
            return Err(Fail::value("state_directory_must_be_owner_private"));
        }
    } else if (uid != 0 && uid != me)
        || (mode & 0o022 != 0 && !(uid == 0 && mode & libc::S_ISVTX != 0))
    {
        return Err(Fail::value("unsafe_state_directory_ancestor"));
    }
    Ok(())
}

#[cfg(unix)]
fn path_parts(path: &Path) -> Result<Vec<std::ffi::OsString>, Fail> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().map_err(io_fail)?.join(path)
    };
    let mut parts = Vec::new();
    for component in absolute.components() {
        match component {
            Component::RootDir => parts.push(std::ffi::OsString::from("/")),
            Component::CurDir => {}
            Component::ParentDir => return Err(Fail::value("unsafe_state_directory_component")),
            Component::Normal(name) => parts.push(name.to_os_string()),
            Component::Prefix(_) => return Err(Fail::value("unsafe_state_directory_component")),
        }
    }
    if parts.first().is_none_or(|part| part != "/") {
        return Err(Fail::value("unsafe_state_directory_component"));
    }
    Ok(parts)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn state_parts(parts: Vec<std::ffi::OsString>) -> Result<Vec<std::ffi::OsString>, Fail> {
    Ok(parts)
}

#[cfg(target_os = "macos")]
fn state_parts(parts: Vec<std::ffi::OsString>) -> Result<Vec<std::ffi::OsString>, Fail> {
    if parts.len() < 2 {
        return Ok(parts);
    }
    let name = parts[1].to_string_lossy();
    let target = match name.as_ref() {
        "var" => "/private/var",
        "tmp" => "/private/tmp",
        "etc" => "/private/etc",
        _ => return Ok(parts),
    };
    let alias = Path::new("/").join(name.as_ref());
    let meta = match fs::symlink_metadata(&alias) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(parts),
        Err(err) => return Err(io_fail(err)),
    };
    if !meta.file_type().is_symlink() {
        return Ok(parts);
    }
    use std::os::unix::fs::MetadataExt;
    let link = fs::read_link(&alias).map_err(io_fail)?;
    if meta.uid() != 0 || norm_abs(&link) != target {
        return Err(Fail::value("unsafe_system_directory_alias"));
    }
    let mut rewritten = path_parts(Path::new(target))?;
    rewritten.extend(parts.into_iter().skip(2));
    Ok(rewritten)
}

#[cfg(target_os = "macos")]
fn norm_abs(link: &Path) -> String {
    let text = link.to_string_lossy();
    let mut out = Vec::new();
    for part in text.trim_start_matches('/').split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            out.pop();
        } else {
            out.push(part);
        }
    }
    format!("/{}", out.join("/"))
}

#[cfg(windows)]
fn open_windows(path: &Path) -> Result<Option<Opened>, Fail> {
    open_windows_at(path, false)
}

#[cfg(windows)]
fn open_windows_at(path: &Path, create: bool) -> Result<Option<Opened>, Fail> {
    let text = path.to_string_lossy();
    if text.contains('\u{0}')
        || path
            .components()
            .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(Fail::value("unsafe_state_directory_component"));
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().map_err(io_fail)?.join(path)
    };
    if !absolute.is_absolute()
        || absolute
            .components()
            .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(Fail::value("unsafe_state_directory_component"));
    }
    let mut components = absolute.components();
    let Some(first) = components.next() else {
        return Err(Fail::value("unsafe_state_directory_component"));
    };
    let mut current = PathBuf::from(first.as_os_str());
    if matches!(first, Component::Prefix(_)) {
        if let Some(root) = components.next() {
            current.push(root.as_os_str());
        }
    }
    if windows_reparse(&current) {
        return Err(Fail::value("symlink_or_invalid_state_directory"));
    }
    for component in components {
        let Component::Normal(name) = component else {
            return Err(Fail::value("unsafe_state_directory_component"));
        };
        let text = name.to_string_lossy();
        if text == "." || text == ".." || text.chars().any(|ch| (ch as u32) < 32 || ch == '\u{7f}')
        {
            return Err(Fail::value("unsafe_state_directory_component"));
        }
        let child = current.join(name);
        let exists = child.symlink_metadata().is_ok();
        if exists {
            if windows_reparse(&child) || !child.is_dir() {
                return Err(Fail::value("symlink_or_invalid_state_directory"));
            }
        } else if create {
            fs::create_dir(&child).map_err(io_fail)?;
            if windows_reparse(&child) || !child.is_dir() {
                return Err(Fail::value("symlink_or_invalid_state_directory"));
            }
        } else {
            return Ok(None);
        }
        current = child;
    }
    Ok(Some(Opened { directory: current }))
}

#[cfg(windows)]
fn windows_reparse(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return true;
    }
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x400 != 0
}

fn read_opened(opened: &Opened, generated_at: f64, freshness_at: f64) -> Result<Json, Fail> {
    let mut main_present = false;
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let present = open_regular(opened, &format!("monitor.sqlite3{suffix}"))?.is_some();
        if suffix.is_empty() {
            main_present = present;
        }
    }
    if !main_present {
        return Ok(no_data(generated_at));
    }
    let uri = database_uri(opened)?;
    let conn = Connection::open_with_flags(
        &uri,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )
    .map_err(sql_fail)?;
    conn.execute_batch("PRAGMA query_only=ON; BEGIN")
        .map_err(sql_fail)?;
    let meta = read_meta(&conn)?;
    let samples = read_samples(&conn)?;
    let incidents = read_rows(&conn, "SELECT * FROM incidents ORDER BY id DESC LIMIT 100")?;
    let gaps = read_rows(&conn, "SELECT * FROM gaps ORDER BY id DESC LIMIT 100")?;
    let auto_events = read_auto_events(&conn)?;
    let collector = collector(meta, freshness_at)?;
    Ok(Json::object([
        ("schema_version", Json::Int(1)),
        ("generated_at", Json::Float(generated_at)),
        ("collector", collector),
        ("samples", Json::Array(samples)),
        ("incidents", Json::Array(incidents)),
        ("gaps", Json::Array(gaps)),
        ("auto_events", Json::Array(auto_events)),
    ]))
}

fn collector(meta: Vec<(String, Json)>, now: f64) -> Result<Json, Fail> {
    // `last is not None and 0 <= now - last <= cycle * 2`. A null last skips
    // the arithmetic. A negative delta skips the cycle lookup, so a bad cycle
    // type stays unread. Bool is an int in that arithmetic.
    let last = meta
        .iter()
        .find(|(key, _)| key == "last_sample_at")
        .map(|(_, value)| value);
    let fresh = match last {
        None | Some(Json::Null) => false,
        Some(value) => {
            let sample =
                py_number(value).map_err(|_| Fail::diagnostic("TypeError", "last_sample_at"))?;
            let delta = now - sample;
            if delta >= 0.0 {
                let window = cycle_window(&meta)?;
                delta <= window * 2.0
            } else {
                false
            }
        }
    };
    let mut pairs = meta;
    upsert(
        &mut pairs,
        "state",
        Json::String(if fresh { "fresh" } else { "stale" }.into()),
    );
    Ok(Json::Object(pairs))
}

fn cycle_window(meta: &[(String, Json)]) -> Result<f64, Fail> {
    if let Some((_, value)) = meta
        .iter()
        .find(|(name, _)| name == "expected_cycle_seconds")
    {
        return py_number(value)
            .map_err(|_| Fail::diagnostic("TypeError", "expected_cycle_seconds"));
    }
    if let Some((_, value)) = meta.iter().find(|(name, _)| name == "interval_seconds") {
        return py_number(value).map_err(|_| Fail::diagnostic("TypeError", "interval_seconds"));
    }
    Ok(30.0)
}

fn py_number(value: &Json) -> Result<f64, ()> {
    match value {
        Json::Bool(flag) => Ok(if *flag { 1.0 } else { 0.0 }),
        Json::Int(number) => Ok(*number as f64),
        Json::Float(number) => Ok(*number),
        Json::BigInt(text) => text.parse::<f64>().map_err(|_| ()),
        _ => Err(()),
    }
}

fn read_meta(conn: &Connection) -> Result<Vec<(String, Json)>, Fail> {
    let mut stmt = conn.prepare("SELECT * FROM metadata").map_err(sql_fail)?;
    let key_index = stmt.column_index("key").map_err(sql_fail)?;
    let value_index = stmt.column_index("value").map_err(sql_fail)?;
    let mut rows = stmt.query([]).map_err(sql_fail)?;
    let mut pairs = Vec::new();
    while let Some(row) = rows.next().map_err(sql_fail)? {
        let key: String = row.get(key_index).map_err(sql_fail)?;
        let parsed = parse_stored_json(row.get_ref(value_index).map_err(sql_fail)?, "metadata")?;
        pairs.push((key, parsed));
    }
    Ok(pairs)
}

fn read_samples(conn: &Connection) -> Result<Vec<Json>, Fail> {
    let mut stmt = conn
        .prepare("SELECT * FROM samples ORDER BY id DESC LIMIT 100")
        .map_err(sql_fail)?;
    let id_index = stmt.column_index("id").map_err(sql_fail)?;
    let ts_index = stmt.column_index("ts").map_err(sql_fail)?;
    let payload_index = stmt.column_index("payload").map_err(sql_fail)?;
    let mut rows = stmt.query([]).map_err(sql_fail)?;
    let mut samples = Vec::new();
    while let Some(row) = rows.next().map_err(sql_fail)? {
        let id: i64 = row.get(id_index).map_err(sql_fail)?;
        let recorded = sql_to_json(row.get_ref(ts_index).map_err(sql_fail)?)?;
        let parsed = parse_stored_json(row.get_ref(payload_index).map_err(sql_fail)?, "payload")?;
        samples.push(sample_record(parsed, id, recorded)?);
    }
    Ok(samples)
}

fn read_rows(conn: &Connection, sql: &str) -> Result<Vec<Json>, Fail> {
    let mut stmt = conn.prepare(sql).map_err(sql_fail)?;
    let names: Vec<String> = (0..stmt.column_count())
        .map(|index| stmt.column_name(index).unwrap_or("").to_string())
        .collect();
    let mut rows = stmt.query([]).map_err(sql_fail)?;
    let mut out = Vec::new();
    while let Some(row) = rows.next().map_err(sql_fail)? {
        let mut pairs = Vec::new();
        for (index, name) in names.iter().enumerate() {
            pairs.push((
                name.clone(),
                sql_to_json(row.get_ref(index).map_err(sql_fail)?)?,
            ));
        }
        out.push(Json::Object(pairs));
    }
    Ok(out)
}

fn read_auto_events(conn: &Connection) -> Result<Vec<Json>, Fail> {
    match read_rows(conn, "SELECT * FROM auto_events ORDER BY id DESC LIMIT 100") {
        Ok(mut rows) => {
            for row in &mut rows {
                let Json::Object(pairs) = row else { continue };
                rewrite_detail(pairs)?;
            }
            Ok(rows)
        }
        Err(Fail::Diagnostic { class, detail })
            if class == "OperationalError" && detail.contains("no such table") =>
        {
            Ok(Vec::new())
        }
        Err(err) => Err(err),
    }
}

fn rewrite_detail(pairs: &mut Vec<(String, Json)>) -> Result<(), Fail> {
    let current = pairs
        .iter()
        .find(|(key, _)| key == "detail")
        .map(|(_, value)| value.clone());
    let replacement = match current {
        Some(Json::String(text)) if !text.is_empty() => {
            parse_json(&text, false).map_err(|err| {
                if err == ParseError::Recursion {
                    Fail::diagnostic("RecursionError", "detail")
                } else {
                    Fail::diagnostic("JSONDecodeError", "detail")
                }
            })?
        }
        _ => Json::Null,
    };
    upsert(pairs, "detail", replacement);
    Ok(())
}

fn parse_stored_json(value: ValueRef<'_>, what: &str) -> Result<Json, Fail> {
    let text = match value {
        ValueRef::Text(bytes) => std::str::from_utf8(bytes)
            .map_err(|_| Fail::diagnostic("UnicodeDecodeError", what))?
            .to_string(),
        ValueRef::Blob(bytes) => crate::configcheck::text_from_json_bytes(bytes)?,
        _ => return Err(Fail::diagnostic("TypeError", what)),
    };
    parse_json(&text, false).map_err(|err| match err {
        ParseError::Recursion => Fail::diagnostic("RecursionError", what),
        _ => Fail::diagnostic("JSONDecodeError", what),
    })
}

fn sample_record(parsed: Json, id: i64, recorded: Json) -> Result<Json, Fail> {
    // `dict(json.loads(payload), sample_id=id, recorded_at=ts)`.
    let mut pairs = match parsed {
        Json::Object(pairs) => pairs,
        Json::Array(items) => dict_from_sequence(items)?,
        Json::String(text) if text.is_empty() => Vec::new(),
        Json::String(_) => return Err(Fail::value("payload")),
        _ => return Err(Fail::diagnostic("TypeError", "payload")),
    };
    upsert(&mut pairs, "sample_id", Json::Int(id));
    upsert(&mut pairs, "recorded_at", recorded);
    Ok(Json::Object(pairs))
}

fn dict_from_sequence(items: Vec<Json>) -> Result<Vec<(String, Json)>, Fail> {
    let mut pairs = Vec::new();
    for item in items {
        match item {
            Json::Array(pair) => {
                if pair.len() != 2 {
                    return Err(Fail::value("payload"));
                }
                let mut pair = pair.into_iter();
                let key = json_object_key(pair.next().expect("len checked"))?;
                let value = pair.next().expect("len checked");
                upsert(&mut pairs, &key, value);
            }
            Json::String(_) => return Err(Fail::value("payload")),
            _ => return Err(Fail::diagnostic("TypeError", "payload")),
        }
    }
    Ok(pairs)
}

fn json_object_key(value: Json) -> Result<String, Fail> {
    match value {
        Json::String(text) => Ok(text),
        Json::Int(number) => Ok(number.to_string()),
        Json::Bool(true) => Ok("true".into()),
        Json::Bool(false) => Ok("false".into()),
        Json::Null => Ok("null".into()),
        Json::Float(number) => format_float(number).map_err(|_| Fail::value("payload")),
        Json::BigInt(text) => Ok(text),
        Json::Array(_) | Json::Object(_) => Err(Fail::diagnostic("TypeError", "payload")),
    }
}

fn sql_to_json(value: ValueRef<'_>) -> Result<Json, Fail> {
    match value {
        ValueRef::Null => Ok(Json::Null),
        ValueRef::Integer(number) => Ok(Json::Int(number)),
        ValueRef::Real(number) => Ok(Json::Float(number)),
        ValueRef::Text(bytes) => {
            let text = std::str::from_utf8(bytes)
                .map_err(|_| Fail::diagnostic("UnicodeDecodeError", "utf-8"))?;
            Ok(Json::String(text.to_string()))
        }
        ValueRef::Blob(_) => Err(Fail::diagnostic("ValueError", "blob")),
    }
}

fn open_regular(opened: &Opened, name: &str) -> Result<Option<()>, Fail> {
    #[cfg(unix)]
    {
        open_regular_unix(opened.fd.raw(), name)
    }
    #[cfg(windows)]
    {
        open_regular_windows(&opened.directory, name)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (opened, name);
        Err(Fail::value("unsupported_platform"))
    }
}

#[cfg(unix)]
fn open_regular_unix(dir: libc::c_int, name: &str) -> Result<Option<()>, Fail> {
    let c_name = std::ffi::CString::new(name).map_err(|_| Fail::value("unsafe_state_file"))?;
    let flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK;
    let fd = unsafe { libc::openat(dir, c_name.as_ptr(), flags) };
    if fd < 0 {
        let err = io::Error::last_os_error();
        return match err.raw_os_error() {
            Some(libc::ENOENT) => Ok(None),
            Some(libc::ELOOP) => Err(Fail::value("unsafe_state_file")),
            _ => Err(io_fail(err)),
        };
    }
    let owned = OwnedFd(fd);
    let mut info: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(owned.raw(), &mut info) } != 0 {
        return Err(io_fail(io::Error::last_os_error()));
    }
    if !is_regular(info.st_mode) || info.st_nlink != 1 {
        return Err(Fail::value("unsafe_state_file"));
    }
    let me = unsafe { libc::getuid() };
    if info.st_uid != me || info.st_mode & 0o077 != 0 {
        return Err(Fail::value("state_file_must_be_owner_private"));
    }
    Ok(Some(()))
}

#[cfg(windows)]
fn open_regular_windows(dir: &Path, name: &str) -> Result<Option<()>, Fail> {
    if name
        != Path::new(name)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
    {
        return Err(Fail::value("unsafe_state_file"));
    }
    let path = dir.join(name);
    if windows_reparse(&path) {
        return Err(Fail::value("unsafe_state_file"));
    }
    match fs::metadata(&path) {
        Ok(meta) if meta.is_file() => Ok(Some(())),
        Ok(_) => Err(Fail::value("unsafe_state_file")),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(io_fail(err)),
    }
}

#[cfg(unix)]
fn database_uri(opened: &Opened) -> Result<String, Fail> {
    #[cfg(target_os = "linux")]
    {
        Ok(format!(
            "file:/proc/self/fd/{}/monitor.sqlite3?mode=ro",
            opened.fd.raw()
        ))
    }
    #[cfg(target_os = "macos")]
    {
        let path = vol_database_path(opened.fd.raw())?;
        Ok(format!("file:{path}?mode=ro"))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = opened;
        Err(Fail::value("unsupported_platform"))
    }
}

#[cfg(target_os = "macos")]
fn vol_database_path(fd: libc::c_int) -> Result<String, Fail> {
    let mut expected: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut expected) } != 0 {
        return Err(io_fail(io::Error::last_os_error()));
    }
    let directory = format!(
        "/.vol/{}/{}",
        expected.st_dev as u64, expected.st_ino as u64
    );
    let c_dir = std::ffi::CString::new(directory.clone())
        .map_err(|_| Fail::value("state_directory_identity_unavailable"))?;
    let mut actual: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::stat(c_dir.as_ptr(), &mut actual) } != 0
        || actual.st_dev != expected.st_dev
        || actual.st_ino != expected.st_ino
    {
        return Err(Fail::value("state_directory_identity_unavailable"));
    }
    Ok(format!("{directory}/monitor.sqlite3"))
}

#[cfg(windows)]
fn database_uri(opened: &Opened) -> Result<String, Fail> {
    let path = opened.directory.join("monitor.sqlite3");
    let text = path.to_string_lossy().replace('\\', "/");
    let bytes = text.as_bytes();
    let quoted = uri_quote(&text, b"/:");
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/' {
        Ok(format!("file:///{quoted}?mode=ro"))
    } else {
        Ok(format!("file:{quoted}?mode=ro"))
    }
}

#[cfg(windows)]
fn uri_quote(text: &str, safe: &[u8]) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        let plain = byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'.' | b'_' | b'~')
            || safe.contains(&byte);
        if plain {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(unix)]
fn is_regular(mode: libc::mode_t) -> bool {
    mode & libc::S_IFMT == libc::S_IFREG
}

fn io_fail(err: io::Error) -> Fail {
    Fail::diagnostic(io_class(&err), err.to_string())
}

fn sql_fail(err: rusqlite::Error) -> Fail {
    let text = err.to_string();
    let class = if text.to_ascii_lowercase().contains("not a database") {
        "DatabaseError"
    } else {
        "OperationalError"
    };
    Fail::diagnostic(class, text)
}

/// Directory plus exclusive `collector.lock`, held until drop.
///
/// The guard stays alive while SQLite uses the directory identity path.
pub struct CollectorGuard {
    #[cfg(unix)]
    dir: OwnedFd,
    #[cfg(unix)]
    _lock: OwnedFd,
    #[cfg(windows)]
    directory: PathBuf,
    #[cfg(windows)]
    _lock: fs::File,
}

impl CollectorGuard {
    pub fn acquire(path: &Path) -> Result<Self, Fail> {
        #[cfg(unix)]
        {
            let Some(dir) = open_dir_fd(path, true)? else {
                return Err(io_fail(io::Error::new(
                    io::ErrorKind::NotFound,
                    "state directory",
                )));
            };
            let lock = lock_collector(dir.raw())?;
            let guard = Self { dir, _lock: lock };
            guard.prepare_database()?;
            Ok(guard)
        }
        #[cfg(windows)]
        {
            let Some(opened) = open_windows_at(path, true)? else {
                return Err(io_fail(io::Error::new(
                    io::ErrorKind::NotFound,
                    "state directory",
                )));
            };
            let lock = lock_collector_windows(&opened.directory)?;
            let guard = Self {
                directory: opened.directory,
                _lock: lock,
            };
            guard.prepare_database()?;
            Ok(guard)
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = path;
            Err(Fail::value("unsupported_platform"))
        }
    }

    pub fn database_path(&self) -> Result<PathBuf, Fail> {
        #[cfg(unix)]
        {
            database_file_unix(self.dir.raw())
        }
        #[cfg(windows)]
        {
            Ok(self.directory.join("monitor.sqlite3"))
        }
        #[cfg(not(any(unix, windows)))]
        {
            Err(Fail::value("unsupported_platform"))
        }
    }

    fn prepare_database(&self) -> Result<(), Fail> {
        #[cfg(unix)]
        let opened = Opened {
            fd: OwnedFd(dup_fd(self.dir.raw())?),
        };
        #[cfg(windows)]
        let opened = Opened {
            directory: self.directory.clone(),
        };
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let _ = open_regular(&opened, &format!("monitor.sqlite3{suffix}"))?;
        }
        #[cfg(unix)]
        {
            touch_regular(self.dir.raw(), "monitor.sqlite3")?;
        }
        #[cfg(windows)]
        {
            touch_regular_windows(&self.directory, "monitor.sqlite3")?;
        }
        Ok(())
    }
}

#[cfg(unix)]
fn dup_fd(fd: libc::c_int) -> Result<libc::c_int, Fail> {
    let duped = unsafe { libc::dup(fd) };
    if duped < 0 {
        return Err(io_fail(io::Error::last_os_error()));
    }
    Ok(duped)
}

#[cfg(unix)]
fn database_file_unix(fd: libc::c_int) -> Result<PathBuf, Fail> {
    #[cfg(target_os = "linux")]
    {
        Ok(PathBuf::from(format!("/proc/self/fd/{fd}/monitor.sqlite3")))
    }
    #[cfg(target_os = "macos")]
    {
        Ok(PathBuf::from(vol_database_path(fd)?))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = fd;
        Err(Fail::value("unsupported_platform"))
    }
}

#[cfg(unix)]
fn lock_collector(dir: libc::c_int) -> Result<OwnedFd, Fail> {
    let fd = create_checked(dir, "collector.lock")?;
    let rc = unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) };
    if rc != 0 {
        let err = io::Error::last_os_error();
        let _ = unsafe { libc::close(fd) };
        let blocked = err.raw_os_error() == Some(libc::EAGAIN)
            || err.raw_os_error() == Some(libc::EWOULDBLOCK);
        return Err(if blocked {
            Fail::diagnostic("RuntimeError", "collector_already_running")
        } else {
            io_fail(err)
        });
    }
    Ok(OwnedFd(fd))
}

#[cfg(unix)]
fn touch_regular(dir: libc::c_int, name: &str) -> Result<(), Fail> {
    let fd = create_checked(dir, name)?;
    unsafe { libc::close(fd) };
    Ok(())
}

#[cfg(unix)]
fn create_checked(dir: libc::c_int, name: &str) -> Result<libc::c_int, Fail> {
    let c_name = std::ffi::CString::new(name).map_err(|_| Fail::value("unsafe_state_file"))?;
    let flags =
        libc::O_RDWR | libc::O_CREAT | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK;
    let fd = unsafe { libc::openat(dir, c_name.as_ptr(), flags, 0o600) };
    if fd < 0 {
        let err = io::Error::last_os_error();
        return Err(match err.raw_os_error() {
            Some(libc::ELOOP) => Fail::value("unsafe_state_file"),
            _ => io_fail(err),
        });
    }
    let mut info: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut info) } != 0 {
        let err = io_fail(io::Error::last_os_error());
        let _ = unsafe { libc::close(fd) };
        return Err(err);
    }
    let me = unsafe { libc::getuid() };
    if !is_regular(info.st_mode) || info.st_nlink != 1 {
        let _ = unsafe { libc::close(fd) };
        return Err(Fail::value("unsafe_state_file"));
    }
    if info.st_uid != me || info.st_mode & 0o077 != 0 {
        let _ = unsafe { libc::close(fd) };
        return Err(Fail::value("state_file_must_be_owner_private"));
    }
    Ok(fd)
}

#[cfg(windows)]
fn lock_collector_windows(dir: &Path) -> Result<fs::File, Fail> {
    let path = dir.join("collector.lock");
    if windows_reparse(&path) {
        return Err(Fail::value("unsafe_state_file"));
    }
    let mut file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(io_fail)?;
    use std::io::Write;
    if file.metadata().map_err(io_fail)?.len() < 1 {
        file.write_all(&[0]).map_err(io_fail)?;
    }
    use std::os::windows::io::AsRawHandle;
    let handle = file.as_raw_handle();
    let locked = unsafe { LockFile(handle, 0, 0, 1, 0) };
    if locked == 0 {
        let code = unsafe { GetLastError() };
        if code == 32 || code == 33 {
            return Err(Fail::diagnostic(
                "RuntimeError",
                "collector_already_running",
            ));
        }
        return Err(io_fail(io::Error::from_raw_os_error(code as i32)));
    }
    Ok(file)
}

#[cfg(windows)]
fn touch_regular_windows(dir: &Path, name: &str) -> Result<(), Fail> {
    if name
        != Path::new(name)
            .file_name()
            .and_then(|item| item.to_str())
            .unwrap_or("")
    {
        return Err(Fail::value("unsafe_state_file"));
    }
    let path = dir.join(name);
    if windows_reparse(&path) {
        return Err(Fail::value("unsafe_state_file"));
    }
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(io_fail)?;
    if windows_reparse(&path) || !path.is_file() {
        return Err(Fail::value("unsafe_state_file"));
    }
    Ok(())
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn LockFile(
        file: std::os::windows::io::RawHandle,
        offset_low: u32,
        offset_high: u32,
        length_low: u32,
        length_high: u32,
    ) -> i32;
    fn GetLastError() -> u32;
}

#[cfg(test)]
mod tests {
    use super::{read_snapshot, synthetic_snapshot};
    use crate::jsonutil::dumps;
    use std::fs;
    use std::path::Path;

    const FROZEN: f64 = 1700000000.1234567;

    fn golden(platform: &str, name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("testdata/golden")
            .join(platform)
            .join(name);
        fs::read_to_string(path).unwrap().replace('\r', "")
    }

    #[test]
    fn dry_run_matches_the_frozen_golden_on_every_platform() {
        for platform in ["linux", "macos", "windows"] {
            let json = synthetic_snapshot(FROZEN, platform).unwrap();
            let text = format!("{}\n", dumps(&json, Some(2)).unwrap());
            assert_eq!(
                text,
                golden(platform, "monitor-status-dry-run.json"),
                "{platform}"
            );
        }
    }

    #[test]
    fn parallel_private_directories_never_share_a_name() {
        let start = std::sync::Barrier::new(8);
        let results: Vec<_> = std::thread::scope(|scope| {
            let create = || {
                let one = |_| {
                    start.wait();
                    super::private_temp()
                };
                (0..50).map(one).collect::<Vec<_>>()
            };
            let workers: Vec<_> = (0..8).map(|_| scope.spawn(create)).collect();
            workers
                .into_iter()
                .flat_map(|worker| worker.join().unwrap())
                .collect()
        });
        let unique: std::collections::HashSet<_> = results.iter().flatten().collect();
        let created = results.iter().filter(|result| result.is_ok()).count();
        for path in &unique {
            fs::remove_dir(path).unwrap();
        }
        assert_eq!(
            unique.len(),
            created,
            "directories must be independently owned"
        );
        let failed = results.iter().filter(|result| result.is_err()).count();
        assert_eq!(failed, 0, "of {} directories", results.len());
    }

    #[test]
    fn missing_state_dir_is_the_no_data_snapshot() {
        let parent = super::private_temp().unwrap();
        let missing = parent.join("absent");
        let json = read_snapshot(&missing, FROZEN, FROZEN).unwrap();
        let text = format!("{}\n", dumps(&json, Some(2)).unwrap());
        for platform in ["linux", "macos", "windows"] {
            assert_eq!(
                text,
                golden(platform, "monitor-status-nodata.json"),
                "{platform}"
            );
            assert_eq!(
                text,
                golden(platform, "machine-status-nodata.json"),
                "{platform}"
            );
        }
        let _ = fs::remove_dir_all(&parent);
    }

    #[cfg(unix)]
    #[test]
    fn group_writable_state_dir_is_rejected() {
        use crate::output::Fail;
        use std::os::unix::fs::PermissionsExt;
        let dir = super::private_temp().unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        let err = read_snapshot(&dir, FROZEN, FROZEN).unwrap_err();
        match err {
            Fail::Diagnostic { class, detail } => {
                assert_eq!(class, "ValueError");
                assert_eq!(detail, "state_directory_must_be_owner_private");
            }
            other => panic!("{other:?}"),
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn python_written_database_matches_the_host_golden() {
        let dir = super::private_temp().unwrap();
        let platform = match std::env::consts::OS {
            "linux" => "linux",
            "macos" => "macos",
            "windows" => "windows",
            _ => "unsupported",
        };
        let script = r#"
import sys
sys.path.insert(0, sys.argv[1])
import nmd_monitor
state, platform = sys.argv[2], sys.argv[3]
T = 1700000000.1234567
store = nmd_monitor.Store(state, {})
try:
    store.setmeta("data_origin", "demo")
    for offset in (60, 30, 0):
        at = T - offset
        store.record([dict(id="demo-http", type="http", path="system", status="failure",
                           error="synthetic_timeout", timings={}, observed_at=at, synthetic=True)], now=at)
    store.record([dict(id="local", type="passive", path="local", platform=platform,
                        status="unknown", error="synthetic_demo", interfaces=["demo0"],
                        interface_states={"demo0": "unknown"}, services={},
                        service_observation_error="synthetic_demo", timings={},
                        observed_at=T, synthetic=True)], now=T)
finally:
    store.close()
"#;
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        let output = python_cmd()
            .arg("-c")
            .arg(script)
            .arg(scripts)
            .arg(&dir)
            .arg(platform)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let json = read_snapshot(&dir, FROZEN, FROZEN).unwrap();
        let text = format!("{}\n", dumps(&json, Some(2)).unwrap());
        assert_eq!(text, golden(platform, "monitor-status-dry-run.json"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_database_matches_python_read_snapshot() {
        use crate::output::Fail;
        let root = super::private_temp().unwrap();
        let script = r#"
import json, os, sqlite3, time, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import nmd_monitor
root = Path(sys.argv[2])
time.time = lambda: 1700000000.1234567

def prepare(name, mutate):
    state = root / name
    state.mkdir()
    os.chmod(state, 0o700)
    store = nmd_monitor.Store(state, {"interval_seconds": 30})
    store.setmeta("interval_seconds", 30)
    store.record([{"id":"a","type":"dns","path":"system","status":"ok","target":"example.com","observed_at":1}], now=1)
    store.close()
    db = sqlite3.connect(state / "monitor.sqlite3")
    mutate(db)
    db.commit()
    db.close()
    try:
        snap = nmd_monitor.read_snapshot(state, limit=100)
    except Exception as exc:
        print(f"{name}\t{type(exc).__name__}")
        return
    text = json.dumps(snap, ensure_ascii=False, indent=2, allow_nan=False) + "\n"
    (root / f"{name}.expected").write_bytes(text.encode())
    print(f"{name}\tOK")

prepare("cycle-true", lambda db: db.execute("UPDATE metadata SET value='true' WHERE key='expected_cycle_seconds'"))
prepare("last-string", lambda db: db.execute("UPDATE metadata SET value='\"abc\"' WHERE key='last_sample_at'"))
prepare("last-array", lambda db: db.execute("UPDATE metadata SET value='[1]' WHERE key='last_sample_at'"))
prepare("last-bool", lambda db: db.execute("UPDATE metadata SET value='true' WHERE key='last_sample_at'"))
prepare("sample-array", lambda db: db.execute("UPDATE samples SET payload='[]'"))
prepare("sample-num", lambda db: db.execute("UPDATE samples SET payload='1'"))
prepare("sample-str", lambda db: db.execute("UPDATE samples SET payload='\"x\"'"))
prepare("sample-blob", lambda db: db.execute("UPDATE samples SET payload=?", (b'{"id":"z"}',)))
prepare("sample-blob-bad", lambda db: db.execute("UPDATE samples SET payload=?", (b'\xff\xfe',)))
"#;
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        let output = python_cmd()
            .arg("-c")
            .arg(script)
            .arg(scripts)
            .arg(&root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        for line in String::from_utf8(output.stdout).unwrap().lines() {
            let (name, result) = line.split_once('\t').unwrap();
            let state = root.join(name);
            match result {
                "OK" => {
                    let json = super::read_snapshot(&state, FROZEN, FROZEN).unwrap();
                    let text = format!("{}\n", dumps(&json, Some(2)).unwrap());
                    let expected =
                        fs::read_to_string(root.join(format!("{name}.expected"))).unwrap();
                    assert_eq!(text, expected.replace('\r', ""), "{name}");
                }
                class => {
                    let err = super::read_snapshot(&state, FROZEN, FROZEN).unwrap_err();
                    match err {
                        Fail::Diagnostic { class: got, .. } => assert_eq!(got, class, "{name}"),
                        other => panic!("{name}: {other:?}"),
                    }
                }
            }
        }
        let _ = fs::remove_dir_all(&root);
    }

    fn python_cmd() -> std::process::Command {
        for name in ["python3", "python"] {
            if let Ok(output) = std::process::Command::new(name).arg("--version").output() {
                if output.status.success() {
                    return std::process::Command::new(name);
                }
            }
        }
        panic!("python is required");
    }
}

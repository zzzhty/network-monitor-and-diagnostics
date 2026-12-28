//! Native monitor sampling and SQLite storage.

use crate::capabilities::host_platform;
use crate::configcheck::{self, tcp_endpoint};
use crate::jsonutil::{dumps, object_get, parse_json, sort_keys, Json};
use crate::localobs::{self, LocalObs};
use crate::output::Fail;
use crate::runner;
use crate::snapshot::{self, CollectorGuard};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS samples(id INTEGER PRIMARY KEY,ts REAL,payload TEXT);
CREATE INDEX IF NOT EXISTS samples_ts ON samples(ts);
CREATE TABLE IF NOT EXISTS incidents(id INTEGER PRIMARY KEY,probe TEXT,first_failure REAL,confirmed_at REAL,last_success REAL,recovery_first REAL,recovered_at REAL,end_reason TEXT);
CREATE TABLE IF NOT EXISTS gaps(id INTEGER PRIMARY KEY,start REAL,end REAL,reason TEXT);
CREATE TABLE IF NOT EXISTS auto_events(id INTEGER PRIMARY KEY,ts REAL,kind TEXT,detail TEXT);
CREATE TABLE IF NOT EXISTS metadata(key TEXT PRIMARY KEY,value TEXT);
";

#[derive(Clone, Default)]
struct ProbeState {
    fail: i64,
    success: i64,
    last_success: Option<f64>,
    first: Option<f64>,
    incident: Option<i64>,
    recovery: Option<f64>,
    last_observed: Option<f64>,
}

pub struct Store {
    conn: Connection,
    _guard: CollectorGuard,
    config: Json,
    states: HashMap<String, ProbeState>,
    #[cfg(target_os = "macos")]
    pending_macos_events_error: Option<Json>,
}

impl Drop for Store {
    fn drop(&mut self) {
        if !self.conn.is_autocommit() {
            let _ = self.conn.execute_batch("COMMIT");
        }
    }
}

impl Store {
    pub fn open(state_dir: &Path, config: &Json) -> Result<Self, Fail> {
        let config = configcheck::normalize(config)?;
        let guard = CollectorGuard::acquire(state_dir)?;
        let path = guard.database_path()?;
        let conn = Connection::open(path).map_err(sql_fail)?;
        conn.execute_batch("PRAGMA journal_mode=DELETE")
            .map_err(sql_fail)?;
        conn.execute_batch(SCHEMA).map_err(sql_fail)?;
        let mut store = Self {
            conn,
            _guard: guard,
            config,
            states: HashMap::new(),
            #[cfg(target_os = "macos")]
            pending_macos_events_error: None,
        };
        store.begin()?;
        if let Some(previous) = store.meta("last_sample_at")? {
            if let Some(start) = as_f64(&previous) {
                store.gap(start, snapshot::now_unix(), "collector_restart")?;
            }
        }
        store.setmeta("schema_version", &Json::Int(1))?;
        // Subscription state belongs to this collector session only.
        #[cfg(target_os = "macos")]
        store
            .conn
            .execute(
                "DELETE FROM metadata WHERE key IN ('macos_events','macos_events_error')",
                [],
            )
            .map_err(sql_fail)?;
        store.commit()?;
        Ok(store)
    }

    pub fn record(&mut self, results: &[Json], now: Option<f64>) -> Result<(), Fail> {
        let explicit = now.is_some();
        let cycle_end = now.unwrap_or_else(snapshot::now_unix);
        self.begin()?;
        for result in results {
            let observed = object_get(result, "observed_at")
                .and_then(as_f64)
                .unwrap_or(cycle_end);
            let stamp = if explicit { cycle_end } else { observed };
            let payload = dumps(result, None).map_err(|()| Fail::value("invalid_json"))?;
            self.conn
                .execute(
                    "INSERT INTO samples(ts,payload) VALUES(?1,?2)",
                    params![stamp, payload],
                )
                .map_err(sql_fail)?;
            let kind = object_get(result, "type")
                .and_then(Json::as_str)
                .unwrap_or("");
            if kind == "passive" {
                continue;
            }
            let key = object_get(result, "id")
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_string();
            let status = object_get(result, "status")
                .and_then(Json::as_str)
                .unwrap_or("");
            let mut state = self.states.get(&key).cloned().unwrap_or_default();
            if status != "success" && status != "failure" {
                if let Some(incident) = state.incident {
                    self.conn
                        .execute(
                            "UPDATE incidents SET end_reason='observation_gap' WHERE id=?1",
                            params![incident],
                        )
                        .map_err(sql_fail)?;
                    let start = state.last_observed.unwrap_or(stamp);
                    self.conn
                        .execute(
                            "INSERT INTO gaps(start,end,reason) VALUES(?1,?2,?3)",
                            params![start, stamp, format!("probe_unknown:{key}")],
                        )
                        .map_err(sql_fail)?;
                }
                state.incident = None;
                state.last_success = None;
                state.fail = 0;
                state.success = 0;
                state.first = None;
                state.recovery = None;
                self.states.insert(key, state);
                continue;
            }
            state.last_observed = Some(stamp);
            if status == "failure" {
                state.success = 0;
                state.recovery = None;
                if state.fail == 0 {
                    state.first = Some(stamp);
                }
                state.fail += 1;
                if state.fail >= 3 && state.incident.is_none() {
                    self.conn
                        .execute(
                            "INSERT INTO incidents(probe,first_failure,confirmed_at,last_success) VALUES(?1,?2,?3,?4)",
                            params![key, state.first.unwrap_or(stamp), stamp, state.last_success],
                        )
                        .map_err(sql_fail)?;
                    state.incident = Some(self.conn.last_insert_rowid());
                }
            } else {
                state.fail = 0;
                state.first = None;
                state.last_success = Some(stamp);
                if state.success == 0 {
                    state.recovery = Some(stamp);
                }
                state.success += 1;
                if state.incident.is_some() && state.success >= 2 {
                    let incident = state.incident.unwrap_or(0);
                    self.conn
                        .execute(
                            "UPDATE incidents SET recovery_first=?1,recovered_at=?2,end_reason='recovered' WHERE id=?3",
                            params![state.recovery.unwrap_or(stamp), stamp, incident],
                        )
                        .map_err(sql_fail)?;
                    state.incident = None;
                }
            }
            self.states.insert(key, state);
        }
        self.setmeta("last_sample_at", &Json::Float(cycle_end))?;
        let interval = object_get(&self.config, "interval_seconds")
            .cloned()
            .unwrap_or(Json::Int(30));
        self.setmeta("interval_seconds", &interval)?;
        self.setmeta("expected_cycle_seconds", &expected_cycle(&self.config))?;
        let hours = object_get(&self.config, "retention_hours")
            .and_then(as_f64)
            .unwrap_or(168.0);
        let cutoff = cycle_end - hours * 3600.0;
        let keep = match object_get(&self.config, "max_samples") {
            Some(Json::Int(value)) => *value,
            _ => 100_000,
        };
        let maximum: i64 = self
            .conn
            .query_row("SELECT COALESCE(MAX(id),0) FROM auto_events", [], |row| {
                row.get(0)
            })
            .map_err(sql_fail)?;
        let current = self.meta_i64("auto_event_id")?;
        self.setmeta("auto_event_id", &Json::Int(current.max(maximum)))?;
        let boundary: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM samples ORDER BY id DESC LIMIT 1 OFFSET ?1",
                params![keep - 1],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql_fail)?;
        self.conn
            .execute(
                "DELETE FROM samples WHERE ts < ?1 OR id < ?2",
                params![cutoff, boundary],
            )
            .map_err(sql_fail)?;
        self.conn
            .execute(
                "DELETE FROM auto_events WHERE ts < ?1 OR id NOT IN (SELECT id FROM auto_events ORDER BY id DESC LIMIT ?2)",
                params![cutoff, keep],
            )
            .map_err(sql_fail)?;
        self.conn
            .execute(
                "DELETE FROM incidents WHERE end_reason IS NOT NULL AND (confirmed_at < ?1 OR id NOT IN (SELECT id FROM incidents ORDER BY id DESC LIMIT ?2))",
                params![cutoff, keep],
            )
            .map_err(sql_fail)?;
        self.conn
            .execute(
                "DELETE FROM gaps WHERE (end < ?1 OR id NOT IN (SELECT id FROM gaps ORDER BY id DESC LIMIT ?2))",
                params![cutoff, keep],
            )
            .map_err(sql_fail)?;
        self.commit()?;
        // A transient lock may have prevented even the diagnostic write.
        // Retry only after the next sample commits, outside its transaction.
        #[cfg(target_os = "macos")]
        if self.pending_macos_events_error.is_some() {
            self.without_hint_busy_wait(Self::flush_macos_events_error)?;
        }
        Ok(())
    }

    pub fn close(self) -> Result<(), Fail> {
        Ok(())
    }

    fn begin(&self) -> Result<(), Fail> {
        if self.conn.is_autocommit() {
            self.conn.execute_batch("BEGIN").map_err(sql_fail)?;
        }
        Ok(())
    }

    fn commit(&self) -> Result<(), Fail> {
        if !self.conn.is_autocommit() {
            self.conn.execute_batch("COMMIT").map_err(sql_fail)?;
        }
        Ok(())
    }

    fn meta(&self, key: &str) -> Result<Option<Json>, Fail> {
        let row: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM metadata WHERE key=?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql_fail)?;
        match row {
            Some(text) => {
                Ok(Some(parse_json(&text, false).map_err(|_| {
                    Fail::diagnostic("JSONDecodeError", "json")
                })?))
            }
            None => Ok(None),
        }
    }

    fn meta_i64(&self, key: &str) -> Result<i64, Fail> {
        Ok(self
            .meta(key)?
            .and_then(|value| match value {
                Json::Int(number) => Some(number),
                Json::Float(number) if number.is_finite() => Some(number as i64),
                Json::Bool(true) => Some(1),
                _ => None,
            })
            .unwrap_or(0))
    }

    #[cfg(target_os = "macos")]
    fn wait_for_events(
        &mut self,
        events: &crate::macos::events::Events,
        delay: f64,
        stop: &AtomicBool,
    ) -> Result<(), Fail> {
        events.wait(delay, stop, |report| {
            self.without_hint_busy_wait(|store| store.persist_macos_events(&report))
        })
    }

    #[cfg(target_os = "macos")]
    fn without_hint_busy_wait(&mut self, write: impl FnOnce(&mut Self)) -> Result<(), Fail> {
        // Only optional writes use a no-wait policy. Preserve the configured
        // timeout for sample writes and all other database operations.
        let timeout: u64 = self
            .conn
            .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
            .map_err(sql_fail)?;
        self.conn.busy_timeout(Duration::ZERO).map_err(sql_fail)?;
        write(self);
        self.conn
            .busy_timeout(Duration::from_millis(timeout))
            .map_err(sql_fail)
    }

    #[cfg(target_os = "macos")]
    fn persist_macos_events(&mut self, report: &Json) {
        // Publish the new hint and clear its previous error atomically.
        let result = (|| {
            let tx = self.conn.unchecked_transaction().map_err(sql_fail)?;
            self.setmeta("macos_events", report)?;
            tx.execute("DELETE FROM metadata WHERE key='macos_events_error'", [])
                .map_err(sql_fail)?;
            tx.commit().map_err(sql_fail)
        })();
        match result {
            Ok(()) => self.pending_macos_events_error = None,
            Err(err) => {
                let (class, detail) = fail_parts(&err);
                self.pending_macos_events_error = Some(Json::object([
                    ("failed_at", Json::Float(snapshot::now_unix())),
                    ("error", Json::String(class.into())),
                    ("detail", Json::String(detail.into())),
                ]));
                // The same SQLite lock can prevent the error marker too.
                // Keep the diagnostic in memory and report the failure without
                // printing potentially sensitive SQLite detail to stderr.
                let _ =
                    crate::output::write_stderr("WARNING: macOS event hint persistence failed\n");
                self.flush_macos_events_error();
            }
        }
    }

    #[cfg(target_os = "macos")]
    fn flush_macos_events_error(&mut self) {
        if let Some(payload) = &self.pending_macos_events_error {
            if self.setmeta("macos_events_error", payload).is_ok() {
                self.pending_macos_events_error = None;
            }
        }
    }

    fn setmeta(&self, key: &str, value: &Json) -> Result<(), Fail> {
        let text = dumps(value, None).map_err(|()| Fail::value("invalid_json"))?;
        self.conn
            .execute(
                "INSERT OR REPLACE INTO metadata VALUES(?1,?2)",
                params![key, text],
            )
            .map_err(sql_fail)?;
        Ok(())
    }

    fn gap(&mut self, start: f64, end: f64, reason: &str) -> Result<(), Fail> {
        self.conn
            .execute(
                "INSERT INTO gaps(start,end,reason) VALUES(?1,?2,?3)",
                params![start, end, reason],
            )
            .map_err(sql_fail)?;
        self.conn
            .execute(
                "UPDATE incidents SET end_reason='observation_gap' WHERE recovered_at IS NULL AND end_reason IS NULL",
                [],
            )
            .map_err(sql_fail)?;
        self.states.clear();
        Ok(())
    }

    fn auto_event(&mut self, kind: &str, detail: &Json) -> Result<(), Fail> {
        let now = snapshot::now_unix();
        if kind == "controller_unreachable" || kind == "auto_error" {
            if let Some(previous) = self.meta("auto_fault")? {
                let same = object_get(&previous, "kind").and_then(Json::as_str) == Some(kind)
                    && object_get(&previous, "detail").is_some_and(|item| json_same(item, detail));
                let ts = object_get(&previous, "ts").and_then(as_f64);
                if same {
                    if let Some(ts) = ts {
                        let age = now - ts;
                        if (0.0..300.0).contains(&age) {
                            return Ok(());
                        }
                    }
                }
            }
            self.setmeta(
                "auto_fault",
                &Json::object([
                    ("kind", Json::String(kind.into())),
                    ("detail", detail.clone()),
                    ("ts", Json::Float(now)),
                ]),
            )?;
        }
        let maximum: i64 = self
            .conn
            .query_row("SELECT COALESCE(MAX(id),0) FROM auto_events", [], |row| {
                row.get(0)
            })
            .map_err(sql_fail)?;
        let event_id = self.meta_i64("auto_event_id")?.max(maximum) + 1;
        let detail_json =
            dumps(&sort_keys(detail), None).map_err(|()| Fail::value("invalid_json"))?;
        self.conn
            .execute(
                "INSERT INTO auto_events(id,ts,kind,detail) VALUES(?1,?2,?3,?4)",
                params![event_id, now, kind, detail_json],
            )
            .map_err(sql_fail)?;
        self.setmeta("auto_event_id", &Json::Int(event_id))?;
        Ok(())
    }

    fn auto_cycle(&mut self, sources_dir: &Path, scripts: &Path) -> Result<(), Fail> {
        let started = Instant::now();
        let runtime = self
            .meta("auto_runtime")?
            .unwrap_or(Json::Object(Vec::new()));
        let result = crate::egress::evaluate(sources_dir, scripts, &runtime);
        for (kind, detail) in &result.events {
            self.auto_event(kind, detail)?;
        }
        let Some(runtime) = result.runtime else {
            return self.commit();
        };
        if !result
            .events
            .iter()
            .any(|(kind, _)| matches!(*kind, "controller_unreachable" | "auto_error"))
        {
            self.setmeta("auto_fault", &Json::Null)?;
        }
        self.setmeta("auto_runtime", &runtime)?;
        if json_truthy(&runtime) {
            let elapsed = started.elapsed().as_secs_f64();
            let probes = fail_count(&runtime);
            let interval = object_get(&self.config, "interval_seconds")
                .and_then(as_f64)
                .unwrap_or(30.0);
            let first = interval + elapsed + 2.0 * probes as f64;
            let current = self
                .meta("expected_cycle_seconds")?
                .filter(json_truthy)
                .unwrap_or(Json::Int(0));
            self.setmeta("expected_cycle_seconds", &py_max_float(&current, first))?;
        }
        self.commit()
    }
}

pub fn collect(
    config: &Json,
    state_dir: &Path,
    once: bool,
    sources_dir: Option<&Path>,
    scripts: &Path,
    stop: &AtomicBool,
) -> Result<(), Fail> {
    if sources_dir.is_some() && host_platform() != "linux" {
        return Err(Fail::value("egress_control_unsupported_platform"));
    }
    let config = configcheck::normalize(config)?;
    let mut store = Store::open(state_dir, &config)?;
    #[cfg(target_os = "macos")]
    let events = crate::macos::events::Events::start(&config, once);
    let mut previous_wall = None;
    let mut previous_mono: Option<Instant> = None;
    let mut previous_duration = 0.0;
    let result = (|| {
        loop {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            let wall = snapshot::now_unix();
            let mono = Instant::now();
            if let (Some(prev_wall), Some(prev_mono)) = (previous_wall, previous_mono) {
                let elapsed = mono.duration_since(prev_mono).as_secs_f64();
                let delta: f64 = wall - prev_wall;
                let interval = object_get(&config, "interval_seconds")
                    .and_then(as_f64)
                    .unwrap_or(30.0);
                let limit = interval.max(previous_duration) + 2.0_f64.max(interval);
                if elapsed > limit || (delta - elapsed).abs() > 2.0 {
                    store.gap(prev_wall, wall, "sleep_or_clock_jump")?;
                }
            }
            let results = sample_probe(&config, stop)?;
            store.record(&results, None)?;
            if let Some(dir) = sources_dir {
                store.auto_cycle(dir, scripts)?;
            }
            previous_wall = Some(wall);
            previous_mono = Some(mono);
            if once || stop.load(Ordering::SeqCst) {
                break;
            }
            previous_duration = mono.elapsed().as_secs_f64();
            let interval = object_get(&config, "interval_seconds")
                .and_then(as_f64)
                .unwrap_or(30.0);
            let delay = interval - previous_duration;
            #[cfg(target_os = "macos")]
            if let Some(events) = &events {
                // Optional native hints stay off the scheduled sampling path.
                store.wait_for_events(events, delay, stop)?;
                continue;
            }
            sleep_until(delay, stop);
        }
        Ok(())
    })();
    store.close()?;
    result
}

fn sleep_until(delay: f64, stop: &AtomicBool) {
    let end = Instant::now() + Duration::from_secs_f64(delay.max(0.0));
    while Instant::now() < end {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

fn sample_probe(config: &Json, stop: &AtomicBool) -> Result<Vec<Json>, Fail> {
    let now = snapshot::now_unix();
    let local = localobs::sample_local();
    let settings = object_get(config, "macos_readonly")
        .cloned()
        .unwrap_or(Json::Null);
    let report = localobs::macos_report(host_platform(), &settings);
    let mut results = vec![local_json(now, local, report)];
    let probes = object_get(config, "probes")
        .and_then(Json::as_array)
        .map(|items| items.to_vec())
        .unwrap_or_default();
    for probe in probes {
        results.push(one_probe(config, &probe, stop)?);
    }
    Ok(results)
}

fn local_json(now: f64, local: LocalObs, report: Json) -> Json {
    Json::object([
        ("id", Json::String("local".into())),
        ("type", Json::String("passive".into())),
        ("path", Json::String("local".into())),
        ("status", Json::String(local.status)),
        ("error", local.error),
        ("timings", Json::Object(Vec::new())),
        ("observed_at", Json::Float(now)),
        ("platform", Json::String(local.platform)),
        ("interfaces", local.interfaces),
        ("interface_states", local.interface_states),
        (
            "interface_observation_error",
            local.interface_observation_error,
        ),
        ("route_fingerprint", local.route_fingerprint),
        ("ipv4_default_routes", local.ipv4_default_routes),
        ("route_observation_error", local.route_observation_error),
        ("services", local.services),
        ("service_observation_error", local.service_observation_error),
        ("macos_readonly", report),
    ])
}

fn one_probe(config: &Json, probe: &Json, stop: &AtomicBool) -> Result<Json, Fail> {
    let id = object_get(probe, "id").and_then(Json::as_str).unwrap_or("");
    let kind = object_get(probe, "type")
        .and_then(Json::as_str)
        .unwrap_or("");
    let path = object_get(probe, "path")
        .and_then(Json::as_str)
        .unwrap_or("system");
    let started = snapshot::now_unix();
    if stop.load(Ordering::SeqCst) {
        return Ok(probe_json(
            id,
            kind,
            path,
            "skipped",
            Json::String("collector_stopping".into()),
            Json::Object(Vec::new()),
            started,
            None,
        ));
    }
    let enabled = !matches!(object_get(probe, "enabled"), Some(Json::Bool(false)));
    if !enabled {
        return Ok(probe_json(
            id,
            kind,
            path,
            "skipped",
            Json::String("disabled".into()),
            Json::Object(Vec::new()),
            started,
            None,
        ));
    }
    let timeout = object_get(config, "timeout_seconds")
        .cloned()
        .unwrap_or(Json::Int(5));
    let timeout_text = number_text(&timeout);
    let timeout_seconds = as_f64(&timeout).unwrap_or(5.0);
    let argv = probe_argv(probe, kind, &timeout_text)?;
    if argv.first().is_some_and(|program| program.is_empty()) {
        return Ok(probe_json(
            id,
            kind,
            path,
            "unknown",
            Json::String("tool_missing".into()),
            Json::Object(Vec::new()),
            snapshot::now_unix(),
            None,
        ));
    }
    let captured = runner::run(&argv, timeout_seconds + 0.5);
    let observed = snapshot::now_unix();
    let mut status = "unknown";
    let mut error = Json::Null;
    let mut timings = Json::Object(Vec::new());
    let mut http_status = None;
    if let Some(problem) = captured.error {
        status = if problem == "timeout" {
            "failure"
        } else {
            "unknown"
        };
        error = Json::String(problem.into());
    } else if captured.code != Some(0) {
        status = "failure";
        error = Json::String(probe_error(captured.code.unwrap_or(-1)).into());
    } else if kind == "http" {
        decode_http(
            &captured.output,
            &mut status,
            &mut error,
            &mut timings,
            &mut http_status,
        );
    } else {
        decode_socket(&captured.output, &mut status, &mut error, &mut timings);
    }
    Ok(probe_json(
        id,
        kind,
        path,
        status,
        error,
        timings,
        observed,
        http_status,
    ))
}

#[allow(clippy::too_many_arguments)]
fn probe_json(
    id: &str,
    kind: &str,
    path: &str,
    status: &str,
    error: Json,
    timings: Json,
    observed: f64,
    http_status: Option<i64>,
) -> Json {
    let mut pairs = vec![
        ("id".into(), Json::String(id.into())),
        ("type".into(), Json::String(kind.into())),
        ("path".into(), Json::String(path.into())),
        ("status".into(), Json::String(status.into())),
        ("error".into(), error),
        ("timings".into(), timings),
        ("observed_at".into(), Json::Float(observed)),
    ];
    if let Some(code) = http_status {
        pairs.push(("http_status".into(), Json::Int(code)));
    }
    Json::Object(pairs)
}

fn decode_http(
    output: &str,
    status: &mut &str,
    error: &mut Json,
    timings: &mut Json,
    http_status: &mut Option<i64>,
) {
    let parts: Vec<&str> = output.split_whitespace().collect();
    let Ok(http) = parts.first().unwrap_or(&"").parse::<i64>() else {
        *status = "unknown";
        *error = Json::String("invalid_probe_output".into());
        *timings = Json::Object(Vec::new());
        return;
    };
    let mut numbers = Vec::new();
    for part in parts.iter().skip(1) {
        match part.parse::<f64>() {
            Ok(value) => numbers.push(value),
            Err(_) => {
                *status = "unknown";
                *error = Json::String("invalid_probe_output".into());
                *timings = Json::Object(Vec::new());
                return;
            }
        }
    }
    if parts.len() != 6 || !(100..=599).contains(&http) {
        *status = "unknown";
        *error = Json::String("invalid_probe_output".into());
        *timings = Json::Object(Vec::new());
        return;
    }
    let names = ["dns", "connect", "tls", "first_byte", "total"];
    *timings = Json::Object(
        names
            .iter()
            .zip(numbers.iter())
            .map(|(name, value)| ((*name).to_string(), Json::Float(*value)))
            .collect(),
    );
    *http_status = Some(http);
    if (200..400).contains(&http) {
        *status = "success";
        *error = Json::Null;
    } else {
        *status = "failure";
        *error = Json::String("http_status".into());
    }
    if numbers
        .iter()
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        *status = "unknown";
        *error = Json::String("invalid_probe_output".into());
        *timings = Json::Object(Vec::new());
    }
}

fn decode_socket(output: &str, status: &mut &str, error: &mut Json, timings: &mut Json) {
    let Ok(value) = parse_json(output.trim(), false) else {
        *status = "unknown";
        *error = Json::String("invalid_probe_output".into());
        *timings = Json::Object(Vec::new());
        return;
    };
    let Some(pairs) = value.as_object() else {
        *status = "unknown";
        *error = Json::String("invalid_probe_output".into());
        *timings = Json::Object(Vec::new());
        return;
    };
    if pairs.iter().any(|(_, item)| !finite_number(item)) {
        *status = "unknown";
        *error = Json::String("invalid_probe_output".into());
        *timings = Json::Object(Vec::new());
        return;
    }
    *timings = value;
    *status = "success";
    *error = Json::Null;
}

fn finite_number(value: &Json) -> bool {
    match value {
        Json::Int(number) => *number >= 0,
        Json::Float(number) => number.is_finite() && *number >= 0.0,
        Json::Bool(_) => true,
        _ => false,
    }
}

pub(crate) fn probe_error(code: i32) -> &'static str {
    match code {
        6 => "dns_error",
        7 => "connect_error",
        28 => "timeout",
        35 => "tls_error",
        60 => "tls_verify_error",
        _ => "probe_error",
    }
}

fn probe_argv(probe: &Json, kind: &str, timeout: &str) -> Result<Vec<String>, Fail> {
    if kind == "http" {
        return Ok(http_argv(probe, timeout));
    }
    let target = object_get(probe, "target")
        .and_then(Json::as_str)
        .unwrap_or("");
    let (host, port) = tcp_endpoint(target)?;
    let port = port.map(|value| value.to_string()).unwrap_or_default();
    Ok(vec![
        std::env::current_exe()
            .ok()
            .and_then(|p| p.into_os_string().into_string().ok())
            .unwrap_or_default(),
        crate::socket_probe::WORKER.into(),
        kind.into(),
        host,
        port,
        timeout.into(),
    ])
}

fn http_argv(probe: &Json, timeout: &str) -> Vec<String> {
    let target = object_get(probe, "target")
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_string();
    let path = object_get(probe, "path")
        .and_then(Json::as_str)
        .unwrap_or("system");
    #[cfg(windows)]
    {
        let root = std::env::var("SystemRoot")
            .or_else(|_| std::env::var("SYSTEMROOT"))
            .unwrap_or_else(|_| r"C:\Windows".into());
        let mut argv = vec![
            format!(r"{root}\System32\curl.exe"),
            "--disable".into(),
            "--globoff".into(),
            "--silent".into(),
            "--head".into(),
            "--output".into(),
            "NUL".into(),
            "--max-time".into(),
            timeout.into(),
            "--connect-timeout".into(),
            timeout.into(),
            "--max-redirs".into(),
            "0".into(),
            "--proto".into(),
            "=http,https".into(),
            "--write-out".into(),
            "%{http_code} %{time_namelookup} %{time_connect} %{time_appconnect} %{time_starttransfer} %{time_total}".into(),
        ];
        if path == "proxy" {
            let proxy = object_get(probe, "proxy")
                .and_then(Json::as_str)
                .unwrap_or("");
            argv.extend([
                "--proxy".into(),
                proxy.into(),
                "--noproxy".into(),
                String::new(),
            ]);
        } else {
            argv.extend(["--noproxy".into(), "*".into()]);
        }
        argv.extend(["--url".into(), target]);
        argv
    }
    #[cfg(not(windows))]
    {
        let mut argv = vec![
            "/usr/bin/curl".into(),
            "--disable".into(),
            "--globoff".into(),
            "--silent".into(),
            "--head".into(),
            "--output".into(),
            "/dev/null".into(),
            "--max-time".into(),
            timeout.into(),
            "--connect-timeout".into(),
            timeout.into(),
            "--max-redirs".into(),
            "0".into(),
            "--proto".into(),
            "=http,https".into(),
            "--write-out".into(),
            "%{http_code} %{time_namelookup} %{time_connect} %{time_appconnect} %{time_starttransfer} %{time_total}".into(),
        ];
        if path == "proxy" {
            let proxy = object_get(probe, "proxy")
                .and_then(Json::as_str)
                .unwrap_or("");
            argv.extend([
                "--proxy".into(),
                proxy.into(),
                "--noproxy".into(),
                String::new(),
            ]);
        } else {
            argv.extend(["--proxy".into(), String::new()]);
        }
        argv.extend(["--url".into(), target]);
        argv
    }
}

fn number_text(value: &Json) -> String {
    match value {
        Json::Int(number) => number.to_string(),
        Json::Float(number) => {
            crate::jsonutil::format_float(*number).unwrap_or_else(|_| "0.0".into())
        }
        Json::Bool(true) => "1".into(),
        Json::Bool(false) => "0".into(),
        _ => "0".into(),
    }
}

fn expected_cycle(config: &Json) -> Json {
    let interval = object_get(config, "interval_seconds")
        .cloned()
        .unwrap_or(Json::Int(30));
    let timeout = object_get(config, "timeout_seconds")
        .and_then(as_f64)
        .unwrap_or(5.0);
    let overhead = match host_platform() {
        "macos" => 4.0,
        "windows" => 5.0,
        _ => 2.0,
    };
    let estimate = overhead + enabled_count(config) as f64 * (timeout + 0.5);
    py_max_json(&interval, estimate)
}

fn enabled_count(config: &Json) -> i64 {
    object_get(config, "probes")
        .and_then(Json::as_array)
        .map(|probes| {
            probes
                .iter()
                .filter(|probe| !matches!(object_get(probe, "enabled"), Some(Json::Bool(false))))
                .count() as i64
        })
        .unwrap_or(0)
}

fn py_max_json(first: &Json, second: f64) -> Json {
    let left = as_f64(first).unwrap_or(0.0);
    if left >= second {
        first.clone()
    } else {
        Json::Float(second)
    }
}

fn py_max_float(second: &Json, first: f64) -> Json {
    let right = as_f64(second).unwrap_or(0.0);
    if first >= right {
        Json::Float(first)
    } else {
        second.clone()
    }
}

fn as_f64(value: &Json) -> Option<f64> {
    match value {
        Json::Int(number) => Some(*number as f64),
        Json::Float(number) if number.is_finite() => Some(*number),
        Json::Bool(true) => Some(1.0),
        Json::Bool(false) => Some(0.0),
        _ => None,
    }
}

fn json_truthy(value: &Json) -> bool {
    match value {
        Json::Null | Json::Bool(false) => false,
        Json::Int(0) => false,
        Json::Float(number) if *number == 0.0 => false,
        Json::String(text) if text.is_empty() => false,
        Json::Array(items) if items.is_empty() => false,
        Json::Object(pairs) if pairs.is_empty() => false,
        _ => true,
    }
}

fn json_same(left: &Json, right: &Json) -> bool {
    match (left, right) {
        (Json::Object(a), Json::Object(b)) => {
            a.len() == b.len()
                && a.iter().all(|(key, value)| {
                    b.iter()
                        .find(|(other, _)| other == key)
                        .is_some_and(|(_, other)| json_same(value, other))
                })
        }
        (Json::Array(a), Json::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(left, right)| json_same(left, right))
        }
        (Json::Int(left), Json::Float(right)) | (Json::Float(right), Json::Int(left)) => {
            *right == *left as f64
        }
        (Json::Bool(true), Json::Int(1)) | (Json::Int(1), Json::Bool(true)) => true,
        (Json::Bool(false), Json::Int(0)) | (Json::Int(0), Json::Bool(false)) => true,
        _ => left == right,
    }
}

fn fail_count(runtime: &Json) -> usize {
    match object_get(runtime, "fails") {
        Some(Json::Array(items)) if !items.is_empty() => items.len().max(2),
        Some(Json::Object(pairs)) if !pairs.is_empty() => pairs.len().max(2),
        _ => 2,
    }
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

#[cfg(target_os = "macos")]
fn fail_parts(err: &Fail) -> (&str, &str) {
    match err {
        Fail::Diagnostic { class, detail } => (class.as_str(), detail.as_str()),
        Fail::Message(message) => ("Error", message.as_str()),
        Fail::Command { .. } => ("Error", "command_failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_hints_do_not_refresh_probes_or_confirm_an_incident() {
        use crate::macos::events::Events;
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let config = Json::object([("probes", Json::Array(vec![]))]);
        let mut store = Store::open(dir.path(), &config).unwrap();
        let failed = Json::object([
            ("id", Json::String("probe".into())),
            ("status", Json::String("failure".into())),
        ]);
        for at in [1.0, 31.0] {
            store
                .record(std::slice::from_ref(&failed), Some(at))
                .unwrap();
        }
        let events = Events::synthetic();
        store
            .wait_for_events(&events, 0.0, &AtomicBool::new(true))
            .unwrap();
        assert!(store.meta("macos_events").unwrap().is_none());
        store
            .wait_for_events(&events, 0.1, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(store.states["probe"].fail, 2);
        store.close().unwrap();

        let status = snapshot::read_snapshot(dir.path(), 200., 200.).unwrap();
        let collector = object_get(&status, "collector").unwrap();
        assert_eq!(
            object_get(collector, "state").and_then(Json::as_str),
            Some("stale")
        );
        assert_eq!(
            object_get(collector, "last_sample_at"),
            Some(&Json::Float(31.))
        );
        let events = object_get(collector, "macos_events").unwrap();
        for field in ["network_changed", "woke", "ipv4_primary"] {
            assert_eq!(object_get(events, field), Some(&Json::Bool(true)));
        }
        assert_eq!(object_get(events, "ipv6_primary"), Some(&Json::Null));
        for (key, count) in [
            ("samples", 2),
            ("incidents", 0),
            ("auto_events", 0),
            ("gaps", 0),
        ] {
            assert_eq!(
                object_get(&status, key).unwrap().as_array().unwrap().len(),
                count
            );
        }
        let restarted = Store::open(dir.path(), &config).unwrap();
        assert!(restarted.meta("macos_events").unwrap().is_none());
        assert!(restarted.meta("macos_events_error").unwrap().is_none());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_events_persist_failure_keeps_scheduled_samples_and_incident_state() {
        use crate::macos::events::Events;
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let config = Json::object([("probes", Json::Array(vec![]))]);
        let mut store = Store::open(dir.path(), &config).unwrap();
        let failed = Json::object([
            ("id", Json::String("probe".into())),
            ("status", Json::String("failure".into())),
        ]);
        store
            .record(std::slice::from_ref(&failed), Some(1.0))
            .unwrap();
        store
            .conn
            .execute_batch(
                "CREATE TRIGGER reject_macos_events_insert
                 BEFORE INSERT ON metadata
                 WHEN NEW.key = 'macos_events'
                 BEGIN
                   SELECT RAISE(FAIL, 'reject macos_events');
                 END;
                 CREATE TRIGGER reject_macos_events_update
                 BEFORE UPDATE ON metadata
                 WHEN NEW.key = 'macos_events'
                 BEGIN
                   SELECT RAISE(FAIL, 'reject macos_events');
                 END;",
            )
            .unwrap();
        let events = Events::synthetic();
        store
            .wait_for_events(&events, 0.1, &AtomicBool::new(false))
            .unwrap();
        assert!(store.meta("macos_events").unwrap().is_none());
        let hint_error = store.meta("macos_events_error").unwrap().unwrap();
        assert_eq!(
            object_get(&hint_error, "error").and_then(Json::as_str),
            Some("OperationalError")
        );
        assert_eq!(store.states["probe"].fail, 1);
        store
            .record(std::slice::from_ref(&failed), Some(31.0))
            .unwrap();
        assert_eq!(store.states["probe"].fail, 2);
        store.close().unwrap();

        let status = snapshot::read_snapshot(dir.path(), 40., 40.).unwrap();
        let collector = object_get(&status, "collector").unwrap();
        assert_eq!(
            object_get(collector, "state").and_then(Json::as_str),
            Some("fresh")
        );
        assert_eq!(
            object_get(collector, "last_sample_at"),
            Some(&Json::Float(31.))
        );
        assert!(object_get(collector, "macos_events").is_none());
        let exposed = object_get(collector, "macos_events_error").unwrap();
        assert_eq!(
            object_get(exposed, "error").and_then(Json::as_str),
            Some("OperationalError")
        );
        for (key, count) in [
            ("samples", 2),
            ("incidents", 0),
            ("auto_events", 0),
            ("gaps", 0),
        ] {
            assert_eq!(
                object_get(&status, key).unwrap().as_array().unwrap().len(),
                count
            );
        }
        let restarted = Store::open(dir.path(), &config).unwrap();
        assert!(restarted.meta("macos_events_error").unwrap().is_none());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_events_write_lock_does_not_wait_or_lose_diagnostic() {
        use crate::macos::events::Events;
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let config = Json::object([("probes", Json::Array(vec![]))]);
        let mut store = Store::open(dir.path(), &config).unwrap();
        let failed = Json::object([
            ("id", Json::String("probe".into())),
            ("status", Json::String("failure".into())),
        ]);
        store
            .record(std::slice::from_ref(&failed), Some(1.0))
            .unwrap();
        let other = Connection::open(dir.path().join("monitor.sqlite3")).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        store.conn.busy_timeout(Duration::from_secs(2)).unwrap();
        let events = Events::synthetic();
        let stop = AtomicBool::new(false);
        // An expired sample deadline wins even over a ready hint.
        store.wait_for_events(&events, 0.0, &stop).unwrap();
        assert!(store.pending_macos_events_error.is_none());

        // Keep the same write lock during a real wait. Neither hint write nor
        // diagnostic write should use the two-second sample busy timeout.
        let started = Instant::now();
        store.wait_for_events(&events, 0.1, &stop).unwrap();
        assert!(started.elapsed() < Duration::from_secs(1));
        let timeout: u64 = store
            .conn
            .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
            .unwrap();
        assert_eq!(timeout, 2000);
        assert!(store.meta("macos_events").unwrap().is_none());
        assert!(store.meta("macos_events_error").unwrap().is_none());
        assert!(store.pending_macos_events_error.is_some());
        assert!(store.conn.is_autocommit());
        other.execute_batch("ROLLBACK").unwrap();

        // A successful normal sample publishes the deferred diagnostic without
        // changing the failure count or pretending the hint was persisted.
        store
            .record(std::slice::from_ref(&failed), Some(31.0))
            .unwrap();
        assert_eq!(store.states["probe"].fail, 2);
        assert!(store.meta("macos_events").unwrap().is_none());
        let error = store.meta("macos_events_error").unwrap().unwrap();
        assert_eq!(
            object_get(&error, "error").and_then(Json::as_str),
            Some("OperationalError")
        );
        assert!(store.pending_macos_events_error.is_none());
        assert_eq!(
            store.meta("last_sample_at").unwrap(),
            Some(Json::Float(31.0))
        );

        store
            .wait_for_events(&Events::synthetic(), 0.1, &stop)
            .unwrap();
        assert!(store.meta("macos_events").unwrap().is_some());
        assert!(store.meta("macos_events_error").unwrap().is_none());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_hint_commit_lock_rolls_back_without_losing_sample_transaction() {
        use crate::macos::events::Events;
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let config = Json::object([("probes", Json::Array(vec![]))]);
        let mut store = Store::open(dir.path(), &config).unwrap();
        let stop = AtomicBool::new(false);
        store
            .wait_for_events(&Events::synthetic(), 0.1, &stop)
            .unwrap();
        let previous = store.meta("macos_events").unwrap().unwrap();
        let other = Connection::open(dir.path().join("monitor.sqlite3")).unwrap();
        other.execute_batch("BEGIN").unwrap();
        other
            .query_row("SELECT COUNT(*) FROM metadata", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();
        // A reader allows writes in the transaction but prevents COMMIT.
        store
            .wait_for_events(&Events::synthetic(), 0.1, &stop)
            .unwrap();
        assert!(store.conn.is_autocommit());
        assert_eq!(store.meta("macos_events").unwrap(), Some(previous.clone()));
        assert!(store.pending_macos_events_error.is_some());
        other.execute_batch("ROLLBACK").unwrap();
        store.record(&[], Some(31.0)).unwrap();
        assert_eq!(store.meta("macos_events").unwrap(), Some(previous));
        assert!(store.meta("macos_events_error").unwrap().is_some());
        assert_eq!(
            store.meta("last_sample_at").unwrap(),
            Some(Json::Float(31.0))
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn collector_loop_keeps_sampling_when_macos_events_persist_fails() {
        use std::os::unix::fs::PermissionsExt;
        use std::sync::Arc;
        use std::thread;
        use std::time::Duration;
        let dir = tempfile::tempdir().unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let config = Json::object([
            ("interval_seconds", Json::Int(5)),
            ("probes", Json::Array(vec![])),
            (
                "macos_readonly",
                Json::object([("enabled", Json::Bool(true)), ("vps", Json::Null)]),
            ),
        ]);
        {
            let store = Store::open(dir.path(), &config).unwrap();
            store
                .conn
                .execute_batch(
                    "CREATE TRIGGER reject_macos_events_insert
                     BEFORE INSERT ON metadata
                     WHEN NEW.key = 'macos_events'
                     BEGIN
                       SELECT RAISE(FAIL, 'reject macos_events');
                     END;",
                )
                .unwrap();
            store.close().unwrap();
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let state = dir.path().to_path_buf();
        let cfg = config.clone();
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        let handle =
            thread::spawn(move || collect(&cfg, &state, false, None, &scripts, stop_flag.as_ref()));
        let db = dir.path().join("monitor.sqlite3");
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(20) {
            if handle.is_finished() {
                break;
            }
            if let Ok(conn) = Connection::open(&db) {
                let samples: i64 = conn
                    .query_row("SELECT COUNT(*) FROM samples", [], |row| row.get(0))
                    .unwrap_or(0);
                if samples >= 2 {
                    break;
                }
            }
            thread::sleep(Duration::from_millis(50));
        }
        let finished_early = handle.is_finished();
        stop.store(true, Ordering::SeqCst);
        let result = handle.join().unwrap();
        let conn = Connection::open(&db).unwrap();
        let samples: i64 = conn
            .query_row("SELECT COUNT(*) FROM samples", [], |row| row.get(0))
            .unwrap();
        let hint: Option<String> = conn
            .query_row(
                "SELECT value FROM metadata WHERE key='macos_events'",
                [],
                |row| row.get(0),
            )
            .optional()
            .unwrap();
        let hint_error: Option<String> = conn
            .query_row(
                "SELECT value FROM metadata WHERE key='macos_events_error'",
                [],
                |row| row.get(0),
            )
            .optional()
            .unwrap();
        let last: String = conn
            .query_row(
                "SELECT value FROM metadata WHERE key='last_sample_at'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let incidents: i64 = conn
            .query_row("SELECT COUNT(*) FROM incidents", [], |row| row.get(0))
            .unwrap();
        assert!(!finished_early, "collector exited before the second sample");
        assert!(result.is_ok(), "collector should stop cleanly: {result:?}");
        assert!(
            samples >= 2,
            "expected two scheduled samples, got {samples}"
        );
        assert!(hint.is_none());
        assert!(hint_error.is_some());
        assert!(!last.is_empty());
        assert_eq!(incidents, 0);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn collector_loop_still_stops_on_sample_write_failure_and_corruption() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let config = Json::object([
            ("interval_seconds", Json::Int(5)),
            ("probes", Json::Array(vec![])),
            (
                "macos_readonly",
                Json::object([("enabled", Json::Bool(true)), ("vps", Json::Null)]),
            ),
        ]);
        {
            let store = Store::open(dir.path(), &config).unwrap();
            store
                .conn
                .execute_batch(
                    "CREATE TRIGGER reject_samples_insert
                     BEFORE INSERT ON samples
                     BEGIN
                       SELECT RAISE(FAIL, 'reject samples');
                     END;",
                )
                .unwrap();
            store.close().unwrap();
        }
        let stop = AtomicBool::new(false);
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        let sample_err = collect(&config, dir.path(), false, None, &scripts, &stop).unwrap_err();
        match sample_err {
            Fail::Diagnostic { class, detail } => {
                assert_eq!(class, "OperationalError");
                assert!(detail.contains("reject samples"), "{detail}");
            }
            other => panic!("unexpected sample failure: {other:?}"),
        }

        let corrupt = tempfile::tempdir().unwrap();
        std::fs::set_permissions(corrupt.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        {
            let store = Store::open(corrupt.path(), &config).unwrap();
            store.close().unwrap();
        }
        std::fs::write(corrupt.path().join("monitor.sqlite3"), b"not a database\n").unwrap();
        std::fs::set_permissions(
            corrupt.path().join("monitor.sqlite3"),
            std::fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        let corrupt_err =
            collect(&config, corrupt.path(), true, None, &scripts, &stop).unwrap_err();
        match corrupt_err {
            Fail::Diagnostic { class, .. } => assert_eq!(class, "DatabaseError"),
            other => panic!("unexpected corruption failure: {other:?}"),
        }
    }

    #[test]
    fn stopping_precedes_probe_execution_and_never_records_a_target() {
        let stop = AtomicBool::new(true);
        let probe = Json::object([
            ("id", Json::String("stopped".into())),
            ("type", Json::String("tcp".into())),
            ("target", Json::String("invalid-target".into())),
        ]);
        let result = one_probe(&Json::Null, &probe, &stop).unwrap();
        assert_eq!(
            object_get(&result, "status").and_then(Json::as_str),
            Some("skipped")
        );
        assert_eq!(
            object_get(&result, "error").and_then(Json::as_str),
            Some("collector_stopping")
        );
        assert!(!dumps(&result, None).unwrap().contains("invalid-target"));
    }
}

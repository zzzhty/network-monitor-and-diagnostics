//! Collector loop from `nmd_monitor.py`.
//!
//! The store, probes, and cycle live here. Egress auto-evaluation and an
//! enabled macOS readonly collect stay in Python, one short process per call.
//! Socket probes spawn an absolute interpreter, then the probe runner replaces
//! PATH. On Windows that interpreter is the same `NMD_PYTHON` choice as
//! delegation, not the first `python` on PATH. HTTP probes still spawn curl.
//! Those children are not the serving process.

use crate::bridge::{self, BridgeError};
use crate::capabilities::host_platform;
use crate::configcheck::{self, tcp_endpoint};
use crate::jsonutil::{dumps, object_get, parse_json, sort_keys, Json};
use crate::localobs::{self, LocalObs};
use crate::output::Fail;
use crate::runner;
use crate::snapshot::{self, CollectorGuard};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;
use std::ffi::OsStr;
#[cfg(any(windows, test))]
use std::ffi::OsString;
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

const SOCKET_CODE: &str = "import socket,ssl,sys,time,json\nkind,host,port,timeout=sys.argv[1:]\nstart=time.monotonic(); deadline=start+float(timeout); s=None\ndef remaining():\n budget=deadline-time.monotonic()\n if budget<=0: raise socket.timeout()\n return budget\ntry:\n # getaddrinfo itself is bounded by the parent process deadline.\n addresses=socket.getaddrinfo(host,int(port) if port else None,type=socket.SOCK_STREAM)\n timings={'dns':time.monotonic()-start}\n remaining()\n if kind=='dns': print(json.dumps(timings)); sys.exit(0)\n error=OSError('no_addresses')\n for family,socktype,proto,_,address in addresses:\n  remaining()\n  try:\n   s=socket.socket(family,socktype,proto)\n   s.settimeout(remaining()); s.connect(address)\n   remaining()\n   break\n  except OSError as exc:\n   if s is not None: s.close()\n   s=None; error=exc\n if s is None:\n  remaining()\n  raise error\n timings['connect']=time.monotonic()-start\n if kind=='tls':\n  context=ssl.create_default_context()\n  s.settimeout(remaining())\n  s=context.wrap_socket(s,server_hostname=host)\n  remaining()\n  timings['tls']=time.monotonic()-start\n timings['total']=time.monotonic()-start\n print(json.dumps(timings))\nexcept socket.gaierror: sys.exit(6)\nexcept (socket.timeout,TimeoutError): sys.exit(28)\nexcept ssl.SSLCertVerificationError: sys.exit(60)\nexcept ssl.SSLError: sys.exit(35)\nexcept (OSError,ValueError): sys.exit(7)\nfinally:\n if s is not None: s.close()\n";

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
        };
        store.begin()?;
        if let Some(previous) = store.meta("last_sample_at")? {
            if let Some(start) = as_f64(&previous) {
                store.gap(start, snapshot::now_unix(), "collector_restart")?;
            }
        }
        store.setmeta("schema_version", &Json::Int(1))?;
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
        self.commit()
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
        let payload = Json::object([
            ("dir", Json::String(sources_dir.display().to_string())),
            ("runtime", runtime),
        ]);
        let value = match bridge::call(scripts, "auto_evaluate", &payload) {
            Ok(value) => value,
            Err(BridgeError::Unavailable) => return Ok(()),
            Err(BridgeError::Source(_)) => return Ok(()),
        };
        let outcome = object_get(&value, "outcome")
            .and_then(Json::as_str)
            .unwrap_or("");
        if outcome == "off" {
            return Ok(());
        }
        self.replay(object_get(&value, "events").unwrap_or(&Json::Array(Vec::new())))?;
        if outcome == "source" {
            return Ok(());
        }
        if outcome == "error" {
            self.auto_event(
                "auto_error",
                &Json::object([("error", Json::String("auto_cycle_failed".into()))]),
            )?;
            return self.commit();
        }
        let runtime = object_get(&value, "runtime")
            .cloned()
            .unwrap_or(Json::Object(Vec::new()));
        let fault = events_fault(object_get(&value, "events"));
        if !fault {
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

    fn replay(&mut self, events: &Json) -> Result<(), Fail> {
        let Some(items) = events.as_array() else {
            return Ok(());
        };
        for event in items {
            let kind = object_get(event, "kind")
                .and_then(Json::as_str)
                .unwrap_or("");
            let detail = object_get(event, "detail").cloned().unwrap_or(Json::Null);
            self.auto_event(kind, &detail)?;
        }
        Ok(())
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
            let results = sample_probe(&config, scripts, stop)?;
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
            sleep_until(interval - previous_duration, stop);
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

fn sample_probe(config: &Json, scripts: &Path, stop: &AtomicBool) -> Result<Vec<Json>, Fail> {
    let now = snapshot::now_unix();
    let local = localobs::sample_local();
    let settings = object_get(config, "macos_readonly")
        .cloned()
        .unwrap_or(Json::Null);
    let report =
        localobs::macos_report(host_platform(), &settings, scripts).map_err(|err| match err {
            BridgeError::Source(text) => Fail::value(text),
            BridgeError::Unavailable => {
                Fail::diagnostic("RuntimeError", "macos_readonly_unavailable")
            }
        })?;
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

fn probe_error(code: i32) -> &'static str {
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
        probe_interpreter(),
        "-I".into(),
        "-c".into(),
        SOCKET_CODE.into(),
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

fn python_name() -> &'static str {
    if cfg!(windows) {
        "python"
    } else {
        "python3"
    }
}

/// Absolute interpreter the socket probe will exec. `runner` then installs
/// `/usr/bin:/bin` (or `System32` on Windows), so a bare `python3` would miss
/// an interpreter that lives outside that replacement PATH. The Python
/// collector passed `sys.executable`, which is already absolute.
///
/// On Windows the choice is `NMD_PYTHON` when that path is acceptable. Safe
/// mode with no acceptable interpreter does not search PATH: the first hit
/// can be a uv launcher, and `Find-NmdPython` may have found Python only
/// outside PATH.
fn probe_interpreter() -> String {
    resolve_probe_interpreter(current_probe_choice(), std::env::var_os("PATH").as_deref())
}

enum ProbeChoice {
    Path,
    #[cfg(any(windows, test))]
    Exact(OsString),
    #[cfg(any(windows, test))]
    Refuse,
}

fn current_probe_choice() -> ProbeChoice {
    #[cfg(windows)]
    {
        probe_choice_from(crate::dispatch::current_windows_python_choice())
    }
    #[cfg(not(windows))]
    {
        ProbeChoice::Path
    }
}

#[cfg(any(windows, test))]
fn probe_choice_from(choice: crate::dispatch::WindowsPythonChoice) -> ProbeChoice {
    match choice {
        crate::dispatch::WindowsPythonChoice::Selected(path) => ProbeChoice::Exact(path),
        crate::dispatch::WindowsPythonChoice::Refuse => ProbeChoice::Refuse,
        crate::dispatch::WindowsPythonChoice::Default => ProbeChoice::Path,
    }
}

fn resolve_probe_interpreter(choice: ProbeChoice, path: Option<&OsStr>) -> String {
    match choice {
        #[cfg(any(windows, test))]
        ProbeChoice::Exact(program) => program.to_str().unwrap_or("").to_string(),
        #[cfg(any(windows, test))]
        ProbeChoice::Refuse => String::new(),
        ProbeChoice::Path => {
            let found = interpreter_from_path(python_name(), path)
                .and_then(|found| found.to_str().map(str::to_string));
            // A bare name would be resolved after the runner replaces PATH.
            // On Windows that must not be the blocked shim the scan just skipped.
            #[cfg(windows)]
            {
                found.unwrap_or_default()
            }
            #[cfg(not(windows))]
            {
                found.unwrap_or_else(|| python_name().to_string())
            }
        }
    }
}

fn interpreter_from_path(name: &str, path: Option<&OsStr>) -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    {
        windows_interpreter_on_path(name, path)
    }
    #[cfg(not(windows))]
    {
        interpreter_from_path_filtered(name, path, false)
    }
}

/// PATH lookup that skips Smart App Control launchers. Windows probe and
/// bridge fallbacks both use this, including when safe mode is off.
#[cfg(any(windows, test))]
pub(crate) fn windows_interpreter_on_path(
    name: &str,
    path: Option<&OsStr>,
) -> Option<std::path::PathBuf> {
    interpreter_from_path_filtered(name, path, true)
}

fn interpreter_from_path_filtered(
    name: &str,
    path: Option<&OsStr>,
    skip_blocked: bool,
) -> Option<std::path::PathBuf> {
    if name.is_empty() || name.contains('/') || name.contains('\\') {
        return None;
    }
    let path = path?;
    for dir in std::env::split_paths(path) {
        let dir = if dir.as_os_str().is_empty() {
            std::path::PathBuf::from(".")
        } else {
            dir
        };
        for candidate in interpreter_candidates(&dir, name) {
            if is_runnable(&candidate) && candidate_allowed(&candidate, skip_blocked) {
                return absolute_program(candidate);
            }
        }
    }
    None
}

fn candidate_allowed(path: &Path, skip_blocked: bool) -> bool {
    if !skip_blocked {
        return true;
    }
    #[cfg(any(windows, test))]
    {
        crate::dispatch::blocked_python_reason(path.as_os_str()).is_none()
    }
    #[cfg(not(any(windows, test)))]
    {
        let _ = path;
        true
    }
}

fn interpreter_candidates(dir: &Path, name: &str) -> Vec<std::path::PathBuf> {
    #[cfg(windows)]
    {
        let mut found = vec![dir.join(name)];
        if !name.contains('.') {
            let exts =
                std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
            for ext in exts.split(';').filter(|ext| !ext.is_empty()) {
                let ext = if ext.starts_with('.') {
                    ext.to_string()
                } else {
                    format!(".{ext}")
                };
                found.push(dir.join(format!("{name}{ext}")));
            }
        }
        found
    }
    #[cfg(not(windows))]
    {
        vec![dir.join(name)]
    }
}

fn absolute_program(path: std::path::PathBuf) -> Option<std::path::PathBuf> {
    let path = if path.is_absolute() {
        path
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    path.is_absolute().then_some(path)
}

#[cfg(unix)]
fn is_runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    meta.is_file() && meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_runnable(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|meta| meta.is_file())
        .unwrap_or(false)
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

fn events_fault(events: Option<&Json>) -> bool {
    let Some(items) = events.and_then(Json::as_array) else {
        return false;
    };
    items.iter().any(|event| {
        matches!(
            object_get(event, "kind").and_then(Json::as_str),
            Some("controller_unreachable" | "auto_error")
        )
    })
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

#[cfg(test)]
mod tests {
    use super::{interpreter_from_path, probe_argv, python_name};
    use crate::jsonutil::Json;
    use std::path::{Path, PathBuf};

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "nmd-py-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn place(dir: &Path, name: &str, runnable: bool) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, b"#!/bin/sh\nexit 0\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if runnable { 0o755 } else { 0o644 };
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        let _ = runnable;
        path
    }

    #[test]
    fn socket_probe_uses_an_interpreter_outside_the_scrubbed_path() {
        let outside = scratch("outside");
        let ignored = scratch("ignored");
        let filename = if cfg!(windows) {
            "python.exe"
        } else {
            "python3"
        };
        let program = place(&outside, filename, true);
        let _ = place(&ignored, filename, true);
        let path = std::env::join_paths([&outside, &ignored]).unwrap();
        let found = interpreter_from_path(python_name(), Some(path.as_os_str()))
            .expect("interpreter on the collector PATH");
        assert!(found.is_absolute(), "{}", found.display());
        assert_eq!(
            found.canonicalize().unwrap(),
            program.canonicalize().unwrap()
        );
        assert_ne!(
            found.parent().and_then(|parent| parent.canonicalize().ok()),
            ignored.canonicalize().ok()
        );
        let _ = std::fs::remove_dir_all(outside);
        let _ = std::fs::remove_dir_all(ignored);
    }

    #[cfg(unix)]
    #[test]
    fn socket_probe_skips_an_unexecutable_interpreter() {
        let blocked = scratch("blocked");
        let usable = scratch("usable");
        let _ = place(&blocked, "python3", false);
        let program = place(&usable, "python3", true);
        let path = std::env::join_paths([&blocked, &usable]).unwrap();
        let found = interpreter_from_path(python_name(), Some(path.as_os_str())).unwrap();
        assert_eq!(found, program);
        let _ = std::fs::remove_dir_all(blocked);
        let _ = std::fs::remove_dir_all(usable);
    }

    #[test]
    fn socket_probe_argv_is_absolute_when_python_is_on_path() {
        let probe = Json::object([("target", Json::String("example.invalid:53".into()))]);
        let argv = probe_argv(&probe, "dns", "1").unwrap();
        let expected = interpreter_from_path(python_name(), std::env::var_os("PATH").as_deref())
            .and_then(|path| path.to_str().map(str::to_string));
        if let Some(expected) = expected {
            assert_eq!(argv[0], expected);
            assert!(Path::new(&argv[0]).is_absolute(), "{}", argv[0]);
        }
        assert_eq!(argv[1], "-I");
        assert_eq!(argv[4], "dns");
    }

    #[test]
    fn socket_probe_prefers_the_selected_interpreter_over_path() {
        let outside = scratch("path-python");
        let chosen = scratch("selected-python");
        let filename = if cfg!(windows) {
            "python.exe"
        } else {
            "python3"
        };
        let _ = place(&outside, filename, true);
        let exact = place(&chosen, filename, true);
        let path = std::env::join_paths([&outside]).unwrap();
        let found = super::resolve_probe_interpreter(
            super::ProbeChoice::Exact(exact.as_os_str().to_os_string()),
            Some(path.as_os_str()),
        );
        assert_eq!(found, exact.to_str().unwrap());
        let refused =
            super::resolve_probe_interpreter(super::ProbeChoice::Refuse, Some(path.as_os_str()));
        assert!(refused.is_empty(), "{refused}");
        let _ = std::fs::remove_dir_all(outside);
        let _ = std::fs::remove_dir_all(chosen);
    }

    #[test]
    fn socket_probe_honors_nmd_python_and_refuses_an_unsafe_fallback() {
        use std::ffi::OsStr;
        let outside = scratch("nmd-python-path");
        let filename = if cfg!(windows) {
            "python.exe"
        } else {
            "python3"
        };
        let on_path = place(&outside, filename, true);
        let path = std::env::join_paths([&outside]).unwrap();
        let selected = super::probe_choice_from(crate::dispatch::windows_python_choice(
            Some(OsStr::new(r"D:\Python\python.exe")),
            true,
        ));
        assert_eq!(
            super::resolve_probe_interpreter(selected, Some(path.as_os_str())),
            r"D:\Python\python.exe"
        );
        for (configured, require_safe) in [
            (None, true),
            (Some(OsStr::new(r"C:\Users\a\.local\bin\python.exe")), true),
            (
                Some(OsStr::new(
                    r"C:\Users\a\AppData\Local\Microsoft\WindowsApps\python.exe",
                )),
                false,
            ),
            (Some(OsStr::new("python.exe")), false),
        ] {
            let choice = super::probe_choice_from(crate::dispatch::windows_python_choice(
                configured,
                require_safe,
            ));
            let found = super::resolve_probe_interpreter(choice, Some(path.as_os_str()));
            assert!(found.is_empty(), "{found}");
        }
        let default = super::probe_choice_from(crate::dispatch::windows_python_choice(None, false));
        let found = super::resolve_probe_interpreter(default, Some(path.as_os_str()));
        assert_eq!(
            Path::new(&found).canonicalize().unwrap(),
            on_path.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(outside);
    }

    #[cfg(windows)]
    #[test]
    fn interpreter_from_path_skips_blocked_launchers() {
        let blocked = scratch("win-blocked");
        let local_bin = blocked.join(".local").join("bin");
        std::fs::create_dir_all(&local_bin).unwrap();
        let usable = scratch("win-usable");
        let _ = place(&local_bin, "python.exe", true);
        let program = place(&usable, "python.exe", true);
        let path = std::env::join_paths([&local_bin, &usable]).unwrap();
        let found = super::interpreter_from_path("python", Some(path.as_os_str()))
            .expect("unblocked python");
        assert_eq!(
            found.canonicalize().unwrap(),
            program.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(blocked);
        let _ = std::fs::remove_dir_all(usable);
    }

    #[test]
    fn socket_probe_skips_a_blocked_launcher_ahead_of_a_usable_interpreter() {
        let blocked = scratch("blocked-launch");
        let local_bin = blocked.join(".local").join("bin");
        let windows_apps = blocked.join("Microsoft").join("WindowsApps");
        std::fs::create_dir_all(&local_bin).unwrap();
        std::fs::create_dir_all(&windows_apps).unwrap();
        let usable = scratch("usable-launch");
        let filename = if cfg!(windows) {
            "python.exe"
        } else {
            "python"
        };
        let _ = place(&windows_apps, filename, true);
        let _ = place(&local_bin, filename, true);
        let program = place(&usable, filename, true);
        let path = std::env::join_paths([&windows_apps, &local_bin, &usable]).unwrap();
        let found = super::windows_interpreter_on_path("python", Some(path.as_os_str()))
            .expect("later interpreter");
        assert_eq!(
            found.canonicalize().unwrap(),
            program.canonicalize().unwrap()
        );
        let unfiltered =
            super::interpreter_from_path_filtered("python", Some(path.as_os_str()), false).unwrap();
        assert_ne!(
            unfiltered.canonicalize().unwrap(),
            program.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(blocked);
        let _ = std::fs::remove_dir_all(usable);
    }

    #[test]
    fn socket_probe_skips_a_uv_venv_scripts_interpreter() {
        let root = scratch("uv-probe");
        let scripts = root.join("Scripts");
        std::fs::create_dir_all(&scripts).unwrap();
        std::fs::write(root.join("pyvenv.cfg"), "uv = 1\n").unwrap();
        let usable = scratch("uv-probe-usable");
        let filename = if cfg!(windows) {
            "python.exe"
        } else {
            "python"
        };
        let _ = place(&scripts, filename, true);
        let program = place(&usable, filename, true);
        let path = std::env::join_paths([&scripts, &usable]).unwrap();
        let found = super::windows_interpreter_on_path("python", Some(path.as_os_str()))
            .expect("interpreter after the uv venv");
        assert_eq!(
            found.canonicalize().unwrap(),
            program.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(usable);
    }
}

//! Validate the explicit foreground controller's command line without invoking
//! Python, reading private files, starting processes, or requesting elevation.
//! The mutation path stays with the legacy controller until its recovery
//! contract is reproduced by the installed Rust executable.
use crate::output::{write_stderr, write_stdout};
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Trial {
    pub(super) inputs: PathBuf,
    pub(super) profile: Option<PathBuf>,
    pub(super) mihomo: Option<PathBuf>,
    pub(super) state: Option<PathBuf>,
    pub(super) geodata: Option<PathBuf>,
    pub(super) seconds: i64,
    pub(super) accept: bool,
}

impl Trial {
    // A typed, immutable request only: never dereference untrusted paths or
    // perform sudo here. The installed entry must revalidate all inputs.
    pub(super) fn parse(command: &str, tail: &[OsString]) -> Result<Self, &'static str> {
        syntax(command, tail)?;
        if !matches!(command, "accept" | "takeover") {
            return Err("invalid_arguments");
        }
        let mut request = Self {
            inputs: PathBuf::new(),
            profile: None,
            mihomo: None,
            state: None,
            geodata: None,
            seconds: if command == "accept" { 120 } else { 600 },
            accept: command == "accept",
        };
        for pair in tail.as_chunks::<2>().0 {
            match pair[0].to_str().ok_or("invalid_arguments")? {
                "--inputs" => request.inputs = PathBuf::from(&pair[1]),
                "--profile" => request.profile = Some(PathBuf::from(&pair[1])),
                "--mihomo" => request.mihomo = Some(PathBuf::from(&pair[1])),
                "--state-dir" => request.state = Some(PathBuf::from(&pair[1])),
                "--geodata-dir" => request.geodata = Some(PathBuf::from(&pair[1])),
                "--minutes" => {
                    request.seconds = pair[1]
                        .to_str()
                        .and_then(decimal)
                        .and_then(|n| i64::try_from(n).ok())
                        .and_then(|n| n.checked_mul(60))
                        .ok_or("invalid_minutes")?;
                }
                _ => return Err("invalid_arguments"),
            }
        }
        Ok(request)
    }

    pub(super) fn rollback_request(&self) -> crate::jsonutil::Json {
        crate::jsonutil::Json::object([(
            "rollback_after_seconds",
            crate::jsonutil::Json::Int(self.seconds),
        )])
    }
}

const HELP: &str = include_str!("../text/macos_foreground_help.txt");

pub(crate) fn handles(args: &[OsString]) -> bool {
    matches!(args, [cmd, subcommand, ..] if cmd == "macos"
        && matches!(subcommand.to_str(), Some("accept" | "takeover" | "rollback-watch" | "rollback-sentinel")))
}

pub(crate) fn validate(args: &[OsString]) -> Option<i32> {
    let [_, command, tail @ ..] = args else {
        return Some(2);
    };
    if tail.iter().any(|arg| arg == "-h" || arg == "--help") {
        return Some(write_stdout(HELP));
    }
    let command = command.to_str().unwrap_or_default();
    let result = if matches!(command, "accept" | "takeover") {
        Trial::parse(command, tail).and_then(|trial| {
            // Native trial window must always remain explicit and bounded.
            if super::prepare::rollback_window(&trial.rollback_request())? == Some(trial.seconds) {
                Ok(())
            } else {
                Err("invalid_minutes")
            }
        })
    } else {
        syntax(command, tail)
    };
    match result {
        Ok(()) => None,
        Err(error) => {
            let _ = write_stderr(&format!("{{\"error\": \"{error}\"}}\n"));
            Some(2)
        }
    }
}

fn syntax(command: &str, tail: &[OsString]) -> Result<(), &'static str> {
    let invalid = "invalid_arguments";
    let allowed: &[&str] = match command {
        "accept" => &[
            "--inputs",
            "--profile",
            "--mihomo",
            "--state-dir",
            "--geodata-dir",
        ],
        "takeover" => &[
            "--inputs",
            "--profile",
            "--minutes",
            "--mihomo",
            "--state-dir",
            "--geodata-dir",
        ],
        "rollback-watch" => &["--state-dir", "--pin", "--deadline", "--parent"],
        "rollback-sentinel" => &[
            "--state-dir",
            "--pin",
            "--deadline",
            "--watchdog",
            "--parent",
        ],
        _ => return Err(invalid),
    };
    let mut seen = Vec::new();
    let (pairs, remainder) = tail.as_chunks::<2>();
    for pair in pairs {
        let flag = pair[0].to_str().ok_or(invalid)?;
        if !allowed.contains(&flag)
            || pair[1].as_encoded_bytes().starts_with(b"-")
            || seen.contains(&flag)
        {
            return Err(invalid);
        }
        seen.push(flag);
    }
    if !remainder.is_empty() {
        return Err(invalid);
    }
    match command {
        "accept" | "takeover" if !seen.contains(&"--inputs") => return Err("inputs_required"),
        "accept" if !seen.contains(&"--state-dir") => return Err("state_dir_required"),
        "rollback-watch" | "rollback-sentinel" if seen.len() != allowed.len() => {
            return Err(invalid)
        }
        _ => {}
    }
    // Only reject malformed values here. Ownership, file contents, preflight
    // and the independent recovery readiness remain the execution gate.
    for [flag, value] in pairs {
        let text = value.to_str().ok_or(invalid)?;
        match flag.to_str().ok_or(invalid)? {
            "--minutes" => {
                if !decimal(text).is_some_and(|n| (1..=480).contains(&n)) {
                    return Err("invalid_minutes");
                }
            }
            "--pin" if !super::rollback::snapshot_name_ok(text) => {
                return Err("invalid_snapshot_name");
            }
            "--deadline" | "--parent" if decimal(text).is_none() => return Err(invalid),
            "--watchdog" if !decimal(text).is_some_and(|n| n > 1) => return Err(invalid),
            _ => {}
        }
    }
    Ok(())
}

fn decimal(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(command: &str, words: &[&str]) -> Result<(), &'static str> {
        syntax(
            command,
            &words.iter().map(OsString::from).collect::<Vec<_>>(),
        )
    }

    #[test]
    fn trial_request_cannot_lose_explicit_deadline_or_paths() {
        let parse = |command, words: &[&str]| {
            Trial::parse(
                command,
                &words.iter().map(OsString::from).collect::<Vec<_>>(),
            )
            .unwrap()
        };
        let request = parse(
            "accept",
            &[
                "--inputs",
                "inputs with spaces",
                "--profile",
                "custom.json",
                "--state-dir",
                "/private/tmp/accept",
                "--geodata-dir",
                "/path with spaces/data",
                "--mihomo",
                "/trusted/mihomo",
            ],
        );
        assert!(request.accept);
        assert_eq!(request.inputs, PathBuf::from("inputs with spaces"));
        assert_eq!(request.profile, Some(PathBuf::from("custom.json")));
        assert_eq!(request.state, Some(PathBuf::from("/private/tmp/accept")));
        assert_eq!(
            request.geodata,
            Some(PathBuf::from("/path with spaces/data"))
        );
        assert_eq!(request.mihomo, Some(PathBuf::from("/trusted/mihomo")));
        assert_eq!(
            super::super::prepare::rollback_window(&request.rollback_request()),
            Ok(Some(120))
        );
        for (minutes, expected) in [(None, 600), (Some("1"), 60), (Some("480"), 28800)] {
            let mut args = vec!["--inputs", "inputs"];
            if let Some(value) = minutes {
                args.extend(["--minutes", value]);
            }
            let request = parse("takeover", &args);
            assert!(!request.accept);
            assert_eq!(
                super::super::prepare::rollback_window(&request.rollback_request()),
                Ok(Some(expected))
            );
        }
    }

    #[test]
    fn foreground_syntax_keeps_accept_and_recovery_arguments_separate() {
        assert_eq!(check("takeover", &[]), Err("inputs_required"));
        assert_eq!(
            check("accept", &["--inputs", "example"]),
            Err("state_dir_required")
        );
        assert_eq!(
            check(
                "takeover",
                &["--inputs", "space $literal 中文", "--minutes", "5"]
            ),
            Ok(())
        );
        for words in [
            vec!["--inputs"],
            vec!["--inputs", "--minutes"],
            vec!["--inputs", "a", "--inputs", "b"],
            vec!["--unknown", "x"],
        ] {
            assert_eq!(check("takeover", &words), Err("invalid_arguments"));
        }
        assert_eq!(
            check(
                "accept",
                &["--inputs", "a", "--state-dir", "b", "--minutes", "2"]
            ),
            Err("invalid_arguments")
        );
        assert_eq!(
            check("rollback-watch", &["--pin", "a"]),
            Err("invalid_arguments")
        );
        let watch = [
            "--pin",
            "pre-start-20261225T080000Z.json",
            "--state-dir",
            "b",
            "--deadline",
            "123",
            "--parent",
            "4",
        ];
        assert_eq!(check("rollback-watch", &watch), Ok(()));
        for invalid in ["0", "481", "abc", "9999999999999999999999"] {
            assert_eq!(
                check("takeover", &["--inputs", "a", "--minutes", invalid]),
                Err("invalid_minutes")
            );
        }
        let mut bad = watch;
        bad[1] = "../snapshot.json";
        assert_eq!(check("rollback-watch", &bad), Err("invalid_snapshot_name"));
        bad = watch;
        bad[5] = "abc";
        assert_eq!(check("rollback-watch", &bad), Err("invalid_arguments"));
        assert_eq!(
            check(
                "rollback-sentinel",
                &[&watch[..], &["--watchdog", "1"]].concat()
            ),
            Err("invalid_arguments")
        );
        assert_eq!(check("rollback-sentinel", &watch), Err("invalid_arguments"));
        assert_eq!(
            check(
                "rollback-sentinel",
                &[&watch[..], &["--watchdog", "5"]].concat()
            ),
            Ok(())
        );
    }
}

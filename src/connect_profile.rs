//! Optional connect timing instrumentation (Phase 1 profiling).
//!
//! Enable with `--connect-profile` or `KEYPEEK_CONNECT_PROFILE=1`.
//! Logs a per-checkpoint breakdown to stderr and
//! `~/Library/Application Support/KeyPeek/connect-profile.log` on macOS.

use std::cell::RefCell;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

static ENABLED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static ACTIVE: RefCell<Option<ConnectProfile>> = RefCell::new(None);
}

#[derive(Clone, Debug)]
struct Checkpoint {
    name: String,
    duration: Duration,
    note: Option<String>,
}

struct ConnectProfile {
    label: String,
    started: Instant,
    last: Instant,
    checkpoints: Vec<Checkpoint>,
}

/// Initialize profiling from CLI and environment (call once at startup).
pub fn init(cli_enabled: bool) {
    let env_enabled = std::env::var("KEYPEEK_CONNECT_PROFILE")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    ENABLED.store(cli_enabled || env_enabled, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn begin_session(label: &str) {
    if !enabled() {
        return;
    }
    let now = Instant::now();
    ACTIVE.with(|active| {
        *active.borrow_mut() = Some(ConnectProfile {
            label: label.to_string(),
            started: now,
            last: now,
            checkpoints: Vec::new(),
        });
    });
}

pub fn end_session() {
    if !enabled() {
        return;
    }
    ACTIVE.with(|active| {
        if let Some(profile) = active.borrow_mut().take() {
            profile.finish();
        }
    });
}

pub fn checkpoint(name: &str) {
    checkpoint_note(name, None);
}

pub fn checkpoint_note(name: &str, note: Option<String>) {
    if !enabled() {
        return;
    }
    let now = Instant::now();
    ACTIVE.with(|active| {
        let mut binding = active.borrow_mut();
        let Some(profile) = binding.as_mut() else {
            return;
        };
        let duration = now.saturating_duration_since(profile.last);
        profile.checkpoints.push(Checkpoint {
            name: name.to_string(),
            duration,
            note,
        });
        profile.last = now;
    });
}

/// Time a standalone block outside an active session (e.g. startup discovery).
pub fn time_block<R>(
    name: &str,
    f: impl FnOnce() -> R,
    note: impl FnOnce(&R) -> Option<String>,
) -> R {
    if !enabled() {
        return f();
    }
    let start = Instant::now();
    let result = f();
    log_standalone(name, start.elapsed(), note(&result).as_deref());
    result
}

impl ConnectProfile {
    fn finish(self) {
        let total = self.started.elapsed();
        let mut lines = Vec::new();
        lines.push(format!("=== KeyPeek connect profile: {} ===", self.label));
        for cp in &self.checkpoints {
            lines.push(format_checkpoint_line(cp));
        }
        lines.push(format!("total: {}", format_duration(total)));
        let report = lines.join("\n");
        eprintln!("{report}");
        append_log_file(&report);
    }
}

fn format_checkpoint_line(cp: &Checkpoint) -> String {
    match &cp.note {
        Some(note) => format!("{}: {} ({})", cp.name, format_duration(cp.duration), note),
        None => format!("{}: {}", cp.name, format_duration(cp.duration)),
    }
}

fn log_standalone(name: &str, duration: Duration, note: Option<&str>) {
    let cp = Checkpoint {
        name: name.to_string(),
        duration,
        note: note.map(str::to_string),
    };
    let line = format_checkpoint_line(&cp);
    eprintln!("[connect-profile] {line}");
    append_log_file(&format!("[connect-profile] {line}"));
}

fn append_log_file(text: &str) {
    let Some(path) = log_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{text}");
    }
}

fn log_file_path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("KeyPeek").join("connect-profile.log"))
}

fn format_duration(d: Duration) -> String {
    let ms = d.as_secs_f64() * 1000.0;
    if ms >= 1000.0 {
        format!("{:.2}s", ms / 1000.0)
    } else {
        format!("{:.0}ms", ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_subsecond_durations_in_milliseconds() {
        assert_eq!(format_duration(Duration::from_millis(250)), "250ms");
    }

    #[test]
    fn formats_long_durations_in_seconds() {
        assert_eq!(format_duration(Duration::from_secs(4)), "4.00s");
    }
}

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::utils::path_encoder::{dir_matches_cwd, label_from_dir_name};

const PROJECTS_DIR_SUFFIX: &str = ".claude/projects";

#[derive(Debug, Clone, PartialEq)]
pub enum SessionStatus {
    /// Claude is actively writing to the JSONL (streaming/tools).
    Working,
    /// Claude finished and asked a question — needs user answer to continue.
    WaitingForInput,
    /// Claude finished its turn, no pending question.
    Paused,
    /// Cannot determine status.
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Session {
    pub pid: Option<u32>,
    pub cwd: String,
    pub project_dir: String,
    pub label: String,
    pub session_id: Option<String>,
    pub last_active_ms: Option<u64>,
    pub is_active: bool,
    pub status: SessionStatus,
}

/// Run `ps aux` and return all Claude PIDs (bare `claude` binary only).
fn get_claude_pids() -> Vec<u32> {
    let output = match Command::new("ps").arg("aux").output() {
        Ok(o) => o,
        Err(_) => return vec![],
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut pids = vec![];
    for line in stdout.lines() {
        if !line.contains("claude") || line.contains("grep") {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 11 {
            continue;
        }
        let cmd_parts = &parts[10..];
        let cmd = cmd_parts[0];
        // Only match bare `claude` binary (not claude-dashboard, grep, etc.)
        if cmd == "claude" || cmd.ends_with("/claude") {
            if let Ok(pid) = parts[1].parse::<u32>() {
                pids.push(pid);
            }
        }
    }
    pids
}

/// Get the working directory of a process via `lsof -p PID`.
fn get_cwd_for_pid(pid: u32) -> Option<String> {
    let output = Command::new("lsof")
        .args(["-p", &pid.to_string()])
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        // lsof format: COMMAND PID USER FD TYPE DEVICE SIZE/OFF NODE NAME
        if parts.len() > 8 && parts[3] == "cwd" {
            return Some(parts[8..].join(" "));
        }
    }
    None
}

/// Find the most recently modified *.jsonl in a project dir.
fn latest_jsonl(project_path: &Path) -> Option<(String, u64)> {
    let entries = fs::read_dir(project_path).ok()?;
    let mut best: Option<(String, u64)> = None;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.ends_with(".jsonl") {
            continue;
        }
        let mtime = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        if best.as_ref().is_none_or(|(_, m)| mtime > *m) {
            let session_id = name.trim_end_matches(".jsonl").to_string();
            best = Some((session_id, mtime));
        }
    }
    best
}

/// Find the Claude projects dir: ~/`.claude/projects`.
fn projects_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    Path::new(&home).join(PROJECTS_DIR_SUFFIX)
}

/// List all project directory names under ~/.claude/projects.
fn all_project_dirs(base: &Path) -> Vec<String> {
    fs::read_dir(base)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Find which project dir name corresponds to a cwd.
fn find_project_dir(base: &Path, cwd: &str) -> Option<String> {
    all_project_dirs(base)
        .into_iter()
        .find(|d| dir_matches_cwd(d, cwd))
}

/// Read the tail of a file reversed (without loading the whole file).
///
/// Reads up to 512 KB from the end and returns all non-empty lines newest-first.
/// No line-count cap — the caller breaks as soon as it finds the entry it needs.
fn read_tail_lines_reversed(path: &Path) -> Vec<String> {
    let mut file = match fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return vec![],
    };
    let size = match file.metadata().map(|m| m.len()) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    // 512 KB — large enough to skip past a dense burst of progress events
    let _ = file.seek(SeekFrom::Start(size.saturating_sub(524288)));
    let mut buf = String::new();
    let _ = file.read_to_string(&mut buf);
    buf.lines()
        .filter(|l| !l.trim().is_empty())
        .rev()
        .map(String::from)
        .collect()
}

/// Determine session status by scanning the last conversation entries.
///
/// Skips non-conversation event types (progress, summary, system, etc.)
/// and inspects the most recent "user" or "assistant" outer-level entry.
///
///   mtime < 8s                                                              → Working
///   Last outer type == "assistant" with any tool_use in content            → WaitingForInput
///     (covers both AskUserQuestion dialogs and Bash/tool permission prompts)
///   Last outer type == "assistant" with text-only content                  → Paused
///   Last outer type == "user"                                               → Working
fn detect_status(project_dir: &str, session_id: &str, base: &Path) -> SessionStatus {
    let path = base.join(project_dir).join(format!("{}.jsonl", session_id));

    // If the file was written in the last 8 seconds, Claude is actively streaming
    let age_ms = fs::metadata(&path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.elapsed().ok())
        .map(|d| d.as_millis())
        .unwrap_or(u128::MAX);

    if age_ms < 8000 {
        return SessionStatus::Working;
    }

    // File is idle — any pending tool_use means Claude is waiting for user action
    // (tool permission approval or AskUserQuestion dialog).
    // Text-only last assistant entry means Claude finished its turn normally.
    let lines = read_tail_lines_reversed(&path);
    for line in &lines {
        if line.contains(",\"type\":\"assistant\"") {
            return if line.contains("\"type\":\"tool_use\"") {
                SessionStatus::WaitingForInput
            } else {
                SessionStatus::Paused
            };
        }
        if line.contains(",\"type\":\"user\"") {
            return SessionStatus::Working;
        }
    }
    SessionStatus::Paused
}

/// Collect all active + recent sessions.
pub fn get_sessions() -> Vec<Session> {
    let base = projects_dir();
    let pids = get_claude_pids();
    let mut sessions: Vec<Session> = vec![];
    let mut seen_dirs: std::collections::HashSet<String> = std::collections::HashSet::new();

    // Active processes
    for pid in &pids {
        let cwd = get_cwd_for_pid(*pid).unwrap_or_default();
        let project_dir = if cwd.is_empty() {
            None
        } else {
            find_project_dir(&base, &cwd)
        };

        let label = project_dir
            .as_deref()
            .map(label_from_dir_name)
            .unwrap_or_else(|| {
                if cwd.is_empty() {
                    format!("PID {}", pid)
                } else {
                    Path::new(&cwd)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| cwd.clone())
                }
            });

        let (session_id, last_active_ms) = project_dir
            .as_deref()
            .and_then(|d| latest_jsonl(&base.join(d)))
            .map(|(sid, ms)| (Some(sid), Some(ms)))
            .unwrap_or((None, None));

        if let Some(ref d) = project_dir {
            seen_dirs.insert(d.clone());
        }

        let status = match (&project_dir, &session_id) {
            (Some(d), Some(sid)) => detect_status(d, sid, &base),
            _ => SessionStatus::Unknown,
        };

        sessions.push(Session {
            pid: Some(*pid),
            cwd: cwd.clone(),
            project_dir: project_dir.unwrap_or_default(),
            label,
            session_id,
            last_active_ms,
            is_active: true,
            status,
        });
    }

    // Recent inactive project dirs (last 7 days)
    let cutoff_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
        .saturating_sub(7 * 24 * 60 * 60 * 1000);

    for dir in all_project_dirs(&base) {
        if seen_dirs.contains(&dir) {
            continue;
        }
        if let Some((session_id, mtime)) = latest_jsonl(&base.join(&dir)) {
            if mtime < cutoff_ms {
                continue;
            }
            sessions.push(Session {
                pid: None,
                cwd: String::new(),
                project_dir: dir.clone(),
                label: label_from_dir_name(&dir),
                session_id: Some(session_id),
                last_active_ms: Some(mtime),
                is_active: false,
                status: SessionStatus::Unknown,
            });
        }
    }

    // Sort: active first, then by last_active_ms desc
    sessions.sort_by(|a, b| {
        b.is_active
            .cmp(&a.is_active)
            .then_with(|| b.last_active_ms.cmp(&a.last_active_ms))
    });

    sessions
}

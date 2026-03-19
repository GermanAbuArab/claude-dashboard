use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

use crate::utils::path_encoder::{dir_matches_cwd, label_from_dir_name};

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
    pub profile: String,
    pub label: String,
    pub session_id: Option<String>,
    pub last_active_ms: Option<u64>,
    pub is_active: bool,
    pub status: SessionStatus,
    pub context_tokens: Option<u64>,
    pub context_percent: Option<f32>,
}

/// A Claude config directory that contains a `projects/` subdir.
struct ProfileProjects {
    /// e.g. "roku", "personal", "blend", or "default"
    name: String,
    /// absolute path to the `projects/` subdir
    base: PathBuf,
}

/// Derive a human-readable profile name from a `.claude*` directory name.
fn profile_name(dir_name: &str) -> String {
    if dir_name == ".claude" {
        "default".to_string()
    } else {
        dir_name
            .strip_prefix(".claude-")
            .unwrap_or(dir_name)
            .to_string()
    }
}

/// Scan `~` for all `.claude` and `.claude-*` directories that contain a `projects/` subdir.
fn all_profile_projects() -> Vec<ProfileProjects> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let home_path = Path::new(&home);
    let mut profiles = vec![];
    let entries = match fs::read_dir(home_path) {
        Ok(e) => e,
        Err(_) => return profiles,
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name != ".claude" && !name.starts_with(".claude-") {
            continue;
        }
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let projects = path.join("projects");
        if projects.is_dir() {
            profiles.push(ProfileProjects {
                name: profile_name(&name),
                base: projects,
            });
        }
    }
    profiles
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

/// Detect which profile a Claude process is using by checking which history.jsonl it has open.
/// Returns the profile name (e.g., "roku", "personal", "default") or None if not found.
fn get_profile_for_pid(pid: u32) -> Option<String> {
    let output = Command::new("lsof")
        .args(["-p", &pid.to_string()])
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Look for lines containing "history.jsonl"
    for line in stdout.lines() {
        if !line.contains("history.jsonl") {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() <= 8 {
            continue;
        }
        // Extract the full path (from column 8 onwards)
        let path = parts[8..].join(" ");

        // Extract profile from path like "/Users/foo/.claude-roku/history.jsonl"
        if let Some(home_idx) = path.rfind("/.claude") {
            let after_claude = &path[home_idx + 8..]; // skip "/.claude" → "-roku/history.jsonl" or "/history.jsonl"
            if after_claude.starts_with('-') {
                // .claude-roku/history.jsonl → extract "roku"
                if let Some(slash_idx) = after_claude.find('/') {
                    return Some(after_claude[1..slash_idx].to_string());
                }
            } else if after_claude.starts_with('/') {
                // Just .claude/history.jsonl → default profile
                return Some("default".to_string());
            }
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

/// List all project directory names under a given projects base dir.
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

/// Count total input tokens from a session's .jsonl file.
/// Reads the entire file and sums up all input_tokens from usage blocks.
fn count_session_tokens(project_dir: &str, session_id: &str, base: &Path) -> Option<u64> {
    let path = base.join(project_dir).join(format!("{}.jsonl", session_id));
    let content = fs::read_to_string(&path).ok()?;

    let mut total_tokens = 0u64;
    for line in content.lines() {
        // Look for "input_tokens": number in each line
        if let Some(start) = line.find("\"input_tokens\":") {
            let after = &line[start + 15..];
            let end = after.find(|c: char| !c.is_numeric()).unwrap_or(after.len());
            if let Ok(tokens) = after[..end].trim().parse::<u64>() {
                total_tokens += tokens;
            }
        }
    }

    if total_tokens > 0 {
        Some(total_tokens)
    } else {
        None
    }
}

/// Determine session status by scanning the last conversation entries.
///
/// Skips non-conversation event types (progress, summary, system, etc.)
/// and inspects the most recent "user" or "assistant" outer-level entry.
///
///   mtime < 1s                                                              → Working
///   Last outer type == "assistant" with any tool_use in content            → WaitingForInput
///     (covers both AskUserQuestion dialogs and Bash/tool permission prompts)
///   Last outer type == "assistant" with text-only content                  → Paused
///   Last outer type == "user"                                               → Working
fn detect_status(project_dir: &str, session_id: &str, base: &Path) -> SessionStatus {
    let path = base.join(project_dir).join(format!("{}.jsonl", session_id));

    // If the file was written in the last second, Claude is actively streaming
    let age_ms = fs::metadata(&path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.elapsed().ok())
        .map(|d| d.as_millis())
        .unwrap_or(u128::MAX);

    if age_ms < 1000 {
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

/// Collect all active sessions (only show processes with PIDs).
pub fn get_sessions() -> Vec<Session> {
    let profiles = all_profile_projects();
    let pids = get_claude_pids();
    let mut sessions: Vec<Session> = vec![];
    // Track (profile, project_dir) pairs already added from active processes
    let mut seen: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();

    // Active processes — detect profile from open history.jsonl, then match CWD
    for pid in &pids {
        let cwd = get_cwd_for_pid(*pid).unwrap_or_default();

        // Detect which profile this process is using by checking open history.jsonl
        let detected_profile = get_profile_for_pid(*pid);

        // Find the profile and project dir
        let matched = if let Some(ref prof) = detected_profile {
            // Find the profile with this name
            profiles.iter().find(|p| &p.name == prof).and_then(|p| {
                if cwd.is_empty() {
                    None
                } else {
                    find_project_dir(&p.base, &cwd).map(|d| (&p.name, &p.base, d))
                }
            })
        } else if !cwd.is_empty() {
            // Fallback: search all profiles
            profiles
                .iter()
                .find_map(|p| find_project_dir(&p.base, &cwd).map(|d| (&p.name, &p.base, d)))
        } else {
            None
        };

        let (profile_name, base, project_dir_opt) = match matched {
            Some((name, base, dir)) => (name.clone(), base.clone(), Some(dir)),
            None => (
                detected_profile.unwrap_or_else(|| "default".to_string()),
                // Use first profile's base as fallback
                profiles
                    .first()
                    .map(|p| p.base.clone())
                    .unwrap_or_else(|| PathBuf::from("/tmp")),
                None,
            ),
        };

        // Skip if we've already added a session for this (profile, project_dir)
        if let Some(ref d) = project_dir_opt {
            let key = (profile_name.clone(), d.clone());
            if seen.contains(&key) {
                continue;
            }
            seen.insert(key);
        }

        let label = project_dir_opt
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

        let (session_id, last_active_ms) = project_dir_opt
            .as_deref()
            .and_then(|d| latest_jsonl(&base.join(d)))
            .map(|(sid, ms)| (Some(sid), Some(ms)))
            .unwrap_or((None, None));

        let status = match (&project_dir_opt, &session_id) {
            (Some(d), Some(sid)) => detect_status(d, sid, &base),
            _ => SessionStatus::Unknown,
        };

        // Calculate context usage
        let context_tokens = match (&project_dir_opt, &session_id) {
            (Some(d), Some(sid)) => count_session_tokens(d, sid, &base),
            _ => None,
        };

        let context_percent = context_tokens.map(|tokens| {
            // Sonnet 4.5 has 200K context limit
            (tokens as f32 / 200_000.0) * 100.0
        });

        sessions.push(Session {
            pid: Some(*pid),
            cwd: cwd.clone(),
            project_dir: project_dir_opt.unwrap_or_default(),
            profile: profile_name,
            label,
            session_id,
            last_active_ms,
            is_active: true,
            status,
            context_tokens,
            context_percent,
        });
    }

    // Skip inactive sessions - only show active processes

    // Sort: active first, then by last_active_ms desc
    sessions.sort_by(|a, b| {
        b.is_active
            .cmp(&a.is_active)
            .then_with(|| b.last_active_ms.cmp(&a.last_active_ms))
    });

    sessions
}

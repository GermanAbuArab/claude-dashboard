use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ContextInfo {
    pub used: u64,
    pub total: u64,
    pub ratio: f64,
}

#[derive(Deserialize)]
struct ContextFile {
    #[serde(default)]
    used: u64,
    #[serde(default)]
    total: u64,
    // Alternative field names
    #[serde(default, rename = "contextUsed")]
    context_used: u64,
    #[serde(default, rename = "contextTotal")]
    context_total: u64,
    #[serde(default, rename = "contextTokens")]
    context_tokens: u64,
    #[serde(default, rename = "maxTokens")]
    max_tokens: u64,
}

/// Read context info for a session from /tmp/claude-ctx-<session_id>.json.
/// Returns None if the file doesn't exist (between prompts).
pub fn get_context(session_id: &str) -> Option<ContextInfo> {
    let path = format!("/tmp/claude-ctx-{}.json", session_id);
    read_context_from_path(Path::new(&path))
}

fn read_context_from_path(path: &Path) -> Option<ContextInfo> {
    let content = fs::read_to_string(path).ok()?;
    let cf: ContextFile = serde_json::from_str(&content).ok()?;

    // Support multiple field naming conventions
    let used = if cf.used > 0 {
        cf.used
    } else if cf.context_used > 0 {
        cf.context_used
    } else {
        cf.context_tokens
    };

    let total = if cf.total > 0 {
        cf.total
    } else if cf.context_total > 0 {
        cf.context_total
    } else {
        cf.max_tokens
    };

    if total == 0 {
        return None;
    }

    let ratio = (used as f64 / total as f64).clamp(0.0, 1.0);
    Some(ContextInfo { used, total, ratio })
}

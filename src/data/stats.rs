use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct DailyActivity {
    pub date: String,
    pub message_count: u64,
    pub session_count: u64,
    pub tool_call_count: u64,
}

#[derive(Debug, Clone)]
pub struct TokenUsage {
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read: u64,
    pub cache_creation: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub daily_activity: Vec<DailyActivity>,
    pub token_usage: Vec<TokenUsage>,
    pub total_messages: u64,
    pub total_sessions: u64,
    /// Today's message count derived from history.jsonl tail
    pub today_messages: u64,
}

// ── Serde types ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StatsCache {
    #[serde(default)]
    daily_activity: Vec<DailyActivityRaw>,
    #[serde(default)]
    model_usage: HashMap<String, ModelUsageRaw>,
    #[serde(default)]
    total_messages: u64,
    #[serde(default)]
    total_sessions: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DailyActivityRaw {
    date: String,
    #[serde(default)]
    message_count: u64,
    #[serde(default)]
    session_count: u64,
    #[serde(default)]
    tool_call_count: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelUsageRaw {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    cache_read_input_tokens: u64,
    #[serde(default)]
    cache_creation_input_tokens: u64,
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Read stats from ~/.claude/stats-cache.json.
pub fn get_stats() -> Stats {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let cache_path = Path::new(&home).join(".claude").join("stats-cache.json");
    let history_path = Path::new(&home).join(".claude").join("history.jsonl");

    let mut stats = read_stats_cache(&cache_path);
    stats.today_messages = count_today_messages(&history_path);
    stats
}

fn read_stats_cache(path: &Path) -> Stats {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return Stats::default(),
    };
    let cache: StatsCache = match serde_json::from_str(&content) {
        Ok(c) => c,
        Err(_) => return Stats::default(),
    };

    let daily_activity: Vec<DailyActivity> = cache
        .daily_activity
        .into_iter()
        .map(|d| DailyActivity {
            date: d.date,
            message_count: d.message_count,
            session_count: d.session_count,
            tool_call_count: d.tool_call_count,
        })
        .collect();

    let token_usage: Vec<TokenUsage> = cache
        .model_usage
        .into_iter()
        .map(|(model, u)| TokenUsage {
            model,
            input_tokens: u.input_tokens,
            output_tokens: u.output_tokens,
            cache_read: u.cache_read_input_tokens,
            cache_creation: u.cache_creation_input_tokens,
        })
        .collect();

    Stats {
        daily_activity,
        token_usage,
        total_messages: cache.total_messages,
        total_sessions: cache.total_sessions,
        today_messages: 0,
    }
}

/// Count messages from history.jsonl that have today's date.
/// Each line is a JSON object with a "timestamp" field.
fn count_today_messages(path: &Path) -> u64 {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return 0,
    };

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let mut count = 0u64;

    // Read last 2000 lines to avoid scanning huge files
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(2000);
    for line in &lines[start..] {
        if line.contains(&today) {
            count += 1;
        }
    }
    count
}

/// Return the last N daily activity entries, sorted oldest-first.
pub fn last_n_days(stats: &Stats, n: usize) -> Vec<&DailyActivity> {
    let total = stats.daily_activity.len();
    let start = total.saturating_sub(n);
    stats.daily_activity[start..].iter().collect()
}

/// Aggregate total input tokens across all models.
pub fn total_input_tokens(stats: &Stats) -> u64 {
    stats.token_usage.iter().map(|t| t.input_tokens).sum()
}

/// Aggregate total output tokens across all models.
pub fn total_output_tokens(stats: &Stats) -> u64 {
    stats.token_usage.iter().map(|t| t.output_tokens).sum()
}

/// Aggregate total cache read tokens across all models.
pub fn total_cache_read(stats: &Stats) -> u64 {
    stats.token_usage.iter().map(|t| t.cache_read).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_read_stats_cache() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("stats-cache.json");
        let json = r#"{
            "version": 1,
            "lastComputedDate": "2026-03-02",
            "dailyActivity": [
                {"date": "2026-02-25", "messageCount": 100, "sessionCount": 3, "toolCallCount": 20},
                {"date": "2026-03-02", "messageCount": 200, "sessionCount": 7, "toolCallCount": 40}
            ],
            "modelUsage": {
                "claude-sonnet-4-6": {
                    "inputTokens": 10000,
                    "outputTokens": 5000,
                    "cacheReadInputTokens": 50000,
                    "cacheCreationInputTokens": 20000
                }
            },
            "totalMessages": 300,
            "totalSessions": 10
        }"#;
        fs::write(&path, json).unwrap();

        let stats = read_stats_cache(&path);
        assert_eq!(stats.daily_activity.len(), 2);
        assert_eq!(stats.total_messages, 300);
        assert_eq!(total_input_tokens(&stats), 10000);
        assert_eq!(total_output_tokens(&stats), 5000);
    }

    #[test]
    fn test_last_n_days() {
        let stats = Stats {
            daily_activity: vec![
                DailyActivity {
                    date: "2026-02-25".into(),
                    message_count: 10,
                    session_count: 1,
                    tool_call_count: 2,
                },
                DailyActivity {
                    date: "2026-02-26".into(),
                    message_count: 20,
                    session_count: 2,
                    tool_call_count: 4,
                },
                DailyActivity {
                    date: "2026-02-27".into(),
                    message_count: 30,
                    session_count: 3,
                    tool_call_count: 6,
                },
            ],
            ..Default::default()
        };
        let days = last_n_days(&stats, 2);
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].date, "2026-02-26");
    }
}

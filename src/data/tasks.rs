use std::fs;
use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub subject: String,
    #[serde(default)]
    pub active_form: Option<String>,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub description: Option<String>,
}

fn default_status() -> String {
    "pending".to_string()
}

impl Task {
    pub fn status_icon(&self) -> &'static str {
        match self.status.as_str() {
            "completed" => "✓",
            "in_progress" => "→",
            "deleted" => "✗",
            _ => "○",
        }
    }
}

/// Read all tasks for a given session ID from ~/.claude/tasks/<session_id>/*.json
pub fn get_tasks_for_session(session_id: &str) -> Vec<Task> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let dir = Path::new(&home)
        .join(".claude")
        .join("tasks")
        .join(session_id);

    read_tasks_from_dir(&dir)
}

fn read_tasks_from_dir(dir: &Path) -> Vec<Task> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return vec![],
    };

    let mut tasks: Vec<Task> = entries
        .flatten()
        .filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false))
        .filter_map(|e| {
            let content = fs::read_to_string(e.path()).ok()?;
            serde_json::from_str::<Task>(&content).ok()
        })
        .filter(|t| t.status != "deleted")
        .collect();

    // Sort by numeric id if possible, otherwise lexicographic
    tasks.sort_by(|a, b| {
        let ai = a.id.parse::<u64>().unwrap_or(u64::MAX);
        let bi = b.id.parse::<u64>().unwrap_or(u64::MAX);
        ai.cmp(&bi)
    });

    tasks
}

/// Return the currently active task (in_progress), or the first pending one.
pub fn current_task(tasks: &[Task]) -> Option<&Task> {
    tasks
        .iter()
        .find(|t| t.status == "in_progress")
        .or_else(|| tasks.iter().find(|t| t.status == "pending"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn make_task_file(dir: &Path, id: &str, subject: &str, status: &str) {
        let path = dir.join(format!("{}.json", id));
        let json = serde_json::json!({
            "id": id,
            "subject": subject,
            "status": status,
        });
        fs::write(path, json.to_string()).unwrap();
    }

    #[test]
    fn test_read_tasks() {
        let tmp = TempDir::new().unwrap();
        make_task_file(tmp.path(), "1", "First task", "completed");
        make_task_file(tmp.path(), "2", "Second task", "in_progress");
        make_task_file(tmp.path(), "3", "Third task", "pending");

        let tasks = read_tasks_from_dir(tmp.path());
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[0].id, "1");
        assert_eq!(tasks[1].status, "in_progress");
    }

    #[test]
    fn test_current_task_prefers_in_progress() {
        let tasks = vec![
            Task {
                id: "1".into(),
                subject: "A".into(),
                active_form: None,
                status: "pending".into(),
                description: None,
            },
            Task {
                id: "2".into(),
                subject: "B".into(),
                active_form: Some("Doing B".into()),
                status: "in_progress".into(),
                description: None,
            },
        ];
        assert_eq!(current_task(&tasks).unwrap().id, "2");
    }

    #[test]
    fn test_deleted_tasks_excluded() {
        let tmp = TempDir::new().unwrap();
        make_task_file(tmp.path(), "1", "Deleted", "deleted");
        make_task_file(tmp.path(), "2", "Live", "pending");

        let tasks = read_tasks_from_dir(tmp.path());
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].id, "2");
    }
}

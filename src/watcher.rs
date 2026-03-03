use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

/// Start a background file watcher for Claude data directories.
/// Returns a channel receiver — send `()` when files change.
/// The caller should poll this receiver and trigger a refresh.
pub fn start_watcher() -> Receiver<()> {
    let (event_tx, event_rx) = mpsc::channel::<()>();

    thread::spawn(move || {
        let (notify_tx, notify_rx) = mpsc::channel();

        let mut watcher: RecommendedWatcher =
            match notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
                if res.is_ok() {
                    let _ = notify_tx.send(());
                }
            }) {
                Ok(w) => w,
                Err(_) => return,
            };

        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());

        // Watch ~/.claude/tasks/ for task file changes
        let tasks_dir = Path::new(&home).join(".claude").join("tasks");
        let _ = watcher.watch(&tasks_dir, RecursiveMode::Recursive);

        // Watch ~/.claude/projects/ for new/updated jsonl files
        let projects_dir = Path::new(&home).join(".claude").join("projects");
        let _ = watcher.watch(&projects_dir, RecursiveMode::Recursive);

        // Watch /tmp for claude-ctx-*.json files
        let tmp_dir = Path::new("/tmp");
        let _ = watcher.watch(tmp_dir, RecursiveMode::NonRecursive);

        // Debounce: coalesce rapid events into a single notification
        loop {
            match notify_rx.recv_timeout(Duration::from_millis(500)) {
                Ok(()) => {
                    // Drain any pending events within 100ms debounce window
                    while notify_rx.recv_timeout(Duration::from_millis(100)).is_ok() {}
                    let _ = event_tx.send(());
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
            }
        }
    });

    event_rx
}

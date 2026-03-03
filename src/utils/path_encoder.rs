use std::path::{Path, PathBuf};

/// Convert an absolute workspace path to the directory name Claude uses
/// under ~/.claude/projects/.
///
/// Rules (confirmed from real data):
///   - Leading `/` is dropped (becomes leading `-`)
///   - Each `/` becomes `-`
///   - Spaces become `-`
///
/// Example: /Users/foo/proyectos/Claude Dashboard
///       => -Users-foo-proyectos-Claude-Dashboard
pub fn encode_workspace_path(workspace_path: &str) -> String {
    let stripped = workspace_path.trim_end_matches('/');
    stripped.replace(['/', ' '], "-")
}

#[allow(dead_code)]
/// Return the ~/.claude/projects/<encoded> path for a workspace dir.
pub fn projects_dir_for_workspace(workspace_path: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let encoded = encode_workspace_path(workspace_path);
    Path::new(&home)
        .join(".claude")
        .join("projects")
        .join(encoded)
}

/// Given a project dir name, return the last 1-2 path components as a label.
/// E.g. `-Users-foo-proyectos-Claude-Dashboard` → `proyectos/Claude Dashboard`
///
/// Note: we can't perfectly reconstruct spaces vs slashes, so we heuristically
/// use the last 2 dash-segments as the label.
pub fn label_from_dir_name(dir_name: &str) -> String {
    // Strip leading dash, split on `-`
    let trimmed = dir_name.trim_start_matches('-');
    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() >= 2 {
        // Last 2 segments separated by /
        let last_two = &parts[parts.len() - 2..];
        last_two.join("/")
    } else {
        parts.join("/")
    }
}

/// Check if a given project dir name matches a workspace cwd.
/// We encode the cwd and compare.
pub fn dir_matches_cwd(dir_name: &str, cwd: &str) -> bool {
    let encoded = encode_workspace_path(cwd);
    dir_name == encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_simple_path() {
        assert_eq!(encode_workspace_path("/Users/foo/bar"), "-Users-foo-bar");
    }

    #[test]
    fn test_encode_path_with_spaces() {
        assert_eq!(
            encode_workspace_path("/Users/foo/Claude Dashboard"),
            "-Users-foo-Claude-Dashboard"
        );
    }

    #[test]
    fn test_encode_trailing_slash() {
        assert_eq!(encode_workspace_path("/Users/foo/bar/"), "-Users-foo-bar");
    }

    #[test]
    fn test_label_from_dir_name() {
        // Spaces and slashes both encode as `-`, so last 2 dash-segments
        // of "-Users-foo-proyectos-Claude-Dashboard" are "Claude" / "Dashboard"
        let label = label_from_dir_name("-Users-foo-proyectos-Claude-Dashboard");
        assert_eq!(label, "Claude/Dashboard");

        let short = label_from_dir_name("-Users-foo-bar");
        assert_eq!(short, "foo/bar");
    }

    #[test]
    fn test_dir_matches_cwd() {
        assert!(dir_matches_cwd(
            "-Users-foo-Claude-Dashboard",
            "/Users/foo/Claude Dashboard"
        ));
        assert!(!dir_matches_cwd("-Users-foo-bar", "/Users/foo/baz"));
    }
}

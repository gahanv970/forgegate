use std::path::Path;
use std::process::Command;

/// Detected technology stack for a project.
#[derive(Debug, Clone, PartialEq)]
pub enum TechStack {
    Rust,
    Node,
    Python,
    Java,
    Go,
    Unknown,
}

/// Represents a scanned project entry, similar to ProjectEntry but populated
/// from a single folder scan rather than from the registry.
#[derive(Debug, Clone)]
pub struct ProjectEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    pub status: String,
    pub stack: TechStack,
    pub last_commit: Option<String>,
    pub gaps: Vec<String>,
}

impl ProjectEntry {
    /// Create a new ProjectEntry with default/unknown values.
    fn new(path: &Path) -> Self {
        let name = path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        // Use path as ID to avoid needing uuid crate
        let id = path.to_string_lossy().to_string();

        Self {
            id,
            name,
            path: path.to_string_lossy().to_string(),
            status: "Scanned".to_string(),
            stack: TechStack::Unknown,
            last_commit: None,
            gaps: Vec::new(),
        }
    }
}

/// Scan a project folder and return a ProjectEntry with detected information.
pub fn scan_project(path: &str) -> Result<ProjectEntry, String> {
    let p = Path::new(path);

    if !p.exists() {
        return Err(format!("Path does not exist: {}", path));
    }
    if !p.is_dir() {
        return Err(format!("Path is not a directory: {}", path));
    }

    let mut entry = ProjectEntry::new(p);

    // Detect tech stack by checking for manifest files
    // Priority order: Rust > Node > Python > Java > Go
    let stack = if p.join("Cargo.toml").exists() {
        TechStack::Rust
    } else if p.join("package.json").exists() {
        TechStack::Node
    } else if p.join("pyproject.toml").exists() {
        TechStack::Python
    } else if p.join("pom.xml").exists() {
        TechStack::Java
    } else if p.join("go.mod").exists() {
        TechStack::Go
    } else {
        TechStack::Unknown
    };
    entry.stack = stack;

    // Run git status --short gracefully
    let git_status = Command::new("git")
        .args(&["status", "--short"])
        .current_dir(path)
        .output();

    match git_status {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if stdout.trim().is_empty() {
                entry.gaps.push("No uncommitted changes".to_string());
            } else {
                entry.gaps.push("Uncommitted changes".to_string());
            }
            // Add gap if no STATE.md
            if !p.join("STATE.md").exists() {
                entry.gaps.push("Missing STATE.md".to_string());
            }
        }
        Ok(_) => {
            // git not available or not a repo
            entry.gaps.push("No git repo".to_string());
            if !p.join("STATE.md").exists() {
                entry.gaps.push("Missing STATE.md".to_string());
            }
        }
        Err(_) => {
            // git command failed
            entry.gaps.push("Git command failed".to_string());
            if !p.join("STATE.md").exists() {
                entry.gaps.push("Missing STATE.md".to_string());
            }
        }
    }

    // Get latest git log if available
    let git_log = Command::new("git")
        .args(&["log", "-1", "--oneline"])
        .current_dir(path)
        .output();

    match git_log {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if !stdout.trim().is_empty() {
                entry.last_commit = Some(stdout.trim().to_string());
            }
        }
        _ => {
            // git not available or failed - gracefully ignore
        }
    }

    Ok(entry)
}

/// Scan a project folder and return a Result<ProjectEntry, String>.
pub fn scan_project_folder(path: String) -> Result<ProjectEntry, String> {
    scan_project(&path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn make_temp_dir() -> std::path::PathBuf {
        // Create a temporary-style directory under OS temp dir
        let mut p = std::env::temp_dir();
        p.push("forgegate_test_scanner");
        let _ = std::fs::create_dir_all(&p);
        p
    }

    #[test]
    fn test_scan_project_with_package_json_creates_node_stack() {
        let dir = make_temp_dir();
        let mut p = dir.clone();
        p.push("package.json");
        std::fs::write(&p, r#"{"name": "test"}"#).unwrap();

        let result = scan_project(dir.to_string_lossy().as_ref());
        assert!(result.is_ok());
        let entry = result.unwrap();
        assert_eq!(entry.stack, TechStack::Node);
    }

    #[test]
    fn test_scan_project_with_cargo_toml_creates_rust_stack() {
        let dir = make_temp_dir();
        let mut p = dir.clone();
        p.push("Cargo.toml");
        std::fs::write(&p, r#"[package]"#).unwrap();

        let result = scan_project(dir.to_string_lossy().as_ref());
        assert!(result.is_ok());
        let entry = result.unwrap();
        assert_eq!(entry.stack, TechStack::Rust);
    }

    #[test]
    fn test_scan_project_nonexistent_returns_error() {
        let result = scan_project("/nonexistent/path/that/does/not/exist");
        assert!(result.is_err());
    }

    #[test]
    fn test_scan_project_gaps_includes_missing_state_md() {
        let dir = make_temp_dir();
        // No manifest files, no STATE.md
        let result = scan_project(dir.to_string_lossy().as_ref());
        assert!(result.is_ok());
        let entry = result.unwrap();
        assert_eq!(entry.stack, TechStack::Unknown);
        assert!(entry.gaps.iter().any(|g| g == "Missing STATE.md"));
    }

    #[test]
    fn test_scan_project_with_state_md_no_gap() {
        let dir = make_temp_dir();
        let mut p = dir.clone();
        p.push("STATE.md");
        std::fs::write(&p, "# State").unwrap();

        let result = scan_project(dir.to_string_lossy().as_ref());
        assert!(result.is_ok());
        let entry = result.unwrap();
        assert!(!entry.gaps.iter().any(|g| g == "Missing STATE.md"));
    }

    #[test]
    fn test_make_temp_dir_creates_directory() {
        let dir = make_temp_dir();
        assert!(dir.exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
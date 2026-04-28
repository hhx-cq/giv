//! Initialize command - creates a new Giv repository

use crate::core::repository::Repository;
use anyhow::Context;
use crate::error::Result;

/// Get the current working directory with fallback heuristics
fn get_working_directory() -> std::path::PathBuf {
    // First try standard current_dir
    if let Ok(cwd) = std::env::current_dir() {
        // FIRST: Check if .giv exists at current directory (highest priority)
        if cwd.join(".giv").is_dir() {
            return cwd;
        }

        // SECOND: Check if cwd contains typical project files (Cargo.toml, package.json, etc.)
        let has_project = cwd.join("Cargo.toml").exists()
            || cwd.join("package.json").exists()
            || cwd.join(".git").exists()
            || cwd.join("src").exists();

        if has_project {
            return cwd;
        }

        // THIRD: Try parent directories for a valid project root
        let mut current = cwd.as_path();
        while let Some(parent) = current.parent() {
            let parent_path = std::path::PathBuf::from(parent);
            if parent_path.join("Cargo.toml").exists()
                || parent_path.join("package.json").exists()
                || parent_path.join(".git").exists()
                || parent_path.join("src").exists()
            {
                eprintln!("Note: Using project root at {:?}", parent_path);
                return parent_path;
            }
            current = parent;
        }

        // FOURTH: Return cwd as-is
        return cwd;
    }

    // Fallback to executable directory (should rarely happen)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.to_path_buf();
        }
    }

    std::path::PathBuf::from(".")
}

/// Execute repository initialization
pub async fn execute(path: Option<std::path::PathBuf>) -> Result<()> {
    let repo_path = if let Some(p) = path {
        p
    } else {
        let cwd = get_working_directory();
        eprintln!("DEBUG: Using working_dir = {:?}", cwd);
        cwd
    };

    // Check if .giv already exists at this exact location
    let giv_dir = repo_path.join(".giv");
    if giv_dir.exists() {
        anyhow::bail!("Repository already initialized at {:?}", repo_path);
    }

    // Check if we're inside an existing repository by walking up parent directories
    let mut current = repo_path.as_path();
    while let Some(parent) = current.parent() {
        if parent.join(".giv").exists() {
            anyhow::bail!(
                "Already inside a Giv repository at '{:?}'. Navigate to a different directory to create a new repository.",
                parent
            );
        }
        current = parent;
    }

    let repo = Repository::init(&repo_path)
        .await
        .context("Failed to initialize repository")?;

    println!("Initialized empty Giv repository at {:?}", repo.path());

    repo.create_branch("main")
        .await
        .context("Failed to create main branch")?;

    println!("Created initial branch: main");

    let worktree_dir = repo_path.join(".giv").join("worktrees");
    std::fs::create_dir_all(&worktree_dir)
        .context("Failed to create worktrees directory")?;

    println!("Ready for version control!");

    Ok(())
}

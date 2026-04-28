//! Initialize command - creates a new Giv repository

use crate::core::repository::Repository;
use anyhow::Context;
use crate::error::Result;

/// Get the current working directory - prefers the actual command-line directory
fn get_working_directory() -> std::path::PathBuf {
    // ALWAYS use the actual current working directory from the command line
    // This is critical for proper directory handling when user specifies a path
    if let Ok(cwd) = std::env::current_dir() {
        return cwd;
    }

    // Fallback only if current_dir fails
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

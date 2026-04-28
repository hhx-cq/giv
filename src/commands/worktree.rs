//! Worktree commands for physical branch isolation
//!
//! Each AI terminal gets its own worktree directory with complete file isolation.
//! Unlike Git worktrees, Giv worktrees are completely independent with their own .giv store.

use crate::cli::WorktreeCommands;
use crate::core::repository::Repository;
use crate::error::{GivError, Result};
use anyhow::Context;
use std::collections::HashMap;
use std::fs;

/// Execute worktree command
pub async fn execute(subcommand: WorktreeCommands) -> Result<()> {
    match subcommand {
        WorktreeCommands::Start { name, base } => start_worktree(name, base).await,
        WorktreeCommands::List => list_worktrees().await,
        WorktreeCommands::Finish { name } => finish_worktree(name).await,
        WorktreeCommands::Clean => clean_worktrees().await,
    }
}

/// Start a new worktree (create a new isolated workspace for a branch)
async fn start_worktree(name: String, base: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    let repo_path = repo.path();
    
    let base_branch = base.unwrap_or_else(|| "main".to_string());
    
    // Create worktrees directory
    let worktrees_dir = repo_path.join("worktrees");
    fs::create_dir_all(&worktrees_dir)?;
    
    let worktree_path = worktrees_dir.join(&name);
    
    // Check if worktree already exists
    if worktree_path.exists() {
        if worktree_path.join(".giv").exists() {
            println!("Worktree '{}' already exists at {:?}", name, worktree_path);
            println!("To enter: cd {:?}", worktree_path);
            return Ok(());
        } else {
            return Err(GivError::Other(format!(
                "Path '{}' exists but is not a valid worktree", worktree_path.display()
            )).into());
        }
    }
    
    // Check if base branch exists
    let branches = repo.list_branches().await?;
    if !branches.iter().any(|b| b.name == base_branch) {
        return Err(GivError::BranchNotFound(base_branch).into());
    }
    
    // Get base branch's head commit for snapshot
    let base_branch_info = repo.repo_store().load_branch(&base_branch)
        .ok();
    
    // Create worktree directory
    fs::create_dir_all(&worktree_path)?;
    
    // Copy project files from base branch's snapshot first
    if let Some(ref branch) = base_branch_info {
        if let Some(head) = &branch.head {
            if let Ok(Some(snapshot)) = repo.repo_store().load_snapshot(head) {
                for file in &snapshot.files {
                    let file_path = worktree_path.join(&file.path);
                    if let Some(parent) = file_path.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    if let Ok(content) = repo.object_store().get(&file.blob_id).await {
                        if let Some(blob) = content.as_blob() {
                            fs::write(&file_path, blob)?;
                        }
                    }
                }
            }
        }
    }
    
    // Copy .gitignore if it doesn't exist
    let gitignore = worktree_path.join(".gitignore");
    if !gitignore.exists() {
        let parent_gitignore = repo_path.join(".gitignore");
        if parent_gitignore.exists() {
            fs::copy(&parent_gitignore, &gitignore)?;
        } else {
            fs::write(&gitignore, "target/\n*.o\n")?;
        }
    }
    
    // Now initialize the .giv store (this creates all necessary files)
    let worktree_repo = Repository::init(&worktree_path).await?;
    
    // Switch from main branch to the named branch
    worktree_repo.create_branch(&name).await?;
    
    // Save worktree metadata
    let base_name = base_branch_info.as_ref().map(|b| b.name.as_str()).unwrap_or("main");
    save_worktree_metadata(repo_path, &name, &worktree_path, base_name)?;
    
    println!();
    println!("Worktree '{}' is ready!", name);
    println!("Location: {:?}", worktree_path);
    println!();
    println!("To enter this workspace:");
    println!("  cd {:?}", worktree_path);
    println!();
    println!("This workspace has:");
    println!("  - Complete file isolation from other terminals");
    println!("  - Independent Giv store (.giv directory)");
    println!("  - Based on branch '{}'", base_name);
    println!();
    println!("Inside this worktree, use giv commands normally.");
    
    Ok(())
}

/// List all worktrees
async fn list_worktrees() -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    let repo_path = repo.path();
    let worktrees_dir = repo_path.join("worktrees");
    
    println!("Giv Worktrees in {}:\n", repo_path.display());
    
    if !worktrees_dir.exists() {
        println!("  No worktrees found.");
        println!("  Create one with: giv worktree start <name>");
        return Ok(());
    }
    
    let mut found = false;
    for entry in fs::read_dir(&worktrees_dir)? {
        let entry = entry?;
        if entry.path().is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            let worktree_path = entry.path();
            
            // Check if it's a valid Giv worktree
            if worktree_path.join(".giv").exists() {
                found = true;
                
                // Try to get current branch
                let branch_name = if let Ok(worktree_repo) = Repository::open(&worktree_path).await {
                    worktree_repo.get_current_branch().await.unwrap_or_else(|_| "unknown".to_string())
                } else {
                    "unknown".to_string()
                };
                
                println!("  {} -> {:?} [branch: {}]", name, worktree_path, branch_name);
            }
        }
    }
    
    if !found {
        println!("  No valid worktrees found.");
    }
    
    println!();
    println!("To enter a worktree: cd <path>");
    println!("To create a worktree: giv worktree start <name>");
    
    Ok(())
}

/// Finish a worktree (merge branch and optionally clean up)
async fn finish_worktree(name: String) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    let repo_path = repo.path();
    
    let worktree_path = repo_path.join("worktrees").join(&name);
    
    if !worktree_path.exists() {
        return Err(GivError::Other(format!(
            "Worktree '{}' does not exist", name
        )).into());
    }
    
    if !worktree_path.join(".giv").exists() {
        return Err(GivError::Other(format!(
            "'{}' is not a valid Giv worktree", name
        )).into());
    }
    
    // Open worktree repo and get its branch info
    let worktree_repo = Repository::open(&worktree_path).await?;
    let branches = worktree_repo.list_branches().await?;
    
    // Find the current branch
    let current_branch = branches.iter()
        .find(|b| b.is_current)
        .map(|b| b.name.clone())
        .unwrap_or_else(|| name.clone());
    
    let worktree_head = branches.iter()
        .find(|b| b.is_current)
        .and_then(|b| b.head.clone())
        .unwrap_or_default();
    
    println!("Finishing worktree '{}'...", name);
    println!();
    println!("Worktree branch: {}", current_branch);
    println!("Worktree head:   {}", worktree_head.chars().take(8).collect::<String>());
    println!();
    
    // Get changes from worktree
    let worktree_branch = worktree_repo.repo_store().load_branch(&current_branch)?;
    let parent_branch = worktree_branch.parent.clone().unwrap_or_else(|| "main".to_string());
    
    // Get the parent repository's branch info
    let parent_branch_info = repo.repo_store().load_branch(&parent_branch)?;
    let parent_head = parent_branch_info.head.as_deref().unwrap_or("");
    
    println!("Parent branch:   {}", parent_branch);
    println!("Parent head:     {}", parent_head.chars().take(8).collect::<String>());
    println!();
    
    // Check for conflicts
    if let Some(ref head) = worktree_branch.head {
        if let Ok(Some(worktree_snapshot)) = worktree_repo.repo_store().load_snapshot(head) {
            let parent_snapshot = if !parent_head.is_empty() {
                repo.repo_store().load_snapshot(parent_head).ok().flatten()
            } else {
                None
            };
            
            let mut conflicts = Vec::new();
            
            // Build file maps
            let mut parent_files: HashMap<String, String> = HashMap::new();
            if let Some(ref snap) = parent_snapshot {
                for file in &snap.files {
                    parent_files.insert(file.path.to_string_lossy().to_string(), file.blob_id.clone());
                }
            }
            
            let mut worktree_files: HashMap<String, String> = HashMap::new();
            for file in &worktree_snapshot.files {
                worktree_files.insert(file.path.to_string_lossy().to_string(), file.blob_id.clone());
            }
            
            // Find conflicts (files modified in both branches)
            for (path, wt_blob) in &worktree_files {
                if let Some(parent_blob) = parent_files.get(path) {
                    if parent_blob != wt_blob {
                        conflicts.push(path.clone());
                    }
                }
            }
            
            if !conflicts.is_empty() {
                println!("⚠️  Conflicts detected in {} files:", conflicts.len());
                for conflict in &conflicts {
                    println!("  - {}", conflict);
                }
                println!();
                println!("Resolve conflicts manually, then use:");
                println!("  giv merge {} -s {}", name, current_branch);
                return Ok(());
            }
        }
    }
    
    // Perform merge by copying worktree files to parent
    println!("Merging changes from '{}' into '{}'...", current_branch, parent_branch);
    
    // Load worktree's current branch head
    if let Some(ref head) = worktree_branch.head {
        if let Ok(Some(snapshot)) = worktree_repo.repo_store().load_snapshot(head) {
            // Copy all files from worktree snapshot to parent
            for file in &snapshot.files {
                let source_path = worktree_path.join(&file.path);
                let dest_path = repo_path.join(&file.path);
                
                // Ensure parent directory exists
                if let Some(parent) = dest_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                
                // Copy file if it exists in worktree
                if source_path.exists() {
                    fs::copy(&source_path, &dest_path)?;
                } else {
                    // File was deleted in worktree, delete from parent
                    if dest_path.exists() {
                        fs::remove_file(&dest_path)?;
                    }
                }
            }
            
            println!();
            println!("Files copied:");
            for file in &snapshot.files {
                println!("  {}", file.path.display());
            }
        }
    }
    
    // Stage all changes in the parent repository
    println!();
    println!("Staging all changes...");
    repo.stage_all().await?;
    
    // Remove worktree metadata
    let metadata_path = repo_path.join(".giv").join("worktrees").join(format!("{}.json", name));
    if metadata_path.exists() {
        fs::remove_file(&metadata_path)?;
    }
    
    println!();
    println!("✓ Worktree '{}' finished successfully!", name);
    println!();
    println!("Changes have been staged in the parent repository.");
    println!("Review with 'giv status' and commit with 'giv commit -m \"message\"'");
    
    Ok(())
}

/// Clean up orphaned worktree directories
async fn clean_worktrees() -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    let repo_path = repo.path();
    let worktrees_dir = repo_path.join("worktrees");
    
    if !worktrees_dir.exists() {
        println!("No worktrees directory found.");
        return Ok(());
    }
    
    println!("Scanning worktrees in {:?}...", worktrees_dir);
    
    let mut orphaned = Vec::new();
    let mut valid = Vec::new();
    
    for entry in fs::read_dir(&worktrees_dir)? {
        let entry = entry?;
        if entry.path().is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            let worktree_path = entry.path();
            
            if worktree_path.join(".giv").exists() {
                valid.push((name, worktree_path));
            } else {
                orphaned.push((name, worktree_path));
            }
        }
    }
    
    println!();
    println!("Valid Giv worktrees: {}", valid.len());
    for (name, path) in &valid {
        println!("  {} -> {:?}", name, path);
    }
    
    println!();
    println!("Orphaned directories: {}", orphaned.len());
    for (name, path) in &orphaned {
        println!("  {} -> {:?}", name, path);
    }
    
    if !orphaned.is_empty() {
        println!();
        println!("To remove orphaned directories:");
        for (name, _) in &orphaned {
            println!("  rm -rf <parent>/worktrees/{}", name);
        }
    }
    
    Ok(())
}

/// Save worktree metadata for tracking
fn save_worktree_metadata(repo_path: &std::path::Path, name: &str, path: &std::path::Path, base: &str) -> Result<()> {
    let metadata_dir = repo_path.join(".giv").join("worktrees");
    fs::create_dir_all(&metadata_dir)?;
    
    let metadata_path = metadata_dir.join(format!("{}.json", name));
    let metadata = serde_json::json!({
        "name": name,
        "path": path.to_string_lossy().to_string(),
        "base_branch": base,
        "created_at": chrono::Utc::now().to_rfc3339(),
    });
    
    fs::write(&metadata_path, serde_json::to_string_pretty(&metadata)?)?;
    
    Ok(())
}

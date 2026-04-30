//! Status command - show working tree status

use crate::core::repository::Repository;
use anyhow::Context;
use crate::error::Result;

/// Execute status command
pub async fn execute(virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;

    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch.clone()));
        let _ = repo.setup_virtual_branch_workdir(&branch).await;
    }

    let current_branch = repo.get_effective_branch().await?;
    let staged = repo.get_staged_files().await?;
    let modified = repo.get_modified_files().await?;
    let untracked = repo.get_untracked_files().await?;

    println!("On branch {}\n", current_branch);

    if !staged.is_empty() {
        println!("Changes to be committed:");
        for file in &staged {
            println!("  (staged)  {}", file.display());
        }
        println!();
    }

    if !modified.is_empty() {
        println!("Changes not staged for commit:");
        for file in &modified {
            println!("  (modified) {}", file.display());
        }
        println!();
    }

    if !untracked.is_empty() {
        println!("Untracked files:");
        for file in &untracked {
            println!("  {}", file.display());
        }
        println!();
    }

    if staged.is_empty() && modified.is_empty() && untracked.is_empty() {
        println!("No changes. Working tree clean.");
    }

    Ok(())
}

//! Log command - show commit history

use crate::core::repository::Repository;
use anyhow::Context;
use crate::error::Result;

/// Execute log command
pub async fn execute(limit: usize, virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }

    let commits = repo.get_commit_history(limit).await?;

    if commits.is_empty() {
        println!("No commits yet.");
        return Ok(());
    }

    for (i, commit) in commits.iter().enumerate() {
        if i > 0 {
            println!();
        }
        println!(
            "commit {} ({})",
            &commit.id[..8],
            commit.timestamp.format("%Y-%m-%d %H:%M:%S")
        );
        println!("Author: {}", commit.author);
        println!();
        println!("    {}", commit.message);
    }

    Ok(())
}

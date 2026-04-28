//! Branch management commands

use crate::cli::BranchCommands;
use crate::core::repository::Repository;
use crate::error::Result;
use anyhow::Context;

/// Execute branch command
pub async fn execute(subcommand: BranchCommands, virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }

    match subcommand {
        BranchCommands::List => list(&repo).await?,
        BranchCommands::Create { name, from } => create(&repo, &name, &from).await?,
        BranchCommands::Switch { name } => switch(&repo, &name).await?,
        BranchCommands::Delete { name, force } => delete(&repo, &name, force).await?,
        BranchCommands::Diff { branch1, branch2 } => diff(&repo, &branch1, &branch2).await?,
    }

    Ok(())
}

/// List all branches
async fn list(repo: &Repository) -> Result<()> {
    let branches = repo.list_branches().await?;
    let current = repo.get_current_branch().await?;

    for branch in &branches {
        let prefix = if branch.name == current { "* " } else { "  " };
        println!("{}{}", prefix, branch.name);
    }

    Ok(())
}

/// Create a new branch
async fn create(repo: &Repository, name: &str, from: &Option<String>) -> Result<()> {
    let base = from.as_deref().unwrap_or("main");
    repo.create_branch(name)
        .await
        .with_context(|| format!("Failed to create branch '{}'", name))?;

    println!("Created branch '{}' (based on '{}')", name, base);
    Ok(())
}

/// Switch to a branch
async fn switch(repo: &Repository, name: &str) -> Result<()> {
    repo.switch_branch(name)
        .await
        .with_context(|| format!("Failed to switch to branch '{}'", name))?;

    println!("Switched to branch '{}'", name);
    Ok(())
}

/// Delete a branch
async fn delete(repo: &Repository, name: &str, force: bool) -> Result<()> {
    if !force {
        let is_merged = repo.is_branch_merged(name).await?;
        if !is_merged {
            anyhow::bail!(
                "Branch '{}' is not merged. Use --force to delete anyway.",
                name
            );
        }
    }

    repo.delete_branch(name)
        .await
        .with_context(|| format!("Failed to delete branch '{}'", name))?;

    println!("Deleted branch '{}'", name);
    Ok(())
}

/// Show diff between two branches
async fn diff(repo: &Repository, branch1: &str, branch2: &str) -> Result<()> {
    let diff = repo.diff_branches(branch1, branch2).await?;

    if diff.is_empty() {
        println!("Branches '{}' and '{}' are identical.", branch1, branch2);
    } else {
        println!("Changes from '{}' to '{}':\n", branch1, branch2);
        for change in &diff {
            println!("  {} {}", change.status, change.path.display());
        }
    }

    Ok(())
}

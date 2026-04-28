//! AI Session management commands

use crate::cli::AiCommands;
use crate::core::repository::Repository;
use anyhow::Context;
use crate::error::Result;

/// Execute AI session command
pub async fn execute(subcommand: AiCommands, virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }

    match subcommand {
        AiCommands::New { description, base } => new(&repo, &description, &base).await?,
        AiCommands::List => list(&repo).await?,
        AiCommands::Submit { id, message } => submit(&repo, &id, &message).await?,
        AiCommands::Abort { id } => abort(&repo, &id).await?,
        AiCommands::Sync { id } => sync(&repo, &id).await?,
    }

    Ok(())
}

/// Create a new AI session
async fn new(repo: &Repository, description: &str, base: &Option<String>) -> Result<()> {
    let base_branch = base.as_deref().unwrap_or("main");
    let session = repo
        .create_session(description, base_branch)
        .await
        .context("Failed to create AI session")?;

    println!("Created AI session: {}", session.id);
    println!("  Description: {}", session.description);
    println!("  Branch: {}", session.branch_name);
    println!("  Worktree: .giv/worktrees/{}", session.id);
    println!("\nTo start working:");
    println!("  cd {}", repo.path().display());
    println!("  giv branch switch {}", session.branch_name);
    println!("  # Make your changes, then:");
    println!("  giv commit -m 'your changes'");

    Ok(())
}

/// List all AI sessions
async fn list(repo: &Repository) -> Result<()> {
    let sessions = repo.list_sessions().await?;

    if sessions.is_empty() {
        println!("No active AI sessions.");
        return Ok(());
    }

    println!("Active AI Sessions:");
    println!("{:<8} {:<20} {:<15} {}", "ID", "Description", "Branch", "Status");
    println!("{}", "-".repeat(70));

    for session in &sessions {
        println!(
            "{:<8} {:<20} {:<15} {}",
            &session.id[..8],
            truncate(&session.description, 18),
            session.branch_name,
            session.status
        );
    }

    Ok(())
}

/// Submit session changes
async fn submit(repo: &Repository, id: &str, message: &str) -> Result<()> {
    repo.submit_session(id, message)
        .await
        .context("Failed to submit session")?;

    println!("Session '{}' submitted successfully.", id);
    Ok(())
}

/// Abort and discard session
async fn abort(repo: &Repository, id: &str) -> Result<()> {
    repo.abort_session(id)
        .await
        .context("Failed to abort session")?;

    println!("Session '{}' aborted and discarded.", id);
    Ok(())
}

/// Sync session with parent branch
async fn sync(repo: &Repository, id: &str) -> Result<()> {
    repo.sync_session(id)
        .await
        .context("Failed to sync session")?;

    println!("Session '{}' synced with parent branch.", id);
    Ok(())
}

/// Truncate string with ellipsis
fn truncate(s: &str, len: usize) -> String {
    if s.len() > len {
        format!("{}...", &s[..len - 3])
    } else {
        s.to_string()
    }
}

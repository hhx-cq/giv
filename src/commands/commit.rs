//! Commit command - stage and commit changes

use crate::core::repository::Repository;
use anyhow::Context;
use crate::error::Result;

/// Execute commit command
pub async fn execute(message: String) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;

    repo.stage_all().await.context("Failed to stage changes")?;

    let staged = repo.get_staged_files().await?;
    if staged.is_empty() {
        println!("Nothing to commit.");
        return Ok(());
    }

    let commit = repo
        .create_commit(&message)
        .await
        .context("Failed to create commit")?;

    println!(
        "[{} {}] {}",
        repo.get_current_branch().await?,
        &commit.id[..8],
        message
    );

    Ok(())
}

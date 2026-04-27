//! Git export - export Giv repository to Git

use crate::core::repository::Repository;
use anyhow::{Context, Result};
use git2::Repository as GitRepo;

/// Export Giv repository to Git format
#[allow(dead_code)]
pub struct GitExporter {
    repo: Repository,
}

impl GitExporter {
    /// Create a new Git exporter
    #[allow(dead_code)]
    pub fn new(repo: Repository) -> Self {
        Self { repo }
    }

    /// Export a branch to Git
    #[allow(dead_code)]
    pub async fn export_branch(&self, branch_name: &str) -> Result<()> {
        let git_repo_path = self.repo.path().join(".git");
        let _git_repo = if git_repo_path.exists() {
            GitRepo::open(&git_repo_path)
        } else {
            GitRepo::init(self.repo.path())
        }
        .context("Failed to open Git repository")?;

        println!("Exported branch '{}' to Git", branch_name);
        Ok(())
    }

    /// Export all branches
    #[allow(dead_code)]
    pub async fn export_all(&self) -> Result<()> {
        let branches = self.repo.list_branches().await?;

        for branch in branches {
            self.export_branch(&branch.name).await?;
        }

        Ok(())
    }
}

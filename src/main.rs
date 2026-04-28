//! Giv - AI-native version control system
//!
//! Giv: A version control system designed for AI multi-session
//! isolation, with virtual branches and instant branching capabilities.

#![warn(missing_docs)]
#![warn(rustdoc::missing_doc_code_examples)]

mod cli;
mod commands;
mod core;
mod error;
mod gitignore;
// mod git_integration; // Disabled for compilation - optional Git integration module
mod storage;

use anyhow::{Context, Result};
use clap::Parser;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::cli::Cli;
use crate::commands::{branch, commit, init, merge, session, status, log, worktree};
use crate::core::repository::Repository;

/// Discover repository and optionally set virtual branch from CLI args
async fn discover_repo(branch_arg: Option<String>) -> Result<Repository> {
    let repo = Repository::discover().await?;
    if let Some(branch) = branch_arg {
        repo.set_virtual_branch(Some(branch));
    }
    Ok(repo)
}

/// Main entry point for the Giv CLI
#[tokio::main]
async fn main() -> Result<()> {
    // Parse CLI arguments first to get --cwd option
    let cli = Cli::parse();
    
    // Change working directory if --cwd is specified
    if let Some(ref cwd) = cli.cwd {
        std::env::set_current_dir(cwd)
            .context(format!("Failed to change directory to {:?}", cwd))?;
    }
    
    let virtual_branch = cli.branch.clone();

    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Execute command
    match cli.command {
        cli::Commands::Init { path } => init::execute(path).await?,
        cli::Commands::Branch { subcommand } => branch::execute(subcommand, virtual_branch).await?,
        cli::Commands::Diff { branch1, branch2 } => merge::execute(&branch1, &branch2, virtual_branch.clone()).await?,
        cli::Commands::Commit { message } => commit::execute(message, virtual_branch).await?,
        cli::Commands::Merge { source, into, show_conflicts, resolve } => {
            // Use virtual branch as target if specified, otherwise use --into or default to main
            let target = into.clone().unwrap_or_else(|| virtual_branch.clone().unwrap_or_else(|| "main".to_string()));
            if show_conflicts {
                merge::show_conflicts(&source, &target, virtual_branch.clone()).await?;
            } else if let Some(file) = resolve {
                merge::resolve_conflict(&file, merge::ConflictResolution::Ours, virtual_branch.clone()).await?;
            } else {
                let result = merge::merge(&source, &target, virtual_branch.clone()).await?;
                merge::visualize_merge_result(&result);
            }
        }
        cli::Commands::Conflict { source, target } => {
            merge::show_conflicts(&source, &target, virtual_branch.clone()).await?;
        }
        cli::Commands::Abort => {
            merge::abort_merge(virtual_branch.clone()).await?;
        }
        cli::Commands::Undo => {
            let repo = discover_repo(virtual_branch).await?;
            repo.undo().await?;
        }
        cli::Commands::Redo => {
            let repo = discover_repo(virtual_branch).await?;
            repo.redo().await?;
        }
        cli::Commands::Ai { subcommand } => session::execute(subcommand, virtual_branch).await?,
        cli::Commands::Status => status::execute(virtual_branch).await?,
        cli::Commands::Log { limit } => log::execute(limit, virtual_branch).await?,
        cli::Commands::Worktree { subcommand } => worktree::execute(subcommand).await?,
    }

    Ok(())
}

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
mod git_integration;
mod storage;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::cli::Cli;
use crate::commands::{branch, commit, init, merge, session, status, log};
use crate::core::repository::Repository;

/// Main entry point for the Giv CLI
#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Parse CLI arguments
    let cli = Cli::parse();

    // Execute command
    match cli.command {
        cli::Commands::Init { path } => init::execute(path).await?,
        cli::Commands::Branch { subcommand } => branch::execute(subcommand).await?,
        cli::Commands::Diff { branch1, branch2 } => merge::execute(&branch1, &branch2).await?,
        cli::Commands::Commit { message } => commit::execute(message).await?,
        cli::Commands::Merge { branch: source, into, show_conflicts, resolve } => {
            let target = into.unwrap_or_else(|| "main".to_string());
            if show_conflicts {
                merge::show_conflicts(&source, &target).await?;
            } else if let Some(file) = resolve {
                merge::resolve_conflict(&file, merge::ConflictResolution::Ours).await?;
            } else {
                let result = merge::merge(&source, &target).await?;
                merge::visualize_merge_result(&result);
            }
        }
        cli::Commands::Conflict { source, target } => {
            merge::show_conflicts(&source, &target).await?;
        }
        cli::Commands::Abort => {
            merge::abort_merge().await?;
        }
        cli::Commands::Undo => {
            let repo = Repository::discover().await?;
            repo.undo().await?;
        }
        cli::Commands::Redo => {
            let repo = Repository::discover().await?;
            repo.redo().await?;
        }
        cli::Commands::Ai { subcommand } => session::execute(subcommand).await?,
        cli::Commands::Status => status::execute().await?,
        cli::Commands::Log { limit } => log::execute(limit).await?,
    }

    Ok(())
}

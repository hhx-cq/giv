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
    
    // If -b/--branch is specified, set up and cd into the virtual branch workdir.
    // This ensures each terminal sees its own isolated files.
    // For shell integration, we output a special marker that shells can parse.
    if let Some(ref branch) = cli.branch {
        if let Ok(repo) = Repository::discover().await {
            let _ = repo.setup_virtual_branch_workdir(branch).await;
            // Print shell cd instruction for shell integration
            if let Ok(cwd) = std::env::current_dir() {
                eprintln!("\x1b]9;9\x1b\\## GIV_CD: {}\x1b]9;9\x1b\\", cwd.to_string_lossy());
            }
            // setup_virtual_branch_workdir() already cds into the workdir
        }
    }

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
            } else if let Some(resolution_str) = resolve {
                // Parse resolution strategy: "ours", "theirs", or file path
                // Format: --resolve ours  or  --resolve theirs  or  --resolve <file>
                let (resolution, file_path) = match resolution_str.as_str() {
                    "ours" => (merge::ConflictResolution::Ours, None),
                    "theirs" => (merge::ConflictResolution::Theirs, None),
                    file_path => {
                        // Check if format is "strategy:file" like "theirs:test.txt"
                        if let Some((strategy, file)) = file_path.split_once(':') {
                            let res = match strategy {
                                "ours" => merge::ConflictResolution::Ours,
                                "theirs" => merge::ConflictResolution::Theirs,
                                _ => merge::ConflictResolution::Custom(std::fs::read_to_string(file_path)?),
                            };
                            (res, Some(file.to_string()))
                        } else {
                            // Default to Ours if just a file path is provided (backward compatibility)
                            (merge::ConflictResolution::Ours, Some(file_path.to_string()))
                        }
                    }
                };
                
                if let Some(file) = file_path {
                    merge::resolve_conflict(&file, resolution, virtual_branch.clone()).await?;
                } else {
                    // Resolve all conflicts with the specified strategy
                    merge::resolve_all_conflicts(&source, &target, resolution, virtual_branch.clone()).await?;
                }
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

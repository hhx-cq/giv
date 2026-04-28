//! CLI argument parsing for Giv

use clap::{Parser, Subcommand};

/// Giv - AI-native version control system
#[derive(Parser, Debug)]
#[command(
    name = "giv",
    author = "Your Name",
    version,
    about = "A version control system designed for AI multi-session isolation",
    long_about = None
)]
pub struct Cli {
    /// Use a virtual branch for isolation (enables multi-terminal isolation)
    /// Example: giv -b session-a status
    #[arg(short = 'b', long = "branch", global = true, alias = "virtual-branch")]
    pub branch: Option<String>,

    /// Set the current working directory (useful when called from different directory)
    /// Example: giv --cwd /path/to/repo status
    #[arg(short = 'C', long = "cwd", global = true)]
    pub cwd: Option<std::path::PathBuf>,

    #[command(subcommand)]
    pub command: Commands,
}

/// Available commands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Initialize a new repository
    Init {
        /// Path to initialize (defaults to current directory)
        path: Option<std::path::PathBuf>,
    },

    /// Branch operations
    Branch {
        #[command(subcommand)]
        subcommand: BranchCommands,
    },

    /// Show differences between branches
    Diff {
        /// First branch (positional argument)
        branch1: String,

        /// Second branch (positional argument)
        branch2: String,
    },

    /// Commit changes
    Commit {
        /// Commit message
        #[arg(short = 'm', long = "message")]
        message: String,
    },

    /// Merge branches
    Merge {
        /// Branch to merge from (positional argument)
        #[arg(short = 's', long = "source")]
        source: String,

        /// Target branch to merge into
        #[arg(long)]
        into: Option<String>,

        /// Show conflicts visualization
        #[arg(long)]
        show_conflicts: bool,

        /// Resolve a specific conflict
        #[arg(long)]
        resolve: Option<String>,
    },

    /// Show merge conflicts
    Conflict {
        /// Source branch
        #[arg(long)]
        source: String,

        /// Target branch
        #[arg(long)]
        target: String,
    },

    /// Abort an in-progress merge
    Abort,

    /// Undo the last operation
    Undo,

    /// Redo the last undone operation
    Redo,

    /// AI session operations (for AI agent workflows)
    Ai {
        #[command(subcommand)]
        subcommand: AiCommands,
    },

    /// Show working tree status
    Status,

    /// Show commit history
    Log {
        /// Number of commits to show
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },

    /// Worktree operations for physical branch isolation
    Worktree {
        #[command(subcommand)]
        subcommand: WorktreeCommands,
    },
}

/// Worktree subcommands
#[derive(Subcommand, Debug)]
pub enum WorktreeCommands {
    /// Start a new worktree (creates isolated workspace for a branch)
    Start {
        /// Worktree/branch name
        name: String,

        /// Base branch to create from (default: main)
        #[arg(long)]
        base: Option<String>,
    },

    /// List all worktrees
    List,

    /// Finish a worktree (merge and cleanup options)
    Finish {
        /// Worktree name
        name: String,
    },

    /// Clean orphaned worktree directories
    Clean,
}

/// Branch subcommands
#[derive(Subcommand, Debug)]
pub enum BranchCommands {
    /// List all branches
    List,

    /// Create a new branch
    Create {
        /// Branch name
        name: String,

        /// Base branch to create from
        #[arg(long)]
        from: Option<String>,
    },

    /// Switch to a branch
    Switch {
        /// Branch name to switch to
        name: String,
    },

    /// Delete a branch
    Delete {
        /// Branch name to delete
        name: String,

        /// Force deletion even if not merged
        #[arg(short, long)]
        force: bool,
    },

    /// Show differences between branches
    Diff {
        /// First branch (positional argument)
        branch1: String,

        /// Second branch (positional argument)
        branch2: String,
    },
}

/// AI session subcommands
#[derive(Subcommand, Debug)]
pub enum AiCommands {
    /// Create a new AI session with isolated workspace
    New {
        /// Session/task description
        description: String,

        /// Base branch to work on
        #[arg(long)]
        base: Option<String>,
    },

    /// List all active AI sessions
    List,

    /// Submit session changes to parent branch
    Submit {
        /// Session ID
        id: String,

        /// Commit message
        #[arg(short = 'm', long = "message")]
        message: String,
    },

    /// Abort and discard session changes
    Abort {
        /// Session ID
        id: String,
    },

    /// Sync with parent branch
    Sync {
        /// Session ID
        id: String,
    },
}

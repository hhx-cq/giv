//! Error types for Giv

use thiserror::Error;

/// Result type alias
pub type Result<T> = anyhow::Result<T>;

/// Giv error types
#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum GivError {
    /// Repository not found
    #[error("Repository not found")]
    RepositoryNotFound,

    /// Branch already exists
    #[error("Branch '{0}' already exists")]
    BranchExists(String),

    /// Branch not found
    #[error("Branch '{0}' not found")]
    BranchNotFound(String),

    /// Commit not found
    #[error("Commit '{0}' not found")]
    CommitNotFound(String),

    /// Session not found
    #[error("Session '{0}' not found")]
    SessionNotFound(String),

    /// Merge conflict
    #[error("Merge conflict in file: {0}")]
    MergeConflict(String),

    /// Invalid operation
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Any other error
    #[error("{0}")]
    Other(String),
}

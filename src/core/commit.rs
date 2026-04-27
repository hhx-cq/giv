//! Commit representation

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a commit in the repository
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commit {
    /// Commit ID (SHA-1 hash)
    pub id: String,

    /// Commit message
    pub message: String,

    /// Author name
    pub author: String,

    /// Commit timestamp
    pub timestamp: DateTime<Utc>,

    /// Parent commit IDs
    pub parents: Vec<String>,

    /// Tree ID (snapshot of files)
    pub tree_id: Option<String>,
}

impl Commit {
    /// Create a new commit
    pub fn new(id: String, message: String, author: String) -> Self {
        Self {
            id,
            message,
            author,
            timestamp: Utc::now(),
            parents: vec![],
            tree_id: None,
        }
    }
}

/// Commit statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct CommitStats {
    /// Number of files changed
    pub files_changed: usize,

    /// Number of insertions
    pub insertions: usize,

    /// Number of deletions
    pub deletions: usize,
}

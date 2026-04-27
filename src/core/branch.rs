//! Branch management

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a branch in the repository
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Branch {
    /// Branch name
    pub name: String,

    /// Commit ID that the branch points to
    pub head: Option<String>,

    /// When the branch was created
    pub created_at: DateTime<Utc>,

    /// Whether this is the current branch
    pub is_current: bool,

    /// Parent branch (if this is a virtual branch)
    pub parent: Option<String>,
}

impl Branch {
    /// Create a new branch
    pub fn new(name: String) -> Self {
        Self {
            name,
            head: None,
            created_at: Utc::now(),
            is_current: false,
            parent: None,
        }
    }

    /// Create a new virtual branch (for AI sessions)
    #[allow(dead_code)]
    pub fn virtual_branch(name: String, parent: String) -> Self {
        Self {
            name,
            head: None,
            created_at: Utc::now(),
            is_current: false,
            parent: Some(parent),
        }
    }
}

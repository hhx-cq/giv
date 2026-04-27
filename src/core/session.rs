//! Session management for AI workflows

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents an AI session with isolated workspace
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// Unique session ID
    pub id: String,

    /// Session description
    pub description: String,

    /// Branch name for this session
    pub branch_name: String,

    /// Parent branch
    pub base_branch: String,

    /// Session status
    pub status: SessionStatus,

    /// When the session was created
    pub created_at: DateTime<Utc>,

    /// Last activity time
    pub last_activity: DateTime<Utc>,
}

impl Session {
    /// Create a new AI session
    pub fn new(description: String, base_branch: String) -> Self {
        let id = Uuid::new_v4().to_string();
        let branch_name = format!("session-{}", &id[..8]);

        Self {
            id,
            description,
            branch_name,
            base_branch,
            status: SessionStatus::Active,
            created_at: Utc::now(),
            last_activity: Utc::now(),
        }
    }

    /// Mark session as submitted
    #[allow(dead_code)]
    pub fn submit(&mut self) {
        self.status = SessionStatus::Submitted;
        self.last_activity = Utc::now();
    }

    /// Mark session as aborted
    #[allow(dead_code)]
    pub fn abort(&mut self) {
        self.status = SessionStatus::Aborted;
        self.last_activity = Utc::now();
    }

    /// Update last activity
    #[allow(dead_code)]
    pub fn touch(&mut self) {
        self.last_activity = Utc::now();
    }
}

/// Session status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionStatus {
    /// Session is actively being used
    Active,

    /// Session has been submitted
    Submitted,

    /// Session was aborted
    Aborted,
}

impl std::fmt::Display for SessionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionStatus::Active => write!(f, "active"),
            SessionStatus::Submitted => write!(f, "submitted"),
            SessionStatus::Aborted => write!(f, "aborted"),
        }
    }
}

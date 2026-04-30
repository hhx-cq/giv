//! Storage module - persistent data storage for Giv

pub mod object_store;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use sha2::{Digest, Sha256};

use crate::core::branch::Branch;
use crate::core::commit::Commit;
use crate::core::session::Session;
use crate::core::snapshot::Snapshot;

/// Repository configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoConfig {
    pub version: String,
    pub current_branch: String,
}

/// Persistent storage for repository data
pub struct RepoStore {
    path: PathBuf,
}

/// History state for undo/redo persistence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryState {
    pub history: Vec<crate::core::repository::Operation>,
    pub history_index: usize,
}

impl RepoStore {
    /// Open or create repository store
    pub fn open(path: &Path) -> Result<Self> {
        let store = Self {
            path: path.to_path_buf(),
        };
        store.ensure_directories()?;
        Ok(store)
    }
    
    /// Get the repository root path
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Ensure required directories exist
    fn ensure_directories(&self) -> Result<()> {
        let dirs = [
            self.path.join("objects"),
            self.path.join("commits"),
            self.path.join("branches"),
            self.path.join("sessions"),
            self.path.join("staging"),
            self.path.join("worktrees"),
            self.path.join("snapshots"),
        ];

        for dir in dirs {
            fs::create_dir_all(&dir)?;
        }

        // Create config if not exists
        let config_path = self.path.join("config.json");
        if !config_path.exists() {
            let config = RepoConfig {
                version: "1.0.0".to_string(),
                current_branch: "main".to_string(),
            };
            let config_json = serde_json::to_string_pretty(&config)?;
            fs::write(&config_path, config_json)?;
        }

        Ok(())
    }

    /// Save operation history for undo/redo persistence
    pub fn save_history(&self, history: &[crate::core::repository::Operation], history_index: usize) -> Result<()> {
        let state = HistoryState {
            history: history.to_vec(),
            history_index,
        };
        let path = self.path.join("history.json");
        let json = serde_json::to_string_pretty(&state)?;
        fs::write(&path, json)?;
        Ok(())
    }

    /// Load operation history from disk
    pub fn load_history(&self) -> Result<HistoryState> {
        let path = self.path.join("history.json");
        if path.exists() {
            let json = fs::read_to_string(&path)?;
            let state: HistoryState = serde_json::from_str(&json)?;
            Ok(state)
        } else {
            Ok(HistoryState {
                history: Vec::new(),
                history_index: 0,
            })
        }
    }

    /// Clear operation history
    pub fn clear_history(&self) -> Result<()> {
        let path = self.path.join("history.json");
        if path.exists() {
            fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// Get current branch name
    pub fn get_current_branch(&self) -> Result<String> {
        let config: RepoConfig = self.read_json("config.json")?;
        Ok(config.current_branch)
    }

    /// Set current branch
    pub fn set_current_branch(&self, name: &str) -> Result<()> {
        let mut config: RepoConfig = self.read_json("config.json")?;
        config.current_branch = name.to_string();
        self.write_json("config.json", &config)
    }

    /// Save a branch
    pub fn save_branch(&self, branch: &Branch) -> Result<()> {
        let path = self.path.join("branches").join(format!("{}.json", branch.name));
        self.write_json_at(&path, branch)
    }

    /// Load a branch by name
    pub fn load_branch(&self, name: &str) -> Result<Branch> {
        let path = self.path.join("branches").join(format!("{}.json", name));
        self.read_json_at(&path)
    }

    /// List all branches
    pub fn list_branches(&self) -> Result<Vec<Branch>> {
        let branches_dir = self.path.join("branches");
        let mut branches = Vec::new();

        if branches_dir.exists() {
            for entry in fs::read_dir(&branches_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().map(|e| e == "json").unwrap_or(false) {
                    if let Ok(branch) = self.read_json_at(&path) {
                        branches.push(branch);
                    }
                }
            }
        }

        Ok(branches)
    }

    /// Delete a branch
    pub fn delete_branch(&self, name: &str) -> Result<()> {
        let path = self.path.join("branches").join(format!("{}.json", name));
        if path.exists() {
            fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// Save a commit
    pub fn save_commit(&self, commit: &Commit) -> Result<()> {
        let path = self.path.join("commits").join(format!("{}.json", commit.id));
        self.write_json_at(&path, commit)?;
        // Note: Branch ref update is handled by Repository::create_commit
        // to ensure virtual branch isolation
        Ok(())
    }

    /// Load a commit by ID
    pub fn load_commit(&self, id: &str) -> Result<Commit> {
        let path = self.path.join("commits").join(format!("{}.json", id));
        self.read_json_at(&path)
    }

    /// Get commit history for current branch
    pub fn get_commit_history(&self, limit: usize) -> Result<Vec<Commit>> {
        let current_branch = self.get_current_branch()?;
        self.get_branch_commit_history(&current_branch, limit)
    }

    /// Get commit history for a specific branch (supports virtual branches)
    /// Uses DFS to traverse all parents (handles merge commits correctly).
    pub fn get_branch_commit_history(&self, branch_name: &str, limit: usize) -> Result<Vec<Commit>> {
        let branch = self.load_branch(branch_name).ok();

        let mut commits = Vec::new();
        let mut visited = std::collections::HashSet::new();

        // Start from branch head, use stack for DFS
        let head = branch.and_then(|b| b.head).unwrap_or_default();
        if head.is_empty() {
            return Ok(commits);
        }

        // Stack of commit IDs to process (DFS order: process first parent first)
        let mut stack: Vec<String> = vec![head];

        while !stack.is_empty() && commits.len() < limit {
            let current = stack.pop().unwrap();

            if visited.contains(&current) {
                continue;
            }
            visited.insert(current.clone());

            if let Ok(commit) = self.load_commit(&current) {
                commits.push(commit.clone());

                // Push parents in reverse order so first parent is processed first (DFS)
                let mut parents: Vec<String> = commit.parents.clone();
                parents.reverse();
                for parent in parents {
                    if !visited.contains(&parent) && !parent.is_empty() {
                        stack.push(parent);
                    }
                }
            }
        }

        Ok(commits)
    }

    /// Update branch reference to point to a commit
    fn update_branch_ref(&self, commit_id: &str) -> Result<()> {
        let current = self.get_current_branch()?;
        let mut branch = self.load_branch(&current).unwrap_or_else(|_| {
            Branch {
                name: current.clone(),
                head: None,
                created_at: chrono::Utc::now(),
                is_current: true,
                parent: None,
            }
        });
        branch.head = Some(commit_id.to_string());
        self.save_branch(&branch)
    }

    /// Save a session
    pub fn save_session(&self, session: &Session) -> Result<()> {
        let path = self.path.join("sessions").join(format!("{}.json", session.id));
        self.write_json_at(&path, session)
    }

    /// Load a session by ID
    pub fn load_session(&self, id: &str) -> Result<Session> {
        let path = self.path.join("sessions").join(format!("{}.json", id));
        self.read_json_at(&path)
    }

    /// List all sessions
    pub fn list_sessions(&self) -> Result<Vec<Session>> {
        let sessions_dir = self.path.join("sessions");
        let mut sessions = Vec::new();

        if sessions_dir.exists() {
            for entry in fs::read_dir(&sessions_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().map(|e| e == "json").unwrap_or(false) {
                    if let Ok(session) = self.read_json_at(&path) {
                        sessions.push(session);
                    }
                }
            }
        }

        Ok(sessions)
    }

    /// Delete a session
    pub fn delete_session(&self, id: &str) -> Result<()> {
        let path = self.path.join("sessions").join(format!("{}.json", id));
        if path.exists() {
            fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// Save staging area
    pub fn save_staging(&self, staged: &HashMap<String, StagedFile>) -> Result<()> {
        let path = self.path.join("staging").join("index.json");
        let json = serde_json::to_string_pretty(staged)?;
        fs::write(&path, json)?;
        Ok(())
    }

    /// Load staging area
    pub fn load_staging(&self) -> Result<HashMap<String, StagedFile>> {
        let path = self.path.join("staging").join("index.json");
        if path.exists() {
            let json = fs::read_to_string(&path)?;
            let staged: HashMap<String, StagedFile> = serde_json::from_str(&json)?;
            Ok(staged)
        } else {
            Ok(HashMap::new())
        }
    }

    /// Save branch-specific staging area (for virtual branch isolation)
    pub fn save_branch_staging(&self, branch: &str, staged: &HashMap<String, StagedFile>) -> Result<()> {
        let branch_dir = self.path.join("staging").join(branch);
        fs::create_dir_all(&branch_dir)?;
        let path = branch_dir.join("index.json");
        let json = serde_json::to_string_pretty(staged)?;
        fs::write(&path, json)?;
        Ok(())
    }

    /// Load branch-specific staging area
    pub fn load_branch_staging(&self, branch: &str) -> Result<HashMap<String, StagedFile>> {
        let path = self.path.join("staging").join(branch).join("index.json");
        if path.exists() {
            let json = fs::read_to_string(&path)?;
            let staged: HashMap<String, StagedFile> = serde_json::from_str(&json)?;
            Ok(staged)
        } else {
            Ok(HashMap::new())
        }
    }

    /// Clear branch-specific staging area
    pub fn clear_branch_staging(&self, branch: &str) -> Result<()> {
        let path = self.path.join("staging").join(branch).join("index.json");
        if path.exists() {
            fs::remove_file(&path)?;
        }
        Ok(())
    }
    
    /// Save merge state
    pub fn save_merge_state(&self, state: &crate::core::repository::MergeState) -> Result<()> {
        let path = self.path.join("merge_state.json");
        let json = serde_json::to_string_pretty(state)?;
        fs::write(&path, json)?;
        Ok(())
    }
    
    /// Load merge state
    pub fn load_merge_state(&self) -> Result<Option<crate::core::repository::MergeState>> {
        let path = self.path.join("merge_state.json");
        if path.exists() {
            let json = fs::read_to_string(&path)?;
            let state: crate::core::repository::MergeState = serde_json::from_str(&json)?;
            Ok(Some(state))
        } else {
            Ok(None)
        }
    }
    
    /// Clear merge state
    pub fn clear_merge_state(&self) -> Result<()> {
        let path = self.path.join("merge_state.json");
        if path.exists() {
            fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// Save a snapshot
    pub fn save_snapshot(&self, id: &str, snapshot: &Snapshot) -> Result<()> {
        let path = self.path.join("snapshots").join(format!("{}.json", id));
        let json = serde_json::to_string_pretty(snapshot)?;
        fs::write(&path, json)?;
        Ok(())
    }

    /// Load a snapshot by ID
    pub fn load_snapshot(&self, id: &str) -> Result<Option<Snapshot>> {
        let path = self.path.join("snapshots").join(format!("{}.json", id));
        if path.exists() {
            let json = fs::read_to_string(&path)?;
            Ok(Some(serde_json::from_str(&json)?))
        } else {
            Ok(None)
        }
    }

    /// List all snapshots
    pub fn list_snapshots(&self) -> Result<Vec<String>> {
        let snapshots_dir = self.path.join("snapshots");
        let mut ids = Vec::new();

        if snapshots_dir.exists() {
            for entry in fs::read_dir(&snapshots_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().map(|e| e == "json").unwrap_or(false) {
                    if let Some(name) = path.file_stem() {
                        ids.push(name.to_string_lossy().to_string());
                    }
                }
            }
        }

        Ok(ids)
    }

    /// Store a blob and return its hash
    pub fn store_blob(&self, content: &[u8]) -> Result<String> {
        let mut hasher = Sha256::new();
        hasher.update(content);
        let hash = format!("{:x}", hasher.finalize());

        let blob_path = self.path.join("objects").join(&hash);
        if !blob_path.exists() {
            fs::write(&blob_path, content)?;
        }

        Ok(hash)
    }

    /// Load a blob by hash
    pub fn load_blob(&self, hash: &str) -> Result<Vec<u8>> {
        let blob_path = self.path.join("objects").join(hash);
        Ok(fs::read(&blob_path)?)
    }

    /// Helper to read JSON file
    fn read_json<T: for<'de> Deserialize<'de>>(&self, name: &str) -> Result<T> {
        let path = self.path.join(name);
        self.read_json_at(&path)
    }

    /// Helper to read JSON file at specific path
    fn read_json_at<T: for<'de> Deserialize<'de>>(&self, path: &Path) -> Result<T> {
        let content = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }

    /// Helper to write JSON file
    fn write_json<T: Serialize>(&self, name: &str, value: &T) -> Result<()> {
        let path = self.path.join(name);
        self.write_json_at(&path, value)
    }

    /// Helper to write JSON file at specific path
    fn write_json_at<T: Serialize>(&self, path: &Path, value: &T) -> Result<()> {
        let json = serde_json::to_string_pretty(value)?;
        fs::write(path, json)?;
        Ok(())
    }
}

/// A file in the staging area
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StagedFile {
    pub path: std::path::PathBuf,
    pub blob_hash: String,
    pub status: StagedStatus,
    pub staged_at: chrono::DateTime<chrono::Utc>,
}

/// Status of a staged file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StagedStatus {
    Added,
    Modified,
    Deleted,
}

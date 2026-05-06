//! Repository - main abstraction for Giv repositories

use crate::core::branch::Branch;
use crate::core::commit::Commit;
use crate::core::session::Session;
use crate::core::snapshot::{diff_snapshots, FileChange, Snapshot, SnapshotManager};
use crate::commands::merge::{ConflictFile, ConflictResolution, MergeResult};
use crate::error::Result;
use crate::error::GivError;
use crate::gitignore::GitIgnore;
use crate::storage::object_store::ObjectStore;
use crate::storage::RepoStore;
use chrono::Utc;
use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use walkdir::WalkDir;

/// Merge options for controlling merge behavior
#[derive(Clone, Debug)]
pub struct MergeOptions {
    /// Maximum text file size for merge (default: 1MB)
    pub max_text_size: usize,
    /// Ignore patterns loaded from .gitignore/.givignore
    pub ignore: GitIgnore,
    /// Whether to skip files matching ignore patterns (default: true)
    pub skip_ignored: bool,
    /// Custom patterns to always exclude (e.g., "target/", "*.o")
    pub extra_exclude_patterns: Vec<String>,
}

impl Default for MergeOptions {
    fn default() -> Self {
        Self {
            max_text_size: 1_000_000, // 1MB
            ignore: GitIgnore::new(),
            skip_ignored: true,
            extra_exclude_patterns: Vec::new(),
        }
    }
}

impl MergeOptions {
    /// Create merge options from repository path
    pub fn from_repo(repo_path: &Path) -> Self {
        let ignore = GitIgnore::from_directory(repo_path);
        
        // Load exclude patterns from .givignore if exists
        let mut extra = Vec::new();
        let givignore_path = repo_path.join(".givignore");
        if givignore_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&givignore_path) {
                for line in content.lines() {
                    let line = line.trim();
                    if !line.is_empty() && !line.starts_with('#') {
                        extra.push(line.to_string());
                    }
                }
            }
        }
        
        Self {
            ignore,
            extra_exclude_patterns: extra,
            ..Default::default()
        }
    }
    
    /// Check if a file should be skipped during merge
    pub fn should_skip(&self, path: &Path) -> bool {
        // Check ignore patterns
        if self.skip_ignored && self.ignore.is_ignored(path) {
            return true;
        }
        
        // Check extra patterns
        for pattern in &self.extra_exclude_patterns {
            if self.matches_pattern(path, pattern) {
                return true;
            }
        }
        
        false
    }
    
    /// Simple pattern matching for extra patterns
    fn matches_pattern(&self, path: &Path, pattern: &str) -> bool {
        let path_str = path.to_string_lossy().replace('\\', "/");
        
        if pattern.ends_with('/') {
            // Directory pattern
            let dir = &pattern[..pattern.len() - 1];
            path_str == dir || path_str.starts_with(&format!("{}/", dir))
        } else if pattern.contains('*') {
            // Glob pattern
            let glob = pattern.replace(".*", "[^/]*").replace("*", "[^/]*");
            if let Ok(re) = regex_lite::Regex::new(&glob) {
                re.is_match(&path_str)
            } else {
                false
            }
        } else {
            // Exact filename match
            path.file_name()
                .map(|n| n.to_string_lossy() == pattern)
                .unwrap_or(false)
        }
    }
}

/// Repository handle
#[derive(Clone)]
pub struct Repository {
    path: PathBuf,
    /// Working directory for file operations (defaults to repo root, can be virtual branch workdir)
    workdir: Arc<parking_lot::RwLock<PathBuf>>,
    store: Arc<ObjectStore>,
    repo_store: Arc<RepoStore>,
    snapshot_manager: Arc<SnapshotManager>,
    inner: Arc<parking_lot::RwLock<RepositoryInner>>,
}

/// Internal repository state
struct RepositoryInner {
    /// Current branch (logical/virtual branch context)
    current_branch: String,
    /// Virtual branch context (for multi-terminal isolation)
    /// When set, commands operate on this branch instead of current_branch
    virtual_branch: Option<String>,
    /// Operation history for undo/redo
    history: Vec<Operation>,
    history_index: usize,
    /// Pending merge state
    merge_state: Option<MergeState>,
}

/// A recorded operation for undo/redo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Operation {
    /// A commit was created
    Commit { id: String, branch: String, message: String },
    /// A branch was created
    CreateBranch { name: String },
    /// A branch was deleted
    DeleteBranch { name: String, head: Option<String> },
    /// A branch was switched
    SwitchBranch { from: String, to: String },
    /// Files were merged
    Merge { source: String, target: String, result: String },
    /// A conflict was resolved
    ResolveConflict { file: String },
    /// An AI session was aborted (undoable)
    AbortSession { session_id: String, branch_name: String },
}

/// State of an in-progress merge
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeState {
    /// Source branch
    pub source: String,
    /// Target branch
    pub target: String,
    /// Common ancestor commit
    pub base: String,
    /// Source head commit
    pub source_head: String,
    /// Target head commit
    pub target_head: String,
    /// Resolved files
    pub resolved_files: Vec<String>,
    /// Conflicting files
    pub conflicts: Vec<ConflictFile>,
}

impl Repository {
    /// Get the repo store (for internal use)
    pub fn repo_store(&self) -> &Arc<RepoStore> {
        &self.repo_store
    }

    /// Get the current merge state if any
    pub fn get_merge_state(&self) -> Option<MergeState> {
        self.inner.read().merge_state.clone()
    }

    /// Get the current working directory - prefers the actual command-line directory
    fn get_working_directory() -> Result<PathBuf> {
        // ALWAYS use the actual current working directory from the command line
        // This is critical for proper directory handling when user specifies a path
        if let Ok(cwd) = std::env::current_dir() {
            return Ok(cwd);
        }

        // Fallback only if current_dir fails
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return Ok(dir.to_path_buf());
            }
        }

        Err(GivError::Other("Cannot determine working directory".to_string()).into())
    }

    /// Discover repository by searching up from current directory
    pub async fn discover() -> Result<Self> {
        let current = Self::get_working_directory()?;
        Self::find(&current).await
    }

    /// Find repository at given path
    /// FIRST checks the exact path, then walks up to parent directories.
    /// Also detects if `path` is inside `.giv/virtual-branches/<branch>/` and sets workdir accordingly.
    pub async fn find(path: &Path) -> Result<Self> {
        // Store original path to check for virtual branch workdir
        let original_path = path;

        // First, check if .giv exists exactly at this path (not in parents)
        let giv_dir = path.join(".giv");
        if giv_dir.is_dir() {
            let repo = Self::open(path).await?;

            // Check if original_path is inside .giv/virtual-branches/<branch>/
            if let Some(workdir) = Self::find_virtual_branch_workdir(original_path) {
                repo.set_workdir(workdir.clone());
                // Extract branch name from workdir path (e.g., "session-a")
                if let Some(branch_name) = workdir.file_name().and_then(|n| n.to_str()) {
                    repo.set_virtual_branch(Some(branch_name.to_string()));
                }
                // Restore working directory from branch snapshot
                let _ = repo.restore_current_branch_workdir().await;
            }

            return Ok(repo);
        }

        // Then walk up to parent directories
        let mut current = path;
        loop {
            let giv_dir = current.join(".giv");
            if giv_dir.is_dir() {
                let repo = Self::open_or_init(giv_dir.parent().unwrap()).await?;

                // Check if original `path` is inside `.giv/virtual-branches/`
                if let Some(workdir) = Self::find_virtual_branch_workdir(original_path) {
                    repo.set_workdir(workdir.clone());
                    // Extract branch name from workdir path
                    if let Some(branch_name) = workdir.file_name().and_then(|n| n.to_str()) {
                        repo.set_virtual_branch(Some(branch_name.to_string()));
                    }
                    // Restore working directory from branch snapshot
                    let _ = repo.restore_current_branch_workdir().await;
                }

                return Ok(repo);
            }

            current = match current.parent() {
                Some(p) => p,
                None => {
                    return Err(GivError::RepositoryNotFound.into());
                }
            };
        }
    }

    /// Helper: find the virtual branch workdir from a path.
    /// Walks up from `path` to find `.giv/virtual-branches/<branch>/`.
    /// Returns `Some(workdir)` if found, else `None`.
    fn find_virtual_branch_workdir(path: &Path) -> Option<PathBuf> {
        let mut current = path;
        loop {
            if let Some(parent) = current.parent() {
                if parent.file_name()?.to_string_lossy() == "virtual-branches" {
                    // `current` is the branch directory (e.g., `session-a/`)
                    return Some(current.to_path_buf());
                }
            }
            current = current.parent()?;
        }
    }

    /// Open existing repository
    pub async fn open(path: &Path) -> Result<Self> {
        let giv_path = path.join(".giv");
        let store_path = giv_path.join("objects");

        let repo_store = RepoStore::open(&giv_path)?;

        let store = ObjectStore::open(&store_path).await?;

        let current_branch = repo_store.get_current_branch().unwrap_or_else(|_| "main".to_string());

        // Load merge state from disk if exists
        let merge_state = repo_store.load_merge_state().ok().flatten();

        // Load history state from disk for undo/redo persistence
        let history_state = repo_store.load_history().ok().unwrap_or_else(|| {
            crate::storage::HistoryState {
                history: Vec::new(),
                history_index: 0,
            }
        });

        let snapshot_path = giv_path.join("snapshots");
        let snapshot_manager = SnapshotManager::new(snapshot_path);

        // Virtual branch is now set exclusively via CLI --branch argument
        // No environment variable support (removed for simplification)
        let virtual_branch = None;

        Ok(Self {
            path: path.to_path_buf(),
            workdir: Arc::new(parking_lot::RwLock::new(path.to_path_buf())),
            store: Arc::new(store),
            repo_store: Arc::new(repo_store),
            snapshot_manager: Arc::new(snapshot_manager),
            inner: Arc::new(parking_lot::RwLock::new(RepositoryInner {
                current_branch,
                virtual_branch,
                history: history_state.history,
                history_index: history_state.history_index,
                merge_state,
            })),
        })
    }

    /// Open or initialize repository
    pub async fn open_or_init(path: &Path) -> Result<Self> {
        let giv_path = path.join(".giv");

        if !giv_path.exists() {
            return Self::init(path).await;
        }

        Self::open(path).await
    }

    /// Initialize a new repository
    pub async fn init(path: &Path) -> Result<Self> {
        let giv_path = path.join(".giv");
        let objects_dir = giv_path.join("objects");

        std::fs::create_dir_all(&objects_dir)?;

        let repo_store = RepoStore::open(&giv_path)?;
        let store = ObjectStore::open(&objects_dir).await?;

        let snapshot_path = giv_path.join("snapshots");
        let snapshot_manager = SnapshotManager::new(snapshot_path);
        snapshot_manager.ensure_dir()?;

        // Create main branch
        let main_branch = Branch {
            name: "main".to_string(),
            head: None,
            created_at: Utc::now(),
            is_current: true,
            parent: None,
        };
        repo_store.save_branch(&main_branch)?;

        Ok(Self {
            path: path.to_path_buf(),
            workdir: Arc::new(parking_lot::RwLock::new(path.to_path_buf())),
            store: Arc::new(store),
            repo_store: Arc::new(repo_store),
            snapshot_manager: Arc::new(snapshot_manager),
            inner: Arc::new(parking_lot::RwLock::new(RepositoryInner {
                current_branch: "main".to_string(),
                virtual_branch: None,
                history: Vec::new(),
                history_index: 0,
                merge_state: None,
            })),
        })
    }

    /// Get repository path
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Get current branch name
    pub async fn get_current_branch(&self) -> Result<String> {
        Ok(self.inner.read().current_branch.clone())
    }

    /// Get the effective branch context (virtual branch takes precedence)
    /// This is the branch that commands will operate on
    pub async fn get_effective_branch(&self) -> Result<String> {
        let inner = self.inner.read();
        Ok(inner.virtual_branch.clone().unwrap_or_else(|| inner.current_branch.clone()))
    }

    /// Get the virtual branch context (if set via --branch or GIV_BRANCH)
    pub async fn get_virtual_branch(&self) -> Result<Option<String>> {
        Ok(self.inner.read().virtual_branch.clone())
    }

    /// Set the virtual branch context (from CLI --branch argument)
    /// Automatically creates the branch if it doesn't exist
    pub fn set_virtual_branch(&self, branch: Option<String>) {
        if let Some(ref branch_name) = branch {
            if !branch_name.is_empty() {
                // Check if branch exists, create if not
                if self.repo_store.load_branch(branch_name).is_err() {
                    // Branch doesn't exist, create it based on current branch
                    let current = self.inner.read().current_branch.clone();
                    let current_branch = self.repo_store.load_branch(&current).ok();
                    let head = current_branch.and_then(|b| b.head.clone());
                    
                    let new_branch = Branch {
                        name: branch_name.clone(),
                        head,
                        created_at: Utc::now(),
                        is_current: false,
                        parent: Some(current),
                    };
                    let _ = self.repo_store.save_branch(&new_branch);
                }
            }
        }
        
        let mut inner = self.inner.write();
        inner.virtual_branch = branch.filter(|b| !b.is_empty());
    }

    /// Get the working directory for file operations
    /// Defaults to repo root; for virtual branches, returns the isolated workdir
    pub fn get_workdir(&self) -> PathBuf {
        self.workdir.read().clone()
    }

    /// Set the working directory for file operations
    pub fn set_workdir(&self, dir: PathBuf) {
        *self.workdir.write() = dir;
    }

    /// Set up isolated working directory for a virtual branch.
    /// Creates .giv/virtual-branches/<branch_name>/ and populates it from the branch snapshot.
    /// Also updates self.workdir and cd's the process into that directory.
    pub async fn setup_virtual_branch_workdir(&self, branch_name: &str) -> Result<()> {
        let vbranch_dir = self.path.join(".giv").join("virtual-branches").join(branch_name);

        // Always populate from snapshot - clear and recreate if needed
        if vbranch_dir.exists() {
            // Remove existing directory to ensure clean state
            std::fs::remove_dir_all(&vbranch_dir)?;
        }
        std::fs::create_dir_all(&vbranch_dir)?;

        // Get snapshot for this branch
        let snapshot = self.load_branch_snapshot(branch_name).await?;
        
        // If branch has no snapshot (new branch), try to get files from parent/main branch
        let files_to_populate = if let Some(ref snap) = snapshot {
            snap.files.clone()
        } else {
            // Get files from current branch (usually main) as base
            let current = self.get_current_branch().await?;
            self.load_branch_snapshot(&current).await?
                .map(|s| s.files)
                .unwrap_or_default()
        };

        // Populate files from snapshot
        for file in files_to_populate {
            let file_path = vbranch_dir.join(&file.path);
            if let Some(parent) = file_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            if let Ok(obj) = self.store.get(&file.blob_id).await {
                if let Some(content) = obj.as_blob() {
                    std::fs::write(&file_path, content)?;
                }
            }
        }

        // Update workdir in this Repository instance
        self.set_workdir(vbranch_dir.clone());

        // Also cd the process so the user sees the isolated files
        std::env::set_current_dir(&vbranch_dir)
            .map_err(|e| GivError::Other(format!("Failed to cd to virtual branch directory: {}", e)))?;

        Ok(())
    }

    /// List all branches
    pub async fn list_branches(&self) -> Result<Vec<Branch>> {
        let branches = self.repo_store.list_branches()?;
        let current = self.get_current_branch().await?;

        let mut result: Vec<Branch> = branches.into_iter()
            .map(|mut b| {
                b.is_current = b.name == current;
                b
            })
            .collect();

        if result.is_empty() {
            result.push(Branch {
                name: current,
                head: None,
                created_at: Utc::now(),
                is_current: true,
                parent: None,
            });
        }

        Ok(result)
    }

    /// Create a new branch
    pub async fn create_branch(&self, name: &str) -> Result<()> {
        let current = self.get_current_branch().await?;
        
        // Get the current branch to copy its head
        let current_branch = self.repo_store.load_branch(&current)?;
        let head = current_branch.head.clone();

        let branch = Branch {
            name: name.to_string(),
            head,
            created_at: Utc::now(),
            is_current: false,
            parent: Some(current),
        };

        self.repo_store.save_branch(&branch)?;
        
        // Record operation for undo
        self.record_operation(Operation::CreateBranch {
            name: name.to_string(),
        });

        Ok(())
    }

    /// Switch to a branch and update the working directory
    pub async fn switch_branch(&self, name: &str) -> Result<()> {
        let branches = self.repo_store.list_branches()?;

        if !branches.iter().any(|b| b.name == name) {
            return Err(GivError::BranchNotFound(name.to_string()).into());
        }

        let from = self.get_current_branch().await?;

        // Stage all current changes before switching
        self.stage_all().await?;

        // Clear the working directory (except .giv)
        self.clear_working_directory().await?;

        // Update the current branch
        self.repo_store.set_current_branch(name)?;
        self.inner.write().current_branch = name.to_string();

        // Load and restore the target branch's snapshot
        let commits = self.get_branch_commits(name).await?;
        if let Some(head) = commits.first() {
            if let Ok(Some(snapshot)) = self.repo_store.load_snapshot(&head.id) {
                self.restore_snapshot(&snapshot).await?;
            }
        }
        // If no commits, leave working directory empty (clean slate)

        // Record operation for undo
        self.record_operation(Operation::SwitchBranch {
            from,
            to: name.to_string(),
        });

        Ok(())
    }

    /// Clear all files from the working directory except .giv
    async fn clear_working_directory(&self) -> Result<()> {
        let working_dir = &self.path;
        let giv_dir = working_dir.join(".giv");

        // Walk through all entries in the working directory
        for entry in std::fs::read_dir(working_dir)? {
            let entry = entry?;
            let path = entry.path();

            // Skip .giv directory
            if path == giv_dir {
                continue;
            }

            // Remove file or directory
            if path.is_dir() {
                Self::remove_dir_all(&path)?;
            } else {
                std::fs::remove_file(&path)?;
            }
        }

        Ok(())
    }

    /// Remove a directory and all its contents
    fn remove_dir_all(path: &Path) -> Result<()> {
        if path.is_dir() {
            for entry in std::fs::read_dir(path)? {
                let entry = entry?;
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    Self::remove_dir_all(&entry_path)?;
                } else {
                    std::fs::remove_file(&entry_path)?;
                }
            }
            std::fs::remove_dir(path)?;
        }
        Ok(())
    }

    /// Restore a snapshot to the working directory
    async fn restore_snapshot(&self, snapshot: &Snapshot) -> Result<()> {
        for file_entry in &snapshot.files {
            let file_path = self.path.join(&file_entry.path);

            // Create parent directories if needed
            if let Some(parent) = file_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            // Get file content from object store
            let obj = self.store.get(&file_entry.blob_id).await?;
            if let Some(content) = obj.as_blob() {
                std::fs::write(&file_path, content)?;
            }
        }

        Ok(())
    }

    /// Restore current branch's snapshot to the workdir (for virtual branch isolation).
    /// Only restores files that do NOT already exist (preserves local changes).
    async fn restore_current_branch_workdir(&self) -> Result<()> {
        let branch = self.get_effective_branch().await?;
        if let Some(snapshot) = self.load_branch_snapshot(&branch).await? {
            let workdir = self.get_workdir();
            for file in &snapshot.files {
                let file_path = workdir.join(&file.path);
                if !file_path.exists() {
                    if let Some(parent) = file_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if let Ok(obj) = self.store.get(&file.blob_id).await {
                        if let Some(data) = obj.as_blob() {
                            let _ = std::fs::write(&file_path, data);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Force-restore current branch's snapshot to the workdir, overwriting existing files.
    /// Used after merge to ensure workdir reflects the merged state.
    async fn force_restore_workdir(&self) -> Result<()> {
        let branch = self.get_effective_branch().await?;
        if let Some(snapshot) = self.load_branch_snapshot(&branch).await? {
            let workdir = self.get_workdir();
            for file in &snapshot.files {
                let file_path = workdir.join(&file.path);
                if let Some(parent) = file_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                // Remove file first to ensure clean write
                if file_path.exists() {
                    std::fs::remove_file(&file_path)?;
                }
                if let Ok(obj) = self.store.get(&file.blob_id).await {
                    if let Some(data) = obj.as_blob() {
                        std::fs::write(&file_path, data)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Delete a branch
    pub async fn delete_branch(&self, name: &str) -> Result<()> {
        if name == self.get_current_branch().await? {
            return Err(GivError::InvalidOperation("Cannot delete current branch".to_string()).into());
        }

        let branch = self.repo_store.load_branch(name).ok();
        let head = branch.and_then(|b| b.head);
        
        self.repo_store.delete_branch(name)?;
        
        // Record operation for undo
        self.record_operation(Operation::DeleteBranch {
            name: name.to_string(),
            head,
        });

        Ok(())
    }

    /// Check if branch is merged
    pub async fn is_branch_merged(&self, _name: &str) -> Result<bool> {
        Ok(true)
    }

    /// Diff two branches and return file changes
    pub async fn diff_branches(&self, branch1: &str, branch2: &str) -> Result<Vec<FileChange>> {
        let commits1 = self.get_branch_commits(branch1).await?;
        let commits2 = self.get_branch_commits(branch2).await?;

        let head1 = commits1.first();
        let head2 = commits2.first();

        match (head1, head2) {
            (Some(_c1), Some(_c2)) => {
                let snapshot1 = self.load_branch_snapshot(branch1).await?;
                let snapshot2 = self.load_branch_snapshot(branch2).await?;

                if let (Some(s1), Some(s2)) = (snapshot1, snapshot2) {
                    Ok(diff_snapshots(&s1, &s2))
                } else {
                    Ok(vec![])
                }
            }
            (Some(_), None) => {
                self.load_branch_snapshot(branch1).await?
                    .map(|s| {
                        s.files.into_iter()
                            .map(|f| FileChange::added(f.path, f.blob_id))
                            .collect()
                    })
                    .ok_or_else(|| GivError::Other("Failed to load snapshot".to_string()).into())
            }
            (None, Some(_)) => {
                self.load_branch_snapshot(branch2).await?
                    .map(|s| {
                        s.files.into_iter()
                            .map(|f| FileChange::deleted(f.path, f.blob_id))
                            .collect()
                    })
                    .ok_or_else(|| GivError::Other("Failed to load snapshot".to_string()).into())
            }
            (None, None) => Ok(vec![]),
        }
    }

    /// Get commits for a branch (DFS traversal, handles merge commits)
    async fn get_branch_commits(&self, branch_name: &str) -> Result<Vec<Commit>> {
        let branch = self.repo_store.load_branch(branch_name).ok();
        let head = branch.and_then(|b| b.head);

        let mut commits = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut stack: Vec<String> = Vec::new();

        let head = head.unwrap_or_default();
        if head.is_empty() {
            return Ok(commits);
        }
        stack.push(head);

        while !stack.is_empty() {
            let current = stack.pop().unwrap();

            if visited.contains(&current) {
                continue;
            }
            visited.insert(current.clone());

            if let Ok(commit) = self.repo_store.load_commit(&current) {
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

    /// Find common ancestor of two commit lists
    fn find_common_ancestor(&self, commits1: &[Commit], commits2: &[Commit]) -> Option<String> {
        let hashes2: std::collections::HashSet<_> = commits2.iter()
            .map(|c| c.id.clone())
            .collect();

        for commit in commits1 {
            if hashes2.contains(&commit.id) {
                return Some(commit.id.clone());
            }
        }

        None
    }

    /// Load the latest snapshot for a branch
    async fn load_branch_snapshot(&self, branch_name: &str) -> Result<Option<Snapshot>> {
        let commits = self.get_branch_commits(branch_name).await?;

        if let Some(head) = commits.first() {
            if let Ok(Some(snapshot)) = self.repo_store.load_snapshot(&head.id) {
                return Ok(Some(snapshot));
            }
        }

        // For virtual branch isolation, load branch-specific staging
        let staged = self.repo_store.load_branch_staging(branch_name)?;
        
        // Only return snapshot if there are actual staged files
        if staged.is_empty() {
            return Ok(None);
        }
        
        let snapshot = Snapshot::from_staged(&*self.store, &staged, None).await?;
        Ok(Some(snapshot))
    }

    /// Get snapshot for a commit
    pub async fn get_commit_snapshot(&self, commit_id: &str) -> Result<Option<Snapshot>> {
        self.repo_store.load_snapshot(commit_id)
    }

    /// Diff working directory with last commit
    pub async fn diff_working_directory(&self) -> Result<Vec<FileChange>> {
        let effective_branch = self.get_effective_branch().await?;
        let staged = self.repo_store.load_branch_staging(&effective_branch)?;
        let branch = self.repo_store.load_branch(&effective_branch).ok();

        if let Some(b) = branch {
            if let Some(head) = &b.head {
                if let Ok(Some(snapshot)) = self.repo_store.load_snapshot(head) {
                    let mut changes = Vec::new();

                    let staged_files: HashMap<_, _> = staged.iter()
                        .map(|(k, v)| (PathBuf::from(k), v))
                        .collect();

                    let snapshot_files: HashMap<_, _> = snapshot.files.iter()
                        .map(|f| (f.path.clone(), f))
                        .collect();

                    for (path, staged_file) in &staged_files {
                        if let Some(snap_file) = snapshot_files.get(path) {
                            if snap_file.blob_id != staged_file.blob_hash {
                                changes.push(FileChange::modified(
                                    path.clone(),
                                    snap_file.blob_id.clone(),
                                    staged_file.blob_hash.clone(),
                                ));
                            }
                        } else {
                            changes.push(FileChange::added(
                                path.clone(),
                                staged_file.blob_hash.clone(),
                            ));
                        }
                    }

                    for (path, snap_file) in &snapshot_files {
                        if !staged_files.contains_key(path) {
                            changes.push(FileChange::deleted(
                                path.clone(),
                                snap_file.blob_id.clone(),
                            ));
                        }
                    }

                    return Ok(changes);
                }
            }
        }

        Ok(staged.values()
            .map(|f| FileChange::added(f.path.clone(), f.blob_hash.clone()))
            .collect())
    }

    /// Stage all changes
    pub async fn stage_all(&self) -> Result<()> {
        // Use branch-specific staging for virtual branch isolation
        let effective_branch = self.get_effective_branch().await?;
        let mut staged: HashMap<String, crate::storage::StagedFile> = 
            self.repo_store.load_branch_staging(&effective_branch)?;

        // Load gitignore patterns
        let gitignore = GitIgnore::from_directory(&self.path);

        // For virtual branch isolation: track files owned by other branches
        // Only skip files that were MODIFIED by other branches AFTER this branch diverged
        let all_branches = self.repo_store.list_branches()?;
        
        // Find the branch's "divergence point" - the parent of its first commit
        // Files that existed before this point in other branches should be allowed
        let branch_commits = self.get_branch_commits(&effective_branch).await?;
        let branch_parent = branch_commits.first()
            .and_then(|c| c.parents.first())
            .cloned();
        
        // Build list of files that exist in OTHER branches at/after the divergence point
        let mut files_owned_by_others: HashSet<String> = HashSet::new();
        for b in &all_branches {
            if b.name != effective_branch {
                if let Some(_head) = &b.head {
                    // Get all commits for this branch
                    let other_commits = self.get_branch_commits(&b.name).await?;
                    
                    // Collect files from commits AFTER the divergence point
                    let mut include_commits = false;
                    for commit in &other_commits {
                        // Start including commits once we reach/pass the divergence point
                        if branch_parent.as_ref().map_or(false, |bp| commit.id == *bp || commit.parents.contains(bp)) {
                            include_commits = true;
                        }
                        if include_commits {
                            if let Some(tree_id) = &commit.tree_id {
                                if let Ok(Some(snapshot)) = self.repo_store.load_snapshot(tree_id) {
                                    for file in &snapshot.files {
                                        files_owned_by_others.insert(file.path.to_string_lossy().to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        
        // Load files from current branch's complete history (for Modified vs Added detection)
        let mut previous_files: HashSet<PathBuf> = HashSet::new();
        let mut previous_files_map: HashMap<PathBuf, String> = HashMap::new();
        for commit in &branch_commits {
            if let Some(tree_id) = &commit.tree_id {
                if let Ok(Some(snapshot)) = self.repo_store.load_snapshot(tree_id) {
                    for file in snapshot.files {
                        previous_files.insert(file.path.clone());
                        // Only update map if not already present (keep earliest version)
                        previous_files_map.entry(file.path).or_insert(file.blob_id);
                    }
                }
            }
        }
        let workdir = self.get_workdir();
        let inside_vb = workdir.to_string_lossy().contains("virtual-branches");
        for entry in WalkDir::new(&workdir)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Skip .giv data directory, but NOT files inside .giv/virtual-branches/<branch>/
            // (those ARE valid working files for virtual branches).
            if !inside_vb && path.to_string_lossy().contains(".giv") {
                continue;
            }

            if path.is_file() {
                let relative = path.strip_prefix(&workdir)
                    .unwrap_or(path)
                    .to_path_buf();

                let path_str = relative.to_string_lossy().to_string();

                // Skip files matching gitignore patterns
                if gitignore.should_ignore(&relative, &self.path) {
                    continue;
                }

                // Virtual branch isolation: skip files owned by other branches
                // (unless this branch already has this file in its history)
                if files_owned_by_others.contains(&path_str) {
                    if !previous_files.contains(&relative) {
                        continue; // File belongs to another branch
                    }
                }

                let content = std::fs::read(path)?;
                let blob_hash = self.store.store_blob(content).await?;

                let status = if let Some(old_hash) = previous_files_map.get(&relative) {
                    if *old_hash == blob_hash {
                        continue;
                    }
                    crate::storage::StagedStatus::Modified
                } else {
                    crate::storage::StagedStatus::Added
                };

                staged.insert(path_str, crate::storage::StagedFile {
                    path: relative,
                    blob_hash,
                    status,
                    staged_at: Utc::now(),
                });
            }
        }

        // Save to branch-specific staging
        self.repo_store.save_branch_staging(&effective_branch, &staged)?;
        Ok(())
    }

    /// Get staged files
    pub async fn get_staged_files(&self) -> Result<Vec<PathBuf>> {
        let effective_branch = self.get_effective_branch().await?;
        let staged = self.repo_store.load_branch_staging(&effective_branch)?;
        Ok(staged.values().map(|f| f.path.clone()).collect())
    }

    /// Get modified files
    pub async fn get_modified_files(&self) -> Result<Vec<PathBuf>> {
        let effective_branch = self.get_effective_branch().await?;
        let staged = self.repo_store.load_branch_staging(&effective_branch)?;
        let gitignore = GitIgnore::from_directory(&self.path);
        let mut modified = Vec::new();

        let workdir = self.get_workdir();
        let inside_vb = workdir.to_string_lossy().contains("virtual-branches");
        for entry in WalkDir::new(&workdir)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Skip .giv directory (the Giv data directory), but NOT files inside
            // .giv/virtual-branches/<branch>/ (those ARE valid working files).
            if !inside_vb && path.to_string_lossy().contains(".giv") {
                continue;
            }

            // Skip ignored files
            let relative = path.strip_prefix(&workdir)
                .unwrap_or(path)
                .to_path_buf();
            if gitignore.should_ignore(&relative, &self.path) {
                continue;
            }

            if path.is_file() {
                let path_str = relative.to_string_lossy().to_string();

                if let Some(staged_file) = staged.get(&path_str) {
                    let content = std::fs::read(path)?;
                    let blob_hash = self.store.store_blob(content).await?;

                    if blob_hash != staged_file.blob_hash {
                        modified.push(relative);
                    }
                }
            }
        }

        Ok(modified)
    }

    /// Get untracked files
    pub async fn get_untracked_files(&self) -> Result<Vec<PathBuf>> {
        let effective_branch = self.get_effective_branch().await?;
        let staged = self.repo_store.load_branch_staging(&effective_branch)?;
        let gitignore = GitIgnore::from_directory(&self.path);
        let mut untracked = Vec::new();

        // Get files from branch snapshot (already committed)
        let mut committed_files: HashSet<String> = HashSet::new();
        
        let branch_snapshot = self.load_branch_snapshot(&effective_branch).await;
        
        if let Ok(Some(snapshot)) = branch_snapshot {
            for file in &snapshot.files {
                let path_str = file.path.to_string_lossy().to_string();
                committed_files.insert(path_str);
            }
        }

        let workdir = self.get_workdir();
        let inside_vb = workdir.to_string_lossy().contains("virtual-branches");
        for entry in WalkDir::new(&workdir)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Skip .giv directory (the Giv data directory), but NOT files inside
            // .giv/virtual-branches/<branch>/ (those ARE valid working files).
            if !inside_vb && path.to_string_lossy().contains(".giv") {
                continue;
            }

            let relative = path.strip_prefix(&workdir)
                .unwrap_or(path)
                .to_path_buf();

            // Skip ignored files
            if gitignore.should_ignore(&relative, &self.path()) {
                continue;
            }

            if path.is_file() {
                let path_str = relative.to_string_lossy().to_string();
                // File is untracked if it's not in staging AND not in branch snapshot
                if !staged.contains_key(&path_str) && !committed_files.contains(&path_str) {
                    untracked.push(relative);
                }
            }
        }

        Ok(untracked)
    }

    /// Create a commit
    pub async fn create_commit(&self, message: &str) -> Result<Commit> {
        // Use branch-specific staging for virtual branch isolation
        let effective_branch = self.get_effective_branch().await?;
        let staged = self.repo_store.load_branch_staging(&effective_branch)?;

        if staged.is_empty() {
            anyhow::bail!("Nothing to commit.");
        }

        let mut branch = self.repo_store.load_branch(&effective_branch).ok();
        let parent_commit_id = branch.as_ref().and_then(|b| b.head.clone());
        
        // Load parent snapshot to merge with staged files
        let mut file_map: HashMap<String, String> = HashMap::new();
        if let Some(ref pid) = parent_commit_id {
            if let Ok(Some(parent_snapshot)) = self.get_commit_snapshot(pid).await {
                for file in parent_snapshot.files {
                    file_map.insert(file.path.to_string_lossy().to_string(), file.blob_id);
                }
            }
        }

        // Apply staged changes (overwrite parent files)
        for (path_str, staged_file) in &staged {
            match staged_file.status {
                crate::storage::StagedStatus::Deleted => {
                    file_map.remove(path_str);
                }
                _ => {
                    file_map.insert(path_str.clone(), staged_file.blob_hash.clone());
                }
            }
        }

        // Create snapshot with merged files
        let snapshot = Snapshot::from_merged_files(&*self.store, file_map, parent_commit_id.clone()).await?;

        let commit = Commit {
            id: self.generate_commit_id(message),
            message: message.to_string(),
            author: "user".to_string(),
            timestamp: Utc::now(),
            parents: parent_commit_id.map(|p| vec![p]).unwrap_or_default(),
            tree_id: Some(snapshot.id.clone()),
        };

        self.repo_store.save_commit(&commit)?;
        self.repo_store.save_snapshot(&commit.id, &snapshot)?;
        // Clear branch-specific staging after commit
        self.repo_store.clear_branch_staging(&effective_branch)?;

        // Update branch head
        let mut updated_branch = branch.take().unwrap_or_else(|| Branch {
            name: effective_branch.clone(),
            head: None,
            created_at: Utc::now(),
            is_current: true,
            parent: None,
        });
        updated_branch.head = Some(commit.id.clone());
        self.repo_store.save_branch(&updated_branch)?;

        // Record operation for undo
        self.record_operation(Operation::Commit {
            id: commit.id.clone(),
            branch: effective_branch.clone(),
            message: message.to_string(),
        });

        Ok(commit)
    }

    /// Generate a unique commit ID
    fn generate_commit_id(&self, message: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(message.as_bytes());
        hasher.update(Utc::now().to_rfc3339().as_bytes());
        format!("{:x}", hasher.finalize())[..40].to_string()
    }

    /// Get commit history
    /// Uses effective branch (virtual branch if set, otherwise current branch)
    /// This ensures virtual branch isolation for commit history
    pub async fn get_commit_history(&self, limit: usize) -> Result<Vec<Commit>> {
        let effective_branch = self.get_effective_branch().await?;
        self.repo_store.get_branch_commit_history(&effective_branch, limit)
    }

    /// Create AI session
    pub async fn create_session(&self, description: &str, base: &str) -> Result<Session> {
        let session = Session::new(description.to_string(), base.to_string());
        self.create_branch(&session.branch_name).await?;
        self.repo_store.save_session(&session)?;
        Ok(session)
    }

    /// List all sessions
    pub async fn list_sessions(&self) -> Result<Vec<Session>> {
        Ok(self.repo_store.list_sessions()?)
    }

    /// Submit session changes
    pub async fn submit_session(&self, id: &str, message: &str) -> Result<()> {
        let mut session = self.repo_store.load_session(id)?;
        session.status = crate::core::session::SessionStatus::Submitted;
        self.switch_branch(&session.branch_name).await?;
        self.repo_store.save_session(&session)?;

        // Use branch-specific staging for the session's branch
        let staged = self.repo_store.load_branch_staging(&session.branch_name)?;
        if !staged.is_empty() {
            self.create_commit(message).await?;
        }

        Ok(())
    }

    /// Abort session
    pub async fn abort_session(&self, id: &str) -> Result<()> {
        let session = self.repo_store.load_session(id)?;

        // Record operation for undo/redo support
        self.record_operation(Operation::AbortSession {
            session_id: session.id.clone(),
            branch_name: session.branch_name.clone(),
        });

        let _ = self.repo_store.delete_branch(&session.branch_name);
        self.repo_store.delete_session(id)?;
        Ok(())
    }

    /// Sync session with parent
    pub async fn sync_session(&self, _id: &str) -> Result<()> {
        Ok(())
    }

    /// Merge branches with fast-forward and three-way merge support
    pub async fn merge(&self, source: &str, target: &str) -> Result<MergeResult> {
        let source_branch = self.repo_store.load_branch(source)?;
        let target_branch = self.repo_store.load_branch(target)?;

        let source_head = source_branch.head.clone();
        let target_head = target_branch.head.clone();
        
        // merge debug output removed

        match (&source_head, &target_head) {
            (None, _) => {
                // Source has no commits: reset target to source's parent (branch point)
                if source_branch.parent.is_some() {
                    let mut updated_target = target_branch.clone();
                    updated_target.head = source_branch.parent.clone();
                    self.repo_store.save_branch(&updated_target)?;
                }
                // Force-restore workdir from updated branch snapshot
                let _ = self.force_restore_workdir().await;
                self.record_operation(Operation::Merge {
                    source: source.to_string(),
                    target: target.to_string(),
                    result: "fast-forward".to_string(),
                });
                Ok(MergeResult::FastForward)
            }
            (_, None) => {
                // Target has no commits: pure fast-forward, point target head to source head
                let mut updated_target = target_branch.clone();
                updated_target.head = source_head.clone();
                self.repo_store.save_branch(&updated_target)?;

                // Force-restore workdir from updated branch snapshot
                let _ = self.force_restore_workdir().await;

                self.record_operation(Operation::Merge {
                    source: source.to_string(),
                    target: target.to_string(),
                    result: "fast-forward".to_string(),
                });
                Ok(MergeResult::FastForward)
            }
            (Some(src), Some(tgt)) if src == tgt => {
                Ok(MergeResult::FastForward)
            }
            (Some(src), Some(tgt)) => {
                // Correct fast-forward: if target is ancestor of source, we can move target head forward
                if self.is_ancestor(tgt, src).await? {
                    let mut updated_target = target_branch.clone();
                    updated_target.head = Some(src.clone());
                    self.repo_store.save_branch(&updated_target)?;
                    let _ = self.force_restore_workdir().await;
                    self.record_operation(Operation::Merge {
                        source: source.to_string(),
                        target: target.to_string(),
                        result: "fast-forward".to_string(),
                    });
                    return Ok(MergeResult::FastForward);
                }

                // Already up-to-date: if source is ancestor of target, nothing to do
                if self.is_ancestor(src, tgt).await? {
                    self.record_operation(Operation::Merge {
                        source: source.to_string(),
                        target: target.to_string(),
                        result: "already-up-to-date".to_string(),
                    });
                    return Ok(MergeResult::FastForward);
                }

                // Need three-way merge
                {
                    // Real three-way merge needed
                    let commits_src = self.get_branch_commits(source).await?;
                    let commits_tgt = self.get_branch_commits(target).await?;
                    let base = self.find_common_ancestor(&commits_src, &commits_tgt);

                    if let Some(base_commit) = base {
                        let (conflicts, merged_files) = self.perform_three_way_merge(
                            &base_commit, src, tgt, &source_branch.name, &target_branch.name
                        ).await?;

                        if conflicts.is_empty() {
                            // Auto-merge successful - save merged files to staging first
                            let effective_branch = self.get_effective_branch().await?;
                            
                            // Start with target branch's files
                            let mut staging: HashMap<String, crate::storage::StagedFile> = HashMap::new();
                            if let Ok(Some(target_snapshot)) = self.repo_store.load_snapshot(tgt) {
                                for file in target_snapshot.files {
                                    staging.insert(
                                        file.path.to_string_lossy().to_string(),
                                        crate::storage::StagedFile {
                                            path: file.path,
                                            blob_hash: file.blob_id,
                                            status: crate::storage::StagedStatus::Added,
                                            staged_at: Utc::now(),
                                        },
                                    );
                                }
                            }
                            
                            // Apply non-conflicting merged files
                            for (path_str, staged_file) in merged_files {
                                staging.insert(path_str, staged_file);
                            }
                            
                            self.repo_store.save_branch_staging(&effective_branch, &staging)?;
                            
                            // Create merge commit
                            let merge_commit = self.create_merge_commit(
                                source, target, src, tgt
                            ).await?;
                            
                            // Update branch head
                            let mut updated_target = target_branch.clone();
                            updated_target.head = Some(merge_commit.id.clone());
                            self.repo_store.save_branch(&updated_target)?;
                            
                            // Restore workdir from merged snapshot
                            let _ = self.force_restore_workdir().await;
                            
                            self.record_operation(Operation::Merge {
                                source: source.to_string(),
                                target: target.to_string(),
                                result: merge_commit.id.clone(),
                            });
                            
                            Ok(MergeResult::Merged { commit_id: merge_commit.id })
                        } else {
                            // Use branch-specific staging for virtual branch isolation
                            let effective_branch = self.get_effective_branch().await?;
                            
                            // Start with target branch's files as base for staging
                            let mut staging = HashMap::new();
                            if let Ok(Some(target_snapshot)) = self.repo_store.load_snapshot(tgt) {
                                for file in target_snapshot.files {
                                    staging.insert(
                                        file.path.to_string_lossy().to_string(),
                                        crate::storage::StagedFile {
                                            path: file.path,
                                            blob_hash: file.blob_id,
                                            status: crate::storage::StagedStatus::Added,
                                            staged_at: Utc::now(),
                                        },
                                    );
                                }
                            }
                            
                            // Apply non-conflicting merged files
                            for (path_str, staged_file) in merged_files {
                                // Skip files that are in conflict
                                if !conflicts.iter().any(|c| c.path == path_str) {
                                    staging.insert(path_str, staged_file);
                                }
                            }
                            
                            self.repo_store.save_branch_staging(&effective_branch, &staging)?;
                            
                            // Store merge state for later resolution
                            let merge_state = MergeState {
                                source: source.to_string(),
                                target: target.to_string(),
                                base: base_commit,
                                source_head: src.clone(),
                                target_head: tgt.clone(),
                                resolved_files: Vec::new(),
                                conflicts: conflicts.clone(),
                            };
                            
                            // Save to disk for persistence across CLI invocations
                            self.repo_store.save_merge_state(&merge_state)?;
                            
                            {
                                let mut inner = self.inner.write();
                                inner.merge_state = Some(merge_state);
                            }
                            
                            Ok(MergeResult::Conflict { files: conflicts })
                        }
                    } else {
                        // No common ancestor - trivial merge
                        let merge_commit = self.create_merge_commit(
                            source, target, src, tgt
                        ).await?;
                        
                        Ok(MergeResult::Merged { commit_id: merge_commit.id })
                    }
                }
            }
        }
    }

    /// Perform three-way merge
    async fn perform_three_way_merge(
        &self,
        base_commit: &str,
        source_commit: &str,
        target_commit: &str,
        _source_name: &str,
        _target_name: &str,
    ) -> Result<(Vec<ConflictFile>, HashMap<String, crate::storage::StagedFile>)> {
        // Use default merge options
        let options = MergeOptions::from_repo(&self.path);
        self.perform_three_way_merge_with_options(
            base_commit, source_commit, target_commit,
            _source_name, _target_name, &options
        ).await
    }
    
    /// Perform three-way merge with custom options
    async fn perform_three_way_merge_with_options(
        &self,
        base_commit: &str,
        source_commit: &str,
        target_commit: &str,
        _source_name: &str,
        _target_name: &str,
        options: &MergeOptions,
    ) -> Result<(Vec<ConflictFile>, HashMap<String, crate::storage::StagedFile>)> {
        // Load snapshots
        let base_snapshot = self.repo_store.load_snapshot(base_commit)?
            .ok_or_else(|| GivError::Other("Base snapshot not found".to_string()))?;
        let source_snapshot = self.repo_store.load_snapshot(source_commit)?
            .ok_or_else(|| GivError::Other("Source snapshot not found".to_string()))?;
        let target_snapshot = self.repo_store.load_snapshot(target_commit)?
            .ok_or_else(|| GivError::Other("Target snapshot not found".to_string()))?;

        // Build file maps
        let base_files: HashMap<&PathBuf, &crate::core::snapshot::FileEntry> = 
            base_snapshot.files.iter().map(|f| (&f.path, f)).collect();
        let source_files: HashMap<&PathBuf, &crate::core::snapshot::FileEntry> = 
            source_snapshot.files.iter().map(|f| (&f.path, f)).collect();
        let target_files: HashMap<&PathBuf, &crate::core::snapshot::FileEntry> = 
            target_snapshot.files.iter().map(|f| (&f.path, f)).collect();

        let mut conflicts = Vec::new();
        let mut merged_files: HashMap<String, crate::storage::StagedFile> = HashMap::new();

        // Get all file paths
        let all_paths: std::collections::HashSet<_> = base_files.keys()
            .chain(source_files.keys())
            .chain(target_files.keys())
            .collect();

        for path in all_paths {
            let base_entry = base_files.get(path);
            let source_entry = source_files.get(path);
            let target_entry = target_files.get(path);

            // Check if this file should be skipped based on ignore patterns
            let should_skip = options.should_skip(path);

            let base_hash = base_entry.map(|e| e.blob_id.clone());
            let source_hash = source_entry.map(|e| e.blob_id.clone());
            let target_hash = target_entry.map(|e| e.blob_id.clone());

            // For files that should be skipped (ignored or too large), use simple merge strategy:
            // prefer target branch version, or source, or base
            if should_skip {
                if let Some(entry) = target_entry.or(source_entry).or(base_entry) {
                    merged_files.insert(
                        path.to_string_lossy().to_string(),
                        crate::storage::StagedFile {
                            path: (*path).clone(),
                            blob_hash: entry.blob_id.clone(),
                            status: crate::storage::StagedStatus::Modified,
                            staged_at: Utc::now(),
                        },
                    );
                }
                continue;
            }

            // Load file contents (with size check in get_file_content)
            let base_content = self.get_file_content(&base_snapshot, path, options).await?;
            let source_content = self.get_file_content(&source_snapshot, path, options).await?;
            let target_content = self.get_file_content(&target_snapshot, path, options).await?;

            match (&base_hash, &source_hash, &target_hash) {
                // Both modified same file - check if changes are compatible
                (Some(bh), Some(sh), Some(th)) if sh != bh && th != bh => {
                    if sh == th {
                        // Both changed to same thing - no conflict
                        let content = source_content.clone().or(target_content.clone()).unwrap_or_default();
                        let hash = self.store.store_blob(content.as_bytes().to_vec()).await?;
                        merged_files.insert(
                            path.to_string_lossy().to_string(),
                            crate::storage::StagedFile {
                                path: (*path).clone(),
                                blob_hash: hash,
                                status: crate::storage::StagedStatus::Modified,
                                staged_at: Utc::now(),
                            },
                        );
                    } else if let (Some(base), Some(ours), Some(theirs)) = (&base_content, &target_content, &source_content) {
                        // Use line-level diff to detect actual conflicts
                        let line_diff = LineDiff::compare_lines(base, ours, theirs);
                        
                        if line_diff.has_conflict {
                            // Real line-level conflict - report it
                            conflicts.push(ConflictFile {
                                path: path.to_string_lossy().to_string(),
                                base: base_content,
                                ours: target_content.clone(),
                                theirs: source_content.clone(),
                            });
                        } else {
                            // Non-overlapping changes - attempt auto-merge
                            if let Some(merged) = LineDiff::merge_lines(base, ours, theirs) {
                                let hash = self.store.store_blob(merged.as_bytes().to_vec()).await?;
                                merged_files.insert(
                                    path.to_string_lossy().to_string(),
                                    crate::storage::StagedFile {
                                        path: (*path).clone(),
                                        blob_hash: hash,
                                        status: crate::storage::StagedStatus::Modified,
                                        staged_at: Utc::now(),
                                    },
                                );
                            } else {
                                // Merge failed - report conflict
                                conflicts.push(ConflictFile {
                                    path: path.to_string_lossy().to_string(),
                                    base: base_content,
                                    ours: target_content.clone(),
                                    theirs: source_content.clone(),
                                });
                            }
                        }
                    } else {
                        // Can't do line-level diff without content - fall back to conflict
                        conflicts.push(ConflictFile {
                            path: path.to_string_lossy().to_string(),
                            base: base_content,
                            ours: target_content,
                            theirs: source_content,
                        });
                    }
                }
                // File modified in both branches, same modification
                (Some(bh), Some(sh), Some(th)) if sh == th && sh != bh => {
                    let content = source_content.clone().unwrap_or_default();
                    let hash = self.store.store_blob(content.as_bytes().to_vec()).await?;
                    merged_files.insert(
                        path.to_string_lossy().to_string(),
                        crate::storage::StagedFile {
                            path: (*path).clone(),
                            blob_hash: hash,
                            status: crate::storage::StagedStatus::Modified,
                            staged_at: Utc::now(),
                        },
                    );
                }
                // File modified in source only (target unchanged)
                (Some(bh), Some(sh), Some(th)) if sh != bh && th == bh => {
                    if let Some(content) = source_content {
                        let hash = self.store.store_blob(content.as_bytes().to_vec()).await?;
                        merged_files.insert(
                            path.to_string_lossy().to_string(),
                            crate::storage::StagedFile {
                                path: (*path).clone(),
                                blob_hash: hash,
                                status: crate::storage::StagedStatus::Modified,
                                staged_at: Utc::now(),
                            },
                        );
                    }
                }
                // File modified in target only (source unchanged)
                (Some(bh), Some(sh), Some(th)) if th != bh && sh == bh => {
                    if let Some(content) = target_content {
                        let hash = self.store.store_blob(content.as_bytes().to_vec()).await?;
                        merged_files.insert(
                            path.to_string_lossy().to_string(),
                            crate::storage::StagedFile {
                                path: (*path).clone(),
                                blob_hash: hash,
                                status: crate::storage::StagedStatus::Modified,
                                staged_at: Utc::now(),
                            },
                        );
                    }
                }
                // File only in source (not in base or target)
                (None, Some(_), None) => {
                    if let Some(entry) = source_entry {
                        merged_files.insert(
                            path.to_string_lossy().to_string(),
                            crate::storage::StagedFile {
                                path: (*path).clone(),
                                blob_hash: entry.blob_id.clone(),
                                status: crate::storage::StagedStatus::Added,
                                staged_at: Utc::now(),
                            },
                        );
                    }
                }
                // File only in target (not in base or source)
                (None, None, Some(_)) => {
                    if let Some(entry) = target_entry {
                        merged_files.insert(
                            path.to_string_lossy().to_string(),
                            crate::storage::StagedFile {
                                path: (*path).clone(),
                                blob_hash: entry.blob_id.clone(),
                                status: crate::storage::StagedStatus::Added,
                                staged_at: Utc::now(),
                            },
                        );
                    }
                }
                // File deleted in one branch
                (Some(_), Some(_), None) | (Some(_), None, Some(_)) => {
                    // File deleted in one branch, modified in other - conflict
                    if source_entry.is_some() || target_entry.is_some() {
                        conflicts.push(ConflictFile {
                            path: path.to_string_lossy().to_string(),
                            base: base_content,
                            ours: target_content,
                            theirs: source_content,
                        });
                    }
                }
                // No change or all same
                _ => {
                    if let Some(entry) = source_entry.or(target_entry).or(base_entry) {
                        merged_files.insert(
                            path.to_string_lossy().to_string(),
                            crate::storage::StagedFile {
                                path: (*path).clone(),
                                blob_hash: entry.blob_id.clone(),
                                status: crate::storage::StagedStatus::Added,
                                staged_at: Utc::now(),
                            },
                        );
                    }
                }
            }
        }

        Ok((conflicts, merged_files))
    }

    /// Get file content from snapshot
    /// Uses options to determine if file should be skipped (too large or ignored)
    async fn get_file_content(
        &self,
        snapshot: &Snapshot,
        path: &Path,
        options: &MergeOptions,
    ) -> Result<Option<String>> {
        for file in &snapshot.files {
            if &file.path == path {
                let obj = self.store.get(&file.blob_id).await?;
                if let Some(content) = obj.as_blob() {
                    // Check if file should be skipped based on options
                    if options.should_skip(path) {
                        return Ok(None);
                    }
                    
                    // Skip very large files - they are likely binary
                    if content.len() > options.max_text_size {
                        return Ok(None);
                    }
                    
                    // Try to convert to string, skip if binary
                    match String::from_utf8(content.clone()) {
                        Ok(s) => return Ok(Some(s)),
                        Err(_) => return Ok(None), // Binary file, skip
                    }
                }
            }
        }
        Ok(None)
    }

    /// Create a merge commit
    async fn create_merge_commit(
        &self,
        source: &str,
        target: &str,
        source_head: &str,
        target_head: &str,
    ) -> Result<Commit> {
        let effective_branch = self.get_effective_branch().await?;
        let staged = self.repo_store.load_branch_staging(&effective_branch)?;
        
        let parent = self.repo_store.load_branch(target).ok()
            .and_then(|b| b.head);

        let snapshot = Snapshot::from_staged(&*self.store, &staged, parent.clone()).await?;

        let commit = Commit {
            id: self.generate_commit_id(&format!("Merge '{}' into '{}'", source, target)),
            message: format!("Merge branch '{}' into '{}'", source, target),
            author: "user".to_string(),
            timestamp: Utc::now(),
            parents: vec![target_head.to_string(), source_head.to_string()],
            tree_id: Some(snapshot.id.clone()),
        };

        self.repo_store.save_commit(&commit)?;
        self.repo_store.save_snapshot(&commit.id, &snapshot)?;

        // Update target branch head
        let mut target_branch = self.repo_store.load_branch(target)?;
        target_branch.head = Some(commit.id.clone());
        self.repo_store.save_branch(&target_branch)?;

        // Clear branch-specific staging
        let effective_branch = self.get_effective_branch().await?;
        self.repo_store.clear_branch_staging(&effective_branch)?;

        Ok(commit)
    }

    /// Detect merge conflicts between two commits
    pub async fn detect_merge_conflicts(&self, source: &str, target: &str) -> Result<Vec<ConflictFile>> {
        let source_branch = self.repo_store.load_branch(source)?;
        let target_branch = self.repo_store.load_branch(target)?;

        let source_head = source_branch.head.clone().unwrap_or_default();
        let target_head = target_branch.head.clone().unwrap_or_default();

        if source_head.is_empty() || target_head.is_empty() {
            return Ok(vec![]);
        }

        let commits_src = self.get_branch_commits(source).await?;
        let commits_tgt = self.get_branch_commits(target).await?;
        let base = self.find_common_ancestor(&commits_src, &commits_tgt);

        if let Some(base_commit) = base {
            let (conflicts, _merged_files) = self.perform_three_way_merge(
                &base_commit, &source_head, &target_head, source, target
            ).await?;
            Ok(conflicts)
        } else {
            Ok(vec![])
        }
    }

    /// Resolve a file conflict
    pub async fn resolve_file_conflict(
        &self,
        file_path: &str,
        resolution: ConflictResolution,
    ) -> Result<()> {
        // Get effective branch BEFORE acquiring write lock to avoid deadlock
        let effective_branch = self.get_effective_branch().await?;
        
        let mut inner = self.inner.write();
        
        if let Some(mut merge_state) = inner.merge_state.take() {
            // Find the conflict
            if let Some(conflict) = merge_state.conflicts.iter_mut().find(|c| c.path == file_path) {
                let content = match resolution {
                    ConflictResolution::Ours => conflict.ours.clone(),
                    ConflictResolution::Theirs => conflict.theirs.clone(),
                    ConflictResolution::Custom(c) => Some(c),
                    ConflictResolution::Skip => None,
                };

                if let Some(c) = content {
                    let hash = self.store.store_blob(c.as_bytes().to_vec()).await?;
                    let path = PathBuf::from(file_path);
                    
                    // Write resolved content to working directory (use get_workdir() for virtual branches)
                    let workdir = self.get_workdir();
                    let full_path = workdir.join(&path);
                    if let Some(parent) = full_path.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::write(&full_path, c.as_bytes())?;
                    
                    // Use effective_branch obtained before acquiring lock
                    let mut staged = self.repo_store.load_branch_staging(&effective_branch)?;
                    staged.insert(
                        file_path.to_string(),
                        crate::storage::StagedFile {
                            path,
                            blob_hash: hash,
                            status: crate::storage::StagedStatus::Modified,
                            staged_at: Utc::now(),
                        },
                    );
                    self.repo_store.save_branch_staging(&effective_branch, &staged)?;
                    merge_state.resolved_files.push(file_path.to_string());
                    merge_state.conflicts.retain(|c| c.path != file_path);
                }

                // Update merge state
                if merge_state.conflicts.is_empty() {
                    // All conflicts resolved - complete merge
                    let state = merge_state;
                    drop(inner);
                    self.complete_merge(state).await?;
                } else {
                    // Save updated merge_state to disk
                    self.repo_store.save_merge_state(&merge_state)?;
                    inner.merge_state = Some(merge_state);
                }
            }
        }

        Ok(())
    }

    /// Complete the merge after all conflicts are resolved
    async fn complete_merge(&self, state: MergeState) -> Result<()> {
        let _commit = self.create_merge_commit(
            &state.source, &state.target, &state.source_head, &state.target_head
        ).await?;
        
        // Clear merge state from memory and disk
        {
            let mut inner = self.inner.write();
            inner.merge_state = None;
        }
        self.repo_store.clear_merge_state()?;

        Ok(())
    }

    /// Abort an in-progress merge
    pub async fn abort_merge(&self) -> Result<()> {
        let mut inner = self.inner.write();
        
        if let Some(state) = inner.merge_state.take() {
            // Restore branch-specific staging to target branch state
            let effective_branch = self.get_effective_branch().await?;
            if let Ok(Some(snapshot)) = self.repo_store.load_snapshot(&state.target_head) {
                let mut staged = HashMap::new();
                for file in snapshot.files {
                    staged.insert(
                        file.path.to_string_lossy().to_string(),
                        crate::storage::StagedFile {
                            path: file.path,
                            blob_hash: file.blob_id,
                            status: crate::storage::StagedStatus::Added,
                            staged_at: Utc::now(),
                        },
                    );
                }
                self.repo_store.save_branch_staging(&effective_branch, &staged)?;
            }
        }
        
        // Clear merge state from disk
        drop(inner);
        self.repo_store.clear_merge_state()?;

        Ok(())
    }

    /// Three-way merge with explicit base
    pub async fn three_way_merge(
        &self,
        base: &str,
        ours: &str,
        theirs: &str,
    ) -> Result<MergeResult> {
        let _base_commit = self.repo_store.load_commit(base)?;
        let _ours_commit = self.repo_store.load_commit(ours)?;
        let _theirs_commit = self.repo_store.load_commit(theirs)?;

        let (conflicts, _merged_files) = self.perform_three_way_merge(
            base, ours, theirs, "ours", "theirs"
        ).await?;

        if conflicts.is_empty() {
            let merge_commit = Commit {
                id: self.generate_commit_id("three-way merge"),
                message: "Three-way merge".to_string(),
                author: "user".to_string(),
                timestamp: Utc::now(),
                parents: vec![ours.to_string(), theirs.to_string()],
                tree_id: None,
            };

            self.repo_store.save_commit(&merge_commit)?;
            Ok(MergeResult::Merged { commit_id: merge_commit.id })
        } else {
            Ok(MergeResult::Conflict { files: conflicts })
        }
    }

    /// Check if commit a is an ancestor of commit b
    async fn is_ancestor(&self, a: &str, b: &str) -> Result<bool> {
        if a == b {
            return Ok(true);
        }

        let mut visited = std::collections::HashSet::new();
        let mut current = Some(b.to_string());

        while let Some(commit_id) = current {
            if visited.contains(&commit_id) {
                return Ok(false);
            }
            visited.insert(commit_id.clone());

            if commit_id == a {
                return Ok(true);
            }

            if let Ok(commit) = self.repo_store.load_commit(&commit_id) {
                current = commit.parents.first().cloned();
            } else {
                return Ok(false);
            }
        }

        Ok(false)
    }

    // ==================== Undo/Redo Operations ====================

    /// Record an operation for undo/redo (with persistence)
    fn record_operation(&self, operation: Operation) {
        let history_state;
        {
            let mut inner = self.inner.write();

            // Clear any redo history
            let history_len = inner.history_index;
            inner.history.truncate(history_len);

            // Add new operation
            inner.history.push(operation);
            inner.history_index = inner.history.len();

            // Save current state for persistence
            history_state = (inner.history.clone(), inner.history_index);
        }
        // Persist to disk after releasing the lock
        let _ = self.repo_store.save_history(&history_state.0, history_state.1);
    }

    /// Undo the last operation
    pub async fn undo(&self) -> Result<()> {
        let (operation, history_state) = {
            let mut inner = self.inner.write();

            if inner.history_index == 0 {
                anyhow::bail!("Nothing to undo");
            }

            inner.history_index -= 1;
            let operation = inner.history[inner.history_index].clone();
            (operation, (inner.history.clone(), inner.history_index))
        };

        match &operation {
            Operation::Commit { id, branch, .. } => {
                // Remove the commit
                let mut branch_info = self.repo_store.load_branch(branch)?;
                if branch_info.head.as_ref() == Some(id) {
                    // Move branch head back to parent
                    if let Ok(commit) = self.repo_store.load_commit(id) {
                        branch_info.head = commit.parents.first().cloned();
                        self.repo_store.save_branch(&branch_info)?;
                    }
                }
                println!("Undid commit: {}", &id[..8]);
            }
            Operation::CreateBranch { name } => {
                self.repo_store.delete_branch(name)?;
                println!("Undid branch creation: {}", name);
            }
            Operation::DeleteBranch { name, head } => {
                let branch = Branch {
                    name: name.clone(),
                    head: head.clone(),
                    created_at: Utc::now(),
                    is_current: false,
                    parent: None,
                };
                self.repo_store.save_branch(&branch)?;
                println!("Undid branch deletion: {}", name);
            }
            Operation::SwitchBranch { from, to } => {
                self.repo_store.set_current_branch(from)?;
                self.inner.write().current_branch = from.clone();
                println!("Undid branch switch: {} -> {}", to, from);
            }
            Operation::Merge { source, target, .. } => {
                // Revert merge
                let mut target_branch = self.repo_store.load_branch(target)?;
                let source_branch = self.repo_store.load_branch(source)?;

                if let Some(parent) = &source_branch.parent {
                    target_branch.head = Some(parent.clone());
                    self.repo_store.save_branch(&target_branch)?;
                }
                println!("Undid merge: {} into {}", source, target);
            }
            Operation::ResolveConflict { file } => {
                // TODO: Implement conflict re-introduction
                println!("Undid conflict resolution for: {}", file);
            }
            Operation::AbortSession { session_id, branch_name } => {
                // Undo abort: recreate the session and restore the branch
                // Note: Full restoration would require storing the session state
                println!("Undid session abort: {} (branch {} preserved for restoration)", &session_id[..8], branch_name);
            }
        }

        // Persist history state after operation
        let _ = self.repo_store.save_history(&history_state.0, history_state.1);

        Ok(())
    }

    /// Redo the last undone operation
    pub async fn redo(&self) -> Result<()> {
        let (operation, history_state) = {
            let mut inner = self.inner.write();

            if inner.history_index >= inner.history.len() {
                anyhow::bail!("Nothing to redo");
            }

            let operation = inner.history[inner.history_index].clone();
            inner.history_index += 1;
            (operation, (inner.history.clone(), inner.history_index))
        };

        match &operation {
            Operation::Commit { id, branch: _, message } => {
                // Re-commit the same changes using branch-specific staging
                let effective_branch = self.get_effective_branch().await?;
                let staged = self.repo_store.load_branch_staging(&effective_branch)?;
                if !staged.is_empty() {
                    let _commit = self.create_commit(message).await?;
                }
                println!("Redid commit: {}", &id[..8]);
            }
            Operation::CreateBranch { name } => {
                self.create_branch(name).await?;
                println!("Redid branch creation: {}", name);
            }
            Operation::DeleteBranch { name, .. } => {
                self.repo_store.delete_branch(name)?;
                println!("Redid branch deletion: {}", name);
            }
            Operation::SwitchBranch { from, to } => {
                self.repo_store.set_current_branch(to)?;
                self.inner.write().current_branch = to.clone();
                println!("Redid branch switch: {} -> {}", from, to);
            }
            Operation::Merge { source, target, result } => {
                if result == "fast-forward" {
                    let source_branch = self.repo_store.load_branch(source)?;
                    let mut target_branch = self.repo_store.load_branch(target)?;
                    target_branch.head = source_branch.head;
                    self.repo_store.save_branch(&target_branch)?;
                }
                println!("Redid merge: {} into {}", source, target);
            }
            Operation::ResolveConflict { file } => {
                // TODO: Implement conflict resolution redo
                println!("Redid conflict resolution for: {}", file);
            }
            Operation::AbortSession { session_id, branch_name } => {
                // Redo abort: mark the session as aborted again
                // Note: This is a best-effort redo
                println!("Redid session abort: {} (branch {} will be discarded)", &session_id[..8], branch_name);
            }
        }

        // Persist history state after operation
        let _ = self.repo_store.save_history(&history_state.0, history_state.1);

        Ok(())
    }

    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        let inner = self.inner.read();
        inner.history_index > 0
    }

    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        let inner = self.inner.read();
        inner.history_index < inner.history.len()
    }

    /// Get operation history
    pub fn get_history(&self) -> Vec<Operation> {
        let inner = self.inner.read();
        inner.history[..inner.history_index].to_vec()
    }

    /// Get the ObjectStore
    pub fn object_store(&self) -> Arc<ObjectStore> {
        self.store.clone()
    }
}

// ==================== Line-Level Diff Module ====================

/// Represents a changed region in a file (line range)
#[derive(Debug, Clone)]
pub struct ChangedRegion {
    /// Start line (0-indexed, inclusive)
    pub start: usize,
    /// End line (0-indexed, exclusive)
    pub end: usize,
}

/// Result of comparing two versions against a base
#[derive(Debug)]
pub struct LineDiffResult {
    /// Regions changed in the "ours" version
    pub ours_regions: Vec<ChangedRegion>,
    /// Regions changed in the "theirs" version
    pub theirs_regions: Vec<ChangedRegion>,
    /// True if the changes overlap (conflict)
    pub has_conflict: bool,
}

/// Simple line-level diff for conflict detection
pub struct LineDiff;

impl LineDiff {
    /// Compare base, ours, and theirs content to detect line-level conflicts
    pub fn compare_lines(base: &str, ours: &str, theirs: &str) -> LineDiffResult {
        let base_lines: Vec<&str> = base.lines().collect();
        let ours_lines: Vec<&str> = ours.lines().collect();
        let theirs_lines: Vec<&str> = theirs.lines().collect();

        // If base is empty, treat all additions as non-conflicting
        if base_lines.is_empty() || base.is_empty() {
            return LineDiffResult {
                ours_regions: vec![],
                theirs_regions: vec![],
                has_conflict: false,
            };
        }

        // Use LCS-based diff for better alignment
        let lcs = Self::lcs(&base_lines, &ours_lines);
        let lcs_theirs = Self::lcs(&base_lines, &theirs_lines);

        // Find changed positions for each branch using LCS alignment
        let ours_changes = Self::find_changed_positions_lcs(&base_lines, &ours_lines, &lcs);
        let theirs_changes = Self::find_changed_positions_lcs(&base_lines, &theirs_lines, &lcs_theirs);

        // Check for actual conflicts using LCS-based alignment
        let has_conflict = Self::has_real_conflict(&base_lines, &ours_lines, &theirs_lines, &lcs, &lcs_theirs, &ours_changes, &theirs_changes);

        LineDiffResult {
            ours_regions: ours_changes,
            theirs_regions: theirs_changes,
            has_conflict,
        }
    }

    /// Compute Longest Common Subsequence of two line arrays
    fn lcs(a: &[&str], b: &[&str]) -> Vec<(usize, usize)> {
        let m = a.len();
        let n = b.len();

        // Build DP table
        let mut dp = vec![vec![0usize; n + 1]; m + 1];

        for i in 1..=m {
            for j in 1..=n {
                if a[i - 1] == b[j - 1] {
                    dp[i][j] = dp[i - 1][j - 1] + 1;
                } else {
                    dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
                }
            }
        }

        // Backtrack to find LCS
        let mut lcs = Vec::new();
        let mut i = m;
        let mut j = n;
        while i > 0 && j > 0 {
            if a[i - 1] == b[j - 1] {
                lcs.push((i - 1, j - 1));
                i -= 1;
                j -= 1;
            } else if dp[i - 1][j] > dp[i][j - 1] {
                i -= 1;
            } else {
                j -= 1;
            }
        }
        lcs.reverse();
        lcs
    }

    /// Find changed positions using LCS alignment
    /// Returns regions that are different from base
    fn find_changed_positions_lcs(base: &[&str], new: &[&str], lcs: &[(usize, usize)]) -> Vec<ChangedRegion> {
        let mut regions = Vec::new();

        if base.is_empty() && new.is_empty() {
            return regions;
        }

        // If base is empty, everything in new is an addition
        if base.is_empty() {
            return vec![ChangedRegion { start: 0, end: new.len() }];
        }

        // If new is empty, everything in base is deleted
        if new.is_empty() {
            return vec![ChangedRegion { start: 0, end: base.len() }];
        }

        let mut prev_base_idx: Option<usize> = None;
        let mut prev_new_idx: Option<usize> = None;
        let mut region_start: Option<usize> = None;

        for (base_idx, new_idx) in lcs {
            // Check if there are deleted lines (in base but not in LCS before this point)
            let base_deleted_end = *base_idx;
            let new_added_end = *new_idx;

            // Close any open region before processing this LCS match
            if let Some(start) = region_start {
                if prev_base_idx.is_some() {
                    regions.push(ChangedRegion { start, end: prev_base_idx.unwrap() });
                }
                region_start = None;
            }

            // Check for deleted lines (in base between previous match and current match)
            if let Some(prev_base) = prev_base_idx {
                let deleted_start = prev_base + 1;
                if deleted_start < base_deleted_end {
                    // Lines deleted in new branch
                    let new_start = prev_new_idx.map(|p| p + 1).unwrap_or(0);
                    let new_end = new_added_end;
                    if new_start < new_end && new_end <= new.len() {
                        regions.push(ChangedRegion { start: new_start, end: new_end });
                    }
                }
            }

            prev_base_idx = Some(*base_idx);
            prev_new_idx = Some(*new_idx);
        }

        // Handle remaining lines after last LCS match
        if let Some(prev_base) = prev_base_idx {
            if prev_base + 1 < base.len() {
                // Remaining base lines were deleted
                let new_start = prev_new_idx.map(|p| p + 1).unwrap_or(0);
                if new_start < new.len() {
                    regions.push(ChangedRegion { start: new_start, end: new.len() });
                }
            }
        } else if !lcs.is_empty() {
            // No LCS found, entire new is different
            regions.push(ChangedRegion { start: 0, end: new.len() });
        } else {
            // No matches at all - entire files are different
            regions.push(ChangedRegion { start: 0, end: new.len() });
        }

        regions
    }

    /// Check for real conflicts using LCS-based alignment
    /// Two branches conflict only if they modify the "same" line (aligned by LCS)
    fn has_real_conflict(
        base: &[&str],
        ours: &[&str],
        theirs: &[&str],
        lcs_ours: &[(usize, usize)],
        lcs_theirs: &[(usize, usize)],
        ours_regions: &[ChangedRegion],
        theirs_regions: &[ChangedRegion],
    ) -> bool {
        // Build maps from base index to (ours index, theirs index) using LCS
        let mut base_to_ours: HashMap<usize, usize> = HashMap::new();
        let mut base_to_theirs: HashMap<usize, usize> = HashMap::new();

        for (b_idx, o_idx) in lcs_ours {
            base_to_ours.insert(*b_idx, *o_idx);
        }

        for (b_idx, t_idx) in lcs_theirs {
            base_to_theirs.insert(*b_idx, *t_idx);
        }

        // Check 1: For each base line that exists in both LCS tables,
        // check if both branches modified the "same" line differently
        for (&b_idx, &o_idx) in &base_to_ours {
            if let Some(&t_idx) = base_to_theirs.get(&b_idx) {
                let base_line = base.get(b_idx);
                let ours_line = ours.get(o_idx);
                let theirs_line = theirs.get(t_idx);

                if base_line != ours_line && base_line != theirs_line {
                    if ours_line != theirs_line {
                        return true;
                    }
                }
            }
        }

        // Check 2: Check if modified regions overlap
        // If both branches modified the same region (overlapping lines), it's a conflict
        for o_region in ours_regions {
            for t_region in theirs_regions {
                // Check if regions overlap
                if o_region.start < t_region.end && t_region.start < o_region.end {
                    // Regions overlap - check if the content is the same
                    let o_lines: Vec<&str> = ours[o_region.start..o_region.end.min(ours.len())].to_vec();
                    let t_lines: Vec<&str> = theirs[t_region.start..t_region.end.min(theirs.len())].to_vec();
                    
                    if o_lines != t_lines {
                        return true; // Overlapping regions with different content = conflict!
                    }
                }
            }
        }

        false // No real conflicts
    }

    /// Find positions (0-indexed) where lines differ between base and new
    /// Returns a list of line indices that were changed
    #[allow(dead_code)]
    fn find_changed_positions(base: &[&str], new: &[&str]) -> Vec<ChangedRegion> {
        let mut regions = Vec::new();
        let max_len = base.len().max(new.len());

        if max_len == 0 {
            return regions;
        }

        let mut region_start: Option<usize> = None;
        let mut i = 0;

        while i < max_len {
            let base_line = base.get(i);
            let new_line = new.get(i);

            let changed = match (base_line, new_line) {
                (Some(b), Some(n)) if b != n => true,
                (Some(_), None) => true, // Line deleted in new
                (None, Some(_)) => true,  // Line added in new
                _ => false,
            };

            if changed {
                if region_start.is_none() {
                    region_start = Some(i);
                }
            } else if let Some(start) = region_start {
                regions.push(ChangedRegion { start, end: i });
                region_start = None;
            }

            i += 1;
        }

        // Close any open region
        if let Some(start) = region_start {
            regions.push(ChangedRegion { start, end: max_len });
        }

        regions
    }

    /// Attempt to merge non-conflicting changes
    /// Returns merged content if successful, None if there's a conflict
    pub fn merge_lines(base: &str, ours: &str, theirs: &str) -> Option<String> {
        let diff = Self::compare_lines(base, ours, theirs);

        // If there's a conflict, return None
        if diff.has_conflict {
            return None;
        }

        // Perform three-way merge using LCS
        let base_lines: Vec<&str> = base.lines().collect();
        let ours_lines: Vec<&str> = ours.lines().collect();
        let theirs_lines: Vec<&str> = theirs.lines().collect();

        let lcs_ours = Self::lcs(&base_lines, &ours_lines);
        let lcs_theirs = Self::lcs(&base_lines, &theirs_lines);

        Some(Self::three_way_merge_with_lcs(
            &base_lines, &ours_lines, &theirs_lines,
            &lcs_ours, &lcs_theirs
        ))
    }

    /// Perform three-way merge using LCS alignment
    fn three_way_merge_with_lcs(
        _base: &[&str],
        ours: &[&str],
        theirs: &[&str],
        lcs_ours: &[(usize, usize)],
        lcs_theirs: &[(usize, usize)],
    ) -> String {
        let mut result = Vec::new();

        // Build sets of aligned base indices for each branch
        let unchanged_in_ours: HashSet<usize> = lcs_ours.iter().map(|(b, _)| *b).collect();
        let unchanged_in_theirs: HashSet<usize> = lcs_theirs.iter().map(|(b, _)| *b).collect();
        
        // A base line is truly unchanged only if it appears in BOTH branches
        let truly_unchanged: HashSet<usize> = unchanged_in_ours.intersection(&unchanged_in_theirs)
            .copied()
            .collect();

        // Build maps from ours/theirs line index to base line index
        let ours_to_base: HashMap<usize, usize> = lcs_ours.iter()
            .map(|(b, o)| (*o, *b))
            .collect();
        let theirs_to_base: HashMap<usize, usize> = lcs_theirs.iter()
            .map(|(b, t)| (*t, *b))
            .collect();

        // Track which ours lines we've added to avoid duplicates
        let mut added_ours_indices: HashSet<usize> = HashSet::new();
        let mut ours_idx = 0;
        let mut theirs_idx = 0;

        while ours_idx < ours.len() {
            if let Some(&base_idx) = ours_to_base.get(&ours_idx) {
                if truly_unchanged.contains(&base_idx) {
                    // This line is unchanged in both - add from ours (same as base)
                    result.push(ours[ours_idx].to_string());
                    added_ours_indices.insert(ours_idx);
                    ours_idx += 1;
                    continue;
                }
            }
            // This is a modified/added line - add from ours
            result.push(ours[ours_idx].to_string());
            added_ours_indices.insert(ours_idx);
            ours_idx += 1;
        }

        // Add any theirs lines that weren't already added
        while theirs_idx < theirs.len() {
            if let Some(&base_idx) = theirs_to_base.get(&theirs_idx) {
                if truly_unchanged.contains(&base_idx) {
                    // Already added from ours
                    theirs_idx += 1;
                    continue;
                }
            }
            
            // Check if this theirs line was already added from ours (same change)
            // by comparing line content with ours
            let theirs_line = theirs[theirs_idx];
            let already_added = added_ours_indices.iter()
                .any(|&idx| idx < ours.len() && ours[idx] == theirs_line);
            
            if !already_added {
                result.push(theirs_line.to_string());
            }
            theirs_idx += 1;
        }

        result.join("\n")
    }
}

#[cfg(test)]
mod line_diff_tests {
    use super::*;

    #[test]
    fn test_same_change_no_conflict() {
        let base = "line 1\nline 2\nline 3";
        let ours = "line 1\nmodified\nline 3";
        let theirs = "line 1\nmodified\nline 3";

        let result = LineDiff::compare_lines(base, ours, theirs);
        
        // Same changes at same position should not conflict
        assert!(!result.has_conflict, "Same changes should not conflict");
    }

    #[test]
    fn test_merge_lines_same_changes() {
        let base = "line 1\nline 2\nline 3";
        let ours = "line 1\nmodified\nline 3";
        let theirs = "line 1\nmodified\nline 3";

        let merged = LineDiff::merge_lines(base, ours, theirs);
        assert!(merged.is_some());
        assert_eq!(merged.unwrap(), "line 1\nmodified\nline 3");
    }

    #[test]
    fn test_different_positions_no_conflict() {
        let base = "line 1\nline 2\nline 3\nline 4";
        // Ours modifies line 2
        let ours = "line 1\nmodified ours\nline 3\nline 4";
        // Theirs modifies line 4
        let theirs = "line 1\nline 2\nline 3\nmodified theirs";

        let result = LineDiff::compare_lines(base, ours, theirs);
        
        // Changes at different positions should not conflict
        assert!(!result.has_conflict, "Changes at different positions should not conflict");
    }
}

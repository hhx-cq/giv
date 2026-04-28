//! Snapshot and file change tracking
//! Implements the snapshot system for v0.2.0

use crate::gitignore::GitIgnore;
use crate::storage::object_store::{Object, ObjectStore, TreeEntry};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Represents a snapshot of the working tree
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    /// Snapshot ID (hash of the tree)
    pub id: String,
    /// Files in this snapshot (path -> blob ID)
    pub files: Vec<FileEntry>,
    /// Root tree hash
    pub root_tree: String,
    /// Parent snapshot ID (if any)
    pub parent: Option<String>,
    /// Snapshot timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl Snapshot {
    /// Create a new snapshot from the working directory
    pub async fn create(
        object_store: &ObjectStore,
        working_dir: &Path,
        parent_id: Option<String>,
    ) -> Result<Self> {
        Self::create_with_ignore(object_store, working_dir, parent_id, &GitIgnore::new()).await
    }

    /// Create a new snapshot from the working directory with gitignore support
    pub async fn create_with_ignore(
        object_store: &ObjectStore,
        working_dir: &Path,
        parent_id: Option<String>,
        gitignore: &GitIgnore,
    ) -> Result<Self> {
        let mut files = Vec::new();
        let mut all_entries: Vec<TreeEntry> = Vec::new();

        // Walk through working directory
        for entry in WalkDir::new(working_dir)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Skip .giv directory
            if path.to_string_lossy().contains(".giv") {
                continue;
            }

            if path.is_file() {
                let relative = path.strip_prefix(working_dir).unwrap_or(path);

                // Skip files matching gitignore patterns
                if gitignore.should_ignore(relative, working_dir) {
                    continue;
                }

                let content = std::fs::read(path)?;
                let blob_hash = object_store.store_blob(content).await?;

                files.push(FileEntry {
                    path: relative.to_path_buf(),
                    blob_id: blob_hash.clone(),
                    mode: 0o100644, // Regular file
                });

                all_entries.push(TreeEntry {
                    name: relative.file_name().unwrap_or_default().to_string_lossy().to_string(),
                    hash: blob_hash,
                    entry_type: 'B',
                });
            }
        }

        // Build tree structure (simplified - single level)
        let tree = Object::tree(all_entries);
        let tree_hash = object_store.store(tree).await?;

        Ok(Self {
            id: tree_hash.clone(),
            files,
            root_tree: tree_hash,
            parent: parent_id,
            timestamp: chrono::Utc::now(),
        })
    }

    /// Create a snapshot from staged files
    pub async fn from_staged(
        object_store: &ObjectStore,
        staged_files: &HashMap<String, crate::storage::StagedFile>,
        parent_id: Option<String>,
    ) -> Result<Self> {
        let mut files = Vec::new();
        let mut all_entries = Vec::new();

        for (path_str, staged) in staged_files {
            let path = PathBuf::from(path_str);

            files.push(FileEntry {
                path: path.clone(),
                blob_id: staged.blob_hash.clone(),
                mode: 0o100644,
            });

            all_entries.push(TreeEntry {
                name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                hash: staged.blob_hash.clone(),
                entry_type: 'B',
            });
        }

        // Build tree structure
        let tree = Object::tree(all_entries);
        let tree_hash = object_store.store(tree).await?;

        Ok(Self {
            id: tree_hash.clone(),
            files,
            root_tree: tree_hash,
            parent: parent_id,
            timestamp: chrono::Utc::now(),
        })
    }

    /// Create a snapshot from a map of file paths to blob hashes (already merged)
    pub async fn from_merged_files(
        object_store: &ObjectStore,
        file_map: HashMap<String, String>,
        parent_id: Option<String>,
    ) -> Result<Self> {
        let mut files = Vec::new();
        let mut all_entries = Vec::new();

        for (path_str, blob_id) in &file_map {
            let path = PathBuf::from(path_str);

            files.push(FileEntry {
                path: path.clone(),
                blob_id: blob_id.clone(),
                mode: 0o100644,
            });

            all_entries.push(TreeEntry {
                name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                hash: blob_id.clone(),
                entry_type: 'B',
            });
        }

        // Build tree structure
        let tree = Object::tree(all_entries);
        let tree_hash = object_store.store(tree).await?;

        Ok(Self {
            id: tree_hash.clone(),
            files,
            root_tree: tree_hash,
            parent: parent_id,
            timestamp: chrono::Utc::now(),
        })
    }

    /// Get file content by path
    pub async fn get_file(&self, object_store: &ObjectStore, path: &Path) -> Result<Option<Vec<u8>>> {
        for file in &self.files {
            if file.path == path {
                let obj = object_store.get(&file.blob_id).await?;
                return Ok(obj.as_blob());
            }
        }
        Ok(None)
    }

    /// Serialize to JSON bytes
    pub fn to_json(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(self)?)
    }

    /// Deserialize from JSON bytes
    pub fn from_json(data: &[u8]) -> Result<Self> {
        Ok(serde_json::from_slice(data)?)
    }
}

/// A file entry in a snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    /// Relative path from repository root
    pub path: PathBuf,
    /// Blob ID of file content
    pub blob_id: String,
    /// File permissions
    pub mode: u32,
}

/// Represents a change to a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChange {
    /// Path of the changed file
    pub path: PathBuf,
    /// Type of change
    pub status: ChangeStatus,
    /// Old blob hash (for modified/deleted files)
    pub old_hash: Option<String>,
    /// New blob hash (for added/modified files)
    pub new_hash: Option<String>,
}

impl FileChange {
    /// Create an added file change
    pub fn added(path: PathBuf, new_hash: String) -> Self {
        Self {
            path,
            status: ChangeStatus::Added,
            old_hash: None,
            new_hash: Some(new_hash),
        }
    }

    /// Create a modified file change
    pub fn modified(path: PathBuf, old_hash: String, new_hash: String) -> Self {
        Self {
            path,
            status: ChangeStatus::Modified,
            old_hash: Some(old_hash),
            new_hash: Some(new_hash),
        }
    }

    /// Create a deleted file change
    pub fn deleted(path: PathBuf, old_hash: String) -> Self {
        Self {
            path,
            status: ChangeStatus::Deleted,
            old_hash: Some(old_hash),
            new_hash: None,
        }
    }
}

/// Change status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ChangeStatus {
    /// File was added
    Added,
    /// File was modified
    Modified,
    /// File was deleted
    Deleted,
    /// File was renamed
    Renamed,
    /// File type changed
    TypeChanged,
}

impl std::fmt::Display for ChangeStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChangeStatus::Added => write!(f, "A"),
            ChangeStatus::Modified => write!(f, "M"),
            ChangeStatus::Deleted => write!(f, "D"),
            ChangeStatus::Renamed => write!(f, "R"),
            ChangeStatus::TypeChanged => write!(f, "T"),
        }
    }
}

/// Diff two snapshots and return the changes
pub fn diff_snapshots(old: &Snapshot, new: &Snapshot) -> Vec<FileChange> {
    let mut changes = Vec::new();

    // Build lookup maps
    let old_files: HashMap<&PathBuf, &FileEntry> = old.files.iter()
        .map(|f| (&f.path, f))
        .collect();

    let new_files: HashMap<&PathBuf, &FileEntry> = new.files.iter()
        .map(|f| (&f.path, f))
        .collect();

    // Find added and modified files
    for (path, new_entry) in &new_files {
        match old_files.get(path) {
            Some(old_entry) => {
                if old_entry.blob_id != new_entry.blob_id {
                    changes.push(FileChange::modified(
                        (*path).clone(),
                        old_entry.blob_id.clone(),
                        new_entry.blob_id.clone(),
                    ));
                }
            }
            None => {
                changes.push(FileChange::added(
                    (*path).clone(),
                    new_entry.blob_id.clone(),
                ));
            }
        }
    }

    // Find deleted files
    for (path, old_entry) in &old_files {
        if !new_files.contains_key(path) {
            changes.push(FileChange::deleted(
                (*path).clone(),
                old_entry.blob_id.clone(),
            ));
        }
    }

    changes
}

/// Snapshot manager for storing and retrieving snapshots
pub struct SnapshotManager {
    path: PathBuf,
}

impl SnapshotManager {
    /// Create a new snapshot manager
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Ensure the snapshots directory exists
    pub fn ensure_dir(&self) -> Result<()> {
        std::fs::create_dir_all(&self.path)?;
        Ok(())
    }

    /// Save a snapshot
    pub fn save(&self, snapshot: &Snapshot) -> Result<()> {
        self.ensure_dir()?;
        let path = self.snapshot_path(&snapshot.id);
        let json = serde_json::to_string_pretty(snapshot)?;
        std::fs::write(&path, json)?;
        Ok(())
    }

    /// Load a snapshot by ID
    pub fn load(&self, id: &str) -> Result<Snapshot> {
        let path = self.snapshot_path(id);
        let json = std::fs::read_to_string(&path)?;
        Ok(serde_json::from_str(&json)?)
    }

    /// Check if a snapshot exists
    pub fn exists(&self, id: &str) -> bool {
        self.snapshot_path(id).exists()
    }

    /// Get the path for a snapshot
    fn snapshot_path(&self, id: &str) -> PathBuf {
        self.path.join(format!("{}.json", id))
    }

    /// List all snapshots
    pub fn list(&self) -> Result<Vec<String>> {
        let mut ids = Vec::new();

        if let Ok(entries) = std::fs::read_dir(&self.path) {
            for entry in entries.filter_map(|e| e.ok()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".json") {
                    let id = name.trim_end_matches(".json").to_string();
                    ids.push(id);
                }
            }
        }

        Ok(ids)
    }

    /// Delete a snapshot
    pub fn delete(&self, id: &str) -> Result<()> {
        let path = self.snapshot_path(id);
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_snapshot_creation() {
        let temp_dir = tempfile::tempdir().unwrap();
        let object_store = ObjectStore::create(&temp_dir.path().join("objects"))
            .await
            .unwrap();

        // Create a test file
        let test_content = b"Hello, World!";
        let hash = object_store.store_blob(test_content.to_vec()).await.unwrap();

        // Create snapshot manually
        let snapshot = Snapshot {
            id: hash.clone(),
            files: vec![FileEntry {
                path: PathBuf::from("test.txt"),
                blob_id: hash.clone(),
                mode: 0o100644,
            }],
            root_tree: hash,
            parent: None,
            timestamp: chrono::Utc::now(),
        };

        assert_eq!(snapshot.files.len(), 1);
        assert_eq!(snapshot.files[0].path, PathBuf::from("test.txt"));
    }

    #[test]
    fn test_diff_snapshots() {
        let old = Snapshot {
            id: "old".to_string(),
            files: vec![
                FileEntry {
                    path: PathBuf::from("file1.txt"),
                    blob_id: "hash1".to_string(),
                    mode: 0o100644,
                },
                FileEntry {
                    path: PathBuf::from("file2.txt"),
                    blob_id: "hash2".to_string(),
                    mode: 0o100644,
                },
            ],
            root_tree: "old_tree".to_string(),
            parent: None,
            timestamp: chrono::Utc::now(),
        };

        let new = Snapshot {
            id: "new".to_string(),
            files: vec![
                FileEntry {
                    path: PathBuf::from("file1.txt"),
                    blob_id: "hash1_modified".to_string(), // Modified
                    mode: 0o100644,
                },
                FileEntry {
                    path: PathBuf::from("file3.txt"),
                    blob_id: "hash3".to_string(), // Added
                    mode: 0o100644,
                },
            ],
            root_tree: "new_tree".to_string(),
            parent: Some("old".to_string()),
            timestamp: chrono::Utc::now(),
        };

        let changes = diff_snapshots(&old, &new);

        // Should have: 1 modified, 1 added, 1 deleted
        assert_eq!(changes.len(), 3);

        let modified: Vec<_> = changes.iter()
            .filter(|c| c.status == ChangeStatus::Modified)
            .collect();
        assert_eq!(modified.len(), 1);

        let added: Vec<_> = changes.iter()
            .filter(|c| c.status == ChangeStatus::Added)
            .collect();
        assert_eq!(added.len(), 1);

        let deleted: Vec<_> = changes.iter()
            .filter(|c| c.status == ChangeStatus::Deleted)
            .collect();
        assert_eq!(deleted.len(), 1);
    }
}

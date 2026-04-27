//! Content-addressable object store

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use parking_lot::RwLock;

/// Object types in the store
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectType {
    /// Blob - file content
    Blob,
    /// Tree - directory listing
    Tree,
    /// Commit - snapshot reference
    Commit,
    /// Tag - annotated tag
    Tag,
}

impl ObjectType {
    fn as_byte(&self) -> u8 {
        match self {
            ObjectType::Blob => b'B',
            ObjectType::Tree => b'T',
            ObjectType::Commit => b'C',
            ObjectType::Tag => b'G',
        }
    }

    fn from_byte(b: u8) -> Option<Self> {
        match b {
            b'B' => Some(ObjectType::Blob),
            b'T' => Some(ObjectType::Tree),
            b'C' => Some(ObjectType::Commit),
            b'G' => Some(ObjectType::Tag),
            _ => None,
        }
    }
}

/// A stored object
#[derive(Debug, Clone)]
pub struct Object {
    /// Object type
    pub object_type: ObjectType,
    /// Raw content
    pub data: Vec<u8>,
}

impl Object {
    /// Calculate SHA-256 hash of object
    pub fn hash(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(&self.to_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Serialize object to bytes (type prefix + content)
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![self.object_type.as_byte()];
        bytes.extend_from_slice(&self.data);
        bytes
    }

    /// Deserialize object from bytes
    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.is_empty() {
            anyhow::bail!("Empty object data");
        }
        let object_type = ObjectType::from_byte(bytes[0])
            .ok_or_else(|| anyhow!("Invalid object type byte: {}", bytes[0]))?;
        let data = bytes[1..].to_vec();
        Ok(Self { object_type, data })
    }

    /// Create a blob object
    pub fn blob(content: Vec<u8>) -> Self {
        Self { object_type: ObjectType::Blob, data: content }
    }

    /// Create a tree object
    pub fn tree(entries: Vec<TreeEntry>) -> Self {
        let data = serde_json::to_vec(&entries).unwrap_or_default();
        Self { object_type: ObjectType::Tree, data }
    }

    /// Create a commit object
    pub fn commit(content: Vec<u8>) -> Self {
        Self { object_type: ObjectType::Commit, data: content }
    }

    /// Get tree entries if this is a tree object
    pub fn as_tree(&self) -> Option<Vec<TreeEntry>> {
        if self.object_type == ObjectType::Tree {
            serde_json::from_slice(&self.data).ok()
        } else {
            None
        }
    }

    /// Get blob content if this is a blob object
    pub fn as_blob(&self) -> Option<Vec<u8>> {
        if self.object_type == ObjectType::Blob {
            Some(self.data.clone())
        } else {
            None
        }
    }
}

/// A tree entry representing a file or directory
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeEntry {
    /// Entry name (filename or directory name)
    pub name: String,
    /// Object hash (blob hash for files, tree hash for directories)
    pub hash: String,
    /// Entry type ('B' for blob, 'T' for tree)
    pub entry_type: char,
}

/// Content-addressable object store with disk persistence
pub struct ObjectStore {
    /// In-memory cache of objects
    cache: Arc<RwLock<HashMap<String, Object>>>,
    /// Path to disk storage
    path: PathBuf,
    /// Dirty hashes that need to be written to disk
    dirty: Arc<RwLock<HashSet<String>>>,
}

impl ObjectStore {
    /// Create a new object store
    pub async fn create(path: &Path) -> Result<Self> {
        fs::create_dir_all(path)?;
        Ok(Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            path: path.to_path_buf(),
            dirty: Arc::new(RwLock::new(HashSet::new())),
        })
    }

    /// Open existing object store
    pub async fn open(path: &Path) -> Result<Self> {
        if !path.exists() {
            fs::create_dir_all(path)?;
        }
        Ok(Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            path: path.to_path_buf(),
            dirty: Arc::new(RwLock::new(HashSet::new())),
        })
    }

    /// Get the path for an object hash (sharded by first 2 chars)
    fn object_path(&self, hash: &str) -> PathBuf {
        let prefix = &hash[..2];
        let obj_dir = self.path.join(prefix);
        obj_dir.join(&hash[2..])
    }

    /// Store an object and return its hash
    pub async fn store(&self, object: Object) -> Result<String> {
        let hash = object.hash();

        // Store in memory cache
        {
            let mut cache = self.cache.write();
            cache.insert(hash.clone(), object);
        }

        // Mark as dirty for later persistence
        {
            let mut dirty = self.dirty.write();
            dirty.insert(hash.clone());
        }

        // Flush to disk immediately
        self.flush_object(&hash)?;

        Ok(hash)
    }

    /// Store a blob and return its hash
    pub async fn store_blob(&self, content: Vec<u8>) -> Result<String> {
        let object = Object::blob(content);
        self.store(object).await
    }

    /// Retrieve an object by hash
    pub async fn get(&self, hash: &str) -> Result<Object> {
        // Check cache first
        {
            let cache = self.cache.read();
            if let Some(obj) = cache.get(hash) {
                return Ok(obj.clone());
            }
        }

        // Load from disk
        let obj = self.load_from_disk(hash)?;

        // Update cache
        {
            let mut cache = self.cache.write();
            cache.insert(hash.to_string(), obj.clone());
        }

        Ok(obj)
    }

    /// Load object from disk
    fn load_from_disk(&self, hash: &str) -> Result<Object> {
        let path = self.object_path(hash);

        if !path.exists() {
            anyhow::bail!("Object not found: {}", hash);
        }

        let mut file = fs::File::open(&path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;

        Object::from_bytes(&bytes)
    }

    /// Flush an object to disk
    fn flush_object(&self, hash: &str) -> Result<()> {
        let cache = self.cache.read();
        if let Some(object) = cache.get(hash) {
            let path = self.object_path(hash);
            let prefix = &hash[..2];
            let obj_dir = self.path.join(prefix);

            fs::create_dir_all(&obj_dir)?;

            let mut file = fs::File::create(&path)?;
            file.write_all(&object.to_bytes())?;
        }
        Ok(())
    }

    /// Flush all dirty objects to disk
    pub fn flush(&self) -> Result<()> {
        let dirty: Vec<String>;
        {
            dirty = self.dirty.read().iter().cloned().collect();
        }

        for hash in dirty {
            self.flush_object(&hash)?;
        }

        {
            let mut dirty_set = self.dirty.write();
            dirty_set.clear();
        }

        Ok(())
    }

    /// Check if object exists
    pub async fn exists(&self, hash: &str) -> bool {
        // Check cache
        {
            let cache = self.cache.read();
            if cache.contains_key(hash) {
                return true;
            }
        }

        // Check disk
        self.object_path(hash).exists()
    }

    /// List all object hashes
    pub async fn list(&self) -> Vec<String> {
        let mut hashes = Vec::new();

        // Collect from cache
        {
            let cache = self.cache.read();
            hashes.extend(cache.keys().cloned());
        }

        // Scan disk for objects not in cache
        if let Ok(entries) = fs::read_dir(&self.path) {
            for entry in entries.filter_map(|e| e.ok()) {
                let prefix = entry.file_name().to_string_lossy().to_string();
                if prefix.len() == 2 {
                    if let Ok(sub_entries) = fs::read_dir(entry.path()) {
                        for sub_entry in sub_entries.filter_map(|e| e.ok()) {
                            let name = sub_entry.file_name().to_string_lossy().to_string();
                            let hash = format!("{}{}", prefix, name);
                            if !hashes.contains(&hash) {
                                hashes.push(hash);
                            }
                        }
                    }
                }
            }
        }

        hashes
    }

    /// Get object count
    pub async fn count(&self) -> usize {
        self.list().await.len()
    }

    /// Get the underlying path
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_store_and_retrieve() {
        let temp_dir = tempfile::tempdir().unwrap();
        let store = ObjectStore::open(temp_dir.path()).await.unwrap();

        let object = Object::blob(b"Hello, World!".to_vec());

        let hash = store.store(object.clone()).await.unwrap();
        let retrieved = store.get(&hash).await.unwrap();

        assert_eq!(retrieved.data, object.data);
        assert_eq!(retrieved.object_type, ObjectType::Blob);
    }

    #[tokio::test]
    async fn test_tree_object() {
        let temp_dir = tempfile::tempdir().unwrap();
        let store = ObjectStore::open(temp_dir.path()).await.unwrap();

        let entries = vec![
            TreeEntry {
                name: "file.txt".to_string(),
                hash: "abc123".to_string(),
                entry_type: 'B',
            },
            TreeEntry {
                name: "subdir".to_string(),
                hash: "def456".to_string(),
                entry_type: 'T',
            },
        ];

        let tree = Object::tree(entries);
        let hash = store.store(tree).await.unwrap();
        let retrieved = store.get(&hash).await.unwrap();

        let tree_entries = retrieved.as_tree().unwrap();
        assert_eq!(tree_entries.len(), 2);
        assert_eq!(tree_entries[0].name, "file.txt");
    }

    #[tokio::test]
    async fn test_object_persistence() {
        let temp_dir = tempfile::tempdir().unwrap();
        let store = ObjectStore::open(temp_dir.path()).await.unwrap();

        // Store an object
        let object = Object::blob(b"Test content".to_vec());
        let hash = store.store(object).await.unwrap();

        // Create a new store instance (simulating restart)
        drop(store);
        let new_store = ObjectStore::open(temp_dir.path()).await.unwrap();

        // Object should still be accessible
        let retrieved = new_store.get(&hash).await.unwrap();
        assert_eq!(retrieved.as_blob(), Some(b"Test content".to_vec()));
    }
}

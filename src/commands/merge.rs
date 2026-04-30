//! Merge command - merge branches together with conflict resolution

use crate::core::repository::Repository;
use crate::error::Result;
use anyhow::Context;
use serde::{Deserialize, Serialize};

/// Merge result type
#[derive(Debug, Clone)]
pub enum MergeResult {
    /// Fast-forward merge
    FastForward,
    /// Merge with new commit
    Merged { commit_id: String },
    /// Merge conflict
    Conflict {
        files: Vec<ConflictFile>,
    },
}

/// Represents a file with conflicts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictFile {
    /// Path to the conflicting file
    pub path: String,
    /// Original content (base/common ancestor)
    pub base: Option<String>,
    /// Current branch content
    pub ours: Option<String>,
    /// Target branch content
    pub theirs: Option<String>,
}

impl std::fmt::Display for ConflictFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.path)
    }
}

/// Resolution options for a conflict
#[derive(Debug, Clone)]
pub enum ConflictResolution {
    /// Keep our version (current branch)
    Ours,
    /// Keep their version (target branch)
    Theirs,
    /// Use a custom merged version
    Custom(String),
    /// Skip this file
    Skip,
}

impl MergeResult {
    /// Returns true if there are conflicts
    pub fn has_conflicts(&self) -> bool {
        matches!(self, MergeResult::Conflict { .. })
    }

    /// Get conflict files if any
    pub fn conflicts(&self) -> Option<&Vec<ConflictFile>> {
        match self {
            MergeResult::Conflict { files } => Some(files),
            _ => None,
        }
    }
}

impl std::fmt::Display for MergeResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MergeResult::FastForward => write!(f, "Fast-forward merge"),
            MergeResult::Merged { commit_id } => {
                write!(f, "Merge completed successfully (commit: {})", &commit_id[..8])
            }
            MergeResult::Conflict { files } => {
                writeln!(f, "Merge conflict in {} files:", files.len())?;
                for file in files {
                    writeln!(f, "  - {}", file.path)?;
                }
                Ok(())
            }
        }
    }
}

/// Execute branch diff command
pub async fn execute(branch1: &str, branch2: &str, virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }

    let changes = repo.diff_branches(branch1, branch2).await?;

    if changes.is_empty() {
        println!("Branches '{}' and '{}' are identical.", branch1, branch2);
    } else {
        println!("Changes from '{}' to '{}':\n", branch1, branch2);
        for change in &changes {
            println!("  [{}] {}", change.status, change.path.display());
        }
    }

    Ok(())
}

/// Execute merge command
pub async fn merge(source: &str, target: &str, virtual_branch: Option<String>) -> Result<MergeResult> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }

    let result = repo.merge(source, target).await?;

    match &result {
        MergeResult::FastForward => {
            println!("Fast-forward merge completed.");
        }
        MergeResult::Merged { commit_id } => {
            println!("Merge completed successfully (commit: {})", &commit_id[..8]);
        }
        MergeResult::Conflict { files } => {
            println!("Merge conflict in {} files:", files.len());
            for file in files {
                println!("  - {}", file.path);
            }
            println!("\nUse 'giv merge --resolve <file>' to resolve conflicts.");
        }
    }

    Ok(result)
}

/// Show conflict visualization
pub async fn show_conflicts(source: &str, target: &str, virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }
    
    let conflicts = repo.detect_merge_conflicts(source, target).await?;

    if conflicts.is_empty() {
        println!("No conflicts detected between '{}' and '{}'.", source, target);
        return Ok(());
    }

    // In Git convention: "ours" = target (current branch), "theirs" = source (branch being merged)
    println!("\x1b[1;31m<<<<<<< {} (ours)\x1b[0m", target);
    for conflict in &conflicts {
        if let Some(ours) = &conflict.ours {
            println!("{}", ours);
        }
    }
    println!("\x1b[1;33m=======\x1b[0m");
    for conflict in &conflicts {
        if let Some(theirs) = &conflict.theirs {
            println!("{}", theirs);
        }
    }
    println!("\x1b[1;32m>>>>>>> {} (theirs)\x1b[0m", source);

    Ok(())
}

/// Resolve a specific conflict
pub async fn resolve_conflict(file_path: &str, resolution: ConflictResolution, virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }
    
    repo.resolve_file_conflict(file_path, resolution).await?;
    println!("Resolved conflict in '{}'.", file_path);

    Ok(())
}

/// Resolve all conflicts in a merge with a specific strategy
pub async fn resolve_all_conflicts(_source: &str, _target: &str, resolution: ConflictResolution, virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }
    
    // Get current merge state - collect conflict paths first to avoid holding read lock
    // while calling resolve_file_conflict (which needs write lock)
    let conflict_paths: Vec<String> = repo.get_merge_state()
        .map(|state| state.conflicts.iter().map(|c| c.path.clone()).collect())
        .unwrap_or_default();
    
    if conflict_paths.is_empty() {
        if repo.get_merge_state().is_none() {
            println!("No active merge in progress.");
        } else {
            println!("No conflicts to resolve.");
        }
        return Ok(());
    }
    
    // Resolve each conflict with the specified strategy
    for path in &conflict_paths {
        repo.resolve_file_conflict(path, resolution.clone()).await?;
        println!("Resolved conflict in '{}' using {:?}.", path, resolution);
    }
    
    println!("All conflicts resolved.");
    
    Ok(())
}

/// Abort an in-progress merge
pub async fn abort_merge(virtual_branch: Option<String>) -> Result<()> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    // Set virtual branch if provided
    if let Some(branch) = virtual_branch {
        repo.set_virtual_branch(Some(branch));
    }
    
    repo.abort_merge().await?;
    println!("Merge aborted. Working directory restored.");
    Ok(())
}

/// Perform a three-way merge
pub async fn three_way_merge(base: &str, ours: &str, theirs: &str) -> Result<MergeResult> {
    let repo = Repository::discover().await.context("Failed to discover repository")?;
    
    repo.three_way_merge(base, ours, theirs).await
}

/// Visualize merge result with side-by-side view
pub fn visualize_merge_result(result: &MergeResult) {
    match result {
        MergeResult::FastForward => {
            println!("\x1b[1;32m✓\x1b[0m Fast-forward merge - no new commit needed");
        }
        MergeResult::Merged { commit_id } => {
            println!("\x1b[1;32m✓\x1b[0m Merge completed successfully");
            println!("  New commit: \x1b[1;36m{}\x1b[0m", &commit_id[..8]);
        }
        MergeResult::Conflict { files } => {
            println!("\x1b[1;31m✗\x1b[0m Merge conflicts detected in {} file(s):\n", files.len());
            
            for (i, conflict) in files.iter().enumerate() {
                println!("\x1b[1;33m--- Conflict #{}: {} ---\x1b[0m", i + 1, conflict.path);
                
                if let (Some(ours), Some(theirs)) = (&conflict.ours, &conflict.theirs) {
                    println!("\x1b[1;34mours:\x1b[0m {}", ours.lines().take(3).collect::<Vec<_>>().join(" "));
                    if ours.lines().count() > 3 {
                        println!("  ...");
                    }
                    println!("\x1b[1;35mtheirs:\x1b[0m {}", theirs.lines().take(3).collect::<Vec<_>>().join(" "));
                    if theirs.lines().count() > 3 {
                        println!("  ...");
                    }
                }
                println!();
            }
        }
    }
}

/// Generate conflict markers for a file
pub fn generate_conflict_markers(
    path: &str,
    base: Option<&str>,
    ours: Option<&str>,
    theirs: Option<&str>,
) -> String {
    let mut output = String::new();
    
    output.push_str(&format!("<<<<<<< HEAD:{} (ours)\n", path));
    if let Some(content) = ours {
        output.push_str(content);
        if !content.ends_with('\n') {
            output.push('\n');
        }
    }
    
    if let Some(base_content) = base {
        output.push_str(&format!("||||||| base:{} (common ancestor)\n", path));
        output.push_str(base_content);
        if !base_content.ends_with('\n') {
            output.push('\n');
        }
    }
    
    output.push_str(&format!("=======\n"));
    if let Some(content) = theirs {
        output.push_str(content);
        if !content.ends_with('\n') {
            output.push('\n');
        }
    }
    
    output.push_str(&format!(">>>>>>> :{} (theirs)\n", path));

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_result_has_conflicts() {
        let conflict_result = MergeResult::Conflict {
            files: vec![ConflictFile {
                path: "test.rs".to_string(),
                base: Some("base".to_string()),
                ours: Some("ours".to_string()),
                theirs: Some("theirs".to_string()),
            }],
        };

        assert!(conflict_result.has_conflicts());
        assert!(conflict_result.conflicts().is_some());
        assert_eq!(conflict_result.conflicts().unwrap().len(), 1);

        let fast_forward = MergeResult::FastForward;
        assert!(!fast_forward.has_conflicts());
        assert!(fast_forward.conflicts().is_none());

        let merged = MergeResult::Merged { commit_id: "abc123".to_string() };
        assert!(!merged.has_conflicts());
        assert!(merged.conflicts().is_none());
    }

    #[test]
    fn test_conflict_file_display() {
        let conflict = ConflictFile {
            path: "src/main.rs".to_string(),
            base: None,
            ours: Some("fn main() {}".to_string()),
            theirs: Some("fn main() { println!() }".to_string()),
        };

        assert_eq!(conflict.to_string(), "src/main.rs");
    }

    #[test]
    fn test_generate_conflict_markers() {
        let markers = generate_conflict_markers(
            "test.rs",
            Some("base content"),
            Some("ours content"),
            Some("theirs content"),
        );

        assert!(markers.contains("<<<<<<< HEAD:test.rs (ours)"));
        assert!(markers.contains("||||||| base:test.rs (common ancestor)"));
        assert!(markers.contains("======="));
        assert!(markers.contains(">>>>>>> :test.rs (theirs)"));
        assert!(markers.contains("base content"));
        assert!(markers.contains("ours content"));
        assert!(markers.contains("theirs content"));
    }

    #[test]
    fn test_generate_conflict_markers_minimal() {
        let markers = generate_conflict_markers(
            "empty.rs",
            None,
            None,
            None,
        );

        assert!(markers.contains("<<<<<<< HEAD:empty.rs (ours)"));
        assert!(markers.contains("======="));
        assert!(markers.contains(">>>>>>> :empty.rs (theirs)"));
    }

    #[test]
    fn test_conflict_resolution_ours() {
        let resolution = ConflictResolution::Ours;
        assert!(matches!(resolution, ConflictResolution::Ours));
    }

    #[test]
    fn test_conflict_resolution_theirs() {
        let resolution = ConflictResolution::Theirs;
        assert!(matches!(resolution, ConflictResolution::Theirs));
    }

    #[test]
    fn test_conflict_resolution_custom() {
        let resolution = ConflictResolution::Custom("merged content".to_string());
        match resolution {
            ConflictResolution::Custom(content) => {
                assert_eq!(content, "merged content");
            }
            _ => panic!("Expected Custom resolution"),
        }
    }

    #[test]
    fn test_conflict_resolution_skip() {
        let resolution = ConflictResolution::Skip;
        assert!(matches!(resolution, ConflictResolution::Skip));
    }
}

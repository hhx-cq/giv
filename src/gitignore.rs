//! Git ignore pattern matching
//!
//! Implements .gitignore pattern matching according to gitignore(5) specification

use std::path::Path;
use std::fs;

/// Remove UTF-8 BOM from string if present
fn remove_utf8_bom(content: &str) -> &str {
    // UTF-8 BOM is the character \u{feff} which is encoded as 3 bytes (0xEF 0xBB 0xBF)
    let bom = "\u{feff}";
    if content.starts_with(bom) {
        &content[bom.len()..]
    } else {
        content
    }
}

/// A gitignore matcher
#[derive(Clone, Default, Debug)]
pub struct GitIgnore {
    patterns: Vec<Pattern>,
}

impl GitIgnore {
    /// Create a new empty matcher
    pub fn new() -> Self {
        Self::default()
    }

    /// Load gitignore from content string
    pub fn from_content(content: &str) -> Self {
        Self::from_content_with_root(content, Path::new(""))
    }

    /// Load gitignore from content string with explicit repo root
    pub fn from_content_with_root(content: &str, repo_root: &Path) -> Self {
        let mut ignore = Self::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let pattern = Pattern::parse(line, repo_root);
            ignore.patterns.push(pattern);
        }
        ignore
    }

    /// Load gitignore from a file
    pub fn from_file(path: &Path) -> std::io::Result<Self> {
        if path.exists() {
            let content = fs::read_to_string(path)?;
            // Remove UTF-8 BOM if present
            let content = remove_utf8_bom(&content);
            let repo_root = path.parent().unwrap_or(Path::new(""));
            Ok(Self::from_content_with_root(&content, repo_root))
        } else {
            Ok(Self::new())
        }
    }

    /// Load all relevant gitignore files for a directory
    pub fn from_directory(dir: &Path) -> Self {
        let mut ignore = Self::new();
        ignore.add_gitignore_files(dir);
        ignore
    }

    /// Add gitignore files from directory hierarchy
    fn add_gitignore_files(&mut self, dir: &Path) {
        // Add .gitignore from current directory
        let gitignore_path = dir.join(".gitignore");
        if gitignore_path.exists() {
            if let Ok(content) = fs::read_to_string(&gitignore_path) {
                // Remove UTF-8 BOM if present
                let content = remove_utf8_bom(&content);
                self.add_patterns_from_content(&content, &gitignore_path);
            }
        }

        // Check for .givignore as well
        let givignore_path = dir.join(".givignore");
        if givignore_path.exists() {
            if let Ok(content) = fs::read_to_string(&givignore_path) {
                // Remove UTF-8 BOM if present
                let content = remove_utf8_bom(&content);
                self.add_patterns_from_content(&content, &givignore_path);
            }
        }
    }

    /// Parse patterns from content
    fn add_patterns_from_content(&mut self, content: &str, source: &Path) {
        let source_dir = source.parent().unwrap_or(Path::new(""));
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let pattern = Pattern::parse(line, source_dir);
            self.patterns.push(pattern);
        }
    }

    /// Add a pattern directly
    pub fn add_pattern(&mut self, pattern: Pattern) {
        self.patterns.push(pattern);
    }

    /// Check if a path should be ignored
    pub fn is_ignored(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();

        // Normalize path separators for matching
        let normalized = path_str.replace('\\', "/");
        let path_for_check = Path::new(&normalized);

        // Track the result from each matching pattern
        // The last matching pattern wins (git behavior)
        let mut result = false;
        for pattern in &self.patterns {
            if pattern.matches(path_for_check) {
                result = !pattern.negated;
            }
        }
        result
    }

    /// Check if a file should be ignored (checks parent directories)
    pub fn should_ignore(&self, file_path: &Path, repo_root: &Path) -> bool {
        // First check the file itself
        if self.is_ignored(file_path) {
            return true;
        }

        // Walk up the directory tree checking each .gitignore
        let mut current = file_path.parent();
        let mut cumulative_ignore = self.clone();

        while let Some(dir) = current {
            // Stop if we reach repo root
            if dir == repo_root {
                break;
            }

            let gitignore = dir.join(".gitignore");
            if gitignore.exists() {
                if let Ok(content) = fs::read_to_string(&gitignore) {
                    // Remove UTF-8 BOM if present
                    let content = remove_utf8_bom(&content);
                    let parent_dir = gitignore.parent().unwrap_or(dir);
                    for line in content.lines() {
                        let line = line.trim();
                        if line.is_empty() || line.starts_with('#') {
                            continue;
                        }
                        let pattern = Pattern::parse(line, parent_dir);
                        cumulative_ignore.add_pattern(pattern);
                    }
                }
            }

            if cumulative_ignore.is_ignored(file_path) {
                return true;
            }

            current = dir.parent();
        }

        false
    }
}

/// A single gitignore pattern
#[derive(Clone, Debug)]
pub struct Pattern {
    /// The pattern string
    pattern: String,
    /// Whether this is a negation pattern
    negated: bool,
    /// Whether this is a directory-only pattern
    directory_only: bool,
    /// Whether this is a glob pattern (contains * or ?)
    is_glob: bool,
    /// For directory-specific patterns, the directory part
    directory: Option<String>,
    /// The file/directory name part
    basename: Option<String>,
}

impl Pattern {
    /// Parse a gitignore pattern
    fn parse(pattern_str: &str, source_dir: &Path) -> Self {
        let mut pattern_str = pattern_str;
        let mut negated = false;

        // Handle negation
        if pattern_str.starts_with('!') {
            negated = true;
            pattern_str = &pattern_str[1..];
        }

        let mut directory_only = false;
        if pattern_str.ends_with('/') {
            directory_only = true;
            pattern_str = &pattern_str[..pattern_str.len() - 1];
        }

        let is_glob = pattern_str.contains('*') || pattern_str.contains('?') || pattern_str.contains('[');

        // Handle directory/ pattern prefix (relative to source dir)
        let (directory, basename) = if pattern_str.starts_with('/') {
            // Absolute pattern (relative to source dir)
            let remaining = &pattern_str[1..];
            let parts: Vec<&str> = remaining.splitn(2, '/').collect();
            if parts.len() == 2 {
                (Some(parts[0].to_string()), Some(parts[1].to_string()))
            } else {
                (None, Some(remaining.to_string()))
            }
        } else if pattern_str.contains('/') {
            // Pattern with directory prefix
            let parts: Vec<&str> = pattern_str.splitn(2, '/').collect();
            (Some(parts[0].to_string()), Some(parts[1..].join("/")))
        } else {
            // Just a basename pattern
            (None, Some(pattern_str.to_string()))
        };

        // Convert source_dir to forward slash format for comparison
        let source_dir_str = source_dir.to_string_lossy().replace('\\', "/");

        Self {
            pattern: pattern_str.to_string(),
            negated,
            directory_only,
            is_glob,
            directory: directory.map(|d| format!("{}/{}", source_dir_str, d)),
            basename,
        }
    }

    /// Check if this pattern matches a path
    fn matches(&self, path: &Path) -> bool {
        // For directory-only patterns, we need to check if the path is or is inside such a directory
        if self.directory_only {
            let path_str = path.to_string_lossy().replace('\\', "/");
            
            if let Some(ref dir) = self.directory {
                if path_str == *dir {
                    return true;
                }
                if path_str.starts_with(&format!("{}/", dir)) {
                    return true;
                }
            }
            
            if let Some(ref name) = self.basename {
                if path_str == *name {
                    return true;
                }
                if path_str.starts_with(&format!("{}/", name)) {
                    return true;
                }
            }
            return false;
        }

        // Check directory part first
        if let Some(ref dir) = self.directory {
            let path_str = path.to_string_lossy().replace('\\', "/");
            
            // Pattern like "dir/file" - path must start with dir/
            if !path_str.starts_with(dir) {
                // Also check if path component matches
                let path_parts: Vec<&str> = path_str.split('/').collect();
                let dir_parts: Vec<&str> = dir.split('/').collect();
                
                if path_parts.len() < dir_parts.len() {
                    return false;
                }
                
                let matches_dir = path_parts.iter()
                    .zip(dir_parts.iter())
                    .all(|(p, d)| p == d);
                
                if !matches_dir {
                    return false;
                }
            }
        }

        // Check basename part
        if let Some(ref name) = self.basename {
            let path_str = path.to_string_lossy().replace('\\', "/");
            
            if self.is_glob {
                // Glob matching
                if self.match_glob(&path_str, name) {
                    return true;
                }
            } else {
                // Exact match or suffix match
                // Pattern matching directory contents: "dir" matches "dir/file"
                if path_str == *name {
                    return true;
                }
                // Also check if this is a directory pattern
                if path_str.starts_with(&format!("{}/", name)) {
                    return true;
                }
            }
        } else if self.directory.is_none() {
            // Pattern is just a filename glob
            if let Some(filename) = path.file_name() {
                let filename_str = filename.to_string_lossy();
                if self.match_glob(&filename_str, &self.pattern) {
                    return true;
                }
            }
        }

        false
    }

    /// Simple glob matching (* and ?)
    fn match_glob(&self, text: &str, pattern: &str) -> bool {
        // Simple glob implementation
        let text_chars: Vec<char> = text.chars().collect();
        let pattern_chars: Vec<char> = pattern.chars().collect();
        
        self.match_glob_recursive(&text_chars, &pattern_chars, 0, 0)
    }

    fn match_glob_recursive(&self, text: &[char], pattern: &[char], ti: usize, pi: usize) -> bool {
        if pi == pattern.len() {
            return ti == text.len();
        }
        
        if ti == text.len() {
            // Check if remaining pattern is all **
            return pattern[pi..].iter().all(|&c| c == '*');
        }

        match pattern[pi] {
            '*' => {
                // ** matches anything including /
                if pi + 1 < pattern.len() && pattern[pi + 1] == '*' {
                    // ** - match zero or more directories
                    // Try matching current position
                    if self.match_glob_recursive(text, pattern, ti, pi + 2) {
                        return true;
                    }
                    // Try skipping one character
                    if ti < text.len() {
                        return self.match_glob_recursive(text, pattern, ti + 1, pi);
                    }
                    return false;
                } else {
                    // * matches anything except /
                    if text[ti] == '/' {
                        return false;
                    }
                    // Try consuming this character
                    if self.match_glob_recursive(text, pattern, ti + 1, pi + 1) {
                        return true;
                    }
                    // Try skipping this character
                    return self.match_glob_recursive(text, pattern, ti + 1, pi);
                }
            }
            '?' => {
                // ? matches any single character except /
                if text[ti] != '/' {
                    self.match_glob_recursive(text, pattern, ti + 1, pi + 1)
                } else {
                    false
                }
            }
            '[' => {
                // Character class - simplified
                let end = pattern[pi..].iter().position(|&c| c == ']').map(|p| pi + p);
                if let Some(end_idx) = end {
                    let class = &pattern[pi + 1..end_idx];
                    if !class.is_empty() && text[ti] != '/' && class.iter().any(|&c| c == text[ti]) {
                        self.match_glob_recursive(text, pattern, ti + 1, end_idx + 1)
                    } else {
                        false
                    }
                } else {
                    self.match_glob_recursive(text, pattern, ti + 1, pi + 1)
                }
            }
            c => {
                if text[ti] == c {
                    self.match_glob_recursive(text, pattern, ti + 1, pi + 1)
                } else {
                    false
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_pattern() {
        let mut ignore = GitIgnore::new();
        ignore.add_pattern(Pattern::parse("target", Path::new("")));
        
        assert!(ignore.is_ignored(Path::new("target")));
        assert!(ignore.is_ignored(Path::new("target/")));
        assert!(ignore.is_ignored(Path::new("target/file.txt")));
        assert!(!ignore.is_ignored(Path::new("src/file.txt")));
    }

    #[test]
    fn test_directory_pattern() {
        let mut ignore = GitIgnore::new();
        ignore.add_pattern(Pattern::parse("target/", Path::new("")));
        
        assert!(ignore.is_ignored(Path::new("target")));
        assert!(ignore.is_ignored(Path::new("target/")));
        assert!(ignore.is_ignored(Path::new("target/file.txt")));
    }

    #[test]
    fn test_glob_pattern() {
        let mut ignore = GitIgnore::new();
        ignore.add_pattern(Pattern::parse("*.log", Path::new("")));
        
        assert!(ignore.is_ignored(Path::new("error.log")));
        assert!(ignore.is_ignored(Path::new("debug.log")));
        assert!(!ignore.is_ignored(Path::new("file.txt")));
    }

    #[test]
    fn test_negation() {
        let mut ignore = GitIgnore::new();
        ignore.add_pattern(Pattern::parse("*.txt", Path::new("")));
        ignore.add_pattern(Pattern::parse("!important.txt", Path::new("")));
        
        assert!(ignore.is_ignored(Path::new("readme.txt")));
        assert!(!ignore.is_ignored(Path::new("important.txt")));
    }
}

//! File system APIs for RustJS
//!
//! Provides fs.readFileSync, fs.writeFileSync, and other file operations

use std::path::Path;

/// Read a file synchronously
pub fn read_file_sync(path: &str) -> anyhow::Result<String> {
    std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Failed to read file '{}': {}", path, e))
}

/// Write a file synchronously
pub fn write_file_sync(path: &str, content: &str) -> anyhow::Result<()> {
    std::fs::write(path, content)
        .map_err(|e| anyhow::anyhow!("Failed to write file '{}': {}", path, e))
}

/// Check if a file exists
pub fn exists(path: &str) -> bool {
    Path::new(path).exists()
}

/// Read a file as bytes
pub fn read_file_bytes(path: &str) -> anyhow::Result<Vec<u8>> {
    std::fs::read(path).map_err(|e| anyhow::anyhow!("Failed to read file '{}': {}", path, e))
}

/// Create a directory
pub fn mkdir_sync(path: &str) -> anyhow::Result<()> {
    std::fs::create_dir_all(path)
        .map_err(|e| anyhow::anyhow!("Failed to create directory '{}': {}", path, e))
}

/// Remove a file
pub fn unlink_sync(path: &str) -> anyhow::Result<()> {
    std::fs::remove_file(path)
        .map_err(|e| anyhow::anyhow!("Failed to remove file '{}': {}", path, e))
}

/// Get file stats (placeholder - would return size, mtime, etc.)
pub fn stat_sync(_path: &str) -> anyhow::Result<serde_json::Value> {
    // Placeholder implementation
    Ok(serde_json::json!({
        "size": 0,
        "isFile": true,
        "isDirectory": false
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_read_write_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("test.txt");
        let path_str = path.to_str().unwrap();

        // Write
        write_file_sync(path_str, "Hello, World!").unwrap();

        // Read
        let content = read_file_sync(path_str).unwrap();
        assert_eq!(content, "Hello, World!");
    }

    #[test]
    fn test_exists() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("exists.txt");
        let path_str = path.to_str().unwrap();

        assert!(!exists(path_str));

        write_file_sync(path_str, "content").unwrap();

        assert!(exists(path_str));
    }

    #[test]
    fn test_mkdir() {
        let dir = TempDir::new().unwrap();
        let new_dir = dir.path().join("new_folder");
        let new_dir_str = new_dir.to_str().unwrap();

        mkdir_sync(new_dir_str).unwrap();

        assert!(new_dir.exists());
    }
}

//! Streaming file reader with bounded buffer scanning and SHA-256 precomputation.

use crate::error::{DropitError, Result};
use crate::protocol::messages::FileMetadata;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tokio::fs::File;
use tokio::io::AsyncReadExt;

/// Default buffer size for computing checksums (64 KiB).
const HASH_BUFFER_SIZE: usize = 64 * 1024;

/// Utility for scanning local files and preparing them for streaming transfer.
pub struct FileReader;

impl FileReader {
    /// Inspects a local file, verifies accessibility, reads its total size, and computes its SHA-256 hash.
    pub async fn prepare_file(
        file_id: u32,
        absolute_path: &Path,
        relative_path: Option<String>,
    ) -> Result<FileMetadata> {
        if !tokio::fs::try_exists(absolute_path).await.unwrap_or(false) {
            return Err(DropitError::Filesystem {
                path: absolute_path.to_path_buf(),
                reason: "Source file does not exist".to_string(),
            });
        }

        let metadata = tokio::fs::metadata(absolute_path).await?;
        if !metadata.is_file() {
            return Err(DropitError::Filesystem {
                path: absolute_path.to_path_buf(),
                reason: "Specified path is a directory or special device, not a regular file"
                    .to_string(),
            });
        }

        let size = metadata.len();
        let rel_path = relative_path.unwrap_or_else(|| {
            absolute_path
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_else(|| "file.bin".to_string())
        });

        // Compute SHA-256 hash with bounded buffer
        let mut file = File::open(absolute_path).await?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; HASH_BUFFER_SIZE];

        loop {
            let n = file.read(&mut buffer).await?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }

        let sha256 = hex::encode(hasher.finalize());

        Ok(FileMetadata {
            file_id,
            relative_path: rel_path,
            size,
            sha256,
        })
    }

    /// Recursively collects all regular files from a list of paths, computing relative paths.
    pub async fn collect_files(paths: &[PathBuf]) -> Result<Vec<(PathBuf, String)>> {
        let mut result = Vec::new();

        for path in paths {
            if !tokio::fs::try_exists(path).await.unwrap_or(false) {
                return Err(DropitError::Filesystem {
                    path: path.clone(),
                    reason: "File or directory does not exist".to_string(),
                });
            }

            let meta = tokio::fs::metadata(path).await?;
            if meta.is_file() {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "file.bin".to_string());
                result.push((path.clone(), name));
            } else if meta.is_dir() {
                // Recursively scan folder
                let mut stack = vec![(path.clone(), PathBuf::new())];
                while let Some((current_dir, rel_prefix)) = stack.pop() {
                    let mut entries = tokio::fs::read_dir(&current_dir).await?;
                    while let Some(entry) = entries.next_entry().await? {
                        let entry_path = entry.path();
                        let file_type = entry.file_type().await?;
                        let entry_name = entry.file_name();
                        let new_rel = rel_prefix.join(&entry_name);

                        if file_type.is_file() {
                            result.push((entry_path, new_rel.to_string_lossy().replace('\\', "/")));
                        } else if file_type.is_dir() {
                            stack.push((entry_path, new_rel));
                        }
                    }
                }
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_prepare_file() {
        let dir = tempdir().expect("temp dir failed");
        let file_path = dir.path().join("test.txt");
        let content = b"Sample file payload for reader testing";
        tokio::fs::write(&file_path, content).await.unwrap();

        let meta = FileReader::prepare_file(1, &file_path, None).await.unwrap();

        assert_eq!(meta.file_id, 1);
        assert_eq!(meta.size, content.len() as u64);
        assert_eq!(meta.relative_path, "test.txt");
        assert_eq!(meta.sha256, hex::encode(Sha256::digest(content)));
    }
}

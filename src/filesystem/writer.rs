//! Atomic file writer with SHA-256 cryptographic verification.
//!
//! Writes incoming streamed bytes into a temporary `.part` file, computing the hash
//! incrementally, and only renames the file to its final destination if the computed
//! hash matches the sender's expected hash.

use crate::error::{DropitError, Result};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;

/// Handles safe streaming writes and atomic commit upon integrity validation.
pub struct FileWriter {
    /// Final destination path of the file.
    final_path: PathBuf,
    /// Path of the temporary `.part` file being written.
    temp_path: PathBuf,
    /// Asynchronous file handle.
    file: Option<File>,
    /// Incremental SHA-256 hasher.
    hasher: Sha256,
    /// Expected SHA-256 hexadecimal hash string.
    expected_sha256: String,
    /// Total bytes written so far.
    bytes_written: u64,
    /// Expected total size.
    expected_size: u64,
    /// Whether the file was successfully finalized and committed.
    is_committed: bool,
}

impl FileWriter {
    /// Creates and opens a new [`FileWriter`] for the given target path.
    pub async fn create(
        final_path: PathBuf,
        expected_size: u64,
        expected_sha256: String,
    ) -> Result<Self> {
        // Ensure parent directory exists
        if let Some(parent) = final_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        // Generate temporary `.dropit.part` path
        let temp_filename = format!(
            ".{}.{}.part",
            final_path
                .file_name()
                .map(|f| f.to_string_lossy())
                .unwrap_or_default(),
            uuid::Uuid::new_v4()
        );
        let temp_path = final_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(temp_filename);

        let file = File::create(&temp_path).await?;

        Ok(Self {
            final_path,
            temp_path,
            file: Some(file),
            hasher: Sha256::new(),
            expected_sha256,
            bytes_written: 0,
            expected_size,
            is_committed: false,
        })
    }

    /// Writes a chunk of data at the given offset.
    pub async fn write_chunk(&mut self, _offset: u64, chunk: &[u8]) -> Result<()> {
        let file = self.file.as_mut().ok_or_else(|| DropitError::Filesystem {
            path: self.temp_path.clone(),
            reason: "File handle closed or already finalized".to_string(),
        })?;

        file.write_all(chunk).await?;
        self.hasher.update(chunk);
        self.bytes_written += chunk.len() as u64;

        Ok(())
    }

    /// Flushes, verifies SHA-256 hash, and atomically commits the file to its final destination.
    pub async fn commit(mut self) -> Result<PathBuf> {
        if let Some(mut file) = self.file.take() {
            file.flush().await?;
            file.sync_all().await?;
        }

        // Check size matches expected size
        if self.bytes_written != self.expected_size {
            let _ = fs::remove_file(&self.temp_path).await;
            return Err(DropitError::Filesystem {
                path: self.final_path.clone(),
                reason: format!(
                    "File size mismatch: expected {} bytes, wrote {} bytes",
                    self.expected_size, self.bytes_written
                ),
            });
        }

        // Calculate final hash
        let hasher = std::mem::take(&mut self.hasher);
        let final_hash = hex::encode(hasher.finalize());

        if !final_hash.eq_ignore_ascii_case(&self.expected_sha256) {
            // Delete corrupt temp file
            let _ = fs::remove_file(&self.temp_path).await;
            return Err(DropitError::IntegrityMismatch {
                file: self.final_path.display().to_string(),
                expected: self.expected_sha256.clone(),
                actual: final_hash,
            });
        }

        // Atomically rename temp file to final destination
        fs::rename(&self.temp_path, &self.final_path).await?;
        self.is_committed = true;

        Ok(self.final_path.clone())
    }

    /// Aborts the write process and deletes the temporary file.
    pub async fn abort(mut self) -> Result<()> {
        self.file.take();
        if fs::try_exists(&self.temp_path).await.unwrap_or(false) {
            let _ = fs::remove_file(&self.temp_path).await;
        }
        Ok(())
    }

    /// Returns the number of bytes written so far.
    pub fn bytes_written(&self) -> u64 {
        self.bytes_written
    }
}

impl Drop for FileWriter {
    fn drop(&mut self) {
        if !self.is_committed && self.temp_path.exists() {
            let _ = std::fs::remove_file(&self.temp_path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_writer_commit_success() {
        let dir = tempdir().expect("temp dir failed");
        let dest = dir.path().join("output.txt");
        let data = b"Hello, Dropit safe file transfer!";
        let expected_hash = hex::encode(Sha256::digest(data));

        let mut writer = FileWriter::create(dest.clone(), data.len() as u64, expected_hash)
            .await
            .unwrap();

        writer.write_chunk(0, data).await.unwrap();
        let committed_path = writer.commit().await.unwrap();

        assert_eq!(committed_path, dest);
        assert!(fs::try_exists(&dest).await.unwrap());
        let read_back = fs::read(&dest).await.unwrap();
        assert_eq!(read_back, data);
    }

    #[tokio::test]
    async fn test_writer_integrity_failure_cleans_up() {
        let dir = tempdir().expect("temp dir failed");
        let dest = dir.path().join("corrupt.txt");
        let data = b"Some data";
        let bad_hash = "0000000000000000000000000000000000000000000000000000000000000000";

        let mut writer = FileWriter::create(dest.clone(), data.len() as u64, bad_hash.to_string())
            .await
            .unwrap();

        writer.write_chunk(0, data).await.unwrap();
        let result = writer.commit().await;

        assert!(result.is_err());
        assert!(!fs::try_exists(&dest).await.unwrap());
    }
}

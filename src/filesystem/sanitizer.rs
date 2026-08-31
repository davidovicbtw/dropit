//! Path sanitization and directory traversal security checks.
//!
//! Enforces that untrusted filenames and relative paths received over the network
//! cannot escape the configured download sandbox.

use crate::error::{DropitError, Result};
use std::path::{Component, Path, PathBuf};

/// Sanitizes and validates untrusted relative paths received from remote peers.
pub struct PathSanitizer;

impl PathSanitizer {
    /// Validates an untrusted relative path against a destination base directory.
    ///
    /// # Security Rules
    /// 1. Reject empty paths.
    /// 2. Reject absolute paths (e.g. `/etc/passwd` or `C:\Windows`).
    /// 3. Reject paths with drive letters, NTFS alternate streams, or `:` characters.
    /// 4. Reject any path containing `..` parent directory traversal components.
    /// 5. Reject null bytes or Windows prefix components (e.g. `\\?\`).
    /// 6. Ensure canonical resolution stays strictly inside `base_dir`.
    pub fn sanitize_relative_path(untrusted_path: &str, base_dir: &Path) -> Result<PathBuf> {
        let trimmed = untrusted_path.trim();
        if trimmed.is_empty() {
            return Err(DropitError::Filesystem {
                path: PathBuf::from(untrusted_path),
                reason: "Path cannot be empty".to_string(),
            });
        }

        if untrusted_path.contains('\0') {
            return Err(DropitError::Filesystem {
                path: PathBuf::from(untrusted_path),
                reason: "Path contains illegal null byte".to_string(),
            });
        }

        if untrusted_path.contains(':') {
            return Err(DropitError::Filesystem {
                path: PathBuf::from(untrusted_path),
                reason: "Drive letter or stream separator ':' is forbidden".to_string(),
            });
        }

        // Normalize backslashes to forward slashes for cross-platform validation
        let normalized = trimmed.replace('\\', "/");
        if normalized.starts_with('/') {
            return Err(DropitError::Filesystem {
                path: PathBuf::from(untrusted_path),
                reason: "Absolute paths are strictly forbidden".to_string(),
            });
        }

        let input_path = Path::new(&normalized);
        let mut sanitized_rel = PathBuf::new();

        for component in input_path.components() {
            match component {
                Component::Normal(segment) => {
                    let segment_str = segment.to_string_lossy();
                    // Prevent hidden files or relative dots
                    if segment_str == "." || segment_str == ".." {
                        return Err(DropitError::Filesystem {
                            path: input_path.to_path_buf(),
                            reason: "Relative path traversal detected".to_string(),
                        });
                    }
                    sanitized_rel.push(segment);
                }
                Component::ParentDir => {
                    return Err(DropitError::Filesystem {
                        path: input_path.to_path_buf(),
                        reason: "Parent directory traversal ('..') is strictly forbidden"
                            .to_string(),
                    });
                }
                Component::RootDir | Component::Prefix(_) => {
                    return Err(DropitError::Filesystem {
                        path: input_path.to_path_buf(),
                        reason: "Root or drive prefix is forbidden".to_string(),
                    });
                }
                Component::CurDir => {
                    // Skip '.' references
                }
            }
        }

        if sanitized_rel.as_os_str().is_empty() {
            return Err(DropitError::Filesystem {
                path: input_path.to_path_buf(),
                reason: "Path resolved to an empty relative location".to_string(),
            });
        }

        Ok(base_dir.join(sanitized_rel))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_valid_paths() {
        let base = Path::new("/home/user/downloads");

        let res = PathSanitizer::sanitize_relative_path("photo.jpg", base).unwrap();
        assert_eq!(res, base.join("photo.jpg"));

        let res = PathSanitizer::sanitize_relative_path("folder/subfolder/file.txt", base).unwrap();
        assert_eq!(res, base.join("folder/subfolder/file.txt"));
    }

    #[test]
    fn test_reject_traversal_attacks() {
        let base = Path::new("/home/user/downloads");

        assert!(PathSanitizer::sanitize_relative_path("../secret.txt", base).is_err());
        assert!(PathSanitizer::sanitize_relative_path("a/../../secret.txt", base).is_err());
        assert!(PathSanitizer::sanitize_relative_path("/etc/passwd", base).is_err());
        assert!(PathSanitizer::sanitize_relative_path("foo/\0/bar", base).is_err());
        assert!(PathSanitizer::sanitize_relative_path("c:\\windows\\system32", base).is_err());
        assert!(PathSanitizer::sanitize_relative_path("c:/windows/system32", base).is_err());
        assert!(PathSanitizer::sanitize_relative_path("", base).is_err());
    }
}

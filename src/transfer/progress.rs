//! Transfer progress tracking, speed calculation, and ETA estimation.

use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Snapshot of current transfer progress.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressSnapshot {
    /// Number of bytes transferred so far.
    pub bytes_transferred: u64,
    /// Total expected bytes for the entire transfer.
    pub total_bytes: u64,
    /// Progress percentage from 0.0 to 100.0.
    pub percentage: f32,
    /// Current transfer rate in bytes per second.
    pub speed_bytes_per_sec: f64,
    /// Estimated time to completion in seconds.
    pub eta_seconds: Option<u64>,
}

/// Helper for calculating rolling transfer rates and ETA.
#[derive(Debug)]
pub struct ProgressTracker {
    total_bytes: u64,
    bytes_transferred: u64,
    start_time: Instant,
    last_speed_check: Instant,
    bytes_at_last_check: u64,
    current_speed: f64,
}

impl ProgressTracker {
    /// Creates a new progress tracker for the specified total byte size.
    pub fn new(total_bytes: u64) -> Self {
        let now = Instant::now();
        Self {
            total_bytes,
            bytes_transferred: 0,
            start_time: now,
            last_speed_check: now,
            bytes_at_last_check: 0,
            current_speed: 0.0,
        }
    }

    /// Returns the total elapsed duration since the transfer started.
    pub fn elapsed(&self) -> std::time::Duration {
        self.start_time.elapsed()
    }

    /// Advances the transferred byte count and updates speed/ETA.
    pub fn advance(&mut self, chunk_len: usize) {
        self.bytes_transferred += chunk_len as u64;
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_speed_check).as_secs_f64();

        // Update speed calculation every 200ms
        if elapsed >= 0.2 {
            let bytes_delta = (self.bytes_transferred - self.bytes_at_last_check) as f64;
            self.current_speed = bytes_delta / elapsed;
            self.last_speed_check = now;
            self.bytes_at_last_check = self.bytes_transferred;
        }
    }

    /// Returns a structured progress snapshot.
    pub fn snapshot(&self) -> ProgressSnapshot {
        let percentage = if self.total_bytes > 0 {
            ((self.bytes_transferred as f64 / self.total_bytes as f64) * 100.0) as f32
        } else {
            100.0
        };

        let eta_seconds = if self.current_speed > 0.0 && self.bytes_transferred < self.total_bytes {
            let remaining_bytes = self.total_bytes - self.bytes_transferred;
            Some((remaining_bytes as f64 / self.current_speed).ceil() as u64)
        } else {
            None
        };

        ProgressSnapshot {
            bytes_transferred: self.bytes_transferred,
            total_bytes: self.total_bytes,
            percentage: percentage.clamp(0.0, 100.0),
            speed_bytes_per_sec: self.current_speed,
            eta_seconds,
        }
    }

    /// Formats byte quantities into human-readable strings (e.g. "820 MB", "1.4 GB").
    pub fn format_bytes(bytes: u64) -> String {
        const KIB: f64 = 1024.0;
        const MIB: f64 = 1024.0 * 1024.0;
        const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

        let b = bytes as f64;
        if b >= GIB {
            format!("{:.1} GB", b / GIB)
        } else if b >= MIB {
            format!("{:.1} MB", b / MIB)
        } else if b >= KIB {
            format!("{:.1} KB", b / KIB)
        } else {
            format!("{bytes} B")
        }
    }

    /// Formats transfer speed into human-readable strings (e.g. "38 MB/s").
    pub fn format_speed(bytes_per_sec: f64) -> String {
        const MIB: f64 = 1024.0 * 1024.0;
        const KIB: f64 = 1024.0;

        if bytes_per_sec >= MIB {
            format!("{:.1} MB/s", bytes_per_sec / MIB)
        } else if bytes_per_sec >= KIB {
            format!("{:.1} KB/s", bytes_per_sec / KIB)
        } else {
            format!("{:.0} B/s", bytes_per_sec)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_helpers() {
        assert_eq!(ProgressTracker::format_bytes(500), "500 B");
        assert_eq!(ProgressTracker::format_bytes(1024 * 512), "512.0 KB");
        assert_eq!(ProgressTracker::format_bytes(1024 * 1024 * 820), "820.0 MB");
        assert_eq!(
            ProgressTracker::format_bytes(1024 * 1024 * 1024 * 2),
            "2.0 GB"
        );

        assert_eq!(
            ProgressTracker::format_speed(38.0 * 1024.0 * 1024.0),
            "38.0 MB/s"
        );
    }
}

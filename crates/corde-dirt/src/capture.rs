//! A copy of the packets of the last stages, for a first try to be read back.
//!
//! One file per connection to the game, in `<data-dir>/diagnostics/dirt-rally-2/`:
//! `packets-<unix seconds>.bin`, a sequence of records
//! `[u32 LE: ms since the file was opened][u16 LE: size][the datagram]`.
//! At most one packet every [`MIN_GAP`] is kept (enough to see what the game does, a
//! third of the size); a file stops growing at [`MAX_FILE_BYTES`] — more than forty
//! minutes of driving; only the [`KEEP_FILES`] most recent are kept. A packet holds no
//! name, no address and nothing about the driver.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
pub const KEEP_FILES: usize = 3;
pub const MIN_GAP: Duration = Duration::from_millis(50);
pub const DIR: &str = "diagnostics/dirt-rally-2";

#[derive(Debug)]
pub struct Capture {
    out: BufWriter<File>,
    opened: Instant,
    written: u64,
    last: Option<Instant>,
}

impl Capture {
    /// Opens a new file in `dir` (created if need be) and drops the oldest ones. `None`
    /// when the folder cannot be written: the capture is a help, never a reason to fail.
    pub fn open(dir: &Path) -> Option<Self> {
        std::fs::create_dir_all(dir).ok()?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let file = File::create(dir.join(format!("packets-{stamp}.bin"))).ok()?;
        prune(dir);
        Some(Self {
            out: BufWriter::new(file),
            opened: Instant::now(),
            written: 0,
            last: None,
        })
    }

    /// Adds one datagram — unless one was added less than [`MIN_GAP`] ago, or the file is
    /// full.
    pub fn push(&mut self, datagram: &[u8]) {
        let now = Instant::now();
        if self.last.is_some_and(|t| now.duration_since(t) < MIN_GAP) {
            return;
        }
        let size = datagram.len().min(usize::from(u16::MAX));
        if self.written + size as u64 + 6 > MAX_FILE_BYTES {
            return;
        }
        self.last = Some(now);
        let ms = now
            .duration_since(self.opened)
            .as_millis()
            .min(u128::from(u32::MAX)) as u32;
        let ok = self.out.write_all(&ms.to_le_bytes()).is_ok()
            && self.out.write_all(&(size as u16).to_le_bytes()).is_ok()
            && self.out.write_all(&datagram[..size]).is_ok();
        if ok {
            self.written += size as u64 + 6;
        } else {
            // A full disk: stop trying.
            self.written = MAX_FILE_BYTES;
        }
    }

    pub fn flush(&mut self) {
        let _ = self.out.flush();
    }
}

/// The files of a folder of captures, oldest first.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("packets-") && n.ends_with(".bin"))
        })
        .collect();
    found.sort();
    found
}

fn prune(dir: &Path) {
    let found = files(dir);
    for old in found.iter().take(found.len().saturating_sub(KEEP_FILES)) {
        let _ = std::fs::remove_file(old);
    }
}

/// Reads a capture back: `(ms, datagram)` records. Stops at the first broken record.
pub fn read(bytes: &[u8]) -> Vec<(u32, &[u8])> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 6 <= bytes.len() {
        let ms = u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let size = usize::from(u16::from_le_bytes([bytes[at + 4], bytes[at + 5]]));
        at += 6;
        if at + size > bytes.len() {
            break;
        }
        out.push((ms, &bytes[at..at + size]));
        at += size;
    }
    out
}

use crate::safety::{CleanupCandidate, CleanupCategory};
use crate::scanner::ScanEntry;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

const PARTIAL_HASH_BYTES: usize = 4 * 1024;
const STREAM_BUFFER_BYTES: usize = 64 * 1024;
const PARALLEL_HASH_THRESHOLD: usize = 4;

/// A set of files with identical size and identical BLAKE3 digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
    pub size_bytes: u64,
    pub hash_hex: String,
    pub paths: Vec<PathBuf>,
}

impl DuplicateGroup {
    /// Bytes that would be freed by keeping one copy and removing the rest.
    pub fn reclaimable_bytes(&self) -> u64 {
        let copies = self.paths.len().saturating_sub(1) as u64;
        self.size_bytes.saturating_mul(copies)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashError {
    pub path: PathBuf,
    pub message: String,
}

/// Summary produced by [`find_duplicates`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DuplicateReport {
    /// Duplicate groups sorted descending by reclaimable bytes.
    pub groups: Vec<DuplicateGroup>,
    pub reclaimable_bytes: u64,
    pub hashed_files: usize,
    pub errors: Vec<HashError>,
}

/// Detects duplicate files using a 3-stage pipeline:
/// 1. Group by exact non-zero file size.
/// 2. For files larger than 4 KiB, compute a 4 KiB prefix BLAKE3 pre-hash to filter out
///    same-size non-duplicates without reading full file contents.
/// 3. Compute full streaming BLAKE3 hashes (in parallel via `std::thread::scope` for larger
///    buckets) using fixed `[u8; 32]` digests as map keys.
pub fn find_duplicates(entries: &[ScanEntry], min_size_bytes: u64) -> DuplicateReport {
    let mut by_size: HashMap<u64, Vec<&Path>> = HashMap::new();
    let effective_min = min_size_bytes.max(1);

    for entry in entries {
        if entry.is_dir || entry.size_bytes < effective_min {
            continue;
        }
        by_size
            .entry(entry.size_bytes)
            .or_default()
            .push(entry.path.as_path());
    }

    let mut report = DuplicateReport::default();

    for (size_bytes, paths) in by_size {
        if paths.len() < 2 {
            continue;
        }

        let candidates: Vec<&Path> = if size_bytes > PARTIAL_HASH_BYTES as u64 {
            let prehashed = hash_files_prefix(&paths);
            let mut by_prefix: HashMap<[u8; 32], Vec<&Path>> = HashMap::new();
            for (path, outcome) in prehashed {
                match outcome {
                    Ok(digest) => by_prefix.entry(digest).or_default().push(path),
                    Err(err) => report.errors.push(HashError {
                        path: path.to_path_buf(),
                        message: err.to_string(),
                    }),
                }
            }
            by_prefix
                .into_values()
                .filter(|group| group.len() >= 2)
                .flatten()
                .collect()
        } else {
            paths
        };

        if candidates.len() < 2 {
            continue;
        }

        let hashed = hash_files_full(&candidates);
        let mut by_hash: HashMap<[u8; 32], Vec<PathBuf>> = HashMap::new();

        for (path, outcome) in hashed {
            match outcome {
                Ok(digest) => {
                    report.hashed_files += 1;
                    by_hash.entry(digest).or_default().push(path.to_path_buf());
                }
                Err(err) => {
                    report.errors.push(HashError {
                        path: path.to_path_buf(),
                        message: err.to_string(),
                    });
                }
            }
        }

        for (digest, mut dup_paths) in by_hash {
            if dup_paths.len() < 2 {
                continue;
            }
            dup_paths.sort();
            let hash_hex = blake3::Hash::from_bytes(digest).to_hex().to_string();
            let group = DuplicateGroup {
                size_bytes,
                hash_hex,
                paths: dup_paths,
            };
            report.reclaimable_bytes = report
                .reclaimable_bytes
                .saturating_add(group.reclaimable_bytes());
            report.groups.push(group);
        }
    }

    report.groups.sort_by(|a, b| {
        b.reclaimable_bytes()
            .cmp(&a.reclaimable_bytes())
            .then_with(|| a.hash_hex.cmp(&b.hash_hex))
    });

    report
}

fn hash_files_prefix<'a>(paths: &[&'a Path]) -> Vec<(&'a Path, io::Result<[u8; 32]>)> {
    hash_files_with(paths, blake3_prefix_digest)
}

fn hash_files_full<'a>(paths: &[&'a Path]) -> Vec<(&'a Path, io::Result<[u8; 32]>)> {
    hash_files_with(paths, blake3_file_digest)
}

fn hash_files_with<'a, F>(paths: &[&'a Path], hasher: F) -> Vec<(&'a Path, io::Result<[u8; 32]>)>
where
    F: Fn(&Path) -> io::Result<[u8; 32]> + Sync,
{
    if paths.len() < PARALLEL_HASH_THRESHOLD {
        return paths.iter().map(|&p| (p, hasher(p))).collect();
    }

    let workers = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(8)
        .min(paths.len());
    let next_idx = AtomicUsize::new(0);

    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        let hasher = &hasher;
        for _ in 0..workers {
            let next_idx = &next_idx;
            handles.push(scope.spawn(move || {
                let mut local = Vec::new();
                loop {
                    let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                    if idx >= paths.len() {
                        break;
                    }
                    let path = paths[idx];
                    local.push((path, hasher(path)));
                }
                local
            }));
        }

        let mut results = Vec::with_capacity(paths.len());
        for handle in handles {
            if let Ok(mut part) = handle.join() {
                results.append(&mut part);
            }
        }
        results
    })
}

fn blake3_prefix_digest(path: &Path) -> io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut buffer = [0u8; PARTIAL_HASH_BYTES];
    let mut total_read = 0usize;

    while total_read < PARTIAL_HASH_BYTES {
        let read = file.read(&mut buffer[total_read..])?;
        if read == 0 {
            break;
        }
        total_read += read;
    }

    Ok(*blake3::hash(&buffer[..total_read]).as_bytes())
}

fn blake3_file_digest(path: &Path) -> io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0u8; STREAM_BUFFER_BYTES];

    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(*hasher.finalize().as_bytes())
}

/// Computes the hex-encoded BLAKE3 hash of a file using a 64 KiB streaming buffer.
pub fn blake3_file_hex(path: &Path) -> io::Result<String> {
    let digest = blake3_file_digest(path)?;
    Ok(blake3::Hash::from_bytes(digest).to_hex().to_string())
}

/// Converts a [`DuplicateReport`] into [`CleanupCandidate`] items by preserving the first
/// (original) path in each group and proposing only the redundant copies for cleanup.
pub fn keep_one_duplicate_candidates(report: &DuplicateReport) -> Vec<CleanupCandidate> {
    let mut candidates = Vec::new();
    for group in &report.groups {
        for dup_path in group.paths.iter().skip(1) {
            candidates.push(CleanupCandidate {
                path: dup_path.clone(),
                size_bytes: group.size_bytes,
                modified: None,
                category: CleanupCategory::Other,
                is_dir: false,
            });
        }
    }
    candidates
}

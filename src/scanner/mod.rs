use crate::model::category::FileCategory;
use crate::model::filter::SizeMode;
use crate::model::tree::{FileNode, FileTree, NodeId};
use rayon::prelude::*;
use std::collections::HashSet;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

/// Lock-free live telemetry shared between the background Rayon scanner and the GPUI UI thread.
#[derive(Debug)]
pub struct ScanProgress {
    pub files_scanned: AtomicU64,
    pub dirs_scanned: AtomicU64,
    pub bytes_disk: AtomicU64,
    pub bytes_logical: AtomicU64,
    pub skipped_entries: AtomicU64,
    pub deduplicated_hardlinks: AtomicU64,
    pub cancelled: AtomicBool,
    pub finished: AtomicBool,
    current_path: Mutex<String>,
    started_at: Instant,
}

#[derive(Debug, Clone)]
pub struct ProgressSnapshot {
    pub files_scanned: u64,
    pub dirs_scanned: u64,
    pub bytes_disk: u64,
    pub bytes_logical: u64,
    pub current_path: String,
    pub elapsed: Duration,
}

impl ScanProgress {
    pub fn new(root: &Path) -> Self {
        Self {
            files_scanned: AtomicU64::new(0),
            dirs_scanned: AtomicU64::new(0),
            bytes_disk: AtomicU64::new(0),
            bytes_logical: AtomicU64::new(0),
            skipped_entries: AtomicU64::new(0),
            deduplicated_hardlinks: AtomicU64::new(0),
            cancelled: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            current_path: Mutex::new(root.to_string_lossy().into_owned()),
            started_at: Instant::now(),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    #[inline]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    pub fn set_current_path(&self, path: &Path) {
        if let Ok(mut guard) = self.current_path.try_lock() {
            guard.clear();
            guard.push_str(&path.to_string_lossy());
        }
    }

    pub fn snapshot(&self) -> ProgressSnapshot {
        let current_path = self
            .current_path
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        ProgressSnapshot {
            files_scanned: self.files_scanned.load(Ordering::Relaxed),
            dirs_scanned: self.dirs_scanned.load(Ordering::Relaxed),
            bytes_disk: self.bytes_disk.load(Ordering::Relaxed),
            bytes_logical: self.bytes_logical.load(Ordering::Relaxed),
            current_path,
            elapsed: self.started_at.elapsed(),
        }
    }
}

/// 64-shard concurrent inode tracker for zero-contention hardlink deduplication.
struct HardlinkTracker {
    shards: Vec<Mutex<HashSet<(u64, u64)>>>,
}

impl HardlinkTracker {
    fn new() -> Self {
        let mut shards = Vec::with_capacity(64);
        for _ in 0..64 {
            shards.push(Mutex::new(HashSet::new()));
        }
        Self { shards }
    }

    /// Returns `true` if this `(dev, ino)` was already counted.
    fn mark_if_seen(&self, dev: u64, ino: u64) -> bool {
        let shard_idx = ((ino ^ dev.rotate_left(13)) as usize) & 63;
        let mut guard = self.shards[shard_idx].lock().unwrap();
        !guard.insert((dev, ino))
    }
}

/// Intermediate lock-free recursive node produced on Rayon worker threads
/// before single-pass flattening into the contiguous `FileTree` arena.
struct RawNode {
    name: String,
    is_dir: bool,
    is_app_bundle: bool,
    is_hidden: bool,
    is_symlink: bool,
    category: FileCategory,
    disk_size: u64,
    logical_size: u64,
    file_count: u64,
    dir_count: u64,
    modified_secs: Option<i64>,
    children: Vec<RawNode>,
}

struct ScanContext<'a> {
    progress: &'a ScanProgress,
    hardlinks: &'a HardlinkTracker,
    scanning_root_fs: bool,
    stay_on_device: Option<u64>,
}

#[derive(Debug)]
pub enum ScanOutcome {
    Completed(FileTree),
    Cancelled,
    Failed(String),
}

/// Scan `root_path` in parallel using Rayon's work-stealing thread pool.
/// Respects macOS APFS firmlinks, avoids virtual/duplicate system mounts,
/// never follows symlinks, deduplicates hardlinks, and computes both allocated
/// disk size (`st_blocks * 512`) and logical size (`st_size`).
pub fn scan_directory(root_path: PathBuf, progress: Arc<ScanProgress>) -> ScanOutcome {
    let started = Instant::now();

    let meta = match std::fs::symlink_metadata(&root_path) {
        Ok(m) => m,
        Err(e) => {
            progress.finished.store(true, Ordering::Release);
            return ScanOutcome::Failed(format!("Unable to access {}: {e}", root_path.display()));
        }
    };

    let scanning_root_fs = root_path == Path::new("/");
    // When scanning a non-root mount point (e.g. external drive under /Volumes/Drive),
    // stay on the same device to avoid crossing nested mounts.
    // On `/` (macOS APFS), `/` and `/System/Volumes/Data` have different `st_dev` linked by firmlinks,
    // so we filter virtual/duplicate mount roots explicitly instead of blocking on `st_dev`.
    let stay_on_device = if !scanning_root_fs && root_path.starts_with("/Volumes/") {
        Some(meta.dev())
    } else {
        None
    };

    let hardlinks = HardlinkTracker::new();
    let ctx = ScanContext {
        progress: &progress,
        hardlinks: &hardlinks,
        scanning_root_fs,
        stay_on_device,
    };

    let root_name = FileTree::display_root_name(&root_path);
    let raw_root = if meta.is_dir() {
        scan_dir_node(&root_path, root_name, &meta, &ctx, 0)
    } else {
        let disk_size = meta.blocks().saturating_mul(512);
        let logical_size = meta.len();
        let is_hidden = root_name.starts_with('.');
        let category = FileCategory::from_name(&root_name, false);
        progress.files_scanned.fetch_add(1, Ordering::Relaxed);
        progress.bytes_disk.fetch_add(disk_size, Ordering::Relaxed);
        progress
            .bytes_logical
            .fetch_add(logical_size, Ordering::Relaxed);
        RawNode {
            name: root_name,
            is_dir: false,
            is_app_bundle: false,
            is_hidden,
            is_symlink: meta.file_type().is_symlink(),
            category,
            disk_size,
            logical_size,
            file_count: 0,
            dir_count: 0,
            modified_secs: modified_unix_secs(&meta),
            children: Vec::new(),
        }
    };

    if progress.is_cancelled() {
        progress.finished.store(true, Ordering::Release);
        return ScanOutcome::Cancelled;
    }

    // Flatten RawNode tree into contiguous Vec<FileNode> arena
    let estimated_nodes = (raw_root.file_count + raw_root.dir_count + 1) as usize;
    let mut nodes = Vec::with_capacity(estimated_nodes.min(2_000_000));
    let root_id = flatten_raw(raw_root, None, &mut nodes);

    let mut tree = FileTree {
        root_path,
        root_id,
        nodes,
        scan_duration: started.elapsed(),
        skipped_entries: progress.skipped_entries.load(Ordering::Relaxed),
        deduplicated_hardlinks: progress.deduplicated_hardlinks.load(Ordering::Relaxed),
    };
    tree.sort_all_by_size(SizeMode::Disk);

    progress.finished.store(true, Ordering::Release);
    ScanOutcome::Completed(tree)
}

fn should_skip_system_mount(path: &Path, scanning_root_fs: bool) -> bool {
    if !scanning_root_fs {
        return false;
    }
    matches!(
        path.to_str(),
        Some(
            "/dev" | "/Volumes" | "/System/Volumes" | "/net" | "/home" | "/.vol" | "/proc" | "/sys"
        )
    )
}

fn scan_dir_node(
    path: &Path,
    name: String,
    meta: &std::fs::Metadata,
    ctx: &ScanContext<'_>,
    depth: usize,
) -> RawNode {
    let is_app_bundle = name.ends_with(".app") || name.ends_with(".framework");
    let is_hidden = depth > 0 && name.starts_with('.');
    let category = FileCategory::from_name(&name, true);
    let modified_secs = modified_unix_secs(meta);

    if ctx.progress.is_cancelled() {
        return empty_dir_node(name, is_app_bundle, is_hidden, category, modified_secs);
    }

    let count = ctx.progress.dirs_scanned.fetch_add(1, Ordering::Relaxed);
    if count.is_multiple_of(128) {
        ctx.progress.set_current_path(path);
    }

    let entries = match std::fs::read_dir(path) {
        Ok(rd) => rd,
        Err(_) => {
            ctx.progress.skipped_entries.fetch_add(1, Ordering::Relaxed);
            return empty_dir_node(name, is_app_bundle, is_hidden, category, modified_secs);
        }
    };

    let mut subdirs: Vec<(PathBuf, String, std::fs::Metadata)> = Vec::new();
    let mut children: Vec<RawNode> = Vec::new();
    let mut local_disk: u64 = 0;
    let mut local_logical: u64 = 0;
    let mut local_files: u64 = 0;

    for entry_res in entries {
        if ctx.progress.is_cancelled() {
            break;
        }
        let Ok(entry) = entry_res else {
            ctx.progress.skipped_entries.fetch_add(1, Ordering::Relaxed);
            continue;
        };

        let child_path = entry.path();
        if should_skip_system_mount(&child_path, ctx.scanning_root_fs) {
            continue;
        }

        let Ok(child_meta) = std::fs::symlink_metadata(&child_path) else {
            ctx.progress.skipped_entries.fetch_add(1, Ordering::Relaxed);
            continue;
        };

        if let Some(dev) = ctx.stay_on_device
            && child_meta.dev() != dev
        {
            continue;
        }

        let child_name = entry.file_name().to_string_lossy().into_owned();
        let file_type = child_meta.file_type();

        if file_type.is_dir() && !file_type.is_symlink() {
            subdirs.push((child_path, child_name, child_meta));
        } else {
            let is_symlink = file_type.is_symlink();
            let (disk_size, logical_size) = if is_symlink {
                (0, child_meta.len())
            } else if child_meta.nlink() > 1
                && ctx
                    .hardlinks
                    .mark_if_seen(child_meta.dev(), child_meta.ino())
            {
                ctx.progress
                    .deduplicated_hardlinks
                    .fetch_add(1, Ordering::Relaxed);
                (0, 0)
            } else {
                (child_meta.blocks().saturating_mul(512), child_meta.len())
            };

            local_disk = local_disk.saturating_add(disk_size);
            local_logical = local_logical.saturating_add(logical_size);
            local_files += 1;

            let child_hidden = child_name.starts_with('.');
            let child_cat = FileCategory::from_name(&child_name, false);

            children.push(RawNode {
                name: child_name,
                is_dir: false,
                is_app_bundle: false,
                is_hidden: child_hidden,
                is_symlink,
                category: child_cat,
                disk_size,
                logical_size,
                file_count: 0,
                dir_count: 0,
                modified_secs: modified_unix_secs(&child_meta),
                children: Vec::new(),
            });
        }
    }

    if local_files > 0 {
        ctx.progress
            .files_scanned
            .fetch_add(local_files, Ordering::Relaxed);
        ctx.progress
            .bytes_disk
            .fetch_add(local_disk, Ordering::Relaxed);
        ctx.progress
            .bytes_logical
            .fetch_add(local_logical, Ordering::Relaxed);
    }

    // Parallelize subdirectories with Rayon when multiple subdirs exist and depth isn't excessive
    let scanned_subdirs: Vec<RawNode> = if subdirs.len() > 1 && depth < 10 {
        subdirs
            .into_par_iter()
            .map(|(p, n, m)| scan_dir_node(&p, n, &m, ctx, depth + 1))
            .collect()
    } else {
        subdirs
            .into_iter()
            .map(|(p, n, m)| scan_dir_node(&p, n, &m, ctx, depth + 1))
            .collect()
    };

    let mut total_disk = local_disk;
    let mut total_logical = local_logical;
    let mut total_files = local_files;
    let mut total_dirs: u64 = 0;

    children.reserve(scanned_subdirs.len());
    for sub in scanned_subdirs {
        total_disk = total_disk.saturating_add(sub.disk_size);
        total_logical = total_logical.saturating_add(sub.logical_size);
        total_files = total_files.saturating_add(sub.file_count);
        total_dirs = total_dirs.saturating_add(sub.dir_count + 1);
        children.push(sub);
    }

    RawNode {
        name,
        is_dir: true,
        is_app_bundle,
        is_hidden,
        is_symlink: false,
        category,
        disk_size: total_disk,
        logical_size: total_logical,
        file_count: total_files,
        dir_count: total_dirs,
        modified_secs,
        children,
    }
}

fn empty_dir_node(
    name: String,
    is_app_bundle: bool,
    is_hidden: bool,
    category: FileCategory,
    modified_secs: Option<i64>,
) -> RawNode {
    RawNode {
        name,
        is_dir: true,
        is_app_bundle,
        is_hidden,
        is_symlink: false,
        category,
        disk_size: 0,
        logical_size: 0,
        file_count: 0,
        dir_count: 0,
        modified_secs,
        children: Vec::new(),
    }
}

fn modified_unix_secs(meta: &std::fs::Metadata) -> Option<i64> {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
}

fn flatten_raw(raw: RawNode, parent: Option<NodeId>, out: &mut Vec<FileNode>) -> NodeId {
    let id = NodeId(out.len());
    let raw_children = raw.children;
    let name_lower = raw.name.to_ascii_lowercase();

    out.push(FileNode {
        parent,
        name: raw.name,
        name_lower,
        is_dir: raw.is_dir,
        is_app_bundle: raw.is_app_bundle,
        is_hidden: raw.is_hidden,
        is_symlink: raw.is_symlink,
        category: raw.category,
        disk_size: raw.disk_size,
        logical_size: raw.logical_size,
        file_count: raw.file_count,
        dir_count: raw.dir_count,
        modified_secs: raw.modified_secs,
        children: Vec::with_capacity(raw_children.len()),
        deleted: false,
    });

    let mut child_ids = Vec::with_capacity(raw_children.len());
    for child in raw_children {
        child_ids.push(flatten_raw(child, Some(id), out));
    }
    out[id.0].children = child_ids;
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::filter::{FilterState, SmartFilter, SortColumn, SortDirection};
    use crate::model::volume::scan_volumes;
    use std::fs;
    use std::os::unix::fs::symlink;

    #[test]
    fn scans_nested_tree_dedups_hardlinks_and_ignores_symlink_loops() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();

        fs::create_dir_all(root.join("videos")).unwrap();
        fs::create_dir_all(root.join("project/node_modules")).unwrap();
        fs::write(root.join("videos/demo.mp4"), vec![b'a'; 8_192]).unwrap();
        fs::write(root.join("project/main.rs"), vec![b'b'; 2_048]).unwrap();
        fs::write(root.join("project/node_modules/pkg.js"), vec![b'c'; 4_096]).unwrap();
        fs::write(root.join(".hidden_file"), vec![b'd'; 1_024]).unwrap();

        // Create a hardlink to demo.mp4 — must NOT be double-counted!
        fs::hard_link(root.join("videos/demo.mp4"), root.join("demo_hardlink.mp4")).unwrap();

        // Create a symlink loop back to root — scanner must not infinite-loop!
        symlink(root, root.join("project/loop_to_root")).unwrap();

        let progress = Arc::new(ScanProgress::new(root));
        let outcome = scan_directory(root.to_path_buf(), progress);
        let mut tree = match outcome {
            ScanOutcome::Completed(t) => t,
            other => panic!("expected Completed, got {other:?}"),
        };

        let root_node = tree.get(tree.root_id);
        assert_eq!(tree.deduplicated_hardlinks, 1);
        // Logical size should sum unique files once: 8192 + 2048 + 4096 + 1024 + symlink_len
        let unique_files_logical = 8_192 + 2_048 + 4_096 + 1_024;
        assert!(root_node.logical_size >= unique_files_logical);
        assert!(root_node.logical_size < unique_files_logical + 8_192);

        // Hidden file excluded by default, included when show_hidden = true
        let hidden_off = tree.build_visible_rows(
            tree.root_id,
            &HashSet::new(),
            &FilterState::default(),
            SortColumn::Size,
            SortDirection::Descending,
            SizeMode::Logical,
        );
        assert!(
            !hidden_off
                .iter()
                .any(|r| tree.get(r.node_id).name == ".hidden_file")
        );

        let hidden_on_filter = FilterState {
            show_hidden: true,
            ..Default::default()
        };
        let hidden_on = tree.build_visible_rows(
            tree.root_id,
            &HashSet::new(),
            &hidden_on_filter,
            SortColumn::Size,
            SortDirection::Descending,
            SizeMode::Logical,
        );
        assert!(
            hidden_on
                .iter()
                .any(|r| tree.get(r.node_id).name == ".hidden_file")
        );

        // DevWaste smart filter finds node_modules without flooding internal files
        let mut dev_filter = FilterState::default();
        dev_filter.active_filters.insert(SmartFilter::DevWaste);
        let dev_rows = tree.build_visible_rows(
            tree.root_id,
            &HashSet::new(),
            &dev_filter,
            SortColumn::Size,
            SortDirection::Descending,
            SizeMode::Logical,
        );
        assert_eq!(dev_rows.len(), 1);
        assert_eq!(tree.get(dev_rows[0].node_id).name, "node_modules");

        // Category breakdown finds Videos and Code
        let cats = tree.category_breakdown(tree.root_id, SizeMode::Logical);
        assert!(
            cats.iter()
                .any(|c| c.category == Some(FileCategory::Videos))
        );
        assert!(cats.iter().any(|c| c.category == Some(FileCategory::Code)));

        // Soft-deleting `project` accurately subtracts its size from root
        let before_logical = tree.get(tree.root_id).logical_size;
        let project_id = tree
            .get(tree.root_id)
            .children
            .iter()
            .copied()
            .find(|&cid| tree.get(cid).name == "project")
            .unwrap();
        let project_logical = tree.get(project_id).logical_size;
        tree.mark_deleted(project_id);
        assert_eq!(
            tree.get(tree.root_id).logical_size,
            before_logical - project_logical
        );

        // CSV export succeeds and includes header & remaining video file
        let csv = tree.export_csv(tree.root_id, SizeMode::Logical);
        assert!(csv.starts_with("Path,Name,Type,Category"));
        assert!(csv.contains("demo.mp4"));
        assert!(!csv.contains("node_modules"));
    }

    #[test]
    fn detects_real_mounted_volumes() {
        let vols = scan_volumes();
        assert!(!vols.is_empty(), "expected at least one mounted volume");
        assert!(
            vols.iter()
                .any(|v| v.mount_point == Path::new("/") && v.total_bytes > 0)
        );
    }

    #[test]
    fn cancelled_scan_stops_cleanly() {
        let tmp = tempfile::tempdir().unwrap();
        let progress = Arc::new(ScanProgress::new(tmp.path()));
        progress.cancel();
        let outcome = scan_directory(tmp.path().to_path_buf(), progress);
        assert!(matches!(outcome, ScanOutcome::Cancelled));
    }
}

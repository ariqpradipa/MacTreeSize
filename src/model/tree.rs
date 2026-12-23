use crate::format::{format_bytes, format_percentage, format_timestamp_full};
use crate::model::category::{CategoryStat, FileCategory};
use crate::model::filter::{FilterState, SizeMode, SortColumn, SortDirection};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone)]
pub struct FileNode {
    pub parent: Option<NodeId>,
    pub name: String,
    pub name_lower: String,
    pub is_dir: bool,
    pub is_app_bundle: bool,
    pub is_hidden: bool,
    pub is_symlink: bool,
    pub category: FileCategory,
    /// Allocated disk size in bytes (`st_blocks * 512`), rolled up for directories.
    pub disk_size: u64,
    /// Logical byte size (`st_size`), rolled up for directories.
    pub logical_size: u64,
    /// Total descendant files inside this node (0 for files).
    pub file_count: u64,
    /// Total descendant directories inside this node (0 for files).
    pub dir_count: u64,
    /// Last modification timestamp in Unix seconds.
    pub modified_secs: Option<i64>,
    /// Direct children node IDs.
    pub children: Vec<NodeId>,
    /// Soft-deleted flag (set when trashed from UI so NodeIds remain stable).
    pub deleted: bool,
}

impl FileNode {
    #[inline]
    pub fn size(&self, mode: SizeMode) -> u64 {
        match mode {
            SizeMode::Disk => self.disk_size,
            SizeMode::Logical => self.logical_size,
        }
    }

    #[inline]
    pub fn total_items(&self) -> u64 {
        self.file_count + self.dir_count
    }
}

/// Flattened visible row for the virtualized `uniform_list` file table.
#[derive(Debug, Clone)]
pub struct VisibleRow {
    pub node_id: NodeId,
    pub depth: usize,
    pub is_expanded: bool,
    pub has_children: bool,
    /// Size of the parent scope used to compute relative percentage bar.
    pub scope_size: u64,
    /// Relative path subtitle shown in flat search/filter mode.
    pub relative_parent: Option<String>,
}

/// Contiguous arena storing an entire scanned directory hierarchy.
/// Provides O(1) node access, zero pointer-chasing, zero reference cycles,
/// and instant subtree analytics/mutations.
#[derive(Debug, Clone)]
pub struct FileTree {
    pub root_path: PathBuf,
    pub root_id: NodeId,
    pub nodes: Vec<FileNode>,
    pub scan_duration: Duration,
    pub skipped_entries: u64,
    pub deduplicated_hardlinks: u64,
}

impl FileTree {
    #[inline]
    pub fn get(&self, id: NodeId) -> &FileNode {
        &self.nodes[id.0]
    }

    /// Reconstruct the full filesystem path for any node by walking its parent chain.
    pub fn full_path(&self, id: NodeId) -> PathBuf {
        let mut segments = Vec::new();
        let mut cur = id;
        while let Some(parent) = self.nodes[cur.0].parent {
            segments.push(self.nodes[cur.0].name.as_str());
            cur = parent;
        }
        let mut path = self.root_path.clone();
        for seg in segments.into_iter().rev() {
            path.push(seg);
        }
        path
    }

    /// Relative path from `base` down to `id`'s parent (for search results display).
    pub fn relative_parent_label(&self, base: NodeId, id: NodeId) -> Option<String> {
        let parent = self.nodes[id.0].parent?;
        if parent == base {
            return None;
        }
        let mut segments = Vec::new();
        let mut cur = parent;
        while cur != base {
            segments.push(self.nodes[cur.0].name.as_str());
            match self.nodes[cur.0].parent {
                Some(p) => cur = p,
                None => break,
            }
        }
        segments.reverse();
        if segments.is_empty() {
            None
        } else {
            Some(segments.join("/"))
        }
    }

    /// Breadcrumb chain from `root_id` down to `current_id`.
    pub fn breadcrumbs(&self, current_id: NodeId) -> Vec<(NodeId, String)> {
        let mut chain = Vec::new();
        let mut cur = Some(current_id);
        while let Some(id) = cur {
            let node = &self.nodes[id.0];
            chain.push((id, node.name.clone()));
            cur = node.parent;
        }
        chain.reverse();
        chain
    }

    /// Sort all children across the entire tree once after scanning (default: largest first).
    pub fn sort_all_by_size(&mut self, mode: SizeMode) {
        let sizes: Vec<(u64, String)> = self
            .nodes
            .iter()
            .map(|n| (n.size(mode), n.name_lower.clone()))
            .collect();
        for node in &mut self.nodes {
            if node.children.len() > 1 {
                node.children.sort_unstable_by(|&a, &b| {
                    sizes[b.0]
                        .0
                        .cmp(&sizes[a.0].0)
                        .then_with(|| sizes[a.0].1.cmp(&sizes[b.0].1))
                });
            }
        }
    }

    /// Return sorted direct non-deleted children of `parent_id`.
    pub fn sorted_children(
        &self,
        parent_id: NodeId,
        sort_col: SortColumn,
        sort_dir: SortDirection,
        size_mode: SizeMode,
        show_hidden: bool,
    ) -> Vec<NodeId> {
        let mut ids: Vec<NodeId> = self.nodes[parent_id.0]
            .children
            .iter()
            .copied()
            .filter(|&cid| {
                let n = &self.nodes[cid.0];
                !n.deleted && (show_hidden || !n.is_hidden)
            })
            .collect();

        ids.sort_unstable_by(|&a, &b| {
            let na = &self.nodes[a.0];
            let nb = &self.nodes[b.0];
            let ord = match sort_col {
                SortColumn::Name => na.name_lower.cmp(&nb.name_lower),
                SortColumn::Size => na
                    .size(size_mode)
                    .cmp(&nb.size(size_mode))
                    .then_with(|| nb.name_lower.cmp(&na.name_lower)),
                SortColumn::Items => na
                    .total_items()
                    .cmp(&nb.total_items())
                    .then_with(|| na.size(size_mode).cmp(&nb.size(size_mode))),
                SortColumn::Modified => na
                    .modified_secs
                    .unwrap_or(0)
                    .cmp(&nb.modified_secs.unwrap_or(0))
                    .then_with(|| na.size(size_mode).cmp(&nb.size(size_mode))),
            };
            match sort_dir {
                SortDirection::Ascending => ord,
                SortDirection::Descending => ord.reverse(),
            }
        });

        ids
    }

    /// Build the flattened list of rows visible in the file table for `focus_id`.
    /// - When no search/filter constraints are active: builds an expandable hierarchical tree!
    /// - When search, category, or smart filters are active: performs a blazing fast subtree search
    ///   returning all matching items sorted by `sort_col` / `sort_dir` (capped at 10,000 for instant UI).
    pub fn build_visible_rows(
        &self,
        focus_id: NodeId,
        expanded: &HashSet<NodeId>,
        filter: &FilterState,
        sort_col: SortColumn,
        sort_dir: SortDirection,
        size_mode: SizeMode,
    ) -> Vec<VisibleRow> {
        let focus_size = self.nodes[focus_id.0].size(size_mode);

        if filter.has_active_constraints() {
            let now_secs = crate::format::now_unix_secs();
            let mut matched = Vec::new();
            let mut stack = Vec::with_capacity(64);
            for &cid in &self.nodes[focus_id.0].children {
                stack.push(cid);
            }

            while let Some(id) = stack.pop() {
                let node = &self.nodes[id.0];
                if node.deleted {
                    continue;
                }
                if !filter.show_hidden && node.is_hidden {
                    continue;
                }
                if filter.matches_node_at(node, size_mode, now_secs) {
                    matched.push(id);
                }
                // Traverse children unless it's a matched dev-waste/cache dir (don't flood results with 50k files inside node_modules!)
                let stop_descent = node.is_dir
                    && ((filter
                        .active_filters
                        .contains(&crate::model::filter::SmartFilter::DevWaste)
                        && crate::model::filter::SmartFilter::is_dev_waste_name(&node.name))
                        || (filter
                            .active_filters
                            .contains(&crate::model::filter::SmartFilter::CacheTemp)
                            && crate::model::filter::SmartFilter::is_cache_name(&node.name)));

                if node.is_dir && !stop_descent {
                    for &cid in &node.children {
                        stack.push(cid);
                    }
                }
            }

            matched.sort_unstable_by(|&a, &b| {
                let na = &self.nodes[a.0];
                let nb = &self.nodes[b.0];
                let ord = match sort_col {
                    SortColumn::Name => na.name_lower.cmp(&nb.name_lower),
                    SortColumn::Size => na.size(size_mode).cmp(&nb.size(size_mode)),
                    SortColumn::Items => na.total_items().cmp(&nb.total_items()),
                    SortColumn::Modified => na
                        .modified_secs
                        .unwrap_or(0)
                        .cmp(&nb.modified_secs.unwrap_or(0)),
                };
                match sort_dir {
                    SortDirection::Ascending => ord,
                    SortDirection::Descending => ord.reverse(),
                }
            });

            matched.truncate(10_000);

            return matched
                .into_iter()
                .map(|id| VisibleRow {
                    node_id: id,
                    depth: 0,
                    is_expanded: false,
                    has_children: false,
                    scope_size: focus_size,
                    relative_parent: self.relative_parent_label(focus_id, id),
                })
                .collect();
        }

        // Hierarchical expandable view
        let mut rows = Vec::new();
        self.collect_tree_rows(
            focus_id,
            0,
            focus_size,
            expanded,
            sort_col,
            sort_dir,
            size_mode,
            filter.show_hidden,
            &mut rows,
        );
        rows
    }

    #[allow(clippy::too_many_arguments)]
    fn collect_tree_rows(
        &self,
        parent_id: NodeId,
        depth: usize,
        scope_size: u64,
        expanded: &HashSet<NodeId>,
        sort_col: SortColumn,
        sort_dir: SortDirection,
        size_mode: SizeMode,
        show_hidden: bool,
        out: &mut Vec<VisibleRow>,
    ) {
        let children = self.sorted_children(parent_id, sort_col, sort_dir, size_mode, show_hidden);
        for cid in children {
            let node = &self.nodes[cid.0];
            let has_children = node.is_dir
                && node.children.iter().any(|&gc| {
                    !self.nodes[gc.0].deleted && (show_hidden || !self.nodes[gc.0].is_hidden)
                });
            let is_expanded = has_children && expanded.contains(&cid);

            out.push(VisibleRow {
                node_id: cid,
                depth,
                is_expanded,
                has_children,
                scope_size,
                relative_parent: None,
            });

            if is_expanded && depth < 12 {
                self.collect_tree_rows(
                    cid,
                    depth + 1,
                    scope_size,
                    expanded,
                    sort_col,
                    sort_dir,
                    size_mode,
                    show_hidden,
                    out,
                );
            }
        }
    }

    /// Compute file category breakdown for the currently focused subtree.
    pub fn category_breakdown(&self, focus_id: NodeId, size_mode: SizeMode) -> Vec<CategoryStat> {
        let mut buckets = [CategoryStat::default(); 8];
        for (i, &cat) in FileCategory::ALL.iter().enumerate() {
            buckets[i].category = Some(cat);
        }

        let mut stack = vec![focus_id];
        while let Some(id) = stack.pop() {
            let node = &self.nodes[id.0];
            if node.deleted {
                continue;
            }
            if node.is_app_bundle {
                let idx = FileCategory::Applications.index();
                buckets[idx].disk_size += node.disk_size;
                buckets[idx].logical_size += node.logical_size;
                buckets[idx].file_count += 1;
                // Don't double-count internal files of .app bundles into Code/Other
                continue;
            }
            if node.is_dir {
                for &cid in &node.children {
                    stack.push(cid);
                }
            } else {
                let idx = node.category.index();
                buckets[idx].disk_size += node.disk_size;
                buckets[idx].logical_size += node.logical_size;
                buckets[idx].file_count += 1;
            }
        }

        let mut list: Vec<CategoryStat> = buckets
            .into_iter()
            .filter(|s| s.file_count > 0 && (s.disk_size > 0 || s.logical_size > 0))
            .collect();

        list.sort_unstable_by(|a, b| {
            let sa = match size_mode {
                SizeMode::Disk => a.disk_size,
                SizeMode::Logical => a.logical_size,
            };
            let sb = match size_mode {
                SizeMode::Disk => b.disk_size,
                SizeMode::Logical => b.logical_size,
            };
            sb.cmp(&sa)
        });
        list
    }

    /// Find the top `limit` largest individual files (or `.app` bundles) inside `focus_id`.
    pub fn largest_files(
        &self,
        focus_id: NodeId,
        size_mode: SizeMode,
        limit: usize,
    ) -> Vec<NodeId> {
        let mut files = Vec::new();
        let mut stack = vec![focus_id];
        while let Some(id) = stack.pop() {
            let node = &self.nodes[id.0];
            if node.deleted {
                continue;
            }
            if node.is_app_bundle {
                files.push(id);
                continue;
            }
            if node.is_dir {
                for &cid in &node.children {
                    stack.push(cid);
                }
            } else if node.size(size_mode) > 0 {
                files.push(id);
            }
        }

        files.sort_unstable_by(|&a, &b| {
            self.nodes[b.0]
                .size(size_mode)
                .cmp(&self.nodes[a.0].size(size_mode))
        });
        files.truncate(limit);
        files
    }

    /// Mark a node (and its subtree) as deleted and accurately propagate size & count deltas upward.
    pub fn mark_deleted(&mut self, id: NodeId) {
        if self.nodes[id.0].deleted {
            return;
        }
        let disk_delta = self.nodes[id.0].disk_size;
        let logical_delta = self.nodes[id.0].logical_size;
        let is_dir = self.nodes[id.0].is_dir;
        let files_delta = self.nodes[id.0].file_count + u64::from(!is_dir);
        let dirs_delta = self.nodes[id.0].dir_count + u64::from(is_dir);

        // Soft-delete entire subtree
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            self.nodes[cur.0].deleted = true;
            for &child in &self.nodes[cur.0].children {
                stack.push(child);
            }
        }

        // Propagate reductions upward
        let mut ancestor = self.nodes[id.0].parent;
        while let Some(anc) = ancestor {
            let node = &mut self.nodes[anc.0];
            node.disk_size = node.disk_size.saturating_sub(disk_delta);
            node.logical_size = node.logical_size.saturating_sub(logical_delta);
            node.file_count = node.file_count.saturating_sub(files_delta);
            node.dir_count = node.dir_count.saturating_sub(dirs_delta);
            ancestor = node.parent;
        }
    }

    /// Export a clean RFC-4180 CSV report for the subtree rooted at `focus_id`.
    pub fn export_csv(&self, focus_id: NodeId, size_mode: SizeMode) -> String {
        let mut out = String::from(
            "Path,Name,Type,Category,Disk Size (Bytes),Logical Size (Bytes),Formatted Size,Share,Items,Modified\n",
        );
        let root_size = self.nodes[focus_id.0].size(size_mode);
        let mut stack = vec![focus_id];
        while let Some(id) = stack.pop() {
            let node = &self.nodes[id.0];
            if node.deleted {
                continue;
            }
            let path = self.full_path(id);
            let path_str = csv_escape(&path.to_string_lossy());
            let name_str = csv_escape(&node.name);
            let kind = if node.is_app_bundle {
                "Application"
            } else if node.is_dir {
                "Folder"
            } else {
                "File"
            };
            let cat = if node.is_dir && !node.is_app_bundle {
                "Folder"
            } else {
                node.category.label()
            };
            let size = node.size(size_mode);
            let share = format_percentage(size, root_size);
            let modified = format_timestamp_full(node.modified_secs);

            out.push_str(&format!(
                "\"{path_str}\",\"{name_str}\",{kind},{cat},{},{},\"{}\",{},{},\"{}\"\n",
                node.disk_size,
                node.logical_size,
                format_bytes(size),
                share,
                node.total_items(),
                modified
            ));

            // Push in reverse so largest children appear first in CSV
            for &cid in node.children.iter().rev() {
                stack.push(cid);
            }
        }
        out
    }

    pub fn display_root_name(path: &Path) -> String {
        if path == Path::new("/") {
            "Macintosh HD".to_string()
        } else {
            path.file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| path.to_string_lossy().into_owned())
        }
    }
}

fn csv_escape(input: &str) -> String {
    input.replace('"', "\"\"")
}

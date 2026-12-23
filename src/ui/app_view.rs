use crate::format::{format_bytes, format_compact_count};
use crate::model::category::{CategoryStat, FileCategory};
use crate::model::filter::{
    FilterState, ScanPreset, SizeMode, SmartFilter, SortColumn, SortDirection,
};
use crate::model::persistence::PersistedState;
use crate::model::tree::{FileTree, NodeId, VisibleRow};
use crate::model::volume::{VolumeInfo, scan_volumes};
use crate::scanner::{ProgressSnapshot, ScanOutcome, ScanProgress, scan_directory};
use crate::theme::Theme;
use crate::treemap::TreemapTile;
use crate::ui::{
    ActivateSelected, ClearOrEscape, CollapseSelected, CopyPath, ExpandSelected, ExportCsv,
    FocusSearch, NavBack, NavForward, NavUp, OpenFolder, QuickLook, RequestTrash, Rescan,
    RevealInFinder, SelectNext, SelectPrev, StopScan, ToggleHidden, ToggleSidebar, ToggleSizeMode,
    ToggleTheme, ViewAnalytics, ViewList, ViewSplit, ViewTreemap,
};
use gpui::{
    App, ClipboardItem, Context, FocusHandle, Focusable, IntoElement, KeyDownEvent, ParentElement,
    PathPromptOptions, Pixels, Point, Render, ScrollStrategy, Styled, Task,
    UniformListScrollHandle, Window, div, prelude::*, px,
};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::{Arc, mpsc};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Split,
    List,
    Treemap,
    Analytics,
}

impl ViewMode {
    pub const ALL: [ViewMode; 4] = [
        ViewMode::Split,
        ViewMode::List,
        ViewMode::Treemap,
        ViewMode::Analytics,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Split => "Split",
            Self::List => "List",
            Self::Treemap => "Treemap",
            Self::Analytics => "Analytics",
        }
    }

    pub const fn icon_path(self) -> &'static str {
        match self {
            Self::Split => "icons/columns.svg",
            Self::List => "icons/list.svg",
            Self::Treemap => "icons/layout-grid.svg",
            Self::Analytics => "icons/pie-chart.svg",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub text: String,
    pub kind: ToastKind,
}

pub struct ActiveScan {
    pub target_path: PathBuf,
    pub progress: Arc<ScanProgress>,
    pub snapshot: ProgressSnapshot,
    pub _task: Task<()>,
}

pub struct MacTreeSizeView {
    pub focus_handle: FocusHandle,
    pub dark_mode: bool,
    pub theme: Theme,
    pub persisted: PersistedState,
    pub volumes: Vec<VolumeInfo>,

    // Tree & Navigation state
    pub tree: Option<FileTree>,
    pub focus_id: Option<NodeId>,
    pub selected_id: Option<NodeId>,
    pub hovered_id: Option<NodeId>,
    pub expanded: HashSet<NodeId>,
    pub back_stack: Vec<NodeId>,
    pub forward_stack: Vec<NodeId>,

    // Filtering, Search & Sorting
    pub filter: FilterState,
    pub search_focused: bool,
    pub sort_col: SortColumn,
    pub sort_dir: SortDirection,
    pub size_mode: SizeMode,
    pub view_mode: ViewMode,
    pub sidebar_open: bool,
    pub filters_open: bool,

    // Cached derived structures for 120 FPS rendering
    pub visible_rows: Vec<VisibleRow>,
    pub category_stats: Vec<CategoryStat>,
    pub largest_files: Vec<NodeId>,

    // Treemap shared canvas layout state for pixel-exact hit testing
    pub treemap_tiles: Rc<RefCell<Vec<TreemapTile>>>,
    pub treemap_origin: Rc<RefCell<Point<Pixels>>>,

    // Scroll & Async Scan state
    pub list_scroll_handle: UniformListScrollHandle,
    pub active_scan: Option<ActiveScan>,
    pub pending_trash: Option<NodeId>,
    pub pending_empty_trash: bool,
    pub toast: Option<ToastMessage>,
    pub toast_task: Option<Task<()>>,
}

impl MacTreeSizeView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let persisted = PersistedState::load();
        let dark_mode = persisted.dark_mode;
        let size_mode = persisted.size_mode;
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let mut view = Self {
            focus_handle,
            dark_mode,
            theme: Theme::for_mode(dark_mode),
            persisted,
            volumes: scan_volumes(),
            tree: None,
            focus_id: None,
            selected_id: None,
            hovered_id: None,
            expanded: HashSet::new(),
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            filter: FilterState::default(),
            search_focused: false,
            sort_col: SortColumn::Size,
            sort_dir: SortDirection::Descending,
            size_mode,
            view_mode: ViewMode::Split,
            sidebar_open: true,
            filters_open: false,
            visible_rows: Vec::new(),
            category_stats: Vec::new(),
            largest_files: Vec::new(),
            treemap_tiles: Rc::new(RefCell::new(Vec::new())),
            treemap_origin: Rc::new(RefCell::new(Point::default())),
            list_scroll_handle: UniformListScrollHandle::new(),
            active_scan: None,
            pending_trash: None,
            pending_empty_trash: false,
            toast: None,
            toast_task: None,
        };

        // Optional CLI path argument: `mactreesize /path/to/folder`
        if let Some(arg) = std::env::args_os().nth(1) {
            let path = PathBuf::from(arg);
            if path.exists() {
                view.start_scan(path, None, cx);
            }
        }

        view
    }

    // -------------------------------------------------------------------------
    // Scanning & Async Lifecycle
    // -------------------------------------------------------------------------

    pub fn prompt_and_scan_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Scan Folder".into()),
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    view.start_scan(path, None, cx);
                });
            }
        })
        .detach();
    }

    pub fn prompt_and_add_favorite(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Add Favorite".into()),
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    view.persisted.add_favorite(path.clone());
                    view.show_toast(
                        format!("Added {} to Favorites", FileTree::display_root_name(&path)),
                        ToastKind::Success,
                        cx,
                    );
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn start_scan(
        &mut self,
        path: PathBuf,
        preset_filter: Option<SmartFilter>,
        cx: &mut Context<Self>,
    ) {
        if !path.exists() {
            self.show_toast(
                format!("Path does not exist: {}", path.display()),
                ToastKind::Error,
                cx,
            );
            return;
        }

        // Cancel any previous running scan cleanly
        if let Some(prev) = self.active_scan.take() {
            prev.progress.cancel();
        }

        self.pending_trash = None;
        self.pending_empty_trash = false;
        self.search_focused = false;
        self.filter.clear_all();
        if let Some(f) = preset_filter {
            self.filter.active_filters.insert(f);
            if matches!(f, SmartFilter::DevWaste | SmartFilter::CacheTemp) {
                self.filter.show_hidden = true;
            }
        }

        self.persisted.record_recent(path.clone());

        let progress = Arc::new(ScanProgress::new(&path));
        let worker_progress = progress.clone();
        let worker_path = path.clone();

        let (tx, rx) = mpsc::channel::<ScanOutcome>();
        std::thread::Builder::new()
            .name("mactreesize-scanner".to_string())
            .spawn(move || {
                let outcome = scan_directory(worker_path, worker_progress);
                let _ = tx.send(outcome);
            })
            .expect("failed to spawn scanner thread");

        let poll_progress = progress.clone();
        let task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(40))
                    .await;

                match rx.try_recv() {
                    Ok(outcome) => {
                        let _ = this.update(cx, |view, cx| {
                            view.finish_scan(outcome, cx);
                        });
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => {
                        let snap = poll_progress.snapshot();
                        let updated = this.update(cx, |view, cx| {
                            if let Some(active) = &mut view.active_scan {
                                active.snapshot = snap;
                                cx.notify();
                            }
                        });
                        if updated.is_err() {
                            poll_progress.cancel();
                            break;
                        }
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        let _ = this.update(cx, |view, cx| {
                            view.active_scan = None;
                            cx.notify();
                        });
                        break;
                    }
                }
            }
        });

        let snapshot = progress.snapshot();
        self.active_scan = Some(ActiveScan {
            target_path: path,
            progress,
            snapshot,
            _task: task,
        });
        cx.notify();
    }

    fn finish_scan(&mut self, outcome: ScanOutcome, cx: &mut Context<Self>) {
        self.active_scan = None;
        match outcome {
            ScanOutcome::Completed(tree) => {
                let root_id = tree.root_id;
                let total_items = tree.get(root_id).total_items();
                let total_size = tree.get(root_id).size(self.size_mode);
                let dur = crate::format::format_duration(tree.scan_duration);

                self.tree = Some(tree);
                self.focus_id = Some(root_id);
                self.selected_id = None;
                self.hovered_id = None;
                self.expanded.clear();
                self.back_stack.clear();
                self.forward_stack.clear();
                self.rebuild_derived();

                if let Some(first) = self.visible_rows.first() {
                    self.selected_id = Some(first.node_id);
                }

                self.show_toast(
                    format!(
                        "Scanned {} items ({}) in {dur}",
                        format_compact_count(total_items),
                        format_bytes(total_size)
                    ),
                    ToastKind::Success,
                    cx,
                );
            }
            ScanOutcome::Cancelled => {
                self.show_toast("Scan stopped".to_string(), ToastKind::Info, cx);
            }
            ScanOutcome::Failed(err) => {
                self.show_toast(err, ToastKind::Error, cx);
            }
        }
        cx.notify();
    }

    pub fn stop_scan(&mut self, cx: &mut Context<Self>) {
        if let Some(active) = &self.active_scan {
            active.progress.cancel();
        }
        cx.notify();
    }

    pub fn close_scan(&mut self, cx: &mut Context<Self>) {
        if self.active_scan.is_some() || self.tree.is_none() {
            return;
        }
        self.tree = None;
        self.focus_id = None;
        self.selected_id = None;
        self.hovered_id = None;
        self.pending_trash = None;
        self.toast = None;
        self.search_focused = false;
        self.filters_open = false;
        self.filter.clear_all();
        self.expanded.clear();
        self.back_stack.clear();
        self.forward_stack.clear();
        self.treemap_tiles.borrow_mut().clear();
        self.rebuild_derived();
        self.volumes = scan_volumes();
        cx.notify();
    }

    pub fn rescan(&mut self, cx: &mut Context<Self>) {
        if let Some(tree) = &self.tree {
            let root = tree.root_path.clone();
            self.start_scan(root, None, cx);
        }
    }

    pub fn apply_preset(&mut self, preset: ScanPreset, cx: &mut Context<Self>) {
        let filter = preset.associated_filter();
        // If user already has a scan open, apply the preset filter immediately to the current scan!
        // For Cache & Temp when no scan is open, scan ~/Library/Caches directly; otherwise scan Home!
        if self.tree.is_some() {
            self.filter.clear_all();
            self.filter.active_filters.insert(filter);
            if matches!(filter, SmartFilter::DevWaste | SmartFilter::CacheTemp) {
                self.filter.show_hidden = true;
            }
            self.rebuild_derived();
            self.show_toast(
                format!("Applied preset: {}", preset.label()),
                ToastKind::Info,
                cx,
            );
            cx.notify();
        } else {
            let target = match preset {
                ScanPreset::CacheAndTemp => dirs::home_dir()
                    .map(|h| h.join("Library").join("Caches"))
                    .filter(|p| p.exists())
                    .or_else(dirs::home_dir)
                    .unwrap_or_else(|| PathBuf::from("/")),
                _ => dirs::home_dir().unwrap_or_else(|| PathBuf::from("/")),
            };
            self.start_scan(target, Some(filter), cx);
        }
    }

    pub fn refresh_volumes(&mut self, cx: &mut Context<Self>) {
        self.volumes = scan_volumes();
        self.show_toast("Refreshed mounted volumes".to_string(), ToastKind::Info, cx);
        cx.notify();
    }

    // -------------------------------------------------------------------------
    // Derived Cache & Tree Navigation
    // -------------------------------------------------------------------------

    pub fn rebuild_derived(&mut self) {
        let (Some(tree), Some(focus_id)) = (&self.tree, self.focus_id) else {
            self.visible_rows.clear();
            self.category_stats.clear();
            self.largest_files.clear();
            return;
        };

        self.visible_rows = tree.build_visible_rows(
            focus_id,
            &self.expanded,
            &self.filter,
            self.sort_col,
            self.sort_dir,
            self.size_mode,
        );
        self.category_stats = tree.category_breakdown(focus_id, self.size_mode);
        self.largest_files = tree.largest_files(focus_id, self.size_mode, 50);

        // Keep selection valid
        if let Some(sel) = self.selected_id
            && tree.get(sel).deleted
        {
            self.selected_id = self.visible_rows.first().map(|r| r.node_id);
        }
    }

    pub fn focus_directory(
        &mut self,
        target_id: NodeId,
        push_history: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(tree) = &self.tree else { return };
        let node = tree.get(target_id);
        if !node.is_dir || node.deleted {
            return;
        }
        if self.focus_id == Some(target_id) {
            return;
        }
        if push_history && let Some(prev) = self.focus_id {
            self.back_stack.push(prev);
            self.forward_stack.clear();
        }
        self.focus_id = Some(target_id);
        self.hovered_id = None;
        self.pending_trash = None;
        self.rebuild_derived();
        self.selected_id = self.visible_rows.first().map(|r| r.node_id);
        self.list_scroll_handle
            .scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    pub fn navigate_back(&mut self, cx: &mut Context<Self>) {
        if let Some(prev) = self.back_stack.pop() {
            if let Some(cur) = self.focus_id {
                self.forward_stack.push(cur);
            }
            self.focus_directory(prev, false, cx);
        }
    }

    pub fn navigate_forward(&mut self, cx: &mut Context<Self>) {
        if let Some(next) = self.forward_stack.pop() {
            if let Some(cur) = self.focus_id {
                self.back_stack.push(cur);
            }
            self.focus_directory(next, false, cx);
        }
    }

    pub fn navigate_up(&mut self, cx: &mut Context<Self>) {
        let parent = self
            .tree
            .as_ref()
            .zip(self.focus_id)
            .and_then(|(tree, fid)| tree.get(fid).parent);
        if let Some(pid) = parent {
            self.focus_directory(pid, true, cx);
        }
    }

    pub fn toggle_expand(&mut self, node_id: NodeId, cx: &mut Context<Self>) {
        if !self.expanded.remove(&node_id) {
            self.expanded.insert(node_id);
        }
        self.rebuild_derived();
        cx.notify();
    }

    pub fn select_node(&mut self, node_id: NodeId, scroll_into_view: bool, cx: &mut Context<Self>) {
        self.selected_id = Some(node_id);
        self.pending_trash = None;
        if scroll_into_view
            && let Some(idx) = self.visible_rows.iter().position(|r| r.node_id == node_id)
        {
            self.list_scroll_handle
                .scroll_to_item(idx, ScrollStrategy::Center);
        }
        cx.notify();
    }

    pub fn select_delta(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.visible_rows.is_empty() {
            return;
        }
        let current_idx = self
            .selected_id
            .and_then(|id| self.visible_rows.iter().position(|r| r.node_id == id));

        let next_idx = match current_idx {
            Some(i) => (i as isize + delta).clamp(0, self.visible_rows.len() as isize - 1) as usize,
            None => 0,
        };
        let next_id = self.visible_rows[next_idx].node_id;
        self.selected_id = Some(next_id);
        self.pending_trash = None;
        self.list_scroll_handle
            .scroll_to_item(next_idx, ScrollStrategy::Nearest);
        cx.notify();
    }

    pub fn activate_node(&mut self, node_id: NodeId, cx: &mut Context<Self>) {
        let Some(tree) = &self.tree else { return };
        let node = tree.get(node_id);
        if node.is_dir && !node.is_app_bundle {
            self.focus_directory(node_id, true, cx);
        } else {
            let path = tree.full_path(node_id);
            cx.open_with_system(&path);
        }
    }

    // -------------------------------------------------------------------------
    // Filters, Sorting & View Controls
    // -------------------------------------------------------------------------

    pub fn set_sort(&mut self, col: SortColumn, cx: &mut Context<Self>) {
        if self.sort_col == col {
            self.sort_dir = self.sort_dir.toggle();
        } else {
            self.sort_col = col;
            self.sort_dir = match col {
                SortColumn::Name => SortDirection::Ascending,
                SortColumn::Size | SortColumn::Items | SortColumn::Modified => {
                    SortDirection::Descending
                }
            };
        }
        self.rebuild_derived();
        cx.notify();
    }

    pub fn toggle_category(&mut self, cat: FileCategory, cx: &mut Context<Self>) {
        self.filter.toggle_category(cat);
        self.rebuild_derived();
        cx.notify();
    }

    pub fn toggle_smart_filter(&mut self, filter: SmartFilter, cx: &mut Context<Self>) {
        self.filter.toggle_filter(filter);
        self.rebuild_derived();
        cx.notify();
    }

    pub fn toggle_hidden(&mut self, cx: &mut Context<Self>) {
        self.filter.show_hidden = !self.filter.show_hidden;
        self.rebuild_derived();
        cx.notify();
    }

    pub fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.filter.clear_all();
        self.rebuild_derived();
        cx.notify();
    }

    pub fn toggle_size_mode(&mut self, cx: &mut Context<Self>) {
        self.size_mode = self.size_mode.toggle();
        self.persisted.size_mode = self.size_mode;
        self.persisted.save();
        self.rebuild_derived();
        self.show_toast(
            format!("Showing {} size", self.size_mode.label()),
            ToastKind::Info,
            cx,
        );
        cx.notify();
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.dark_mode = !self.dark_mode;
        self.theme = Theme::for_mode(self.dark_mode);
        self.persisted.dark_mode = self.dark_mode;
        self.persisted.save();
        cx.notify();
    }

    pub fn set_view_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        self.view_mode = mode;
        cx.notify();
    }

    // -------------------------------------------------------------------------
    // Native macOS File Operations
    // -------------------------------------------------------------------------

    pub fn reveal_node(&mut self, node_id: NodeId, cx: &mut Context<Self>) {
        if let Some(tree) = &self.tree {
            let path = tree.full_path(node_id);
            cx.reveal_path(&path);
        }
    }

    pub fn quick_look_node(&mut self, node_id: NodeId, cx: &mut Context<Self>) {
        if let Some(tree) = &self.tree {
            let path = tree.full_path(node_id);
            let _ = Command::new("qlmanage").arg("-p").arg(&path).spawn();
            self.show_toast("Opened Quick Look".to_string(), ToastKind::Info, cx);
        }
    }

    pub fn copy_node_path(&mut self, node_id: NodeId, cx: &mut Context<Self>) {
        if let Some(tree) = &self.tree {
            let path_str = tree.full_path(node_id).to_string_lossy().into_owned();
            cx.write_to_clipboard(ClipboardItem::new_string(path_str));
            self.show_toast(
                "Copied path to clipboard".to_string(),
                ToastKind::Success,
                cx,
            );
        }
    }

    pub fn request_trash(&mut self, node_id: NodeId, cx: &mut Context<Self>) {
        if let Some(tree) = &self.tree
            && node_id == tree.root_id
        {
            self.show_toast(
                "Cannot trash the active scan root folder".to_string(),
                ToastKind::Error,
                cx,
            );
            return;
        }
        self.pending_empty_trash = false;
        self.pending_trash = Some(node_id);
        cx.notify();
    }

    pub fn confirm_trash(&mut self, cx: &mut Context<Self>) {
        let Some(node_id) = self.pending_trash.take() else {
            return;
        };
        let Some(tree) = &mut self.tree else {
            return;
        };

        let path = tree.full_path(node_id);
        let name = tree.get(node_id).name.clone();
        let freed = tree.get(node_id).size(self.size_mode);

        match trash::delete(&path) {
            Ok(()) => {
                tree.mark_deleted(node_id);
                // If we trashed the focused folder or one of its ancestors, step up safely
                if let Some(fid) = self.focus_id
                    && tree.get(fid).deleted
                {
                    self.focus_id = Some(tree.root_id);
                }
                self.rebuild_derived();
                self.volumes = scan_volumes();
                self.show_toast(
                    format!("Moved \"{name}\" ({}) to Trash", format_bytes(freed)),
                    ToastKind::Success,
                    cx,
                );
            }
            Err(e) => {
                self.show_toast(
                    format!("Could not move \"{name}\" to Trash: {e}"),
                    ToastKind::Error,
                    cx,
                );
            }
        }
        cx.notify();
    }

    pub fn confirm_empty_trash(&mut self, cx: &mut Context<Self>) {
        self.pending_empty_trash = false;
        let result = Command::new("osascript")
            .arg("-e")
            .arg("tell application \"Finder\" to empty trash")
            .output();
        match result {
            Ok(out) if out.status.success() => {
                self.volumes = scan_volumes();
                self.show_toast("Trash emptied".to_string(), ToastKind::Success, cx);
            }
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr);
                self.show_toast(
                    format!("Failed to empty Trash: {}", stderr.trim()),
                    ToastKind::Error,
                    cx,
                );
            }
            Err(e) => {
                self.show_toast(format!("Failed to empty Trash: {e}"), ToastKind::Error, cx);
            }
        }
        cx.notify();
    }

    pub fn export_csv(&mut self, cx: &mut Context<Self>) {
        let (Some(tree), Some(focus_id)) = (&self.tree, self.focus_id) else {
            return;
        };
        let csv_content = tree.export_csv(focus_id, self.size_mode);
        let default_dir = dirs::desktop_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("/"));
        let folder_slug = tree
            .get(focus_id)
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect::<String>();
        let suggested = format!("mactreesize_{folder_slug}.csv");

        let rx = cx.prompt_for_new_path(&default_dir, Some(&suggested));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(dest))) = rx.await {
                let write_res = std::fs::write(&dest, csv_content);
                let _ = this.update(cx, |view, cx| match write_res {
                    Ok(()) => view.show_toast(
                        format!("Exported CSV to {}", dest.display()),
                        ToastKind::Success,
                        cx,
                    ),
                    Err(e) => {
                        view.show_toast(format!("CSV export failed: {e}"), ToastKind::Error, cx)
                    }
                });
            }
        })
        .detach();
    }

    pub fn show_toast(&mut self, text: String, kind: ToastKind, cx: &mut Context<Self>) {
        self.toast = Some(ToastMessage { text, kind });
        let ttl = if kind == ToastKind::Error { 6 } else { 3 };
        self.toast_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(ttl))
                .await;
            let _ = this.update(cx, |view, cx| {
                view.toast = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    // -------------------------------------------------------------------------
    // Keystroke Handling (Inline Search + Shortcuts)
    // -------------------------------------------------------------------------

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;

        // When search input is focused, capture typing cleanly
        if self.search_focused {
            if ks.modifiers.platform || ks.modifiers.control {
                if ks.key == "backspace" {
                    self.filter.search_query.clear();
                    self.rebuild_derived();
                    cx.notify();
                    cx.stop_propagation();
                }
                return;
            }
            match ks.key.as_str() {
                "escape" => {
                    if !self.filter.search_query.is_empty() {
                        self.filter.search_query.clear();
                        self.rebuild_derived();
                    }
                    self.search_focused = false;
                    cx.notify();
                    cx.stop_propagation();
                }
                "enter" | "down" => {
                    self.search_focused = false;
                    if self.selected_id.is_none()
                        && let Some(first) = self.visible_rows.first()
                    {
                        self.selected_id = Some(first.node_id);
                    }
                    cx.notify();
                    cx.stop_propagation();
                }
                "backspace" => {
                    if ks.modifiers.alt {
                        let trimmed = self.filter.search_query.trim_end();
                        let cut = trimmed.rfind(|c: char| !c.is_alphanumeric()).unwrap_or(0);
                        self.filter.search_query.truncate(cut);
                    } else {
                        self.filter.search_query.pop();
                    }
                    self.rebuild_derived();
                    cx.notify();
                    cx.stop_propagation();
                }
                _ => {
                    if let Some(ch) = &ks.key_char
                        && !ch.chars().all(|c| c.is_control())
                    {
                        self.filter.search_query.push_str(ch);
                        self.rebuild_derived();
                        cx.notify();
                        cx.stop_propagation();
                    }
                }
            }
            return;
        }

        // Quick `/` shortcut to jump straight into search when browsing a scan
        if !ks.modifiers.platform && !ks.modifiers.control && !ks.modifiers.alt {
            if ks.key == "/" && self.tree.is_some() {
                self.search_focused = true;
                cx.notify();
                cx.stop_propagation();
            } else if ks.key == "space"
                && let Some(sel) = self.selected_id
            {
                self.quick_look_node(sel, cx);
                cx.stop_propagation();
            }
        }
    }
}

impl Focusable for MacTreeSizeView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for MacTreeSizeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let has_tree = self.tree.is_some();
        let is_scanning = self.active_scan.is_some();

        div()
            .id("mactreesize-root")
            .key_context("MacTreeSize")
            .track_focus(&self.focus_handle)
            .size_full()
            .flex()
            .flex_col()
            .bg(t.bg_base)
            .text_color(t.text_primary)
            .font_family(".SystemUIFont")
            .text_sm()
            .on_key_down(cx.listener(Self::handle_key_down))
            // Actions wired cleanly to GPUI keybindings + native macOS menus
            .on_action(cx.listener(|this, _: &OpenFolder, _, cx| {
                this.prompt_and_scan_folder(cx);
            }))
            .on_action(cx.listener(|this, _: &super::CloseScan, _, cx| this.close_scan(cx)))
            .on_action(cx.listener(|this, _: &Rescan, _, cx| {
                this.rescan(cx);
            }))
            .on_action(cx.listener(|this, _: &StopScan, _, cx| {
                this.stop_scan(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.sidebar_open = !this.sidebar_open;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleTheme, _, cx| {
                this.toggle_theme(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleSizeMode, _, cx| {
                this.toggle_size_mode(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleHidden, _, cx| {
                this.toggle_hidden(cx);
            }))
            .on_action(cx.listener(|this, _: &FocusSearch, _, cx| {
                if this.tree.is_some() {
                    this.search_focused = true;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &ClearOrEscape, _, cx| {
                if this.pending_trash.is_some() || this.pending_empty_trash {
                    this.pending_trash = None;
                    this.pending_empty_trash = false;
                    cx.notify();
                } else if this.search_focused {
                    this.search_focused = false;
                    cx.notify();
                } else if this.active_scan.is_some() {
                    this.stop_scan(cx);
                } else if this.filter.has_active_constraints() {
                    this.clear_filters(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &NavBack, _, cx| {
                this.navigate_back(cx);
            }))
            .on_action(cx.listener(|this, _: &NavForward, _, cx| {
                this.navigate_forward(cx);
            }))
            .on_action(cx.listener(|this, _: &NavUp, _, cx| {
                if !this.search_focused {
                    this.navigate_up(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| {
                if !this.search_focused {
                    this.select_delta(1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| {
                if !this.search_focused {
                    this.select_delta(-1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ActivateSelected, _, cx| {
                if !this.search_focused
                    && let Some(id) = this.selected_id
                {
                    this.activate_node(id, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ExpandSelected, _, cx| {
                if !this.search_focused
                    && let Some(id) = this.selected_id
                    && let Some(tree) = &this.tree
                    && tree.get(id).is_dir
                    && !this.expanded.contains(&id)
                {
                    this.toggle_expand(id, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CollapseSelected, _, cx| {
                if !this.search_focused
                    && let Some(id) = this.selected_id
                {
                    if this.expanded.contains(&id) {
                        this.toggle_expand(id, cx);
                    } else if let Some(parent) = this.tree.as_ref().and_then(|tr| tr.get(id).parent)
                        && Some(parent) != this.focus_id
                    {
                        this.select_node(parent, true, cx);
                    } else {
                        this.navigate_up(cx);
                    }
                }
            }))
            .on_action(cx.listener(|this, _: &RevealInFinder, _, cx| {
                if let Some(id) = this.selected_id {
                    this.reveal_node(id, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &QuickLook, _, cx| {
                if let Some(id) = this.selected_id {
                    this.quick_look_node(id, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CopyPath, _, cx| {
                if let Some(id) = this.selected_id {
                    this.copy_node_path(id, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &RequestTrash, _, cx| {
                if let Some(id) = this.selected_id {
                    this.request_trash(id, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ExportCsv, _, cx| {
                this.export_csv(cx);
            }))
            .on_action(cx.listener(|this, _: &ViewSplit, _, cx| {
                this.set_view_mode(ViewMode::Split, cx);
            }))
            .on_action(cx.listener(|this, _: &ViewList, _, cx| {
                this.set_view_mode(ViewMode::List, cx);
            }))
            .on_action(cx.listener(|this, _: &ViewTreemap, _, cx| {
                this.set_view_mode(ViewMode::Treemap, cx);
            }))
            .on_action(cx.listener(|this, _: &ViewAnalytics, _, cx| {
                this.set_view_mode(ViewMode::Analytics, cx);
            }))
            // 1. Unified native macOS titlebar & navigation bar
            .child(self.render_header(window, cx))
            // 2. Main body: collapsible sidebar + workspace
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .overflow_hidden()
                    .when(self.sidebar_open, |el| el.child(self.render_sidebar(cx)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            .when(has_tree, |el| {
                                el.child(self.render_filter_bar(window, cx))
                                    .child(self.render_workspace(window, cx))
                            })
                            .when(!has_tree && is_scanning, |el| {
                                el.child(self.render_initial_scanning_view())
                            })
                            .when(!has_tree && !is_scanning, |el| {
                                el.child(self.render_welcome_view(window, cx))
                            }),
                    ),
            )
            // 3. Bottom contextual inspector / confirmation / telemetry bar
            .when(
                has_tree || self.pending_empty_trash || self.toast.is_some(),
                |el| el.child(self.render_status_bar(cx)),
            )
    }
}

impl MacTreeSizeView {
    fn render_workspace(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.theme;
        let width = self.workspace_width(window);
        let horizontal = width >= 950.;
        let map_size = if horizontal {
            (width * 0.41).min(width - 560.)
        } else {
            f32::from(window.viewport_size().height) * 0.32
        };
        let table_width = if horizontal { width - map_size } else { width };
        match self.view_mode {
            ViewMode::Split => div()
                .flex_1()
                .min_h_0()
                .flex()
                .overflow_hidden()
                .when(!horizontal, |el| el.flex_col())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .min_h_0()
                        .flex_1()
                        .overflow_hidden()
                        .child(self.render_file_table(table_width < 760., cx)),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .when(horizontal, |el| el.w(px(map_size)).border_l_1())
                        .when(!horizontal, |el| el.h(px(map_size)).border_t_1())
                        .border_color(t.border)
                        .child(self.render_treemap_panel(window, cx)),
                )
                .into_any_element(),
            ViewMode::List => div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(self.render_file_table(width < 760., cx))
                .into_any_element(),

            ViewMode::Treemap => div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(self.render_treemap_panel(window, cx))
                .into_any_element(),

            ViewMode::Analytics => div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(self.render_analytics_view(width < 810., cx))
                .into_any_element(),
        }
    }
}

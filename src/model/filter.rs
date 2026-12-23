use crate::model::category::FileCategory;
use crate::model::tree::FileNode;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SizeMode {
    /// Actual allocated disk blocks (`st_blocks * 512`) — matches macOS Finder / APFS reality.
    #[default]
    Disk,
    /// Logical byte length (`st_size`).
    Logical,
}

impl SizeMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Disk => "Disk",
            Self::Logical => "Logical",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::Disk => Self::Logical,
            Self::Logical => Self::Disk,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortColumn {
    Name,
    #[default]
    Size,
    Items,
    Modified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDirection {
    Ascending,
    #[default]
    Descending,
}

impl SortDirection {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SmartFilter {
    FoldersOnly,
    Large100MB,
    Large1GB,
    Old6Months,
    DevWaste,
    CacheTemp,
}

impl SmartFilter {
    pub const PILLS: [SmartFilter; 6] = [
        SmartFilter::FoldersOnly,
        SmartFilter::Large100MB,
        SmartFilter::Large1GB,
        SmartFilter::Old6Months,
        SmartFilter::DevWaste,
        SmartFilter::CacheTemp,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::FoldersOnly => "Folders",
            Self::Large100MB => "≥ 100 MB",
            Self::Large1GB => "≥ 1 GB",
            Self::Old6Months => "6+ months",
            Self::DevWaste => "Developer",
            Self::CacheTemp => "Caches",
        }
    }

    pub fn is_dev_waste_name(name: &str) -> bool {
        matches!(
            name,
            "node_modules"
                | ".git"
                | "target"
                | "build"
                | "dist"
                | ".next"
                | ".nuxt"
                | ".gradle"
                | "DerivedData"
                | "Pods"
                | ".venv"
                | "venv"
                | "__pycache__"
                | ".pytest_cache"
                | ".mypy_cache"
                | ".cargo"
                | "obj"
                | ".turbo"
                | ".parcel-cache"
                | ".svelte-kit"
        )
    }

    pub fn is_cache_name(name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        matches!(
            lower.as_str(),
            "caches" | "cache" | ".cache" | "tmp" | "temp" | "logs" | "log" | "crashreporter"
        )
    }

    pub fn matches(self, node: &FileNode, size_mode: SizeMode, now_secs: i64) -> bool {
        let size = node.size(size_mode);
        match self {
            Self::FoldersOnly => node.is_dir,
            Self::Large100MB => size >= 100_000_000,
            Self::Large1GB => size >= 1_000_000_000,
            Self::Old6Months => node
                .modified_secs
                .is_some_and(|ts| now_secs - ts >= 180 * 86_400),
            Self::DevWaste => Self::is_dev_waste_name(&node.name),
            Self::CacheTemp => Self::is_cache_name(&node.name),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanPreset {
    LargeFiles,
    OldFiles,
    CacheAndTemp,
    DeveloperWaste,
}

impl ScanPreset {
    pub const ALL: [ScanPreset; 4] = [
        ScanPreset::LargeFiles,
        ScanPreset::OldFiles,
        ScanPreset::CacheAndTemp,
        ScanPreset::DeveloperWaste,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::LargeFiles => "Large Files",
            Self::OldFiles => "Old Files",
            Self::CacheAndTemp => "Caches & Temp",
            Self::DeveloperWaste => "Developer Files",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::LargeFiles => "Files and folders of 100 MB or more",
            Self::OldFiles => "Items unchanged for at least 6 months",
            Self::CacheAndTemp => "Caches, logs and temporary folders",
            Self::DeveloperWaste => "Build outputs and project dependencies",
        }
    }

    pub const fn icon_path(self) -> &'static str {
        match self {
            Self::LargeFiles => "icons/large.svg",
            Self::OldFiles => "icons/clock.svg",
            Self::CacheAndTemp => "icons/sparkles.svg",
            Self::DeveloperWaste => "icons/terminal.svg",
        }
    }

    pub const fn associated_filter(self) -> SmartFilter {
        match self {
            Self::LargeFiles => SmartFilter::Large100MB,
            Self::OldFiles => SmartFilter::Old6Months,
            Self::CacheAndTemp => SmartFilter::CacheTemp,
            Self::DeveloperWaste => SmartFilter::DevWaste,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct FilterState {
    pub search_query: String,
    pub selected_categories: HashSet<FileCategory>,
    pub active_filters: HashSet<SmartFilter>,
    pub show_hidden: bool,
}

impl FilterState {
    pub fn has_active_constraints(&self) -> bool {
        !self.search_query.trim().is_empty()
            || !self.selected_categories.is_empty()
            || !self.active_filters.is_empty()
    }

    pub fn clear_all(&mut self) {
        self.search_query.clear();
        self.selected_categories.clear();
        self.active_filters.clear();
    }

    pub fn toggle_category(&mut self, category: FileCategory) {
        if !self.selected_categories.remove(&category) {
            self.selected_categories.insert(category);
        }
    }

    pub fn toggle_filter(&mut self, filter: SmartFilter) {
        if !self.active_filters.remove(&filter) {
            self.active_filters.insert(filter);
        }
    }

    pub fn matches_node_at(&self, node: &FileNode, size_mode: SizeMode, now_secs: i64) -> bool {
        if !self.show_hidden && node.is_hidden {
            return false;
        }

        let query = self.search_query.trim();
        if !query.is_empty() && !node.name_lower.contains(&query.to_ascii_lowercase()) {
            return false;
        }

        if !self.selected_categories.is_empty() {
            if node.is_dir && !node.is_app_bundle {
                // In flat search/filter mode, categories target files (and .app bundles).
                return false;
            }
            if !self.selected_categories.contains(&node.category) {
                return false;
            }
        }

        if !self.active_filters.is_empty() {
            for &filter in &self.active_filters {
                if !filter.matches(node, size_mode, now_secs) {
                    return false;
                }
            }
        }

        true
    }
}

use crate::model::filter::SizeMode;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedLocation {
    pub name: String,
    pub path: PathBuf,
    pub is_custom: bool,
}

impl SavedLocation {
    pub fn icon_path(&self) -> &'static str {
        match self.name.to_ascii_lowercase().as_str() {
            "home" => "icons/home.svg",
            "desktop" => "icons/monitor.svg",
            "documents" => "icons/file-text.svg",
            "downloads" => "icons/download.svg",
            "applications" => "icons/app-window.svg",
            "library" | "caches" => "icons/sparkles.svg",
            "movies" => "icons/film.svg",
            "music" => "icons/music.svg",
            "pictures" => "icons/image.svg",
            _ => "icons/folder.svg",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedState {
    pub favorites: Vec<SavedLocation>,
    pub recent_scans: Vec<SavedLocation>,
    pub dark_mode: bool,
    pub size_mode: SizeMode,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            favorites: default_favorites(),
            recent_scans: Vec::new(),
            dark_mode: true,
            size_mode: SizeMode::Disk,
        }
    }
}

fn default_favorites() -> Vec<SavedLocation> {
    let mut list = Vec::new();
    if let Some(home) = dirs::home_dir() {
        list.push(SavedLocation {
            name: "Home".to_string(),
            path: home.clone(),
            is_custom: false,
        });
        for (name, sub) in [
            ("Desktop", "Desktop"),
            ("Documents", "Documents"),
            ("Downloads", "Downloads"),
            ("Movies", "Movies"),
        ] {
            let p = home.join(sub);
            if p.exists() {
                list.push(SavedLocation {
                    name: name.to_string(),
                    path: p,
                    is_custom: false,
                });
            }
        }
    }
    let apps = PathBuf::from("/Applications");
    if apps.exists() {
        list.push(SavedLocation {
            name: "Applications".to_string(),
            path: apps,
            is_custom: false,
        });
    }
    list
}

fn state_file_path() -> Option<PathBuf> {
    let base = dirs::data_dir()?;
    Some(base.join("MacTreeSize").join("state.json"))
}

impl PersistedState {
    pub fn load() -> Self {
        let Some(path) = state_file_path() else {
            return Self::default();
        };
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        let mut parsed: PersistedState = serde_json::from_str(&raw).unwrap_or_default();
        if parsed.favorites.is_empty() {
            parsed.favorites = default_favorites();
        }
        parsed
    }

    pub fn save(&self) {
        let Some(path) = state_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn add_favorite(&mut self, path: PathBuf) {
        if self.favorites.iter().any(|f| f.path == path) {
            return;
        }
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        self.favorites.push(SavedLocation {
            name,
            path,
            is_custom: true,
        });
        self.save();
    }

    pub fn remove_favorite(&mut self, path: &Path) {
        self.favorites.retain(|f| f.path != path || !f.is_custom);
        self.save();
    }

    pub fn record_recent(&mut self, path: PathBuf) {
        self.recent_scans.retain(|r| r.path != path);
        let name = if path == Path::new("/") {
            "Macintosh HD".to_string()
        } else {
            path.file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| path.to_string_lossy().into_owned())
        };
        self.recent_scans.insert(
            0,
            SavedLocation {
                name,
                path,
                is_custom: true,
            },
        );
        self.recent_scans.truncate(6);
        self.save();
    }

    pub fn clear_recent(&mut self) {
        self.recent_scans.clear();
        self.save();
    }
}

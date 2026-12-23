use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FileCategory {
    Videos,
    Images,
    Audio,
    Documents,
    Archives,
    Code,
    Applications,
    Other,
}

impl FileCategory {
    pub const ALL: [FileCategory; 8] = [
        FileCategory::Videos,
        FileCategory::Images,
        FileCategory::Audio,
        FileCategory::Documents,
        FileCategory::Archives,
        FileCategory::Code,
        FileCategory::Applications,
        FileCategory::Other,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Videos => 0,
            Self::Images => 1,
            Self::Audio => 2,
            Self::Documents => 3,
            Self::Archives => 4,
            Self::Code => 5,
            Self::Applications => 6,
            Self::Other => 7,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Videos => "Videos",
            Self::Images => "Images",
            Self::Audio => "Audio",
            Self::Documents => "Documents",
            Self::Archives => "Archives",
            Self::Code => "Code",
            Self::Applications => "Apps",
            Self::Other => "Other",
        }
    }

    pub const fn icon_path(self) -> &'static str {
        match self {
            Self::Videos => "icons/film.svg",
            Self::Images => "icons/image.svg",
            Self::Audio => "icons/music.svg",
            Self::Documents => "icons/file-text.svg",
            Self::Archives => "icons/archive.svg",
            Self::Code => "icons/code.svg",
            Self::Applications => "icons/app-window.svg",
            Self::Other => "icons/file.svg",
        }
    }

    /// Fast zero-allocation extension classification.
    pub fn from_extension(ext: &str) -> Self {
        if ext.is_empty() {
            return Self::Other;
        }
        let lower = ext.to_ascii_lowercase();
        match lower.as_str() {
            "mp4" | "mov" | "avi" | "mkv" | "flv" | "wmv" | "m4v" | "webm" | "mpeg" | "mpg"
            | "ts" | "mts" | "prores" | "3gp" => Self::Videos,

            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tiff" | "tif" | "svg" | "heic" | "heif"
            | "webp" | "ico" | "raw" | "cr2" | "nef" | "arw" | "dng" | "psd" | "ai" | "avif" => {
                Self::Images
            }

            "mp3" | "wav" | "aac" | "flac" | "m4a" | "ogg" | "opus" | "wma" | "aiff" | "aif"
            | "mid" | "midi" | "alac" => Self::Audio,

            "pdf" | "doc" | "docx" | "txt" | "rtf" | "md" | "markdown" | "pages" | "xls"
            | "xlsx" | "csv" | "numbers" | "ppt" | "pptx" | "key" | "keynote" | "odt" | "ods"
            | "odp" | "epub" => Self::Documents,

            "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "dmg" | "iso"
            | "pkg" | "xip" | "cab" | "lz4" => Self::Archives,

            "rs" | "swift" | "py" | "java" | "kt" | "kts" | "cpp" | "cc" | "cxx" | "c" | "h"
            | "hpp" | "m" | "mm" | "js" | "jsx" | "mjs" | "cjs" | "tsx" | "html" | "htm"
            | "css" | "scss" | "sass" | "less" | "json" | "toml" | "xml" | "yaml" | "yml"
            | "sh" | "zsh" | "bash" | "fish" | "rb" | "go" | "php" | "sql" | "graphql" | "vue"
            | "svelte" | "zig" | "lua" | "ex" | "exs" | "dart" | "r" | "scala" | "cs" | "fs"
            | "lock" | "wasm" => Self::Code,

            "app" | "ipa" | "apk" | "exe" | "msi" | "framework" | "kext" | "plugin" | "dylib" => {
                Self::Applications
            }

            _ => Self::Other,
        }
    }

    pub fn from_name(name: &str, is_dir: bool) -> Self {
        if is_dir {
            if name.ends_with(".app") || name.ends_with(".framework") {
                return Self::Applications;
            }
            return Self::Other;
        }
        // Distinguish `.ts` TypeScript vs MPEG transport stream? Code is far more common on macOS developer machines!
        match name.rsplit_once('.') {
            Some((_, ext)) if !ext.is_empty() => {
                if ext.eq_ignore_ascii_case("ts") {
                    Self::Code
                } else {
                    Self::from_extension(ext)
                }
            }
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CategoryStat {
    pub category: Option<FileCategory>,
    pub disk_size: u64,
    pub logical_size: u64,
    pub file_count: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_extensions_and_app_bundles() {
        assert_eq!(
            FileCategory::from_name("clip.MOV", false),
            FileCategory::Videos
        );
        assert_eq!(
            FileCategory::from_name("photo.heic", false),
            FileCategory::Images
        );
        assert_eq!(
            FileCategory::from_name("song.flac", false),
            FileCategory::Audio
        );
        assert_eq!(
            FileCategory::from_name("report.pdf", false),
            FileCategory::Documents
        );
        assert_eq!(
            FileCategory::from_name("backup.tar.gz", false),
            FileCategory::Archives
        );
        assert_eq!(
            FileCategory::from_name("main.rs", false),
            FileCategory::Code
        );
        assert_eq!(
            FileCategory::from_name("index.ts", false),
            FileCategory::Code
        );
        assert_eq!(
            FileCategory::from_name("Xcode.app", true),
            FileCategory::Applications
        );
        assert_eq!(
            FileCategory::from_name("plaindir", true),
            FileCategory::Other
        );
    }
}

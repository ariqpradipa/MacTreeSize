use std::ffi::CStr;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VolumeKind {
    Internal,
    External,
    Network,
    DiskImage,
}

impl VolumeKind {
    pub const fn icon_path(self) -> &'static str {
        match self {
            Self::Internal => "icons/hard-drive.svg",
            Self::External => "icons/usb.svg",
            Self::Network => "icons/network.svg",
            Self::DiskImage => "icons/disc.svg",
        }
    }
}

#[derive(Debug, Clone)]
pub struct VolumeInfo {
    pub name: String,
    pub mount_point: PathBuf,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub kind: VolumeKind,
    pub fs_type: String,
}

impl VolumeInfo {
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.available_bytes)
    }

    pub fn used_ratio(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.used_bytes() as f64 / self.total_bytes as f64).clamp(0.0, 1.0) as f32
        }
    }
}

/// Enumerate real user-facing mounted macOS volumes using POSIX `getfsstat`,
/// cleanly filtering out APFS system/virtual submounts (Preboot, VM, Update, devfs, etc.).
pub fn scan_volumes() -> Vec<VolumeInfo> {
    #[cfg(target_os = "macos")]
    {
        scan_macos_volumes()
    }
    #[cfg(not(target_os = "macos"))]
    {
        vec![VolumeInfo {
            name: "Root".to_string(),
            mount_point: PathBuf::from("/"),
            total_bytes: 0,
            available_bytes: 0,
            kind: VolumeKind::Internal,
            fs_type: "fs".to_string(),
        }]
    }
}

#[cfg(target_os = "macos")]
fn scan_macos_volumes() -> Vec<VolumeInfo> {
    let mut volumes = Vec::new();
    let count = unsafe { libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT) };
    if count <= 0 {
        return volumes;
    }

    let mut stats: Vec<libc::statfs> = vec![unsafe { std::mem::zeroed() }; count as usize];
    let buf_size = (stats.len() * std::mem::size_of::<libc::statfs>()) as libc::c_int;
    let actual = unsafe { libc::getfsstat(stats.as_mut_ptr(), buf_size, libc::MNT_NOWAIT) };
    if actual <= 0 {
        return volumes;
    }

    let mut seen_mounts = std::collections::HashSet::new();

    for stat in &stats[..actual as usize] {
        let mount_str = cstr_from_buf(&stat.f_mntonname);
        let fs_type = cstr_from_buf(&stat.f_fstypename);
        let flags = stat.f_flags;

        // Keep root `/` and user-mounted `/Volumes/*` volumes; skip hidden/virtual OS submounts
        let is_root = mount_str == "/";
        let is_user_volume = mount_str.starts_with("/Volumes/")
            && !mount_str.starts_with("/Volumes/Recovery")
            && !mount_str.contains(".timemachine");

        if !is_root && !is_user_volume {
            continue;
        }
        if matches!(fs_type.as_str(), "devfs" | "autofs" | "nullfs" | "vmhgfs") {
            continue;
        }
        if !is_root && (flags & libc::MNT_DONTBROWSE as u32) != 0 {
            continue;
        }
        if !seen_mounts.insert(mount_str.clone()) {
            continue;
        }

        let block_size = stat.f_bsize as u64;
        let total_bytes = stat.f_blocks.saturating_mul(block_size);
        // f_bavail is available blocks for non-superuser (matches Finder/df)
        let available_bytes = stat.f_bavail.saturating_mul(block_size);

        if total_bytes == 0 {
            continue;
        }

        let is_local = (flags & libc::MNT_LOCAL as u32) != 0;
        let is_readonly = (flags & libc::MNT_RDONLY as u32) != 0;
        let kind = if !is_local {
            VolumeKind::Network
        } else if is_root {
            VolumeKind::Internal
        } else if is_readonly && fs_type == "hfs" || fs_type == "udf" || fs_type == "cd9660" {
            VolumeKind::DiskImage
        } else {
            VolumeKind::External
        };

        let name = if is_root {
            resolve_root_volume_name().unwrap_or_else(|| "Macintosh HD".to_string())
        } else {
            PathBuf::from(&mount_str)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| mount_str.clone())
        };

        // On APFS macOS 11+, `/` is the sealed SSV snapshot while user data lives on `/System/Volumes/Data`.
        // Query `/System/Volumes/Data` statfs for root free/total accuracy if present.
        let (final_total, final_avail) = if is_root {
            statfs_capacity("/System/Volumes/Data").unwrap_or((total_bytes, available_bytes))
        } else {
            (total_bytes, available_bytes)
        };

        volumes.push(VolumeInfo {
            name,
            mount_point: PathBuf::from(&mount_str),
            total_bytes: final_total,
            available_bytes: final_avail,
            kind,
            fs_type,
        });
    }

    volumes.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.name.cmp(&b.name)));
    volumes
}

#[cfg(target_os = "macos")]
fn statfs_capacity(path: &str) -> Option<(u64, u64)> {
    let cpath = std::ffi::CString::new(path).ok()?;
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statfs(cpath.as_ptr(), &mut st) };
    if rc == 0 {
        let bs = st.f_bsize as u64;
        Some((
            st.f_blocks.saturating_mul(bs),
            st.f_bavail.saturating_mul(bs),
        ))
    } else {
        None
    }
}

#[cfg(target_os = "macos")]
fn resolve_root_volume_name() -> Option<String> {
    // On macOS, `/Volumes/<RootName>` is typically a symlink pointing to `/`
    let entries = std::fs::read_dir("/Volumes").ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(target) = std::fs::read_link(&path)
            && target == std::path::Path::new("/")
        {
            return path.file_name().map(|s| s.to_string_lossy().into_owned());
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn cstr_from_buf(buf: &[libc::c_char]) -> String {
    unsafe { CStr::from_ptr(buf.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

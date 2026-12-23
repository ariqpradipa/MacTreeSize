use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

/// Embedded vector SVG icon set (Lucide-inspired, 24x24 viewBox, explicit black strokes/fills
/// so GPUI's alpha-mask SVG renderer tints them cleanly via `.text_color(...)`).
pub struct EmbeddedAssets;

macro_rules! icon_svg {
    ($body:literal) => {
        concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000000" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"##,
            $body,
            "</svg>"
        )
        .as_bytes()
    };
}

const ASSETS: &[(&str, &[u8])] = &[
    ("mark.png", include_bytes!("../assets/mark.png")),
    ("drive.png", include_bytes!("../assets/drive.png")),
    (
        "drive-light.png",
        include_bytes!("../assets/drive-light.png"),
    ),
    (
        "icons/folder.svg",
        icon_svg!(
            r##"<path fill="black" stroke="none" opacity=".6" d="M1 10V6Q1 3 4 3H9L12 6H20Q23 6 23 9V10Z"/><rect x="1" y="9" width="22" height="12" rx="2.5" fill="black" stroke="none"/>"##
        ),
    ),
    (
        "icons/folder-open.svg",
        icon_svg!(
            r##"<path fill="black" opacity=".6" d="M2 17V6Q2 4 4 4H9L12 7H19Q21 7 21 9"/><path fill="black" d="M2 20L5 11H23L20 20Z"/>"##
        ),
    ),
    (
        "icons/file.svg",
        icon_svg!(
            r##"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/>"##
        ),
    ),
    (
        "icons/file-text.svg",
        icon_svg!(
            r##"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>"##
        ),
    ),
    (
        "icons/film.svg",
        icon_svg!(
            r##"<rect x="2" y="4" width="20" height="16" rx="4"/><path fill="black" stroke="none" d="M10 8L16 12L10 16Z"/>"##
        ),
    ),
    (
        "icons/image.svg",
        icon_svg!(
            r##"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"##
        ),
    ),
    (
        "icons/music.svg",
        icon_svg!(
            r##"<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>"##
        ),
    ),
    (
        "icons/archive.svg",
        icon_svg!(
            r##"<rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/>"##
        ),
    ),
    (
        "icons/code.svg",
        icon_svg!(r##"<polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/>"##),
    ),
    (
        "icons/app-window.svg",
        icon_svg!(
            r##"<rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="3" width="7" height="7" rx="2"/><rect x="3" y="14" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/>"##
        ),
    ),
    (
        "icons/hard-drive.svg",
        icon_svg!(
            r##"<path d="M2 14 5 5Q5.5 3.5 7 3.5H17Q18.5 3.5 19 5L22 14"/><rect x="2" y="12.5" width="20" height="8" rx="2.5"/><path d="M6 16.5H10M17.5 16.5H18"/>"##
        ),
    ),
    (
        "icons/usb.svg",
        icon_svg!(
            r##"<circle cx="10" cy="7" r="1"/><circle cx="4" cy="20" r="1"/><path d="M4.7 19.3 19 5"/><path d="m21 3-3 1 2 2Z"/><path d="M9.26 7.68 5 12l2 5"/><path d="m10 14 5 2 3.5-3.5"/><path d="m18 12 1-1 1 1-1 1Z"/>"##
        ),
    ),
    (
        "icons/network.svg",
        icon_svg!(
            r##"<rect x="16" y="16" width="6" height="6" rx="1"/><rect x="2" y="16" width="6" height="6" rx="1"/><rect x="9" y="2" width="6" height="6" rx="1"/><path d="M5 16v-3a1 1 0 0 1 1-1h12a1 1 0 0 1 1 1v3"/><path d="M12 12V8"/>"##
        ),
    ),
    (
        "icons/disc.svg",
        icon_svg!(r##"<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="2"/>"##),
    ),
    (
        "icons/home.svg",
        icon_svg!(
            r##"<path d="M3.5 10Q3.5 9 4.5 8L10.5 3Q12 2 13.5 3L19.5 8Q20.5 9 20.5 10V18Q20.5 21 17.5 21H6.5Q3.5 21 3.5 18Z"/><path d="M9 17H15"/>"##
        ),
    ),
    (
        "icons/monitor.svg",
        icon_svg!(
            r##"<rect x="2" y="3" width="20" height="14" rx="3"/><path d="M8 21H16M12 17V21M3 13H21"/>"##
        ),
    ),
    (
        "icons/download.svg",
        icon_svg!(r##"<circle cx="12" cy="12" r="9.5"/><path d="M12 7V16M8 12L12 16L16 12"/>"##),
    ),
    (
        "icons/clock.svg",
        icon_svg!(r##"<path d="M3 10A9.3 9.3 0 1 1 4 17M2 5V10H7M12 7V12L15.5 14"/>"##),
    ),
    (
        "icons/sparkles.svg",
        icon_svg!(
            r##"<path d="M15 2L11 10M8 9L16 13M8 9Q6 14 2 15Q5 21 17 21Q15 17 16 13ZM8 20L10 17M20 4V9M17.5 6.5H22.5"/>"##
        ),
    ),
    (
        "icons/terminal.svg",
        icon_svg!(
            r##"<rect x="2" y="3.5" width="20" height="17" rx="4"/><path d="M6.5 8L10.5 12L6.5 16M13 16H17"/>"##
        ),
    ),
    (
        "icons/search.svg",
        icon_svg!(r##"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"##),
    ),
    (
        "icons/chevron-right.svg",
        icon_svg!(r##"<path d="m9 18 6-6-6-6"/>"##),
    ),
    (
        "icons/chevron-down.svg",
        icon_svg!(r##"<path d="m6 9 6 6 6-6"/>"##),
    ),
    (
        "icons/chevron-left.svg",
        icon_svg!(r##"<path d="m15 18-6-6 6-6"/>"##),
    ),
    (
        "icons/chevron-up.svg",
        icon_svg!(r##"<path d="m18 15-6-6-6 6"/>"##),
    ),
    (
        "icons/arrow-left.svg",
        icon_svg!(r##"<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>"##),
    ),
    (
        "icons/arrow-right.svg",
        icon_svg!(r##"<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>"##),
    ),
    (
        "icons/arrow-up.svg",
        icon_svg!(r##"<path d="m5 12 7-7 7 7"/><path d="M12 19V5"/>"##),
    ),
    (
        "icons/refresh.svg",
        icon_svg!(r##"<path d="M20.5 9A9 9 0 1 0 20.5 15M20.5 3V9H14.5"/>"##),
    ),
    (
        "icons/plus.svg",
        icon_svg!(r##"<path d="M5 12h14"/><path d="M12 5v14"/>"##),
    ),
    (
        "icons/x.svg",
        icon_svg!(r##"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"##),
    ),
    (
        "icons/trash.svg",
        icon_svg!(
            r##"<path d="M3 6H21M9 6V3H15V6M5 7L6 19Q6 21 8 21H16Q18 21 18 19L19 7M10 10V17M14 10V17"/>"##
        ),
    ),
    (
        "icons/external-link.svg",
        icon_svg!(
            r##"<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>"##
        ),
    ),
    (
        "icons/eye.svg",
        icon_svg!(
            r##"<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/>"##
        ),
    ),
    (
        "icons/copy.svg",
        icon_svg!(
            r##"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"##
        ),
    ),
    (
        "icons/sidebar.svg",
        icon_svg!(
            r##"<rect x="2" y="3.5" width="20" height="17" rx="3"/><path d="M10 4V20M5.5 8H6.5M5.5 12H6.5"/>"##
        ),
    ),
    (
        "icons/sun.svg",
        icon_svg!(
            r##"<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>"##
        ),
    ),
    (
        "icons/moon.svg",
        icon_svg!(r##"<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>"##),
    ),
    (
        "icons/play.svg",
        icon_svg!(r##"<polygon points="6 3 20 12 6 21 6 3"/>"##),
    ),
    (
        "icons/square.svg",
        icon_svg!(r##"<rect width="14" height="14" x="5" y="5" rx="2"/>"##),
    ),
    (
        "icons/layout-grid.svg",
        icon_svg!(
            r##"<rect x="2" y="3" width="20" height="18" rx="3"/><path d="M11 3V21M12 11H22M16 11V21"/>"##
        ),
    ),
    (
        "icons/list.svg",
        icon_svg!(
            r##"<line x1="8" x2="21" y1="6" y2="6"/><line x1="8" x2="21" y1="12" y2="12"/><line x1="8" x2="21" y1="18" y2="18"/><line x1="3" x2="3.01" y1="6" y2="6"/><line x1="3" x2="3.01" y1="12" y2="12"/><line x1="3" x2="3.01" y1="18" y2="18"/>"##
        ),
    ),
    (
        "icons/columns.svg",
        icon_svg!(
            r##"<rect x="2" y="3" width="20" height="18" rx="3"/><path d="M2 12H22M10 12V21M16 12V21"/>"##
        ),
    ),
    (
        "icons/pie-chart.svg",
        icon_svg!(
            r##"<path d="M21 12c.552 0 1.005-.449.95-.998a10 10 0 0 0-8.953-8.951c-.55-.055-.998.398-.998.95v8a1 1 0 0 0 1 1z"/><path d="M21.21 15.89A10 10 0 1 1 8 2.83"/>"##
        ),
    ),
    (
        "icons/share.svg",
        icon_svg!(
            r##"<path d="M12 2v13"/><path d="m16 6-4-4-4 4"/><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/>"##
        ),
    ),
    (
        "icons/folder-plus.svg",
        icon_svg!(
            r##"<path d="M2 6Q2 4 4 4H9L12 7H20Q22 7 22 9V18Q22 20 20 20H4Q2 20 2 18Z M12 10.5V16.5M9 13.5H15"/>"##
        ),
    ),
    (
        "icons/link.svg",
        icon_svg!(
            r##"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"##
        ),
    ),
    (
        "icons/alert.svg",
        icon_svg!(
            r##"<circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/>"##
        ),
    ),
    (
        "icons/large.svg",
        icon_svg!(
            r##"<path d="M3 7L12 2L21 7V17L12 22L3 17Z M3 7L12 12L21 7M12 12V22M7.5 4.5L16.5 9.5"/>"##
        ),
    ),
    (
        "icons/filter.svg",
        icon_svg!(
            r##"<path d="M2 7H6M10 7H22M2 17H14M18 17H22"/><circle cx="8" cy="7" r="2.5"/><circle cx="16" cy="17" r="2.5"/>"##
        ),
    ),
    (
        "icons/scan.svg",
        icon_svg!(
            r##"<path d="M3 9V6Q3 3 6 3H9M15 3H18Q21 3 21 6V9M3 15V18Q3 21 6 21H9M15 21H18Q21 21 21 18V15M2 12H22"/>"##
        ),
    ),
];

impl AssetSource for EmbeddedAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(ASSETS
            .iter()
            .find(|(k, _)| *k == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ASSETS
            .iter()
            .filter(|(k, _)| k.starts_with(path))
            .map(|(k, _)| SharedString::from(*k))
            .collect())
    }
}

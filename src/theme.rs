use crate::model::category::FileCategory;
use gpui::{Hsla, Rgba, rgb};

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub is_dark: bool,

    // Surfaces
    pub bg_base: Rgba,
    pub bg_sidebar: Rgba,
    pub bg_header: Rgba,
    pub bg_elevated: Rgba,
    pub bg_card: Rgba,
    pub bg_hover: Rgba,
    pub bg_selected: Rgba,
    pub bg_input: Rgba,
    pub bg_pill: Rgba,
    pub bg_pill_active: Rgba,

    // Borders
    pub border: Rgba,
    pub border_subtle: Rgba,
    pub border_focus: Rgba,

    // Typography
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub text_on_accent: Rgba,

    // Accents & Status
    pub accent: Rgba,
    pub action: Rgba,
    pub accent_hover: Rgba,
    pub accent_soft: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub danger: Rgba,
    pub danger_soft: Rgba,

    // Data visuals
    pub folder_color: Rgba,
    pub bar_track: Rgba,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            bg_base: rgb(0x17181a),
            bg_sidebar: rgb(0x101113),
            bg_header: rgb(0x17181a),
            bg_elevated: rgb(0x202124),
            bg_card: rgb(0x202124),
            bg_hover: rgb(0x292b2e),
            bg_selected: rgb(0x343c26),
            bg_input: rgb(0x202124),
            bg_pill: rgb(0x222427),
            bg_pill_active: rgb(0x38432a),

            border: rgb(0x303235),
            border_subtle: rgb(0x26282b),
            border_focus: rgb(0xc3f65b),

            text_primary: rgb(0xf5f5f2),
            text_secondary: rgb(0xc5c6c7),
            text_muted: rgb(0x97999f),
            text_on_accent: rgb(0x1a2210),

            accent: rgb(0xc3f65b),
            action: rgb(0xc3f65b),
            accent_hover: rgb(0xd4ff7d),
            accent_soft: rgb(0x303924),
            success: rgb(0x74d7ac),
            warning: rgb(0xffc070),
            danger: rgb(0xff8277),
            danger_soft: rgb(0x462829),

            folder_color: rgb(0xc4dc89),
            bar_track: rgb(0x35383c),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg_base: rgb(0xfbfbfa),
            bg_sidebar: rgb(0xeff0ed),
            bg_header: rgb(0xfbfbfa),
            bg_elevated: rgb(0xffffff),
            bg_card: rgb(0xffffff),
            bg_hover: rgb(0xe8eae5),
            bg_selected: rgb(0xe2efca),
            bg_input: rgb(0xf2f3f0),
            bg_pill: rgb(0xeef0ec),
            bg_pill_active: rgb(0xdceec0),

            border: rgb(0xd9dcd6),
            border_subtle: rgb(0xe8eae5),
            border_focus: rgb(0x568000),

            text_primary: rgb(0x191c16),
            text_secondary: rgb(0x444942),
            text_muted: rgb(0x656b62),
            text_on_accent: rgb(0x1a2210),

            accent: rgb(0x507300),
            action: rgb(0xb8eb52),
            accent_hover: rgb(0xaadd40),
            accent_soft: rgb(0xe6f2ce),
            success: rgb(0x187354),
            warning: rgb(0x965700),
            danger: rgb(0xc2342a),
            danger_soft: rgb(0xfce5df),

            folder_color: rgb(0x65852c),
            bar_track: rgb(0xdfe3db),
        }
    }

    pub fn for_mode(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }

    /// Vibrant, cohesive semantic color per file category.
    pub fn category_color(&self, cat: FileCategory) -> Rgba {
        let palette = if self.is_dark {
            [
                0xb49cff, 0xff98bb, 0xf7ca70, 0x7bc3ff, 0xff9972, 0x67d6b5, 0xc1ec68, 0x98a4b6,
            ]
        } else {
            [
                0x8865db, 0xc45486, 0xbb8120, 0x377bc3, 0xd6693d, 0x278e78, 0x729833, 0x738095,
            ]
        };
        rgb(palette[cat.index()])
    }

    /// Disk utilization health color.
    pub fn usage_color(&self, ratio: f32) -> Rgba {
        if ratio < 0.72 {
            self.success
        } else if ratio < 0.88 {
            self.warning
        } else {
            self.danger
        }
    }

    pub fn treemap_tile_fill(
        &self,
        is_dir: bool,
        is_app: bool,
        cat: FileCategory,
        idx: usize,
    ) -> Hsla {
        if is_dir && !is_app {
            let palette = [0x76d4bc, 0x93bcf6, 0xbce76e, 0xb6a2ea, 0xf9ba86, 0xef93ab];
            rgb(palette[idx % palette.len()]).into()
        } else {
            self.category_color(cat).into()
        }
    }
}

use crate::format::{format_bytes, format_count, format_duration};
use crate::model::category::FileCategory;
use crate::model::filter::{ScanPreset, SizeMode};
use crate::model::volume::{VolumeInfo, VolumeKind};
use crate::ui::app_view::MacTreeSizeView;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, Window, div, img,
    prelude::*, px, relative, svg,
};

impl MacTreeSizeView {
    pub fn render_welcome_view(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let compact = self.workspace_width(window) < 810.;
        let short = window.viewport_size().height < px(695.);
        let pad = if compact { 24. } else { 54. };
        let art_width = if short {
            268.
        } else if compact {
            286.
        } else {
            414.
        };
        div()
            .id("welcome-scroll")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_center()
            .px(px(pad))
            .child(
                div()
                    .w_full()
                    .max_w(px(940.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .pb(px(30.))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .h(px(if short {
                                240.
                            } else if compact {
                                270.
                            } else {
                                352.
                            }))
                            .child(
                                div().absolute().right(px(-pad * 0.42)).child(
                                    img(if t.is_dark {
                                        "drive.png"
                                    } else {
                                        "drive-light.png"
                                    })
                                    .w(px(art_width))
                                    .h(px(art_width * 0.75)),
                                ),
                            )
                            .child(
                                div()
                                    .w(relative(0.51))
                                    .max_w(px(446.))
                                    .when_some(self.volumes.first(), |el, v| {
                                        el.child(self.drive_summary(v, compact || short, cx))
                                    })
                                    .when(self.volumes.is_empty(), |el| {
                                        el.text_xl().child("Choose a folder to scan")
                                    }),
                            ),
                    )
                    .children(self.volumes.iter().enumerate().skip(1).map(|(i, vol)| {
                        let path = vol.mount_point.clone();
                        div()
                            .id(("extra-volume", i))
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .py(px(14.))
                            .px(px(8.))
                            .border_t_1()
                            .border_color(t.border)
                            .hover(|s| s.bg(t.bg_hover))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.start_scan(path.clone(), None, cx)
                                }),
                            )
                            .child(
                                svg()
                                    .path(vol.kind.icon_path())
                                    .size(px(18.))
                                    .text_color(t.accent),
                            )
                            .child(div().flex_1().truncate().child(format!(
                                "{}  ·  {}",
                                vol.name,
                                vol.fs_type.to_uppercase()
                            )))
                            .child(div().text_xs().text_color(t.text_secondary).child(format!(
                                "{} free of {}",
                                format_bytes(vol.available_bytes),
                                format_bytes(vol.total_bytes)
                            )))
                            .child(
                                svg()
                                    .path("icons/arrow-right.svg")
                                    .size(px(16.))
                                    .text_color(t.text_secondary),
                            )
                    }))
                    .child(
                        div()
                            .border_t_1()
                            .border_color(t.border)
                            .pt(px(if short { 12. } else { 26. }))
                            .pb(px(if short { 5. } else { 14. }))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(19.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Smart cleanup"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(t.text_muted)
                                    .child("Review matches before deleting"),
                            ),
                    )
                    .children(ScanPreset::ALL.iter().enumerate().map(|(idx, &preset)| {
                        let color = t.category_color(
                            [
                                FileCategory::Documents,
                                FileCategory::Videos,
                                FileCategory::Archives,
                                FileCategory::Code,
                            ][idx],
                        );
                        let mut tint = color;
                        tint.a = 0.13;
                        div()
                            .id(("hero-preset", idx))
                            .group("preset")
                            .flex()
                            .items_center()
                            .h(px(if short { 50. } else { 66. }))
                            .px(px(12.))
                            .mx(px(-12.))
                            .gap(px(16.))
                            .rounded(px(10.))
                            .hover(|s| s.bg(t.bg_hover))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| this.apply_preset(preset, cx)),
                            )
                            .child(
                                div()
                                    .size(px(if short { 32. } else { 38. }))
                                    .rounded(px(11.))
                                    .bg(tint)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        svg()
                                            .path(preset.icon_path())
                                            .size(px(21.))
                                            .text_color(color),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .gap(px(12.))
                                    .when(idx > 0, |el| {
                                        el.border_t_1().border_color(t.border_subtle)
                                    })
                                    .child(
                                        div()
                                            .w(px(if compact { 134. } else { 176. }))
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(preset.label()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_size(px(if compact { 12. } else { 13. }))
                                            .text_color(t.text_muted)
                                            .child(preset.subtitle()),
                                    )
                                    .child(
                                        svg()
                                            .path("icons/arrow-right.svg")
                                            .size(px(17.))
                                            .text_color(t.text_muted)
                                            .group_hover("preset", |s| s.text_color(t.accent)),
                                    ),
                            )
                    })),
            )
    }

    fn drive_summary(
        &self,
        vol: &VolumeInfo,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.theme;
        let mount = vol.mount_point.clone();
        let kind = match vol.kind {
            VolumeKind::Internal => "Internal drive",
            VolumeKind::External => "External drive",
            VolumeKind::Network => "Network drive",
            VolumeKind::DiskImage => "Disk image",
        };
        let ratio = vol.used_ratio();
        let segments = if compact { 48 } else { 68 };
        div()
            .flex()
            .flex_col()
            .gap(px(if compact { 10. } else { 21. }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .text_size(px(13.))
                            .text_color(t.text_secondary)
                            .child(
                                svg()
                                    .path(vol.kind.icon_path())
                                    .size(px(16.))
                                    .text_color(t.accent),
                            )
                            .child(format!("{kind}  ·  {}", vol.fs_type.to_uppercase())),
                    )
                    .child(
                        div()
                            .text_size(px(if compact { 32. } else { 40. }))
                            .line_height(px(48.))
                            .font_weight(FontWeight::BOLD)
                            .truncate()
                            .child(vol.name.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap(px(5.))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(format_bytes(vol.used_bytes())),
                                    )
                                    .child(
                                        div()
                                            .text_color(t.text_secondary)
                                            .text_size(px(13.))
                                            .child(format!(
                                                "of {} used",
                                                format_bytes(vol.total_bytes)
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.accent)
                                    .child(format!("{:.0}%", ratio * 100.)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(2.))
                            .h(px(18.))
                            .children((0..segments).map(|i| {
                                div().flex_1().rounded(px(1.5)).bg(
                                    if i < (ratio * segments as f32).round() as i32 {
                                        t.action
                                    } else {
                                        t.bar_track
                                    },
                                )
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(12.5))
                            .text_color(t.text_secondary)
                            .child(format!("{} available", format_bytes(vol.available_bytes)))
                            .when(ratio >= 0.88, |el| {
                                el.child(div().text_color(t.warning).child(" ·  Low disk space"))
                            }),
                    ),
            )
            .child(
                div().flex().child(
                    div()
                        .id("scan-drive")
                        .cursor_pointer()
                        .rounded(px(9.))
                        .bg(t.action)
                        .hover(|s| s.bg(t.accent_hover))
                        .active(|s| s.opacity(0.82))
                        .flex()
                        .items_center()
                        .gap(px(9.))
                        .h(px(40.))
                        .px(px(19.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_on_accent)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.start_scan(mount.clone(), None, cx)
                            }),
                        )
                        .child(
                            svg()
                                .path("icons/scan.svg")
                                .size(px(18.))
                                .text_color(t.text_on_accent),
                        )
                        .child("Scan Drive"),
                ),
            )
    }

    pub fn render_initial_scanning_view(&self) -> impl IntoElement {
        let t = self.theme;
        let Some(active) = &self.active_scan else {
            return div().into_any_element();
        };
        let snap = &active.snapshot;
        let total_items = snap.files_scanned + snap.dirs_scanned;
        let bytes = match self.size_mode {
            SizeMode::Disk => snap.bytes_disk,
            SizeMode::Logical => snap.bytes_logical,
        };
        let rate = if snap.elapsed.as_secs_f64() > 0.05 {
            (total_items as f64 / snap.elapsed.as_secs_f64()) as u64
        } else {
            0
        };

        // Smooth sliding progress pulse based on elapsed time
        let phase = ((snap.elapsed.as_millis() % 1400) as f32) / 1400.0;
        let pulse_left = 0.34 * (1. - (phase * std::f32::consts::TAU).cos());

        div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p(px(32.0))
            .child(
                div()
                    .w(px(480.0))
                    .p(px(24.0))
                    .flex()
                    .flex_col()
                    .gap(px(18.0))
                    .child(
                        div().flex().justify_center().child(
                            img(if t.is_dark {
                                "drive.png"
                            } else {
                                "drive-light.png"
                            })
                            .w(px(220.))
                            .h(px(165.)),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.text_primary)
                                    .child("Scanning…"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.accent)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format_duration(snap.elapsed)),
                            ),
                    )
                    // Animated indeterminate sleek progress rail
                    .child(
                        div()
                            .w_full()
                            .h(px(5.0))
                            .rounded(px(3.0))
                            .bg(t.bar_track)
                            .overflow_hidden()
                            .relative()
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left(relative(pulse_left))
                                    .w(relative(0.32))
                                    .rounded(px(3.0))
                                    .bg(t.accent),
                            ),
                    )
                    // Live Telemetry Counters
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .child(scan_stat("Discovered", format_bytes(bytes), t))
                            .child(scan_stat("Items", format_count(total_items), t))
                            .child(scan_stat("Speed", format!("{}/s", format_count(rate)), t)),
                    )
                    // Current Path
                    .child(
                        div()
                            .px(px(10.0))
                            .py(px(7.0))
                            .rounded(px(6.0))
                            .bg(t.bg_card)
                            .text_size(px(11.0))
                            .text_color(t.text_muted)
                            .truncate()
                            .child(snap.current_path.clone()),
                    ),
            )
            .into_any_element()
    }
}

fn scan_stat(label: &'static str, value: String, t: crate::theme::Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(10.5))
                .text_color(t.text_muted)
                .child(label),
        )
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(value),
        )
}

use crate::format::format_bytes;
use crate::model::filter::ScanPreset;
use crate::ui::app_view::MacTreeSizeView;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, div, prelude::*, px,
    relative, svg,
};

impl MacTreeSizeView {
    pub fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let active_root = self.tree.as_ref().map(|tr| tr.root_path.clone());

        div()
            .id("sidebar")
            .w(px(super::SIDEBAR_WIDTH))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(t.bg_sidebar)
            .border_r_1()
            .border_color(t.border)
            .child(
                div()
                    .id("sidebar-scroll")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .px(px(10.0))
                    .py(px(10.0))
                    .gap(px(15.))
                    // 1. VOLUMES
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_shrink_0()
                            .gap(px(4.0))
                            .child(section_header_action(
                                "Volumes",
                                "btn-refresh-volumes",
                                "icons/refresh.svg",
                                cx.listener(|this, _, _, cx| this.refresh_volumes(cx)),
                                t,
                            ))
                            .children(self.volumes.iter().enumerate().map(|(idx, vol)| {
                                let is_active = active_root.as_ref() == Some(&vol.mount_point);
                                let ratio = vol.used_ratio();
                                let bar_color = t.usage_color(ratio);
                                let mount_path = vol.mount_point.clone();

                                div()
                                    .id(("vol-row", idx))
                                    .px(px(8.0))
                                    .py(px(10.))
                                    .rounded(px(8.0))
                                    .bg(if is_active {
                                        t.bg_selected
                                    } else {
                                        t.bg_elevated
                                    })
                                    .border_1()
                                    .border_color(if is_active {
                                        t.accent
                                    } else {
                                        t.border_subtle
                                    })
                                    .hover(|s| {
                                        s.bg(if is_active { t.bg_selected } else { t.bg_hover })
                                    })
                                    .cursor_pointer()
                                    .flex()
                                    .flex_col()
                                    .flex_shrink_0()
                                    .gap(px(5.0))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.start_scan(mount_path.clone(), None, cx);
                                        }),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(6.0))
                                                    .min_w_0()
                                                    .child(
                                                        svg()
                                                            .path(vol.kind.icon_path())
                                                            .size(px(17.))
                                                            .text_color(if is_active {
                                                                t.accent
                                                            } else {
                                                                t.text_secondary
                                                            }),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(t.text_primary)
                                                            .truncate()
                                                            .child(vol.name.clone()),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(11.5))
                                                    .text_color(t.text_muted)
                                                    .child(format!("{:.0}%", ratio * 100.0)),
                                            ),
                                    )
                                    .when(self.tree.is_some(), |el| {
                                        el.child(
                                            div()
                                                .w_full()
                                                .h(px(5.0))
                                                .rounded(px(2.0))
                                                .bg(t.bar_track)
                                                .overflow_hidden()
                                                .child(
                                                    div()
                                                        .h_full()
                                                        .w(relative(ratio))
                                                        .rounded(px(2.0))
                                                        .bg(bar_color),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .text_size(px(11.5))
                                                .text_color(t.text_muted)
                                                .child(format!(
                                                    "{} / {}",
                                                    format_bytes(vol.used_bytes()),
                                                    format_bytes(vol.total_bytes)
                                                ))
                                                .child(format!(
                                                    "{} free",
                                                    format_bytes(vol.available_bytes)
                                                )),
                                        )
                                    })
                            })),
                    )
                    // 2. FAVORITES / LOCATIONS
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_shrink_0()
                            .gap(px(2.0))
                            .child(section_header_action(
                                "Locations",
                                "btn-add-favorite",
                                "icons/plus.svg",
                                cx.listener(|this, _, _, cx| this.prompt_and_add_favorite(cx)),
                                t,
                            ))
                            .children(self.persisted.favorites.iter().enumerate().map(
                                |(idx, fav)| {
                                    let is_active = active_root.as_ref() == Some(&fav.path);
                                    let scan_path = fav.path.clone();
                                    let remove_path = fav.path.clone();
                                    let is_custom = fav.is_custom;

                                    div()
                                        .id(("fav-row", idx))
                                        .group("fav")
                                        .h(px(31.))
                                        .px(px(8.0))
                                        .rounded(px(6.0))
                                        .bg(if is_active {
                                            t.bg_selected
                                        } else {
                                            gpui::rgba(0x00000000)
                                        })
                                        .hover(|s| {
                                            s.bg(if is_active { t.bg_selected } else { t.bg_hover })
                                        })
                                        .cursor_pointer()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(6.0))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, cx| {
                                                this.start_scan(scan_path.clone(), None, cx);
                                            }),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(10.))
                                                .min_w_0()
                                                .child(
                                                    svg()
                                                        .path(fav.icon_path())
                                                        .size(px(17.))
                                                        .text_color(if is_active {
                                                            t.accent
                                                        } else {
                                                            t.text_secondary
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(13.0))
                                                        .font_weight(if is_active {
                                                            FontWeight::SEMIBOLD
                                                        } else {
                                                            FontWeight::NORMAL
                                                        })
                                                        .text_color(if is_active {
                                                            t.text_primary
                                                        } else {
                                                            t.text_secondary
                                                        })
                                                        .truncate()
                                                        .child(fav.name.clone()),
                                                ),
                                        )
                                        .when(is_custom, |el| {
                                            el.child(
                                                div()
                                                    .id(("rm-fav", idx))
                                                    .size(px(16.0))
                                                    .rounded(px(4.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .opacity(0.45)
                                                    .hover(|s| s.opacity(1.0).bg(t.danger_soft))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.persisted
                                                                .remove_favorite(&remove_path);
                                                            cx.notify();
                                                            cx.stop_propagation();
                                                        }),
                                                    )
                                                    .child(
                                                        svg()
                                                            .path("icons/x.svg")
                                                            .size(px(10.0))
                                                            .text_color(t.text_muted),
                                                    ),
                                            )
                                        })
                                },
                            )),
                    )
                    .when(self.tree.is_some(), |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_shrink_0()
                                .gap(px(2.0))
                                .child(section_header_plain("Smart cleanup", t))
                                .children(ScanPreset::ALL.iter().enumerate().map(
                                    |(idx, &preset)| {
                                        let active = self
                                            .filter
                                            .active_filters
                                            .contains(&preset.associated_filter());
                                        div()
                                            .id(("preset-row", idx))
                                            .h(px(31.))
                                            .px(px(8.0))
                                            .rounded(px(6.0))
                                            .bg(if active {
                                                t.bg_selected
                                            } else {
                                                gpui::rgba(0x00000000)
                                            })
                                            .hover(|s| {
                                                s.bg(if active {
                                                    t.bg_selected
                                                } else {
                                                    t.bg_hover
                                                })
                                            })
                                            .cursor_pointer()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(6.0))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.apply_preset(preset, cx);
                                                }),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(10.))
                                                    .child(
                                                        svg()
                                                            .path(preset.icon_path())
                                                            .size(px(16.0))
                                                            .text_color(if active {
                                                                t.accent
                                                            } else {
                                                                t.text_secondary
                                                            }),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(13.0))
                                                            .font_weight(if active {
                                                                FontWeight::SEMIBOLD
                                                            } else {
                                                                FontWeight::NORMAL
                                                            })
                                                            .text_color(if active {
                                                                t.text_primary
                                                            } else {
                                                                t.text_secondary
                                                            })
                                                            .child(preset.label()),
                                                    ),
                                            )
                                    },
                                )),
                        )
                    })
                    // 4. RECENT SCANS
                    .when(!self.persisted.recent_scans.is_empty(), |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_shrink_0()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .px(px(8.0))
                                        .pb(px(2.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_size(px(11.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(t.text_muted)
                                                .child("Recent scans"),
                                        )
                                        .child(
                                            div()
                                                .id("btn-clear-recent")
                                                .text_size(px(11.5))
                                                .text_color(t.text_muted)
                                                .hover(|s| s.text_color(t.text_primary))
                                                .cursor_pointer()
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _, _, cx| {
                                                        this.persisted.clear_recent();
                                                        cx.notify();
                                                    }),
                                                )
                                                .child("Clear"),
                                        ),
                                )
                                .children(
                                    self.persisted.recent_scans.iter().take(6).enumerate().map(
                                        |(idx, rec)| {
                                            let scan_path = rec.path.clone();
                                            div()
                                                .id(("rec-row", idx))
                                                .h(px(28.))
                                                .px(px(8.0))
                                                .rounded(px(6.0))
                                                .hover(|s| s.bg(t.bg_hover))
                                                .cursor_pointer()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(10.))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |this, _, _, cx| {
                                                        this.start_scan(
                                                            scan_path.clone(),
                                                            None,
                                                            cx,
                                                        );
                                                    }),
                                                )
                                                .child(
                                                    svg()
                                                        .path("icons/clock.svg")
                                                        .size(px(12.0))
                                                        .text_color(t.text_muted),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(13.0))
                                                        .text_color(t.text_secondary)
                                                        .truncate()
                                                        .child(rec.name.clone()),
                                                )
                                        },
                                    ),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .mx(px(10.))
                    .py(px(6.))
                    .flex()
                    .flex_col()
                    .border_t_1()
                    .border_color(t.border_subtle)
                    .when(self.tree.is_some() && self.active_scan.is_none(), |el| {
                        el.child(
                            div()
                                .id("close-scan")
                                .flex()
                                .items_center()
                                .px(px(8.))
                                .gap(px(10.))
                                .h(px(31.))
                                .rounded(px(6.))
                                .hover(|s| s.bg(t.bg_hover))
                                .cursor_pointer()
                                .text_size(px(13.))
                                .text_color(t.text_secondary)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| this.close_scan(cx)),
                                )
                                .child(
                                    svg()
                                        .path("icons/x.svg")
                                        .size(px(16.))
                                        .text_color(t.text_secondary),
                                )
                                .child("Close Scan"),
                        )
                    })
                    .child(
                        div()
                            .id("btn-empty-trash")
                            .h(px(31.))
                            .px(px(8.0))
                            .rounded(px(6.0))
                            .hover(|s| s.bg(t.danger_soft).text_color(t.danger))
                            .cursor_pointer()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.))
                            .text_size(px(13.0))
                            .text_color(t.text_muted)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.pending_trash = None;
                                    this.pending_empty_trash = true;
                                    cx.notify();
                                }),
                            )
                            .child(
                                svg()
                                    .path("icons/trash.svg")
                                    .size(px(16.))
                                    .text_color(t.text_muted),
                            )
                            .child("Empty Trash…"),
                    ),
            )
    }
}

fn section_header_plain(title: &'static str, t: crate::theme::Theme) -> impl IntoElement {
    div()
        .px(px(8.0))
        .pb(px(2.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child(title),
        )
}

fn section_header_action(
    title: &'static str,
    id: &'static str,
    icon: &'static str,
    handler: impl Fn(&gpui::MouseDownEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    t: crate::theme::Theme,
) -> impl IntoElement {
    div()
        .px(px(8.0))
        .pb(px(2.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child(title),
        )
        .child(
            div()
                .id(id)
                .tooltip(super::hint(
                    t,
                    if id == "btn-add-favorite" {
                        "Add favorite"
                    } else {
                        "Refresh volumes"
                    },
                ))
                .size(px(20.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(t.bg_hover))
                .on_mouse_down(MouseButton::Left, handler)
                .child(svg().path(icon).size(px(12.0)).text_color(t.text_muted)),
        )
}

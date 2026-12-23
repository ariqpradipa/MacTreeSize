use crate::format::{format_bytes, format_compact_count};
use crate::ui::app_view::MacTreeSizeView;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, WindowControlArea, div,
    prelude::*, px, svg,
};

impl MacTreeSizeView {
    pub fn render_header(&self, window: &gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let can_back = !self.back_stack.is_empty();
        let can_forward = !self.forward_stack.is_empty();
        let can_up = self
            .tree
            .as_ref()
            .zip(self.focus_id)
            .is_some_and(|(tr, fid)| tr.get(fid).parent.is_some());

        let breadcrumbs = self
            .tree
            .as_ref()
            .zip(self.focus_id)
            .map(|(tr, fid)| tr.breadcrumbs(fid))
            .unwrap_or_default();

        let is_scanning = self.active_scan.is_some();
        let scan_summary = self.active_scan.as_ref().map(|s| {
            let items = s.snapshot.files_scanned + s.snapshot.dirs_scanned;
            let bytes = match self.size_mode {
                crate::model::filter::SizeMode::Disk => s.snapshot.bytes_disk,
                crate::model::filter::SizeMode::Logical => s.snapshot.bytes_logical,
            };
            format!(
                "{} items · {}",
                format_compact_count(items),
                format_bytes(bytes)
            )
        });

        div()
            .id("titlebar")
            .window_control_area(WindowControlArea::Drag)
            .h(px(58.0))
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .bg(t.bg_header)
            .border_b_1()
            .border_color(t.border)
            // Left traffic-light zone (matches sidebar width cleanly when sidebar is open)
            .child(
                div()
                    .w(if self.sidebar_open {
                        px(super::SIDEBAR_WIDTH)
                    } else {
                        px(158.0)
                    })
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .when(self.sidebar_open, |el| el.bg(t.bg_sidebar))
                    .pl(px(84.0)) // Space for macOS native traffic lights
                    .pr(px(10.0))
                    .when(self.sidebar_open, |el| {
                        el.border_r_1().border_color(t.border_subtle)
                    })
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .id("btn-sidebar-toggle")
                                    .tooltip(super::hint(t, "Toggle sidebar"))
                                    .size(px(30.))
                                    .rounded(px(6.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(t.bg_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.sidebar_open = !this.sidebar_open;
                                            cx.notify();
                                        }),
                                    )
                                    .child(
                                        svg().path("icons/sidebar.svg").size(px(18.)).text_color(
                                            if self.sidebar_open {
                                                t.text_primary
                                            } else {
                                                t.text_muted
                                            },
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("btn-theme-toggle")
                                    .tooltip(super::hint(t, "Switch appearance   ⌘⇧T"))
                                    .size(px(30.))
                                    .rounded(px(6.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(t.bg_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.toggle_theme(cx);
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path(if self.dark_mode {
                                                "icons/sun.svg"
                                            } else {
                                                "icons/moon.svg"
                                            })
                                            .size(px(16.))
                                            .text_color(t.text_secondary),
                                    ),
                            ),
                    ),
            )
            // Center & Right Workspace Toolbar
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .px(px(18.))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    // Navigation history buttons (Back / Forward / Up)
                    .when(self.tree.is_some(), |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(2.0))
                                .child(nav_icon_button(
                                    "nav-back",
                                    "icons/chevron-left.svg",
                                    can_back,
                                    t,
                                    cx.listener(|this, _, _, cx| this.navigate_back(cx)),
                                ))
                                .child(nav_icon_button(
                                    "nav-fwd",
                                    "icons/chevron-right.svg",
                                    can_forward,
                                    t,
                                    cx.listener(|this, _, _, cx| this.navigate_forward(cx)),
                                ))
                                .child(nav_icon_button(
                                    "nav-up",
                                    "icons/arrow-up.svg",
                                    can_up,
                                    t,
                                    cx.listener(|this, _, _, cx| this.navigate_up(cx)),
                                )),
                        )
                    })
                    // Interactive Breadcrumb Trail
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(2.0))
                            .overflow_hidden()
                            .when(breadcrumbs.is_empty(), |el| {
                                el.gap(px(8.))
                                    .child(gpui::img("mark.png").size(px(36.)))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_size(px(16.))
                                            .child("MacTreeSize"),
                                    )
                                    .when_some(self.active_scan.as_ref(), |el, active| {
                                        el.child(
                                            div()
                                                .truncate()
                                                .text_xs()
                                                .text_color(t.text_muted)
                                                .child(active.target_path.display().to_string()),
                                        )
                                    })
                            })
                            .children(breadcrumbs.iter().enumerate().map(|(idx, (id, name))| {
                                let is_last = idx + 1 == breadcrumbs.len();
                                let target_id = *id;
                                div()
                                    .min_w_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(2.0))
                                    .when(idx > 0, |el| {
                                        el.child(
                                            svg()
                                                .path("icons/chevron-right.svg")
                                                .size(px(12.0))
                                                .text_color(t.text_muted),
                                        )
                                    })
                                    .child(
                                        div()
                                            .id(("crumb", idx))
                                            .min_w_0()
                                            .tooltip(super::hint(t, name.clone()))
                                            .px(px(6.0))
                                            .py(px(3.0))
                                            .rounded(px(5.0))
                                            .text_size(px(13.))
                                            .font_weight(if is_last {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::MEDIUM
                                            })
                                            .text_color(if is_last {
                                                t.text_primary
                                            } else {
                                                t.text_secondary
                                            })
                                            .when(!is_last, |el| {
                                                el.cursor_pointer()
                                                    .hover(|s| {
                                                        s.bg(t.bg_hover).text_color(t.text_primary)
                                                    })
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.focus_directory(
                                                                target_id, true, cx,
                                                            );
                                                        }),
                                                    )
                                            })
                                            .truncate()
                                            .child(name.clone()),
                                    )
                            })),
                    )
                    // Inline Live Search Box
                    .when(self.tree.is_some(), |el| {
                        el.child(self.render_search_box(self.workspace_width(window) < 800., cx))
                    })
                    // Live Scan Telemetry or Rescan / Scan Folder Actions
                    .when(is_scanning, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .when_some(scan_summary, |el, text| {
                                    el.child(
                                        div()
                                            .text_size(px(13.))
                                            .text_color(t.text_secondary)
                                            .child(text),
                                    )
                                })
                                .child(
                                    div()
                                        .id("btn-stop-scan")
                                        .h(px(32.))
                                        .px(px(10.0))
                                        .rounded(px(7.0))
                                        .bg(t.danger_soft)
                                        .border_1()
                                        .border_color(t.danger)
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(5.0))
                                        .cursor_pointer()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(t.danger)
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| this.stop_scan(cx)),
                                        )
                                        .child(
                                            svg()
                                                .path("icons/square.svg")
                                                .size(px(11.0))
                                                .text_color(t.danger),
                                        )
                                        .child("Stop"),
                                ),
                        )
                    })
                    .when(!is_scanning, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .when(self.tree.is_some(), |el| {
                                    el.child(
                                        div()
                                            .id("btn-rescan")
                                            .tooltip(super::hint(t, "Rescan   ⌘R"))
                                            .size(px(32.))
                                            .rounded(px(7.0))
                                            .bg(t.bg_pill)
                                            .border_1()
                                            .border_color(t.border)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(|s| s.bg(t.bg_hover))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| this.rescan(cx)),
                                            )
                                            .child(
                                                svg()
                                                    .path("icons/refresh.svg")
                                                    .size(px(16.))
                                                    .text_color(t.text_secondary),
                                            ),
                                    )
                                })
                                .child(
                                    div()
                                        .id("btn-scan-folder")
                                        .h(px(32.))
                                        .px(px(11.0))
                                        .rounded(px(7.0))
                                        .bg(if self.tree.is_some() {
                                            t.action
                                        } else {
                                            t.bg_elevated
                                        })
                                        .border_1()
                                        .border_color(if self.tree.is_some() {
                                            t.action
                                        } else {
                                            t.border
                                        })
                                        .hover(|s| {
                                            s.bg(if self.tree.is_some() {
                                                t.accent_hover
                                            } else {
                                                t.bg_hover
                                            })
                                        })
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .cursor_pointer()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(if self.tree.is_some() {
                                            t.text_on_accent
                                        } else {
                                            t.text_primary
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.prompt_and_scan_folder(cx);
                                            }),
                                        )
                                        .child(
                                            svg()
                                                .path("icons/folder-plus.svg")
                                                .size(px(16.))
                                                .text_color(if self.tree.is_some() {
                                                    t.text_on_accent
                                                } else {
                                                    t.text_primary
                                                }),
                                        )
                                        .child("Scan Folder")
                                        .when(self.tree.is_none(), |el| {
                                            el.child(
                                                div()
                                                    .pl(px(6.))
                                                    .text_xs()
                                                    .text_color(t.text_muted)
                                                    .child("⌘O"),
                                            )
                                        }),
                                ),
                        )
                    }),
            )
    }

    fn render_search_box(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let query = self.filter.search_query.clone();
        let has_query = !query.is_empty();
        let focused = self.search_focused;

        div()
            .id("search-input")
            .w(px(if compact { 136. } else { 210. }))
            .h(px(32.))
            .px(px(8.0))
            .rounded(px(7.0))
            .bg(t.bg_input)
            .border_1()
            .border_color(if focused { t.border_focus } else { t.border })
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.search_focused = true;
                    cx.notify();
                }),
            )
            .child(
                svg()
                    .path("icons/search.svg")
                    .size(px(16.))
                    .text_color(if focused { t.accent } else { t.text_muted }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_size(px(13.))
                    .text_color(if has_query {
                        t.text_primary
                    } else {
                        t.text_muted
                    })
                    .child(if has_query {
                        if focused { format!("{query}|") } else { query }
                    } else if focused {
                        "|".to_string()
                    } else {
                        "Search files".to_string()
                    }),
            )
            .when(!has_query && !focused, |el| {
                el.child(div().text_xs().text_color(t.text_muted).child("⌘F"))
            })
            .when(has_query, |el| {
                el.child(
                    div()
                        .id("btn-clear-search")
                        .size(px(16.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(t.bg_hover))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.filter.search_query.clear();
                                this.rebuild_derived();
                                cx.notify();
                                cx.stop_propagation();
                            }),
                        )
                        .child(
                            svg()
                                .path("icons/x.svg")
                                .size(px(11.0))
                                .text_color(t.text_muted),
                        ),
                )
            })
    }
}

fn nav_icon_button(
    id: &'static str,
    icon: &'static str,
    enabled: bool,
    t: crate::theme::Theme,
    handler: impl Fn(&gpui::MouseDownEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .tooltip(super::hint(
            t,
            match id {
                "nav-back" => "Back   ⌘[",
                "nav-fwd" => "Forward   ⌘]",
                _ => "Parent folder   ⌘↑",
            },
        ))
        .size(px(30.))
        .rounded(px(6.0))
        .flex()
        .items_center()
        .justify_center()
        .when(enabled, |el| {
            el.cursor_pointer()
                .hover(|s| s.bg(t.bg_hover))
                .on_mouse_down(MouseButton::Left, handler)
        })
        .child(svg().path(icon).size(px(16.)).text_color(if enabled {
            t.text_primary
        } else {
            t.text_muted
        }))
}

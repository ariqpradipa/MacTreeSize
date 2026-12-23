use crate::format::{format_bytes, format_count, format_percentage, format_timestamp};
use crate::model::filter::{SortColumn, SortDirection};
use crate::ui::app_view::MacTreeSizeView;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, div, prelude::*, px,
    relative, svg, uniform_list,
};

impl MacTreeSizeView {
    pub fn render_file_table(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let row_count = self.visible_rows.len();

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .bg(t.bg_base)
            // Table Column Header Bar
            .child(
                div()
                    .h(px(36.0))
                    .w_full()
                    .flex_shrink_0()
                    .px(px(12.0))
                    .bg(t.bg_input)
                    .border_b_1()
                    .border_color(t.border)
                    .flex()
                    .flex_row()
                    .items_center()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_muted)
                    .child(self.sort_header_cell("Name", SortColumn::Name, true, None, cx))
                    .child(
                        div()
                            .w(px(if compact{70.}else{108.}))
                            .flex_shrink_0()
                            .px(px(8.0))
                            .child("Share"),
                    )
                    .child(self.sort_header_cell("Size", SortColumn::Size, false, Some(84.), cx))
                    .when(!compact, |el|el.child(
                        div()
                            .w(px(50.0))
                            .flex_shrink_0()
                            .flex()
                            .justify_end()
                            .pr(px(8.0))
                            .child("%"),
                    ))
            .child(self.sort_header_cell("Items", SortColumn::Items, false, Some(65.0), cx))
                    .child(self.sort_header_cell(
                        "Modified",
                        SortColumn::Modified,
                        false,
                        Some(99.0),
                        cx,
                    ))
                    .child(div().w(px(50.0)).flex_shrink_0()),
            )
            // Virtualized Rows or Empty Filter State
            .when(row_count == 0, |el| {
                el.child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(8.0))
                        .text_color(t.text_muted)
                        .child(
                            svg()
                                .path("icons/search.svg")
                                .size(px(26.0))
                                .text_color(t.text_muted),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_secondary)
                                .child(if self.filter.has_active_constraints() {
                                    "No items match your active filters"
                                } else {
                                    "This folder is empty"
                                }),
                        )
                        .when(self.filter.has_active_constraints(), |el| {
                            el.child(
                                div()
                                    .id("btn-empty-reset")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(t.bg_pill)
                                    .hover(|s| s.bg(t.bg_hover))
                                    .cursor_pointer()
                                    .text_size(px(13.))
                                    .text_color(t.accent)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| this.clear_filters(cx)),
                                    )
                                    .child("Clear Filters"),
                            )
                        }),
                )
            })
            .when(row_count > 0, |el| {
                el.child(
                    uniform_list(
                        "file-tree-list",
                        row_count,
                        cx.processor(move |this, range: std::ops::Range<usize>, _window, cx| {
                            let Some(tree) = &this.tree else {
                                return Vec::new();
                            };
                            let t = this.theme;
                            let size_mode = this.size_mode;

                            range
                                .map(|ix| {
                                    let row = &this.visible_rows[ix];
                                    let node_id = row.node_id;
                                    let node = tree.get(node_id);
                                    let size = node.size(size_mode);
                                    let ratio = if row.scope_size > 0 {
                                        (size as f64 / row.scope_size as f64).clamp(0.0, 1.0) as f32
                                    } else {
                                        0.0
                                    };
                                    let is_selected = this.selected_id == Some(node_id);
                                    let is_hovered = this.hovered_id == Some(node_id);
                                    let indent = px((row.depth as f32 * 14.).min(if compact {54.}else{132.}));
                                    let has_children = row.has_children;
                                    let is_expanded = row.is_expanded;
                                    let rel_parent = row.relative_parent.clone();

                                    let icon_path = if node.is_symlink {
                                        "icons/link.svg"
                                    } else if node.is_app_bundle {
                                        "icons/app-window.svg"
                                    } else if node.is_dir {
                                        if is_expanded {
                                            "icons/folder-open.svg"
                                        } else {
                                            "icons/folder.svg"
                                        }
                                    } else {
                                        node.category.icon_path()
                                    };

                                    let icon_color = if node.is_dir && !node.is_app_bundle {
                                        t.folder_color
                                    } else {
                                        t.category_color(node.category)
                                    };

                                    let bar_color = if node.is_dir && !node.is_app_bundle {
                                        t.accent
                                    } else {
                                        t.category_color(node.category)
                                    };

                                    div()
                                        .id(("tree-row", ix))
                                        .h(px(39.0))
                                        .w_full()
                                        .px(px(12.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .border_b_1()
                                        .border_color(t.border_subtle)
                                        .bg(if is_selected {
                                            t.bg_selected
                                        } else if is_hovered {
                                            t.bg_hover
                                        } else {
                                            gpui::rgba(0x00000000)
                                        })
                                        .hover(|s| {
                                            s.bg(if is_selected {
                                                t.bg_selected
                                            } else {
                                                t.bg_hover
                                            })
                                        })
                                        .cursor_pointer()
                                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                            if *hovered {
                                                if this.hovered_id != Some(node_id) {
                                                    this.hovered_id = Some(node_id);
                                                    cx.notify();
                                                }
                                            } else if this.hovered_id == Some(node_id) {
                                                this.hovered_id = None;
                                                cx.notify();
                                            }
                                        }))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                                                this.search_focused = false;
                                                if event.click_count >= 2 {
                                                    this.activate_node(node_id, cx);
                                                } else {
                                                    this.select_node(node_id, false, cx);
                                                }
                                            }),
                                        )
                                        // Column 1: Name + tree indent + disclosure chevron + icon
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(5.0))
                                                .pl(indent).overflow_hidden()
                                                .pr(px(8.0))
                                                // Expand / collapse disclosure arrow
                                                .child(
                                                    div()
                                                        .id(("chevron", ix))
                                                        .size(px(18.0))
                                                        .flex_shrink_0()
                                                        .rounded(px(4.0))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .when(has_children, |el| {
                                                            el.hover(|s| s.bg(t.bg_pill))
                                                                .on_mouse_down(
                                                                    MouseButton::Left,
                                                                    cx.listener(
                                                                        move |this, _, _, cx| {
                                                                            this.toggle_expand(
                                                                                node_id, cx,
                                                                            );
                                                                            cx.stop_propagation();
                                                                        },
                                                                    ),
                                                                )
                                                                .child(
                                                                    svg()
                                                                        .path(if is_expanded {
                                                                            "icons/chevron-down.svg"
                                                                        } else {
                                                                            "icons/chevron-right.svg"
                                                                        })
                                                                        .size(px(12.0))
                                                                        .text_color(t.text_muted),
                                                                )
                                                        }),
                                                )
                                                .child(
                                                    svg()
                                                        .path(icon_path)
                                                        .size(px(17.))
                                                        .flex_shrink_0()
                                                        .text_color(icon_color),
                                                )
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_row()
                                                        .items_baseline()
                                                        .gap(px(6.0))
                                                        .overflow_hidden()
                                                        .child(
                                                            div()
                                                                .text_size(px(13.))
                                                                .font_weight(if node.is_dir {
                                                                    FontWeight::MEDIUM
                                                                } else {
                                                                    FontWeight::NORMAL
                                                                })
                                                                .text_color(if node.is_hidden {
                                                                    t.text_secondary
                                                                } else {
                                                                    t.text_primary
                                                                })
                                                                .truncate()
                                                                .child(node.name.clone()),
                                                        )
                                                        .when_some(rel_parent, |el, rel| {
                                                            el.child(
                                                                div()
                                                                    .text_size(px(10.5))
                                                                    .text_color(t.text_muted)
                                                                    .truncate()
                                                                    .child(rel),
                                                            )
                                                        }),
                                                ),
                                        )
                                        // Column 2: Proportional Inline Share Bar
                                        .child(
                                            div()
                                                .w(px(if compact{70.}else{108.}))
                                                .flex_shrink_0()
                                                .px(px(8.0))
                                                .flex()
                                                .flex_col().gap(px(3.)).justify_center()
                                                .when(compact,|el|el.child(div().text_size(px(11.)).text_color(t.text_secondary).child(format_percentage(size,row.scope_size))))
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .h(px(if compact {3.}else{6.}))
                                                        .rounded(px(3.0))
                                                        .bg(t.bar_track)
                                                        .overflow_hidden()
                                                        .child(
                                                            div()
                                                                .h_full()
                                                                .w(relative(ratio.max(if size > 0 {
                                                                    0.015
                                                                } else {
                                                                    0.0
                                                                })))
                                                                .rounded(px(3.0))
                                                                .bg(bar_color),
                                                        ),
                                                ),
                                        )
                                        // Column 3: Size
                                        .child(
                                            div()
                                                .w(px(84.))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .pr(px(8.0))
                                                .text_size(px(13.))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(t.text_primary)
                                                .child(format_bytes(size)),
                                        )
                                        // Column 4: Percentage
                                        .when(!compact,|el|el.child(
                                            div()
                                                .w(px(50.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .pr(px(8.0))
                                                .text_size(px(11.5))
                                                .text_color(t.text_muted)
                                                .child(format_percentage(size, row.scope_size)),
                                        ))
// Column 5: Item Count
                                        .child(
                                            div()
                                                .w(px(65.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .pr(px(8.0))
                                                .text_size(px(11.5))
                                                .text_color(t.text_muted)
                                                .child(if node.is_dir {
                                                    format_count(node.total_items())
                                                } else {
                                                    "—".to_string()
                                                }),
                                        )
                                        // Column 6: Modified Date
                                        .child(
                                            div()
                                                .w(px(99.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .justify_end()
                                                .pr(px(8.0))
                                                .text_size(px(11.5))
                                                .text_color(t.text_muted)
                                                .child(format_timestamp(node.modified_secs)),
                                        )
                                        // Column 7: Quick Row Actions (Reveal + Trash)
                                        .child(
                                            div()
                                                .w(px(50.0))
                                                .flex_shrink_0()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_end()
                                                .gap(px(4.0))
                                                .when(is_selected || is_hovered, |el| {
                                                    el.child(
                                                        div()
                                                            .id(("row-reveal", ix))
                                                            .size(px(22.0))
                                                            .rounded(px(5.0))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .hover(|s| s.bg(t.bg_pill))
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(
                                                                    move |this, _, _, cx| {
                                                                        this.reveal_node(
                                                                            node_id, cx,
                                                                        );
                                                                        cx.stop_propagation();
                                                                    },
                                                                ),
                                                            )
                                                            .child(
                                                                svg()
                                                                    .path(
                                                                        "icons/external-link.svg",
                                                                    )
                                                                    .size(px(12.0))
                                                                    .text_color(t.text_secondary),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .id(("row-trash", ix))
                                                            .size(px(22.0))
                                                            .rounded(px(5.0))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .hover(|s| s.bg(t.danger_soft))
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(
                                                                    move |this, _, _, cx| {
                                                                        this.request_trash(
                                                                            node_id, cx,
                                                                        );
                                                                        cx.stop_propagation();
                                                                    },
                                                                ),
                                                            )
                                                            .child(
                                                                svg()
                                                                    .path("icons/trash.svg")
                                                                    .size(px(12.0))
                                                                    .text_color(t.danger),
                                                            ),
                                                    )
                                                }),
                                        )
                                })
                                .collect()
                        }),
                    )
                    .track_scroll(&self.list_scroll_handle)
                    .flex_1()
                    .w_full(),
                )
            })
    }

    fn sort_header_cell(
        &self,
        label: &'static str,
        col: SortColumn,
        flex_grow: bool,
        fixed_width: Option<f32>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.theme;
        let active = self.sort_col == col;
        let icon = if self.sort_dir == SortDirection::Ascending {
            "icons/chevron-up.svg"
        } else {
            "icons/chevron-down.svg"
        };

        div()
            .id(label)
            .when(flex_grow, |el| el.flex_1().min_w_0())
            .when_some(fixed_width, |el, w| {
                el.w(px(w)).flex_shrink_0().justify_end().pr(px(8.0))
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .cursor_pointer()
            .hover(|s| s.text_color(t.text_primary))
            .text_color(if active { t.text_primary } else { t.text_muted })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| this.set_sort(col, cx)),
            )
            .child(label)
            .when(active, |el| {
                el.child(svg().path(icon).size(px(11.5)).text_color(t.accent))
            })
    }
}

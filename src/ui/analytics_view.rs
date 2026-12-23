use crate::format::{format_bytes, format_count, format_duration, format_percentage};
use crate::model::filter::SizeMode;
use crate::ui::app_view::{MacTreeSizeView, ViewMode};
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, div, prelude::*, px,
    relative, svg,
};

impl MacTreeSizeView {
    pub fn render_analytics_view(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let Some(tree) = &self.tree else {
            return div().into_any_element();
        };
        let focus_id = self.focus_id.unwrap_or(tree.root_id);

        let total_cat_bytes: u64 = self
            .category_stats
            .iter()
            .map(|c| match self.size_mode {
                SizeMode::Disk => c.disk_size,
                SizeMode::Logical => c.logical_size,
            })
            .sum();

        let peak = self
            .largest_files
            .first()
            .map(|id| tree.get(*id).size(self.size_mode))
            .unwrap_or(0)
            .max(1);
        let highlighted = self
            .hovered_id
            .or(self.selected_id)
            .filter(|id| self.largest_files.contains(id));
        let categories = div()
            .flex()
            .flex_col()
            .when(!compact, |el| el.w(px(330.)).flex_shrink_0())
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .pb(px(8.))
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Storage by category"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(t.text_muted)
                            .child("Click to filter"),
                    ),
            )
            .when(self.category_stats.is_empty(), |el| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child("No file data in this folder"),
                )
            })
            .children(
                self.category_stats
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, stat)| {
                        let cat = stat.category?;
                        let bytes = match self.size_mode {
                            SizeMode::Disk => stat.disk_size,
                            SizeMode::Logical => stat.logical_size,
                        };
                        let ratio = if total_cat_bytes > 0 {
                            (bytes as f64 / total_cat_bytes as f64).clamp(0.0, 1.0) as f32
                        } else {
                            0.0
                        };
                        let color = t.category_color(cat);
                        Some(
                            div()
                                .id(("an-cat", idx))
                                .p(px(8.0))
                                .rounded(px(7.0))
                                .hover(|s| s.bg(t.bg_hover))
                                .cursor_pointer()
                                .flex()
                                .flex_col()
                                .gap(px(5.0))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.filter.clear_all();
                                        this.filter.selected_categories.insert(cat);
                                        this.rebuild_derived();
                                        this.set_view_mode(ViewMode::List, cx);
                                    }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(7.0))
                                                .child(
                                                    svg()
                                                        .path(cat.icon_path())
                                                        .size(px(16.))
                                                        .text_color(color),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(t.text_primary)
                                                        .child(cat.label()),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.5))
                                                        .text_color(t.text_muted)
                                                        .child(format!(
                                                            "{} files",
                                                            format_count(stat.file_count)
                                                        )),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_baseline()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(t.text_primary)
                                                        .child(format_bytes(bytes)),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.5))
                                                        .text_color(t.text_muted)
                                                        .child(format_percentage(
                                                            bytes,
                                                            total_cat_bytes,
                                                        )),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(5.0))
                                        .rounded(px(3.0))
                                        .bg(t.bar_track)
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .h_full()
                                                .w(relative(ratio.max(0.01)))
                                                .rounded(px(3.0))
                                                .bg(color),
                                        ),
                                ),
                        )
                    }),
            );
        let largest = div()
            .flex()
            .flex_col()
            .min_w_0()
            .when(!compact, |el| el.flex_1())
            .gap(px(5.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(8.))
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Largest files & apps"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(t.text_muted)
                            .child(format!("Top {}", self.largest_files.len())),
                    ),
            )
            .when(!self.largest_files.is_empty(), |el| {
                el.child(
                    div()
                        .flex()
                        .gap(px(3.))
                        .h(px(80.))
                        .items_end()
                        .border_b_1()
                        .border_color(t.border)
                        .children(self.largest_files.iter().enumerate().map(|(idx, &id)| {
                            let node = tree.get(id);
                            let ratio = node.size(self.size_mode) as f32 / peak as f32;
                            div()
                                .id(("size-rank", idx))
                                .h_full()
                                .flex_1()
                                .max_w(px(26.))
                                .flex()
                                .items_end()
                                .cursor_pointer()
                                .hover(|s| s.bg(t.bg_hover))
                                .on_hover(cx.listener(move |this, hover: &bool, _, cx| {
                                    if *hover {
                                        this.hovered_id = Some(id)
                                    } else if this.hovered_id == Some(id) {
                                        this.hovered_id = None
                                    }
                                    cx.notify()
                                }))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.select_node(id, false, cx)
                                    }),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(relative(ratio))
                                        .min_h(px(2.))
                                        .rounded_t(px(2.))
                                        .bg(if Some(id) == highlighted {
                                            t.text_primary
                                        } else {
                                            t.category_color(node.category)
                                        }),
                                )
                        })),
                )
                .child(
                    div()
                        .h(px(26.))
                        .text_xs()
                        .text_color(t.text_secondary)
                        .truncate()
                        .child(if let Some(id) = highlighted {
                            let node = tree.get(id);
                            format!(
                                "{}   ·   {}",
                                format_bytes(node.size(self.size_mode)),
                                node.name
                            )
                        } else {
                            "File size by rank".into()
                        }),
                )
            })
            .when(self.largest_files.is_empty(), |el| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child("No files in this folder"),
                )
            })
            .children(self.largest_files.iter().enumerate().map(|(idx, &nid)| {
                let node = tree.get(nid);
                let sz = node.size(self.size_mode);
                let rel = tree
                    .relative_parent_label(focus_id, nid)
                    .unwrap_or_default();
                let color = t.category_color(node.category);

                div()
                    .id(("top-file", idx))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(7.0))
                    .bg(if highlighted == Some(nid) {
                        t.bg_selected
                    } else {
                        gpui::rgba(0x00000000)
                    })
                    .hover(|s| s.bg(t.bg_hover))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            this.select_node(nid, false, cx);
                        }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w(px(20.0))
                                    .text_size(px(11.5))
                                    .text_color(t.text_muted)
                                    .child(format!("#{}", idx + 1)),
                            )
                            .child(
                                svg()
                                    .path(node.category.icon_path())
                                    .size(px(16.))
                                    .flex_shrink_0()
                                    .text_color(color),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(t.text_primary)
                                            .truncate()
                                            .child(node.name.clone()),
                                    )
                                    .when(!rel.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .text_size(px(11.5))
                                                .text_color(t.text_muted)
                                                .truncate()
                                                .child(rel),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.text_primary)
                                    .child(format_bytes(sz)),
                            )
                            .child(
                                div()
                                    .id(("tf-rev", idx))
                                    .size(px(22.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|s| s.bg(t.bg_pill))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.reveal_node(nid, cx);
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path("icons/external-link.svg")
                                            .size(px(12.0))
                                            .text_color(t.text_secondary),
                                    ),
                            )
                            .child(
                                div()
                                    .id(("tf-tr", idx))
                                    .size(px(22.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|s| s.bg(t.danger_soft))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.request_trash(nid, cx);
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path("icons/trash.svg")
                                            .size(px(12.0))
                                            .text_color(t.danger),
                                    ),
                            ),
                    )
            }));
        div()
            .id("analytics-scroll")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .px(px(22.))
                    .py(px(18.))
                    .gap(px(20.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(px(12.))
                            .text_color(t.text_secondary)
                            .child(format!(
                                "Scanned in {}",
                                format_duration(tree.scan_duration)
                            ))
                            .child(format!(
                                "{} skipped   ·   {} hard links deduplicated",
                                format_count(tree.skipped_entries),
                                format_count(tree.deduplicated_hardlinks)
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(26.))
                            .when(compact, |el| el.flex_col())
                            .child(categories)
                            .child(largest),
                    ),
            )
            .into_any_element()
    }
}

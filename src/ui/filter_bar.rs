use crate::format::{format_bytes, format_count};
use crate::model::filter::{SizeMode, SmartFilter};
use crate::ui::app_view::{MacTreeSizeView, ViewMode};
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, Window, div, prelude::*,
    px, relative, svg,
};

impl MacTreeSizeView {
    pub fn render_filter_bar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let Some(tree) = &self.tree else {
            return div().into_any_element();
        };
        let node = tree.get(self.focus_id.unwrap_or(tree.root_id));
        let categories: Vec<_> = self
            .category_stats
            .iter()
            .filter_map(|stat| {
                Some((
                    stat.category?,
                    match self.size_mode {
                        SizeMode::Disk => stat.disk_size,
                        SizeMode::Logical => stat.logical_size,
                    },
                ))
            })
            .collect();
        let total: u64 = categories.iter().map(|(_, bytes)| *bytes).sum();
        let width = self.workspace_width(window);
        let compact = width < 800.;
        let has_filters = self.filter.has_active_constraints();
        let show_values = (categories.len() as f32 * 136.) < width - 275.;
        let active_count = self.filter.active_filters.len() + self.filter.show_hidden as usize;
        let tools = |name: &'static str, icon: &'static str, label: String, active: bool| {
            div()
                .id(name)
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(9.))
                .h(px(29.))
                .rounded(px(7.))
                .text_size(px(12.))
                .text_color(if active { t.accent } else { t.text_secondary })
                .when(active, |el| el.bg(t.accent_soft))
                .hover(|s| s.bg(t.bg_hover))
                .cursor_pointer()
                .child(svg().path(icon).size(px(15.)).text_color(if active {
                    t.accent
                } else {
                    t.text_secondary
                }))
                .child(label)
        };
        div()
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(28.))
                    .px(px(22.))
                    .pt(px(18.))
                    .pb(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_size(px(28.))
                                    .line_height(px(34.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format_bytes(node.size(self.size_mode))),
                            )
                            .child(div().text_xs().text_color(t.text_secondary).child(format!(
                                "{} files  ·  {} folders",
                                format_count(node.file_count),
                                format_count(node.dir_count)
                            ))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .rounded(px(5.))
                                    .h(px(12.))
                                    .bg(t.bar_track)
                                    .overflow_hidden()
                                    .children(
                                        categories
                                            .iter()
                                            .enumerate()
                                            .filter(|(_, (_, bytes))| *bytes > 0)
                                            .map(|(idx, &(cat, bytes))| {
                                                let active =
                                                    self.filter.selected_categories.contains(&cat);
                                                div()
                                                    .id(("cat-seg", idx))
                                                    .tooltip(super::hint(
                                                        t,
                                                        format!(
                                                            "{}   {}",
                                                            cat.label(),
                                                            format_bytes(bytes)
                                                        ),
                                                    ))
                                                    .when(idx == 0, |el| el.rounded_l(px(4.)))
                                                    .when(idx + 1 == categories.len(), |el| {
                                                        el.rounded_r(px(4.))
                                                    })
                                                    .w(relative(bytes as f32 / total as f32))
                                                    .h_full()
                                                    .bg(t.category_color(cat))
                                                    .cursor_pointer()
                                                    .hover(|s| s.opacity(0.75))
                                                    .when(
                                                        !self.filter.selected_categories.is_empty()
                                                            && !active,
                                                        |el| el.opacity(0.25),
                                                    )
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.toggle_category(cat, cx)
                                                        }),
                                                    )
                                            }),
                                    ),
                            )
                            .child(div().flex().flex_wrap().mx(px(-5.)).gap_x(px(4.)).children(
                                categories.iter().enumerate().map(|(idx, &(cat, bytes))| {
                                    let active = self.filter.selected_categories.contains(&cat);
                                    div()
                                        .id(("cat-chip", idx))
                                        .tooltip(super::hint(
                                            t,
                                            format!("{}   {}", cat.label(), format_bytes(bytes)),
                                        ))
                                        .flex()
                                        .items_center()
                                        .gap(px(5.))
                                        .px(px(5.))
                                        .h(px(22.))
                                        .rounded(px(5.))
                                        .text_size(px(11.5))
                                        .text_color(t.text_secondary)
                                        .when(active, |el| {
                                            el.bg(t.bg_selected).text_color(t.text_primary)
                                        })
                                        .hover(|s| s.bg(t.bg_hover))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, cx| {
                                                this.toggle_category(cat, cx)
                                            }),
                                        )
                                        .child(
                                            div()
                                                .size(px(8.))
                                                .rounded(px(4.))
                                                .bg(t.category_color(cat)),
                                        )
                                        .child(cat.label())
                                        .when(show_values, |el| {
                                            el.child(
                                                div()
                                                    .text_color(t.text_muted)
                                                    .child(format_bytes(bytes)),
                                            )
                                        })
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .px(px(14.))
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .gap(px(if compact { 0. } else { 6. }))
                            .children(ViewMode::ALL.iter().enumerate().map(|(idx, &mode)| {
                                let active = self.view_mode == mode;
                                let color = if active { t.accent } else { t.text_secondary };
                                div()
                                    .id(("view-mode", idx))
                                    .tooltip(super::hint(
                                        t,
                                        format!("{}   ⌘{}", mode.label(), idx + 1),
                                    ))
                                    .flex()
                                    .items_center()
                                    .h(px(43.))
                                    .gap(px(6.))
                                    .px(px(if compact { 8. } else { 12. }))
                                    .border_b_2()
                                    .border_color(if active { t.accent } else { t.bg_base })
                                    .text_color(color)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_size(px(12.5))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(t.bg_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.set_view_mode(mode, cx)
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path(mode.icon_path())
                                            .size(px(16.))
                                            .text_color(color),
                                    )
                                    .when(!compact || active, |el| el.child(mode.label()))
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(3.))
                            .when(has_filters, |el| {
                                el.child(
                                    tools("reset", "icons/x.svg", "Reset".into(), true)
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| this.clear_filters(cx)),
                                        ),
                                )
                            })
                            .child(
                                tools(
                                    "filters",
                                    "icons/filter.svg",
                                    if active_count > 0 {
                                        format!("Filters ({active_count})")
                                    } else {
                                        "Filters".into()
                                    },
                                    self.filters_open || active_count > 0,
                                )
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.filters_open = !this.filters_open;
                                        cx.notify()
                                    }),
                                ),
                            )
                            .child(
                                tools(
                                    "size-mode",
                                    "icons/hard-drive.svg",
                                    format!("{} size", self.size_mode.label()),
                                    false,
                                )
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| this.toggle_size_mode(cx)),
                                ),
                            )
                            .child(
                                tools("export", "icons/share.svg", "CSV".into(), false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| this.export_csv(cx)),
                                    ),
                            ),
                    ),
            )
            .when(self.filters_open, |el| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .px(px(16.))
                        .py(px(8.))
                        .gap(px(6.))
                        .border_t_1()
                        .border_color(t.border_subtle)
                        .children(
                            SmartFilter::PILLS
                                .iter()
                                .copied()
                                .map(Some)
                                .chain([None])
                                .enumerate()
                                .map(|(idx, sf)| {
                                    let active = sf.map_or(self.filter.show_hidden, |f| {
                                        self.filter.active_filters.contains(&f)
                                    });
                                    div()
                                        .id(("quick-filter", idx))
                                        .flex()
                                        .items_center()
                                        .px(px(9.))
                                        .h(px(26.))
                                        .rounded(px(6.))
                                        .cursor_pointer()
                                        .bg(if active { t.bg_pill_active } else { t.bg_pill })
                                        .hover(|s| s.bg(t.bg_hover))
                                        .text_size(px(12.))
                                        .text_color(if active {
                                            t.accent
                                        } else {
                                            t.text_secondary
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, cx| match sf {
                                                Some(f) => this.toggle_smart_filter(f, cx),
                                                None => this.toggle_hidden(cx),
                                            }),
                                        )
                                        .child(sf.map_or("Show hidden", SmartFilter::label))
                                }),
                        ),
                )
            })
            .into_any_element()
    }
}

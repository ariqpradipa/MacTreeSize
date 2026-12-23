use crate::format::{format_bytes, format_count, format_duration};
use crate::ui::app_view::{MacTreeSizeView, ToastKind};
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, div, prelude::*, px, svg,
};

impl MacTreeSizeView {
    pub fn render_status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;

        // 1. Inline Trash / Empty Trash Confirmation Banner (takes priority cleanly, zero modal jank!)
        if let Some(trash_id) = self.pending_trash
            && let Some(tree) = &self.tree
        {
            let node = tree.get(trash_id);
            let name = node.name.clone();
            let size_str = format_bytes(node.size(self.size_mode));
            return div()
                .h(px(38.0))
                .w_full()
                .flex_shrink_0()
                .px(px(14.0))
                .bg(t.danger_soft)
                .border_t_1()
                .border_color(t.danger)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .min_w_0()
                        .child(
                            svg()
                                .path("icons/trash.svg")
                                .size(px(14.0))
                                .text_color(t.danger),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .truncate()
                                .child(format!("Move \"{name}\" ({size_str}) to Trash?")),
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
                                .id("btn-cancel-trash")
                                .h(px(24.0))
                                .px(px(10.0))
                                .rounded(px(5.0))
                                .bg(t.bg_elevated)
                                .border_1()
                                .border_color(t.border)
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .text_xs()
                                .text_color(t.text_secondary)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.pending_trash = None;
                                        cx.notify();
                                    }),
                                )
                                .child("Cancel"),
                        )
                        .child(
                            div()
                                .id("btn-confirm-trash")
                                .h(px(24.0))
                                .px(px(10.0))
                                .rounded(px(5.0))
                                .bg(t.danger)
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if t.is_dark {
                                    t.text_on_accent
                                } else {
                                    gpui::rgb(0xffffff)
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| this.confirm_trash(cx)),
                                )
                                .child("Move to Trash"),
                        ),
                )
                .into_any_element();
        }

        if self.pending_empty_trash {
            return div()
                .h(px(38.0))
                .w_full()
                .flex_shrink_0()
                .px(px(14.0))
                .bg(t.danger_soft)
                .border_t_1()
                .border_color(t.danger)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            svg()
                                .path("icons/alert.svg")
                                .size(px(14.0))
                                .text_color(t.danger),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .child("Permanently empty macOS Trash? This cannot be undone."),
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
                                .id("btn-cancel-empty")
                                .h(px(24.0))
                                .px(px(10.0))
                                .rounded(px(5.0))
                                .bg(t.bg_elevated)
                                .border_1()
                                .border_color(t.border)
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .text_xs()
                                .text_color(t.text_secondary)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.pending_empty_trash = false;
                                        cx.notify();
                                    }),
                                )
                                .child("Cancel"),
                        )
                        .child(
                            div()
                                .id("btn-confirm-empty")
                                .h(px(24.0))
                                .px(px(10.0))
                                .rounded(px(5.0))
                                .bg(t.danger)
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if t.is_dark {
                                    t.text_on_accent
                                } else {
                                    gpui::rgb(0xffffff)
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| this.confirm_empty_trash(cx)),
                                )
                                .child("Empty Trash"),
                        ),
                )
                .into_any_element();
        }

        // 2. Normal Contextual Inspector / Selection Action Bar + Toast Notification
        let selected_info = self.tree.as_ref().and_then(|tree| {
            let id = self.selected_id?;
            let node = tree.get(id);
            if node.deleted {
                return None;
            }
            let path = tree.full_path(id).to_string_lossy().into_owned();
            Some((id, path, node.disk_size, node.logical_size, node.is_dir))
        });

        let footer_summary = self.tree.as_ref().map(|tree| {
            format!(
                "{} shown · scanned in {}",
                format_count(self.visible_rows.len() as u64),
                format_duration(tree.scan_duration)
            )
        });

        div()
            .h(px(34.0))
            .w_full()
            .flex_shrink_0()
            .px(px(14.0))
            .bg(t.bg_header)
            .border_t_1()
            .border_color(t.border)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            // Left: Toast OR selected path inspector
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .overflow_hidden()
                    .when_some(self.toast.clone(), |el, toast| {
                        let color = match toast.kind {
                            ToastKind::Success => t.success,
                            ToastKind::Error => t.danger,
                            ToastKind::Info => t.accent,
                        };
                        el.child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .child(div().size(px(7.0)).rounded(px(4.0)).bg(color))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(if toast.kind == ToastKind::Error {
                                            t.danger
                                        } else {
                                            t.text_primary
                                        })
                                        .truncate()
                                        .child(toast.text),
                                ),
                        )
                    })
                    .when(self.toast.is_none(), |el| {
                        if let Some((_, path, disk, logical, _)) = &selected_info {
                            el.child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(t.text_secondary)
                                            .truncate()
                                            .child(path.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .text_size(px(10.5))
                                            .text_color(t.text_muted)
                                            .child(format!(
                                                "Disk {} · Logical {}",
                                                format_bytes(*disk),
                                                format_bytes(*logical)
                                            )),
                                    ),
                            )
                        } else {
                            el.child(
                                div().text_size(px(11.0)).text_color(t.text_muted).child(
                                    footer_summary
                                        .clone()
                                        .unwrap_or_else(|| "Ready".to_string()),
                                ),
                            )
                        }
                    }),
            )
            // Right: 1-click actions for selected node
            .when_some(selected_info, |el, (id, _, _, _, _)| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(status_action_btn(
                            "st-reveal",
                            "icons/external-link.svg",
                            "Finder",
                            false,
                            t,
                            cx.listener(move |this, _, _, cx| this.reveal_node(id, cx)),
                        ))
                        .child(status_action_btn(
                            "st-ql",
                            "icons/eye.svg",
                            "Quick Look",
                            false,
                            t,
                            cx.listener(move |this, _, _, cx| this.quick_look_node(id, cx)),
                        ))
                        .child(status_action_btn(
                            "st-copy",
                            "icons/copy.svg",
                            "Copy Path",
                            false,
                            t,
                            cx.listener(move |this, _, _, cx| this.copy_node_path(id, cx)),
                        ))
                        .child(status_action_btn(
                            "st-trash",
                            "icons/trash.svg",
                            "Trash",
                            true,
                            t,
                            cx.listener(move |this, _, _, cx| this.request_trash(id, cx)),
                        )),
                )
            })
            .into_any_element()
    }
}

fn status_action_btn(
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    danger: bool,
    t: crate::theme::Theme,
    handler: impl Fn(&gpui::MouseDownEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(22.0))
        .px(px(7.0))
        .rounded(px(5.0))
        .hover(move |s| {
            if danger {
                s.bg(t.danger_soft)
            } else {
                s.bg(t.bg_hover)
            }
        })
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .text_size(px(11.0))
        .text_color(if danger { t.danger } else { t.text_secondary })
        .on_mouse_down(MouseButton::Left, handler)
        .child(svg().path(icon).size(px(11.5)).text_color(if danger {
            t.danger
        } else {
            t.text_secondary
        }))
        .child(label)
}

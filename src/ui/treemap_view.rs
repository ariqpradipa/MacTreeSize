use crate::format::{format_bytes, format_count, format_percentage};
use crate::model::category::FileCategory;
use crate::model::filter::{SortColumn, SortDirection};
use crate::model::tree::NodeId;
use crate::treemap::{TreemapTile, hit_test, layout_squarified};
use crate::ui::app_view::MacTreeSizeView;
use gpui::{
    BorderStyle, Bounds, ContentMask, Context, Font, FontFeatures, FontStyle, FontWeight, Hsla,
    IntoElement, MouseButton, PaintQuad, ParentElement, SharedString, Styled, TextAlign, TextRun,
    Window, canvas, div, point, prelude::*, px, rgba, size, svg,
};

#[derive(Clone)]
struct SubTileMeta {
    name: String,
    is_dir: bool,
    is_app: bool,
    category: FileCategory,
    size: u64,
}

#[derive(Clone)]
struct TileRenderMeta {
    id: NodeId,
    name: String,
    is_dir: bool,
    is_app: bool,
    category: FileCategory,
    size: u64,
    items: u64,
    /// Top direct children for sleek nested visual preview inside large folder tiles.
    children: Vec<(NodeId, SubTileMeta)>,
}

impl MacTreeSizeView {
    pub fn render_treemap_panel(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.theme;
        let Some(tree) = &self.tree else {
            return div().into_any_element();
        };
        let focus_id = self.focus_id.unwrap_or(tree.root_id);
        let focus_node = tree.get(focus_id);
        let focus_size = focus_node.size(self.size_mode);
        let can_zoom_out = focus_node.parent.is_some();

        let make_meta = |id: NodeId| {
            let n = tree.get(id);
            let children = if n.is_dir && !n.is_app_bundle {
                tree.sorted_children(
                    id,
                    SortColumn::Size,
                    SortDirection::Descending,
                    self.size_mode,
                    self.filter.show_hidden,
                )
                .into_iter()
                .take(36)
                .map(|gc| {
                    let gn = tree.get(gc);
                    (
                        gc,
                        SubTileMeta {
                            name: gn.name.clone(),
                            is_dir: gn.is_dir,
                            is_app: gn.is_app_bundle,
                            category: gn.category,
                            size: gn.size(self.size_mode),
                        },
                    )
                })
                .collect()
            } else {
                Vec::new()
            };
            TileRenderMeta {
                id,
                name: n.name.clone(),
                is_dir: n.is_dir,
                is_app: n.is_app_bundle,
                category: n.category,
                size: n.size(self.size_mode),
                items: n.total_items(),
                children,
            }
        };

        let tile_sources: Vec<TileRenderMeta> = if self.filter.has_active_constraints() {
            self.visible_rows
                .iter()
                .take(180)
                .map(|r| make_meta(r.node_id))
                .collect()
        } else {
            tree.sorted_children(
                focus_id,
                SortColumn::Size,
                SortDirection::Descending,
                self.size_mode,
                self.filter.show_hidden,
            )
            .into_iter()
            .take(220)
            .map(make_meta)
            .collect()
        };

        if !tile_sources.iter().any(|tile| tile.size > 0) {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(t.text_muted)
                .text_size(px(13.))
                .child(if self.filter.has_active_constraints() {
                    "No matching data to map"
                } else {
                    "No storage to map"
                })
                .into_any_element();
        }

        // Info readout for hovered or selected tile in the treemap header
        let inspect_id = self.hovered_id.or(self.selected_id);
        let inspect_readout = inspect_id.and_then(|id| {
            let n = tree.get(id);
            if n.deleted {
                return None;
            }
            let sz = n.size(self.size_mode);
            let pct = format_percentage(sz, focus_size);
            let extra = if n.is_dir {
                format!(" · {} items", format_count(n.total_items()))
            } else {
                format!(" · {}", n.category.label())
            };
            Some((
                n.name.clone(),
                format!("{} ({pct}){extra}", format_bytes(sz)),
            ))
        });

        let tiles_store = self.treemap_tiles.clone();
        let origin_store = self.treemap_origin.clone();
        let hovered_id = self.hovered_id;
        let selected_id = self.selected_id;

        let move_tiles = self.treemap_tiles.clone();
        let move_origin = self.treemap_origin.clone();
        let click_tiles = self.treemap_tiles.clone();
        let click_origin = self.treemap_origin.clone();

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .bg(t.bg_sidebar)
            .child(
                div()
                    .flex()
                    .h(px(36.))
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(12.))
                    .px(px(14.))
                    .bg(t.bg_input)
                    .border_b_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_secondary)
                            .child("Space map"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .text_size(px(11.5))
                            .when_some(inspect_readout, |el, (name, details)| {
                                el.child(
                                    div()
                                        .truncate()
                                        .min_w_0()
                                        .text_color(t.text_primary)
                                        .child(name),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_color(t.text_muted)
                                        .child(details),
                                )
                            }),
                    )
                    .when(can_zoom_out, |el| {
                        el.child(
                            div()
                                .id("btn-treemap-up")
                                .size(px(24.))
                                .rounded(px(5.))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|s| s.bg(t.bg_hover))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| this.navigate_up(cx)),
                                )
                                .child(
                                    svg()
                                        .path("icons/arrow-up.svg")
                                        .size(px(15.))
                                        .text_color(t.text_secondary),
                                ),
                        )
                    }),
            )
            // Interactive GPU Canvas Area
            .child(
                div()
                    .id("treemap-canvas-wrap")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px(px(10.))
                    .pt(px(8.))
                    .overflow_hidden()
                    .cursor_pointer()
                    .on_mouse_move(
                        cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                            let origin = *move_origin.borrow();
                            let lx: f32 = (event.position.x - origin.x).into();
                            let ly: f32 = (event.position.y - origin.y).into();
                            let hit =
                                hit_test(&move_tiles.borrow(), lx, ly).map(|tile| tile.node_id);
                            if this.hovered_id != hit {
                                this.hovered_id = hit;
                                cx.notify();
                            }
                        }),
                    )
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        if !*hovered && this.hovered_id.is_some() {
                            this.hovered_id = None;
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                            this.search_focused = false;
                            let origin = *click_origin.borrow();
                            let lx: f32 = (event.position.x - origin.x).into();
                            let ly: f32 = (event.position.y - origin.y).into();
                            let hit =
                                hit_test(&click_tiles.borrow(), lx, ly).map(|tile| tile.node_id);
                            if let Some(id) = hit {
                                if event.click_count >= 2 {
                                    this.activate_node(id, cx);
                                } else {
                                    this.select_node(id, true, cx);
                                }
                            }
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, _, cx| {
                            this.navigate_up(cx);
                        }),
                    )
                    .child(
                        canvas(
                            move |bounds, _window, _cx| {
                                let w: f32 = bounds.size.width.into();
                                let h: f32 = bounds.size.height.into();
                                let pairs: Vec<(NodeId, u64)> =
                                    tile_sources.iter().map(|m| (m.id, m.size)).collect();
                                let tiles = layout_squarified(&pairs, w, h, 200);
                                *origin_store.borrow_mut() = bounds.origin;
                                *tiles_store.borrow_mut() = tiles.clone();
                                (tiles, tile_sources)
                            },
                            move |bounds, (tiles, metas), window, cx| {
                                paint_treemap(
                                    bounds,
                                    &tiles,
                                    &metas,
                                    hovered_id,
                                    selected_id,
                                    t,
                                    window,
                                    cx,
                                );
                            },
                        )
                        .size_full(),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .items_center()
                    .h(px(29.))
                    .text_size(px(11.))
                    .text_color(t.text_muted)
                    .child("Double-click a folder to zoom in  ·  Right-click to go up"),
            )
            .into_any_element()
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_treemap(
    bounds: Bounds<gpui::Pixels>,
    tiles: &[TreemapTile],
    metas: &[TileRenderMeta],
    hovered_id: Option<NodeId>,
    selected_id: Option<NodeId>,
    t: crate::theme::Theme,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    let base_x: f32 = bounds.origin.x.into();
    let base_y: f32 = bounds.origin.y.into();

    let meta_map: std::collections::HashMap<NodeId, &TileRenderMeta> =
        metas.iter().map(|m| (m.id, m)).collect();

    let title_font = Font {
        family: ".SystemUIFont".into(),
        features: FontFeatures::default(),
        fallbacks: None,
        weight: FontWeight::SEMIBOLD,
        style: FontStyle::Normal,
    };
    let sub_font = Font {
        family: ".SystemUIFont".into(),
        features: FontFeatures::default(),
        fallbacks: None,
        weight: FontWeight::NORMAL,
        style: FontStyle::Normal,
    };

    for tile in tiles {
        let Some(meta) = meta_map.get(&tile.node_id) else {
            continue;
        };

        let gap = 1.5f32;
        let rx = base_x + tile.rect.x + gap;
        let ry = base_y + tile.rect.y + gap;
        let rw = (tile.rect.w - gap * 2.0).max(1.0);
        let rh = (tile.rect.h - gap * 2.0).max(1.0);
        let tile_bounds = Bounds::new(point(px(rx), px(ry)), size(px(rw), px(rh)));

        let is_hovered = hovered_id == Some(tile.node_id);
        let is_selected = selected_id == Some(tile.node_id);

        let show_nested =
            meta.is_dir && !meta.is_app && !meta.children.is_empty() && rw >= 140.0 && rh >= 74.0;

        let mut hue =
            t.treemap_tile_fill(meta.is_dir, meta.is_app, meta.category, tile.color_index);
        let lift = if is_hovered {
            0.035
        } else if is_selected {
            0.015
        } else {
            0.
        };
        let tone = |index: usize| {
            let step = (index % 5) as f32;
            if t.is_dark {
                0.31 - step * 0.023 + lift
            } else {
                0.82 - step * 0.032 - lift
            }
        };
        hue.l = tone(tile.color_index);
        hue.s *= 0.73;
        let mut fill_hsla = hue;
        if show_nested {
            fill_hsla.l = if t.is_dark { 0.14 + lift } else { 0.90 - lift };
            fill_hsla.s *= 0.52;
        }
        let border_color = if is_selected {
            t.text_primary.into()
        } else if is_hovered {
            t.accent.into()
        } else {
            rgba(0x00000012).into()
        };
        let border_w = px(if is_selected || is_hovered { 2. } else { 0.5 });
        let radius = if rw > 12.0 && rh > 12.0 {
            px(6.0)
        } else {
            px(2.0)
        };

        window.paint_quad(PaintQuad {
            bounds: tile_bounds,
            corner_radii: radius.into(),
            background: fill_hsla.into(),
            border_widths: border_w.into(),
            border_color,
            border_style: BorderStyle::Solid,
        });

        if show_nested {
            let header_h = 28.;
            let details = if rw > 350. {
                format!(
                    "{}   ·   {:.1}% of map   ·   {} items",
                    format_bytes(meta.size),
                    tile.fraction * 100.,
                    format_count(meta.items)
                )
            } else {
                format_bytes(meta.size)
            };
            let details_width = f32::from(
                window
                    .text_system()
                    .shape_line(
                        details.clone().into(),
                        px(11.),
                        &[TextRun {
                            len: details.len(),
                            font: sub_font.clone(),
                            color: t.text_primary.into(),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        }],
                        None,
                    )
                    .width,
            );
            label(
                window,
                cx,
                &title_font,
                &meta.name,
                12.,
                t.text_primary.into(),
                [rx + 10., ry + 6., rw - 28. - details_width, 16.],
            );
            label(
                window,
                cx,
                &sub_font,
                &details,
                11.,
                t.text_secondary.into(),
                [
                    rx + rw - 11. - details_width,
                    ry + 6.,
                    details_width + 9.,
                    16.,
                ],
            );

            // Lay out child sub-tiles cleanly inside the folder body
            let pad = 4.0f32;
            let body_x = rx + pad;
            let body_y = ry + header_h + 1.0;
            let body_w = (rw - pad * 2.0).max(1.0);
            let body_h = (rh - header_h - pad - 1.0).max(1.0);

            let sub_pairs: Vec<(NodeId, u64)> =
                meta.children.iter().map(|(id, m)| (*id, m.size)).collect();
            let sub_tiles = layout_squarified(&sub_pairs, body_w, body_h, 36);
            let sub_map: std::collections::HashMap<NodeId, &SubTileMeta> =
                meta.children.iter().map(|(id, m)| (*id, m)).collect();

            for st in &sub_tiles {
                let Some(sm) = sub_map.get(&st.node_id) else {
                    continue;
                };
                let sgap = 1.5f32;
                let sx = body_x + st.rect.x + sgap;
                let sy = body_y + st.rect.y + sgap;
                let sw = (st.rect.w - sgap * 2.0).max(1.0);
                let sh = (st.rect.h - sgap * 2.0).max(1.0);
                let sbounds = Bounds::new(point(px(sx), px(sy)), size(px(sw), px(sh)));

                let mut sfill = if sm.is_dir && !sm.is_app {
                    hue
                } else {
                    t.category_color(sm.category).into()
                };
                sfill.l = tone(st.color_index);
                window.paint_quad(PaintQuad {
                    bounds: sbounds,
                    corner_radii: px(4.0).into(),
                    background: sfill.into(),
                    border_widths: px(1.0).into(),
                    border_color: rgba(0xFFFFFF1C).into(),
                    border_style: BorderStyle::Solid,
                });

                if sw >= 46. && sh >= 24. {
                    label(
                        window,
                        cx,
                        &title_font,
                        &sm.name,
                        11.5,
                        ink(sfill),
                        [sx + 6., sy + 5., sw - 12., 14.],
                    );
                    if sh >= 39. {
                        label(
                            window,
                            cx,
                            &sub_font,
                            &format_bytes(sm.size),
                            10.5,
                            ink(sfill),
                            [sx + 6., sy + 20., sw - 12., 14.],
                        );
                    }
                }
            }
        } else if rw >= 46. && rh >= 24. {
            let big = rw >= 140. && rh >= 70.;
            let pad = if big { 11. } else { 6. };
            label(
                window,
                cx,
                &title_font,
                &meta.name,
                if big { 14. } else { 11.5 },
                ink(fill_hsla),
                [
                    rx + pad,
                    ry + pad,
                    rw - pad * 2.,
                    if big { 18. } else { 14. },
                ],
            );
            if rh >= 40. {
                let details = if rw >= 175. {
                    format!(
                        "{}  ·  {:.1}% of map",
                        format_bytes(meta.size),
                        tile.fraction * 100.
                    )
                } else {
                    format_bytes(meta.size)
                };
                label(
                    window,
                    cx,
                    &sub_font,
                    &details,
                    if big { 12. } else { 10.5 },
                    ink(fill_hsla),
                    [
                        rx + pad,
                        ry + pad + if big { 21. } else { 15. },
                        rw - pad * 2.,
                        15.,
                    ],
                );
            }
        }
    }
}

fn ink(fill: Hsla) -> Hsla {
    let mut ink = fill;
    ink.l = if fill.l < 0.5 { 0.97 } else { 0.10 };
    ink.s *= 0.7;
    ink
}

fn label(
    window: &mut Window,
    cx: &mut gpui::App,
    font: &Font,
    text: &str,
    size_pt: f32,
    color: Hsla,
    [x, y, w, h]: [f32; 4],
) {
    if w < 10. {
        return;
    }
    let bounds = Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        let run = [TextRun {
            len: text.len(),
            font: font.clone(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        }];
        let mut wrapper = window.text_system().line_wrapper(font.clone(), px(size_pt));
        let (text, runs) = wrapper.truncate_line(
            SharedString::from(text.to_owned()),
            px(w),
            "…",
            &run,
            gpui::TruncateFrom::End,
        );
        let line = window
            .text_system()
            .shape_line(text, px(size_pt), &runs, None);
        let _ = line.paint(bounds.origin, px(h), TextAlign::Left, None, window, cx);
    });
}

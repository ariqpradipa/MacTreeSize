use crate::model::tree::NodeId;

/// Simple floating-point rectangle in local canvas coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreemapRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl TreemapRect {
    #[inline]
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone)]
pub struct TreemapTile {
    pub node_id: NodeId,
    pub rect: TreemapRect,
    pub fraction: f32,
    pub color_index: usize,
}

/// Compute a Bruls-Huizing-van Wijk **Squarified Treemap** layout for `items`
/// inside `(0, 0, width, height)`.
///
/// `items` should be `(NodeId, byte_size)` pairs. They are automatically sorted
/// descending by size and zero-byte items are excluded.
pub fn layout_squarified(
    items: &[(NodeId, u64)],
    width: f32,
    height: f32,
    max_tiles: usize,
) -> Vec<TreemapTile> {
    if width <= 2.0 || height <= 2.0 || items.is_empty() {
        return Vec::new();
    }

    let mut filtered: Vec<(NodeId, u64)> = items.iter().copied().filter(|(_, w)| *w > 0).collect();
    if filtered.is_empty() {
        return Vec::new();
    }
    filtered.sort_unstable_by_key(|a| std::cmp::Reverse(a.1));
    filtered.truncate(max_tiles);

    let total_weight: u64 = filtered.iter().map(|(_, w)| *w).sum();
    if total_weight == 0 {
        return Vec::new();
    }

    let total_area = (width as f64) * (height as f64);
    let scale = total_area / (total_weight as f64);

    // Normalized areas matching canvas pixel area
    let areas: Vec<(NodeId, u64, f64, usize)> = filtered
        .into_iter()
        .enumerate()
        .map(|(idx, (id, w))| (id, w, (w as f64) * scale, idx))
        .collect();

    let mut tiles = Vec::with_capacity(areas.len());
    let mut rem = RectF64 {
        x: 0.0,
        y: 0.0,
        w: width as f64,
        h: height as f64,
    };

    let mut row: Vec<(NodeId, u64, f64, usize)> = Vec::new();
    let mut row_area = 0.0f64;

    for item in areas {
        if rem.w <= 0.5 || rem.h <= 0.5 {
            break;
        }
        let short_side = rem.w.min(rem.h);
        if row.is_empty() {
            row_area = item.2;
            row.push(item);
            continue;
        }

        let current_worst = worst_aspect(&row, row_area, short_side);
        let new_area = row_area + item.2;
        let new_worst = worst_aspect_with(&row, item.2, new_area, short_side);

        if new_worst <= current_worst {
            row_area = new_area;
            row.push(item);
        } else {
            layout_row(&row, row_area, &mut rem, total_weight, &mut tiles);
            row.clear();
            row_area = item.2;
            row.push(item);
        }
    }

    if !row.is_empty() && rem.w > 0.5 && rem.h > 0.5 {
        layout_row(&row, row_area, &mut rem, total_weight, &mut tiles);
    }

    tiles
}

#[derive(Clone, Copy)]
struct RectF64 {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

fn worst_aspect(row: &[(NodeId, u64, f64, usize)], sum: f64, side: f64) -> f64 {
    if row.is_empty() || sum <= 0.0 || side <= 0.0 {
        return f64::INFINITY;
    }
    let s2 = sum * sum;
    let side2 = side * side;
    let mut min_a = f64::INFINITY;
    let mut max_a = 0.0f64;
    for &(_, _, a, _) in row {
        if a < min_a {
            min_a = a;
        }
        if a > max_a {
            max_a = a;
        }
    }
    if min_a <= 0.0 {
        return f64::INFINITY;
    }
    ((side2 * max_a) / s2).max(s2 / (side2 * min_a))
}

fn worst_aspect_with(
    row: &[(NodeId, u64, f64, usize)],
    extra: f64,
    new_sum: f64,
    side: f64,
) -> f64 {
    if new_sum <= 0.0 || side <= 0.0 {
        return f64::INFINITY;
    }
    let s2 = new_sum * new_sum;
    let side2 = side * side;
    let mut min_a = extra;
    let mut max_a = extra;
    for &(_, _, a, _) in row {
        if a < min_a {
            min_a = a;
        }
        if a > max_a {
            max_a = a;
        }
    }
    if min_a <= 0.0 {
        return f64::INFINITY;
    }
    ((side2 * max_a) / s2).max(s2 / (side2 * min_a))
}

fn layout_row(
    row: &[(NodeId, u64, f64, usize)],
    row_area: f64,
    rem: &mut RectF64,
    total_weight: u64,
    out: &mut Vec<TreemapTile>,
) {
    if rem.w <= 0.0 || rem.h <= 0.0 || row_area <= 0.0 {
        return;
    }

    if rem.w >= rem.h {
        // Fill a vertical strip along the left edge
        let strip_w = (row_area / rem.h).min(rem.w);
        let mut cursor_y = rem.y;
        for &(id, weight, area, color_index) in row {
            let item_h = if strip_w > 0.0 {
                (area / strip_w).min((rem.y + rem.h) - cursor_y)
            } else {
                0.0
            };
            if strip_w >= 2.0 && item_h >= 2.0 {
                out.push(TreemapTile {
                    node_id: id,
                    rect: TreemapRect {
                        x: rem.x as f32,
                        y: cursor_y as f32,
                        w: strip_w as f32,
                        h: item_h as f32,
                    },
                    fraction: (weight as f64 / total_weight as f64) as f32,
                    color_index,
                });
            }
            cursor_y += item_h;
        }
        rem.x += strip_w;
        rem.w = (rem.w - strip_w).max(0.0);
    } else {
        // Fill a horizontal strip along the top edge
        let strip_h = (row_area / rem.w).min(rem.h);
        let mut cursor_x = rem.x;
        for &(id, weight, area, color_index) in row {
            let item_w = if strip_h > 0.0 {
                (area / strip_h).min((rem.x + rem.w) - cursor_x)
            } else {
                0.0
            };
            if item_w >= 2.0 && strip_h >= 2.0 {
                out.push(TreemapTile {
                    node_id: id,
                    rect: TreemapRect {
                        x: cursor_x as f32,
                        y: rem.y as f32,
                        w: item_w as f32,
                        h: strip_h as f32,
                    },
                    fraction: (weight as f64 / total_weight as f64) as f32,
                    color_index,
                });
            }
            cursor_x += item_w;
        }
        rem.y += strip_h;
        rem.h = (rem.h - strip_h).max(0.0);
    }
}

pub fn hit_test(tiles: &[TreemapTile], x: f32, y: f32) -> Option<&TreemapTile> {
    tiles.iter().find(|t| t.rect.contains(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squarified_layout_fills_canvas_without_overflow() {
        let items = vec![
            (NodeId(1), 600),
            (NodeId(2), 300),
            (NodeId(3), 100),
            (NodeId(4), 50),
            (NodeId(5), 0),
        ];
        let w = 800.0;
        let h = 400.0;
        let tiles = layout_squarified(&items, w, h, 50);

        // Zero-byte item excluded
        assert_eq!(tiles.len(), 4);

        let mut total_area = 0.0f64;
        for t in &tiles {
            assert!(t.rect.x >= -0.01);
            assert!(t.rect.y >= -0.01);
            assert!(t.rect.x + t.rect.w <= w + 0.5);
            assert!(t.rect.y + t.rect.h <= h + 0.5);
            total_area += (t.rect.w as f64) * (t.rect.h as f64);
        }
        let expected_area = (w as f64) * (h as f64);
        assert!(
            (total_area - expected_area).abs() < expected_area * 0.01,
            "total_area={total_area}, expected={expected_area}"
        );

        // Hit-test finds center of first tile
        let first = &tiles[0];
        let hit = hit_test(
            &tiles,
            first.rect.x + first.rect.w * 0.5,
            first.rect.y + first.rect.h * 0.5,
        );
        assert_eq!(hit.map(|t| t.node_id), Some(first.node_id));
    }

    #[test]
    fn handles_empty_and_tiny_bounds() {
        assert!(layout_squarified(&[], 500.0, 300.0, 50).is_empty());
        assert!(layout_squarified(&[(NodeId(1), 100)], 1.0, 300.0, 50).is_empty());
    }
}

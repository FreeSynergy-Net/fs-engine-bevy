//! The caret and the selection of the focused input field, drawn as sprites over the plan: the selection BELOW the value text and the
//! caret ABOVE it (the z value of the value text item of the plan is the anchor, half a step below and half a step above). The rectangles
//! come from the editor of the field (its layout, in the render world); a masked field has its caret after the last dot and no selection.
//!
//! Pattern: Adapter (the rectangles of a foreign editor to sprites of the frame).
//!
//! Written with AI help (Claude Sonnet 5.5).

use bevy::prelude::*;

use crate::field_editor::{CARET_WIDTH, TextRect};
use crate::palette::Rgba;
use crate::plan::{Area, FieldMark, Origin, Paint, WorldPlan};
use crate::world::{TEXT_PADDING, Z_STEP};

/// A mark with the rectangles the editor gave for it.
pub(crate) struct PlacedMark {
    pub(crate) mark: FieldMark,
    pub(crate) caret: TextRect,
    pub(crate) selection: Vec<TextRect>,
}

/// The pixel rectangle of a rectangle of the text line: the text starts `TEXT_PADDING` right of the value area and is centered
/// vertically in it (one line); the result is cut to the value area.
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
pub(crate) fn placed(area: Area, rect: TextRect, min_width: f32) -> Option<(f32, f32, f32, f32)> {
    let height = rect.y1 - rect.y0;
    let left = area.x as f32 + TEXT_PADDING + rect.x0;
    let top = area.y as f32 + area.height as f32 / 2.0 - height / 2.0;
    let width = (rect.x1 - rect.x0).max(min_width);
    let (box_left, box_right) = (area.x as f32, area.x as f32 + area.width as f32);
    let (x0, x1) = (left.max(box_left), (left + width).min(box_right));
    (x1 > x0 && height > 0.0).then_some((x0, top, x1 - x0, height))
}

fn color(rgba: Rgba) -> Color {
    let [r, g, b, a] = rgba.0;
    Color::srgba_u8(r, g, b, a)
}

#[allow(clippy::cast_precision_loss)]
fn sprite(
    world: &mut World,
    plan: &WorldPlan,
    at: (f32, f32, f32, f32),
    ink: Rgba,
    z: f32,
) -> Entity {
    let (x, y, width, height) = at;
    let center_x = x + width / 2.0 - plan.width as f32 / 2.0;
    let center_y = plan.height as f32 / 2.0 - y - height / 2.0;
    world
        .spawn((
            Sprite::from_color(color(ink), Vec2::new(width, height)),
            Transform::from_xyz(center_x, center_y, z),
        ))
        .id()
}

/// The z value of the value text of a mark: the plan item of its node that is a text in the value area.
#[allow(clippy::cast_precision_loss)]
fn value_z(plan: &WorldPlan, mark: &FieldMark) -> Option<f32> {
    plan.items
        .iter()
        .position(|item| {
            item.origin == Origin::Client(mark.node)
                && item.area == mark.text_area
                && matches!(item.paint, Paint::Text { .. })
        })
        .map(|index| index as f32 * Z_STEP)
}

/// Spawns the selection sprites (below the value text) and the caret sprite (above it); answers the spawned entities.
pub(crate) fn spawn_marks(
    world: &mut World,
    plan: &WorldPlan,
    marks: &[PlacedMark],
) -> Vec<Entity> {
    let mut spawned = Vec::new();
    for placed_mark in marks {
        let mark = &placed_mark.mark;
        let Some(z) = value_z(plan, mark) else {
            continue;
        };
        if !mark.masked {
            for rect in &placed_mark.selection {
                if let Some(at) = placed(mark.text_area, *rect, 0.0) {
                    spawned.push(sprite(world, plan, at, mark.selection, z - Z_STEP / 2.0));
                }
            }
        }
        if let Some(at) = placed(mark.text_area, placed_mark.caret, CARET_WIDTH) {
            spawned.push(sprite(world, plan, at, mark.caret, z + Z_STEP / 2.0));
        }
    }
    spawned
}

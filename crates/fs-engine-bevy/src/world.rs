//! The Bevy world of one plan: one entity per plan item, the z value rising with the plan index so the order of drawing is the order
//! of the plan (the trusted items are last, so they are above everything).
//!
//! Pattern: Adapter (our plan to Bevy components; foreign code is only used, never changed).
//!
//! Written with AI help (Claude Sonnet 5.5).

use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use bevy::text::{FontSize, TextBounds};

use crate::palette::Rgba;
use crate::plan::{Area, Paint, WorldPlan};

/// The z distance between two plan items.
pub(crate) const Z_STEP: f32 = 0.01;
/// The space left and right of a text inside its area, in pixels.
pub(crate) const TEXT_PADDING: f32 = 4.0;

fn color(rgba: Rgba) -> Color {
    let [r, g, b, a] = rgba.0;
    Color::srgba_u8(r, g, b, a)
}

#[allow(clippy::cast_precision_loss)] // pixel values are far below 2^24
fn center(area: Area, plan: &WorldPlan, index: usize, left_edge: bool) -> Transform {
    let half_width = area.width as f32 / 2.0;
    let x =
        area.x as f32 - plan.width as f32 / 2.0 + if left_edge { TEXT_PADDING } else { half_width };
    let y = plan.height as f32 / 2.0 - area.y as f32 - area.height as f32 / 2.0;
    Transform::from_xyz(x, y, index as f32 * Z_STEP)
}

/// Spawns the camera and one entity per plan item; answers the spawned entities (to despawn after the frame).
#[allow(clippy::cast_precision_loss)]
pub fn spawn_plan(world: &mut World, plan: &WorldPlan, target: RenderTarget) -> Vec<Entity> {
    let mut spawned = vec![world.spawn((Camera2d, target)).id()];
    for (index, item) in plan.items.iter().enumerate() {
        let size = Vec2::new(item.area.width as f32, item.area.height as f32);
        let entity = match &item.paint {
            Paint::Fill(fill) => world.spawn((
                Sprite::from_color(color(*fill), size),
                center(item.area, plan, index, false),
            )),
            Paint::Text {
                text,
                color: ink,
                size: points,
            } => world.spawn((
                Text2d::new(text.clone()),
                TextFont {
                    font_size: FontSize::Px(*points),
                    ..default()
                },
                TextColor(color(*ink)),
                TextBounds {
                    width: Some((size.x - 2.0 * TEXT_PADDING).max(0.0)),
                    height: Some(size.y),
                },
                Anchor::CENTER_LEFT,
                center(item.area, plan, index, true),
            )),
            Paint::Picture {
                bitmap: None,
                placeholder,
            } => world.spawn((
                Sprite::from_color(color(*placeholder), size),
                center(item.area, plan, index, false),
            )),
            Paint::Picture {
                bitmap: Some(bitmap),
                ..
            } => {
                let image = Image::new(
                    Extent3d {
                        width: bitmap.width(),
                        height: bitmap.height(),
                        depth_or_array_layers: 1,
                    },
                    TextureDimension::D2,
                    bitmap.pixels().to_vec(),
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::default(),
                );
                let handle = world.resource_mut::<Assets<Image>>().add(image);
                let mut sprite = Sprite::from_image(handle);
                sprite.custom_size = Some(size);
                world.spawn((sprite, center(item.area, plan, index, false)))
            }
        };
        spawned.push(entity.id());
    }
    spawned
}

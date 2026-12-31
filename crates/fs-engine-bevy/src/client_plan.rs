//! The items of one client node: its area, its caption or its picture, clipped around the safe zone.
//!
//! Pattern: Builder (a pure function per node).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, SceneCode, SceneRefusal, SlotValue, refuse};

use crate::blocks::BlockKind;
use crate::clip::{outside, overlaps};
use crate::field::field_paints;
use crate::grid::grid_paints;
use crate::mapping::{Mapping, area_of};
use crate::plan::{Area, Origin, Paint, PlanItem};

/// The items of a node. A fill is cut to the parts outside the clip; a text or a picture that touches the clip is not drawn at all
/// (the exact clip of those is a card).
pub(crate) fn client_items(
    node: &Node,
    mapping: &Mapping<'_>,
    clip: Option<Area>,
) -> Result<Vec<PlanItem>, SceneRefusal> {
    let kind = mapping.blocks.kind_of(&node.block)?;
    let (origin, area, palette) = (
        Origin::Client(node.id),
        area_of(node.geometry),
        mapping.palette,
    );
    let mut wanted: Vec<(Area, Paint)> = Vec::new();
    match kind {
        BlockKind::Area => wanted.push((area, Paint::Fill(palette.area))),
        BlockKind::Picture => wanted.push((area, picture(node, mapping)?)),
        BlockKind::Grid => wanted = grid_paints(node, area, palette),
        BlockKind::Field => wanted = field_paints(node, area, palette),
        BlockKind::Text => {}
    }
    if matches!(kind, BlockKind::Area | BlockKind::Text)
        && let Some(text) = caption(node)
    {
        wanted.push((
            area,
            Paint::Text {
                text,
                color: palette.text,
                size: palette.text_size,
            },
        ));
    }
    let mut items = Vec::new();
    for (place, paint) in wanted {
        let pieces = pieces_of(&paint, place, clip);
        let tile = |paint: &Paint| match paint {
            Paint::Picture {
                bitmap: None,
                placeholder,
            } => Paint::Fill(*placeholder),
            other => other.clone(),
        };
        let clipped = pieces.len() != 1 || pieces[0] != place;
        for piece in pieces {
            let paint = if clipped { tile(&paint) } else { paint.clone() };
            items.push(PlanItem {
                origin,
                area: piece,
                paint,
            });
        }
    }
    Ok(items)
}

/// The parts of an area that may be drawn: a fill or a placeholder tile is cut around the clip, anything else is kept or dropped whole.
fn pieces_of(paint: &Paint, area: Area, clip: Option<Area>) -> Vec<Area> {
    let Some(zone) = clip else {
        return vec![area];
    };
    let cuttable = matches!(paint, Paint::Fill(_) | Paint::Picture { bitmap: None, .. });
    if cuttable {
        outside(area, zone)
    } else if overlaps(area, zone) {
        Vec::new()
    } else {
        vec![area]
    }
}

fn picture(node: &Node, mapping: &Mapping<'_>) -> Result<Paint, SceneRefusal> {
    let bitmap = node.slots.iter().find_map(|slot| match &slot.value {
        SlotValue::Picture(name) => mapping.pictures.resolve(name),
        _ => None,
    });
    if let Some(found) = &bitmap {
        let bytes = u64::from(found.width()) * u64::from(found.height()) * 4;
        if bytes > mapping.limits.max_texture_bytes() {
            return Err(refuse(SceneCode::SizeUnsupported)
                .with_number("width", u64::from(found.width()))
                .with_number("height", u64::from(found.height())));
        }
    }
    Ok(Paint::Picture {
        bitmap,
        placeholder: mapping.palette.placeholder,
    })
}

/// The caption of a node: its first text, number or masked slot (a secret is always four dots: no content, no length).
fn caption(node: &Node) -> Option<String> {
    node.slots.iter().find_map(|slot| match &slot.value {
        SlotValue::Text(text) => Some(text.as_str().to_owned()),
        SlotValue::Number(number) => Some(number.to_string()),
        SlotValue::Masked => Some("\u{2022}\u{2022}\u{2022}\u{2022}".to_owned()),
        _ => None,
    })
}

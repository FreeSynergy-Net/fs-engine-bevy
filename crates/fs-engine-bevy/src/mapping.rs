//! The mapping from a checked scene to a plan: the client tree in the order of the contract (clipped around the safe zone), then the
//! trusted layer. The rules of the engine live here: unknown block refused, size bounds, no node id invented, the trusted layer only
//! from the contract and drawn last.
//!
//! Pattern: Builder (a pure function; no GPU).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;

use fs_core_engine::{
    CheckedScene, DrawStep, Geometry, Node, NodeId, SceneCode, SceneRefusal, SlotValue, StateFlag,
    draw_order, refuse,
};

use crate::blocks::{BlockKind, BlockTable};
use crate::client_plan::client_items;
use crate::field::value_area;
use crate::limits::EngineLimits;
use crate::palette::Palette;
use crate::picture::PictureSource;
use crate::plan::{Area, FIELD_MARKS_MAX, FieldMark, WorldPlan};
use crate::slots::text_of;
use crate::trusted_plan::trusted_items;

/// What the mapping needs besides the scene.
pub struct Mapping<'a> {
    /// The block table.
    pub blocks: &'a BlockTable,
    /// The limits.
    pub limits: &'a EngineLimits,
    /// The colors and text size.
    pub palette: &'a Palette,
    /// The pixels of named pictures.
    pub pictures: &'a dyn PictureSource,
}

/// The area of a geometry.
#[must_use]
pub fn area_of(geometry: Geometry) -> Area {
    Area {
        x: geometry.x(),
        y: geometry.y(),
        width: geometry.width(),
        height: geometry.height(),
    }
}

/// Maps a checked scene to a plan.
///
/// # Errors
/// Every refusal of `Scene::check_with` under the limits, `block-unsupported` for a block the table does not list and
/// `size-unsupported` when the root size does not fit the limits (or a picture is larger than the texture limit).
pub fn plan_scene(
    checked: CheckedScene<'_>,
    mapping: &Mapping<'_>,
) -> Result<WorldPlan, SceneRefusal> {
    let scene = checked.scene();
    scene.check_with(mapping.limits.scene())?;
    let (width, height) = (scene.root.geometry.width(), scene.root.geometry.height());
    if !mapping.limits.admits(width, height) {
        return Err(refuse(SceneCode::SizeUnsupported)
            .with_number("width", u64::from(width))
            .with_number("height", u64::from(height)));
    }
    let mut nodes = HashMap::new();
    index(&scene.root, &mut nodes);
    let (mut items, mut ids, mut clip, mut marks) = (Vec::new(), Vec::new(), None, Vec::new());
    for step in draw_order(scene) {
        match step {
            DrawStep::ClipClientToOutside(zone) => clip = Some(area_of(zone)),
            DrawStep::Node(id) => {
                if let Some(node) = nodes.get(&id) {
                    ids.push(id);
                    items.extend(client_items(node, mapping, clip)?);
                    marks.extend(field_mark(node, mapping));
                }
            }
            trusted => items.extend(trusted_items(trusted, scene, mapping.palette)),
        }
    }
    Ok(WorldPlan {
        width,
        height,
        nodes: ids,
        items,
        fields: single_mark(marks),
    })
}

/// The mark of a node: a focused input form field that has room for its value line; a masked field keeps its kind (the painter shows dots).
fn field_mark(node: &Node, mapping: &Mapping<'_>) -> Option<FieldMark> {
    if !node.state.has(StateFlag::Focused)
        || mapping.blocks.kind_of(&node.block).ok()? != BlockKind::Field
    {
        return None;
    }
    let masked = node
        .slots
        .iter()
        .any(|slot| matches!(slot.value, SlotValue::Masked));
    let value = if masked {
        "\u{2022}\u{2022}\u{2022}\u{2022}".to_owned()
    } else {
        text_of(node, "value").unwrap_or_default()
    };
    Some(FieldMark {
        node: node.id,
        text_area: value_area(node, area_of(node.geometry))?,
        size: mapping.palette.text_size,
        masked,
        value,
        caret: mapping.palette.caret,
        selection: mapping.palette.selection,
    })
}

/// One mark or none: two focused fields in one plan are a plan error and draw no caret at all (a window has one keyboard focus).
fn single_mark(marks: Vec<FieldMark>) -> Vec<FieldMark> {
    if marks.len() == FIELD_MARKS_MAX {
        marks
    } else {
        Vec::new()
    }
}

fn index<'a>(node: &'a Node, nodes: &mut HashMap<NodeId, &'a Node>) {
    nodes.insert(node.id, node);
    for slot in &node.slots {
        if let SlotValue::List(items) = &slot.value {
            for item in items {
                index(item, nodes);
            }
        }
    }
    for child in &node.children {
        index(child, nodes);
    }
}

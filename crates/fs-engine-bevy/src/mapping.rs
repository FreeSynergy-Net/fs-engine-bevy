//! The mapping from a checked scene to a plan: the client tree in the order of the contract (clipped around the safe zone), then the
//! trusted layer. The rules of the engine live here: unknown block refused, size bounds, no node id invented, the trusted layer only
//! from the contract and drawn last.
//!
//! Pattern: Builder (a pure function; no GPU).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;

use fs_core_compositor_scene::{
    CheckedScene, DrawStep, Geometry, Node, NodeId, SceneCode, SceneRefusal, SlotValue, draw_order,
    refuse,
};

use crate::blocks::BlockTable;
use crate::client_plan::client_items;
use crate::limits::EngineLimits;
use crate::palette::Palette;
use crate::picture::PictureSource;
use crate::plan::{Area, WorldPlan};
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
    let (mut items, mut ids, mut clip) = (Vec::new(), Vec::new(), None);
    for step in draw_order(scene) {
        match step {
            DrawStep::ClipClientToOutside(zone) => clip = Some(area_of(zone)),
            DrawStep::Node(id) => {
                if let Some(node) = nodes.get(&id) {
                    ids.push(id);
                    items.extend(client_items(node, mapping, clip)?);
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
    })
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

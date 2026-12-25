//! Rows of the mapping from a scene to a plan: the rules of the engine, no graphics adapter needed.
//!
//! Pattern: Pure rows.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, plan, plan_with, trusted, window};
use fs_core_compositor_scene::{AiMark, ConnectionAudience, NodeId, SceneCode, TrustedLayer};
use fs_engine_bevy::{EngineLimits, NoPictures, Origin};

#[test]
fn the_trusted_layer_is_drawn_after_every_client_item() {
    let scene = window(
        vec![
            node(2, "panel", (0, 0, 200, 100)),
            node(3, "button", (0, 0, 200, 100)),
        ],
        trusted(AiMark::Present),
    );
    let plan = plan(&scene).unwrap();
    assert!(plan.trusted_is_last());
    assert!(matches!(
        plan.items.last().unwrap().origin,
        Origin::Trusted(_)
    ));
    assert!(matches!(plan.items[0].origin, Origin::Client(_)));
}

#[test]
fn a_client_cannot_put_an_item_after_the_trusted_layer() {
    let mut plan = plan(&window(
        vec![node(2, "panel", (0, 0, 10, 10))],
        trusted(AiMark::Absent),
    ))
    .unwrap();
    let late = plan.items[0].clone();
    plan.items.push(late);
    assert!(!plan.trusted_is_last());
}

#[test]
fn an_unknown_block_name_is_refused_with_its_name() {
    let refused = plan(&window(
        vec![node(2, "sparkle", (0, 0, 10, 10))],
        trusted(AiMark::Absent),
    ))
    .unwrap_err();
    assert_eq!(refused.code(), SceneCode::BlockUnsupported);
}

#[test]
fn a_trusted_block_name_in_the_client_tree_is_refused() {
    let refused = plan(&window(
        vec![node(2, "trusted-frame", (0, 0, 10, 10))],
        trusted(AiMark::Absent),
    ))
    .unwrap_err();
    assert_eq!(refused.code(), SceneCode::TrustedNodeInClientTree);
}

#[test]
fn a_client_node_in_the_trusted_id_range_is_refused() {
    let refused = plan(&window(
        vec![node(1 << 63, "panel", (0, 0, 10, 10))],
        trusted(AiMark::Absent),
    ))
    .unwrap_err();
    assert_eq!(refused.code(), SceneCode::ClientNodeInTrustedRange);
}

#[test]
fn a_trusted_layer_on_a_client_connection_is_refused_and_an_empty_one_is_drawn_without_trusted_items()
 {
    let with_layer = window(vec![], trusted(AiMark::Absent));
    let refused = plan_with(
        &with_layer,
        ConnectionAudience::Other,
        &EngineLimits::default(),
        &NoPictures,
    )
    .unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedLayerNeedsCompositorAudience
    );
    let empty = window(
        vec![node(2, "panel", (0, 0, 10, 10))],
        TrustedLayer::empty(),
    );
    let plan = plan_with(
        &empty,
        ConnectionAudience::Other,
        &EngineLimits::default(),
        &NoPictures,
    )
    .unwrap();
    assert!(
        plan.items
            .iter()
            .all(|item| matches!(item.origin, Origin::Client(_)))
    );
}

#[test]
fn the_plan_names_exactly_the_client_nodes_of_the_scene() {
    let scene = window(
        vec![
            node(7, "panel", (0, 0, 5, 5)),
            node(9, "label", (0, 0, 5, 5)),
        ],
        trusted(AiMark::Present),
    );
    let plan = plan(&scene).unwrap();
    assert_eq!(
        plan.client_nodes(),
        &[NodeId::new(1), NodeId::new(7), NodeId::new(9)]
    );
}

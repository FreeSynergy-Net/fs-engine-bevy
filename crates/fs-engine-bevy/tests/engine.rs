//! Rows of the engine surface that need no graphics adapter: the capabilities, the limits as data and the event queue.
//!
//! Pattern: Pure rows.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, trusted, window};
use fs_core_compositor_scene::{
    AiMark, BlockName, DrawTarget, Gesture, NodeId, Point, RawInput, Routed, SceneEvent,
};
use fs_engine_bevy::{BlockTable, EVENTS_CODE_CEILING, EngineLimits, EventQueue};

#[test]
fn the_default_block_table_names_what_the_engine_draws() {
    let names = BlockTable::default().names();
    for wanted in ["window", "button", "label", "image"] {
        assert!(
            names.contains(&BlockName::parse(wanted).unwrap()),
            "{wanted}"
        );
    }
    assert!(
        !names
            .iter()
            .any(|name| name.as_str().starts_with("trusted-"))
    );
}

#[test]
fn the_default_limits_are_below_the_code_ceilings() {
    let limits = EngineLimits::default();
    assert!(limits.admits(4096, 4096));
    assert!(!limits.admits(4097, 10));
    assert!(!limits.admits(0, 10));
}

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

fn queue_with_scene() -> EventQueue {
    let queue = EventQueue::new();
    let scene = window(
        vec![node(7, "button", (0, 30, 50, 20))],
        trusted(AiMark::Absent),
    );
    queue.remember(DrawTarget(1), &scene);
    queue
}

#[test]
fn a_press_on_a_node_is_queued_with_the_id_of_the_scene_and_delivered_once() {
    let queue = queue_with_scene();
    assert!(matches!(
        queue.route(DrawTarget(1), press(5, 40)),
        Some(Routed::Client(_))
    ));
    let gesture = Gesture::Press(Point { x: 5, y: 40 });
    let event = SceneEvent {
        node: NodeId::new(7),
        gesture,
    };
    assert_eq!(queue.take_client(DrawTarget(1)), [event]);
    assert_eq!(queue.take_client(DrawTarget(1)).len(), 0);
}

#[test]
fn an_input_for_a_target_that_drew_nothing_is_not_routed() {
    let queue = queue_with_scene();
    assert_eq!(queue.route(DrawTarget(2), press(5, 40)), None);
    assert_eq!(queue.take_client(DrawTarget(1)).len(), 0);
}

#[test]
fn an_input_outside_the_window_is_dropped() {
    let queue = queue_with_scene();
    assert_eq!(
        queue.route(DrawTarget(1), press(250, 190)),
        Some(Routed::Dropped)
    );
    assert_eq!(queue.take_client(DrawTarget(1)).len(), 0);
}

#[test]
fn the_trusted_region_wins_over_a_client_node_below_and_never_reaches_the_client() {
    let queue = EventQueue::new();
    let scene = window(
        vec![node(7, "panel", (0, 0, 200, 100))],
        trusted(AiMark::Absent),
    );
    queue.remember(DrawTarget(1), &scene);
    assert!(matches!(
        queue.route(DrawTarget(1), press(10, 5)),
        Some(Routed::Trusted(_))
    ));
    assert_eq!(queue.take_client(DrawTarget(1)).len(), 0);
    assert_eq!(queue.take_trusted(DrawTarget(1)).len(), 1);
}

#[test]
fn a_new_frame_replaces_the_scene_of_its_target() {
    let queue = queue_with_scene();
    queue.remember(DrawTarget(1), &window(vec![], trusted(AiMark::Absent)));
    let _ = queue.route(DrawTarget(1), press(5, 40));
    assert!(
        queue
            .take_client(DrawTarget(1))
            .iter()
            .all(|event| event.node != NodeId::new(7))
    );
}

#[test]
fn each_queue_keeps_at_most_the_ceiling_and_drops_the_oldest() {
    let queue = queue_with_scene();
    for step in 0..=EVENTS_CODE_CEILING {
        let x = i32::try_from(step % 40).unwrap();
        let _ = queue.route(DrawTarget(1), press(x, 40));
    }
    let taken = queue.take_client(DrawTarget(1));
    assert_eq!(taken.len(), EVENTS_CODE_CEILING);
    assert_eq!(
        taken[0].gesture,
        Gesture::Press(Point { x: 1, y: 40 }),
        "the first event was dropped"
    );
}

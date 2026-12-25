//! Rows of the size limits of the engine: data under code ceilings.
//!
//! Pattern: Pure rows.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{geometry, node, plan, plan_with, trusted, window};
use fs_core_compositor_scene::{AiMark, ConnectionAudience, SceneBounds, SceneCode};
use fs_engine_bevy::{EngineLimits, NoPictures};

#[test]
fn a_frame_larger_than_the_limits_is_refused() {
    let small = EngineLimits::new(SceneBounds::default(), 100, 100, 1 << 20).unwrap();
    let refused = plan_with(
        &window(vec![], trusted(AiMark::Absent)),
        ConnectionAudience::Compositor,
        &small,
        &NoPictures,
    )
    .unwrap_err();
    assert_eq!(refused.code(), SceneCode::SizeUnsupported);
}

#[test]
fn a_frame_of_zero_size_is_refused() {
    let mut scene = window(vec![], trusted(AiMark::Absent));
    scene.root.geometry = geometry(0, 0, 0, 10);
    assert_eq!(plan(&scene).unwrap_err().code(), SceneCode::SizeUnsupported);
}

#[test]
fn the_texture_bytes_limit_counts_four_bytes_a_pixel() {
    let tight = EngineLimits::new(SceneBounds::default(), 4096, 4096, 200 * 100 * 4 - 1).unwrap();
    let scene = window(vec![], trusted(AiMark::Absent));
    assert!(plan_with(&scene, ConnectionAudience::Compositor, &tight, &NoPictures).is_err());
    let exact = EngineLimits::new(SceneBounds::default(), 4096, 4096, 200 * 100 * 4).unwrap();
    assert!(plan_with(&scene, ConnectionAudience::Compositor, &exact, &NoPictures).is_ok());
}

#[test]
fn limits_from_data_stay_under_the_code_ceilings() {
    assert!(EngineLimits::new(SceneBounds::default(), 0, 10, 10).is_err());
    assert!(EngineLimits::new(SceneBounds::default(), 20_000, 10, 10).is_err());
    assert!(EngineLimits::new(SceneBounds::default(), 10, 10, (1 << 30) + 1).is_err());
    assert_eq!(
        EngineLimits::new(SceneBounds::default(), 0, 10, 10)
            .unwrap_err()
            .code(),
        SceneCode::BoundsBad
    );
}

#[test]
fn a_tree_over_the_node_bound_is_refused_by_the_check() {
    let bounds = SceneBounds::new(8, 2, 8).unwrap();
    let limits = EngineLimits::new(bounds, 4096, 4096, 1 << 20).unwrap();
    let scene = window(
        vec![
            node(2, "panel", (0, 0, 5, 5)),
            node(3, "panel", (0, 0, 5, 5)),
        ],
        trusted(AiMark::Absent),
    );
    let refused =
        plan_with(&scene, ConnectionAudience::Compositor, &limits, &NoPictures).unwrap_err();
    assert_eq!(refused.code(), SceneCode::SceneTooLarge);
}

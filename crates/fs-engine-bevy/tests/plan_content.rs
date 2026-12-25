//! Rows of the content of a plan: captions, secrets, pictures and the frame text.
//!
//! Pattern: Pure rows.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{Big, OnePicture, node, plan, plan_with, trusted, window, with_picture, with_text};
use fs_core_compositor_scene::SceneBounds;
use fs_core_compositor_scene::{AiMark, ConnectionAudience, SceneCode, SlotName, SlotValue};
use fs_engine_bevy::{Bitmap, EngineLimits, Origin, Paint, TrustedPart};

#[test]
fn a_secret_is_drawn_as_four_dots_with_no_content_and_no_length() {
    let secret = node(2, "panel", (0, 30, 50, 20))
        .with_slot(SlotName::parse("secret").unwrap(), SlotValue::Masked);
    let plan = plan(&window(vec![secret], trusted(AiMark::Absent))).unwrap();
    let dots: Vec<_> = plan
        .items
        .iter()
        .filter_map(|item| match &item.paint {
            Paint::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(dots, ["\u{2022}\u{2022}\u{2022}\u{2022}", "Tasks"]);
}

#[test]
fn a_picture_node_gets_pixels_from_the_source_or_a_placeholder() {
    let known = with_picture(node(2, "image", (0, 30, 20, 20)), "logo");
    let unknown = with_picture(node(3, "image", (0, 30, 20, 20)), "other");
    let scene = window(vec![known, unknown], trusted(AiMark::Absent));
    let plan = plan_with(
        &scene,
        ConnectionAudience::Compositor,
        &EngineLimits::default(),
        &OnePicture,
    )
    .unwrap();
    let bitmaps: Vec<bool> = plan
        .items
        .iter()
        .filter_map(|item| match &item.paint {
            Paint::Picture { bitmap, .. } => Some(bitmap.is_some()),
            _ => None,
        })
        .collect();
    assert_eq!(bitmaps, [true, false]);
}

#[test]
fn a_picture_above_the_texture_limit_is_refused() {
    let tiny = EngineLimits::new(SceneBounds::default(), 4096, 4096, 200 * 100 * 4).unwrap();
    let scene = window(
        vec![with_picture(node(2, "image", (0, 30, 20, 20)), "huge")],
        trusted(AiMark::Absent),
    );
    let refused = plan_with(&scene, ConnectionAudience::Compositor, &tiny, &Big).unwrap_err();
    assert_eq!(refused.code(), SceneCode::SizeUnsupported);
}

#[test]
fn a_bitmap_with_the_wrong_byte_count_does_not_exist() {
    assert!(Bitmap::new(2, 2, vec![0; 15]).is_none());
    assert!(Bitmap::new(0, 2, vec![]).is_none());
}

#[test]
fn the_frame_text_is_the_program_name_inside_the_safe_zone() {
    let plan = plan(&window(
        vec![with_text(node(2, "label", (0, 30, 50, 10)), "Hello")],
        trusted(AiMark::Absent),
    ))
    .unwrap();
    let frame_texts = plan.items.iter().filter(|item| {
        item.origin == Origin::Trusted(TrustedPart::Frame)
            && matches!(&item.paint, Paint::Text { text, .. } if text == "Tasks")
    });
    assert_eq!(frame_texts.count(), 1);
}

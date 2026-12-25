//! Rows of the render step on a software adapter. They return early with a printed reason when no adapter can be created.
//!
//! Pattern: Rows against a real renderer.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{
    OnePicture, draw, engine_or_skip, engine_with, node, pixel, trusted, trusted_with_prompt,
    window, with_picture, with_text,
};
use fs_core_compositor_scene::{AiMark, FrameFormat};
use fs_engine_bevy::Palette;
use std::sync::Arc;

fn rgba(color: fs_engine_bevy::Rgba) -> [u8; 4] {
    color.0
}

#[test]
fn a_scene_is_drawn_to_a_png_frame_of_the_window_size() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let scene = window(
        vec![node(2, "panel", (10, 30, 80, 40))],
        trusted(AiMark::Absent),
    );
    let frame = draw(&engine, &scene).unwrap();
    assert_eq!(
        (frame.format, frame.width, frame.height),
        (FrameFormat::Png, 200, 100)
    );
    assert_eq!(pixel(&frame.bytes, 40, 50), rgba(Palette::default().area));
}

#[test]
fn the_trusted_layer_is_above_a_client_node_that_covers_it() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let cover = node(2, "panel", (0, 0, 200, 100));
    let scene = window(vec![cover], trusted(AiMark::Absent));
    let frame = draw(&engine, &scene).unwrap();
    let palette = Palette::default();
    assert_eq!(
        pixel(&frame.bytes, 100, 2),
        rgba(palette.trusted),
        "the frame bar stays on top"
    );
    assert_eq!(pixel(&frame.bytes, 100, 60), rgba(palette.area));
}

#[test]
fn the_ai_mark_is_drawn_only_when_present() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let palette = Palette::default();
    let absent = window(vec![], trusted(AiMark::Absent));
    let present = window(vec![], trusted(AiMark::Present));
    let without = draw(&engine, &absent).unwrap();
    let with = draw(&engine, &present).unwrap();
    assert_eq!(pixel(&without.bytes, 195, 5), rgba(palette.trusted));
    assert_eq!(pixel(&with.bytes, 195, 5), rgba(palette.ai_mark));
}

#[test]
fn a_text_changes_the_pixels_of_its_area() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let plain = window(
        vec![node(2, "panel", (10, 30, 120, 40))],
        trusted(AiMark::Absent),
    );
    let texted = window(
        vec![with_text(node(2, "panel", (10, 30, 120, 40)), "Open tasks")],
        trusted(AiMark::Absent),
    );
    let a = draw(&engine, &plain).unwrap();
    let b = draw(&engine, &texted).unwrap();
    assert_ne!(a.bytes, b.bytes);
}

#[test]
fn the_same_scene_gives_the_same_frame_twice() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let scene = window(
        vec![with_text(node(2, "button", (10, 30, 120, 40)), "Save")],
        trusted(AiMark::Present),
    );
    let first = draw(&engine, &scene).unwrap();
    let second = draw(&engine, &scene).unwrap();
    assert_eq!(first, second);
}

#[test]
fn a_known_picture_is_drawn_with_its_pixels_and_an_unknown_one_as_a_tile() {
    let Some(engine) = engine_with(Arc::new(OnePicture)) else {
        return;
    };
    let known = with_picture(node(2, "image", (10, 30, 40, 40)), "logo");
    let unknown = with_picture(node(3, "image", (100, 30, 40, 40)), "other");
    let scene = window(vec![known, unknown], trusted(AiMark::Absent));
    let frame = draw(&engine, &scene).unwrap();
    assert_eq!(pixel(&frame.bytes, 30, 50), [255, 255, 255, 255]);
    assert_eq!(
        pixel(&frame.bytes, 120, 50),
        rgba(Palette::default().placeholder)
    );
}

#[test]
fn the_prompt_is_above_a_client_node_and_the_frame() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let cover = node(2, "panel", (0, 0, 200, 100));
    let scene = window(vec![cover], trusted_with_prompt());
    let frame = draw(&engine, &scene).unwrap();
    let palette = Palette::default();
    assert_eq!(pixel(&frame.bytes, 52, 32), rgba(palette.trusted));
    assert_eq!(pixel(&frame.bytes, 20, 80), rgba(palette.area));
}

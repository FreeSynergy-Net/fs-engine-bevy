//! Rows of the clip around the safe zone: nothing of a client node is drawn inside it.
//!
//! Pattern: Pure rows.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, plan, trusted, window, with_text};
use fs_core_compositor_scene::AiMark;
use fs_engine_bevy::{Area, Origin, Paint, outside, overlaps};

fn area(x: i32, y: i32, width: u32, height: u32) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn an_area_apart_from_the_zone_is_kept_whole() {
    let zone = area(0, 0, 10, 10);
    assert_eq!(outside(area(20, 20, 5, 5), zone), [area(20, 20, 5, 5)]);
    assert!(
        !overlaps(area(10, 0, 5, 5), zone),
        "touching is not overlapping"
    );
}

#[test]
fn an_area_inside_the_zone_leaves_nothing() {
    assert_eq!(outside(area(2, 2, 3, 3), area(0, 0, 10, 10)), []);
}

#[test]
fn an_area_across_the_zone_leaves_the_bands_around_it() {
    let pieces = outside(area(0, 0, 100, 100), area(0, 0, 100, 20));
    assert_eq!(pieces, [area(0, 20, 100, 80)]);
    let hole = outside(area(0, 0, 30, 30), area(10, 10, 10, 10));
    let covered: u32 = hole.iter().map(|piece| piece.width * piece.height).sum();
    assert_eq!(covered, 30 * 30 - 10 * 10, "the four bands add up");
    assert!(
        hole.iter()
            .all(|piece| !overlaps(*piece, area(10, 10, 10, 10)))
    );
}

#[test]
fn a_client_area_over_the_safe_zone_is_cut_in_the_plan() {
    let cover = node(2, "panel", (0, 0, 200, 100));
    let plan = plan(&window(vec![cover], trusted(AiMark::Absent))).unwrap();
    let zone = area(0, 0, 200, 20);
    for item in &plan.items {
        if matches!(item.origin, Origin::Client(_)) {
            assert!(!overlaps(item.area, zone), "{item:?}");
        }
    }
}

#[test]
fn a_text_that_touches_the_safe_zone_is_not_drawn() {
    let touching = with_text(node(2, "label", (0, 10, 80, 20)), "Under the bar");
    let apart = with_text(node(3, "label", (0, 40, 80, 20)), "Below the bar");
    let plan = plan(&window(vec![touching, apart], trusted(AiMark::Absent))).unwrap();
    let texts: Vec<_> = plan
        .items
        .iter()
        .filter_map(|item| match (&item.paint, item.origin) {
            (Paint::Text { text, .. }, Origin::Client(_)) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["Below the bar"]);
}

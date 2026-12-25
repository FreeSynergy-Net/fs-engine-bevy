//! The clip of the client tree around the safe zone: nothing of a client node is drawn inside the safe zone (the engine duty
//! `ClipClientToOutside` of the draw order).
//!
//! Pattern: Pure function (rectangle minus rectangle).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::plan::Area;

fn right(area: Area) -> i64 {
    i64::from(area.x) + i64::from(area.width)
}

fn bottom(area: Area) -> i64 {
    i64::from(area.y) + i64::from(area.height)
}

/// Whether two areas share at least one pixel.
#[must_use]
pub fn overlaps(a: Area, b: Area) -> bool {
    i64::from(a.x) < right(b)
        && i64::from(b.x) < right(a)
        && i64::from(a.y) < bottom(b)
        && i64::from(b.y) < bottom(a)
}

fn band(left: i64, top: i64, right: i64, bottom: i64) -> Option<Area> {
    let width = u32::try_from(right - left).ok().filter(|w| *w > 0)?;
    let height = u32::try_from(bottom - top).ok().filter(|h| *h > 0)?;
    Some(Area {
        x: i32::try_from(left).ok()?,
        y: i32::try_from(top).ok()?,
        width,
        height,
    })
}

/// The parts of `area` outside `zone`: the area itself when they do not overlap, up to four bands otherwise (none when the zone
/// covers the area).
#[must_use]
pub fn outside(area: Area, zone: Area) -> Vec<Area> {
    if !overlaps(area, zone) {
        return vec![area];
    }
    let (left, top, edge, floor) = (
        i64::from(area.x),
        i64::from(area.y),
        right(area),
        bottom(area),
    );
    let (zone_left, zone_top) = (i64::from(zone.x).max(left), i64::from(zone.y).max(top));
    let (zone_right, zone_floor) = (right(zone).min(edge), bottom(zone).min(floor));
    [
        band(left, top, edge, zone_top),
        band(left, zone_floor, edge, floor),
        band(left, zone_top, zone_left, zone_floor),
        band(zone_right, zone_top, edge, zone_floor),
    ]
    .into_iter()
    .flatten()
    .collect()
}

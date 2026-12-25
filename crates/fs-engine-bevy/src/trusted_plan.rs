//! The items of the trusted layer. They come only from the `TrustedLayer` of the checked scene (the contract lets a client send
//! one only on the connection of the compositor); no client value reaches this file except through that layer.
//!
//! Pattern: Builder (a pure function per step).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_scene::{AiMark, DrawStep, Scene};

use crate::mapping::area_of;
use crate::palette::Palette;
use crate::plan::{Area, Origin, Paint, PlanItem, TrustedPart};

/// The size of the AI mark square in pixels.
const MARK_SIDE: u32 = 12;

fn item(part: TrustedPart, area: Area, paint: Paint) -> PlanItem {
    PlanItem {
        origin: Origin::Trusted(part),
        area,
        paint,
    }
}

fn caption(part: TrustedPart, area: Area, text: &str, palette: &Palette) -> PlanItem {
    let paint = Paint::Text {
        text: text.to_owned(),
        color: palette.trusted_text,
        size: palette.text_size,
    };
    item(part, area, paint)
}

fn offset(base: i32, delta: u32) -> i32 {
    base.saturating_add(i32::try_from(delta).unwrap_or(i32::MAX))
}

/// The items of one trusted step (a client step gives none).
pub(crate) fn trusted_items(step: DrawStep, scene: &Scene, palette: &Palette) -> Vec<PlanItem> {
    let layer = &scene.trusted;
    let fill = |part, area| item(part, area, Paint::Fill(palette.trusted));
    match step {
        DrawStep::ClipClientToOutside(_) | DrawStep::Node(_) => Vec::new(),
        DrawStep::TrustedFrame => layer.frame().map_or_else(Vec::new, |face| {
            let area = area_of(face.geometry);
            vec![
                fill(TrustedPart::Frame, area),
                caption(TrustedPart::Frame, area, face.program.as_str(), palette),
            ]
        }),
        DrawStep::TrustedAiMark => {
            let zone = layer.safe_zone().map(area_of);
            match (layer.ai_mark(), zone) {
                (Some(AiMark::Present), Some(zone)) => {
                    let side = |length: u32| MARK_SIDE.min(length);
                    let mark = Area {
                        x: offset(zone.x, zone.width.saturating_sub(MARK_SIDE)),
                        y: zone.y,
                        width: side(zone.width),
                        height: side(zone.height),
                    };
                    vec![item(
                        TrustedPart::AiMark,
                        mark,
                        Paint::Fill(palette.ai_mark),
                    )]
                }
                _ => Vec::new(),
            }
        }
        DrawStep::TrustedSafeZone => layer
            .safe_zone()
            .map(area_of)
            .map_or_else(Vec::new, |zone| {
                let line = Area {
                    x: zone.x,
                    y: offset(zone.y, zone.height.saturating_sub(1)),
                    width: zone.width,
                    height: 1,
                };
                vec![item(
                    TrustedPart::SafeZone,
                    line,
                    Paint::Fill(palette.trusted_text),
                )]
            }),
        DrawStep::TrustedPrompt => layer.prompt().map_or_else(Vec::new, |prompt| {
            let area = area_of(prompt.geometry);
            vec![
                fill(TrustedPart::Prompt, area),
                caption(TrustedPart::Prompt, area, prompt.title.as_str(), palette),
            ]
        }),
    }
}

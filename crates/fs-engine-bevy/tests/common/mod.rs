//! Builders shared by the rows.
//!
//! Pattern: Test builder.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(dead_code)]

use std::sync::Arc;

use fs_core_engine::{
    AiMark, BlockName, DisplayText, FrameFace, Geometry, IconName, LookName, Node, NodeId,
    PictureName, PromptFace, PromptKind, Scene, SlotName, SlotValue, TrustedLayer,
};
use fs_core_engine::{ConnectionAudience, DrawTarget, EngineDraw};
use fs_engine_bevy::{
    AdapterChoice, BevyEngine, Bitmap, BlockTable, EngineLimits, EngineSettings, Mapping,
    NoPictures, Palette, PictureSource, WorldPlan, plan_scene,
};

pub fn geometry(x: i32, y: i32, width: u32, height: u32) -> Geometry {
    Geometry::new(x, y, width, height).unwrap()
}

pub fn node(id: u64, block: &str, area: (i32, i32, u32, u32)) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).unwrap(),
        geometry(area.0, area.1, area.2, area.3),
    )
}

pub fn with_text(node: Node, text: &str) -> Node {
    node.with_slot(
        SlotName::parse("label").unwrap(),
        SlotValue::Text(DisplayText::new(text).unwrap()),
    )
}

pub fn with_picture(node: Node, name: &str) -> Node {
    node.with_slot(
        SlotName::parse("picture").unwrap(),
        SlotValue::Picture(PictureName::parse(name).unwrap()),
    )
}

pub fn trusted(ai: AiMark) -> TrustedLayer {
    let face = FrameFace {
        program: DisplayText::new("Tasks").unwrap(),
        icon: IconName::parse("tasks").unwrap(),
        geometry: geometry(0, 0, 200, 20),
    };
    TrustedLayer::new(face, ai, geometry(0, 0, 200, 20), None)
}

pub fn scene(root: Node, trusted: TrustedLayer) -> Scene {
    Scene::new(LookName::parse("default").unwrap(), root, trusted)
}

/// A window of 200 by 100 with the given children and a trusted layer.
pub fn window(children: Vec<Node>, trusted: TrustedLayer) -> Scene {
    let root = children
        .into_iter()
        .fold(node(1, "window", (0, 0, 200, 100)), Node::with_child);
    scene(root, trusted)
}

/// The engine on a software adapter, or `None` with the reason printed (the row then returns early).
pub fn engine_or_skip() -> Option<BevyEngine> {
    engine_with(Arc::new(NoPictures))
}

/// The same with a picture source.
pub fn engine_with(pictures: Arc<dyn PictureSource>) -> Option<BevyEngine> {
    if cfg!(windows) {
        println!("SKIPPED: the software adapter of Windows draws only the clear colour (card 23)");
        return None;
    }
    let settings = EngineSettings {
        adapter: AdapterChoice::Software,
        ..EngineSettings::default()
    };
    match BevyEngine::start(settings, pictures) {
        Ok(engine) => Some(engine),
        Err(unavailable) => {
            println!(
                "SKIPPED: no graphics adapter in this environment: {}",
                unavailable.reason
            );
            None
        }
    }
}

/// The color of one pixel of a PNG frame.
pub fn pixel(png_bytes: &[u8], x: u32, y: u32) -> [u8; 4] {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png_bytes))
        .read_info()
        .unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    let at = ((y * info.width + x) * 4) as usize;
    [buffer[at], buffer[at + 1], buffer[at + 2], buffer[at + 3]]
}

pub fn plan_with(
    scene: &fs_core_engine::Scene,
    audience: ConnectionAudience,
    limits: &EngineLimits,
    pictures: &dyn PictureSource,
) -> Result<WorldPlan, fs_core_engine::SceneRefusal> {
    let mapping = Mapping {
        blocks: &BlockTable::default(),
        limits,
        palette: &Palette::default(),
        pictures,
    };
    plan_scene(scene.check_for(audience)?, &mapping)
}

pub fn plan(scene: &fs_core_engine::Scene) -> Result<WorldPlan, fs_core_engine::SceneRefusal> {
    plan_with(
        scene,
        ConnectionAudience::Compositor,
        &EngineLimits::default(),
        &NoPictures,
    )
}

pub struct Big;

impl PictureSource for Big {
    fn resolve(&self, _: &PictureName) -> Option<Bitmap> {
        Bitmap::new(300, 300, vec![0; 300 * 300 * 4])
    }
}

pub struct OnePicture;

impl PictureSource for OnePicture {
    fn resolve(&self, name: &PictureName) -> Option<Bitmap> {
        (name.as_str() == "logo")
            .then(|| Bitmap::new(2, 2, vec![255; 16]))
            .flatten()
    }
}

/// Draws a scene as the compositor connection would: the host checks first, the engine draws.
pub fn draw(
    engine: &BevyEngine,
    scene: &Scene,
) -> Result<fs_core_engine::Frame, fs_core_engine::SceneRefusal> {
    draw_for(engine, DrawTarget(1), scene)
}

/// The same for a chosen target.
pub fn draw_for(
    engine: &BevyEngine,
    target: DrawTarget,
    scene: &Scene,
) -> Result<fs_core_engine::Frame, fs_core_engine::SceneRefusal> {
    engine.draw(target, scene.check_for(ConnectionAudience::Compositor)?)
}

/// A trusted layer with an open prompt of 100 by 40 at (50, 30).
pub fn trusted_with_prompt() -> TrustedLayer {
    let face = FrameFace {
        program: DisplayText::new("Tasks").unwrap(),
        icon: IconName::parse("tasks").unwrap(),
        geometry: geometry(0, 0, 200, 20),
    };
    let prompt = PromptFace {
        kind: PromptKind::Vault,
        title: DisplayText::new("Unlock").unwrap(),
        geometry: geometry(50, 30, 100, 40),
    };
    TrustedLayer::new(face, AiMark::Absent, geometry(0, 0, 200, 20), Some(prompt))
}

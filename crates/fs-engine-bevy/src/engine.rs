//! The engine: `EngineDraw` of the compositor draw contract, drawn headless with Bevy. Order of work in `draw`: the contract check
//! (the host calls `check_for` first; then the limits), the mapping to a plan (pure, no GPU), the render on the render thread, the PNG encode.
//!
//! Pattern: Port implementation (`EngineDraw`) around a foreign renderer behind a thread.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::Arc;

use fs_core_engine::{
    CheckedScene, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities, EngineDraw,
    EngineFailure, EngineProfile, Frame, FrameFormat, LookName, MaxSize, NodeId, RawInput, Routed,
    SceneCode, SceneEvent, SceneRefusal, SetText, TrustedEvent, engine_failed, refuse,
};

use crate::encode::encode_png;
use crate::events::EventQueue;
use crate::failure::{encode_failed, refusal_for};
use crate::headless::RenderFailure;
use crate::mapping::{Mapping, plan_scene};
use crate::picture::PictureSource;
use crate::settings::EngineSettings;
use crate::worker::Worker;

/// The engine could not start: no graphics adapter (or the render thread did not come up).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineUnavailable {
    /// What the renderer said.
    pub reason: String,
}

impl EngineUnavailable {
    /// The refusal for a host that draws anyway: `engine-failed` with the word `DeviceLost` (no adapter); the reason text stays out.
    #[must_use]
    pub fn refusal(&self) -> SceneRefusal {
        engine_failed(EngineFailure::DeviceLost)
    }
}

/// The Bevy engine (headless offscreen, one frame per `draw`).
pub struct BevyEngine {
    settings: EngineSettings,
    pictures: Arc<dyn PictureSource>,
    worker: Worker,
    events: EventQueue,
}

impl BevyEngine {
    /// Starts the engine: creates the graphics adapter and the render thread.
    ///
    /// # Errors
    /// [`EngineUnavailable`] when no adapter can be created.
    pub fn start(
        settings: EngineSettings,
        pictures: Arc<dyn PictureSource>,
    ) -> Result<Self, EngineUnavailable> {
        let worker =
            Worker::start(settings.adapter.clone()).map_err(|failure| EngineUnavailable {
                reason: match failure {
                    RenderFailure::NoAdapter(text) => text,
                    RenderFailure::NoFrame | RenderFailure::Empty | RenderFailure::Stopped => {
                        "the renderer gave no frame at start".to_owned()
                    }
                },
            })?;
        Ok(Self {
            settings,
            pictures,
            worker,
            events: EventQueue::new(),
        })
    }

    /// The name of the graphics adapter that renders.
    #[must_use]
    pub fn adapter_name(&self) -> &str {
        self.worker.adapter_name()
    }

    /// Routes an input the host read for `target` with the routing function of the contract and queues the result for `deliver_client`
    /// or `deliver_trusted`. `None` when the target drew no frame yet.
    #[must_use]
    pub fn input(&self, target: DrawTarget, input: RawInput) -> Option<Routed> {
        self.events.route(target, input)
    }
}

/// The one look this engine draws in: it has no theme of its own yet, only the palette of its settings (card).
const LOOK: &str = "default";

impl EngineDraw for BevyEngine {
    fn capabilities(&self) -> EngineCapabilities {
        let limits = &self.settings.limits;
        EngineCapabilities {
            blocks: self.settings.blocks.names(),
            max_size: MaxSize {
                width: limits.max_width(),
                height: limits.max_height(),
            },
            formats: vec![FrameFormat::Png],
            looks: vec![LookName::parse(LOOK).expect("a look name")],
            profile: EngineProfile::default(),
        }
    }

    /// Draws the scene. A render failure after the adapter was created is answered as `engine-failed` with one closed
    /// `EngineFailure` word (no text of the failure); `size-unsupported` stays for a scene that asks for more than the capabilities.
    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let mapping = Mapping {
            blocks: &self.settings.blocks,
            limits: &self.settings.limits,
            palette: &self.settings.palette,
            pictures: self.pictures.as_ref(),
        };
        self.capabilities().check_look(scene.scene())?;
        let plan = plan_scene(scene, &mapping)?;
        let pixels = self
            .worker
            .render(plan)
            .map_err(|failure| refusal_for(&failure))?;
        let bytes = encode_png(&pixels).ok_or_else(encode_failed)?;
        self.events.remember(target, scene.scene());
        Ok(Frame {
            format: FrameFormat::Png,
            width: pixels.width,
            height: pixels.height,
            bytes,
        })
    }

    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.events.take_client(target)
    }

    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        if audience != ConnectionAudience::Compositor {
            return Err(refuse(SceneCode::TrustedEventsNeedCompositorAudience));
        }
        Ok(self.events.take_trusted(target))
    }

    /// A drawn scene has no editable text in this engine (it only draws): the host's text is not kept, and nothing says whether the node
    /// exists (the contract: an unknown node is a no-op, no refusal).
    fn set_text(
        &self,
        _target: DrawTarget,
        _node: NodeId,
        _text: SetText,
    ) -> Result<(), SceneRefusal> {
        Ok(())
    }

    /// A headless engine has no pointer: the shape is ignored.
    fn set_cursor(&self, _target: DrawTarget, _cursor: Cursor) {}

    /// The window is gone: the scene and the queues of the target are dropped.
    fn forget(&self, target: DrawTarget) {
        self.events.forget(target);
    }
}

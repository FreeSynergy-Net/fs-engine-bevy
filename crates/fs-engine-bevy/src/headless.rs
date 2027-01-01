//! The headless Bevy app: no window, no winit, the update loop pumped by hand (so the host decides when a frame runs and Bevy's
//! windowed update modes never apply), one offscreen texture per frame read back to the CPU.
//!
//! Pattern: Adapter around a foreign app (owned by one thread; see `worker.rs`).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

use bevy::app::SubApps;
use bevy::app::TerminalCtrlCHandlerPlugin;
use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::{RenderAdapterInfo, RenderDevice};
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::{ExitCondition, WindowPlugin};

use crate::field_editor::{
    FieldCommand, FieldReading, geometry, queue_edits, read, replace_text, spawn_editor,
};
use crate::marks::{PlacedMark, spawn_marks};
use crate::plan::WorldPlan;
use crate::settings::AdapterChoice;
use crate::world::spawn_plan;

/// Frames pumped before the screenshot so text layout and uploads are done.
const WARMUP_FRAMES: u32 = 3;
/// Frames pumped after the edits of a field, so the editor has applied them.
const EDIT_FRAMES: u32 = 2;
/// Frames waited at most for the screenshot to arrive.
const CAPTURE_FRAMES: u32 = 16;

/// The pixels of one rendered frame (red, green, blue, alpha; row by row).
pub struct RenderedPixels {
    /// The width in pixels.
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
    /// The pixel bytes.
    pub bytes: Vec<u8>,
}

/// Why no frame came back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderFailure {
    /// No adapter could be created; the text is what the renderer said.
    NoAdapter(String),
    /// The screenshot did not arrive within the frame budget (a timeout).
    NoFrame,
    /// The screenshot arrived without pixel data (an empty read-back).
    Empty,
    /// The render thread is gone (a panic inside the renderer was caught and ended it).
    Stopped,
}

/// The app that renders plans.
pub struct Headless {
    apps: SubApps,
    fields: HashMap<(u64, u64), Entity>,
    /// The keys of the editors that had a frame to lay out since they were made.
    laid_out: HashSet<(u64, u64)>,
    /// The text size the editors lay out with: the palette text size.
    text_size: f32,
}

impl Headless {
    /// Starts the app and the renderer. This panics inside Bevy when no adapter exists; the panic is caught and answered.
    ///
    /// # Errors
    /// [`RenderFailure::NoAdapter`] when the renderer could not start.
    pub fn start(choice: &AdapterChoice, text_size: f32) -> Result<Self, RenderFailure> {
        let settings = WgpuSettings {
            force_fallback_adapter: matches!(choice, AdapterChoice::Software),
            adapter_name: match choice {
                AdapterChoice::Named(name) => Some(name.clone()),
                _ => None,
            },
            ..default()
        };
        let built = catch_unwind(AssertUnwindSafe(|| {
            let mut app = App::new();
            app.add_plugins(
                DefaultPlugins
                    .set(WindowPlugin {
                        primary_window: None,
                        exit_condition: ExitCondition::DontExit,
                        ..default()
                    })
                    .set(RenderPlugin {
                        render_creation: RenderCreation::Automatic(Box::new(settings)),
                        synchronous_pipeline_compilation: true,
                        ..default()
                    })
                    // A library never installs a signal handler.
                    .disable::<TerminalCtrlCHandlerPlugin>(),
            );
            app.finish();
            app.cleanup();
            std::mem::take(app.sub_apps_mut())
        }));
        let started = built
            .map(|apps| Self {
                apps,
                fields: HashMap::new(),
                laid_out: HashSet::new(),
                text_size,
            })
            .map_err(|why| RenderFailure::NoAdapter(panic_text(why.as_ref())))?;
        // Bevy falls back to another adapter when the named one is missing; a named adapter is a request, so that is refused here.
        if let AdapterChoice::Named(wanted) = choice {
            let got = started.adapter_name();
            if !got.to_lowercase().contains(&wanted.to_lowercase()) {
                return Err(RenderFailure::NoAdapter(format!(
                    "no adapter named `{wanted}`; the renderer chose `{got}`"
                )));
            }
        }
        Ok(started)
    }

    /// The name of the adapter that renders (for example `llvmpipe (LLVM 23.1.6, 256 bits)`).
    #[must_use]
    pub fn adapter_name(&self) -> String {
        self.apps
            .main
            .world()
            .get_resource::<RenderAdapterInfo>()
            .map_or_else(String::new, |info| info.name.clone())
    }

    fn pump(&mut self) {
        self.apps.update();
        if let Some(device) = self.apps.main.world().get_resource::<RenderDevice>() {
            let _ = device.wgpu_device().poll(PollType::Wait {
                submission_index: None,
                timeout: None,
            });
        }
    }

    /// Edits the field `key`: the editor is made with `initial` when it does not exist yet; a `set` text replaces the text first (the cursor
    /// at `cursor` or at the end); then the commands are applied. Answers what the editor holds, `None` when it is gone.
    pub fn edit_field(
        &mut self,
        key: (u64, u64),
        initial: &str,
        set: Option<(&str, Option<usize>)>,
        commands: &[FieldCommand],
    ) -> Option<FieldReading> {
        let text_size = self.text_size;
        let world = self.apps.main.world_mut();
        let entity = *self
            .fields
            .entry(key)
            .or_insert_with(|| spawn_editor(world, initial, text_size));
        if let Some((text, cursor)) = set {
            replace_text(world, entity, text, cursor);
        }
        queue_edits(world, entity, commands);
        for _ in 0..EDIT_FRAMES {
            self.pump();
        }
        read(self.apps.main.world(), entity)
    }

    /// Drops every editor of a draw target (the window is gone), also those made only to place a caret.
    pub fn forget_target(&mut self, target: u64) {
        let keys: Vec<(u64, u64)> = self
            .fields
            .keys()
            .chain(self.laid_out.iter())
            .filter(|(window, _)| *window == target)
            .copied()
            .collect();
        self.forget_fields(&keys);
    }

    /// Drops the editors of the fields in `keys` (the window is gone).
    pub fn forget_fields(&mut self, keys: &[(u64, u64)]) {
        for key in keys {
            self.laid_out.remove(key);
            if let Some(entity) = self.fields.remove(key) {
                self.apps.main.world_mut().despawn(entity);
            }
        }
    }

    /// The rectangles of the caret and the selection of each mark of the plan: the editor of the field is made (and kept) when the field was
    /// never edited; a secret gets a short lived editor of four dots (its caret is after the last dot, whatever the real cursor is).
    fn place_marks(&mut self, plan: &WorldPlan, target: u64) -> Vec<PlacedMark> {
        let mut placed = Vec::new();
        for mark in &plan.fields {
            let key = (target, mark.node.value());
            let world = self.apps.main.world_mut();
            let (entity, temporary) = if mark.masked {
                (spawn_editor(world, &mark.value, mark.size), true)
            } else if let Some(entity) = self.fields.get(&key) {
                (*entity, false)
            } else {
                let entity = spawn_editor(world, &mark.value, mark.size);
                self.fields.insert(key, entity);
                (entity, false)
            };
            if temporary || !self.laid_out.contains(&key) {
                for _ in 0..EDIT_FRAMES {
                    self.pump();
                }
                if !temporary {
                    self.laid_out.insert(key);
                }
            }
            if let Some((caret, selection)) = geometry(self.apps.main.world(), entity) {
                placed.push(PlacedMark {
                    mark: mark.clone(),
                    caret,
                    selection,
                });
            }
            if temporary {
                self.apps.main.world_mut().despawn(entity);
            }
        }
        placed
    }

    /// Renders a plan to pixels.
    ///
    /// # Errors
    /// [`RenderFailure::NoFrame`] when the frame did not come back, [`RenderFailure::Empty`] when it had no pixels.
    pub fn render(
        &mut self,
        plan: &WorldPlan,
        target: u64,
    ) -> Result<RenderedPixels, RenderFailure> {
        let placed = self.place_marks(plan, target);
        let mut texture =
            Image::new_target_texture(plan.width, plan.height, TextureFormat::Rgba8UnormSrgb, None);
        texture.asset_usage = RenderAssetUsages::RENDER_WORLD;
        let handle = self
            .apps
            .main
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(texture);
        let mut spawned = spawn_plan(
            self.apps.main.world_mut(),
            plan,
            RenderTarget::from(handle.clone()),
        );
        spawned.extend(spawn_marks(self.apps.main.world_mut(), plan, &placed));
        for _ in 0..WARMUP_FRAMES {
            self.pump();
        }
        let slot: Arc<Mutex<Option<Image>>> = Arc::new(Mutex::new(None));
        let sink = Arc::clone(&slot);
        self.apps
            .main
            .world_mut()
            .spawn(Screenshot::image(handle))
            .observe(move |captured: On<ScreenshotCaptured>| {
                if let Ok(mut held) = sink.lock() {
                    *held = Some(captured.image.clone());
                }
            });
        let mut image = None;
        for _ in 0..CAPTURE_FRAMES {
            self.pump();
            image = slot.lock().ok().and_then(|mut held| held.take());
            if image.is_some() {
                break;
            }
        }
        for entity in spawned {
            self.apps.main.world_mut().despawn(entity);
        }
        let image = image.ok_or(RenderFailure::NoFrame)?;
        let bytes = image.data.ok_or(RenderFailure::Empty)?;
        Ok(RenderedPixels {
            width: image.texture_descriptor.size.width,
            height: image.texture_descriptor.size.height,
            bytes,
        })
    }
}

fn panic_text(why: &(dyn std::any::Any + Send)) -> String {
    why.downcast_ref::<String>()
        .cloned()
        .or_else(|| why.downcast_ref::<&str>().map(|text| (*text).to_owned()))
        .unwrap_or_else(|| "the renderer stopped without a message".to_owned())
}

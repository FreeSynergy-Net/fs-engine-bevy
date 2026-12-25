//! The input side: the engine remembers the last scene of each target, routes a raw input with the ONE routing function of the
//! contract (`route_input`) and queues the result. Client gestures and trusted gestures wait in separate queues; the node id of an
//! event always comes from the scene (never from the caller), so no id is invented and a trusted event never reaches a client.
//!
//! Pattern: Queue (two bounded lists behind a lock, drained by the two `deliver` calls).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::Mutex;

use fs_core_compositor_scene::{
    DrawTarget, RawInput, Routed, Scene, SceneEvent, TrustedEvent, route_input,
};

/// The most events kept per queue between two `deliver` calls; older ones are dropped first.
pub const EVENTS_CODE_CEILING: usize = 4096;

#[derive(Default)]
struct Inner {
    scenes: HashMap<DrawTarget, Scene>,
    client: Vec<SceneEvent>,
    trusted: Vec<TrustedEvent>,
}

/// The last scene of every target and the events routed since the last `deliver`.
#[derive(Default)]
pub struct EventQueue {
    inner: Mutex<Inner>,
}

fn push<T>(queue: &mut Vec<T>, event: T) {
    if queue.len() >= EVENTS_CODE_CEILING {
        queue.remove(0);
    }
    queue.push(event);
}

impl EventQueue {
    /// An empty queue.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Remembers the scene a target drew last (replaces the earlier one of that target).
    pub fn remember(&self, target: DrawTarget, scene: &Scene) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.scenes.insert(target, scene.clone());
        }
    }

    /// Routes an input on the last scene of `target` and queues the result; `None` when the target drew nothing yet.
    #[must_use]
    pub fn route(&self, target: DrawTarget, input: RawInput) -> Option<Routed> {
        let mut inner = self.inner.lock().ok()?;
        let routed = route_input(inner.scenes.get(&target)?, input);
        match routed.clone() {
            Routed::Client(event) => push(&mut inner.client, event),
            Routed::Trusted(event) => push(&mut inner.trusted, event),
            Routed::Dropped => {}
        }
        Some(routed)
    }

    /// The gestures on client nodes since the last call, in order.
    #[must_use]
    pub fn take_client(&self) -> Vec<SceneEvent> {
        self.inner
            .lock()
            .map(|mut inner| std::mem::take(&mut inner.client))
            .unwrap_or_default()
    }

    /// The gestures on the trusted layer since the last call, in order.
    #[must_use]
    pub fn take_trusted(&self) -> Vec<TrustedEvent> {
        self.inner
            .lock()
            .map(|mut inner| std::mem::take(&mut inner.trusted))
            .unwrap_or_default()
    }
}

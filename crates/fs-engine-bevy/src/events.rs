//! The input side: the engine remembers the last scene of each target, routes a raw input with the ONE routing function of the
//! contract (`route_input`) and queues the result. Queues are keyed by [`DrawTarget`]: a target takes only its own events, and an
//! unknown target answers an empty list. Client gestures and trusted gestures wait in separate queues; the node id of an event always
//! comes from the scene (never from the caller), so no id is invented and a trusted event never reaches a client.
//!
//! Pattern: Queue (per target two bounded lists behind a lock, drained by the two `deliver` calls).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::Mutex;

use fs_core_engine::{DrawTarget, RawInput, Routed, Scene, SceneEvent, TrustedEvent, route_input};

/// The most events kept per queue between two `deliver` calls; older ones are dropped first.
pub const EVENTS_CODE_CEILING: usize = 4096;

struct Slot {
    scene: Scene,
    client: Vec<SceneEvent>,
    trusted: Vec<TrustedEvent>,
}

#[derive(Default)]
struct Inner {
    targets: HashMap<DrawTarget, Slot>,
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

    /// Drops the scene and both queues of `target` (the window is gone); an unknown target is a no-op.
    pub fn forget(&self, target: DrawTarget) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.targets.remove(&target);
        }
    }

    /// Remembers the scene a target drew last (replaces the earlier one of that target).
    pub fn remember(&self, target: DrawTarget, scene: &Scene) {
        if let Ok(mut inner) = self.inner.lock() {
            match inner.targets.get_mut(&target) {
                Some(slot) => slot.scene = scene.clone(),
                None => {
                    inner.targets.insert(
                        target,
                        Slot {
                            scene: scene.clone(),
                            client: Vec::new(),
                            trusted: Vec::new(),
                        },
                    );
                }
            }
        }
    }

    /// Routes an input on the last scene of `target` and queues the result; `None` when the target drew nothing yet.
    #[must_use]
    pub fn route(&self, target: DrawTarget, input: RawInput) -> Option<Routed> {
        let mut inner = self.inner.lock().ok()?;
        let slot = inner.targets.get_mut(&target)?;
        let routed = route_input(&slot.scene, input);
        match routed.clone() {
            Routed::Client(event) => push(&mut slot.client, event),
            Routed::Trusted(event) => push(&mut slot.trusted, event),
            Routed::Dropped => {}
        }
        Some(routed)
    }

    /// The gestures on client nodes of `target` since the last call, in order; empty for an unknown target.
    #[must_use]
    pub fn take_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.take(target, |slot| std::mem::take(&mut slot.client))
    }

    /// The gestures on the trusted layer of `target` since the last call, in order; empty for an unknown target.
    #[must_use]
    pub fn take_trusted(&self, target: DrawTarget) -> Vec<TrustedEvent> {
        self.take(target, |slot| std::mem::take(&mut slot.trusted))
    }

    fn take<T>(&self, target: DrawTarget, drain: impl FnOnce(&mut Slot) -> Vec<T>) -> Vec<T> {
        self.inner
            .lock()
            .ok()
            .and_then(|mut inner| inner.targets.get_mut(&target).map(drain))
            .unwrap_or_default()
    }
}

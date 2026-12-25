//! The render thread: the Bevy app lives on ONE thread of its own (it is not `Send`-safe to share); the engine sends it plans and
//! gets pixels back. A panic inside Bevy while rendering ends only this thread and answers `Stopped`.
//!
//! Pattern: Actor (a thread with a mailbox).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};
use std::thread;

use crate::headless::{Headless, RenderFailure, RenderedPixels};
use crate::plan::WorldPlan;
use crate::settings::AdapterChoice;

type Reply = Sender<Result<RenderedPixels, RenderFailure>>;

/// A handle to the render thread.
pub struct Worker {
    jobs: Mutex<Sender<(WorldPlan, Reply)>>,
    adapter: String,
}

impl Worker {
    /// Starts the thread and the renderer on it.
    ///
    /// # Errors
    /// [`RenderFailure::NoAdapter`] when the renderer could not start.
    pub fn start(choice: AdapterChoice) -> Result<Self, RenderFailure> {
        let (jobs, mailbox) = channel::<(WorldPlan, Reply)>();
        let (ready, started) = channel();
        let spawned = thread::Builder::new()
            .name("fs-engine-bevy-render".to_owned())
            .spawn(move || match Headless::start(&choice) {
                Err(failure) => {
                    let _ = ready.send(Err(failure));
                }
                Ok(mut headless) => {
                    let _ = ready.send(Ok(headless.adapter_name()));
                    while let Ok((plan, reply)) = mailbox.recv() {
                        let _ = reply.send(headless.render(&plan));
                    }
                }
            });
        if spawned.is_err() {
            return Err(RenderFailure::NoAdapter(
                "the render thread did not start".to_owned(),
            ));
        }
        let adapter = started.recv().unwrap_or_else(|_| {
            Err(RenderFailure::NoAdapter(
                "the render thread ended at start".to_owned(),
            ))
        })?;
        Ok(Self {
            jobs: Mutex::new(jobs),
            adapter,
        })
    }

    /// The name of the adapter the thread renders with.
    #[must_use]
    pub fn adapter_name(&self) -> &str {
        &self.adapter
    }

    /// Renders a plan on the thread and waits for the pixels.
    ///
    /// # Errors
    /// [`RenderFailure::Stopped`] when the thread is gone, or the failure of the render itself.
    pub fn render(&self, plan: WorldPlan) -> Result<RenderedPixels, RenderFailure> {
        let (reply, answer) = channel();
        self.jobs
            .lock()
            .map_err(|_| RenderFailure::Stopped)?
            .send((plan, reply))
            .map_err(|_| RenderFailure::Stopped)?;
        answer.recv().map_err(|_| RenderFailure::Stopped)?
    }
}

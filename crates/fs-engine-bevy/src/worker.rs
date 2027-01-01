//! The render thread: the Bevy app lives on ONE thread of its own (it is not `Send`-safe to share); the engine sends it plans and
//! gets pixels back. A panic inside Bevy while rendering ends only this thread and answers `Stopped`.
//!
//! Pattern: Actor (a thread with a mailbox).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};
use std::thread;

use crate::field_editor::{FieldCommand, FieldReading};
use crate::headless::{Headless, RenderFailure, RenderedPixels};
use crate::plan::WorldPlan;
use crate::settings::AdapterChoice;

type Reply = Sender<Result<RenderedPixels, RenderFailure>>;

/// What the render thread is asked to do: draw a plan, edit a field, or drop the editors of a window.
enum Job {
    Render(WorldPlan, u64, Reply),
    Edit(Box<EditJob>, Sender<Option<FieldReading>>),
    Forget(Vec<(u64, u64)>),
    ForgetTarget(u64),
}

/// One edit of a field: the key, the text the editor starts with, a text the host set (and its cursor), and the commands.
struct EditJob {
    key: (u64, u64),
    initial: String,
    set: Option<(String, Option<usize>)>,
    commands: Vec<FieldCommand>,
}

/// A handle to the render thread.
pub struct Worker {
    jobs: Mutex<Sender<Job>>,
    adapter: String,
}

impl Worker {
    /// Starts the thread and the renderer on it.
    ///
    /// # Errors
    /// [`RenderFailure::NoAdapter`] when the renderer could not start.
    pub fn start(choice: AdapterChoice, text_size: f32) -> Result<Self, RenderFailure> {
        let (jobs, mailbox) = channel::<Job>();
        let (ready, started) = channel();
        let spawned = thread::Builder::new()
            .name("fs-engine-bevy-render".to_owned())
            .spawn(move || match Headless::start(&choice, text_size) {
                Err(failure) => {
                    let _ = ready.send(Err(failure));
                }
                Ok(mut headless) => {
                    let _ = ready.send(Ok(headless.adapter_name()));
                    while let Ok(job) = mailbox.recv() {
                        match job {
                            Job::Render(plan, target, reply) => {
                                let _ = reply.send(headless.render(&plan, target));
                            }
                            Job::Edit(job, reply) => {
                                let set = job.set.as_ref().map(|(text, at)| (text.as_str(), *at));
                                let _ = reply.send(headless.edit_field(
                                    job.key,
                                    &job.initial,
                                    set,
                                    &job.commands,
                                ));
                            }
                            Job::Forget(keys) => headless.forget_fields(&keys),
                            Job::ForgetTarget(target) => headless.forget_target(target),
                        }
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
    pub fn render(&self, plan: WorldPlan, target: u64) -> Result<RenderedPixels, RenderFailure> {
        let (reply, answer) = channel();
        self.jobs
            .lock()
            .map_err(|_| RenderFailure::Stopped)?
            .send(Job::Render(plan, target, reply))
            .map_err(|_| RenderFailure::Stopped)?;
        answer.recv().map_err(|_| RenderFailure::Stopped)?
    }

    /// Edits a field on the thread; `None` when the editor is gone.
    ///
    /// # Errors
    /// [`RenderFailure::Stopped`] when the thread is gone.
    pub fn edit_field(
        &self,
        key: (u64, u64),
        initial: &str,
        set: Option<(&str, Option<usize>)>,
        commands: Vec<FieldCommand>,
    ) -> Result<Option<FieldReading>, RenderFailure> {
        let (reply, answer) = channel();
        let job = EditJob {
            key,
            initial: initial.to_owned(),
            set: set.map(|(text, at)| (text.to_owned(), at)),
            commands,
        };
        self.jobs
            .lock()
            .map_err(|_| RenderFailure::Stopped)?
            .send(Job::Edit(Box::new(job), reply))
            .map_err(|_| RenderFailure::Stopped)?;
        answer.recv().map_err(|_| RenderFailure::Stopped)
    }

    /// Drops every editor of a draw target on the thread (the window is gone); a stopped thread has none.
    pub fn forget_target(&self, target: u64) {
        if let Ok(jobs) = self.jobs.lock() {
            let _ = jobs.send(Job::ForgetTarget(target));
        }
    }

    /// Drops the editors with these keys (the window is gone); a stopped thread has none.
    pub fn forget_fields(&self, keys: Vec<(u64, u64)>) {
        if let Ok(jobs) = self.jobs.lock() {
            let _ = jobs.send(Job::Forget(keys));
        }
    }
}

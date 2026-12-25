//! Long work in the background: scans and removals. Every job runs on its own thread, tells
//! how far it is, and can be cancelled.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{EngineError, ErrorCode};

/// The random name of one job.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct JobId(String);

/// How a job ended without an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    /// It did all its work.
    Finished,
    /// The user stopped it. The rows sent so far are not the whole list.
    Cancelled,
}

/// What a job tells the interface. The last message is always `Done` or `Failed`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum JobEvent {
    /// How many entries are finished so far.
    Progress {
        /// The count so far.
        checked: u64,
    },
    /// Rows that were found since the last message.
    Partial {
        /// The rows, in the form of the feature.
        rows: Vec<serde_json::Value>,
    },
    /// The job ended.
    Done {
        /// How it ended.
        outcome: Outcome,
    },
    /// The job stopped because of an error.
    Failed {
        /// The error.
        error: EngineError,
    },
}

/// Given to the work of a job, to report and to see if it should stop.
pub struct JobContext {
    cancelled: Arc<AtomicBool>,
    send: Box<dyn Fn(JobEvent) + Send + Sync>,
}

impl JobContext {
    /// For work on the thread of the caller, such as in the command line. It cannot be cancelled.
    pub fn here(send: impl Fn(JobEvent) + Send + Sync + 'static) -> Self {
        Self {
            cancelled: Arc::default(),
            send: Box::new(send),
        }
    }

    /// True after the user pressed Cancel. Work must look at this often and then return.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    /// Tells how many entries were looked at so far.
    pub fn progress(&self, checked: u64) {
        (self.send)(JobEvent::Progress { checked });
    }

    /// Sends rows as soon as they are found.
    pub fn partial(&self, rows: Vec<serde_json::Value>) {
        (self.send)(JobEvent::Partial { rows });
    }
}

type Running = Arc<Mutex<HashMap<JobId, Arc<AtomicBool>>>>;

/// The jobs that are running.
#[derive(Default)]
pub struct Jobs {
    running: Running,
}

impl Jobs {
    /// Starts work on its own thread and returns at once.
    ///
    /// # Errors
    ///
    /// `Internal` if the system gives no thread.
    pub fn start(
        &self,
        send: impl Fn(JobEvent) + Send + Sync + 'static,
        work: impl FnOnce(&JobContext) -> Result<(), EngineError> + Send + 'static,
    ) -> Result<JobId, EngineError> {
        let id = JobId(Uuid::new_v4().to_string());
        let cancelled = Arc::new(AtomicBool::new(false));
        lock(&self.running).insert(id.clone(), Arc::clone(&cancelled));

        let context = JobContext {
            cancelled,
            send: Box::new(send),
        };
        let (thread_id, running) = (id.clone(), Arc::clone(&self.running));
        let spawned = thread::Builder::new()
            .name("phu-job".into())
            .spawn(move || {
                let last = run(&context, work);
                // First off the list: whoever sees the last message can rely on the job being gone.
                lock(&running).remove(&thread_id);
                (context.send)(last);
            });
        if let Err(error) = spawned {
            lock(&self.running).remove(&id);
            return Err(EngineError::new(ErrorCode::Internal, error.to_string()));
        }
        Ok(id)
    }

    /// Asks a job to stop. It ends soon after with `Done` and `Cancelled`.
    ///
    /// # Errors
    ///
    /// `JobNotFound` if the job has ended or never existed.
    pub fn cancel(&self, id: &JobId) -> Result<(), EngineError> {
        match lock(&self.running).get(id) {
            Some(cancelled) => {
                cancelled.store(true, Ordering::Relaxed);
                Ok(())
            }
            None => Err(EngineError::new(ErrorCode::JobNotFound, id.0.clone())),
        }
    }
}

/// Runs the work and turns every way it can end into the last message.
fn run(
    context: &JobContext,
    work: impl FnOnce(&JobContext) -> Result<(), EngineError>,
) -> JobEvent {
    match catch_unwind(AssertUnwindSafe(|| work(context))) {
        Ok(Ok(())) if context.is_cancelled() => JobEvent::Done {
            outcome: Outcome::Cancelled,
        },
        Ok(Ok(())) => JobEvent::Done {
            outcome: Outcome::Finished,
        },
        Ok(Err(error)) => JobEvent::Failed { error },
        Err(_) => JobEvent::Failed {
            error: EngineError::new(ErrorCode::Internal, "the job panicked"),
        },
    }
}

/// The map only holds flags, so it is still good after a panic somewhere else.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, channel};
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    const WAIT: Duration = Duration::from_secs(10);

    fn start(
        jobs: &Jobs,
        work: impl FnOnce(&JobContext) -> Result<(), EngineError> + Send + 'static,
    ) -> (JobId, Receiver<JobEvent>) {
        let (sender, receiver) = channel();
        let id = jobs
            .start(move |event| drop(sender.send(event)), work)
            .unwrap();
        (id, receiver)
    }

    #[test]
    fn a_job_reports_in_order_and_is_then_gone() {
        let jobs = Jobs::default();
        let (id, events) = start(&jobs, |job| {
            job.progress(1);
            job.partial(vec![json!({ "name": "Example" })]);
            Ok(())
        });
        let all: Vec<_> = events.iter().collect();
        assert_eq!(
            all,
            [
                JobEvent::Progress { checked: 1 },
                JobEvent::Partial {
                    rows: vec![json!({ "name": "Example" })]
                },
                JobEvent::Done {
                    outcome: Outcome::Finished
                },
            ]
        );
        assert_eq!(jobs.cancel(&id).unwrap_err().code, ErrorCode::JobNotFound);
    }

    #[test]
    fn a_cancelled_job_stops_and_says_so_and_others_go_on() {
        let jobs = Jobs::default();
        let until_cancelled = |job: &JobContext| {
            while !job.is_cancelled() {
                thread::sleep(Duration::from_millis(1));
            }
            Ok(())
        };
        let (first, first_events) = start(&jobs, until_cancelled);
        let (second, second_events) = start(&jobs, until_cancelled);

        jobs.cancel(&first).unwrap();
        let cancelled = JobEvent::Done {
            outcome: Outcome::Cancelled,
        };
        assert_eq!(first_events.recv_timeout(WAIT).unwrap(), cancelled);
        assert!(second_events.try_recv().is_err());

        jobs.cancel(&second).unwrap();
        assert_eq!(second_events.recv_timeout(WAIT).unwrap(), cancelled);
    }

    #[test]
    fn an_error_is_the_last_message() {
        let error = EngineError::new(ErrorCode::Internal, "no");
        let expected = error.clone();
        let (_, events) = start(&Jobs::default(), move |_| Err(error));
        assert_eq!(
            events.iter().collect::<Vec<_>>(),
            [JobEvent::Failed { error: expected }]
        );
    }

    #[test]
    fn a_panic_ends_the_job_and_not_the_app() {
        let jobs = Jobs::default();
        let (id, events) = start(&jobs, |_| panic!("on purpose, for the test"));
        let JobEvent::Failed { error } = events.recv_timeout(WAIT).unwrap() else {
            panic!("the job did not fail");
        };
        assert_eq!(error.code, ErrorCode::Internal);
        assert!(jobs.cancel(&id).is_err());
    }
}

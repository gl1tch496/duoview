use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
};

use serde::Serialize;
use tauri::{PackageInfo, async_runtime::JoinHandle, ipc::Channel};
use tokio::sync::{oneshot, watch};

use crate::{
    devices::{Phone, qr::QrCode},
    error::{Problem, Result},
    settings::{self, Settings},
};

/// What the connection is doing. Keep in sync with `Connection` in `src/types/device.ts`.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(
    tag = "state",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum Connection {
    #[default]
    Idle,
    /// The QR code is on screen.
    Pairing {
        url: String,
        qr: QrCode,
    },
    /// A phone scanned the code and waits for a yes or no on the computer.
    Approval {
        phone: Phone,
    },
    Connecting {
        phone: Phone,
    },
    Connected {
        phone: Phone,
        stats: Option<Stats>,
    },
}

/// Measured about once a second. Keep in sync with `Stats` in `src/types/device.ts`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub width: u32,
    pub height: u32,
    pub frames_per_second: u32,
    pub kilobits_per_second: u32,
    /// The time a packet takes to the phone and back.
    pub round_trip_ms: Option<u32>,
    pub hardware_encoder: bool,
}

/// Everything the UI needs to follow. `problem` explains why a connection ended.
#[derive(Debug, Clone, Default)]
struct Status {
    connection: Connection,
    problem: Option<Problem>,
}

/// What the UI receives. Keep in sync with `Update` in `src/types/device.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct Update {
    connection: Connection,
    problem: Option<Problem>,
    /// Sent along because the phone can change them too.
    settings: Settings,
}

#[derive(Default)]
struct Inner {
    status: Status,
    settings: Settings,
    watcher: Option<Channel<Update>>,
    /// The running pairing or stream. Aborting it stops everything it started.
    task: Option<JoinHandle<()>>,
    /// Goes up with each task, so an old one cannot change the status.
    generation: u64,
    approval: Option<oneshot::Sender<bool>>,
}

/// Values shared by all commands for as long as the app runs.
pub struct AppState {
    pub name: String,
    pub version: String,
    settings_file: PathBuf,
    /// Lets a running stream follow the settings.
    settings: watch::Sender<Settings>,
    inner: Mutex<Inner>,
}

impl AppState {
    pub fn new(package: &PackageInfo, settings_file: PathBuf) -> Self {
        let settings = settings::load(&settings_file);
        Self {
            name: package.name.clone(),
            version: package.version.to_string(),
            settings: watch::Sender::new(settings.clone()),
            settings_file,
            inner: Mutex::new(Inner {
                settings,
                ..Inner::default()
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn watch_settings(&self) -> watch::Receiver<Settings> {
        self.settings.subscribe()
    }

    pub fn update_settings(&self, settings: Settings) -> Result<()> {
        let mut inner = self.lock();
        settings::save(&self.settings_file, &settings)?;
        inner.settings = settings.clone();
        inner.send();
        self.settings.send_replace(settings);
        Ok(())
    }

    /// Sends the current status and every later change to the UI.
    pub fn watch(&self, channel: Channel<Update>) {
        let mut inner = self.lock();
        inner.watcher = Some(channel);
        inner.send();
    }

    /// Stops what is running and starts a new task, which gets its generation.
    pub fn start(&self, spawn: impl FnOnce(u64) -> JoinHandle<()>) {
        let mut inner = self.lock();
        inner.stop();
        inner.publish(Status::default());
        inner.task = Some(spawn(inner.generation));
    }

    pub fn stop(&self) {
        let mut inner = self.lock();
        inner.stop();
        inner.publish(Status::default());
    }

    /// Changes the status, unless the task that asks has been replaced.
    pub fn publish(&self, generation: u64, connection: Connection, problem: Option<Problem>) {
        let mut inner = self.lock();
        if inner.generation == generation {
            inner.publish(Status {
                connection,
                problem,
            });
        }
    }

    /// Asks the user about a phone. The receiver fails if they cancel.
    pub fn ask(&self, generation: u64, phone: Phone) -> oneshot::Receiver<bool> {
        let (sender, receiver) = oneshot::channel();
        let mut inner = self.lock();
        if inner.generation == generation {
            inner.approval = Some(sender);
            inner.publish(Status {
                connection: Connection::Approval { phone },
                problem: None,
            });
        }
        receiver
    }

    pub fn answer(&self, allow: bool) {
        if let Some(approval) = self.lock().approval.take() {
            let _ = approval.send(allow);
        }
    }
}

impl Inner {
    fn stop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
        self.approval = None;
        self.generation += 1;
    }

    fn publish(&mut self, status: Status) {
        self.status = status;
        self.send();
    }

    fn send(&self) {
        if let Some(watcher) = &self.watcher {
            let _ = watcher.send(Update {
                connection: self.status.connection.clone(),
                problem: self.status.problem.clone(),
                settings: self.settings.clone(),
            });
        }
    }
}

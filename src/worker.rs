use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::mouse::{BatteryStatus, Mouse, config};

const POLLING_DURATION: Duration = Duration::from_secs(5);
const RECONNECT_DURATION: Duration = Duration::from_secs(3);
const MISSING_POLL_LIMIT: u8 = 3u8;

#[derive(Debug)]
pub enum MouseEvent {
    Connected { name: String },
    Disconnected,
    BatteryUpdate(BatteryStatus),
    Error,
}

#[derive(Debug)]
pub enum WorkerCommand {
    Shutdown,
}

pub fn spawn_mouse_worker(
    configs: Vec<config::MouseConfig>,
    emit: impl Fn(MouseEvent) -> bool + Send + 'static,
    command_rx: mpsc::Receiver<WorkerCommand>,
) -> std::io::Result<thread::JoinHandle<()>> {
    thread::Builder::new()
        .name("mouse worker".to_string())
        .spawn(move || run_mouse_worker(&configs, &emit, command_rx))
}

enum PollResult {
    Reconnect,
    Shutdown,
}

fn run_mouse_worker(
    configs: &[config::MouseConfig],
    emit: &impl Fn(MouseEvent) -> bool,
    command_rx: mpsc::Receiver<WorkerCommand>,
) {
    let mut disconnected = false;

    loop {
        let ms = match Mouse::connect(&configs) {
            Ok(Some(ms)) => {
                disconnected = false;
                ms
            }
            Ok(None) => {
                if !disconnected {
                    tracing::info!("mouse disconnected");
                    if !emit(MouseEvent::Disconnected) {
                        return;
                    };
                    disconnected = true;
                }

                if wait_or_shutdown(&command_rx, RECONNECT_DURATION) {
                    return;
                }

                continue;
            }
            Err(e) => {
                tracing::error!(error = %e, "mouse connect");
                if !emit(MouseEvent::Error) {
                    return;
                }

                if wait_or_shutdown(&command_rx, RECONNECT_DURATION) {
                    return;
                }

                continue;
            }
        };

        let name = ms.name();
        tracing::info!(name = %name, "mouse connected");
        if !emit(MouseEvent::Connected { name }) {
            return;
        };

        match poll_mouse(&ms, emit, &command_rx) {
            PollResult::Reconnect => {
                drop(ms);

                if wait_or_shutdown(&command_rx, RECONNECT_DURATION) {
                    return;
                }
            }
            PollResult::Shutdown => return,
        }
    }
}

fn poll_mouse(
    ms: &Mouse,
    emit: &impl Fn(MouseEvent) -> bool,
    command_rx: &mpsc::Receiver<WorkerCommand>,
) -> PollResult {
    let mut disconnected = false;
    let mut missing_polls = 0u8;

    loop {
        match ms.get_battery_status() {
            Ok(Some(status)) => {
                tracing::debug!(
                    level = status.level,
                    charging = status.charging,
                    "Battery status"
                );

                missing_polls = 0;
                disconnected = false;

                if !emit(MouseEvent::BatteryUpdate(status)) {
                    return PollResult::Shutdown;
                }
            }
            Ok(None) => {
                missing_polls = missing_polls.saturating_add(1);

                if missing_polls > MISSING_POLL_LIMIT && !disconnected {
                    tracing::info!("mouse battery status unavailable");

                    if !emit(MouseEvent::Disconnected) {
                        return PollResult::Shutdown;
                    }
                    disconnected = true;
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "mouse pool");
                if !emit(MouseEvent::Error) {
                    return PollResult::Shutdown;
                }
                return PollResult::Reconnect;
            }
        }

        if wait_or_shutdown(command_rx, POLLING_DURATION) {
            return PollResult::Shutdown;
        }
    }
}

fn wait_or_shutdown(command_rx: &mpsc::Receiver<WorkerCommand>, timeout: Duration) -> bool {
    match command_rx.recv_timeout(timeout) {
        Ok(WorkerCommand::Shutdown) => true,
        Err(mpsc::RecvTimeoutError::Timeout) => false,
        Err(mpsc::RecvTimeoutError::Disconnected) => true,
    }
}

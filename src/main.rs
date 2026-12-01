#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use std::sync::mpsc;

use winit::event_loop::EventLoop;

use crate::worker::{WorkerCommand, spawn_mouse_worker};

mod logger;
mod mouse;
mod ui;
mod worker;

fn main() -> Result<(), Box<dyn Error>> {
    let _log_guard = logger::init()?;

    let configs = mouse::config::load()?;
    if configs.is_empty() {
        tracing::error!("devices config is empty");
        return Err("devices config is empty".into());
    }

    let event_loop = EventLoop::<ui::AppEvent>::with_user_event().build()?;

    let ui_proxy = event_loop.create_proxy();
    let wrk_proxy = event_loop.create_proxy();

    let (command_tx, command_rx) = mpsc::channel::<WorkerCommand>();
    let shutdown_tx = command_tx.clone();

    let wrk = spawn_mouse_worker(
        configs,
        move |event| wrk_proxy.send_event(ui::AppEvent::Mouse(event)).is_ok(),
        command_rx,
    )?;

    let mut app = ui::App::new(ui_proxy, command_tx)?;

    tracing::info!("Application started");

    let result = event_loop.run_app(&mut app);

    let _ = shutdown_tx.send(WorkerCommand::Shutdown);

    if let Err(e) = wrk.join() {
        tracing::error!("worker error = {:?}", e);
    };

    result?;

    tracing::info!("Application stopped");

    Ok(())
}

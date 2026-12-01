use std::error::Error;
use std::fmt::Write as _;
use std::sync::mpsc;

use tray_icon::{
    TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem},
};

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoopProxy},
    window::WindowId,
};

use super::icon::{IconCache, IconState};
use crate::mouse::BatteryStatus;
use crate::worker::{MouseEvent, WorkerCommand};

pub enum AppEvent {
    Mouse(MouseEvent),
    Exit,
}

#[derive(Debug, PartialEq, Eq)]
enum MouseState {
    Connected(Option<BatteryStatus>),
    Disconnected,
    Reconnecting,
}

pub struct App {
    tray: Option<TrayIcon>,
    event_loop_proxy: EventLoopProxy<AppEvent>,
    command_tx: mpsc::Sender<WorkerCommand>,

    mouse_state: MouseState,
    mouse_name: String,
    tooltip: String,
    icons: IconCache,
    current_icon_state: Option<IconState>,
}

impl App {
    pub fn new(
        event_loop_proxy: EventLoopProxy<AppEvent>,
        command_tx: mpsc::Sender<WorkerCommand>,
    ) -> Result<Self, Box<dyn Error>> {
        Ok(App {
            tray: None,
            event_loop_proxy,
            command_tx,
            mouse_state: MouseState::Disconnected,
            mouse_name: "Disconnected".to_string(),
            tooltip: String::with_capacity(64),
            icons: IconCache::new()?,
            current_icon_state: None,
        })
    }

    fn update_tray(&mut self) {
        if let Some(tray) = &self.tray {
            self.tooltip.clear();

            let (title, status) = match &self.mouse_state {
                MouseState::Connected(status) => (self.mouse_name.as_str(), status.as_ref()),
                MouseState::Disconnected => ("Disconnected", None),
                MouseState::Reconnecting => ("Reconnecting...", None),
            };
            self.tooltip.push_str(title);

            match status {
                Some(status) => {
                    write!(&mut self.tooltip, " = {}%", status.level)
                        .expect("writing to String cannot fail");

                    if status.charging {
                        self.tooltip.push_str(" (charging)");
                    }
                }
                None if matches!(self.mouse_state, MouseState::Connected(None)) => {
                    self.tooltip.push_str(" = Waiting...");
                }
                None => {}
            };
            if let Err(e) = tray.set_tooltip(Some(self.tooltip.as_str())) {
                tracing::error!(error = %e, "failed on update tooltip");
            }

            let state = IconState::from_status(status);
            if self.current_icon_state == Some(state) {
                return;
            }

            let icon = self.icons.get(&state);
            if let Err(e) = tray.set_icon(Some(icon)) {
                tracing::error!(error = %e, "failed on update icon");
            } else {
                self.current_icon_state = Some(state);
            }
        }
    }
}

impl ApplicationHandler<AppEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.tray.is_none() {
            let menu = Menu::new();
            let exit_item = MenuItem::with_id("exit", "Exit", true, None);
            if let Err(e) = menu.append(&exit_item) {
                tracing::error!(error = %e, "failed on create menu error");
                event_loop.exit();
                return;
            };

            let event_loop_proxy = self.event_loop_proxy.clone();

            let exit_item_id = exit_item.id().clone();
            MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
                if event.id == exit_item_id {
                    let _ = event_loop_proxy.send_event(AppEvent::Exit);
                }
            }));

            let initial_state = IconState::from_status(None);

            match TrayIconBuilder::new()
                .with_icon(self.icons.get(&initial_state))
                .with_tooltip("MCHOSE battery status")
                .with_menu(Box::new(menu))
                .build()
            {
                Ok(i) => {
                    self.tray = Some(i);
                    self.current_icon_state = Some(initial_state);
                    self.update_tray();
                }
                Err(e) => {
                    tracing::error!(error = %e, "failed on set tray icon");
                    event_loop.exit();
                    return;
                }
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        _event: WindowEvent,
    ) {
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
        match event {
            AppEvent::Exit => {
                let _ = self.command_tx.send(WorkerCommand::Shutdown);
                event_loop.exit();
                return;
            }
            AppEvent::Mouse(MouseEvent::BatteryUpdate(status)) => {
                let new_state = MouseState::Connected(Some(status));

                if self.mouse_state == new_state {
                    return;
                }

                self.mouse_state = new_state;
            }
            AppEvent::Mouse(MouseEvent::Disconnected) => {
                self.mouse_state = MouseState::Disconnected;
            }
            AppEvent::Mouse(MouseEvent::Connected { name }) => {
                self.mouse_name = name;
                self.mouse_state = MouseState::Connected(None);
            }
            AppEvent::Mouse(MouseEvent::Error) => {
                self.mouse_state = MouseState::Reconnecting;
            }
        }
        self.update_tray();
    }
}

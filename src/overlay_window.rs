use crate::device_discovery::DiscoveredDevice;
use crate::settings::Settings;
use crate::tray::TrayApp;
use crate::ui_wake::UiWake;
use crate::window_icons::WindowIconTextures;

use eframe::egui;
use std::sync::atomic::Ordering;
use std::time::Instant;

mod connection_flow;
mod settings_sync;
mod state;
mod ui_overlay;
mod ui_settings;
mod ui_toast;
use state::{
    AppConnectionState, ConnectDraftState, ConnectionDraft, SessionState, SettingsState, UiState,
};

pub struct OverlayApp {
    tray: TrayApp,
    ui_wake: UiWake,
    ui: UiState,
    settings: SettingsState,
    session: SessionState,
    connect: ConnectDraftState,
    window_icon_textures: Option<WindowIconTextures>,
}

impl OverlayApp {
    pub fn new(
        tray: TrayApp,
        ui_wake: UiWake,
        base_settings: Settings,
        available_devices: Vec<DiscoveredDevice>,
        manual_visible: std::sync::Arc<std::sync::atomic::AtomicBool>,
        force_settings: std::sync::Arc<std::sync::atomic::AtomicBool>,
        force_connect: std::sync::Arc<std::sync::atomic::AtomicBool>,
        force_disconnect: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> Self {
        let mut app = Self {
            tray,
            ui_wake,
            ui: UiState {
                settings_visible: false,
                settings_error: None,
                settings_warning: None,
                toast: None,
                mouse_passthrough: None,
                manual_visible,
                force_settings,
                force_connect,
                force_disconnect,
                #[cfg(target_os = "macos")]
                macos_maximized: false,
                #[cfg(target_os = "macos")]
                macos_spaces_configured: false,
                file_dialog: egui_file_dialog::FileDialog::new(),
            },
            settings: SettingsState {
                active: base_settings.clone(),
                draft: base_settings,
            },
            session: SessionState {
                connection: AppConnectionState::Disconnected,
                has_connected: false,
                connected_definition: None,
                layout_names: Vec::new(),
                active_layout_name: String::new(),
                draft_layout_name: String::new(),
                keymap_fetched_at: None,
            },
            connect: ConnectDraftState {
                available_devices,
                selected_device_index: None,
                draft: ConnectionDraft::Via {
                    json_path: String::new(),
                },
                pending_connect: None,
            },
            window_icon_textures: None,
        };

        if let Some(spec) = app.settings.active.default_connection.clone() {
            if let Some(idx) =
                crate::device_discovery::index_for_spec(&app.connect.available_devices, &spec)
            {
                app.select_device(idx);
            }
            if app.settings.active.auto_connect_on_launch {
                app.begin_connect_with_spec(spec);
            }
        }

        app.sync_tray_menu();

        if app.settings.active.default_connection.is_none() {
            app.show_toast(
                "Open Settings from the tray menu to choose a keyboard".to_string(),
                std::time::Duration::from_secs(8),
            );
        }

        app
    }

    pub(super) fn sync_tray_menu(&self) {
        self.tray
            .sync_connection_menu(self.can_connect(), self.can_disconnect());
    }

    fn can_connect(&self) -> bool {
        if self.connect.pending_connect.is_some() {
            return false;
        }
        if matches!(
            self.session.connection,
            AppConnectionState::Connected { .. }
        ) {
            return false;
        }
        self.settings.active.default_connection.is_some()
            || self.connect.selected_device_index.is_some()
    }

    fn can_disconnect(&self) -> bool {
        matches!(
            self.session.connection,
            AppConnectionState::Connected { .. }
        ) && self.connect.pending_connect.is_none()
    }

    fn poll_tray_commands(&mut self) {
        if self.ui.force_connect.swap(false, Ordering::Relaxed) {
            self.connect_from_tray();
        }
        if self.ui.force_disconnect.swap(false, Ordering::Relaxed) {
            self.disconnect_user();
        }
    }

    fn sync_mouse_passthrough(&mut self, ctx: &egui::Context) {
        // Passthrough when idle so the desktop stays usable. Disable while Settings
        // is open so the window chrome (close button) and controls receive clicks.
        let mouse_passthrough = !self.ui.settings_visible;
        if self.ui.mouse_passthrough == Some(mouse_passthrough) {
            return;
        }

        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(
            mouse_passthrough,
        ));
        self.ui.mouse_passthrough = Some(mouse_passthrough);
    }

    fn schedule_overlay_hide_repaint(&self, ctx: &egui::Context) {
        if self.ui.settings_visible {
            return;
        }

        let AppConnectionState::Connected { keyboard } = &self.session.connection else {
            return;
        };

        let mut min_delay: Option<std::time::Duration> = None;

        if let Some(time_to_hide) = keyboard
            .time_to_hide_overlay
            .lock()
            .unwrap()
            .as_ref()
            .copied()
        {
            if let Some(delay) = time_to_hide.checked_duration_since(Instant::now()) {
                min_delay = Some(delay);
            }
        }

        if let Some(highlight_delay) = keyboard.get_highlight_timeout() {
            min_delay = Some(min_delay.map_or(highlight_delay, |min| min.min(highlight_delay)));
        }

        if let Some(delay) = min_delay {
            ctx.request_repaint_after(delay);
        }
    }
}

impl eframe::App for OverlayApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx();

        #[cfg(target_os = "macos")]
        if !self.ui.macos_spaces_configured {
            if crate::macos_window::configure_all_spaces(frame) {
                self.ui.macos_spaces_configured = true;
            }
        }

        // On macOS, with_maximized(true) doesn't work for undecorated transparent
        // Explicitly size the window to fill the monitor on the first frame.
        #[cfg(target_os = "macos")]
        if !self.ui.macos_maximized {
            if let Some(monitor_size) = ctx.input(|i| i.viewport().monitor_size) {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(0.0, 0.0)));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(monitor_size));
                self.ui.macos_maximized = true;
            }
        }

        if self.ui.force_settings.swap(false, Ordering::Relaxed) {
            self.ui.settings_visible = !self.ui.settings_visible;
        }

        self.poll_tray_commands();

        if let AppConnectionState::Connected { keyboard } = &self.session.connection {
            if keyboard.is_disconnected() {
                self.disconnect_device_lost();
            }
        }

        self.poll_connect_result();
        self.sync_tray_menu();

        self.apply_live_visual_settings();
        self.apply_live_layout_settings();
        self.ui.file_dialog.update(ctx);

        if let Some(path) = self.ui.file_dialog.take_picked() {
            if let ConnectionDraft::Via { json_path } = &mut self.connect.draft {
                *json_path = path.to_string_lossy().to_string();
            }
            self.connect_from_ui();
        }

        if self.window_icon_textures.is_none() {
            self.window_icon_textures = Some(WindowIconTextures::load(ctx));
        }
        let icon_textures = self.window_icon_textures.as_ref();

        if let AppConnectionState::Connected { keyboard } = &self.session.connection {
            if self.overlay_visible() {
                self.draw_overlay_window(ctx, keyboard, icon_textures);
            }
        }

        if self.ui.settings_visible {
            self.draw_settings_window(ctx);
        }

        self.draw_toast(ctx);

        if self.ui.settings_visible {
            if let Some(error_message) = self.ui.settings_error.clone() {
                egui::Window::new("Error")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label(error_message);
                        ui.add_space(10.0);
                        if ui.button("OK").clicked() {
                            self.ui.settings_error = None;
                        }
                    });
            }

            if let Some(warning_message) = self.ui.settings_warning.clone() {
                egui::Window::new("Notice")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label(warning_message);
                        ui.add_space(10.0);
                        if ui.button("OK").clicked() {
                            self.ui.settings_warning = None;
                        }
                    });
            }
        }

        self.sync_mouse_passthrough(ctx);
        self.schedule_overlay_hide_repaint(ctx);
    }
}

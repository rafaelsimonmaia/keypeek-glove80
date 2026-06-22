use image::load_from_memory;
use std::io::{Read, Write};
use std::process;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

#[cfg(target_os = "linux")]
use gtk;

const DEFAULT_TOOLTIP: &str = "KeyPeek";

fn create_icon() -> Icon {
    const ICON_BYTES: &[u8] = include_bytes!("../resources/icon.ico");

    let icon = load_from_memory(ICON_BYTES)
        .expect("Failed to load icon.")
        .into_rgba8();

    let (width, height) = icon.dimensions();
    Icon::from_rgba(icon.into_raw(), width, height).expect("Failed to create icon.")
}

fn send_socket_command(command: &str) {
    use interprocess::local_socket::{prelude::*, GenericNamespaced, Stream};

    const SOCKET_BASENAME: &str = "keypeek.sock";
    let socket_name = match SOCKET_BASENAME.to_ns_name::<GenericNamespaced>() {
        Ok(name) => name,
        Err(_) => return,
    };

    if let Ok(mut stream) = Stream::connect(socket_name) {
        let _ = stream.write_all(command.as_bytes());
        let _ = stream.flush();
        let mut buf = [0u8; 8];
        let _ = stream.read(&mut buf);
    }
}

pub struct TrayApp {
    pub icon: TrayIcon,
    connect: MenuItem,
    disconnect: MenuItem,
}

impl TrayApp {
    pub fn set_tooltip(&self, message: Option<&str>) {
        let tooltip = message.unwrap_or(DEFAULT_TOOLTIP);
        let _ = self.icon.set_tooltip(Some(tooltip.to_string()));
    }

    pub fn sync_connection_menu(&self, can_connect: bool, can_disconnect: bool) {
        self.connect.set_enabled(can_connect);
        self.disconnect.set_enabled(can_disconnect);
    }
}

pub fn create_tray_app() -> TrayApp {
    #[cfg(target_os = "linux")]
    gtk::init().expect("Failed to initialize GTK. Is a display available?");

    let connect = MenuItem::new("Connect", true, None);
    let disconnect = MenuItem::new("Disconnect", false, None);
    let settings = MenuItem::new("Settings", true, None);
    let toggle = MenuItem::new("Toggle Overlay", true, None);
    let quit = MenuItem::new("Quit", true, None);
    let menu = Menu::new();
    menu.append(&connect).expect("Failed to append menu item.");
    menu.append(&disconnect).expect("Failed to append menu item.");
    menu.append(&settings).expect("Failed to append menu item.");
    menu.append(&toggle).expect("Failed to append menu item.");
    menu.append(&quit).expect("Failed to append menu item.");

    let connect_id = connect.id().0.clone();
    let disconnect_id = disconnect.id().0.clone();
    let settings_id = settings.id().0.clone();
    let toggle_id = toggle.id().0.clone();
    let quit_id = quit.id().0.clone();

    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id.0 == connect_id {
            send_socket_command("connect");
        } else if event.id.0 == disconnect_id {
            send_socket_command("disconnect");
        } else if event.id.0 == settings_id {
            send_socket_command("settings");
        } else if event.id.0 == toggle_id {
            send_socket_command("toggle");
        } else if event.id.0 == quit_id {
            process::exit(0);
        }
    }));

    let icon = create_icon();

    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_tooltip(DEFAULT_TOOLTIP)
        .build()
        .unwrap();

    TrayApp {
        icon,
        connect,
        disconnect,
    }
}

use std::error::Error;
use std::io::{Read, Write};

use zmk_studio_api::proto::zmk::core;
use zmk_studio_api::transport::PlatformBleTransport;
use zmk_studio_api::StudioClient;

use crate::protocols::zmk_rpc::{normalize_ble_device_id, scan_ble_devices, scan_serial_ports};
use crate::zmk_keycode_labels::{binding_to_layout_key, BehaviorCatalog};

pub fn run_dump_keymap(serial: Option<&str>, ble: Option<&str>) -> Result<(), Box<dyn Error>> {
    if serial.is_some() && ble.is_some() {
        return Err("Pass only one of --serial or --ble.".into());
    }

    if let Some(device_id) = ble {
        return dump_via_ble(device_id);
    }

    let port = match serial {
        Some(p) => p.to_string(),
        None => {
            let ports = scan_serial_ports();
            if ports.is_empty() {
                return Err(
                    "No USB serial ports found. Use --ble <device-id> for Bluetooth.".into(),
                );
            }
            if ports.len() == 1 {
                ports[0].port_name.clone()
            } else {
                eprintln!("Available serial ports:");
                for p in &ports {
                    let product = p.product.as_deref().unwrap_or("?");
                    eprintln!("  {} ({}:{:04x} {})", p.port_name, p.vid, p.pid, product);
                }
                return Err("Multiple serial ports found; pass --serial explicitly.".into());
            }
        }
    };

    eprintln!("Connecting via serial to {port}...");
    let client = StudioClient::open_serial(&port)
        .map_err(|e| format!("Failed to open serial port '{port}': {e}"))?;
    dump_from_client(client)
}

fn dump_via_ble(device_id: &str) -> Result<(), Box<dyn Error>> {
    let device_id = normalize_ble_device_id(device_id);
    eprintln!("Connecting via BLE...");
    let client = StudioClient::<PlatformBleTransport>::open_ble(&device_id)
        .map_err(|e| format!("Failed to connect to BLE device: {e}"))?;
    dump_from_client(client)
}

fn dump_from_client<T: Read + Write>(
    mut client: StudioClient<T>,
) -> Result<(), Box<dyn Error>> {
    let lock_state = client.get_lock_state()?;
    if lock_state == core::LockState::ZmkStudioCoreLockStateLocked {
        return Err(
            "Device locked. Hold Magic-layer U (&studio_unlock) while connecting.".into(),
        );
    }

    eprintln!("\n=== Behaviors ===");
    let catalog = BehaviorCatalog::load(&mut client)?;
    let ids = client.list_all_behaviors()?;
    for id in ids {
        let details = client.get_behavior_details(id)?;
        let name = catalog.name(id as i32).unwrap_or("?");
        eprintln!("  {id:4}: {name} ({})", details.display_name);
    }

    let keymap = client.get_keymap()?;
    let layer_names: Vec<String> = keymap.layers.iter().map(|l| l.name.clone()).collect();

    eprintln!("\n=== Keymap ({} layers) ===", keymap.layers.len());
    for (layer_idx, layer) in keymap.layers.iter().enumerate() {
        let display = crate::zmk_keycode_labels::layer_display_name(
            layer_idx as u32,
            Some(layer.name.as_str()),
        );
        eprintln!("\nLayer {layer_idx}: {display} ({})", layer.name);

        for (pos, binding) in layer.bindings.iter().enumerate() {
            let behavior_name = catalog.name(binding.behavior_id).unwrap_or("?");
            let resolved = binding_to_layout_key(binding, &catalog, &layer_names, layer_idx);
            let label = resolved
                .map(|k| format_layout_key(&k))
                .unwrap_or_else(|| "?".to_string());
            eprintln!(
                "  [{pos:2}] {label:20}  (beh={behavior_name} p1={} p2={})",
                binding.param1, binding.param2
            );
        }
    }

    Ok(())
}

pub fn list_ble_devices() -> Result<(), Box<dyn Error>> {
    let devices = scan_ble_devices()?;
    if devices.is_empty() {
        eprintln!("No ZMK BLE devices found.");
        return Ok(());
    }
    eprintln!("ZMK BLE devices (copy id= value for --ble):");
    for d in devices {
        eprintln!("  {}  id={}", d.display_name, d.device_id);
    }
    Ok(())
}

fn format_layout_key(key: &crate::layout_key::LayoutKey) -> String {
    if let Some(hold) = &key.hold {
        if key.symbol.is_some() || !key.tap.is_empty() {
            return format!("{} / {}", hold.full, key.tap.full);
        }
        return hold.full.clone();
    }
    if let Some(sym) = &key.symbol {
        if key.tap.is_empty() {
            return sym.clone();
        }
        return format!("{sym} {}", key.tap.full);
    }
    key.tap.full.clone()
}

use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::key_matrix::KeyMatrix;
use crate::layout_key::LayoutKey;
use crate::protocols::{KeyboardLayout, KeyboardProtocol};
use crate::ui_wake::UiWake;

const KEYPEEK_LAYER_PACKET: u8 = 0xFF;
const KEYPEEK_KEY_PACKET: u8 = 0xF1;
const LAYER_0_MASK: u32 = 1;

fn keypeek_packet_offset(response: &[u8]) -> Option<usize> {
    for offset in 0..response.len().min(3) {
        match response[offset] {
            KEYPEEK_LAYER_PACKET | KEYPEEK_KEY_PACKET => return Some(offset),
            _ => {}
        }
    }
    None
}

fn has_active_momentary_layer(layer_state: u32) -> bool {
    layer_state & !LAYER_0_MASK != 0
}

pub struct Keyboard {
    pub layout: KeyboardLayout,
    pub layer_names: Vec<String>,
    pub time_to_hide_overlay: Arc<Mutex<Option<Instant>>>,
    matrix: Arc<Mutex<KeyMatrix>>,
    layer_state: Arc<Mutex<u32>>,
    default_layer_state: Arc<Mutex<u32>>,
    timeout_ms: Arc<Mutex<i64>>,
    pub show_on_layer_change: Arc<AtomicBool>,
    disconnected: Arc<std::sync::atomic::AtomicBool>,
}

impl Keyboard {
    pub fn new(
        protocol: Box<dyn KeyboardProtocol>,
        layout_name: String,
        timeout: i64,
        ui_wake: UiWake,
        manual_visible: Arc<std::sync::atomic::AtomicBool>,
    ) -> Result<Self, String> {
        let definition = protocol.get_layout_definition();

        let layout = definition
            .get_layout(&layout_name)
            .map_err(|_| "Failed to get layout".to_string())?;

        let layers = protocol
            .get_layer_count()
            .map_err(|e| format!("Failed to get layer count: {e}"))?;
        let layer_names = protocol.get_layer_names();

        let keys = protocol.read_all_keys(layers, definition.rows, definition.cols);
        let matrix = KeyMatrix::from_layout_keys(keys, definition.rows, definition.cols);

        let layer_state = Arc::new(Mutex::new(LAYER_0_MASK));
        let default_layer_state = Arc::new(Mutex::new(LAYER_0_MASK));
        let time_to_hide_overlay = Arc::new(Mutex::new(Some(Instant::now())));
        let timeout_ms = Arc::new(Mutex::new(timeout));
        let show_on_layer_change = Arc::new(AtomicBool::new(true));
        let matrix = Arc::new(Mutex::new(matrix));
        let disconnected = Arc::new(std::sync::atomic::AtomicBool::new(false));

        let keyboard = Keyboard {
            layout,
            layer_names,
            matrix: Arc::clone(&matrix),
            time_to_hide_overlay: Arc::clone(&time_to_hide_overlay),
            layer_state: Arc::clone(&layer_state),
            default_layer_state: Arc::clone(&default_layer_state),
            timeout_ms: Arc::clone(&timeout_ms),
            show_on_layer_change: Arc::clone(&show_on_layer_change),
            disconnected: Arc::clone(&disconnected),
        };

        let layer_state_clone = Arc::clone(&keyboard.layer_state);
        let default_layer_state_clone = Arc::clone(&keyboard.default_layer_state);
        let time_to_hide_clone = Arc::clone(&keyboard.time_to_hide_overlay);
        let timeout_clone = Arc::clone(&keyboard.timeout_ms);
        let show_on_layer_change_clone = Arc::clone(&show_on_layer_change);
        let matrix_clone = Arc::clone(&matrix);
        let manual_visible_clone = Arc::clone(&manual_visible);
        let disconnected_clone = Arc::clone(&disconnected);

        thread::spawn(move || {
            let mut error_count = 0;
            loop {
                match protocol.hid_read() {
                    Ok(response) => {
                        error_count = 0;
                        disconnected_clone.store(false, std::sync::atomic::Ordering::Relaxed);
                        if response.is_empty() {
                            continue;
                        }
                        let mut needs_repaint = false;
                        let Some(offset) = keypeek_packet_offset(&response) else {
                            continue;
                        };

                        if response[offset] == KEYPEEK_LAYER_PACKET {
                            let size = response.get(offset + 1).copied().unwrap_or(0) as usize;
                            let payload_start = offset + 2;

                            if size == 0 || size > 4 || response.len() < payload_start + 2 * size {
                                eprintln!(
                                    "Invalid layer packet (offset={offset}, size={size}, len={})",
                                    response.len()
                                );
                                continue;
                            }

                            let mut default_bytes = [0u8; 4];
                            default_bytes[..size]
                                .copy_from_slice(&response[payload_start..payload_start + size]);
                            let default_layer_state = u32::from_le_bytes(default_bytes);

                            let mut layer_bytes = [0u8; 4];
                            layer_bytes[..size].copy_from_slice(
                                &response[payload_start + size..payload_start + 2 * size],
                            );
                            let layer_state = u32::from_le_bytes(layer_bytes);

                            if show_on_layer_change_clone.load(Ordering::SeqCst) {
                                if has_active_momentary_layer(layer_state) {
                                    *time_to_hide_clone.lock().unwrap() = None;
                                } else {
                                    let timeout = *timeout_clone.lock().unwrap();
                                    if timeout < 0 {
                                        *time_to_hide_clone.lock().unwrap() = None;
                                    } else {
                                        let time_to_hide =
                                            Instant::now() + Duration::from_millis(timeout as u64);
                                        *time_to_hide_clone.lock().unwrap() = Some(time_to_hide);
                                    }
                                }
                            }

                            *layer_state_clone.lock().unwrap() = layer_state;
                            *default_layer_state_clone.lock().unwrap() = default_layer_state;
                            needs_repaint = true;
                        } else if response[offset] == KEYPEEK_KEY_PACKET {
                            let row = response.get(offset + 1).copied().unwrap_or(0) as usize;
                            let col = response.get(offset + 2).copied().unwrap_or(0) as usize;
                            let pressed = response.get(offset + 3).copied().unwrap_or(0) != 0;

                            if let Ok(mut mat) = matrix_clone.lock() {
                                if row < mat.pressed.len() && col < mat.pressed[0].len() {
                                    mat.set_pressed(row, col, pressed);
                                }
                            }

                            let manual =
                                manual_visible_clone.load(std::sync::atomic::Ordering::Relaxed);
                            let timeout_active = time_to_hide_clone
                                .lock()
                                .unwrap()
                                .as_ref()
                                .is_none_or(|time_to_hide| Instant::now() < *time_to_hide);

                            needs_repaint = manual || timeout_active;
                        }

                        if needs_repaint {
                            ui_wake.request_repaint();
                        }
                    }
                    Err(e) => {
                        error_count += 1;
                        if error_count == 1 {
                            eprintln!("HID Read Error: {}", e);
                        }

                        if error_count > 10 {
                            disconnected_clone.store(true, std::sync::atomic::Ordering::Relaxed);
                            ui_wake.request_repaint();
                        }

                        let delay = (100 * (1 << (error_count.min(6) - 1))).min(5000);
                        thread::sleep(Duration::from_millis(delay));
                    }
                }
            }
        });

        Ok(keyboard)
    }

    pub fn is_disconnected(&self) -> bool {
        self.disconnected
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn get_effective_key_layer(&self, row: usize, col: usize) -> (u8, bool) {
        let layer_state = *self.layer_state.lock().unwrap();
        let default_layer_state = *self.default_layer_state.lock().unwrap();
        let matrix = self.matrix.lock().unwrap();
        let num_layers = matrix.get_num_layers().min(32);

        // Track if there is any active momentary layer above the effective layer
        // (i.e, key should be shown as background key)
        let mut active_layer_above = false;

        for i in (1..num_layers).rev() {
            let layer_mask = 1u32 << (i as u32);
            let is_active_default_layer = (default_layer_state & layer_mask) != 0;
            let is_active_momentary_layer = (layer_state & layer_mask) != 0;
            if is_active_momentary_layer || is_active_default_layer {
                if !matrix.is_transparent(i, row, col) {
                    return (i as u8, is_active_default_layer && active_layer_above);
                }
            }
            active_layer_above |= is_active_momentary_layer;
        }

        (0, active_layer_above)
    }

    pub fn get_key(&self, layer: usize, row: usize, col: usize) -> Option<LayoutKey> {
        self.matrix
            .lock()
            .unwrap()
            .get_key(layer, row, col)
            .cloned()
    }

    pub fn is_key_pressed(&self, row: usize, col: usize) -> bool {
        self.matrix.lock().unwrap().is_pressed(row, col)
    }

    pub fn get_highlight_timeout(&self) -> Option<Duration> {
        self.matrix.lock().unwrap().get_min_highlight_timeout()
    }

    pub fn set_timeout(&self, timeout: i64) {
        *self.timeout_ms.lock().unwrap() = timeout;
    }

    pub fn set_layout(&mut self, layout: KeyboardLayout) {
        self.layout = layout;
    }
}

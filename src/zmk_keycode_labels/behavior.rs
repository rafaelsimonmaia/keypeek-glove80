use crate::layout_key::{KeycodeKind, Label, LayoutKey};
use zmk_studio_api::Behavior;

use super::cursor;
use super::hid_usage::hid_usage_to_layout_key;
use super::mouse;
use super::window;
use super::tailorkey;

pub fn behavior_to_layout_key(behavior: &Behavior) -> Option<LayoutKey> {
    behavior_to_layout_key_with_layers(behavior, &[], None)
}

pub fn behavior_to_layout_key_with_layers(
    behavior: &Behavior,
    layer_names: &[String],
    layer_idx: Option<usize>,
) -> Option<LayoutKey> {
    match behavior {
        Behavior::Transparent => None,

        Behavior::None => Some(LayoutKey {
            tap: Label::new(""),
            ..Default::default()
        }),
        Behavior::KeyPress(keycode) => {
            if let Some(idx) = layer_idx {
                if window::is_window_layer(idx, layer_names) {
                    if let Some(key) = window::layout_key_for_usage(*keycode) {
                        return Some(key);
                    }
                    if let Some((mods, kc)) = cursor::decode_usage(*keycode) {
                        if let Some(key) = window::layout_key_for_chord(mods, kc) {
                            return Some(key);
                        }
                    }
                    return Some(LayoutKey {
                        tap: Label::default(),
                        ..Default::default()
                    });
                }
            }
            Some(hid_usage_to_layout_key(
                *keycode,
                layer_idx,
                layer_names,
            ))
        }
        Behavior::KeyToggle(keycode) => {
            let mut key = hid_usage_to_layout_key(*keycode, layer_idx, layer_names);
            key.hold = Some(Label::new("Toggle"));
            Some(key)
        }
        Behavior::MomentaryLayer { layer_id } => {
            if layer_idx.is_some_and(|idx| mouse::is_mouse_layer(idx, layer_names)) {
                if let Some(key) = mouse::layout_key_for_speed_layer(*layer_id) {
                    return Some(key);
                }
            }
            Some(layer_layout_key("MO", *layer_id, layer_names))
        }
        Behavior::ToggleLayer { layer_id } => {
            Some(layer_layout_key("TG", *layer_id, layer_names))
        }
        Behavior::ToLayer { layer_id } => Some(layer_layout_key("TO", *layer_id, layer_names)),
        Behavior::StickyLayer { layer_id } => {
            Some(layer_layout_key("SL", *layer_id, layer_names))
        }
        Behavior::LayerTap { layer_id, tap } => {
            let tap_key = hid_usage_to_layout_key(*tap, layer_idx, layer_names);
            let layer_name = tailorkey::layer_display_name(
                *layer_id,
                layer_names.get(*layer_id as usize).map(|s| s.as_str()),
            );
            let short = layer_short_name(&layer_name);
            Some(LayoutKey {
                tap: tap_key.tap,
                hold: Some(Label::with_short(layer_name, short)),
                symbol: tap_key.symbol,
                window_icon: tap_key.window_icon,
                kind: KeycodeKind::Special,
                layer_ref: Some(*layer_id as u8),
                accent: tap_key.accent,
            })
        }
        Behavior::ModTap { hold, tap } => {
            let hold_key = hid_usage_to_layout_key(*hold, layer_idx, layer_names);
            let tap_key = hid_usage_to_layout_key(*tap, layer_idx, layer_names);
            let tap_empty = tap_key.tap.is_empty();
            let hold_label = if let Some(symbol) = hold_key.symbol {
                Label::new(symbol)
            } else {
                hold_key.tap
            };
            Some(LayoutKey {
                tap: tap_key.tap,
                hold: Some(hold_label),
                symbol: if tap_empty {
                    tap_key.symbol
                } else {
                    None
                },
                window_icon: tap_key.window_icon,
                kind: KeycodeKind::Modifier,
                layer_ref: None,
                accent: tap_key.accent.or(hold_key.accent),
            })
        }
        Behavior::StickyKey(keycode) => {
            if layer_idx.is_some_and(|idx| cursor::is_cursor_layer(idx, layer_names)) {
                if let Some(key) = cursor::sticky_shift_label(*keycode) {
                    return Some(key);
                }
            }
            let key = hid_usage_to_layout_key(*keycode, layer_idx, layer_names);
            Some(LayoutKey {
                tap: Label::with_short(
                    format!("OS {}", key.tap.full),
                    format!("OS{}", key.tap.short.as_deref().unwrap_or(&key.tap.full)),
                ),
                kind: KeycodeKind::Modifier,
                ..Default::default()
            })
        }
        Behavior::CapsWord => Some(LayoutKey {
            tap: Label::with_short("Caps Word", "CW"),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::KeyRepeat => Some(LayoutKey {
            tap: Label::with_short("Key Repeat", "Rep"),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::Reset => Some(LayoutKey {
            tap: Label::new("Reset"),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::Bootloader => Some(LayoutKey {
            tap: Label::with_short("Bootloader", "Boot"),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::SoftOff => Some(LayoutKey {
            tap: Label::with_short("Soft Off", "Off"),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::StudioUnlock => Some(LayoutKey {
            tap: Label::with_short("Studio Unlock", "Unlock"),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::GraveEscape => Some(LayoutKey {
            tap: Label::with_short("Grave Esc", "G/E"),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::Bluetooth { command, .. } => {
            let label = match *command {
                0 => "BT Clr",
                1 => "BT Nxt",
                2 => "BT Prv",
                n => {
                    return Some(LayoutKey {
                        tap: Label::new(format!("BT {}", n)),
                        kind: KeycodeKind::Special,
                        ..Default::default()
                    })
                }
            };
            Some(LayoutKey {
                tap: Label::new(label),
                kind: KeycodeKind::Special,
                ..Default::default()
            })
        }
        Behavior::OutputSelection { value } => Some(LayoutKey {
            tap: Label::with_short(format!("Out {}", value), format!("Out{}", value)),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::ExternalPower { value } => Some(LayoutKey {
            tap: Label::with_short(format!("ExtPwr {}", value), format!("EP{}", value)),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::Backlight { command, .. } => Some(LayoutKey {
            tap: Label::with_short(format!("BL {}", command), format!("BL{}", command)),
            kind: KeycodeKind::Special,
            ..Default::default()
        }),
        Behavior::Underglow { command, .. } => {
            let label = tailorkey::rgb_command_label(*command);
            Some(LayoutKey {
                tap: Label::new(label),
                kind: KeycodeKind::Special,
                ..Default::default()
            })
        }
        Behavior::MouseKeyPress { value } => {
            if layer_idx.is_some_and(|idx| mouse::is_mouse_layer(idx, layer_names)) {
                return Some(mouse::layout_key_for_click(*value));
            }
            let (tap, symbol) = if let Some(btn) = tailorkey::mouse_button_label(*value) {
                (btn.to_string(), mouse_button_symbol(*value))
            } else {
                (format!("M{value}"), None)
            };
            Some(LayoutKey {
                tap: Label::new(tap),
                symbol,
                kind: KeycodeKind::Special,
                ..Default::default()
            })
        }
        Behavior::MouseMove { value } => {
            if layer_idx.is_some_and(|idx| mouse::is_mouse_layer(idx, layer_names)) {
                return Some(mouse::layout_key_for_move(*value));
            }
            let symbol = tailorkey::mouse_move_symbol(*value);
            let tap = tailorkey::mouse_move_short_label(*value)
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Mv{value}"));
            Some(LayoutKey {
                tap: Label::new(tap),
                symbol,
                kind: KeycodeKind::Special,
                ..Default::default()
            })
        }
        Behavior::MouseScroll { value } => {
            if layer_idx.is_some_and(|idx| mouse::is_mouse_layer(idx, layer_names)) {
                return Some(mouse::layout_key_for_scroll(*value));
            }
            let symbol = tailorkey::mouse_scroll_symbol(*value);
            let tap = tailorkey::mouse_scroll_short_label(*value)
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Scr{value}"));
            Some(LayoutKey {
                tap: Label::new(tap),
                symbol,
                kind: KeycodeKind::Special,
                ..Default::default()
            })
        }
        Behavior::Unknown {
            behavior_id,
            param1,
            param2,
        } => {
            let label = if *param2 != 0 {
                format!("0x{:X} {} {}", behavior_id, param1, param2)
            } else if *param1 != 0 {
                format!("0x{:X} {}", behavior_id, param1)
            } else {
                format!("0x{:X}", behavior_id)
            };
            Some(LayoutKey {
                tap: Label::new(label),
                ..Default::default()
            })
        }
    }
}

fn layer_layout_key(abbreviation: &str, layer_id: u32, layer_names: &[String]) -> LayoutKey {
    let name = tailorkey::layer_display_name(
        layer_id,
        layer_names.get(layer_id as usize).map(|s| s.as_str()),
    );
    LayoutKey {
        tap: Label::with_short(
            format!("{abbreviation} {name}"),
            format!("{abbreviation}{}", layer_short_name(&name)),
        ),
        kind: KeycodeKind::Special,
        layer_ref: Some(layer_id as u8),
        ..Default::default()
    }
}

fn layer_short_name(name: &str) -> String {
    if name.len() <= 4 {
        name.to_string()
    } else {
        name.chars().take(4).collect()
    }
}

fn mouse_button_symbol(value: u32) -> Option<String> {
    match value {
        1 => Some(egui_phosphor::regular::MOUSE_LEFT_CLICK.to_string()),
        2 => Some(egui_phosphor::regular::MOUSE_RIGHT_CLICK.to_string()),
        4 => Some(egui_phosphor::regular::MOUSE_MIDDLE_CLICK.to_string()),
        _ => None,
    }
}

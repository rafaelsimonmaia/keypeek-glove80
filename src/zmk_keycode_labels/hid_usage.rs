use crate::layout_key::{KeycodeKind, Label, LayoutKey};
use crate::modifier_symbols;
use zmk_studio_api::HidUsage;

use super::cursor;
use super::keycode_label::keycode_to_layout_key;
use super::mouse;
use super::window;

pub fn hid_usage_to_layout_key(
    usage: HidUsage,
    layer_idx: Option<usize>,
    layer_names: &[String],
) -> LayoutKey {
    let on_cursor_layer =
        layer_idx.is_some_and(|idx| cursor::is_cursor_layer(idx, layer_names));
    let on_mouse_layer = layer_idx.is_some_and(|idx| mouse::is_mouse_layer(idx, layer_names));
    let on_window_layer = layer_idx.is_some_and(|idx| window::is_window_layer(idx, layer_names));

    if on_window_layer {
        if let Some(key) = window::layout_key_for_usage(usage) {
            return key;
        }
    }

    if on_cursor_layer {
        if let Some(key) = cursor::layout_key_for_usage(usage) {
            return key;
        }
    }

    if on_mouse_layer {
        if let Some(key) = mouse::layout_key_for_usage(usage) {
            return key;
        }
    }

    let mods = usage.modifiers();
    if mods == 0 {
        if on_window_layer {
            return LayoutKey {
                tap: Label::default(),
                ..Default::default()
            };
        }
        if let Some(keycode) = usage.known_keycode() {
            return keycode_to_layout_key(&keycode);
        }

        return LayoutKey {
            tap: Label::new(format!("0x{:08X}", usage.to_hid_usage())),
            ..Default::default()
        };
    }

    if on_window_layer {
        if let Some(named_key) = usage.known_keycode() {
            if let Some(key) = window::layout_key_for_chord(mods, named_key) {
                return key;
            }
        }
        return LayoutKey {
            tap: Label::default(),
            ..Default::default()
        };
    }

    if let Some(named_key) = usage.known_keycode() {
        return keycode_to_layout_key(&named_key);
    }

    let base = usage.base();
    if on_cursor_layer {
        if let Some(kc) = base.known_keycode() {
            if let Some(key) = cursor::layout_key_for_chord(mods, kc) {
                return key;
            }
        }
    }

    if on_mouse_layer {
        if let Some(kc) = base.known_keycode() {
            if let Some(key) = mouse::layout_key_for_chord(mods, kc) {
                return key;
            }
        }
    }

    if on_window_layer {
        if let Some(kc) = base.known_keycode() {
            if let Some(key) = window::layout_key_for_chord(mods, kc) {
                return key;
            }
        }
        return LayoutKey {
            tap: Label::default(),
            ..Default::default()
        };
    }

    let mut base_key = if let Some(base_keycode) = base.known_keycode() {
        keycode_to_layout_key(&base_keycode)
    } else {
        LayoutKey {
            tap: Label::new(format!("0x{:08X}", base.to_hid_usage())),
            ..Default::default()
        }
    };

    // For pure shift modifiers (Left Shift: 0x02, Right Shift: 0x20)
    if mods == 0x02 || mods == 0x20 {
        if let Some(pos) = base_key.tap.full.find('\n') {
            base_key.tap = Label::new(base_key.tap.full[..pos].to_string());
            return base_key;
        }
    }

    let mut rendered = base_key.tap.full;
    for modifier in usage.modifier_labels().iter().rev() {
        let sym = modifier_symbols::modifier_symbol_for_label(modifier.as_ref());
        rendered = format!("{}{}", sym, rendered);
    }

    LayoutKey {
        tap: Label::new(rendered),
        kind: KeycodeKind::Modifier,
        ..Default::default()
    }
}

use zmk_studio_api::{HidUsage, Keycode, MOD_LGUI};

use crate::layout_key::{KeyAccent, KeycodeKind, Label, LayoutKey};

use super::cursor;
use super::keycode_label::keycode_to_layout_key;
use super::tailorkey::{self, TAILORKEY_LAYER_NAMES};

fn normalize_name(name: &str) -> String {
    name.trim().trim_start_matches('&').to_ascii_lowercase()
}

pub fn is_mouse_layer(layer_idx: usize, layer_names: &[String]) -> bool {
    if TAILORKEY_LAYER_NAMES
        .get(layer_idx)
        .is_some_and(|name| name.eq_ignore_ascii_case("Mouse"))
    {
        return true;
    }

    layer_names.get(layer_idx).is_some_and(|name| {
        let n = normalize_name(name);
        n.contains("mouse") && !n.contains("slow") && !n.contains("fast") && !n.contains("warp")
    })
}

pub fn layout_key_for_usage(usage: HidUsage) -> Option<LayoutKey> {
    let (mods, kc) = cursor::decode_usage(usage)?;
    if mods != 0 {
        return match_clipboard_chord(mods, kc);
    }
    match_plain_key(kc)
}

pub fn layout_key_for_chord(mods: u8, kc: Keycode) -> Option<LayoutKey> {
    match_clipboard_chord(mods, kc)
}

fn match_clipboard_chord(mods: u8, kc: Keycode) -> Option<LayoutKey> {
    if mods != MOD_LGUI {
        return None;
    }
    match kc {
        Keycode::X => Some(mouse_key("Cut", "Cut", KeyAccent::MouseClipboard)),
        Keycode::C => Some(mouse_key("Copy", "Copy", KeyAccent::MouseClipboard)),
        Keycode::V => Some(mouse_key("Paste", "Paste", KeyAccent::MouseClipboard)),
        _ => None,
    }
}

fn match_plain_key(kc: Keycode) -> Option<LayoutKey> {
    match kc {
        Keycode::LEFT_CONTROL | Keycode::RIGHT_CONTROL => {
            Some(mouse_key("Ctrl", "Ctrl", KeyAccent::MouseModifier))
        }
        Keycode::LEFT_ALT | Keycode::RIGHT_ALT => {
            Some(mouse_key("Alt", "Alt", KeyAccent::MouseModifier))
        }
        Keycode::LEFT_COMMAND | Keycode::RIGHT_COMMAND => {
            Some(mouse_key("System", "Sys", KeyAccent::MouseModifier))
        }
        Keycode::LEFT_SHIFT | Keycode::RIGHT_SHIFT => {
            Some(mouse_key("Shift", "Shift", KeyAccent::MouseModifier))
        }
        Keycode::K_CONTEXT_MENU => Some(LayoutKey {
            tap: Label::default(),
            symbol: Some(egui_phosphor::regular::LIST.to_string()),
            kind: KeycodeKind::Basic,
            accent: Some(KeyAccent::MouseMenu),
            ..Default::default()
        }),
        Keycode::LEFT_ARROW | Keycode::UP_ARROW | Keycode::DOWN_ARROW | Keycode::RIGHT_ARROW => {
            let mut key = keycode_to_layout_key(&kc);
            key.accent = Some(KeyAccent::MouseSpeed);
            key.kind = KeycodeKind::Basic;
            Some(key)
        }
        _ => None,
    }
}

pub fn layout_key_for_speed_layer(layer_id: u32) -> Option<LayoutKey> {
    let (label, short) = match layer_id {
        15 => ("Slow", "Slow"),
        16 => ("Fast", "Fast"),
        17 => ("Warp", "Warp"),
        _ => return None,
    };
    Some(LayoutKey {
        tap: Label::with_short(label, short),
        symbol: Some(egui_phosphor::regular::FINGERPRINT.to_string()),
        kind: KeycodeKind::Basic,
        accent: Some(KeyAccent::MouseSpeed),
        ..Default::default()
    })
}

pub fn layout_key_for_click(value: u32) -> LayoutKey {
    LayoutKey {
        tap: Label::default(),
        symbol: click_symbol(value),
        kind: KeycodeKind::Basic,
        accent: Some(KeyAccent::MousePointer),
        ..Default::default()
    }
}

pub fn layout_key_for_move(value: u32) -> LayoutKey {
    LayoutKey {
        tap: Label::default(),
        symbol: tailorkey::mouse_move_symbol(value),
        kind: KeycodeKind::Basic,
        accent: Some(KeyAccent::MousePointer),
        ..Default::default()
    }
}

pub fn layout_key_for_scroll(value: u32) -> LayoutKey {
    LayoutKey {
        tap: Label::default(),
        symbol: tailorkey::mouse_scroll_symbol(value),
        kind: KeycodeKind::Basic,
        accent: Some(KeyAccent::MousePointer),
        ..Default::default()
    }
}

fn click_symbol(value: u32) -> Option<String> {
    match value {
        1 => Some(egui_phosphor::regular::MOUSE_LEFT_CLICK.to_string()),
        2 => Some(egui_phosphor::regular::MOUSE_RIGHT_CLICK.to_string()),
        4 => Some(egui_phosphor::regular::MOUSE_MIDDLE_CLICK.to_string()),
        8 | 16 => Some(egui_phosphor::regular::MOUSE_SIMPLE.to_string()),
        _ => None,
    }
}

fn mouse_key(full: &'static str, short: &'static str, accent: KeyAccent) -> LayoutKey {
    LayoutKey {
        tap: Label::with_short(full, short),
        kind: KeycodeKind::Basic,
        accent: Some(accent),
        ..Default::default()
    }
}

pub fn accent_color(accent: KeyAccent) -> Option<(u8, u8, u8)> {
    Some(match accent {
        KeyAccent::MousePointer => (155, 155, 160),
        KeyAccent::MouseSpeed => (210, 75, 75),
        KeyAccent::MouseClipboard => (225, 205, 55),
        KeyAccent::MouseModifier => (155, 155, 160),
        KeyAccent::MouseMenu => (70, 130, 210),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use zmk_studio_api::Keycode;

    #[test]
    fn mouse_layer_index() {
        assert!(is_mouse_layer(14, &[]));
        assert!(!is_mouse_layer(15, &[]));
    }

    #[test]
    fn clipboard_chord_labels() {
        let paste = layout_key_for_chord(MOD_LGUI, Keycode::V).unwrap();
        assert_eq!(paste.tap.full, "Paste");
        assert_eq!(paste.accent, Some(KeyAccent::MouseClipboard));
    }

    #[test]
    fn speed_layer_labels() {
        assert_eq!(
            layout_key_for_speed_layer(16).unwrap().tap.full,
            "Fast"
        );
    }
}

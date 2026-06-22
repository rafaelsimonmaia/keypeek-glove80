//! Rectangle window-management layer icons (TailorKey Glove80 Window layer).

use zmk_studio_api::{HidUsage, Keycode, MOD_LALT, MOD_LCTL, MOD_LGUI, MOD_LSFT, MOD_RALT, MOD_RCTL, MOD_RGUI, MOD_RSFT};

use crate::layout_key::{KeyAccent, KeycodeKind, Label, LayoutKey};

use super::cursor;
use super::tailorkey::TAILORKEY_LAYER_NAMES;

fn normalize_name(name: &str) -> String {
    name.trim().trim_start_matches("layer_").to_ascii_lowercase()
}

pub fn is_window_layer(layer_idx: usize, layer_names: &[String]) -> bool {
    if TAILORKEY_LAYER_NAMES
        .get(layer_idx)
        .is_some_and(|name| name.eq_ignore_ascii_case("Window"))
    {
        return true;
    }

    if let Some(name) = layer_names.get(layer_idx) {
        let n = normalize_name(name);
        if n == "window" || n.contains("window") {
            return true;
        }
    }

    // TailorKey Glove80: Window is the last layer in current TK52 exports.
    layer_names
        .last()
        .is_some_and(|name| normalize_name(name).contains("window"))
        && layer_idx + 1 == layer_names.len()
}

pub fn layout_key_for_usage(usage: HidUsage) -> Option<LayoutKey> {
    let (mods, kc) = cursor::decode_usage(usage)?;
    if mods != 0 {
        return match_chord(mods, kc);
    }
    None
}

pub fn layout_key_for_chord(mods: u8, kc: Keycode) -> Option<LayoutKey> {
    match_chord(mods, kc)
}

/// Fallback for cached labels that stored modifier names as text (e.g. `LCTLLALTEnter`).
pub fn layout_key_from_tap_text(text: &str) -> Option<LayoutKey> {
    let (mods, remainder) = parse_modifier_prefixes(text)?;
    if remainder.is_empty() {
        return None;
    }
    let kc = keycode_from_label_remainder(&remainder)?;
    match_chord(mods, kc)
}

pub fn resolve_window_display_key(
    layout_key: &LayoutKey,
    layer_idx: usize,
    layer_names: &[String],
) -> LayoutKey {
    if !is_window_layer(layer_idx, layer_names) {
        return layout_key.clone();
    }
    if layout_key.window_icon.is_some() {
        return layout_key.clone();
    }
    if let Some(icon_key) = layout_key_from_tap_text(&layout_key.tap.full) {
        return icon_key;
    }
    LayoutKey {
        tap: Label::default(),
        hold: layout_key.hold.clone(),
        symbol: None,
        window_icon: None,
        kind: layout_key.kind,
        layer_ref: layout_key.layer_ref,
        accent: layout_key.accent,
    }
}

fn window_icon(icon: &'static str) -> LayoutKey {
    LayoutKey {
        tap: Label::default(),
        window_icon: Some(icon.to_string()),
        kind: KeycodeKind::Basic,
        accent: Some(KeyAccent::Window),
        ..Default::default()
    }
}

fn has_ctrl(mods: u8) -> bool {
    mods & (MOD_LCTL | MOD_RCTL) != 0
}

fn has_alt(mods: u8) -> bool {
    mods & (MOD_LALT | MOD_RALT) != 0
}

fn has_shift(mods: u8) -> bool {
    mods & (MOD_LSFT | MOD_RSFT) != 0
}

fn has_gui(mods: u8) -> bool {
    mods & (MOD_LGUI | MOD_RGUI) != 0
}

fn match_chord(mods: u8, kc: Keycode) -> Option<LayoutKey> {
    let lc = has_ctrl(mods);
    let la = has_alt(mods);
    let ls = has_shift(mods);
    let lg = has_gui(mods);

    // Move (⌃⌥⇧⌘ + arrow)
    if lc && la && ls && lg {
        return match kc {
            Keycode::UP_ARROW => Some(window_icon("move_up")),
            Keycode::DOWN_ARROW => Some(window_icon("move_down")),
            Keycode::LEFT_ARROW => Some(window_icon("move_left")),
            Keycode::RIGHT_ARROW => Some(window_icon("move_right")),
            _ => None,
        };
    }

    // Prev / next display (⌃⌥⌘ + arrow)
    if lc && la && lg && !ls {
        return match kc {
            Keycode::LEFT_ARROW => Some(window_icon("prev_display")),
            Keycode::RIGHT_ARROW => Some(window_icon("next_display")),
            _ => None,
        };
    }

    // Sixths (⌥⇧ + key) — left-hand grid in reference chart
    if la && ls && !lc && !lg {
        return match kc {
            Keycode::W => Some(window_icon("tl_sixth")),
            Keycode::E => Some(window_icon("tc_sixth")),
            Keycode::R => Some(window_icon("tr_sixth")),
            Keycode::S => Some(window_icon("bl_sixth")),
            Keycode::D => Some(window_icon("bc_sixth")),
            Keycode::F => Some(window_icon("br_sixth")),
            _ => None,
        };
    }

    // Rectangle shortcuts (⌃⌥ + key), with shift variants
    if lc && la && !lg {
        if ls {
            return match kc {
                Keycode::RETURN => Some(window_icon("almost_max")),
                Keycode::C => Some(window_icon("center_half")),
                Keycode::UP_ARROW => Some(window_icon("max_height")),
                _ => None,
            };
        }

        return match kc {
            Keycode::U => Some(window_icon("top_left")),
            Keycode::UP_ARROW => Some(window_icon("top_half")),
            Keycode::I => Some(window_icon("top_right")),
            Keycode::LEFT_ARROW => Some(window_icon("left_half")),
            Keycode::RETURN => Some(window_icon("maximize")),
            Keycode::RIGHT_ARROW => Some(window_icon("right_half")),
            Keycode::J => Some(window_icon("bottom_left")),
            Keycode::DOWN_ARROW => Some(window_icon("bottom_half")),
            Keycode::K => Some(window_icon("bottom_right")),
            Keycode::C => Some(window_icon("center")),
            Keycode::EQUAL => Some(window_icon("larger")),
            Keycode::MINUS => Some(window_icon("smaller")),
            Keycode::BACKSPACE => Some(window_icon("restore")),
            Keycode::D => Some(window_icon("first_third")),
            Keycode::F => Some(window_icon("center_third")),
            Keycode::G => Some(window_icon("last_third")),
            Keycode::E => Some(window_icon("first_twothird")),
            Keycode::R => Some(window_icon("center_twothird")),
            Keycode::T => Some(window_icon("last_twothird")),
            Keycode::NUMBER_4 | Keycode::KP_NUMBER_4 => Some(window_icon("tr_sixth")),
            Keycode::NUMBER_5 | Keycode::KP_NUMBER_5 => Some(window_icon("br_sixth")),
            _ => None,
        };
    }

    None
}

fn parse_modifier_prefixes(text: &str) -> Option<(u8, String)> {
    const PREFIXES: &[(&str, u8)] = &[
        ("LCTL", MOD_LCTL),
        ("RCTL", MOD_RCTL),
        ("LSFT", MOD_LSFT),
        ("RSFT", MOD_RSFT),
        ("LALT", MOD_LALT),
        ("RALT", MOD_RALT),
        ("LGUI", MOD_LGUI),
        ("RGUI", MOD_RGUI),
        // QMK-style labels sometimes omit the left/right prefix on the last modifier.
        ("GUI", MOD_LGUI),
        ("CTL", MOD_LCTL),
        ("ALT", MOD_LALT),
        ("SFT", MOD_LSFT),
        // Short aliases used by some QMK-style label paths
        ("LC", MOD_LCTL),
        ("RC", MOD_RCTL),
        ("LS", MOD_LSFT),
        ("RS", MOD_RSFT),
        ("LA", MOD_LALT),
        ("RA", MOD_RALT),
        ("LG", MOD_LGUI),
        ("RG", MOD_RGUI),
    ];

    let mut mods = 0u8;
    let mut rest = text.trim().to_string();
    let mut progress = true;

    while progress {
        progress = false;
        for (prefix, flag) in PREFIXES {
            if let Some(suffix) = rest.strip_prefix(prefix) {
                mods |= flag;
                rest = suffix.to_string();
                progress = true;
                break;
            }
        }
    }

    if mods == 0 {
        return None;
    }

    Some((mods, rest))
}

fn keycode_from_label_remainder(remainder: &str) -> Option<Keycode> {
    let arrow_mapped = match remainder {
        "Left" | "LEFT" | "LEFT_ARROW" => "LEFT",
        "Right" | "RIGHT" | "RIGHT_ARROW" => "RIGHT",
        "Up" | "UP" | "UP_ARROW" => "UP",
        "Down" | "DOWN" | "DOWN_ARROW" => "DOWN",
        "Enter" | "ENTER" => "RET",
        "Backspace" | "BACKSPACE" => "BSPC",
        _ => remainder,
    };

    let normalized = arrow_mapped
        .replace(' ', "")
        .replace("+=", "EQUAL")
        .replace("+-", "MINUS")
        .replace('%', "");

    for candidate in [normalized.as_str(), arrow_mapped, &normalized.to_ascii_uppercase()] {
        if let Some(kc) = Keycode::from_name(candidate) {
            return Some(kc);
        }
    }

    None
}

pub fn accent_color(accent: KeyAccent) -> Option<(u8, u8, u8)> {
    match accent {
        KeyAccent::Window => Some((71, 85, 105)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_layer_detection() {
        let names = vec!["layer_HRM".into(), "layer_Window".into()];
        assert!(!is_window_layer(0, &names));
        assert!(is_window_layer(1, &names));
    }

    #[test]
    fn window_layer_detection_last_layer() {
        let names = vec!["HRM_macOS".into(), "Window".into()];
        assert!(is_window_layer(1, &names));
    }

    #[test]
    fn maximize_chord_maps_to_icon() {
        let key = layout_key_for_chord(MOD_LCTL | MOD_LALT, Keycode::RETURN).expect("icon");
        assert_eq!(key.window_icon.as_deref(), Some("maximize"));
        assert!(key.tap.is_empty());
    }

    #[test]
    fn parses_cached_modifier_text() {
        let key = layout_key_from_tap_text("LCTLLALTEnter").expect("icon");
        assert_eq!(key.window_icon.as_deref(), Some("maximize"));
    }

    #[test]
    fn parses_gui_arrow_text() {
        let key = layout_key_from_tap_text("LCTLLALTGUILeft").expect("icon");
        assert_eq!(key.window_icon.as_deref(), Some("prev_display"));
    }
}

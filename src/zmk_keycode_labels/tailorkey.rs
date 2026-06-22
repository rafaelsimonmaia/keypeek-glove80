use zmk_studio_api::{Behavior, HidUsage, Keycode, MOD_LALT, MOD_LCTL, MOD_LGUI, MOD_LSFT};

/// TailorKey 5.2 Glove80 layer names (matches LAYER_* defines in glove80.keymap).
pub const TAILORKEY_LAYER_NAMES: &[&str] = &[
    "HRM", "Typing", "Autoshift", "L-Pinky", "L-Ring", "L-Mid", "L-Idx", "R-Idx", "R-Mid",
    "R-Ring", "R-Pinky", "Gaming", "Cursor", "Symbol", "Mouse", "Mouse-", "Mouse+", "Warp",
    "Lower", "Magic", "Window",
];

pub fn normalize_behavior_name(name: &str) -> String {
    name.trim().trim_start_matches('&').to_ascii_lowercase()
}

pub fn layer_display_name(layer_id: u32, device_name: Option<&str>) -> String {
    if let Some(name) = device_name.filter(|n| !n.is_empty()) {
        return humanize_layer_name(name);
    }
    TAILORKEY_LAYER_NAMES
        .get(layer_id as usize)
        .map(|s| (*s).to_string())
        .unwrap_or_else(|| format!("L{layer_id}"))
}

fn humanize_layer_name(name: &str) -> String {
    name.trim_start_matches("layer_")
        .replace('_', "-")
}

/// Try to resolve TailorKey / custom ZMK behaviors that studio-api leaves as Unknown.
pub fn resolve_unknown(name: &str, param1: u32, param2: u32) -> Option<Behavior> {
    let name = normalize_behavior_name(name);

    if let Some(behavior) = resolve_mouse_behavior(&name, param1) {
        return Some(behavior);
    }

    if is_hrm_tap_macro(&name) {
        let encoded = if param1 != 0 { param1 } else { param2 };
        let tap = HidUsage::from_encoded(encoded);
        if tap.known_keycode().is_some() {
            return Some(Behavior::KeyPress(tap));
        }
    }

    if is_hrm_cross_finger_hold_tap(&name) && is_plausible_mod_tap(param1, param2) {
        return Some(Behavior::ModTap {
            hold: modifier_hid(param1),
            tap: HidUsage::from_encoded(param2),
        });
    }

    if is_hrm_base_finger_hold_tap(&name) && is_plausible_mod_tap(param1, param2) {
        return Some(Behavior::ModTap {
            hold: modifier_hid(param1),
            tap: HidUsage::from_encoded(param2),
        });
    }

    if is_layer_hold_tap(&name) && param1 < 32 {
        return Some(Behavior::LayerTap {
            layer_id: param1,
            tap: HidUsage::from_encoded(param2),
        });
    }

    if name == "as_v1_tkz" || name == "as_ht_v2_tkz" {
        let tap = HidUsage::from_encoded(if param2 != 0 { param2 } else { param1 });
        if tap.known_keycode().is_some() {
            let hold = shifted_usage(tap);
            return Some(Behavior::ModTap { hold, tap });
        }
    }

    if name == "magic" || name == "magic_hold_tap" {
        if param2 != 0 && is_keycode(param2) {
            return Some(Behavior::LayerTap {
                layer_id: param1,
                tap: HidUsage::from_encoded(param2),
            });
        }
        return Some(Behavior::MomentaryLayer { layer_id: param1 });
    }

    if macro_label(&name).is_some() {
        return None;
    }

    if name.contains("rgb_ug") || name == "rgb_ug_status_macro" {
        return Some(Behavior::Underglow {
            command: 15, // RGB_STATUS
            value: param1,
        });
    }

    None
}

fn resolve_mouse_behavior(name: &str, param1: u32) -> Option<Behavior> {
    match name {
        "mouse_move" | "mmv" => Some(Behavior::MouseMove { value: param1 }),
        "mouse_scroll" | "msc" => Some(Behavior::MouseScroll { value: param1 }),
        "mouse_key_press" | "mkp" => Some(Behavior::MouseKeyPress { value: param1 }),
        _ => None,
    }
}

pub fn macro_tap_label(name: &str) -> Option<&'static str> {
    macro_label(&normalize_behavior_name(name))
}

fn macro_label(name: &str) -> Option<&'static str> {
    if name.contains("cur_") {
        return super::cursor::cursor_macro_label(name);
    }
    if name.contains("symb_dotdot") {
        return Some("..");
    }
    if name.contains("mod_tab") {
        return Some("⌘⇥");
    }
    if name.contains("rgb_ug_status") {
        return Some("RGB");
    }
    if name == "bt_0" {
        return Some("BT0");
    }
    if name == "bt_1" {
        return Some("BT1");
    }
    if name == "bt_2" {
        return Some("BT2");
    }
    if name == "bt_3" {
        return Some("BT3");
    }
    if name == "lower" || name.starts_with("lower") {
        return Some("Lower");
    }
    None
}

fn is_hrm_hold_tap(name: &str) -> bool {
    name.contains("hrm_") && name.contains("_tkz") && name.contains("v1")
}

fn is_hrm_tap_macro(name: &str) -> bool {
    name.contains("hrm_") && name.contains("_tap_v1b")
}

fn hrm_finger_count(name: &str) -> usize {
    ["pinky", "ring", "middy", "index"]
        .iter()
        .filter(|finger| name.contains(*finger))
        .count()
}

fn is_hrm_cross_finger_hold_tap(name: &str) -> bool {
    is_hrm_hold_tap(name) && !is_hrm_tap_macro(name) && hrm_finger_count(name) >= 2
}

fn is_hrm_base_finger_hold_tap(name: &str) -> bool {
    is_hrm_hold_tap(name) && !is_hrm_tap_macro(name) && hrm_finger_count(name) == 1
}

fn is_layer_hold_tap(name: &str) -> bool {
    matches!(
        name,
        "thumb_v2_tkz" | "space_v3_tkz" | "as_ht_v2_tkz" | "magic_hold_tap"
    ) || (name.contains("thumb_") && name.ends_with("_tkz"))
        || (name.contains("space_") && name.ends_with("_tkz"))
}

fn is_keycode(value: u32) -> bool {
    HidUsage::from_encoded(value).known_keycode().is_some()
}

fn is_plausible_mod_tap(hold: u32, tap: u32) -> bool {
    if hold == 0 || tap == 0 {
        return false;
    }
    let tap_usage = HidUsage::from_encoded(tap);
    let Some(tap_kc) = tap_usage.known_keycode() else {
        return false;
    };
    if !matches!(
        tap_kc,
        Keycode::A
            | Keycode::B
            | Keycode::C
            | Keycode::D
            | Keycode::E
            | Keycode::F
            | Keycode::G
            | Keycode::H
            | Keycode::I
            | Keycode::J
            | Keycode::K
            | Keycode::L
            | Keycode::M
            | Keycode::N
            | Keycode::O
            | Keycode::P
            | Keycode::Q
            | Keycode::R
            | Keycode::S
            | Keycode::T
            | Keycode::U
            | Keycode::V
            | Keycode::W
            | Keycode::X
            | Keycode::Y
            | Keycode::Z
            | Keycode::SEMICOLON
            | Keycode::SINGLE_QUOTE
    ) {
        return false;
    }
    modifier_from_keycode(hold) != 0 || modifier_hid(hold).modifiers() != 0
}

fn modifier_hid(encoded: u32) -> HidUsage {
    if encoded == 0 {
        return HidUsage::from_encoded(0);
    }
    let usage = HidUsage::from_encoded(encoded);
    if usage.modifiers() != 0 || usage.known_keycode().is_some() {
        return usage;
    }
    HidUsage::from_parts(0x07, 0, modifier_from_keycode(encoded))
}

fn modifier_from_keycode(encoded: u32) -> u8 {
    let usage = HidUsage::from_encoded(encoded);
    if let Some(kc) = usage.known_keycode() {
        return match kc {
            Keycode::LEFT_CONTROL | Keycode::RIGHT_CONTROL => MOD_LCTL,
            Keycode::LEFT_SHIFT | Keycode::RIGHT_SHIFT => MOD_LSFT,
            Keycode::LEFT_ALT | Keycode::RIGHT_ALT => MOD_LALT,
            Keycode::LEFT_COMMAND | Keycode::RIGHT_COMMAND => MOD_LGUI,
            _ => 0,
        };
    }
    0
}

fn shifted_usage(tap: HidUsage) -> HidUsage {
    HidUsage::from_parts(tap.page(), tap.id(), MOD_LSFT)
}

pub fn rgb_command_label(command: u32) -> &'static str {
    match command {
        0 => "RGB Tog",
        1 => "RGB On",
        2 => "RGB Off",
        3 => "Hue+",
        4 => "Hue−",
        5 => "Sat+",
        6 => "Sat−",
        7 => "Bri+",
        8 => "Bri−",
        9 => "Spd+",
        10 => "Spd−",
        11 => "Eff+",
        12 => "Eff−",
        15 => "RGB",
        _ => "RGB",
    }
}

pub fn mouse_button_label(value: u32) -> Option<&'static str> {
    match value {
        1 => Some("LClk"),
        2 => Some("RClk"),
        4 => Some("MClk"),
        8 => Some("M4"),
        16 => Some("M5"),
        _ => None,
    }
}

pub fn mouse_move_short_label(value: u32) -> Option<&'static str> {
    let x = (value >> 16) as i16;
    let y = (value & 0xFFFF) as i16;
    match (x.signum(), y.signum()) {
        (0, -1) => Some("Up"),
        (0, 1) => Some("Dn"),
        (-1, 0) => Some("Lt"),
        (1, 0) => Some("Rt"),
        _ => None,
    }
}

pub fn mouse_scroll_short_label(value: u32) -> Option<&'static str> {
    let x = (value >> 16) as i16;
    let y = (value & 0xFFFF) as i16;
    match (x.signum(), y.signum()) {
        (0, 1) => Some("Up"),
        (0, -1) => Some("Dn"),
        (-1, 0) => Some("Lt"),
        (1, 0) => Some("Rt"),
        _ => None,
    }
}

pub fn mouse_move_symbol(value: u32) -> Option<String> {
    let x = (value >> 16) as i16;
    let y = (value & 0xFFFF) as i16;
    match (x.signum(), y.signum()) {
        (0, -1) => Some(format!(
            "{}\n{}",
            egui_phosphor::regular::ARROW_UP,
            egui_phosphor::regular::MOUSE_SIMPLE
        )),
        (0, 1) => Some(format!(
            "{}\n{}",
            egui_phosphor::regular::MOUSE_SIMPLE,
            egui_phosphor::regular::ARROW_DOWN
        )),
        (-1, 0) => Some(format!(
            "{} {}",
            egui_phosphor::regular::ARROW_LEFT,
            egui_phosphor::regular::MOUSE_SIMPLE
        )),
        (1, 0) => Some(format!(
            "{} {}",
            egui_phosphor::regular::MOUSE_SIMPLE,
            egui_phosphor::regular::ARROW_RIGHT
        )),
        _ => None,
    }
}

pub fn mouse_scroll_symbol(value: u32) -> Option<String> {
    let x = (value >> 16) as i16;
    let y = (value & 0xFFFF) as i16;
    match (x.signum(), y.signum()) {
        (0, 1) => Some(format!(
            "{}\n{}",
            egui_phosphor::regular::ARROW_UP,
            egui_phosphor::regular::MOUSE_SCROLL
        )),
        (0, -1) => Some(format!(
            "{}\n{}",
            egui_phosphor::regular::MOUSE_SCROLL,
            egui_phosphor::regular::ARROW_DOWN
        )),
        (-1, 0) => Some(format!(
            "{} {}",
            egui_phosphor::regular::ARROW_LEFT,
            egui_phosphor::regular::MOUSE_SCROLL
        )),
        (1, 0) => Some(format!(
            "{} {}",
            egui_phosphor::regular::MOUSE_SCROLL,
            egui_phosphor::regular::ARROW_RIGHT
        )),
        _ => None,
    }
}

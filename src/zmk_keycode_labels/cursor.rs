use zmk_studio_api::{HidUsage, Keycode, MOD_LALT, MOD_LCTL, MOD_LGUI, MOD_LSFT};

use crate::layout_key::{KeyAccent, KeycodeKind, Label, LayoutKey};

use super::keycode_label::keycode_to_layout_key;
use super::tailorkey::TAILORKEY_LAYER_NAMES;

fn normalize_name(name: &str) -> String {
    name.trim().trim_start_matches('&').to_ascii_lowercase()
}

pub fn is_cursor_layer(layer_idx: usize, layer_names: &[String]) -> bool {
    if TAILORKEY_LAYER_NAMES
        .get(layer_idx)
        .is_some_and(|name| name.eq_ignore_ascii_case("Cursor"))
    {
        return true;
    }

    layer_names
        .get(layer_idx)
        .is_some_and(|name| normalize_name(name).contains("cursor"))
}

pub fn cursor_macro_label(name: &str) -> Option<&'static str> {
    let name = normalize_name(name);
    let name = name.as_str();
    if name.contains("cur_extend_line") {
        return Some("Extend line");
    }
    if name.contains("cur_extend_word") {
        return Some("Extend word");
    }
    if name.contains("cur_select_line") {
        return Some("Select line");
    }
    if name.contains("cur_select_word") {
        return Some("Select word");
    }
    if name.contains("cur_select_none") {
        return Some("Select none");
    }
    None
}

pub fn layout_key_for_usage(usage: HidUsage) -> Option<LayoutKey> {
    let (mods, kc) = decode_usage(usage)?;
    if mods != 0 {
        return match_chord(mods, kc);
    }
    match_plain_key(kc)
}

pub fn layout_key_for_chord(mods: u8, kc: Keycode) -> Option<LayoutKey> {
    match_chord(mods, kc)
}

pub(crate) fn decode_usage(usage: HidUsage) -> Option<(u8, Keycode)> {
    let mods = usage.modifiers();
    if let Some(kc) = usage.known_base_keycode() {
        return Some((mods, kc));
    }

    let encoded = usage.to_hid_usage();
    let encoded_mods = (encoded >> 24) as u8;
    let base_encoded = encoded & 0x00FF_FFFF;
    let kc = Keycode::from_hid_usage(base_encoded)?;
    Some((encoded_mods.max(mods), kc))
}

fn match_chord(mods: u8, kc: Keycode) -> Option<LayoutKey> {
    if mods == 0 {
        return None;
    }

    let lg = mods & MOD_LGUI != 0;
    let ls = mods & MOD_LSFT != 0;
    let lc = mods & MOD_LCTL != 0;
    let la = mods & MOD_LALT != 0;

    if lg && ls && matches!(kc, Keycode::NUMBER_4) {
        return Some(cursor_key(
            "Screen Capture",
            "ScrCap",
            KeyAccent::CursorModifier,
        ));
    }
    if lg && ls && matches!(kc, Keycode::G) {
        return Some(cursor_key("Find prev", "FndPrv", KeyAccent::CursorSearch));
    }
    if lg && ls && matches!(kc, Keycode::Z) {
        return Some(cursor_key("Redo", "Redo", KeyAccent::CursorSearch));
    }
    if lg && !ls && !lc && !la {
        return match kc {
            Keycode::X => Some(cursor_key("Cut", "Cut", KeyAccent::CursorClipboard)),
            Keycode::C => Some(cursor_key("Copy", "Copy", KeyAccent::CursorClipboard)),
            Keycode::V => Some(cursor_key("Paste", "Paste", KeyAccent::CursorClipboard)),
            Keycode::Z => Some(cursor_key("Undo", "Undo", KeyAccent::CursorSearch)),
            Keycode::A => Some(cursor_key("Select all", "SelAll", KeyAccent::CursorSelection)),
            Keycode::F => Some(cursor_key("Find", "Find", KeyAccent::CursorSearch)),
            Keycode::G => Some(cursor_key("Find next", "FndNxt", KeyAccent::CursorSearch)),
            Keycode::L => Some(cursor_key("URL bar", "URL", KeyAccent::CursorBrowser)),
            Keycode::K => Some(cursor_key("Search bar", "Srch", KeyAccent::CursorBrowser)),
            _ => None,
        };
    }
    if lc && !lg && !ls && !la && matches!(kc, Keycode::H) {
        return Some(cursor_key("Find & replace", "FndRep", KeyAccent::CursorSearch));
    }
    if ls && !lg && !lc && !la && matches!(kc, Keycode::TAB) {
        return Some(cursor_key("Shift-Tab", "Sh-Tab", KeyAccent::CursorEdit));
    }

    None
}

fn match_plain_key(kc: Keycode) -> Option<LayoutKey> {
    match kc {
        Keycode::LEFT_CONTROL | Keycode::RIGHT_CONTROL => {
            Some(cursor_key("Ctrl", "Ctrl", KeyAccent::CursorModifier))
        }
        Keycode::LEFT_ALT | Keycode::RIGHT_ALT => {
            Some(cursor_key("Alt", "Alt", KeyAccent::CursorModifier))
        }
        Keycode::LEFT_COMMAND | Keycode::RIGHT_COMMAND => {
            Some(cursor_key("Win", "Win", KeyAccent::CursorModifier))
        }
        Keycode::LEFT_SHIFT | Keycode::RIGHT_SHIFT => {
            Some(cursor_key("Shift", "Shift", KeyAccent::CursorModifier))
        }
        Keycode::ESCAPE => Some(cursor_key("Esc", "Esc", KeyAccent::CursorEdit)),
        Keycode::INSERT => Some(cursor_key("Insert", "Ins", KeyAccent::CursorEdit)),
        Keycode::DELETE => Some(cursor_key("Delete", "Del", KeyAccent::CursorEdit)),
        Keycode::RETURN => Some(cursor_key("Enter", "Ent", KeyAccent::CursorEdit)),
        Keycode::SPACE => Some(cursor_key("Space", "Spc", KeyAccent::CursorEdit)),
        Keycode::TAB => Some(cursor_key("Tab", "Tab", KeyAccent::CursorEdit)),
        Keycode::BACKSPACE => Some(cursor_key("Back space", "Bksp", KeyAccent::CursorEdit)),
        Keycode::HOME => Some(cursor_key("Home", "Home", KeyAccent::CursorNav)),
        Keycode::END => Some(cursor_key("End", "End", KeyAccent::CursorNav)),
        Keycode::PAGE_UP => Some(cursor_key("Page up", "PgUp", KeyAccent::CursorNav)),
        Keycode::PAGE_DOWN => Some(cursor_key("Page down", "PgDn", KeyAccent::CursorNav)),
        Keycode::LEFT_ARROW | Keycode::UP_ARROW | Keycode::DOWN_ARROW | Keycode::RIGHT_ARROW => {
            let mut key = keycode_to_layout_key(&kc);
            key.accent = Some(KeyAccent::CursorNav);
            key.kind = KeycodeKind::Basic;
            Some(key)
        }
        _ => None,
    }
}

pub fn sticky_shift_label(usage: HidUsage) -> Option<LayoutKey> {
    let (_, kc) = decode_usage(usage)?;
    if matches!(kc, Keycode::LEFT_SHIFT | Keycode::RIGHT_SHIFT) {
        return Some(cursor_key(
            "Shift sticky",
            "ShStk",
            KeyAccent::CursorModifier,
        ));
    }
    None
}

fn cursor_key(full: &'static str, short: &'static str, accent: KeyAccent) -> LayoutKey {
    LayoutKey {
        tap: Label::with_short(full, short),
        kind: KeycodeKind::Basic,
        accent: Some(accent),
        ..Default::default()
    }
}

pub fn accent_color(accent: KeyAccent) -> Option<(u8, u8, u8)> {
    Some(match accent {
        KeyAccent::CursorEdit => (220, 130, 55),
        KeyAccent::CursorModifier => (155, 155, 160),
        KeyAccent::CursorClipboard => (225, 205, 55),
        KeyAccent::CursorSelection => (70, 130, 210),
        KeyAccent::CursorSearch => (220, 110, 150),
        KeyAccent::CursorBrowser => (130, 95, 195),
        KeyAccent::CursorNav => (75, 170, 95),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use zmk_studio_api::Keycode;

    fn chord(kc: Keycode, mods: u8) -> HidUsage {
        HidUsage::from_encoded(kc.to_hid_usage() | ((mods as u32) << 24))
    }

    #[test]
    fn chord_labels_use_base_keycode() {
        let cut = layout_key_for_usage(chord(Keycode::X, MOD_LGUI)).unwrap();
        assert_eq!(cut.tap.full, "Cut");
        assert_eq!(cut.accent, Some(KeyAccent::CursorClipboard));
        assert!(cut.symbol.is_none());

        let shift_tab = layout_key_for_usage(chord(Keycode::TAB, MOD_LSFT)).unwrap();
        assert_eq!(shift_tab.tap.full, "Shift-Tab");
    }

    #[test]
    fn sticky_shift_label_text() {
        let sticky = sticky_shift_label(HidUsage::from_encoded(Keycode::LEFT_SHIFT.to_hid_usage()))
            .unwrap();
        assert_eq!(sticky.tap.full, "Shift sticky");
    }

    #[test]
    fn cursor_layer_detection() {
        let names = vec!["layer_HRM".into(), "layer_Cursor".into()];
        assert!(!is_cursor_layer(0, &names));
        assert!(is_cursor_layer(1, &names));
        assert!(is_cursor_layer(12, &[]));
    }
}

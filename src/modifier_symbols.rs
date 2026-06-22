//! Platform-specific keyboard modifier glyphs.
//!
//! macOS: Unicode ⌃⌥⇧⌘ rendered with the system `.SF NS` proportional font.
//! Non-macOS: Phosphor icons in the proportional stack.

pub const MAC_CONTROL: &str = "\u{2303}";
pub const MAC_OPTION: &str = "\u{2325}";
pub const MAC_SHIFT: &str = "\u{21E7}";
pub const MAC_COMMAND: &str = "\u{2318}";

/// Slightly larger than the old 0.33 Phosphor icon size.
pub const MODIFIER_SYMBOL_SIZE_RATIO: f32 = 0.38;
/// Slightly larger than the old 0.20 hold strip size.
pub const MODIFIER_HOLD_SIZE_RATIO: f32 = 0.26;

#[cfg(target_os = "macos")]
pub fn uses_mac_modifier_glyphs() -> bool {
    crate::fonts::system_ui_font_available()
}

#[cfg(not(target_os = "macos"))]
pub fn uses_mac_modifier_glyphs() -> bool {
    false
}

pub fn control_symbol() -> &'static str {
    if cfg!(target_os = "macos") {
        MAC_CONTROL
    } else {
        "\u{2388}"
    }
}

pub fn option_symbol() -> &'static str {
    if cfg!(target_os = "macos") {
        MAC_OPTION
    } else {
        egui_phosphor::regular::OPTION
    }
}

pub fn shift_symbol() -> &'static str {
    if cfg!(target_os = "macos") {
        MAC_SHIFT
    } else {
        egui_phosphor::regular::ARROW_FAT_UP
    }
}

pub fn command_symbol() -> &'static str {
    if cfg!(target_os = "macos") {
        MAC_COMMAND
    } else {
        egui_phosphor::fill::DIAMOND
    }
}

pub fn modifier_symbol_for_label(label: &str) -> &str {
    match label {
        "LC" | "RC" | "LCTL" | "RCTL" => control_symbol(),
        "LS" | "RS" | "LSFT" | "RSFT" => shift_symbol(),
        "LA" | "RA" | "LALT" | "RALT" => option_symbol(),
        "LG" | "RG" | "LGUI" | "RGUI" | "GUI" => command_symbol(),
        _ => label,
    }
}

pub fn is_mac_modifier_char(ch: char) -> bool {
    matches!(ch, '\u{2303}' | '\u{2325}' | '\u{21E7}' | '\u{2318}')
}

pub fn is_mac_modifier_only(text: &str) -> bool {
    !text.is_empty() && text.chars().all(is_mac_modifier_char)
}

pub fn contains_mac_modifier(text: &str) -> bool {
    text.chars().any(is_mac_modifier_char)
}

pub fn font_id_for_modifier_glyph(size: f32) -> eframe::egui::FontId {
    eframe::egui::FontId::proportional(size)
}

/// Per-glyph size multiplier and vertical alignment tweaks.
pub fn modifier_glyph_style(ch: char) -> (f32, eframe::egui::Align) {
    use eframe::egui::Align;

    if !uses_mac_modifier_glyphs() {
        return (1.0, Align::Center);
    }

    match ch {
        '\u{2318}' => (0.94, Align::Center),
        '\u{21E7}' => (0.82, Align::Center),
        '\u{2325}' => (1.0, Align::Center),
        '\u{2303}' => (1.0, Align::Center),
        _ => (1.0, Align::Center),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifier_symbols_match_platform() {
        if cfg!(target_os = "macos") {
            assert_eq!(option_symbol(), MAC_OPTION);
            assert_eq!(command_symbol(), MAC_COMMAND);
        } else {
            assert_eq!(option_symbol(), egui_phosphor::regular::OPTION);
            assert_eq!(command_symbol(), egui_phosphor::fill::DIAMOND);
        }
    }

    #[test]
    fn per_glyph_styles_differ_for_command_and_shift_on_macos() {
        use eframe::egui::Align;

        if !cfg!(target_os = "macos") {
            return;
        }

        let _ = crate::fonts::build_font_definitions();
        let (cmd_scale, cmd_align) = modifier_glyph_style('\u{2318}');
        let (shift_scale, shift_align) = modifier_glyph_style('\u{21E7}');
        assert!(cmd_scale < 1.0);
        assert!(shift_scale < cmd_scale);
        assert_eq!(cmd_align, Align::Center);
        assert_eq!(shift_align, Align::Center);
    }
}

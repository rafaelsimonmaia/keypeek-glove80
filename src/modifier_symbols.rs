//! Platform-specific keyboard modifier glyphs.
//!
//! macOS: Unicode ⌃⌥⇧⌘ in the system Apple Symbols font (not the main Proportional stack).
//! The font is loaded from `/System/Library/Fonts/Apple Symbols.ttf` at runtime only.
//! Everything else keeps the original Proportional + Phosphor rendering.

pub const MAC_CONTROL: &str = "\u{2303}";
pub const MAC_OPTION: &str = "\u{2325}";
pub const MAC_SHIFT: &str = "\u{21E7}";
pub const MAC_COMMAND: &str = "\u{2318}";

pub const MODIFIER_GLYPH_FONT: &str = "modifier_glyphs";

/// Visual scale applied to Apple Symbols (does not affect layout metrics much).
pub const MODIFIER_GLYPH_TWEAK_SCALE: f32 = 1.15;
/// Slightly larger than the old 0.33 Phosphor icon size.
pub const MODIFIER_SYMBOL_SIZE_RATIO: f32 = 0.38;
/// Slightly larger than the old 0.20 hold strip size.
pub const MODIFIER_HOLD_SIZE_RATIO: f32 = 0.26;

#[cfg(target_os = "macos")]
static MODIFIER_GLYPH_FONT_LOADED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[cfg(target_os = "macos")]
const MODIFIER_FONT_PATHS: &[&str] = &["/System/Library/Fonts/Apple Symbols.ttf"];

#[cfg(target_os = "macos")]
pub fn uses_apple_symbols() -> bool {
    modifier_glyph_font_available()
}

#[cfg(not(target_os = "macos"))]
pub fn uses_apple_symbols() -> bool {
    false
}

#[cfg(target_os = "macos")]
pub fn modifier_glyph_font_available() -> bool {
    MODIFIER_GLYPH_FONT_LOADED.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(not(target_os = "macos"))]
pub fn modifier_glyph_font_available() -> bool {
    false
}

pub fn control_symbol() -> &'static str {
    if uses_apple_symbols() {
        MAC_CONTROL
    } else {
        "\u{2388}"
    }
}

pub fn option_symbol() -> &'static str {
    if uses_apple_symbols() {
        MAC_OPTION
    } else {
        egui_phosphor::regular::OPTION
    }
}

pub fn shift_symbol() -> &'static str {
    if uses_apple_symbols() {
        MAC_SHIFT
    } else {
        egui_phosphor::regular::ARROW_FAT_UP
    }
}

pub fn command_symbol() -> &'static str {
    if uses_apple_symbols() {
        MAC_COMMAND
    } else {
        egui_phosphor::fill::DIAMOND
    }
}

pub fn modifier_symbol_for_label(label: &str) -> &str {
    match label {
        "LC" | "RC" => control_symbol(),
        "LS" | "RS" => shift_symbol(),
        "LA" | "RA" => option_symbol(),
        "LG" | "RG" => command_symbol(),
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
    if uses_apple_symbols() {
        eframe::egui::FontId::new(
            size,
            eframe::egui::FontFamily::Name(MODIFIER_GLYPH_FONT.into()),
        )
    } else {
        eframe::egui::FontId::proportional(size)
    }
}

/// Per-glyph size multiplier and vertical alignment tweaks.
pub fn modifier_glyph_style(ch: char) -> (f32, eframe::egui::Align) {
    use eframe::egui::Align;

    match ch {
        // ⌘ looked too high with the global upward offset.
        '\u{2318}' => (0.94, Align::Center),
        // ⇧ looked vertically stretched at the global scale.
        '\u{21E7}' => (0.82, Align::Center),
        '\u{2325}' => (1.0, Align::Center),
        '\u{2303}' => (1.0, Align::Center),
        _ => (1.0, Align::Center),
    }
}

#[cfg(target_os = "macos")]
fn install_modifier_glyph_font(fonts: &mut eframe::egui::FontDefinitions, bytes: Vec<u8>) {
    use eframe::egui::{FontData, FontFamily, FontTweak};

    let data = FontData::from_owned(bytes).tweak(FontTweak {
        scale: MODIFIER_GLYPH_TWEAK_SCALE,
        y_offset_factor: 0.0,
        ..Default::default()
    });
    fonts.font_data.insert(MODIFIER_GLYPH_FONT.into(), data.into());
    fonts.families.insert(
        FontFamily::Name(MODIFIER_GLYPH_FONT.into()),
        vec![MODIFIER_GLYPH_FONT.into()],
    );
    MODIFIER_GLYPH_FONT_LOADED.store(true, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(target_os = "macos")]
pub fn register_modifier_glyph_font(fonts: &mut eframe::egui::FontDefinitions) {
    for path in MODIFIER_FONT_PATHS {
        if let Ok(bytes) = std::fs::read(path) {
            install_modifier_glyph_font(fonts, bytes);
            return;
        }
    }

    eprintln!(
        "Warning: Apple Symbols font not found; modifier keys will use Phosphor icons."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifier_symbols_match_platform() {
        #[cfg(target_os = "macos")]
        {
            let mut fonts = eframe::egui::FontDefinitions::default();
            register_modifier_glyph_font(&mut fonts);
        }

        if uses_apple_symbols() {
            assert_eq!(option_symbol(), MAC_OPTION);
            assert_eq!(command_symbol(), MAC_COMMAND);
        } else {
            assert_eq!(option_symbol(), egui_phosphor::regular::OPTION);
            assert_eq!(command_symbol(), egui_phosphor::fill::DIAMOND);
        }
    }

    #[test]
    fn per_glyph_styles_differ_for_command_and_shift() {
        use eframe::egui::Align;

        let (cmd_scale, cmd_align) = modifier_glyph_style('\u{2318}');
        let (shift_scale, shift_align) = modifier_glyph_style('\u{21E7}');
        assert!(cmd_scale < 1.0);
        assert!(shift_scale < cmd_scale);
        assert_eq!(cmd_align, Align::Center);
        assert_eq!(shift_align, Align::Center);
    }
}

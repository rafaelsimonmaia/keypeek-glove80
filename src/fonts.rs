//! System UI font registration for egui.
//!
//! On macOS, San Francisco (`.SF NS`) is installed as the primary proportional font
//! before the first frame. Locale-matched system fonts from `egui-system-fonts` are
//! appended later as deeper fallbacks only.

use eframe::egui::{FontData, FontDefinitions, FontFamily};
use egui_system_fonts::FontStyle;
use std::sync::atomic::{AtomicBool, Ordering};
use system_fonts::{find_from_presets, FontPreset, FoundFontSource};

#[cfg(target_os = "macos")]
const MAC_UI_FONT_FAMILIES: &[&str] = &[".SF NS", "System Font"];

const MAC_UI_FONT_KEY: &str = "sf_ns";

#[cfg(target_os = "macos")]
static SF_NS_LOADED: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "macos")]
pub fn system_ui_font_available() -> bool {
    SF_NS_LOADED.load(Ordering::Relaxed)
}

#[cfg(not(target_os = "macos"))]
pub fn system_ui_font_available() -> bool {
    false
}

pub fn build_font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Fill);

    #[cfg(target_os = "macos")]
    if install_proportional_font(&mut fonts, MAC_UI_FONT_FAMILIES, MAC_UI_FONT_KEY) {
        SF_NS_LOADED.store(true, Ordering::Relaxed);
    } else {
        eprintln!("Warning: .SF NS not found; overlay will use egui default fonts.");
    }

    fonts
}

pub fn register_ui_fonts(ctx: &eframe::egui::Context) {
    egui_system_fonts::add_auto(ctx, FontStyle::Sans);
}

fn install_proportional_font(
    fonts: &mut FontDefinitions,
    family_names: &[&str],
    font_key: &str,
) -> bool {
    let families: Vec<String> = family_names.iter().map(|name| (*name).to_string()).collect();
    let Some(found) = find_from_presets([FontPreset::Custom(families)], FontStyle::Sans)
        .into_iter()
        .next()
    else {
        return false;
    };

    let Some(bytes) = read_found_font(found.source) else {
        return false;
    };

    fonts
        .font_data
        .insert(font_key.to_string(), FontData::from_owned(bytes).into());
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, font_key.to_string());
    true
}

fn read_found_font(source: FoundFontSource) -> Option<Vec<u8>> {
    match source {
        FoundFontSource::Path(path) => std::fs::read(path).ok(),
        FoundFontSource::Bytes(bytes) => Some(bytes.as_ref().to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_installs_sf_ns_as_primary_proportional() {
        SF_NS_LOADED.store(false, Ordering::Relaxed);
        let fonts = build_font_definitions();
        assert!(system_ui_font_available());
        assert!(fonts.font_data.contains_key(MAC_UI_FONT_KEY));
        assert_eq!(
            fonts.families.get(&FontFamily::Proportional).and_then(|f| f.first()),
            Some(&MAC_UI_FONT_KEY.to_string())
        );
    }
}

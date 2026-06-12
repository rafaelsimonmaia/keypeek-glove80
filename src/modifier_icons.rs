use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use zmk_studio_api::Keycode;

/// Bundled macOS SF Symbol exports (see `scripts/export_modifier_icons.swift`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModifierIcon {
    Control,
    Option,
    Shift,
    Command,
}

impl ModifierIcon {
    pub fn from_keycode(keycode: Keycode) -> Option<Self> {
        match keycode {
            Keycode::LEFT_CONTROL | Keycode::RIGHT_CONTROL => Some(Self::Control),
            Keycode::LEFT_ALT | Keycode::RIGHT_ALT => Some(Self::Option),
            Keycode::LEFT_SHIFT | Keycode::RIGHT_SHIFT => Some(Self::Shift),
            Keycode::LEFT_COMMAND | Keycode::RIGHT_COMMAND => Some(Self::Command),
            _ => None,
        }
    }

    pub fn from_modifier_label(label: &str) -> Option<Self> {
        match label {
            "LC" | "RC" => Some(Self::Control),
            "LA" | "RA" => Some(Self::Option),
            "LS" | "RS" => Some(Self::Shift),
            "LG" | "RG" => Some(Self::Command),
            _ => None,
        }
    }

    fn png_bytes(self) -> &'static [u8] {
        match self {
            Self::Control => include_bytes!("../resources/modifiers/control.png"),
            Self::Option => include_bytes!("../resources/modifiers/option.png"),
            Self::Shift => include_bytes!("../resources/modifiers/shift.png"),
            Self::Command => include_bytes!("../resources/modifiers/command.png"),
        }
    }

    fn texture_id(self) -> usize {
        match self {
            Self::Control => 0,
            Self::Shift => 1,
            Self::Option => 2,
            Self::Command => 3,
        }
    }
}

/// Same scale as Phosphor mouse icons in `ui_overlay` (`0.33 * key_size * font_scale`).
pub const SYMBOL_ICON_SCALE: f32 = 0.33;

/// Hold strip icons — slightly smaller than main symbols but same visual weight as mouse glyphs.
pub const HOLD_ICON_SCALE: f32 = 0.28;

pub struct ModifierIconCache {
    textures: [Option<TextureHandle>; 4],
}

impl Default for ModifierIconCache {
    fn default() -> Self {
        Self {
            textures: [None, None, None, None],
        }
    }
}

impl ModifierIconCache {
    pub fn sized_texture(
        &mut self,
        ctx: &Context,
        icon: ModifierIcon,
        display_size: f32,
    ) -> egui::load::SizedTexture {
        let idx = icon.texture_id();
        if self.textures[idx].is_none() {
            let image = image::load_from_memory(icon.png_bytes())
                .expect("modifier PNG decode")
                .to_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            let pixels: Vec<egui::Color32> = image
                .pixels()
                .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
                .collect();
            let color_image = ColorImage {
                size,
                source_size: egui::vec2(image.width() as f32, image.height() as f32),
                pixels,
            };
            self.textures[idx] = Some(ctx.load_texture(
                format!("mod_{idx}"),
                color_image,
                TextureOptions::LINEAR,
            ));
        }

        let handle = self.textures[idx].as_ref().expect("modifier texture");
        egui::load::SizedTexture::new(handle.id(), egui::vec2(display_size, display_size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifier_icon_from_keycode() {
        assert_eq!(
            ModifierIcon::from_keycode(Keycode::LEFT_ALT),
            Some(ModifierIcon::Option)
        );
        assert_eq!(ModifierIcon::from_keycode(Keycode::A), None);
    }

    #[test]
    fn modifier_icon_from_label() {
        assert_eq!(
            ModifierIcon::from_modifier_label("LG"),
            Some(ModifierIcon::Command)
        );
    }
}

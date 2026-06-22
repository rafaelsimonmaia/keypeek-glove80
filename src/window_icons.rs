//! Bundled PNG icons for the Window layer (converted from rectangle-window-icons SVGs).

use eframe::egui;
use std::collections::HashMap;

const ICONS: &[(&str, &[u8])] = &[
    ("almost_max", include_bytes!("../resources/window-icons/almost_max.png")),
    ("bc_sixth", include_bytes!("../resources/window-icons/bc_sixth.png")),
    ("bl_sixth", include_bytes!("../resources/window-icons/bl_sixth.png")),
    ("bottom_half", include_bytes!("../resources/window-icons/bottom_half.png")),
    ("bottom_left", include_bytes!("../resources/window-icons/bottom_left.png")),
    ("bottom_right", include_bytes!("../resources/window-icons/bottom_right.png")),
    ("br_sixth", include_bytes!("../resources/window-icons/br_sixth.png")),
    ("center", include_bytes!("../resources/window-icons/center.png")),
    ("center_half", include_bytes!("../resources/window-icons/center_half.png")),
    ("center_third", include_bytes!("../resources/window-icons/center_third.png")),
    ("center_twothird", include_bytes!("../resources/window-icons/center_twothird.png")),
    ("first_third", include_bytes!("../resources/window-icons/first_third.png")),
    ("first_twothird", include_bytes!("../resources/window-icons/first_twothird.png")),
    ("last_third", include_bytes!("../resources/window-icons/last_third.png")),
    ("last_twothird", include_bytes!("../resources/window-icons/last_twothird.png")),
    ("larger", include_bytes!("../resources/window-icons/larger.png")),
    ("left_half", include_bytes!("../resources/window-icons/left_half.png")),
    ("max_height", include_bytes!("../resources/window-icons/max_height.png")),
    ("maximize", include_bytes!("../resources/window-icons/maximize.png")),
    ("move_down", include_bytes!("../resources/window-icons/move_down.png")),
    ("move_left", include_bytes!("../resources/window-icons/move_left.png")),
    ("move_right", include_bytes!("../resources/window-icons/move_right.png")),
    ("move_up", include_bytes!("../resources/window-icons/move_up.png")),
    ("next_display", include_bytes!("../resources/window-icons/next_display.png")),
    ("prev_display", include_bytes!("../resources/window-icons/prev_display.png")),
    ("restore", include_bytes!("../resources/window-icons/restore.png")),
    ("right_half", include_bytes!("../resources/window-icons/right_half.png")),
    ("smaller", include_bytes!("../resources/window-icons/smaller.png")),
    ("tc_sixth", include_bytes!("../resources/window-icons/tc_sixth.png")),
    ("tl_sixth", include_bytes!("../resources/window-icons/tl_sixth.png")),
    ("top_half", include_bytes!("../resources/window-icons/top_half.png")),
    ("top_left", include_bytes!("../resources/window-icons/top_left.png")),
    ("top_right", include_bytes!("../resources/window-icons/top_right.png")),
    ("tr_sixth", include_bytes!("../resources/window-icons/tr_sixth.png")),
];

pub struct WindowIconTextures {
    textures: HashMap<String, egui::TextureHandle>,
}

impl WindowIconTextures {
    pub fn load(ctx: &egui::Context) -> Self {
        let mut textures = HashMap::with_capacity(ICONS.len());
        for (name, bytes) in ICONS {
            if let Ok(image) = image::load_from_memory(bytes) {
                let rgba = image.to_rgba8();
                let size = [rgba.width() as _, rgba.height() as _];
                let color_image =
                    egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                textures.insert(
                    (*name).to_string(),
                    ctx.load_texture(
                        format!("window_icon_{name}"),
                        color_image,
                        egui::TextureOptions::LINEAR,
                    ),
                );
            }
        }
        Self { textures }
    }

    pub fn get(&self, name: &str) -> Option<&egui::TextureHandle> {
        self.textures.get(name)
    }
}

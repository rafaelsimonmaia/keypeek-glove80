use crate::connect_profile;
use std::collections::HashMap;
use std::io::{Read, Write};

use zmk_studio_api::proto::zmk::keymap::BehaviorBinding;
use zmk_studio_api::{Behavior, ClientError, HidUsage, StudioClient};

use super::tailorkey;

/// Mirrors zmk-studio-api's internal BehaviorRole (not publicly exported).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum BehaviorRole {
    KeyPress,
    KeyToggle,
    LayerTap,
    ModTap,
    StickyKey,
    StickyLayer,
    MomentaryLayer,
    ToggleLayer,
    ToLayer,
    Bluetooth,
    ExternalPower,
    OutputSelection,
    Backlight,
    Underglow,
    MouseKeyPress,
    MouseMove,
    MouseScroll,
    CapsWord,
    KeyRepeat,
    Reset,
    Bootloader,
    SoftOff,
    StudioUnlock,
    GraveEscape,
    Transparent,
    None,
}

fn role_from_display_name(name: &str) -> Option<BehaviorRole> {
    let n = name.trim().to_ascii_lowercase();
    match n.as_str() {
        "key press" => Some(BehaviorRole::KeyPress),
        "key toggle" => Some(BehaviorRole::KeyToggle),
        "layer-tap" => Some(BehaviorRole::LayerTap),
        "mod-tap" => Some(BehaviorRole::ModTap),
        "sticky key" => Some(BehaviorRole::StickyKey),
        "sticky layer" => Some(BehaviorRole::StickyLayer),
        "momentary layer" => Some(BehaviorRole::MomentaryLayer),
        "toggle layer" => Some(BehaviorRole::ToggleLayer),
        "to layer" => Some(BehaviorRole::ToLayer),
        "bluetooth" => Some(BehaviorRole::Bluetooth),
        "external power" => Some(BehaviorRole::ExternalPower),
        "output selection" => Some(BehaviorRole::OutputSelection),
        "backlight" => Some(BehaviorRole::Backlight),
        "underglow" => Some(BehaviorRole::Underglow),
        "mouse key press" | "mouse_key_press" | "mkp" => Some(BehaviorRole::MouseKeyPress),
        "caps word" => Some(BehaviorRole::CapsWord),
        "key repeat" => Some(BehaviorRole::KeyRepeat),
        "reset" => Some(BehaviorRole::Reset),
        "bootloader" => Some(BehaviorRole::Bootloader),
        "studio unlock" => Some(BehaviorRole::StudioUnlock),
        "grave/escape" => Some(BehaviorRole::GraveEscape),
        "transparent" => Some(BehaviorRole::Transparent),
        "none" => Some(BehaviorRole::None),
        "mouse move" | "mouse_move" | "mmv" => Some(BehaviorRole::MouseMove),
        "mouse scroll" | "mouse_scroll" | "msc" => Some(BehaviorRole::MouseScroll),
        "z_so_off" => Some(BehaviorRole::SoftOff),
        _ => None,
    }
}

/// Cached behavior metadata from the connected ZMK device.
pub struct BehaviorCatalog {
    names: HashMap<u32, String>,
    roles: HashMap<u32, BehaviorRole>,
}

impl BehaviorCatalog {
    pub fn load<T: Read + Write>(client: &mut StudioClient<T>) -> Result<Self, ClientError> {
        connect_profile::checkpoint("list_all_behaviors");
        let ids = client.list_all_behaviors()?;
        let behavior_count = ids.len();
        let mut names = HashMap::with_capacity(behavior_count);
        let mut roles = HashMap::new();

        connect_profile::checkpoint_note(
            "get_behavior_details",
            Some(format!("{behavior_count} behaviors")),
        );
        for id in ids {
            let details = client.get_behavior_details(id)?;
            let name = tailorkey::normalize_behavior_name(&details.display_name);
            if let Some(role) = role_from_display_name(&name) {
                roles.insert(id, role);
            }
            names.insert(id, name);
        }

        Ok(Self { names, roles })
    }

    pub fn name(&self, behavior_id: i32) -> Option<&str> {
        u32::try_from(behavior_id)
            .ok()
            .and_then(|id| self.names.get(&id))
            .map(|s| s.as_str())
    }

    pub fn resolve_binding(&self, binding: &BehaviorBinding) -> Behavior {
        let Ok(binding_behavior_id) = u32::try_from(binding.behavior_id) else {
            return unknown(binding);
        };

        if let Some(role) = self.roles.get(&binding_behavior_id).copied() {
            return self.resolve_role(role, binding);
        }

        Behavior::Unknown {
            behavior_id: binding.behavior_id,
            param1: binding.param1,
            param2: binding.param2,
        }
    }

    fn resolve_role(&self, role: BehaviorRole, binding: &BehaviorBinding) -> Behavior {
        match role {
            BehaviorRole::KeyPress => Behavior::KeyPress(HidUsage::from_encoded(binding.param1)),
            BehaviorRole::KeyToggle => Behavior::KeyToggle(HidUsage::from_encoded(binding.param1)),
            BehaviorRole::LayerTap => Behavior::LayerTap {
                layer_id: binding.param1,
                tap: HidUsage::from_encoded(binding.param2),
            },
            BehaviorRole::ModTap => Behavior::ModTap {
                hold: HidUsage::from_encoded(binding.param1),
                tap: HidUsage::from_encoded(binding.param2),
            },
            BehaviorRole::StickyKey => {
                Behavior::StickyKey(HidUsage::from_encoded(binding.param1))
            }
            BehaviorRole::StickyLayer => Behavior::StickyLayer {
                layer_id: binding.param1,
            },
            BehaviorRole::MomentaryLayer => Behavior::MomentaryLayer {
                layer_id: binding.param1,
            },
            BehaviorRole::ToggleLayer => Behavior::ToggleLayer {
                layer_id: binding.param1,
            },
            BehaviorRole::ToLayer => Behavior::ToLayer {
                layer_id: binding.param1,
            },
            BehaviorRole::Bluetooth => Behavior::Bluetooth {
                command: binding.param1,
                value: binding.param2,
            },
            BehaviorRole::ExternalPower => Behavior::ExternalPower {
                value: binding.param1,
            },
            BehaviorRole::OutputSelection => Behavior::OutputSelection {
                value: binding.param1,
            },
            BehaviorRole::Backlight => Behavior::Backlight {
                command: binding.param1,
                value: binding.param2,
            },
            BehaviorRole::Underglow => Behavior::Underglow {
                command: binding.param1,
                value: binding.param2,
            },
            BehaviorRole::MouseKeyPress => Behavior::MouseKeyPress {
                value: binding.param1,
            },
            BehaviorRole::MouseMove => Behavior::MouseMove {
                value: binding.param1,
            },
            BehaviorRole::MouseScroll => Behavior::MouseScroll {
                value: binding.param1,
            },
            BehaviorRole::CapsWord => Behavior::CapsWord,
            BehaviorRole::KeyRepeat => Behavior::KeyRepeat,
            BehaviorRole::Reset => Behavior::Reset,
            BehaviorRole::Bootloader => Behavior::Bootloader,
            BehaviorRole::SoftOff => Behavior::SoftOff,
            BehaviorRole::StudioUnlock => Behavior::StudioUnlock,
            BehaviorRole::GraveEscape => Behavior::GraveEscape,
            BehaviorRole::Transparent => Behavior::Transparent,
            BehaviorRole::None => Behavior::None,
        }
    }
}

fn unknown(binding: &BehaviorBinding) -> Behavior {
    Behavior::Unknown {
        behavior_id: binding.behavior_id,
        param1: binding.param1,
        param2: binding.param2,
    }
}

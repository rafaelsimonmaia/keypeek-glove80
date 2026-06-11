use zmk_studio_api::proto::zmk::keymap::BehaviorBinding;
use zmk_studio_api::Behavior;

use crate::layout_key::{Label, LayoutKey};

use super::behavior::behavior_to_layout_key_with_layers;
use super::catalog::BehaviorCatalog;
use super::tailorkey;

pub fn binding_to_layout_key(
    binding: &BehaviorBinding,
    catalog: &BehaviorCatalog,
    layer_names: &[String],
) -> Option<LayoutKey> {
    let mut behavior = catalog.resolve_binding(binding);

    if let Behavior::Unknown {
        behavior_id,
        param1,
        param2,
    } = behavior
    {
        if let Some(name) = catalog.name(behavior_id) {
            if let Some(resolved) = tailorkey::resolve_unknown(name, param1, param2) {
                behavior = resolved;
            } else if let Some(label) = tailorkey::macro_tap_label(name) {
                return Some(LayoutKey {
                    tap: Label::new(label),
                    ..Default::default()
                });
            }
        }
    }

    behavior_to_layout_key_with_layers(&behavior, layer_names)
}

/// Apply TailorKey resolution on top of studio-api [`Behavior`] values.
pub fn enhance_behavior(behavior: Behavior, catalog: &BehaviorCatalog) -> Behavior {
    let Behavior::Unknown {
        behavior_id,
        param1,
        param2,
    } = behavior
    else {
        return behavior;
    };

    let Some(name) = catalog.name(behavior_id) else {
        return Behavior::Unknown {
            behavior_id,
            param1,
            param2,
        };
    };

    tailorkey::resolve_unknown(name, param1, param2).unwrap_or(Behavior::Unknown {
        behavior_id,
        param1,
        param2,
    })
}

pub fn behavior_to_layout_key_from_enhanced(
    behavior: Behavior,
    catalog: &BehaviorCatalog,
    layer_names: &[String],
) -> Option<LayoutKey> {
    let behavior = enhance_behavior(behavior, catalog);

    if let Behavior::Unknown {
        behavior_id,
        ..
    } = &behavior
    {
        if let Some(name) = catalog.name(*behavior_id) {
            if let Some(label) = tailorkey::macro_tap_label(name) {
                return Some(LayoutKey {
                    tap: Label::new(label),
                    ..Default::default()
                });
            }
        }
    }

    behavior_to_layout_key_with_layers(&behavior, layer_names)
}

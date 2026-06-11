use zmk_studio_api::proto::zmk::keymap::BehaviorBinding;
use zmk_studio_api::Behavior;

use crate::layout_key::{Label, LayoutKey};

use super::behavior::behavior_to_layout_key_with_layers;
use super::catalog::BehaviorCatalog;
use super::cursor;
use super::tailorkey;

pub fn binding_to_layout_key(
    binding: &BehaviorBinding,
    catalog: &BehaviorCatalog,
    layer_names: &[String],
    layer_idx: usize,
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
            } else if let Some(label) = cursor::cursor_macro_label(name)
                .or_else(|| tailorkey::macro_tap_label(name))
            {
                return Some(cursor_macro_layout_key(label, name, layer_idx, layer_names));
            }
        }
    }

    behavior_to_layout_key_with_layers(&behavior, layer_names, Some(layer_idx))
}

fn cursor_macro_layout_key(
    label: &str,
    behavior_name: &str,
    layer_idx: usize,
    layer_names: &[String],
) -> LayoutKey {
    use crate::layout_key::{KeyAccent, KeycodeKind};

    let lower = behavior_name.to_ascii_lowercase();
    let accent = if cursor::is_cursor_layer(layer_idx, layer_names)
        && (lower.contains("cur_select") || lower.contains("cur_extend"))
    {
        Some(KeyAccent::CursorSelection)
    } else {
        None
    };

    LayoutKey {
        tap: Label::new(label),
        kind: KeycodeKind::Special,
        accent,
        ..Default::default()
    }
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
    layer_idx: usize,
) -> Option<LayoutKey> {
    let behavior = enhance_behavior(behavior, catalog);

    if let Behavior::Unknown {
        behavior_id,
        ..
    } = &behavior
    {
        if let Some(name) = catalog.name(*behavior_id) {
            if let Some(label) = cursor::cursor_macro_label(name)
                .or_else(|| tailorkey::macro_tap_label(name))
            {
                return Some(cursor_macro_layout_key(label, name, layer_idx, layer_names));
            }
        }
    }

    behavior_to_layout_key_with_layers(&behavior, layer_names, Some(layer_idx))
}

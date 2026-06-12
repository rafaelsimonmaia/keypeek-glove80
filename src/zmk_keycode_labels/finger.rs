use crate::layout_key::{Label, LayoutKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FingerHand {
    Left,
    Right,
}

/// TailorKey bilateral finger layers (L-Pinky … R-Pinky).
pub fn finger_layer_hand(layer_idx: usize, layer_names: &[String]) -> Option<FingerHand> {
    if let Some(name) = layer_names.get(layer_idx) {
        let lower = name.to_ascii_lowercase();
        if lower.contains("left") || lower.starts_with("l-") {
            return Some(FingerHand::Left);
        }
        if lower.contains("right") || lower.starts_with("r-") {
            return Some(FingerHand::Right);
        }
    }

    match layer_idx {
        3..=6 => Some(FingerHand::Left),
        7..=10 => Some(FingerHand::Right),
        _ => None,
    }
}

pub fn is_left_key(key_center_x: f32, layout_width: f32) -> bool {
    key_center_x < layout_width / 2.0
}

/// Uppercase single-letter labels on TailorKey finger layers (both hands).
pub fn apply_finger_layer_casing(
    key: &LayoutKey,
    layer_idx: usize,
    layer_names: &[String],
    _key_center_x: f32,
    _layout_width: f32,
) -> LayoutKey {
    if finger_layer_hand(layer_idx, layer_names).is_none() {
        return key.clone();
    }

    let mut adjusted = key.clone();
    adjusted.tap = case_label(&adjusted.tap, true);
    adjusted
}

fn case_label(label: &Label, uppercase: bool) -> Label {
    Label {
        full: case_letter_text(&label.full, uppercase),
        short: label
            .short
            .as_ref()
            .map(|s| case_letter_text(s, uppercase)),
    }
}

fn case_letter_text(text: &str, uppercase: bool) -> String {
    if !is_single_letter(text) {
        return text.to_string();
    }
    if uppercase {
        text.to_uppercase()
    } else {
        text.to_lowercase()
    }
}

fn is_single_letter(text: &str) -> bool {
    let mut chars = text.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finger_layer_hand_from_name() {
        let names = vec![
            "layer_HRM".into(),
            "layer_Typing".into(),
            "layer_Autoshift".into(),
            "layer_LeftPinky".into(),
            "layer_LeftRingy".into(),
            "layer_LeftMiddy".into(),
            "layer_LeftIndex".into(),
            "layer_RightIndex".into(),
        ];
        assert_eq!(finger_layer_hand(6, &names), Some(FingerHand::Left));
        assert_eq!(finger_layer_hand(7, &names), Some(FingerHand::Right));
        assert_eq!(finger_layer_hand(0, &names), None);
    }

    #[test]
    fn active_hand_gets_uppercase() {
        let names = vec!["layer_LeftIndex".into()];
        let key = LayoutKey {
            tap: Label::new("q"),
            ..Default::default()
        };
        let left = apply_finger_layer_casing(&key, 0, &names, 0.2, 1.0);
        assert_eq!(left.tap.full, "Q");
    }

    #[test]
    fn inactive_hand_also_gets_uppercase() {
        let names = vec!["layer_LeftIndex".into()];
        let key = LayoutKey {
            tap: Label::new("j"),
            ..Default::default()
        };
        let right = apply_finger_layer_casing(&key, 0, &names, 0.8, 1.0);
        assert_eq!(right.tap.full, "J");
    }

    #[test]
    fn non_letter_labels_unchanged() {
        let names = vec!["layer_RightIndex".into()];
        let key = LayoutKey {
            tap: Label::new("F1"),
            ..Default::default()
        };
        let adjusted = apply_finger_layer_casing(&key, 0, &names, 0.8, 1.0);
        assert_eq!(adjusted.tap.full, "F1");
    }
}

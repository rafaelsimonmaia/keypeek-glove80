use crate::modifier_icons::ModifierIcon;

#[derive(PartialEq, Eq, Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum KeycodeKind {
    #[default]
    Basic,
    Modifier,
    Special,
}

/// TailorKey layer color groups (matches MoErgo reference charts).
#[derive(PartialEq, Eq, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum KeyAccent {
    CursorEdit,
    CursorModifier,
    CursorClipboard,
    CursorSelection,
    CursorSearch,
    CursorBrowser,
    CursorNav,
    MousePointer,
    MouseSpeed,
    MouseClipboard,
    MouseModifier,
    MouseMenu,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Label {
    /// Full label text (e.g., "Enter", "Shift")
    pub full: String,

    /// Optional shorter version (e.g., "Ent", "Shft")
    pub short: Option<String>,
}

impl Label {
    pub fn new(full: impl Into<String>) -> Self {
        Label {
            full: full.into(),
            short: None,
        }
    }

    pub fn with_short(full: impl Into<String>, short: impl Into<String>) -> Self {
        Label {
            full: full.into(),
            short: Some(short.into()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.full.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LayoutKey {
    /// Primary key action label (e.g., "A", "Enter", "L1")
    pub tap: Label,

    /// Hold action label for hold-tap keys (e.g., "Shift" for MT(LSFT, KC_A))
    pub hold: Option<Label>,

    /// Symbol/icon for the key (Phosphor icon font, or use `modifier_icon` for macOS PNGs)
    pub symbol: Option<String>,

    /// Bundled macOS modifier glyph (PNG) for the main key face
    #[serde(skip)]
    pub modifier_icon: Option<ModifierIcon>,

    /// Bundled macOS modifier glyph (PNG) for mod-tap / hold strip
    #[serde(skip)]
    pub hold_modifier_icon: Option<ModifierIcon>,

    /// Visual classification for coloring
    pub kind: KeycodeKind,

    /// Layer this key activates (for MO, LT, TO, etc.) - used for coloring
    pub layer_ref: Option<u8>,

    /// Optional TailorKey layer accent color override
    pub accent: Option<KeyAccent>,
}

impl Default for LayoutKey {
    fn default() -> Self {
        LayoutKey {
            tap: Label::default(),
            hold: None,
            symbol: None,
            modifier_icon: None,
            hold_modifier_icon: None,
            kind: KeycodeKind::Basic,
            layer_ref: None,
            accent: None,
        }
    }
}

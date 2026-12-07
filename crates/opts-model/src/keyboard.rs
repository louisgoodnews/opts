//! Keyboard configuration values (`Inputs/keyboard.cfg`): the `[game]` and `[vehicles]` entries,
//! copied from the parser. A binding's modifier bits are copied as the parser reads them, so
//! the flags here are the parser's own answers, never re-derived.

/// Section a key binding is listed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySection {
    /// `[game]`: engine commands (`sim_pause`, `view_set_driver`, …).
    Game,
    /// `[vehicles]`: names of vehicle script triggers (`bus_doorfront0`, `horn`, …).
    Vehicles,
}

/// One `[entry]` of `keyboard.cfg`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyBindingRecord {
    /// Section the entry belongs to.
    pub section: KeySection,
    /// Action (for `[vehicles]`, a script trigger name).
    pub action: String,
    /// DirectInput keyboard scan code (index into the `.kyb` key-name tables).
    pub scan_code: u16,
    /// Modifier mask as written: bit 1 = held key, bit 2 = Shift, bit 4 = Ctrl.
    pub modifiers: u8,
    /// Bit 1: a held key (the parser's `held()`).
    pub held: bool,
    /// Bit 2: Shift must be pressed (the parser's `shift()`).
    pub shift: bool,
    /// Bit 4: Ctrl must be pressed (the parser's `ctrl()`).
    pub ctrl: bool,
}

/// Parsed `keyboard.cfg`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeyboardConfigRecord {
    /// Entries in file order.
    pub bindings: Vec<KeyBindingRecord>,
}

impl KeyboardConfigRecord {
    /// The `[vehicles]` entries (script triggers), in file order.
    pub fn vehicle_bindings(&self) -> impl Iterator<Item = &KeyBindingRecord> {
        self.bindings
            .iter()
            .filter(|b| b.section == KeySection::Vehicles)
    }
}

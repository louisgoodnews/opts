//! The traffic rules of a map tile (`[rule]`, M-0177 S6b2), as plain values copied from the parser.

/// The spline or object a traffic rule is declared on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleOwnerRecord {
    /// The rule belongs to the spline at `index` in the tile's spline list.
    Spline {
        /// Index into the tile's splines.
        index: usize,
        /// ID code of that spline.
        id_code: u64,
    },
    /// The rule belongs to the object at `index` in the tile's object list.
    Object {
        /// Index into the tile's objects.
        index: usize,
        /// ID code of that object.
        id_code: u64,
    },
}

/// One traffic rule (`[rule]`): owner, path, rule type name, value and flag.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapTrafficRuleRecord {
    /// The owner, when the rule could be tied to one.
    pub owner: Option<RuleOwnerRecord>,
    /// Index of the path the rule applies to.
    pub path_index: usize,
    /// Rule type name as written (for example `speedlimit`).
    pub rule_type: String,
    /// Rule value.
    pub value: f32,
    /// Rule flag bits.
    pub flag: u32,
}

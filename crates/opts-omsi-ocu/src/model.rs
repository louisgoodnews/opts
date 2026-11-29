//! The typed values of a `.ocu` file.

/// A calendar date as written in the file (`yyyymmdd`), with the month and day range checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// The year, four digits.
    pub year: u16,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day, 1 to 31. The day is not checked against the month.
    pub day: u8,
}

/// The validity range of a car-use file, from `[valid]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidRange {
    /// The first day the rules apply.
    pub first: Date,
    /// The last day the rules apply.
    pub last: Date,
}

/// One row of `[number_tour]`: a fleet number and a tour name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberTour {
    /// The fleet number (`3010` in the observed rows).
    pub fleet: u32,
    /// The tour name, kept as written.
    pub tour: String,
}

/// One row of `[type_tour]`: a first field that is text, and a tour name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeTour {
    /// The first field, kept as written. Its meaning is ❓ in the spec.
    pub kind: String,
    /// The tour name, kept as written.
    pub tour: String,
}

/// The `[types_prefered]` block: a preference factor and the vehicle files it applies to.
#[derive(Debug, Clone, PartialEq)]
pub struct TypesPreferred {
    /// The preference factor, as written (`0.9` in the observed files).
    pub factor: f64,
    /// The vehicle files, in file order.
    pub vehicles: Vec<String>,
}

/// One keyword block: its keyword, its position and its value lines, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcuBlock {
    /// The keyword in lower case, without brackets (`"valid"`).
    pub keyword: String,
    /// 1-based line number of the keyword line.
    pub line: usize,
    /// The value lines in file order, trimmed. Empty for a bare keyword such as `[end]`.
    pub values: Vec<String>,
}

/// A parsed `.ocu` file: its typed fields and every keyword block in file order.
///
/// A keyword that appears more than once keeps its first block in the typed fields; none does in
/// the installation. All blocks stay in [`OcuFile::blocks`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OcuFile {
    /// Every keyword block, in file order, including `[end]` lines and unknown keywords.
    pub blocks: Vec<OcuBlock>,
    /// The `[valid]` range.
    pub valid: Option<ValidRange>,
    /// The `[line]` name.
    pub line: Option<String>,
    /// The `[number_tour]` rows, in file order.
    pub number_tours: Vec<NumberTour>,
    /// The `[type_tour]` rows, in file order.
    pub type_tours: Vec<TypeTour>,
    /// The `[types_prefered]` block.
    pub types_preferred: Option<TypesPreferred>,
    /// The `[onlytypes]` vehicle files.
    pub only_types: Option<Vec<String>>,
}

impl OcuFile {
    /// The first block with this keyword. The lookup ignores ASCII case.
    #[must_use]
    pub fn block(&self, keyword: &str) -> Option<&OcuBlock> {
        let key = keyword.to_ascii_lowercase();
        self.blocks.iter().find(|b| b.keyword == key)
    }
}

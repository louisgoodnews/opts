//! The contents of an install's `Weather` folder as records: the presets with their localised
//! texts (`.dsc`), and the cloud catalogue (`clouds.cfg`). The preset values are in
//! [`crate::weather`]. Plain values, copied field by field from the parser.

use std::collections::BTreeMap;

use crate::weather::WeatherFile;

/// Name and description of a `.dsc` file, as the file states them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WeatherText {
    /// `[name]`.
    pub name: String,
    /// `[description]` up to `[end]`.
    pub description: String,
}

/// A preset as found on disk: the file and its texts by OMSI language code.
#[derive(Debug, Clone, PartialEq)]
pub struct PresetFile {
    /// Stable id: the file stem (`Sommerlich`, `#CAVOK`).
    pub id: String,
    /// The preset values of the `.owt`.
    pub weather: WeatherFile,
    /// `.dsc` texts by language code (`DEU`, `ENG`, …).
    pub texts: BTreeMap<String, WeatherText>,
}

/// How a cloud layer is drawn (`clouds.cfg`, last line).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudCover {
    /// Scattered clouds with gaps.
    Scattered,
    /// A closed overcast layer.
    Overcast,
}

/// One `[cloudtype]` of `clouds.cfg`.
#[derive(Debug, Clone, PartialEq)]
pub struct CloudType {
    /// Name (`Cumulus 1`, `Overcast 1`).
    pub name: String,
    /// Texture file below `Texture/`.
    pub texture: String,
    /// Edge length of one texture repeat in metres.
    pub size_m: f32,
    /// Cover class.
    pub cover: CloudCover,
}

/// The cloud catalogue (`Weather/clouds.cfg`), in file order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CloudTypes(pub Vec<CloudType>);

/// The contents of an install's `Weather` folder.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WeatherFolder {
    /// Presets sorted by id.
    pub presets: Vec<PresetFile>,
    /// The cloud catalogue (empty when `clouds.cfg` is missing).
    pub clouds: CloudTypes,
}

//! Weather preset values (`.owt`): fog, wind, temperature, clouds, precipitation and the
//! ground wetness of one preset. Plain values, copied field by field from the parser; they carry
//! no OMSI grammar. The folder, the texts and the cloud catalogue are in [`crate::weather_folder`].

/// What falls from the sky (`[precip]`, first value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrecipKind {
    /// Dry.
    #[default]
    None,
    /// Rain.
    Rain,
    /// Snow.
    Snow,
}

/// `[fog]`: visibility and a thickness factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fog {
    /// Distance in metres at which an object just stands out against the fog.
    pub visibility_m: f32,
    /// Thickness of the fog layer (the file says "height"; 0.5 … 1 observed).
    pub density: f32,
}

/// `[wind]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wind {
    /// Direction the wind comes **from**, degrees clockwise from north.
    pub direction_deg: f32,
    /// Speed in m/s (by plausibility, as the parser documents it).
    pub speed: f32,
}

/// `[temp]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperature {
    /// Air temperature in °C.
    pub celsius: f32,
    /// Dew point in °C (equal to the temperature in fog).
    pub dew_point_c: f32,
}

/// `[clouds]`: one layer, by the name of its type in `clouds.cfg`.
#[derive(Debug, Clone, PartialEq)]
pub struct CloudLayer {
    /// Cloud type name as in `clouds.cfg` (`Cumulus 1`).
    pub kind: String,
    /// Base height in metres.
    pub base_m: f32,
}

/// `[precip]`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Precip {
    /// Type.
    pub kind: PrecipKind,
    /// Second value: an intensity on a 0…255 scale for rain and snow (32 = drizzle).
    pub intensity: f32,
    /// Values 3 to 5, of unknown meaning.
    pub extra: [f32; 3],
}

/// One weather preset (`.owt`), field by field as the parser reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherFile {
    /// `[name]`, with any angle brackets the file carries.
    pub name: String,
    /// `[description]` up to `[end]`, lines joined by `\n`.
    pub description: String,
    /// `[fog]`.
    pub fog: Fog,
    /// `[wind]`.
    pub wind: Wind,
    /// `[temp]`.
    pub temp: Temperature,
    /// `[press]` in hPa.
    pub pressure_hpa: f32,
    /// `[clouds]`; `None` for the file's "no clouds" type.
    pub clouds: Option<CloudLayer>,
    /// `[precip]`.
    pub precip: Precip,
    /// `[groundwet]`, three values of unknown meaning.
    pub ground_wet: [f32; 3],
    /// `[snow]` is present.
    pub snow: bool,
    /// `[snowOnRoad]` is present.
    pub snow_on_road: bool,
}

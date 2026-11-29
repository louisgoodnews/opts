//! Maps the element tree to the typed `SplineProject` model.

use crate::project::{HeightProfile, SplineProject, Texture, TextureWrap, ROOT};
use crate::xml::Element;
use crate::XsliError;

/// Maps the root element to the typed project.
pub(crate) fn project_from_root(root: &Element) -> Result<SplineProject, XsliError> {
    if root.name != ROOT {
        return Err(XsliError::WrongRoot {
            found: root.name.clone(),
        });
    }
    project(root)
}

fn project(e: &Element) -> Result<SplineProject, XsliError> {
    Ok(SplineProject {
        index_id: int(e, "IndexId")?,
        file_name: child(e, "FileName").map(|c| c.text.trim().to_owned()),
        author: child(e, "Author").map(|c| c.text.trim().to_owned()),
        default_length: int(e, "DefaultLength")?,
        half_cant_width: int(e, "HalfCantWidth")?,
        unsaved_changes: flag(e, "UnsavedChanges")?,
        height_profiles: list(e, "HeightProfiles", "HeightProfile", height_profile)?,
        textures: list(e, "Textures", "Texture", texture)?,
        texture_wraps: list(e, "TextureWraps", "TextureWrap", texture_wrap)?,
        history: match child(e, "History") {
            Some(h) => Some(Box::new(project(h)?)),
            None => None,
        },
    })
}

fn height_profile(e: &Element) -> Result<HeightProfile, XsliError> {
    Ok(HeightProfile {
        index_id: int(e, "IndexId")?,
        name: text(e, "Name")?.to_owned(),
        start_point: number(e, "StartPoint")?,
        end_point: number(e, "EndPoint")?,
        start_height: number(e, "StartHeight")?,
        end_height: number(e, "EndHeight")?,
    })
}

fn texture(e: &Element) -> Result<Texture, XsliError> {
    Ok(Texture {
        index_id: int(e, "IndexId")?,
        filename: text(e, "Filename")?.to_owned(),
        has_transparency: flag(e, "HasTransparency")?,
        has_damage_texture: flag(e, "HasDamageTexture")?,
        puddles: flag(e, "Puddles")?,
        moisture: flag(e, "Moisture")?,
    })
}

fn texture_wrap(e: &Element) -> Result<TextureWrap, XsliError> {
    Ok(TextureWrap {
        index_id: int(e, "IndexId")?,
        texture: match child(e, "Texture") {
            Some(t) => Some(texture(t)?),
            None => None,
        },
        start_point: number(e, "StartPoint")?,
        end_point: number(e, "EndPoint")?,
        start_height: number(e, "StartHeight")?,
        end_height: number(e, "EndHeight")?,
        texture_start_pt: number(e, "TextureStartPt")?,
        texture_end_pt: number(e, "TextureEndPt")?,
    })
}

/// The child element with this name, if any. The first one wins.
fn child<'a>(e: &'a Element, name: &str) -> Option<&'a Element> {
    e.children.iter().find(|c| c.name == name)
}

/// The child element with this name, or a missing-element error naming the parent.
fn required<'a>(e: &'a Element, name: &'static str) -> Result<&'a Element, XsliError> {
    child(e, name).ok_or_else(|| XsliError::MissingElement {
        parent: e.name.clone(),
        element: name,
    })
}

/// The trimmed text of a required child.
fn text<'a>(e: &'a Element, name: &'static str) -> Result<&'a str, XsliError> {
    Ok(required(e, name)?.text.trim())
}

fn int(e: &Element, name: &'static str) -> Result<i64, XsliError> {
    parse_value(e, name, text(e, name)?, "not a whole number")
}

fn number(e: &Element, name: &'static str) -> Result<f64, XsliError> {
    let value: f64 = parse_value(e, name, text(e, name)?, "not a finite number")?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(bad(e, name, "not a finite number"))
    }
}

fn flag(e: &Element, name: &'static str) -> Result<bool, XsliError> {
    match text(e, name)? {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(bad(e, name, "not true or false")),
    }
}

fn parse_value<T: std::str::FromStr>(
    e: &Element,
    name: &'static str,
    raw: &str,
    reason: &'static str,
) -> Result<T, XsliError> {
    raw.parse::<T>().map_err(|_| bad(e, name, reason))
}

fn bad(e: &Element, name: &'static str, reason: &'static str) -> XsliError {
    XsliError::BadValue {
        parent: e.name.clone(),
        element: name,
        reason,
    }
}

/// Maps a container's children: the container may be absent (an empty list), and each child
/// with the item name goes through `item`. Other children are ignored.
fn list<T>(
    e: &Element,
    container: &'static str,
    item: &'static str,
    map: fn(&Element) -> Result<T, XsliError>,
) -> Result<Vec<T>, XsliError> {
    match child(e, container) {
        Some(c) => c
            .children
            .iter()
            .filter(|i| i.name == item)
            .map(map)
            .collect(),
        None => Ok(Vec::new()),
    }
}

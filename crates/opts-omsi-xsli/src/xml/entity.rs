//! Entity and character reference decoding for the `.xsli` text.

use super::XmlError;

/// Decodes the five predefined entities and numeric character references.
pub(super) fn decode_entities(raw: &str, offset: usize) -> Result<String, XmlError> {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(rest.get(..amp).unwrap_or(""));
        let after = rest.get(amp + 1..).unwrap_or("");
        let semi = after.find(';').ok_or(XmlError::UnexpectedEnd)?;
        let entity = after.get(..semi).unwrap_or("");
        let ch = match entity {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => entity
                .strip_prefix("#x")
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| {
                    entity
                        .strip_prefix('#')
                        .and_then(|dec| dec.parse::<u32>().ok())
                })
                .and_then(char::from_u32)
                .ok_or(XmlError::Unsupported {
                    offset,
                    what: "entity other than the predefined five or a character reference",
                })?,
        };
        out.push(ch);
        rest = after.get(semi + 1..).unwrap_or("");
    }
    out.push_str(rest);
    Ok(out)
}

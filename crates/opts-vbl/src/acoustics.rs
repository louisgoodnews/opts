//! Parsing helpers for VBL `acoustics { room ...; portal ... }` declarations.

use opts_script_lang::vbl::VblDiagnostic;

use crate::ast::{ParamDecl, PortalDecl, RoomDecl, VblSpan, VehicleDoc};

/// Validate that every portal references `"exterior"` or a declared room in `doc`.
pub fn validate_acoustics(path: &str, doc: &VehicleDoc) -> Result<(), Vec<VblDiagnostic>> {
    let mut diags = Vec::new();
    for portal in &doc.portals {
        for room in [&portal.from_room, &portal.to_room] {
            if room == "exterior" {
                continue;
            }
            if !doc.rooms.iter().any(|r| &r.name == room) {
                diags.push(VblDiagnostic::from_vbl(
                    "UnknownName",
                    format!(
                        "portal '{}' references undeclared room '{room}'",
                        portal.channel
                    ),
                    path,
                    portal.span.line,
                    portal.span.column,
                ));
            }
        }
    }
    if diags.is_empty() {
        Ok(())
    } else {
        Err(diags)
    }
}

/// Parse a `<name>: <number> [unit]` parameter line inside `params { ... }`.
pub fn parse_param(line: &str, line_no: usize) -> Result<ParamDecl, String> {
    let (lhs, rhs) = line
        .split_once(':')
        .ok_or_else(|| format!("expected 'name: <number> [unit]', got '{line}'"))?;
    let name = lhs.trim();
    if name.is_empty() {
        return Err("parameter name must not be empty".to_owned());
    }
    let mut parts = rhs.split_whitespace();
    let num_str = parts
        .next()
        .ok_or_else(|| format!("missing numeric value for '{name}'"))?;
    let value: f64 = num_str
        .parse()
        .map_err(|_| format!("invalid numeric value '{num_str}' for '{name}'"))?;
    Ok(ParamDecl {
        name: name.to_owned(),
        value,
        unit: parts.next().map(ToOwned::to_owned),
        span: VblSpan {
            line: line_no,
            column: 1,
        },
    })
}

/// Parse a `room <name> [lowpass <hz> Hz] [gain <db> dB]` line.
pub fn parse_room(line: &str, line_no: usize) -> Result<RoomDecl, String> {
    let rest = line
        .strip_prefix("room ")
        .ok_or_else(|| format!("expected 'room <name> ...', got '{line}'"))?;
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    let Some(&name) = tokens.first() else {
        return Err("missing room name".to_owned());
    };
    let mut lowpass_hz = None;
    let mut gain_db = None;
    let mut i = 1;
    while i < tokens.len() {
        match tokens[i] {
            "lowpass" => {
                let val: f32 = tokens
                    .get(i + 1)
                    .ok_or_else(|| "missing lowpass frequency".to_owned())?
                    .parse()
                    .map_err(|_| "invalid lowpass frequency".to_owned())?;
                lowpass_hz = Some(val);
                i += 2;
                if matches!(tokens.get(i).copied(), Some("Hz") | Some("kHz")) {
                    if tokens[i] == "kHz" {
                        lowpass_hz = Some(val * 1000.0);
                    }
                    i += 1;
                }
            }
            "gain" => {
                let val: f32 = tokens
                    .get(i + 1)
                    .ok_or_else(|| "missing gain dB value".to_owned())?
                    .parse()
                    .map_err(|_| "invalid gain dB value".to_owned())?;
                gain_db = Some(val);
                i += 2;
                if matches!(tokens.get(i).copied(), Some("dB")) {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    Ok(RoomDecl {
        name: name.to_owned(),
        lowpass_hz,
        gain_db,
        span: VblSpan {
            line: line_no,
            column: 1,
        },
    })
}

/// Parse a `portal <channel> between <from> <to>` line.
pub fn parse_portal(line: &str, line_no: usize) -> Result<PortalDecl, String> {
    let rest = line
        .strip_prefix("portal ")
        .ok_or_else(|| format!("expected 'portal <channel> between <a> <b>', got '{line}'"))?;
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.len() < 4 || tokens[1] != "between" {
        return Err(format!(
            "expected 'portal <channel> between <a> <b>', got '{line}'"
        ));
    }
    Ok(PortalDecl {
        channel: tokens[0].to_owned(),
        from_room: tokens[2].to_owned(),
        to_room: tokens[3].to_owned(),
        span: VblSpan {
            line: line_no,
            column: 1,
        },
    })
}

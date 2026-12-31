//! Parser for declarative `.vbl` vehicle files (no external runtime).

use opts_script_lang::vbl::VblDiagnostic;

use crate::acoustics::{parse_param, parse_portal, parse_room};
use crate::ast::{VblSpan, VehicleDoc};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Block {
    None,
    Params,
    Acoustics,
}

/// Parse a `.vbl` source string into a [`VehicleDoc`].
pub fn parse_vbl(path: &str, src: &str) -> Result<VehicleDoc, Vec<VblDiagnostic>> {
    let mut name: Option<String> = None;
    let mut header_span = VblSpan { line: 1, column: 1 };
    let mut params = Vec::new();
    let mut rooms = Vec::new();
    let mut portals = Vec::new();
    let mut depth: i32 = 0;
    let mut block = Block::None;
    let mut diags = Vec::new();

    for (idx, raw) in src.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if name.is_none() {
            parse_header(line, path, line_no, &mut name, &mut header_span, &mut diags);
        } else if depth == 2 && !line.starts_with('}') {
            match block {
                Block::Params => match parse_param(line, line_no) {
                    Ok(p) => params.push(p),
                    Err(m) => push_diag(&mut diags, "InvalidNumber", m, path, line_no),
                },
                Block::Acoustics if line.starts_with("room ") => match parse_room(line, line_no) {
                    Ok(r) => rooms.push(r),
                    Err(m) => push_diag(&mut diags, "InvalidNumber", m, path, line_no),
                },
                Block::Acoustics if line.starts_with("portal ") => {
                    match parse_portal(line, line_no) {
                        Ok(p) => portals.push(p),
                        Err(m) => push_diag(&mut diags, "ExpectedToken", m, path, line_no),
                    }
                }
                _ => {}
            }
        } else if line.starts_with("params") && line.contains('{') {
            block = Block::Params;
        } else if line.starts_with("acoustics") && line.contains('{') {
            block = Block::Acoustics;
        }

        depth += line.chars().filter(|&c| c == '{').count() as i32;
        depth -= line.chars().filter(|&c| c == '}').count() as i32;
        if depth < 2 {
            block = Block::None;
        }
        if depth < 0 {
            push_diag(&mut diags, "ExpectedToken", "unexpected '}'", path, line_no);
            depth = 0;
        }
    }

    if name.is_none() && diags.is_empty() {
        push_diag(
            &mut diags,
            "ExpectedToken",
            "empty .vbl file: expected 'vehicle <Name> {'",
            path,
            1,
        );
    }
    if depth != 0 {
        let last = src.lines().count().max(1);
        push_diag(&mut diags, "ExpectedToken", "unclosed '{'", path, last);
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    Ok(VehicleDoc {
        name: name.unwrap_or_default(),
        params,
        rooms,
        portals,
        span: header_span,
    })
}

fn push_diag(
    diags: &mut Vec<VblDiagnostic>,
    kind: &str,
    msg: impl Into<String>,
    path: &str,
    line: usize,
) {
    diags.push(VblDiagnostic::from_vbl(kind, msg, path, line, 1));
}

fn parse_header(
    line: &str,
    path: &str,
    line_no: usize,
    name: &mut Option<String>,
    header_span: &mut VblSpan,
    diags: &mut Vec<VblDiagnostic>,
) {
    let Some(rest) = line.strip_prefix("vehicle ") else {
        push_diag(
            diags,
            "ExpectedToken",
            "expected 'vehicle <Name> {'",
            path,
            line_no,
        );
        return;
    };
    let id = rest.trim_end_matches('{').trim();
    if id.is_empty() {
        push_diag(
            diags,
            "ExpectedToken",
            "missing vehicle name",
            path,
            line_no,
        );
    } else {
        *name = Some(id.to_owned());
        *header_span = VblSpan {
            line: line_no,
            column: 1,
        };
    }
}

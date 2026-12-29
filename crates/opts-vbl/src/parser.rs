//! Parser for declarative `.vbl` vehicle files (no external runtime).

use opts_script_lang::vbl::VblDiagnostic;

use crate::ast::{ParamDecl, VblSpan, VehicleDoc};

/// Parse a `.vbl` source string into a [`VehicleDoc`].
pub fn parse_vbl(path: &str, src: &str) -> Result<VehicleDoc, Vec<VblDiagnostic>> {
    let mut name: Option<String> = None;
    let mut header_span = VblSpan { line: 1, column: 1 };
    let mut params = Vec::new();
    let mut depth: i32 = 0;
    let mut in_params = false;
    let mut diagnostics = Vec::new();

    for (idx, raw) in src.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if name.is_none() {
            parse_header(
                line,
                path,
                line_no,
                &mut name,
                &mut header_span,
                &mut diagnostics,
            );
        } else if in_params && depth == 2 && !line.starts_with('}') {
            match parse_param(line, line_no) {
                Ok(param) => params.push(param),
                Err(msg) => diagnostics.push(VblDiagnostic::from_vbl(
                    "InvalidNumber",
                    msg,
                    path,
                    line_no,
                    1,
                )),
            }
        } else if line.starts_with("params") && line.contains('{') {
            in_params = true;
        }

        let opens = line.chars().filter(|&c| c == '{').count() as i32;
        let closes = line.chars().filter(|&c| c == '}').count() as i32;
        depth += opens - closes;
        if depth < 2 {
            in_params = false;
        }
        if depth < 0 {
            diagnostics.push(VblDiagnostic::from_vbl(
                "ExpectedToken",
                "unexpected closing '}'",
                path,
                line_no,
                1,
            ));
            depth = 0;
        }
    }

    if name.is_none() && diagnostics.is_empty() {
        diagnostics.push(VblDiagnostic::from_vbl(
            "ExpectedToken",
            "empty .vbl file: expected 'vehicle <Name> {'",
            path,
            1,
            1,
        ));
    }
    if depth != 0 {
        diagnostics.push(VblDiagnostic::from_vbl(
            "ExpectedToken",
            "unclosed '{' in .vbl file",
            path,
            src.lines().count().max(1),
            1,
        ));
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    Ok(VehicleDoc {
        name: name.unwrap_or_default(),
        params,
        span: header_span,
    })
}

fn parse_header(
    line: &str,
    path: &str,
    line_no: usize,
    name: &mut Option<String>,
    header_span: &mut VblSpan,
    diagnostics: &mut Vec<VblDiagnostic>,
) {
    if let Some(rest) = line.strip_prefix("vehicle ") {
        let id = rest.trim_end_matches('{').trim();
        if id.is_empty() {
            diagnostics.push(VblDiagnostic::from_vbl(
                "ExpectedToken",
                "missing vehicle name after 'vehicle'",
                path,
                line_no,
                1,
            ));
        } else {
            *name = Some(id.to_owned());
            *header_span = VblSpan {
                line: line_no,
                column: 1,
            };
        }
    } else {
        diagnostics.push(VblDiagnostic::from_vbl(
            "ExpectedToken",
            "expected 'vehicle <Name> {' header",
            path,
            line_no,
            1,
        ));
    }
}

fn parse_param(line: &str, line_no: usize) -> Result<ParamDecl, String> {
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
    let unit = parts.next().map(ToOwned::to_owned);
    Ok(ParamDecl {
        name: name.to_owned(),
        value,
        unit,
        span: VblSpan {
            line: line_no,
            column: 1,
        },
    })
}

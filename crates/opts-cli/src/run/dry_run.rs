//! `--dry-run`: prints the request a command would send (method and parameters) and exits, with no
//! connection to the control server.
//!
//! Every command is answered this way, read-only ones included: the simplest rule that cannot
//! change state. Each printed request carries `side_effects`, taken from the command table (see
//! [`CommandSpec::read_only`](crate::commands::CommandSpec::read_only)), so a reader can see which
//! commands would change the application. The protocol's own `dry_run` parameters (`capture.prune`,
//! `session.change_map`) are not touched: the flag neither adds nor changes them.

use serde_json::{json, Value};

use crate::commands::find;
use crate::output::OutputMode;

/// Printed in place of the control token of `auth`, so a dry run never shows the secret.
const REDACTED: &str = "<redacted>";

/// Whether `method` may change state. A method the table does not know counts as having side
/// effects.
#[must_use]
pub fn has_side_effects(method: &str) -> bool {
    find(method).is_none_or(|spec| spec.has_side_effects())
}

/// The request as a JSON object: `method`, `params` (secrets redacted), `side_effects` and
/// `sent`, which is always `false`.
#[must_use]
pub fn request(method: &str, params: &Value) -> Value {
    let mut params = params.clone();
    if method == "auth" {
        if let Some(obj) = params.as_object_mut().filter(|o| o.contains_key("token")) {
            obj.insert("token".into(), json!(REDACTED));
        }
    }
    json!({
        "method": method,
        "params": params,
        "side_effects": has_side_effects(method),
        "sent": false,
    })
}

/// The text printed for one dry-run request, or `None` in quiet mode. JSON is one document,
/// `{"dry_run": {…}}`.
#[must_use]
pub fn render(mode: OutputMode, method: &str, params: &Value) -> Option<String> {
    let req = request(method, params);
    match mode {
        OutputMode::Json => Some(pretty(&json!({ "dry_run": req }))),
        OutputMode::Human => Some(human_line(&req)),
        OutputMode::Quiet => None,
    }
}

/// The text printed for a batch of requests: JSON is `{"dry_run": [ … ]}`, human is one line each.
#[must_use]
pub fn render_batch(mode: OutputMode, commands: &[(String, Value)]) -> Option<String> {
    let reqs: Vec<Value> = commands
        .iter()
        .map(|(method, params)| request(method, params))
        .collect();
    match mode {
        OutputMode::Json => Some(pretty(&json!({ "dry_run": reqs }))),
        OutputMode::Human => Some(reqs.iter().map(human_line).collect::<Vec<_>>().join("\n")),
        OutputMode::Quiet => None,
    }
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

fn human_line(req: &Value) -> String {
    let method = req["method"].as_str().unwrap_or_default();
    let params = if req["params"].is_null() {
        "no parameters".to_string()
    } else {
        req["params"].to_string()
    };
    let effects = if req["side_effects"].as_bool() == Some(true) {
        "yes"
    } else {
        "no"
    };
    format!("dry run, not sent: {method} {params} (side effects: {effects})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_effects_follow_the_table_and_unknown_methods_count() {
        assert!(!has_side_effects("state"));
        assert!(!has_side_effects("ui.wait_for"));
        assert!(has_side_effects("sim.pause"));
        assert!(has_side_effects("capture.prune"));
        assert!(has_side_effects("no.such.method"));
    }

    #[test]
    fn the_token_of_auth_is_never_printed() {
        let req = request("auth", &json!({"token": "s3cret"}));
        assert_eq!(req["params"]["token"], REDACTED);
        assert!(!req.to_string().contains("s3cret"));
        let plain = request("ping", &Value::Null);
        assert_eq!(plain["params"], Value::Null);
    }

    #[test]
    fn json_is_one_document_with_the_request() {
        let text = render(OutputMode::Json, "sim.pause", &Value::Null).expect("text");
        let doc: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(doc["dry_run"]["method"], "sim.pause");
        assert_eq!(doc["dry_run"]["side_effects"], true);
        assert_eq!(doc["dry_run"]["sent"], false);
    }

    #[test]
    fn human_line_names_the_method_and_the_effects() {
        let text = render(OutputMode::Human, "state", &Value::Null).expect("text");
        assert_eq!(
            text,
            "dry run, not sent: state no parameters (side effects: no)"
        );
        let text = render(OutputMode::Human, "input.key", &json!({"key": "W"})).expect("text");
        assert!(text.starts_with("dry run, not sent: input.key {\"key\":\"W\"}"));
        assert!(text.ends_with("(side effects: yes)"));
    }

    #[test]
    fn quiet_mode_prints_nothing() {
        assert_eq!(render(OutputMode::Quiet, "state", &Value::Null), None);
        assert_eq!(render_batch(OutputMode::Quiet, &[]), None);
    }

    #[test]
    fn a_batch_is_one_json_array_of_requests() {
        let batch = [
            ("ping".to_string(), Value::Null),
            ("sim.pause".to_string(), Value::Null),
        ];
        let text = render_batch(OutputMode::Json, &batch).expect("text");
        let doc: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(doc["dry_run"][1]["method"], "sim.pause");
        assert_eq!(doc["dry_run"].as_array().map(Vec::len), Some(2));
    }
}

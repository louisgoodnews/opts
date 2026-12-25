//! Each slice construct parses into the expected tree.

use opts_script_lang::{
    lex, parse, BinaryOp, ExprKind, HandlerKind, Script, ScriptKind, StmtKind, TokenKind, Unit,
};
use std::path::Path;

fn load(name: &str) -> Script {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/good")
        .join(name);
    let source = std::fs::read_to_string(path).expect("fixture");
    parse(name, &source).unwrap_or_else(|found| panic!("{found:?}"))
}

#[test]
fn object_script_has_state_handlers_and_toggle() {
    let script = load("object_lamp.script");
    assert_eq!(
        (script.kind, script.name.as_str()),
        (ScriptKind::Object, "lamp")
    );
    let state: Vec<_> = script.state.iter().map(|l| l.name.text.as_str()).collect();
    assert_eq!(state, ["period", "ticks"]);
    assert_eq!(
        script.state[0].ty.as_ref().map(|t| t.text.as_str()),
        Some("int")
    );
    assert!(script.state[1].ty.is_none());
    assert_eq!(script.handlers[0].kind, HandlerKind::Spawn);
    assert!(matches!(&script.handlers[1].kind, HandlerKind::Tick(c) if c.text == "ctx"));
    assert!(matches!(script.handlers[0].body[0].kind, StmtKind::Call(_)));
    let StmtKind::If {
        then, otherwise, ..
    } = &script.handlers[1].body[1].kind
    else {
        panic!("if");
    };
    assert_eq!((then.len(), otherwise.len()), (2, 0));
    assert!(matches!(&then[1].kind, StmtKind::Assign { target, .. }
        if matches!(&target.kind, ExprKind::Field { name, .. } if name.text == "lit")));
}

#[test]
fn units_else_if_and_precedence() {
    let script = load("vehicle_limit.script");
    let limit = &script.state[0].value.kind;
    assert!(matches!(
        limit,
        ExprKind::Quantity {
            unit: Unit::Kmh,
            ..
        }
    ));
    let StmtKind::If {
        condition,
        otherwise,
        ..
    } = &script.handlers[0].body[0].kind
    else {
        panic!("if");
    };
    assert!(matches!(
        condition.kind,
        ExprKind::Binary {
            op: BinaryOp::And,
            ..
        }
    ));
    let StmtKind::If {
        condition,
        otherwise: last,
        ..
    } = &otherwise[0].kind
    else {
        panic!("else if");
    };
    assert!(matches!(
        condition.kind,
        ExprKind::Binary {
            op: BinaryOp::Or,
            ..
        }
    ));
    assert!(matches!(&last[1].kind, StmtKind::Call(call)
        if matches!(&call.kind, ExprKind::Call { arguments, .. } if arguments.len() == 3)));
}

#[test]
fn while_loops_and_escapes() {
    let script = load("person_loop.script");
    let body = &script.handlers[0].body;
    assert!(matches!(body[1].kind, StmtKind::While { .. }));
    let StmtKind::Call(call) = &body[2].kind else {
        panic!("call");
    };
    let ExprKind::Call { arguments, .. } = &call.kind else {
        panic!("call");
    };
    assert_eq!(arguments[1].kind, ExprKind::Str("a \"b\"\n".to_owned()));
    assert_eq!((body[2].span.line, body[2].span.column), (7, 5));
}

#[test]
fn several_errors_are_reported_in_one_pass() {
    let source = "script object \"x\" {\n  on tick(ctx) {\n    1 = 2\n    self.a\n  }\n}\n";
    let found = parse("two.script", source).expect_err("two errors");
    let lines: Vec<u32> = found.iter().map(|d| d.line).collect();
    assert_eq!(lines, [3, 4]);
    assert_eq!(
        found[0].to_string(),
        "two.script:3:5: P004: only a name or a field can be assigned"
    );
}

#[test]
fn the_lexer_keeps_comments_and_byte_spans() {
    let source = "// né\nlet é = 1.5";
    let (tokens, found) = lex("x.script", source);
    assert!(found.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Comment);
    let name = tokens[2].span;
    assert_eq!(
        (&source[name.start..name.end], name.line, name.column),
        ("é", 2, 5)
    );
    assert_eq!(tokens.last().map(|t| &t.kind), Some(&TokenKind::End));
}

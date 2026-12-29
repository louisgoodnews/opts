//! Language service of the OPTS scripting language (M-0202): lexing, parsing and diagnostics.
//!
//! The syntax is the braces, statically typed family of the design report
//! (`docs/dev/research/opts-scripting/216-language-design.md`), cut to the first slice of the
//! strategy. A script looks like this:
//!
//! ```
//! let source = r#"
//! script object "lamp" {
//!   let ticks: int = 0
//!   on spawn {
//!     print("ready")
//!   }
//!   on tick(ctx) {
//!     ticks = ticks + 1
//!     if ticks % 50 == 0 {
//!       self.lit = not self.lit
//!     }
//!   }
//! }
//! "#;
//! let script = opts_script_lang::parse("lamp.script", source).expect("valid");
//! assert_eq!(script.handlers.len(), 2);
//! ```
//!
//! Rules of the text: one statement per line, no semicolons, `//` comments, a call's `(` on the
//! same line as the function and a binary `-` on the line of its left operand. Types are checked
//! by [`check`], after parsing.

mod ast;
mod buffer;
mod check;
mod diagnostic;
mod expr;
mod lexer;
mod parser;
mod span;
mod token;
pub mod vbl;
mod vm;

pub use ast::{Handler, HandlerKind, Ident, Let, Script, ScriptKind, Stmt, StmtKind};
pub use buffer::{Buffer, Motion};
pub use check::{check, Checked};
pub use diagnostic::{Diagnostic, ErrorCode, Severity};
pub use expr::{BinaryOp, Expr, ExprKind, UnaryOp, Unit};
pub use lexer::lex;
pub use parser::parse;
pub use span::Span;
pub use token::{Keyword, Token, TokenKind};
pub use vbl::{map_vbl_error_code, VblDiagnostic};
pub use vm::{compile, Event, FaultKind, Frame, Program, RunFault, Runtime, Value};

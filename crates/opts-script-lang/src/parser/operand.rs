//! Operands: literals, names, brackets, fields and calls.

use super::{Parsed, Parser};
use crate::{ErrorCode, Expr, ExprKind, Keyword, TokenKind, Unit};

impl Parser<'_> {
    pub(super) fn postfix(&mut self) -> Parsed<Expr> {
        let depth = self.depth;
        let mut value = self.primary()?;
        loop {
            let span = value.span;
            let kind = if self.at(".") {
                self.enter()?;
                self.bump();
                let name = self.ident("a field name after `.`")?;
                let base = Box::new(value);
                ExprKind::Field { base, name }
            } else if self.at("(") && self.same_line() {
                self.enter()?;
                let arguments = self.arguments()?;
                let callee = Box::new(value);
                ExprKind::Call { callee, arguments }
            } else {
                self.depth = depth;
                return Ok(value);
            };
            value = Expr { kind, span };
        }
    }

    fn arguments(&mut self) -> Parsed<Vec<Expr>> {
        self.expect("(")?;
        let mut arguments = Vec::new();
        while !self.eat(")") {
            arguments.push(self.expression()?);
            if !self.eat(",") {
                self.expect(")")?;
                break;
            }
        }
        Ok(arguments)
    }

    fn primary(&mut self) -> Parsed<Expr> {
        let span = self.peek().span;
        let kind = match self.peek().kind.clone() {
            TokenKind::Int(v) => ExprKind::Int(v),
            TokenKind::Float(v) => ExprKind::Float(v),
            TokenKind::Str(v) => ExprKind::Str(v),
            TokenKind::Keyword(Keyword::True) => ExprKind::Bool(true),
            TokenKind::Keyword(Keyword::False) => ExprKind::Bool(false),
            TokenKind::Ident(v) => ExprKind::Name(v),
            TokenKind::Punct("(") => {
                self.enter()?;
                self.bump();
                let inner = self.expression()?;
                self.expect(")")?;
                self.depth -= 1;
                return Ok(inner);
            }
            _ => {
                let message = "expected a value";
                return self.fail(span, ErrorCode::ExpectedExpression, message);
            }
        };
        self.bump();
        let value = Expr { kind, span };
        Ok(self.with_unit(value))
    }

    /// Joins a number and a unit written after it on the same line.
    fn with_unit(&mut self, value: Expr) -> Expr {
        let number = matches!(value.kind, ExprKind::Int(_) | ExprKind::Float(_));
        let unit = match &self.peek().kind {
            TokenKind::Ident(word) if number && self.same_line() => Unit::from_word(word),
            _ => None,
        };
        let Some(unit) = unit else {
            return value;
        };
        self.bump();
        let span = value.span;
        let value = Box::new(value);
        Expr {
            kind: ExprKind::Quantity { value, unit },
            span,
        }
    }
}

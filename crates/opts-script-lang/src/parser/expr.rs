//! Operators, by precedence.

use super::{Parsed, Parser};
use crate::{BinaryOp as B, ErrorCode, Expr, ExprKind, Keyword, TokenKind, UnaryOp};

const COMPARISON: u8 = 3;

impl Parser<'_> {
    pub(super) fn expression(&mut self) -> Parsed<Expr> {
        self.operators(1)
    }

    /// The operator at the cursor and how tightly it binds.
    fn operator(&self) -> Option<(B, u8)> {
        Some(match self.peek().kind {
            TokenKind::Keyword(Keyword::Or) => (B::Or, 1),
            TokenKind::Keyword(Keyword::And) => (B::And, 2),
            TokenKind::Punct("==") => (B::Equal, COMPARISON),
            TokenKind::Punct("!=") => (B::NotEqual, COMPARISON),
            TokenKind::Punct("<") => (B::Less, COMPARISON),
            TokenKind::Punct("<=") => (B::LessEqual, COMPARISON),
            TokenKind::Punct(">") => (B::Greater, COMPARISON),
            TokenKind::Punct(">=") => (B::GreaterEqual, COMPARISON),
            TokenKind::Punct("+") => (B::Add, 4),
            // A `-` that opens a line starts a new statement, so it never continues this one.
            TokenKind::Punct("-") if self.same_line() => (B::Subtract, 4),
            TokenKind::Punct("*") => (B::Multiply, 5),
            TokenKind::Punct("/") => (B::Divide, 5),
            TokenKind::Punct("%") => (B::Remainder, 5),
            _ => return None,
        })
    }

    fn operators(&mut self, weakest: u8) -> Parsed<Expr> {
        let depth = self.depth;
        let mut left = self.prefix(weakest)?;
        let mut compared = false;
        while let Some((op, strength)) = self.operator().filter(|(_, s)| *s >= weakest) {
            if strength == COMPARISON && compared {
                let message = "comparisons cannot be chained; join them with `and`";
                return self.fail(self.peek().span, ErrorCode::Unsupported, message);
            }
            compared = strength == COMPARISON;
            // Each operator deepens the tree, so it counts against the limit.
            self.enter()?;
            self.bump();
            let right = self.operators(strength + 1)?;
            let span = left.span;
            let (l, r) = (Box::new(left), Box::new(right));
            let kind = ExprKind::Binary {
                op,
                left: l,
                right: r,
            };
            left = Expr { kind, span };
        }
        self.depth = depth;
        Ok(left)
    }

    /// `not` binds weaker than a comparison, `-` tighter than any binary operator.
    fn prefix(&mut self, weakest: u8) -> Parsed<Expr> {
        let span = self.peek().span;
        let (op, operand_strength) = if self.at_keyword(Keyword::Not) && weakest <= COMPARISON {
            (UnaryOp::Not, Some(COMPARISON))
        } else if self.at("-") {
            (UnaryOp::Negate, None)
        } else {
            return self.postfix();
        };
        self.enter()?;
        self.bump();
        let operand = match operand_strength {
            Some(strength) => self.operators(strength)?,
            None => self.prefix(u8::MAX)?,
        };
        self.depth -= 1;
        let operand = Box::new(operand);
        Ok(Expr {
            kind: ExprKind::Unary { op, operand },
            span,
        })
    }
}

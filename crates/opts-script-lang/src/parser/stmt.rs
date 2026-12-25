//! Blocks and statements.

use super::{Parsed, Parser};
use crate::{ErrorCode, ExprKind, Keyword, Let, Stmt, StmtKind, TokenKind};

impl Parser<'_> {
    pub(super) fn block(&mut self) -> Parsed<Vec<Stmt>> {
        self.enter()?;
        let depth = self.depth;
        self.expect("{")?;
        let mut body = Vec::new();
        while !self.at("}") && self.peek().kind != TokenKind::End {
            let from = self.pos;
            self.depth = depth;
            match self.statement() {
                Ok(statement) => body.push(statement),
                Err(error) => self.recover(*error, from),
            }
        }
        self.expect("}")?;
        self.depth = depth - 1;
        Ok(body)
    }

    /// A statement ends at the end of its line or before `}`.
    pub(super) fn end_of_line(&mut self) -> Parsed<()> {
        if self.same_line() && !self.at("}") && self.peek().kind != TokenKind::End {
            let message = "start the next statement on a new line";
            return self.fail(self.peek().span, ErrorCode::ExpectedNewLine, message);
        }
        Ok(())
    }

    fn statement(&mut self) -> Parsed<Stmt> {
        let span = self.peek().span;
        let kind = match self.peek().kind {
            TokenKind::Keyword(Keyword::Let) => StmtKind::Let(self.binding()?),
            TokenKind::Keyword(Keyword::If) => self.conditional()?,
            TokenKind::Keyword(Keyword::While) => {
                self.bump();
                let condition = self.expression()?;
                let body = self.block()?;
                StmtKind::While { condition, body }
            }
            TokenKind::Keyword(Keyword::Reserved(word)) => {
                let message = format!("`{word}` is not supported yet");
                return self.fail(span, ErrorCode::Unsupported, message);
            }
            _ => self.assignment_or_call()?,
        };
        self.end_of_line()?;
        Ok(Stmt { kind, span })
    }

    pub(super) fn binding(&mut self) -> Parsed<Let> {
        self.bump();
        let name = self.ident("a name after `let`")?;
        let ty = if self.eat(":") {
            let ty = self.ident("a type name")?;
            if self.at("<") {
                let message = "generic types are not supported yet";
                return self.fail(self.peek().span, ErrorCode::Unsupported, message);
            }
            Some(ty)
        } else {
            None
        };
        self.expect("=")?;
        let value = self.expression()?;
        Ok(Let { name, ty, value })
    }

    fn conditional(&mut self) -> Parsed<StmtKind> {
        self.bump();
        let condition = self.expression()?;
        let then = self.block()?;
        let mut otherwise = Vec::new();
        if self.at_keyword(Keyword::Else) {
            self.bump();
            if self.at_keyword(Keyword::If) {
                self.enter()?;
                let span = self.peek().span;
                let kind = self.conditional()?;
                otherwise.push(Stmt { kind, span });
                self.depth -= 1;
            } else {
                otherwise = self.block()?;
            }
        }
        Ok(StmtKind::If {
            condition,
            then,
            otherwise,
        })
    }

    fn assignment_or_call(&mut self) -> Parsed<StmtKind> {
        let span = self.peek().span;
        let target = self.expression()?;
        if self.eat("=") {
            if !matches!(target.kind, ExprKind::Name(_) | ExprKind::Field { .. }) {
                let message = "only a name or a field can be assigned";
                return self.fail(span, ErrorCode::InvalidAssignTarget, message);
            }
            let value = self.expression()?;
            return Ok(StmtKind::Assign { target, value });
        }
        if !matches!(target.kind, ExprKind::Call { .. }) {
            let message = "this value is not used; assign it or call a function";
            return self.fail(span, ErrorCode::NoEffect, message);
        }
        Ok(StmtKind::Call(target))
    }
}

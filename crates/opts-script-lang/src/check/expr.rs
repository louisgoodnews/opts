//! Expressions: the type of each form, name and member lookup, and calls.

use super::host::{self, kind_word, Sig};
use super::ty::{Recv, Ty};
use super::Checker;
use crate::{ErrorCode, Expr, ExprKind, Ident, Span};

impl Checker {
    /// The type of `expr`, reporting every problem inside it.
    pub(super) fn expr(&mut self, expr: &Expr) -> Ty {
        match &expr.kind {
            ExprKind::Int(_) => Ty::Int,
            ExprKind::Float(_) => Ty::Float,
            ExprKind::Bool(_) => Ty::Bool,
            ExprKind::Str(_) => Ty::Str,
            ExprKind::Quantity { unit, .. } => Ty::Quantity(*unit),
            ExprKind::Name(name) => self.name(name, expr.span),
            ExprKind::Field { base, name } => self.field(base, name),
            ExprKind::Call { callee, arguments } => self.call(callee, arguments, expr.span),
            ExprKind::Unary { op, operand } => self.unary(*op, operand, expr.span),
            ExprKind::Binary { op, left, right } => self.binary(*op, left, right, expr.span),
        }
    }

    /// Finds a host name for this script's kind. Reports `C002` or `C003` when the name does not
    /// exist, and `C004` when another kind owns it. `None` means an error was reported.
    pub(super) fn host_item(&mut self, recv: Recv, name: &str, span: Span) -> Option<Sig> {
        let Some(item) = host::find(recv, name) else {
            let (code, message) = if recv == Recv::Global {
                (ErrorCode::UnknownName, format!("unknown name `{name}`"))
            } else {
                (
                    ErrorCode::UnknownMember,
                    format!("`{name}` is not a member here"),
                )
            };
            self.error(span, code, message);
            return None;
        };
        if !host::owned_by(item, self.kind) {
            let owners: Vec<&str> = item.owners.iter().map(|kind| kind_word(*kind)).collect();
            let message = format!(
                "`{name}` belongs to {} scripts; this script is {}",
                owners.join(" and "),
                kind_word(self.kind)
            );
            self.error(span, ErrorCode::NotOwned, message);
            return None;
        }
        Some(item.sig)
    }

    /// The host object a member is read from. `None` for a value whose type is not checked.
    pub(super) fn receiver(&mut self, base: &Expr) -> Option<Recv> {
        match self.expr(base) {
            Ty::Handle(recv) => Some(recv),
            Ty::Unknown => None,
            other => {
                let message = format!("{} has no fields", other.describe());
                self.error(base.span, ErrorCode::UnknownMember, message);
                None
            }
        }
    }

    fn name(&mut self, name: &str, span: Span) -> Ty {
        if let Some(ty) = self.lookup(name) {
            return ty;
        }
        if name == "self" {
            return Ty::Handle(Recv::SelfRef);
        }
        match self.host_item(Recv::Global, name, span) {
            Some(Sig::Field { ty, .. }) => ty,
            Some(Sig::Method { .. }) => {
                let message = format!("`{name}` is a function; call it with `(...)`");
                self.error(span, ErrorCode::UnknownName, message);
                Ty::Unknown
            }
            None => Ty::Unknown,
        }
    }

    fn field(&mut self, base: &Expr, name: &Ident) -> Ty {
        let Some(recv) = self.receiver(base) else {
            return Ty::Unknown;
        };
        match self.host_item(recv, &name.text, name.span) {
            Some(Sig::Field { ty, .. }) => ty,
            Some(Sig::Method { .. }) => {
                let message = format!("`{}` is a function; call it with `(...)`", name.text);
                self.error(name.span, ErrorCode::UnknownMember, message);
                Ty::Unknown
            }
            None => Ty::Unknown,
        }
    }
}

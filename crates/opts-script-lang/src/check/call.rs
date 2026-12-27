//! Calls: resolve the callee, check ownership, arity and argument types.

use super::host::Sig;
use super::ty::{Recv, Ty};
use super::Checker;
use crate::{ErrorCode, Expr, ExprKind, Span};

impl Checker {
    pub(super) fn call(&mut self, callee: &Expr, arguments: &[Expr], span: Span) -> Ty {
        let (recv, name, name_span) = match &callee.kind {
            ExprKind::Name(name) => (Recv::Global, name.clone(), callee.span),
            ExprKind::Field { base, name } => match self.receiver(base) {
                Some(recv) => (recv, name.text.clone(), name.span),
                None => {
                    self.arguments_only(arguments);
                    return Ty::Unknown;
                }
            },
            _ => {
                self.error(
                    callee.span,
                    ErrorCode::UnknownName,
                    "only a name or a field can be called",
                );
                self.arguments_only(arguments);
                return Ty::Unknown;
            }
        };
        match self.host_item(recv, &name, name_span) {
            Some(Sig::Method { params, ret }) => {
                self.check_arguments(&name, params, arguments, span);
                ret
            }
            Some(Sig::Field { .. }) => {
                let message = format!("`{name}` is a value, not a function");
                self.error(name_span, ErrorCode::UnknownMember, message);
                self.arguments_only(arguments);
                Ty::Unknown
            }
            None => {
                self.arguments_only(arguments);
                Ty::Unknown
            }
        }
    }

    fn arguments_only(&mut self, arguments: &[Expr]) {
        for argument in arguments {
            self.expr(argument);
        }
    }

    /// Checks the number and types of a call's arguments against the parameters.
    fn check_arguments(&mut self, name: &str, params: &[Ty], arguments: &[Expr], span: Span) {
        let found: Vec<Ty> = arguments
            .iter()
            .map(|argument| self.expr(argument))
            .collect();
        if params.len() != found.len() {
            let message = format!(
                "`{name}` takes {} argument(s), got {}",
                params.len(),
                found.len()
            );
            self.error(span, ErrorCode::ArgumentMismatch, message);
            return;
        }
        for ((param, ty), argument) in params.iter().zip(found).zip(arguments) {
            if !param.accepts(ty) {
                let message = format!(
                    "an argument of `{name}` needs {}, found {}",
                    param.describe(),
                    ty.describe()
                );
                self.error(argument.span, ErrorCode::ArgumentMismatch, message);
            }
        }
    }
}

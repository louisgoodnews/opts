//! The file level: the `script` header, state and handlers.

use super::{Parsed, Parser};
use crate::{ErrorCode, Handler, HandlerKind, Ident, Keyword, Script, ScriptKind, TokenKind};

impl Parser<'_> {
    pub(super) fn script(&mut self) -> Parsed<Script> {
        let (kind, name) = self.header()?;
        let mut script = Script {
            kind,
            name,
            state: Vec::new(),
            handlers: Vec::new(),
        };
        self.expect("{")?;
        while !self.at("}") && self.peek().kind != TokenKind::End {
            let from = self.pos;
            self.depth = 0;
            if let Err(error) = self.member(&mut script) {
                self.recover(*error, from);
            }
        }
        self.expect("}")?;
        if self.peek().kind != TokenKind::End {
            return self.expected("the end of the file after the script block");
        }
        Ok(script)
    }

    fn header(&mut self) -> Parsed<(ScriptKind, String)> {
        let span = self.peek().span;
        if matches!(&self.peek().kind, TokenKind::Ident(w) if w == "extension") {
            let message = "extension scripts are not supported yet";
            return self.fail(span, ErrorCode::Unsupported, message);
        }
        if !self.at_keyword(Keyword::Script) {
            return self.expected("`script`");
        }
        self.bump();
        let word = self.ident("the script kind")?;
        let kind = match word.text.as_str() {
            "vehicle" => ScriptKind::Vehicle,
            "person" => ScriptKind::Person,
            "object" => ScriptKind::Object,
            _ => {
                let message = "the script kind is `vehicle`, `person` or `object`";
                return self.fail(word.span, ErrorCode::Unsupported, message);
            }
        };
        let TokenKind::Str(name) = self.peek().kind.clone() else {
            return self.expected("the script name in quotes");
        };
        self.bump();
        Ok((kind, name))
    }

    fn member(&mut self, script: &mut Script) -> Parsed<()> {
        if self.at_keyword(Keyword::Let) {
            script.state.push(self.binding()?);
        } else if self.at_keyword(Keyword::On) {
            script.handlers.push(self.handler()?);
        } else {
            return self.expected("`let`, `on` or `}`");
        }
        self.end_of_line()
    }

    fn handler(&mut self) -> Parsed<Handler> {
        let span = self.bump().span;
        let event = self.ident("`spawn` or `tick`")?;
        let kind = match event.text.as_str() {
            "spawn" => HandlerKind::Spawn,
            "tick" => HandlerKind::Tick(self.context()?),
            _ => {
                let message = "only `on spawn` and `on tick` are supported yet";
                return self.fail(event.span, ErrorCode::Unsupported, message);
            }
        };
        let body = self.block()?;
        Ok(Handler { kind, body, span })
    }

    fn context(&mut self) -> Parsed<Ident> {
        self.expect("(")?;
        let name = self.ident("a name for the context")?;
        self.expect(")")?;
        Ok(name)
    }

    pub(super) fn ident(&mut self, what: &str) -> Parsed<Ident> {
        let span = self.peek().span;
        let TokenKind::Ident(text) = self.peek().kind.clone() else {
            return self.expected(what);
        };
        self.bump();
        Ok(Ident { text, span })
    }
}

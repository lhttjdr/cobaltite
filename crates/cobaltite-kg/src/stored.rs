//! The rule definitions of a grammar file as bytes, so that a program does not have to parse the
//! `.kg` files it was built with. The build step of `cobaltite-grammars` writes them, with this
//! crate as it is then; the program reads them with the same crate, so there is no version in them.
//! They are the same on every platform.
//!
//! All numbers are of variable length, 7 bits a byte, low ones first. First comes the table of all
//! texts, then the definition, in which a text is its place in that table.

use std::collections::HashMap;
use std::sync::Arc;

use cobaltite_core::data::{Access, Tag};
use cobaltite_core::grammar::{Expr, MarkDef, Opt, Visibility};

use crate::loader::{GrammarDef, RuleDef};

/// The kinds of expression, as [`Writer::expr`] writes and [`Reader::expr`] reads them.
mod kind {
    pub const REF: u8 = 0;
    pub const EXT: u8 = 1;
    pub const SEQ: u8 = 2;
    pub const CHOICE: u8 = 3;
    pub const PERMUTED: u8 = 4;
    pub const OPTIONAL: u8 = 5;
    pub const STAR: u8 = 6;
    pub const PLUS: u8 = 7;
    pub const NOT: u8 = 8;
    pub const AT: u8 = 9;
    pub const SKIP_TO: u8 = 10;
    pub const NO_SKIP: u8 = 11;
    pub const ONLY: u8 = 12;
    pub const EXCEPT: u8 = 13;
    pub const ACCESS: u8 = 14;
    pub const AS: u8 = 15;
    pub const LIMITED: u8 = 16;
    pub const UP_TO: u8 = 17;
    pub const BALANCING: u8 = 18;
    pub const NESTED: u8 = 19;
    pub const NOT_NESTED: u8 = 20;
    pub const NOT_EMPTY: u8 = 21;
    pub const KEYWORD: u8 = 22;
    pub const LITERAL: u8 = 23;
    pub const NUMBER: u8 = 24;
    pub const ANY: u8 = 25;
    pub const TAGGED: u8 = 26;
    pub const RANGED: u8 = 27;
    pub const DISPATCHED: u8 = 28;
    pub const TODO: u8 = 29;
}

const VISIBILITIES: [Visibility; 3] = [Visibility::Public, Visibility::Hiding, Visibility::Private];

/// The bytes for the text of a grammar file, for a build step. The error is what it fails with:
/// that of the loader, with the file, line and rule, or an internal one.
pub fn of_text(source_name: &str, text: &str) -> Result<Vec<u8>, String> {
    let def = crate::parse_grammar(&crate::kg_grammars(), source_name, text).map_err(|e| e.to_string())?;
    write(&def).map_err(|e| format!("internal error: {source_name}: {e}"))
}

/// The definition as bytes. An error is one of the program: the definition has an expression which
/// the loader does not make of a grammar file, such as a function.
pub fn write(def: &GrammarDef) -> Result<Vec<u8>, String> {
    let mut w = Writer::default();
    w.text(&def.name);
    w.number(def.extends.is_some() as usize);
    if let Some(extends) = &def.extends {
        w.text(extends);
    }
    w.number(def.rules.len());
    for r in &def.rules {
        w.text(&r.qualified);
        w.text(&r.name);
        w.place(&VISIBILITIES, &r.visibility);
        w.number(r.allow_keywords as usize);
        w.number(r.adds as usize);
        w.number(r.line as usize);
        w.expr(&r.body).map_err(|what| format!("rule {}: the loader makes no {what} of a grammar file, so it cannot be stored", r.qualified))?;
    }
    let mut out = Writer::default();
    out.number(w.texts.len());
    for text in &w.texts {
        out.number(text.len());
        out.bytes.extend_from_slice(text.as_bytes());
    }
    out.bytes.append(&mut w.bytes);
    Ok(out.bytes)
}

/// The definition which [`write`] made these bytes of. Others are an error of the program, and panic.
pub fn read(bytes: &[u8]) -> GrammarDef {
    let mut r = Reader { bytes, texts: Vec::new() };
    for _ in 0..r.number() {
        let length = r.number();
        let text = std::str::from_utf8(r.take(length)).expect("stored grammar: a text in UTF-8");
        r.texts.push(text.into());
    }
    let name = r.text().to_string();
    let extends = r.flag().then(|| r.text().to_string());
    let rules = (0..r.number())
        .map(|_| RuleDef {
            qualified: r.text().to_string(),
            name: r.text().to_string(),
            visibility: VISIBILITIES[r.number()],
            allow_keywords: r.flag(),
            adds: r.flag(),
            line: r.number() as u32,
            body: r.expr(),
        })
        .collect();
    assert!(r.bytes.is_empty(), "stored grammar: bytes left over");
    GrammarDef { name, extends, rules }
}

#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    texts: Vec<Arc<str>>,
    places: HashMap<Arc<str>, usize>,
}

impl Writer {
    fn number(&mut self, mut n: usize) {
        while n >= 0x80 {
            self.bytes.push(n as u8 | 0x80);
            n >>= 7;
        }
        self.bytes.push(n as u8);
    }

    fn text(&mut self, text: &str) {
        let place = match self.places.get(text) {
            Some(&place) => place,
            None => {
                let text: Arc<str> = text.into();
                self.texts.push(text.clone());
                self.places.insert(text, self.texts.len() - 1);
                self.texts.len() - 1
            }
        };
        self.number(place);
    }

    fn place<T: PartialEq>(&mut self, all: &[T], one: &T) {
        self.number(all.iter().position(|x| x == one).expect("a list of all values"));
    }

    fn one(&mut self, kind: u8, e: &Expr) -> Result<(), &'static str> {
        self.bytes.push(kind);
        self.expr(e)
    }

    fn two(&mut self, kind: u8, a: &Expr, b: &Expr) -> Result<(), &'static str> {
        self.one(kind, a)?;
        self.expr(b)
    }

    fn list(&mut self, kind: u8, es: &[Expr]) -> Result<(), &'static str> {
        self.bytes.push(kind);
        self.number(es.len());
        es.iter().try_for_each(|e| self.expr(e))
    }

    fn word(&mut self, kind: u8, text: &str) {
        self.bytes.push(kind);
        self.text(text);
    }

    /// An error names the expression which cannot be written.
    fn expr(&mut self, e: &Expr) -> Result<(), &'static str> {
        match e {
            Expr::Ref(name) => self.word(kind::REF, name),
            Expr::Ext(grammar, name) => {
                self.word(kind::EXT, grammar);
                self.text(name);
            }
            Expr::Seq(es) => self.list(kind::SEQ, es)?,
            Expr::Choice(es) => self.list(kind::CHOICE, es)?,
            Expr::Permuted(es) => self.list(kind::PERMUTED, es)?,
            Expr::Optional(e) => self.one(kind::OPTIONAL, e)?,
            Expr::Star(e) => self.one(kind::STAR, e)?,
            Expr::Plus(e) => self.one(kind::PLUS, e)?,
            Expr::Not(e) => self.one(kind::NOT, e)?,
            Expr::At(e) => self.one(kind::AT, e)?,
            Expr::SkipTo(e) => self.one(kind::SKIP_TO, e)?,
            Expr::WithOption(Opt::NoSkip, e) => self.one(kind::NO_SKIP, e)?,
            // The linker fills in the rule.
            Expr::Marked(MarkDef::Dialects { dialects, except, rule: _ }, e) => {
                self.one(if *except { kind::EXCEPT } else { kind::ONLY }, e)?;
                self.number(dialects.len());
                for dialect in dialects {
                    self.text(dialect);
                }
            }
            Expr::Marked(MarkDef::Access(access), e) => {
                self.one(kind::ACCESS, e)?;
                self.place(&Access::ALL, access);
            }
            Expr::As(name, e) => {
                self.one(kind::AS, e)?;
                self.text(name);
            }
            Expr::Limited(target, limiter) => self.two(kind::LIMITED, target, limiter)?,
            Expr::UpTo(target, limiter) => self.two(kind::UP_TO, target, limiter)?,
            Expr::Balancing(pairs, target) => {
                self.one(kind::BALANCING, target)?;
                self.number(pairs.len());
                for (open, close) in pairs {
                    self.expr(open)?;
                    self.expr(close)?;
                }
            }
            Expr::Nested(e) => self.one(kind::NESTED, e)?,
            Expr::NotNested(e) => self.one(kind::NOT_NESTED, e)?,
            Expr::NotEmpty(e) => self.one(kind::NOT_EMPTY, e)?,
            Expr::Keyword(text) => self.word(kind::KEYWORD, text),
            Expr::Literal(text) => self.word(kind::LITERAL, text),
            Expr::Number(text) => self.word(kind::NUMBER, text),
            Expr::Any => self.bytes.push(kind::ANY),
            Expr::Tagged(tag) => {
                self.bytes.push(kind::TAGGED);
                self.place(&Tag::ALL, tag);
            }
            Expr::Ranged(begin, end) => {
                self.bytes.push(kind::RANGED);
                self.number(*begin as u32 as usize);
                self.number(*end as u32 as usize);
            }
            Expr::Dispatched(entries) => {
                self.bytes.push(kind::DISPATCHED);
                self.number(entries.len());
                for (text, e) in entries {
                    self.text(text);
                    self.expr(e)?;
                }
            }
            Expr::Todo => self.bytes.push(kind::TODO),
            Expr::Scoped { .. } => return Err("`Scoped`"),
            Expr::Helper(_) => return Err("`Helper`"),
            Expr::Token(_) => return Err("`Token`"),
            Expr::Eof => return Err("`Eof`"),
            Expr::NotAKeyword(_) => return Err("`NotAKeyword`"),
            Expr::TestForCase(..) => return Err("`TestForCase`"),
            Expr::Tree(..) => return Err("`Tree`"),
            Expr::Native(..) => return Err("`Native`"),
        }
        Ok(())
    }
}

struct Reader<'a> {
    /// What is yet to be read.
    bytes: &'a [u8],
    texts: Vec<Arc<str>>,
}

impl<'a> Reader<'a> {
    fn take(&mut self, length: usize) -> &'a [u8] {
        let (taken, rest) = self.bytes.split_at(length);
        self.bytes = rest;
        taken
    }

    fn byte(&mut self) -> u8 {
        self.take(1)[0]
    }

    fn number(&mut self) -> usize {
        let (mut n, mut shift) = (0, 0);
        loop {
            let byte = self.byte();
            n |= ((byte & 0x7F) as usize) << shift;
            if byte < 0x80 {
                return n;
            }
            shift += 7;
        }
    }

    fn flag(&mut self) -> bool {
        self.number() == 1
    }

    fn text(&mut self) -> Arc<str> {
        let place = self.number();
        self.texts[place].clone()
    }

    fn one(&mut self) -> Box<Expr> {
        Box::new(self.expr())
    }

    fn list(&mut self) -> Vec<Expr> {
        (0..self.number()).map(|_| self.expr()).collect()
    }

    // The fields are read in the order in which they are written here.
    fn expr(&mut self) -> Expr {
        match self.byte() {
            kind::REF => Expr::Ref(self.text()),
            kind::EXT => Expr::Ext(self.text(), self.text()),
            kind::SEQ => Expr::Seq(self.list()),
            kind::CHOICE => Expr::Choice(self.list()),
            kind::PERMUTED => Expr::Permuted(self.list()),
            kind::OPTIONAL => Expr::Optional(self.one()),
            kind::STAR => Expr::Star(self.one()),
            kind::PLUS => Expr::Plus(self.one()),
            kind::NOT => Expr::Not(self.one()),
            kind::AT => Expr::At(self.one()),
            kind::SKIP_TO => Expr::SkipTo(self.one()),
            kind::NO_SKIP => Expr::WithOption(Opt::NoSkip, self.one()),
            mark @ (kind::ONLY | kind::EXCEPT) => {
                let e = self.one();
                let dialects = (0..self.number()).map(|_| self.text()).collect();
                Expr::Marked(MarkDef::Dialects { dialects, except: mark == kind::EXCEPT, rule: "".into() }, e)
            }
            kind::ACCESS => {
                let e = self.one();
                Expr::Marked(MarkDef::Access(Access::ALL[self.number()]), e)
            }
            kind::AS => {
                let e = self.one();
                Expr::As(self.text(), e)
            }
            kind::LIMITED => Expr::Limited(self.one(), self.one()),
            kind::UP_TO => Expr::UpTo(self.one(), self.one()),
            kind::BALANCING => {
                let target = self.one();
                Expr::Balancing((0..self.number()).map(|_| (self.expr(), self.expr())).collect(), target)
            }
            kind::NESTED => Expr::Nested(self.one()),
            kind::NOT_NESTED => Expr::NotNested(self.one()),
            kind::NOT_EMPTY => Expr::NotEmpty(self.one()),
            kind::KEYWORD => Expr::Keyword(self.text()),
            kind::LITERAL => Expr::Literal(self.text()),
            kind::NUMBER => Expr::Number(self.text()),
            kind::ANY => Expr::Any,
            kind::TAGGED => Expr::Tagged(Tag::ALL[self.number()]),
            kind::RANGED => Expr::Ranged(self.number() as u32 as i32, self.number() as u32 as i32),
            kind::DISPATCHED => Expr::Dispatched((0..self.number()).map(|_| (self.text(), self.expr())).collect()),
            kind::TODO => Expr::Todo,
            other => panic!("stored grammar: no kind of expression is {other}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_core::grammar::dsl::*;

    fn with(body: Expr) -> GrammarDef {
        let rule = RuleDef { qualified: "outer$inner".into(), name: "inner".into(), visibility: Visibility::Hiding, allow_keywords: false, adds: true, line: 70_000, body };
        GrammarDef { name: "Demo".into(), extends: Some("Cobol".into()), rules: vec![rule] }
    }

    /// Every kind of expression that the loader makes comes back as it was, compared by the code
    /// which `kgg` prints for it.
    #[test]
    fn every_expression_comes_back() {
        let all = vec![
            r("a"),
            ext("sql", "b"),
            seq(vec![any(), any()]),
            choice(vec![any()]),
            permuted(vec![r("a"), r("c")]),
            optional(vec![any()]),
            star(any()),
            plus(any()),
            not(any()),
            at(any()),
            skipto(any()),
            noskip(vec![any()]),
            only(&["MF<19", "GC"], any()),
            except(&["IBM"], any()),
            seq(Access::ALL.into_iter().map(|a| access(a, any())).collect()),
            as_("name", any()),
            limited(r("x"), r("y")),
            upto(r("x"), r("y")),
            balancing(vec![literal("("), literal(")"), literal("["), literal("]"), r("t")]),
            nested(any()),
            not_nested(any()),
            not_empty(any()),
            keyword("MOVE"),
            literal("語"),
            number("01"),
            seq(Tag::ALL.into_iter().map(tagged).collect()),
            ranged(-1, 72),
            ranged(8, -1),
            dispatched(vec![("ADD", r("add")), ("SET", r("set"))]),
            todo(),
        ];
        let def = with(Expr::Seq(all));
        let back = read(&write(&def).unwrap());
        assert_eq!(crate::generator::rules_code(&back), crate::generator::rules_code(&def));
        assert_eq!((back.name, back.extends), (def.name, def.extends));
        let (r, was) = (&back.rules[0], &def.rules[0]);
        assert_eq!((&r.qualified, &r.name, r.visibility, r.allow_keywords, r.adds, r.line), (&was.qualified, &was.name, was.visibility, was.allow_keywords, was.adds, was.line));
    }

    /// What the build fails with when an embedded file has an error: file, line and rule.
    #[test]
    fn an_error_in_the_text_names_file_line_and_rule() {
        let e = of_text("kg/Demo.kg", "grammar Demo.\n\ndef a =\n  foo @NOSUCHTAG _\nend\n").unwrap_err();
        assert_eq!(e, "kg/Demo.kg:4 (rule a): unknown tag @NOSUCHTAG");
        let e = of_text("kg/Demo.kg", "grammar Demo.\n\ndef a = ( end\n").unwrap_err();
        assert!(e.starts_with("kg/Demo.kg: failed to parse grammar; furthest match at "), "{e}");
        assert!(of_text("kg/Demo.kg", "grammar Demo.\n\ndef a = _ end\n").is_ok());
    }

    /// What the loader never makes is an error which names the rule, not something left out.
    #[test]
    fn what_no_grammar_file_has_is_not_stored() {
        let native = native("f", |_, _| true);
        let scoped = Expr::Scoped { name: "s".into(), body: Box::new(any()) };
        let of_case = Expr::TestForCase(true, true, Box::new(any()));
        let all = [
            ("Native", native),
            ("Scoped", scoped),
            ("Helper", Expr::Helper("h".into())),
            ("Token", token("t")),
            ("Eof", eof()),
            ("NotAKeyword", not_a_keyword(any())),
            ("TestForCase", of_case),
            ("Tree", tree(None, "t", None)),
        ];
        for (name, e) in all {
            let message = write(&with(star(e))).unwrap_err();
            assert_eq!(message, format!("rule outer$inner: the loader makes no `{name}` of a grammar file, so it cannot be stored"));
        }
    }
}

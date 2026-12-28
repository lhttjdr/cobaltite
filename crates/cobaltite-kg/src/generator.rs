//! Generates Rust grammar definitions from a parsed `.kg` file (`kgg`).
//!
//! The grammar is first converted into rule expressions by
//! [`crate::loader`] (the same path used when loading grammars at runtime),
//! which are then printed as calls to `cobaltite_core::grammar::dsl`.

use std::fmt::Write;
use std::rc::Rc;

use cobaltite_core::grammar::MarkDef;
use cobaltite_core::grammar::{Expr, Opt, Visibility};
use cobaltite_core::trees::Tree;

use crate::loader::{grammar_def, GrammarDef, LoadError};

fn rust_str(s: &str) -> String {
    format!("{:?}", s)
}

/// A piece of generated code: either an atom or a call with arguments,
/// pretty printed on one or several lines.
enum Code {
    Atom(String),
    Call(String, Vec<Code>),
    /// `vec![...]`
    List(Vec<Code>),
}

impl Code {
    fn call(name: &str, args: Vec<Code>) -> Code {
        Code::Call(name.to_string(), args)
    }

    fn atom(s: impl Into<String>) -> Code {
        Code::Atom(s.into())
    }

    fn flat(&self) -> String {
        match self {
            Code::Atom(s) => s.clone(),
            Code::Call(n, args) => format!("{}({})", n, args.iter().map(|a| a.flat()).collect::<Vec<_>>().join(", ")),
            Code::List(items) => format!("vec![{}]", items.iter().map(|a| a.flat()).collect::<Vec<_>>().join(", ")),
        }
    }

    fn render(&self, out: &mut String, indent: usize) {
        let flat = self.flat();
        if flat.len() + indent <= 100 || matches!(self, Code::Atom(_)) {
            out.push_str(&flat);
            return;
        }
        let (open, close, items) = match self {
            Code::Call(n, args) if args.len() == 1 && matches!(args[0], Code::List(_)) => {
                let Code::List(items) = &args[0] else { unreachable!() };
                (format!("{}(vec![", n), "])", items)
            }
            Code::Call(n, args) => (format!("{}(", n), ")", args),
            Code::List(items) => ("vec![".to_string(), "]", items),
            Code::Atom(_) => unreachable!(),
        };
        out.push_str(&open);
        out.push('\n');
        for item in items {
            out.push_str(&" ".repeat(indent + 4));
            item.render(out, indent + 4);
            out.push_str(",\n");
        }
        out.push_str(&" ".repeat(indent));
        out.push_str(close);
    }
}

/// Code for a list of expressions.
fn list(es: &[Expr]) -> Code {
    Code::List(es.iter().map(code).collect())
}

/// Code for the parts of a `seq(parts)` argument list (`optional`,
/// `noskip`), undoing the sequence the constructor wrapped them in.
fn seq_parts(e: &Expr) -> Code {
    match e {
        Expr::Seq(es) => list(es),
        e => Code::List(vec![code(e)]),
    }
}

fn code(e: &Expr) -> Code {
    let one = |n: &str, e: &Expr| Code::call(n, vec![code(e)]);
    match e {
        Expr::Ref(n) => Code::call("r", vec![Code::atom(rust_str(n))]),
        Expr::Ext(g, n) => Code::call("ext", vec![Code::atom(rust_str(g)), Code::atom(rust_str(n))]),
        Expr::Seq(es) => Code::call("seq", vec![list(es)]),
        Expr::Choice(es) => Code::call("choice", vec![list(es)]),
        Expr::Permuted(es) => Code::call("permuted", vec![list(es)]),
        Expr::Optional(e) => Code::call("optional", vec![seq_parts(e)]),
        Expr::WithOption(Opt::NoSkip, e) => Code::call("noskip", vec![seq_parts(e)]),
        Expr::Star(e) => one("star", e),
        Expr::Plus(e) => one("plus", e),
        Expr::Not(e) => one("not", e),
        Expr::At(e) => one("at", e),
        Expr::SkipTo(e) => one("skipto", e),
        Expr::Nested(e) => one("nested", e),
        Expr::NotNested(e) => one("not_nested", e),
        Expr::NotEmpty(e) => one("not_empty", e),
        Expr::NotAKeyword(e) => one("not_a_keyword", e),
        Expr::Marked(MarkDef::Access(a), e) => Code::call("access", vec![Code::atom(format!("Access::{a:?}")), code(e)]),
        Expr::Marked(MarkDef::Dialects { dialects, except, .. }, e) => {
            let names = dialects.iter().map(|d| rust_str(d)).collect::<Vec<_>>().join(", ");
            Code::call(if *except { "except" } else { "only" }, vec![Code::atom(format!("&[{}]", names)), code(e)])
        }
        Expr::As(n, e) => Code::call("as_", vec![Code::atom(rust_str(n)), code(e)]),
        Expr::Limited(a, b) => Code::call("limited", vec![code(a), code(b)]),
        Expr::UpTo(a, b) => Code::call("upto", vec![code(a), code(b)]),
        Expr::Balancing(pairs, target) => {
            let mut items = Vec::new();
            for (o, c) in pairs {
                items.push(code(o));
                items.push(code(c));
            }
            items.push(code(target));
            Code::call("balancing", vec![Code::List(items)])
        }
        Expr::Keyword(s) => Code::call("keyword", vec![Code::atom(rust_str(s))]),
        Expr::Literal(s) => Code::call("literal", vec![Code::atom(rust_str(s))]),
        Expr::Token(s) => Code::call("token", vec![Code::atom(rust_str(s))]),
        Expr::Number(s) => Code::call("number", vec![Code::atom(rust_str(s))]),
        Expr::Any => Code::call("any", vec![]),
        Expr::Eof => Code::call("eof", vec![]),
        Expr::Todo => Code::call("todo", vec![]),
        Expr::Tagged(t) => Code::call("tagged", vec![Code::atom(format!("Tag::{}", t.name()))]),
        Expr::Ranged(b, e) => Code::call("ranged", vec![Code::atom(b.to_string()), Code::atom(e.to_string())]),
        Expr::Dispatched(entries) => Code::call(
            "dispatched",
            vec![Code::List(
                entries.iter().map(|(k, e)| Code::Call(String::new(), vec![Code::atom(rust_str(k)), code(e)])).collect(),
            )],
        ),
        // Not produced from grammar files.
        Expr::Scoped { .. }
        | Expr::Helper(_)
        | Expr::TestForCase(..)
        | Expr::Tree(..)
        | Expr::Native(..) => Code::atom("todo() /* unsupported */"),
    }
}

/// Code which defines all rules of a grammar.
pub fn rules_code(def: &GrammarDef) -> String {
    let mut out = String::new();
    for rule in &def.rules {
        let visibility = match rule.visibility {
            Visibility::Public => "Public",
            Visibility::Hiding => "Hiding",
            Visibility::Private => "Private",
        };
        writeln!(out).unwrap();
        writeln!(out, "    // {}", rule.qualified).unwrap();
        write!(
            out,
            "    b.rule(g, {}, {}, Visibility::{}, {},\n        ",
            rust_str(&rule.qualified),
            rust_str(&rule.name),
            visibility,
            rule.allow_keywords
        )
        .unwrap();
        code(&rule.body).render(&mut out, 8);
        writeln!(out, ");").unwrap();
    }
    out
}

pub struct Generator {
    /// Source file name, for the header comment.
    pub source_name: String,
}

impl Generator {
    /// Generates a Rust module defining all rules of the grammar.
    pub fn generate(&self, ast: &Rc<Tree>) -> Result<String, LoadError> {
        let def = grammar_def(&self.source_name, ast)?;
        let mut out = String::new();
        writeln!(out, "// This is generated code. Do not edit.").unwrap();
        writeln!(out, "// Generated by cobaltite-kg from {}.", self.source_name).unwrap();
        writeln!(out).unwrap();
        writeln!(out, "#![allow(unused_imports)]").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "use cobaltite_core::data::{{Access, Tag}};").unwrap();
        writeln!(out, "use cobaltite_core::grammar::dsl::*;").unwrap();
        writeln!(out, "use cobaltite_core::grammar::{{Gid, GrammarsBuilder, Visibility}};").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "/// The name of the grammar.").unwrap();
        writeln!(out, "pub const NAME: &str = {};", rust_str(&def.name)).unwrap();
        writeln!(out, "/// The grammar this one extends.").unwrap();
        let extends = match &def.extends {
            Some(e) => format!("Some({})", rust_str(e)),
            None => "None".into(),
        };
        writeln!(out, "pub const EXTENDS: Option<&str> = {};", extends).unwrap();
        writeln!(out).unwrap();
        writeln!(out, "/// Adds (or overrides) all rules of the {} grammar in grammar `g`.", def.name).unwrap();
        writeln!(out, "pub fn define(b: &mut GrammarsBuilder, g: Gid) {{").unwrap();
        out.push_str(&rules_code(&def));
        writeln!(out, "}}").unwrap();
        Ok(out)
    }
}

//! Helpers for writing grammars in the style of Java's `FluentGrammar`.
//!
//! Elements are given as strings: `"==x=="` is a token, `"++x++"` a keyword,
//! and anything else references a definition by name.

use crate::data::Tag;
use crate::grammar::{Expr, Opt};

/// Converts a fluent string element.
pub fn el(s: &str) -> Expr {
    if s.len() >= 4 && s.starts_with("==") && s.ends_with("==") {
        Expr::Token(s[2..s.len() - 2].into())
    } else if s.len() >= 4 && s.starts_with("++") && s.ends_with("++") {
        Expr::Keyword(s[2..s.len() - 2].into())
    } else {
        Expr::Ref(s.into())
    }
}

/// Things usable as fluent elements.
pub trait El {
    fn el(self) -> Expr;
}

impl El for &str {
    fn el(self) -> Expr {
        el(self)
    }
}

impl El for Expr {
    fn el(self) -> Expr {
        self
    }
}

/// Builds a `Vec<Expr>` from mixed fluent elements.
#[macro_export]
macro_rules! els {
    ($($e:expr),* $(,)?) => { vec![$($crate::fluent::El::el($e)),*] };
}

pub fn all(mut es: Vec<Expr>) -> Expr {
    if es.len() == 1 {
        es.pop().unwrap()
    } else {
        Expr::Seq(es)
    }
}

pub fn one_of(mut es: Vec<Expr>) -> Expr {
    if es.len() == 1 {
        es.pop().unwrap()
    } else {
        Expr::Choice(es)
    }
}

pub fn many(es: Vec<Expr>) -> Expr {
    Expr::Star(Box::new(all(es)))
}

pub fn one_or_more(es: Vec<Expr>) -> Expr {
    Expr::Plus(Box::new(all(es)))
}

pub fn optional(es: Vec<Expr>) -> Expr {
    Expr::Optional(Box::new(all(es)))
}

pub fn noskip(es: Vec<Expr>) -> Expr {
    Expr::WithOption(Opt::NoSkip, Box::new(all(es)))
}

pub fn not(es: Vec<Expr>) -> Expr {
    Expr::Not(Box::new(all(es)))
}

pub fn at(es: Vec<Expr>) -> Expr {
    Expr::At(Box::new(all(es)))
}

pub fn skip_to(es: Vec<Expr>) -> Expr {
    Expr::SkipTo(Box::new(all(es)))
}

pub fn alternating(element: &str, separator: &str) -> Expr {
    all(vec![el(element), many(vec![el(separator), el(element)])])
}

/// An inline, named definition (`with(name).as(..)`).
pub fn with(name: &str, es: Vec<Expr>) -> Expr {
    Expr::Scoped { name: name.into(), body: Box::new(all(es)) }
}

pub fn not_a_keyword(es: Vec<Expr>) -> Expr {
    Expr::NotAKeyword(Box::new(all(es)))
}

pub fn all_uppercase(es: Vec<Expr>) -> Expr {
    Expr::TestForCase(true, true, Box::new(all(es)))
}

pub fn some_lowercase(es: Vec<Expr>) -> Expr {
    Expr::TestForCase(true, false, Box::new(all(es)))
}

pub fn tagged(t: Tag) -> Expr {
    Expr::Tagged(t)
}

pub fn token(text: &str) -> Expr {
    Expr::Token(text.into())
}

pub fn any() -> Expr {
    Expr::Any
}

pub fn eof() -> Expr {
    Expr::Eof
}

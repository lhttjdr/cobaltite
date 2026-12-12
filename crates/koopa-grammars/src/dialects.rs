//! The dialects of COBOL which the grammar files tell apart.
//!
//! One grammar covers all dialects. `%only(MF GC)` before a part of it says
//! that only these dialects have that syntax, `%except(IBM)` that all but
//! these have it. The parser accepts everything, whatever the dialect, and
//! keeps track of what it met (`koopa_core::parse::Parse::dialect_uses`), so
//! that others can object to it.
//!
//! Syntax without a mark is syntax which all dialects have, or of which we do
//! not know who lacks it.

use std::rc::Rc;

use koopa_core::data::{DialectMark, DialectUse, TokenRef};
use koopa_core::grammar::Grammars;
use koopa_core::trees::Tree;

/// A dialect: the name it has in grammar files, and what it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dialect {
    pub name: &'static str,
    pub title: &'static str,
}

const fn dialect(name: &'static str, title: &'static str) -> Dialect {
    Dialect { name, title }
}

pub const DIALECTS: &[Dialect] = &[
    dialect("IBM", "IBM Enterprise COBOL for z/OS"),
    dialect("ILE", "IBM ILE COBOL"),
    dialect("MF", "Micro Focus"),
    dialect("GC", "GnuCOBOL"),
    dialect("ACU", "ACUCOBOL-GT"),
    dialect("RM", "RM/COBOL"),
    dialect("FUJITSU", "Fujitsu NetCOBOL"),
    dialect("HITACHI", "Hitachi COBOL2002"),
    dialect("TANDEM", "HP NonStop COBOL"),
    dialect("ISO", "ISO standard COBOL"),
];

impl Dialect {
    /// The dialect with the given name, in any case.
    pub fn from_name(name: &str) -> Option<Dialect> {
        DIALECTS.iter().find(|d| d.name.eq_ignore_ascii_case(name)).copied()
    }

    pub fn allows(&self, mark: &DialectMark) -> bool {
        mark.allows(self.name)
    }

    /// The uses of syntax this dialect does not have. Those within another
    /// one are left out.
    pub fn objections<'a>(&self, uses: &'a [DialectUse]) -> Vec<&'a DialectUse> {
        let mut objects = vec![false; uses.len()];
        let mut found = Vec::new();
        for (i, u) in uses.iter().enumerate() {
            let covered = u.within.is_some_and(|w| objects[w]);
            objects[i] = covered || !self.allows(&u.mark);
            if objects[i] && !covered {
                found.push(u);
            }
        }
        found
    }

    /// Whether the dialect reserves the word; `None` if its reserved words are
    /// not known. Words which are only reserved in some contexts do not count.
    pub fn reserves(&self, word: &str) -> Option<bool> {
        // From the manuals: Enterprise COBOL 6.4 Language Reference, ILE COBOL
        // 7.3 Reference, GnuCOBOL 3.2 Programmer's Guide, and the HP COBOL
        // Manual for TNS/E.
        let words = match self.name {
            "IBM" => include_str!("../words/IBM.txt"),
            "ILE" => include_str!("../words/ILE.txt"),
            "GC" => include_str!("../words/GC.txt"),
            "TANDEM" => include_str!("../words/TANDEM.txt"),
            _ => return None,
        };
        Some(words.lines().any(|w| w.eq_ignore_ascii_case(word)))
    }

    /// All which this dialect does not have: the syntax, and names which are
    /// reserved words. Each with where it is.
    pub fn check(&self, uses: &[DialectUse], tree: Option<&Rc<Tree>>) -> Vec<(TokenRef, String)> {
        let syntax = self.objections(uses).into_iter().map(|u| (u.first.clone(), self.explain(u)));
        let names = tree.map(defined_names).unwrap_or_default().into_iter().filter_map(|name| {
            let text = name.program_text();
            let text = text.trim();
            // GnuCOBOL takes any word for the name of a program.
            let any_word = self.name == "GC" && name.name() == Some("programName");
            let objects = self.reserves(text) == Some(true) && !any_word && !text.eq_ignore_ascii_case("FILLER");
            let say = || format!("{} is a reserved word of {}.", text, self.title);
            objects.then(|| Some((name.start_token()?, say()))).flatten()
        });
        syntax.chain(names).collect()
    }

    /// What to say about an objection.
    pub fn explain(&self, u: &DialectUse) -> String {
        let (mark, word) = (&u.mark, u.first.text());
        let rule = words(&mark.rule);
        if mark.except {
            return format!("{}: {} does not have this {}.", word, self.title, rule);
        }
        let others: Vec<&str> =
            mark.dialects.iter().map(|d| Dialect::from_name(d).map_or(&**d, |d| d.title)).collect();
        format!("{}: {} does not have this {}, only {}.", word, self.title, rule, others.join(", "))
    }
}

/// The name of a rule as words: `unlockStatement` is "unlock statement".
fn words(rule: &str) -> String {
    let mut out = String::new();
    let mut before = None;
    for c in rule.chars() {
        if c.is_uppercase() && before.is_some_and(char::is_lowercase) {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else {
            out.push(if c == '_' { ' ' } else { c });
        }
        before = Some(c);
    }
    out
}

/// The names which the program itself defines.
fn defined_names(tree: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut found = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(t) = todo.pop() {
        for c in t.children().into_iter().rev() {
            let defines = matches!(
                (t.name(), c.name()),
                (_, Some("entryName"))
                    | (Some("paragraph"), Some("paragraphName"))
                    | (Some("section" | "declarativeSection"), Some("sectionName"))
                    | (Some("selectClause"), Some("fileName"))
                    | (Some("indexedBy"), Some("indexName"))
                    | (Some("programIdParagraph"), Some("programName"))
            );
            if defines {
                found.push(c);
            } else if c.has_children() {
                todo.push(c);
            }
        }
    }
    found
}

/// A dialect in the marks of the grammars which is not in [`DIALECTS`], and
/// the rule which names it.
pub(crate) fn unknown_dialect(grammars: &Grammars) -> Option<(String, String)> {
    grammars.dialect_marks().find_map(|m| {
        let unknown = m.dialects.iter().find(|d| !DIALECTS.iter().any(|k| k.name == &***d))?;
        Some((unknown.to_string(), m.rule.to_string()))
    })
}

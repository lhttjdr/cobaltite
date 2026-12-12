//! The dialects of COBOL which the grammar files tell apart.
//!
//! One grammar covers all dialects. `%only(MF GC)` before a part of it says
//! that only these dialects have that syntax, `%except(IBM)` that all but
//! these have it. `ISO<2002` in a mark are the versions before that one, and
//! `ISO>=2002` that one and later. The parser accepts everything, whatever the dialect, and
//! keeps track of what it met (`koopa_core::parse::Parse::dialect_uses`), so
//! that others can object to it.
//!
//! Syntax without a mark is syntax which all dialects have, or of which we do
//! not know who lacks it.

use std::rc::Rc;

use koopa_core::data::{DialectMark, DialectUse, TokenRef};
use koopa_core::grammar::Grammars;
use koopa_core::trees::Tree;

/// A dialect, or a version of one: the name it has in grammar files, and what
/// it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dialect {
    pub name: &'static str,
    pub title: &'static str,
    /// The versions which are told apart, oldest first. Often none.
    pub versions: &'static [&'static str],
    /// The version this is, one of `versions`; the latest unless asked for
    /// another. `None` if there are none.
    pub version: Option<&'static str>,
}

const fn dialect(name: &'static str, title: &'static str) -> Dialect {
    Dialect { name, title, versions: &[], version: None }
}

const fn versioned(name: &'static str, title: &'static str, versions: &'static [&'static str]) -> Dialect {
    Dialect { name, title, versions, version: Some(versions[versions.len() - 1]) }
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
    versioned("ISO", "ISO standard COBOL", &["1985", "2002", "2014", "2023"]),
];

impl Dialect {
    /// The dialect with the given name, in any case: `ISO`, or `ISO:1985` for
    /// one of its versions.
    pub fn from_name(name: &str) -> Option<Dialect> {
        let (name, version) = name.split_once(':').map_or((name, None), |(n, v)| (n, Some(v)));
        let known = DIALECTS.iter().find(|d| d.name.eq_ignore_ascii_case(name)).copied()?;
        match version {
            None => Some(known),
            Some(v) => known.all_versions().find(|d| d.version.is_some_and(|x| x.eq_ignore_ascii_case(v))),
        }
    }

    /// Each version of the dialect, oldest first; just the dialect if there
    /// are none.
    pub fn all_versions(&self) -> impl Iterator<Item = Dialect> {
        let (d, versions) = (*self, self.versions);
        let one = versions.is_empty().then_some(d);
        one.into_iter().chain(versions.iter().map(move |v| Dialect { version: Some(*v), ..d }))
    }

    /// What [`Dialect::from_name`] takes: `IBM`, `ISO:1985`.
    pub fn full_name(&self) -> String {
        self.version.map_or(self.name.into(), |v| format!("{}:{}", self.name, v))
    }

    pub fn full_title(&self) -> String {
        self.version.map_or(self.title.into(), |v| format!("{} {}", self.title, v))
    }

    pub fn allows(&self, mark: &DialectMark) -> bool {
        mark.dialects.iter().filter_map(|d| Term::new(d)).any(|t| t.covers(self)) != mark.except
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
        // Manual for TNS/E. Those of ISO are from a draft of 2014 and its list
        // of changes; those of 1985 are the ones on which cobc and the manual
        // of IBM agree. Not known are those of 2023.
        let words = match self.name {
            "ISO" => match self.version {
                Some("1985") => include_str!("../words/ISO1985.txt"),
                Some("2002") => include_str!("../words/ISO2002.txt"),
                Some("2014") => include_str!("../words/ISO2014.txt"),
                _ => return None,
            },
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
            let say = || format!("{} is a reserved word of {}.", text, self.full_title());
            objects.then(|| Some((name.start_token()?, say()))).flatten()
        });
        syntax.chain(names).collect()
    }

    /// What to say about an objection.
    pub fn explain(&self, u: &DialectUse) -> String {
        let (mark, word) = (&u.mark, u.first.text());
        let rule = words(&mark.rule);
        if mark.except {
            let term = mark.dialects.iter().filter_map(|d| Term::new(d)).find(|t| t.covers(self));
            let when = match term.map(|t| t.range) {
                Some(Range::Before(v)) => format!(", which came with {v}"),
                Some(Range::Since(v)) => format!(", which {v} removed"),
                _ => String::new(),
            };
            return format!("{}: {} does not have this {}{}.", word, self.full_title(), rule, when);
        }
        let others: Vec<String> =
            mark.dialects.iter().map(|d| Term::new(d).map_or(d.to_string(), |t| t.title())).collect();
        format!("{}: {} does not have this {}, only {}.", word, self.full_title(), rule, others.join(", "))
    }
}

/// What a mark names: a dialect, or some versions of it.
struct Term {
    dialect: Dialect,
    range: Range,
}

#[derive(Clone, Copy)]
enum Range {
    All,
    Before(&'static str),
    Since(&'static str),
}

impl Term {
    /// `None` if there is no such dialect or version.
    fn new(text: &str) -> Option<Term> {
        let at = text.find(['<', '>']).unwrap_or(text.len());
        let (name, range) = text.split_at(at);
        let dialect = *DIALECTS.iter().find(|d| d.name == name)?;
        let version = |v: &str| dialect.versions.iter().find(|x| **x == v).copied();
        let range = match range.strip_prefix('<') {
            Some(v) => Range::Before(version(v)?),
            None if range.is_empty() => Range::All,
            None => Range::Since(version(range.strip_prefix(">=")?)?),
        };
        Some(Term { dialect, range })
    }

    fn covers(&self, d: &Dialect) -> bool {
        // By age, as names of versions need not sort.
        let age = |v: &str| d.versions.iter().position(|x| *x == v);
        let own = d.version.and_then(age);
        self.dialect.name == d.name
            && match self.range {
                Range::All => true,
                Range::Before(v) => own < age(v),
                Range::Since(v) => own >= age(v),
            }
    }

    fn title(&self) -> String {
        match self.range {
            Range::All => self.dialect.title.into(),
            Range::Before(v) => format!("{} before {}", self.dialect.title, v),
            Range::Since(v) => format!("{} since {}", self.dialect.title, v),
        }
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

/// A dialect or version in the marks of the grammars which is not in [`DIALECTS`], and
/// the rule which names it.
pub(crate) fn unknown_dialect(grammars: &Grammars) -> Option<(String, String)> {
    grammars.dialect_marks().find_map(|m| {
        let unknown = m.dialects.iter().find(|d| Term::new(d).is_none())?;
        Some((unknown.to_string(), m.rule.to_string()))
    })
}

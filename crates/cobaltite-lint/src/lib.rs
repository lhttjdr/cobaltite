//! The linter (docs/lint.md): what is legal COBOL but doubtful, each under a rule with a stable ID,
//! a default severity and its basis. The settings change the severities; comments in the source turn
//! rules off for a line, the next line, a paragraph or a file ([`Suppressions`]). What `check` finds
//! wrong, and what Cobaltite cannot decide, is no lint: it has no rule and cannot be turned off.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::rc::Rc;

use cobaltite_core::data::{Position, Tag};
use cobaltite_core::trees::Tree;
use cobaltite_semantics::{remarks, Model};

mod rules;
mod suppress;

pub use rules::{ALTER, FALL_THROUGH, GO_TO, IMPLICIT_END, NO_WHERE, SELECT_STAR, UNREFERENCED};
pub use suppress::Suppressions;

/// How much a finding of a rule matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Off,
    Info,
    Warning,
    Error,
}

impl Severity {
    pub fn parse(text: &str) -> Option<Severity> {
        match text {
            "off" => Some(Severity::Off),
            "info" => Some(Severity::Info),
            "warning" => Some(Severity::Warning),
            "error" => Some(Severity::Error),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Severity::Off => "off",
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error => "error",
        }
    }

    /// Whether a finding of it makes the command fail: error and warning, not info.
    pub fn fails(self) -> bool {
        self >= Severity::Warning
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A rule of the linter.
#[derive(Debug)]
pub struct Rule {
    /// `lint.<group>.<name>`, never changed nor used again.
    pub id: &'static str,
    pub default: Severity,
    /// What it finds.
    pub what: &'static str,
    /// Why: a manual page, the standard, or "style".
    pub basis: &'static str,
}

/// A suppression comment which turns off nothing.
pub const UNUSED_ALLOW: &str = "lint.meta.unused-allow";
/// A suppression comment which names no rule, or is not one of the forms.
pub const BAD_ALLOW: &str = "lint.meta.bad-allow";

const CHECK: &str = "the analysis of check";

/// All rules, in the order of docs/lint.md.
pub const RULES: &[Rule] = &[
    Rule { id: remarks::NEVER_EXECUTED, default: Severity::Warning, what: "a paragraph, section or statement which no path reaches", basis: CHECK },
    Rule { id: remarks::NEVER_USED, default: Severity::Warning, what: "a value given to an item and never used after", basis: CHECK },
    Rule { id: remarks::USED_BEFORE_SET, default: Severity::Warning, what: "an item used before any statement gives it a value", basis: CHECK },
    Rule { id: remarks::NEVER_SET, default: Severity::Warning, what: "an item used, which nothing gives a value", basis: CHECK },
    Rule { id: remarks::IMPOSSIBLE_VALUE, default: Severity::Warning, what: "a value of a condition name which its item cannot have", basis: CHECK },
    Rule { id: remarks::NEVER_EQUAL, default: Severity::Warning, what: "a comparison for equality with a literal which the item can never hold", basis: CHECK },
    Rule { id: remarks::TRUNCATED, default: Severity::Warning, what: "a value which loses its sign, decimals, leading digits or characters where it goes", basis: CHECK },
    Rule { id: remarks::NOT_A_NUMBER, default: Severity::Warning, what: "a value which is not a number, for a numeric item", basis: CHECK },
    Rule { id: remarks::SUBSCRIPTS, default: Severity::Warning, what: "an item of a table with fewer subscripts than it needs", basis: CHECK },
    Rule { id: remarks::UNDEFINED_AFTER_CONSTANT, default: Severity::Warning, what: "a name not defined, after a condition on constants, which cobc only warns about", basis: CHECK },
    Rule { id: remarks::UNKNOWN_PROGRAM, default: Severity::Info, what: "a CALL whose programs are not all known", basis: CHECK },
    Rule { id: remarks::ARGUMENTS, default: Severity::Warning, what: "arguments which may not fit the parameters of the program called", basis: CHECK },
    Rule { id: remarks::NOT_ALL_COMPILERS, default: Severity::Warning, what: "what not all compilers can do: move, compare, calculate with or pass some kinds of data", basis: CHECK },
    Rule { id: remarks::COMMAREA, default: Severity::Warning, what: "a COMMAREA, a container or the data of START which may not fit", basis: CHECK },
    Rule { id: remarks::ORACLE_IFDEF, default: Severity::Info, what: "symbols of EXEC ORACLE IFDEF and IFNDEF which nothing defines", basis: CHECK },
    Rule { id: remarks::VALUES_FIRST_ELEMENT, default: Severity::Warning, what: "host tables and scalars together in VALUES, of which only the first element is used", basis: "Pro*COBOL Programmer's Guide 10.2, 7-10" },
    Rule { id: ALTER, default: Severity::Warning, what: "ALTER", basis: "obsolete in ANSI X3.23-1985 (Appendix C), not in ISO/IEC 1989:2002; GnuCOBOL 3.2 config/cobol85.conf and cobol2002.conf, alter-statement" },
    Rule { id: GO_TO, default: Severity::Off, what: "GO TO", basis: "style" },
    Rule { id: FALL_THROUGH, default: Severity::Info, what: "a paragraph which a PERFORM runs and which also falls through into the next one", basis: "style; check's flow analysis finds it" },
    Rule { id: UNREFERENCED, default: Severity::Info, what: "a data item which no statement and no other item refers to", basis: "style" },
    Rule { id: IMPLICIT_END, default: Severity::Info, what: "IF, EVALUATE, READ and the other statements with a scope terminator, ended without it", basis: "style; the explicit scope terminators are those of ISO 1989:1985" },
    Rule { id: SELECT_STAR, default: Severity::Warning, what: "SELECT * into host variables, by INTO or by a cursor", basis: "style: the host variables no longer match when the columns change" },
    Rule { id: NO_WHERE, default: Severity::Warning, what: "UPDATE or DELETE of embedded SQL without WHERE", basis: "style: it changes every row" },
    Rule { id: UNUSED_ALLOW, default: Severity::Warning, what: "a suppression comment which turns off nothing", basis: "docs/lint.md" },
    Rule { id: BAD_ALLOW, default: Severity::Error, what: "a suppression comment which names no rule, or is not one of the forms", basis: "docs/lint.md" },
];

pub fn rule(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.id == id)
}

/// The severity of each rule: the default, or what the settings say.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    severities: HashMap<&'static str, Severity>,
}

impl Settings {
    /// `ID=severity`, as `--rule` gives it, or the ID and the severity of `[lint]`.
    pub fn set(&mut self, id: &str, severity: &str) -> Result<(), String> {
        let rule = rule(id).ok_or_else(|| format!("{id} is not a rule of the linter: `cobaltite lint --list-rules` lists them"))?;
        let severity = Severity::parse(severity).ok_or_else(|| format!("{severity} is not a severity: it can be error, warning, info or off"))?;
        self.severities.insert(rule.id, severity);
        Ok(())
    }

    pub fn severity(&self, id: &str) -> Severity {
        match rule(id) {
            Some(r) => self.severities.get(r.id).copied().unwrap_or(r.default),
            // Every remark has a rule (`every_remark_has_a_rule`).
            None => panic!("{id} is not a rule of the linter"),
        }
    }
}

/// A COPY statement which the text of a finding came through: where it is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Copy {
    pub resource: Option<String>,
    pub line: i32,
    pub column: i32,
}

/// Where a finding is: the file, or copybook, the line and column, where it ends and the COPY
/// statements it came through (docs/lint.md, JSON output, and docs/json.md, Positions).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// The resource of the position: the copybook, or the file itself.
    pub resource: Option<String>,
    pub line: i32,
    pub column: i32,
    /// The last character, included: line and column, when it is in the same resource.
    pub end: Option<(i32, i32)>,
    /// The COPY statements which the text came through, the outermost first.
    pub copy: Vec<Copy>,
}

impl Place {
    pub fn of(p: &Position) -> Place {
        Place { resource: p.resource().map(|r| r.to_string()), line: p.linenumber, column: p.position_in_line, end: None, copy: Vec::new() }
    }

    /// Where a token is: from its first to its last character, with the COPY statements before it.
    pub fn of_token(t: &cobaltite_core::data::TokenRef) -> Place {
        let (start, end) = (t.start(), t.end());
        let last = (end.resource() == start.resource()).then(|| (end.linenumber, end.position_in_line));
        let mut copy = Vec::new();
        let mut at = t.replaced();
        while let Some(r) = at {
            copy.push(Copy { resource: r.start.resource().map(|r| r.to_string()), line: r.start.linenumber, column: r.start.position_in_line });
            at = r.context.as_ref();
        }
        copy.reverse();
        Place { resource: start.resource().map(|r| r.to_string()), line: start.linenumber, column: start.position_in_line, end: last, copy }
    }

    /// Where a node is: from its first token to the last, as `check --json` gives it.
    pub fn of_node(node: &Tree) -> Option<Place> {
        let first = node.start_token()?;
        let mut place = Place::of_token(&first);
        if let Some(last) = node.end_token() {
            if last.start().resource() == first.start().resource() {
                place.end = Some((last.end().linenumber, last.end().position_in_line));
            }
        }
        Some(place)
    }
}

/// What a rule found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub text: String,
    pub place: Option<Place>,
}

/// The remarks of the programs of a file, as findings of their rules, with the severities of the
/// settings, less those which are off or which a comment turns off.
pub fn remarks(model: &Model, settings: &Settings, suppressions: &mut Suppressions) -> Vec<Finding> {
    let issues = model.programs.iter().flat_map(|p| &p.issues).filter(|i| i.certainty.is_remark());
    let found = issues.map(|i| (i.id, i.text.clone(), Place::of_node(&i.node)));
    found.filter_map(|(rule, text, place)| finding(rule, text, place, settings, suppressions)).collect()
}

/// What the rules which look at the syntax tree find in it (docs/lint.md, First rules), with the
/// severities of the settings, less those which are off or which a comment turns off.
pub fn syntax(tree: &Rc<Tree>, settings: &Settings, suppressions: &mut Suppressions) -> Vec<Finding> {
    let found = rules::find(tree).into_iter();
    found.filter_map(|(rule, node, text)| finding(rule, text, Place::of_node(&node), settings, suppressions)).collect()
}

/// What the rules which look at the model find in it (docs/lint.md, First rules), with the
/// severities of the settings, less those which are off or which a comment turns off.
pub fn model_rules(model: &Model, settings: &Settings, suppressions: &mut Suppressions) -> Vec<Finding> {
    let found = rules::model_rules(model).into_iter();
    found.filter_map(|(rule, node, text)| finding(rule, text, Place::of_node(&node), settings, suppressions)).collect()
}

/// A finding of `rule` at `place`, unless it is off there.
pub fn finding(rule: &'static str, text: String, place: Option<Place>, settings: &Settings, suppressions: &mut Suppressions) -> Option<Finding> {
    let severity = settings.severity(rule);
    if severity == Severity::Off || place.as_ref().is_some_and(|p| suppressions.allows(rule, p)) {
        return None;
    }
    Some(Finding { rule, severity, text, place })
}

/// A line of the source: the text of its comments, where they begin, and whether it has more.
#[derive(Debug, Default)]
struct Line {
    comment: String,
    comment_at: Option<cobaltite_core::data::TokenRef>,
    code: bool,
}

/// The lines of a tree, by their resource and number. A comment can be several tokens, and the `*`
/// which begins a comment, as `*>` or in the indicator area, is not always one of them: it is no code
/// when a comment comes right after it.
fn lines(tree: &Tree) -> BTreeMap<(Option<String>, i32), Line> {
    let mut lines: BTreeMap<(Option<String>, i32), Line> = BTreeMap::new();
    let tokens = tree.tokens();
    for (i, t) in tokens.iter().enumerate() {
        let line = lines.entry((t.start().resource().map(|r| r.to_string()), t.start().linenumber)).or_default();
        if t.has_tag(Tag::COMMENT) {
            line.comment_at.get_or_insert_with(|| t.clone());
            line.comment.push_str(t.text());
        } else if !t.text().trim().is_empty() {
            let opens = t.text() == "*" && tokens.get(i + 1).is_some_and(|n| n.has_tag(Tag::COMMENT) && n.start().linenumber == t.start().linenumber);
            line.code |= !opens;
        }
    }
    lines
}

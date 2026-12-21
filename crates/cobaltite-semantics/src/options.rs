//! The options in the source, and for which programs they count: see
//! [`cobaltite_rules::options`].

use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::directives::Directives;
use cobaltite_rules::options::{Line, Place, Settings};
use cobaltite_rules::Rules;

/// Goes through a source file.
pub(crate) struct OptionsSoFar {
    base: Settings,
    current: Settings,
    /// Where the files of directives which `DIRECTIVES` and `USE` name are found.
    outside: Arc<Directives>,
    /// Whether a line with options was before the program which comes next.
    has_own: bool,
    has_programs: bool,
    /// Those which are not supported, with the reasons, since they were last asked for.
    refused: Vec<(Rc<Tree>, String)>,
}

impl OptionsSoFar {
    /// For this source file, with those options which count for all of it, wherever they are,
    /// and those from outside it, which come before all others. Those of these which are
    /// refused are told at the start of the source.
    pub fn new(rules: &Arc<Rules>, outside: &Arc<Directives>, byte_order_mark: Option<bool>, source: &Rc<Tree>) -> OptionsSoFar {
        let mut base = Settings::new(rules.clone());
        let mut refused = Vec::new();
        for text in &outside.outside {
            refused.extend(base.apply(&Line::Set(text.clone()), Place::Outside).into_iter().map(|why| (source.clone(), why)));
        }
        if base.cobsql.is_some() {
            refused.push((source.clone(), COBSQL_NOT_YET.to_string()));
        }
        base.with_byte_order_mark(byte_order_mark);
        let mut directives = Vec::new();
        in_order(source, &mut false, &mut directives, &mut Vec::new());
        directives.iter().filter_map(|(d, _)| line(d)).for_each(|l| base.apply_to_file(&l));
        OptionsSoFar { current: base.clone(), base, outside: outside.clone(), has_own: false, has_programs: false, refused }
    }

    /// One which is not in a program.
    pub fn saw(&mut self, directive: &Rc<Tree>) {
        self.take(directive, if self.has_programs { Place::BetweenPrograms } else { Place::BeforeAll });
    }

    /// The settings for a program which contains others, or none. They are after those for
    /// the one before it, if it does not have some itself. With the rules for the names in
    /// ASSIGN clauses which directives in it change, see [`crate::Program::assigned`].
    pub fn of_unit(&mut self, unit: &Rc<Tree>) -> (Arc<Settings>, Vec<(Rc<Tree>, Arc<Rules>)>) {
        let (mut directives, mut names) = (Vec::new(), Vec::new());
        in_order(unit, &mut false, &mut directives, &mut names);
        let before = directives.iter().take_while(|(_, is_inside)| !is_inside).count();
        directives[..before].iter().for_each(|(d, _)| self.saw(d));
        let settings = Arc::new(self.current.clone());
        let mut assigned = Vec::new();
        let mut names = names.into_iter().peekable();
        for (i, (d, _)) in directives.iter().enumerate().skip(before) {
            while let Some((name, _)) = names.next_if(|(_, after)| *after <= i) {
                assigned.extend((self.current != *settings).then(|| (name, self.current.rules.clone())));
            }
            self.take(d, Place::InProgram);
        }
        assigned.extend(names.filter(|_| self.current != *settings).map(|(name, _)| (name, self.current.rules.clone())));
        (self.has_own, self.has_programs) = (false, true);
        (settings, assigned)
    }

    pub fn refused(&mut self) -> Vec<(Rc<Tree>, String)> {
        std::mem::take(&mut self.refused)
    }

    fn take(&mut self, directive: &Rc<Tree>, place: Place) {
        // -INC and ++INCLUDE "include all of the data records of one source file" (HRLHLHCOMP0G to 0I): one
        // which the preprocessing did not apply leaves the program without that text, as a COPY statement
        // without its copybook; without LIBRARIAN or PANVALET Micro Focus does not recognise it and gives an
        // error (HRCDRHCDIR8W, 93). Why it was not applied is in the problems of the preprocessing.
        if let Some(include) = directive.descendant(&["mf", "inc"]).or_else(|| directive.descendant(&["mf", "include"])) {
            if !include.is_applied() {
                let text = include.all_text();
                let text = text.trim();
                self.refused.push((directive.clone(), format!("not supported: {text}, as its file was not included (HRLHLHCOMP0H, 0I; HRCDRHCDIR8W, 93)")));
            }
            return;
        }
        let Some(mut line) = line(directive) else { return };
        // The directives of the files which it names, in their place (HHBUCHCOMP0A of Visual COBOL 8.0).
        // Without folders it is not known where they are.
        if let (Line::Set(text), false) = (&line, self.outside.folders.is_empty()) {
            match self.outside.expand(text) {
                Ok(text) => line = Line::Set(text),
                Err(why) => {
                    self.refused.push((directive.clone(), why));
                    return;
                }
            }
        }
        if matches!(line, Line::Process(_)) && self.base.start_anew() && place != Place::InProgram && !self.has_own {
            (self.current, self.has_own) = (self.base.clone(), true);
        }
        let had_cobsql = self.current.cobsql.is_some();
        self.refused.extend(self.current.apply(&line, place).into_iter().map(|why| (directive.clone(), why)));
        if !had_cobsql && self.current.cobsql.is_some() {
            self.refused.push((directive.clone(), COBSQL_NOT_YET.to_string()));
        }
    }
}

/// PREPROCESS(cobsql) is read and its options are checked (see `cobaltite_rules::cobsql`), but its programs
/// are not run yet: the precompiler of Oracle has to be chosen before the source is parsed, the options between
/// END-C and ENDP passed to Pro*COBOL (qfm1742952511753), COMP items converted to COMP-5 as MAKESYN and KEEPCOMP
/// say (fcx1742952535182, vue1742952535100), and the programs which COBSQL does not take refused
/// (qzy1742952329320). These are open in docs/todo.md.
pub(crate) const COBSQL_NOT_YET: &str = "not supported yet: a program with PREPROCESS(cobsql), as the precompiler of Oracle which it chooses is not yet chosen before the source is parsed, its options for Pro*COBOL are not yet passed on, and COMP items are not yet converted to COMP-5 as COBSQL does (qfm1742952511753, fcx1742952535182)";

/// The directives in a program, and whether something of it is before them. And the names in
/// ASSIGN clauses, each with the number of directives before it.
fn in_order(node: &Rc<Tree>, is_inside: &mut bool, out: &mut Vec<(Rc<Tree>, bool)>, names: &mut Vec<(Rc<Tree>, usize)>) {
    for c in node.children() {
        if c.is_node_named("directive") {
            out.push((c, *is_inside));
        } else if c.is_node_named("name") && node.is_node_named("assignToClause") {
            names.push((c.clone(), out.len()));
            in_order(&c, is_inside, out, names);
        } else if c.is_node() {
            in_order(&c, is_inside, out, names);
        } else if c.is_token() && !c.is_water() && !c.text().trim().is_empty() {
            *is_inside = true;
        }
    }
}

/// What a directive says. `None` if it is for something which was done when the source
/// was read, or only for the listing.
fn line(directive: &Rc<Tree>) -> Option<Line> {
    // Without the keyword.
    let rest = |node: &Rc<Tree>, words: &[&str]| {
        let text = node.all_text();
        let number = node.child_named("sequenceNumber").map_or(0, |n| n.all_text().len());
        let text = text[number..].trim_start().trim_start_matches('$').trim_start();
        let word = words.iter().find(|w| text.get(..w.len()).is_some_and(|t| t.eq_ignore_ascii_case(w)));
        text[word.map_or(0, |w| w.len())..].trim().to_string()
    };
    if let Some(process) = directive.descendant(&["ibm", "process"]) {
        return Some(Line::Process(rest(&process, &["CBL", "PROCESS"])));
    }
    if let Some(set) = directive.descendant(&["mf", "set"]) {
        return Some(Line::Set(rest(&set, &["SET"])));
    }
    let other = |name: &str| Some(Line::Other(name.into()));
    if directive.has_child("fujitsu") {
        return other("@OPTIONS");
    }
    if directive.has_child("nonstop") {
        return other("?");
    }
    let instruction = directive.child_named("ibm").or_else(|| directive.descendant(&["iso", "instruction"]))?;
    let kind = instruction.children().into_iter().find(|c| c.is_node())?;
    match kind.name()? {
        // `SET X AS 5` is a variable of the compilation.
        "set" if kind.has_child("source") || kind.all_text().split_whitespace().any(|w| w.eq_ignore_ascii_case("AS")) => None,
        "set" => Some(Line::Set(rest(&kind, &["SET"]))),
        "basis" => other("BASIS"),
        "insert" => other("INSERT"),
        "delete" => other("DELETE"),
        "checking" => other("TURN"),
        "propagate" => other("PROPAGATE"),
        "callConvention" => other("CALL-CONVENTION"),
        "leapSecond" => other("LEAP-SECOND"),
        "refModZeroLength" => other("REF-MOD-ZERO-LENGTH"),
        _ => None,
    }
}

//! The options in the source, and for which programs they count: see
//! [`cobaltite_rules::options`].

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::{library_include, Tree};
use cobaltite_rules::directives::Directives;
use cobaltite_rules::options::{Line, Place, Settings};
use cobaltite_rules::Rules;

use crate::MayClear;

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
    /// Why options are refused, of those which count for the program which comes next: see [`crate::Program::refused_options`].
    all_refused: Vec<String>,
    /// [MF] Whether DIALECT"ENTCOBOL", which sets FDCLEAR too, is refused where it comes too late to be taken.
    has_late_entcobol: bool,
    /// How many of these come from outside the source.
    refused_outside: usize,
    /// Whether the SQL is for Pro*COBOL: PREPROCESS(cobsql) needs it chosen before the source is read.
    pro_cobol: bool,
    /// The `$SET` and `$DISPLAY` lines at the start of the source, which `cobaltite_rules::cobsql::leading_sets`
    /// also reads before parsing: up to the first other text, COPY, `$IF` or `>>`.
    leading: Vec<Rc<Tree>>,
    /// The source, and the directive which last changed the COBSQLTYPE, for the remark of CSQL-I-003.
    source: Rc<Tree>,
    type_at: Option<Rc<Tree>>,
    /// The directives of cobol.dir passed over, see [`OptionsSoFar::passed_over`].
    passed_over: Vec<String>,
    /// See [`OptionsSoFar::not_in_set`].
    not_in_set: Vec<(Rc<Tree>, String)>,
    /// [MF] The directive after which FLAG and FLAGSTD hold together, or the source where those from outside it do so; `None`
    /// where they do not, or once it is refused: see [`OptionsSoFar::refuse_flags_by_both`].
    flags_at: Option<Rc<Tree>>,
}

impl OptionsSoFar {
    /// For this source file, with those options which count for all of it, wherever they are,
    /// and those from outside it, which come before all others. Those of these which are
    /// refused are told at the start of the source.
    pub fn new(rules: &Arc<Rules>, outside: &Arc<Directives>, byte_order_mark: Option<bool>, source: &Rc<Tree>, pro_cobol: bool) -> OptionsSoFar {
        let mut base = Settings::new(rules.clone());
        let mut refused = Vec::new();
        let mut passed_over = Vec::new();
        for (i, text) in outside.outside.iter().enumerate() {
            // The first is that of cobol.dir, if it was read: see `Settings::apply_cobol_dir`.
            let why = match outside.cobol_dir.as_deref().filter(|_| i == 0) {
                Some(own) => {
                    let (why, passed) = base.apply_cobol_dir(text, own);
                    passed_over.extend(passed);
                    why
                }
                None => base.apply(&Line::Set(text.clone()), Place::Outside),
            };
            refused.extend(why.into_iter().map(|why| (source.clone(), why)));
        }
        if base.cobsql.is_some() && !pro_cobol {
            refused.push((source.clone(), COBSQL_NOT_CHOSEN.to_string()));
        }
        base.with_byte_order_mark(byte_order_mark);
        let mut directives = Vec::new();
        in_order(source, &mut false, &mut directives, &mut Vec::new());
        directives.iter().filter_map(|(d, _)| line(d)).for_each(|l| base.apply_to_file(&l));
        let mut leading = Vec::new();
        leading_sets(source, &mut false, &mut None, &mut leading);
        // As a check: PREPROCESS(cobsql) of the directives at the start, as they are here, and as the look before
        // parsing (`cobaltite_rules::cobsql::of_source`) reads them from the text, are the same.
        let texts: Vec<String> = leading.iter().filter_map(|d| match line(d) { Some(Line::Set(t)) => Some(t), _ => None }).collect();
        if outside.outside.iter().chain(&texts).any(|t| t.to_ascii_lowercase().contains("cobsql")) {
            use cobaltite_rules::cobsql::{chosen, of_source};
            let here = chosen(&outside.outside, &texts);
            let before = of_source(&outside.outside, source.all_text().as_bytes(), layout_of(source));
            if here.as_ref().ok() != before.as_ref().ok() {
                refused.push((source.clone(), format!("not supported: PREPROCESS(cobsql) as the directives at the start of the source give it ({here:?}) is not what was read before parsing ({before:?}), so that Pro*COBOL may have other options (qfm1742952511753, HHBUCHCOMP08)")));
            }
        }
        let flags_at = base.flags_by_both().map(|_| source.clone());
        OptionsSoFar { flags_at, current: base.clone(), base, outside: outside.clone(), has_own: false, has_programs: false, all_refused: refused.iter().map(|r| r.1.clone()).collect(), refused_outside: refused.len(), has_late_entcobol: false, refused, pro_cobol, leading, source: source.clone(), type_at: None, passed_over, not_in_set: Vec::new() }
    }

    /// The directives of cobol.dir which the compiler of the level rejects and goes on without, with why.
    pub fn passed_over(&self) -> &[String] {
        &self.passed_over
    }

    /// The directives of the source which are taken here though their pages do not let them be in `$SET`, with the
    /// warnings of [`Settings::apply_in_source`].
    pub fn not_in_set(&self) -> &[(Rc<Tree>, String)] {
        &self.not_in_set
    }

    /// The wrong value of the last COBSQLTYPE, with where it was given, for the remark of CSQL-I-003 "COBSQLTYPE
    /// is incorrect defaulting to Oracle" (xqe1742952536056).
    pub fn wrong_type(&self) -> Option<(Rc<Tree>, String)> {
        let value = self.current.cobsql.as_ref()?.wrong_type.clone()?;
        Some((self.type_at.clone().unwrap_or_else(|| self.source.clone()), value))
    }

    /// One which is not in a program.
    pub fn saw(&mut self, directive: &Rc<Tree>) {
        self.take(directive, if self.has_programs { Place::BetweenPrograms } else { Place::BeforeAll });
    }

    /// The settings for a program which contains others, or none. They are after those for
    /// the one before it, if it does not have some itself. With the rules for the names in
    /// ASSIGN clauses which directives in it change, see [`crate::Program::assigned`].
    /// And the directives in it after which SPZERO is on or off, see [`statements_with_spaces_zero`], those after
    /// which DBSPACE is on or off, see [`turned_dbcs_space`], those with BINLIT, see [`boolean_literals`], and those after which
    /// LEVEL78-PREC is on or off, see [`constants_in_normal_order`]. And all the settings after each directive in it which changes
    /// one that [`crate::Program::settings_at`] tells.
    #[allow(clippy::type_complexity)]
    pub fn of_unit(&mut self, unit: &Rc<Tree>) -> (Arc<Settings>, Vec<(Rc<Tree>, Arc<Settings>)>, Vec<(Rc<Tree>, bool)>, Vec<(Rc<Tree>, bool)>, Vec<(Rc<Tree>, bool)>, Vec<(Rc<Tree>, bool)>, Vec<(Rc<Tree>, Arc<Settings>)>) {
        let (mut directives, mut names) = (Vec::new(), Vec::new());
        in_order(unit, &mut false, &mut directives, &mut names);
        let before = directives.iter().take_while(|(_, is_inside)| !is_inside).count();
        directives[..before].iter().for_each(|(d, _)| self.saw(d));
        self.refuse_flags_by_both();
        let mut settings = Arc::new(self.current.clone());
        let mut assigned = Vec::new();
        let mut spaces_zero = Vec::new();
        let mut dbcs_space = Vec::new();
        let mut binary_literals = Vec::new();
        let mut order = Vec::new();
        let mut turned: Vec<(Rc<Tree>, Arc<Settings>)> = Vec::new();
        let early = before_statements(unit);
        let whole = |s: &Settings| ((s.own_switches, s.iso_switches), s.rules.run.remainder);
        let mut names = names.into_iter().peekable();
        for (i, (d, _)) in directives.iter().enumerate().skip(before) {
            while let Some((name, _)) = names.next_if(|(_, after)| *after <= i) {
                assigned.extend((self.current != *settings).then(|| (name, Arc::new(self.current.clone()))));
            }
            let (was, was_dbcs_space, was_in_order) = (self.current.spaces_zero, self.current.dbcs_space, self.current.constants_in_normal_order);
            // Also one which gives the same again counts: an item of PICTURE 1 can have set the other since.
            let had = self.current.binary_literals_are_boolean.take();
            let was_whole = whole(&self.current);
            self.take(d, Place::InProgram);
            // [MF] SWITCH-TYPE (HRCDRHCDIR6V) and REMAINDER (HRCDRHCDIR96) are one for a whole program here. "$SET: 任意": before the first
            // statement nothing is compiled that they would count for.
            let now = whole(&self.current);
            if now != was_whole {
                if now == whole(&settings) || early.contains(&(Rc::as_ptr(d) as usize)) {
                    let settings = Arc::make_mut(&mut settings);
                    (settings.own_switches, settings.iso_switches) = now.0;
                    Arc::make_mut(&mut settings.rules).run.remainder = now.1;
                } else {
                    let (name, page) = if now.0 != was_whole.0 { ("SWITCH-TYPE", "HRCDRHCDIR6V") } else { ("REMAINDER", "HRCDRHCDIR96") };
                    let why = "but only one before the first statement is done here, for the whole program";
                    self.refused.push((d.clone(), format!("not supported: the option {name} behind the first statement of a program: its page lets it be in any $SET ({page}), {why}")));
                }
            }
            match self.current.binary_literals_are_boolean {
                Some(are_boolean) => binary_literals.push((d.clone(), are_boolean)),
                None => self.current.binary_literals_are_boolean = had,
            }
            if self.current.spaces_zero != was {
                spaces_zero.push((d.clone(), self.current.spaces_zero));
            }
            if self.current.dbcs_space != was_dbcs_space {
                dbcs_space.push((d.clone(), self.current.dbcs_space));
            }
            if self.current.constants_in_normal_order != was_in_order {
                order.push((d.clone(), self.current.constants_in_normal_order));
            }
            if turned.last().map_or(&*settings, |(_, last)| &**last) != &self.current {
                turned.push((d.clone(), Arc::new(self.current.clone())));
            }
        }
        assigned.extend(names.filter(|_| self.current != *settings).map(|(name, _)| (name, Arc::new(self.current.clone()))));
        (self.has_own, self.has_programs) = (false, true);
        (settings, assigned, spaces_zero, dbcs_space, binary_literals, order, turned)
    }

    /// [MF] Refuses FLAG with FLAGSTD (HRCDRHCDIR3E), once for each pair: after all the directives before a program, one of
    /// which can end what those before it or those from outside the source have set. FLAG in a program is refused in any case.
    fn refuse_flags_by_both(&mut self) {
        if let (Some(why), Some(at)) = (self.current.flags_by_both(), self.flags_at.take()) {
            self.refused.push((at, why));
        }
    }

    pub fn refused(&mut self) -> Vec<(Rc<Tree>, String)> {
        std::mem::take(&mut self.refused)
    }

    /// See [`crate::Program::refused_options`].
    pub fn all_refused(&self) -> &[String] {
        &self.all_refused
    }

    /// [MF] What a FDCLEAR which is refused may clear, also that of DIALECT"ENTCOBOL".
    pub fn may_clear(&self) -> MayClear {
        let all: Vec<String> = self.all_refused.iter().map(|why| why.to_uppercase()).collect();
        let any = |option: &str| all.iter().any(|why| why.contains(option));
        // FDCLEAR"2" or FDCLEAR(2)
        let is_two = |why: &String| why.split_once("OPTION FDCLEAR").is_some_and(|(_, value)| value.trim_start_matches(['"', '\'', '(', ' ']).starts_with('2'));
        MayClear {
            after_write: any("OPTION FDCLEAR") || any("OPTION NOFDCLEAR") || self.has_late_entcobol,
            after_open: all.iter().any(is_two),
        }
    }

    fn take(&mut self, directive: &Rc<Tree>, place: Place) {
        let from = self.refused.len();
        self.take_all(directive, place);
        let is_entcobol = |r: &(Rc<Tree>, String)| r.1.to_uppercase().contains("OPTION DIALECT\"ENTCOBOL");
        self.has_late_entcobol |= place != Place::BeforeAll && self.refused[from..].iter().any(is_entcobol);
        self.all_refused.extend(self.refused[from..].iter().map(|r| r.1.clone()));
    }

    fn take_all(&mut self, directive: &Rc<Tree>, place: Place) {
        // -INC and ++INCLUDE "include all of the data records of one source file" (HRLHLHCOMP0G to 0I): one
        // which the preprocessing did not apply leaves the program without that text, as a COPY statement
        // without its copybook; without LIBRARIAN or PANVALET Micro Focus does not recognise it and gives an
        // error (HRCDRHCDIR8W, 93). Why it was not applied is in the problems of the preprocessing.
        if let Some(include) = library_include(directive) {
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
            self.all_refused.truncate(self.refused_outside);
        }
        // DEFINE in a CBL or PROCESS line which the reader took otherwise than these rules do.
        if let Some(process) = directive.descendant(&["ibm", "process"]) {
            let ignored = [(PROCESS_DEFINES_IGNORED, true), (PROCESS_DEFINES_COUNTED, false)].into_iter().find(|(mark, _)| process.has_child(mark));
            if let Some(why) = ignored.and_then(|(_, ignored)| self.current.process_defines_read_otherwise(ignored)) {
                self.refused.push((directive.clone(), why.to_string()));
            }
        }
        let before = self.current.cobsql.clone();
        let had_both = self.current.flags_by_both().is_some();
        let (refused, warnings) = self.current.apply_in_source(&line, place);
        match self.current.flags_by_both() {
            Some(_) if !had_both => self.flags_at = Some(directive.clone()),
            Some(_) => {}
            None => self.flags_at = None,
        }
        self.refused.extend(refused.into_iter().map(|why| (directive.clone(), why)));
        self.not_in_set.extend(warnings.into_iter().map(|text| (directive.clone(), text)));
        let after = &self.current.cobsql;
        if before.as_ref().map(|c| &c.wrong_type) != after.as_ref().map(|c| &c.wrong_type) {
            self.type_at = Some(directive.clone());
        }
        if after.is_some() && *after != before {
            let why = if !self.leading.iter().any(|d| Rc::ptr_eq(d, directive)) {
                Some(COBSQL_LATE)
            } else if !self.pro_cobol {
                Some(COBSQL_NOT_CHOSEN)
            } else {
                None
            };
            self.refused.extend(why.map(|why| (directive.clone(), why.to_string())));
        }
    }
}

/// PREPROCESS(cobsql) where the source is not looked into before it is parsed: in a copybook, after `$IF` or `>>`,
/// or after the first line which is not a directive. The compiler runs COBSQL for the program only from a `$SET` on
/// its first line or from outside it (vpw1742952351254; qfm1742952511753), and Pro*COBOL and its options are chosen
/// before the source is read (`cobaltite_rules::cobsql::leading_sets`).
pub(crate) const COBSQL_LATE: &str = "not supported: PREPROCESS(cobsql) in a copybook, after $IF or >>, after the first line of the program, or with its $ elsewhere than in column 7, as COBSQL is set by a $SET on the first line of the program, with its $ in column 7 (HHBUCHCOMP08), or outside it, where Pro*COBOL is chosen before the source is read (vpw1742952351254, qfm1742952511753)";

/// PREPROCESS(cobsql) where Pro*COBOL was not chosen: COBSQL runs Pro*COBOL (qfm1742952511753), and its SQL cannot be
/// read as that of another precompiler.
pub(crate) const COBSQL_NOT_CHOSEN: &str = "not supported: PREPROCESS(cobsql) where the SQL is not read for Pro*COBOL, as COBSQL runs the precompiler of Oracle (qfm1742952511753) and Pro*COBOL was not chosen for this source before it was parsed (--sql oracle, or the look at the directives outside it and at its start)";

/// The `$SET` and `$DISPLAY` directives at the start of a source, as [`in_order`] walks it, up to the first text
/// which is not a directive, a COPY statement, or a directive of another kind (`$IF`, `>>`): those which
/// `cobaltite_rules::cobsql::leading_sets` also takes.
/// The `$` must be in column 7 (HHBUCHCOMP08), by `cobaltite_rules::cobsql::dollar_column`, which the look before
/// parsing uses too; `dollar` is a `$` before the node of its directive.
fn leading_sets(node: &Rc<Tree>, stopped: &mut bool, dollar: &mut Option<TokenRef>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        if *stopped {
            return;
        }
        if c.is_node_named("directive") {
            let sign = c.tokens_after_preprocessing().into_iter().find(|t| t.text() == "$").or_else(|| dollar.take());
            let in_place = sign.is_some_and(|t| usize::try_from(t.start().column()).ok() == Some(cobaltite_rules::cobsql::dollar_column(layout_of_token(&t))));
            match c.descendant(&["mf", "set"]).or_else(|| c.descendant(&["mf", "display"])) {
                Some(_) if in_place => out.push(c),
                _ => *stopped = true,
            }
        } else if c.is_node_named("copyStatement") {
            *stopped = true;
        } else if c.is_node() {
            leading_sets(&c, stopped, dollar, out);
        } else if c.is_token() && c.text().trim() == "$" {
            *dollar = c.token().cloned();
        } else if c.is_token() && !c.is_water() && !c.text().trim().is_empty() {
            // The `$` of a line of directives can be a token before its node, in the compilation group, and so can
            // the indicator of a comment line.
            use cobaltite_core::data::Tag;
            let aside = [Tag::COMMENT, Tag::INDICATOR_AREA, Tag::SEQUENCE_NUMBER_AREA, Tag::IDENTIFICATION_AREA, Tag::COMPILER_DIRECTIVE, Tag::SKIPPED];
            if !c.token().is_some_and(|t| aside.iter().any(|a| t.has_tag(*a))) {
                *stopped = true;
            }
        }
    }
}

/// The directives and options which tell how a source is read, without hyphens: one which is refused leaves the text as it was. Those for the
/// preprocessors, the format, the characters, the reserved words and the copybooks.
const OF_READING: [&str; 21] = [
    "PREPROCESS", "P", "SOURCEFORMAT", "SRCFORMAT", "SOURCEENCODING", "DIALECT", "WORD", "WD", "EXIT", "EX", "BASIS", "LIBRARIAN", "PANVALET", "COPYPATH", "FOLDCOPYNAME", "CURRENCYSIGN", "CURRENCY",
    "CURR", "USE", "DIRECTIVES", "DIR",
];

/// Whether what is refused with these words ([`OptionsSoFar::refused`]) is a directive of [`OF_READING`], or a file or line of directives which
/// was not read, so that it can have one.
pub(crate) fn is_of_reading(why: &str) -> bool {
    let named = ["not supported: the option ", "not supported: the directive "].iter().find_map(|start| why.strip_prefix(start));
    let name = |rest: &str| rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').filter(|c| *c != '-').collect::<String>().to_uppercase();
    named.is_some_and(|rest| OF_READING.contains(&&*name(rest))) || why.contains("the file of directives ") || why.starts_with("not understood as options: ")
}

/// [MF] The statements of a program, and of those in it, compiled with SPZERO, by the address of their node: SPZERO is
/// "$SET: Any" with Phase Both, so it counts for the code of each statement after the `$SET` which sets it, up to one
/// which sets it off (HRCDRHCDIR64; the legend of cyadir of Object COBOL 4.1). `on`: before the program; `changes`: the
/// directives in it after which it is on or off, in their order.
pub(crate) fn statements_with_spaces_zero(unit: &Rc<Tree>, on: bool, changes: &[(Rc<Tree>, bool)]) -> HashSet<usize> {
    statements_where(unit, on, changes, &|n| n.ends_with("Statement"))
}

/// [MF] The statements and data description entries of a program, and of those in it, compiled with the other setting of
/// DBSPACE than the program has (`Settings::dbcs_space`), by the address of their node: where the page of DBSPACE has
/// "$SET: 任意" (HRCDRHCDIR2J of 2.1 to 2.3; cyadir of Object COBOL 4.1, Server Express 2.2 SP1 and 4.0 SP2), a directive
/// in a later $SET counts for what is compiled after that $SET (HHBUCHCOMP08 of Enterprise Developer 2.3), up to one which
/// sets it back. `on`: DBSPACE before the program; `changes`: the directives in it after which it is on or off.
pub(crate) fn turned_dbcs_space(unit: &Rc<Tree>, on: bool, changes: &[(Rc<Tree>, bool)]) -> HashSet<usize> {
    let turned: Vec<(Rc<Tree>, bool)> = changes.iter().map(|(d, now)| (d.clone(), *now != on)).collect();
    statements_where(unit, false, &turned, &|n| n.ends_with("Statement") || n == "dataDescriptionEntry")
}

/// [MF] The level 78 entries of a program, and of those in it, whose operators have the order of arithmetic expressions, by the
/// address of their node: LEVEL78-PREC is "$SET: Any" (chq1747658133654 of Visual COBOL 11.0), and a directive in a later $SET counts
/// for what is compiled after that $SET (HHBUCHCOMP08 of Enterprise Developer 2.3). `on`: before the program; `changes`: the
/// directives in it after which it is on or off.
pub(crate) fn constants_in_normal_order(unit: &Rc<Tree>, on: bool, changes: &[(Rc<Tree>, bool)]) -> HashSet<usize> {
    statements_where(unit, on, changes, &|n| n == "constantEntry")
}

/// The directives in a program which are before the first statement of its PROCEDURE DIVISION, by the address of their node.
fn before_statements(unit: &Rc<Tree>) -> HashSet<usize> {
    /// Whether the text of a statement was met. A directive can be in the node of the statement after it.
    fn walk(node: &Rc<Tree>, is_in_division: bool, is_in_statement: bool, out: &mut HashSet<usize>) -> bool {
        node.children().iter().any(|c| {
            if c.is_node_named("directive") {
                out.insert(Rc::as_ptr(c) as usize);
                return false;
            }
            if !c.is_node() {
                return is_in_statement && c.is_token() && !c.is_water() && !c.text().trim().is_empty();
            }
            let name = c.name().unwrap_or_default();
            let is_in_division = is_in_division || name.starts_with("procedureDivision");
            walk(c, is_in_division, is_in_statement || is_in_division && name.ends_with("Statement"), out)
        })
    }
    let mut out = HashSet::new();
    walk(unit, false, false, &mut out);
    out
}

/// [MF] The settings with which the statements and descriptions of data in a program, and in those in it, are compiled, by the
/// address of their node: those after the first of `changes`, the directives in the program with the settings after them, in
/// their order. A SELECT is not among them, see [`crate::Program::settings_of_select`].
pub(crate) fn settings_by_place(unit: &Rc<Tree>, changes: &[(Rc<Tree>, Arc<Settings>)]) -> HashMap<usize, Arc<Settings>> {
    let counts = |n: &str| {
        n.ends_with("Statement") && n != "selectStatement"
            || n.ends_with("DescriptionEntry")
            // WHEN of SEARCH with NEXT SENTENCE, for OLDNEXTSENTENCE, the names of paragraphs and sections, for AREACHECK, and the header, for DEFAULTCALLS.
            || matches!(n, "when" | "constantEntry" | "header" | "section" | "paragraph" | "sentence" | "sectionName" | "paragraphName")
    };
    values_by_place(unit, None, changes, &counts)
}

/// The nodes with a name which `counts`, as statements, after which a setting is on, by the address of their
/// node. `on`: before the unit; `changes`: the directives in it after which it is on or off, in their order.
fn statements_where(unit: &Rc<Tree>, on: bool, changes: &[(Rc<Tree>, bool)], counts: &dyn Fn(&str) -> bool) -> HashSet<usize> {
    if !on && changes.is_empty() {
        return HashSet::new();
    }
    values_by_place(unit, Some(on), changes, counts).into_iter().filter(|(_, on)| *on).map(|(node, _)| node).collect()
}

/// What holds at each node with a name which `counts`, as statements, by the address of the node. `first`: before the unit;
/// `None`: the nodes before the first change are left out. `changes`: the directives in it with what holds after them, in their
/// order.
fn values_by_place<T: Clone>(unit: &Rc<Tree>, first: Option<T>, changes: &[(Rc<Tree>, T)], counts: &dyn Fn(&str) -> bool) -> HashMap<usize, T> {
    fn walk<T: Clone>(node: &Rc<Tree>, now: &mut Option<T>, changes: &[(Rc<Tree>, T)], counts: &dyn Fn(&str) -> bool, out: &mut HashMap<usize, T>) {
        for c in node.children() {
            if let Some((_, after)) = changes.iter().find(|(d, _)| Rc::ptr_eq(d, &c)) {
                *now = Some(after.clone());
                continue;
            }
            if !c.is_node() {
                continue;
            }
            // A directive line can be the first child of the statement after it; it counts before the statement.
            if c.name().is_some_and(counts) {
                leading(&c, now, changes);
                out.extend(now.clone().map(|now| (Rc::as_ptr(&c) as usize, now)));
            }
            walk(&c, now, changes, counts, out);
        }
    }
    /// The directives among `changes` before the first text of `node` which is not a directive or a comment.
    fn leading<T: Clone>(node: &Rc<Tree>, now: &mut Option<T>, changes: &[(Rc<Tree>, T)]) -> bool {
        for c in node.children() {
            if let Some((_, after)) = changes.iter().find(|(d, _)| Rc::ptr_eq(d, &c)) {
                *now = Some(after.clone());
            } else if (c.is_node() && !c.is_node_named("directive") && !leading(&c, now, changes)) || (c.is_token() && !c.is_water() && !c.text().trim().is_empty()) {
                return false;
            }
        }
        true
    }
    let mut out = HashMap::new();
    if first.is_some() || !changes.is_empty() {
        walk(unit, &mut first.clone(), changes, counts, &mut out);
    }
    out
}

/// [MF] The b"" literals of a program, and of those in it, which are booleans and not numbers, by the address of their node:
/// those after BINLIT"BOOLEAN", or from an item of PICTURE 1 on, which sets it "at that point", up to a BINLIT"NUMERIC"
/// (GUID-9B910ADC). The point is the data item, so the whole entry counts, also a VALUE before the PICTURE. `on`: BINLIT
/// before the program; `changes`: the directives in it which give it. Whether what a PICTURE 1 sets still counts in the next
/// program of the source is not told: there the literals are numbers again, which are refused.
pub(crate) fn boolean_literals(unit: &Rc<Tree>, on: bool, changes: &[(Rc<Tree>, bool)]) -> HashSet<usize> {
    // No other picture starts with 1.
    let is_of_bits = |picture: &Rc<Tree>| picture.child_named("pictureString").is_some_and(|p| p.all_text().trim_start().starts_with('1'));
    fn walk(node: &Rc<Tree>, on: &mut bool, changes: &[(Rc<Tree>, bool)], is_of_bits: &dyn Fn(&Rc<Tree>) -> bool, out: &mut HashSet<usize>) {
        let mut starts_item = node.child_named("pictureClause").is_some_and(|p| is_of_bits(&p));
        for c in node.children() {
            // A directive line can be the first child of the entry after it, or be in that: it counts before the entry.
            let is_first = starts_item && c.is_node() && !c.is_node_named("directive");
            if is_first {
                (*on, starts_item) = (true, false);
            }
            if let Some((_, now)) = changes.iter().find(|(d, _)| Rc::ptr_eq(d, &c)) {
                *on = *now;
            } else if c.is_node_named("pictureClause") {
                *on |= is_of_bits(&c);
            } else if c.is_node_named("booleanLiteral") {
                out.extend(on.then(|| Rc::as_ptr(&c) as usize));
            } else if c.is_node() {
                walk(&c, on, changes, is_of_bits, out);
            }
            *on |= is_first;
        }
    }
    let mut out = HashSet::new();
    walk(unit, &mut { on }, changes, &is_of_bits, &mut out);
    out
}

/// The directives in a program, and whether something of it is before them. And the names in
/// ASSIGN clauses, and their `diskClause` with the names in it, as ASSIGN TO PRINTER has it with or without one, and the
/// `selectClause` of each SELECT, each with the number of directives before it.
fn in_order(node: &Rc<Tree>, is_inside: &mut bool, out: &mut Vec<(Rc<Tree>, bool)>, names: &mut Vec<(Rc<Tree>, usize)>) {
    for c in node.children() {
        if c.is_node_named("directive") {
            out.push((c, *is_inside));
        } else if matches!(c.name(), Some("name" | "diskClause")) && node.is_node_named("assignToClause") || c.is_node_named("dataName") && node.is_node_named("diskClause") {
            names.push((c.clone(), out.len()));
            in_order(&c, is_inside, out, names);
        } else if c.is_node_named("selectClause") {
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

/// The layout of the lines of a token, for `cobaltite_rules::cobsql`.
fn layout_of_token(t: &TokenRef) -> cobaltite_rules::cobsql::Layout {
    use cobaltite_core::data::Tag;
    use cobaltite_rules::cobsql::Layout;
    if t.has_tag(Tag::FREE) {
        Layout::Free
    } else if t.has_tag(Tag::VARIABLE) {
        Layout::Variable
    } else {
        Layout::Fixed
    }
}

/// The marks of a CBL or PROCESS line with DEFINE or NODEFINE which the preprocessing of cobaltite-cobol counted or
/// ignored (`conditional_compilation::PROCESS_DEFINES_COUNTED` and `_IGNORED` there, which this crate does not depend
/// on; the test `process_define_marks_are_those_of_the_preprocessing` keeps them equal).
const PROCESS_DEFINES_COUNTED: &str = "processDefinesCounted";
const PROCESS_DEFINES_IGNORED: &str = "processDefinesIgnored";

/// The layout in which a source begins.
fn layout_of(source: &Rc<Tree>) -> cobaltite_rules::cobsql::Layout {
    source.tokens_after_preprocessing().first().map_or(cobaltite_rules::cobsql::Layout::Fixed, layout_of_token)
}

/// [MF] Whether the source, or the directives from outside it, give SOURCEFORMAT"TERMINAL", whose lines end at a CR or a
/// new-line (GUID-69AC447D), so that how they end is settled and is no point USR001 (T0411); the format itself is
/// refused (HRCDRHCDIR63, see `cobaltite_rules::options::names_terminal_format`).
pub fn names_terminal_format(source: &Rc<Tree>, outside: &Directives) -> bool {
    let names = cobaltite_rules::options::names_terminal_format;
    let mut directives = Vec::new();
    in_order(source, &mut false, &mut directives, &mut Vec::new());
    outside.outside.iter().any(|t| names(t)) || directives.iter().filter_map(|(d, _)| line(d)).any(|l| matches!(l, Line::Set(t) if names(&t)))
}

/// [MF] Whether the source, or the directives from outside it, give REPOSITORY, which writes and reads the files of an external
/// repository (HRCDRHCDIR5N).
pub(crate) fn names_repository(source: &Rc<Tree>, outside: &Directives) -> bool {
    let names = cobaltite_rules::options::names_repository;
    let mut directives = Vec::new();
    in_order(source, &mut false, &mut directives, &mut Vec::new());
    outside.outside.iter().any(|t| names(t)) || directives.iter().filter_map(|(d, _)| line(d)).any(|l| matches!(l, Line::Set(t) if names(&t)))
}

#[cfg(test)]
mod marks {
    #[test]
    fn process_define_marks_are_those_of_the_preprocessing() {
        use cobaltite_cobol::sources::conditional_compilation as preprocessing;
        assert_eq!(super::PROCESS_DEFINES_COUNTED, preprocessing::PROCESS_DEFINES_COUNTED);
        assert_eq!(super::PROCESS_DEFINES_IGNORED, preprocessing::PROCESS_DEFINES_IGNORED);
    }
}

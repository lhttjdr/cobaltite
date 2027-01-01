//! Sections and paragraphs, which become methods.
//!
//! A *unit* is a paragraph, or the sentences before the first paragraph of a
//! section or of the program. Where control only falls from one unit to the
//! next, and a PERFORM comes back from the last one, calls of methods do the
//! same. A GO TO the next unit is a `return`, and one to the start of its own
//! unit a loop. Only if there are other jumps in a range which is performed is
//! that done by the method `perform`, which follows them.

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::PerformsLeft;
use cobaltite_runtime::files::OpenMode;
use cobaltite_semantics::Definition;

use crate::comments::javadoc;
use crate::names::{camel, constant, Scope};
use crate::statements::Method;
use crate::syntax::{all_named, body, error, nodes, position, statements, unsupported, upper, Result};
use crate::{key, Translator};

/// How many items for the description of the input one method makes (see `parameter_item_methods`): an item with many
/// groups and tables takes a few hundred bytes of code, and a method of Java can have 64 KB.
const ITEMS_IN_A_METHOD: usize = 100;

pub(crate) struct Unit {
    /// `None` for the statements before any section or paragraph.
    pub procedure: Option<usize>,
    pub node: Rc<Tree>,
    pub sentences: Vec<Rc<Tree>>,
    /// Its statements in each of its sentences: [MF] an ENTRY statement ends a unit, and the next
    /// one starts after it, also in the same sentence.
    pub parts: Vec<(Rc<Tree>, std::ops::Range<usize>)>,
    /// [MF] The entry point which starts it, as in `entries` of the program.
    pub entry: Option<usize>,
    /// The empty paragraph without a name after the last one of a section, to which its EXIT SECTION goes (HRLHLHPDF907): only the
    /// section ends there, and not its last paragraph.
    pub is_section_end: bool,
    /// The names of its method, and of its constant if jumps are followed.
    pub method: String,
    pub constant: String,
    /// It does nothing.
    pub is_empty: bool,
    /// It has a GO TO for which its method tells where to go on.
    pub jumps: bool,
    /// Control can come to its end.
    pub completes: bool,
    /// It has a jump to its end.
    pub returns: bool,
    /// The last one which the program executes, and only there: to stop is to
    /// return.
    pub is_last: bool,
}

/// What a GO TO means for its unit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Jump {
    Restart,
    Return,
    To(usize),
}

impl Translator<'_> {
    pub fn find_units(&mut self) {
        let division = self.program.named(&["procedureDivision"]).into_iter().next();
        // [MF] An ABSTRACT method (HRLHLHPDFX06) and a program (HRLHLHPDF601) can be without one: it does nothing, and is one empty unit.
        let can_be_without = matches!(self.ir.unit, cobaltite_ir::Unit::Method(_) | cobaltite_ir::Unit::Program);
        let Some(division) = division.or_else(|| can_be_without.then(|| self.program.node.clone())) else { return };
        ["main", "run", "start", "perform", "execute", "enterAt", crate::files::READ_HANDLER_FILE].iter().for_each(|m| self.fields.methods.reserve(m));
        if self.files_of(self.id) {
            self.fields.methods.reserve("closeFiles");
        }
        self.check_positions(&division);
        self.find_entry_statements(&division);
        self.add_unit(None, &division);
        // After all others: control does not come to them from those.
        self.first_declarative = self.units.len();
        for d in division.child_named("declaratives").iter().flat_map(|d| d.children_named("declarativeSection")) {
            // USE FOR DEBUGGING is only for the switch for debugging, which Java does not have.
            if is_for_debugging(&d) {
                self.note("USE FOR DEBUGGING is left out: Java executes the program as `cobaltite run` does without --debugging".into());
                continue;
            }
            let id = self.program.procedures.iter().position(|p| Rc::ptr_eq(&p.node, &d));
            self.add_unit(id, &d);
        }
        // ALTER: a field for each paragraph whose GO TO it changes.
        let mut altered: Vec<usize> = self.alterations().into_iter().map(|(p, _)| p).collect();
        altered.sort_unstable();
        altered.dedup();
        for p in altered {
            let name = self.fields.top.add(&camel(&format!("{}-GOES-TO", self.program.procedures[p].name)));
            self.altered.insert(p, name);
        }
        if self.altered.keys().any(|&p| self.segment_of(p).is_some()) {
            self.segment_field = Some(self.fields.top.add("segment"));
        }
        if self.ir.buckets.is_some() {
            self.performs = Some(self.fields.top.add("performs"));
        }
        if self.can_miss() {
            self.arguments_given = Some(self.fields.top.add("argumentsGiven"));
        }
        for &n in &self.world.carried[self.id] {
            let name = self.fields.top.add(&camel(&format!("BEHIND-{}", self.ir.parameters[n])));
            self.behind.insert(n, name);
        }
        let mut names = Scope::default();
        for i in 0..self.units.len() {
            let name = match (self.units[i].entry, self.units[i].procedure) {
                (Some(k), _) => format!("ENTRY-{}", self.ir.entries[k].name),
                (None, Some(p)) => self.program.procedures[p].name.clone(),
                (None, None) => "START".into(),
            };
            let has_paragraphs = self.units[i].node.has_child("paragraph");
            let name = if self.units[i].is_section_end { name + "-END" } else { name };
            let method = if self.units[i].is_section_end {
                name.clone()
            } else if self.units[i].entry.is_none() && self.units[i].procedure.is_some() && has_paragraphs { name.clone() + "-START" } else { name.clone() };
            // Nothing calls that of the end of a section.
            self.units[i].method = if i == 0 { "start".into() } else if self.units[i].is_section_end { method } else { self.fields.methods.add(&camel(&method)) };
            self.units[i].constant = names.add(&constant(&name));
        }
        // Those in sections for debugging, which are left out, are never executed.
        let debugging: Vec<Rc<Tree>> = division.child_named("declaratives").iter().flat_map(|d| d.children_named("declarativeSection")).filter(is_for_debugging).flat_map(|d| performing(&d)).collect();
        for s in performing(&division).into_iter().filter(|s| !debugging.iter().any(|d| Rc::ptr_eq(d, s))) {
            match self.performed_by(&s) {
                Ok(range) => self.performed.extend(range),
                Err(e) => self.fail(e),
            }
        }
        // WHENEVER ... DO PERFORM performs after a SQL statement, without a PERFORM statement: a block of its own, where that
        // of GO TO is the first one of a paragraph (`exec_sql`; Pro*COBOL Programmer's Guide 10.2, 8-12).
        let ir = self.ir;
        for b in &ir.blocks {
            let cobaltite_ir::End::Branch { condition: cobaltite_ir::Condition::Sql(_), yes, .. } = &b.end else { continue };
            if let cobaltite_ir::End::Perform { last, .. } = &ir.blocks[*yes].end {
                if !ir.procedure_starts.contains(yes) && *last < self.program.procedures.len() {
                    self.performed.insert(self.span(*last));
                }
            }
        }
        // Parameterized sections are performed also as functions, without a PERFORM statement.
        for i in (0..self.program.procedures.len()).filter(|&i| self.program.procedures[i].is_parameterized) {
            self.performed.insert(self.span(i));
        }
        // Those for files are performed after errors.
        let mut sections: Vec<usize> = self.own_declaratives().into_iter().map(|d| d.last).collect();
        sections.sort_unstable();
        sections.dedup();
        // Those with USE BEFORE REPORTING are performed before a group is printed.
        for section in self.reporting_sections() {
            self.performed.insert(self.span(section));
        }
        for section in sections {
            self.performed.insert(self.span(section));
            let name = self.fields.top.add(&camel(&format!("{}-USE", self.program.procedures[section].name)));
            self.declaratives.insert(section, name);
        }
        for i in 0..self.units.len() {
            let flow = self.unit_statements(i).iter().fold(Flow::default(), |f, s| f.then(self.flow(i, s)));
            (self.units[i].completes, self.units[i].jumps) = (!flow.stops || flow.returns, flow.jumps);
            self.units[i].returns = flow.returns;
        }
        self.find_ranges();
    }

    /// What a statement means is found by its position, with the statements which copied it in.
    fn check_positions(&mut self, division: &Rc<Tree>) {
        let mut seen = HashSet::new();
        for s in all_named(division, &["statement"]) {
            if !seen.insert(key(&position(&s))) {
                let text = "not supported in Java: two statements at the same place of the source, brought in by the same COPY statements";
                return self.fail(error::<()>(&s, text).unwrap_err());
            }
        }
    }

    /// [MF] The ENTRY statements of Micro Focus, in the order of `entries` of the program, which is
    /// that of the source. In JVM COBOL one cannot be in a block of statements in another statement,
    /// such as an IF statement without its end (HRLHLHPDF902 of Visual COBOL 11.0).
    fn find_entry_statements(&mut self, division: &Rc<Tree>) {
        if self.ir.entries.is_empty() {
            return;
        }
        let all = all_named(division, &["entryStatement"]);
        if all.len() != self.ir.entries.len() {
            return self.fail(error::<()>(division, "not supported in Java: these ENTRY statements").unwrap_err());
        }
        let is_in_sentence = |s: &Rc<Tree>| s.parent().and_then(|p| p.parent()).is_some_and(|p| p.is_node_named("sentence"));
        for s in all.iter().filter(|s| !is_in_sentence(s)) {
            let text = "not supported in Java: ENTRY in a block of statements in another statement, which JVM COBOL does not allow (HRLHLHPDF902)";
            self.fail(error::<()>(s, text).unwrap_err());
        }
        self.entry_statements = all;
    }

    fn add_unit(&mut self, procedure: Option<usize>, node: &Rc<Tree>) {
        let sentences = node.children_named("sentence");
        // [MF] Each ENTRY statement ends a unit, and another starts after it.
        let mut parts = Vec::new();
        let mut entry = None;
        for s in &sentences {
            let all = statements(s);
            let mut from = 0;
            for (i, e) in all.iter().enumerate() {
                let Some(k) = self.entry_statements.iter().position(|x| Rc::ptr_eq(x, e)) else { continue };
                parts.push((s.clone(), from..i));
                self.push_unit(procedure, node, std::mem::take(&mut parts), entry);
                entry = Some(k);
                from = i + 1;
            }
            parts.push((s.clone(), from..all.len()));
        }
        self.push_unit(procedure, node, parts, entry);
        let first = self.units.len();
        for c in nodes(node).iter().filter(|c| c.is_node_named("paragraph") || c.is_node_named("section")) {
            let id = self.program.procedures.iter().position(|p| Rc::ptr_eq(&p.node, c));
            self.add_unit(id, c);
        }
        let is_section = procedure.is_some_and(|p| self.program.procedures[p].is_section);
        // Without paragraphs the end of its statements is that of the section.
        // Where the end of any PERFORM comes back, EXIT SECTION goes through the end of the last paragraph: `leaves_through`.
        if is_section && !self.any_end_comes_back() && self.units.len() > first && all_named(node, &["exitStatement"]).iter().any(|s| upper(s) == "EXIT SECTION") {
            self.push_unit(procedure, node, Vec::new(), None);
            self.units.last_mut().expect("the one just added").is_section_end = true;
        }
    }

    fn push_unit(&mut self, procedure: Option<usize>, node: &Rc<Tree>, parts: Vec<(Rc<Tree>, std::ops::Range<usize>)>, entry: Option<usize>) {
        let parts: Vec<_> = parts.into_iter().filter(|(_, r)| !r.is_empty()).collect();
        let does_nothing = |s: &Rc<Tree>| s.is_node_named("useStatement") || matches!(upper(s).as_str(), "EXIT" | "CONTINUE");
        let mut sentences: Vec<Rc<Tree>> = Vec::new();
        for (s, _) in &parts {
            if !sentences.last().is_some_and(|l| Rc::ptr_eq(l, s)) {
                sentences.push(s.clone());
            }
        }
        let unit = Unit {
            procedure,
            node: node.clone(),
            // Where an entry point starts control does not go on from the unit before.
            is_empty: entry.is_none() && parts.iter().flat_map(|(s, r)| statements(s)[r.clone()].to_vec()).all(|s| does_nothing(&s)),
            sentences,
            parts,
            entry,
            is_section_end: false,
            method: String::new(),
            constant: String::new(),
            jumps: false,
            completes: true,
            returns: false,
            is_last: false,
        };
        self.units.push(unit);
    }

    /// The statements of a unit, in each of its sentences.
    pub(crate) fn unit_statements(&self, unit: usize) -> Vec<Vec<Rc<Tree>>> {
        self.units[unit].parts.iter().map(|(s, r)| statements(s)[r.clone()].to_vec()).collect()
    }

    /// The first and last unit of a section or paragraph.
    pub(crate) fn span(&self, procedure: usize) -> (usize, usize) {
        let first = self.units.iter().position(|u| u.procedure == Some(procedure)).expect("a unit for each procedure");
        // [MF] Also those which an ENTRY statement in it starts.
        let is_in = |u: &Unit| (u.entry.is_some() || u.is_section_end) && u.procedure == Some(procedure) || u.procedure.is_some_and(|p| self.program.procedures[p].section == Some(procedure));
        (first, first + self.units[first + 1..].iter().take_while(|u| is_in(u)).count())
    }

    fn procedure(&self, name: &Rc<Tree>) -> Result<usize> {
        let found = name.child_named("name").and_then(|n| self.definition(&n));
        match found {
            Some(Definition::Procedure(p)) => Ok(p),
            _ => unsupported(name),
        }
    }

    /// The units a PERFORM goes through; `None` if it has its statements in
    /// itself.
    pub fn performed_by(&self, s: &Rc<Tree>) -> Result<Option<(usize, usize)>> {
        let names = s.children_named("procedureName");
        let (Some(first), Some(last)) = (names.first(), names.last()) else { return Ok(None) };
        Ok(Some((self.span(self.procedure(first)?).0, self.span(self.procedure(last)?).1)))
    }

    /// The procedure at whose end it comes back; `None` as for [`Translator::performed_by`].
    pub(crate) fn last_performed(&self, s: &Rc<Tree>) -> Result<Option<usize>> {
        s.children_named("procedureName").last().map(|n| self.procedure(n)).transpose()
    }

    /// The call for the PERFORM statement, or the phrase of SORT or MERGE, `s`, which goes through these units.
    pub(crate) fn call_of(&mut self, s: &Rc<Tree>, range: (usize, usize)) -> Result<Option<String>> {
        let Some(last) = self.last_performed(s)? else { return unsupported(s) };
        Ok(self.call_by(s, 0, range, last))
    }

    /// The same for what `s` performs up to the end of the procedure `last`; `n` tells apart the PERFORMs of one statement.
    /// [MF] With a PERFORM-TYPE other than "MF" also an empty procedure is performed: another PERFORM can come back at its end.
    pub(crate) fn call_by(&mut self, s: &Rc<Tree>, n: usize, range: (usize, usize), last: usize) -> Option<String> {
        let Some(performs) = self.performs.clone() else { return self.call(range, last) };
        let at = (key(&position(s)), n);
        let by = self.performs_by.iter().position(|p| *p == at).unwrap_or_else(|| {
            self.performs_by.push(at);
            self.performs_by.len() - 1
        });
        Some(self.coming_back(format!("perform(Paragraph.{}, {performs}.start({by}, {last}));", self.units[range.0].constant)))
    }

    /// The procedures which end with a unit, a paragraph before its section.
    fn ending_with(&self, unit: usize) -> Vec<usize> {
        let mut out: Vec<usize> = (0..self.program.procedures.len())
            .filter(|&p| self.units.iter().any(|u| u.procedure == Some(p)) && self.span(p).1 == unit)
            .collect();
        out.sort_by_key(|&p| self.program.procedures[p].is_section);
        out
    }

    /// Whether some PERFORM comes back from the end of one of these units.
    pub(crate) fn comes_back(&self, mut units: std::ops::Range<usize>) -> bool {
        units.any(|u| self.performed.iter().any(|r| r.1 == u))
    }

    /// The paragraphs which ALTER changes, and the units to which it sends them.
    fn alterations(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for s in self.units.iter().flat_map(|u| &u.sentences).flat_map(|s| all_named(s, &["alterStatement"])) {
            for a in nodes(&s) {
                if let [from, to] = a.children_named("procedureName").as_slice() {
                    if let (Ok(p), Ok(t)) = (self.procedure(from), self.procedure(to)) {
                        out.push((p, self.span(t).0));
                    }
                }
            }
        }
        out
    }

    /// The number of the independent segment which a procedure is in, if control which comes
    /// into it from elsewhere renews it, as in the interpreter.
    fn segment_of(&self, procedure: usize) -> Option<u8> {
        let section = self.program.procedures[procedure].section.unwrap_or(procedure);
        let number = self.program.procedures[section].node.child_named("segmentNumber")?;
        upper(&number).parse().ok().filter(|n| *n >= 50 && self.ir.rules.renews_segments)
    }

    /// ALTER: from now on the GO TO of the paragraph goes elsewhere.
    pub(crate) fn alter(&mut self, s: &Rc<Tree>) -> Result<()> {
        for a in nodes(s) {
            let names = a.children_named("procedureName");
            let [from, to] = names.as_slice() else { return unsupported(s) };
            let Some(field) = self.altered.get(&self.procedure(from)?).cloned() else { return unsupported(s) };
            let to = self.span(self.procedure(to)?).0;
            self.method.line(format!("{field} = Paragraph.{};", self.units[to].constant));
        }
        Ok(())
    }

    pub fn jump(&self, from: usize, name: &Rc<Tree>) -> Result<Jump> {
        Ok(self.jump_to_unit(from, self.span(self.procedure(name)?).0))
    }

    /// What EXIT SECTION means for its unit: it goes behind the last paragraph of the section, before what brings back a PERFORM
    /// of the section (HRLHLHPDF907).
    pub fn jump_to_section_end(&self, from: usize) -> Jump {
        let section = self.units[from].procedure.map(|p| self.program.procedures[p].section.unwrap_or(p));
        let end = self.units.iter().position(|u| u.is_section_end && u.procedure == section);
        end.map_or(Jump::Return, |to| self.jump_to_unit(from, to))
    }

    fn jump_to_unit(&self, from: usize, to: usize) -> Jump {
        let is_next = to > from && self.units[from + 1..to].iter().all(|u| u.is_empty);
        if to == from {
            Jump::Restart
        } else if is_next && !self.comes_back(from..to) {
            Jump::Return
        } else {
            Jump::To(to)
        }
    }

    /// Whether EXIT SECTION in a unit is the same as a return.
    pub(crate) fn ends_section(&self, unit: usize) -> bool {
        let Some(p) = self.units[unit].procedure else { return false };
        let last = self.span(self.program.procedures[p].section.unwrap_or(p)).1;
        self.units[unit + 1..=last].iter().all(|u| u.is_empty) && !self.comes_back(unit..last)
    }

    /// EXIT SECTION, where the end of any active PERFORM comes back: that of the last paragraph, which it does not come to, is
    /// another place than that of the section. The field to which that is told, if a PERFORM can end with that paragraph.
    pub(crate) fn leaves_paragraph(&self, unit: usize) -> Option<String> {
        let performs = self.any_end.as_ref()?;
        let p = self.units[unit].procedure?;
        // A section without paragraphs has only its own end.
        self.program.procedures[p].section?;
        (unit == self.end_of_section(unit)? || self.leaves_through(unit).is_some()).then(|| performs.clone())
    }

    /// The same before a last paragraph with nothing in it, with which a PERFORM ends: control goes to that paragraph, and
    /// not to its end but to that of the section.
    pub(crate) fn leaves_through(&self, unit: usize) -> Option<usize> {
        if !self.any_end_comes_back() || !self.ends_section(unit) {
            return None;
        }
        let last = self.end_of_section(unit).filter(|l| *l != unit)?;
        self.performed_ends().iter().any(|e| Some(e.1) == self.units[last].procedure).then_some(last)
    }

    /// Whether the end of any active PERFORM comes back, not only that of the innermost.
    pub(crate) fn any_end_comes_back(&self) -> bool {
        self.ir.rules.performs_left == PerformsLeft::AnyEndComesBack
    }

    /// The last unit of the section which a unit is in.
    fn end_of_section(&self, unit: usize) -> Option<usize> {
        let p = self.units[unit].procedure?;
        Some(self.span(self.program.procedures[p].section.unwrap_or(p)).1)
    }

    /// The units of each range which is performed, with the procedure at whose end it comes back.
    fn performed_ends(&self) -> BTreeSet<((usize, usize), usize)> {
        let mut out = BTreeSet::new();
        for s in self.units.iter().flat_map(|u| &u.sentences).flat_map(performing) {
            // What is wrong with one is told where it is translated.
            if let (Ok(Some(range)), Ok(Some(last))) = (self.performed_by(&s), self.last_performed(&s)) {
                out.insert((range, last));
            }
        }
        // Those without a statement: for files, WHENEVER and reports.
        let of_sql = self.ir.blocks.iter().filter_map(|b| match b.end {
            cobaltite_ir::End::Perform { last, .. } if last < self.program.procedures.len() => Some(last),
            _ => None,
        });
        let mut others: BTreeSet<usize> = of_sql.filter(|p| !out.iter().any(|e| e.1 == *p)).collect();
        others.extend(self.declaratives.keys());
        others.extend(self.reporting_sections());
        // A section for debugging has no unit.
        others.retain(|&p| self.units.iter().any(|u| u.procedure == Some(p)));
        out.extend(others.into_iter().map(|p| (self.span(p), p)));
        out
    }

    /// Whether the end of the range of a PERFORM can be reached while others are active which were executed after it.
    /// Otherwise calls of methods come back as `any-end-comes-back` has it.
    fn meets_other_ends(&self) -> bool {
        let ends = self.performed_ends();
        let goes_over = |&((first, last), end): &((usize, usize), usize)| {
            last < first || ends.iter().any(|&((_, l), e)| e != end && (first..=last).contains(&l))
        };
        let leaves = |s: &Rc<Tree>| all_named(s, &["exitStatement"]).iter().any(|e| upper(e) == "EXIT SECTION");
        !ends.is_empty() && (self.units.iter().any(|u| u.jumps || u.sentences.iter().any(leaves)) || ends.iter().any(goes_over))
    }

    // -- where control goes --------------------------------------------------

    fn flow(&self, unit: usize, all: &[Rc<Tree>]) -> Flow {
        all.iter().fold(Flow::default(), |f, s| f.then(self.flow_of(unit, s)))
    }

    fn flow_of(&self, unit: usize, s: &Rc<Tree>) -> Flow {
        let of = |phrase: &str| body(s, phrase).map_or(Flow::default(), |b| self.flow(unit, &statements(&b)));
        let stops = Flow { stops: true, ..Flow::default() };
        match s.name().unwrap_or_default() {
            // STOP with a literal goes on after the operator.
            "stopStatement" if self.pauses(s) => Flow::default(),
            "stopStatement" | "gobackStatement" => stops,
            // Also with GIVING or RETURNING (HRLHLHPDF907).
            "exitStatement" if upper(s).starts_with("EXIT PROGRAM") && self.exit_program_leaves(s) => stops,
            "exitStatement" if upper(s).starts_with("EXIT METHOD") => stops,
            "exitStatement" if upper(s) == "EXIT SECTION" && self.any_end_comes_back() => match self.leaves_through(unit) {
                Some(_) => Flow { jumps: true, ..stops },
                None => Flow { returns: true, ..stops },
            },
            "exitStatement" if upper(s) == "EXIT PARAGRAPH" => Flow { returns: true, ..stops },
            "exitStatement" if upper(s) == "EXIT SECTION" => match self.jump_to_section_end(unit) {
                Jump::To(_) => Flow { jumps: true, ..stops },
                _ => Flow { returns: true, ..stops },
            },
            "goToStatement" => {
                // One which ALTER changes goes where the field says.
                let is_altered = self.units[unit].procedure.is_some_and(|p| self.altered.contains_key(&p)) && !s.has_child("dependingOn");
                // Without a name it does nothing until ALTER changes it (HRLHLHPDF909).
                let is_nothing = !s.has_child("dependingOn") && s.children_named("procedureName").is_empty();
                let mut out = Flow { stops: !s.has_child("dependingOn") && !is_nothing, jumps: is_altered, ..Flow::default() };
                for n in s.children_named("procedureName") {
                    match self.jump(unit, &n) {
                        Ok(Jump::Return) => out.returns = true,
                        Ok(Jump::To(t)) if !self.ends_there(t) => out.jumps = true,
                        _ => {}
                    }
                }
                out
            }
            // WHENEVER ... GO TO: a branch to a paragraph, which can go elsewhere as a GO TO does.
            "execSQLStatement" => {
                let mut out = Flow::default();
                for end in self.ends.get(&key(&position(s))).into_iter().flatten() {
                    let cobaltite_ir::End::Branch { condition: cobaltite_ir::Condition::Sql(_), yes, .. } = end else { continue };
                    let Some(p) = self.ir.procedure_starts.iter().position(|&b| b == *yes) else { continue };
                    let to = self.span(p).0;
                    if to == unit {
                        continue;
                    }
                    let is_next = to > unit && self.units[unit + 1..to].iter().all(|u| u.is_empty);
                    if is_next && !self.comes_back(unit..to) {
                        out.returns = true;
                    } else if !self.ends_there(to) {
                        out.jumps = true;
                    }
                }
                out
            }
            "ifStatement" => of("thenBranch").or(of("elseBranch")),
            "evaluateStatement" => {
                let whens = s.children_named("when").into_iter().filter(|w| w.has_child("nestedStatements"));
                let other = s.child_named("whenOther");
                let bodies = whens.chain(other.clone()).filter_map(|w| w.child_named("nestedStatements"));
                let all = bodies.map(|b| self.flow(unit, &statements(&b))).reduce(Flow::or).unwrap_or_default();
                Flow { stops: all.stops && other.is_some(), ..all }
            }
            // It may not be executed, or be left.
            "performStatement" => match s.child_named("nestedStatements") {
                Some(b) => Flow { stops: false, ..self.flow(unit, &statements(&b)) },
                None => Flow::default(),
            },
            // Whatever holds statements: AT END, ON SIZE ERROR, each WHEN of SEARCH and so on. By name one would be forgotten,
            // and with it a jump out of the statements before the first paragraph.
            _ => {
                // What to do without a program is left out where the program is always there.
                let is_needed = |phrase: &Rc<Tree>| !(s.is_node_named("callStatement") && phrase.is_node_named("onException")) || self.can_miss_program(s);
                let own = s.children_named("nestedStatements");
                let bodies = own.into_iter().chain(s.children().into_iter().filter(is_needed).filter_map(|p| p.child_named("nestedStatements")));
                let all = bodies.map(|b| self.flow(unit, &statements(&b))).reduce(Flow::or).unwrap_or_default();
                Flow { stops: false, ..all }
            }
        }
    }

    /// Whether a unit always ends the program, without going anywhere else: to
    /// jump there is the same as to call it.
    pub fn ends_there(&self, unit: usize) -> bool {
        let u = &self.units[unit];
        let last = self.unit_statements(unit).into_iter().flatten().last();
        let has_jumps = !all_named(&u.node, &["goToStatement", "exitStatement"]).is_empty();
        !has_jumps
            && !u.node.has_child("paragraph")
            && last.is_some_and(|s| matches!(s.name(), Some("stopStatement" | "gobackStatement")) && !self.pauses(&s))
    }

    /// The units which the program itself goes through from its start.
    fn main_units(&self) -> Vec<usize> {
        let units = &self.units[..self.first_declarative];
        let end = units.iter().position(|u| !u.completes && !u.jumps).map_or(units.len(), |i| i + 1);
        (0..end).filter(|&i| !self.units[i].is_empty).collect()
    }

    /// Whether `perform` follows the way of the program itself: it has a jump, or [MF] a PERFORM-TYPE other than "MF", with which
    /// a PERFORM can come back at the end of each procedure.
    fn main_follows(&self, main: &[usize]) -> bool {
        main.iter().any(|&i| self.units[i].jumps || i > 0 && self.performs.is_some())
    }

    fn find_ranges(&mut self) {
        if self.any_end_comes_back() && self.meets_other_ends() {
            self.any_end = Some(self.fields.top.add("performs"));
        }
        let main = self.main_units();
        let main_jumps = self.any_end.is_some() || self.main_follows(&main);
        // Also if nothing executes the one with the jump: it is translated too.
        // [MF] An entry point goes on from where it starts as the program does.
        self.follows_jumps = self.any_end.is_some() || self.units.iter().any(|u| u.jumps || u.entry.is_some()) || self.performs.is_some() && self.units.len() > 1;
        // Those of a PERFORM-TYPE other than "MF" go through `perform`.
        let performed = if self.performs.is_some() { BTreeSet::new() } else { self.performed.clone() };
        for &(first, last) in &performed {
            if self.is_range_with_jumps(first, last) {
                self.follows_jumps = true;
                continue;
            }
            let used: Vec<usize> = (first..=last).filter(|&i| !self.units[i].is_empty).collect();
            // Control which comes to where an entry point starts fails there.
            let falls = (first + 1..=last).any(|i| self.falls_into(i).is_some());
            if used.len() > 1 || falls {
                let name_of = |u: &Unit| self.program.procedures[u.procedure.expect("not the start")].name.clone();
                let (from, to) = (&self.units[first], &self.units[last]);
                let is_section = self.span(from.procedure.expect("not the start")) == (first, last);
                let name = if is_section { name_of(from) } else { format!("{}-THRU-{}", name_of(from), name_of(to)) };
                let name = self.fields.methods.add(&camel(&name));
                self.ranges.push((name, (first, last)));
            }
        }
        // Where the program ends, if nothing else goes there.
        if let Some(&last) = main.last().filter(|_| !main_jumps) {
            let is_performed = self.performed.iter().any(|r| r.0 <= last && last <= r.1);
            // Control which jumps to one before it comes to it from there.
            let is_reached = self.jump_targets().into_iter().chain(self.section_ends_reached()).any(|t| t <= last);
            self.units[last].is_last = !is_performed && !is_reached;
        }
        self.units[0].is_last = self.is_start_in_run();
    }

    /// Whether the statements before the first paragraph are in `run` itself.
    /// If they return early, that must not skip what follows them.
    fn is_start_in_run(&self) -> bool {
        !self.units[0].jumps && (!self.units[0].returns || self.main_units().len() == 1)
    }

    /// [MF] Control does not go on into a parameterized section: only PERFORM runs it (HRLHLHPDF601
    /// of Visual COBOL 9.0). The message of the interpreter for the unit where it starts.
    /// [MF] Nor to where an entry point starts: see `micro_focus_entry` of `cobaltite-ir`.
    fn falls_into(&self, unit: usize) -> Option<String> {
        if let Some(k) = self.units[unit].entry {
            return Some(self.ir.entries[k].reached.clone());
        }
        let p = self.units[unit].procedure?;
        let procedure = &self.program.procedures[p];
        (procedure.is_parameterized && self.span(p).0 == unit)
            .then(|| format!("control went on into the parameterized section {}, which only PERFORM can run", procedure.name))
    }

    /// Whether `perform` goes through it.
    pub(crate) fn is_range_with_jumps(&self, first: usize, last: usize) -> bool {
        self.any_end.is_some() || last < first || self.units[first..=last].iter().any(|u| u.jumps)
    }

    /// The ends of sections to which an EXIT SECTION jumps.
    fn section_ends_reached(&self) -> Vec<usize> {
        let exits = |u: &Unit| u.sentences.iter().flat_map(|s| all_named(s, &["exitStatement"])).any(|s| upper(&s) == "EXIT SECTION");
        let found = self.units.iter().enumerate().filter(|(_, u)| exits(u)).map(|(i, _)| self.jump_to_section_end(i));
        found.filter_map(|j| if let Jump::To(t) = j { Some(t) } else { None }).collect()
    }

    fn jump_targets(&self) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for (i, u) in self.units.iter().enumerate() {
            for s in u.sentences.iter().flat_map(|s| all_named(s, &["goToStatement"])) {
                for n in s.children_named("procedureName") {
                    out.extend(match self.jump(i, &n) {
                        Ok(Jump::To(t)) => Some(t),
                        _ => None,
                    });
                }
            }
        }
        out.extend(self.alterations().into_iter().map(|(_, t)| t));
        out
    }

    /// The units which can be executed by the statements in a node, also
    /// indirectly.
    pub fn reached_from(&self, node: &Rc<Tree>, unit: usize) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        let mut stack = vec![(node.clone(), unit)];
        while let Some((node, from)) = stack.pop() {
            let itself = Some(node.clone()).filter(|n| n.is_node_named("performStatement"));
            let jumps = all_named(&node, &["goToStatement", "exitStatement"]);
            for s in itself.into_iter().chain(performing(&node)).chain(jumps) {
                let mut found: Vec<usize> = Vec::new();
                if s.is_node_named("exitStatement") {
                    if let (true, Jump::To(t)) = (upper(&s) == "EXIT SECTION", self.jump_to_section_end(from)) {
                        found.extend(t..self.units.len());
                    }
                }
                if let Ok(Some((first, last))) = self.performed_by(&s) {
                    found.extend(first.min(last)..=last.max(first));
                }
                // Where ALTER can send it.
                if s.is_node_named("goToStatement") && self.units[from].procedure.is_some_and(|p| self.altered.contains_key(&p)) {
                    let p = self.units[from].procedure;
                    for (_, t) in self.alterations().into_iter().filter(|a| Some(a.0) == p) {
                        found.extend(t..self.units.len());
                    }
                }
                for n in s.children_named("procedureName").iter().filter(|_| s.is_node_named("goToStatement")) {
                    match self.jump(from, n) {
                        Ok(Jump::Restart) => found.push(from),
                        // It goes on from there.
                        Ok(Jump::To(t)) => found.extend(t..self.units.len()),
                        _ => {}
                    }
                }
                for u in found {
                    if out.insert(u) {
                        stack.extend(self.units[u].sentences.iter().map(|s| (s.clone(), u)));
                    }
                }
            }
        }
        out
    }

    // -- methods -------------------------------------------------------------

    /// The call for a PERFORM without its other phrases; `None` if what it
    /// performs is empty.
    /// `end` is the procedure at whose end it comes back.
    pub fn call(&self, (first, last): (usize, usize), end: usize) -> Option<String> {
        if self.any_end.is_some() {
            return Some(self.coming_back(format!("perform(Paragraph.{}, {end});", self.units[first].constant)));
        }
        if self.is_range_with_jumps(first, last) {
            let (a, b) = (&self.units[first].constant, &self.units[last].constant);
            return Some(self.coming_back(format!("perform(Paragraph.{a}, Paragraph.{b});")));
        }
        if let Some((name, _)) = self.ranges.iter().find(|r| r.1 == (first, last)) {
            return Some(self.coming_back(format!("{name}();")));
        }
        let only = self.units[first..=last].iter().find(|u| !u.is_empty)?;
        Some(self.coming_back(format!("{}();", only.method)))
    }

    /// The same for one section or paragraph.
    pub(crate) fn call_procedure(&self, procedure: usize) -> Option<String> {
        self.call(self.span(procedure), procedure)
    }

    /// Goes through the paragraphs from this one on, and does not come back at any end.
    fn goes_on_from(&self, unit: usize) -> String {
        let to = &self.units[unit].constant;
        match self.any_end {
            Some(_) => format!("run(Paragraph.{to}, -1);"),
            None => format!("perform(Paragraph.{to}, null);"),
        }
    }

    /// Control which comes back from what was performed is in its segment again, which that
    /// does not renew, as in the interpreter.
    fn coming_back(&self, call: String) -> String {
        match &self.segment_field {
            Some(f) => format!("{{ int segmentBefore = {f}; {call} {f} = segmentBefore; }}"),
            None => call,
        }
    }

    /// The place of a program which comes to the end of its statements, as `End::Leave` of the IR has it: a string constant.
    fn end_of_statements(&self) -> String {
        crate::lines::constant(crate::lines::place(&cobaltite_ir::end_of_statements(&self.program.node), &self.source))
    }

    pub fn procedures(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        // [MF] A class, its factory and its object definition have data and no statements.
        if self.units.is_empty() && !matches!(self.ir.unit, cobaltite_ir::Unit::Program) {
            return out;
        }
        let main = self.main_units();
        let main_jumps = self.any_end.is_some() || self.main_follows(&main);

        out.push("    void run() {".to_string());
        if !self.ir.entries.is_empty() {
            out.push("        isCalled = true;".into());
        }
        if self.world.tells_leaving(self.id) {
            out.push(format!("        leftAt = {};", self.end_of_statements()));
        }
        out.extend(self.external_shares());
        if self.has_local_storage() {
            let name = self.fields.top.add("startLocalStorage");
            out.push(format!("        {name}();"));
            self.fields.start_local_storage = Some(name);
        }
        out.extend(self.unlinks());
        // A program which is not in another one can be started without the main of a translated program, as by Java
        // code: it reads the description of the input before its first statement, as main does (T0461).
        if self.world.parents[self.id].is_none() {
            out.push("        Cobol.describe();".into());
            out.extend(Self::rules_without_main(self.world, self.id));
            out.extend(Self::sign_of_zero(self.ir));
            if self.ir.first_value_untold {
                out.push("        Cobol.firstValueUntold(true);".into());
            }
            // [MF] The file handler configuration file too, unless another program called this one.
            if self.has_files() {
                out.extend(crate::files::reads_handler_file(self.world, self.id, false).map(|l| format!("        {l}")));
            }
        }
        // [MF] As main does, for a program translated separately from the one whose main started the run (HRCDRHCDIR1W).
        if self.ir.converts_file_status {
            out.push(converts_file_status(&self.ir.name));
        }
        let mut start = None;
        if !self.units[0].jumps && !self.units[0].is_empty {
            let lines = self.unit_body(0);
            if self.is_start_in_run() {
                out.extend(lines);
            } else {
                out.push(format!("        {}();", self.units[0].method));
                start = Some(lines);
            }
        }
        if main_jumps {
            // None if there are only the statements before the first paragraph, which are in `run`.
            if let Some(&first) = main.iter().find(|&&i| i > 0 || self.units[0].jumps) {
                out.push(format!("        {}", self.goes_on_from(first)));
            }
        } else {
            for &i in main.iter().filter(|&&i| i > 0) {
                if let Some(text) = self.falls_into(i) {
                    out.push(format!("        throw new IllegalStateException(\"{text}\");"));
                    break;
                }
                out.push(format!("        {}();", self.units[i].method));
            }
        }
        out.push("    }".into());
        out.extend(self.entry_methods());
        out.extend(self.entered_methods());
        if let Some(lines) = start {
            out.push(String::new());
            out.push(format!("    private void {}() {{", self.units[0].method));
            out.extend(lines);
            out.push("    }".into());
        }

        let mut called: BTreeSet<usize> = main.into_iter().collect();
        called.extend(self.performed.iter().flat_map(|r| r.0..=r.1));
        called.extend(self.jump_targets());
        for i in 0..self.units.len() {
            for (name, (first, last)) in self.ranges.iter().filter(|r| r.1 .0 == i) {
                out.push(String::new());
                out.push(format!("    private void {name}() {{"));
                for u in *first..=*last {
                    if let Some(text) = self.falls_into(u).filter(|_| u > *first) {
                        out.push(format!("        throw new IllegalStateException(\"{text}\");"));
                        break;
                    }
                    if !self.units[u].is_empty {
                        out.push(format!("        {}();", self.units[u].method));
                    }
                }
                out.push("    }".into());
            }
            if self.units[i].is_empty || (i == 0 && !self.units[0].jumps) {
                continue;
            }
            let entry = self.units[i].entry;
            let mut about = if i == 0 || entry.is_some() { Vec::new() } else { self.comments.before(&self.units[i].node.clone()) };
            let lines = self.unit_body(i);
            if i > 0 && entry.is_none() && !self.units[i].node.has_child("paragraph") {
                about.extend(self.comments.inside(&self.units[i].node.clone()));
            }
            if let Some(k) = entry {
                about.push(format!("Where the entry point {} starts.", self.ir.entries[k].name));
            } else if !called.contains(&i) {
                about.push("Nothing performs this.".into());
            }
            out.push(String::new());
            javadoc(&about, "    ", &mut out);
            let result = if self.units[i].jumps { "Paragraph" } else { "void" };
            out.push(format!("    private {result} {}() {{", self.units[i].method));
            out.extend(lines);
            out.push("    }".into());
        }
        match self.report_routines() {
            Ok(lines) => out.extend(lines),
            Err(e) => self.fail(e),
        }
        if self.follows_jumps {
            // Control which goes on after the last paragraph.
            let code = if self.is_called() { String::new() } else { self.code_at_stop() };
            self.following_jumps(&mut out, &code);
            if let Some(performs) = &self.performs {
                out.insert(1, format!("        {performs}.enter();"));
                surround(&mut out, 0, ["        } finally {".into(), format!("            {performs}.leave();"), "        }".into()]);
            }
        }
        // [MF] The system exception handler of the class library ends the run in the program which called the library.
        if self.world.calls_back && self.world.uses_return_code && self.invokes() {
            let code = self.code_at_stop();
            let after = ["        } catch (Cobol.StopRun stop) {".to_string(), format!("            throw stop.in({code});"), "        }".into()];
            if let Some(entered) = out.iter().position(|l| l == "    void enterAt(int entry) {") {
                surround(&mut out, entered, after.clone());
            }
            surround(&mut out, 0, after);
        }
        if let Some((before, after)) = crate::files::takes_points_of_numbers(self.world, self.id).filter(|_| self.world.parents[self.id].is_none()) {
            if let Some(entered) = out.iter().position(|l| l == "    void enterAt(int entry) {") {
                surround(&mut out, entered, after.clone());
                out.insert(entered + 1, before.clone());
            }
            surround(&mut out, 0, after);
            out.insert(1, before);
        }
        if let Some((before, after)) = crate::files::reads_no_handler_file(self.world, self.id).filter(|_| self.world.parents[self.id].is_none() && self.has_files()) {
            surround(&mut out, 0, after);
            out.insert(1, before);
        }
        if out.iter().any(|l| l.contains(crate::texts::POINT_BEYOND_PICTURE)) {
            out.push(String::new());
            out.push("    /** [MF] UAR013, for the digits of a binary item beyond its picture, moved to characters or compared with them. */".into());
            out.push(format!("    static final String[] {} = {{{}}};", crate::texts::POINT_BEYOND_PICTURE, self.decided_point("UAR013")));
        }
        if out.iter().any(|l| l.contains(crate::texts::POINT_BELOW_FIRST_COUNT)) {
            out.push(String::new());
            out.push("    /** URR060, for a number of occurrences below the first number of OCCURS DEPENDING ON. */".into());
            out.push(format!("    static final String[] {} = {{{}}};", crate::texts::POINT_BELOW_FIRST_COUNT, self.decided_point("URR060")));
        }
        out.extend(crate::files::handler_method(self.world, self.id));
        if self.is_called() {
            catch_go_back(&mut out);
        } else {
            self.main_method(&mut out);
            out.extend(self.parameter_item_methods());
        }
        out
    }

    /// [MF] Each start of the program unlinks the records of the LINKAGE SECTION which are not parameters, unless
    /// STICKY-LINKAGE keeps them (HRCDRHCDIR6S), as `tell_addresses` of the interpreter.
    fn unlinks(&self) -> Vec<String> {
        let mut areas: Vec<&str> = Vec::new();
        for b in self.ir.based.iter().filter(|b| b.unlinked) {
            for area in b.records.iter().filter_map(|&r| self.fields.areas.with(r)) {
                if !areas.contains(&area.name.as_str()) {
                    areas.push(&area.name);
                }
            }
        }
        areas.iter().map(|area| format!("        {area}.pointTo(0L);")).collect()
    }

    /// [MF] The entry points of the ENTRY statements: a CALL of one goes on at the next executable
    /// statement after the ENTRY statement (HRLHLHPDF902 of Visual COBOL 11.0), and from there as
    /// control goes in the program. One can only be called after the program itself was, and not
    /// after a CANCEL, which makes a new object (HRPGRHPROG03).
    fn entry_methods(&mut self) -> Vec<String> {
        let entered: Vec<(usize, String)> = self.units.iter().enumerate().filter_map(|(i, u)| u.entry.map(|k| (k, self.goes_on_from(i)))).collect();
        if entered.is_empty() {
            return Vec::new();
        }
        let mut out = vec![
            String::new(),
            "    /** [MF] It was called, and not cancelled since: only then can its entry points be called (HRPGRHPROG03). */".into(),
            "    boolean isCalled;".into(),
            String::new(),
            "    /** [MF] A CALL of one of the entry points of its ENTRY statements, in their order (HRLHLHPDF902). */".into(),
            "    void enterAt(int entry) {".into(),
        ];
        if self.world.tells_leaving(self.id) {
            out.push(format!("        leftAt = {};", self.end_of_statements()));
        }
        if let Some(name) = &self.fields.start_local_storage {
            out.push(format!("        {name}();"));
        }
        out.extend(self.unlinks());
        out.push("        try {".into());
        out.push("            switch (entry) {".into());
        for (k, goes_on) in entered {
            out.push(format!("                case {k} -> {goes_on}"));
        }
        out.push("                default -> throw new IllegalArgumentException(\"no entry point \" + entry);".into());
        out.push("            }".into());
        out.push("        } catch (Cobol.GoBack back) {".into());
        out.push("            // This is how it returns from its other methods.".into());
        out.push("        }".into());
        out.push("    }".into());
        out
    }

    /// The declaratives in this program for files: those of its own files, and
    /// GLOBAL ones for files of the programs in it.
    fn own_declaratives(&self) -> Vec<&cobaltite_ir::Declarative> {
        let world = self.world;
        let owner = |program: usize, up: usize| (0..up).try_fold(program, |i, _| world.parents[i]);
        let below = self.programs_below().into_iter();
        let all = below.flat_map(|(j, l)| l.files.iter().flat_map(|f| &f.declaratives).map(move |d| (j, d)));
        all.filter(|&(j, d)| owner(j, d.outer) == Some(self.id)).map(|(_, d)| d).collect()
    }

    /// The fields for the sections of the DECLARATIVES which are performed
    /// after errors.
    pub fn declarative_fields(&self, out: &mut Vec<String>) {
        let mut altered: Vec<(&usize, &String)> = self.altered.iter().collect();
        altered.sort_unstable();
        for (p, field) in altered {
            out.push(format!("    /** Where ALTER sends the GO TO of {}: null where it went at first. */", self.program.procedures[*p].name));
            out.push(format!("    private Paragraph {field};"));
        }
        if let Some(f) = &self.segment_field {
            out.push("    /** The independent segment which control is in, 0 if none: control which comes in from elsewhere renews it. */".into());
            out.push(format!("    private int {f};"));
        }
        let mut all: Vec<(&usize, &String)> = self.declaratives.iter().collect();
        all.sort_unstable();
        let own = self.own_declaratives();
        for (&section, field) in all {
            let mode = match own.iter().find(|d| d.last == section).and_then(|d| d.mode) {
                None => "null",
                Some(OpenMode::Input) => "CobolFile.OpenMode.INPUT",
                Some(OpenMode::Output) => "CobolFile.OpenMode.OUTPUT",
                Some(OpenMode::Extend) => "CobolFile.OpenMode.EXTEND",
                Some(OpenMode::Both) => "CobolFile.OpenMode.BOTH",
            };
            let body = self.call_procedure(section).map_or("{}".into(), |c| format!("{{ {c} }}"));
            // For a contained program it is as a call of this one: it has PERFORMs of its own, and those active here do not come
            // back in it, and counts of TIMES of its own (measured with cobc 3.2: CTL-242 to CTL-249, CTL-280).
            let mut kept: Vec<(String, String)> = self.any_end.iter().map(|p| (format!("Object active = {p}.saved();"), format!("{p}.restore(active);"))).collect();
            kept.extend(self.counters.iter().enumerate().map(|(n, (kind, name))| (format!("{kind} count{n} = {name};"), format!("{name} = count{n};"))));
            let is_apart = !kept.is_empty() && own.iter().any(|d| d.last == section && d.outer > 0);
            let (saved, given_back): (Vec<String>, Vec<String>) = kept.into_iter().unzip();
            let apart = if is_apart { format!(", () -> {{ {} try {body} finally {{ {} }} }}", saved.join(" "), given_back.join(" ")) } else { String::new() };
            let name = &self.program.procedures[section].name;
            out.push(format!("    private final CobolFile.Declarative {field} = new CobolFile.Declarative(\"{name}\", {mode}, this, () -> {body}{apart});"));
        }
    }

    fn unit_body(&mut self, unit: usize) -> Vec<String> {
        self.method = Method::new(unit, self.fields.top.clone());
        self.enter_segment(unit);
        for (s, part) in self.units[unit].parts.clone() {
            if !self.sentence_part(&s, part) {
                break;
            }
        }
        self.finish_method()
    }

    /// Control which comes into an independent segment from elsewhere finds its GO TOs as they
    /// were at first.
    fn enter_segment(&mut self, unit: usize) {
        let Some(f) = self.segment_field.clone() else { return };
        let Some(n) = self.units[unit].procedure.and_then(|p| self.segment_of(p)) else {
            self.method.line(format!("{f} = 0;"));
            return;
        };
        let mut renewed: Vec<(usize, String)> =
            self.altered.iter().filter(|(&p, _)| self.segment_of(p) == Some(n)).map(|(&p, f)| (p, f.clone())).collect();
        renewed.sort_unstable();
        self.method.open(&format!("if ({f} != {n})"));
        for (_, field) in renewed {
            self.method.line(format!("{field} = null;"));
        }
        self.method.line(format!("{f} = {n};"));
        self.method.close("");
    }

    /// The paragraphs as constants, and methods which go from one to another.
    fn following_jumps(&self, out: &mut Vec<String>, code: &str) {
        let units: Vec<&Unit> = self.units.iter().enumerate().filter(|(i, u)| *i > 0 || u.jumps).map(|(_, u)| u).collect();
        let first = self.units.len() - units.len();
        if let (Some(performs), Some(b)) = (&self.performs, &self.ir.buckets) {
            let same: Vec<String> = b.sections.iter().map(|(section, last)| format!("{section}, {last}")).collect();
            out.push(String::new());
            out.push("    /** [MF] The PERFORMs which have not come back: PERFORM-TYPE lets each come back at the end of its range (HRCDRHCDIR53). */".into());
            out.push(format!("    private final Cobol.Performs {performs} = new Cobol.Performs({}, {}, new int[] {{{}}});", b.depth, b.sticky, same.join(", ")));
        }
        out.push(String::new());
        out.push("    /** Where control can jump to, in the order in which it goes on from one to the next. */".into());
        out.push("    private enum Paragraph {".into());
        let last = units.len() - 1;
        if self.performs.is_some() {
            let ends = |i: usize| self.ending_with(first + i).iter().map(usize::to_string).collect::<Vec<_>>().join(", ");
            out.extend(units.iter().enumerate().map(|(i, u)| format!("        {}({}){}", u.constant, ends(i), if i == last { ";" } else { "," })));
            out.extend(["", "        /** The numbers of the procedures which end with it. */", "        final int[] ends;", "", "        Paragraph(int... ends) {", "            this.ends = ends;", "        }"].map(String::from));
        } else if self.any_end.is_some() {
            self.paragraphs_with_ends(out);
        } else {
            out.extend(units.iter().enumerate().map(|(i, u)| format!("        {}{}", u.constant, if i == last { "" } else { "," })));
        }
        out.push("    }".into());
        let text = r#"
    /**
     * Executes the paragraphs from the first to the last one. Follows jumps, also out of these: it only returns from the
     * end of the last one.
     */
    private void perform(Paragraph first, Paragraph last) {
        Paragraph current = first;
        while (true) {
            Paragraph target = execute(current);
            if (target != null) {
                current = target;
            } else if (current == last) {
                return;
            } else if (current.ordinal() + 1 < Paragraph.values().length) {
                current = Paragraph.values()[current.ordinal() + 1];
            } else {
                throw new Cobol.StopRun();
            }
        }
    }

    /** Executes one paragraph, and tells where it jumps to: null if control comes to its end. */
    private Paragraph execute(Paragraph paragraph) {
        switch (paragraph) {"#;
        let text = match &self.performs {
            None => text.to_string(),
            // [MF] Which PERFORM comes back is found among all which have not: one further out ends those within it.
            Some(performs) => [
                ("the first to the last one", "the first one on"),
                ("end of the last one.", "place where its PERFORM comes back."),
                ("Paragraph first, Paragraph last)", "Paragraph first, Cobol.Performs.Active mine)"),
                ("        while (true) {\n", "        while (true) try {\n"),
                ("current == last", &*format!("{performs}.comesBack(mine, current.ends)")),
                ("            }\n        }\n    }\n\n    /** Executes one", "            }\n        } catch (Cobol.Performs.ComesBack back) {\n            if (back.to != mine) throw back;\n            return;\n        }\n    }\n\n    /** Executes one"),
            ]
            .into_iter()
            .fold(text.to_string(), |text, (from, to)| {
                assert_eq!(text.matches(from).count(), 1, "the text of `perform` has changed: {from}");
                text.replace(from, to)
            }),
        };
        // The same, but each end is looked at: that of any active PERFORM comes back.
        let text = match &self.any_end {
            None => text,
            Some(performs) => {
                let start = text.find("    /**").expect("the comment of `perform`");
                let loop_start = text.find("        Paragraph current = first;").expect("the loop");
                let head = r#"    /** Executes the paragraphs from the first one on, until control comes to the end of the paragraph or section with this number. */
    private void perform(Paragraph first, int last) {
        int at = PERFORMS.start(last);
        try {
            run(first, at);
        } catch (Cobol.CameBack back) {
            // Control came to where this PERFORM ends in one which was executed after it, and which that ends.
            if (back.at != at) {
                throw back;
            }
        } finally {
            PERFORMS.end(at);
        }
    }

    /** Follows the paragraphs from the first one on, and jumps, until the PERFORM with this number comes back: -1 for none. */
    private void run(Paragraph first, int at) {
"#;
                let own_end = "            } else if (current == last) {\n                return;\n            } else if";
                let any_end = "                continue;\n            }\n            int ended = PERFORMS.ended(current.paragraph, current.section);\n            if (ended >= 0) {\n                \
                    if (ended == at) {\n                    return;\n                }\n                throw new Cobol.CameBack(ended);\n            }\n            if";
                let body = &text[loop_start..];
                assert!(body.contains(own_end), "the end of a range in `perform`");
                format!("{}{head}{}", &text[..start], body.replace(own_end, any_end)).replace("PERFORMS", performs)
            }
        };
        let text = match self.is_called() {
            true => text.replace("Cobol.StopRun", "Cobol.GoBack"),
            false => text.replace("Cobol.StopRun()", &format!("Cobol.StopRun({code})")),
        };
        // Control does not go on into a parameterized section.
        let mut checks = String::new();
        for (i, u) in self.units.iter().enumerate() {
            if let Some(message) = self.falls_into(i) {
                checks.push_str(&format!("\n                if (current == Paragraph.{}) {{\n                    throw new IllegalStateException(\"{message}\");\n                }}", u.constant));
            }
        }
        let text = text.replace(
            "current = Paragraph.values()[current.ordinal() + 1];",
            &format!("current = Paragraph.values()[current.ordinal() + 1];{checks}"),
        );
        // Control does not go on from the others to the DECLARATIVES.
        let others = self.units[..self.first_declarative].iter().enumerate().filter(|(i, u)| *i > 0 || u.jumps).count();
        let text = match others < units.len() {
            true => text.replace("< Paragraph.values().length)", &format!("< Paragraph.values().length && current.ordinal() + 1 != {others})")),
            false => text,
        };
        out.extend(text.lines().map(str::to_string));
        for u in units.iter().filter(|u| !u.is_empty) {
            out.push(format!("            case {} -> {{", u.constant));
            if u.jumps {
                out.push(format!("                return {}();", u.method));
            } else {
                out.push(format!("                {}();", u.method));
            }
            out.push("            }".into());
        }
        out.push("            default -> {".into());
        out.push("                // There is nothing in the others.".into());
        out.push("            }".into());
        out.push("        }".into());
        out.push("        return null;".into());
        out.push("    }".into());
    }

    /// The constants for the paragraphs where the end of any active PERFORM comes back: each with the numbers of the paragraph
    /// and of the section which end with it, -1 for one with which no PERFORM ends.
    fn paragraphs_with_ends(&self, out: &mut Vec<String>) {
        let ends: BTreeSet<usize> = self.performed_ends().into_iter().map(|e| e.1).collect();
        let number = |p: Option<usize>| p.filter(|p| ends.contains(p)).map_or("-1".to_string(), |p| p.to_string());
        let units: Vec<usize> = (0..self.units.len()).filter(|&i| i > 0 || self.units[i].jumps).collect();
        for (n, &i) in units.iter().enumerate() {
            let own = self.units[i].procedure.filter(|&p| self.span(p).1 == i);
            let section = self.units[i].procedure.and_then(|p| self.program.procedures[p].section).filter(|&s| self.span(s).1 == i);
            let after = if n + 1 == units.len() { ";" } else { "," };
            out.push(format!("        {}({}, {}){after}", self.units[i].constant, number(own), number(section)));
        }
        out.extend(["", "        final int paragraph;", "        final int section;", "", "        Paragraph(int paragraph, int section) {"].map(String::from));
        out.extend(["            this.paragraph = paragraph;", "            this.section = section;", "        }"].map(String::from));
    }

    /// The call which fills the parameters of the first program from the description of the
    /// input, if it has parameters (`CobolSql.parameters`). It has the items of the program as the
    /// interpreter has them (`given::Item` of the data of the IR): their kinds, tables and areas, so
    /// that the description names, puts and refuses as `given::fill_parameter` does. They are made in
    /// the methods of [`Translator::parameter_item_methods`], so that `main` stays small however many there are.
    fn parameters_call(&self) -> Option<String> {
        if self.id != 0 || self.ir.parameters.is_empty() {
            return None;
        }
        let mut parameters = Vec::new();
        for (n, name) in self.ir.parameters.iter().enumerate() {
            let Some(item) = crate::sharing::parameter_of(self.program, self.ir, n) else {
                // An item in a record has no storage as a parameter, and the program does not use it: the others keep their numbers, and
                // a value for it is refused by its name (CALLS-1909).
                let size = crate::sharing::item_of_no_record(self.program, self.ir, n).map_or(0, |i| crate::data::size_of(&self.program.items[i]));
                parameters.push(format!("new CobolSql.Parameter({}, new Cobol.Area({size}), false)", crate::encoded::quoted_text(name)));
                continue;
            };
            // [MF] The WORKING-STORAGE of an INITIAL program keeps its first values (HRLHLHDPF602).
            let copied = self.ir.copied_parameters.iter().find(|c| c.number == n);
            let is_overwritten = copied.is_some_and(|c| c.is_overwritten);
            let area = match is_overwritten {
                true => format!("new Cobol.Area({})", crate::data::size_of(&self.program.items[item])),
                false => format!("program.{}", self.fields.areas.field_name(item)?),
            };
            parameters.push(format!("new CobolSql.Parameter({}, {area}, {})", crate::encoded::quoted_text(name), copied.is_some()));
        }
        let parts: Vec<String> = (0..self.ir.data.len().div_ceil(ITEMS_IN_A_METHOD)).map(|i| format!("items{i}()")).collect();
        // The texts go in in the encoding of the source (`given::text_bytes`): the decoder of `Cobol.nameOf` for it, ""
        // if it has none, and the name under which messages give it, as `given` does.
        let encoding = self.ir.source_encoding.as_deref();
        let decoder = crate::encoded::decoder(encoding).unwrap_or_default();
        let label = encoding.unwrap_or("UTF-8");
        Some(format!(
            "CobolSql.parameters({}, new String[] {{\"{decoder}\", {}}}, new CobolSql.Parameter[] {{{}}},\n                CobolSql.items({}))",
            crate::encoded::quoted_text(&self.ir.name),
            crate::encoded::quoted_text(label),
            parameters.join(", "),
            parts.join(", ")
        ))
    }

    /// The methods which make the items of [`Translator::parameters_call`], so many in each, as a method of Java has
    /// at most 64 KB of code.
    fn parameter_item_methods(&self) -> Vec<String> {
        if self.parameters_call().is_none() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (i, chunk) in self.ir.data.chunks(ITEMS_IN_A_METHOD).enumerate() {
            out.push(String::new());
            if i == 0 {
                out.push("    /** The items of the program, which the description of the input names (`CobolSql.parameters`). */".into());
            }
            out.push(format!("    private static CobolSql.Item[] items{i}() {{"));
            out.push("        return new CobolSql.Item[] {".into());
            for d in chunk {
                out.push(format!("            {},", self.parameter_item(d)));
            }
            out.push("        };".into());
            out.push("    }".into());
        }
        out
    }

    /// An item of the program for `CobolSql.parameters`, as `given::Item` has it: the parameter it is in (-1 for
    /// none), its name and groups, where it is there and its size, its kind (the JSON of `cobaltite_runtime::Kind`),
    /// the tables it is in, whether it is a group or redefines, the record whose pointer gives its address if it is
    /// BASED, and what ZERO puts into it for `rest = "initialized"`, if it is a number or numeric-edited.
    fn parameter_item(&self, d: &cobaltite_ir::Datum) -> String {
        use cobaltite_ir::Area;
        let (parameter, based) = match d.area {
            Area::Parameter(n) => (Some(n), None),
            Area::Based(n) => (self.ir.based[n].parameter, Some(&self.ir.based[n].name)),
            _ => (None, None),
        };
        let quoted = crate::encoded::quoted_text;
        let groups: Vec<String> = d.groups.iter().map(|g| quoted(g)).collect();
        let tables: Vec<String> = d.tables.iter().flat_map(|&(stride, max)| [stride.to_string(), max.to_string()]).collect();
        let parameter = parameter.map_or("-1".to_string(), |n| n.to_string());
        let based = based.map_or("null".to_string(), |b| quoted(b));
        if parameter == "-1" {
            // Not in a parameter: only found, to say so.
            return format!("new CobolSql.Item({}, new String[] {{{}}}, new int[] {{{}}}, {based})", quoted(&d.name), groups.join(", "), tables.join(", "));
        }
        let kind = serde_json::to_string(&*d.kind).expect("a kind is made of what serde writes");
        // `given::fill_parameter`: ZERO into the numbers, the floating point and the numeric-edited items. A move fails
        // only for bytes of its source which are not what their kind is, and ZERO has none: a failure is a defect here.
        let is_number = matches!(&*d.kind, cobaltite_runtime::Kind::Number(_) | cobaltite_runtime::Kind::Floating(_)) || d.kind.numeric_editing().is_some();
        let zero = match is_number && !d.is_group && !d.redefines {
            true => {
                let mut bytes = vec![0; d.size];
                let zero = cobaltite_runtime::Source::Figurative(&cobaltite_runtime::Figurative::Zero);
                if let Err(f) = cobaltite_runtime::move_to(&d.kind, &mut bytes, zero) {
                    panic!("internal error: ZERO does not go into {} ({:?}): {f:?}", d.name, d.kind);
                }
                crate::texts::quoted(&bytes)
            }
            false => "null".to_string(),
        };
        format!(
            "new CobolSql.Item({parameter}, {}, new String[] {{{}}}, {}, {}, {}, new int[] {{{}}}, {}, {}, {based}, {zero})",
            quoted(&d.name),
            groups.join(", "),
            d.address,
            d.size,
            quoted(&kind),
            tables.join(", "),
            d.is_group,
            d.redefines
        )
    }

    fn main_method(&self, out: &mut Vec<String>) {
        let stops = self.follows_jumps || self.calls_others() || out.iter().any(|l| l.contains("Cobol.StopRun"));
        let parameters = self.parameters_call();
        out.push(String::new());
        out.push("    public static void main(String[] args) {".into());
        // How the run reads numbers whose characters are not digits: by the rule of the program it starts with (`run_unit.rs`).
        let rule = self.world.run[self.id].invalid_zoned;
        out.push(format!("        Cobol.readsLowBits = {};", rule == cobaltite_runtime::InvalidZoned::LowFourBits));
        if rule == cobaltite_runtime::InvalidZoned::Error163 {
            out.push("        Cobol.stopsWith163 = true;".into());
        }
        out.extend(Self::rules_of_numbers(self.world, self.id));
        if self.ir.first_value_untold {
            out.push("        Cobol.firstValueUntold(true);".into());
        }
        out.extend(crate::letters::start(self.world, self.id));
        if self.ir.rules.rounds_moved_floats {
            out.push("        Cobol.nearestFloats = true;".into());
        }
        // [MF] What JVM COBOL has in place of the run-time configuration file of native COBOL (HRRTRHRTCF01).
        if self.ir.rules.reads_configuration {
            out.push("        Cobol.configurationOfJvm();".into());
        }
        let class = &self.class;
        // [MF] Those which a routine for byte-stream files has open are closed at the end of the run too (HRCLRHCALL1K).
        let has_files = self.has_files() || self.world.all.iter().any(|(_, l)| cobaltite_ir::library::byte_file_calls(l).next().is_some());
        let gives = crate::calls::gives(self.ir);
        // What others call, as they find it: an entryCallback can call the program which runs.
        let instance = match self.has_program_object() {
            true => format!("{class}.program"),
            false => format!("new {class}()"),
        };
        // What it does, which a run-time error ends.
        let start = out.len();
        // [MF] The file handler configuration file, which is refused before anything runs.
        if let Some(reads) = crate::files::reads_handler_file(self.world, self.id, true) {
            out.push(format!("        {reads}"));
        }
        // [MF] The status which GOBACK cannot give is refused before anything runs, as `cobaltite run` does (HRLHLHPDFC06, UCA041).
        if let Some(e) = self.ir.as_first.refused.first() {
            out.push(crate::lines::mark(Some(crate::lines::place(&e.position, &self.source))));
            out.push(format!("        Cobol.fail({});", crate::encoded::quoted_text(&e.text)));
            out.push(crate::lines::mark(None));
        }
        // A description of the input is read before the program starts whenever one is given, as cobaltite run reads
        // it: what Java refuses of it is refused before anything is executed, and what it tells of STOP with a
        // literal (no operator), of files (`files`, `other-files`) and of CALL (no program which it does not tell
        // of) counts for every program of the run, also for those translated separately (`Cobol.describe`).
        out.push("        CobolDescription.describe();".into());
        if let Some(text) = self.cannot_start_without() {
            out.push("        if (!CobolDescription.given()) {".into());
            out.push(format!("            Cobol.fail({});", crate::encoded::quoted_text(&text)));
            out.push("        }".into());
        }
        // [MF] The module which converts the file statuses with COBFSTATCONV is not called (HRCDRHCDIR1W); the description can name it.
        if let Some((_, first)) = self.world.all.iter().find(|(_, l)| l.converts_file_status) {
            out.push(converts_file_status(&first.name));
        }
        // As a native run: with EXEC SQL in any program it ends before the first one starts if
        // there is no description of the input, which has the answers.
        let is_sql = |o: &cobaltite_ir::Operation| matches!(o, cobaltite_ir::Operation::Sql(_));
        let all = self.world.all.iter().flat_map(|(_, l)| &l.blocks).flat_map(|b| &b.operations);
        if all.map(|(o, _)| o).any(is_sql) {
            out.push("        CobolSql.needsDescription();".into());
        }
        // CALL "SQLROWIDGET" (Pro*COBOL Programmer's Guide 10.2, 4-27): only then does the JDBC driver ask
        // for the ROWIDs of the rows which INSERT and UPDATE changed (CobolDatabase.java).
        let uses_rowid = self.world.all.iter().any(|(_, l)| {
            l.blocks.iter().any(|b| {
                matches!(&b.end, cobaltite_ir::End::Call { program: cobaltite_ir::Operand::Text(name), .. }
                    if crate::sql::sqllib_routine(l, name).as_deref() == Some("SQLROWIDGET"))
            })
        });
        if uses_rowid {
            out.push("        CobolSql.rowidUsed = true;".into());
        }
        // A PERFORM is a call of a method, also one which stays active. A called program can have some of its own.
        let nests = self.nests || self.ir.rules.performs_left.stays() && self.calls_others();
        // So is a CALL of a RECURSIVE program or an INVOKE of a method, of which many can have not come back.
        // As Java names the class of one in another: `C$Factory$Again`.
        let class_of = |id: usize| {
            let mut class = self.world.classes[id].clone();
            let mut at = id;
            while let Some(outer) = self.world.parents[at] {
                class = format!("{}${class}", self.world.classes[outer]);
                at = outer;
            }
            class
        };
        let recursive: Vec<String> = (0..self.world.all.len())
            .map(|id| (id, self.world.all[id].1))
            .filter(|(_, l)| l.is_recursive && matches!(l.unit, cobaltite_ir::Unit::Program | cobaltite_ir::Unit::Method(_)))
            .map(|(id, l)| format!(", \"{}\", {}", class_of(id), crate::encoded::quoted_text(&l.name)))
            .collect();
        let nests = (nests || !recursive.is_empty()).then(|| recursive.concat());
        // [MF] For "active" of an entryCallback with the name of the first program (clentr01).
        if self.world.calls_back {
            out.push(format!("        Cobol.Objects.running({instance}, 0);"));
        }
        // [MF] From where the first program is entered a run-time error has another number than what was refused before (design/exit-status.md).
        let is_micro_focus = self.ir.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus;
        let enters = is_micro_focus.then(|| format!("        Cobol.entersFirst({});", on_windows(self.ir.windows)));
        if !stops && !self.uses_return_code && !has_files && !gives && parameters.is_none() && self.arguments_given.is_none() && enters.is_none() {
            out.push(format!("        {instance}.run();"));
            return catch_failure(out, start, nests);
        }
        out.push(format!("        {class} program = {instance};"));
        if let Some(call) = &parameters {
            // The statements which use one that it does not give end the run (`missing.rs`).
            match &self.arguments_given {
                Some(field) => out.push(format!("        program.{field} = {call};")),
                None => out.push(format!("        {call};")),
            }
        }
        out.extend(enters);
        if parameters.is_some() {
            // [MF] The program starts with a MOVE of each parameter which is not in its LINKAGE SECTION, see `ir::CopiedParameter`.
            for c in self.ir.copied_parameters.iter().filter(|c| !c.is_overwritten) {
                if let Some(field) = self.fields.areas.field_name(c.item) {
                    let area = format!("program.{field}");
                    out.push(format!("        {};", crate::looks::there(&area)));
                    out.push(format!("        {};", crate::looks::reach(&area, &self.ir.parameters[c.number])));
                }
            }
        }
        // The system gets the system area as a number, or RETURN-CODE.
        let code = match gives {
            // It is taken before its marks are asked for.
            true if self.ir.follows_statuses && self.uses_return_code => Some(format!("Cobol.told((int) program.systemArea(), program.{})", crate::library::AREA_MARKS)),
            true => Some("(int) program.systemArea()".to_string()),
            false => self.uses_return_code.then(|| self.code_told("program.", format!("{}program.returnCode", self.cast_of_code()))),
        };
        // Of STOP RUN that of the program which has it, also where this one has none: any program of the run can name
        // RETURN-CODE, or [MF] have GIVING after STOP RUN (HRLHLHPDFC06).
        let stop_gives = |l: &cobaltite_ir::Program| l.blocks.iter().any(|b| matches!(b.end, cobaltite_ir::End::Stop { given: Some(_) }));
        let is_kept = stops && (code.is_some() || self.world.uses_return_code || self.world.all.iter().any(|(_, l)| stop_gives(l)));
        if is_kept {
            out.push(if code.is_some() { "        int code;" } else { "        int code = 0;" }.into());
        }
        let run = match self.world.sharing.running.is_counted(self.id) {
            true => format!("Cobol.counted(\"{class}\", program::run);"),
            false => "program.run();".to_string(),
        };
        if stops || has_files {
            out.push("        try {".into());
            out.push(format!("            {run}"));
            if let Some(code) = code.as_ref().filter(|_| is_kept) {
                out.push(format!("            code = {code};"));
            }
            if stops {
                out.push("        } catch (Cobol.StopRun stop) {".into());
                out.push("            // This is how the program ends.".into());
            }
            if is_kept {
                out.push("            code = stop.code;".into());
            }
            if has_files {
                out.push("        } catch (RuntimeException | java.lang.Error e) {".into());
                out.push("            CobolFile.closeAllAfterError();".into());
                out.push("            throw e;".into());
            }
            out.push("        }".into());
            if has_files {
                out.push("        CobolFile.closeAll();".into());
            }
        } else {
            out.push(format!("        {run}"));
        }
        if is_kept {
            out.push("        Cobol.ends(code);".into());
        } else if let Some(code) = code {
            out.push(format!("        Cobol.ends({code});"));
        }
        catch_failure(out, start, nests);
    }
}

/// [MF] The check of the environment variable COBFSTATCONV for `program`, which was compiled with the directive (HRCDRHCDIR1W).
fn converts_file_status(program: &str) -> String {
    format!("        Cobol.Environment.convertsFileStatus({});", crate::encoded::quoted_text(program))
}

/// The platform of the rules as the Boolean of Java which the runtime takes, null if it is not known.
pub(crate) fn on_windows(windows: Option<bool>) -> &'static str {
    match windows {
        Some(true) => "Boolean.TRUE",
        Some(false) => "Boolean.FALSE",
        None => "null",
    }
}

/// What executes other units and comes back: PERFORM, and the INPUT and OUTPUT
/// PROCEDURE of SORT.
fn performing(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    for s in all_named(node, &["performStatement", "sortStatement", "mergeStatement"]) {
        match s.name() {
            Some("performStatement") => out.push(s),
            _ => out.extend(["input", "output"].iter().filter_map(|n| s.child_named(n))),
        }
    }
    out
}

/// Puts what catches a GOBACK from other methods into `run`, if there is any.
/// The end of `main`, whose lines from `start` on are what the program does: a run-time error is told
/// with where it happened in COBOL, as `cobaltite run` tells it (see `lines.rs`).
/// With `nests` it runs with a deep stack; it has the RECURSIVE programs as further arguments, see `Cobol.nesting`.
fn catch_failure(out: &mut Vec<String>, start: usize, nests: Option<String>) {
    out[start..].iter_mut().filter(|l| !l.is_empty()).for_each(|l| l.insert_str(0, "    "));
    out.insert(start, "        try {".into());
    out.push("        } catch (RuntimeException e) {".into());
    out.push("            Cobol.failed(e);".into());
    // A program whose object is made when it is first called, and fails then (an EXTERNAL record longer than before).
    out.push("        } catch (ExceptionInInitializerError e) {".into());
    out.push("            Cobol.failed(e);".into());
    out.push("        }".into());
    if let Some(recursive) = nests {
        out[start..].iter_mut().filter(|l| !l.is_empty()).for_each(|l| l.insert_str(0, "    "));
        out.insert(start, "        Cobol.nesting(() -> {".into());
        out.push(format!("        }}{recursive});"));
    }
    out.push("    }".into());
}

fn catch_go_back(out: &mut Vec<String>) {
    if !out.iter().any(|l| l.contains("new Cobol.GoBack()")) {
        return;
    }
    let after = ["        } catch (Cobol.GoBack back) {", "            // This is how it returns from its other methods.", "        }"];
    surround(out, 0, after.map(String::from));
}

/// Puts what is in the method which starts at `start` into a `try` with `after` at its end. The first one is `run`.
fn surround(out: &mut Vec<String>, start: usize, after: [String; 3]) {
    let end = start + out[start..].iter().position(|l| l == "    }").expect("the end of the method");
    out[start + 1..end].iter_mut().filter(|l| !l.is_empty()).for_each(|l| l.insert_str(0, "    "));
    out.splice(end..end, after);
    out.insert(start + 1, "        try {".into());
}

/// Where control can go from some statements.
#[derive(Clone, Copy, Default)]
struct Flow {
    /// It cannot go on to what follows.
    stops: bool,
    /// It can go to the end of the unit.
    returns: bool,
    /// It can go to another one.
    jumps: bool,
}

impl Flow {
    fn then(self, next: Flow) -> Flow {
        if self.stops {
            return self;
        }
        Flow { stops: next.stops, returns: self.returns || next.returns, jumps: self.jumps || next.jumps }
    }

    fn or(self, other: Flow) -> Flow {
        Flow {
            stops: self.stops && other.stops,
            returns: self.returns || other.returns,
            jumps: self.jumps || other.jumps,
        }
    }
}

/// Whether a section of the DECLARATIVES is for USE FOR DEBUGGING.
fn is_for_debugging(d: &Rc<Tree>) -> bool {
    let using = d.child_named("sentence").and_then(|s| s.descendant(&["statement", "useStatement"]));
    using.as_ref().and_then(|u| crate::syntax::nodes(u).into_iter().next()).is_some_and(|c| c.is_node_named("debugDeclarative"))
}

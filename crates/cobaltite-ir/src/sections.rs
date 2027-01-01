//! [MF] Parameterized sections of Visual COBOL 9.0, the first and only version which has them:
//! GUID-5F718DAC (the section), HRLHLHPDF601 (its header), GUID-FF194F09 (PERFORM format 4),
//! GUID-7241BE36 (a section as a function), GUID-E7356F19 (DECLARE), GUID-4987D1E4 (the
//! restrictions) and GUID-B798A606 (examples with their output).
//!
//! The parameters, the RETURNING item and what DECLARE declares are records at fixed places.
//! A section can perform itself, as the Fibonacci example of GUID-5F718DAC does, so a PERFORM
//! keeps them and what was added for the statements of the section ([`Operation::SaveFrame`])
//! and gives them back after it ([`Operation::RestoreFrame`]).

use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::Kind;
use cobaltite_semantics as sem;
use sem::calls::Passing;
use sem::{Definition, LocalRole, Target};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::Value;
use crate::pointers::Address;
use crate::syntax::{error, nodes, only, unsupported, upper, Result};
use crate::*;
use sem::ItemId;

#[derive(Default)]
pub(crate) struct Sections {
    /// What each of [`Program::frames`] keeps.
    pub frames: Vec<Kept>,
    /// Where each PERFORM with TIMES counts.
    pub counts: Vec<Range<usize>>,
    /// What the statements of each procedure added to the memory.
    pub scratch: HashMap<ProcedureId, Range<usize>>,
    /// Where the value of a section is put while its locals are given back.
    pub transfers: HashMap<ProcedureId, Place>,
    /// The values of sections used as functions in the statement which is lowered, by the
    /// node of the name.
    pub values: HashMap<*const Tree, Place>,
    /// Where control can go from each procedure, see [`Lowerer::can_come_to`]; found when it is first asked for.
    pub ways: std::cell::OnceCell<Ways>,
}

/// Where control can go from the statements of the procedures of a program: to the ranges which they perform, and to all from
/// the target of a GO TO on.
pub(crate) struct Ways {
    /// Of each procedure. `None` if it can go anywhere: EXEC, and a GO TO which is altered.
    from: Vec<Option<Vec<Range<ProcedureId>>>>,
}

impl Ways {
    /// Whether control which goes to one of `starts` can come to `to`, and how many procedures and ranges were looked at: each
    /// procedure at most once, whatever the number of ways to it.
    fn come_to(&self, starts: &[Range<ProcedureId>], to: ProcedureId) -> (bool, usize) {
        // The next procedure from each on which was not looked at.
        let mut next: Vec<usize> = (0..=self.from.len()).collect();
        fn unseen(next: &mut [usize], mut i: usize) -> usize {
            while next[i] != i {
                next[i] = next[next[i]];
                i = next[i];
            }
            i
        }
        let mut looked_at = starts.len();
        let mut stack = starts.to_vec();
        while let Some(range) = stack.pop() {
            if range.contains(&to) {
                return (true, looked_at);
            }
            let mut p = unseen(&mut next, range.start);
            while p < range.end {
                next[p] = p + 1;
                let Some(ranges) = &self.from[p] else { return (true, looked_at) };
                looked_at += 1 + ranges.len();
                stack.extend(ranges.iter().cloned());
                p = unseen(&mut next, p + 1);
            }
        }
        (false, looked_at)
    }
}

/// What a frame keeps.
#[derive(Clone, PartialEq)]
pub(crate) enum Kept {
    /// The locals of the procedures from the first to the last one.
    Locals(ProcedureId, ProcedureId),
    /// How often a PERFORM with TIMES is still executed.
    Count(Range<usize>),
    /// The same of each PERFORM with TIMES of the program, see [`Program::declared_counts`].
    Counts,
}

/// What a PERFORM gives a parameter.
pub(crate) enum Given {
    Value(Value, Rc<Tree>),
    /// BY REFERENCE, or BY CONTENT.
    Place(Place, Passing, Rc<Tree>),
}

/// How a parameter gets its argument: from a copy made before, or by its pointer.
enum Pass {
    Value(Place, Place),
    Point(Place, Place),
}

/// Where the manual says what is done.
const MANUAL: &str = "of Visual COBOL 9.0";

impl Lowerer<'_> {
    /// Whether an item is a parameter BY REFERENCE of a section, which is where the argument is.
    pub fn is_by_reference_local(&self, id: ItemId) -> bool {
        self.program.locals.iter().any(|l| l.item == id && matches!(l.role, LocalRole::Parameter { passing: Passing::Reference, .. }))
    }

    /// The procedures which a PERFORM from `first` to `last` runs, which can have locals.
    fn performed(&self, first: ProcedureId, last: ProcedureId) -> Vec<ProcedureId> {
        let p = &self.program.procedures;
        let range = first..=last.min(p.len().saturating_sub(1));
        let mut out: Vec<ProcedureId> = range.clone().collect();
        out.extend((0..p.len()).filter(|&i| p[i].section.is_some_and(|s| range.contains(&s)) && !range.contains(&i)));
        out
    }

    /// Whether a PERFORM from `first` to `last` runs something which has locals.
    pub fn has_locals(&self, first: ProcedureId, last: ProcedureId) -> bool {
        let all = self.performed(first, last);
        self.program.locals.iter().any(|l| l.block.is_some_and(|b| all.contains(&b)) && !self.is_kept(l))
    }

    /// Whether a local keeps what it has from one PERFORM to the next, so that no frame keeps it: an item of
    /// DECLARE with DECLARE"1" (GUID-7A717371), which is in the LOCAL-STORAGE SECTION.
    fn is_kept(&self, l: &sem::BlockLocal) -> bool {
        matches!(&l.role, LocalRole::Declared { statement, .. } if self.program.settings_at(statement).declare_in_local_storage)
    }

    /// The one of [`Program::frames`] for these procedures.
    pub fn frame(&mut self, first: ProcedureId, last: ProcedureId) -> usize {
        self.frame_of(Kept::Locals(first, last))
    }

    pub fn frame_of(&mut self, kept: Kept) -> usize {
        let frames = &mut self.sections.frames;
        frames.iter().position(|f| *f == kept).unwrap_or_else(|| {
            frames.push(kept);
            frames.len() - 1
        })
    }

    /// The ones of [`Program::frames`] which only keep a count of TIMES.
    pub fn count_frames(&self) -> Vec<usize> {
        let is_count = |&i: &usize| matches!(self.sections.frames[i], Kept::Count(_));
        (0..self.sections.frames.len()).filter(is_count).collect()
    }

    /// See [`Program::declared_counts`].
    pub fn declared_counts(&mut self) -> Option<usize> {
        let is_needed = !self.sections.counts.is_empty() && !self.program.flow.declaratives.is_empty();
        is_needed.then(|| self.frame_of(Kept::Counts))
    }

    /// Whether what `node` performs can come to the procedure `to`, which `node` is in, before it has come back: by
    /// PERFORM, SORT and MERGE, by a GO TO, from where control goes on to all which follows, and by EXIT SECTION, which goes
    /// out of the range of a paragraph to all behind the section (HRLHLHPDF907). EXIT PARAGRAPH, EXIT PERFORM and NEXT
    /// SENTENCE stay in the paragraph or at its end, where its PERFORM comes back. Where EXEC or an altered GO TO goes is not
    /// looked for: they can. A declarative can be performed from anywhere.
    pub fn can_come_to(&self, node: &Rc<Tree>, to: ProcedureId) -> bool {
        let procedures = &self.program.procedures;
        let ways = self.sections.ways.get_or_init(|| Ways {
            from: (0..procedures.len()).map(|p| if self.altered.contains(&p) { None } else { self.ways_from(&procedures[p].node, p) }).collect(),
        });
        let Some(mut starts) = self.ways_from(node, to) else { return true };
        starts.extend((0..procedures.len()).filter(|&p| self.declarative_of(Some(p)).is_some()).map(|p| p..p + 1));
        // A section is executed by its paragraphs.
        ways.come_to(&starts, to).0 || procedures[to].section.is_some_and(|s| ways.come_to(&starts, s).0)
    }

    /// Where the statements in `node`, which is in the procedure `procedure`, go, by [`Ways`].
    fn ways_from(&self, node: &Rc<Tree>, procedure: ProcedureId) -> Option<Vec<Range<ProcedureId>>> {
        let procedures = &self.program.procedures;
        // The paragraphs of a section are procedures of their own, right after it.
        let end = |last: ProcedureId| (last + 1..procedures.len()).find(|&p| procedures[p].section != Some(last)).unwrap_or(procedures.len());
        let mut out: Vec<Range<ProcedureId>> = Vec::new();
        let mut stack = vec![node.clone()];
        while let Some(node) = stack.pop() {
            if node.name().is_some_and(|n| n.starts_with("exec")) {
                return None;
            }
            let names: Vec<ProcedureId> =
                nodes(&node).iter().filter(|n| n.is_node_named("procedureName")).filter_map(|n| self.any_procedure(n).ok()).collect();
            match node.name().unwrap_or_default() {
                // All after the first one of its targets.
                "goToStatement" => out.extend(names.iter().min().map(|&n| n..procedures.len())),
                "exitStatement" if upper(&node) == "EXIT SECTION" => {
                    out.push(end(procedures[procedure].section.unwrap_or(procedure))..procedures.len());
                }
                _ => out.extend(names.first().zip(names.last()).map(|(&a, &b)| a.min(b)..end(a.max(b)))),
            }
            stack.extend(node.children().iter().filter(|c| c.is_node() && !c.is_node_named("sourceUnit")).cloned());
        }
        Some(out)
    }

    /// The memory which each of [`Program::frames`] keeps, once all is lowered.
    pub fn frame_ranges(&self, local: &[Range<usize>]) -> Vec<Vec<Range<usize>>> {
        let program = self.program;
        let frames = self.sections.frames.clone();
        frames
            .into_iter()
            .map(|kept| {
                let (first, last) = match kept {
                    Kept::Locals(first, last) => (first, last),
                    Kept::Count(range) => return split(vec![range], local),
                    Kept::Counts => return split(self.sections.counts.clone(), local),
                };
                let all = self.performed(first, last);
                let mut ranges: Vec<Range<usize>> = Vec::new();
                for local in program.locals.iter().filter(|l| l.block.is_some_and(|b| all.contains(&b)) && !self.is_kept(l)) {
                    match self.records.get(&local.item) {
                        Some(&(Area::Own, start)) => {
                            let size = program.items[local.item].layout.map_or(0, |l| l.total() as usize);
                            ranges.push(start..start + size);
                        }
                        Some(&(Area::Based(n), _)) => {
                            let p = &self.based[n].pointer;
                            ranges.push(p.address..p.address + p.size);
                        }
                        _ => {}
                    }
                }
                ranges.extend(all.iter().filter_map(|i| self.sections.scratch.get(i).cloned()));
                split(ranges, local)
            })
            .collect()
    }

    /// For each section which gives back a value, where it is put while the locals are given
    /// back. Not in any frame, so it is made before the statements.
    pub fn transfers(&mut self) {
        let program = self.program;
        for i in 0..program.procedures.len() {
            let (_, Some(returning)) = program.signature(i) else { continue };
            let Ok(place) = self.local_place(returning.item) else { continue };
            let transfer = Place { item: None, kind: place.kind.clone(), ..self.temporary("(value)", place.size, crate::lower::Lifetime::Program) };
            self.sections.transfers.insert(i, transfer);
        }
    }

    /// Where a local is.
    fn local_place(&self, item: ItemId) -> Result<Place> {
        let target = Target { program: self.id, definition: Definition::Item(item) };
        let place = self.place_in(Some(target), &self.program.items[item].node, Vec::new(), Length::Sent)?;
        Ok(Place { name: self.program.items[item].name.clone().unwrap_or_default(), ..place })
    }

    /// The value of a section used as a function in the statement, if `node` is one.
    pub fn section_value(&self, node: &Rc<Tree>) -> Option<Place> {
        if self.sections.values.is_empty() {
            return None;
        }
        self.sections.values.get(&Rc::as_ptr(&self.function_key(node)?)).cloned()
    }

    /// What a section used as a function is known by: the name, or the call without
    /// arguments, as `M1()` is taken for a function without FUNCTION.
    fn function_key(&self, node: &Rc<Tree>) -> Option<Rc<Tree>> {
        let mut n = node.clone();
        while matches!(n.name(), Some("identifier" | "argument")) {
            n = only(&n).ok()?;
        }
        if n.is_node_named("functionWithoutKeyword") {
            return Some(n);
        }
        Some(self.name(node).ok()?.node)
    }

    /// Performs the sections which `s` uses as functions, innermost first, and keeps their
    /// values for the statement. Only where the statement takes each value once.
    pub fn section_functions(&mut self, s: &Rc<Tree>, procedure: Option<ProcedureId>) -> Result<()> {
        let mut calls = Vec::new();
        self.functions_in(s, true, &mut calls)?;
        if calls.is_empty() {
            return Ok(());
        }
        let once = match s.name().unwrap_or_default() {
            "displayStatement" | "moveStatement" | "computeStatement" | "addStatement" | "subtractStatement"
            | "multiplyStatement" | "divideStatement" | "ifStatement" | "setStatement" | "declareStatement" => true,
            "performStatement" => s.has_child("sectionArguments"),
            _ => false,
        };
        if !once {
            let name = self.program.procedures[calls[0].1].name.clone();
            let verb = upper(s).split_whitespace().next().unwrap_or_default().to_string();
            let text = format!(
                "not supported: the section {name} as a function in {verb}, which can take its value more than once or not at all; \
                 GUID-7241BE36 {MANUAL} does not tell when it is performed there"
            );
            return error(&calls[0].0, text);
        }
        for (node, section, subscripts) in calls {
            let mut given = Vec::new();
            for n in &subscripts {
                let value = if n.is_node_named("subscript") { Value::Expression(self.subscript(n)?) } else { self.value_of(n)? };
                given.push(Given::Value(value, n.clone()));
            }
            let program = self.program;
            let (_, Some(returning)) = program.signature(section) else { return unsupported(&node) };
            let returned = self.local_place(returning.item)?;
            let hold = Place { item: None, kind: returned.kind.clone(), ..self.temporary("(function)", returned.size, crate::lower::Lifetime::Statement) };
            self.perform_section(section, given, Some((hold.clone(), node.clone())), &node, procedure, true)?;
            let key = self.function_key(&node).ok_or_else(|| unsupported::<()>(&node).unwrap_err())?;
            self.sections.values.insert(Rc::as_ptr(&key), hold);
        }
        Ok(())
    }

    /// The sections used as functions in a node, but not in the statements in it: with their
    /// arguments, those inside first.
    fn functions_in(&self, node: &Rc<Tree>, is_top: bool, out: &mut Vec<(Rc<Tree>, ProcedureId, Vec<Rc<Tree>>)>) -> Result<()> {
        if !is_top && matches!(node.name(), Some("statement" | "nestedStatements")) {
            return Ok(());
        }
        let is_name = node.is_node_named("qualifiedDataName") || node.is_node_named("dataName");
        for c in nodes(node) {
            // The name itself is looked at with its subscripts.
            if !(is_name && c.is_node_named("dataName")) {
                self.functions_in(&c, false, out)?;
            }
        }
        if node.is_node_named("functionWithoutKeyword") {
            let name = node.child_named("functionName").map(|n| upper(&n)).unwrap_or_default();
            let p = &self.program.procedures;
            let found = (0..p.len()).find(|&i| p[i].is_section && p[i].name == name && self.program.signature(i).1.is_some());
            if let Some(i) = found {
                out.push((node.clone(), i, node.children_named("argument")));
            }
        }
        if is_name {
            let Ok(name) = self.name(node) else { return Ok(()) };
            if let Ok(Some(Target { program, definition: Definition::Procedure(i) })) = self.resolved(&name.node) {
                if program == self.id {
                    out.push((node.clone(), i, name.subscripts));
                }
            }
        }
        Ok(())
    }

    /// PERFORM of a parameterized section: format 4 in GUID-FF194F09, or the section as a
    /// function (GUID-7241BE36). `returning`: where the value goes, and its node.
    pub fn perform_section(
        &mut self,
        section: ProcedureId,
        given: Vec<Given>,
        returning: Option<(Place, Rc<Tree>)>,
        s: &Rc<Tree>,
        caller: Option<ProcedureId>,
        is_function: bool,
    ) -> Result<()> {
        let program = self.program;
        let name = program.procedures[section].name.clone();
        let header = program.procedures[section].node.child_named("sectionParameters");
        let written = header.as_ref().map_or(0, |h| h.children_named("sectionParameter").len());
        let (params, returned) = program.signature(section);
        if params.len() != written {
            let text = format!("not supported: PERFORM of {name}, as a parameter of it has no type, which HRLHLHPDF601 {MANUAL} asks for");
            return error(s, text);
        }
        if given.len() > params.len() {
            return error(s, format!("{name} has {} parameters, but {} arguments are given", params.len(), given.len()));
        }
        // The section itself, or one in it, performs it.
        let all = self.performed(section, section);
        let is_again = caller.is_some_and(|c| all.contains(&c) || program.procedures[c].section.is_some_and(|s| all.contains(&s)));
        let is_own = |place: &Place| {
            place.item.is_some_and(|i| program.locals.iter().any(|l| l.item == program.record_of(i) && l.block.is_some_and(|b| all.contains(&b))))
        };
        let mut passes = Vec::new();
        for (n, param) in params.iter().enumerate() {
            let LocalRole::Parameter { passing, default } = &param.role else { continue };
            let to = self.local_place(param.item)?;
            let pname = to.name.clone();
            match (given.get(n), passing) {
                (None, _) => {
                    let Some(default) = default else { return error(s, format!("{name} needs an argument for {pname}")) };
                    let value = self.value_of(default)?;
                    let temp = self.section_argument(&to, value, default)?;
                    passes.push(Pass::Value(temp, to));
                }
                (Some(Given::Value(value, node)), Passing::Value) => {
                    let temp = self.section_argument(&to, value.clone(), node)?;
                    passes.push(Pass::Value(temp, to));
                }
                (Some(Given::Place(place, _, node)), Passing::Value) => {
                    let temp = self.section_argument(&to, Value::Operand(Operand::Item(place.clone())), node)?;
                    passes.push(Pass::Value(temp, to));
                }
                (Some(Given::Value(_, node)), _) if is_function => {
                    let text = format!("not supported: {pname} of {name} is BY REFERENCE, so {name} can only be performed as a function with an item for it");
                    return error(node, text);
                }
                (Some(Given::Value(value, node)), _) => {
                    let Value::Operand(Operand::Item(place)) = value else {
                        return error(node, format!("{pname} of {name} is BY REFERENCE, so it needs an item"));
                    };
                    passes.push(self.reference(place.clone(), Passing::Reference, node, &name, to, is_again, &is_own)?);
                }
                (Some(Given::Place(place, how, node)), _) => {
                    passes.push(self.reference(place.clone(), *how, node, &name, to, is_again, &is_own)?);
                }
            }
        }
        // Where the reference goes.
        let pointers: Vec<(Place, Place)> = passes
            .iter()
            .filter_map(|p| match p {
                Pass::Point(to, at) => Some((to.clone(), at.clone())),
                Pass::Value(..) => None,
            })
            .map(|(to, at)| {
                let pointer = match to.item.and_then(|i| self.records.get(&i)) {
                    Some(&(Area::Based(b), _)) => self.based[b].pointer.clone(),
                    _ => unreachable!("a parameter BY REFERENCE is a based record"),
                };
                (pointer, at)
            })
            .collect();
        // A parameterized section performed with arguments, or used as a function, is a PERFORM of the section itself:
        // the statement enters it, and its start is counted.
        self.enters(section);
        let frame = self.frame(section, section);
        self.add(Operation::SaveFrame(frame), s);
        for p in passes {
            if let Pass::Value(temp, to) = p {
                self.add(Operation::Move { from: Operand::Item(temp), to: vec![to] }, s);
            }
        }
        for (pointer, at) in pointers {
            self.add(Operation::Point { to: vec![pointer], at: Address::Of(at) }, s);
        }
        let again = self.block();
        self.end(End::Perform { first: self.starts[section], last: section, then: again, again: true }, s, again);
        self.back_at(s);
        match (returning, returned) {
            (Some((target, node)), Some(returned)) => {
                let returned = self.local_place(returned.item)?;
                let transfer = self.sections.transfers[&section].clone();
                self.add(Operation::Move { from: Operand::Item(returned), to: vec![transfer.clone()] }, s);
                self.add(Operation::RestoreFrame(frame), s);
                if is_function {
                    self.add(Operation::Move { from: Operand::Item(transfer), to: vec![target] }, s);
                } else {
                    self.move_to(Operand::Item(transfer), vec![(target, node)], s)?;
                }
            }
            (Some((_, node)), None) => return error(&node, format!("{name} gives nothing back, as it has no RETURNING")),
            (None, _) => self.add(Operation::RestoreFrame(frame), s),
        }
        Ok(())
    }

    /// An argument BY REFERENCE or BY CONTENT.
    #[allow(clippy::too_many_arguments)]
    fn reference(
        &mut self,
        place: Place,
        how: Passing,
        node: &Rc<Tree>,
        name: &str,
        to: Place,
        is_again: bool,
        is_own: &dyn Fn(&Place) -> bool,
    ) -> Result<Pass> {
        if self.is_any_length(&place) {
            return error(node, format!("not supported: {}, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an item with a length and pass that", place.name));
        }
        if is_own(&place) {
            let text = format!(
                "not supported: {} is passed BY {} to {name}, whose own item it is, so performing it again would change it; \
                 GUID-FF194F09 {MANUAL} does not tell what it is then",
                place.name,
                if how == Passing::Content { "CONTENT" } else { "REFERENCE" }
            );
            return error(node, text);
        }
        if how == Passing::Content {
            if is_again {
                let text = format!("not supported: BY CONTENT to {name} from {name} itself, as its copy would be changed by the PERFORM in it");
                return error(node, text);
            }
            let copy = Place { item: None, kind: Rc::new(Kind::Text), subscripts: Vec::new(), cut: None, slides: None, part: None, ..self.temporary("(content)", place.size, crate::lower::Lifetime::Statement) };
            let from = Place { kind: Rc::new(Kind::Text), ..place };
            self.add(Operation::Move { from: Operand::Item(from), to: vec![copy.clone()] }, node);
            return Ok(Pass::Point(to, copy));
        }
        Ok(Pass::Point(to, self.with_length(place, Length::Passed, node)?))
    }

    /// PERFORM with arguments, or with RETURNING (GUID-FF194F09). The section says how each
    /// is passed, if the statement says otherwise (GUID-B798A606, example 6).
    pub fn perform_with_arguments(&mut self, names: &[ProcedureId], args: &Rc<Tree>, s: &Rc<Tree>, caller: Option<ProcedureId>) -> Result<()> {
        let [section] = names else { return unsupported(s) };
        if !self.program.is_parameterized(*section) {
            let name = &self.program.procedures[*section].name;
            return error(s, format!("{name} is not a parameterized section, so PERFORM cannot give it arguments"));
        }
        let mut given = Vec::new();
        for a in args.children_named("sectionArgument") {
            let words: Vec<String> = a.child_tokens().iter().map(|t| t.text().trim().to_ascii_uppercase()).collect();
            let how = match () {
                _ if words.iter().any(|w| w == "REFERENCE") => Passing::Reference,
                _ if words.iter().any(|w| w == "CONTENT") => Passing::Content,
                _ => Passing::Value,
            };
            let Some(value) = a.child_named("argument") else { return unsupported(&a) };
            let v = self.value_of(&value)?;
            given.push(match (how, v) {
                (Passing::Value, v) => Given::Value(v, value),
                (how, Value::Operand(Operand::Item(place))) => Given::Place(place, how, value),
                _ => return error(&value, format!("{} is passed BY REFERENCE or BY CONTENT, so it has to be an item", upper(&value))),
            });
        }
        let returning = match args.child_named("identifier") {
            Some(id) => Some((self.target(&id)?, id)),
            None => None,
        };
        self.perform_section(*section, given, returning, s, caller, false)
    }

    /// The value of a parameter, before the PERFORM.
    fn section_argument(&mut self, to: &Place, value: Value, node: &Rc<Tree>) -> Result<Place> {
        let temp = Place { item: None, kind: to.kind.clone(), subscripts: Vec::new(), cut: None, slides: None, part: None, ..self.temporary("(argument)", to.size, crate::lower::Lifetime::Statement) };
        match value {
            Value::Operand(o) => self.move_to(o, vec![(temp.clone(), node.clone())], node)?,
            Value::Expression(e) if matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) => self.assign(temp.clone(), e, node),
            Value::Expression(_) => return error(node, format!("{} is not a number, so it cannot get an arithmetic expression", to.name)),
            Value::Address(_) => return error(node, format!("{} is not a pointer", to.name)),
        }
        Ok(temp)
    }

    /// A value after `=`, in a header or DECLARE.
    pub(crate) fn value_of(&self, node: &Rc<Tree>) -> Result<Value> {
        let mut n = node.clone();
        loop {
            match self.value(&n) {
                Ok(v) => return Ok(v),
                Err(e) => match only(&n) {
                    Ok(inner) => n = inner,
                    Err(_) => return Err(e),
                },
            }
        }
    }

    /// DECLARE: the items get their values, if there are any (GUID-E7356F19).
    pub fn declare_locals(&mut self, s: &Rc<Tree>) -> Result<()> {
        let program = self.program;
        let declared: Vec<&sem::BlockLocal> =
            program.locals.iter().filter(|l| matches!(&l.role, LocalRole::Declared { statement, .. } if Rc::ptr_eq(statement, s))).collect();
        let names = s.children_named("dataName");
        if program.settings_at(s).declare_in_local_storage && (0..program.procedures.len()).any(|i| program.is_parameterized(i)) {
            return error(s, "not supported: DECLARE\"1\" in a program with parameterized sections, as GUID-7A717371 says");
        }
        if declared.len() != names.len() {
            let text = "not supported: DECLARE without AS, or of a table: GUID-E7356F19 of Visual COBOL 9.0 only tells of these in managed COBOL";
            return error(s, text);
        }
        for local in declared {
            let LocalRole::Declared { value: Some(value), .. } = &local.role else { continue };
            let to = self.local_place(local.item)?;
            match self.value_of(value)? {
                Value::Operand(o) => self.move_to(o, vec![(to, value.clone())], s)?,
                Value::Expression(e) if matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) => self.assign(to, e, s),
                _ => return unsupported(value),
            }
        }
        Ok(())
    }
}

/// In order, without overlaps.
fn merged(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.retain(|r| r.start < r.end);
    ranges.sort_by_key(|r| r.start);
    let mut out: Vec<Range<usize>> = Vec::new();
    for r in ranges {
        match out.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => out.push(r),
        }
    }
    out
}

/// Each range wholly in the storage of the call or wholly outside it: a range of a frame can hold both places of each call
/// and places of the program, as the window of a section does, and the ways take a range from the storage of the one its first
/// byte is in (T1350).
fn split(ranges: Vec<Range<usize>>, local: &[Range<usize>]) -> Vec<Range<usize>> {
    let (mut inside, mut outside): (Vec<Range<usize>>, Vec<Range<usize>>) = (Vec::new(), Vec::new());
    for r in ranges.into_iter().filter(|r| r.start < r.end) {
        let mut at = r.start;
        for l in local.iter().filter(|l| l.start < r.end && l.end > r.start) {
            if l.start > at {
                outside.push(at..l.start.min(r.end));
            }
            let (start, end) = (at.max(l.start), r.end.min(l.end));
            if start < end {
                inside.push(start..end);
                at = end;
            }
        }
        if at < r.end {
            outside.push(at..r.end);
        }
    }
    let mut out = merged(inside);
    out.extend(merged(outside));
    out
}

#[cfg(test)]
mod tests {
    use super::{split, Ways};

    /// A frame range is wholly in the storage of the call or wholly in the memory of the program: a window of a section can
    /// span places of each call and places of the program (T1350).
    #[test]
    fn frame_ranges_are_wholly_local_or_shared() {
        let local = vec![2..4, 6..8];
        let out = split(vec![0..10], &local);
        for r in &out {
            let inside = local.iter().any(|l| l.start <= r.start && r.end <= l.end);
            let outside = (r.start..r.end).all(|a| !local.iter().any(|l| l.contains(&a)));
            assert!(inside || outside, "a range spans both: {r:?} of {out:?}");
        }
        for piece in [0..2, 2..4, 4..6, 6..8, 8..10] {
            assert!(out.contains(&piece), "{piece:?} of {out:?}");
        }
    }

    /// Each question looks at each procedure once, with 3,000 procedures of which each has ten GO TOs back and forth and a
    /// PERFORM of many others: 30,000 ways, not one for each way and procedure.
    #[test]
    fn ways_are_followed_once() {
        let n = 3000;
        let from = |p: usize| (0..10).map(|k| (p * 7 + k * 311) % n..n - 1).chain([p / 2..p]).collect();
        let ways = Ways { from: (0..n).map(|p| if p == n - 1 { Some(vec![]) } else { Some(from(p)) }).collect() };
        let (comes, looked_at) = ways.come_to(&[1..2], n - 1);
        assert!(!comes);
        assert!(looked_at > n && looked_at <= 1 + n * 12, "{looked_at}");
        assert!(ways.come_to(&[1..2], 5).0);
        // What can go anywhere comes to all.
        let ways = Ways { from: vec![Some(vec![1..2]), None, Some(vec![])] };
        assert!(ways.come_to(&[0..1], 2).0 && !ways.come_to(&[2..3], 0).0);
    }
}

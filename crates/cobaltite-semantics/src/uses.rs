//! Fifth pass: where data items are given a value, and where it is used.
//!
//! Each [`Reference`] to an item, or to a condition name of one, gives a
//! [`Use`], classified by the statement it is in. Others come from what a
//! statement does without naming the item, such as setting the FILE STATUS.
//! From these follow the values which are never used, and the items which are
//! used without one.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;

use crate::calls::{ArgumentId, Depends, Effect, Pending};
use crate::flow::{Flow, StepId, StepKind};
use crate::given::Way;
use crate::moved_use::{MovedUses, Ways};
use crate::syntax::*;
use crate::*;

pub use cobaltite_core::data::Access;

/// A place where a data item is used; by its own name or that of one of its
/// condition names.
#[derive(Clone, Debug)]
pub struct Use {
    pub item: ItemId,
    pub access: Access,
    /// The name, or the text it is in.
    pub node: Rc<Tree>,
    /// The program it is in: that of the item, or one which that contains.
    pub program: ProgramId,
    /// The statement, as a step of that program's [`Flow`].
    pub step: Option<StepId>,
    /// The statement does not name it, but something in the data or the
    /// environment division does, or it is SQLCODE.
    pub implicit: bool,
    /// The item may also keep the value it had, as the records of a file when a READ fails, or
    /// what a PERFORM varies when it is done.
    pub may_keep: bool,
    /// For [`Access::Any`]: it is passed by reference to another program.
    pub argument: Option<ArgumentId>,
    /// For [`Access::Any`]: what is called by the statement gets its value and may give it another one, but does not keep its
    /// address: a stored procedure or a block of PL/SQL, a method of INVOKE, what gives the result of a CALL of RM/COBOL.
    pub in_out: bool,
    /// The statement gives ADDRESS OF the item another address, which nothing here tells: `SET(ADDRESS OF X)` of EXEC CICS,
    /// `EXEC CICS ADDRESS CWA(ADDRESS OF X)`. `Some(false)` if the program may go on without it, as after RESP.
    pub new_address: Option<bool>,
    /// A write which graph, lint and check tell of the data flow and no refusal asks: what is new in telling the flow stops no
    /// program (design/reads.md). The forbidden writes of an item with CONSTANT do not look at it.
    pub told_only: bool,
}

pub(crate) fn analyze(model: &mut Model, options: &Options) {
    let mut found: Vec<Vec<Use>> = model.programs.iter().map(|_| Vec::new()).collect();
    let (mut files, mut screens) = (HashMap::new(), HashMap::new());
    let mut of_indexes: Vec<(ProgramId, Use)> = Vec::new();
    for id in 0..model.programs.len() {
        of_indexes.extend(Finder::new(model, id, &mut found, (&mut files, &mut screens), options).run());
    }
    let complete: Vec<bool> = model.programs.iter().map(|p| p.flow.complete && p.gaps.is_empty()).collect();
    let all_complete = complete.iter().all(|&c| c);
    crate::counts::add_counts(model, &mut found);
    for (p, uses) in model.programs.iter_mut().zip(found) {
        p.uses = uses;
        p.index_uses.clear();
    }
    for (program, u) in of_indexes {
        model.programs[program].index_uses.push(u);
    }
    let first: Vec<Option<bool>> = (0..model.programs.len()).map(|id| crate::prototypes::header_is_first(model, id)).collect();
    let mut parcels = Vec::new();
    for id in 0..model.programs.len() {
        let names = calls::names_in_items(model, id, options);
        parcels.push(calls::parcels(model, id));
        let p = &mut model.programs[id];
        let mut unknown = Vec::new();
        let told: Vec<String> = names.iter().map(|(found, _)| found.as_ref().map(|(names, _)| calls::as_told(p, names).join(", ")).unwrap_or_default()).collect();
        for ((c, (to, wanted)), told) in p.calls.iter_mut().zip(names).zip(told) {
            c.wanted = wanted;
            match to {
                Ok((to, None)) => c.to = calls::in_capitals(&to),
                // Which program a transaction starts is not in the sources.
                Err(_) | Ok((_, Some(_))) if c.is_transaction => c.to.clear(),
                Ok((candidates, Some(why))) if !candidates.is_empty() => {
                    c.to.clear();
                    let text = format!("the programs which {} names are not all known: {why}; it can name {told}", c.text);
                    unknown.push((c.place.clone(), text));
                    (c.unknown, c.candidates) = (Some(why), calls::in_capitals(&candidates));
                }
                Err(why) | Ok((_, Some(why))) => {
                    c.to.clear();
                    unknown.push((c.place.clone(), format!("the programs which {} names are not known: {why}", c.text)));
                    c.unknown = Some(why);
                }
            }
        }
        for (node, text) in unknown {
            p.issue(Certainty::Remark, crate::remarks::UNKNOWN_PROGRAM, &node, text);
        }
    }
    // A program in another one can give away a GLOBAL item of that, so this is known of all of them first.
    let given = crate::given::find(model);
    for (p, (gives_away, can_leave)) in model.programs.iter_mut().zip(given) {
        (p.gives_away, p.can_leave) = (gives_away, can_leave);
    }
    let ways = crate::given::ways(model);
    let outer: Vec<_> = (0..model.programs.len()).map(|id| parameters_of_others(model, id)).collect();
    for (p, told) in model.programs.iter_mut().zip(outer) {
        for (node, text) in told {
            p.issue(Certainty::Unsure, ids::CALLS_PARAMETER, &node, text);
        }
    }
    let moved = crate::counts::moved(model);
    for (id, (takes, changes)) in parcels.into_iter().enumerate() {
        let p = &mut model.programs[id];
        let headers = calls::headers(p, id);
        let judge = Judge::new(p, id, all_complete, options, &ways[id], &moved[id]);
        let of = |item: ItemId, step: StepId, by_value: bool| judge.effect(item, step, by_value, &headers);
        let mut entries: Vec<calls::Entry> = headers.iter().map(|h| calls::entry(p, h, first[id], &of)).collect();
        for e in entries.iter_mut().filter(|e| e.by_cics) {
            (e.takes, e.changes) = (takes.clone(), changes.clone());
        }
        let (mut remarks, mut pending) = (Vec::new(), Vec::new());
        if complete[id] && !p.flow.entries.is_empty() {
            (remarks, pending) = judge.remarks();
        }
        p.entries = entries;
        p.pending = pending;
        for (node, rule, text) in remarks {
            p.issue(Certainty::Remark, rule, &node, text);
        }
    }
}

/// The names in the header of a program, and in USING, GIVING or RETURNING of its ENTRY statements, which find an item of a program around
/// it. That is no parameter of this one ([`calls::headers`]), so nothing is known of what is done with the argument, and it is told.
fn parameters_of_others(model: &Model, id: ProgramId) -> Vec<(Rc<Tree>, String)> {
    let p = &model.programs[id];
    let of = |r: &Reference| {
        let Outcome::Resolved(Target { program, definition: Definition::Item(_) }) = r.outcome else { return None };
        if program == id {
            return None;
        }
        let after = match r.node.ancestor("header") {
            Some(header) if header.parent().is_some_and(|d| d.is_node_named("procedureDivision")) => {
                let is_in_header = |n: &Rc<Tree>| n.parent().is_some_and(|above| Rc::ptr_eq(&above, &header));
                let phrase = std::iter::successors(Some(r.node.clone()), |n| n.parent()).find(is_in_header)?;
                phrase.tokens().iter().find(|t| counts(t))?.text().to_uppercase()
            }
            _ => {
                let entry = r.node.parent().filter(|e| e.is_node_named("entryStatement"))?;
                let before = keywords_before(&entry, &r.node);
                let word = before.split(' ').rfind(|w| ["USING", "GIVING", "RETURNING"].contains(w))?;
                format!("{word} of ENTRY")
            }
        };
        let (name, outer) = (name_of(&r.node), &model.programs[program].name);
        let text = format!("{name} after {after} is an item of {outer}, a program around {0}: what {0} does with its argument is not known", p.name);
        Some((r.node.clone(), text))
    };
    p.references.iter().filter_map(of).collect()
}

/// The items which an INITIALIZE with REPLACING, or with VALUE and without DEFAULT, gives a value in the item that it names, each
/// with whether it surely does; and any INITIALIZE of a group in which an item keeps its value for the CONSTANT of its type. `None`
/// for other statements: they are for all of what is named.
fn initialized_by_category(model: &Model, t: Target, node: &Rc<Tree>) -> Option<Vec<(ItemId, bool)>> {
    let Definition::Item(item) = t.definition else { return None };
    let path = path(node);
    let statement = path.first().filter(|s| s.is_node_named("initializeStatement"))?;
    let is_by_category = (statement.has_child("replacing") || statement.has_child("toValue")) && !statement.has_child("toDefault");
    let is_target = path.get(1).is_some_and(|n| n.is_node_named("identifier")) && access(node) == Access::Write;
    let p = &model.programs[t.program];
    (is_target && (is_by_category || has_constant_in(p, item))).then(|| crate::initialize::initialized(p, item, statement))
}

/// Whether an item in this group keeps its value for the CONSTANT of its type.
fn has_constant_in(p: &Program, group: ItemId) -> bool {
    let mut waiting = p.items[group].children.clone();
    while let Some(i) = waiting.pop() {
        if p.items[i].keeps_constant {
            return true;
        }
        waiting.extend(&p.items[i].children);
    }
    false
}

// -- finding the uses --------------------------------------------------------

/// The items which something sets or looks at without naming them.
#[derive(Default)]
struct Behind {
    /// By SQL statements.
    sqlcode: Vec<Named>,
    /// The flags of the ORACA, which the run-time library of Pro*COBOL reads at SQL statements.
    flags: Vec<Named>,
    /// By ACCEPT: the CRT STATUS, and the CURSOR.
    accept: Vec<(Named, Access)>,
}

/// The same for the statements of a file.
#[derive(Default)]
struct OfFile {
    status: Vec<Named>,
    /// With the name of the file, for the operating system.
    at_open: Vec<Named>,
    /// The keys, the length of a record and so on. Whether it is set or used depends on how the
    /// file is read and written: [`Finder::role`].
    others: Vec<FileItem>,
}

/// An item which a clause of a file names.
#[derive(Clone)]
struct FileItem {
    named: Named,
    role: Role,
    /// The name of the split key which it is a part of.
    split: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// RECORD KEY.
    Prime,
    Alternate,
    Relative,
    /// RECORD VARYING DEPENDING ON.
    Size,
    /// In LINAGE.
    Page,
    Other,
}

/// What a statement for a file does with one of its items.
enum Deed {
    Is(Access),
    /// Gives it a value if it succeeds.
    MaySet,
    /// The same, told of the flow alone: no refusal asks it ([`Use::told_only`]).
    MaySetTold,
    /// Nothing but what the statement says of it by its name.
    Named,
}

type Named = (Target, Rc<Tree>);

/// An entry of the SCREEN SECTION, with the items which its clauses name.
struct ScreenEntry {
    level: u32,
    /// The node of its name.
    name: Option<*const Tree>,
    items: Vec<(Named, OnScreen)>,
}

/// What DISPLAY and ACCEPT of an entry of the SCREEN SECTION do with an item which it names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OnScreen {
    /// FROM: DISPLAY shows it (HRLHLHPDF50C).
    Shown,
    /// TO: ACCEPT gives it what is typed (HRLHLHPDF50T).
    Typed,
    /// USING: both (HRLHLHPDF50W).
    Both,
    /// In another clause, such as LINE, or in a subscript: both read it.
    Placed,
}

struct Finder<'a> {
    model: &'a Model,
    id: ProgramId,
    found: &'a mut Vec<Vec<Use>>,
    /// Also of the programs before this one, which may contain it.
    files: &'a mut HashMap<(ProgramId, usize), OfFile>,
    /// The same for the entries of the SCREEN SECTION, in their order.
    screens: &'a mut HashMap<ProgramId, Vec<ScreenEntry>>,
    options: &'a Options,
    behind: Behind,
    references: HashMap<*const Tree, &'a Outcome>,
    /// The same, as there can be several names in a token of HTML.
    by_name: HashMap<(*const Tree, &'a str), &'a Outcome>,
    /// Those of the statements.
    steps: HashMap<*const Tree, StepId>,
    /// For PERFORM: what comes after each round.
    rounds: HashMap<StepId, StepId>,
    /// Where SQL cursors are opened.
    opened: HashMap<String, Vec<StepId>>,
    /// The prepared statements of dynamic SQL in the file which give no host variable of USING a value.
    only_reads: HashSet<String>,
    /// The prepared statement of each cursor declared `FOR` it.
    cursor_statements: HashMap<String, String>,
    arguments: HashMap<*const Tree, ArgumentId>,
    /// [MF] The names of the pointers which are dereferenced.
    pointers: HashSet<*const Tree>,
    /// [MF] By what stands for the storage at the address in a pointer: the pointer.
    dereferenced: HashMap<*const Tree, Vec<Rc<Tree>>>,
    /// The uses of index-names, with the program which has the table.
    of_indexes: Vec<(ProgramId, Use)>,
}

/// Where we are.
#[derive(Clone, Copy, Default)]
struct Site<'t> {
    step: Option<StepId>,
    /// The file, in its SELECT statement or description.
    file: Option<usize>,
    clause: &'t str,
    /// The item which a PERFORM varies, after a round: whether it always gets a value there.
    varied: Option<bool>,
}

impl<'a> Finder<'a> {
    fn new(
        model: &'a Model,
        id: ProgramId,
        found: &'a mut Vec<Vec<Use>>,
        (files, screens): (&'a mut HashMap<(ProgramId, usize), OfFile>, &'a mut HashMap<ProgramId, Vec<ScreenEntry>>),
        options: &'a Options,
    ) -> Finder<'a> {
        let p = &model.programs[id];
        let references = p.references.iter().map(|r| (Rc::as_ptr(&r.node), &r.outcome)).collect();
        let by_name = p.references.iter().map(|r| ((Rc::as_ptr(&r.node), r.name.as_str()), &r.outcome)).collect();
        let (mut steps, mut rounds, mut opened) = (HashMap::new(), HashMap::new(), HashMap::new());
        for (i, s) in p.flow.steps.iter().enumerate() {
            if let StepKind::Round(of) = s.kind {
                // The first is that of a PERFORM itself: those after a function in it come later.
                rounds.entry(of).or_insert(i);
            }
            if let StepKind::Statement(n) = &s.kind {
                steps.insert(Rc::as_ptr(n), i);
                if let Some(cursor) = n.child_named("execSQLStatement").and_then(|e| embedded::opened_cursor(&e)) {
                    opened.entry(cursor).or_insert_with(Vec::new).push(i);
                }
            }
        }
        let mut prepared: HashMap<String, bool> = HashMap::new();
        let mut cursor_statements: HashMap<String, String> = HashMap::new();
        for s in model.programs.iter().flat_map(|p| &p.flow.steps) {
            let StepKind::Statement(n) = &s.kind else { continue };
            let Some(exec) = n.child_named("execSQLStatement") else { continue };
            if let Some((name, gives)) = embedded::prepared_statement(&exec, options.pro_cobol) {
                *prepared.entry(name).or_default() |= gives;
            }
            if let Some((cursor, statement)) = embedded::declared_prepared_cursor(&exec) {
                cursor_statements.insert(cursor, statement);
            }
        }
        let only_reads = prepared.into_iter().filter(|(_, gives)| !gives).map(|(name, _)| name).collect();
        let mut arguments = HashMap::new();
        for (c, call) in p.calls.iter().enumerate() {
            for (a, argument) in call.arguments.iter().flatten().enumerate() {
                arguments.extend(argument.name.as_ref().map(|n| (Rc::as_ptr(n), (c, a))));
            }
            arguments.extend(call.returned.as_ref().map(|n| (Rc::as_ptr(n), (c, calls::RETURNED))));
        }
        let pointers = p.dereferences.iter().map(|d| &d.pointer).chain(p.unknown_dereferences.iter().map(|d| &d.pointer)).map(Rc::as_ptr).collect();
        let mut dereferenced: HashMap<*const Tree, Vec<Rc<Tree>>> = HashMap::new();
        for (node, pointer) in p.dereferences.iter().map(|d| (&d.node, &d.pointer)).chain(p.unknown_dereferences.iter().map(|d| (&d.node, &d.pointer))) {
            dereferenced.entry(Rc::as_ptr(node)).or_default().push(pointer.clone());
        }
        Finder { model, id, found, files, screens, options, pointers, dereferenced, behind: Behind::default(), references, by_name, steps, rounds, opened, only_reads, cursor_statements, arguments, of_indexes: Vec::new() }
    }

    /// Gives the uses of the index-names.
    fn run(&mut self) -> Vec<(ProgramId, Use)> {
        let sizes: Vec<usize> = self.found.iter().map(|f| f.len()).collect();
        for name in ["SQLCA", "SQLCODE", "SQLSTATE", "ORACA"] {
            self.behind.sqlcode.extend(self.named(name));
        }
        // Pro*COBOL Programmer's Guide 10.2, 8-18 and 8-19.
        for name in ["ORACCHF", "ORADBGF", "ORAHCHF", "ORASTXTF"] {
            self.behind.flags.extend(self.named(name));
        }
        let unit = self.model.programs[self.id].node.clone();
        self.walk(&unit, Site::default());
        for (found, from) in self.found.iter_mut().zip(sizes) {
            counters(found, from);
        }
        std::mem::take(&mut self.of_indexes)
    }

    /// The items with a name, in this program or those which contain it.
    fn named(&self, name: &str) -> Vec<Named> {
        let mut out = Vec::new();
        let mut program = Some(self.id);
        while let Some(id) = program {
            let p = &self.model.programs[id];
            for &definition in p.names.get(name).into_iter().flatten() {
                if let (Definition::Item(_), Some(node)) = (definition, p.name_node(definition)) {
                    out.push((Target { program: id, definition }, node.clone()));
                }
            }
            program = p.parent;
        }
        out
    }

    fn walk(&mut self, node: &Rc<Tree>, place: Site) {
        node.children().iter().filter(|c| c.is_node()).for_each(|c| self.visit(node, c, place));
    }

    /// One of the nodes in a node.
    fn visit(&mut self, node: &Rc<Tree>, c: &Rc<Tree>, place: Site) {
        // [MF] The storage at the address in a pointer (la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0): the pointer is
        // read, whatever is done with that storage.
        let is_of_dereference = || node.parent().is_some_and(|n| n.is_node_named("pointerDereference"));
        if self.pointers.contains(&Rc::as_ptr(c)) || c.is_node_named("typedefName") && is_of_dereference() {
            return;
        }
        for pointer in self.dereferenced.get(&Rc::as_ptr(c)).cloned().unwrap_or_default() {
            if let Some(Outcome::Resolved(t)) = self.references.get(&Rc::as_ptr(&pointer)) {
                self.add(*t, Access::Read, &pointer, place.step);
            }
        }
        if let Some(&outcome) = self.references.get(&Rc::as_ptr(c)) {
            // Qualifiers only say which item is meant; unless it is an
            // object, of which the property is used.
            let only_qualifies = node.is_node_named("qualifier")
                || member_after(c).is_some_and(|m| matches!(self.references.get(&Rc::as_ptr(&m)), Some(Outcome::Resolved(_) | Outcome::Ambiguous(_))));
            if !only_qualifies || self.is_object(outcome) {
                self.reference(c, outcome, place);
            }
            // DATA at an address, which can be modified.
            for form in c.children().iter().filter(|_| c.is_node_named("pointerDereference")) {
                form.children_named("referenceModifier").iter().for_each(|m| self.visit(form, m, place));
            }
            return;
        }
        let p = &self.model.programs[self.id];
        let name = c.name().unwrap_or_default().to_string();
        let mut place = place;
        match name.as_str() {
            "identificationDivision" => return,
            _ if is_unit(c) => return,
            // These say where an item is, and how a table is sorted.
            "redefinesClause" | "renamesClause" | "keyIs" | "indexedBy" => return,
            "statement" => {
                place.step = self.steps.get(&Rc::as_ptr(c)).copied().or(place.step);
            }
            // Evaluated after the first round, when the loop may have set it.
            "by" if matches!(node.name(), Some("varying" | "after")) => place.step = self.round(place.step),
            "until" if tests_after(c) => place.step = self.round(place.step),
            "selectStatement" => {
                place.file = p.files.iter().position(|f| f.select.as_ref().is_some_and(|s| Rc::ptr_eq(s, c)));
            }
            "fdFileDescriptionEntry" | "sdFileDescriptionEntry" => {
                let described = |f: &File| f.description.as_ref().is_some_and(|d| Rc::ptr_eq(d, c) || Rc::ptr_eq(d, node));
                place.file = p.files.iter().position(described);
            }
            "recordKeyClause" | "alternateRecordKeyClause" | "relativeKeyClause" | "acuRelativeKey" | "recordIsVaryingClause" | "linageClause" | "fileStatusClause" | "assignClause" | "valueOfFileId" | "crtStatusIs" | "cursorIs" | "occursClause" | "reportSection" => {
                place.clause = &name;
            }
            "execSQLStatement" | "execCICSStatement" | "execHTMLStatement" => {
                self.embedded(c, place);
                return;
            }
            "screenDescriptionEntry" => {
                place.clause = &name;
                let level = c.child_named("levelNumber").and_then(|l| text_of(&l).trim().parse().ok()).unwrap_or(1);
                let entry = ScreenEntry { level, name: c.child_named("screenName").map(|n| Rc::as_ptr(&n)), items: Vec::new() };
                self.screens.entry(self.id).or_default().push(entry);
            }
            "screenFromClause" | "screenToClause" | "screenUsingClause" => place.clause = &name,
            "acceptScreenFormat" | "acceptFromWindow" if self.is_on_screen(c) => {
                let items: Vec<(Named, Access)> =
                    self.behind.accept.iter().map(|((t, n), a)| ((*t, n.clone()), *a)).collect();
                for (item, access) in items {
                    self.implicit(&[item], access, place.step);
                }
            }
            _ => {}
        }
        self.walk(c, place);
        // After each round what comes BY is added to the item ([MF] HRLHLHPDFB01).
        let varies = c.is_node_named("varying") && node.is_node_named("performStatement") || c.is_node_named("after") && node.is_node_named("varying");
        if let Some(item) = c.child_named("identifier").filter(|_| varies) {
            // The last one always, unless the condition comes first; the others when the one after them is done.
            let last = if c.is_node_named("varying") { !c.has_child("after") } else { node.children_named("after").last().is_some_and(|a| Rc::ptr_eq(a, c)) };
            let always = last && c.child_named("until").is_some_and(|u| !tests_after(&u));
            self.visit(c, &item, Site { step: self.round(place.step), varied: Some(always), ..place });
        }
    }

    fn round(&self, perform: Option<StepId>) -> Option<StepId> {
        perform.map(|p| self.rounds.get(&p).copied().unwrap_or(p))
    }

    fn is_object(&self, outcome: &Outcome) -> bool {
        matches!(outcome, Outcome::Resolved(Target { program, definition: Definition::Item(i) })
            if self.model.programs[*program].items[*i].usage == Usage::ObjectReference)
    }

    /// Whether what is called gets the storage of an item and can read it or give it a value, without being an argument whose
    /// use in the called program is looked at ([`Use::argument`]):
    /// - an argument of INVOKE BY REFERENCE, "both a sending and receiving operand" (HRLHLHPDF90D);
    /// - [MF] the item of `INVOKE A AS C`, which is the instance data of the method (18.2.2 of opfwin, Server Express 2.0);
    /// - [MF] the item after RETURNING or GIVING of INVOKE, which the item of the header has the storage of (HRLHLHDPF602);
    /// - [MF] an argument in the parentheses after a method, `OB::M(X)`, which is that of the same INVOKE
    ///   (HRLHLHCLANU045F009): see [`Self::is_method_argument`];
    /// - the item after GIVING of CALL with the rule `run.by-value = "giving-by-reference"`, as in RM/COBOL: "functionally the same as any
    ///   of the USING arguments" (Language Reference 12, p. 283).
    fn is_passed(&self, node: &Rc<Tree>) -> bool {
        let settings = &self.model.programs[self.id].settings;
        let path = path(node);
        let [statement, top, ..] = &path[..] else { return false };
        if let Some(i) = path.iter().rposition(|n| n.is_node_named("managedArguments") || n.is_node_named("index")) {
            return self.is_method_argument(node, &path, i);
        }
        if statement.is_node_named("invokeStatement") {
            return match access(node) {
                Access::Any => !path.iter().any(|n| n.is_node_named("addressOf") || n.is_node_named("pointedAt")) && (invoke_phrase(statement, top).is_some() || is_sent_to(statement, top)),
                Access::Write => settings.passes_returning,
                _ => false,
            };
        }
        settings.rules.run.by_value == Some(cobaltite_rules::ByValue::GivingByReference) && statement.is_node_named("callStatement") && top.is_node_named("giving") && access(node) == Access::Write
    }

    /// Whether a name is the object reference OB of `INVOKE OB AS C "m"`, which is only read: in NetCOBOL AS names the class of the object
    /// (Language Reference V12.2, 11.3.3.3). Any other item there is the data of the method ([`Self::is_passed`]).
    fn is_object_sent(&self, t: Target, node: &Rc<Tree>) -> bool {
        let path = path(node);
        let [statement, top, ..] = &path[..] else { return false };
        let is_reference = matches!(t.definition, Definition::Item(i) if self.model.programs[t.program].items[i].usage == Usage::ObjectReference);
        is_reference && statement.is_node_named("invokeStatement") && is_sent_to(statement, top) && access(node) == Access::Any && !path.iter().any(|n| n.is_node_named("addressOf") || n.is_node_named("pointedAt"))
    }

    /// [MF] Whether a name in the parentheses at `path[at]` is an item given to a method which can give it a value: the
    /// method says how it takes it, and the invocation need not (`invoke type MyUtils::CheckByReference(a)`, GUID-6B8BB4BF
    /// of Enterprise Developer 11.0). Not BY VALUE, BY CONTENT or in an expression, and not the subscript of an item.
    fn is_method_argument(&self, node: &Rc<Tree>, path: &[Rc<Tree>], at: usize) -> bool {
        let Some(argument) = path.get(at + 1).filter(|a| a.is_node_named("managedArgument")) else { return false };
        let is_value = argument.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("VALUE") || t.text().eq_ignore_ascii_case("CONTENT"));
        let inside = |n: &Rc<Tree>| VALUES.iter().any(|v| n.is_node_named(v)) || ["addressOf", "pointedAt"].iter().any(|v| n.is_node_named(v));
        let is_base = path.iter().rev().nth(1).is_some_and(|n| n.is_node_named("qualifier")) || member_after(node).is_some();
        if is_value || is_base || measures(node) || path[at + 2..].iter().any(inside) {
            return false;
        }
        let is_item = |n: &Rc<Tree>| {
            let outcome = self.references.get(&Rc::as_ptr(n));
            outcome.is_some_and(|o| matches!(o, Outcome::Ambiguous(_)) || matches!(o, Outcome::Resolved(t) if matches!(t.definition, Definition::Item(_) | Definition::Condition(_))))
        };
        // `T(I)`, `SELF::T(I)` and `SELF::G(I)::X`: the name before the parentheses or one after them is an item.
        let owner = &path[at - 1];
        let is_member = owner.is_node_named("memberAccess");
        let (expression, own) = if is_member { (path.get(at.wrapping_sub(2)), owner) } else { (Some(owner), &path[at]) };
        let before = owner.children().into_iter().take_while(|c| !Rc::ptr_eq(c, &path[at])).filter(|c| c.is_node()).last();
        let named = before.and_then(|b| if is_member { Some(b) } else { first_below(&b, "dataName") });
        let after = expression.map(|e| e.children()).unwrap_or_default().into_iter().skip_while(|c| !Rc::ptr_eq(c, own)).skip(1);
        let after = after.filter_map(|c| if c.is_node_named("memberAccess") { c.child_named("memberName") } else { None });
        !named.into_iter().chain(after).any(|n| is_item(&n))
    }

    fn reference(&mut self, node: &Rc<Tree>, outcome: &Outcome, place: Site) {
        let (targets, certain): (&[Target], bool) = match outcome {
            Outcome::Resolved(t) => (std::slice::from_ref(t), true),
            Outcome::Ambiguous(all) => (all, false),
            _ => return,
        };
        let here = Here::of(node);
        let answer = here.answer();
        let used = match answer {
            Some(Answer::Uses(a)) => a,
            _ => Access::Any,
        };
        for &t in targets {
            if matches!(answer, Some(Answer::NoUse(_))) {
                continue;
            }
            if let Definition::Index(index) = t.definition {
                self.index_name(t.program, index, node, place, certain);
                continue;
            }
            if let (Definition::Other(other), true) = (t.definition, certain && place.step.is_some()) {
                self.screen(t.program, other, node, place.step);
            }
            if place.step.is_some() {
                self.file_of(t, node, place.step);
                self.searched(t, node, place.step);
                let known = certain && !self.is_argument(node);
                match self.corresponding(t, node) {
                    Some(items) if known => {
                        for (item, access) in items {
                            self.add(Target { program: t.program, definition: Definition::Item(item) }, access, node, place.step);
                        }
                    }
                    // What is done with it is up to the program which is called.
                    _ if self.arguments.get(&Rc::as_ptr(node)).is_some_and(|a| a.1 == calls::RETURNED) => self.add(t, Access::Any, node, place.step),
                    _ => {
                        if known && self.is_object_sent(t, node) {
                            self.add(t, Access::Read, node, place.step);
                            continue;
                        }
                        if known && self.is_passed(node) || certain && self.is_passed_to_function(node) {
                            let from = self.found[t.program].len();
                            self.add(t, Access::Any, node, place.step);
                            self.found[t.program][from..].iter_mut().for_each(|u| u.in_out = true);
                            continue;
                        }
                        if let Some(items) = initialized_by_category(self.model, t, node).filter(|_| known) {
                            for (item, is_sure) in items {
                                let from = self.found[t.program].len();
                                self.add(Target { program: t.program, definition: Definition::Item(item) }, Access::Write, node, place.step);
                                self.found[t.program][from..].iter_mut().for_each(|u| u.may_keep = !is_sure);
                            }
                            continue;
                        }
                        let mut access = if known { crate::prototypes::access(&self.model.programs[self.id], node, used) } else { Access::Any };
                        let is_dynamic = matches!(t.definition, Definition::Item(i) if access == Access::Length && has_dynamic_length(&self.model.programs[t.program], i));
                        if is_dynamic {
                            access = Access::Read;
                        }
                        // [MF] SET SIZE OF an item with DYNAMIC LENGTH sets its length, as UP and DOWN BY do (djy1776928851455);
                        // an array of managed COBOL, whose length cannot change, stays a write.
                        if matches!(t.definition, Definition::Item(_) if here.path.first().is_some_and(|s| s.is_node_named("setStatement")))
                        {
                            let is_set_size = here.number() == 1 && here.said(&["SIZE"]);
                            if is_set_size {
                                let dynamic = matches!(t.definition, Definition::Item(i) if has_dynamic_length(&self.model.programs[t.program], i));
                                if access == Access::Update && !dynamic {
                                    access = Access::Write;
                                }
                            }
                        }
                        if let Some(always) = place.varied.filter(|_| access == Access::Write) {
                            let from = self.found[t.program].len();
                            self.add(t, Access::Update, node, place.step);
                            self.found[t.program][from..].iter_mut().for_each(|u| u.may_keep = !always);
                        } else {
                            // The old contents are on the screen before anything is typed.
                            if access == Access::Write && self.shows_old_contents(node) {
                                self.implicit(&[(t, node.clone())], Access::Read, place.step);
                            }
                            let from = self.found[t.program].len();
                            self.add(t, access, node, place.step);
                            if is_told_only(&here) {
                                self.found[t.program][from..].iter_mut().for_each(|u| u.told_only = true);
                            }
                            if keeps_value(&here) {
                                self.found[t.program][from..].iter_mut().for_each(|u| u.may_keep = true);
                            }
                        }
                    }
                }
                continue;
            }
            let named = (t, node.clone());
            match (place.clause, place.file) {
                // The table's length is taken from it wherever the table is used.
                ("occursClause" | "reportSection", _) => {
                    self.add(t, Access::Read, node, None);
                    // The clause also counts in the copies of the table.
                    for copy in self.copies(t) {
                        self.add(copy, Access::Read, node, None);
                    }
                }
                (clause @ ("screenDescriptionEntry" | "screenFromClause" | "screenToClause" | "screenUsingClause"), _) => {
                    let is_inside = ["subscript", "referenceModifier"].iter().any(|n| node.ancestor(n).is_some());
                    let role = match clause {
                        "screenFromClause" if !is_inside => OnScreen::Shown,
                        "screenToClause" if !is_inside => OnScreen::Typed,
                        "screenUsingClause" if !is_inside => OnScreen::Both,
                        _ => OnScreen::Placed,
                    };
                    if let Some(entry) = self.screens.get_mut(&self.id).and_then(|all| all.last_mut()) {
                        entry.items.push((named, role));
                    }
                    self.add(t, Access::Any, node, None);
                }
                ("crtStatusIs", _) => self.behind.accept.push((named, Access::Write)),
                ("cursorIs", _) => self.behind.accept.push((named, Access::ReadWrite)),
                (clause, Some(f)) => {
                    let p = &self.model.programs[self.id];
                    let is_file_id = p.named_by_file_id(&p.files[f]).is_some();
                    let of_file = self.files.entry((self.id, f)).or_default();
                    match clause {
                        "fileStatusClause" => of_file.status.push(named),
                        "assignClause" | "valueOfFileId" if (clause == "valueOfFileId") == is_file_id => of_file.at_open.push(named),
                        // It does not name the file: the other clause does.
                        "assignClause" | "valueOfFileId" => {}
                        _ => {
                            let role = match clause {
                                "recordKeyClause" => Role::Prime,
                                "alternateRecordKeyClause" => Role::Alternate,
                                "relativeKeyClause" | "acuRelativeKey" => Role::Relative,
                                "recordIsVaryingClause" => Role::Size,
                                "linageClause" => Role::Page,
                                _ => Role::Other,
                            };
                            of_file.others.push(FileItem { named, role, split: split_key(node) });
                        }
                    }
                }
                _ => self.add(t, Access::Any, node, None),
            }
        }
    }

    /// Where a type with this item is used.
    fn copies(&self, t: Target) -> Vec<Target> {
        let Definition::Item(item) = t.definition else { return Vec::new() };
        let of = Some((t.program, item));
        let programs = self.model.programs.iter().enumerate();
        programs
            .flat_map(|(program, p)| {
                let items = p.items.iter().enumerate().filter(move |(_, x)| x.copy_of == of);
                items.map(move |(i, _)| Target { program, definition: Definition::Item(i) })
            })
            .collect()
    }

    /// For a group of which a CORRESPONDING phrase uses only the items which
    /// the other group has as well: these. `None` for other names; also if it
    /// is not known what the other group is, see [`access`].
    fn corresponding(&self, t: Target, node: &Rc<Tree>) -> Option<Vec<(ItemId, Access)>> {
        let path = path(node);
        let (s, top) = (path.first()?, path.get(1)?);
        let sending = s.child_named("corresponding")?;
        if !is_corresponding(&path) {
            return None;
        }
        let Definition::Item(group) = t.definition else { return None };
        let is_move = s.is_node_named("moveStatement");
        let is_sending = Rc::ptr_eq(top, &sending);
        let others: Vec<Rc<Tree>> = match is_sending {
            true => s.children().into_iter().filter(|c| c.name().is_some_and(|n| RECEIVING.contains(&n))).collect(),
            false => vec![sending],
        };
        let has_pointers = self.options.rules.run.pointers == Some(cobaltite_rules::Pointers::GnuCobol);
        let mut out: Vec<(ItemId, Access)> = Vec::new();
        for other in others {
            let Target { program, definition: Definition::Item(i) } = self.first_reference(&other)? else { return None };
            let (own, its) = (&self.model.programs[t.program], &self.model.programs[program]);
            let mut pairs = Vec::new();
            correspond((own, group), (its, i), (is_move, has_pointers), &mut pairs);
            for (item, _) in pairs {
                let access = match (is_sending, is_move) {
                    (true, _) => Access::Read,
                    (false, true) => Access::Write,
                    (false, false) => Access::Update,
                };
                if !out.contains(&(item, access)) {
                    out.push((item, access));
                }
            }
        }
        Some(out)
    }

    /// What the first name in a node stands for.
    fn first_reference(&self, node: &Rc<Tree>) -> Option<Target> {
        if let Some(outcome) = self.references.get(&Rc::as_ptr(node)) {
            return if let Outcome::Resolved(t) = outcome { Some(*t) } else { None };
        }
        node.children().into_iter().filter(|c| c.is_node()).find_map(|c| self.first_reference(&c))
    }

    /// [MF] The same of a function of the user of this source, whose ways of passing are known ([`crate::user_functions`]).
    fn is_passed_to_function(&self, node: &Rc<Tree>) -> bool {
        use crate::user_functions::{is_below, Way};
        let mut arguments = self.model.programs[self.id].activations.iter().flat_map(|a| &a.arguments);
        arguments.any(|x| x.way == Way::Reference && is_below(node, &x.node)) && self.is_argument(node)
    }

    /// Whether a name is an argument of a function of the user, which gets it by reference, and can change it, or of a section which is
    /// used as one.
    fn is_argument(&self, node: &Rc<Tree>) -> bool {
        match name_of_function(node) {
            Some((name, true)) => !functions::is_intrinsic(&name_of(&name)) || crate::user_functions::is_known(self.model, self.id, &name_of(&name)),
            // `F(A)` looks like an item in a table.
            Some((name, false)) => matches!(self.references.get(&Rc::as_ptr(&name)), Some(Outcome::Resolved(t)) if is_function(self.model, t)),
            None => false,
        }
    }

    /// If a statement does something to a file: what comes with that.
    fn file_of(&mut self, t: Target, node: &Rc<Tree>, step: Option<StepId>) {
        let path = path(node);
        // USE is never executed ([MF] HRLHLHPDFC0C): it only names the files.
        let Some(statement) = path.first().filter(|s| !s.is_node_named("useStatement")) else { return };
        let file = match t.definition {
            Definition::File(f) => f,
            // WRITE record
            Definition::Item(i) if path.iter().any(|n| n.is_node_named("recordName")) => {
                let p = &self.model.programs[t.program];
                let Some(f) = p.items[p.record_of(i)].file else { return };
                f
            }
            _ => return,
        };
        if ["readStatement", "returnStatement"].iter().any(|n| statement.is_node_named(n)) {
            self.may_set(&self.records(t.program, file), step);
        }
        let p = &self.model.programs[self.id];
        // As at the SELECT of the file: with `$SET` before and after a SELECT it is for that file only.
        let owner = &self.model.programs[t.program];
        let clears = owner.files[file].select.as_ref().map_or(&*owner.settings, |s| owner.settings_of_select(s)).clears_after_write;
        if statement.is_node_named("writeStatement") && (clears || p.may_clear.after_write) {
            let is_sure = !p.may_clear.after_write && !self.goes_on_after_failure(t.program, file, statement);
            let records = self.records(t.program, file);
            match self.clears(t.program, file) {
                Some(true) if is_sure => self.implicit(&records, Access::Write, step),
                Some(false) => {}
                _ => self.may_set(&records, step),
            }
        }
        if statement.is_node_named("openStatement") && self.model.programs[self.id].may_clear.after_open && self.clears(t.program, file) != Some(false) {
            self.may_set(&self.records(t.program, file), step);
        }
        let Some(f) = self.files.get(&(t.program, file)) else { return };
        let copy = |names: &[Named]| names.iter().map(|(t, n)| (*t, n.clone())).collect::<Vec<_>>();
        let (status, others) = (copy(&f.status), f.others.clone());
        let opens = ["openStatement", "sortStatement", "mergeStatement", "deleteFileStatement"];
        let at_open = if opens.iter().any(|n| statement.is_node_named(n)) { copy(&f.at_open) } else { Vec::new() };
        self.implicit(&at_open, Access::Read, step);
        for item in others {
            match self.role(&item, (t.program, file), statement, &path) {
                Deed::Is(access) => self.implicit(&[item.named], access, step),
                Deed::MaySet => self.may_set(&[item.named], step),
                Deed::MaySetTold => {
                    let t = item.named.0;
                    let from = self.found[t.program].len();
                    self.may_set(&[item.named], step);
                    self.found[t.program][from..].iter_mut().for_each(|u| u.told_only = true);
                }
                Deed::Named => {}
            }
        }
        self.implicit(&status, Access::Write, step);
    }

    /// [MF] Whether what follows a WRITE can be executed when it failed, which leaves the record area as it is (HRLHLHPDFC0E):
    /// it has INVALID KEY, the file has FILE STATUS, or there is a USE procedure for errors.
    fn goes_on_after_failure(&self, program: ProgramId, file: usize, statement: &Rc<Tree>) -> bool {
        let handles_key = ["invalidKey", "notInvalidKey"].iter().any(|n| statement.has_child(n));
        let has_status = self.files.get(&(program, file)).is_some_and(|f| !f.status.is_empty());
        let has_use = |p: &Program| all_below(&p.node, "useStatement").iter().any(|u| says(u, "ERROR") || says(u, "EXCEPTION"));
        let programs = &self.model.programs;
        handles_key || has_status || std::iter::successors(Some(self.id), |&id| programs[id].parent).any(|id| has_use(&programs[id]))
    }

    /// [MF] Whether FDCLEAR clears the record area of a file after each WRITE: not if it is in SAME RECORD AREA
    /// (HRCDRHCDIR35). `None` for SAME AREA alone, of which the page does not speak.
    fn clears(&self, program: ProgramId, file: usize) -> Option<bool> {
        let p = &self.model.programs[program];
        let f = &p.files[file];
        // The clause is asked, not the storage: SAME AREA can join the files as well.
        let clauses = all_below(&p.node, "sameAreaClause");
        let named = |c: &Rc<Tree>| c.children_named("fileName").iter().map(|n| name_of(n)).collect::<Vec<_>>();
        if clauses.iter().any(|c| says(c, "RECORD") && named(c).contains(&f.name) && named(c).iter().any(|n| *n != f.name)) {
            return Some(false);
        }
        let is_plain = |c: &Rc<Tree>| !says(c, "RECORD") && !says(c, "SORT") && !says(c, "SORT-MERGE");
        (!clauses.iter().any(|c| is_plain(c) && named(c).contains(&f.name))).then_some(true)
    }

    /// What a statement does with an item which a clause of the file names. [MF] The keys: HRLHLHPDFB02 (READ),
    /// HRLHLHPDFC0E (WRITE), HRLHLHPDFB05 (REWRITE), HRLHLHPDF80B (DELETE), HRLHLHPDFC05 (START); the length of the record:
    /// HRLHLHPDF40I; LINAGE: HRLHLHPDF40E. [`Access::Any`] where the pages do not say that it is read or set.
    fn role(&self, item: &FileItem, (program, file): (ProgramId, usize), statement: &Rc<Tree>, path: &[Rc<Tree>]) -> Deed {
        use Deed::{Is, MaySet};
        const READ: Deed = Is(Access::Read);
        const ANY: Deed = Is(Access::Any);
        let select = self.model.programs[program].files[file].select.as_ref();
        let mode = select.and_then(|s| first_below(s, "accessModeClause"));
        let has = |word: &str| mode.as_ref().is_some_and(|m| says(m, word));
        let in_sequence = !has("RANDOM") && !has("DYNAMIC");
        let children = statement.children();
        let is_word = |c: &Rc<Tree>, words: &[&str]| !c.is_node() && words.iter().any(|w| c.text().eq_ignore_ascii_case(w));
        // What the KEY phrase names: an item, or a split key.
        let key = children.iter().position(|c| is_word(c, &["KEY"]));
        let names: Vec<&Rc<Tree>> = key.map_or(Vec::new(), |k| children[k..].iter().filter(|c| c.is_node_named("identifier") || c.is_node_named("qualifiedDataName")).collect());
        let kind = statement.name().unwrap_or_default();
        // SORT and MERGE: the clauses of the files which the statement names with USING, GIVING or a
        // procedure (DFL-1021 to 1023, 1032 to 1034).
        if matches!(kind, "sortStatement" | "mergeStatement") {
            let file_name = self.model.programs[program].files[file].name.to_uppercase();
            let mut phrase = "sort";
            let mut found = "";
            let mut has_giving = false;
            fn scan(c: &Rc<Tree>, phrase: &mut &'static str, found: &mut &'static str, has_giving: &mut bool, file_name: &str) {
                if let Some(t) = c.token().filter(|t| counts(t)) {
                    match t.text().to_uppercase().as_str() {
                        "USING" => *phrase = "using",
                        "GIVING" => {
                            *phrase = "giving";
                            *has_giving = true;
                        }
                        "INPUT" => *phrase = "input",
                        "OUTPUT" => *phrase = "output",
                        _ => {}
                    }
                } else if c.is_node_named("fileName") && name_of(c).eq_ignore_ascii_case(file_name) {
                    *found = *phrase;
                } else if c.is_node() && !c.is_node_named("procedureName") && !c.is_node_named("key") {
                    for d in c.children() {
                        scan(&d, phrase, found, has_giving, file_name);
                    }
                }
            }
            for c in &children {
                scan(c, &mut phrase, &mut found, &mut has_giving, &file_name);
            }
            let rules = &self.model.programs[program].settings.rules;
            let dialect = rules.read_as.as_deref().or(rules.syntax.as_deref()).unwrap_or_default();
            let is_ibm = dialect.split(':').next().is_some_and(|n| n.eq_ignore_ascii_case("IBM"));
            let may_set = Deed::MaySetTold;
            return match (item.role, found) {
                (Role::Size, "sort") => if has_giving { may_set } else { Deed::Named },
                (Role::Size, "using") => may_set,
                (Role::Size, "giving") => {
                    if is_ibm || rules.run.sorts_whole_area == Some(true) {
                        READ
                    } else {
                        Deed::Named
                    }
                }
                (Role::Size, _) => Deed::Named,
                (Role::Relative, "using" | "giving") => may_set,
                (Role::Relative, _) => Deed::Named,
                (Role::Prime | Role::Alternate, "giving") => READ,
                (Role::Prime | Role::Alternate, _) => Deed::Named,
                (Role::Page, "giving") => READ,
                (Role::Page, _) => Deed::Named,
                _ => ANY,
            };
        }
        let next = in_sequence || !has("RANDOM") && children.iter().any(|c| is_word(c, &["NEXT", "PREVIOUS", "PRIOR", "REVERSED", "BACKWARD", "FIRST", "LAST"]));
        match (item.role, kind) {
            (Role::Prime | Role::Alternate | Role::Relative, "readStatement" | "startStatement") if key.is_some() => {
                let is_part = item.split.as_ref().is_some_and(|s| names.iter().any(|n| name_of(n) == *s));
                match names.iter().any(|n| self.first_reference(n) == Some(item.named.0)) {
                    _ if is_part => READ,
                    true => Deed::Named,
                    false => ANY,
                }
            }
            // [ISO] FIRST and LAST take the first or the last record of the file, whatever the key has (FCD 1989:20xx of 2010,
            // 14.9.37.3, rules 11, 12, 18 and 19, pp. 576 and 577).
            (Role::Prime | Role::Relative, "startStatement") if children.iter().any(|c| is_word(c, &["FIRST", "LAST"])) => ANY,
            (Role::Prime | Role::Relative, "startStatement") => READ,
            (Role::Prime, "readStatement") if !next => READ,
            (Role::Prime | Role::Alternate, "writeStatement" | "rewriteStatement") => READ,
            (Role::Prime | Role::Relative, "deleteStatement") | (Role::Relative, "rewriteStatement") if !in_sequence => READ,
            (Role::Relative, "readStatement") => if next { MaySet } else { READ },
            (Role::Relative, "writeStatement") => if in_sequence { MaySet } else { READ },
            (Role::Size, "writeStatement" | "rewriteStatement" | "releaseStatement") => READ,
            (Role::Size, "readStatement" | "returnStatement") => MaySet,
            (Role::Page, "writeStatement") => READ,
            (Role::Page, "openStatement") => {
                let name = children.iter().position(|c| path.iter().any(|n| Rc::ptr_eq(n, c)));
                let before = &children[..name.unwrap_or(0)];
                let mode = before.iter().rev().find(|c| is_word(c, &["INPUT", "OUTPUT", "I-O", "EXTEND"]));
                if mode.is_some_and(|m| is_word(m, &["OUTPUT"])) { READ } else { ANY }
            }
            _ => ANY,
        }
    }

    /// The records of a file: they share their storage, and what is read is in all of them ([MF] HRLHLHPDFB02, READ).
    fn records(&self, program: ProgramId, file: usize) -> Vec<Named> {
        let p = &self.model.programs[program];
        let node = |i: ItemId| p.items[i].name_node.clone().unwrap_or_else(|| p.items[i].node.clone());
        p.files[file].records.iter().map(|&i| (Target { program, definition: Definition::Item(i) }, node(i))).collect()
    }

    /// Embedded statements.
    fn embedded(&mut self, exec: &Rc<Tree>, place: Site) {
        // What a cursor looks for is taken from the variables when it is opened.
        let steps: Vec<Option<StepId>> = match embedded::declared_cursor(exec) {
            Some(cursor) => self.opened.get(&cursor).into_iter().flatten().map(|&s| Some(s)).collect(),
            None => vec![place.step],
        };
        let open_esql = self.options.open_esql || self.model.programs[self.id].settings.open_esql.is_some();
        // The prepared statement tells which way the values go: of Pro*COBOL (Programmer's Guide 10.2, 9-22), and of OpenESQL, a call of a
        // stored procedure with OUT or INOUT behind a parameter marker (cdz1742952471651 of Visual COBOL 12.0).
        // OPEN of a prepared statement which is not a query executes it (11-25), so its USING is that of EXECUTE.
        let executed = embedded::executed_statement(exec)
            .or_else(|| embedded::opened_using(exec).and_then(|cursor| self.cursor_statements.get(&cursor).cloned()));
        let may_give = (self.options.pro_cobol || open_esql) && executed.is_some_and(|name| !self.only_reads.contains(&name));
        for n in embedded::names(exec, self.options.pro_cobol, open_esql).iter_mut().filter(|n| !n.is_procedure) {
            if may_give && n.access == Access::Read && (n.node.ancestor("executeUsing").is_some() || n.node.ancestor("inputUsing").is_some()) {
                (n.access, n.in_out) = (Access::Any, true);
            }
            let targets: Vec<Target> = match self.by_name.get(&(Rc::as_ptr(&n.node), n.name.clone().unwrap_or_else(|| name_of(&n.node)).as_str())) {
                Some(Outcome::Resolved(t)) => vec![*t],
                Some(Outcome::Ambiguous(all)) => all.clone(),
                _ => continue,
            };
            // Pro*COBOL: the locators in the target of an INTO: ALLOCATE has put there what the statement needs (13-5, 13-6, E-7).
            let locators = match targets[..] {
                [Target { program, definition: Definition::Item(i) }] if self.options.pro_cobol && n.access == Access::Write && embedded::is_filled_by_into(&n.node) => locators_in(&self.model.programs[program], i),
                _ => Vec::new(),
            };
            for &t in &targets {
                for &step in &steps {
                    let from = self.found[t.program].len();
                    let is_locator = matches!((&locators[..], t.definition), ([one], Definition::Item(i)) if *one == i);
                    let access = if is_locator { Access::Update } else { n.access };
                    self.add(t, if targets.len() == 1 { access } else { Access::Any }, &n.node, step);
                    for &i in locators.iter().filter(|_| !is_locator) {
                        self.push(Target { program: t.program, definition: Definition::Item(i) }, Access::Update, &n.node, step, true);
                    }
                    self.found[t.program][from..].iter_mut().for_each(|u| {
                        u.in_out = n.in_out && targets.len() == 1;
                        u.new_address = n.new_address;
                    });
                }
            }
        }
        if embedded::sets_sqlcode(exec) {
            let flags = std::mem::take(&mut self.behind.flags);
            self.implicit(&flags, Access::Read, place.step);
            self.behind.flags = flags;
            let items = std::mem::take(&mut self.behind.sqlcode);
            self.implicit(&items, Access::Write, place.step);
            self.behind.sqlcode = items;
        }
        if let Some((record, access)) = embedded::map_record(exec) {
            self.implicit(&self.named(&record), access, place.step);
        }
    }

    fn add(&mut self, t: Target, access: Access, node: &Rc<Tree>, step: Option<StepId>) {
        self.push(t, access, node, step, false);
    }

    fn implicit(&mut self, items: &[Named], access: Access, step: Option<StepId>) {
        for (t, node) in items {
            self.push(*t, access, node, step, true);
        }
    }

    /// Gives them a value without naming them, if it succeeds.
    fn may_set(&mut self, items: &[Named], step: Option<StepId>) {
        for (t, node) in items {
            let from = self.found[t.program].len();
            self.push(*t, Access::Write, node, step, true);
            self.found[t.program][from..].iter_mut().for_each(|u| u.may_keep = true);
        }
    }

    /// What DISPLAY or ACCEPT of a screen does with the items which its entry and those in it name. An ACCEPT can end without
    /// what is typed. With ACCEPTREFRESH it shows the items of USING first (HRCDRHCDIR10).
    fn screen(&mut self, program: ProgramId, other: usize, node: &Rc<Tree>, step: Option<StepId>) {
        let path = path(node);
        let is_accept = match path.first() {
            Some(s) if s.is_node_named("acceptStatement") => true,
            Some(s) if s.is_node_named("displayStatement") => false,
            _ => return,
        };
        let name = Rc::as_ptr(&self.model.programs[program].others[other].name_node);
        let Some(all) = self.screens.get(&program) else { return };
        let Some(at) = all.iter().position(|e| e.name == Some(name)) else { return };
        let inside = all[at + 1..].iter().take_while(|e| e.level > all[at].level);
        let items: Vec<(Named, OnScreen)> = std::iter::once(&all[at]).chain(inside).flat_map(|e| &e.items).map(|((t, n), role)| ((*t, n.clone()), *role)).collect();
        let refreshes = self.model.programs[self.id].settings.accept_refresh;
        for (item, role) in items {
            let item = [item];
            if role == OnScreen::Placed || !is_accept && role != OnScreen::Typed || is_accept && refreshes && role == OnScreen::Both {
                self.implicit(&item, Access::Read, step);
            }
            if is_accept && matches!(role, OnScreen::Typed | OnScreen::Both) {
                self.may_set(&item, step);
            }
        }
    }

    /// Whether an ACCEPT is from the screen, and so sets the CRT STATUS. [MF] "An ACCEPT statement whose operand is not a screen-name"
    /// is so with AT, FROM CRT, WITH, MODE IS BLOCK or an EXCEPTION phrase, or with CONSOLE IS CRT (HRLHLHPDF801). The AT of Pointer
    /// Dereferencing is no position (la9sNSuv1cVrJ577_SFSKA). For the other dialects each one counts.
    fn is_on_screen(&self, accept: &Rc<Tree>) -> bool {
        let programs = &self.model.programs;
        if !accept.is_node_named("acceptScreenFormat") || programs[self.id].settings.rules.run.screens != Some(cobaltite_rules::Screens::MicroFocus) {
            return true;
        }
        let is_of_pointer = |c: &Rc<Tree>| c.is_node_named("dtAtPositioning") && at_pointer(c).is_some_and(|p| self.pointers.contains(&Rc::as_ptr(&p)));
        let is_phrase = |c: &Rc<Tree>| if c.is_node() { !c.is_node_named("identifier") && !is_of_pointer(c) } else { c.text().eq_ignore_ascii_case("CRT") };
        let has_phrase = accept.children().iter().any(is_phrase);
        let is_screen = |n: &Rc<Tree>| match self.first_reference(n) {
            Some(Target { program, definition: Definition::Other(i) }) => programs[program].others[i].kind == "screen item",
            _ => false,
        };
        let is_console = |p: &Program| !all_below(&p.node, "consoleIsCRT").is_empty();
        has_phrase
            || accept.child_named("identifier").is_some_and(|n| is_screen(&n))
            || std::iter::successors(Some(self.id), |&id| programs[id].parent).any(|id| is_console(&programs[id]))
    }

    /// Whether an ACCEPT without UPDATE shows what is in the item which it names here, before anything is typed. [MF] From the screen
    /// "the display of initial data is a configuration option" (HRLHLHPDF801), by default "Predisplay of all fields before any data
    /// entry is allowed" (uiadcf of Server Express 4.0 SP2). With MS the field starts as spaces (HRLHLHDMSO01U909), and with SECURE or
    /// NO-ECHO "only spaces and the cursor appear" (HRLHLHPDF50Q), unless the item of CONTROL may take that off (HRLHLHPDF509). No
    /// other option leaves the contents out. The pages are not about a source of another dialect for which the rules stand in.
    fn shows_old_contents(&self, node: &Rc<Tree>) -> bool {
        let settings = &self.model.programs[self.id].settings;
        let is_micro_focus = settings.rules.run.screens == Some(cobaltite_rules::Screens::MicroFocus) && settings.rules.source_is_of_micro_focus();
        let is_hidden = |format: &Rc<Tree>| options(format).any(|o| o.is_node_named("securePhrase")) && !options(format).any(|o| o.is_node_named("controlPhrase"));
        let shows = |format: &Rc<Tree>| format.is_node_named("acceptScreenFormat") && self.is_on_screen(format) && !is_hidden(format);
        is_micro_focus && !settings.ms && path(node).get(1).is_some_and(shows)
    }

    /// The use of an index-name by a statement which names it.
    fn index_name(&mut self, program: ProgramId, index: usize, node: &Rc<Tree>, place: Site, certain: bool) {
        // SEARCH ALL ignores the value from before, also where its condition names the index (HRLHLHPDFC01).
        let path = path(node);
        let is_of_search_all = || match path.first().filter(|s| s.is_node_named("searchStatement") && has_keyword(s, "ALL")) {
            Some(s) => self.searched_index(s, false) == Some((program, index)),
            None => false,
        };
        if place.step.is_none() || is_of_search_all() {
            return;
        }
        let (mut access, mut may_keep) = (if certain { access(node) } else { Access::Any }, false);
        if let Some(always) = place.varied.filter(|_| access == Access::Write) {
            (access, may_keep) = (Access::Update, !always);
        }
        self.push_index(program, index, access, node, (place.step, false, may_keep));
    }

    fn push_index(&mut self, program: ProgramId, item: usize, access: Access, node: &Rc<Tree>, (step, implicit, may_keep): (Option<StepId>, bool, bool)) {
        self.of_indexes.push((program, Use { item, access, node: node.clone(), program: self.id, step, implicit, may_keep, argument: None, in_out: false, new_address: None, told_only: false }));
    }

    /// The index-name which a SEARCH uses for its table: the first one of the table, or that after VARYING if it is one of the
    /// table (HRLHLHPDFC01), where `but_named` gives none, as the statement names it itself.
    fn searched_index(&self, search: &Rc<Tree>, but_named: bool) -> Option<(ProgramId, usize)> {
        let target = |n: &Rc<Tree>| match self.references.get(&Rc::as_ptr(&own_name(n)?)) {
            Some(Outcome::Resolved(t)) => Some(*t),
            _ => None,
        };
        let mut names = search.children_named("identifier").into_iter();
        let table = target(&names.next()?)?;
        let Definition::Item(item) = table.definition else { return None };
        let indexes = &self.model.programs[table.program].indexes;
        let varied = names.next().and_then(|n| target(&n)).and_then(|t| match t.definition {
            Definition::Index(i) if t.program == table.program && indexes[i].item == item => Some((t.program, i)),
            _ => None,
        });
        match varied {
            Some(_) if but_named => None,
            Some(x) => Some(x),
            None => indexes.iter().position(|x| x.item == item).map(|i| (table.program, i)),
        }
    }

    /// The index-name of the table of a SEARCH: it goes up, or gets the place which SEARCH ALL finds.
    fn searched(&mut self, t: Target, node: &Rc<Tree>, step: Option<StepId>) {
        let path = path(node);
        let Some(search) = path.first().filter(|s| s.is_node_named("searchStatement")) else { return };
        let is_table = path.get(1).is_some_and(|n| n.is_node_named("identifier") && !keywords_before(search, n).contains(" VARYING"));
        // Not one of its subscripts.
        let is_named = || own_name(&path[1]).is_some_and(|n| Rc::ptr_eq(&n, node));
        if !is_table || !is_named() || !matches!(t.definition, Definition::Item(_)) {
            return;
        }
        if let Some((program, index)) = self.searched_index(search, true) {
            let access = if has_keyword(search, "ALL") { Access::Write } else { Access::Update };
            self.push_index(program, index, access, node, (step, true, false));
        }
    }

    fn push(&mut self, t: Target, access: Access, node: &Rc<Tree>, step: Option<StepId>, implicit: bool) {
        let item = match t.definition {
            Definition::Item(i) => i,
            Definition::Condition(i) => self.model.programs[t.program].conditions[i].item,
            _ => return,
        };
        let argument = self.arguments.get(&Rc::as_ptr(node)).copied().filter(|_| access == Access::Any && !implicit);
        self.found[t.program].push(Use { item, access, node: node.clone(), program: self.id, step, implicit, may_keep: false, argument, in_out: false, new_address: None, told_only: false });
    }
}

/// The options of an ACCEPT itself, not of a statement in its ON EXCEPTION.
fn options(format: &Rc<Tree>) -> impl Iterator<Item = Rc<Tree>> {
    format.children_named("screenEntryPhrase").into_iter().flat_map(|e| e.children())
}

/// Whether a use is the read of what an ACCEPT shows before anything is typed (`Finder::shows_old_contents`). It is implicit, but has
/// the name in the statement, and so the bytes which that says.
pub fn is_of_old_contents(u: &Use) -> bool {
    u.implicit && u.access == Access::Read && path(&u.node).get(1).is_some_and(|format| format.is_node_named("acceptScreenFormat"))
}

/// `COMPUTE X = X + 1` is an update, as `ADD 1 TO X` is. But in
/// `COMPUTE X Y = X + 1` the value of X is used for more than that.
pub(crate) fn counters(uses: &mut Vec<Use>, from: usize) {
    let mut by_step: HashMap<(ProgramId, StepId), Vec<usize>> = HashMap::new();
    for (i, u) in uses.iter().enumerate().skip(from) {
        if let Some(step) = u.step {
            by_step.entry((u.program, step)).or_default().push(i);
        }
    }
    let mut dropped = HashSet::new();
    for of_step in by_step.values() {
        let written: Vec<usize> = of_step.iter().copied().filter(|&i| uses[i].access == Access::Write).collect();
        for &w in &written {
            let item = uses[w].item;
            let same: Vec<usize> =
                of_step.iter().copied().filter(|&i| uses[i].item == item && uses[i].access == Access::Read).collect();
            if !same.is_empty() && is_assignment(&uses[w].node) {
                uses[w].access = Access::Update;
                if written.len() == 1 {
                    dropped.extend(same);
                }
            }
        }
    }
    let mut i = 0;
    uses.retain(|_| {
        i += 1;
        !dropped.contains(&(i - 1))
    });
}

/// Whether a statement uses the value before it sets the same item.
fn reads_first(u: &Use) -> bool {
    u.access == Access::ReadWrite
        || is_assignment(&u.node)
        || path(&u.node).first().and_then(|k| k.name().map(|n| n.starts_with("exec"))).unwrap_or_default()
}

/// Whether all that a statement reads is read before it writes anything.
fn is_assignment(node: &Rc<Tree>) -> bool {
    const KINDS: [&str; 6] =
        ["moveStatement", "computeStatement", "addStatement", "subtractStatement", "multiplyStatement", "divideStatement"];
    path(node).first().is_some_and(|k| KINDS.iter().any(|n| k.is_node_named(n)))
}

/// The nodes from the kind of statement, such as `moveStatement`, down to a
/// node in it. Empty outside of statements.
pub(crate) fn path(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut out = vec![node.clone()];
    while let Some(parent) = out[out.len() - 1].parent() {
        if parent.is_node_named("statement") || parent.is_node_named("compilerStatement") {
            out.reverse();
            return out;
        }
        out.push(parent);
    }
    Vec::new()
}

/// The name of the split key, `RECORD KEY IS name = item ...`, which an item is named for ([MF] HRLHLHPDF209).
fn split_key(node: &Rc<Tree>) -> Option<String> {
    let mut at = node.parent();
    while let Some(n) = at.filter(|n| !n.is_node_named("selectStatement")) {
        if n.is_node_named("recordKeyDefinition") {
            let children = n.children();
            let is_split = children.iter().any(|c| !c.is_node() && (c.text() == "=" || c.text().eq_ignore_ascii_case("SOURCE")));
            return children.iter().find(|c| c.is_node()).filter(|_| is_split).map(|c| name_of(c));
        }
        at = n.parent();
    }
    None
}

/// Whether a PERFORM has its condition, in `until`, WITH TEST AFTER.
fn tests_after(until: &Rc<Tree>) -> bool {
    let is_after = |n: &Rc<Tree>| n.child_named("testPosition").is_some_and(|t| says(&t, "AFTER"));
    // For VARYING it comes before that, also for what varies AFTER.
    let mut at = Some(until.clone());
    while let Some(n) = at.filter(|n| !n.is_node_named("performStatement")) {
        if is_after(&n) {
            return true;
        }
        at = n.parent();
    }
    false
}

/// The nodes with what is set by a CORRESPONDING phrase.
const RECEIVING: [&str; 3] = ["identifier", "to", "from"];

/// Whether a path leads to one of the groups of a CORRESPONDING phrase.
fn is_corresponding(path: &[Rc<Tree>]) -> bool {
    let is = |n: &Rc<Tree>, names: &[&str]| n.name().is_some_and(|x| names.contains(&x));
    path.len() > 1
        && path[0].has_child("corresponding")
        && (path[1].is_node_named("corresponding") || is(&path[1], &RECEIVING))
        && !path.iter().any(|n| is(n, &["subscript", "referenceModifier"]))
}

/// The items in the first group which correspond to those in the second one:
/// with the same name, and those of the groups they are in up to these. Of
/// the two at least one is not a group; for arithmetic both are numbers. Each
/// with the other one, in the order of the first group. Pointers only take part if
/// `has_pointers`.
pub fn correspond(own: (&Program, ItemId), its: (&Program, ItemId), (is_move, has_pointers): (bool, bool), out: &mut Vec<(ItemId, ItemId)>) {
    let takes_part = |p: &Program, i: ItemId| {
        let x = &p.items[i];
        x.name.is_some()
            && x.redefines.is_none()
            && x.occurs.is_none()
            && x.renames.is_none()
            && !matches!(x.usage, Usage::Index | Usage::ObjectReference)
            && (has_pointers || !x.usage.is_pointer())
    };
    for &a in own.0.items[own.1].children.iter().filter(|&&a| takes_part(own.0, a)) {
        let x = &own.0.items[a];
        for &b in its.0.items[its.1].children.iter().filter(|&&b| takes_part(its.0, b)) {
            let y = &its.0.items[b];
            if x.name != y.name {
                continue;
            }
            match (x.is_group(), y.is_group()) {
                (true, true) => correspond((own.0, a), (its.0, b), (is_move, has_pointers), out),
                (false, false) if is_move || own.0.is_number(a) && its.0.is_number(b) => out.push((a, b)),
                (true, false) | (false, true) if is_move => out.push((a, b)),
                _ => {}
            }
        }
    }
}

/// The nodes of which only the value counts.
pub(crate) const VALUES: [&str; 10] = [
    "subscript",
    "referenceModifier",
    "function",
    "functionWithoutKeyword",
    "arithmeticExpression",
    "booleanExpression",
    "condition",
    "subject",
    "object",
    "concatenation",
];

/// [MF] For a name before the last `::` of a `managedExpression`, not in the subscripts or arguments of
/// one: the last name, as E for T in `T(1)::E(2)` (HRLHLHCLANU045F001).
pub(crate) fn member_after(name: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut at = name.parent()?;
    while !at.is_node_named("managedExpression") {
        if ["statement", "subscript", "referenceModifier", "index", "managedArguments"].iter().any(|n| at.is_node_named(n)) {
            return None;
        }
        at = at.parent()?;
    }
    at.children_named("memberAccess").last()?.child_named("memberName").filter(|last| !Rc::ptr_eq(last, name))
}

/// The kinds of name which the grammar puts in places of a statement, as `design/reads.md` names
/// them: a `Ref` to one of these is a place of its own.
pub const NAME_KINDS: [&str; 10] = [
    "identifier",
    "identifier_format2",
    "qualifiedDataName",
    "dataName",
    "integer",
    "operand",
    "arithmeticExpression",
    "condition",
    "name",
    "indexName",
];

/// Whether a rule of the grammar is a kind of name whose `Ref` is a place of its own.
pub fn is_name_kind(name: &str) -> bool {
    NAME_KINDS.contains(&name)
}

/// A place of a name in a statement, as `place` makes it from the tree of the grammar walk
/// (design/reads.md, "What is decided").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The named rules and tags from the statement down to the name, and the kind of name.
    pub rules: Vec<String>,
    /// All words before the name in its rule.
    pub words: Vec<String>,
    pub phrase: Vec<String>,
    /// Which operand it is since the last word: 1, 2, or 3 for more. A literal counts.
    pub number: usize,
    /// The word behind it, for `INVOKE A AS`.
    pub next: Option<String>,
    /// What the statement has beside the name and an arm asks: a CD, GIVING, FROM, REPLACING,
    /// CONVERTING, UPDATE, TO, UP or DOWN behind it, a CORRESPONDING phrase, the address of a
    /// program, the length of an item.
    pub facts: std::collections::BTreeSet<&'static str>,
    /// What a mark of the grammar (`%read`, `%write` and the like) says of the name, the innermost one; Read below a subscript,
    /// an expression and the like in the marked part. Cobol.kg has none: a user's own grammar gives them.
    pub mark: Option<Access>,
}

/// What a statement does with a name: it uses it, or on purpose not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Uses(Access),
    NoUse(&'static str),
}

/// The children of a node, without a new list of them.
fn each_child(node: &Tree) -> impl DoubleEndedIterator<Item = Rc<Tree>> + '_ {
    (0..node.child_count()).filter_map(|i| node.child(i as isize))
}

/// The children of `parent` before `child`.
fn before<'a>(parent: &'a Tree, child: &'a Rc<Tree>) -> impl Iterator<Item = Rc<Tree>> + 'a {
    each_child(parent).take_while(move |c| !Rc::ptr_eq(c, child))
}

/// Whether the token is a word of the program: it counts and has a letter.
fn is_a_word(t: &TokenRef) -> bool {
    counts(t) && t.text().chars().any(char::is_alphabetic)
}

/// Whether the token is the word `word`, which is in capitals, in any case.
fn is_said(t: &TokenRef, word: &str) -> bool {
    let text = t.text();
    if text.is_ascii() {
        text.eq_ignore_ascii_case(word)
    } else {
        text.to_uppercase() == word
    }
}

fn one_of<'a>(t: &TokenRef, words: &[&'a str]) -> Option<&'a str> {
    words.iter().copied().find(|w| is_said(t, w))
}

fn is_name_alone(e: &Rc<Tree>) -> bool {
    let parts: Vec<Rc<Tree>> = e.children().into_iter().filter(|c| c.is_node()).collect();
    matches!(parts.as_slice(), [p] if p.is_node_named("identifierAtom"))
}

/// Which operand the child is since the last word of its rule, capped at 3.
fn number_before(parent: &Rc<Tree>, child: &Rc<Tree>) -> usize {
    let mut n = 0usize;
    for c in before(parent, child) {
        if let Some(t) = c.token() {
            if is_a_word(t) {
                n = 0;
            }
        } else if c.is_node() {
            n = n.saturating_add(1);
        }
    }
    (n + 1).min(3)
}

/// The words since the operand before, the last two; a list keeps those of its first name.
fn phrase_before(parent: &Rc<Tree>, child: &Rc<Tree>) -> [Option<TokenRef>; 2] {
    let mut run = [None, None];
    let mut after = false;
    for c in before(parent, child) {
        if let Some(t) = c.token() {
            if is_a_word(t) {
                if after {
                    run = [None, None];
                }
                after = false;
                run = [run[1].take(), Some(t.clone())];
            }
        } else if c.is_node() {
            after = true;
        }
    }
    run
}

/// The word right behind a child in its rule, as `INVOKE A AS`.
fn next_word(parent: &Rc<Tree>, child: &Rc<Tree>) -> Option<TokenRef> {
    let next = each_child(parent).skip_while(|c| !Rc::ptr_eq(c, child)).skip(1).find(|c| c.token().is_none_or(counts))?;
    next.token().filter(|t| counts(t)).cloned()
}

/// Whether a node of this name is below `node`, not inside a statement nested in it.
fn below_without_statements(node: &Rc<Tree>, name: &str) -> bool {
    node.children().iter().any(|c| {
        if c.is_node_named("statement") {
            false
        } else if c.is_node_named(name) {
            true
        } else {
            c.is_node() && below_without_statements(c, name)
        }
    })
}

/// What [`by_place`] asks of the place of a name, beside its rules. A [`Place`] has all of it written out; [`Here`] looks in
/// the tree for what is asked, when it is asked.
trait Asked {
    /// Whether one of these words is before the name in a rule on its way down.
    fn has(&self, words: &[&str]) -> bool;
    /// Whether the last of those words is this one.
    fn last_is(&self, word: &str) -> bool;
    /// The last of those words which is one of these.
    fn last_of<'a>(&self, words: &[&'a str]) -> Option<&'a str>;
    /// Whether one of these words is in the phrase of the name.
    fn said(&self, words: &[&str]) -> bool;
    fn number(&self) -> usize;
    fn is_before(&self, word: &str) -> bool;
    fn fact(&self, fact: &str) -> bool;
    fn mark(&self) -> Option<Access>;
}

impl Asked for Place {
    fn has(&self, words: &[&str]) -> bool {
        self.words.iter().any(|w| words.contains(&w.as_str()))
    }
    fn last_is(&self, word: &str) -> bool {
        self.words.last().is_some_and(|w| w == word)
    }
    fn last_of<'a>(&self, words: &[&'a str]) -> Option<&'a str> {
        self.words.iter().rev().find_map(|w| words.iter().copied().find(|one| w == one))
    }
    fn said(&self, words: &[&str]) -> bool {
        self.phrase.iter().any(|w| words.contains(&w.as_str()))
    }
    fn number(&self) -> usize {
        self.number
    }
    fn is_before(&self, word: &str) -> bool {
        self.next.as_deref() == Some(word)
    }
    fn fact(&self, fact: &str) -> bool {
        self.facts.contains(fact)
    }
    fn mark(&self) -> Option<Access> {
        self.mark
    }
}

/// Every fact of a [`Place`].
const FACTS: [&str; 19] = [
    "CORRESPONDING", "GIVING", "CD", "FROM", "REPLACING", "CONVERTING", "UPDATE", "MEMBER_OWNER", "PASSED", "ALONE", "TO", "UP", "DOWN",
    "PROGRAM_ADDRESS", "LENGTH", "KEYFEEDBACK", "FEEDBACKLEN", "SEGLENGTH", "KEYS",
];

/// The place of a name in the tree of a statement: the nodes from the statement down to it, and the name itself.
struct Here<'a> {
    node: &'a Rc<Tree>,
    path: Vec<Rc<Tree>>,
    measured: OnceCell<bool>,
}

impl<'a> Here<'a> {
    fn of(node: &'a Rc<Tree>) -> Here<'a> {
        Here { node, path: path(node), measured: OnceCell::new() }
    }

    fn rules(&self) -> Vec<&str> {
        self.path.iter().filter_map(|n| n.name()).collect()
    }

    fn answer(&self) -> Option<Answer> {
        decide(&self.rules(), self)
    }

    /// The words before the name in each rule on its way down, the innermost rule and the last word first.
    fn words_back(&self) -> impl Iterator<Item = TokenRef> + '_ {
        self.path.windows(2).rev().flat_map(|w| {
            let at = each_child(&w[0]).position(|c| Rc::ptr_eq(&c, &w[1])).unwrap_or_else(|| w[0].child_count());
            (0..at).rev().filter_map(|i| w[0].child(i as isize)?.token().filter(|t| is_a_word(t)).cloned())
        })
    }

    /// Where the kind of name is on the way down.
    fn kind_at(&self) -> Option<usize> {
        self.path.iter().enumerate().skip(1).find(|(_, n)| n.name().is_some_and(is_name_kind)).map(|(i, _)| i)
    }

    fn phrase(&self) -> [Option<TokenRef>; 2] {
        let Some(i) = self.kind_at() else { return [None, None] };
        (1..=i).rev().map(|j| phrase_before(&self.path[j - 1], &self.path[j])).find(|w| w[1].is_some()).unwrap_or_default()
    }

    fn next(&self) -> Option<TokenRef> {
        self.kind_at().and_then(|i| next_word(&self.path[i - 1], &self.path[i]))
    }
}

impl Asked for Here<'_> {
    fn has(&self, words: &[&str]) -> bool {
        self.words_back().any(|t| one_of(&t, words).is_some())
    }
    fn last_is(&self, word: &str) -> bool {
        self.words_back().next().is_some_and(|t| is_said(&t, word))
    }
    fn last_of<'b>(&self, words: &[&'b str]) -> Option<&'b str> {
        self.words_back().find_map(|t| one_of(&t, words))
    }
    fn said(&self, words: &[&str]) -> bool {
        self.phrase().iter().flatten().any(|t| one_of(t, words).is_some())
    }
    fn number(&self) -> usize {
        self.kind_at().map_or(1, |i| number_before(&self.path[i - 1], &self.path[i]))
    }
    fn is_before(&self, word: &str) -> bool {
        self.next().is_some_and(|t| is_said(&t, word))
    }

    fn fact(&self, fact: &str) -> bool {
        let path = &self.path;
        let Some(s) = path.first() else { return false };
        match fact {
            "CORRESPONDING" => s.has_child("corresponding"),
            "GIVING" => s.has_child("giving"),
            "CD" => s.has_child("cdName"),
            "FROM" => has_keyword(s, "FROM"),
            "REPLACING" => has_keyword(s, "REPLACING") || s.has_child("replacingPhrase"),
            "CONVERTING" => has_keyword(s, "CONVERTING") || s.has_child("convertingPhrase"),
            "UPDATE" => {
                has_keyword(s, "UPDATE")
                    || path.iter().find(|n| n.is_node_named("acceptScreenFormat")).is_some_and(|f| below_without_statements(f, "updatePhrase"))
            }
            "MEMBER_OWNER" => member_after(self.node).is_some(),
            "PASSED" => {
                let last_group = path.iter().rposition(|n| n.is_node_named("managedArguments") || n.is_node_named("index"));
                last_group.filter(|&i| path[i].is_node_named("managedArguments")).is_some_and(|i| {
                    path.get(i + 1).filter(|a| a.is_node_named("managedArgument")).is_some_and(|a| {
                        each_child(a).any(|c| c.token().is_some_and(|t| one_of(t, &["REFERENCE", "OUTPUT"]).is_some()))
                    })
                })
            }
            "ALONE" => s.is_node_named("enterStatement") && path.iter().find(|n| n.is_node_named("arithmeticExpression")).is_some_and(is_name_alone),
            // The first of these which is behind the node of the statement the name is in.
            "TO" | "UP" | "DOWN" => {
                let mut children = each_child(s);
                if let Some(n) = path.get(1) {
                    if each_child(s).any(|c| Rc::ptr_eq(&c, n)) {
                        children.by_ref().find(|c| Rc::ptr_eq(c, n));
                    }
                }
                children.find_map(|c| [("to", "TO"), ("up", "UP"), ("down", "DOWN")].into_iter().find(|(n, _)| c.is_node_named(n))).is_some_and(|(_, f)| f == fact)
            }
            "PROGRAM_ADDRESS" => path.iter().any(|n| is_program_address(n)),
            // The option name of EXEC DLI, which the statement's arm asks.
            "LENGTH" => *self.measured.get_or_init(|| measures(self.node)) || self.is_option(fact),
            "KEYFEEDBACK" | "FEEDBACKLEN" | "SEGLENGTH" | "KEYS" => self.is_option(fact),
            _ => false,
        }
    }

    fn mark(&self) -> Option<Access> {
        let path = &self.path;
        path.iter().rposition(|n| n.access().is_some()).map(|i| {
            let is_value = path[i + 1..].iter().any(|n| n.name().is_some_and(|name| VALUES.contains(&name)));
            if is_value { Access::Read } else { path[i].access().unwrap_or(Access::Any) }
        })
    }
}

impl Here<'_> {
    fn is_option(&self, word: &str) -> bool {
        self.path.first().is_some_and(|s| s.is_node_named("execDLIStatement"))
            && self
                .path
                .iter()
                .find(|n| n.is_node_named("option"))
                .and_then(|o| o.child_named("optionName"))
                .is_some_and(|on| on.all_text().trim().to_uppercase() == word)
    }
}

/// What [`by_place`] answers for [`place`] of the name, asked of the tree without writing the place out.
pub fn answer_of(node: &Rc<Tree>) -> Option<Answer> {
    Here::of(node).answer()
}

/// The place of a name, with all which [`by_place`] can ask written out.
pub fn place(node: &Rc<Tree>) -> Place {
    let here = Here::of(node);
    let mut words: Vec<String> = here.words_back().map(|t| t.text().to_uppercase()).collect();
    words.reverse();
    Place {
        rules: here.rules().into_iter().map(String::from).collect(),
        words,
        phrase: here.phrase().iter().flatten().map(|t| t.text().to_uppercase()).collect(),
        number: here.number(),
        next: here.next().map(|t| t.text().to_uppercase()),
        facts: FACTS.into_iter().filter(|f| here.fact(f)).collect(),
        mark: here.mark(),
    }
}

/// Whether the name is the one of a `child` rule directly in `parent`, and in no subscript of it.
fn stands_directly(rules: &[&str], parent: &str, child: &str) -> bool {
    rules.windows(2).any(|w| w[0] == parent && w[1] == child) && !rules.iter().any(|&r| r == "subscript" || r == "referenceModifier")
}

/// What the statement it is in does with a name. `None` is a place which nobody has decided, and
/// then the statement has `form` in `unknown` of the graph.
pub fn by_place(place: &Place) -> Option<Answer> {
    let rules: Vec<&str> = place.rules.iter().map(String::as_str).collect();
    decide(&rules, place)
}

/// The arms of [`by_place`], which ask `p` only for what they need.
fn decide(rules: &[&str], p: &impl Asked) -> Option<Answer> {
    use Access::*;
    let kind = rules.first().copied().unwrap_or("");
    let top = rules.get(1).copied().unwrap_or("");
    let second = rules.get(2).copied().unwrap_or("");
    let within = |wanted: &[&str]| rules.iter().any(|n| wanted.contains(n));
    let has = |word: &str| p.has(&[word]);
    let said = |words: &[&str]| p.said(words);
    let fact = |f: &str| p.fact(f);
    let uses = |a: Access| Some(Answer::Uses(a));
    let no_use = |why: &'static str| Some(Answer::NoUse(why));

    // [MF] What `::` is applied to is only read, whatever is done with the member: the reference OB in
    // `SET OB::P TO 5` (GUID-DC9A6B61) and in `P OF OB`.
    if rules.iter().rev().nth(1).is_some_and(|&n| n == "qualifier") || fact("MEMBER_OWNER") {
        return uses(Read);
    }
    // The length of an item is its length, not its value.
    let last_len = rules.iter().rposition(|n| ["lengthOf", "byteLengthOf", "lengthOfLiteral", "rmSpecialRegister"].contains(n));
    let last_sub = rules.iter().rposition(|n| ["subscript", "referenceModifier"].contains(n));
    let is_measured = kind != "execDLIStatement"
        && (last_len.is_some_and(|l| last_sub.is_none_or(|s| l > s)) || fact("LENGTH"))
        && !(kind == "setStatement" && fact("LENGTH") && !within(&["lengthOf", "byteLengthOf"]));
    // A mark of a user's grammar counts instead of what is said below (docs/execution/semantic-rules.md), but for what is told
    // above and for lengths, addresses, and the arguments and indices of managed code.
    if let Some(mark) = p.mark().filter(|_| !is_measured && !within(&["managedArguments", "index", "addressOf", "pointedAt"])) {
        return uses(mark);
    }
    // A name which no phrase of the screen takes stands directly in the phrases of an entry: what is behind a parameter of
    // a copybook which was not replaced. No page tells what is done with it.
    if stands_directly(rules, "screenEntryPhrase", "identifier") {
        return None;
    }
    // No page of these statements draws the phrase the name stands in, so nothing tells what is done with it: ON EXCEPTION
    // behind the FROM forms of ACCEPT; CURSOR, PROMPT, BEFORE TIME, TIME-OUT and FIRST FIELD of DISPLAY; STARTING, ROLLING
    // and TERMINAL of START.
    let is_not_drawn = match kind {
        "acceptStatement" => top.starts_with("acceptFrom") && within(&["onException"]),
        "displayStatement" => within(&["cursorPhrase", "promptPhrase", "timePhrase", "timeoutPhrase"]) || said(&["FIELD"]),
        "startStatement" => within(&["startingPhrase", "rollingPhrase", "terminalPhrase"]),
        _ => false,
    };
    if is_not_drawn {
        return None;
    }
    // RETRY of OPEN, READ, WRITE, REWRITE and DELETE: the number of times or the seconds of waiting.
    if within(&["retryPhrase"]) {
        return if p.number() > 1 { None } else { uses(Read) };
    }
    // [MF] So are the subscripts after it. Whether the parentheses have subscripts or arguments, which can be given a value,
    // depends on what the name before them is: `Finder::is_method_argument`.
    if let Some(i) = rules.iter().rposition(|&n| matches!(n, "managedArguments" | "index")) {
        let after = &rules[i + 1..];
        let is_passed = fact("PASSED");
        let in_after = |wanted: &[&str]| after.iter().any(|n| wanted.contains(n));
        if in_after(&["lengthOf", "byteLengthOf"]) {
            return uses(Length);
        }
        return uses(if in_after(&["addressOf", "pointedAt"]) || is_passed && !in_after(&VALUES) { Any } else { Read });
    }
    // [MF] SET LENGTH OF stands before this: the item itself is set.
    if kind == "setStatement" && top == "lengthOf" {
        return uses(Update);
    }
    if is_measured {
        return uses(Length);
    }
    // [MF] The content of the item is the name of a program (HRLHLHCLANU045F012); after ADDRESS OF an item its address is used.
    if within(&["addressOf", "pointedAt"]) {
        return uses(if fact("PROGRAM_ADDRESS") { Read } else { Any });
    }
    if kind == "enterStatement" && fact("ALONE") && !within(&["subscript", "referenceModifier", "function", "functionWithoutKeyword"]) {
        return uses(Any);
    }
    if within(&VALUES) {
        return uses(Read);
    }
    // What is in a CORRESPONDING phrase is a pair of items of the two groups; Finder gives each its own access.
    if fact("CORRESPONDING")
        && matches!(rules.get(1).copied(), Some("corresponding" | "identifier" | "to" | "from"))
        && !within(&["subscript", "referenceModifier"])
    {
        return uses(Any);
    }
    // A place which the statement does not use on purpose, or which is no item (RDS-029).
    if within(&["naming", "typing", "suppression", "ignoring"]) {
        return no_use("it only says how or whether an item of the group is taken; the group has the use");
    }
    if kind == "jsonParseStatement" && p.last_is("SUPPRESS") {
        return no_use("it excludes the item from assignment; the group has the write");
    }
    if within(&["procedureName"]) {
        return no_use("it names a section or a paragraph, not an item");
    }
    if within(&["mnemonicName"]) {
        if matches!(kind, "acceptStatement" | "displayStatement")
            && !within(&["pictureClause", "cursorPhrase", "onException"])
        {
            return uses(Read);
        }
        return no_use("it names a device, a call convention or an object file, not an item");
    }
    if kind == "generateStatement" || within(&["beforeReportingDeclarative"]) {
        return no_use("it names a report or a report group, not an item");
    }
    if kind == "acceptStatement" && within(&["onException"]) {
        return uses(Write);
    }
    if kind == "acceptStatement" && (within(&["acceptFromWindow"]) || within(&["pictureClause"])) {
        return None;
    }
    if kind == "displayStatement" && within(&["pictureClause"]) {
        return None;
    }
    if within(&["retryPhrase"]) {
        return uses(Read);
    }

    Some(Answer::Uses(match (kind, top) {
        // MOVE
        ("moveStatement", "sending") => Read,
        ("moveStatement", "identifier") => Write,
        ("moveStatement", _) if within(&["conversion"]) => if has("TO") { Write } else { Read },
        // ADD, SUBTRACT, MULTIPLY, DIVIDE
        ("addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement", _) => match top {
            "giving" | "remainder" => Write,
            "to" | "from" | "by" | "into" if !fact("GIVING") => Update,
            _ => Read,
        },
        ("computeStatement", "qualifiedDataName" | "managedExpression") => Write,
        // ACCEPT
        ("acceptStatement", "acceptFromMnemonic") if second == "mnemonicName" || within(&["mnemonicName"]) => Read,
        ("acceptStatement", "acceptScreenFormat") if within(&["cursorPhrase"]) => ReadWrite,
        ("acceptStatement", "acceptScreenFormat") if within(&["onException"]) => Write,
        ("acceptStatement", "acceptScreenFormat") if second != "identifier" => Read,
        ("acceptStatement", "acceptScreenFormat") if fact("UPDATE") => ReadWrite,
        ("acceptStatement", "acceptScreenFormat") => Write,
        ("acceptStatement", "acceptFromOther") if has("FROM") => Read,
        ("acceptStatement", "acceptFromOther") => Write,
        ("acceptStatement", _) => Write,
        // DISPLAY
        ("displayStatement", "identifier") => Read,
        // [MF] The handle of a window, which POP-UP sets and CLOSE WINDOW takes; the other phrases have values
        // (BKUIUIWNSYS003F002 and BKUIUIWNSYS003F003 of Visual COBOL 11.0).
        ("displayStatement", "displayWindow") => if within(&["windowPopUp"]) { Write } else { Read },
        ("displayStatement", "positionSpecification" | "dtAtPositioning" | "dtLineColPositioning" | "screenEntryPhrase") => Read,
        ("displayStatement", "uponClause") => Read,
        ("closeStatement", "closeWindow") => Read,
        // CALL, CANCEL, CHAIN, EXHIBIT
        ("callStatement", "programName") => Read,
        ("callStatement", "using") => if within(&["byContent", "byValue"]) { Read } else { Any },
        ("callStatement", "giving") => Write,
        ("callStatement", _) => return None,
        ("cancelStatement", "identifier") => Read,
        ("chainStatement", "identifier") => Read,
        ("chainStatement", _) if within(&["chainUsing"]) => Read,
        ("exhibitStatement", "identifier") => Read,
        // INITIALIZE
        ("initializeStatement", "identifier") => Write,
        ("initializeStatement", "replacing") => Read,
        // INSPECT, EXAMINE
        ("inspectStatement", "identifier") if fact("CONVERTING") || fact("REPLACING") => Update,
        ("inspectStatement", "tallyingPhrase") if matches!(second, "qualifiedDataName" | "identifier") => Update,
        ("inspectStatement", _) => Read,
        ("examineStatement", "identifier") if fact("REPLACING") => Update,
        ("examineStatement", "identifier") => Read,
        // STRING, UNSTRING
        ("stringStatement", "identifier") => if has("POINTER") { ReadWrite } else if has("INTO") { Write } else { Read },
        ("unstringStatement", "identifier") => {
            if has("TALLYING") {
                Update
            } else if has("POINTER") {
                ReadWrite
            } else if has("INTO") {
                Write
            } else {
                Read
            }
        }
        // SET
        ("setStatement", "to" | "up" | "down") => Read,
        ("setStatement", "identifier" | "qualifiedDataName") => {
            if fact("TO") {
                // [MF] SET SIZE OF an item with a length that can change sets its length (djy1776928851455).
                if said(&["SIZE"]) && p.number() == 1 {
                    Update
                } else {
                    Write
                }
            } else if fact("UP") || fact("DOWN") {
                Update
            } else {
                return None;
            }
        }
        // READ, RETURN
        ("readStatement", "identifier_format2" | "identifier") => Write,
        ("readStatement", "qualifiedDataName") => Read,
        ("readStatement", _) if within(&["retryPhrase"]) => Read,
        ("returnStatement", "into") => Write,
        // START
        ("startStatement", "startThread") => {
            if within(&["onException"]) {
                return None;
            }
            if p.has(&["RETURNING", "IDENTIFIED", "STATUS"]) {
                Write
            } else {
                Read
            }
        }
        ("startStatement", _) => {
            if within(&["indicatorsPhrase"]) || within(&["onException"]) {
                return None;
            }
            Read
        }
        // WRITE, REWRITE, RELEASE, DELETE
        ("writeStatement" | "rewriteStatement" | "releaseStatement", "recordName") => {
            if fact("FROM") {
                Write
            } else {
                Read
            }
        }
        ("writeStatement" | "rewriteStatement" | "releaseStatement", "identifier") => Read,
        ("writeStatement" | "rewriteStatement", "qualifiedDataName" | "dataName") => Read,
        ("writeStatement" | "rewriteStatement" | "releaseStatement", _) if within(&["retryPhrase"]) => Read,
        ("writeStatement", "integer") => Read,
        // SEARCH
        ("searchStatement", "identifier") => if has("VARYING") { Update } else { Read },
        // SORT, MERGE
        ("sortStatement" | "mergeStatement", "key") => Read,
        ("sortStatement", "qualifiedDataName") => Update,
        ("mergeStatement", "qualifiedDataName") => return None,
        // RECEIVE, SEND
        ("receiveStatement", "identifier" | "numeric") => {
            if fact("CD") {
                Write
            } else if said(&["BEFORE"]) {
                Read
            } else {
                return None;
            }
        }
        ("sendStatement", "identifier") => if has("RECEIVING") { Write } else { Read },
        ("sendStatement", "dataName" | "integer") => Read,
        // ENABLE, DISABLE
        ("enableStatement" | "disableStatement", "identifier") => Read,
        // TRANSFORM
        ("transformStatement", "identifier") => if has("FROM") { Read } else { Update },
        // XML, JSON
        ("xmlGenerateStatement" | "jsonGenerateStatement", "identifier") => {
            if has("NAMESPACE") {
                Read
            } else if has("COUNT") {
                Write
            } else if has("FROM") {
                Read
            } else {
                Write
            }
        }
        // The items of CONVERTING and INDICATING, those which tell whether there is a null, and the conditions of both.
        ("jsonGenerateStatement", "converting" | "indicating") => Read,
        ("jsonParseStatement", "converting" | "indicating") => Write,
        ("jsonParseStatement", "identifier") => if has("INTO") { Write } else { Read },
        ("xmlParseStatement", "identifier") => Read,
        ("xmlGenerateStatement" | "jsonGenerateStatement" | "xmlParseStatement" | "jsonParseStatement", _) if within(&["jsonEncoding", "codepage"]) => {
            Read
        }
        // INVOKE
        ("invokeStatement", _) => {
            if within(&["onException"]) || said(&["NAMED"]) && p.number() == 1 {
                return None;
            }
            if p.is_before("AS") {
                Any
            } else {
                match p.last_of(&["GIVING", "RETURNING", "VALUE", "CONTENT", "REFERENCE", "USING"]) {
                    Some("GIVING" | "RETURNING") => Write,
                    Some("REFERENCE" | "USING") => Any,
                    _ => Read,
                }
            }
        }
        // GO TO
        ("goToStatement", "dependingOn") => Read,
        // ALLOCATE, FREE, DECLARE
        ("declareStatement", "dataName") => Write,
        ("declareStatement", _) => Read,
        ("allocateStatement", _) => {
            if has("RETURNING") {
                Write
            } else if p.last_is("TO") {
                Read
            } else {
                Any
            }
        }
        // A pointer is taken, and is then NULL (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 345); after ADDRESS OF
        // it is the address of the item, and not its value.
        ("freeStatement", _) => {
            if said(&["ADDRESS"]) && p.number() == 1 {
                Any
            } else {
                Update
            }
        }
        // EXEC DLI
        ("execDLIStatement", _) => match rules.get(3).copied().unwrap_or_default() {
            "into" => Write,
            "from" | "using" | "segment" | "where" => Read,
            // The key feedback area is set, and lengths are only read (IMS 10 Application Programming Guide
            // SC18-9698-01, pp. 305, 326, 327).
            _ => {
                if has("KEYFEEDBACK") || fact("KEYFEEDBACK") {
                    Write
                } else if has("FEEDBACKLEN") || fact("FEEDBACKLEN") || has("SEGLENGTH") || fact("SEGLENGTH") || has("LENGTH") || fact("LENGTH") || has("KEYS") || fact("KEYS") {
                    Read
                } else {
                    return None;
                }
            }
        },
        // WAIT, TRY, CATCH, RAISE, SYNC, CREATE, RESET, OPEN of a synchronization item
        ("waitStatement", _) => {
            if within(&["onException"]) {
                return None;
            } else if within(&["threadPointer", "eventPointer"]) {
                Read
            } else if said(&["STATUS", "RETURNING"]) {
                Write
            } else {
                return None;
            }
        }
        ("tryStatement", _) if within(&["catchPhrase"]) => Write,
        ("raiseStatement", _) => Read,
        ("syncStatement", _) => Read,
        ("createStatement", _) => Write,
        ("resetCollectionStatement", _) => Update,
        ("openStatement", "identifier") => Write,
        ("onStatement", _) => Read,
        ("useStatement", _) if within(&["debugDeclarative"]) => Any,
        // PERFORM
        ("performStatement", _) if within(&["sectionArguments"]) => Any,
        ("performStatement", _) if within(&["from", "by", "until", "times", "subscript", "referenceModifier"]) => Read,
        ("performStatement", "varying") => Write,
        // ENTRY: the arguments are passed by reference, unless BY VALUE or BY CONTENT; the convention is no item.
        ("entryStatement", _) if within(&["byValue", "byContent"]) => Read,
        ("entryStatement", _) => Any,
        ("enterStatement", "identifier") => Write,
        // STOP, EXIT, GOBACK
        ("exitStatement" | "gobackStatement" | "stopStatement", _) => Read,
        _ => return None,
    }))
}

/// The access of a name, for tests: `Any` where nobody has decided or the statement does not use it.
pub fn access_of(node: &Rc<Tree>) -> Access {
    access(node)
}

/// How the statement it is in uses a name.
pub(crate) fn access(node: &Rc<Tree>) -> Access {
    match Here::of(node).answer() {
        Some(Answer::Uses(a)) => a,
        Some(Answer::NoUse(_)) => Access::Any,
        None => Access::Any,
    }
}

/// The kind of the statement and its part, as nodes of the grammar, where nothing here says how it uses the name, so that
/// [`access`] is `Any` for that reason alone. Each is a line of `tests/reads/any.tsv` of cobaltite-cli (design/reads.md).
pub fn undecided(node: &Rc<Tree>) -> Option<(String, String)> {
    let path = path(node);
    // What these do with a name `embedded` says.
    if path.first().is_some_and(|s| ["execSQLStatement", "execCICSStatement", "execHTMLStatement"].iter().any(|e| s.is_node_named(e))) {
        return None;
    }
    let name = |i: usize| path.get(i).and_then(|n| n.name()).unwrap_or_default().to_string();
    (!path.is_empty() && Here::of(node).answer().is_none()).then(|| (name(0), name(1)))
}

/// Whether a write of the name is new in telling the data flow, so that no refusal asks it ([`Use::told_only`]): ON
/// EXCEPTION and CURSOR of ACCEPT, WAIT, CREATE, RESET, CATCH, OPEN of a synchronization item, MOVE CONVERSION and SET LENGTH OF.
fn is_told_only(here: &Here) -> bool {
    let rules = here.rules();
    let within = |wanted: &str| rules.contains(&wanted);
    let top = rules.get(1).copied().unwrap_or("");
    match rules.first().copied().unwrap_or("") {
        "waitStatement" | "createStatement" | "resetCollectionStatement" => true,
        "acceptStatement" => within("onException") || within("cursorPhrase"),
        "tryStatement" => within("catchPhrase"),
        "moveStatement" => top == "conversion",
        "openStatement" => top == "identifier",
        "setStatement" => top == "lengthOf",
        _ => false,
    }
}

/// Whether a write of the statement may keep the old value: WAIT RETURNING and CATCH only give a
/// value on success or an exception (DFL-1014, DFL-1017, DFL-1052).
fn keeps_value(here: &Here) -> bool {
    let rules = here.rules();
    rules.contains(&"catchPhrase") || rules.first() == Some(&"waitStatement") && here.said(&["RETURNING"])
}

/// The word which tells how INVOKE takes the operand `node`: the last of these before it.
pub(crate) fn invoke_phrase(statement: &Rc<Tree>, node: &Rc<Tree>) -> Option<&'static str> {
    const WORDS: [&str; 6] = ["GIVING", "RETURNING", "VALUE", "CONTENT", "REFERENCE", "USING"];
    if keyword_after(statement, node).as_deref() == Some("AS") {
        return None;
    }
    keywords_before(statement, node).split(' ').rev().find_map(|w| WORDS.into_iter().find(|k| *k == w))
}

/// Whether a function gives the length of its argument, which it does not read (HRLHLHPDF70O).
fn is_length_function(function: &Rc<Tree>) -> bool {
    let at = usize::from(function.is_node_named("function"));
    let words = function.tokens_after_preprocessing();
    let name = words.iter().filter(|t| counts(t)).nth(at);
    name.is_some_and(|t| ["LENGTH", "BYTE-LENGTH"].iter().any(|w| t.text().eq_ignore_ascii_case(w)))
}

/// The item and those in it, at any depth, which are locators of a LOB or an SQL-ROWID.
fn locators_in(p: &Program, item: ItemId) -> Vec<ItemId> {
    let is_locator = match p.items[item].usage.sql_pseudo() {
        Some(SqlPseudo::Rowid | SqlPseudo::Blob | SqlPseudo::Clob | SqlPseudo::Nclob | SqlPseudo::Bfile) => true,
        Some(SqlPseudo::Cursor | SqlPseudo::Context) | None => false,
    };
    let own = is_locator.then_some(item);
    own.into_iter().chain(p.items[item].children.iter().flat_map(|&c| locators_in(p, c))).collect()
}

/// Whether the length of an item is that of its value: it or an item in it has DYNAMIC LENGTH.
fn has_dynamic_length(p: &Program, item: ItemId) -> bool {
    p.items[item].node.has_child("dynamicLengthClause") || p.items[item].children.iter().any(|&c| has_dynamic_length(p, c))
}

/// The name before the parentheses in which a name is a whole argument, not one in an expression, and whether it is certainly that of a
/// function: if not, it can be a table with a subscript.
pub(crate) fn name_of_function(node: &Rc<Tree>) -> Option<(Rc<Tree>, bool)> {
    let mut at = node.clone();
    while let Some(parent) = at.parent() {
        match parent.name().unwrap_or_default() {
            "dataName" | "qualifiedDataName" | "identifier_format2" | "identifier" | "directSubscript" => at = parent,
            "subscript" => return Some((parent.parent()?.child_named("dataName")?, false)),
            "argument" => return Some((parent.parent()?.child_named("functionName")?, true)),
            _ => return None,
        }
    }
    None
}

/// Whether a name is that of a function of the user.
pub(crate) fn is_function(model: &Model, t: &Target) -> bool {
    matches!(t.definition, Definition::Other(i) if model.programs[t.program].others[i].kind == "function")
}

/// Whether a name comes after LENGTH OF, or is the argument of FUNCTION LENGTH or BYTE-LENGTH.
pub fn measures(node: &Rc<Tree>) -> bool {
    let mut at = node.clone();
    while let Some(parent) = at.parent().filter(|p| !p.is_node_named("statement")) {
        match parent.name().unwrap_or_default() {
            "subscript" | "referenceModifier" => return false,
            "lengthOf" | "byteLengthOf" => return true,
            // An item in the argument of another function in it is read.
            "function" | "functionWithoutKeyword" => return is_length_function(&parent),
            // [RM] COUNT OF, MAX-VALUE OF and the like tell of the description of the item, not of its value
            // (RM/COBOL Language Reference Manual, second edition, pp. 14-21).
            "rmSpecialRegister" => return true,
            _ => {}
        }
        if at.is_node_named("identifier") && is_after_length(&parent, &at) {
            return true;
        }
        at = parent;
    }
    false
}

/// Whether LENGTH, LENGTH OF, LENGTH IN, BYTE-LENGTH or BYTE-LENGTH OF are the last words of `parent` before `child`.
fn is_after_length(parent: &Rc<Tree>, child: &Rc<Tree>) -> bool {
    let mut last: [Option<TokenRef>; 2] = [None, None];
    for c in before(parent, child) {
        if let Some(t) = c.token().filter(|t| counts(t)) {
            last = [last[1].take(), Some(t.clone())];
        }
    }
    let [first, Some(second)] = last else { return false };
    one_of(&second, &["LENGTH", "BYTE-LENGTH"]).is_some()
        || one_of(&second, &["OF", "IN"]).is_some_and(|of| first.is_some_and(|f| is_said(&f, "LENGTH") || of == "OF" && is_said(&f, "BYTE-LENGTH")))
}

/// Whether a word is in the statement itself, not only in a node in it.
fn has_keyword(statement: &Rc<Tree>, word: &str) -> bool {
    each_child(statement).any(|c| c.token().is_some_and(|t| t.text().eq_ignore_ascii_case(word)))
}

/// The words of a statement itself which come before one of its nodes.
pub(crate) fn keywords_before(statement: &Rc<Tree>, node: &Rc<Tree>) -> String {
    let mut out = String::new();
    for c in statement.children() {
        if Rc::ptr_eq(&c, node) {
            break;
        }
        if let Some(t) = c.token().filter(|t| counts(t)) {
            out.push(' ');
            out.push_str(&t.text().to_uppercase());
        }
    }
    out
}

/// [MF] Whether `node` is the data of `INVOKE A AS C "m"`. Not the object of `INVOKE G AS OBJECT "m"` (HRLHLHPDF922IMG), whose AS is in the
/// name.
pub(crate) fn is_sent_to(statement: &Rc<Tree>, node: &Rc<Tree>) -> bool {
    keyword_after(statement, node).as_deref() == Some("AS")
}

/// The keyword right after a node of a statement, if one is. Spaces, line numbers and comments between them do not count.
fn keyword_after(statement: &Rc<Tree>, node: &Rc<Tree>) -> Option<String> {
    let children = statement.children();
    let at = children.iter().position(|c| Rc::ptr_eq(c, node))?;
    let next = children[at + 1..].iter().find(|c| c.token().is_none_or(|t| counts(t)))?;
    next.token().map(|t| t.text().to_uppercase())
}

// -- what is wrong with them -------------------------------------------------

/// Items which have a value in the copybooks of CICS and MQ, but not in those
/// which come with Cobaltite: the documentation does not give it, or only says that
/// it depends on the platform.
const CONSTANTS: [&str; 6] = ["DFHAID", "DFHBMSCA", "MQAT-DEFAULT", "MQENC-NATIVE", "MQ-MCA-USER-ID-LENGTH", "MQMD-ENCODING"];

/// See [`Judge::remarks`].
const BEFORE: &str = "it is not given a value before that";

struct Judge<'a> {
    p: &'a Program,
    id: ProgramId,
    all_complete: bool,
    options: &'a Options,
    /// How something else can reach the storage of its items.
    ways: &'a [Way],
    /// The items which a count moves.
    moved: &'a HashMap<ItemId, crate::Moved>,
    /// For each item, the first one of the records which share its storage.
    roots: Vec<ItemId>,
    items: HashMap<ItemId, Vec<ItemId>>,
    /// Indices of the uses, by the root of the item.
    uses: HashMap<ItemId, Vec<usize>>,
    /// Indices of the uses, by the item itself.
    by_item: HashMap<ItemId, Vec<usize>>,
    /// Indices of the uses, by their step.
    by_step: HashMap<Option<StepId>, Vec<usize>>,
    /// For each section or paragraph, the PERFORMs which end with it.
    returns: HashMap<usize, Vec<StepId>>,
    /// The steps which return to the program which called this one.
    leaves: HashSet<StepId>,
    /// The roots of the records of which [`leaves_its_table`] makes unknown which item is used.
    unsure: HashSet<ItemId>,
    /// What can follow what, for data which is not kept and which is; made when first asked.
    later: [OnceCell<Later>; 2],
}

/// What [`Judge::remarks`] needs to know of an item before it looks at the order of the
/// statements; none of it depends on the other items.
struct Facts<'u> {
    item: ItemId,
    /// The uses as an argument of a CALL in this program; the arguments depend on the programs
    /// which are called.
    passed: Vec<&'u Use>,
    /// The other uses of what shares its storage only give it a value, or measure it.
    all_written: bool,
    /// It has a value from the start, or the options say that all have one.
    has_value: bool,
    /// The uses of its value in this program, at steps which can be executed.
    gets: Vec<(&'u Use, StepId)>,
    /// Those of the other uses which give it a value, or may do so.
    sources: Vec<&'u Use>,
    /// If the order of the statements is looked at: whether the value is kept to the next call,
    /// and the steps which give it one.
    order: Option<(bool, Vec<StepId>)>,
}

/// For an item of which the order is looked at, aligned with [`Facts::gets`]: whether each can
/// be executed after a step which gives it a value, and after each step which passes it.
#[derive(Default)]
struct Order {
    after: Vec<bool>,
    behind: HashMap<StepId, Vec<bool>>,
}

impl<'a> Judge<'a> {
    fn new(p: &'a Program, id: ProgramId, all_complete: bool, options: &'a Options, ways: &'a [Way], moved: &'a HashMap<ItemId, crate::Moved>) -> Judge<'a> {
        let roots: Vec<ItemId> = (0..p.items.len()).map(|i| first_there(p, p.record_of(i))).collect();
        let (mut items, mut uses, mut returns) = (HashMap::new(), HashMap::new(), HashMap::new());
        let (mut by_item, mut by_step) = (HashMap::new(), HashMap::new());
        for (i, &r) in roots.iter().enumerate() {
            items.entry(r).or_insert_with(Vec::new).push(i);
        }
        for (i, u) in p.uses.iter().enumerate() {
            uses.entry(roots[u.item]).or_insert_with(Vec::new).push(i);
            by_item.entry(u.item).or_insert_with(Vec::new).push(i);
            by_step.entry(u.step).or_insert_with(Vec::new).push(i);
        }
        for (i, s) in p.flow.steps.iter().enumerate() {
            if let StepKind::Perform { last, .. } = s.kind {
                returns.entry(last).or_insert_with(Vec::new).push(i);
            }
        }
        let leaves = p.flow.steps.iter().enumerate().filter(|(_, s)| gives_back(&s.kind)).map(|(i, _)| i).collect();
        let later = [OnceCell::new(), OnceCell::new()];
        let unsure = p.uses.iter().filter(|u| leaves_its_table(p, u)).map(|u| roots[u.item]).collect();
        Judge { p, id, all_complete, options, ways, moved, roots, items, uses, by_item, by_step, returns, leaves, unsure, later }
    }

    /// The uses of an item in this program which say what they do with it, at a step.
    fn own(&self, item: ItemId, wanted: &'static [Access]) -> impl Iterator<Item = (&'a Use, StepId)> + '_ {
        let p = self.p;
        let id = self.id;
        let uses = self.by_item.get(&item).into_iter().flatten().map(move |&i| &p.uses[i]);
        uses.filter(move |u| u.program == id && !u.implicit && wanted.contains(&u.access)).filter_map(|u| Some((u, u.step?)))
    }

    /// See [`Facts`].
    fn facts(&self, item: ItemId, reach: &crate::flow::Reach, moved: Option<&MovedUses<'a>>) -> Facts<'_> {
        let p = self.p;
        let (passed, others): (Vec<&Use>, Vec<&Use>) =
            self.sharing(item).into_iter().partition(|u| u.argument.is_some() && u.program == self.id);
        let all_written = others.iter().all(|o| matches!(o.access, Access::Write | Access::Update | Access::Length));
        let has_value = self.options.initialized || self.has_value(item);
        let gets: Vec<(&Use, StepId)> = self
            .own(item, &[Access::Read, Access::Update, Access::ReadWrite, Access::Any])
            .filter(|(u, step)| reach.steps[*step] && (u.access != Access::Any || u.argument.is_some()))
            .collect();
        // After the others it has a value only if it had one before.
        let mut sources: Vec<&Use> = others.iter().copied().filter(|o| matches!(o.access, Access::Write | Access::Any)).collect();
        // And what a count brings there from another item.
        sources.extend(moved.into_iter().flat_map(|m| m.sources_of(item)).copied());
        let is_here = |s: &&Use| s.program == self.id && s.step.is_some();
        let is_elsewhere = p.flow.asynchronous || !sources.iter().all(is_here) || !passed.iter().all(is_here);
        let is_ordered =
            !(all_written && passed.is_empty()) && !has_value && !is_elsewhere && !(sources.is_empty() && passed.is_empty());
        let order = is_ordered.then(|| {
            let is_kept = p.items[item].section != Section::LocalStorage && !p.is_initial;
            (is_kept, sources.iter().filter_map(|s| s.step).collect())
        });
        Facts { item, passed, all_written, has_value, gets, sources, order }
    }

    /// The [`Order`] of each item which has one, from as few passes over the flow as can be.
    fn orders(&self, facts: &[Facts]) -> Vec<Option<Order>> {
        let targets: Vec<Vec<StepId>> = facts.iter().map(|f| f.gets.iter().map(|&(_, s)| s).collect()).collect();
        // The steps which pass each item, each once.
        let passing: Vec<Vec<StepId>> = facts
            .iter()
            .map(|f| {
                let mut seen = HashSet::new();
                f.passed.iter().map(|a| a.step.unwrap_or_default()).filter(|&s| seen.insert(s)).collect()
            })
            .collect();
        // For data which is not kept and which is: the questions, and of which item each is.
        let mut asked: [Vec<(usize, Option<StepId>)>; 2] = Default::default();
        let mut questions: [Vec<(&[StepId], &[StepId])>; 2] = Default::default();
        for (k, f) in facts.iter().enumerate() {
            let Some((is_kept, from)) = &f.order else { continue };
            let kept = usize::from(*is_kept);
            asked[kept].push((k, None));
            questions[kept].push((&from[..], &targets[k][..]));
            for at in &passing[k] {
                asked[kept].push((k, Some(*at)));
                questions[kept].push((std::slice::from_ref(at), &targets[k][..]));
            }
        }
        let mut out: Vec<Option<Order>> = facts.iter().map(|f| f.order.as_ref().map(|_| Order::default())).collect();
        for kept in 0..2 {
            let answers = self.after_all(&questions[kept], kept == 1);
            for (&(k, at), answer) in asked[kept].iter().zip(answers) {
                let Some(order) = out[k].as_mut() else { continue };
                match at {
                    None => order.after = answer,
                    Some(at) => {
                        order.behind.insert(at, answer);
                    }
                }
            }
        }
        out
    }

    /// Those which are so whatever other programs do, and the others.
    fn remarks(&self) -> (Vec<(Rc<Tree>, &'static str, String)>, Vec<Pending>) {
        let p = self.p;
        let reach = p.flow.reach();
        let mut seen = HashSet::new();
        let items = p.uses.iter().map(|u| u.item).filter(|&item| seen.insert(item) && self.is_own(item));
        let flow = Ways { returns: &self.returns, leaves: &self.leaves };
        let moved = (!self.moved.is_empty()).then(|| MovedUses::new(p, self.id, self.moved, &|item| self.is_own(item), &flow));
        let facts: Vec<Facts> = items.map(|item| self.facts(item, &reach, moved.as_ref())).collect();
        let orders = self.orders(&facts);
        let (mut out, mut pending) = (Vec::new(), Vec::new());
        // The items of which something is pending.
        let mut pending_items = HashSet::new();
        let mut unused: Vec<ItemId> = Vec::new();
        for (f, order) in facts.iter().zip(orders) {
            let item = f.item;
            // FILLER has uses only by its condition names.
            let of_condition = || p.uses.iter().find(|u| u.item == item).map(|u| name_of(&u.node));
            let name = p.items[item].name.clone().or_else(of_condition).unwrap_or_default();
            let passed = &f.passed;
            // What is said first holds, if it does.
            let groups: Vec<ItemId> = self.groups_of(item).collect();
            let mut say = |u: &Use, what: &str, is_unused: bool, unread: Vec<ArgumentId>, unwritten: Vec<ArgumentId>| {
                let needed = u.argument.filter(|_| u.program == self.id && !is_unused);
                let text = match needed {
                    Some((c, _)) => format!("{name} is used by {}, but {what}", p.calls[c].to.join(" or ")),
                    None => match what {
                        BEFORE => format!("{name} is used before it is given a value"),
                        _ if is_unused => format!("{name} is given a value, but {what}"),
                        _ => format!("{name} is used, but {what}"),
                    },
                };
                let rule = match what {
                    _ if is_unused => crate::remarks::NEVER_USED,
                    BEFORE => crate::remarks::USED_BEFORE_SET,
                    _ => crate::remarks::NEVER_SET,
                };
                let is_certain = unread.is_empty() && unwritten.is_empty() && needed.is_none();
                let unless = self.ways_beside(item);
                if is_certain && unless.is_empty() && !pending_items.contains(&item) {
                    out.push((u.node.clone(), rule, text));
                } else {
                    pending_items.insert(item);
                    pending.push(Pending {
                        place: u.node.clone(),
                        text,
                        rule,
                        item,
                        groups: groups.clone(),
                        is_unused,
                        if_none_reads: unread,
                        if_none_writes: unwritten,
                        unless,
                        if_needed: needed,
                        if_set: u.argument.filter(|_| is_unused),
                    });
                }
                is_certain
            };
            let arguments = |of: &[&Use]| of.iter().filter_map(|u| u.argument).collect::<Vec<_>>();
            let mut sets = self.own(item, &[Access::Write, Access::Update]);
            if f.all_written {
                // A read of another item can show it, where a count brings it.
                let used = moved.as_ref().is_some_and(|m| m.used_by_read(item));
                match sets.next() {
                    _ if used || unused.iter().any(|&i| self.contains(i, item)) => {}
                    Some((u, _)) => {
                        say(u, "it is never used", true, arguments(passed), Vec::new());
                    }
                    None => {
                        for u in passed.iter().filter(|u| !used && self.is_returned(u, item)) {
                            say(u, "it is never used", true, arguments(passed), Vec::new());
                        }
                    }
                }
                if passed.is_empty() {
                    unused.push(item);
                    continue;
                }
                if used {
                    continue;
                }
            }
            if f.has_value {
                continue;
            }
            // All but the one which uses it.
            let without = |of: Vec<&Use>, u: &Use| arguments(&of).into_iter().filter(|&a| Some(a) != u.argument).collect::<Vec<_>>();
            if f.sources.is_empty() && f.gets.iter().any(|(u, _)| say(u, "never given a value", false, Vec::new(), without(passed.clone(), u))) {
                continue;
            }
            // Not if it is set elsewhere, or not at all; the items before this point have
            // continued already.
            let (Some((_, from)), Some(order)) = (&f.order, order) else { continue };
            let from: HashSet<StepId> = from.iter().copied().collect();
            for (g, &(u, step)) in f.gets.iter().enumerate() {
                let first = u.argument.is_some() || reads_first(u);
                if order.after[g] || from.contains(&step) && !first {
                    continue;
                }
                let before = passed.iter().copied().filter(|a| {
                    let at = a.step.unwrap_or_default();
                    at == step && !first || order.behind[&at][g]
                });
                if say(u, BEFORE, false, Vec::new(), without(before.collect(), u)) {
                    break;
                }
            }
        }
        (out, pending)
    }

    /// [MF] Whether a CALL has the item itself after RETURNING, so that the program it calls may give it a value.
    fn is_returned(&self, u: &Use, item: ItemId) -> bool {
        u.item == item && u.step.is_some() && u.argument.is_some_and(|(_, a)| a == calls::RETURNED)
    }

    /// What is done with a parameter by the program, when it is entered at a
    /// step; and whether it looks at the address.
    fn effect(&self, item: ItemId, entry: StepId, by_value: bool, headers: &[calls::Header]) -> (Effect, bool) {
        let p = self.p;
        let declared = |n: &Rc<Tree>| {
            headers.iter().flat_map(|h| h.parameters.iter().flatten().chain(&h.gives)).any(|d| Rc::ptr_eq(&d.node, n))
        };
        let uses: Vec<&Use> = self.sharing(item).into_iter().filter(|u| u.access != Access::Length && !declared(&u.node)).collect();
        let depends = |wanted: &[Access]| Depends {
            always: uses.iter().any(|u| u.argument.filter(|_| u.program == self.id).is_none() && wanted.contains(&u.access)),
            on: uses.iter().filter(|u| u.program == self.id).filter_map(|u| u.argument).collect(),
        };
        let mut effect = Effect {
            reads: depends(&[Access::Read, Access::ReadWrite, Access::Any]),
            writes: depends(&[Access::Write, Access::Update, Access::ReadWrite, Access::Any]),
            takes: self.taken(&uses, entry),
            ..Default::default()
        };
        if by_value {
            effect.writes = Depends::default();
        }
        let is_here = |u: &&Use| u.program == self.id && u.step.is_some();
        if p.flow.complete && p.gaps.is_empty() && !p.flow.asynchronous && uses.iter().all(is_here) {
            let sources: Vec<StepId> =
                uses.iter().filter(|u| matches!(u.access, Access::Write | Access::Any)).filter_map(|u| u.step).collect();
            // Which steps of the uses can be executed after the entry, and after the sources; for
            // an argument, after the sources but its own step.
            let steps: Vec<StepId> = uses.iter().filter_map(|u| u.step).collect();
            let mut seen = HashSet::new();
            let passing: Vec<(StepId, Vec<StepId>)> = uses
                .iter()
                .filter(|u| u.argument.is_some())
                .filter_map(|u| u.step)
                .filter(|&s| seen.insert(s))
                .map(|s| (s, sources.iter().copied().filter(|&x| x != s).collect()))
                .collect();
            let mut questions: Vec<(&[StepId], &[StepId])> = vec![(std::slice::from_ref(&entry), &steps[..]), (&sources[..], &steps[..])];
            questions.extend(passing.iter().map(|(s, before)| (&before[..], std::slice::from_ref(s))));
            let answers = self.after_all(&questions, false);
            let mut index = HashMap::new();
            for (i, &s) in steps.iter().enumerate() {
                index.entry(s).or_insert(i);
            }
            let reached = |s: StepId| s == entry || answers[0][index[&s]];
            let after_others: HashMap<StepId, bool> = passing.iter().zip(&answers[2..]).map(|((s, _), a)| (*s, a[0])).collect();
            let is_source: HashSet<StepId> = sources.iter().copied().collect();
            for u in uses.iter().filter(|u| u.step.is_some_and(reached)) {
                let Some(start) = p.items[u.item].layout.map(|l| l.offset) else { continue };
                match u.argument {
                    Some((c, a)) => {
                        let argument = p.calls[c].arguments.as_ref().and_then(|x| x.get(a));
                        effect.extent_on.extend(argument.filter(|a| a.size.is_some()).map(|_| ((c, a), start)));
                    }
                    None => effect.extent = effect.extent.max(self.bytes_used(u).map_or(0, |n| start + n)),
                }
            }
            for u in &uses {
                let Some(step) = u.step.filter(|&s| reached(s)) else { continue };
                if matches!(u.access, Access::Write) || u.access == Access::Any && u.argument.is_none() {
                    continue;
                }
                // The sources but the step itself for an argument; all of them for the others.
                let (is_after, is_before) = match u.argument {
                    Some(_) => (after_others[&step], false),
                    None => (answers[1][index[&step]], is_source.contains(&step)),
                };
                if is_after || is_before && !reads_first(u) {
                    continue;
                }
                match u.argument {
                    Some(a) => effect.needs.on.push(a),
                    None => effect.needs.always = true,
                }
            }
        }
        let is_tested = uses.iter().any(|u| u.access == Access::Any && u.argument.is_none() && !u.in_out);
        (effect, is_tested)
    }

    /// Which of these uses may get the value which there is at an entry, if only to change it: on a way to it no statement
    /// gives all of its item another. All of them, where what the program does is not known.
    fn taken(&self, uses: &[&Use], entry: StepId) -> Depends {
        let p = self.p;
        let is_here = |u: &Use| u.program == self.id && u.step.is_some();
        let is_known = p.flow.complete && p.gaps.is_empty() && !p.flow.asynchronous && uses.iter().all(|u| is_here(u));
        let mut out = Depends::default();
        // What is reached without one of these steps before it.
        let mut reached: HashMap<Vec<StepId>, HashSet<StepId>> = HashMap::new();
        for u in uses.iter().filter(|u| !matches!(u.access, Access::Write | Access::Length)) {
            let argument = u.argument.filter(|_| u.program == self.id);
            if argument.is_none() && out.always {
                continue;
            }
            if let Some(step) = u.step.filter(|_| is_known) {
                let mut sets: Vec<StepId> = uses.iter().filter(|w| self.surely_sets(w, u.item)).filter_map(|w| w.step).collect();
                sets.sort_unstable();
                sets.dedup();
                // What PERFORM varies has its first value when UNTIL is tested.
                let is_tested = sets.contains(&step) && path(&u.node).iter().any(|n| n.is_node_named("until"));
                let others = sets.iter().copied().collect();
                if is_tested || !reached.entry(sets).or_insert_with(|| self.before(entry, &others)).contains(&step) {
                    continue;
                }
            }
            match argument {
                Some(a) => out.on.push(a),
                None => out.always = true,
            }
        }
        out
    }

    /// Whether a use certainly gives all of an item another value.
    fn surely_sets(&self, w: &Use, item: ItemId) -> bool {
        const ARITHMETIC: [&str; 5] = ["computeStatement", "addStatement", "subtractStatement", "multiplyStatement", "divideStatement"];
        if w.access != Access::Write || w.implicit || w.may_keep || w.item != item && !self.contains(w.item, item) {
            return false;
        }
        let is_table = |i: ItemId| self.p.items[i].occurs.is_some();
        if is_table(w.item) || self.groups_of(w.item).any(is_table) || calls::varies(self.p, w.item) || says_part(&w.node) {
            return false;
        }
        let path = path(&w.node);
        let Some(statement) = path.first() else { return false };
        match statement.name().unwrap_or_default() {
            "moveStatement" | "performStatement" | "setStatement" => true,
            // FILLER keeps its value. With REPLACING only the items of its categories are written.
            "initializeStatement" => !self.p.items[w.item].is_group(),
            kind => ARITHMETIC.contains(&kind) && !self.may_keep_target(statement, kind),
        }
    }

    /// Whether the targets of an arithmetic statement may have the values from before it: with ON SIZE ERROR; with NOT ON SIZE ERROR
    /// alone where that keeps them too; and after a division, or a power, where the program goes on after a division by zero.
    fn may_keep_target(&self, statement: &Rc<Tree>, kind: &str) -> bool {
        use cobaltite_rules::{DivisionByZero, NotAlone};
        let run = &self.p.settings.rules.run;
        if statement.has_child("onSizeError") || statement.has_child("notOnSizeError") && run.not_alone_size_errors != Some(NotAlone::NoPhrase) {
            return true;
        }
        let words: Vec<String> = statement.tokens().iter().filter(|t| counts(t)).map(|t| t.text().to_string()).collect();
        // `**` is two tokens.
        let has_power = words.iter().any(|w| w == "**" || w == "^") || words.windows(2).any(|w| w[0] == "*" && w[1] == "*");
        let divides = kind == "divideStatement" || words.iter().any(|w| w == "/");
        match run.division_by_zero {
            Some(DivisionByZero::Error) => false,
            // The program ends, or the quotient gets the dividend; a power which cannot be calculated leaves the target.
            Some(DivisionByZero::Undefined | DivisionByZero::Dividend) => has_power,
            Some(DivisionByZero::Ignored) | None => has_power || divides,
        }
    }

    /// The steps which can be executed after an entry, the entry included, without one of the others before them.
    fn before(&self, entry: StepId, others: &HashSet<StepId>) -> HashSet<StepId> {
        let mut seen = HashSet::from([entry]);
        let mut todo = vec![entry];
        while let Some(i) = todo.pop() {
            if !others.contains(&i) {
                let next = following(&self.p.flow, &self.returns, &self.leaves, false, i);
                todo.extend(next.into_iter().filter(|&n| seen.insert(n)));
            }
        }
        seen
    }

    /// How many bytes of the item a statement certainly uses. Often that
    /// depends on the value, or on the other items, so `None`.
    fn bytes_used(&self, u: &Use) -> Option<u64> {
        let item = &self.p.items[u.item];
        let layout = item.layout.filter(|l| !l.moves && !u.implicit && !calls::varies(self.p, u.item))?;
        let path = path(&u.node);
        if says_part(&u.node) {
            return None;
        }
        // For an element that of the first one, as it is at least that.
        let is_number = self.p.is_number(u.item);
        let kind = path.first()?.name()?.to_string();
        let is_all = match (u.access, kind.as_str()) {
            (Access::Any | Access::Length, _) => false,
            _ if is_number => true,
            (Access::Read, "displayStatement" | "exhibitStatement") => true,
            // As much as the receiving items can take.
            (Access::Read, "moveStatement") if !is_corresponding(&path) => {
                let takes_all = |o: &&Use| {
                    o.step == u.step
                        && o.program == u.program
                        && o.access == Access::Write
                        && self.p.items[o.item].layout.is_some_and(|l| l.size >= layout.size)
                        && !calls::varies(self.p, o.item)
                };
                path.get(1).is_some_and(|n| n.is_node_named("sending"))
                    && !path[0].has_child("corresponding")
                    && self.by_step.get(&u.step).into_iter().flatten().map(|&i| &self.p.uses[i]).filter(takes_all).any(|o| !says_part(&o.node))
            }
            (Access::Write, "initializeStatement") => !item.is_group(),
            (Access::Write, "moveStatement" | "acceptStatement" | "setStatement") => true,
            _ => false,
        };
        is_all.then_some(layout.size)
    }

    fn groups_of(&self, item: ItemId) -> impl Iterator<Item = ItemId> + '_ {
        std::iter::successors(self.p.items[item].parent, |&i| self.p.items[i].parent)
    }

    /// Whether only the program itself can use the item.
    fn is_own(&self, item: ItemId) -> bool {
        let p = self.p;
        let root = self.roots[item];
        !self.unsure.contains(&root)
            && matches!(p.items[item].section, Section::WorkingStorage | Section::LocalStorage)
            && p.items[item].layout.is_some()
            && !matches!(
                p.items[item].usage,
                Usage::Index | Usage::Pointer | Usage::ProcedurePointer | Usage::ObjectReference | Usage::Other(_)
            )
            && self.items[&root].iter().all(|&i| {
                let x = &p.items[i];
                !x.external && !x.incomplete && (!x.global || self.all_complete)
            })
    }

    /// The uses of items which share storage with one.
    fn sharing(&self, item: ItemId) -> Vec<&Use> {
        let uses = self.uses.get(&self.roots[item]).into_iter().flatten().map(|&i| &self.p.uses[i]);
        uses.filter(|u| self.overlap(u.item, item)).collect()
    }

    /// Whether it, or a part of it, has one from the start.
    fn has_value(&self, item: ItemId) -> bool {
        let items = &self.items[&self.roots[item]];
        items.iter().any(|&i| (self.p.items[i].value.is_some() || self.is_constant(i)) && self.overlap(i, item))
    }

    /// [MF] The ways to the storage of an item which do not name the item, one with it in it, or one in it.
    fn ways_beside(&self, item: ItemId) -> Vec<Way> {
        let is_beside = |w: &&Way| self.roots[w.item] == self.roots[item] && !crate::given::share_byte(self.p, w.item, item);
        self.ways.iter().filter(is_beside).cloned().collect()
    }

    fn is_constant(&self, item: ItemId) -> bool {
        self.p.items[item].name.as_deref().is_some_and(|n| CONSTANTS.contains(&n))
    }

    fn contains(&self, group: ItemId, item: ItemId) -> bool {
        self.groups_of(item).any(|i| i == group)
    }

    /// For two items with the same root.
    fn overlap(&self, a: ItemId, b: ItemId) -> bool {
        overlap(self.p, a, b)
    }

    /// For each question, a set of steps and the steps asked about: whether each of these can be
    /// executed at some time after one of the set, as a walk of the flow from the set finds them. If the data is kept,
    /// also in the next call of the program.
    fn after_all(&self, questions: &[(&[StepId], &[StepId])], is_kept: bool) -> Vec<Vec<bool>> {
        if questions.is_empty() {
            return Vec::new();
        }
        let flow = &self.p.flow;
        let later = self.later[usize::from(is_kept)].get_or_init(|| Later::new(flow, &self.returns, &self.leaves, is_kept));
        later.answer(questions)
    }

    /// The steps which can be executed at some time after one of these. If the
    /// data is kept, also those in the next call of the program. A walk of the
    /// flow for each set: [`Judge::after_all`] answers the same in one pass for
    /// 64 of them, and the tests check that against this.
    #[cfg(test)]
    fn after(&self, from: &[StepId], is_kept: bool) -> Vec<bool> {
        let flow = &self.p.flow;
        let mut seen = vec![false; flow.steps.len()];
        let mut todo = from.to_vec();
        while let Some(i) = todo.pop() {
            let mut go = |n: StepId| {
                if !std::mem::replace(&mut seen[n], true) {
                    todo.push(n);
                }
            };
            if is_kept && self.leaves.contains(&i) {
                flow.entries.iter().for_each(|&e| go(e));
            }
            match flow.steps[i].kind {
                StepKind::Perform { first, .. } => go(flow.procedures[first].0),
                StepKind::End(p) => {
                    flow.steps[i].next.iter().for_each(|&n| go(n));
                    for &r in self.returns.get(&p).into_iter().flatten() {
                        flow.steps[r].next.iter().for_each(|&n| go(n));
                    }
                }
                _ => flow.steps[i].next.iter().for_each(|&n| go(n)),
            }
        }
        seen
    }
}

/// The steps which come right after one in a walk of the flow: after a PERFORM the
/// start of what it performs; after the end of a procedure what follows it, and what follows
/// each PERFORM which ends with it; if the data is kept, after a step which returns to the caller
/// also the entries.
pub(crate) fn following(flow: &Flow, returns: &HashMap<usize, Vec<StepId>>, leaves: &HashSet<StepId>, is_kept: bool, i: StepId) -> Vec<StepId> {
    let mut out = Vec::new();
    if is_kept && leaves.contains(&i) {
        out.extend(&flow.entries);
    }
    match flow.steps[i].kind {
        StepKind::Perform { first, .. } => out.push(flow.procedures[first].0),
        StepKind::End(p) => {
            out.extend(&flow.steps[i].next);
            for &r in returns.get(&p).into_iter().flatten() {
                out.extend(&flow.steps[r].next);
            }
        }
        _ => out.extend(&flow.steps[i].next),
    }
    out
}

/// What can be executed after what, for many questions at once (T0236). The graph of
/// [`following`] is reduced to its strongly connected components; in their topological order one
/// pass answers 64 questions, one bit each. A step comes after one of a set if its component
/// can be reached from the component of one of the set by one edge or more, or if it is in the
/// same component and that has a cycle.
struct Later {
    /// The component of each step, numbered in topological order.
    component: Vec<u32>,
    /// For each component: whether a path of one step or more leads from it to itself.
    cyclic: Vec<bool>,
    /// For each component: those which follow it directly, all with higher numbers.
    next: Vec<Vec<u32>>,
}

impl Later {
    fn new(flow: &Flow, returns: &HashMap<usize, Vec<StepId>>, leaves: &HashSet<StepId>, is_kept: bool) -> Later {
        let edges: Vec<Vec<StepId>> = (0..flow.steps.len()).map(|i| following(flow, returns, leaves, is_kept, i)).collect();
        let (found, count) = components(&edges);
        // Tarjan finds a component after all those which it leads to.
        let component: Vec<u32> = found.iter().map(|&c| (count - 1 - c as usize) as u32).collect();
        let mut sizes = vec![0usize; count];
        for &c in &component {
            sizes[c as usize] += 1;
        }
        let mut cyclic: Vec<bool> = sizes.iter().map(|&n| n > 1).collect();
        let mut next = vec![Vec::new(); count];
        for (i, to) in edges.iter().enumerate() {
            let c = component[i];
            for &j in to {
                let d = component[j];
                if c != d {
                    next[c as usize].push(d);
                } else if i == j {
                    cyclic[c as usize] = true;
                }
            }
        }
        for n in &mut next {
            n.sort_unstable();
            n.dedup();
        }
        Later { component, cyclic, next }
    }

    /// See [`Judge::after_all`].
    fn answer(&self, questions: &[(&[StepId], &[StepId])]) -> Vec<Vec<bool>> {
        let n = self.cyclic.len();
        // For each component, by a bit for each question: whether one of its set is in it, and
        // whether one of its set is in a component before it, from which it can be reached.
        let (mut from, mut reached) = (vec![0u64; n], vec![0u64; n]);
        let mut out = Vec::with_capacity(questions.len());
        for chunk in questions.chunks(64) {
            from.fill(0);
            reached.fill(0);
            for (bit, (sources, _)) in chunk.iter().enumerate() {
                for &s in sources.iter() {
                    from[self.component[s] as usize] |= 1u64 << bit;
                }
            }
            for c in 0..n {
                let carried = reached[c] | from[c];
                if carried != 0 {
                    for &d in &self.next[c] {
                        reached[d as usize] |= carried;
                    }
                }
            }
            for (bit, (_, targets)) in chunk.iter().enumerate() {
                let is_after = |t: StepId| {
                    let c = self.component[t] as usize;
                    let bits = reached[c] | if self.cyclic[c] { from[c] } else { 0 };
                    (bits >> bit) & 1 == 1
                };
                out.push(targets.iter().map(|&t| is_after(t)).collect());
            }
        }
        out
    }
}

/// The strongly connected components of a graph (Tarjan's algorithm, without recursion): for
/// each node its component, numbered so that a component comes after all those it leads to; and
/// how many there are.
fn components(edges: &[Vec<usize>]) -> (Vec<u32>, usize) {
    const NONE: u32 = u32::MAX;
    let n = edges.len();
    let (mut index, mut low) = (vec![NONE; n], vec![0u32; n]);
    let (mut on_stack, mut stack) = (vec![false; n], Vec::new());
    let mut component = vec![NONE; n];
    let (mut count, mut next) = (0usize, 0u32);
    // The nodes being visited, with the number of their edges already followed.
    let mut visits: Vec<(usize, usize)> = Vec::new();
    for root in 0..n {
        if index[root] != NONE {
            continue;
        }
        (index[root], low[root]) = (next, next);
        next += 1;
        stack.push(root);
        on_stack[root] = true;
        visits.push((root, 0));
        while let Some(top) = visits.last_mut() {
            let v = top.0;
            if let Some(&w) = edges[v].get(top.1) {
                top.1 += 1;
                if index[w] == NONE {
                    (index[w], low[w]) = (next, next);
                    next += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    visits.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            visits.pop();
            if let Some(&(u, _)) = visits.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == index[v] {
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    component[w] = count as u32;
                    if w == v {
                        break;
                    }
                }
                count += 1;
            }
        }
    }
    (component, count)
}

/// Whether two items of a program share storage: the same, one in the other, or one where the
/// other is by REDEFINES or RENAMES, or in another record of the same record area.
pub fn share_storage(p: &Program, a: ItemId, b: ItemId) -> bool {
    first_there(p, p.record_of(a)) == first_there(p, p.record_of(b)) && overlap(p, a, b)
}

/// The uses of what shares storage with an item.
pub(crate) fn of_storage(p: &Program, item: ItemId) -> impl Iterator<Item = &Use> {
    let root = first_there(p, p.record_of(item));
    p.uses.iter().filter(move |u| first_there(p, p.record_of(u.item)) == root && overlap(p, u.item, item))
}

/// Whether two items have a part of their storage in common.
pub(crate) fn share(p: &Program, a: ItemId, b: ItemId) -> bool {
    let root = |i: ItemId| first_there(p, p.record_of(i));
    root(a) == root(b) && overlap(p, a, b)
}

/// For two items with the same root.
fn overlap(p: &Program, a: ItemId, b: ItemId) -> bool {
    if p.items[a].level == 66 || p.items[b].level == 66 {
        return true;
    }
    let up = |mut i: ItemId| {
        let mut out = vec![i];
        while let Some(p) = p.items[i].parent {
            out.push(p);
            i = p;
        }
        out.reverse();
        out
    };
    let (a, b) = (up(a), up(b));
    match a.iter().zip(&b).find(|(x, y)| x != y) {
        // One contains the other.
        None => true,
        Some((&x, &y)) => first_there(p, x) == first_there(p, y),
    }
}

/// Whether a name is one of an operand with a reference modification: its own name or a qualifier. A name in a subscript, in an argument
/// or in a reference modification stands for an operand of its own, which ends there.
fn says_part(node: &Rc<Tree>) -> bool {
    let mut around = path(node).into_iter().rev().take_while(|n| !is_within_operand(n));
    around.any(|n| ["identifier", "identifier_format2"].iter().any(|i| n.is_node_named(i)) && has_part(&n))
}

/// Whether a step returns to the caller, if there is one.
pub fn gives_back(step: &StepKind) -> bool {
    let StepKind::Statement(s) = step else { return matches!(step, StepKind::Finish) };
    let Some(kind) = s.children().into_iter().find(|c| c.is_node()) else { return false };
    kind.is_node_named("gobackStatement")
        || (kind.is_node_named("exitStatement")
            && kind.child_named("endpoint").is_some_and(|e| matches!(name_of(&e).as_str(), "PROGRAM" | "METHOD" | "FUNCTION")))
}

/// [MF] Whether a use of an item of `p` can be one of another item of its record: with NOBOUND and NOBOUNDOPT a subscript which is
/// not a literal can lead to what is before or behind the table (HRCDRHCDIR1H, HRCDRHCDIR1I).
pub fn leaves_its_table(p: &Program, u: &Use) -> bool {
    if p.settings.checks_bounds || p.settings.cuts_subscripts {
        return false;
    }
    let is_name = |n: &Rc<Tree>| ["dataName", "qualifiedDataName", "identifier_format2", "identifier"].iter().any(|k| n.is_node_named(k));
    let is_known = |s: &Rc<Tree>| s.all_text().trim().bytes().all(|b| b.is_ascii_digit());
    std::iter::successors(Some(u.node.clone()), |n| n.parent().filter(is_name)).any(|n| {
        ["subscript", "arithmeticSubscript"].iter().any(|k| n.children_named(k).iter().any(|s| !is_known(s)))
    })
}

/// The item of which one redefines the storage, or itself; for a record of a file the first one in the record area.
pub fn first_there(p: &Program, mut item: ItemId) -> ItemId {
    while let Some(i) = p.items[item].redefines {
        item = i;
    }
    let x = &p.items[item];
    x.file.filter(|_| x.parent.is_none()).and_then(|f| p.files[f].first_record).unwrap_or(item)
}

#[cfg(test)]
mod tests {
    //! [`Later`] answers what [`Judge::after`] does, by walks of the flow (T0236): checked for
    //! each step and some sets of them, and through the remarks and the effects on parameters,
    //! which the judge made with walks before. Loops, PERFORM THRU, GO TO and GO TO DEPENDING,
    //! falling through, ALTER, sections, ENTRY, GOBACK and EXIT PROGRAM, and a program in another.

    use super::*;
    use crate::{analyze, Model, Options};
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

    fn model(source: &str) -> Model {
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        analyze(&results.tree.unwrap(), Options::default())
    }

    fn program(header: &str, procedure: &str) -> String {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {header}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 A PIC 9.\n01 V PIC 9 VALUE 1.\nPROCEDURE DIVISION.\n{procedure}\n"
        )
    }

    const NESTED: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 A PIC 9.\nPROCEDURE DIVISION.\nM. CALL 'INNER' USING A. DISPLAY A. CALL 'INNER' USING A. STOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 B PIC 9.\n\
        LINKAGE SECTION.\n01 L PIC 9.\nPROCEDURE DIVISION USING L.\n\
        N. IF B = 0 DISPLAY L END-IF. PERFORM UNTIL B > 3 ADD 1 TO B MOVE B TO L END-PERFORM. GOBACK.\n\
        END PROGRAM INNER.\nEND PROGRAM OUTER.\n";

    /// The procedures of the tests.
    const PROCEDURES: [&str; 6] = [
        // Loops: out of line with VARYING, WITH TEST AFTER, TIMES.
        "M. PERFORM P VARYING V FROM 1 BY 1 UNTIL V > 3. PERFORM WITH TEST AFTER UNTIL A = 5 ADD 1 TO A END-PERFORM.\n\
         PERFORM 2 TIMES DISPLAY A END-PERFORM. STOP RUN.\nP. DISPLAY V.",
        // PERFORM THRU, sections, falling through.
        "S1 SECTION.\nM. PERFORM P THRU Q. PERFORM S2. DISPLAY A. STOP RUN.\nP. MOVE 1 TO A.\nQ. DISPLAY A.\n\
         S2 SECTION.\nR. MOVE 2 TO A.\nU. DISPLAY A.",
        // GO TO, GO TO DEPENDING, ENTRY, GOBACK, EXIT PROGRAM.
        "M. GO TO P Q DEPENDING ON V. DISPLAY A. GOBACK.\nP. MOVE 1 TO A. GO TO M.\n\
         Q. IF A = 1 GO TO P END-IF. ENTRY 'E'. DISPLAY A. EXIT PROGRAM.",
        // ALTER.
        "M. ALTER X TO PROCEED TO C. GO TO X.\nX. GO TO B.\nB. DISPLAY A. STOP RUN.\nC. MOVE 1 TO A. GO TO M.",
        // Passed to another program before and after it is used.
        "M. DISPLAY A. CALL 'X' USING A. PERFORM P. CALL 'Y' USING A V. STOP RUN.\nP. DISPLAY A V.",
        // A PERFORM of the paragraph it is in, and one which is never executed.
        "M. PERFORM P. STOP RUN.\nP. IF A = 1 PERFORM P END-IF. MOVE 1 TO A.\nQ. DISPLAY A.",
    ];

    /// 40 paragraphs which perform and go to each other: more than 64 steps, so more than
    /// one pass, and large components.
    fn tangled() -> String {
        let mut out = String::new();
        for i in 0..40 {
            let (to, perform) = ((i * 7 + 3) % 40, (i * 11 + 5) % 40);
            let set = if i % 3 == 0 { "MOVE 1 TO A." } else { "DISPLAY A." };
            out.push_str(&format!("P{i}. {set} IF V = {} GO TO P{to} END-IF. IF V = 2 PERFORM P{perform} END-IF.\n", i % 10));
        }
        out.push_str("PZ. STOP RUN.");
        out
    }

    fn sources() -> Vec<String> {
        let mut out: Vec<String> = PROCEDURES.iter().map(|p| program("T", p)).collect();
        out.extend(PROCEDURES.iter().map(|p| program("T IS INITIAL", p)));
        out.push(program("T", &tangled()));
        out.push(NESTED.to_string());
        out
    }

    #[test]
    fn later_answers_as_the_walks_of_after() {
        let options = Options::default();
        let (mut cyclic, mut passes, mut kinds) = (false, false, HashSet::new());
        for source in sources() {
            let m = model(&source);
            let ways = crate::given::ways(&m);
            for (id, p) in m.programs.iter().enumerate() {
                let moved = crate::counts::moved(&m);
                let judge = Judge::new(p, id, true, &options, &ways[id], &moved[id]);
                let n = p.flow.steps.len();
                let all: Vec<StepId> = (0..n).collect();
                let mut sets: Vec<Vec<StepId>> = (0..n).map(|s| vec![s]).collect();
                sets.extend([Vec::new(), (0..n).step_by(3).collect(), (1..n).step_by(5).collect(), p.flow.entries.clone()]);
                let questions: Vec<(&[StepId], &[StepId])> = sets.iter().map(|s| (&s[..], &all[..])).collect();
                for is_kept in [false, true] {
                    let answers = judge.after_all(&questions, is_kept);
                    assert_eq!(answers.len(), sets.len());
                    for (from, answer) in sets.iter().zip(&answers) {
                        assert_eq!(answer, &judge.after(from, is_kept), "{source}\nfrom {from:?}, kept: {is_kept}");
                    }
                    cyclic |= judge.later[usize::from(is_kept)].get().is_some_and(|l| l.cyclic.iter().any(|&c| c));
                }
                passes |= sets.len() > 64;
                kinds.extend(p.flow.steps.iter().map(|s| std::mem::discriminant(&s.kind)));
            }
        }
        assert!(cyclic && passes, "cycles: {cyclic}, more than 64 questions: {passes}");
        // Statement, Start, End, Perform, Round, Finish.
        assert_eq!(kinds.len(), 6);
    }

    #[test]
    fn remarks_and_effects_as_with_walks() {
        let options = Options::default();
        let mut parameters = 0;
        for source in sources() {
            let m = model(&source);
            let ways = crate::given::ways(&m);
            for (id, p) in m.programs.iter().enumerate() {
                let moved = crate::counts::moved(&m);
                let judge = Judge::new(p, id, true, &options, &ways[id], &moved[id]);
                let ((out, pending), (old_out, old_pending)) = (judge.remarks(), judge.remarks_by_walks());
                let said = |out: &[(Rc<Tree>, &'static str, String)]| {
                    out.iter().map(|(n, rule, text)| (Rc::as_ptr(n), *rule, text.clone())).collect::<Vec<_>>()
                };
                assert_eq!(said(&out), said(&old_out), "{source}");
                assert_eq!(format!("{pending:?}"), format!("{old_pending:?}"), "{source}");
                let headers = calls::headers(p, id);
                for h in &headers {
                    for d in h.parameters.iter().flatten() {
                        let Some(item) = d.item else { continue };
                        let effect = judge.effect(item, h.step, d.by_value, &headers);
                        assert_eq!(effect, judge.effect_by_walks(item, h.step, d.by_value, &headers), "{source}");
                        parameters += 1;
                    }
                }
            }
        }
        assert!(parameters > 0);
    }

    /// What the walks found, and still is: items used before they are given a value.
    #[test]
    fn used_before_set_through_the_flow() {
        const EARLY: &str = "A is used before it is given a value";
        let check = |procedure: &str, expected: &[&str]| {
            let m = model(&program("T IS INITIAL", procedure));
            let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
            assert_eq!(found, expected, "{procedure}");
        };
        // PERFORM THRU
        check("M. PERFORM P THRU Q. STOP RUN.\nP. DISPLAY A.\nQ. MOVE 1 TO A.", &[EARLY]);
        check("M. PERFORM P THRU Q. DISPLAY A. STOP RUN.\nP. CONTINUE.\nQ. MOVE 1 TO A.", &[]);
        // GO TO back
        check("M. CONTINUE.\nP. IF V = 1 DISPLAY A STOP RUN END-IF. MOVE 1 TO A. GO TO P.", &[]);
        check("M. CONTINUE.\nP. IF V = 1 DISPLAY A STOP RUN END-IF. MOVE 1 TO A. STOP RUN.", &[EARLY]);
        // Falling through
        check("P. DISPLAY A.\nQ. MOVE 1 TO A. STOP RUN.", &[EARLY]);
        check("Q. MOVE 1 TO A.\nP. DISPLAY A. STOP RUN.", &[]);
        // Sections
        check("S1 SECTION.\nP. PERFORM S2. DISPLAY A. STOP RUN.\nS2 SECTION.\nQ. MOVE 1 TO A.", &[]);
        check("S1 SECTION.\nP. PERFORM S2. MOVE 1 TO A. STOP RUN.\nS2 SECTION.\nQ. DISPLAY A.", &[EARLY]);
    }

    // The judge as it was before T0236, with a walk of the flow for each question.
    impl Judge<'_> {
        fn remarks_by_walks(&self) -> (Vec<(Rc<Tree>, &'static str, String)>, Vec<Pending>) {
            let p = self.p;
            let reach = p.flow.reach();
            let (mut out, mut pending) = (Vec::new(), Vec::new());
            let mut behind: HashMap<(StepId, bool), Vec<bool>> = HashMap::new();
            let mut unused: Vec<ItemId> = Vec::new();
            let mut seen = HashSet::new();
            for item in p.uses.iter().map(|u| u.item) {
                if !seen.insert(item) || !self.is_own(item) {
                    continue;
                }
                // FILLER has uses only by its condition names.
                let of_condition = || p.uses.iter().find(|u| u.item == item).map(|u| name_of(&u.node));
                let name = p.items[item].name.clone().or_else(of_condition).unwrap_or_default();
                // The arguments depend on the programs which are called.
                let (passed, others): (Vec<&Use>, Vec<&Use>) =
                    self.sharing(item).into_iter().partition(|u| u.argument.is_some() && u.program == self.id);
                // What is said first holds, if it does.
                let groups: Vec<ItemId> = self.groups_of(item).collect();
                let mut say = |u: &Use, what: &str, is_unused: bool, unread: Vec<ArgumentId>, unwritten: Vec<ArgumentId>| {
                    let needed = u.argument.filter(|_| u.program == self.id && !is_unused);
                    let text = match needed {
                        Some((c, _)) => format!("{name} is used by {}, but {what}", p.calls[c].to.join(" or ")),
                        None => match what {
                            BEFORE => format!("{name} is used before it is given a value"),
                            _ if is_unused => format!("{name} is given a value, but {what}"),
                            _ => format!("{name} is used, but {what}"),
                        },
                    };
                    let rule = match what {
                        _ if is_unused => crate::remarks::NEVER_USED,
                        BEFORE => crate::remarks::USED_BEFORE_SET,
                        _ => crate::remarks::NEVER_SET,
                    };
                    let is_certain = unread.is_empty() && unwritten.is_empty() && needed.is_none();
                    let unless = self.ways_beside(item);
                    if is_certain && unless.is_empty() && !pending.iter().any(|r: &Pending| r.item == item) {
                        out.push((u.node.clone(), rule, text));
                    } else {
                        pending.push(Pending {
                            place: u.node.clone(),
                            text,
                            rule,
                            item,
                            groups: groups.clone(),
                            is_unused,
                            if_none_reads: unread,
                            if_none_writes: unwritten,
                            unless,
                            if_needed: needed,
                            if_set: u.argument.filter(|_| is_unused),
                        });
                    }
                    is_certain
                };
                let arguments = |of: &[&Use]| of.iter().filter_map(|u| u.argument).collect::<Vec<_>>();
                // Those in this program which say what they do with it.
                let own = |wanted: &'static [Access]| {
                    let is = move |u: &&Use| {
                        u.item == item && u.program == self.id && !u.implicit && wanted.contains(&u.access)
                    };
                    p.uses.iter().filter(is).filter_map(|u| Some((u, u.step?)))
                };
                let mut sets = own(&[Access::Write, Access::Update]);
                if others.iter().all(|o| matches!(o.access, Access::Write | Access::Update | Access::Length)) {
                    match sets.next() {
                        _ if unused.iter().any(|&i| self.contains(i, item)) => {}
                        Some((u, _)) => {
                            say(u, "it is never used", true, arguments(&passed), Vec::new());
                        }
                        None => {
                            for u in passed.iter().filter(|u| self.is_returned(u, item)) {
                                say(u, "it is never used", true, arguments(&passed), Vec::new());
                            }
                        }
                    }
                    if passed.is_empty() {
                        unused.push(item);
                        continue;
                    }
                }
                if self.options.initialized || self.has_value(item) {
                    continue;
                }
                let gets: Vec<(&Use, StepId)> = own(&[Access::Read, Access::Update, Access::ReadWrite, Access::Any])
                    .filter(|(u, step)| reach.steps[*step] && (u.access != Access::Any || u.argument.is_some()))
                    .collect();
                // After the others it has a value only if it had one before.
                let sources: Vec<&Use> =
                    others.into_iter().filter(|o| matches!(o.access, Access::Write | Access::Any)).collect();
                // All but the one which uses it.
                let without = |of: Vec<&Use>, u: &Use| arguments(&of).into_iter().filter(|&a| Some(a) != u.argument).collect::<Vec<_>>();
                if sources.is_empty() && gets.iter().any(|(u, _)| say(u, "never given a value", false, Vec::new(), without(passed.clone(), u))) {
                    continue;
                }
                let is_here = |s: &&Use| s.program == self.id && s.step.is_some();
                if p.flow.asynchronous || !sources.iter().all(is_here) || !passed.iter().all(is_here) {
                    continue;
                }
                if sources.is_empty() && passed.is_empty() {
                    continue;
                }
                let is_kept = p.items[item].section != Section::LocalStorage && !p.is_initial;
                let from: Vec<StepId> = sources.iter().filter_map(|s| s.step).collect();
                let after = self.after(&from, is_kept);
                for (u, step) in gets {
                    let first = u.argument.is_some() || reads_first(u);
                    if after[step] || from.contains(&step) && !first {
                        continue;
                    }
                    let before = passed.iter().copied().filter(|a| {
                        let at = a.step.unwrap_or_default();
                        at == step && !first || behind.entry((at, is_kept)).or_insert_with(|| self.after(&[at], is_kept))[step]
                    });
                    if say(u, BEFORE, false, Vec::new(), without(before.collect(), u)) {
                        break;
                    }
                }
            }
            (out, pending)
        }

        fn effect_by_walks(&self, item: ItemId, entry: StepId, by_value: bool, headers: &[calls::Header]) -> (Effect, bool) {
            let p = self.p;
            let declared = |n: &Rc<Tree>| {
                headers.iter().flat_map(|h| h.parameters.iter().flatten().chain(&h.gives)).any(|d| Rc::ptr_eq(&d.node, n))
            };
            let uses: Vec<&Use> = self.sharing(item).into_iter().filter(|u| u.access != Access::Length && !declared(&u.node)).collect();
            let depends = |wanted: &[Access]| Depends {
                always: uses.iter().any(|u| u.argument.filter(|_| u.program == self.id).is_none() && wanted.contains(&u.access)),
                on: uses.iter().filter(|u| u.program == self.id).filter_map(|u| u.argument).collect(),
            };
            let mut effect = Effect {
                reads: depends(&[Access::Read, Access::ReadWrite, Access::Any]),
                writes: depends(&[Access::Write, Access::Update, Access::ReadWrite, Access::Any]),
                takes: self.taken(&uses, entry),
                ..Default::default()
            };
            if by_value {
                effect.writes = Depends::default();
            }
            let is_here = |u: &&Use| u.program == self.id && u.step.is_some();
            if p.flow.complete && p.gaps.is_empty() && !p.flow.asynchronous && uses.iter().all(is_here) {
                let sources: Vec<StepId> =
                    uses.iter().filter(|u| matches!(u.access, Access::Write | Access::Any)).filter_map(|u| u.step).collect();
                let mut reached = self.after(&[entry], false);
                reached[entry] = true;
                for u in uses.iter().filter(|u| u.step.is_some_and(|s| reached[s])) {
                    let Some(start) = p.items[u.item].layout.map(|l| l.offset) else { continue };
                    match u.argument {
                        Some((c, a)) => {
                            let argument = p.calls[c].arguments.as_ref().and_then(|x| x.get(a));
                            effect.extent_on.extend(argument.filter(|a| a.size.is_some()).map(|_| ((c, a), start)));
                        }
                        None => effect.extent = effect.extent.max(self.bytes_used(u).map_or(0, |n| start + n)),
                    }
                }
                for u in &uses {
                    let Some(step) = u.step.filter(|&s| reached[s]) else { continue };
                    let before: Vec<StepId> = sources.iter().copied().filter(|&s| u.argument.is_none() || s != step).collect();
                    if matches!(u.access, Access::Write) || u.access == Access::Any && u.argument.is_none() {
                        continue;
                    }
                    if self.after(&before, false)[step] || before.contains(&step) && !reads_first(u) {
                        continue;
                    }
                    match u.argument {
                        Some(a) => effect.needs.on.push(a),
                        None => effect.needs.always = true,
                    }
                }
            }
            let is_tested = uses.iter().any(|u| u.access == Access::Any && u.argument.is_none() && !u.in_out);
            (effect, is_tested)
        }
    }
}

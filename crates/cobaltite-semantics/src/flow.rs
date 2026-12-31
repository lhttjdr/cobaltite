//! Fourth pass: the flow of control through the procedure division.
//!
//! [`Flow`] is a graph of steps. Most are statements; others stand for where
//! a section or paragraph starts and ends, and for the `PERFORM` of a range
//! of them. [`Flow::reach`] tells what can be executed. It follows a
//! `PERFORM` into its range, and goes on after it only if the end of the
//! range can be reached. It does not look at conditions, and where it is in
//! doubt it takes the step to be reachable.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::*;
use crate::*;

pub type StepId = usize;

/// The flow of control in a program.
#[derive(Clone, Debug, Default)]
pub struct Flow {
    pub steps: Vec<Step>,
    /// Where the program can be entered: its first statement, and the
    /// ENTRY statements.
    pub entries: Vec<StepId>,
    /// The start and the end of each of [`Program::procedures`].
    pub procedures: Vec<(StepId, StepId)>,
    /// The declarative sections (in [`Program::procedures`]), which the
    /// run-time system performs.
    pub declaratives: Vec<usize>,
    /// Whether all text was there and understood, and all procedure names are
    /// known. If not, there may be more ways to go than these.
    pub complete: bool,
    /// Whether some of it can be executed at other times than the steps tell:
    /// by declaratives, or by CICS when it has an exceptional condition.
    pub asynchronous: bool,
    /// The statements which follow each other.
    blocks: Vec<Vec<StepId>>,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub kind: StepKind,
    /// The innermost section or paragraph it is in.
    pub procedure: Option<usize>,
    /// The steps which can follow this one. After a [`StepKind::Perform`]
    /// only those after its return.
    pub next: Vec<StepId>,
    /// Why each of [`Step::next`] follows: one or more for each, in the order they were found.
    pub cases: Vec<(StepId, Case)>,
    /// For a statement: what comes after it as a whole, where a USE procedure returns to, also
    /// when no link goes there.
    pub after: Option<StepId>,
}

/// Why a step follows another: the branch of a statement, or what a PERFORM, GO TO or
/// WHENEVER does. The names are those of docs/ai/graph-export/README.md.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Case {
    /// The next statement, or the one after a statement with branches.
    Next,
    True,
    False,
    /// The n-th WHEN of EVALUATE or SEARCH, from 1.
    When(usize),
    WhenOther,
    /// A phrase such as AT END: `at-end`, `not-invalid-key`, `size-error`, `eop`.
    Event(&'static str),
    GoTo,
    /// GO TO DEPENDING ON, the n-th procedure from 1.
    GoToN(usize),
    /// GO TO DEPENDING ON with a value out of range.
    GoToOther,
    /// A GO TO which ALTER may change, to a procedure which an ALTER sets.
    Altered,
    /// Into what a PERFORM, SORT, MERGE or XML PARSE performs.
    Perform,
    /// From a [`StepKind::Perform`] to what follows its return.
    Return,
    /// The test of a PERFORM with TIMES, UNTIL or VARYING: once more, and out.
    Loop,
    LoopExit,
    /// EXEC SQL through the WHENEVER of a condition: `sqlerror`, `sqlwarning`, `notfound`.
    Sql(String),
    /// EXEC CICS through HANDLE CONDITION, AID or ABEND, with the condition as written.
    Cics(String),
}

impl Case {
    /// The name of docs/ai/graph-export/README.md.
    pub fn name(&self) -> String {
        match self {
            Case::Next => "next".into(),
            Case::True => "true".into(),
            Case::False => "false".into(),
            Case::When(n) => format!("when:{n}"),
            Case::WhenOther => "when:other".into(),
            Case::Event(e) => (*e).into(),
            Case::GoTo => "go-to".into(),
            Case::GoToN(n) => format!("go-to:{n}"),
            Case::GoToOther => "go-to:other".into(),
            Case::Altered => "altered".into(),
            Case::Perform => "perform".into(),
            Case::Return => "return".into(),
            Case::Loop => "loop".into(),
            Case::LoopExit => "loop-exit".into(),
            Case::Sql(c) => c.to_lowercase().replace(' ', ""),
            Case::Cics(c) => format!("cics:{c}"),
        }
    }
}

#[derive(Clone, Debug)]
pub enum StepKind {
    /// A `statement` node. Where it has others in it, such as the branches of
    /// an IF, it is what comes before them.
    Statement(Rc<Tree>),
    /// The start of a section or paragraph.
    Start(usize),
    /// Its end. Control goes on to the next steps, unless it got here from a
    /// PERFORM of which this is the end.
    End(usize),
    /// Executes a section or paragraph, or the range from one to another.
    Perform { first: usize, last: usize },
    /// After each round of the PERFORM of a step: evaluates what comes BY,
    /// and the condition WITH TEST AFTER. TIMES counts there.
    Round(StepId),
    /// The end of the procedure division.
    Finish,
}

pub use crate::uses::gives_back;

/// What can be executed; see [`Flow::reach`].
#[derive(Debug, Default)]
pub struct Reach {
    /// For each step.
    pub steps: Vec<bool>,
    /// For each section and paragraph, whether control can go on from its end
    /// to what follows it.
    pub falls_through: Vec<bool>,
}

impl Flow {
    /// The steps which can be executed, if the program is started at any of
    /// its entries and each declarative section can be performed.
    pub fn reach(&self) -> Reach {
        Walk::new(self).run()
    }

    /// The statements of each section or paragraph, those before the first one under `None`, in the order of the text, nested ones
    /// among them. A statement is the n-th of these from 1, in the ids of the graph and of coverage (docs/ai/graph-export/README.md,
    /// "Ids"): nothing else numbers them. `order`: where a node is in the text.
    pub fn statements_in_text(&self, order: impl Fn(&Rc<Tree>) -> usize) -> std::collections::BTreeMap<Option<usize>, Vec<Rc<Tree>>> {
        let mut out: std::collections::BTreeMap<Option<usize>, Vec<Rc<Tree>>> = Default::default();
        let mut seen = std::collections::HashSet::new();
        for step in &self.steps {
            if let StepKind::Statement(s) = &step.kind {
                if seen.insert(Rc::as_ptr(s)) {
                    out.entry(step.procedure).or_default().push(s.clone());
                }
            }
        }
        out.values_mut().for_each(|all| all.sort_by_key(&order));
        out
    }

    /// The number of each statement of the program whose node this is, see [`Flow::statements_in_text`].
    pub fn statement_numbers(&self, program: &Rc<Tree>) -> HashMap<*const Tree, usize> {
        let (mut order, mut stack) = (HashMap::new(), vec![program.clone()]);
        while let Some(t) = stack.pop() {
            if t.is_node_named("statement") {
                order.insert(Rc::as_ptr(&t), order.len());
            }
            stack.extend(t.children().into_iter().rev());
        }
        let all = self.statements_in_text(|s| order.get(&Rc::as_ptr(s)).copied().unwrap_or(usize::MAX));
        all.values().flat_map(|of| of.iter().enumerate().map(|(n, s)| (Rc::as_ptr(s), n + 1))).collect()
    }
}

/// What happens under one PERFORM, or in the main line of the program.
struct Frame {
    /// The procedure at the end of which it returns.
    last: Option<usize>,
    seen: Vec<u64>,
    returned: bool,
    /// The performing steps, with the frame they are in.
    waiting: Vec<(usize, StepId)>,
}

struct Walk<'a> {
    flow: &'a Flow,
    frames: Vec<Frame>,
    /// Frames by their first and last procedure.
    numbers: HashMap<(usize, usize), usize>,
    todo: Vec<(usize, StepId)>,
    reach: Reach,
}

impl<'a> Walk<'a> {
    fn new(flow: &'a Flow) -> Walk<'a> {
        let reach = Reach { steps: vec![false; flow.steps.len()], falls_through: vec![false; flow.procedures.len()] };
        Walk { flow, frames: Vec::new(), numbers: HashMap::new(), todo: Vec::new(), reach }
    }

    fn run(mut self) -> Reach {
        let main = self.frame(None);
        for &e in &self.flow.entries {
            self.go(main, e);
        }
        for &d in &self.flow.declaratives {
            self.perform(d, d);
        }
        while let Some((frame, step)) = self.todo.pop() {
            self.step(frame, step);
        }
        self.reach
    }

    fn frame(&mut self, last: Option<usize>) -> usize {
        let seen = vec![0; self.flow.steps.len().div_ceil(64)];
        self.frames.push(Frame { last, seen, returned: false, waiting: Vec::new() });
        self.frames.len() - 1
    }

    fn go(&mut self, frame: usize, step: StepId) {
        let word = &mut self.frames[frame].seen[step / 64];
        if *word & (1 << (step % 64)) == 0 {
            *word |= 1 << (step % 64);
            self.reach.steps[step] = true;
            self.todo.push((frame, step));
        }
    }

    fn perform(&mut self, first: usize, last: usize) -> usize {
        if let Some(&f) = self.numbers.get(&(first, last)) {
            return f;
        }
        let f = self.frame(Some(last));
        self.numbers.insert((first, last), f);
        self.go(f, self.flow.procedures[first].0);
        f
    }

    fn step(&mut self, frame: usize, step: StepId) {
        let flow = self.flow;
        match flow.steps[step].kind {
            StepKind::Perform { first, last } => {
                let f = self.perform(first, last);
                self.frames[f].waiting.push((frame, step));
                // It may have been left already at the end of its range, in
                // a frame further in.
                if self.frames[f].returned || self.reach.falls_through[last] {
                    self.give_back(f);
                }
            }
            StepKind::End(p) if self.frames[frame].last == Some(p) => self.give_back(frame),
            StepKind::End(p) => {
                // The end of a range can also be reached by a GO TO from what
                // the range performs. If so it returns, at least with some
                // compilers.
                if !self.reach.falls_through[p] {
                    self.reach.falls_through[p] = true;
                    for f in 0..self.frames.len() {
                        if self.frames[f].last == Some(p) {
                            self.give_back(f);
                        }
                    }
                }
                self.follow(frame, step);
            }
            _ => self.follow(frame, step),
        }
    }

    fn give_back(&mut self, frame: usize) {
        self.frames[frame].returned = true;
        for (f, step) in std::mem::take(&mut self.frames[frame].waiting) {
            self.follow(f, step);
        }
    }

    fn follow(&mut self, frame: usize, step: StepId) {
        let flow = self.flow;
        for &n in &flow.steps[step].next {
            self.go(frame, n);
        }
    }
}

pub(crate) fn analyze(p: &mut Program, id: ProgramId, whenevers: Option<&HashMap<*const Tree, Vec<crate::pro_cobol::WheneverTarget>>>) {
    p.flow = build(p, whenevers);
    crate::registers::call_functions(p, id);
    report(p);
}

// -- what cannot be reached --------------------------------------------------

fn report(p: &mut Program) {
    let flow = std::mem::take(&mut p.flow);
    if flow.complete && !flow.entries.is_empty() {
        let reach = flow.reach();
        let mut reached = vec![false; p.procedures.len()];
        let mut does_something = vec![false; p.procedures.len()];
        for (step, reachable) in flow.steps.iter().zip(&reach.steps) {
            let Some(i) = step.procedure else { continue };
            let matters = matches!(&step.kind, StepKind::Statement(s) if !only_ends(s));
            for x in std::iter::once(i).chain(p.procedures[i].section) {
                reached[x] |= reachable;
                does_something[x] |= matters;
            }
        }
        for i in 0..p.procedures.len() {
            let x = &p.procedures[i];
            // For a section as a whole it is said once. Paragraphs such as
            // `A-EXIT. EXIT.` are there for the form.
            if !reached[i] && does_something[i] && x.section.is_none_or(|s| reached[s]) {
                let text = format!("{} {} is never executed", if x.is_section { "section" } else { "paragraph" }, x.name);
                let node = x.name_node.clone();
                p.issue(Certainty::Remark, crate::remarks::NEVER_EXECUTED, &node, text);
            }
        }
        for block in &flow.blocks {
            let Some(first) = block.windows(2).find(|w| reach.steps[w[0]] && !reach.steps[w[1]]).map(|w| w[1]) else {
                continue;
            };
            let at = block.iter().position(|&s| s == first).unwrap_or_default();
            let rest = block[at..].iter().take_while(|&&s| !reach.steps[s]);
            let first = rest.filter_map(|&s| match &flow.steps[s].kind {
                StepKind::Statement(n) if !only_ends(n) => Some(n),
                _ => None,
            });
            if let Some(n) = first.into_iter().next() {
                p.issue(Certainty::Remark, crate::remarks::NEVER_EXECUTED, n, "this statement is never executed".into());
            }
        }
    }
    p.flow = flow;
}

/// Statements which are often put where control never gets, to be on the safe
/// side, or as the compiler asks for them.
fn only_ends(statement: &Rc<Tree>) -> bool {
    let Some(s) = inner(statement) else { return true };
    match s.name().unwrap_or_default() {
        "stopStatement" => stop_ends(&s),
        "exitStatement" | "gobackStatement" | "continueStatement" | "goToStatement"
        | "nextSentenceStatement" => true,
        "execCICSStatement" => first_below(&s, "cicsStatement").is_some_and(|c| cics_leaves(&c)),
        _ => false,
    }
}

// -- building the graph ------------------------------------------------------

fn build(p: &Program, whenevers: Option<&HashMap<*const Tree, Vec<crate::pro_cobol::WheneverTarget>>>) -> Flow {
    let mut divisions = Vec::new();
    find_divisions(&p.node, &mut divisions);
    let mut b = Builder {
        p,
        flow: Flow { complete: true, ..Default::default() },
        numbers: p.procedures.iter().enumerate().map(|(i, x)| (Rc::as_ptr(&x.node), i)).collect(),
        names: HashMap::new(),
        altered: HashMap::new(),
        on_sql: HashMap::new(),
        whenevers,
    };
    for r in &p.references {
        let targets: &[Target] = match &r.outcome {
            Outcome::Resolved(t) => std::slice::from_ref(t),
            Outcome::Ambiguous(all) => all,
            _ => continue,
        };
        let found: Vec<usize> = targets
            .iter()
            .filter_map(|t| if let Definition::Procedure(i) = t.definition { Some(i) } else { None })
            .collect();
        if !found.is_empty() {
            b.names.insert(Rc::as_ptr(&r.node), found);
        }
    }
    for i in 0..p.procedures.len() {
        let start = b.add(StepKind::Start(i), Some(i));
        let end = b.add(StepKind::End(i), Some(i));
        b.flow.procedures.push((start, end));
    }
    for d in &divisions {
        b.flow.complete &= not_understood(d).is_empty();
        b.look_ahead(d, &mut Default::default());
    }
    for d in &divisions {
        b.division(d);
    }
    b.flow.asynchronous |= !b.flow.declaratives.is_empty();
    b.flow
}

/// A program has one; a class has one for each of its methods. [MF] The statements after GETTER and
/// SETTER of a property have no division around them; each accessor is entered on its own
/// (GUID-DC9A6B61, and GUID-3148BD21 for an indexer).
fn find_divisions(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            _ if is_unit(&c) => {}
            "procedureDivision" => out.push(c.clone()),
            "accessor" if !c.has_child("procedureDivision") => out.push(c.clone()),
            _ => find_divisions(&c, out),
        }
    }
}

/// The node for the kind of statement.
fn inner(statement: &Rc<Tree>) -> Option<Rc<Tree>> {
    statement.children().into_iter().find(|c| c.is_node())
}

/// Whether STOP ends the run: with a literal it shows that, waits for the operator and goes on.
fn stop_ends(stop: &Rc<Tree>) -> bool {
    stop.has_child("endpoint") || matches!(second_word(stop).as_str(), "RUN" | "ERROR")
}

/// CICS commands which do not return, unless they fail.
fn cics_leaves(command: &Rc<Tree>) -> bool {
    let text = text_of(command).to_uppercase();
    let mut words = text.split(|c: char| !c.is_alphanumeric());
    matches!(words.next(), Some("RETURN" | "XCTL" | "ABEND"))
        && !words.any(|w| matches!(w, "RESP" | "RESP2" | "NOHANDLE"))
}

/// Where statements go to which do not go to the next one.
#[derive(Clone, Copy)]
struct Context {
    procedure: Option<usize>,
    next_sentence: StepId,
    /// For the innermost inline PERFORM: after it, and its next iteration.
    inline: Option<(StepId, StepId)>,
}

/// Statements in a sentence which are executed one after the other.
enum Part {
    Statement(Rc<Tree>),
    /// A statement for an event, such as AT END, on its own.
    Event(Rc<Tree>),
}

struct Builder<'a> {
    p: &'a Program,
    flow: Flow,
    numbers: HashMap<*const Tree, usize>,
    /// What the names in statements stand for.
    names: HashMap<*const Tree, Vec<usize>>,
    /// The paragraphs of which ALTER changes the GO TO, with its new targets.
    altered: HashMap<usize, Vec<usize>>,
    /// Where WHENEVER makes an SQL statement go, whether it performs it (DO PERFORM), and for
    /// which condition.
    on_sql: HashMap<*const Tree, Vec<(usize, bool, String)>>,
    /// For Pro*COBOL: those of the whole source file, by the statement, as the names of
    /// paragraphs; `None` for the WHENEVERs of the program unit itself.
    whenevers: Option<&'a HashMap<*const Tree, Vec<crate::pro_cobol::WheneverTarget>>>,
}

impl Builder<'_> {
    fn add(&mut self, kind: StepKind, procedure: Option<usize>) -> StepId {
        self.flow.steps.push(Step { kind, procedure, next: Vec::new(), cases: Vec::new(), after: None });
        self.flow.steps.len() - 1
    }

    fn link(&mut self, from: StepId, to: StepId, case: Case) {
        let step = &mut self.flow.steps[from];
        if !step.next.contains(&to) {
            step.next.push(to);
        }
        if !step.cases.contains(&(to, case.clone())) {
            step.cases.push((to, case));
        }
    }

    fn start_of(&self, procedure: usize) -> StepId {
        self.flow.procedures[procedure].0
    }

    /// [MF] OLDNEXTSENTENCE: NEXT SENTENCE there does what CONTINUE does (HRCDRHCDIR4Q).
    fn next_sentence_continues(&self, node: &Rc<Tree>) -> bool {
        self.p.settings_at(node).next_sentence_continues
    }

    /// The procedures which a `procedureName` can mean.
    fn procedures(&mut self, name: &Rc<Tree>) -> Vec<usize> {
        let found = name.child_named("name").and_then(|n| self.names.get(&Rc::as_ptr(&n)).cloned());
        self.flow.complete &= found.is_some();
        found.unwrap_or_default()
    }

    /// The labels in an embedded statement.
    fn labels(&mut self, exec: &Rc<Tree>) -> Vec<usize> {
        let mut out = Vec::new();
        // A name without a colon is never a label.
        for n in embedded::names(exec, false, false).into_iter().filter(|n| n.is_procedure) {
            let found = self.names.get(&Rc::as_ptr(&n.node)).cloned();
            self.flow.complete &= found.is_some();
            out.extend(found.unwrap_or_default());
        }
        out
    }

    /// Finds what statements do to others, in source order.
    fn look_ahead(&mut self, node: &Rc<Tree>, whenever: &mut HashMap<String, Vec<(usize, bool)>>) {
        for c in node.children() {
            match c.name().unwrap_or_default() {
                _ if is_unit(&c) => continue,
                // Nobody evaluated these.
                "compilerIfStatement" | "placeholder" => self.flow.complete = false,
                "copyStatement" => {
                    self.flow.complete &= is_copied(&c);
                    continue;
                }
                "alterationClause" => {
                    if let [from, to] = c.children_named("procedureName").as_slice() {
                        let (from, to) = (self.procedures(from), self.procedures(to));
                        for f in from {
                            self.altered.entry(f).or_default().extend(&to);
                        }
                    }
                }
                "execSQLStatement" => {
                    let text = text_of(&c).to_uppercase();
                    let words: Vec<&str> =
                        text.split(|c: char| c.is_whitespace() || c == ':').filter(|w| !w.is_empty()).collect();
                    match words.get(2..).unwrap_or_default() {
                        ["INCLUDE", name, ..] if !matches!(*name, "SQLCA" | "SQLDA") => self.flow.complete = false,
                        // Pro*COBOL: WHENEVER holds to the end of the source file, so its state is
                        // that of the whole file (G 8-15, E-69).
                        ["WHENEVER", ..] if self.whenevers.is_some() => {}
                        ["WHENEVER", rest @ ..] => {
                            // PERFORM without DO: WHENEVER of OpenESQL (Visual COBOL 11.0).
                            let is_action = |w: &&&str| matches!(**w, "GO" | "GOTO" | "CONTINUE" | "STOP" | "DO" | "PERFORM");
                            let condition = rest.iter().take_while(|w| !is_action(w)).copied().collect::<Vec<_>>().join(" ");
                            // NOTFOUND of Pro*COBOL (G E-68).
                            let condition = if condition == "NOTFOUND" { "NOT FOUND".to_string() } else { condition };
                            let action = rest.iter().find(is_action).copied();
                            let performs = (action == Some("DO") && rest.contains(&"PERFORM")) || action == Some("PERFORM");
                            let mut targets = Vec::new();
                            // STOP and DO CALL go to no paragraph.
                            if matches!(action, Some("GO" | "GOTO")) || performs {
                                targets = self.labels(&c).into_iter().map(|t| (t, performs)).collect();
                                self.flow.complete &= !targets.is_empty();
                            }
                            whenever.insert(condition, targets);
                        }
                        _ => {
                            if let Some(all) = self.whenevers {
                                let empty = Vec::new();
                                let mut found = Vec::new();
                                for (label, performs, condition, _) in all.get(&Rc::as_ptr(&c)).unwrap_or(&empty) {
                                    let at = self.p.procedures.iter().position(|x| x.name == *label);
                                    self.flow.complete &= at.is_some();
                                    if let Some(t) = at {
                                        found.push((t, *performs, condition.clone()));
                                    }
                                }
                                if !found.is_empty() {
                                    self.on_sql.insert(Rc::as_ptr(&c), found);
                                }
                            } else {
                                let targets: BTreeSet<(usize, bool, String)> =
                                    whenever.iter().flat_map(|(c, ts)| ts.iter().map(|&(t, p)| (t, p, c.clone()))).collect();
                                self.on_sql.insert(Rc::as_ptr(&c), targets.into_iter().collect());
                            }
                        }
                    }
                    continue;
                }
                _ => {}
            }
            self.look_ahead(&c, whenever);
        }
    }

    fn division(&mut self, division: &Rc<Tree>) {
        let finish = self.add(StepKind::Finish, None);
        if let Some(d) = division.child_named("declaratives") {
            for s in d.children_named("declarativeSection") {
                // A section is built once: as the procedure, or, if it is none, its contents.
                match self.numbers.get(&Rc::as_ptr(&s)) {
                    Some(&i) => {
                        self.procedure(i, finish);
                        self.flow.declaratives.push(i);
                    }
                    None => {
                        self.contents(&s, finish, None);
                    }
                }
            }
        }
        let start = self.contents(division, finish, None);
        if start != finish {
            self.flow.entries.push(start);
        }
    }

    fn procedure(&mut self, i: usize, after: StepId) {
        let (start, end) = self.flow.procedures[i];
        self.link(end, after, Case::Next);
        let node = self.p.procedures[i].node.clone();
        let first = self.contents(&node, end, Some(i));
        self.link(start, first, Case::Next);
    }

    /// The sentences, paragraphs and sections which are in a node. Gives the
    /// first step.
    fn contents(&mut self, node: &Rc<Tree>, after: StepId, procedure: Option<usize>) -> StepId {
        let mut sentences = Vec::new();
        let mut inside = Vec::new();
        for c in node.children() {
            match c.name().unwrap_or_default() {
                "sentence" => sentences.push(parts(&c)),
                "paragraph" | "section" => inside.extend(self.numbers.get(&Rc::as_ptr(&c)).copied()),
                _ => {}
            }
        }
        for (n, &i) in inside.iter().enumerate() {
            let next = inside.get(n + 1).map_or(after, |&x| self.start_of(x));
            self.procedure(i, next);
        }
        let after = inside.first().map_or(after, |&i| self.start_of(i));
        let context = Context { procedure, next_sentence: after, inline: None };
        self.run(sentences, after, context)
    }

    fn block(&mut self, node: &Rc<Tree>, after: StepId, context: Context) -> StepId {
        self.sequence(vec![parts(node)], after, context, false)
    }

    fn run(&mut self, sentences: Vec<Vec<Part>>, after: StepId, context: Context) -> StepId {
        self.sequence(sentences, after, context, true)
    }

    fn sequence(&mut self, sentences: Vec<Vec<Part>>, after: StepId, context: Context, outermost: bool) -> StepId {
        let procedure = context.procedure;
        let steps: Vec<Vec<StepId>> = sentences
            .iter()
            .map(|s| {
                s.iter()
                    .map(|part| {
                        let (Part::Statement(n) | Part::Event(n)) = part;
                        self.add(StepKind::Statement(n.clone()), procedure)
                    })
                    .collect()
            })
            .collect();
        let all: Vec<StepId> = steps.iter().flatten().copied().collect();
        let mut n = 0;
        for (parts, ids) in sentences.iter().zip(&steps) {
            let mut context = context;
            if outermost {
                context.next_sentence = all.get(n + ids.len()).copied().unwrap_or(after);
            }
            for (part, &id) in parts.iter().zip(ids) {
                n += 1;
                let next = all.get(n).copied().unwrap_or(after);
                match part {
                    Part::Statement(s) => self.statement(s, id, next, context),
                    Part::Event(e) => {
                        self.link(id, next, Case::Next);
                        let case = phrase_case(e).unwrap_or(Case::Next);
                        self.branches(e, id, next, context, &case);
                    }
                }
            }
        }
        let first = all.first().copied().unwrap_or(after);
        self.flow.blocks.push(all);
        first
    }

    /// Links a step to each of the statements inside of a node, for `case` unless a phrase
    /// on the way, such as AT END, tells another.
    fn branches(&mut self, node: &Rc<Tree>, step: StepId, after: StepId, context: Context, case: &Case) {
        let mut whens = 0;
        for c in node.children() {
            let name = c.name().unwrap_or_default();
            let case = if name == "when" {
                whens += 1;
                Case::When(whens)
            } else {
                phrase_case(&c).unwrap_or_else(|| case.clone())
            };
            match name {
                "nestedStatements" => {
                    let start = self.block(&c, after, context);
                    self.link(step, start, case);
                }
                "statement" => {
                    let start = self.sequence(vec![vec![Part::Statement(c)]], after, context, false);
                    self.link(step, start, case);
                }
                _ => self.branches(&c, step, after, context, &case),
            }
        }
    }

    fn statement(&mut self, node: &Rc<Tree>, step: StepId, after: StepId, context: Context) {
        self.flow.steps[step].after = Some(after);
        let Some(s) = inner(node) else { return self.link(step, after, Case::Next) };
        match s.name().unwrap_or_default() {
            "ifStatement" => {
                self.branches(&s, step, after, context, &Case::Next);
                if !s.has_child("thenBranch") {
                    self.link(step, after, Case::True);
                }
                if !s.has_child("elseBranch") {
                    self.link(step, after, Case::False);
                }
            }
            "evaluateStatement" => {
                // A WHEN without statements shares those of the next one, and the last ones
                // and a WHEN OTHER without statements go on after the statement.
                let mut waiting = Vec::new();
                let mut whens = 0;
                let mut other = false;
                for c in s.children() {
                    match c.name().unwrap_or_default() {
                        "when" => {
                            whens += 1;
                            waiting.push(Case::When(whens));
                        }
                        "whenOther" => {
                            other = true;
                            waiting.push(Case::WhenOther);
                        }
                        _ => continue,
                    }
                    if let Some(body) = c.child_named("nestedStatements") {
                        let start = self.block(&body, after, context);
                        for case in waiting.drain(..) {
                            self.link(step, start, case);
                        }
                    }
                }
                if !other {
                    waiting.push(Case::WhenOther);
                }
                for case in waiting {
                    self.link(step, after, case);
                }
            }
            "searchStatement" => {
                let mut whens = 0;
                for c in s.children() {
                    match c.name().unwrap_or_default() {
                        "when" if !c.has_child("nestedStatements") => {
                            whens += 1;
                            // SEARCH ALL can have neither statements nor NEXT SENTENCE.
                            let goes_on = !text_of(&c).to_uppercase().ends_with("SENTENCE") || self.next_sentence_continues(&c);
                            self.link(step, if goes_on { after } else { context.next_sentence }, Case::When(whens));
                        }
                        "when" => {
                            whens += 1;
                            self.branches(&c, step, after, context, &Case::When(whens));
                        }
                        "atEnd" => self.branches(&c, step, after, context, &Case::Event("at-end")),
                        _ => {}
                    }
                }
                if !s.has_child("atEnd") {
                    self.link(step, after, Case::Event("at-end"));
                }
            }
            "onStatement" => {
                // The statements for the count, then those of ELSE.
                let mut branch = 0;
                for c in s.children() {
                    let case = if branch == 0 { Case::True } else { Case::False };
                    match c.name().unwrap_or_default() {
                        "nestedStatements" => {
                            let start = self.block(&c, after, context);
                            self.link(step, start, case);
                        }
                        "statement" => {
                            let start = self.sequence(vec![vec![Part::Statement(c)]], after, context, false);
                            self.link(step, start, case);
                        }
                        _ => continue,
                    }
                    branch += 1;
                }
                self.link(step, context.next_sentence, Case::False);
                self.link(step, after, Case::False);
            }
            "nextSentenceStatement" if self.next_sentence_continues(&s) => self.link(step, after, Case::Next),
            "nextSentenceStatement" => self.link(step, context.next_sentence, Case::Next),
            "performStatement" => self.perform(&s, step, after, context),
            "goToStatement" => {
                let depending = first_below(&s, "dependingOn").is_some();
                for (i, n) in s.children_named("procedureName").iter().enumerate() {
                    for t in self.procedures(n) {
                        self.link(step, self.start_of(t), if depending { Case::GoToN(i + 1) } else { Case::GoTo });
                    }
                }
                let altered = context.procedure.and_then(|p| self.altered.get(&p)).cloned();
                for t in altered.unwrap_or_default() {
                    self.link(step, self.start_of(t), Case::Altered);
                }
                // Until it is altered it does nothing.
                if s.children().iter().all(|c| c.name().is_none()) {
                    self.link(step, after, Case::Next);
                }
                // With GO TO ENTRY, to any entry: those are reachable anyway.
                if depending {
                    self.link(step, after, Case::GoToOther);
                }
            }
            "sortStatement" | "mergeStatement" | "xmlParseStatement" => {
                let mut at = step;
                for phrase in if s.is_node_named("xmlParseStatement") { vec![s.clone()] } else { s.children() } {
                    let names = phrase.children_named("procedureName");
                    if !names.is_empty() {
                        at = self.performs(&names, at, context);
                    }
                }
                self.link(at, after, if at == step { Case::Next } else { Case::Return });
                // The parser performs the procedure for each event, and may read its item again
                // (Enterprise COBOL 6.4 Language Reference SC27-8713-03, pp. 491, 493).
                if at != step && s.is_node_named("xmlParseStatement") {
                    self.link(at, step, Case::Loop);
                }
                self.branches(&s, at, after, context, &Case::Next);
            }
            "exitStatement" => self.exit(&s, step, after, context),
            "stopStatement" => {
                // STOP with a literal waits for the operator.
                if !stop_ends(&s) {
                    self.link(step, after, Case::Next);
                }
            }
            "gobackStatement" => {}
            "resumeStatement" => {
                let names = s.children_named("procedureName");
                for n in &names {
                    for t in self.procedures(n) {
                        self.link(step, self.start_of(t), Case::GoTo);
                    }
                }
                if names.is_empty() {
                    self.link(step, after, Case::Next);
                }
            }
            "entryStatement" => {
                self.flow.entries.push(step);
                self.link(step, after, Case::Next);
            }
            "execSQLStatement" => {
                for (t, performs, condition) in self.on_sql.get(&Rc::as_ptr(&s)).cloned().unwrap_or_default() {
                    if performs {
                        let perform = self.add(StepKind::Perform { first: t, last: t }, context.procedure);
                        self.link(step, perform, Case::Sql(condition));
                        self.link(perform, after, Case::Return);
                    } else {
                        self.link(step, self.start_of(t), Case::Sql(condition));
                    }
                }
                self.link(step, after, Case::Next);
            }
            "execCICSStatement" => {
                let command = first_below(&s, "cicsStatement");
                self.cics_labels(&s, step);
                if !command.is_some_and(|c| cics_leaves(&c)) {
                    self.link(step, after, Case::Next);
                }
            }
            _ => {
                // With a phrase and its NOT phrase, one of them is executed.
                let both = EVENT_PAIRS.iter().any(|(a, b)| has_phrase(&s, a) && has_phrase(&s, b));
                if !both {
                    self.link(step, after, Case::Next);
                }
                self.branches(&s, step, after, context, &Case::Next);
            }
        }
    }

    /// CICS goes to the labels of HANDLE CONDITION, AID and ABEND at some
    /// later command. For what can be reached, it may as well do so at once.
    fn cics_labels(&mut self, exec: &Rc<Tree>, step: StepId) {
        let text = text_of(exec).to_uppercase();
        // A name without a colon is never a label.
        for n in embedded::names(exec, false, false).into_iter().filter(|n| n.is_procedure) {
            let found = self.names.get(&Rc::as_ptr(&n.node)).cloned();
            self.flow.complete &= found.is_some();
            let conditions = cics_conditions(&text, text_of(&n.node).trim().to_uppercase().as_str());
            for t in found.unwrap_or_default() {
                self.flow.asynchronous = true;
                for c in &conditions {
                    self.link(step, self.start_of(t), Case::Cics(c.clone()));
                }
            }
        }
    }

    /// Adds the steps for performing a procedure, or from one THRU another.
    /// There are several if the names are ambiguous. Gives the last step.
    fn performs(&mut self, names: &[Rc<Tree>], from: StepId, context: Context) -> StepId {
        let first = self.procedures(&names[0]);
        let last = names.get(1).map(|n| self.procedures(n)).unwrap_or_default();
        let mut at = from;
        for &first in &first {
            let lasts = if names.len() > 1 { last.clone() } else { vec![first] };
            for last in lasts {
                let step = self.add(StepKind::Perform { first, last }, context.procedure);
                self.link(at, step, if at == from { Case::Perform } else { Case::Return });
                at = step;
            }
        }
        at
    }

    fn perform(&mut self, s: &Rc<Tree>, step: StepId, after: StepId, context: Context) {
        let phrase = ["times", "until", "varying", "varyingThrough", "usingResource"].iter().find_map(|n| s.child_named(n));
        let test_after = phrase
            .as_ref()
            .and_then(|p| p.child_named("testPosition"))
            .is_some_and(|t| says(&t, "AFTER"));
        let has_by = phrase.as_ref().is_some_and(|p| {
            // Without BY it is 1 (GnuCOBOL 3.2, measured).
            p.is_node_named("varying") || p.has_child("by")
        });
        let names = s.children_named("procedureName");
        if !names.is_empty() {
            let last = self.performs(&names, step, context);
            if phrase.is_none() {
                return self.link(last, after, Case::Return);
            }
            let round = self.add(StepKind::Round(step), context.procedure);
            self.link(last, round, Case::Return);
            // Again, or not even once.
            self.link(round, step, Case::Loop);
            self.link(if test_after { round } else { step }, after, Case::LoopExit);
            return;
        }
        // Without an end, or with one by EXIT PERFORM only.
        let forever = phrase.as_ref().is_some_and(|p| {
            let until = if p.is_node_named("until") { Some(p.clone()) } else { p.child_named("until") };
            until.is_some_and(|u| u.child_named("condition").is_none() && (says(&u, "EXIT") || says(&u, "FOREVER") || says(&u, "LIMIT")))
        });
        let Some(body) = s.child_named("nestedStatements") else { return self.link(step, after, Case::Next) };
        let is_times = phrase.as_ref().is_some_and(|p| p.is_node_named("times"));
        let again = match phrase {
            None => after,
            // The count of TIMES is only read before the first round (HRLHLHPDFB01), so what is executed does not come back to that.
            Some(_) if test_after || has_by || is_times => self.add(StepKind::Round(step), context.procedure),
            Some(_) => step,
        };
        let start = self.block(&body, again, Context { inline: Some((after, again)), ..context });
        // With TEST AFTER the statements are executed once before the test.
        self.link(step, start, if phrase.is_some() && !test_after { Case::Loop } else { Case::Next });
        if test_after {
            self.link(again, start, Case::Loop);
        } else if again != step && again != after {
            self.link(again, step, if is_times { Case::Next } else { Case::Loop });
        }
        if again != after && !forever {
            self.link(if test_after { again } else { step }, after, Case::LoopExit);
        }
    }

    fn exit(&mut self, s: &Rc<Tree>, step: StepId, after: StepId, context: Context) {
        let what = s.child_named("endpoint").map(|e| name_of(&e)).unwrap_or_default();
        let section = context.procedure.map(|p| self.p.procedures[p].section.unwrap_or(p));
        let end = |p: Option<usize>| p.map(|p| self.flow.procedures[p].1);
        let to = match what.as_str() {
            "PARAGRAPH" => end(context.procedure),
            "SECTION" | "USE" => end(section),
            "PERFORM" => context.inline.map(|x| x.0),
            "PERFORM CYCLE" => context.inline.map(|x| x.1),
            // Fujitsu: EXIT [TO] TEST [OF] PERFORM goes to the test of the PERFORM (V12.2 p. 299).
            w if w.contains("TEST") && w.ends_with("PERFORM") => context.inline.map(|x| x.1),
            "METHOD" | "FUNCTION" | "ITERATOR" => return,
            // Does nothing in a program which was not called.
            "PROGRAM" if self.p.parent.is_some() => return,
            _ => None,
        };
        self.link(step, to.unwrap_or(after), Case::Next);
    }
}

/// A phrase and its NOT phrase.
const EVENT_PAIRS: [(&str, &str); 8] = [
    ("atEnd", "notAtEnd"),
    ("invalidKey", "notInvalidKey"),
    ("onSizeError", "notOnSizeError"),
    ("onOverflow", "notOnOverflow"),
    ("onException", "notOnException"),
    ("onEscape", "notOnEscape"),
    ("atEndOfPage", "notAtEndOfPage"),
    ("noData", "withData"),
];

/// Whether a statement has a phrase, not counting those of the statements in it.
fn has_phrase(node: &Rc<Tree>, name: &str) -> bool {
    node.children().iter().any(|c| match c.name().unwrap_or_default() {
        n if n == name => true,
        "nestedStatements" | "statement" => false,
        _ => has_phrase(c, name),
    })
}

/// The case of the statements in a phrase such as AT END, or of an event on its own
/// (`continuationOfStatement`).
fn phrase_case(node: &Rc<Tree>) -> Option<Case> {
    let event = match node.name().unwrap_or_default() {
        "thenBranch" => return Some(Case::True),
        "elseBranch" => return Some(Case::False),
        "whenOther" => return Some(Case::WhenOther),
        "atEnd" => "at-end",
        "notAtEnd" => "not-at-end",
        "invalidKey" => "invalid-key",
        "notInvalidKey" => "not-invalid-key",
        "onSizeError" => "size-error",
        "notOnSizeError" => "not-size-error",
        "onOverflow" => "overflow",
        "notOnOverflow" => "not-overflow",
        "onException" => "exception",
        "notOnException" => "not-exception",
        "onEscape" => "escape",
        "notOnEscape" => "not-escape",
        "atEndOfPage" => "eop",
        "notAtEndOfPage" => "not-eop",
        "noData" => "no-data",
        "withData" => "with-data",
        "catchPhrase" => "catch",
        "finallyPhrase" => "finally",
        "continuationOfStatement" => {
            let text = text_of(node).to_uppercase();
            let mut words = text.split_whitespace().peekable();
            let not = words.next_if_eq(&"NOT").is_some();
            words.next_if(|w| matches!(*w, "ON" | "AT"));
            match (not, words.next().unwrap_or_default()) {
                (false, "END") => "at-end",
                (true, "END") => "not-at-end",
                (false, "INVALID") => "invalid-key",
                (true, "INVALID") => "not-invalid-key",
                (false, "SIZE") => "size-error",
                (true, "SIZE") => "not-size-error",
                (false, "OVERFLOW") => "overflow",
                (true, "OVERFLOW") => "not-overflow",
                (false, "EXCEPTION") => "exception",
                (true, "EXCEPTION") => "not-exception",
                (false, "ESCAPE") => "escape",
                (true, "ESCAPE") => "not-escape",
                (false, "END-OF-PAGE" | "EOP") => "eop",
                (true, "END-OF-PAGE" | "EOP") => "not-eop",
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(Case::Event(event))
}

/// The conditions for which an EXEC CICS command names a label, as in `NOTFND(LABEL)`; ABEND
/// for `HANDLE ABEND LABEL(LABEL)`. `text` and `label` in upper case.
fn cics_conditions(text: &str, label: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let label: Vec<char> = label.chars().collect();
    let is_word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let mut out = Vec::new();
    let mut i = 0;
    while i + label.len() <= chars.len() {
        if chars[i..i + label.len()] == label[..] {
            let before = chars[..i].iter().rposition(|c| !c.is_whitespace());
            let after = chars[i + label.len()..].iter().position(|c| !c.is_whitespace()).map(|p| p + i + label.len());
            if let (Some(b), Some(a)) = (before, after) {
                if chars[b] == '(' && chars[a] == ')' {
                    let end = chars[..b].iter().rposition(|c| !c.is_whitespace()).map_or(0, |e| e + 1);
                    let start = chars[..end].iter().rposition(|&c| !is_word(c)).map_or(0, |s| s + 1);
                    let word: String = chars[start..end].iter().collect();
                    let word = if word == "LABEL" { "ABEND".to_string() } else { word };
                    if !word.is_empty() && !out.contains(&word) {
                        out.push(word);
                    }
                }
            }
        }
        i += 1;
    }
    out
}

fn second_word(node: &Rc<Tree>) -> String {
    text_of(node).split_whitespace().nth(1).unwrap_or_default().to_uppercase()
}

/// The statements of a sentence, or of nested statements.
fn parts(node: &Rc<Tree>) -> Vec<Part> {
    let mut out = Vec::new();
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "statement" => out.push(Part::Statement(c)),
            "continuationOfStatement" if c.has_child("statement") => out.push(Part::Event(c)),
            _ => {}
        }
    }
    out
}

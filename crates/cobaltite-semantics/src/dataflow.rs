//! Where data comes into a program and leaves it: files, tables, screens,
//! queues and other programs, by the section or paragraph which does so.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::calls::{self, Passed, Passing};
use crate::flow::{StepId, StepKind};
use crate::syntax::*;
use crate::texts::{Texts, HOLE};
use crate::{embedded, Definition, File, Outcome, Program, ProgramId, Target};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StoreKind {
    File,
    /// Sorts what it is given.
    SortFile,
    /// A file of CICS.
    CicsFile,
    Table,
    /// An SQL cursor of which the tables are not known.
    Cursor,
    /// SQL which is put together at run time.
    DynamicSql,
    Queue,
    /// Of CICS; in a channel, if that is named.
    Container,
    /// Of an IMS database.
    Segment,
    /// A map of BMS.
    Map,
    /// Without a name: ACCEPT, DISPLAY, and CICS commands without a map.
    Terminal,
    Program,
    /// A stored procedure.
    SqlProcedure,
    /// Started by CICS.
    Transaction,
}

/// Something outside of the program which holds or takes data.
#[derive(Clone, Debug)]
pub struct Store {
    pub kind: StoreKind,
    /// Upper case; as it is written if that is the name of an item, of which
    /// the value is not known. With `?` for a part which is not known.
    pub name: String,
    /// What a file is assigned to, or the channel of a container, or the database link
    /// of a table or a procedure of Oracle.
    pub detail: String,
    /// The database of Pro*COBOL at which a table or a procedure is used, as AT names it, if
    /// it is not the default one: its name, or those which a host variable can have, with "or".
    pub database: String,
    /// Where it is declared: the name in the FD, SD or SELECT entry.
    pub node: Option<Rc<Tree>>,
}

#[derive(Clone, Debug)]
pub struct Transfer {
    /// In [`Program::procedures`]. `None` for the statements before any
    /// section or paragraph.
    pub procedure: Option<usize>,
    /// In [`DataFlow::stores`].
    pub store: usize,
    /// Data comes from there.
    pub reads: bool,
    /// Data goes there. Neither is set for a CALL without arguments.
    pub writes: bool,
    /// The ways are only what is possible: it is not known what a program
    /// which is called does with its arguments.
    pub unsure: bool,
    pub statements: Vec<Rc<Tree>>,
    /// Whether one of them can be executed. Always so if the flow is not
    /// complete.
    pub reached: bool,
    /// It was only seen when the program was executed with these inputs, see
    /// [`Context::executed`]. Empty if the text of the program tells it.
    pub inputs: Vec<String>,
    /// It is only found from part of the text of dynamic SQL, as the rest of it is not known.
    pub partial: bool,
    /// The texts of dynamic SQL which it was found from when the program was executed, with
    /// [`UNKNOWN_PART`] for each part which is not known. Empty if the text of the program tells it.
    pub texts: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct DataFlow {
    pub stores: Vec<Store>,
    pub transfers: Vec<Transfer>,
}

/// In the text of an [`Executed`] statement: a part which is not known.
pub const UNKNOWN_PART: char = HOLE;

/// A name for what is not known in the text of an SQL statement.
const UNKNOWN: &str = "COBALTITE9UNKNOWN9";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    In,
    Out,
    Both,
    /// Only control.
    None,
}

/// A dynamic SQL statement which was executed.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Executed {
    /// The EXECUTE, EXECUTE IMMEDIATE or FETCH.
    pub step: StepId,
    /// With [`UNKNOWN_PART`] for each part which is not known.
    pub text: String,
    /// The name of the input which led to it.
    pub input: String,
}

/// What the model itself does not tell.
pub struct Context<'a> {
    /// What other programs do with the arguments of each call, see
    /// [`calls::passed`].
    pub passed: &'a [Passed],
    /// Parses an SQL statement. Gives the tree of the `execSQLStatement`.
    pub parse_sql: &'a dyn Fn(&str) -> Option<Rc<Tree>>,
    /// What was seen when this program was executed. It is not all there can
    /// be, so it only comes in addition to what its text tells.
    pub executed: &'a [Executed],
    /// The SQL is that of Oracle, where `@` after the name of a table or a procedure is followed
    /// by the name of a database link, as `[schema.]table[@dblink]` (the Pro*COBOL Programmer's
    /// Guide, DELETE in appendix E, and CALL of stored subprograms). See [`crate::Model::pro_cobol`].
    pub oracle: bool,
    /// The Pro*COBOL option VARCHAR=YES (14-31): a group of two items at level 49 is a VARCHAR.
    pub varchar: bool,
}

/// Finds it for a program of `programs`.
pub fn analyze(programs: &[Program], id: ProgramId, context: &Context) -> DataFlow {
    let p = &programs[id];
    let mut f = Finder {
        programs,
        id,
        passed: context.passed,
        parse_sql: context.parse_sql,
        texts: Texts::new(programs, id, context.oracle, context.varchar),
        cursors: HashMap::new(),
        prepared: HashMap::new(),
        stores: Vec::new(),
        numbers: HashMap::new(),
        found: BTreeMap::new(),
        step: 0,
        order: 0,
        unsure: false,
        input: None,
        executed: None,
        partial: false,
        oracle: context.oracle,
        database: String::new(),
        statements_at: HashMap::new(),
    };
    // The other programs of the source can use them as well.
    programs.iter().for_each(|other| f.declared_cursors(&other.node));
    programs.iter().for_each(|other| f.declared_statements(&other.node));
    f.declared_cursors(&p.node);
    f.prepared_statements();
    for (id, step) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(statement) = &step.kind else { continue };
        f.step = id;
        f.statement(statement);
        for e in context.executed.iter().filter(|e| e.step == id) {
            f.input = Some(e.input.clone());
            f.executed = Some(e.text.clone());
            f.dynamic(vec![f.text(&e.text)]);
            f.input = None;
            f.executed = None;
        }
        for (number, call) in p.calls.iter().enumerate().filter(|(_, c)| c.step == id && !c.by_cics) {
            let (way, unsure) = passed_on(call, context.passed.get(number), statement);
            f.unsure = unsure;
            if call.to.is_empty() {
                f.add(StoreKind::Program, call.text.clone(), way);
            }
            for name in &call.to {
                f.add(StoreKind::Program, name.clone(), way);
            }
            f.unsure = false;
        }
    }

    let reach = p.flow.reach();
    // Last in the key: the way, if it is only known from an input. Another one
    // can have another way.
    type Key = (Option<usize>, usize, Option<(bool, bool)>);
    let mut transfers: BTreeMap<Key, Transfer> = BTreeMap::new();
    for ((step, _), Found { store, way, unsure, input, executed, partial }) in f.found {
        let StepKind::Statement(statement) = &p.flow.steps[step].kind else { continue };
        let procedure = p.flow.steps[step].procedure;
        let (reads, writes) = (matches!(way, Way::In | Way::Both), matches!(way, Way::Out | Way::Both));
        let t = transfers.entry((procedure, store, input.as_ref().map(|_| (reads, writes)))).or_insert_with(|| Transfer {
            procedure,
            store,
            reads: false,
            writes: false,
            unsure: false,
            statements: Vec::new(),
            reached: false,
            inputs: Vec::new(),
            partial: true,
            texts: Vec::new(),
        });
        t.reads |= reads;
        t.partial &= partial;
        t.writes |= writes;
        t.unsure |= unsure;
        t.reached |= !p.flow.complete || reach.steps[step] || input.is_some();
        if let Some(input) = input.filter(|i| !t.inputs.contains(i)) {
            t.inputs.push(input);
        }
        if let Some(text) = executed.filter(|e| !t.texts.contains(e)) {
            t.texts.push(text);
        }
        if !t.statements.iter().any(|s| Rc::ptr_eq(s, statement)) {
            t.statements.push(statement.clone());
        }
    }
    // What the text of the program tells as well is not only known from an input.
    let new = |((procedure, store, way), _): &(&Key, &Transfer)| {
        let Some((reads, writes)) = way else { return true };
        let known = transfers.get(&(*procedure, *store, None));
        known.is_none_or(|k| *reads && !k.reads || *writes && !k.writes)
    };
    DataFlow { stores: f.stores, transfers: transfers.iter().filter(new).map(|(_, t)| t.clone()).collect() }
}

/// Which way the arguments of a call go, and whether that is only a guess.
fn passed_on(call: &calls::Call, passed: Option<&Passed>, statement: &Rc<Tree>) -> (Way, bool) {
    let returns = statement.child_named("callStatement").is_some_and(|c| c.has_child("giving"));
    // [MF] The program can read the item too, or leave it as it was.
    let result = call.returned.as_ref().map(|_| passed.and_then(|p| p.returned));
    let (mut gets, mut gives, mut unsure) = match result {
        Some(done) => (done.is_none_or(|d| d.reads), done.is_none_or(|d| d.writes), done.is_none()),
        None => (false, returns, false),
    };
    match &call.arguments {
        None => (gets, gives, unsure) = (true, true, true),
        Some(arguments) => {
            for (i, a) in arguments.iter().enumerate().filter(|(_, a)| !a.is_omitted) {
                // A literal cannot be changed, nor what is only a copy.
                let is_shared = a.passing == Passing::Reference && a.name.is_some();
                let effect = passed.and_then(|p| p.arguments.get(i)).copied().flatten();
                gets |= effect.is_none_or(|e| e.reads);
                gives |= is_shared && effect.is_none_or(|e| e.writes);
                unsure |= is_shared && effect.is_none();
            }
        }
    }
    let way = match (gives, gets) {
        (true, true) => Way::Both,
        (true, false) => Way::In,
        (false, true) => Way::Out,
        _ => Way::None,
    };
    (way, unsure)
}

struct Found {
    /// In [`DataFlow::stores`].
    store: usize,
    way: Way,
    unsure: bool,
    /// What it is known from, if not from the text of the program.
    input: Option<String>,
    /// The text of dynamic SQL it is known from, with `input`.
    executed: Option<String>,
    partial: bool,
}

/// A statement which a text of dynamic SQL is.
#[derive(Clone)]
struct Given {
    exec: Rc<Tree>,
    /// It is only part of the text: the rest is not known.
    partial: bool,
}

/// A file of a program, by its number there; or the name of the file, of a record or of a report, where it is not known.
type NamedFile = Result<(ProgramId, usize), Rc<Tree>>;

/// The files which a statement reads records from and writes records to: READ and RETURN; WRITE, REWRITE, RELEASE and DELETE;
/// SORT and MERGE by USING and GIVING, through the file of the SD; GENERATE and TERMINATE to the files of the report. OPEN,
/// START and CLOSE move no record. `s` is the node in the `statement`.
fn files_of(programs: &[Program], id: ProgramId, s: &Rc<Tree>, target: &dyn Fn(&Rc<Tree>) -> Option<Target>) -> Vec<(NamedFile, Way)> {
    let mut out = Vec::new();
    // By the name of the file, or that of a record of it.
    let mut file = |name: &Rc<Tree>, way: Way| {
        let found = target(name).and_then(|t| match t.definition {
            Definition::File(f) => Some((t.program, f)),
            Definition::Item(i) => {
                let p = &programs[t.program];
                p.items[p.record_of(i)].file.map(|f| (t.program, f))
            }
            _ => None,
        });
        match found {
            Some(f) => out.push((Ok(f), way)),
            None => out.push((Err(name.clone()), way)),
        }
    };
    match s.name().unwrap_or_default() {
        "readStatement" | "returnStatement" => {
            s.child_named("fileName").iter().for_each(|f| file(f, Way::In));
        }
        "writeStatement" | "rewriteStatement" | "releaseStatement" | "deleteStatement" => {
            let name = s.child_named("fileName").or_else(|| s.child_named("recordName"));
            name.iter().for_each(|f| file(f, Way::Out));
        }
        "sortStatement" | "mergeStatement" => {
            let Some(own) = s.child_named("fileName") else { return out };
            for f in s.children_named("using").iter().flat_map(|u| u.children_named("fileName")) {
                file(&f, Way::In);
                file(&own, Way::Out);
            }
            for f in s.children_named("giving").iter().flat_map(|u| u.children_named("fileName")) {
                file(&own, Way::In);
                file(&f, Way::Out);
            }
        }
        // INITIATE only sets the counters of the report.
        "generateStatement" | "terminateStatement" => {
            for name in s.children().iter().filter(|c| c.is_node_named("dataName") || c.is_node_named("reportName")) {
                let files = files_of_report(programs, id, &name_of(name));
                if files.is_empty() {
                    out.push((Err(name.clone()), Way::Out));
                }
                out.extend(files.into_iter().map(|f| (Ok(f), Way::Out)));
            }
        }
        _ => {}
    }
    out
}

/// The files to which a report is printed, by its name or that of a group in it.
fn files_of_report(programs: &[Program], id: ProgramId, name: &str) -> Vec<(ProgramId, usize)> {
    let mut scope = Some(id);
    while let Some(id) = scope {
        let p = &programs[id];
        // The groups follow the report which they are in.
        let mut report = None;
        let mut found = None;
        for o in &p.others {
            if o.kind == "report" {
                report = Some(&o.name);
            }
            if matches!(o.kind, "report" | "report group") && o.name == name {
                found = found.or(report);
            }
        }
        if let Some(report) = found {
            let has = |f: &File| {
                let clause = f.description.as_ref().and_then(|d| first_below(d, "reportClause"));
                clause.is_some_and(|c| c.children_named("reportName").iter().any(|n| name_of(n) == *report))
            };
            return p.files.iter().enumerate().filter(|(_, f)| has(f)).map(|(i, _)| (id, i)).collect();
        }
        scope = p.parent;
    }
    Vec::new()
}

/// The names of files in a statement, not in the statements in it.
fn files_named(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    if node.is_node_named("fileName") {
        return vec![node.clone()];
    }
    let own = |c: &Rc<Tree>| !matches!(c.name(), Some("nestedStatements" | "statement"));
    node.children().iter().filter(|c| own(c)).flat_map(files_named).collect()
}

/// The files which a statement reads records from and writes records to.
#[derive(Debug, Default)]
pub struct StepFiles {
    /// By the program which has the file and its number there, whether it is read and whether it is written.
    pub files: BTreeMap<(ProgramId, usize), (bool, bool)>,
    /// Whether it names a file, a record or a report of which the file is not known; also where it moves no record, as OPEN.
    pub is_unknown: bool,
}

/// The files of each statement of a program which has some, by its step. As [`DataFlow`] has them for a procedure.
pub fn files_by_step(programs: &[Program], id: ProgramId) -> BTreeMap<StepId, StepFiles> {
    let p = &programs[id];
    let targets: HashMap<*const Tree, Target> = p
        .references
        .iter()
        .filter_map(|r| match r.outcome {
            Outcome::Resolved(t) => Some((Rc::as_ptr(&r.node), t)),
            _ => None,
        })
        .collect();
    let mut out: BTreeMap<StepId, StepFiles> = BTreeMap::new();
    for (step, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(statement) = &s.kind else { continue };
        let Some(inner) = statement.children().into_iter().find(|c| c.is_node()) else { continue };
        let target = |name: &Rc<Tree>| crate::texts::target_in(&targets, name);
        if matches!(inner.name(), Some("openStatement" | "closeStatement" | "startStatement" | "unlockStatement" | "deleteFileStatement"))
            && files_named(&inner).iter().any(|name| target(name).is_none())
        {
            out.entry(step).or_default().is_unknown = true;
        }
        for (file, way) in files_of(programs, id, &inner, &target) {
            let of_step = out.entry(step).or_default();
            let Ok(file) = file else {
                of_step.is_unknown = true;
                continue;
            };
            let entry = of_step.files.entry(file).or_default();
            entry.0 |= way == Way::In;
            entry.1 |= way == Way::Out;
        }
    }
    out
}

struct Finder<'a> {
    programs: &'a [Program],
    id: ProgramId,
    passed: &'a [Passed],
    parse_sql: &'a dyn Fn(&str) -> Option<Rc<Tree>>,
    texts: Texts<'a>,
    /// The declarations of SQL cursors.
    cursors: HashMap<String, Rc<Tree>>,
    /// What PREPARE makes an SQL statement of, by its name. `None` for what is
    /// not known.
    prepared: HashMap<String, Vec<Option<Given>>>,
    stores: Vec<Store>,
    /// Of the stores, by what they are. Files are told apart by where they
    /// are declared, containers by their channels.
    numbers: HashMap<(StoreKind, String, String, String, Option<*const Tree>), usize>,
    /// In the order in which it was found.
    found: BTreeMap<(StepId, usize), Found>,
    step: StepId,
    order: usize,
    unsure: bool,
    /// See [`Found::input`].
    input: Option<String>,
    /// See [`Found::executed`].
    executed: Option<String>,
    /// See [`Given::partial`].
    partial: bool,
    /// See [`Context::oracle`].
    oracle: bool,
    /// See [`Store::database`]: that of the statement.
    database: String,
    /// AT of DECLARE STATEMENT, by the name of the statement, in all programs of the source.
    statements_at: HashMap<String, Rc<Tree>>,
}

impl Finder<'_> {
    fn put(&mut self, store: Store, way: Way) {
        let key = (store.kind, store.name.clone(), store.detail.clone(), store.database.clone(), store.node.as_ref().map(Rc::as_ptr));
        let number = *self.numbers.entry(key).or_insert_with(|| {
            self.stores.push(store);
            self.stores.len() - 1
        });
        self.order += 1;
        let found = Found { store: number, way, unsure: self.unsure, input: self.input.clone(), executed: self.executed.clone(), partial: self.partial };
        self.found.insert((self.step, self.order), found);
    }

    fn add(&mut self, kind: StoreKind, name: String, way: Way) {
        self.put(Store { kind, name, detail: String::new(), database: self.database.clone(), node: None }, way);
    }

    fn declared_statements(&mut self, node: &Rc<Tree>) {
        for c in node.children() {
            if is_unit(&c) {
                continue;
            }
            match first_below(&c, "declareStatementStatement").filter(|_| c.is_node_named("execSQLStatement")) {
                Some(d) => {
                    let (Some(name), Some(at)) = (d.child_named("statementName"), first_below(&c, "atDatabase")) else { continue };
                    self.statements_at.insert(name_of(&name), at);
                }
                None => self.declared_statements(&c),
            }
        }
    }

    fn declared_cursors(&mut self, node: &Rc<Tree>) {
        for c in node.children() {
            if is_unit(&c) {
                continue;
            }
            match embedded::declared_cursor(&c) {
                Some(name) => {
                    self.cursors.insert(name, c);
                }
                None => self.declared_cursors(&c),
            }
        }
    }

    fn declared_file(&mut self, f: &File, way: Way) {
        let kind = if f.is_sort_file { StoreKind::SortFile } else { StoreKind::File };
        let assigned = f.select.as_ref().and_then(|s| first_below(s, "assignClause")).map(|a| text_of(&a)).unwrap_or_default();
        let words = assigned.split_whitespace().skip_while(|w| w.eq_ignore_ascii_case("ASSIGN") || w.eq_ignore_ascii_case("TO"));
        let detail = words.collect::<Vec<_>>().join(" ");
        self.put(Store { kind, name: f.name.clone(), detail, database: String::new(), node: Some(f.name_node.clone()) }, way);
    }

    /// Only what it does itself, not the statements in it.
    fn statement(&mut self, statement: &Rc<Tree>) {
        let Some(s) = statement.children().into_iter().find(|c| c.is_node()) else { return };
        for (file, way) in files_of(self.programs, self.id, &s, &|name| self.texts.target(name)) {
            match file {
                Ok((program, f)) => self.declared_file(&self.programs[program].files[f], way),
                Err(name) if name.is_node_named("fileName") => self.add(StoreKind::File, name_of(&name), way),
                // A record or a report which is not known does not tell the file.
                Err(_) => {}
            }
        }
        match s.name().unwrap_or_default() {
            "acceptStatement" => {
                const NOT_TYPED: [&str; 5] = [
                    "acceptFromDate",
                    "acceptFromOther",
                    "acceptFromCommandLine",
                    "acceptMessageCount",
                    "acceptScreenSizeData",
                ];
                if !NOT_TYPED.iter().any(|n| s.has_child(n)) {
                    self.add(StoreKind::Terminal, String::new(), Way::In);
                }
            }
            "displayStatement" | "exhibitStatement" => self.add(StoreKind::Terminal, String::new(), Way::Out),
            "execSQLStatement" => self.sql(&s),
            "execCICSStatement" => self.cics(&s),
            "execDLIStatement" => self.dli(&s),
            _ => {}
        }
    }

    /// The names which an item can have in it, or else its own.
    fn names(&self, item: &Rc<Tree>, own: &str) -> Vec<String> {
        let name = |t: Option<String>| t.map_or_else(|| own.to_uppercase(), |t| t.replace(HOLE, "?").trim().to_uppercase());
        let mut out: Vec<String> = self.texts.at(item, self.step).into_iter().map(name).collect();
        out.dedup();
        out
    }

    /// A table in an SQL statement, of which parts may not be known.
    fn table(&mut self, name: String, way: Way) {
        let name = name.replace(UNKNOWN, "?");
        if name.chars().all(|c| matches!(c, '?' | '.')) {
            self.add(StoreKind::DynamicSql, String::new(), way);
        } else {
            let (name, link) = self.linked(name);
            self.put(Store { kind: StoreKind::Table, name, detail: link, database: self.database.clone(), node: None }, way);
        }
    }

    /// The name of a table or a procedure, and that of the database link after it, if any.
    fn linked(&self, name: String) -> (String, String) {
        match name.split_once('@').filter(|_| self.oracle) {
            Some((name, link)) => (name.to_string(), link.to_string()),
            None => (name, String::new()),
        }
    }

    // -- SQL -----------------------------------------------------------------

    /// The statement in it is at the database of its AT, if it has one; SQL in a text which it
    /// executes as well.
    fn sql(&mut self, exec: &Rc<Tree>) {
        let Some(s) = first_below(exec, "sqlStatement") else { return };
        let Some(statement) = s.children().into_iter().find(|c| c.is_node() && !c.is_node_named("atDatabase")) else { return };
        let outer = self.database.clone();
        if let Some(at) = s.child_named("atDatabase") {
            self.database = self.database_of(&at);
        }
        self.sql_statement(exec, &statement);
        self.database = outer;
    }

    /// The name of the database of AT, or the names which the host variable can have.
    fn database_of(&self, at: &Rc<Tree>) -> String {
        if let Some(name) = at.child_named("databaseName") {
            return name_of(&name);
        }
        match first_below(at, "hostParameterName") {
            Some(item) => self.names(&item, &text_of(&item)).join(" or "),
            None => String::new(),
        }
    }

    /// That of the DECLARE of a cursor, or of the DECLARE STATEMENT of a prepared statement.
    fn declared_database(&self, declared: Option<&Rc<Tree>>, statement: Option<&str>) -> Option<String> {
        let at = declared.and_then(|d| first_below(d, "atDatabase"));
        let at = at.or_else(|| statement.and_then(|n| self.statements_at.get(n).cloned()));
        at.map(|at| self.database_of(&at))
    }

    fn sql_statement(&mut self, exec: &Rc<Tree>, s: &Rc<Tree>) {
        match s.name().unwrap_or_default() {
            "declareCursorStatement" => {}
            "fetchStatement" => {
                let Some(cursor) = s.child_named("cursorName").map(|c| name_of(&c)) else { return };
                let declared = self.cursors.get(&cursor).cloned();
                let statement = declared.as_ref().and_then(|d| first_below(d, "statementName")).map(|n| name_of(&n));
                if let Some(database) = self.declared_database(declared.as_ref(), statement.as_deref()) {
                    self.database = database;
                }
                let queries = match declared.as_ref().and_then(|d| first_below(d, "statementName")) {
                    Some(name) => self.prepared.get(&name_of(&name)).cloned().unwrap_or_default(),
                    None => vec![declared.map(|exec| Given { exec, partial: false })],
                };
                let read: Vec<_> = queries.iter().map(|q| q.as_ref().map(|g| (tables(&g.exec), g.partial)).unwrap_or_default()).collect();
                if read.is_empty() || read.iter().any(|(t, _)| t.is_empty()) {
                    self.add(StoreKind::Cursor, cursor, Way::In);
                }
                for (tables, partial) in read {
                    self.partial = partial;
                    for (name, _) in tables {
                        self.table(name, Way::In);
                    }
                    self.partial = false;
                }
            }
            "executeStatement" => {
                let name = s.child_named("identifier").map(|n| name_of(&n)).unwrap_or_default();
                if let Some(database) = self.declared_database(None, Some(&name)) {
                    self.database = database;
                }
                let statements = self.prepared.get(&name).cloned().unwrap_or_else(|| vec![None]);
                self.dynamic(statements);
            }
            "executeImmediateStatement" => {
                let statements = self.given(&s, self.step);
                self.dynamic(statements);
            }
            "plsqlBlockStatement" => {
                for (name, way) in tables(exec) {
                    self.table(name, way);
                }
                let statements = self.block_immediates(s);
                self.dynamic(statements);
            }
            "callStatement" | "execspStatement" => {
                let has_arguments = !all_below(&s, "callArgument").is_empty() || !all_below(&s, "execspArgument").is_empty();
                let name = s.child_named("procedureName").or_else(|| s.child_named("hostParameterSpecification"));
                let way = if has_arguments { Way::Both } else { Way::None };
                if let Some(n) = name {
                    let (name, link) = self.linked(joined(&n));
                    self.put(Store { kind: StoreKind::SqlProcedure, name, detail: link, database: self.database.clone(), node: None }, way);
                }
            }
            _ => {
                for (name, way) in tables(exec) {
                    self.table(name, way);
                }
            }
        }
    }

    /// SQL which is only put into the program as text.
    fn dynamic(&mut self, statements: Vec<Option<Given>>) {
        for given in statements {
            match given {
                Some(Given { exec, partial }) => {
                    self.partial = partial;
                    self.sql(&exec);
                    self.partial = false;
                }
                None => self.add(StoreKind::DynamicSql, String::new(), Way::None),
            }
        }
    }

    /// The statements which the text in a PREPARE or EXECUTE IMMEDIATE can be.
    fn given(&self, s: &Rc<Tree>, step: StepId) -> Vec<Option<Given>> {
        let mut from = s.children().into_iter().filter(|c| !c.is_node() || !["identifier", "prepareInto"].iter().any(|n| c.is_node_named(n)));
        // After FROM or IMMEDIATE; an expression has more than that one part.
        from.by_ref().find(|c| c.token().is_some_and(|t| matches!(t.text().to_uppercase().as_str(), "FROM" | "IMMEDIATE")));
        let parts: Vec<_> = from.filter(has_text_in).collect();
        let [part] = &parts[..] else { return vec![None] };
        let name = ["hostParameterName", "bareHostParameterName"].iter().find_map(|n| first_below(part, n).or_else(|| part.is_node_named(n).then(|| part.clone())));
        let texts = match name {
            Some(name) => self.texts.at(&name, step),
            // Pro*COBOL: without its quotes (G E-32).
            None if part.is_node_named("unquotedText") => vec![Some(text_of(part))],
            None => vec![calls::text_in(&text_of(part))],
        };
        texts.into_iter().map(|t| t.and_then(|t| self.text(&t))).collect()
    }

    /// Pro*COBOL: the statements which each `EXECUTE IMMEDIATE` of PL/SQL in a block can be
    /// (PL/SQL Language Reference, EXECUTE IMMEDIATE): those of a literal, of a host variable
    /// whose texts are known, or of a variable of the block to which only literals are assigned,
    /// as `V := '...';` or in its declaration, and which is named nowhere else, as after INTO or
    /// as an argument. Any other text, as one put together with `||`, is not known.
    fn block_immediates(&self, block: &Rc<Tree>) -> Vec<Option<Given>> {
        enum Part {
            Word(String),
            Host(Rc<Tree>),
            Sql(Rc<Tree>),
        }
        // The tokens of the block, whether its structure is known or not; with the statements of
        // SQL and the host variables as one each.
        let mut parts: Vec<Part> = Vec::new();
        let mut todo: Vec<Rc<Tree>> = block.children().into_iter().rev().collect();
        while let Some(c) = todo.pop() {
            let part = if c.is_node_named("hostParameterSpecification") {
                Part::Host(c)
            } else if c.is_node_named("plsqlSql") {
                Part::Sql(c)
            } else if c.is_node() {
                todo.extend(c.children().into_iter().rev());
                continue;
            } else {
                match c.token().filter(|t| counts(t)) {
                    Some(t) => Part::Word(t.text().to_string()),
                    None => continue,
                }
            };
            // `:=` can be two tokens.
            if let (Part::Word(w), Some(Part::Word(before))) = (&part, parts.last_mut()) {
                if w == "=" && before == ":" {
                    *before = ":=".into();
                    continue;
                }
            }
            parts.push(part);
        }
        let is = |i: usize, w: &str| matches!(parts.get(i), Some(Part::Word(x)) if x.eq_ignore_ascii_case(w));
        let ends = |i: usize| i >= parts.len() || [";", "INTO", "USING", "RETURNING", "RETURN", "BULK"].iter().any(|w| is(i, w));
        let is_literal = |i: usize| matches!(parts.get(i), Some(Part::Word(w)) if w.starts_with('\''));
        let literal = |i: usize| match parts.get(i) {
            Some(Part::Word(w)) => calls::text_in(w),
            _ => None,
        };
        // What is assigned to a variable of the block: `None` if one is not a literal, or if it is
        // named elsewhere, where it may get another value.
        let assigned = |name: &str| -> Vec<Option<String>> {
            let starts = [";", "DECLARE", "BEGIN", "THEN", "ELSE", "LOOP", "IS", "AS"];
            let mut out = Vec::new();
            for j in (1..parts.len()).filter(|&j| is(j, name)) {
                if is(j - 1, "IMMEDIATE") && is(j.saturating_sub(2), "EXECUTE") {
                    continue;
                }
                if !starts.iter().any(|w| is(j - 1, w)) {
                    out.push(None);
                    continue;
                }
                // A declaration without a value.
                let Some(at) = (j + 1..parts.len()).take_while(|&k| !is(k, ";")).find(|&k| is(k, ":=")) else { continue };
                out.push(if is_literal(at + 1) && is(at + 2, ";") { literal(at + 1) } else { None });
            }
            if out.is_empty() || parts.iter().any(|p| matches!(p, Part::Sql(s) if says(s, name))) {
                out.push(None);
            }
            out
        };
        let mut out = Vec::new();
        // The first word is the EXECUTE of the block.
        for i in (1..parts.len()).filter(|&i| is(i, "EXECUTE") && is(i + 1, "IMMEDIATE")) {
            let texts = match parts.get(i + 2) {
                _ if !ends(i + 3) => vec![None],
                Some(Part::Host(h)) => match first_below(h, "hostParameterName") {
                    Some(name) => self.texts.at(&name, self.step),
                    None => vec![None],
                },
                Some(Part::Word(_)) if is_literal(i + 2) => vec![literal(i + 2)],
                Some(Part::Word(w)) if w.chars().next().is_some_and(char::is_alphabetic) => assigned(w),
                _ => vec![None],
            };
            out.extend(texts.into_iter().map(|t| t.and_then(|t| self.text(&t))));
        }
        out
    }

    /// The statement in a text of dynamic SQL, with [`HOLE`] for each part which is not known.
    /// That can be a name, or a number. A text which is not known at all is not understood.
    fn text(&self, text: &str) -> Option<Given> {
        let partial = text.contains(HOLE);
        let exec = self.parsed(&text.replace(HOLE, UNKNOWN)).or_else(|| partial.then(|| self.parsed(&text.replace(HOLE, "0"))).flatten())?;
        Some(Given { exec, partial })
    }

    /// The statement in a text. `None` if it is not understood. A text of a block of PL/SQL,
    /// which is BEGIN or DECLARE, is parsed as it follows EXECUTE in a program (Pro*COBOL
    /// Programmer's Guide 10.2, 9-22).
    fn parsed(&self, text: &str) -> Option<Rc<Tree>> {
        parsed_dynamic_text(self.parse_sql, text)
    }

    fn prepared_statements(&mut self) {
        let programs = self.programs;
        for (id, step) in programs[self.id].flow.steps.iter().enumerate() {
            let StepKind::Statement(statement) = &step.kind else { continue };
            let Some(exec) = statement.child_named("execSQLStatement") else { continue };
            let Some(s) = first_below(&exec, "prepareStatement") else { continue };
            let Some(name) = s.child_named("identifier") else { continue };
            let given = self.given(&s, id);
            self.prepared.entry(name_of(&name)).or_default().extend(given);
        }
    }

    // -- CICS ----------------------------------------------------------------

    fn cics(&mut self, exec: &Rc<Tree>) {
        use StoreKind::*;
        let Some(s) = first_below(exec, "cicsStatement") else { return };
        let command = s.child_named("command").map(|c| name_of(&c)).unwrap_or_default();
        let options = embedded::cics_options(&s);
        let has = |names: &[&str]| options.iter().any(|(n, _)| names.contains(&n.as_str()));
        // All that it can be.
        let value = |names: &[&str]| -> Vec<String> {
            let Some(v) = options.iter().filter(|(n, _)| names.contains(&n.as_str())).find_map(|(_, v)| v.as_ref()) else { return Vec::new() };
            let text = text_of(v);
            if let Some(literal) = calls::text_in(&text) {
                return vec![literal.trim().to_uppercase()];
            }
            if text.contains('(') { vec![text.to_uppercase()] } else { self.names(v, &text) }
        };
        if has(&["CONTAINER"]) {
            let of = |container: &str, channel: &[&str]| {
                let channels = match value(channel) {
                    c if c.is_empty() => vec![String::new()],
                    c => c,
                };
                let names = value(&[container]);
                names.iter().flat_map(|n| channels.iter().map(|c| (n.clone(), c.clone()))).collect::<Vec<_>>()
            };
            let found: Vec<(Vec<(String, String)>, Way)> = match command.as_str() {
                "GET" => vec![(of("CONTAINER", &["CHANNEL"]), Way::In)],
                "PUT" | "DELETE" => vec![(of("CONTAINER", &["CHANNEL"]), Way::Out)],
                "MOVE" => vec![
                    (of("CONTAINER", &["CHANNEL"]), Way::In),
                    (of("AS", if has(&["TOCHANNEL"]) { &["TOCHANNEL"] } else { &["CHANNEL"] }), Way::Out),
                ],
                _ => Vec::new(),
            };
            for (names, way) in found {
                for (name, detail) in names {
                    self.put(Store { kind: Container, name, detail, database: String::new(), node: None }, way);
                }
            }
            return;
        }
        let data = ["COMMAREA", "CHANNEL", "INPUTMSG", "FROM"];
        let (kind, names, way): (_, &[&str], _) = match command.as_str() {
            "READ" | "READNEXT" | "READPREV" => (CicsFile, &["FILE", "DATASET"], Way::In),
            "WRITE" | "REWRITE" | "DELETE" if has(&["FILE", "DATASET"]) => (CicsFile, &["FILE", "DATASET"], Way::Out),
            "READQ" => (Queue, &["QUEUE", "QNAME"], Way::In),
            "WRITEQ" | "DELETEQ" => (Queue, &["QUEUE", "QNAME"], Way::Out),
            "SEND" if has(&["MAP"]) => (Map, &["MAP"], Way::Out),
            "RECEIVE" if has(&["MAP"]) => (Map, &["MAP"], Way::In),
            "SEND" if !has(&["PAGE", "CONTROL", "PARTNSET"]) => return self.add(Terminal, String::new(), Way::Out),
            "RECEIVE" => return self.add(Terminal, String::new(), Way::In),
            "CONVERSE" => return self.add(Terminal, String::new(), Way::Both),
            "LINK" => (Program, &["PROGRAM"], if has(&data) { Way::Both } else { Way::None }),
            "XCTL" => (Program, &["PROGRAM"], if has(&data) { Way::Out } else { Way::None }),
            "START" | "RETURN" => (Transaction, &["TRANSID"], if has(&data) { Way::Out } else { Way::None }),
            _ => return,
        };
        // As for CALL, it can be known what the program does with its COMMAREA.
        let calls = self.programs[self.id].calls.iter().enumerate();
        let own = calls.filter(|(_, c)| c.by_cics && c.step == self.step).find(|(_, c)| has(&["COMMAREA"]) && (!c.is_transaction || !c.to.is_empty()));
        let (way, unsure) = own.map_or((way, false), |(i, c)| passed_on(c, self.passed.get(i), exec));
        let names = value(names);
        self.unsure = unsure;
        for name in names {
            self.add(kind, name, way);
        }
        self.unsure = false;
    }

    // -- IMS -----------------------------------------------------------------

    fn dli(&mut self, exec: &Rc<Tree>) {
        let Some(s) = first_below(exec, "dliStatement") else { return };
        let command = s.child_named("command").map(|c| name_of(&c)).unwrap_or_default();
        let (way, area) = match command.split(' ').next().unwrap_or_default() {
            "GU" | "GN" | "GNP" | "GHU" | "GHN" | "GHNP" | "GET" => (Way::In, "into"),
            "ISRT" | "INSERT" | "REPL" | "REPLACE" | "DLET" | "DELETE" | "LOAD" => (Way::Out, "from"),
            _ => return,
        };
        // Each segment, and whether data is given for it. The others are only
        // for finding the last one.
        let mut segments: Vec<(Vec<String>, bool)> = Vec::new();
        let mut pcb = String::new();
        for o in s.children_named("option").iter().flat_map(|o| o.children()).filter(|c| c.is_node()) {
            match o.name().unwrap_or_default() {
                "using" => pcb = o.child_named("value").map(|v| format!("PCB({})", name_of(&v))).unwrap_or_default(),
                "segment" => {
                    let Some(v) = o.child_named("value") else { continue };
                    let text = text_of(&v);
                    // The name itself, or in more parentheses an item which has it.
                    let names = match text.strip_prefix('(') {
                        Some(item) => self.names(&v, item.trim_end_matches(')').trim()),
                        None => vec![calls::text_in(&text).unwrap_or(text)],
                    };
                    segments.push((names.iter().map(|n| n.trim().to_uppercase()).collect(), false));
                }
                name if name == area => {
                    if let Some(last) = segments.last_mut() {
                        last.1 = true;
                    }
                }
                _ => {}
            }
        }
        match segments.last_mut() {
            Some(last) => last.1 = true,
            None => return self.add(StoreKind::Segment, pcb, way),
        }
        for name in segments.into_iter().filter(|(_, has_data)| *has_data).flat_map(|(names, _)| names) {
            self.add(StoreKind::Segment, name, way);
        }
    }
}

/// The statement in a text of dynamic SQL, parsed with `parse_sql`. `None` if it is not
/// understood. A text of a block of PL/SQL, which is BEGIN or DECLARE, is parsed as it follows
/// EXECUTE in a program (Pro*COBOL Programmer's Guide 10.2, 9-22).
fn parsed_dynamic_text(parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>, text: &str) -> Option<Rc<Tree>> {
    let text = text.trim().trim_end_matches(';');
    fn known(exec: Rc<Tree>) -> Option<Rc<Tree>> {
        let statement = first_below(&exec, "sqlStatement")?.children().into_iter().find(|c| c.is_node())?;
        let is_known = !["unknown", "atDatabase", "executeStatement", "executeImmediateStatement", "fetchStatement"].iter().any(|n| statement.is_node_named(n));
        is_known.then_some(exec)
    }
    if let Some(exec) = parse_sql(text).and_then(known) {
        return Some(exec);
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let starts = |at: usize, w: &str| words.get(at).is_some_and(|x| x.eq_ignore_ascii_case(w));
    let is_block = starts(0, "BEGIN") || starts(0, "DECLARE") || (starts(0, "EXECUTE") && (starts(1, "BEGIN") || starts(1, "DECLARE")));
    if is_block {
        return parse_sql(&format!("EXECUTE {text}")).and_then(known);
    }
    None
}

/// The SQL of a literal text in a PREPARE or EXECUTE IMMEDIATE statement, when its text is a
/// literal: the EXEC SQL statement, parsed with `parse_sql`. `None` for a host variable, an
/// expression or a text which is not understood.
fn literal_statement(parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>, s: &Rc<Tree>) -> Option<Rc<Tree>> {
    parsed_dynamic_text(parse_sql, &literal_text(s)?)
}

/// Whether the text of a PREPARE or EXECUTE IMMEDIATE statement is a literal, also one which is not understood.
pub fn has_literal_text(s: &Rc<Tree>) -> bool {
    literal_text(s).is_some()
}

/// The literal text of a PREPARE or EXECUTE IMMEDIATE statement.
pub(crate) fn literal_text(s: &Rc<Tree>) -> Option<String> {
    let mut from = s.children().into_iter().filter(|c| !c.is_node() || !["identifier", "prepareInto"].iter().any(|n| c.is_node_named(n)));
    // After FROM or IMMEDIATE; an expression has more than that one part.
    from.by_ref().find(|c| c.token().is_some_and(|t| matches!(t.text().to_uppercase().as_str(), "FROM" | "IMMEDIATE")));
    let parts: Vec<_> = from.filter(has_text_in).collect();
    let [part] = &parts[..] else { return None };
    if part.is_node_named("unquotedText") {
        // Pro*COBOL: without its quotes (G E-32).
        Some(text_of(part))
    } else {
        calls::text_in(&text_of(part))
    }
}

/// The nodes of PREPARE and EXECUTE IMMEDIATE under an EXEC SQL statement, with the statement of
/// a literal text in each, when it is one: `Some(exec)` with the EXEC SQL statement parsed by
/// `parse_sql`, `None` when the text is a host variable, an expression or not understood.
pub fn dynamic_literals(exec: &Rc<Tree>, parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>) -> Vec<(Rc<Tree>, Option<Rc<Tree>>)> {
    fn walk(node: &Rc<Tree>, parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>, out: &mut Vec<(Rc<Tree>, Option<Rc<Tree>>)>) {
        if node.is_node_named("prepareStatement") || node.is_node_named("executeImmediateStatement") {
            out.push((node.clone(), literal_statement(parse_sql, node)));
        }
        for c in node.children() {
            if c.is_node() {
                walk(&c, parse_sql, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(exec, parse_sql, &mut out);
    out
}

fn has_text_in(c: &Rc<Tree>) -> bool {
    c.is_node() && has_text(c) || c.token().is_some_and(counts)
}

/// The text without blanks: `S . T` is `S.T`.
fn joined(name: &Rc<Tree>) -> String {
    name_of(name).split_whitespace().collect()
}

/// The tables which an EXEC SQL statement names in its text, each with what is done
/// with it: the kind of the statement, as `INSERT`, for the table which it changes, and
/// `SELECT` for those which it reads from. A cursor is declared with a `SELECT`. Not the
/// tables of SQL which is put together at run time. Those of a block of PL/SQL are those of
/// the statements of SQL in it.
pub fn sql_tables(exec: &Rc<Tree>) -> Vec<(String, String)> {
    let Some(s) = first_below(exec, "sqlStatement").and_then(|s| s.children().into_iter().find(|c| c.is_node() && !c.is_node_named("atDatabase"))) else {
        return Vec::new();
    };
    // INSERT, UPDATE and DELETE of a block have the returning clause of PL/SQL (plsqlInsert,
    // plsqlUpdate, plsqlDelete), around the node of the statement of SQL.
    let statement_of = |c: Rc<Tree>| match c.name().unwrap_or_default() {
        "plsqlInsert" => c.child_named("insertStatement").unwrap_or(c),
        "plsqlUpdate" => c.child_named("updateStatement").unwrap_or(c),
        "plsqlDelete" => c.child_named("deleteStatement").unwrap_or(c),
        _ => c,
    };
    let statements = match s.is_node_named("plsqlBlockStatement") {
        true => all_below(&s, "plsqlSql").iter().filter_map(|p| p.children().into_iter().find(|c| c.is_node()).map(statement_of)).collect(),
        false => vec![s],
    };
    let mut out: Vec<(String, String)> = statements.iter().flat_map(statement_tables).collect();
    out.dedup();
    out
}

fn statement_tables(s: &Rc<Tree>) -> Vec<(String, String)> {
    let kind = match s.name().unwrap_or_default() {
        // INSERT ... VALUES record and UPDATE ... SET ROW of PL/SQL.
        "plsqlInsertRecord" => "insert",
        "plsqlUpdateRow" => "update",
        name => name.trim_end_matches("Statement"),
    };
    let verb = match kind {
        "declareCursor" => "SELECT".to_string(),
        _ => kind.chars().flat_map(|c| if c.is_uppercase() { vec![' ', c] } else { vec![c.to_ascii_uppercase()] }).collect(),
    };
    // The node of INSERT is the one with the table which it changes.
    let around = s.parent().unwrap_or_else(|| s.clone());
    let mut found = Vec::new();
    collect_tables(&around, false, &mut found);
    let mut out: Vec<(String, String)> =
        found.into_iter().map(|(name, way)| (name.to_uppercase(), if matches!(way, Way::In) { "SELECT".to_string() } else { verb.clone() })).collect();
    // The statement in FINAL TABLE of Db2 has a verb of its own.
    let changes = all_below(s, "dataChangeTable");
    out.extend(changes.iter().filter_map(|c| c.children().into_iter().find(|n| n.is_node())).flat_map(|inner| statement_tables(&inner)));
    out
}

/// Db2: the table which the statement in FINAL TABLE or OLD TABLE (a `dataChangeTable`) changes, whose rows the query around
/// it gets (data-change-table-reference, Db2 12 for z/OS SQL Reference, SC27-8859-02, p. 1055).
pub fn changed_by(reference: &Rc<Tree>) -> Option<Rc<Tree>> {
    let statement = reference.children().into_iter().find(|c| c.is_node())?;
    statement.child_named("tableName").or_else(|| statement.child_named("targetTable")?.child_named("tableName"))
}

/// The table which UPDATE or DELETE changes, where the statement names it by the correlation name which its FROM gives
/// the table, as SQL Server takes it: `UPDATE E SET A = 1 FROM T1 AS E` ("UPDATE" of Transact-SQL, table_alias). None
/// where the name is that of the table itself, `Some(None)` where it is that of a query in FROM.
pub fn table_by_correlation_name(statement: &Rc<Tree>) -> Option<Option<Rc<Tree>>> {
    let from = statement.child_named("fromUsingClause")?;
    // With a name of its own after it (in a block of PL/SQL an `identifier`), the name before is the table.
    if statement.has_child("correlationName") || statement.has_child("identifier") {
        return None;
    }
    let target = joined(&statement.child_named("targetTable")?.child_named("tableName")?);
    let named = |r: &Rc<Tree>| r.child_named("correlationName").is_some_and(|c| joined(&c) == target);
    table_references(&from).into_iter().find(named).map(|r| r.child_named("tableName"))
}

/// The table references of a FROM, those of a joined table in parentheses and of JOIN TO ONE too, but not those of a query
/// in it.
pub fn table_references(from: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    for part in from.children_named("tableReferenceList").iter().flat_map(|list| list.children()) {
        match part.name() {
            Some("joinToOne") => out.extend(part.children_named("tableReference")),
            Some("tableReference") => match part.child_named("parenthesizedTableReference") {
                Some(joined) => out.extend(table_references(&joined)),
                None => out.push(part),
            },
            _ => {}
        }
    }
    out
}

/// Whether a `tableReference` is what CROSS APPLY or OUTER APPLY is with, which sees the tables before it
/// (cross_outer_apply_clause of SELECT, SQL Language Reference 26, page 86 of chapter 19).
pub fn is_applied(reference: &Rc<Tree>) -> bool {
    let Some(list) = reference.parent() else { return false };
    let nodes: Vec<Rc<Tree>> = list.children().into_iter().filter(|c| c.is_node()).collect();
    nodes.windows(2).any(|w| Rc::ptr_eq(&w[1], reference) && w[0].is_node_named("applyOperator"))
}

/// The query of WITH (a `commonTableExpression`) which a `tableName` names, if it is not a table: one of a WITH around it,
/// and in a query of that WITH one before it or itself, as "the query name is visible to the main query and to all
/// subsequent subqueries" (subquery_factoring_clause of SELECT, SQL Language Reference 26, page 65 of chapter 19).
pub fn query_of_with(name: &Rc<Tree>) -> Option<Rc<Tree>> {
    let text = joined(name);
    let mut inner = name.clone();
    while let Some(node) = inner.parent() {
        if node.is_node_named("withSelectStatement") {
            for query in node.children_named("commonTableExpression") {
                if query.child_named("cteName").is_some_and(|c| joined(&c).eq_ignore_ascii_case(&text)) {
                    return Some(query);
                }
                if Rc::ptr_eq(&query, &inner) {
                    break;
                }
            }
        }
        inner = node;
    }
    None
}

/// The `selectStatement` which gives the rows of a query, or of a node which has one (`derivedTable`, `targetTable`,
/// `commonTableExpression`): after a WITH, not one of the queries in it. None for VALUES.
pub fn own_select(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    if node.is_node_named("selectStatement") {
        return Some(node.clone());
    }
    ["selectStatement", "subquery", "withSelectStatement"].iter().find_map(|n| node.child_named(n)).and_then(|c| own_select(&c))
}

/// The tables in an SQL statement. Those which WITH defines are not any.
fn tables(exec: &Rc<Tree>) -> Vec<(String, Way)> {
    let mut out = Vec::new();
    collect_tables(exec, true, &mut out);
    out
}

/// `changes`: also those of the statement in FINAL TABLE of Db2.
fn collect_tables(node: &Rc<Tree>, changes: bool, out: &mut Vec<(String, Way)>) {
    for c in node.children().into_iter().filter(|c| c.is_node()) {
        // Db2: the table which the statement in FINAL TABLE changes is also read here.
        if c.is_node_named("dataChangeTable") {
            out.extend(changed_by(&c).filter(|name| query_of_with(name).is_none()).map(|name| (joined(&name), Way::In)));
            if !changes {
                continue;
            }
        }
        let way = match c.name().unwrap_or_default() {
            "tableReference" | "containersTable" | "mergeSourceTable" => Some(Way::In),
            // The table which the statement changes is named by its correlation name in FROM.
            "targetTable" if table_by_correlation_name(node).is_some() => {
                out.extend(table_by_correlation_name(node).flatten().filter(|name| query_of_with(name).is_none()).map(|name| (joined(&name), Way::Out)));
                None
            }
            // Each INTO of a multitable INSERT names a table of its own (multi_table_insert::= of INSERT, SQL
            // Language Reference 26, chapter 18).
            "targetTable" | "insertStatement" | "multiInsertInto" | "plsqlMultiInsertInto" | "plsqlInsertRecord" | "plsqlUpdateRow" | "mergeStatement"
            | "truncateStatement" => Some(Way::Out),
            // Neither: it only locks them.
            "lockTableStatement" => Some(Way::None),
            _ => None,
        };
        if let Some(way) = way {
            out.extend(c.children_named("tableName").iter().filter(|name| query_of_with(name).is_none()).map(|name| (joined(name), way)));
            // The table of a subquery which is the table of the statement is changed as well, as
            // the base table of a view is.
            if matches!(c.name().unwrap_or_default(), "targetTable" | "insertStatement") {
                for subquery in c.children_named("subquery") {
                    let table = own_select(&subquery).and_then(|s| s.descendant(&["from", "tableReferenceList", "tableReference", "tableName"]));
                    out.extend(table.filter(|name| query_of_with(name).is_none()).map(|name| (joined(&name), way)));
                }
            }
        }
        collect_tables(&c, changes, out);
    }
}

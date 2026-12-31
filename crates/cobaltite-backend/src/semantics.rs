//! Maps the model of `cobaltite-semantics` onto that of `cobaltite_api`.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use cobaltite_api::{
    ApiError, DataStore, DataTransfer, DefinitionInfo, ExecutedSql, FlowKind, FlowLink, FlowNode, LayoutRow, Message, NameUse, Place, ProgramFlow,
    ProgramLayout, Semantics, Severity, SqlPrecompiler, StoreKind as ApiStore,
};
use cobaltite_core::trees::Tree;
use cobaltite_semantics::calls::{passed, Passed, Settled};
use cobaltite_semantics::chart::LinkKind;
use cobaltite_semantics::dataflow::{self, Context, Executed, StoreKind};
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::{
    analyze, cics, dli, hirdb, ids, text_of, Certainty, Definition, ItemId, Model, Options, Outcome, Procedure, Program, Rules, Section, Target,
};

use crate::convert::Retained;

pub fn model(retained: &Retained, rules: Arc<Rules>) -> Model {
    let hirdb = retained.sql == SqlPrecompiler::HiRdb;
    let db2 = retained.sql == SqlPrecompiler::Db2;
    let pro_cobol = retained.sql == SqlPrecompiler::Oracle;
    let open_esql = retained.sql == SqlPrecompiler::OpenEsql;
    let options = Options { rules, hirdb, db2, pro_cobol, open_esql, oracle: retained.oracle, initialized: false, transactions: retained.transactions.clone(), directives: retained.directives.clone(), byte_order_mark: None, source_bytes: retained.source_bytes.clone(), encoding: Some(retained.encoding.clone()) };
    let mut model = retained.tree.as_ref().map(|t| analyze(t, options)).unwrap_or_default();
    retained.tell(&mut model);
    model
}

/// The problems found with names and data descriptions, and code which is
/// never executed. Errors first.
pub fn messages(retained: &Retained, model: &Model) -> Vec<Message> {
    let mut messages: Vec<Message> = model
        .programs
        .iter()
        .flat_map(|p| &p.issues)
        .map(|i| message(place(retained, &i.node), i.certainty, i.text.clone()))
        .collect();
    // Not of a copybook, which has none, nor where the parser tells what is wrong.
    if retained.is_whole && without_program(model) && retained.tree.as_ref().is_some_and(|t| !t.is_node_named("copybook")) {
        let at = Place { start: None, end: None, line: Some(1), column: Some(1), resource: Some(retained.file.name.to_string()) };
        messages.push(message(at, Certainty::Unsure, cobaltite_semantics::source_units::NO_PROGRAM_CHECKED.into()));
    }
    messages.sort_by_key(|m| m.severity == Severity::Warning);
    messages
}

fn without_program(model: &Model) -> bool {
    model.programs.is_empty()
}

/// What `analyze` tells of the programs of a source beside its graph, which shows the units as they are: a source without any,
/// text which is a program of its own that does nothing, and a unit which is no program. As `check --json` has it: it is no fault of a copybook that no
/// program is in it.
pub(crate) fn told_of_programs(retained: &Retained, model: &Model, file: &str, is_copybook: bool) -> Vec<cobaltite_graph::Warning> {
    if !retained.is_whole || is_copybook && without_program(model) {
        return Vec::new();
    }
    let kind = |certainty| if certainty == Certainty::Sure { "problem" } else { "uncertain" }.to_string();
    if without_program(model) {
        return vec![cobaltite_graph::Warning { file: file.to_string(), id: ids::PROGRAM_NONE.to_string(), kind: kind(Certainty::Unsure), text: cobaltite_semantics::source_units::NO_PROGRAM_CHECKED.into(), ..Default::default() }];
    }
    // A condition whose branches are all in the graph, as it is not known which count.
    let is_condition = |i: &cobaltite_semantics::Issue| i.id == ids::UNSUPPORTED && cobaltite_semantics::is_unclear_condition(&i.node);
    let issues = model.programs.iter().flat_map(|p| &p.issues).filter(|i| cobaltite_semantics::source_units::TOLD.contains(&i.id) || is_condition(i));
    issues
        .map(|i| {
            // The others are told at one word.
            let (at, first) = (place(retained, &i.node), i.node.start_token());
            let last = if is_condition(i) { i.node.tokens().last().cloned() } else { first.clone() };
            cobaltite_graph::Warning {
                is_error: i.certainty == Certainty::Sure,
                file: at.resource.unwrap_or_else(|| file.to_string()),
                line: at.line,
                column: at.column,
                end: last.as_ref().map(|word| crate::point(word.end())),
                copy: first.as_ref().map(|t| crate::copied_through(t, &retained.file)).unwrap_or_default(),
                id: i.id.to_string(),
                kind: kind(i.certainty),
                text: i.text.clone(),
                ..Default::default()
            }
        })
        .collect()
}

pub(crate) fn message(at: Place, certainty: Certainty, text: String) -> Message {
    Message {
        severity: match certainty {
            Certainty::Sure => Severity::Error,
            Certainty::Unsure | Certainty::Remark => Severity::Warning,
        },
        text,
        line: at.line,
        column: at.column,
        start: at.start,
        end: at.end,
        token_text: None,
        resource: at.resource,
    }
}

/// What is needed for a file beside its syntax tree.
pub struct Outside<'a> {
    /// The programs in other files.
    pub programs: &'a Settled,
    /// See [`Context::parse_sql`].
    pub parse_sql: &'a dyn Fn(&str) -> Option<Rc<Tree>>,
    /// What was seen when the programs of the file were executed.
    pub executed: &'a [ExecutedSql],
}

/// What the names in a file stand for.
pub struct Names {
    pub definitions: Vec<DefinitionInfo>,
    pub uses: Vec<NameUse>,
    /// As in [`Semantics`].
    pub messages: Vec<Message>,
}

pub fn names(retained: &Retained, model: &Model) -> Names {
    let (definitions, uses, _) = definitions_and_uses(retained, model);
    Names { definitions, uses, messages: messages(retained, model) }
}

/// Also gives the index of each definition.
fn definitions_and_uses(retained: &Retained, model: &Model) -> (Vec<DefinitionInfo>, Vec<NameUse>, HashMap<Target, usize>) {
    let mut definitions = Vec::new();
    let mut numbers: HashMap<Target, usize> = HashMap::new();
    // Copies have the same nodes as what they are made of, which comes first.
    let mut originals: HashMap<*const Tree, usize> = HashMap::new();
    for (program, p) in model.programs.iter().enumerate() {
        for definition in all(p) {
            if let Some(node) = p.name_node(definition) {
                numbers.insert(Target { program, definition }, definitions.len());
                let original = *originals.entry(Rc::as_ptr(node)).or_insert(definitions.len());
                let copy_of = (original != definitions.len()).then_some(original);
                definitions.push(DefinitionInfo { copy_of, ..describe(retained, p, definition, node) });
            }
        }
    }

    let number = |t: &Target| numbers.get(t).copied();
    let uses = model
        .programs
        .iter()
        .flat_map(|p| &p.references)
        .map(|r| NameUse {
            place: place(retained, &r.node),
            definitions: match &r.outcome {
                Outcome::Resolved(t) => number(t).into_iter().collect(),
                Outcome::Ambiguous(all) => all.iter().filter_map(number).collect(),
                Outcome::BuiltIn | Outcome::Undefined => Vec::new(),
            },
            built_in: (r.outcome == Outcome::BuiltIn).then(|| provided(&r.name)),
        })
        .collect();
    (definitions, uses, numbers)
}

/// The step of each statement which was executed.
fn steps(retained: &Retained, model: &Model, executed: &[ExecutedSql]) -> Result<Vec<Vec<Executed>>, ApiError> {
    let mut out = vec![Vec::new(); model.programs.len()];
    for e in executed {
        let is_there = |node: &Rc<Tree>| {
            let at = node.start_position();
            at.is_some_and(|p| (p.linenumber, p.position_in_line) == (e.line, e.column) && *retained.file.name_at(&p) == *e.resource)
        };
        let statements = model.programs.get(e.program).into_iter().flat_map(|p| p.flow.steps.iter().enumerate());
        let mut here = statements.filter(|(_, s)| matches!(&s.kind, StepKind::Statement(node) if is_there(node)));
        let Some((step, _)) = here.nth(e.nth) else {
            let what = format!("{}:{}:{}: there is no such SQL statement any more. Execute the program again.", e.resource, e.line, e.column);
            return Err(ApiError::new(what));
        };
        out[e.program].push(Executed { step, text: e.text.clone(), input: e.input.clone() });
    }
    Ok(out)
}

pub fn semantics(retained: &Retained, rules: Arc<Rules>, outside: &Outside) -> Result<Semantics, ApiError> {
    let started = Instant::now();
    let model = model(retained, rules);
    let (definitions, uses, numbers) = definitions_and_uses(retained, &model);
    let number = |t: &Target| numbers.get(t).copied();

    let rows = |program: usize, p: &Program| {
        let row = |(id, depth)| LayoutRow {
            definition: number(&Target { program, definition: Definition::Item(id) }),
            ..layout_row(retained, p, id, depth)
        };
        p.outline().into_iter().map(row).collect()
    };
    let layouts =
        model.programs.iter().enumerate().map(|(i, p)| ProgramLayout { program: p.name.clone(), rows: rows(i, p) }).collect();

    let passed: Vec<Vec<Passed>> = passed(&model, outside.programs);
    let executed = steps(retained, &model, outside.executed)?;
    let context = |p: usize| Context { passed: &passed[p], parse_sql: outside.parse_sql, executed: &executed[p], oracle: model.pro_cobol, varchar: model.oracle.varchar };
    let flows = (0..model.programs.len()).map(|p| flow(retained, &model.programs, p, &context(p))).filter(|f| !f.nodes.is_empty()).collect();
    let messages = messages(retained, &model);
    Ok(Semantics { definitions, uses, layouts, flows, messages, elapsed_ms: started.elapsed().as_millis() as u64, storage_unknown: None })
}

fn flow(retained: &Retained, programs: &[Program], id: usize, context: &Context) -> ProgramFlow {
    let p = &programs[id];
    let chart = p.chart();
    let nodes = chart.nodes.iter().map(|n| {
        let procedure = n.procedure.map(|i| &p.procedures[i]);
        let at = |node: Option<&Rc<Tree>>| node.map(|n| place(retained, n)).unwrap_or_default();
        FlowNode {
            name: procedure.map(|x| x.name.clone()),
            is_section: procedure.is_some_and(|x| x.is_section),
            place: at(procedure.map(|x| &x.name_node).or(n.first.as_ref())),
            extent: at(procedure.map(|x| &x.node).or(n.first.as_ref())),
            reached: n.reached,
            entry: n.entry,
            declarative: n.declarative,
            ends: n.ends,
        }
    });
    let mut nodes: Vec<FlowNode> = nodes.collect();
    // The statements before any paragraph go on up to the first one.
    if let [first, second, ..] = nodes.as_mut_slice() {
        if first.name.is_none() && second.extent.start > first.extent.end {
            first.extent.end = second.extent.start.map(|s| s - 1);
        }
    }
    let links = chart.links.iter().map(|l| FlowLink {
        from: l.from,
        to: l.to,
        kind: match l.kind {
            LinkKind::Perform { .. } => FlowKind::Perform,
            LinkKind::GoTo => FlowKind::GoTo,
            LinkKind::FallThrough => FlowKind::Next,
        },
        through: if let LinkKind::Perform { last } = l.kind { Some(last).filter(|&x| x != l.to) } else { None },
        places: l.statements.iter().map(|s| place(retained, s)).collect(),
        reached: l.reached,
    });
    let data = dataflow::analyze(programs, id, context);
    let stores = data.stores.iter().map(|s| DataStore {
        kind: match s.kind {
            StoreKind::File => ApiStore::File,
            StoreKind::SortFile => ApiStore::SortFile,
            StoreKind::CicsFile => ApiStore::CicsFile,
            StoreKind::Table => ApiStore::Table,
            StoreKind::Cursor => ApiStore::Cursor,
            StoreKind::DynamicSql => ApiStore::DynamicSql,
            StoreKind::Queue => ApiStore::Queue,
            StoreKind::Container => ApiStore::Container,
            StoreKind::Segment => ApiStore::Segment,
            StoreKind::Map => ApiStore::Map,
            StoreKind::Terminal => ApiStore::Terminal,
            StoreKind::Program => ApiStore::Program,
            StoreKind::SqlProcedure => ApiStore::SqlProcedure,
            StoreKind::Transaction => ApiStore::Transaction,
        },
        name: s.name.clone(),
        detail: s.detail.clone(),
        database: s.database.clone(),
        place: s.node.as_ref().map(|n| place(retained, n)),
    });
    let transfers = data.transfers.iter().filter_map(|t| {
        Some(DataTransfer {
            node: chart.nodes.iter().position(|n| n.procedure == t.procedure)?,
            store: t.store,
            reads: t.reads,
            writes: t.writes,
            unsure: t.unsure,
            places: t.statements.iter().map(|s| place(retained, s)).collect(),
            reached: t.reached,
            inputs: t.inputs.clone(),
            partial: t.partial && data.stores[t.store].kind != StoreKind::DynamicSql,
            texts: t.texts.clone(),
        })
    });
    ProgramFlow {
        program: p.name.clone(),
        links: links.collect(),
        stores: stores.collect(),
        transfers: transfers.collect(),
        nodes,
        complete: p.flow.complete,
    }
}

/// What is known about a name which is not declared, and who brings it.
fn provided(name: &str) -> String {
    let of = |who: &str, picture: &str| if picture.is_empty() { who.to_string() } else { format!("{who}: {picture}") };
    let cics = cics::description(name).map(|p| of("CICS", p));
    let dli = || dli::description(name).map(|p| of("DL/I", p));
    cics.or_else(dli).or_else(|| hirdb::description(name).map(|p| of("HiRDB", p))).unwrap_or_default()
}

/// Everything with a name in a program.
fn all(p: &Program) -> impl Iterator<Item = Definition> + use<> {
    (0..p.items.len())
        .map(Definition::Item)
        .chain((0..p.conditions.len()).map(Definition::Condition))
        .chain((0..p.indexes.len()).map(Definition::Index))
        .chain((0..p.constants.len()).map(Definition::Constant))
        .chain((0..p.files.len()).map(Definition::File))
        .chain((0..p.procedures.len()).map(Definition::Procedure))
        .chain((0..p.others.len()).map(Definition::Other))
}

pub(crate) fn place(retained: &Retained, node: &Rc<Tree>) -> Place {
    let (_, span) = retained.span_of(node);
    let at = node.start_position();
    Place {
        start: span.start,
        end: span.end,
        line: at.as_ref().map(|p| p.linenumber.max(0) as u32).or(span.line),
        column: at.as_ref().map(|p| p.position_in_line.max(0) as u32).or(span.column),
        resource: Some(at.as_ref().map_or(&*retained.file.name, |p| retained.file.name_at(p)).to_string()),
    }
}

fn describe(retained: &Retained, p: &Program, definition: Definition, node: &Rc<Tree>) -> DefinitionInfo {
    let of = |name: &str, item: ItemId| format!("{} OF {}", name, p.qualified_name(item));
    let mut layout = None;
    let (kind, name, detail) = match definition {
        Definition::Item(i) => {
            let item = &p.items[i];
            let (is_offset_untold, is_length_untold) = p.untold_layout(i);
            layout = item.layout.map(|l| {
                let offset = match (is_offset_untold, l.moves) {
                    (true, _) => "?".to_string(),
                    (false, true) => format!("up to {}", l.offset),
                    (false, false) => l.offset.to_string(),
                };
                let length = if is_length_untold { "?".to_string() } else { l.size.to_string() };
                format!("offset {}, length {}{}", offset, length, if l.assumed { " (assumed)" } else { "" })
            });
            let kind = match (item.parent, item.section) {
                (Some(_), _) if item.level == 66 => "renaming",
                (Some(_), _) if item.is_group() => "group item",
                (Some(_), _) => "data item",
                (None, Section::Linkage) => "linkage record",
                (None, Section::Communication) => "communication record",
                (None, _) if item.is_group() => "record",
                (None, _) => "data item",
            };
            (kind, p.qualified_name(i), format!("{:02} {}", item.level, p.clauses(i)).trim_end().to_string())
        }
        Definition::Condition(i) => {
            let c = &p.conditions[i];
            ("condition name", of(&c.name, c.item), c.values.clone())
        }
        Definition::Index(i) => {
            let x = &p.indexes[i];
            ("index", x.name.clone(), format!("of table {}", p.qualified_name(x.item)))
        }
        Definition::Constant(i) => ("constant", p.constants[i].name.clone(), p.constants[i].value.clone()),
        Definition::File(i) => {
            let f = &p.files[i];
            let detail = f.select.as_ref().map(|s| text_of(s)).unwrap_or_default();
            (if f.is_sort_file { "sort file" } else { "file" }, f.name.clone(), detail)
        }
        Definition::Procedure(i) => {
            let x: &Procedure = &p.procedures[i];
            let name = match x.section {
                Some(s) if !x.is_section => format!("{} OF {}", x.name, p.procedures[s].name),
                _ => x.name.clone(),
            };
            (if x.is_section { "section" } else { "paragraph" }, name, String::new())
        }
        Definition::Other(i) => (p.others[i].kind, p.others[i].name.clone(), String::new()),
    };
    DefinitionInfo { kind: kind.to_string(), name, detail, layout, copy_of: None, place: place(retained, node) }
}

fn layout_row(retained: &Retained, p: &Program, id: ItemId, depth: usize) -> LayoutRow {
    let item = &p.items[id];
    let (is_offset_untold, is_length_untold) = p.untold_layout(id);
    LayoutRow {
        depth,
        level: item.level,
        name: item.name.clone().unwrap_or_else(|| "FILLER".into()),
        offset: item.layout.filter(|_| !is_offset_untold).map(|l| l.offset),
        size: item.layout.filter(|_| !is_length_untold).map(|l| l.size),
        occurs: item.occurs.filter(|o| !o.unbounded).and(item.layout).map(|l| l.occurrences),
        moves: item.layout.is_some_and(|l| l.moves),
        assumed: item.layout.is_some_and(|l| l.assumed),
        clauses: p.clauses(id),
        definition: None,
        place: place(retained, item.name_node.as_ref().unwrap_or(&item.node)),
    }
}

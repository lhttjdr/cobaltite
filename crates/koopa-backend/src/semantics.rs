//! Maps the model of `koopa-semantics` onto that of `koopa_api`.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use koopa_api::{
    DefinitionInfo, Dialect as ApiDialect, LayoutRow, Message, NameUse, Place, ProgramLayout, Semantics, Severity, SqlPrecompiler,
};
use koopa_core::trees::Tree;
use koopa_semantics::{
    analyze, cics, hirdb, text_of, Certainty, Definition, Dialect, ItemId, Model, Options, Outcome, Procedure, Program, Section, Target,
};

use crate::convert::Retained;

pub fn model(retained: &Retained, dialect: ApiDialect) -> Model {
    let hirdb = retained.sql == SqlPrecompiler::HiRdb;
    let dialect = match dialect {
        ApiDialect::Ibm => Dialect::Ibm,
        ApiDialect::Mf => Dialect::MicroFocus,
        ApiDialect::Fujitsu => Dialect::Fujitsu,
        ApiDialect::Fujitsu64 => Dialect::Fujitsu64,
        ApiDialect::Hitachi => Dialect::Hitachi,
        ApiDialect::Hitachi64 => Dialect::Hitachi64,
    };
    retained.tree.as_ref().map(|t| analyze(t, Options { dialect, hirdb, ..Default::default() })).unwrap_or_default()
}

/// The problems found with names and data descriptions, and code which is
/// never executed. Errors first.
pub fn messages(retained: &Retained, model: &Model) -> Vec<Message> {
    let mut messages: Vec<Message> = model
        .programs
        .iter()
        .flat_map(|p| &p.issues)
        .map(|i| {
            let at = place(retained, &i.node);
            Message {
                severity: match i.certainty {
                    Certainty::Sure => Severity::Error,
                    Certainty::Unsure | Certainty::Remark => Severity::Warning,
                },
                text: i.text.clone(),
                line: at.line,
                column: at.column,
                start: at.start,
                end: at.end,
                token_text: None,
                resource: at.resource,
            }
        })
        .collect();
    messages.sort_by_key(|m| m.severity == Severity::Warning);
    messages
}

pub fn semantics(retained: &Retained, dialect: ApiDialect) -> Semantics {
    let started = Instant::now();
    let model = model(retained, dialect);

    let mut definitions = Vec::new();
    let mut numbers: HashMap<Target, usize> = HashMap::new();
    for (program, p) in model.programs.iter().enumerate() {
        for definition in all(p) {
            if let Some(node) = p.name_node(definition) {
                numbers.insert(Target { program, definition }, definitions.len());
                definitions.push(describe(retained, p, definition, node));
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

    let layouts = model
        .programs
        .iter()
        .map(|p| ProgramLayout {
            program: p.name.clone(),
            rows: p.outline().into_iter().map(|(id, depth)| layout_row(retained, p, id, depth)).collect(),
        })
        .collect();

    let messages = messages(retained, &model);
    Semantics { definitions, uses, layouts, messages, elapsed_ms: started.elapsed().as_millis() as u64 }
}

/// What is known about a name which is not declared, and who brings it.
fn provided(name: &str) -> String {
    let of = |who: &str, picture: &str| if picture.is_empty() { who.to_string() } else { format!("{who}: {picture}") };
    let cics = cics::description(name).map(|p| of("CICS", p));
    cics.or_else(|| hirdb::description(name).map(|p| of("HiRDB", p))).unwrap_or_default()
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
        resource: at
            .and_then(|p| p.resource_name().map(str::to_string))
            .or_else(|| Some(retained.resource.clone())),
    }
}

fn describe(retained: &Retained, p: &Program, definition: Definition, node: &Rc<Tree>) -> DefinitionInfo {
    let of = |name: &str, item: ItemId| format!("{} OF {}", name, p.qualified_name(item));
    let mut layout = None;
    let (kind, name, detail) = match definition {
        Definition::Item(i) => {
            let item = &p.items[i];
            layout = item.layout.map(|l| {
                let offset = if l.moves { format!("up to {}", l.offset) } else { l.offset.to_string() };
                format!("offset {}, length {}", offset, l.size)
            });
            let kind = match (item.parent, item.section) {
                (Some(_), _) if item.level == 66 => "renaming",
                (Some(_), _) if item.is_group() => "group item",
                (Some(_), _) => "data item",
                (None, Section::Linkage) => "linkage record",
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
    DefinitionInfo { kind: kind.to_string(), name, detail, layout, place: place(retained, node) }
}

fn layout_row(retained: &Retained, p: &Program, id: ItemId, depth: usize) -> LayoutRow {
    let item = &p.items[id];
    LayoutRow {
        depth,
        level: item.level,
        name: item.name.clone().unwrap_or_else(|| "FILLER".into()),
        offset: item.layout.map(|l| l.offset),
        size: item.layout.map(|l| l.size),
        occurs: item.occurs.and(item.layout).map(|l| l.occurrences),
        moves: item.layout.is_some_and(|l| l.moves),
        clauses: p.clauses(id),
        place: place(retained, item.name_node.as_ref().unwrap_or(&item.node)),
    }
}

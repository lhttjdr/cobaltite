//! Text output of the semantic model: record layouts and problems.

use std::path::Path;

use koopa_core::trees::Tree;
use koopa_semantics::{Certainty, DataItem, ItemId, Model, Program, text_of};

/// `file:line:column`, where the file may be a copybook.
fn place(source: &Path, node: &Tree) -> String {
    match node.start_position() {
        None => source.display().to_string(),
        Some(p) => {
            let file = p.resource_name().map(|r| r.to_string()).unwrap_or_else(|| source.display().to_string());
            format!("{}:{}:{}", file, p.linenumber, p.position_in_line)
        }
    }
}

/// One line per problem; gives the lines, and how many are certain.
pub fn problems(source: &Path, model: &Model) -> (Vec<String>, usize) {
    let mut lines = Vec::new();
    let mut certain = 0;
    for i in model.programs.iter().flat_map(|p| &p.issues) {
        let kind = match i.certainty {
            Certainty::Sure => {
                certain += 1;
                "problem"
            }
            Certainty::Unsure => "uncertain",
        };
        lines.push(format!("{}: {}: {}", place(source, &i.node), kind, i.text));
    }
    (lines, certain)
}

const HEADER: &str = "  offset  length  occurs  item";

/// The layout of all records of a program.
pub fn layout(p: &Program) -> String {
    let mut out = format!("PROGRAM {}\n{}\n", p.name, HEADER);
    for (id, item) in p.items.iter().enumerate() {
        if item.parent.is_none() {
            row(p, id, 0, &mut out);
            for (i, _) in p.items.iter().enumerate().filter(|(i, x)| x.level == 66 && p.record_of(*i) == id) {
                row(p, i, 1, &mut out);
            }
        }
    }
    out
}

fn row(p: &Program, id: ItemId, depth: usize, out: &mut String) {
    let item = &p.items[id];
    let (offset, length, occurs) = match item.layout {
        None => ("?".into(), "?".into(), String::new()),
        Some(l) => (
            format!("{}{}", l.offset, if l.moves { "~" } else { "" }),
            l.size.to_string(),
            if item.occurs.is_some() { l.occurrences.to_string() } else { String::new() },
        ),
    };
    let name = item.name.as_deref().unwrap_or("FILLER");
    let head = format!("{:>8}{:>8}{:>8}  {}{:02} {}", offset, length, occurs, "  ".repeat(depth), item.level, name);
    out.push_str(format!("{:<58} {}", head, notes(p, item)).trim_end());
    out.push('\n');
    for &c in &item.children {
        row(p, c, depth + 1, out);
    }
}

fn notes(p: &Program, item: &DataItem) -> String {
    let mut notes = Vec::new();
    let clauses = ["redefinesClause", "renamesClause", "pictureClause", "usageClause", "signClause", "synchronizedClause", "occursClause"];
    notes.extend(clauses.iter().filter_map(|c| item.node.child_named(c)).map(|c| text_of(&c)));
    if item.parent.is_none() {
        notes.extend(item.file.map(|f| format!("in file {}", p.files[f].name)));
    }
    notes.join(" ")
}

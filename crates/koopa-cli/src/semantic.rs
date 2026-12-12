//! Text output of the semantic model: record layouts and problems.

use std::path::Path;

use koopa_core::data::{DialectUse, Position};
use koopa_core::trees::Tree;
use koopa_semantics::{Certainty, Model, Program};

/// `file:line:column`, where the file may be a copybook.
fn place(source: &Path, node: &Tree) -> String {
    match node.start_position() {
        None => source.display().to_string(),
        Some(p) => position(source, &p),
    }
}

fn position(source: &Path, p: &Position) -> String {
    let file = p.resource_name().map(|r| r.to_string()).unwrap_or_else(|| source.display().to_string());
    format!("{}:{}:{}", file, p.linenumber, p.position_in_line)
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

/// A line for text the grammar does not know: where, in which node, and what.
pub fn unknown(source: &Path, what: &koopa_semantics::NotUnderstood) -> String {
    let at = match what.tokens.first().map(|t| t.start()) {
        None => source.display().to_string(),
        Some(p) => position(source, p),
    };
    format!("{}: {}: {}", at, what.within.name().unwrap_or_default(), what.text())
}

/// A line for syntax which not all dialects have: where, who has it, in which
/// rule of the grammar, and how it starts.
pub fn dialect_use(source: &Path, u: &DialectUse) -> String {
    let t = &u.first;
    format!("{}: {}: {}: {}", position(source, t.start()), u.mark, u.mark.rule, t.text())
}

const HEADER: &str = "  offset  length  occurs  item";

/// The layout of all records of a program.
pub fn layout(p: &Program) -> String {
    let mut out = format!("PROGRAM {}\n{}\n", p.name, HEADER);
    for (id, depth) in p.outline() {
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
        let head =
            format!("{:>8}{:>8}{:>8}  {}{:02} {}", offset, length, occurs, "  ".repeat(depth), item.level, name);
        out.push_str(format!("{:<58} {}", head, p.clauses(id)).trim_end());
        out.push('\n');
    }
    out
}

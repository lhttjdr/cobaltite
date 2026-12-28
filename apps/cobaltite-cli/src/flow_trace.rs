//! What a run read and wrote, next to the graph of its programs, for the tests which compare the two
//! (design/flow-trace.md): `cobaltite run` writes it to the file which `COBALTITE_FLOW_TRACE` names.
//!
//! The lines of the graph come first, as `analyze` has them for each source, and then one object with the record.

use std::collections::BTreeSet;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use cobaltite_interp::{Flow, Named};
use cobaltite_ir::{Datum, Position};
use serde_json::{json, Value};

use crate::run::Lowered;

pub fn file() -> Option<PathBuf> {
    std::env::var_os("COBALTITE_FLOW_TRACE").filter(|f| !f.is_empty()).map(PathBuf::from)
}

pub fn write(file: &Path, all: &Lowered, flow: &Flow) -> io::Result<()> {
    let mut out = BufWriter::new(std::fs::File::create(file)?);
    // For each program of the run, the ids of its items in the graph.
    let mut ids: Vec<Vec<String>> = Vec::new();
    let mut index_names: Vec<Vec<&str>> = Vec::new();
    // What the number of occurrences of a table depends on, by name.
    let mut counts: BTreeSet<String> = BTreeSet::new();
    for (source, model) in &all.models {
        let Some(first) = model.programs.first() else { continue };
        let root = source.parent().unwrap_or(Path::new(""));
        let unit = source.file_name().unwrap_or_default().to_string_lossy();
        let of = cobaltite_graph::Source { unit: &unit, root, file: source, parse_sql: &|_| None, shared_names: &[], storage_unknown: None };
        let lines = cobaltite_graph::unit(&first.node.root(), model, &of).lines;
        // The graph has the items of each program in their order.
        let mut items = lines.iter().filter(|l| l.contains("\"labels\":[\"DataItem\"]")).map(|l| {
            let line: Value = serde_json::from_str(l).expect("the graph is JSON");
            line["id"].as_str().expect("a vertex has an id").to_string()
        });
        for p in &model.programs {
            let on = p.items.iter().filter(|i| i.occurs.as_ref().is_some_and(|o| o.variable)).filter_map(|i| i.node.descendant(&["occursClause", "dependingOn", "qualifiedDataName"]));
            counts.extend(on.filter_map(|n| n.program_text().split_whitespace().next().map(str::to_uppercase)));
            let own: Vec<String> = items.by_ref().take(p.items.len()).collect();
            assert_eq!(own.len(), p.items.len(), "the graph has each item");
            // The run has none for the prototypes of Micro Focus.
            if !p.is_prototype() {
                ids.push(own);
                index_names.push(p.indexes.iter().map(|i| i.name.as_str()).collect());
            }
        }
        for line in &lines {
            writeln!(out, "{line}")?;
        }
    }
    let programs: Vec<Value> = all.programs.iter().enumerate().map(|(i, p)| json!({ "id": all.ids[i], "items": items(&p.data, &ids[i]), "index_names": index_names[i] })).collect();
    let sites: Vec<Value> = flow.sites.iter().map(|(program, p)| site(all, *program, p)).collect();
    let uses: Vec<Value> = flow.uses.iter().map(|u| json!({ "site": u.site, "of": named(&u.named, &ids), "writes": u.writes, "below": u.is_below })).collect();
    let reaches: Vec<Value> = flow.reaches.iter().map(|r| json!({ "writer": r.writer, "reader": r.reader, "of": named(&r.named, &ids), "later": r.is_later_call })).collect();
    writeln!(out, "{}", json!({ "type": "run", "programs": programs, "counts": counts, "sites": sites, "uses": uses, "reaches": reaches, "cut": flow.is_cut }))?;
    out.flush()
}

/// Where each item is, all of its occurrences.
fn items(data: &[Datum], ids: &[String]) -> Vec<Value> {
    let place = |d: &Datum| {
        let more: usize = d.tables.iter().map(|&(stride, most)| stride * (most.max(1) as usize - 1)).sum();
        json!({ "id": ids[d.item], "area": format!("{:?}", d.area), "from": d.address, "to": d.address + d.size + more })
    };
    data.iter().map(place).collect()
}

fn named(n: &Named, ids: &[Vec<String>]) -> Value {
    json!({ "program": n.program, "item": n.item.map(|i| &ids[n.program][i]), "name": n.name, "area": format!("{:?}", n.area), "from": n.at.start, "to": n.at.end })
}

/// As the positions of the graph are written.
fn site(all: &Lowered, program: usize, p: &Position) -> Value {
    let name = |p: &Position| Path::new(p.file.as_deref().unwrap_or_default()).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    let copies: Vec<String> = std::iter::successors(p.copied_at.as_deref(), |c| c.copied_at.as_deref()).map(|c| format!("{}:{}:{}", name(c), c.line, c.column)).collect();
    json!({ "program": all.ids[program], "file": name(p), "line": p.line, "column": p.column, "copy": copies })
}

//! Coverage of `cobaltite run --coverage[=<file>]`: what each program counted, written as JSON, added
//! to what the file has, as the agent of JaCoCo adds to its exec file with `append=true`.
//!
//! Positions and ids are those of the JSON output and the CFG/DFD export (docs/graph-export.md, "Ids",
//! "Positions" and "Control flow"): a position is `{file, line, column, copy}`, the file relative to
//! the current folder with `/`, `copy` the COPY statements which brought the text in, outermost
//! first; ids are `program:PROG`, `section:PROG/SEC`, `paragraph:PROG/SEC/PARA` (`PROG//PARA` in no
//! section), `statement:<paragraph>#<n>` from 1 in each paragraph; the cases of branches are those of
//! the edges of the export. The counts of a program are added only to those of the same source: the
//! same id, file and hash of its text after COPY and REPLACE; others are kept beside them.

use std::path::Path;

use cobaltite_ir::{Position, Probe, Program};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// The file of `--coverage` without a name.
pub const COVERAGE_FILE: &str = "cobaltite-coverage.json";

/// A position as the JSON output writes it.
pub fn position(p: &Position, file: &Path) -> Value {
    let mut copy = Vec::new();
    let mut at = p.copied_at.as_deref();
    while let Some(c) = at {
        copy.push(json!({ "file": file_of(c, file), "line": c.line, "column": c.column }));
        at = c.copied_at.as_deref();
    }
    copy.reverse();
    json!({ "file": file_of(p, file), "line": p.line, "column": p.column, "copy": copy })
}

/// The file of a position, relative to the current folder, with `/`; that of the source if the
/// position has none.
fn file_of(p: &Position, file: &Path) -> String {
    let f = match &p.file {
        Some(f) => crate::run::from_here(f),
        None => crate::run::from_here(&file.to_string_lossy()),
    };
    f.replace('\\', "/")
}

/// The id of a program: its name, after those of the programs which contain it.
fn program_id(programs: &[Program], i: usize) -> String {
    let p = &programs[i];
    let name = p.written_name.to_uppercase();
    match p.parent {
        Some(outer) => format!("{}/{name}", program_id(programs, outer)),
        None => name,
    }
}

/// The id of a procedure without its kind: `PROG/SEC`, `PROG/SEC/PARA` or `PROG//PARA`.
fn procedure_path(program: &str, p: &Program, i: usize) -> String {
    let name = p.procedures[i].to_uppercase();
    match p.procedure_sections.get(i) {
        Some((true, _)) => format!("{program}/{name}"),
        Some((false, Some(s))) => format!("{program}/{}/{name}", p.procedures[*s].to_uppercase()),
        _ => format!("{program}//{name}"),
    }
}

/// What a run of these programs counted: one entry for each, with its procedures, statements and
/// branches and how often each was reached. `files` is the source of each program, `texts` its text
/// after COPY and REPLACE, for its hash.
pub fn counted(programs: &[Program], files: &[std::path::PathBuf], texts: &[String], counts: &[Vec<u64>]) -> Value {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        let file = &files[i];
        let id = program_id(programs, i);
        let count = |probe: &Probe| p.probes.iter().position(|q| q == probe).and_then(|k| counts.get(i)?.get(k).copied()).unwrap_or(0);
        let procedures: Vec<Value> = (0..p.procedures.len())
            .map(|k| {
                let kind = if p.procedure_sections.get(k).is_some_and(|s| s.0) { "section" } else { "paragraph" };
                json!({ "id": format!("{kind}:{}", procedure_path(&id, p, k)), "position": position(&p.procedure_positions[k], file), "count": count(&Probe::Procedure(k)) })
            })
            .collect();
        // Statements are numbered from 1 in each paragraph, or section, in the order of the source.
        let mut numbers = std::collections::HashMap::new();
        let ids: Vec<String> = p
            .statements
            .iter()
            .map(|s| {
                let owner = s.procedure.map_or(id.clone(), |k| procedure_path(&id, p, k));
                let n = numbers.entry(owner.clone()).and_modify(|n| *n += 1).or_insert(1);
                format!("statement:{owner}#{n}")
            })
            .collect();
        let statements: Vec<Value> = p
            .statements
            .iter()
            .enumerate()
            .map(|(k, s)| json!({ "id": ids[k], "kind": s.kind, "position": position(&s.position, file), "count": count(&Probe::Statement(k)) }))
            .collect();
        let branches: Vec<Value> = p
            .probes
            .iter()
            .enumerate()
            .filter_map(|(k, probe)| match probe {
                Probe::Branch { statement, case, position: at } => {
                    let c = counts.get(i).and_then(|c| c.get(k)).copied().unwrap_or(0);
                    Some(json!({ "statement": ids[*statement], "case": case, "position": position(at, file), "count": c }))
                }
                _ => None,
            })
            .collect();
        let hash = format!("{:x}", Sha256::digest(texts[i].as_bytes()));
        out.push(json!({ "id": format!("program:{id}"), "file": file_of(&Position::default(), file), "hash": hash, "procedures": procedures, "statements": statements, "branches": branches }));
    }
    json!({ "format": "cobaltite-coverage", "version": 1, "programs": out })
}

/// Adds the counts of `new` to those of `old`, program by program: of a program with the same id,
/// file and hash, count by count, as they have the same statements and branches; another is added
/// beside it.
pub fn added(mut old: Value, new: Value) -> Value {
    let Some(all) = old.get_mut("programs").and_then(Value::as_array_mut) else { return new };
    for p in new["programs"].as_array().cloned().unwrap_or_default() {
        let same = |q: &Value| ["id", "file", "hash"].iter().all(|k| q[k] == p[k]);
        match all.iter_mut().find(|q| same(q)) {
            Some(q) => {
                for part in ["procedures", "statements", "branches"] {
                    if let (Some(to), Some(from)) = (q[part].as_array_mut(), p[part].as_array()) {
                        for (t, f) in to.iter_mut().zip(from) {
                            let n = t["count"].as_u64().unwrap_or(0) + f["count"].as_u64().unwrap_or(0);
                            t["count"] = json!(n);
                        }
                    }
                }
            }
            None => all.push(p),
        }
    }
    old
}

/// Adds what was counted to the file, which is made if it is not there.
pub fn write(path: &Path, counted: Value) -> std::io::Result<()> {
    let all = match std::fs::read_to_string(path) {
        Ok(text) => {
            let old: Value = serde_json::from_str(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{}: {e}", path.display())))?;
            added(old, counted)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => counted,
        Err(e) => return Err(e),
    };
    std::fs::write(path, serde_json::to_string_pretty(&all).expect("JSON") + "\n")
}

//! Coverage of `cobaltite run --coverage[=<file>]`: what each program counted, written as JSON, added
//! to what the file has, as the agent of JaCoCo adds to its exec file with `append=true`.
//!
//! Positions and ids are those of the JSON output and the CFG/DFD export (docs/ai/graph-export/README.md, "Ids",
//! "Positions" and "Control flow"): a position is `{file, line, column, copy}`, the file relative to
//! the current folder with `/`, `copy` the COPY statements which brought the text in, outermost
//! first; ids are `program:PROG` (the name of the export, `cobaltite_graph::program_ids`, so that the two
//! join), `section:PROG/SEC`, `paragraph:PROG/SEC/PARA` (`PROG//PARA` in no
//! section), `statement:<paragraph>#<n>` from 1 in each paragraph; the cases of branches are those of
//! the edges of the export. The counts of a program are added only to those of the same source: the
//! same id, file and hash of its text after COPY and REPLACE; others are kept beside them.

use crate::targets::{self, Made};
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

/// The programs of a project whose ids have `@<unit>`, as `analyze` gives them (docs/ai/graph-export/README.md,
/// "Names of programs"): for each file of the project, the ids of its programs in no other one which
/// another file of the project has too. Empty without a project.
#[derive(Default, Debug)]
pub struct SharedIds {
    /// The program files of the project, by their canonical paths, with their units.
    files: std::collections::BTreeMap<std::path::PathBuf, String>,
    by_unit: std::collections::BTreeMap<String, Vec<String>>,
}

impl SharedIds {
    /// Those of the project in `folder`: every program file of it is parsed for the names of its
    /// programs, as `analyze` does.
    pub fn of_project(folder: &Path, precompiler_options: &[String]) -> Result<SharedIds, String> {
        let (files, by_unit) = crate::analyze::project_shared_names(folder, precompiler_options)?;
        Ok(SharedIds { files, by_unit })
    }

    /// The unit of a source file, and the ids of its programs which have `@<unit>`
    /// ([`cobaltite_graph::program_ids_in`]). The file is found by its canonical path, as the
    /// command line may name it through `..`, a symbolic link or another case; a file which is no
    /// program file of the project is no unit of `analyze` either, and has no `@<unit>`.
    pub fn of_file(&self, file: &Path) -> (String, &[String]) {
        let Some(unit) = std::fs::canonicalize(file).ok().and_then(|p| self.files.get(&p)) else {
            return (String::new(), &[]);
        };
        let shared = self.by_unit.get(unit).map_or(&[][..], Vec::as_slice);
        (unit.clone(), shared)
    }
}

/// The ids of the procedures without their kind: `PROG/SEC`, `PROG/SEC/PARA` or `PROG//PARA`, with the names of the graph.
fn procedure_paths(program: &str, p: &Program) -> Vec<String> {
    let place = |i: usize| p.procedure_sections.get(i).copied().unwrap_or((false, None));
    let names = cobaltite_graph::procedure_names(p.procedures.iter().enumerate().map(|(i, name)| (name.to_uppercase(), place(i).0, place(i).1)));
    let path = |(i, name): (usize, &String)| match place(i) {
        (true, _) => format!("{program}/{name}"),
        (false, Some(s)) => format!("{program}/{}/{name}", names[s]),
        _ => format!("{program}//{name}"),
    };
    names.iter().enumerate().map(path).collect()
}

/// What a run of these programs counted: one entry for each, with its procedures, statements,
/// branches and decisions, and how often each was reached. `files` is the source of each program,
/// `texts` its text after COPY and REPLACE, for its hash.
pub fn counted(programs: &[Program], files: &[std::path::PathBuf], texts: &[String], program_ids: &[String], coverage: &cobaltite_interp::Coverage, session: Option<&str>) -> Value {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        let file = &files[i];
        let id = program_ids[i].clone();
        let paths = procedure_paths(&id, p);
        let counts = coverage.counts.get(i).map(Vec::as_slice).unwrap_or_default();
        let count = |probe: &Probe| p.probes.iter().position(|q| q == probe).and_then(|k| counts.get(k).copied()).unwrap_or(0);
        let procedures: Vec<Value> = (0..p.procedures.len())
            .map(|k| {
                let kind = if p.procedure_sections.get(k).is_some_and(|s| s.0) { "section" } else { "paragraph" };
                json!({ "id": format!("{kind}:{}", paths[k]), "position": position(&p.procedure_positions[k], file), "count": count(&Probe::Procedure(k)) })
            })
            .collect();
        // Statements are numbered from 1 in each paragraph, or section, in the order of the source.
        let mut numbers = std::collections::HashMap::new();
        let ids: Vec<String> = p
            .statements
            .iter()
            .map(|s| {
                let owner = s.procedure.map_or_else(|| format!("{id}//"), |k| paths[k].clone());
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
                    Some(json!({ "statement": ids[*statement], "case": case, "position": position(at, file), "count": counts.get(k).copied().unwrap_or(0) }))
                }
                _ => None,
            })
            .collect();
        let vectors = coverage.vectors.get(i);
        let decisions: Vec<Value> = p
            .decisions
            .iter()
            .enumerate()
            .map(|(k, d)| {
                let conditions: Vec<Value> = d.conditions.iter().map(|c| json!({ "position": position(&c.position, file), "within": c.within })).collect();
                let seen: Vec<Value> = vectors
                    .into_iter()
                    .flatten()
                    .filter(|((decision, _, _), _)| *decision == k)
                    .map(|((_, values, outcome), n)| json!({ "values": shown(values), "outcome": outcome, "count": n }))
                    .collect();
                json!({ "statement": ids[d.statement], "position": position(&d.position, file), "conditions": conditions, "vectors": seen })
            })
            .collect();
        let hash = format!("{:x}", Sha256::digest(texts[i].as_bytes()));
        out.push(json!({ "id": format!("program:{id}"), "file": file_of(&Position::default(), file), "hash": hash, "session": session, "procedures": procedures, "statements": statements, "branches": branches, "decisions": decisions }));
    }
    derived(json!({ "format": "cobaltite-coverage", "version": 1, "programs": out }))
}

/// A vector of what the simple conditions of a decision gave: `T`, `F`, or `-` for one which was not
/// evaluated.
fn shown(values: &[Option<bool>]) -> String {
    values.iter().map(|v| match v {
        Some(true) => 'T',
        Some(false) => 'F',
        None => '-',
    }).collect()
}

/// The counts of C2 and MC/DC of each simple condition of each decision, from its vectors: how often it
/// was true, false and not evaluated, and whether two vectors show that it alone changes the outcome
/// (`mcdc`): it is evaluated in both and differs, the outcome differs, and each other condition is the
/// same or not evaluated in one of them, as short-circuit evaluation leaves it (unique cause with
/// short circuit). A value of a condition-name has no `mcdc`, as that is of the condition-name.
pub fn derived(mut all: Value) -> Value {
    for p in all["programs"].as_array_mut().into_iter().flatten() {
        for d in p["decisions"].as_array_mut().into_iter().flatten() {
            let vectors: Vec<(Vec<u8>, bool, u64)> = d["vectors"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|v| (v["values"].as_str().unwrap_or_default().bytes().collect(), v["outcome"].as_bool().unwrap_or_default(), v["count"].as_u64().unwrap_or(0)))
                .collect();
            let tops: Vec<usize> = d["conditions"].as_array().into_iter().flatten().enumerate().filter(|(_, c)| c["within"].is_null()).map(|(i, _)| i).collect();
            for (i, c) in d["conditions"].as_array_mut().into_iter().flatten().enumerate() {
                let sum = |what: u8| vectors.iter().filter(|(v, _, _)| v.get(i) == Some(&what)).map(|(_, _, n)| n).sum::<u64>();
                c["true"] = json!(sum(b'T'));
                c["false"] = json!(sum(b'F'));
                c["not_evaluated"] = json!(sum(b'-'));
                if !c["within"].is_null() {
                    continue;
                }
                let shows = vectors.iter().any(|(a, oa, _)| {
                    vectors.iter().any(|(b, ob, _)| {
                        let (x, y) = (a.get(i).copied(), b.get(i).copied());
                        oa != ob
                            && matches!((x, y), (Some(b'T'), Some(b'F')) | (Some(b'F'), Some(b'T')))
                            && tops.iter().filter(|&&j| j != i).all(|&j| a.get(j) == b.get(j) || a.get(j) == Some(&b'-') || b.get(j) == Some(&b'-'))
                    })
                });
                c["mcdc"] = json!(shows);
            }
        }
    }
    all
}

/// Adds the counts of `new` to those of `old`, program by program: of a program with the same id,
/// file and hash, count by count, as they have the same statements, branches and decisions, and
/// vector by vector; another is added beside it. C2 and MC/DC are derived again.
pub fn added(mut old: Value, new: Value) -> Value {
    let Some(all) = old.get_mut("programs").and_then(Value::as_array_mut) else { return new };
    for p in new["programs"].as_array().cloned().unwrap_or_default() {
        let same = |q: &Value| ["id", "file", "hash", "session"].iter().all(|k| q[k] == p[k]);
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
                if let (Some(to), Some(from)) = (q["decisions"].as_array_mut(), p["decisions"].as_array()) {
                    for (t, f) in to.iter_mut().zip(from) {
                        for v in f["vectors"].as_array().into_iter().flatten() {
                            let vectors = t["vectors"].as_array_mut().expect("vectors");
                            match vectors.iter_mut().find(|w| w["values"] == v["values"] && w["outcome"] == v["outcome"]) {
                                Some(w) => w["count"] = json!(w["count"].as_u64().unwrap_or(0) + v["count"].as_u64().unwrap_or(0)),
                                None => vectors.push(v.clone()),
                            }
                        }
                    }
                }
            }
            None => all.push(p),
        }
    }
    derived(old)
}

/// Adds what was counted to the file, which is made if it is not there.
pub fn write(path: &Path, counted: Value, append: bool) -> std::io::Result<()> {
    let all = match std::fs::read(path) {
        Ok(text) if text.is_empty() => counted,
        // Also without append: only a file of coverage is written over.
        Ok(text) if !targets::is_coverage(&text) => {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "not a file of cobaltite coverage, so it was left as it is and the counts were not written"));
        }
        Ok(text) if append => added(serde_json::from_slice(&text)?, counted),
        Ok(_) => counted,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => counted,
        Err(e) => return Err(e),
    };
    std::fs::write(path, serde_json::to_string_pretty(&all).expect("JSON") + "\n")
}

/// The agent of coverage, as `COBALTITE_COVERAGE` sets it: `destfile=<file>,append=<true|false>,sessionid=<name>`,
/// as `-javaagent:jacocoagent.jar=` takes them. Without `=`, the variable is the file. `%p` in the file is
/// the process id and `%t` the time in milliseconds, for one file for each process.
#[derive(Clone, Debug, PartialEq)]
pub struct Agent {
    pub destfile: String,
    pub append: bool,
    pub session: Option<String>,
    /// "tcpserver": the counts may be dumped over TCP while the program runs, as JaCoCo has it.
    pub output: Option<String>,
    /// Where that server listens: 127.0.0.1:6300, the port of JaCoCo, if not given.
    pub address: String,
}

impl Agent {
    /// From `COBALTITE_COVERAGE`, if set.
    pub fn from_env() -> Option<Agent> {
        std::env::var("COBALTITE_COVERAGE").ok().filter(|v| !v.trim().is_empty()).map(|v| Agent::parse(&v))
    }

    pub fn parse(options: &str) -> Agent {
        let mut agent = Agent { destfile: COVERAGE_FILE.into(), append: true, session: None, output: None, address: "127.0.0.1:6300".into() };
        if !options.contains('=') {
            agent.destfile = options.trim().to_string();
            return agent;
        }
        for pair in options.split(',') {
            let pair = pair.trim();
            let Some((key, value)) = pair.split_once('=') else { continue };
            match key.trim() {
                "destfile" if !value.trim().is_empty() => agent.destfile = value.trim().to_string(),
                "append" => agent.append = value.trim().eq_ignore_ascii_case("true"),
                "sessionid" if !value.trim().is_empty() => agent.session = Some(value.trim().to_string()),
                "output" => agent.output = Some(value.trim().to_string()),
                "address" if !value.trim().is_empty() => agent.address = value.trim().to_string(),
                _ => {}
            }
        }
        agent
    }

    /// The file, with `%p` and `%t` filled in.
    pub fn path(&self) -> std::path::PathBuf {
        let millis = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        self.destfile.replace("%p", &std::process::id().to_string()).replace("%t", &millis.to_string()).into()
    }
}

/// Merges coverage files: those of the same program, id, file, hash and session are added up, others
/// are kept as they are.
pub fn merge(files: &[std::path::PathBuf]) -> std::io::Result<Value> {
    let mut all: Option<Value> = None;
    for f in files {
        let text = std::fs::read_to_string(f)?;
        let v: Value = serde_json::from_str(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{}: {e}", f.display())))?;
        if v.get("format").and_then(Value::as_str) != Some("cobaltite-coverage") {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{}: not a file of cobaltite coverage", f.display())));
        }
        all = Some(match all {
            None => v,
            Some(a) => added(a, v),
        });
    }
    Ok(all.unwrap_or_else(|| json!({ "format": "cobaltite-coverage", "version": 1, "programs": [] })))
}

/// Writes the merged counts of `files` to `out`.
pub fn cmd_merge(args: &[String]) -> std::process::ExitCode {
    let mut out: Option<std::path::PathBuf> = None;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" if i + 1 < args.len() => {
                out = Some(args[i + 1].clone().into());
                i += 2;
            }
            a if a.starts_with('-') => {
                eprintln!("cobaltite coverage merge: unknown option {a}");
                return std::process::ExitCode::from(2);
            }
            a => {
                files.push(std::path::PathBuf::from(a));
                i += 1;
            }
        }
    }
    if files.is_empty() {
        eprintln!("cobaltite coverage merge: give coverage files to merge");
        return std::process::ExitCode::from(2);
    }
    if let Some(Err(e)) = out.as_ref().map(|to| targets::checked(&[(to.clone(), Made::Coverage)], &[])) {
        eprintln!("cobaltite coverage merge: {e}");
        return std::process::ExitCode::from(2);
    }
    let merged = match merge(&files) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("cobaltite coverage merge: {e}");
            return std::process::ExitCode::from(3);
        }
    };
    match out {
        Some(path) => {
            if let Err(e) = std::fs::write(&path, serde_json::to_string_pretty(&merged).expect("JSON") + "\n") {
                eprintln!("{}: {e}", path.display());
                return std::process::ExitCode::from(3);
            }
        }
        None => println!("{}", serde_json::to_string_pretty(&merged).expect("JSON")),
    }
    std::process::ExitCode::SUCCESS
}

/// For `cobaltite compile --coverage`: for each program, its JSON record, as [`counted`] writes it,
/// with `"@COUNT:<probe>@"` in place of each count; see `cobaltite-native::coverage`.
pub fn templates(programs: &[Program], files: &[std::path::PathBuf], texts: &[String], program_ids: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        let file = &files[i];
        let id = program_ids[i].clone();
        let paths = procedure_paths(&id, p);
        let marker = |probe: &Probe| -> String {
            let k = p.probes.iter().position(|q| q == probe).unwrap_or(0);
            format!("@COUNT:{k}@")
        };
        let procedures: Vec<Value> = (0..p.procedures.len())
            .map(|k| {
                let kind = if p.procedure_sections.get(k).is_some_and(|s| s.0) { "section" } else { "paragraph" };
                json!({ "id": format!("{kind}:{}", paths[k]), "position": position(&p.procedure_positions[k], file), "count": marker(&Probe::Procedure(k)) })
            })
            .collect();
        let mut numbers = std::collections::HashMap::new();
        let ids: Vec<String> = p
            .statements
            .iter()
            .map(|s| {
                let owner = s.procedure.map_or_else(|| format!("{id}//"), |k| paths[k].clone());
                let n = numbers.entry(owner.clone()).and_modify(|n| *n += 1).or_insert(1);
                format!("statement:{owner}#{n}")
            })
            .collect();
        let statements: Vec<Value> = p
            .statements
            .iter()
            .enumerate()
            .map(|(k, s)| json!({ "id": ids[k], "kind": s.kind, "position": position(&s.position, file), "count": marker(&Probe::Statement(k)) }))
            .collect();
        let branches: Vec<Value> = p
            .probes
            .iter()
            .enumerate()
            .filter_map(|(k, probe)| match probe {
                Probe::Branch { statement, case, position: at } => {
                    Some(json!({ "statement": ids[*statement], "case": case, "position": position(at, file), "count": format!("@COUNT:{k}@") }))
                }
                _ => None,
            })
            .collect();
        let hash = format!("{:x}", Sha256::digest(texts[i].as_bytes()));
        let decisions: Vec<Value> = p
            .decisions
            .iter()
            .map(|d| {
                let conditions: Vec<Value> = d.conditions.iter().map(|c| json!({ "position": position(&c.position, file), "within": c.within })).collect();
                json!({ "statement": ids[d.statement], "position": position(&d.position, file), "conditions": conditions, "vectors": [] })
            })
            .collect();
        let record = json!({ "id": format!("program:{id}"), "file": file_of(&Position::default(), file), "hash": hash, "session": null, "procedures": procedures, "statements": statements, "branches": branches, "decisions": decisions });
        out.push(serde_json::to_string(&record).expect("JSON"));
    }
    out
}

/// `cobaltite coverage dump [--reset] [--address <host:port>] [-o <file>]`: asks a program which runs with
/// `COBALTITE_COVERAGE=...,output=tcpserver` for its counts, over a local socket, as `jacococli dump`
/// does, and writes them to the file (`cobaltite-coverage-dump.json` if not given); with `--reset` the
/// program goes on counting from 0, so that each step of a test is measured alone.
pub fn cmd_dump(args: &[String]) -> std::process::ExitCode {
    let mut reset = false;
    let mut address = "127.0.0.1:6300".to_string();
    let mut out = std::path::PathBuf::from("cobaltite-coverage-dump.json");
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--reset" => {
                reset = true;
                i += 1;
            }
            "--address" | "-a" if i + 1 < args.len() => {
                address = args[i + 1].clone();
                i += 2;
            }
            "-o" | "--output" if i + 1 < args.len() => {
                out = std::path::PathBuf::from(&args[i + 1]);
                i += 2;
            }
            a => {
                eprintln!("cobaltite coverage dump: unknown option {a}");
                return std::process::ExitCode::from(2);
            }
        }
    }
    use std::io::{Read, Write};
    let fail = |text: String| {
        eprintln!("cobaltite coverage dump: {text}");
        std::process::ExitCode::from(3)
    };
    // Before the program is asked, which --reset makes forget its counts.
    if let Err(e) = targets::checked(&[(out.clone(), Made::Coverage)], &[]) {
        return fail(e);
    }
    let Ok(mut stream) = std::net::TcpStream::connect(&address) else {
        return fail(format!("cannot connect to {address}: is a program running with output=tcpserver there?"));
    };
    // A listener which is not the server never answers: the client does not wait for ever.
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(60)));
    let command = if reset { "dump-reset\n" } else { "dump\n" };
    if let Err(e) = stream.write_all(command.as_bytes()).and_then(|()| stream.flush()) {
        return fail(format!("{address}: {e}"));
    }
    let mut length = [0u8; 8];
    if let Err(e) = stream.read_exact(&mut length) {
        return fail(format!("{address}: {e}"));
    }
    let length = u64::from_be_bytes(length);
    if length > 1 << 30 {
        return fail(format!("{address}: answer of {length} bytes"));
    }
    let mut payload = vec![0u8; length as usize];
    if let Err(e) = stream.read_exact(&mut payload) {
        return fail(format!("{address}: {e}"));
    }
    if let Err(e) = std::fs::write(&out, &payload) {
        return fail(format!("{}: {e}", out.display()));
    }
    let programs = serde_json::from_slice::<Value>(&payload).ok().and_then(|v| v["programs"].as_array().map(Vec::len)).unwrap_or(0);
    eprintln!("{programs} program(s) written to {}", out.display());
    std::process::ExitCode::SUCCESS
}

/// Serves the counts over TCP for `output=tcpserver`, as the JaCoCo agent does: a client sends a line,
/// `dump` or `dump-reset`, and gets the JSON document of the counts with its length in 8 bytes before
/// it. `on_command` gives the bytes; `stop` ends the loop after the program. The listener is that of
/// [`listen`], bound before the program starts.
pub fn serve_tcp(listener: std::net::TcpListener, stop: &std::sync::atomic::AtomicBool, mut on_command: impl FnMut(&str) -> Vec<u8>) {
    use std::io::{Read, Write};
    let _ = listener.set_nonblocking(true);
    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let mut cmd = Vec::new();
                let mut buf = [0u8; 64];
                while cmd.len() < 64 {
                    match stream.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            cmd.extend_from_slice(&buf[..n]);
                            if cmd.contains(&b'\n') {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                let command = String::from_utf8_lossy(&cmd).trim().to_string();
                let payload = on_command(&command);
                let _ = stream.write_all(&(payload.len() as u64).to_be_bytes()).and_then(|()| stream.write_all(&payload));
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(std::time::Duration::from_millis(10)),
            Err(_) => break,
        }
    }
}

/// Listens on the address of `output=tcpserver`. What does not listen is told, naming the address,
/// so that the run does not go on without the server which was asked for.
pub fn listen(address: &str) -> Result<std::net::TcpListener, String> {
    std::net::TcpListener::bind(address).map_err(|e| format!("COBALTITE_COVERAGE: output=tcpserver cannot listen on {address}: {e}"))
}

/// For the TCP server of `output=tcpserver`: what a thread may hold of the programs, without the IR
/// (which is not for other threads): for each program, its JSON record with `"@COUNT:<probe>@"` and its
/// decisions, to fill with the counts while the program runs.
#[derive(Clone, Debug)]
pub struct ProgramDump {
    template: String,
    decisions: Vec<(String, Value, Vec<(Value, Option<usize>)>)>,
}

/// The [`ProgramDump`]s of the programs, as [`templates`] and the decisions of [`counted`].
pub fn dumpable(programs: &[Program], files: &[std::path::PathBuf], texts: &[String], program_ids: &[String]) -> Vec<ProgramDump> {
    let templates = templates(programs, files, texts, program_ids);
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        let file = &files[i];
        let id = program_ids[i].clone();
        let paths = procedure_paths(&id, p);
        let mut numbers = std::collections::HashMap::new();
        let ids: Vec<String> = p
            .statements
            .iter()
            .map(|s| {
                let owner = s.procedure.map_or_else(|| format!("{id}//"), |k| paths[k].clone());
                let n = numbers.entry(owner.clone()).and_modify(|n| *n += 1).or_insert(1);
                format!("statement:{owner}#{n}")
            })
            .collect();
        let decisions = p
            .decisions
            .iter()
            .map(|d| {
                let conditions = d.conditions.iter().map(|c| (position(&c.position, file), c.within)).collect();
                (ids[d.statement].clone(), position(&d.position, file), conditions)
            })
            .collect();
        out.push(ProgramDump { template: templates[i].clone(), decisions });
    }
    out
}

/// The document of the counts, as [`counted`] makes it, from what [`dumpable`] kept and the counts and
/// vectors of the coverage being shared.
pub fn dumped(programs: &[ProgramDump], coverage: &cobaltite_interp::Coverage, session: Option<&str>) -> Value {
    let mut out = Vec::new();
    for (i, pd) in programs.iter().enumerate() {
        let Ok(mut record) = serde_json::from_str::<Value>(&pd.template) else { continue };
        let counts = coverage.counts.get(i).map(Vec::as_slice).unwrap_or_default();
        record["session"] = json!(session);
        for part in ["procedures", "statements", "branches"] {
            for e in record[part].as_array_mut().into_iter().flatten() {
                if let Some(marker) = e["count"].as_str() {
                    if let Some(probe) = marker.strip_prefix("@COUNT:").and_then(|r| r.strip_suffix('@')).and_then(|p| p.parse::<usize>().ok()) {
                        e["count"] = json!(counts.get(probe).copied().unwrap_or(0));
                    }
                }
            }
        }
        let vectors = coverage.vectors.get(i);
        let decisions: Vec<Value> = pd
            .decisions
            .iter()
            .enumerate()
            .map(|(k, (statement, at, conditions))| {
                let cs: Vec<Value> = conditions.iter().map(|(pos, within)| json!({ "position": pos, "within": within })).collect();
                let seen: Vec<Value> = vectors
                    .into_iter()
                    .flatten()
                    .filter(|((decision, _, _), _)| *decision == k)
                    .map(|((_, values, outcome), n)| json!({ "values": shown(values), "outcome": outcome, "count": n }))
                    .collect();
                json!({ "statement": statement, "position": at, "conditions": cs, "vectors": seen })
            })
            .collect();
        record["decisions"] = json!(decisions);
        out.push(record);
    }
    derived(json!({ "format": "cobaltite-coverage", "version": 1, "programs": out }))
}

//! Coverage of compiled programs: `cobaltite compile --coverage` puts the counts of `Operation::Count`
//! into the code, which calls [`cbl_count`](crate::cbl_count); at the end of the run, if
//! `COBALTITE_COVERAGE` is set, the runtime writes them in the same JSON file as `cobaltite run
//! --coverage`, and adds them to it, as docs/execution/coverage.md tells.
//!
//! The `Meta` of the program has, for each program, its record with the marker `"@COUNT:<probe>@"` for
//! each count; the counts are put in where the markers are.

use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::{Ctx, Meta};

/// What `COBALTITE_COVERAGE` sets, as in `cobaltite-cli`: `destfile=<file>,append=<true|false>,sessionid=<name>`.
#[derive(Clone, Debug)]
struct Agent {
    destfile: String,
    append: bool,
    session: Option<String>,
}

impl Agent {
    fn from_env() -> Option<Agent> {
        let options = std::env::var("COBALTITE_COVERAGE").ok().filter(|v| !v.trim().is_empty())?;
        let mut agent = Agent { destfile: "cobaltite-coverage.json".into(), append: true, session: None };
        if !options.contains('=') {
            agent.destfile = options.trim().to_string();
            return Some(agent);
        }
        for pair in options.split(',') {
            let pair = pair.trim();
            let Some((key, value)) = pair.split_once('=') else { continue };
            match key.trim() {
                "destfile" if !value.trim().is_empty() => agent.destfile = value.trim().to_string(),
                "append" => agent.append = value.trim().eq_ignore_ascii_case("true"),
                "sessionid" if !value.trim().is_empty() => agent.session = Some(value.trim().to_string()),
                _ => {}
            }
        }
        Some(agent)
    }

    fn path(&self) -> PathBuf {
        let millis = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        self.destfile.replace("%p", &std::process::id().to_string()).replace("%t", &millis.to_string()).into()
    }
}

/// One more for probe `probe` of `program`.
pub(crate) fn count(counts: &mut Vec<Vec<u64>>, program: usize, probe: usize) {
    if counts.len() <= program {
        counts.resize_with(program + 1, Vec::new);
    }
    if counts[program].len() <= probe {
        counts[program].resize(probe + 1, 0);
    }
    counts[program][probe] += 1;
}

/// Coverage (C2, MC/DC): the outcome of a decision with what its simple conditions gave.
pub(crate) fn decide(ctx: &mut Ctx, program: usize, decision: usize, holds: bool) {
    let observed = std::mem::take(&mut ctx.observed);
    let size = ctx.meta.coverage_decisions.get(program).and_then(|d| d.get(decision)).copied().unwrap_or(0) as usize;
    let mut vector = vec![None; size];
    for (d, i, gave) in observed {
        if d as usize == decision && (i as usize) < size {
            vector[i as usize] = Some(gave);
        }
    }
    if ctx.vectors.len() <= program {
        ctx.vectors.resize_with(program + 1, Default::default);
    }
    *ctx.vectors[program].entry((decision, vector, holds)).or_insert(0) += 1;
}

/// A vector of what the simple conditions of a decision gave: `T`, `F`, or `-` for one which was not
/// evaluated.
fn shown(values: &[Option<bool>]) -> String {
    values.iter().map(|v| match v { Some(true) => 'T', Some(false) => 'F', None => '-' }).collect()
}

/// The counts of C2 and MC/DC of each simple condition of each decision, from its vectors, as
/// `derived` of `cobaltite-cli`.
fn derived(mut all: Value) -> Value {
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

/// Puts the counts where the markers of a record are, the vectors of its decisions, and the session in it.
fn fill(program: &mut Value, counts: &[u64], vectors: Option<&std::collections::BTreeMap<(usize, Vec<Option<bool>>, bool), u64>>, session: Option<&str>) {
    program["session"] = json!(session);
    for part in ["procedures", "statements", "branches"] {
        for e in program[part].as_array_mut().into_iter().flatten() {
            let Some(marker) = e["count"].as_str() else { continue };
            let Some(probe) = marker.strip_prefix("@COUNT:").and_then(|r| r.strip_suffix('@')).and_then(|p| p.parse::<usize>().ok()) else {
                continue;
            };
            e["count"] = json!(counts.get(probe).copied().unwrap_or(0));
        }
    }
    for (k, d) in program["decisions"].as_array_mut().into_iter().flatten().enumerate() {
        let seen: Vec<Value> = vectors
            .into_iter()
            .flatten()
            .filter(|((decision, _, _), _)| *decision == k)
            .map(|((_, values, outcome), n)| json!({ "values": shown(values), "outcome": outcome, "count": n }))
            .collect();
        d["vectors"] = json!(seen);
    }
}

/// Whether two records are of the same program, with statements numbered alike: an older version gave some of them other ids.
fn is_same(q: &Value, p: &Value) -> bool {
    let ids: std::collections::HashMap<String, &Value> = q["statements"].as_array().into_iter().flatten().map(|s| (s["position"].to_string(), &s["id"])).collect();
    ["id", "file", "hash", "session"].iter().all(|k| q[k] == p[k])
        && p["statements"].as_array().into_iter().flatten().all(|s| ids.get(&s["position"].to_string()).is_none_or(|id| **id == s["id"]))
}

/// Joins the entries of `from` to those of `to`, each to the one of the same id or statement, case and position: what `coverage jacoco` does not
/// know is not in its list. One which is not in `to` is put at its end.
fn joined(to: &mut Value, from: &Value, join: impl Fn(&mut Value, &Value)) {
    // With which of these it is, where a list has several.
    let keys = |all: &[Value]| -> Vec<(String, usize)> {
        let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut key = |e: &Value| {
            let key = format!("{} {} {} {}", e["id"], e["statement"], e["case"], e["position"]);
            let n = seen.entry(key.clone()).or_default();
            *n += 1;
            (key, *n)
        };
        all.iter().map(&mut key).collect()
    };
    let (Some(to), Some(from)) = (to.as_array_mut(), from.as_array()) else { return };
    let at: std::collections::HashMap<(String, usize), usize> = keys(to).into_iter().enumerate().map(|(i, k)| (k, i)).collect();
    for (f, key) in from.iter().zip(keys(from)) {
        match at.get(&key) {
            Some(&i) => join(&mut to[i], f),
            None => to.push(f.clone()),
        }
    }
}

/// Adds `new` to `old`, program by program: of the same id, file, hash and session, count by count and
/// vector by vector; another is added beside it, as `added` of `cobaltite-cli`.
fn added(mut old: Value, new: Value) -> Value {
    let Some(all) = old.get_mut("programs").and_then(Value::as_array_mut) else { return derived(new) };
    for p in new["programs"].as_array().cloned().unwrap_or_default() {
        match all.iter_mut().find(|q| is_same(q, &p)) {
            Some(q) => {
                for part in ["procedures", "statements", "branches"] {
                    joined(&mut q[part], &p[part], |t, f| t["count"] = json!(t["count"].as_u64().unwrap_or(0) + f["count"].as_u64().unwrap_or(0)));
                }
                joined(&mut q["decisions"], &p["decisions"], |t, f| {
                    for v in f["vectors"].as_array().into_iter().flatten() {
                        let vectors = t["vectors"].as_array_mut().expect("vectors");
                        match vectors.iter_mut().find(|w| w["values"] == v["values"] && w["outcome"] == v["outcome"]) {
                            Some(w) => w["count"] = json!(w["count"].as_u64().unwrap_or(0) + v["count"].as_u64().unwrap_or(0)),
                            None => vectors.push(v.clone()),
                        }
                    }
                });
            }
            None => all.push(p),
        }
    }
    derived(old)
}

/// Writes the counts of the run to the file of `COBALTITE_COVERAGE`, if it is set. Does nothing
/// when the program was compiled without `--coverage`.
pub(crate) fn write(meta: &Meta, counts: &[Vec<u64>], vectors: &[std::collections::BTreeMap<(usize, Vec<Option<bool>>, bool), u64>]) {
    if meta.coverage.is_empty() {
        return;
    }
    let Some(agent) = Agent::from_env() else { return };
    let mut programs = Vec::new();
    for (i, template) in meta.coverage.iter().enumerate() {
        let Ok(mut p) = serde_json::from_str::<Value>(template) else { continue };
        fill(&mut p, counts.get(i).map(Vec::as_slice).unwrap_or_default(), vectors.get(i), agent.session.as_deref());
        programs.push(p);
    }
    let new = derived(json!({ "format": "cobaltite-coverage", "version": 1, "programs": programs }));
    let path = agent.path();
    // As `run` does (coverage.rs of cobaltite-cli): only a file of coverage, or an empty one, is written over.
    let all = match std::fs::read(&path) {
        Ok(text) if text.is_empty() => new,
        Ok(text) => match serde_json::from_slice::<Value>(&text) {
            Ok(old) if old.get("format").and_then(Value::as_str) == Some("cobaltite-coverage") => if agent.append { added(old, new) } else { new },
            _ => return eprintln!("{}: not a file of cobaltite coverage, so it was left as it is and the counts were not written", path.display()),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => new,
        Err(e) => return eprintln!("{}: {e}", path.display()),
    };
    if let Err(e) = std::fs::write(&path, serde_json::to_string_pretty(&all).expect("JSON") + "\n") {
        eprintln!("{}: {e}", path.display());
    }
}

/// The programs all call this, so each has its own numbers; one file at a time is written.
static WRITING: Mutex<()> = Mutex::new(());

/// At the end of the run: writes what was counted.
pub(crate) fn at_exit(ctx: &Ctx) {
    let _guard = WRITING.lock();
    write(&ctx.meta, &ctx.counts, &ctx.vectors);
}

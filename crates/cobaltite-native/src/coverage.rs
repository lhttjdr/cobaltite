//! Coverage of compiled programs: `cobaltite compile --coverage` puts the counts of `Operation::Count`
//! into the code, which calls [`cbl_count`](crate::cbl_count); at the end of the run, if
//! `COBALTITE_COVERAGE` is set, the runtime writes them in the same JSON file as `cobaltite run
//! --coverage`, and adds them to it, as docs/coverage.md tells.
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

/// Puts the counts where the markers of a record are, and the session in it.
fn fill(program: &mut Value, counts: &[u64], session: Option<&str>) {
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
}

/// Adds `new` to `old`, program by program: of the same id, file, hash and session, count by count;
/// another is added beside it, as `added` of `cobaltite-cli`.
fn added(mut old: Value, new: Value) -> Value {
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
            }
            None => all.push(p),
        }
    }
    old
}

/// Writes the counts of the run to the file of `COBALTITE_COVERAGE`, if it is set. Does nothing
/// when the program was compiled without `--coverage`.
pub(crate) fn write(meta: &Meta, counts: &[Vec<u64>]) {
    if meta.coverage.is_empty() {
        return;
    }
    let Some(agent) = Agent::from_env() else { return };
    let mut programs = Vec::new();
    for (i, template) in meta.coverage.iter().enumerate() {
        let Ok(mut p) = serde_json::from_str::<Value>(template) else { continue };
        fill(&mut p, counts.get(i).map(Vec::as_slice).unwrap_or_default(), agent.session.as_deref());
        programs.push(p);
    }
    let new = json!({ "format": "cobaltite-coverage", "version": 1, "programs": programs });
    let path = agent.path();
    let all = match std::fs::read_to_string(&path) {
        Ok(text) if agent.append => match serde_json::from_str::<Value>(&text) {
            Ok(old) if old.get("format").and_then(Value::as_str) == Some("cobaltite-coverage") => added(old, new),
            _ => new,
        },
        _ => new,
    };
    let _ = std::fs::write(&path, serde_json::to_string_pretty(&all).expect("JSON") + "\n");
}

/// The programs all call this, so each has its own numbers; one file at a time is written.
static WRITING: Mutex<()> = Mutex::new(());

/// At the end of the run: writes what was counted.
pub(crate) fn at_exit(ctx: &Ctx) {
    let _guard = WRITING.lock();
    write(&ctx.meta, &ctx.counts);
}


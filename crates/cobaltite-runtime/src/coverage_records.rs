//! Joining the records of a coverage file (docs/execution/coverage.md, "The file"): one rule for everything which adds its counts to a file,
//! `cobaltite run`, `test` and `coverage`, and compiled programs (design/copied-text.md, Steps).

use std::collections::HashMap;

use serde_json::{json, Value};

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

/// Whether two records are of the same program, with statements numbered alike and text copied in by the same statements: an older version gave
/// some statements other ids, and told no `copy`, or another one, for text of EXEC SQL INCLUDE, `-INC` and `++INCLUDE`.
fn is_same(q: &Value, p: &Value) -> bool {
    let ids: HashMap<String, &Value> = q["statements"].as_array().into_iter().flatten().map(|s| (s["position"].to_string(), &s["id"])).collect();
    ["id", "file", "hash", "session"].iter().all(|k| q[k] == p[k])
        && p["statements"].as_array().into_iter().flatten().all(|s| ids.get(&s["position"].to_string()).is_none_or(|id| **id == s["id"]))
        && is_copied_alike(q, p)
}

/// Whether each place which both records have was copied in by the same statements in both. One record can lack entries, as that of `coverage
/// jacoco`: then what it has of a place is among what the other has there. A place which only one of them has says nothing.
fn is_copied_alike(q: &Value, p: &Value) -> bool {
    let (q, p) = (copies_by_place(q), copies_by_place(p));
    q.iter().all(|(place, of_q)| p.get(place).is_none_or(|of_p| is_among(of_q, of_p) || is_among(of_p, of_q)))
}

/// Whether each value of `some` is in `all`, as often as it is in `some`.
fn is_among(some: &[String], all: &[String]) -> bool {
    let times = |of: &[String], value: &String| of.iter().filter(|v| *v == value).count();
    some.iter().all(|v| times(some, v) <= times(all, v))
}

/// The `copy` of each entry of the lists of a record, and of each condition of its decisions, by its place: all else that tells which it is.
fn copies_by_place(record: &Value) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    let mut put = |of: String, position: &Value| {
        let place = format!("{of} {} {} {}", position["file"], position["line"], position["column"]);
        out.entry(place).or_default().push(position["copy"].to_string());
    };
    for list in ["procedures", "statements", "branches", "decisions"] {
        for e in record[list].as_array().into_iter().flatten() {
            let of = format!("{list} {} {} {}", e["id"], e["statement"], e["case"]);
            put(of.clone(), &e["position"]);
            for (n, c) in e["conditions"].as_array().into_iter().flatten().enumerate() {
                put(format!("{of} {} {} {} condition {n}", e["position"]["file"], e["position"]["line"], e["position"]["column"]), &c["position"]);
            }
        }
    }
    out
}

/// Joins the entries of `from` to those of `to`, each to the one of the same id or statement, case and position: what `coverage jacoco` does not
/// know is not in its list. One which is not in `to` is put at its end.
fn joined(to: &mut Value, from: &Value, join: impl Fn(&mut Value, &Value)) {
    // With which of these it is, where a list has several.
    let keys = |all: &[Value]| -> Vec<(String, usize)> {
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut key = |e: &Value| {
            let key = format!("{} {} {} {}", e["id"], e["statement"], e["case"], e["position"]);
            let n = seen.entry(key.clone()).or_default();
            *n += 1;
            (key, *n)
        };
        all.iter().map(&mut key).collect()
    };
    let (Some(to), Some(from)) = (to.as_array_mut(), from.as_array()) else { return };
    let at: HashMap<(String, usize), usize> = keys(to).into_iter().enumerate().map(|(i, k)| (k, i)).collect();
    for (f, key) in from.iter().zip(keys(from)) {
        match at.get(&key) {
            Some(&i) => join(&mut to[i], f),
            None => to.push(f.clone()),
        }
    }
}

/// Adds the counts of `new` to those of `old`, program by program: of a program with the same id,
/// file, hash and session, whose text was copied in by the same statements, count by count and
/// vector by vector; another is added beside it. C2 and MC/DC are derived again.
pub fn added(mut old: Value, new: Value) -> Value {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A record whose list `list` has an entry at line 1 of a copied file for each of these lines of the statements which copied it in.
    fn record(list: &str, copied_at: &[u32]) -> Value {
        let entry = |line: &u32| {
            let position = json!({ "file": "M.cpy", "line": 1, "column": 8, "copy": [{ "file": "P.cbl", "line": line, "column": 12 }] });
            json!({ "statement": "statement:P//MAIN#1", "position": position, "count": 1, "conditions": [], "vectors": [] })
        };
        let mut record = json!({ "id": "program:P", "file": "P.cbl", "hash": "0", "session": null, "procedures": [], "statements": [], "branches": [], "decisions": [] });
        record[list] = copied_at.iter().map(entry).collect();
        record
    }

    /// CPT-040 (docs/execution/coverage.md, "The file"): one place which was copied in several times. A record which lacks some of its texts is of the same program,
    /// whichever comes first; one which tells other statements for them, or one of them more often, is not. So for each list, a decision without a branch too.
    #[test]
    fn records_of_the_same_statements_are_joined() {
        for list in ["procedures", "branches", "decisions"] {
            for (old, new, are_joined) in [
                (&[7, 8][..], &[7, 8][..], true),
                (&[8], &[7, 8], true),
                (&[7, 8], &[8], true),
                (&[7, 7], &[7, 8], false),
                (&[7, 8], &[7, 7], false),
                (&[9], &[7, 8], false),
            ] {
                let file = |of: &[u32]| json!({ "format": "cobaltite-coverage", "version": 1, "programs": [record(list, of)] });
                let programs = added(file(old), file(new))["programs"].as_array().unwrap().len();
                assert_eq!(programs == 1, are_joined, "{list}: {old:?} and {new:?}");
            }
        }
    }
}

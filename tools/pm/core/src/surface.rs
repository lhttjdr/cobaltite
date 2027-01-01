//! Public-surface notices (DESIGN.md, 18): the `Public surface:` block of a Result, the catalog of
//! `design/interfaces.tsv`, the checks of a hand-over, the stored notices, their search and the lines of brief, dispatch and wake.

use crate::claims::overlap;
use crate::read::Reader;
use crate::rows::{Fields, Tx, query};
use crate::work::{Place, text};
use crate::{Result, bad, internal};
use pm_api::Code;
use pm_api::Refusal;
use pm_api::board::Head;
use pm_api::notices::{
    SurfaceNotice, SurfaceNoticeState, SurfaceNoticesAnswer, SurfaceNoticesQuestion, SurfaceUser,
};
use regex::Regex;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Name of the setting in which the catalog in force is kept.
pub(crate) const SETTING: &str = "surfaces";

/// The seven fronts, in the order in which they are stored.
pub const FRONTS: [&str; 7] = [
    "run", "compiled", "java", "check", "lint", "graph", "format",
];

fn surface_id() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$").unwrap())
}

fn code_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z][A-Za-z0-9_-]{1,39}$").unwrap())
}

fn dialect_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^([A-Za-z][A-Za-z0-9_-]*)(:[A-Za-z0-9._+-]+)?$").unwrap())
}

/// One row of the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceRow {
    pub paths: Vec<String>,
    pub consumers: Vec<String>,
}

/// The catalog of `design/interfaces.tsv` in force.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    pub rows: BTreeMap<String, SurfaceRow>,
}

const HEADER: &str = "design/interfaces.tsv";

/// Reads the catalog; faults name the line, in order. The whole file is refused when any line is bad.
pub(crate) fn parse_catalog(text: &str) -> std::result::Result<Catalog, Vec<String>> {
    let mut faults = Vec::new();
    let mut rows: BTreeMap<String, SurfaceRow> = BTreeMap::new();
    let mut header: Option<Vec<String>> = None;
    let mut index: (usize, usize, usize) = (0, 0, 0);
    for (at, raw) in text.lines().enumerate() {
        let n = at + 1;
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let cols: Vec<String> = line.split('\t').map(|c| c.trim().to_owned()).collect();
        if header.is_none() {
            let missing: Vec<&str> = ["surface", "paths", "consumers"]
                .into_iter()
                .filter(|c| !cols.iter().any(|h| h == c))
                .collect();
            if !missing.is_empty() {
                faults.push(format!("{HEADER}:{n}: no column {}.", missing.join(", ")));
                return Err(faults);
            }
            let find = |name: &str| cols.iter().position(|h| h == name).unwrap_or(0);
            index = (find("surface"), find("paths"), find("consumers"));
            header = Some(cols);
            continue;
        }
        let header = header.as_ref().unwrap();
        if cols.len() != header.len() {
            faults.push(format!(
                "{HEADER}:{n}: {} columns, the header has {}.",
                cols.len(),
                header.len()
            ));
            continue;
        }
        let sid = cols[index.0].clone();
        if !surface_id().is_match(&sid) {
            faults.push(format!(
                "{HEADER}:{n}: surface \"{sid}\" is not an id (small letters, digits, . and _, as grammar.cobol)."
            ));
            continue;
        }
        if rows.contains_key(&sid) {
            faults.push(format!("{HEADER}:{n}: surface {sid} is given twice."));
            continue;
        }
        let paths: Vec<String> = cols[index.1]
            .split(';')
            .map(|p| p.trim().to_owned())
            .filter(|p| !p.is_empty())
            .collect();
        if paths.is_empty() {
            faults.push(format!("{HEADER}:{n}: surface {sid} has no path."));
            continue;
        }
        let consumers: Vec<String> = cols[index.2]
            .split(';')
            .map(|c| c.trim().to_owned())
            .filter(|c| !c.is_empty())
            .collect();
        rows.insert(sid, SurfaceRow { paths, consumers });
    }
    if header.is_none() {
        faults.push(format!("{HEADER}:1: the header line is missing."));
    }
    if !faults.is_empty() {
        return Err(faults);
    }
    Ok(Catalog { rows })
}

/// Refuses a faulty catalog: the one before stays in force.
pub(crate) fn load(text: &str) -> Result<()> {
    match parse_catalog(text) {
        Ok(_) => Ok(()),
        Err(faults) => Err(Refusal::new(Code::BadRequest, faults.join("; "))),
    }
}

/// The catalog in force: the newest version of the setting `surfaces`; None when none was ever loaded.
pub(crate) fn catalog_conn(conn: &Connection) -> Result<Option<Catalog>> {
    let rows = query(
        conn,
        "SELECT text FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1",
        &[&SETTING],
    )?;
    let Some(row) = rows.first() else {
        return Ok(None);
    };
    match parse_catalog(text(row, "text")) {
        Ok(catalog) => Ok(Some(catalog)),
        Err(faults) => Err(internal(format!(
            "the catalog in force is faulty: {}",
            faults.join("; ")
        ))),
    }
}

pub(crate) fn catalog(tx: &Tx<'_>) -> Result<Option<Catalog>> {
    catalog_conn(tx.connection())
}

fn blocks(text: &str) -> Vec<(usize, String, Vec<(usize, String)>)> {
    let lines: Vec<&str> = text
        .lines()
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let mut found = Vec::new();
    let mut fence = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.starts_with("```") {
            fence = !fence;
            i += 1;
            continue;
        }
        if !fence && line.starts_with("Public surface:") {
            let rest = line["Public surface:".len()..].trim().to_owned();
            let mut items = Vec::new();
            let mut j = i + 1;
            while j < lines.len() && lines[j].starts_with("- ") {
                items.push((j + 1, lines[j].to_owned()));
                j += 1;
            }
            found.push((i + 1, rest, items));
            i = j;
            continue;
        }
        i += 1;
    }
    found
}

const MISSING: &str = "The Result has no Public surface block: write \"Public surface: none\", or one \"- \" line for each changed surface.";

/// One line of a block, as it is stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub surface: String,
    pub files: Vec<String>,
    pub codes: Vec<String>,
    pub fronts: Vec<String>,
    pub dialects: Vec<String>,
    pub consumers: Vec<String>,
    pub text: String,
}

/// The outcome of reading the block of a Result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Parsed {
    /// False: the task is not written and its Result is not read.
    pub written: bool,
    pub line: i64,
    pub none: bool,
    pub result_version: i64,
    pub items: Vec<Item>,
}

fn cut_list(
    value: &str,
    key: &str,
    k: usize,
    faults: &mut Vec<(usize, String)>,
) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for tok in value.split(',') {
        let tok = tok.trim();
        if tok.is_empty() {
            faults.push((
                12,
                format!(
                    "Public surface, item {k}: {key} has an empty value: separate with commas."
                ),
            ));
            return None;
        }
        out.push(tok.to_owned());
    }
    Some(out)
}

fn parse_items(
    items: &[(usize, String)],
    catalog: Option<&Catalog>,
) -> std::result::Result<Vec<Item>, Vec<String>> {
    let mut faults: Vec<String> = Vec::new();
    let mut drafts: Vec<Item> = Vec::new();
    for (k, (_, raw)) in items.iter().enumerate() {
        let k = k + 1;
        let text_of = raw.trim_end().to_owned();
        if text_of.chars().count() > 2000 {
            faults.push(format!(
                "Public surface, item {k}: the line is longer than 2000 characters."
            ));
            continue;
        }
        let body = text_of.get(2..).unwrap_or_default();
        let mut fields: BTreeMap<String, String> = BTreeMap::new();
        let mut given: Vec<String> = Vec::new();
        // Every fault carries its row of the table of DESIGN.md 18.4; they are sorted by it below.
        let mut errs: Vec<(usize, String)> = Vec::new();
        for part in body.split(" | ") {
            let Some((key, value)) = part.split_once(':') else {
                errs.push((
                    8,
                    format!(
                        "Public surface, item {k}: expected field: value, got \"{}\".",
                        part.trim()
                    ),
                ));
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            if !["surface", "files", "codes", "fronts", "dialects"].contains(&key) {
                errs.push((
                    9,
                    format!(
                        "Public surface, item {k}: unknown field \"{key}\": fields are surface, files, codes, fronts, dialects."
                    ),
                ));
                continue;
            }
            if given.iter().any(|g| g == key) {
                errs.push((
                    10,
                    format!("Public surface, item {k}: {key} is given twice."),
                ));
                continue;
            }
            given.push(key.to_owned());
            if value.is_empty() {
                errs.push((11, format!("Public surface, item {k}: {key} is empty.")));
                continue;
            }
            fields.insert(key.to_owned(), value.to_owned());
        }
        let has = |key: &str| given.iter().any(|g| g == key);

        let mut surface = String::new();
        if let Some(v) = fields.get("surface") {
            let v = v.trim();
            if v.contains(',') {
                errs.push((
                    14,
                    format!(
                        "Public surface, item {k}: surface takes one id; write one item for each."
                    ),
                ));
            } else if !surface_id().is_match(v) {
                errs.push((
                    15,
                    format!(
                        "Public surface, item {k}: surface \"{v}\" is not an id of design/interfaces.tsv (small letters, digits, . and _, as grammar.cobol)."
                    ),
                ));
            } else {
                surface = v.to_owned();
            }
        }

        let mut files: Vec<String> = Vec::new();
        if let Some(value) = fields.get("files") {
            if let Some(toks) = cut_list(value, "files", k, &mut errs) {
                for tok in toks {
                    if tok.chars().any(char::is_whitespace) {
                        errs.push((
                            18,
                            format!(
                                "Public surface, item {k}: files has \"{tok}\": no spaces; separate with commas."
                            ),
                        ));
                    } else if tok.starts_with('/') || tok.split('/').any(|s| s == "..") {
                        errs.push((
                            19,
                            format!(
                                "Public surface, item {k}: files has \"{tok}\": paths are relative to the repository root."
                            ),
                        ));
                    } else {
                        let norm = tok
                            .split('/')
                            .filter(|p| !p.is_empty() && *p != ".")
                            .collect::<Vec<_>>()
                            .join("/");
                        if norm.is_empty() {
                            errs.push((
                                19,
                                format!(
                                    "Public surface, item {k}: files has \"{tok}\": paths are relative to the repository root."
                                ),
                            ));
                        } else if !files.contains(&norm) {
                            files.push(norm);
                        }
                    }
                }
            }
        }
        if !has("surface") && !has("files") {
            errs.push((
                13,
                format!("Public surface, item {k}: name surface or files."),
            ));
        }

        let mut consumers: Vec<String> = Vec::new();
        if !surface.is_empty() {
            match catalog {
                None => {
                    if files.is_empty() {
                        errs.push((
                            17,
                            format!(
                                "Public surface, item {k}: files is missing: name files, or add the surface to design/interfaces.tsv."
                            ),
                        ));
                    }
                }
                Some(cat) => match cat.rows.get(&surface) {
                    None => errs.push((
                        16,
                        format!(
                            "Public surface, item {k}: surface \"{surface}\" is not in design/interfaces.tsv: see design/interfaces.md."
                        ),
                    )),
                    Some(row) => {
                        for p in &row.paths {
                            if !files.contains(p) {
                                files.push(p.clone());
                            }
                        }
                        consumers = row.consumers.clone();
                    }
                },
            }
        }

        let mut fronts: Vec<String> = Vec::new();
        let mut fronts_ok = false;
        let mut fronts_none = false;
        if !has("fronts") {
            errs.push((
                20,
                format!(
                    "Public surface, item {k}: fronts is missing: write run, compiled, java, check, lint, graph, format, all or none."
                ),
            ));
        } else if let Some(value) = fields.get("fronts") {
            if let Some(toks) = cut_list(value, "fronts", k, &mut errs) {
                let low: Vec<String> = toks.iter().map(|t| t.to_lowercase()).collect();
                let special: Vec<&String> =
                    low.iter().filter(|t| *t == "all" || *t == "none").collect();
                if !special.is_empty() && low.len() > 1 {
                    errs.push((
                        22,
                        format!(
                            "Public surface, item {k}: fronts has {} with others: write {} alone.",
                            special[0], special[0]
                        ),
                    ));
                } else if low == ["all"] {
                    fronts = FRONTS.iter().map(|f| (*f).to_owned()).collect();
                    fronts_ok = true;
                } else if low == ["none"] {
                    fronts_none = true;
                    fronts_ok = true;
                } else {
                    if let Some(bad) = toks
                        .iter()
                        .find(|t| !FRONTS.contains(&t.to_lowercase().as_str()))
                    {
                        errs.push((
                            21,
                            format!(
                                "Public surface, item {k}: fronts has \"{bad}\": write run, compiled, java, check, lint, graph, format, all or none."
                            ),
                        ));
                    } else {
                        fronts = FRONTS
                            .iter()
                            .filter(|f| low.iter().any(|l| l == *f))
                            .map(|f| (*f).to_owned())
                            .collect();
                        fronts_ok = true;
                    }
                }
            }
        }

        let mut dialects: Vec<String> = Vec::new();
        let mut dialects_ok = false;
        let mut dialects_none = false;
        if !has("dialects") {
            errs.push((
                23,
                format!(
                    "Public surface, item {k}: dialects is missing: write all, none, or the dialects the change touches."
                ),
            ));
        } else if let Some(value) = fields.get("dialects") {
            if let Some(toks) = cut_list(value, "dialects", k, &mut errs) {
                let low: Vec<String> = toks.iter().map(|t| t.to_lowercase()).collect();
                let special: Vec<&String> =
                    low.iter().filter(|t| *t == "all" || *t == "none").collect();
                if !special.is_empty() && low.len() > 1 {
                    errs.push((
                        22,
                        format!(
                            "Public surface, item {k}: dialects has {} with others: write {} alone.",
                            special[0], special[0]
                        ),
                    ));
                } else if low == ["all"] {
                    dialects = vec!["all".into()];
                    dialects_ok = true;
                } else if low == ["none"] {
                    dialects_none = true;
                    dialects_ok = true;
                } else {
                    let mut bad: Option<String> = None;
                    for tok in &toks {
                        let Some(caps) = dialect_re().captures(tok) else {
                            bad = Some(tok.clone());
                            break;
                        };
                        let name = caps.get(1).map_or("", |m| m.as_str()).to_uppercase();
                        let version = caps.get(2).map_or("", |m| m.as_str());
                        let d = format!("{name}{version}");
                        if !dialects.contains(&d) {
                            dialects.push(d);
                        }
                    }
                    if let Some(bad) = bad {
                        errs.push((
                            24,
                            format!(
                                "Public surface, item {k}: dialects has \"{bad}\": write all, none, or a name such as MF, IBM, MF:VC-9.0."
                            ),
                        ));
                    } else {
                        dialects_ok = true;
                    }
                }
            }
        }

        if fronts_ok && dialects_ok {
            if fronts_none && !dialects_none {
                errs.push((
                    25,
                    format!("Public surface, item {k}: fronts is none, so dialects must be none."),
                ));
            }
            if dialects_none && !fronts_none {
                errs.push((
                    25,
                    format!("Public surface, item {k}: dialects is none, so fronts must be none."),
                ));
            }
        }

        let mut codes: Vec<String> = Vec::new();
        if let Some(value) = fields.get("codes") {
            if let Some(toks) = cut_list(value, "codes", k, &mut errs) {
                let low: Vec<String> = toks.iter().map(|t| t.to_lowercase()).collect();
                if low.iter().any(|t| t == "none") && low.len() > 1 {
                    errs.push((
                        27,
                        format!(
                            "Public surface, item {k}: codes has none with others: write none alone."
                        ),
                    ));
                } else if low != ["none"] {
                    for tok in &toks {
                        if !code_re().is_match(tok) {
                            errs.push((
                                26,
                                format!(
                                    "Public surface, item {k}: codes has \"{tok}\": a code is letters, digits, _ and - (UCA040, MISSING-0012)."
                                ),
                            ));
                            break;
                        }
                        let c = tok.to_uppercase();
                        if !codes.contains(&c) {
                            codes.push(c);
                        }
                    }
                }
            }
        }

        if !errs.is_empty() {
            // Within an item the faults stand in the order of the table of DESIGN.md 18.4.
            errs.sort_by_key(|(rank, _)| *rank);
            faults.extend(errs.into_iter().map(|(_, fault)| fault));
        } else {
            drafts.push(Item {
                surface,
                files,
                codes,
                fronts,
                dialects,
                consumers,
                text: text_of,
            });
        }
    }
    if faults.is_empty() {
        Ok(drafts)
    } else {
        Err(faults)
    }
}

/// Reads the last top-level block of a Result text with the catalog in force.
fn read_block(
    result_text: &str,
    catalog: Option<&Catalog>,
) -> std::result::Result<Parsed, Vec<String>> {
    let found = blocks(result_text);
    let Some((line, rest, items)) = found.last() else {
        return Err(vec![MISSING.to_owned()]);
    };
    let line = *line as i64;
    if rest == "none" {
        if !items.is_empty() {
            return Err(vec![
                "Public surface: none takes no item: write one or the other.".to_owned(),
            ]);
        }
        return Ok(Parsed {
            written: true,
            line,
            none: true,
            ..Parsed::default()
        });
    }
    if !rest.is_empty() {
        return Err(vec![format!(
            "Public surface: write \"Public surface: none\", or one \"- \" line for each changed surface; it has \"{rest}\"."
        )]);
    }
    if items.is_empty() {
        return Err(vec![
            "Public surface has no item: write \"Public surface: none\", or one \"- \" line for each changed surface."
                .to_owned(),
        ]);
    }
    if items.len() > 20 {
        return Err(vec![format!(
            "Public surface has {} items: at most 20.",
            items.len()
        )]);
    }
    let items = parse_items(items, catalog)?;
    Ok(Parsed {
        written: true,
        line,
        none: false,
        items,
        ..Parsed::default()
    })
}

fn refuse_faults(task: &str, faults: Vec<String>) -> Refusal {
    Refusal {
        details: faults,
        ..Refusal::new(Code::SurfaceInvalid, format!("{task} is not handed over:"))
    }
}

/// Checks the Result of a written task: its own block, not another task's, and every line valid.
/// A task whose template task is not `written` is not read (a Parsed with `written == false`).
pub(crate) fn check(tx: &Tx<'_>, task: &str) -> Result<Parsed> {
    let place = Place::of(tx, task)?;
    if !place.definition(place.at)?.written {
        return Ok(Parsed::default());
    }
    let issue = place.issue_id().to_owned();
    let section = tx
        .query(
            "SELECT version, text FROM section WHERE item = ?1 AND name = 'Result' ORDER BY position LIMIT 1",
            &[&issue],
        )?
        .pop();
    let (version, text_of) = match section {
        Some(row) => (
            row["version"].as_i64().unwrap_or(1),
            text(&row, "text").to_owned(),
        ),
        None => (0, String::new()),
    };
    let found = blocks(&text_of);
    let Some((line, _, _)) = found.last() else {
        return Err(refuse_faults(task, vec![MISSING.to_owned()]));
    };
    let line = *line as i64;
    let other = tx
        .query(
            "SELECT task FROM surface_submit WHERE issue = ?1 AND task <> ?2 AND result_version = ?3 AND result_line = ?4 ORDER BY number LIMIT 1",
            &[&issue, &task, &version, &line],
        )?
        .pop();
    if let Some(other) = other {
        let other = text(&other, "task").to_owned();
        return Err(refuse_faults(
            task,
            vec![format!(
                "The Public surface block at line {line} was {other}'s in version {version} of the Result: write this task's own block, or \"Public surface: none\"."
            )],
        ));
    }
    let catalog = catalog(tx)?;
    match read_block(&text_of, catalog.as_ref()) {
        Ok(mut parsed) => {
            parsed.result_version = version;
            Ok(parsed)
        }
        Err(faults) => Err(refuse_faults(task, faults)),
    }
}

/// The lines which `pm submit --try` would add for the block: none when it is valid or not read.
pub(crate) fn fault_lines(tx: &Tx<'_>, task: &str) -> Result<Vec<String>> {
    match check(tx, task) {
        Ok(_) => Ok(Vec::new()),
        Err(refusal) if refusal.error == Code::SurfaceInvalid => Ok(refusal.details),
        Err(refusal) => Err(refusal),
    }
}

/// Supersedes every pending hand-over of a task (and so its notices).
pub(crate) fn settle(tx: &mut Tx<'_>, task: &str) -> Result<()> {
    let pending = tx.query(
        "SELECT number FROM surface_submit WHERE task = ?1 AND state = 'pending' ORDER BY number",
        &[&task],
    )?;
    for row in pending {
        let number = row["number"].as_i64().unwrap_or(0);
        tx.update(
            "surface_submit",
            json!({ "number": number }),
            json!({ "state": "superseded" }),
        )?;
    }
    Ok(())
}

/// Supersedes the pending hand-overs of every task of an issue which is dropped.
pub(crate) fn settle_issue(tx: &mut Tx<'_>, issue: &str) -> Result<()> {
    let tasks = tx.query(
        "SELECT id FROM item WHERE parent = ?1 AND kind = 'task' ORDER BY position",
        &[&issue],
    )?;
    for task in tasks {
        settle(tx, text(&task, "id"))?;
    }
    Ok(())
}

/// Accepts the pending hand-over of a task at a pass; gives the number of notices accepted.
pub(crate) fn accept(tx: &mut Tx<'_>, task: &str, now: i64) -> Result<i64> {
    let pending = tx.query(
        "SELECT number FROM surface_submit WHERE task = ?1 AND state = 'pending' ORDER BY number",
        &[&task],
    )?;
    let mut accepted = 0;
    for row in pending {
        let number = row["number"].as_i64().unwrap_or(0);
        tx.update(
            "surface_submit",
            json!({ "number": number }),
            json!({ "state": "accepted", "accepted": now }),
        )?;
        let count = tx
            .query(
                "SELECT count(*) AS n FROM surface_notice WHERE submit = ?1",
                &[&number],
            )?
            .pop()
            .and_then(|r| r["n"].as_i64())
            .unwrap_or(0);
        accepted += count;
    }
    Ok(accepted)
}

/// Keeps the hand-over and its notices. `reviewed`: the new state is `review` (pending), else `done` (accepted).
pub(crate) fn record(
    tx: &mut Tx<'_>,
    task: &str,
    parsed: &Parsed,
    user: &str,
    commits: &[String],
    reviewed: bool,
) -> Result<i64> {
    if !parsed.written {
        return Ok(0);
    }
    settle(tx, task)?;
    let place = Place::of(tx, task)?;
    let issue = place.issue_id().to_owned();
    let round = place.tasks[place.at]["round"].as_i64().unwrap_or(1);
    let number = tx.next_number("surface_submit")?;
    let commits_json = serde_json::to_string(commits).map_err(internal)?;
    let state = if reviewed { "pending" } else { "accepted" };
    let accepted: Value = if reviewed { Value::Null } else { json!(tx.now) };
    tx.insert(
        "surface_submit",
        json!({
            "number": number, "at": tx.now, "task": task, "issue": issue, "round": round,
            "result_version": parsed.result_version, "result_line": parsed.line,
            "user": user, "commits": commits_json, "none": parsed.none, "state": state, "accepted": accepted,
        }),
    )?;
    let mut made = 0;
    for item in &parsed.items {
        let n = tx.next_number("surface_notice")?;
        let j = |v: &Vec<String>| serde_json::to_string(v).map_err(internal);
        tx.insert(
            "surface_notice",
            json!({
                "number": n, "submit": number, "task": task, "issue": issue,
                "surface": item.surface, "paths": j(&item.files)?, "codes": j(&item.codes)?,
                "fronts": j(&item.fronts)?, "dialects": j(&item.dialects)?, "consumers": j(&item.consumers)?,
                "text": item.text,
            }),
        )?;
        made += 1;
    }
    Ok(made)
}

const NOTICE_SELECT: &str = "SELECT n.number AS number, n.task AS task, n.issue AS issue, s.state AS state, \
    s.round AS round, s.user AS submit_user, coalesce(u.name, s.user) AS user_name, s.commits AS commits, \
    n.surface AS surface, n.paths AS paths, n.codes AS codes, n.fronts AS fronts, n.dialects AS dialects, \
    n.consumers AS consumers, n.text AS text, s.at AS submitted, s.accepted AS accepted \
    FROM surface_notice n JOIN surface_submit s ON s.number = n.submit LEFT JOIN user u ON u.id = s.user";

fn list(value: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(value).unwrap_or_default()
}

fn notice_of(row: &Fields) -> SurfaceNotice {
    let state = match text(row, "state") {
        "pending" => SurfaceNoticeState::Pending,
        "superseded" => SurfaceNoticeState::Superseded,
        _ => SurfaceNoticeState::Accepted,
    };
    SurfaceNotice {
        number: row["number"].as_i64().unwrap_or(0),
        task: text(row, "task").to_owned(),
        issue: text(row, "issue").to_owned(),
        state,
        round: row["round"].as_i64().unwrap_or(1),
        user: SurfaceUser {
            id: text(row, "submit_user").to_owned(),
            name: text(row, "user_name").to_owned(),
        },
        commits: list(text(row, "commits")),
        surface: text(row, "surface").to_owned(),
        files: list(text(row, "paths")),
        codes: list(text(row, "codes")),
        fronts: list(text(row, "fronts")),
        dialects: list(text(row, "dialects")),
        consumers: list(text(row, "consumers")),
        text: text(row, "text").to_owned(),
        submitted: row["submitted"].as_i64().unwrap_or(0),
        accepted: row["accepted"].as_i64(),
    }
}

fn notice_rows(
    conn: &Connection,
    clause: &str,
    params: &[&dyn rusqlite::ToSql],
) -> Result<Vec<SurfaceNotice>> {
    let sql = format!("{NOTICE_SELECT} {clause} ORDER BY n.number DESC");
    Ok(query(conn, &sql, params)?.iter().map(notice_of).collect())
}

/// The accepted notices matching the claims of an issue; the notice of `exclude_task` is left out.
fn relevant_of(
    conn: &Connection,
    issue: &str,
    exclude_task: Option<&str>,
) -> Result<(Vec<SurfaceNotice>, i64)> {
    let claims: Vec<String> = query(
        conn,
        "SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern",
        &[&issue],
    )?
    .iter()
    .map(|r| text(r, "pattern").to_owned())
    .collect();
    if claims.is_empty() {
        return Ok((Vec::new(), 0));
    }
    let rows = notice_rows(conn, "WHERE s.state = 'accepted'", &[])?;
    let matched: Vec<SurfaceNotice> = rows
        .into_iter()
        .filter(|n| exclude_task.is_none_or(|t| n.task != t))
        .filter(|n| n.files.iter().any(|f| claims.iter().any(|c| overlap(c, f))))
        .collect();
    let more = matched.len().saturating_sub(20) as i64;
    Ok((matched.into_iter().take(20).collect(), more))
}

/// The accepted notices matching the task's issue claims, the task's own notice left out, newest first, at most 20.
pub(crate) fn relevant(tx: &Tx<'_>, task: &str) -> Result<(Vec<SurfaceNotice>, i64)> {
    relevant_conn(tx.connection(), task)
}

pub fn relevant_conn(conn: &Connection, task: &str) -> Result<(Vec<SurfaceNotice>, i64)> {
    let issue = query(
        conn,
        "SELECT parent AS issue FROM item WHERE id = ?1",
        &[&task],
    )?
    .pop()
    .map(|r| text(&r, "issue").to_owned())
    .unwrap_or_default();
    if issue.is_empty() {
        return Ok((Vec::new(), 0));
    }
    relevant_of(conn, &issue, Some(task))
}

/// The accepted notices of other issues which match the claims of this issue, newest first, at most 20.
pub(crate) fn relevant_issue(conn: &Connection, issue: &str) -> Result<Vec<SurfaceNotice>> {
    let rows = notice_rows(
        conn,
        "WHERE s.state = 'accepted' AND n.issue <> ?1",
        &[&issue],
    )?;
    let claims: Vec<String> = query(
        conn,
        "SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern",
        &[&issue],
    )?
    .iter()
    .map(|r| text(r, "pattern").to_owned())
    .collect();
    if claims.is_empty() {
        return Ok(Vec::new());
    }
    Ok(rows
        .into_iter()
        .filter(|n| n.files.iter().any(|f| claims.iter().any(|c| overlap(c, f))))
        .take(20)
        .collect())
}

/// The term of an issue for the more lines: its first claim pattern, `""` when it has none.
pub(crate) fn term_of_issue(conn: &Connection, issue: &str) -> Result<String> {
    Ok(query(
        conn,
        "SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern LIMIT 1",
        &[&issue],
    )?
    .pop()
    .map(|r| text(&r, "pattern").to_owned())
    .unwrap_or_default())
}

/// The notices of an item: itself, or the tasks below it, every state, newest first.
pub(crate) fn for_item(conn: &Connection, kind: &str, id: &str) -> Result<Vec<SurfaceNotice>> {
    match kind {
        "task" => notice_rows(conn, "WHERE n.task = ?1", &[&id]),
        "issue" => notice_rows(conn, "WHERE n.issue = ?1", &[&id]),
        "sprint" => notice_rows(
            conn,
            "WHERE n.issue = ?1 OR n.issue IN (SELECT issue FROM sprint_issue WHERE sprint = ?1)",
            &[&id],
        ),
        "delivery" => notice_rows(
            conn,
            "WHERE n.issue = ?1 OR n.issue IN (SELECT \"to\" FROM issue_link WHERE \"from\" = ?1 AND kind = 'contains' AND planned = 0 AND until IS NULL)",
            &[&id],
        ),
        _ => Ok(Vec::new()),
    }
}

fn term_matches(term: &str, n: &SurfaceNotice, catalog: Option<&Catalog>) -> bool {
    if n.surface == term {
        return true;
    }
    if let Some(cat) = catalog
        && let Some(row) = cat.rows.get(term)
        && row
            .paths
            .iter()
            .any(|p| n.files.iter().any(|f| overlap(p, f)))
    {
        return true;
    }
    let upper = term.to_uppercase();
    if n.codes.iter().any(|c| *c == upper) {
        return true;
    }
    n.files.iter().any(|f| overlap(term, f))
}

/// Reads the query of `/api/notices`: its names and values; a name or value not known is a `bad_request`.
pub fn parse_question(pairs: &[(String, String)]) -> Result<SurfaceNoticesQuestion> {
    let mut q = SurfaceNoticesQuestion::default();
    for (name, value) in pairs {
        match name.as_str() {
            "q" => q.q.push(value.clone()),
            "task" => q.task = Some(value.clone()),
            "issue" => q.issue = Some(value.clone()),
            "state" => q.state = Some(value.clone()),
            "after" => {
                q.after = Some(
                    value
                        .parse::<i64>()
                        .map_err(|_| bad("after is a number."))?,
                )
            }
            "limit" => {
                q.limit = Some(
                    value
                        .parse::<i64>()
                        .map_err(|_| bad("limit is a number of 1 to 200."))?,
                )
            }
            other => {
                return Err(bad(format!(
                    "{other} is not known: q, task, issue, state, after, limit."
                )));
            }
        }
    }
    Ok(q)
}

/// The notices which match: accepted by default, newest by number, paged by `after` and `limit`.
pub(crate) fn search(
    conn: &Connection,
    q: &SurfaceNoticesQuestion,
) -> Result<(Vec<SurfaceNotice>, Option<i64>)> {
    let state = q.state.as_deref().unwrap_or("accepted");
    if !["accepted", "pending", "superseded", "all"].contains(&state) {
        return Err(bad("state is accepted, pending, superseded or all."));
    }
    let limit = q.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(bad("limit is a number of 1 to 200."));
    }
    let catalog = catalog_conn(conn)?;
    let rows = notice_rows(conn, "", &[])?;
    let matched: Vec<SurfaceNotice> = rows
        .into_iter()
        .filter(|n| {
            state == "all"
                || match (state, n.state) {
                    ("accepted", SurfaceNoticeState::Accepted)
                    | ("pending", SurfaceNoticeState::Pending)
                    | ("superseded", SurfaceNoticeState::Superseded) => true,
                    _ => false,
                }
        })
        .filter(|n| {
            q.task
                .as_deref()
                .is_none_or(|t| t.is_empty() || n.task == t)
        })
        .filter(|n| {
            q.issue
                .as_deref()
                .is_none_or(|i| i.is_empty() || n.issue == i)
        })
        .filter(|n| q.after.is_none_or(|a| n.number < a))
        .filter(|n| q.q.iter().all(|t| term_matches(t, n, catalog.as_ref())))
        .collect();
    let next = (matched.len() as i64 > limit).then(|| {
        matched
            .get((limit - 1) as usize)
            .map(|n| n.number)
            .unwrap_or(0)
    });
    Ok((matched.into_iter().take(limit as usize).collect(), next))
}

impl Reader {
    /// `GET /api/notices`: the answer with the head of the screens.
    pub fn notices(
        &self,
        q: &SurfaceNoticesQuestion,
        around: &crate::board::Around<'_>,
    ) -> Result<SurfaceNoticesAnswer> {
        let (notices, next) = search(self.connection(), q)?;
        let desk = crate::board::Desk::new(self, around)?;
        let mut head: Head = desk.head(&[])?;
        head.not_pushed = self
            .connection()
            .query_row(
                "SELECT count(*) FROM item WHERE kind = 'issue' AND state = 'merge-queue'",
                [],
                |r| r.get(0),
            )
            .map_err(internal)?;
        Ok(SurfaceNoticesAnswer {
            head,
            notices,
            next,
        })
    }
}

// Words of the lines of notices (18.5, 18.6)

pub fn label(n: &SurfaceNotice) -> String {
    if !n.surface.is_empty() {
        return n.surface.clone();
    }
    if let Some(f) = n.files.first() {
        return f.clone();
    }
    n.codes.first().cloned().unwrap_or_default()
}

pub fn term(n: &SurfaceNotice) -> String {
    if !n.surface.is_empty() {
        return n.surface.clone();
    }
    if let Some(f) = n.files.first() {
        return f.clone();
    }
    if let Some(c) = n.codes.first() {
        return c.clone();
    }
    n.task.clone()
}

pub fn fronts_text(fronts: &[String]) -> String {
    if fronts.is_empty() {
        "none".into()
    } else {
        fronts.join(", ")
    }
}

pub fn dialects_text(dialects: &[String]) -> String {
    if dialects.is_empty() {
        "none".into()
    } else {
        dialects.join(", ")
    }
}

pub fn short_commit(commits: &[String]) -> String {
    commits
        .first()
        .map(|c| c.chars().take(10).collect())
        .unwrap_or_else(|| "no commit".into())
}

/// The wake line for a task which waits for its dispatch or review.
pub(crate) fn wake_words(n: &SurfaceNotice, shown: usize, more: i64) -> String {
    if shown == 1 && more == 0 {
        format!(
            "{} changed what you claim ({}; {}; {}; {}): name it in the brief (pm notices {})",
            n.task,
            label(n),
            fronts_text(&n.fronts),
            dialects_text(&n.dialects),
            short_commit(&n.commits),
            term(n)
        )
    } else {
        format!(
            "{} changed what you claim ({}) and {} more: name them in the brief (pm notices {})",
            n.task,
            label(n),
            shown.saturating_sub(1) as i64 + more,
            term(n)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_catalog_reads_its_columns_and_names_the_bad_line() {
        let good = "# x\nsurface\tpaths\tcontract\tconsumers\trequired\tevidence\ngrammar.cobol\tcrates/a; crates/b\tx\tparser; semantics\t\t\n";
        let cat = parse_catalog(good).unwrap();
        assert_eq!(
            cat.rows["grammar.cobol"],
            SurfaceRow {
                paths: vec!["crates/a".into(), "crates/b".into()],
                consumers: vec!["parser".into(), "semantics".into()],
            }
        );
        let bad = "surface\tpaths\tcontract\tconsumers\nA/b\tx\tc\td\n";
        assert_eq!(
            parse_catalog(bad).unwrap_err(),
            vec![
                "design/interfaces.tsv:2: surface \"A/b\" is not an id (small letters, digits, . and _, as grammar.cobol)."
                    .to_owned()
            ]
        );
        assert_eq!(
            parse_catalog("").unwrap_err(),
            vec!["design/interfaces.tsv:1: the header line is missing.".to_owned()]
        );
    }

    #[test]
    fn a_block_reads_none_or_items_and_the_last_counts() {
        let cat = Catalog {
            rows: BTreeMap::from([(
                "grammar.cobol".into(),
                SurfaceRow {
                    paths: vec!["crates/a".into()],
                    consumers: vec!["parser".into()],
                },
            )]),
        };
        let none = "x\nPublic surface: none  \n";
        let p = read_block(none, Some(&cat)).unwrap();
        assert!(p.none && p.line == 2);
        let two = "Public surface:\n- surface: grammar.cobol | fronts: check, graph | dialects: MF, IBM | codes: UCA040\n- files: ./crates//a, crates/b | fronts: all | dialects: all\n";
        let p = read_block(two, Some(&cat)).unwrap();
        assert_eq!(p.line, 1);
        assert_eq!(p.items.len(), 2);
        assert_eq!(p.items[0].files, vec!["crates/a"]);
        assert_eq!(p.items[0].consumers, vec!["parser"]);
        assert_eq!(p.items[0].fronts, vec!["check", "graph"]);
        assert_eq!(p.items[0].codes, vec!["UCA040"]);
        assert_eq!(p.items[1].files, vec!["crates/a", "crates/b"]);
        assert_eq!(p.items[1].fronts.len(), 7);
        assert_eq!(p.items[1].dialects, vec!["all"]);
        let fenced = "```\nPublic surface: none\n```\n";
        assert_eq!(read_block(fenced, None).unwrap_err(), vec![MISSING]);
        let last = "Public surface: none\n\nPublic surface:\n- files: crates/x | fronts: run | dialects: MF\n";
        let p = read_block(last, None).unwrap();
        assert_eq!(p.items[0].files, vec!["crates/x"]);
    }
}

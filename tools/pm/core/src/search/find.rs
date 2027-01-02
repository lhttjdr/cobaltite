//! Questions to the index: where words stand, and where something is named.

use super::texts::without_marks;
use super::words::{Term, best_line, language, phrase, terms};
use super::{Search, name_in_title, sources, texts::Text, tree};
use crate::files::Contents;
use crate::rows::query;
use crate::{Hidden, Result, bad, internal};
use pm_api::{Code, Refusal};
use rusqlite::{Connection, ToSql};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;

/// Characters of a line which are shown.
const LINE: usize = 160;
/// What a text or a part of it is.
const WHAT: [&str; 17] = [
    "report",
    "log",
    "comment",
    "review",
    "sprint",
    "study",
    "integration",
    "finding",
    "cases",
    "estimates",
    "record",
    "doc",
    "evidence",
    "design",
    "row",
    "rule",
    "page",
];
/// The groups of an answer.
const GROUPS: [&str; 3] = ["issue", "task", "page"];
const SPACES: [(&str, &str); 4] = [
    ("project", "项目管理"),
    ("research", "研究"),
    ("design", "设计"),
    ("manual", "手册"),
];

#[derive(Clone, Debug, Default)]
pub struct Question {
    pub q: String,
    /// A group: issue, task or page.
    pub kind: Option<String>,
    /// A finer kind: study, log, review, doc.
    pub what: Option<String>,
    /// A space, an id or a path.
    pub within: Option<String>,
    pub lang: Option<String>,
    /// The language in which a doc is given when it has the words in several; None: that of the question.
    pub first: Option<String>,
    /// `2026-12-30`
    pub since: Option<String>,
    /// How many hits of each group are given.
    pub most: usize,
}

/// What is known of a text without reading it.
#[derive(Clone)]
struct Doc {
    key: String,
    source: String,
    stamp: String,
    kind: String,
    lang: Option<String>,
    together: String,
    label: String,
    state: Option<String>,
    category: Option<String>,
    closed: bool,
    at: Option<i64>,
}

impl Doc {
    fn group(&self) -> &'static str {
        match self.kind.as_str() {
            "issue" | "sprint" => "issue",
            "task" => "task",
            _ => "page",
        }
    }
}

struct Part {
    number: i64,
    doc: i64,
    score: f64,
}

/// The smaller comes first. The number itself, then words in the title, those which stand together, in one part, in several.
/// Whole words before beginnings of longer ones. Then how well they fit, in four steps, so that open and newer ones count
/// among those which fit alike.
type Rank = (u8, bool, i64, bool, i64, i64);

impl Search {
    /// `{q, words, whole, groups: [{kind, count, hits}]}`
    pub fn find(&self, question: &Question) -> Result<Value> {
        let terms = terms(&question.q);
        let index = self.reader()?;
        let filter = Filter::of(&index, question)?;
        let found = if terms.is_empty() {
            Vec::new()
        } else {
            self.ranked(&index, &terms, &filter, question)?
        };
        let shown = |group: &str| {
            let of_group = found
                .iter()
                .enumerate()
                .filter(|(_, h)| h.doc.group() == group);
            of_group.take(question.most).collect::<Vec<_>>()
        };
        let groups = GROUPS
            .iter()
            .filter(|g| question.kind.as_deref().is_none_or(|k| k == **g));
        let mut reading = Reading::new(self)?;
        reading.prepare(groups.clone().flat_map(|g| shown(g)).map(|(_, h)| &h.doc))?;
        let spaces = self.spaces_of(&index)?;
        let mut answer = Vec::new();
        for group in groups {
            let count = found.iter().filter(|h| h.doc.group() == *group).count();
            let mut hits = Vec::new();
            for (order, hit) in shown(group) {
                let mut told = tell(&index, &mut reading, hit, &terms)?;
                told["order"] = json!(order);
                if *group == "page" {
                    let place = tree::place(&spaces.1, &hit.doc.key);
                    let shown = spaces.0.get(&hit.doc.together).filter(|_| place.is_empty());
                    told["place"] = json!(shown.map_or(place, |path| tree::place(&spaces.1, path)));
                }
                hits.push(told);
            }
            answer.push(json!({ "kind": group, "count": count, "hits": hits }));
        }
        let words: Vec<_> = terms.iter().map(Term::shown).collect();
        let mut answer = json!({ "q": question.q, "words": words, "whole": self.whole.load(Ordering::Relaxed), "behind": self.told_behind(), "groups": answer });
        if found.is_empty() {
            let docs = filter.docs(&index)?;
            let mut missing = Vec::new();
            for term in &terms {
                let parts = matching(&index, &term.quoted(), filter.what.as_deref())?;
                let texts: HashSet<_> = parts
                    .iter()
                    .map(|p| p.doc)
                    .filter(|d| docs.contains_key(d))
                    .collect();
                missing.push(json!({ "word": term.given, "texts": texts.len() }));
            }
            answer["alone"] = json!(missing);
        }
        Ok(answer)
    }

    fn ranked(
        &self,
        index: &Connection,
        terms: &[Term],
        filter: &Filter,
        question: &Question,
    ) -> Result<Vec<Hit>> {
        let docs = filter.docs(index)?;
        let matching = |query: &str| -> Result<Vec<Part>> {
            let found = matching(index, query, filter.what.as_deref())?;
            Ok(found
                .into_iter()
                .filter(|p| docs.contains_key(&p.doc))
                .collect())
        };
        let docs_of = |parts: &[Part]| parts.iter().map(|p| p.doc).collect::<HashSet<_>>();
        let parts_of = |parts: Vec<Part>| parts.iter().map(|p| p.number).collect::<HashSet<_>>();
        let quoted: Vec<_> = terms.iter().map(Term::quoted).collect();
        let all = quoted.join(" AND ");

        let together = matching(&all)?;
        let in_title = docs_of(&matching(&format!("title : ({all})"))?);
        let phrase = if terms.len() > 1 {
            parts_of(matching(&phrase(terms))?)
        } else {
            HashSet::new()
        };
        let whole: Vec<_> = terms.iter().map(Term::whole).collect();
        let whole = parts_of(matching(&whole.join(" AND "))?);
        // A text can have the words under different headings.
        let mut spread = Vec::new();
        if terms.len() > 1 {
            let mut each = Vec::new();
            for term in &quoted {
                each.push(docs_of(&matching(term)?));
            }
            let in_one = docs_of(&together);
            let mut several = each.swap_remove(0);
            several.retain(|d| each.iter().all(|e| e.contains(d)) && !in_one.contains(d));
            if !several.is_empty() {
                spread = matching(&quoted.join(" OR "))?;
                spread.retain(|p| several.contains(&p.doc));
            }
        }
        let id = match terms {
            [one] => Some(one.shown().to_uppercase()).filter(|w| {
                w.get(1..2)
                    .is_some_and(|c| c.as_bytes()[0].is_ascii_digit())
                    && w.starts_with(['T', 'B'])
            }),
            _ => None,
        };
        let is_id = |doc: &Doc| {
            id.as_ref()
                .is_some_and(|id| doc.group() != "page" && doc.key.starts_with(id))
        };

        let best = |parts: &[Part]| parts.iter().map(|p| p.score).fold(0.0, f64::min);
        let rank = |part: &Part, best: f64, tier: u8| -> Rank {
            let doc = &docs[&part.doc];
            let fit = if best < 0.0 { part.score / best } else { 1.0 };
            (
                tier,
                !whole.contains(&part.number),
                -(fit * 4.0) as i64,
                doc.closed,
                -doc.at.unwrap_or(0),
                -(fit * 1e6) as i64,
            )
        };
        let best_together = best(&together);
        let mut ranked: Vec<(Rank, &Part)> = together
            .iter()
            .map(|p| {
                let tier = match &docs[&p.doc] {
                    doc if is_id(doc) => 0,
                    _ if in_title.contains(&p.doc) => 1,
                    _ if terms.len() == 1 || phrase.contains(&p.number) => 2,
                    _ => 3,
                };
                (rank(p, best_together, tier), p)
            })
            .collect();
        let best_spread = best(&spread);
        ranked.extend(spread.iter().map(|p| (rank(p, best_spread, 4), p)));
        ranked.sort_by(|(a, p), (b, q)| {
            // Of numbers the shortest, which is the one asked for, and then in their order.
            let key = |r: &Rank, p: &Part| {
                if r.0 == 0 {
                    docs[&p.doc].key.as_str()
                } else {
                    ""
                }
            };
            (a.0, key(a, p), a, p.number).cmp(&(b.0, key(b, q), b, q.number))
        });
        let hit = |part: &Part, places: usize| Hit {
            doc: docs[&part.doc].clone(),
            part: part.number,
            places,
        };
        if filter.one {
            return Ok(ranked.iter().map(|(_, p)| hit(p, 1)).collect());
        }
        let first = question.first.as_deref().unwrap_or(language(&question.q));
        Ok(one_of_each(&ranked, &docs, first)
            .into_iter()
            .map(|(p, places)| hit(p, places))
            .collect())
    }

    /// The path under which the tree has each doc, and the tree.
    pub(super) fn spaces_of(&self, index: &Connection) -> Result<(HashMap<String, String>, Value)> {
        let known = self.known(index)?;
        let spaces = self.settings().tree.spaces(&known, &self.issues()?);
        let mut paths = HashMap::new();
        for text in known
            .into_iter()
            .filter(|k| k.lang.as_deref() != Some("ja"))
        {
            if text.lang.as_deref() == Some("zh") || !paths.contains_key(&text.together) {
                paths.insert(text.together, text.path);
            }
        }
        Ok((paths, spaces))
    }

    /// The texts which are not in the database.
    pub(super) fn known(&self, index: &Connection) -> Result<Vec<tree::Known>> {
        let rows = query(
            index,
            "SELECT key, together, lang, title, at FROM doc WHERE source <> 'database' ORDER BY key",
            &[],
        )?;
        let words = |v: &Value| v.as_str().map(str::to_owned);
        Ok(rows
            .iter()
            .map(|r| tree::Known {
                path: words(&r["key"]).unwrap_or_default(),
                together: words(&r["together"]).unwrap_or_default(),
                lang: words(&r["lang"]),
                title: words(&r["title"]).unwrap_or_default(),
                at: r["at"].as_i64(),
            })
            .collect())
    }

    /// `{since, why}` while the index does not follow, else null.
    pub(super) fn told_behind(&self) -> Value {
        self.behind().map_or(
            Value::Null,
            |(since, why)| json!({ "since": since, "why": self.settings().hidden.mask(why) }),
        )
    }

    /// Where something is named, the newest first.
    pub fn named(&self, of: &str, most: usize) -> Result<Value> {
        let index = self.reader()?;
        let (id, title) = self.known_name(&index, of)?;
        let (below, after) = (format!("{id}-"), format!("{id}.")); // the point comes after the dash
        let sql = "SELECT n.doc, min(n.line) AS line, count(DISTINCT n.line) AS places FROM named n
                   WHERE (n.name = ?1 OR n.name >= ?2 AND n.name < ?3) GROUP BY n.doc";
        let docs = Filter::default().docs(&index)?;
        let own = |doc: &Doc| {
            // What an issue and its tasks say of each other is no news.
            let issue = |key: &str| {
                key.split('-')
                    .next()
                    .filter(|i| sources::is_issue(i))
                    .map(str::to_owned)
            };
            doc.key == id
                || doc.together == id
                || issue(&id).is_some() && issue(&id) == issue(&doc.key)
        };
        let mut found: Vec<(&Doc, usize, i64)> = Vec::new();
        for row in query(&index, sql, &[&id, &below, &after])? {
            let number = |name: &str| row[name].as_i64().unwrap_or(0);
            if let Some(doc) = docs.get(&number("doc")).filter(|d| !own(d)) {
                found.push((doc, number("line") as usize, number("places")));
            }
        }
        // Of the three languages one, as in a search.
        found.sort_by_key(|(d, ..)| {
            (
                d.together.clone(),
                d.lang.as_deref() != Some("en"),
                d.key.clone(),
            )
        });
        found.dedup_by(|a, b| a.0.together == b.0.together);
        found.sort_by_key(|(d, ..)| (std::cmp::Reverse(d.at), d.key.clone()));
        let count = found.len();
        found.truncate(most);
        let mut reading = Reading::new(self)?;
        reading.prepare(found.iter().map(|(d, ..)| *d))?;
        let mut named = Vec::new();
        for (doc, line, places) in found {
            let words = reading.text(doc)?.and_then(|t| {
                let words = t.lines(line, line).next()?;
                let at = words.find(&id).unwrap_or(0);
                Some(super::words::around(words, at, LINE))
            });
            named.push(json!({
                "id": doc.key, "what": doc.kind, "title": doc.label, "state": doc.state, "at": doc.at,
                "line": line, "text": words, "places": places,
            }));
        }
        Ok(json!({ "id": id, "title": title, "count": count, "named": named }))
    }

    /// The full name and the title of what a question is about.
    fn known_name(&self, index: &Connection, of: &str) -> Result<(String, Value)> {
        let of = of.trim().trim_start_matches("./");
        let dashed = sources::id_of_today(of);
        let sql = "SELECT id FROM item WHERE id = ?1";
        let there = query(&self.database()?, sql, &[&dashed])?;
        if !there.is_empty() {
            let row = query(index, "SELECT label FROM doc WHERE key = ?1", &[&dashed])?.pop();
            return Ok((dashed, row.map_or(Value::Null, |r| r["label"].clone())));
        }
        let long = format!(".claude/ledger/{of}");
        let sql = "SELECT key, label FROM doc WHERE key IN (?1, ?2)";
        if let Some(row) = query(index, sql, &[&of, &long])?.pop() {
            return Ok((
                row["key"].as_str().unwrap_or_default().to_owned(),
                row["label"].clone(),
            ));
        }
        let sql = "SELECT d.key FROM part p JOIN doc d ON d.number = p.doc WHERE p.kind = 'row' AND p.heading = ?1 AND d.kind = 'design'";
        if let Some(row) = query(index, sql, &[&of])?.pop() {
            return Ok((of.to_owned(), row["key"].clone()));
        }
        Err(Refusal::new(Code::NotFound, format!("{of} is not known.")))
    }

    /// The tasks and deliveries which these texts name and which are not there.
    pub fn unknown<'t>(&self, texts: impl Iterator<Item = &'t str>) -> Result<Vec<String>> {
        let mut names: Vec<_> = texts
            .flat_map(|t| super::names::in_text(t, None))
            .map(|(name, _)| name)
            .filter(|n| {
                let mut signs = n.bytes();
                matches!(signs.next(), Some(b'T' | b'B'))
                    && signs.next().is_some_and(|b| b.is_ascii_digit())
            })
            .collect();
        names.sort();
        names.dedup();
        if names.is_empty() {
            return Ok(names);
        }
        let database = self.database()?;
        let mut unknown = Vec::new();
        for name in names {
            if query(&database, "SELECT 1 AS x FROM item WHERE id = ?1", &[&name])?.is_empty() {
                unknown.push(name);
            }
        }
        Ok(unknown)
    }
}

/// Which texts are asked for.
#[derive(Default)]
struct Filter {
    what: Option<String>,
    space: Option<String>,
    /// These texts, by their keys.
    keys: Option<HashSet<String>>,
    /// All of `keys` are one text: each place in it is a hit.
    one: bool,
    lang: Option<String>,
    since: Option<i64>,
}

impl Filter {
    fn of(index: &Connection, question: &Question) -> Result<Filter> {
        let mut filter = Filter {
            what: question.what.clone(),
            lang: question.lang.clone(),
            ..Filter::default()
        };
        for (given, known) in [(&question.kind, &GROUPS[..]), (&filter.what, &WHAT)] {
            if let Some(given) = given.as_deref().filter(|g| !known.contains(g)) {
                return Err(bad(format!("{given} is no kind: {}.", known.join(", "))));
            }
        }
        if let Some(lang) = &filter.lang
            && !["en", "zh", "ja"].contains(&lang.as_str())
        {
            return Err(bad(format!(
                "{lang} is no language of the docs: en, zh, ja."
            )));
        }
        if let Some(day) = &question.since {
            let row = query(
                index,
                "SELECT unixepoch(?1, 'utc') AS at WHERE ?1 GLOB '????-??-??'",
                &[day],
            )?
            .pop();
            let at = row.and_then(|r| r["at"].as_i64());
            filter.since = Some(at.ok_or_else(|| bad(format!("{day} is no day: 2026-12-30.")))?);
        }
        let Some(within) = question.within.as_deref() else {
            return Ok(filter);
        };
        if let Some((space, _)) = SPACES
            .iter()
            .find(|(s, name)| [*s, *name].contains(&within))
        {
            filter.space = Some((*space).to_owned());
            return Ok(filter);
        }
        let paths = [
            within.trim_end_matches('/').to_owned(),
            format!(".claude/ledger/{}", within.trim_end_matches('/')),
        ];
        let rows = query(index, "SELECT key, together FROM doc", &[])?;
        let inside = |key: &str| {
            let below = |p: &String| {
                key == p
                    || key
                        .strip_prefix(p.as_str())
                        .is_some_and(|r| r.starts_with('/'))
            };
            // Of a task also its study, of a delivery its cases: B308-docs-notes.md.
            let of_item = name_in_title(key)
                .strip_prefix(within)
                .is_some_and(|r| r.is_empty() || r.starts_with('-'));
            paths.iter().any(below) || of_item
        };
        let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        let found: Vec<_> = rows
            .iter()
            .map(|r| (text(&r["key"]), text(&r["together"])))
            .filter(|(key, together)| inside(key) || inside(together))
            .collect();
        if found.is_empty() {
            let spaces: Vec<_> = SPACES.iter().map(|(s, _)| *s).collect();
            return Err(bad(format!(
                "There is no {within}: give a space ({}), an id or a path.",
                spaces.join(", ")
            )));
        }
        filter.one = found.iter().all(|(_, together)| *together == found[0].1);
        filter.keys = Some(found.into_iter().map(|(key, _)| key).collect());
        Ok(filter)
    }

    fn docs(&self, index: &Connection) -> Result<HashMap<i64, Doc>> {
        let sql = "SELECT * FROM doc WHERE (?1 IS NULL OR space = ?1) AND (?2 IS NULL OR lang = ?2) AND (?3 IS NULL OR at >= ?3)";
        let rows = query(index, sql, &[&self.space, &self.lang, &self.since])?;
        let words = |v: &Value| v.as_str().map(str::to_owned);
        let text = |v: &Value| words(v).unwrap_or_default();
        // A sprint is no issue: only who asks for it gets it.
        let sprints = self.keys.is_some() || self.what.as_deref() == Some("sprint");
        Ok(rows
            .iter()
            .map(|r| {
                let doc = Doc {
                    key: text(&r["key"]),
                    source: text(&r["source"]),
                    stamp: text(&r["stamp"]),
                    kind: text(&r["kind"]),
                    lang: words(&r["lang"]),
                    together: text(&r["together"]),
                    label: text(&r["label"]),
                    state: words(&r["state"]),
                    category: words(&r["category"]),
                    closed: r["closed"] == json!(1),
                    at: r["at"].as_i64(),
                };
                (r["number"].as_i64().unwrap_or(0), doc)
            })
            .filter(|(_, doc)| sprints || doc.kind != "sprint")
            .filter(|(_, doc)| self.keys.as_ref().is_none_or(|k| k.contains(&doc.key)))
            .collect())
    }
}

fn matching(index: &Connection, question: &str, kind: Option<&str>) -> Result<Vec<Part>> {
    let sql = "SELECT p.number, p.doc, bm25(words, 10.0, 4.0, 1.0) FROM words JOIN part p ON p.number = words.rowid JOIN doc d ON d.number = p.doc
               WHERE words MATCH ?1 AND (?2 IS NULL OR p.kind = ?2 OR d.kind = ?2)";
    let mut statement = index.prepare_cached(sql).map_err(internal)?;
    let parameters: [&dyn ToSql; 2] = [&question, &kind];
    let rows = statement
        .query_map(parameters, |r| {
            Ok(Part {
                number: r.get(0)?,
                doc: r.get(1)?,
                score: r.get(2)?,
            })
        })
        .map_err(internal)?;
    rows.collect::<std::result::Result<_, _>>()
        .map_err(internal)
}

/// One part of a text, with how many places the text has.
struct Hit {
    doc: Doc,
    part: i64,
    places: usize,
}

/// The best part of each text with how many it has. A doc is there once: in the language in which it fits best, and among
/// those which fit alike in the wanted one, then in Chinese.
fn one_of_each<'p>(
    ranked: &[(Rank, &'p Part)],
    docs: &HashMap<i64, Doc>,
    first: &str,
) -> Vec<(&'p Part, usize)> {
    let mut best = HashMap::<&str, (usize, (u8, usize))>::new();
    let mut counts = HashMap::<i64, usize>::new();
    for (n, (rank, part)) in ranked.iter().enumerate() {
        let count = counts.entry(part.doc).or_default();
        *count += 1;
        if *count > 1 {
            continue;
        }
        let doc = &docs[&part.doc];
        let order = [first, "zh", "en", "ja"]
            .iter()
            .position(|l| doc.lang.as_deref() == Some(*l));
        let new = (rank.0, order.unwrap_or(9));
        let had = best.entry(&doc.together).or_insert((n, new));
        if new < had.1 {
            *had = (n, new);
        }
    }
    let mut chosen: Vec<_> = best.into_values().map(|(n, _)| n).collect();
    chosen.sort_unstable();
    chosen
        .into_iter()
        .map(|n| (ranked[n].1, counts[&ranked[n].1.doc]))
        .collect()
}

/// The texts of one answer, each read once.
struct Reading<'s> {
    search: &'s Search,
    database: Connection,
    texts: HashMap<String, Option<Text>>,
}

impl Reading<'_> {
    fn new(search: &Search) -> Result<Reading<'_>> {
        Ok(Reading {
            search,
            database: search.database()?,
            texts: HashMap::new(),
        })
    }

    /// Those of git all at once: each question to it is a program.
    fn prepare<'d>(&mut self, docs: impl Iterator<Item = &'d Doc>) -> Result<()> {
        let mut of_git: Vec<_> = docs.filter(|d| d.source == "git").collect();
        of_git.dedup_by_key(|d| &d.key);
        let blobs: Vec<_> = of_git.iter().map(|d| d.stamp.as_str()).collect();
        // With git away the hits are told without their lines; `behind` says why.
        let contents = self
            .search
            .git()
            .contents(&blobs, &self.search.settings().hidden);
        let Ok(contents) = contents else {
            let none = of_git.iter().map(|d| (d.key.clone(), None));
            self.texts.extend(none);
            return Ok(());
        };
        for (doc, body) in of_git.iter().zip(contents) {
            let text = Text {
                body,
                ..Text::default()
            };
            self.texts.insert(doc.key.clone(), Some(text));
        }
        Ok(())
    }

    fn text(&mut self, doc: &Doc) -> Result<Option<&Text>> {
        if !self.texts.contains_key(&doc.key) {
            let hidden = &self.search.settings().hidden;
            let text = match doc.source.as_str() {
                "disk" => self.search.disk().text(&doc.key, hidden),
                _ => of_database(&self.database, &doc.key, hidden, &self.search.places.files)?,
            };
            self.texts.insert(doc.key.clone(), text);
        }
        Ok(self.texts[&doc.key].as_ref())
    }
}

/// The text of an issue or of a task.
pub(super) fn of_database(
    database: &Connection,
    key: &str,
    hidden: &Hidden,
    files: &Contents,
) -> Result<Option<Text>> {
    let issue = if sources::kind_of_item(key) == "task" {
        key.split('-').next().unwrap_or(key)
    } else {
        key
    };
    let texts = sources::item(database, issue, hidden, files)?;
    Ok(texts.into_iter().find(|t| t.key == key))
}

fn tell(index: &Connection, reading: &mut Reading<'_>, hit: &Hit, terms: &[Term]) -> Result<Value> {
    let doc = &hit.doc;
    let part = query(index, "SELECT * FROM part WHERE number = ?1", &[&hit.part])?
        .pop()
        .unwrap_or_default();
    let get = |name: &str| part.get(name).filter(|v| !v.is_null());
    let number = |name: &str| get(name).and_then(Value::as_i64).unwrap_or(1) as usize;
    let (from, to) = (number("from"), number("to"));
    let heading = get("heading").and_then(Value::as_str).unwrap_or_default();
    let (mut line, mut text, mut below_title) = (from, String::new(), true);
    if let Some(whole) = reading.text(doc)? {
        if let Some((n, words)) = best_line(whole.lines(from, to), terms, LINE) {
            line = from + n;
            let words = words.trim_start_matches('#').trim_start();
            // What the title or the heading says already is not said again.
            let said = [format!("{} {}", doc.key, doc.label), heading.to_owned()];
            if !said
                .iter()
                .any(|s| without_marks(s).contains(&without_marks(words)))
            {
                text = words.to_owned();
            }
        }
        // The first heading is the title of the page, and no place in it.
        let first = whole
            .body
            .lines()
            .position(|l| l.starts_with("# "))
            .map_or(0, |n| n + 1);
        below_title = from <= first && part.get("kind").is_none_or(Value::is_null);
    }
    Ok(json!({
        "id": doc.key, "title": doc.label, "state": doc.state, "category": doc.category, "place": [],
        "heading": Some(heading).filter(|h| !h.is_empty() && !below_title).map(without_marks), "text": text,
        "what": get("kind").and_then(Value::as_str).unwrap_or(&doc.kind), "line": line,
        "at": get("at").and_then(Value::as_i64).or(doc.at), "places": hit.places,
    }))
}

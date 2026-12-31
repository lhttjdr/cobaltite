//! One text, as little of it as is asked for: its headings, the lines below one of them, some lines, or all (15.6).

use super::find::of_database;
use super::sources::LEDGER;
use super::texts::{Division, Heading, Text, without_marks};
use super::words::one_form;
use super::{Search, sources, tree};
use crate::rows::query;
use crate::{Result, bad};
use pm_api::{Code, Refusal};
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap};

/// Pages changed last, and pages which name another one, in one answer.
const RECENT: usize = 20;
const NAMED: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub enum Wanted {
    Headings,
    Part(String),
    Lines(usize, usize),
    All,
}

impl Search {
    /// `of`: a path from the root of the repository, or below the ledger; or the id of a task, sprint or delivery.
    pub fn page(&self, of: &str, wanted: &Wanted) -> Result<Value> {
        let (text, source) = self.source(of)?;
        let source = if source == "git" {
            format!("{} {}", self.revision, short(&self.git().commit()?))
        } else {
            source.to_owned()
        };
        let kind = if source == "database" {
            sources::kind_of_item(&text.key)
        } else {
            sources::about(&text.key).kind
        };
        let mut page = json!({ "id": text.key, "title": text.title, "kind": kind, "source": source, "at": text.at, "lines": text.count() });
        let (from, to) = match wanted {
            Wanted::Headings => {
                let headings = text.named_headings();
                page["headings"] = headings
                    .iter()
                    .map(|h| json!({ "name": h.text, "level": h.level, "line": h.line }))
                    .collect();
                if sources::division(&text.key) == Division::Rows {
                    page["columns"] = json!(text.body.lines().next().unwrap_or_default());
                    let rows = [text.parts.first(), text.parts.last()];
                    page["rows"] = json!({ "count": text.parts.len(), "first": rows[0].map(|p| &p.heading), "last": rows[1].map(|p| &p.heading) });
                }
                return Ok(page);
            }
            Wanted::Part(heading) => part(&text, heading)?,
            Wanted::Lines(from, to) if *from >= 1 && from <= to => (*from, (*to).min(text.count())),
            Wanted::Lines(..) => return Err(bad("Lines are counted from 1 on: 40-90.")),
            Wanted::All => (1, text.count()),
        };
        if from > to {
            return Err(bad(format!("{} has {} lines.", text.key, text.count())));
        }
        let mut lines: Vec<_> = text.lines(from, to).collect();
        if matches!(wanted, Wanted::Part(_)) && sources::division(&text.key) == Division::Rows {
            lines.insert(0, text.body.lines().next().unwrap_or_default());
        }
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        page["from"] = json!(from);
        page["to"] = json!(to);
        page["text"] = json!(lines.join("\n"));
        Ok(page)
    }

    fn source(&self, of: &str) -> Result<(Text, &'static str)> {
        let of = of.trim().trim_start_matches("./");
        let hidden = &self.settings().hidden;
        if !of.contains('/')
            && let Some(text) = of_database(
                &self.database()?,
                &sources::id_of_today(of),
                hidden,
                &self.places.files,
            )?
        {
            return Ok((text, "database"));
        }
        let long = format!("{LEDGER}{of}");
        for path in [of, &long] {
            if self.disk().has(path) {
                if let Some(text) = self.disk().text(path, hidden) {
                    return Ok((text, "disk"));
                }
                continue;
            }
            let (git, commit) = (self.git(), self.git().commit()?);
            if let Some(blob) = git.file(&commit, path)? {
                let body = git.contents(&[&blob], hidden)?.remove(0);
                return Ok((Text::of_file(path, body, sources::division(path)), "git"));
            }
        }
        Err(Refusal::new(
            Code::NotFound,
            format!(
                "{of} is no text which is shown here: docs/, design/, .claude/rules/, .claude/skills/, and of the ledger studies/, it/, found.md and estimates.md."
            ),
        ))
    }

    /// The spaces with their trees, and which pages were changed last.
    pub fn spaces(&self) -> Result<Value> {
        let index = self.reader()?;
        let (paths, spaces) = self.spaces_of(&index)?;
        let mut known = self.known(&index)?;
        known.retain(|k| {
            k.at.is_some() && k.path.ends_with(".md") && paths.get(&k.together) == Some(&k.path)
        });
        known.sort_by_key(|k| (std::cmp::Reverse(k.at), k.path.clone()));
        let (settings, issues) = (self.settings(), self.issues()?);
        let recent: Vec<_> = known
            .iter()
            .map(|k| (k, tree::place(&spaces, &k.path)))
            .filter(|(_, place)| !place.is_empty())
            .take(RECENT)
            .map(|(k, place)| json!({ "path": k.path, "label": settings.tree.label(&k.path, &k.together, &k.title, &issues), "at": k.at, "place": place }))
            .collect();
        Ok(
            json!({ "spaces": spaces, "recent": recent, "main": short(&settings.commit), "whole": self.whole.load(std::sync::atomic::Ordering::Relaxed), "behind": self.told_behind() }),
        )
    }

    /// A page as the screens show it: the whole text, where it comes from, what it names and what names it.
    pub fn whole_page(&self, of: &str) -> Result<Value> {
        let (text, source) = self.source(of)?;
        if source == "database" {
            return Err(Refusal::new(
                Code::NotFound,
                format!("{of} is an issue or a task, and no page."),
            ));
        }
        let (index, settings, issues) = (self.reader()?, self.settings(), self.issues()?);
        let (git, path, about) = (self.git(), text.key.as_str(), sources::about(&text.key));
        let label = |path: &str, together: &str, title: &str| {
            settings.tree.label(path, together, title, &issues)
        };
        let (paths, spaces) = self.spaces_of(&index)?;
        let place = match tree::place(&spaces, path) {
            place if place.is_empty() => paths
                .get(&about.together)
                .map_or(place, |p| tree::place(&spaces, p)),
            place => place,
        };
        let known: HashMap<_, _> = self
            .known(&index)?
            .into_iter()
            .map(|k| (k.path.clone(), k))
            .collect();
        let at = text.at.or(known.get(path).and_then(|k| k.at));
        let change = git.last_change(&settings.commit, path)?;
        let dirty = source == "disk"
            && git.file_anywhere(&settings.commit, path)? != self.disk().blob(path, &git);

        let names: BTreeSet<&str> = text.names.iter().map(|(name, _)| name.as_str()).collect();
        let own = path
            .rsplit('/')
            .next()
            .and_then(|n| n.split(['-', '.']).next());
        let named: BTreeSet<&str> = names
            .iter()
            .copied()
            .chain(own)
            .map(|n| n.split('-').next().unwrap_or(n))
            .collect();
        let named = named.iter().filter_map(|id| {
            let issue = issues.get(*id)?;
            Some(json!({ "id": id, "title": issue.title, "state": issue.state, "category": issue.category }))
        });
        let pages: Vec<_> = names.iter().filter(|n| known.contains_key(**n)).collect();
        let mut rows = Map::new();
        for name in &names {
            let sql = "SELECT d.key FROM part p JOIN doc d ON d.number = p.doc WHERE p.kind = 'row' AND p.heading = ?1 AND d.kind = 'design'";
            if let Some(row) = query(&index, sql, &[name])?
                .pop()
                .filter(|r| r["key"] != path)
            {
                rows.insert((*name).to_owned(), row["key"].clone());
            }
        }
        let languages: Vec<_> = known
            .values()
            .filter(|k| k.together == about.together && k.path != path)
            .collect();
        let mut others = json!(
            languages
                .iter()
                .map(|k| json!({ "lang": k.lang, "path": k.path }))
                .collect::<Vec<_>>()
        );
        others
            .as_array_mut()
            .into_iter()
            .for_each(|l| l.sort_by_key(|o| o["path"].to_string()));

        // By the path of any of its languages, in the texts which the tree has.
        let mut naming = HashMap::<&str, i64>::new();
        for same in languages.iter().map(|k| k.path.as_str()).chain([path]) {
            let sql = "SELECT d.key, min(n.line) AS line FROM named n JOIN doc d ON d.number = n.doc WHERE n.name = ?1 AND d.source <> 'database' GROUP BY d.key";
            for row in query(&index, sql, &[&same])? {
                let Some(from) = row["key"].as_str().and_then(|k| known.get(k)) else {
                    continue;
                };
                if from.together != about.together && paths.get(&from.together) == Some(&from.path)
                {
                    let line = row["line"].as_i64().unwrap_or(0);
                    naming
                        .entry(&from.path)
                        .and_modify(|l| *l = line.min(*l))
                        .or_insert(line);
                }
            }
        }
        let mut naming: Vec<_> = naming
            .into_iter()
            .map(|(path, line)| (&known[path], line))
            .collect();
        naming.sort_by_key(|(k, _)| (std::cmp::Reverse(k.at), k.path.clone()));
        let count = naming.len();
        naming.truncate(NAMED);
        let naming: Vec<_> = naming
            .iter()
            .map(|(k, line)| json!({ "path": k.path, "label": label(&k.path, &k.together, &k.title), "line": line, "at": k.at }))
            .collect();

        let (about_it, body) = front_matter(&text.body);
        Ok(json!({
            "id": path, "title": label(path, &about.together, &text.title), "headline": text.title, "lang": about.lang, "source": source,
            "at": at, "main": short(&settings.commit),
            "change": change.map(|(commit, at, what)| json!({ "commit": commit, "at": at, "subject": settings.hidden.mask(what) })),
            "dirty": dirty, "place": place, "about": about_it, "text": body, "languages": others,
            "issues": named.collect::<Vec<_>>(), "pages": pages, "rows": rows, "named": naming, "named_count": count,
        }))
    }
}

/// A place in a page: its heading, and the end of the address which leads to it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub heading: Option<String>,
    pub anchor: Option<String>,
}

impl Search {
    /// The pages which the tree has, in all their languages: path -> what it is called.
    pub(crate) fn pages(&self) -> Result<HashMap<String, String>> {
        let index = self.reader()?;
        let (paths, spaces) = self.spaces_of(&index)?;
        let (settings, issues) = (self.settings(), self.issues()?);
        let known = self.known(&index)?.into_iter();
        let shown = known.filter(|k| {
            paths
                .get(&k.together)
                .is_some_and(|p| !tree::place(&spaces, p).is_empty())
        });
        Ok(shown
            .map(|k| {
                let label = settings.tree.label(&k.path, &k.together, &k.title, &issues);
                (k.path, label)
            })
            .collect())
    }

    /// The table of cases which has a row.
    pub(crate) fn row(&self, id: &str) -> Result<Option<String>> {
        let sql = "SELECT d.key FROM part p JOIN doc d ON d.number = p.doc WHERE p.kind = 'row' AND p.heading = ?1 AND d.kind = 'design'";
        let row = query(&self.reader()?, sql, &[&id])?.pop();
        Ok(row.and_then(|r| r["key"].as_str().map(str::to_owned)))
    }

    /// Where a line stands: below which heading, or in which row.
    pub(crate) fn place_of_line(&self, path: &str, line: usize) -> Result<Option<Page>> {
        let (text, _) = self.source(path)?;
        if sources::division(path) == Division::Rows {
            let row = text
                .lines(line, line)
                .next()
                .and_then(|l| l.split('\t').next());
            let row = row.filter(|r| !r.is_empty()).map(str::to_owned);
            return Ok(Some(Page {
                heading: row.clone(),
                anchor: row,
            }));
        }
        let mut seen = HashMap::<String, usize>::new();
        let mut last = None;
        for heading in text.headings.iter().take_while(|h| h.line <= line) {
            let words = without_marks(&heading.text);
            let slug = slug(&words);
            let count = seen.entry(slug.clone()).or_default();
            let anchor = if *count == 0 {
                slug
            } else {
                format!("{slug}-{count}")
            };
            *count += 1;
            last = Some(Page {
                heading: Some(words),
                anchor: Some(anchor),
            });
        }
        Ok(last)
    }

    /// Does a text which is searched have this name, as a whole word?
    pub(crate) fn is_named(&self, name: &str) -> Result<bool> {
        let index = self.reader()?;
        let form = format!("\"{}\"", one_form(name));
        let sql = "SELECT DISTINCT d.key FROM words JOIN part p ON p.number = words.rowid JOIN doc d ON d.number = p.doc WHERE words MATCH ?1 AND d.source <> 'database' LIMIT 50";
        for row in query(&index, sql, &[&form])? {
            let Some(key) = row["key"].as_str() else {
                continue;
            };
            if self
                .source(key)
                .is_ok_and(|(t, _)| crate::leads::has_word(&t.body, name))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// As GitHub names a heading, and `markdown.tsx` with it. A link in it is its words.
fn slug(heading: &str) -> String {
    let small = heading.trim().to_lowercase();
    let stays = |c: &char| c.is_alphanumeric() || matches!(c, '_' | '-' | ' ');
    small
        .chars()
        .filter(stays)
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn short(commit: &str) -> &str {
    &commit[..commit.len().min(10)]
}

/// The description of a skill, and the text behind its head.
fn front_matter(body: &str) -> (Option<String>, &str) {
    let Some((head, rest)) = body
        .strip_prefix("---\n")
        .and_then(|b| b.split_once("\n---\n"))
    else {
        return (None, body);
    };
    let about = head.lines().find_map(|l| l.strip_prefix("description:"));
    (about.map(|a| a.trim().trim_matches('"').to_owned()), rest)
}

/// The lines below a heading. Its words are compared without signs; the beginning or a part of it is enough when there is
/// only one such heading.
fn part(text: &Text, wanted: &str) -> Result<(usize, usize)> {
    if sources::division(&text.key) == Division::Rows {
        let row = text.parts.iter().find(|p| p.heading == wanted);
        return row
            .map(|p| (p.from, p.to))
            .ok_or_else(|| not_there(text, wanted, &[]));
    }
    let named = text.named_headings();
    let is = |heading: &str| one_form(heading) == one_form(wanted);
    // Two have the same words: none is given, both are named. With its number each is one.
    let same: Vec<_> = (0..named.len())
        .filter(|n| is(&text.headings[*n].text))
        .collect();
    let numbered: Vec<_> = (0..named.len())
        .filter(|n| named[*n].text == wanted && wanted.ends_with(')'))
        .collect();
    let found = match (&same[..], &numbered[..]) {
        (_, [one]) if same.is_empty() => vec![*one],
        ([], _) => (0..named.len())
            .filter(|n| {
                let words = one_form(wanted);
                !words.is_empty() && one_form(&named[*n].text).contains(&words)
            })
            .collect(),
        _ => same,
    };
    match found[..] {
        [one] => Ok((text.headings[one].line, text.end_of(one))),
        [] => Err(not_there(text, wanted, &[])),
        _ => {
            let several: Vec<_> = found.iter().map(|n| &named[*n]).collect();
            Err(not_there(text, wanted, &several))
        }
    }
}

fn not_there(text: &Text, wanted: &str, several: &[&Heading]) -> Refusal {
    if several.is_empty() {
        return Refusal::new(
            Code::NotFound,
            format!(
                "{} has no \"{wanted}\"; pm page {} tells what it has.",
                text.key, text.key
            ),
        );
    }
    let mut refusal = bad(format!(
        "{} has {} headings \"{wanted}\": name one of them, or its lines.",
        text.key,
        several.len()
    ));
    refusal.details = several
        .iter()
        .take(20)
        .map(|h| format!("line {}: {}", h.line, h.text))
        .collect();
    refusal
}

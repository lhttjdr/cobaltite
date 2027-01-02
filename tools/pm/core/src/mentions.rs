//! The one `@` scanner of the service (DESIGN.md, 16.4). Comments of later slices call the same.

use crate::permissions::Roles;
use crate::rows::Tx;
use crate::work::text;
use crate::Result;
use pm_api::{Code, Refusal};
use serde_json::json;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strictness {
    Strict,
    Loose,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    User(String),
    Role(String),
    Item(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    pub word: String,
    pub target: Target,
    pub first: usize,
    pub last: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scanned {
    pub text: String,
    pub mentions: Vec<Mention>,
}

const HUMAN: &str = crate::workflow::HUMAN;

struct Known {
    words: Vec<(String, Target)>,
    left: HashMap<String, String>,
}

impl Known {
    fn of(tx: &Tx<'_>, roles: &Roles) -> Result<Known> {
        let mut words = vec![
            ("user".to_owned(), Target::User(HUMAN.into())),
            ("用户".to_owned(), Target::User(HUMAN.into())),
        ];
        let mut left = HashMap::new();
        for row in tx.query("SELECT id, name, active FROM user WHERE kind = 'agent'", &[])? {
            let (id, name) = (text(&row, "id"), text(&row, "name"));
            if row["active"] != json!(1) {
                left.insert(id.to_owned(), name.to_owned());
            }
            for word in [id, name] {
                words.push((word.to_owned(), Target::User(id.into())));
            }
        }
        for (name, role) in &roles.role {
            let one = if role.single {
                crate::people::of_single(tx, name)?
            } else {
                None
            };
            let target = one.map_or_else(|| Target::Role(name.clone()), Target::User);
            for word in [name, &role.label] {
                words.push((word.clone(), target.clone()));
            }
            if role.single {
                words.push((role.short.clone(), target));
            }
        }
        words.sort_by_key(|(w, _)| std::cmp::Reverse(w.chars().count()));
        Ok(Known { words, left })
    }

    fn find(&self, rest: &str) -> Option<(&str, Target)> {
        let fits = |w: &str| {
            let Some(behind) = rest.strip_prefix(w) else {
                return false;
            };
            !w.ends_with(|c: char| c.is_ascii_alphanumeric()) || !behind.starts_with(goes_on)
        };
        let found = self.words.iter().find(|(w, _)| fits(w))?;
        Some((&found.0, found.1.clone()))
    }
}

fn goes_on(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

/// `T1213`, `T1213-3`, `B309`
pub(crate) fn item_word(rest: &str) -> Option<&str> {
    let end = rest.find(|c| !goes_on(c)).unwrap_or(rest.len());
    let word = rest[..end].trim_end_matches('-');
    let digits = word.strip_prefix(['T', 'B'])?;
    let good = digits.len() >= 3
        && digits.starts_with(|c: char| c.is_ascii_digit())
        && digits.bytes().all(|b| b.is_ascii_digit() || b == b'-');
    good.then_some(word)
}

/// Code spans (matching runs of backticks, in one line or a fence) and quoted lines (`> …`).
fn silent(words: &str) -> Vec<std::ops::Range<usize>> {
    let mut found = Vec::new();
    let mut fence: Option<usize> = None;
    let mut at = 0;
    for line in words.split_inclusive('\n') {
        let (begin, end) = (at, at + line.len());
        at = end;
        let bare = line.trim_start();
        if bare.starts_with("```") {
            fence = match fence {
                Some(from) => {
                    found.push(from..end);
                    None
                }
                None => Some(begin),
            };
            continue;
        }
        if bare.starts_with('>') {
            found.push(begin..end);
            continue;
        }
        let mut rest = begin;
        let run = |from: usize| {
            let first = from + words[from..end].find('`')?;
            let long = words[first..end].bytes().take_while(|b| *b == b'`').count();
            Some((first, long))
        };
        while let Some((first, long)) = run(rest) {
            let mut look = first + long;
            rest = look;
            while let Some((next, other)) = run(look) {
                look = next + other;
                if other == long {
                    found.push(first..look);
                    rest = look;
                    break;
                }
            }
        }
    }
    found
}

fn unknown(word: &str) -> Refusal {
    Refusal::new(
        Code::NotFound,
        format!(
            "Nobody is called @{word}. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks."
        ),
    )
}

pub(crate) fn scan(tx: &Tx<'_>, roles: &Roles, words: &str, strictness: Strictness) -> Result<Scanned> {
    let (mut said, mut found): (String, Vec<Mention>) = (String::new(), Vec::new());
    let mut known: Option<Known> = None;
    let silent = silent(words);
    let mut before = ' ';
    let mut rest = words;
    while let Some(c) = rest.chars().next() {
        let at = words.len() - rest.len();
        rest = &rest[c.len_utf8()..];
        said.push(c);
        let begins =
            c == '@' && !silent.iter().any(|s| s.contains(&at)) && !before.is_ascii_alphanumeric() && before != '@';
        before = c;
        if !begins || rest.starts_with(|c: char| c.is_whitespace() || c == '@') || rest.is_empty() {
            continue;
        }
        if known.is_none() {
            known = Some(Known::of(tx, roles)?);
        }
        let known = known.as_ref().expect("it was made");
        let strict = strictness == Strictness::Strict;
        let word_start = at + 1;
        let parsed: Option<(String, usize, Target)> =
            if let Some(word) = item_word(rest) {
                let there = tx.row("item", json!({ "id": word }))?.is_some();
                if there {
                    Some((word.to_owned(), word.len(), Target::Item(word.into())))
                } else if strict {
                    return Err(Refusal::new(
                        Code::NotFound,
                        format!("@{word}: there is no {word}."),
                    ));
                } else {
                    None
                }
            } else if let Some((word, target)) = known.find(rest) {
                if let Target::User(id) = &target
                    && let Some(name) = known.left.get(id)
                {
                    if strict {
                        return Err(Refusal::new(
                            Code::UserRetired,
                            format!("@{word}: {name} has left."),
                        ));
                    }
                    None
                } else {
                let id = match &target {
                    Target::User(id) if id == HUMAN => "user",
                    Target::User(id) | Target::Role(id) | Target::Item(id) => id,
                };
                let kept = if word.is_ascii() { word } else { id };
                Some((kept.to_owned(), word.len(), target))
                }
            } else if strict {
                let end =
                    rest.find(|c: char| c.is_whitespace() || (c.is_ascii_punctuation() && !goes_on(c)));
                let word: String = rest[..end.unwrap_or(rest.len())].chars().take(20).collect();
                return Err(unknown(&word));
            } else {
                None
            };
        let Some((kept_word, length, target)) = parsed else {
            continue;
        };
        let mentioned_word: String = rest[..length].to_owned();
        said.push_str(&kept_word);
        rest = &rest[length..];
        if kept_word.is_ascii() && rest.starts_with(goes_on) {
            said.push(' ');
        }
        found.push(Mention {
            word: mentioned_word,
            target,
            first: word_start,
            last: word_start + length,
        });
    }
    Ok(Scanned { text: said, mentions: found })
}

/// A convenience for tests: scan against a connection with no outside.
pub fn scan_connection(connection: &rusqlite::Connection, roles: &Roles, words: &str, strictness: Strictness) -> Result<Scanned> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, 0)?;
    scan(&tx, roles, words, strictness)
}

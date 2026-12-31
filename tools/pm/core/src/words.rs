//! Words which must not reach the public repository, and tokens (DESIGN.md, 3.4).

use crate::rows::Tx;
use crate::{Result, internal};
use pm_api::{Code, Refusal, Request};
use serde_json::Value;

pub(crate) const TOKEN_LETTERS: usize = 24;

/// Is there a token in the text? `R0412.` and 24 small letters and digits.
pub(crate) fn token_in(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let count =
        |from: usize, is: fn(&u8) -> bool| bytes[from..].iter().take_while(|b| is(b)).count();
    text.match_indices('R').find_map(|(at, _)| {
        let digits = count(at + 1, u8::is_ascii_digit);
        let dot = at + 1 + digits;
        if digits < 4 || bytes.get(dot) != Some(&b'.') {
            return None;
        }
        let letters = count(dot + 1, |b| b.is_ascii_lowercase() || b.is_ascii_digit());
        (letters >= TOKEN_LETTERS).then(|| &text[at..dot + 1 + TOKEN_LETTERS])
    })
}

fn same_form(text: &str) -> String {
    text.to_lowercase()
        .replace('\u{2019}', "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn has(text: &str, word: &str) -> bool {
    let inside = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    text.match_indices(word).any(|(at, _)| {
        !inside(text[..at].chars().next_back()) && !inside(text[at + word.len()..].chars().next())
    })
}

fn texts<'v>(value: &'v Value, found: &mut Vec<&'v str>) {
    match value {
        Value::String(s) => found.push(s),
        Value::Array(a) => a.iter().for_each(|v| texts(v, found)),
        Value::Object(o) => o.values().for_each(|v| texts(v, found)),
        _ => {}
    }
}

pub(crate) fn check(tx: &Tx<'_>, request: &Request) -> Result<()> {
    if matches!(
        request,
        Request::LoadRoles { .. }
            | Request::LoadTemplate { .. }
            | Request::LoadWords { .. }
            | Request::LoadWorkflow { .. }
    ) {
        return Ok(());
    }
    let refuse = |what: &str| {
        Err(Refusal::new(
            Code::PrivateText,
            format!("Take this out first, the repository is public: \"{what}\"."),
        ))
    };
    let value = serde_json::to_value(request).map_err(internal)?;
    let mut found = Vec::new();
    texts(&value, &mut found);
    if let Some(token) = found.iter().find_map(|t| token_in(t)) {
        // Not the token itself: the message can be kept somewhere.
        return refuse(&format!(
            "{}.…, a token",
            token.split('.').next().unwrap_or_default()
        ));
    }
    if found.iter().any(|t| crate::hidden::is_in(t)) {
        return refuse(
            "▇▇▇, the sign in the place of a hidden word: with it the old text would be lost",
        );
    }
    let list = listed(tx)?;
    let texts: Vec<_> = found.iter().map(|t| same_form(t)).collect();
    match list.iter().find(|word| texts.iter().any(|t| has(t, word))) {
        Some(word) => refuse(word),
        None => Ok(()),
    }
}

/// The words of `private-words.txt`, in the form in which they are compared.
pub(crate) fn listed(tx: &Tx<'_>) -> Result<Vec<String>> {
    listed_in(tx.connection())
}

pub(crate) fn listed_in(connection: &rusqlite::Connection) -> Result<Vec<String>> {
    let list = crate::rows::query(
        connection,
        "SELECT text FROM setting WHERE name = 'private-words' ORDER BY version DESC LIMIT 1",
        &[],
    )?
    .pop();
    let list = list
        .as_ref()
        .and_then(|r| r["text"].as_str())
        .unwrap_or_default();
    Ok(list
        .lines()
        .map(str::trim)
        .filter(|w| !w.is_empty() && !w.starts_with('#'))
        .map(same_form)
        .collect())
}

/// The first private word of each old text: they are told, not refused, since the texts are public already.
pub(crate) fn in_texts<'t>(
    tx: &Tx<'_>,
    texts: impl Iterator<Item = (&'t String, String)>,
) -> Result<Vec<(String, String)>> {
    let list = listed(tx)?;
    let first = |text: &str| list.iter().find(|w| has(text, w)).cloned();
    Ok(texts
        .filter_map(|(name, text)| Some((name.clone(), first(&same_form(&text))?)))
        .collect())
}

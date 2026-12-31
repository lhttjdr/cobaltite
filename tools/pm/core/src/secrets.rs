//! Tokens, keys and private words in a text: where they stand and of what kind (DESIGN.md, 3.4 and 4.9). Never the word itself.

use crate::words::token_in;
use std::ops::Range;

pub(crate) const WORD: &str = "a private word";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub kind: &'static str,
    pub at: Range<usize>,
}

impl Found {
    /// The first line is 1.
    pub fn line(&self, text: &str) -> usize {
        text.as_bytes()[..self.at.start]
            .iter()
            .filter(|b| **b == b'\n')
            .count()
            + 1
    }
}

fn run(bytes: &[u8], from: usize, is: impl Fn(u8) -> bool) -> usize {
    bytes[from..].iter().take_while(|b| is(**b)).count()
}

/// Begins with one of these words, which stands alone, and has at least so many of these letters behind it.
fn prefixed(
    text: &str,
    kind: &'static str,
    prefixes: &[&str],
    least: usize,
    is: fn(u8) -> bool,
    found: &mut Vec<Found>,
) {
    let bytes = text.as_bytes();
    for prefix in prefixes {
        for (at, _) in text.match_indices(prefix) {
            let from = at + prefix.len();
            let letters = run(bytes, from, is);
            if letters >= least && (at == 0 || !bytes[at - 1].is_ascii_alphanumeric()) {
                found.push(Found {
                    kind,
                    at: at..from + letters,
                });
            }
        }
    }
}

/// `name`, then what stands between a name and its value, then a value.
fn named(
    text: &str,
    kind: &'static str,
    name: &str,
    between: fn(u8) -> bool,
    value: fn(&[u8], usize) -> usize,
    found: &mut Vec<Found>,
) {
    let (bytes, small) = (text.as_bytes(), text.to_ascii_lowercase());
    for (at, _) in small.match_indices(name) {
        let from = at + name.len();
        let from = from + run(bytes, from, between);
        let length = value(bytes, from);
        if length > 0 {
            found.push(Found {
                kind,
                at: from..from + length,
            });
        }
    }
}

/// What stands behind `Authorization:`, when it is more than an example: `Bearer {token}` is none.
fn credentials(bytes: &[u8], from: usize) -> usize {
    let is = |b: u8| b.is_ascii_alphanumeric() || b"-._~+/=".contains(&b);
    let first = run(bytes, from, is);
    let word = bytes[from..from + first].to_ascii_lowercase();
    let scheme = matches!(word.as_slice(), b"bearer" | b"basic" | b"token");
    let space = if scheme {
        run(bytes, from + first, |b| b == b' ')
    } else {
        0
    };
    let second = if space > 0 {
        run(bytes, from + first + space, is)
    } else {
        0
    };
    let letters = if scheme { second } else { first };
    if letters >= 8 {
        first + space + second
    } else {
        0
    }
}

fn private_keys(text: &str, found: &mut Vec<Found>) {
    for (at, begin) in text.match_indices("-----BEGIN ") {
        let line = text[at..].lines().next().unwrap_or_default();
        let Some(name) = line[begin.len()..].split("-----").next() else {
            continue;
        };
        if !name.ends_with("PRIVATE KEY") || line.len() < begin.len() + name.len() + 5 {
            continue;
        }
        let end = format!("-----END {name}-----");
        let to = text[at..]
            .find(&end)
            .map_or(text.len(), |n| at + n + end.len());
        found.push(Found {
            kind: "a private key",
            at: at..to,
        });
    }
}

/// What can stand at the end of a line and at the begin of the next one between two words which belong together: the signs of a
/// difference, of comments, quotations, lists and tables, and those with which a text in a program goes on.
fn is_mark(letter: char) -> bool {
    "+->#/*!;|\"'\\&%:=~".contains(letter)
}

pub(crate) fn is_between(letter: char) -> bool {
    letter.is_whitespace() || is_mark(letter)
}

/// Letters and marks up to where the next word of a phrase can begin. `line`: only over the end of a line.
fn gap(text: &str, from: usize, line: bool) -> usize {
    let run = |from: usize, is: &dyn Fn(char) -> bool| {
        let rest = &text[from..];
        from + rest.find(|c| !is(c)).unwrap_or(rest.len())
    };
    let spaces = run(from, &char::is_whitespace);
    let marks = run(from, &|c| c != '\n' && is_between(c));
    if text[marks..].starts_with('\n') {
        return run(marks, &is_between);
    }
    if text[from..spaces].contains('\n') {
        return run(spaces, &is_between);
    }
    if line { from } else { spaces }
}

/// Where a private phrase which begins here ends. It is the same in other letters, with other spaces, and over the end of a line.
fn phrase_at(text: &str, from: usize, phrase: &str) -> Option<usize> {
    let mut at = from;
    for wanted in phrase.chars() {
        if wanted == ' ' {
            let next = gap(text, at, false);
            if next == at {
                return None;
            }
            at = next;
            continue;
        }
        let is_it = |at: usize| {
            let letter = text[at..].chars().next()?;
            let same = letter == wanted
                || letter == '\u{2019}' && wanted == '\''
                || letter.to_lowercase().eq([wanted]);
            same.then_some(at + letter.len_utf8())
        };
        // `foo-bar` can be parted behind its sign.
        let parted = |at: usize| (at > from).then(|| gap(text, at, true)).filter(|n| *n > at);
        at = match is_it(at) {
            Some(next) => next,
            None if !text[from..at].ends_with(char::is_alphanumeric) => {
                parted(at).and_then(is_it)?
            }
            None => return None,
        };
    }
    Some(at)
}

/// Each place of a private phrase, as whole words. `phrase`: in the form of `words::same_form`.
fn phrases<'t>(text: &'t str, phrase: &'t str) -> impl Iterator<Item = Range<usize>> + 't {
    let first = phrase.chars().next();
    let inside = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let begins = move |letter: char| {
        first.is_some_and(|f| {
            letter == f || letter == '\u{2019}' && f == '\'' || letter.to_lowercase().eq([f])
        })
    };
    text.char_indices()
        .filter(move |(_, letter)| begins(*letter))
        .filter(move |(at, _)| !inside(text[..*at].chars().next_back()))
        .filter_map(move |(at, _)| Some(at..phrase_at(text, at, phrase)?))
        .filter(move |place| !inside(text[place.end..].chars().next()))
}

pub(crate) fn has_phrase(text: &str, phrase: &str) -> bool {
    phrases(text, phrase).next().is_some()
}

/// All of them, in the order of the text; none lies in another. `words`: the private ones, in the form of `words::same_form`.
pub(crate) fn find(text: &str, words: &[String]) -> Vec<Found> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(token) = token_in(&text[from..]) {
        let at = from + (token.as_ptr() as usize - text[from..].as_ptr() as usize);
        let letters = run(text.as_bytes(), at + token.len(), |b| {
            b.is_ascii_lowercase() || b.is_ascii_digit()
        });
        from = at + token.len() + letters;
        found.push(Found {
            kind: "a token",
            at: at..from,
        });
    }
    let capitals = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit();
    prefixed(
        text,
        "a key of AWS",
        &["AKIA", "ASIA"],
        16,
        capitals,
        &mut found,
    );
    for name in [
        "aws_secret_access_key",
        "secretaccesskey",
        "aws_session_token",
    ] {
        named(
            text,
            "a key of AWS",
            name,
            |b| b" \t\"'=:,".contains(&b),
            |bytes, from| {
                let letters = run(bytes, from, |b| {
                    b.is_ascii_alphanumeric() || b"/+=".contains(&b)
                });
                if letters >= 40 { letters } else { 0 }
            },
            &mut found,
        );
    }
    let letters = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    prefixed(
        text,
        "a key of GitHub",
        &["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"],
        22,
        letters,
        &mut found,
    );
    prefixed(
        text,
        "a key of Anthropic",
        &["sk-ant-"],
        20,
        letters,
        &mut found,
    );
    private_keys(text, &mut found);
    named(
        text,
        "an Authorization line",
        "authorization:",
        |b| b == b' ',
        credentials,
        &mut found,
    );
    for word in words {
        found.extend(phrases(text, word).map(|at| Found { kind: WORD, at }));
    }
    found.sort_by_key(|f| (f.at.start, std::cmp::Reverse(f.at.end)));
    let mut over = 0;
    found.retain(|f| {
        let new = f.at.start >= over;
        if new {
            over = f.at.end;
        }
        new
    });
    found
}

/// The text without them, and in how many places something was taken out.
pub(crate) fn mask(text: &str, words: &[String]) -> (String, usize) {
    let found = find(text, words);
    let (mut clean, mut from) = (String::with_capacity(text.len()), 0);
    for one in &found {
        clean.push_str(&text[from..one.at.start]);
        clean.push_str(&format!("[taken out: {}]", one.kind));
        from = one.at.end;
    }
    clean.push_str(&text[from..]);
    (clean, found.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// None of these stands in this file as it would look for real.
    fn examples() -> Vec<(&'static str, String)> {
        let long = |begin: &str, letter: &str, n: usize| format!("{begin}{}", letter.repeat(n));
        vec![
            ("a token", long("R0412.", "k", 24)),
            ("a key of AWS", long("AKIA", "Q", 16)),
            ("a key of AWS", long("ASIA", "7", 16)),
            ("a key of GitHub", long("ghp_", "a", 36)),
            ("a key of GitHub", long("github_pat_", "b", 40)),
            ("a key of Anthropic", long("sk-ant-", "c", 40)),
            (
                "a private key",
                format!(
                    "-----BEGIN RSA {0}-----\nMIIE\nabc\n-----END RSA {0}-----",
                    "PRIVATE KEY"
                ),
            ),
        ]
    }

    #[test]
    fn each_kind_is_found_with_its_line_and_masked() {
        let words = ["bunny hill".to_owned()];
        for (kind, secret) in examples() {
            let text = format!("first\nbefore {secret} after\nlast\n");
            let found = find(&text, &words);
            assert_eq!(found.len(), 1, "{kind}: {found:?}");
            assert_eq!((found[0].kind, found[0].line(&text)), (kind, 2));
            assert_eq!(
                mask(&text, &words),
                (
                    format!("first\nbefore [taken out: {kind}] after\nlast\n"),
                    1
                )
            );
        }
        for (before, secret) in [
            ("Authorization: ", format!("Bearer {}", "x".repeat(20))),
            ("authorization:", format!("Basic {}", "eA==".repeat(4))),
            ("Authorization: ", "y".repeat(12)),
        ] {
            let text = format!("a\n\n{before}{secret}\nb");
            let found = find(&text, &words);
            assert_eq!(
                (found[0].kind, found[0].line(&text)),
                ("an Authorization line", 3)
            );
            assert_eq!(
                mask(&text, &words).0,
                format!("a\n\n{before}[taken out: an Authorization line]\nb")
            );
        }
        let text = format!("aws_secret_access_key = \"{}\"", "aB/".repeat(14));
        assert_eq!(
            mask(&text, &words).0,
            "aws_secret_access_key = \"[taken out: a key of AWS]\""
        );
        // A word of the list, also in other letters and over the end of a line.
        assert_eq!(
            mask("表 the Bunny\n  Hill, and bunny hills", &words),
            (
                "表 the [taken out: a private word], and bunny hills".into(),
                1
            )
        );
    }

    #[test]
    fn a_phrase_on_two_lines_is_one() {
        for text in [
            "the Bunny Hill.",
            "the bunny \t hill",
            "the bunny\nhill",
            "the bunny\r\n  hill",
            "+the bunny\n+hill",
            "// the bunny\n    // hill",
            "/// the bunny\n/// hill",
            "# the bunny\n#   hill",
            "> the bunny\n> > hill",
            " * the bunny\n * hill",
            "- the bunny\n  hill",
            "\"the bunny \\\n    hill\"",
            "\"the bunny \" +\n  \"hill\"",
            "| the bunny |\n| hill |",
            "the bunny\n\n+\n+hill",
        ] {
            assert!(has_phrase(text, "bunny hill"), "{text}");
        }
        for text in [
            "bunnyhill",
            "bunny-hill",
            "a bunny. A hill",
            "bunny +hill",
            "the bunny\nof the hill",
            "the bunny\nhills",
            "funbunny hill",
            "bunny",
        ] {
            assert!(!has_phrase(text, "bunny hill"), "{text}");
        }
        assert!(has_phrase("a Foo-\n+Bar\u{2019}s x", "foo-bar's x"));
        assert!(!has_phrase("a foo - bar's x", "foo-bar's x"));
        assert!(has_phrase("Straße ÄB", "äb") && !has_phrase("", "äb"));
    }

    #[test]
    fn what_only_looks_like_one_stays() {
        for text in [
            "R0412.k7f3q9wz…",
            "head.push_str(\"Authorization: Bearer {token}\")",
            "`Authorization:` lines",
            "AKIA is how they begin",
            "MAKIAQQQQQQQQQQQQQQQQQQQ",
            "-----BEGIN CERTIFICATE-----\nMIIE",
            "ghp_short, sk-ant-…",
            "scott/tiger@FREEPDB1, CONNECT system IDENTIFIED BY oracle",
        ] {
            assert_eq!(find(text, &["bunny".into()]), [], "{text}");
        }
    }

    #[test]
    fn a_key_without_an_end_takes_the_rest_and_several_are_counted() {
        let key = format!("a\n-----BEGIN {}-----\nMIIE", "PRIVATE KEY");
        assert_eq!(mask(&key, &[]), ("a\n[taken out: a private key]".into(), 1));
        let token = format!("R0001.{}", "a".repeat(24));
        assert_eq!(
            mask(&format!("{token} {token}"), &[]),
            ("[taken out: a token] [taken out: a token]".into(), 2)
        );
    }
}

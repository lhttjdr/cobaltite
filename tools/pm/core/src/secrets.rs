//! Tokens, keys and private words in a text: where they stand and of what kind (DESIGN.md, 3.4 and 4.9). Never the word itself.

use crate::words::token_in;
use std::ops::Range;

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

/// Does a word begin here? Also behind a line break or a sign as JSON and addresses write them: `\\n`, `\\u0022`, `%3D`.
fn begins(bytes: &[u8], at: usize) -> bool {
    let before = &bytes[..at];
    let hex = |b: &[u8]| b.iter().all(u8::is_ascii_hexdigit);
    !before.last().is_some_and(u8::is_ascii_alphanumeric)
        || matches!(before, [.., b'\\', b'n' | b'r' | b't'])
        || matches!(before, [.., b'\\', b'u', a, b, c, d] if hex(&[*a, *b, *c, *d]))
        || matches!(before, [.., b'%', a, b] if hex(&[*a, *b]))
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
            if letters >= least && begins(bytes, at) {
                found.push(Found {
                    kind,
                    at: at..from + letters,
                });
            }
        }
    }
}

/// What stands between a name and its value: `NAME=`, `name: `, `"name": "`, `\\"name\\": \\"`, `<name>`, `name", "`.
fn between(b: u8) -> bool {
    b" \t\"'`=:,>\\".contains(&b)
}

/// `name`, then what stands between a name and its value, then a value: `value` gets where the name ends and where that begins.
fn named(
    text: &str,
    kind: &'static str,
    name: &str,
    value: fn(&[u8], usize, usize) -> usize,
    found: &mut Vec<Found>,
) {
    let (bytes, small) = (text.as_bytes(), text.to_ascii_lowercase());
    for (at, _) in small.match_indices(name) {
        let end = at + name.len();
        let from = end + run(bytes, end, between);
        let length = value(bytes, end, from);
        if length > 0 {
            found.push(Found {
                kind,
                at: from..from + length,
            });
        }
    }
}

/// What stands behind `Authorization`, when it is more than an example: `Bearer {token}` is none. A word alone counts behind a
/// colon, and behind `=` when it has a digit: `authorization = request.headers` is a line of a program.
fn credentials(bytes: &[u8], end: usize, from: usize) -> usize {
    let sign = |b: u8| bytes[end..from].contains(&b);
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
    let digit = bytes[from..from + first].iter().any(u8::is_ascii_digit);
    let is_one = if scheme {
        second >= 8 && (sign(b':') || sign(b'=') || sign(b','))
    } else {
        first >= 8 && (sign(b':') || sign(b'=') && digit)
    };
    if is_one { first + space + second } else { 0 }
}

fn private_keys(text: &str, found: &mut Vec<Found>) {
    for (at, begin) in text.match_indices("-----BEGIN ") {
        let line = text[at..].lines().next().unwrap_or_default();
        let Some(name) = line[begin.len()..].split("-----").next() else {
            continue;
        };
        if !name.contains("PRIVATE KEY") || line.len() < begin.len() + name.len() + 5 {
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

/// The text in the form in which words are compared, and for each of its bytes where the letter stands in the text.
struct Same {
    text: String,
    from: Vec<usize>,
    end: usize,
}

impl Same {
    fn of(text: &str) -> Same {
        let mut same = Same {
            text: String::with_capacity(text.len()),
            from: Vec::with_capacity(text.len()),
            end: text.len(),
        };
        for (at, letter) in text.char_indices() {
            let new: String = match letter {
                '\u{2019}' => "'".into(),
                l if l.is_whitespace() => {
                    if same.text.ends_with(' ') {
                        continue;
                    }
                    " ".into()
                }
                l => l.to_lowercase().collect(),
            };
            same.from.extend(std::iter::repeat_n(at, new.len()));
            same.text.push_str(&new);
        }
        same
    }

    fn place(&self, at: usize) -> usize {
        self.from.get(at).copied().unwrap_or(self.end)
    }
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
        "secret_access_key",
        "secret-access-key",
        "secretaccesskey",
        "session_token",
        "session-token",
        "sessiontoken",
    ] {
        named(
            text,
            "a key of AWS",
            name,
            |bytes, _, from| {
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
        "authorization",
        credentials,
        &mut found,
    );
    if !words.is_empty() {
        let same = Same::of(text);
        let inside = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        for word in words {
            for (at, _) in same.text.match_indices(word.as_str()) {
                let end = at + word.len();
                if !inside(same.text[..at].chars().next_back())
                    && !inside(same.text[end..].chars().next())
                {
                    found.push(Found {
                        kind: "a private word",
                        at: same.place(at)..same.place(end),
                    });
                }
            }
        }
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

    /// Each kind in the forms of JSON, JSON in a text of JSON, YAML, a shell, XML and an address: taken out, and what is around it stays.
    #[test]
    fn each_form_is_found() {
        let taken = |text: &str, secret: &str, kind: &str, form: &str| {
            let (clean, n) = mask(text, &[]);
            let wanted = text.replace(secret, &format!("[taken out: {kind}]"));
            assert_eq!((clean, n), (wanted, 1), "{form}");
        };
        let bare = [
            "{\"a\": \"%\"}",
            "{\\\"a\\\": \\\"%\\\"}",
            "\"one\\n%\\ntwo\"",
            "\\u0022%\\u0022",
            "a: %",
            "a: '%'",
            "- %",
            "export A=%",
            "A='%' run",
            "<A>%</A>",
            "x?a=%&b=1",
            "a%3D%",
            "`%`",
        ];
        for (kind, secret) in examples() {
            if kind == "a private key" {
                continue;
            }
            for form in bare {
                // Only the last sign is the place: `%3D` is one of an address.
                let at = form.rfind('%').unwrap();
                let at = if form == "a%3D%" {
                    at
                } else {
                    form.find('%').unwrap()
                };
                let text = format!("{}{secret}{}", &form[..at], &form[at + 1..]);
                taken(&text, &secret, kind, form);
            }
        }
        let forms = |name: &str| {
            [
                format!("{{\"{name}\": \"%\"}}"),
                format!("{{\"{name}\":\"%\"}}"),
                format!("{{\\\"{name}\\\": \\\"%\\\"}}"),
                format!("{{'{name}': '%'}}"),
                format!("{name}: %"),
                format!("  {name}: \"%\""),
                format!("{name}=%"),
                format!("export {}='%'", name.to_uppercase().replace('-', "_")),
                format!("-H '{name}: %'"),
                format!("header(\"{name}\", \"%\")"),
            ]
        };
        for name in ["Authorization", "authorization", "Proxy-Authorization"] {
            for value in [
                format!("Bearer {}", "x".repeat(20)),
                format!("Basic {}", "eA==".repeat(4)),
                format!("token {}", "7a".repeat(10)),
            ] {
                for form in forms(name) {
                    taken(
                        &form.replace('%', &value),
                        &value,
                        "an Authorization line",
                        &form,
                    );
                }
            }
            let value = "y1".repeat(10);
            for form in &forms(name)[..9] {
                taken(
                    &form.replace('%', &value),
                    &value,
                    "an Authorization line",
                    form,
                );
            }
        }
        for name in [
            "aws_secret_access_key",
            "aws-secret-access-key",
            "SecretAccessKey",
            "aws_session_token",
            "SessionToken",
        ] {
            let value = "aB/9".repeat(10);
            for form in forms(name) {
                taken(&form.replace('%', &value), &value, "a key of AWS", &form);
            }
            let xml = format!("<{name}>{value}</{name}>");
            taken(&xml, &value, "a key of AWS", "XML");
        }
        // In one line, as JSON writes it, and that of PGP.
        for name in [
            "PRIVATE KEY",
            "OPENSSH PRIVATE KEY",
            "PGP PRIVATE KEY BLOCK",
        ] {
            let key = format!("-----BEGIN {name}-----\\nMIIE\\n-----END {name}-----");
            taken(
                &format!("{{\"key\": \"{key}\\n\"}}"),
                &key,
                "a private key",
                name,
            );
        }
    }

    #[test]
    fn what_only_looks_like_one_stays() {
        for text in [
            "R0412.k7f3q9wz…",
            "head.push_str(\"Authorization: Bearer {token}\")",
            "`Authorization:` lines",
            "{\"Authorization\": \"Bearer {token}\"}",
            "headers[\"Authorization\"] = f\"Bearer {token}\"",
            "let authorization = request.headers().get(1)",
            "without authorization, something12345 is refused",
            "aws_secret_access_key = \"…\"",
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

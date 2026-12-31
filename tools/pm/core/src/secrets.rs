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

/// A text in which a key is looked for: without zero bytes and colour codes, and in the second and third form without line ends, or
/// with a space in the place of each. So it is found also when a terminal, a program or an editor put something between its letters.
/// What is found is told by its place in the text as it was.
struct Clean {
    text: String,
    /// Of each byte its place before, and at the end that of the end.
    from: Vec<usize>,
    /// Something was taken out before this byte: a word can begin here.
    cut: Vec<bool>,
    /// Another line begins here.
    line: Vec<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lines {
    Stay,
    Joined,
    Spaces,
}

/// The length of a colour code or another order to a terminal at the beginning of these bytes: `ESC[1;32m`.
fn order_to_a_terminal(bytes: &[u8]) -> usize {
    let Some(rest) = bytes.strip_prefix(b"\x1b[") else {
        return 0;
    };
    let inside = rest
        .iter()
        .take_while(|b| (0x20..0x40).contains(*b))
        .count();
    match rest.get(inside) {
        Some(0x40..=0x7e) => inside + 3,
        _ => 0,
    }
}

/// The length of a line end with what stands before the words of the next line: spaces, and the sign of a patch.
fn line_end(bytes: &[u8]) -> usize {
    let end = match bytes {
        [b'\r', b'\n', ..] => 2,
        [b'\n', ..] => 1,
        _ => return 0,
    };
    let sign = usize::from(matches!(bytes.get(end), Some(b'+' | b'-')));
    let spaces = bytes[end + sign..]
        .iter()
        .take_while(|b| matches!(b, b' ' | b'\t'))
        .count();
    end + sign + spaces
}

impl Clean {
    fn of(text: &str, lines: Lines) -> Clean {
        let bytes = text.as_bytes();
        let mut clean = Clean {
            text: String::with_capacity(text.len()),
            from: Vec::with_capacity(text.len() + 1),
            cut: Vec::with_capacity(text.len()),
            line: Vec::with_capacity(text.len()),
        };
        let (mut at, mut cut, mut line) = (0, false, false);
        while let Some(letter) = text[at..].chars().next() {
            let order = order_to_a_terminal(&bytes[at..]);
            let end = if lines == Lines::Stay {
                0
            } else {
                line_end(&bytes[at..])
            };
            if letter == '\0' || order > 0 {
                (cut, at) = (true, at + order.max(1));
                continue;
            }
            if end > 0 && lines == Lines::Joined {
                (cut, line, at) = (true, true, at + end);
                continue;
            }
            let (letter, length) = if end > 0 {
                (' ', end)
            } else {
                (letter, letter.len_utf8())
            };
            clean.text.push(letter);
            for n in 0..letter.len_utf8() {
                clean.from.push(at + n);
                clean.cut.push(cut && n == 0);
                clean.line.push((line || end > 0) && n == 0);
            }
            (cut, line, at) = (false, false, at + length);
        }
        clean.from.push(text.len());
        clean
    }

    /// Where this part stood before.
    fn place(&self, at: Range<usize>) -> Range<usize> {
        let last = self.text[..at.end]
            .chars()
            .next_back()
            .map_or(1, char::len_utf8);
        self.from[at.start]..self.from[at.end - last] + last
    }

    /// How many of these letters follow. A key which is whole, with `whole` letters, ends with its line or where something was taken out, unless
    /// the next line is nothing but more of it.
    fn run(&self, from: usize, whole: usize, is: fn(u8) -> bool) -> usize {
        let bytes = self.text.as_bytes();
        let mut at = from;
        while at < bytes.len() && is(bytes[at]) {
            let ends = self.cut[at] && !self.line[at] || self.line[at] && !self.is_more(at, is);
            if (at > from || whole == 0) && at - from >= whole && ends {
                break;
            }
            at += 1;
        }
        at - from
    }

    fn is_more(&self, from: usize, is: fn(u8) -> bool) -> bool {
        let end = (from + 1..self.text.len()).find(|n| self.line[*n]);
        let line = self.text[from..end.unwrap_or(self.text.len())].trim_end();
        line.len() >= 16 && line.bytes().all(is) && line.bytes().any(|b| b.is_ascii_digit())
    }

    /// Does a word begin here? Also behind a line break or a sign as JSON and addresses write them: `\n`, `\u0022`, `%3D`.
    fn begins(&self, at: usize) -> bool {
        let before = &self.text.as_bytes()[..at];
        let hex = |b: &[u8]| b.iter().all(u8::is_ascii_hexdigit);
        !before.last().is_some_and(u8::is_ascii_alphanumeric)
            || self.cut[at]
            || matches!(before, [.., b'\\', b'n' | b'r' | b't'])
            || matches!(before, [.., b'\\', b'u', a, b, c, d] if hex(&[*a, *b, *c, *d]))
            || matches!(before, [.., b'%', a, b] if hex(&[*a, *b]))
    }
}

/// A key which is known by its beginning.
struct Known {
    kind: &'static str,
    begins: &'static [&'static str],
    /// So many letters follow at least, and so many when it is whole.
    least: usize,
    whole: usize,
    is: fn(u8) -> bool,
}

fn capital(b: u8) -> bool {
    b.is_ascii_uppercase() || b.is_ascii_digit()
}

fn letter(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn of_base64(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"/+=".contains(&b)
}

const KNOWN: [Known; 5] = [
    Known {
        kind: "a key of AWS",
        begins: &["AKIA", "ASIA"],
        least: 16,
        whole: 16,
        is: capital,
    },
    Known {
        kind: "a key of GitHub",
        begins: &["ghp_", "gho_", "ghu_", "ghs_", "ghr_"],
        least: 22,
        whole: 36,
        is: letter,
    },
    Known {
        kind: "a key of GitHub",
        begins: &["github_pat_"],
        least: 22,
        whole: 22,
        is: letter,
    },
    Known {
        kind: "a key of Anthropic",
        begins: &["sk-ant-"],
        least: 20,
        whole: 20,
        is: letter,
    },
    // `-----BEGIN` in base64.
    Known {
        kind: "a private key",
        begins: &["LS0tLS1CRUdJTi"],
        least: 40,
        whole: 40,
        is: of_base64,
    },
];

fn known(clean: &Clean, found: &mut Vec<Found>) {
    for key in &KNOWN {
        for prefix in key.begins {
            for at in places(&clean.text, prefix) {
                let from = at + prefix.len();
                let letters = clean.run(from, key.whole, key.is);
                if letters >= key.least && clean.begins(at) {
                    found.push(Found {
                        kind: key.kind,
                        at: at..from + letters,
                    });
                }
            }
        }
    }
}

fn places<'t>(text: &'t str, word: &'t str) -> impl Iterator<Item = usize> {
    text.match_indices(word).map(|m| m.0)
}

/// What stands between a name and its value: `NAME=`, `name: `, `"name": "`, `\"name\": \"`, `<name>`, `name", "`, `name: >-`.
fn between(b: u8) -> bool {
    b" \t\"'`=:,>|-\\".contains(&b)
}

/// `name`, then what stands between a name and its value, then a value: `value` gets where the name ends and where that begins.
fn named(
    clean: &Clean,
    small: &str,
    kind: &'static str,
    name: &str,
    value: fn(&Clean, usize, usize) -> usize,
    found: &mut Vec<Found>,
) {
    for at in places(small, name) {
        let end = at + name.len();
        let from = end + clean.run(end, usize::MAX, between);
        let length = value(clean, end, from);
        if length > 0 {
            found.push(Found {
                kind,
                at: from..from + length,
            });
        }
    }
}

/// These take one word; of others the parameters are looked at: `Digest username="a", response="…"`.
const SCHEMES: [&str; 6] = ["bearer", "basic", "token", "negotiate", "ntlm", "apikey"];

/// What stands behind `Authorization`, when it is more than an example: `Bearer {token}` is none, and neither are words of a
/// sentence or a program, `disabled`, `Optional[str]`, `request.headers`.
fn credentials(clean: &Clean, end: usize, from: usize) -> usize {
    let is = |b: u8| b.is_ascii_alphanumeric() || b"-._~+/=".contains(&b);
    let bytes = clean.text.as_bytes();
    let sign = |b: u8| bytes[end..from].contains(&b);
    let first = clean.run(from, 8, is);
    let word = clean.text[from..from + first].to_ascii_lowercase();
    let space = clean.run(from + first, usize::MAX, |b| b == b' ');
    if !(sign(b':') || sign(b'=') || sign(b',')) || first == 0 {
        return 0;
    }
    let second_at = from + first + space;
    if SCHEMES.contains(&word.as_str()) {
        let second = clean.run(second_at, 8, is);
        let is_one = space > 0 && second >= 8;
        return if is_one { first + space + second } else { 0 };
    }
    if sign(b',') && !sign(b':') && !sign(b'=') {
        return 0; // a sentence
    }
    // Another scheme with parameters: the rest of the line, and the next ones as long as a comma goes before.
    let mut to = second_at;
    let mut last = b' ';
    while to < bytes.len() && bytes[to] != b'\n' && !(clean.line[to] && last != b',') {
        if bytes[to] != b' ' {
            last = bytes[to];
        }
        to += 1;
    }
    let scheme = bytes[from..from + first]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'-');
    let rest = clean.text.get(second_at..to).unwrap_or_default();
    let words = || rest.split(|c: char| !c.is_ascii() || !is(c as u8) || c == '=');
    let is_param = |w: &str| w.len() >= 16 && w.bytes().any(|b| b.is_ascii_digit());
    if scheme && space > 0 && rest.contains('=') && words().any(is_param) {
        return to - from;
    }
    // A word alone.
    if first >= 8 && word.bytes().any(|b| b.is_ascii_digit()) {
        return first;
    }
    0
}

fn of_aws(clean: &Clean, _: usize, from: usize) -> usize {
    let letters = clean.run(from, 40, of_base64);
    if letters >= 40 { letters } else { 0 }
}

fn private_keys(text: &str, found: &mut Vec<Found>) {
    for (at, begin) in text.match_indices("-----BEGIN ") {
        let line = text[at..].lines().next().unwrap_or_default();
        let Some(name) = line[begin.len()..].split("-----").next() else {
            continue;
        };
        // Not the pattern of one, as a program has it: `BEGIN [A-Z ]*PRIVATE KEY`.
        let plain = name.bytes().all(|b| capital(b) || b == b' ');
        if !plain || !name.contains("PRIVATE KEY") || line.len() < begin.len() + name.len() + 5 {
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
    let clean = Clean::of(text, Lines::Stay);
    phrases(&clean.text, phrase).next().is_some()
}

fn tokens(clean: &Clean, found: &mut Vec<Found>) {
    let (text, mut from) = (&clean.text, 0);
    while let Some(token) = token_in(&text[from..]) {
        let at = from + (token.as_ptr() as usize - text[from..].as_ptr() as usize);
        let end = at + token.len();
        // No more than the token when the next line goes on with a word.
        from = end + clean.run(end, 0, |b| b.is_ascii_lowercase() || b.is_ascii_digit());
        found.push(Found {
            kind: "a token",
            at: at..from,
        });
    }
}

fn private_words(clean: &Clean, words: &[String], found: &mut Vec<Found>) {
    if words.is_empty() {
        return;
    }
    for word in words {
        found.extend(phrases(&clean.text, word).map(|at| Found { kind: WORD, at }));
    }
}

/// All of them, in the order of the text; none lies in another. `words`: the private ones, in the form of `words::same_form`.
pub(crate) fn find(text: &str, words: &[String]) -> Vec<Found> {
    let mut all: Vec<Found> = Vec::new();
    let forms = [Lines::Stay, Lines::Joined, Lines::Spaces];
    let lines = if text.contains('\n') { 3 } else { 1 };
    for form in &forms[..lines] {
        let clean = Clean::of(text, *form);
        let small = clean.text.to_ascii_lowercase();
        let mut found = Vec::new();
        tokens(&clean, &mut found);
        known(&clean, &mut found);
        for name in [
            "secret access key",
            "secretaccesskey",
            "session token",
            "sessiontoken",
        ] {
            for sign in [" ", "_", "-"]
                .iter()
                .take(if name.contains(' ') { 3 } else { 1 })
            {
                let name = name.replace(' ', sign);
                named(&clean, &small, "a key of AWS", &name, of_aws, &mut found);
            }
        }
        let line = "an Authorization line";
        named(
            &clean,
            &small,
            line,
            "authorization",
            credentials,
            &mut found,
        );
        if *form == Lines::Stay {
            private_keys(&clean.text, &mut found);
            private_words(&clean, words, &mut found);
        }
        all.extend(found.into_iter().map(|f| Found {
            at: clean.place(f.at),
            ..f
        }));
    }
    all.sort_by_key(|f| (f.at.start, std::cmp::Reverse(f.at.end)));
    let mut found: Vec<Found> = Vec::new();
    for one in all {
        match found.last_mut() {
            Some(last) if one.at.start < last.at.end => {
                last.at.end = last.at.end.max(one.at.end);
                // Of a key no letter is shown, also where a word begins it.
                if last.kind == WORD {
                    last.kind = one.kind;
                }
            }
            _ => found.push(one),
        }
    }
    found
}

/// A text of two bytes a letter, by its mark or by the zeros at every second place.
pub(crate) fn of_two_bytes(content: &[u8]) -> Option<String> {
    let pairs = content.as_chunks::<2>().0;
    let zeros = |n: usize| pairs.iter().filter(|p| p[n] == 0).count();
    let most = pairs.len() * 2 / 5;
    let large = match content {
        [0xff, 0xfe, ..] => false,
        [0xfe, 0xff, ..] => true,
        _ if zeros(1) > most && zeros(0) == 0 => false,
        _ if zeros(0) > most && zeros(1) == 0 => true,
        _ => return None,
    };
    let word = |p: &[u8; 2]| {
        if large {
            u16::from_be_bytes(*p)
        } else {
            u16::from_le_bytes(*p)
        }
    };
    Some(String::from_utf16_lossy(
        &pairs.iter().map(word).collect::<Vec<_>>(),
    ))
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
            ("Authorization: ", "y1".repeat(6)),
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

    /// Something stands between the letters, or a line ends there; what is around it stays.
    #[test]
    fn nothing_in_between_hides_one() {
        let taken = |text: &str, wanted: &str| {
            assert_eq!(mask(text, &["bunny hill".to_owned()]).0, wanted, "{text:?}");
        };
        for (kind, secret) in examples() {
            let mark = format!("[taken out: {kind}]");
            let (one, two) = secret.split_at(12);
            for text in [
                format!("ok \x1b[32m{secret}\x1b[0m end"),
                format!("ok\0{secret}\0end"),
            ] {
                let wanted = text.replace(&secret, &mark);
                taken(&text, &wanted);
            }
            taken(
                &format!("a \x1b[1;31m{one}\x1b[0m{two} b"),
                &format!("a \x1b[1;31m{mark} b"),
            );
            taken(&format!("a {one}\0\0{two} b"), &format!("a {mark} b"));
            for end in ["\n", "\r\n", "\n    ", "\n+", "\n+  "] {
                if kind != "a private key" {
                    taken(
                        &format!("a {one}{end}{two}\nlast 1"),
                        &format!("a {mark}\nlast 1"),
                    );
                }
            }
            // A whole one ends with its line.
            taken(
                &format!("a {secret}\nTESTS and more"),
                &format!("a {mark}\nTESTS and more"),
            );
            taken(
                &format!("a {secret}\ntests: 4"),
                &format!("a {mark}\ntests: 4"),
            );
        }
        taken("the bun\x1b[1mny\0 hill", "the [taken out: a private word]");

        let (secret, aws) = ("aB/9".repeat(10), "[taken out: a key of AWS]");
        for before in [
            "aws_secret_access_key:\n  ",
            "aws_secret_access_key: >-\n  ",
            "secretAccessKey: |\n    ",
            "Secret access key: ",
            "Secret Access Key\n",
            "AWS secret-access-key = ",
            "Session token: ",
            "aws_session_token \x1b[33m",
        ] {
            taken(
                &format!("{before}{secret}\nnext"),
                &format!("{before}{aws}\nnext"),
            );
        }
        let line = "[taken out: an Authorization line]";
        for (before, value) in [
            ("Authorization:\n  ", "Bearer a1b2c3d4e5"),
            ("Authorization: ", "Bearer\n  a1b2c3d4e5"),
            ("Authorization: ", "Negotiate a1b2c3d4e5"),
            (
                "Authorization: ",
                "Digest username=\"bob\", realm=\"a\", response=\"6629fae49393a05397450978507c4ef1\"",
            ),
            (
                "Authorization: ",
                "Digest username=\"bob\",\n   response=\"6629fae49393a05397450978507c4ef1\"",
            ),
            (
                "Authorization: ",
                "Some-Scheme key=6629fae49393a05397450978507c4ef1",
            ),
        ] {
            taken(
                &format!("{before}{value}\nnext 1"),
                &format!("{before}{line}\nnext 1"),
            );
        }
        // A PEM file in base64, in one line and in lines of 76.
        let begin = format!("{}{}", "LS0tLS1CR", "UdJTi");
        let long = format!("{begin}{}", "aB1/".repeat(50));
        let lines: Vec<&str> = (0..long.len())
            .step_by(76)
            .map(|n| &long[n..long.len().min(n + 76)])
            .collect();
        for text in [long.clone(), lines.join("\n"), lines.join("\n    ")] {
            taken(
                &format!("tls.key: {text}\nkind: x"),
                "tls.key: [taken out: a private key]\nkind: x",
            );
        }
    }

    #[test]
    fn a_text_of_two_bytes_a_letter() {
        let text = "表 AKIA\n";
        let small: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let large: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
        assert_eq!(of_two_bytes(&small).as_deref(), Some(text));
        assert_eq!(of_two_bytes(&large).as_deref(), Some(text));
        assert_eq!(
            of_two_bytes(&[&[0xff, 0xfe], &small[..]].concat())
                .unwrap()
                .trim_start_matches('\u{feff}'),
            text
        );
        for no in [
            "abc".as_bytes(),
            b"",
            b"a\0",
            b"LOW \0\0\0\0 VALUES",
            &[0; 40],
        ] {
            assert!(no == b"a\0" || of_two_bytes(no).is_none(), "{no:?}");
        }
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
            "the bun\x1b[1mny\x1b[0m\n// hi\0ll",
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
            "{\"Authorization\": \"Bearer {token}\"}",
            "headers[\"Authorization\"] = f\"Bearer {token}\"",
            "let authorization = request.headers().get(1)",
            "without authorization, something12345 is refused",
            "aws_secret_access_key = \"…\"",
            "Authorization: disabled",
            "authorization: Optional[str] = None",
            "Authorization: required for each request",
            "Authorization:\nContent-Type: text/plain; charset=utf-8",
            "Authorization: see `a=b` in 4.9",
            "https://bob:password1@host/a, password=tiger1234567",
            "LS0tLS1CRUdJTi",
            "R0412.\nthe words of the next line",
            "AKIA is how they begin",
            "MAKIAQQQQQQQQQQQQQQQQQQQ",
            "-----BEGIN CERTIFICATE-----\nMIIE",
            "re.compile(r\"-----BEGIN [A-Z ]*PRIVATE KEY-----.*?\")",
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

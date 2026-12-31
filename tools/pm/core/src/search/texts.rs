//! A text as the index and `pm page` see it: its lines, its headings, and the parts which are found one by one.

use super::names;
use std::collections::HashMap;

/// What is found by itself: the lines below a heading, a line of a log, a row.
#[derive(Debug, PartialEq)]
pub struct Part {
    /// Where it differs from that of its text: log, comment, review, row.
    pub kind: Option<&'static str>,
    pub heading: String,
    pub from: usize,
    pub to: usize,
    pub at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Heading {
    pub text: String,
    pub level: usize,
    pub line: usize,
}

#[derive(Debug, Default)]
pub struct Text {
    /// `T1213`, or a path from the root of the repository.
    pub key: String,
    pub title: String,
    /// Another one by which it is found too: the English one of an issue.
    pub other_title: String,
    /// Of an issue or a task: state and category.
    pub state: Option<(&'static str, &'static str)>,
    pub at: Option<i64>,
    pub body: String,
    pub headings: Vec<Heading>,
    pub parts: Vec<Part>,
    /// What it names, with the line.
    pub names: Vec<(String, usize)>,
}

/// How a file is divided.
#[derive(Clone, Copy, PartialEq)]
pub enum Division {
    Headings,
    /// Each paragraph, item of a list and row of a table: for long texts with few headings.
    Lines,
    /// A table with tabs; the first column names the row.
    Rows,
}

impl Text {
    pub fn of_file(key: &str, body: String, division: Division) -> Text {
        let name = key.rsplit('/').next().unwrap_or(key);
        let headings = if division == Division::Rows {
            Vec::new()
        } else {
            headings(&body)
        };
        let title = headings
            .first()
            .map_or(name.to_owned(), |h| without_marks(&h.text));
        let parts = match division {
            Division::Headings => by_headings(&body, &headings),
            Division::Lines => by_lines(&body, &headings),
            Division::Rows => by_rows(&body),
        };
        Text {
            key: key.to_owned(),
            title,
            names: names::in_text(&body, Some(key)),
            headings,
            parts,
            body,
            ..Text::default()
        }
    }

    pub fn count(&self) -> usize {
        self.body.lines().count()
    }

    pub fn lines(&self, from: usize, to: usize) -> impl Iterator<Item = &str> + Clone {
        let from = from.max(1);
        self.body
            .lines()
            .skip(from - 1)
            .take((to + 1).saturating_sub(from))
    }

    /// Adds lines to the end. Headings and names are looked for in them alone: code which is not closed in one
    /// line of a log takes nothing from the next.
    pub fn add(&mut self, piece: &str) -> (usize, usize) {
        let before = self.count();
        self.body.push_str(piece.trim_end());
        self.body.push('\n');
        let moved = |line: usize| before + line;
        self.headings
            .extend(headings(piece).into_iter().map(|h| Heading {
                line: moved(h.line),
                ..h
            }));
        self.names.extend(
            names::in_text(piece, None)
                .into_iter()
                .map(|(n, line)| (n, moved(line))),
        );
        (before + 1, self.count())
    }

    /// Adds a text below its headings.
    pub fn add_text(&mut self, piece: &str) {
        let (known, before) = (self.headings.len(), self.count());
        let (_, end) = self.add(piece);
        let new: Vec<_> = self.headings[known..]
            .iter()
            .map(|h| Heading {
                line: h.line - before,
                ..h.clone()
            })
            .collect();
        let body: String = self
            .lines(before + 1, end)
            .flat_map(|l| [l, "\n"])
            .collect();
        self.parts
            .extend(by_headings(&body, &new).into_iter().map(|p| Part {
                from: p.from + before,
                to: p.to + before,
                ..p
            }));
    }

    pub fn add_part(&mut self, kind: &'static str, heading: &str, at: Option<i64>, piece: &str) {
        let (from, to) = self.add(piece);
        self.at = self.at.max(at);
        self.parts.push(Part {
            kind: Some(kind),
            heading: heading.to_owned(),
            from,
            to,
            at,
        });
    }

    /// The headings as they are asked for: two with the same words are `Result (1)` and `Result (2)`.
    pub fn named_headings(&self) -> Vec<Heading> {
        let mut all = HashMap::<&str, usize>::new();
        for heading in &self.headings {
            *all.entry(&heading.text).or_default() += 1;
        }
        let mut seen = HashMap::<&str, usize>::new();
        let named = self.headings.iter().map(|h| {
            let number = seen.entry(&h.text).or_default();
            *number += 1;
            let text = match all[h.text.as_str()] {
                1 => h.text.clone(),
                _ => format!("{} ({number})", h.text),
            };
            Heading { text, ..*h }
        });
        named.collect()
    }

    /// The last line below a heading, with those of lower headings. The first heading of a page has only its own lines: with
    /// the others it would be the whole page.
    pub fn end_of(&self, number: usize) -> usize {
        let of = &self.headings[number];
        let whole = number == 0 && self.headings.iter().skip(1).all(|h| h.level > of.level);
        self.headings[number + 1..]
            .iter()
            .find(|h| whole || h.level <= of.level)
            .map_or(self.count(), |h| h.line - 1)
    }
}

/// The words of a heading as they are read: `Pro\\*COBOL` is Pro*COBOL.
pub fn without_marks(heading: &str) -> String {
    let mut words = String::with_capacity(heading.len());
    let mut chars = heading.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek().is_some_and(char::is_ascii_punctuation) => {
                words.extend(chars.next())
            }
            '`' => {}
            '*' if chars.peek() == Some(&'*') => drop(chars.next()),
            c => words.push(c),
        }
    }
    words
}

/// `## Words`, outside of fenced code.
fn headings(body: &str) -> Vec<Heading> {
    names::lines(body)
        .filter(|(.., outside)| *outside)
        .filter_map(|(line, text, _)| {
            let level = text.bytes().take_while(|b| *b == b'#').count();
            let words = text[level..].strip_prefix(' ')?;
            let words = words.trim().trim_end_matches('#').trim_end();
            ((1..=6).contains(&level) && !words.is_empty()).then(|| Heading {
                text: words.to_owned(),
                level,
                line,
            })
        })
        .collect()
}

fn part(heading: &str, from: usize, to: usize) -> Part {
    Part {
        kind: None,
        heading: heading.to_owned(),
        from,
        to,
        at: None,
    }
}

fn by_headings(body: &str, headings: &[Heading]) -> Vec<Part> {
    let count = body.lines().count();
    let first = headings.first().map_or(count + 1, |h| h.line);
    let mut parts = Vec::new();
    if body.lines().take(first - 1).any(|l| !l.trim().is_empty()) {
        parts.push(part("", 1, first - 1));
    }
    for (n, heading) in headings.iter().enumerate() {
        let to = headings.get(n + 1).map_or(count, |h| h.line - 1);
        parts.push(part(&heading.text, heading.line, to));
    }
    parts
}

fn by_lines(body: &str, headings: &[Heading]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    let mut headings = headings.iter().peekable();
    let (mut heading, mut goes_on) = ("", false);
    for (line, text, outside) in names::lines(body) {
        if let Some(new) = headings.next_if(|h| h.line == line) {
            heading = &new.text;
            goes_on = false;
        }
        let words = text.trim_start();
        if words.is_empty() && outside {
            goes_on = false;
            continue;
        }
        let digits = words.bytes().take_while(u8::is_ascii_digit).count();
        let item = ["- ", "* ", "+ ", "|"].iter().any(|s| words.starts_with(s))
            || digits > 0 && words[digits..].starts_with(". ");
        match parts.last_mut() {
            Some(last) if goes_on && !(item && outside) => last.to = line,
            _ => parts.push(part(heading, line, line)),
        }
        goes_on = !text.starts_with('#');
    }
    parts
}

fn by_rows(body: &str) -> Vec<Part> {
    body.lines()
        .enumerate()
        .filter(|(n, l)| *n > 0 && !l.trim().is_empty() && !l.starts_with('#'))
        .map(|(n, l)| Part {
            kind: Some("row"),
            ..part(l.split('\t').next().unwrap_or_default(), n + 1, n + 1)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(text: &Text) -> Vec<(&str, usize, usize)> {
        text.parts
            .iter()
            .map(|p| (p.heading.as_str(), p.from, p.to))
            .collect()
    }

    #[test]
    fn a_text_is_divided() {
        let body = "before\n\n# Title #\na\n```\n# no heading\n```\n## Result\nb\n## Result\n### In it\nc\n#no\n";
        let text = Text::of_file("docs/a.md", body.into(), Division::Headings);
        assert_eq!(text.title, "Title");
        assert_eq!(
            parts(&text),
            [
                ("", 1, 2),
                ("Title", 3, 7),
                ("Result", 8, 9),
                ("Result", 10, 10),
                ("In it", 11, 13)
            ]
        );
        let named = text.named_headings();
        assert_eq!(
            named.iter().map(|h| h.text.as_str()).collect::<Vec<_>>(),
            ["Title", "Result (1)", "Result (2)", "In it"]
        );
        assert_eq!([0, 1, 2, 3].map(|n| text.end_of(n)), [7, 9, 13, 13]);
        assert_eq!(text.lines(8, 9).collect::<Vec<_>>(), ["## Result", "b"]);

        let body = "# Cases\nOne\ngoes on\n\n## Common\n- a\n  more\n- b\n1. c\n| x | y |\n";
        let text = Text::of_file("cases.md", body.into(), Division::Lines);
        assert_eq!(
            parts(&text),
            [
                ("Cases", 1, 1),
                ("Cases", 2, 3),
                ("Common", 5, 5),
                ("Common", 6, 7),
                ("Common", 8, 8),
                ("Common", 9, 9),
                ("Common", 10, 10)
            ]
        );

        let text = Text::of_file(
            "design/cases/a.tsv",
            "id\tsituation\nFILES-001\tx\n\nFILES-002\ty".into(),
            Division::Rows,
        );
        assert_eq!(parts(&text), [("FILES-001", 2, 2), ("FILES-002", 4, 4)]);
        assert_eq!(text.title, "a.tsv");
        assert!(
            Text::of_file("a.md", String::new(), Division::Headings)
                .parts
                .is_empty()
        );
    }

    #[test]
    fn titles_have_no_marks() {
        for (heading, title) in [
            ("Pro\\*COBOL and `x`", "Pro*COBOL and x"),
            ("**Bold** Pro*COBOL", "Bold Pro*COBOL"),
        ] {
            assert_eq!(without_marks(heading), title);
        }
    }

    #[test]
    fn pieces_do_not_disturb_each_other() {
        let mut text = Text::default();
        text.add_text("# T0001 Threads");
        text.add_text("## Result\n```\nT0002 is code\n## none");
        text.add_part("log", "Log", Some(5), "- T0003 done");
        text.add_text("## Notes\nx\n### More\ny");
        assert_eq!(text.at, Some(5));
        assert_eq!(
            parts(&text),
            [
                ("T0001 Threads", 1, 1),
                ("Result", 2, 5),
                ("Log", 6, 6),
                ("Notes", 7, 8),
                ("More", 9, 10)
            ]
        );
        assert_eq!(
            text.names,
            [("T0001".to_owned(), 1), ("T0003".to_owned(), 6)]
        );
    }
}

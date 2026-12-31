//! What nobody may read here: private words, keys and tokens which stand in an old text (DESIGN.md, 3.4). New ones are refused.

use crate::{Result, secrets, words};
use rusqlite::Connection;
use serde_json::Value;
use std::ops::Range;

/// Stands in the place of what is hidden.
const SIGN: &str = "▇▇▇";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hidden(pub(crate) Vec<String>);

impl Hidden {
    /// With the list of private words which is in force.
    pub fn of(connection: &Connection) -> Result<Hidden> {
        words::listed_in(connection).map(Hidden)
    }

    /// The text without them; its lines keep their numbers, and what stands before a word at the begin of a line.
    pub fn mask(&self, text: String) -> String {
        let found = secrets::find(&text, &self.0);
        if found.is_empty() {
            return text;
        }
        let (mut clean, mut from) = (String::with_capacity(text.len()), 0);
        for one in found {
            clean.push_str(&text[from..one.at.start]);
            clean.push_str(SIGN);
            from = one.at.end;
            for line in text[one.at].split('\n').skip(1) {
                clean.push('\n');
                let word = line.trim_start_matches(secrets::is_between);
                // Of a key not one letter.
                if one.kind == secrets::WORD {
                    clean.push_str(&line[..line.len() - word.len()]);
                }
                if !word.is_empty() {
                    clean.push_str(SIGN);
                }
            }
        }
        clean.push_str(&text[from..]);
        clean
    }

    /// A difference of git without them. Each hunk is read as the file was and as it is, without the signs at the begin of its
    /// lines: a word can go on over lines between which taken out ones stand. The signs stay.
    pub fn mask_diff(&self, diff: &str) -> String {
        let mut places: Vec<Range<usize>> = Vec::new();
        let (mut before, mut after, mut around) =
            (Side::default(), Side::default(), Side::default());
        let (mut old, mut new, mut at) = (0_usize, 0_usize, 0);
        for line in diff.split_inclusive('\n') {
            let begin = at;
            at += line.len();
            if old == 0 && new == 0 {
                if let Some((a, b)) = hunk(line) {
                    for side in [&mut before, &mut after, &mut around] {
                        side.read(self, &mut places);
                    }
                    (old, new) = (a, b);
                    // Behind the numbers stands a line of the file.
                    around.add(line, begin);
                    around.read(self, &mut places);
                } else {
                    around.add(line, begin);
                }
                continue;
            }
            let rest = &line[line.chars().next().map_or(0, char::len_utf8)..];
            let from = begin + line.len() - rest.len();
            let (of_old, of_new) = match line.as_bytes()[0] {
                b'-' => (true, false),
                b'+' => (false, true),
                b'\\' => continue,
                _ => (true, true),
            };
            if of_old {
                before.add(rest, from);
                old = old.saturating_sub(1);
            }
            if of_new {
                after.add(rest, from);
                new = new.saturating_sub(1);
            }
        }
        for side in [&mut before, &mut after, &mut around] {
            side.read(self, &mut places);
        }
        places.sort_by_key(|p| (p.start, p.end));
        let (mut clean, mut from) = (String::with_capacity(diff.len()), 0);
        for place in places {
            if place.end <= from {
                continue;
            }
            // One which begins within the last is a part of it.
            if place.start >= from {
                clean.push_str(&diff[from..place.start]);
                clean.push_str(SIGN);
            }
            from = place.end;
        }
        clean.push_str(&diff[from..]);
        clean
    }

    /// All texts of an answer.
    pub fn mask_all(&self, value: &mut Value) {
        match value {
            Value::String(text) => *text = self.mask(std::mem::take(text)),
            Value::Array(list) => list.iter_mut().for_each(|v| self.mask_all(v)),
            Value::Object(map) => map.values_mut().for_each(|v| self.mask_all(v)),
            _ => {}
        }
    }
}

/// The lines of one side of a hunk as one text, and where each stands in the difference.
#[derive(Default)]
struct Side {
    text: String,
    /// Begin in the text -> begin in the difference.
    lines: Vec<(usize, usize)>,
}

impl Side {
    fn add(&mut self, line: &str, at: usize) {
        self.lines.push((self.text.len(), at));
        self.text.push_str(line);
    }

    /// Finds what is hidden, line by line without the ends of the lines, and begins anew.
    fn read(&mut self, hidden: &Hidden, places: &mut Vec<Range<usize>>) {
        for found in secrets::find(&self.text, &hidden.0) {
            let found = found.at;
            for (n, (from, at)) in self.lines.iter().enumerate() {
                let end = self.lines.get(n + 1).map_or(self.text.len(), |l| l.0);
                let line = self.text[*from..end].trim_end_matches(['\n', '\r']);
                let (a, b) = (found.start.max(*from), found.end.min(from + line.len()));
                if a < b {
                    places.push(at + a - from..at + b - from);
                }
            }
        }
        *self = Side::default();
    }
}

/// The numbers of lines before and after of `@@ -1,7 +1,9 @@ fn a()`.
fn hunk(line: &str) -> Option<(usize, usize)> {
    let mut parts = line.strip_prefix("@@ -")?.split(' ');
    let count = |part: &str| match part.split_once(',') {
        Some((_, count)) => count.parse().ok(),
        None => Some(1),
    };
    let old = count(parts.next()?)?;
    let new = count(parts.next()?.strip_prefix('+')?)?;
    (parts.next()?.trim_end() == "@@").then_some((old, new))
}

impl crate::Reader {
    /// What is hidden now.
    pub fn hidden(&self) -> Result<Hidden> {
        Hidden::of(self.connection())
    }
}

/// Was it read with something hidden in it? Written back so, the word would be lost.
pub(crate) fn is_in(text: &str) -> bool {
    text.contains(SIGN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn words_and_keys_are_hidden_and_lines_stay() {
        let hidden = Hidden(vec!["bunny hill".into()]);
        let key = format!("AKIA{}", "Q".repeat(16));
        let text = format!("a\nthe Bunny\n Hill and {key}\nbunnyhill");
        assert_eq!(hidden.mask(text), "a\nthe ▇▇▇\n ▇▇▇ and ▇▇▇\nbunnyhill");
        assert_eq!(
            hidden.mask("// a bunny\n// hill x".into()),
            "// a ▇▇▇\n// ▇▇▇ x"
        );
        let mut value = json!({ "a": ["Bunny Hill", 1], "b": { "c": "x" } });
        hidden.mask_all(&mut value);
        assert_eq!(value, json!({ "a": ["▇▇▇", 1], "b": { "c": "x" } }));
    }

    /// Each line of a difference with the sign which it had.
    #[test]
    fn a_word_over_the_lines_of_a_difference() {
        let hidden = Hidden(vec!["bunny hill".into()]);
        for (diff, shown) in [
            // On added lines, on taken out ones, on lines which stay.
            (
                "@@ -0,0 +1,2 @@\n+one bunny\n+hill end\n",
                "@@ -0,0 +1,2 @@\n+one ▇▇▇\n+▇▇▇ end\n",
            ),
            (
                "@@ -1,2 +0,0 @@\n-one bunny\n-hill end",
                "@@ -1,2 +0,0 @@\n-one ▇▇▇\n-▇▇▇ end",
            ),
            (
                "@@ -1,3 +1,3 @@\n the bunny\n hill\n-a\n+b\n",
                "@@ -1,3 +1,3 @@\n the ▇▇▇\n ▇▇▇\n-a\n+b\n",
            ),
            // Another line between: only as the file is now.
            (
                "@@ -1,2 +1,2 @@\n the bunny\n-foo\n+hill y\n",
                "@@ -1,2 +1,2 @@\n the ▇▇▇\n-foo\n+▇▇▇ y\n",
            ),
            (
                "@@ -1,2 +1,2 @@ x\n-the bunny\n+the fox\n hill\n",
                "@@ -1,2 +1,2 @@ x\n-the ▇▇▇\n+the fox\n ▇▇▇\n",
            ),
            // Marks of the text itself.
            (
                "@@ -1 +1,2 @@\n-x\n+// a bunny\n+// hill\n",
                "@@ -1 +1,2 @@\n-x\n+// a ▇▇▇\n+▇▇▇\n",
            ),
            (
                "@@ -1 +1 @@ the bunny hill\n-x\n\\ No newline at end of file\n+y\n",
                "@@ -1 +1 @@ the ▇▇▇\n-x\n\\ No newline at end of file\n+y\n",
            ),
            (
                "diff --git a/bunny hill.md b/x\n--- a/bunny hill.md\n",
                "diff --git a/▇▇▇.md b/x\n--- a/▇▇▇.md\n",
            ),
            // Not one word: before and after are two texts.
            (
                "@@ -1 +1 @@\n-the bunny\n+hill\n",
                "@@ -1 +1 @@\n-the bunny\n+hill\n",
            ),
            // A line of the file which looks like a head; and a cut one.
            (
                "@@ -1 +1,3 @@\n x\n+@@ -1 +1 @@ bunny\n+hill\n",
                "@@ -1 +1,3 @@\n x\n+@@ -1 +1 @@ ▇▇▇\n+▇▇▇\n",
            ),
            (
                "@@ -0,0 +1,9 @@\n+a bunny\n+hi",
                "@@ -0,0 +1,9 @@\n+a bunny\n+hi",
            ),
        ] {
            assert_eq!(hidden.mask_diff(diff), shown, "{diff}");
        }
        let key = format!(
            "-----BEGIN {0}-----\n+MIIE\n+-----END {0}-----",
            "PRIVATE KEY"
        );
        assert_eq!(
            hidden.mask_diff(&format!("@@ -0,0 +1,3 @@\n+{key}\n")),
            "@@ -0,0 +1,3 @@\n+▇▇▇\n+▇▇▇\n+▇▇▇\n"
        );
    }
}

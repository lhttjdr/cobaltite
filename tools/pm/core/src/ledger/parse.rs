//! The files of the ledger as they are (DESIGN.md, 11.1 and 11.3): an issue file into its fields, texts, log and time.
//! Nothing is guessed; what has another form is kept as text and named in the report.

/// One thing which was not as usual, for the report: kind, issue or file, words.
pub type Notice = (&'static str, String, String);

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct IssueFile {
    pub id: String,
    /// In the order of the file; a field which stands twice counts by its last value.
    pub fields: Vec<(String, String)>,
    pub sections: Vec<(String, String)>,
    pub log: Vec<LogLine>,
    pub time: Vec<TimeLine>,
    /// Lines of the head which are no field.
    pub loose: Vec<String>,
    pub notices: Vec<Notice>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LogLine {
    /// `2026-12-31 15:17` or `2026-12-31`; None: it has none, and has that of the line before.
    pub at: Option<String>,
    pub who: Option<String>,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TimeLine {
    /// `to` is None while it is open.
    Session {
        from: String,
        to: Option<String>,
        minutes: Option<i64>,
        who: Option<String>,
    },
    Other(String),
}

/// The lines of a text, with whether each stands in a block of code.
pub(crate) fn lines_with_code(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut fence: Option<&str> = None;
    text.split_inclusive('\n').map(move |line| {
        let word = line.trim_start();
        let mark = ["```", "~~~"].into_iter().find(|m| word.starts_with(m));
        match (fence, mark) {
            (None, Some(m)) => {
                fence = Some(m);
                (line, true)
            }
            (Some(open), Some(m)) if open == m => {
                fence = None;
                (line, true)
            }
            _ => (line, fence.is_some()),
        }
    })
}

/// The parts of a file: head without its marks, and each section with its heading.
pub(crate) struct Parts<'t> {
    pub head: &'t str,
    /// Before the first heading.
    pub before: &'t str,
    /// Heading line and body, as they stand.
    pub sections: Vec<(&'t str, &'t str)>,
}

pub(crate) fn parts(text: &str) -> Option<Parts<'_>> {
    let rest = text.strip_prefix("---\n")?;
    let end = if rest.starts_with("---\n") {
        0
    } else {
        rest.find("\n---\n")? + 1
    };
    let (head, body) = (&rest[..end], &rest[end + 4..]);
    // A block of code which nobody closed would swallow all that follows: then every heading counts.
    let marks = |m: &str| {
        body.lines()
            .filter(|l| l.trim_start().starts_with(m))
            .count()
    };
    let closed = marks("```") % 2 == 0 && marks("~~~") % 2 == 0;
    let (mut starts, mut at) = (Vec::new(), 0);
    for (line, code) in lines_with_code(body) {
        if line.starts_with("## ") && !(code && closed) {
            starts.push((at, at + line.len()));
        }
        at += line.len();
    }
    let ends = starts.iter().skip(1).map(|s| s.0).chain([body.len()]);
    let sections = starts
        .iter()
        .zip(ends)
        .map(|(s, end)| (&body[s.0..s.1], &body[s.1..end]))
        .collect();
    Some(Parts {
        head,
        before: &body[..starts.first().map_or(body.len(), |s| s.0)],
        sections,
    })
}

pub(crate) fn heading(line: &str) -> &str {
    line.trim_start_matches('#').trim()
}

/// `name: value` at the begin of a line of the head.
pub(crate) fn field(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split_once(':')?;
    let good = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_');
    good.then(|| (name, value.trim()))
}

pub(crate) fn unquoted(value: &str) -> String {
    match value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        Some(inner) => inner.replace("\\\"", "\"").replace("\\\\", "\\"),
        None => value.to_owned(),
    }
}

pub(crate) const BEFORE: &str = "(before the first heading)";

impl IssueFile {
    /// None: it is not an issue file, or is just being written.
    pub fn parse(text: &str) -> Option<IssueFile> {
        let parts = parts(text)?;
        let mut file = IssueFile::default();
        for line in parts.head.lines() {
            if let Some((name, value)) = field(line) {
                if let Some(old) = file.fields.iter_mut().find(|f| f.0 == name) {
                    file.notices.push((
                        "field twice",
                        String::new(),
                        format!("{name}: {} / {value}", old.1),
                    ));
                    old.1 = value.to_owned();
                } else {
                    file.fields.push((name.to_owned(), value.to_owned()));
                }
            } else if let (Some(item), Some(last)) =
                (line.trim_start().strip_prefix("- "), file.fields.last_mut())
            {
                // A list in lines of its own is the same as one in brackets.
                let inner = last
                    .1
                    .strip_prefix('[')
                    .and_then(|v| v.strip_suffix(']'))
                    .unwrap_or(&last.1)
                    .to_owned();
                last.1 = if inner.is_empty() {
                    format!("[{item}]")
                } else {
                    format!("[{inner}, {item}]")
                };
            } else if !line.trim().is_empty() {
                file.loose.push(line.trim().to_owned());
            }
        }
        file.id = file.get("id")?.to_owned();
        file.get("state")?;
        if !parts.before.trim().is_empty() {
            file.sections.push((
                BEFORE.to_owned(),
                parts.before.trim_matches('\n').to_owned(),
            ));
        }
        for (line, body) in parts.sections {
            match heading(line) {
                "Log" => log(body, &mut file.log),
                "Time" => time(body, &mut file.time),
                name => {
                    if file.sections.iter().any(|s| s.0 == name) {
                        file.notices
                            .push(("heading twice", String::new(), name.to_owned()));
                    }
                    file.sections
                        .push((name.to_owned(), body.trim_matches('\n').to_owned()));
                }
            }
        }
        for line in &file.loose {
            file.notices
                .push(("line without a field", String::new(), line.clone()));
        }
        let id = file.id.clone();
        file.notices.iter_mut().for_each(|n| n.1 = id.clone());
        Some(file)
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        let value = self.fields.iter().find(|f| f.0 == name)?.1.as_str();
        (!matches!(value, "" | "-" | "[]" | "null" | "none")).then_some(value)
    }

    /// `[a, b (c, d)]`: commas within brackets part nothing.
    pub fn list(&self, name: &str) -> Vec<String> {
        self.get(name).map(items).unwrap_or_default()
    }
}

fn items(value: &str) -> Vec<String> {
    let value = value
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .unwrap_or(value);
    let (mut found, mut depth, mut item) = (Vec::new(), 0, String::new());
    for c in value.chars() {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            ',' if depth <= 0 => {
                found.push(std::mem::take(&mut item));
                continue;
            }
            _ => {}
        }
        item.push(c);
    }
    found.push(item);
    found
        .iter()
        .map(|i| unquoted(i.trim()))
        .filter(|i| !i.is_empty())
        .collect()
}

/// Has a text the form of `0000-00-00`, where 0 is any digit?
fn form(text: &str, form: &str) -> bool {
    text.len() == form.len()
        && text.bytes().zip(form.bytes()).all(|(a, f)| {
            if f == b'0' {
                a.is_ascii_digit()
            } else {
                a == f
            }
        })
}

/// `2026-12-31`, and with a time behind it `2026-12-31 15:17`. Gives what follows as well.
fn date(text: &str) -> Option<(String, &str)> {
    let day = text.get(..10).filter(|d| form(d, "0000-00-00"))?;
    let rest = &text[10..];
    Some(match rest.strip_prefix([' ', 'T']).and_then(clock) {
        Some((time, rest)) => (format!("{day} {time}"), rest),
        None => (day.to_owned(), rest),
    })
}

fn clock(text: &str) -> Option<(&str, &str)> {
    Some((text.get(..5).filter(|c| form(c, "00:00"))?, &text[5..]))
}

/// A name as it stands before the colon of a log line: short, and no sentence.
fn is_name(text: &str) -> bool {
    let good = |c: char| c.is_alphanumeric() || " -_/&().".contains(c);
    text.len() <= 40
        && text.split(' ').count() <= 4
        && text.chars().next().is_some_and(char::is_alphabetic)
        && text.chars().all(good)
}

fn log(body: &str, lines: &mut Vec<LogLine>) {
    for (line, code) in lines_with_code(body) {
        let line = line.trim_end_matches('\n');
        let Some(words) = line.strip_prefix("- ").filter(|_| !code) else {
            // It goes on from the one before.
            match lines.last_mut() {
                Some(last) if !line.trim().is_empty() || code => {
                    last.text.push('\n');
                    last.text.push_str(line);
                }
                None if !line.trim().is_empty() => lines.push(LogLine {
                    at: None,
                    who: None,
                    text: line.to_owned(),
                }),
                _ => {}
            }
            continue;
        };
        lines.push(match date(words) {
            Some((at, rest)) => match rest
                .trim_start_matches([' ', ','])
                .split_once(": ")
                .filter(|(who, _)| is_name(who))
            {
                Some((who, text)) => LogLine {
                    at: Some(at),
                    who: Some(who.to_owned()),
                    text: text.to_owned(),
                },
                None => LogLine {
                    at: Some(at),
                    who: None,
                    text: words.to_owned(),
                },
            },
            // The date can stand further on: `PM 2026-12-30 15:19, D7: …`.
            None => {
                let at = words
                    .char_indices()
                    .take(60)
                    .find_map(|(i, _)| date(&words[i..]));
                LogLine {
                    at: at.map(|a| a.0),
                    who: None,
                    text: words.to_owned(),
                }
            }
        });
    }
}

fn time(body: &str, lines: &mut Vec<TimeLine>) {
    for line in body.lines().filter(|l| !l.trim().is_empty()) {
        lines.push(
            session(line)
                .unwrap_or_else(|| TimeLine::Other(line.trim_start_matches("- ").to_owned())),
        );
    }
}

/// The lines under `## Time` which have a time, each with its words.
pub(crate) fn sessions(file: &str) -> impl Iterator<Item = (TimeLine, &str)> {
    file.lines()
        .skip_while(|l| l.trim_end() != "## Time")
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .filter_map(|l| Some((session(l)?, l)))
}

/// `- 2026-12-31 13:11 → 13:13 task-investigator (2 min; …)`; the second date only when it is another day.
fn session(line: &str) -> Option<TimeLine> {
    let (from, rest) = date(line.strip_prefix("- ")?)?;
    if from.len() != 16 {
        return None;
    }
    let rest = rest.trim_start();
    let rest = ["→", "->", "–", "-"]
        .iter()
        .find_map(|a| rest.strip_prefix(a))?
        .trim_start();
    if let Some(rest) = rest.strip_prefix("(open)") {
        return Some(TimeLine::Session {
            from,
            to: None,
            minutes: None,
            who: who_of(rest),
        });
    }
    let (to, rest) = match date(rest) {
        Some((to, rest)) if to.len() == 16 => (to, rest),
        Some(_) => return None,
        None => {
            let (time, rest) = clock(rest)?;
            (format!("{} {time}", &from[..10]), rest)
        }
    };
    // Two spans in one line are no session of a known length.
    if rest.contains('→') || to < from {
        return None;
    }
    Some(TimeLine::Session {
        from,
        to: Some(to),
        minutes: minutes(rest),
        who: who_of(rest),
    })
}

/// The number before `min` at the begin of brackets.
fn minutes(rest: &str) -> Option<i64> {
    rest.split('(').skip(1).find_map(|b| {
        let digits: String = b.chars().take_while(char::is_ascii_digit).collect();
        if b[digits.len()..].trim_start().starts_with("min") {
            digits.parse().ok()
        } else {
            None
        }
    })
}

fn who_of(rest: &str) -> Option<String> {
    let mut rest = rest.trim_start_matches([' ', ',']);
    // `(4 min) task-investigator`
    if rest.starts_with('(') {
        rest = rest.split_once(')')?.1.trim_start();
    }
    let who = rest.split(['(', ',', ';', ':']).next()?.trim();
    is_name(who).then(|| who.to_owned())
}

/// A pattern of a claim without the words behind it, and one for each choice in braces: `docs/{,zh/}a.md (rows)`.
pub(crate) fn claims(text: &str) -> Vec<String> {
    let path = text.split(" (").next().unwrap_or(text).trim();
    let mut found = braces(path);
    found.retain(|p| !p.is_empty());
    found
}

fn braces(text: &str) -> Vec<String> {
    let whole = || vec![text.to_owned()];
    let Some(open) = text.find('{') else {
        return whole();
    };
    let Some(close) = text[open..].find('}').map(|n| n + open) else {
        return whole();
    };
    let ends = braces(&text[close + 1..]);
    let choices = text[open + 1..close].split(',');
    choices
        .flat_map(|c| {
            ends.iter()
                .map(move |e| format!("{}{}{e}", &text[..open], c.trim()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "---\nid: T0657\ntitle: \"A \\\"b\\\"\"\nstate: merged\nbranch: a\nbranch: b\nclaims:\n  - crates/x/**\n  - docs/{,zh/}a.md (rows 1, 2)\n07ec10f57\ndepends: []\n---\n\n## Brief\n\nDo.\n\n```\n## no heading\n```\n\n## Log\n\n- 2026-12-31 15:17 pm: one\n  more: of it\n\n- 2026-12-31, runtime-engineer: two\n- PM 2026-12-30 15:19, D7: three\n- After it: four\n\n## Time\n\n- 2026-12-31 13:11 → 13:13 task-investigator (2 min)\n- 2026-12-30 23:50 → 2026-12-31 00:10 reviewer\n- 2026-12-31 14:00 → (open) runtime-engineer\n- 2026-12-31 08:18 → 08:22 (4 min) task-investigator, loop 0\n- 2026-12-30 15:18 → 15:21, 15:57 → 16:02 runtime-engineer\n- round 2: counted in T0708\n\n## Result\n\n## Result\n\nagain\n";

    #[test]
    fn an_issue_file_with_everything_that_is_unusual() {
        let file = IssueFile::parse(FILE).unwrap();
        assert_eq!(
            (file.id.as_str(), file.get("branch"), file.get("depends")),
            ("T0657", Some("b"), None)
        );
        assert_eq!(unquoted(file.get("title").unwrap()), "A \"b\"");
        let claims: Vec<_> = file.list("claims").iter().flat_map(|c| claims(c)).collect();
        assert_eq!(claims, ["crates/x/**", "docs/a.md", "docs/zh/a.md"]);
        let sections: Vec<_> = file
            .sections
            .iter()
            .map(|(n, t)| (n.as_str(), t.as_str()))
            .collect();
        assert_eq!(
            sections,
            [
                ("Brief", "Do.\n\n```\n## no heading\n```"),
                ("Result", ""),
                ("Result", "again")
            ]
        );
        let log: Vec<_> = file
            .log
            .iter()
            .map(|l| (l.at.as_deref(), l.who.as_deref(), l.text.as_str()))
            .collect();
        assert_eq!(
            log,
            [
                (Some("2026-12-31 15:17"), Some("pm"), "one\n  more: of it"),
                (Some("2026-12-31"), Some("runtime-engineer"), "two"),
                (
                    Some("2026-12-30 15:19"),
                    None,
                    "PM 2026-12-30 15:19, D7: three"
                ),
                (None, None, "After it: four"),
            ]
        );
        let session = |from: &str, to: Option<&str>, minutes, who: &str| TimeLine::Session {
            from: from.into(),
            to: to.map(Into::into),
            minutes,
            who: Some(who.into()),
        };
        assert_eq!(
            file.time,
            [
                session(
                    "2026-12-31 13:11",
                    Some("2026-12-31 13:13"),
                    Some(2),
                    "task-investigator"
                ),
                session(
                    "2026-12-30 23:50",
                    Some("2026-12-31 00:10"),
                    None,
                    "reviewer"
                ),
                session("2026-12-31 14:00", None, None, "runtime-engineer"),
                session(
                    "2026-12-31 08:18",
                    Some("2026-12-31 08:22"),
                    Some(4),
                    "task-investigator"
                ),
                TimeLine::Other("2026-12-30 15:18 → 15:21, 15:57 → 16:02 runtime-engineer".into()),
                TimeLine::Other("round 2: counted in T0708".into()),
            ]
        );
        let kinds: Vec<_> = file.notices.iter().map(|n| (n.0, n.1.as_str())).collect();
        assert_eq!(
            kinds,
            [
                ("field twice", "T0657"),
                ("heading twice", "T0657"),
                ("line without a field", "T0657")
            ]
        );
    }

    #[test]
    fn what_is_just_being_written_is_no_issue() {
        for text in [
            "",
            "---\n",
            "---\nid: T0001\n",
            "---\nid: T0001\nstate: do",
            "---\nid: T0001\n---\n",
        ] {
            assert_eq!(IssueFile::parse(text), None, "{text:?}");
        }
    }
}

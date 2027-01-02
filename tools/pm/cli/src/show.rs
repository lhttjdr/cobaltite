//! Answers of the service as lines for a terminal.

use crate::brief;
use serde_json::Value;
use std::cell::Cell;
use std::io::Write;

/// Where agents call this program.
pub const PATH: &str = "/home/demo/Workspaces/koopa-rs/tools/pm/pm";

/// Seconds which the clocks of this machine are ahead of UTC.
#[derive(Clone, Copy)]
pub struct Clock(pub i64);

impl Clock {
    /// `14:50`
    pub fn time(self, at: &Value) -> String {
        at.as_i64().map_or("--:--".into(), |at| {
            let local = (at + self.0).rem_euclid(86_400);
            format!("{:02}:{:02}", local / 3600, local % 3600 / 60)
        })
    }

    /// `12-31 14:50`
    pub fn day(self, at: &Value) -> String {
        let Some(seconds) = at.as_i64() else {
            return "--- --:--".into();
        };
        // Days since 1970 into month and day: years begin in March here, so that a leap day is the last one.
        let days = (seconds + self.0).div_euclid(86_400) + 719_468;
        let of_era = days.rem_euclid(146_097);
        let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let month = (5 * of_year + 2) / 153;
        let day = of_year - (153 * month + 2) / 5 + 1;
        format!(
            "{:02}-{day:02} {}",
            if month < 10 { month + 3 } else { month - 9 },
            self.time(at)
        )
    }
}

/// A line to the terminal. Whoever reads it may stop reading: `pm list | head`.
pub fn out(line: &str) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

/// What a view leaves out, so that no text is cut without a word on how to read the rest. Nothing else here cuts one.
pub struct Cut {
    all: bool,
    how: String,
    used: Cell<bool>,
}

impl Cut {
    /// `how`: the command which shows everything. `all`: this is it.
    pub fn new(all: bool, how: &str) -> Cut {
        Cut {
            all,
            how: how.to_owned(),
            used: Cell::new(false),
        }
    }

    /// The first line of a text, cut to a length; the whole text when all is wanted.
    pub(crate) fn text(&self, text: &str, most: usize) -> String {
        let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
        if self.all {
            return lines.collect::<Vec<_>>().join("\n      ");
        }
        let line = lines.next().unwrap_or_default();
        if line.chars().count() <= most && lines.next().is_none() {
            return line.to_owned();
        }
        self.used.set(true);
        format!("{}…", line.chars().take(most).collect::<String>())
    }

    /// How many of so many rows are shown.
    fn rows(&self, count: usize, most: usize) -> usize {
        if self.all || count <= most {
            return count;
        }
        self.used.set(true);
        most
    }

    /// A line in the place of rows which were not even asked for.
    pub fn left_out(&self, what: &str) -> String {
        self.used.set(true);
        format!("… {what} are left out")
    }

    /// The lines as they are shown: at most so many, and the way to the rest when anything is missing.
    pub fn lines(&self, mut lines: Vec<String>, most: usize) -> Vec<String> {
        let shown = self.rows(lines.len(), most);
        let more = lines.len() - shown;
        lines.truncate(shown);
        if more > 0 {
            lines.push(format!("… {more} more lines: {}", self.how));
        } else if self.used.get() {
            lines.push(format!("… more of what ends with … : {}", self.how));
        }
        lines
    }
}

pub fn word<'v>(value: &'v Value, name: &str) -> &'v str {
    value[name].as_str().unwrap_or_default()
}

fn array<'v>(value: &'v Value, name: &str) -> &'v [Value] {
    value[name]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
}

pub fn number(value: &Value) -> String {
    value.as_f64().map_or("-".into(), |n| {
        if n.fract() == 0.0 {
            format!("{n:.0}")
        } else {
            format!("{n:.1}")
        }
    })
}

fn title(item: &Value) -> &str {
    item["short"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(word(item, "title"))
}

fn inside(text: &str) -> Vec<String> {
    text.trim_matches('\n')
        .lines()
        .map(|l| format!("  {l}"))
        .collect()
}

/// As `inside`, with the blank lines at its two ends left out.
fn inside_trimmed(lines: &[&str]) -> Vec<String> {
    let (mut start, mut end) = (0, lines.len());
    while start < end && lines[start].trim().is_empty() {
        start += 1;
    }
    while end > start && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    lines[start..end].iter().map(|l| format!("  {l}")).collect()
}

/// The lines of a fixed-form brief below its heading: each problem flagged `  ! brief: …`, then every column-0 heading
/// of the text with its content indented (DESIGN.md, 5.1). Call it only when `brief::is_fixed(text)`.
pub fn brief_lines(text: &str) -> Vec<String> {
    let mut out: Vec<String> = brief::problems(text)
        .into_iter()
        .map(|problem| format!("  ! brief: {problem}"))
        .collect();
    let lines: Vec<&str> = text.split('\n').collect();
    let heading = |line: &str| line.starts_with("## ") || line.starts_with("### ");
    let mut i = 0;
    while i < lines.len() {
        if heading(lines[i]) {
            out.push(lines[i].trim_end().to_owned());
            let mut j = i + 1;
            while j < lines.len() && !heading(lines[j]) {
                j += 1;
            }
            out.extend(inside_trimmed(&lines[i + 1..j]));
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn state(value: &str) -> String {
    value.replace('_', " ")
}

pub fn rows(found: &Value) -> Vec<String> {
    let line = |i: &Value| {
        let figures = if i["kind"] == "issue" {
            format!(
                "{:<6} {:>3} % {:>5} h  ",
                word(i, "priority"),
                i["progress"],
                number(&i["estimate_h"])
            )
        } else {
            String::new()
        };
        format!(
            "{:<10} {:<11} {figures}{}",
            word(i, "id"),
            state(word(i, "state")),
            title(i)
        )
    };
    array(found, "items").iter().map(line).collect()
}

pub fn list(found: &Value) -> Vec<String> {
    let mut lines = rows(found);
    if lines.is_empty() {
        lines.push("nothing found".into());
    } else if !found["next"].is_null() {
        lines.push("and more: --all".into());
    }
    lines
}

pub fn item(i: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let mut lines = vec![format!(
        "{} {} · {} · version {}",
        word(i, "id"),
        word(i, "title"),
        state(word(i, "state")),
        i["version"]
    )];
    lines.extend(i["short"].as_str().map(|s| format!("  {s}")));
    let of = |name: &str| i[name].as_str().map(str::to_owned);
    let count = |name: &str, unit: &str| {
        i[name]
            .as_f64()
            .map(|_| format!("{}{unit}", number(&i[name])))
    };
    let fields = [
        ("priority", of("priority")),
        ("size", of("size")),
        ("estimate", count("estimate_h", " h")),
        ("progress", count("progress", " %")),
        ("template", of("template")),
        ("parent", of("parent")),
        ("sprint", of("sprint")),
        ("delivery", of("delivery")),
        ("joined", of("joined_commit")),
        ("branch", of("branch")),
        ("worktree", of("worktree")),
        ("first", of("first")),
        ("task", of("key")),
        ("round", count("round", "")),
    ];
    lines.push(format!(
        "  {}",
        fields
            .iter()
            .filter_map(|(name, value)| Some(format!("{name} {}", value.as_ref()?)))
            .collect::<Vec<_>>()
            .join(" · ")
    ));
    for task in array(i, "tasks") {
        let who = |duty: &str| {
            array(i, "users")
                .iter()
                .find(|u| u["task"] == task["id"] && u["duty"] == duty && u["until"].is_null())
                .map(|u| format!(" · {duty} {}", word(u, "user")))
                .unwrap_or_default()
        };
        let why = task["skipped_reason"]
            .as_str()
            .map(|r| format!(" ({r})"))
            .unwrap_or_default();
        lines.push(format!(
            "  {:<10} {:<9} {:<9} round {}{}{}{why}",
            word(task, "id"),
            word(task, "key"),
            word(task, "state"),
            task["round"],
            who("author"),
            who("reviewer")
        ));
    }
    let joined = |name: &str, form: &dyn Fn(&Value) -> String| {
        array(i, name)
            .iter()
            .map(form)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let lists = [
        (
            "waits for",
            joined("depends", &|d| {
                format!(
                    "{}{}",
                    word(d, "on_item"),
                    if d["kind"] == "order" { " (order)" } else { "" }
                )
            }),
        ),
        ("claims", joined("claims", &|c| word(c, "pattern").into())),
        ("links", joined("links", &|l| word(l, "target").into())),
        (
            "exempted from",
            joined("waivers", &|w| {
                format!("{} ({})", word(w, "rule"), word(w, "reason"))
            }),
        ),
    ];
    lines.extend(
        lists
            .iter()
            .filter(|l| !l.1.is_empty())
            .map(|(name, words)| format!("  {name}: {words}")),
    );
    for section in array(i, "sections")
        .iter()
        .filter(|s| !word(s, "text").trim().is_empty())
    {
        lines.push(format!(
            "## {} (version {})",
            word(section, "name"),
            section["version"]
        ));
        let text = word(section, "text");
        if word(section, "name") == "Brief" && brief::is_fixed(text) {
            lines.extend(brief_lines(text));
        } else {
            lines.extend(inside(text));
        }
    }
    lines.extend(notices_block(i, clock));
    let reviews: Vec<_> = array(i, "reviews")
        .iter()
        .filter(|r| r["kind"] == "task")
        .map(|r| {
            format!(
                "  {} {} {} {}: {}",
                clock.day(&r["at"]),
                word(r, "item"),
                word(r, "verdict"),
                word(r, "user"),
                cut.text(word(r, "text"), 140)
            )
        })
        .collect();
    for (head, rows) in [
        ("## Reviews".into(), reviews),
        last("## Comments", array(i, "comments"), clock, cut),
        last("## Log", array(i, "log"), clock, cut),
    ] {
        if !rows.is_empty() {
            lines.push(head);
            lines.extend(rows);
        }
    }
    lines
}

/// A heading, and the last ten under it, the oldest of them first.
fn last(head: &str, entries: &[Value], clock: Clock, cut: &Cut) -> (String, Vec<String>) {
    let shown = cut.rows(entries.len(), 10);
    let head = if shown < entries.len() {
        format!("{head}, the last {shown} of {}", entries.len())
    } else {
        head.to_owned()
    };
    let rows = entries[entries.len() - shown..].iter();
    (head, rows.map(|e| entry(e, clock, cut, 200)).collect())
}

/// The human is marked as such: its words are those of the user.
fn name(user: &str) -> &str {
    if user == "human" { "用户" } else { user }
}

fn entry(e: &Value, clock: Clock, cut: &Cut, most: usize) -> String {
    let who = e["user"]
        .as_str()
        .map(|u| format!("{}: ", name(u)))
        .unwrap_or_default();
    format!(
        "  {} {who}{}",
        clock.day(&e["at"]),
        cut.text(word(e, "text"), most)
    )
}

pub fn comments(i: &Value, clock: Clock) -> Vec<String> {
    let mut lines = Vec::new();
    for comment in array(i, "comments") {
        lines.push(format!(
            "{} {} {}:",
            comment["number"],
            clock.day(&comment["at"]),
            comment["user"].as_str().map_or("old ledger", name)
        ));
        lines.extend(inside(word(comment, "text")));
    }
    if lines.is_empty() {
        lines.push("no comments".into());
    }
    lines
}

/// One line a change: `48213 12-31 14:50 pm set_state T1213 (why): state: doing → blocked`
pub fn history(found: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    const COUNTERS: [&str; 10] = [
        "version",
        "field_versions",
        "changed",
        "number",
        "item",
        "at",
        "user",
        "run",
        "since",
        "duty",
    ];
    let value = |v: &Value| match v {
        Value::String(s) => cut.text(s, 50),
        Value::Null => "–".into(),
        // Every number of this size is a time.
        Value::Number(n) if n.as_i64().is_some_and(|n| n > 1_000_000_000) => clock.day(v),
        other => other.to_string(),
    };
    let row = |row: &Value, of: &str| -> Vec<String> {
        let key = row["key"]["id"]
            .as_str()
            .or(row["key"]["item"].as_str())
            .filter(|k| *k != of)
            .map(|k| format!("{k} "))
            .unwrap_or_default();
        if row["table"] == "issue_link" {
            // It never goes away, it ends; and it is told from the end which is looked at.
            let of_key = |name: &str| word(&row["key"], name).to_owned();
            let other = if of_key("to") == of { "from" } else { "to" };
            let open = !row["after"].is_null() && row["after"]["until"].is_null();
            let sign = if open { "+" } else { "-" };
            return vec![format!("{sign} {} {}", of_key("kind"), of_key(other))];
        }
        match (row["before"].as_object(), row["after"].as_object()) {
            (Some(before), Some(after)) => {
                let fields = after
                    .iter()
                    .filter(|(n, _)| !COUNTERS.contains(&n.as_str()));
                fields
                    .map(|(n, v)| {
                        format!(
                            "{key}{n}: {} → {}",
                            value(before.get(n).unwrap_or(&Value::Null)),
                            value(v)
                        )
                    })
                    .collect()
            }
            (None, Some(after)) => {
                let words = ["text", "target", "pattern", "on_item", "title", "rule"]
                    .iter()
                    .find_map(|n| after.get(*n)?.as_str())
                    .map(|t| format!(" {}", cut.text(t, 80)))
                    .unwrap_or_default();
                vec![format!("+ {}{words}", word(row, "table"))]
            }
            _ => vec![format!("- {}", word(row, "table"))],
        }
    };
    let line = |c: &Value| {
        let of = word(c, "item");
        let whom = c["for_user"]
            .as_str()
            .map(|u| format!(" for {u}"))
            .unwrap_or_default();
        let why = c["reason"]
            .as_str()
            .map(|r| format!(" ({})", cut.text(r, 80)))
            .unwrap_or_default();
        let parts: Vec<_> = array(c, "fields").iter().flat_map(|r| row(r, of)).collect();
        format!(
            "{} {} {}{whom} {} {of}{why}: {}",
            c["seq"],
            clock.day(&c["at"]),
            name(word(c, "user")),
            word(c, "verb"),
            cut.text(&parts.join("; "), 160)
        )
    };
    let mut lines: Vec<String> = Vec::new();
    for c in array(found, "changes") {
        lines.push(line(c));
        if let Some(key) = c["told_from"].as_str() {
            lines.push(format!("words from chat {key}"));
        }
    }
    if lines.is_empty() {
        vec!["nothing was changed".into()]
    } else {
        lines
    }
}

pub fn team(found: &Value, clock: Clock, retired: bool) -> Vec<String> {
    let users: Vec<_> = array(found, "users")
        .iter()
        .filter(|u| u["kind"] == "agent" && (retired || u["state"] != "retired"))
        .collect();
    let line = |u: &&Value| {
        let what = match word(u, "state") {
            "free" if u["free_since"].is_null() => "free".into(),
            "free" => format!("free since {}", clock.day(&u["free_since"])),
            "retired" => "retired".into(),
            state => format!(
                "{} {}{}",
                word(u, "task"),
                word(u, "duty"),
                if state == "waiting" {
                    ", in review"
                } else {
                    ""
                }
            ),
        };
        let sign = u["sign"]
            .as_str()
            .map(|s| format!("  ⚠ {s}"))
            .unwrap_or_default();
        format!("{:<14} {:<20} {what}{sign}", word(u, "id"), word(u, "role"))
    };
    let mut lines: Vec<_> = users.iter().map(line).collect();
    let count = |state: &str| users.iter().filter(|u| u["state"] == state).count();
    lines.push(format!(
        "team {} · working {} · waiting {} · free {}",
        users.len() - count("retired"),
        count("working"),
        count("waiting"),
        count("free")
    ));
    lines
}

pub fn user(u: &Value, clock: Clock) -> Vec<String> {
    let mut lines = vec![format!(
        "{} {} · {} · {}",
        word(u, "id"),
        word(u, "name"),
        word(u, "role"),
        word(u, "state")
    )];
    if let Some(agent) = u["role_agent"].as_str() {
        let builtin = u["role_builtin"].as_bool() == Some(true);
        lines.push(format!(
            "  agent {agent}{}",
            if builtin { "（内置）" } else { "" }
        ));
    }
    lines.extend(u["task"].as_str().map(|s| {
        format!(
            "  {s} · {} · since {}",
            word(u, "duty"),
            clock.day(&u["since"])
        )
    }));
    lines.extend(u["run"].as_str().map(|r| {
        format!(
            "  run {r} · agent {} · last activity {}",
            u["agent_id"].as_str().unwrap_or("not known"),
            clock.day(&u["last_activity"])
        )
    }));
    lines.extend(
        u["retire_reason"]
            .as_str()
            .map(|w| format!("  retired {}: {w}", clock.day(&u["retired"]))),
    );
    lines
}

fn warnings(value: &Value) -> impl Iterator<Item = String> {
    array(value, "warnings")
        .iter()
        .filter_map(Value::as_str)
        .map(|w| format!("  ! {w}"))
}

pub fn wake(w: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let load = &w["load"];
    let reviews: Vec<_> = load["reviews"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(role, n)| format!("{role} {n}"))
        .collect();
    let found = array(w, "lines");
    let reviews = if reviews.is_empty() {
        "none".into()
    } else {
        reviews.join(", ")
    };
    let mut lines = vec![format!(
        "wake {}: {} lines · in work {} · through, not pushed {} · reviews waiting: {reviews}",
        clock.time(&w["at"]),
        found.len(),
        load["in_work"],
        load["through"]
    )];
    lines.extend(warnings(w));
    lines.extend(found.iter().map(|l| {
        let what = format!("{} {}", word(l, "item"), word(l, "key"));
        let since = if l["since"].is_null() {
            String::new()
        } else {
            clock.day(&l["since"])
        };
        format!(
            "{:<9} {:<18} {since:<11}  {}",
            word(l, "kind"),
            what.trim(),
            cut.text(word(l, "text"), 200)
        )
    }));
    lines
}

/// Each kind has its share of the 40 lines.
pub fn next(n: &Value, points: bool, cut: &Cut) -> Vec<String> {
    let line = |t: &Value| {
        let first = if t["first"].is_null() {
            ""
        } else {
            "first · "
        };
        let mut parts = String::new();
        if points {
            let marks = if t["marks"].is_null() {
                "no marks".into()
            } else {
                ["c", "m", "r", "g", "u"]
                    .map(|k| number(&t["marks"][k]))
                    .join("/")
            };
            let more = [("inherited", ", inherited"), ("written", ", written")]
                .iter()
                .filter(|(k, _)| t[*k] == true)
                .map(|(_, w)| *w)
                .collect::<String>();
            parts = format!(
                " [{marks}, own {}, order {}, {} h{more}]",
                number(&t["own"]),
                number(&t["order"]),
                number(&t["hours"])
            );
        }
        format!(
            "  {:<6} {:>5}{parts}  {first}{} · {}",
            word(t, "id"),
            number(&t["points"]),
            cut.text(word(t, "action"), 150),
            cut.text(title(t), 60)
        )
    };
    let mut lines = Vec::new();
    let alone = array(n, "ready").is_empty() && array(n, "refused").is_empty();
    for (name, head, most) in [
        ("in_work", "in work", if alone { 36 } else { 15 }),
        ("ready", "can be begun", 12),
        ("refused", "a dispatch would be refused", 8),
    ] {
        let issues = array(n, name);
        if !issues.is_empty() {
            let most = cut.rows(issues.len(), most);
            let shown = if issues.len() > most {
                format!(", the first {most}")
            } else {
                String::new()
            };
            lines.push(format!("{head}: {}{shown}", issues.len()));
            lines.extend(issues.iter().take(most).map(line));
        }
    }
    lines.push(format!(
        "in work and not through all tasks: {}",
        n["not_through"]
    ));
    lines
}

pub fn sprint(s: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let f = &s["figures"];
    let reached = match s["reached"].as_i64() {
        Some(1) => " (reached)",
        Some(_) => " (not reached)",
        None => "",
    };
    let percent = f["completion"]
        .as_i64()
        .map_or("-".into(), |c| format!("{c} %"));
    let mut lines = vec![
        format!(
            "{} · {} · {} to {}",
            word(s, "id"),
            word(s, "state"),
            clock.day(&s["from"]),
            clock.day(&s["to"])
        ),
        format!(
            "  goal: {}{reached}",
            s["goal"].as_str().unwrap_or("none yet")
        ),
        format!(
            "  chosen {} · done of them {} ({percent}) · added {} · done, not chosen {} · back {} · dropped {}",
            f["chosen"],
            f["done_of_chosen"],
            f["added"],
            f["done_not_chosen"],
            f["back"],
            f["dropped"]
        ),
    ];
    let deliveries: Vec<_> = array(s, "deliveries")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    if !deliveries.is_empty() {
        lines.push(format!("  pushed: {}", deliveries.join(", ")));
    }
    lines.extend(array(s, "issues").iter().map(|t| {
        let red = t["red"]
            .as_str()
            .map(|r| format!(" · red: {}", cut.text(r, 80)))
            .unwrap_or_default();
        format!(
            "  {:<6} {:<6} {:<11} {}{red}",
            word(t, "issue"),
            word(t, "chosen"),
            t["outcome"].as_str().unwrap_or(word(t, "state")),
            cut.text(title(t), 60)
        )
    }));
    lines.extend(warnings(s));
    let proposed = array(s, "proposed");
    if !proposed.is_empty() {
        lines.push(format!(
            "  proposed ({}):",
            s["size"]
                .as_i64()
                .map_or("no sprint before".into(), |n| format!(
                    "the last ones finished {n}"
                ))
        ));
        lines.extend(proposed.iter().map(|p| {
            format!(
                "    {:<6} {:>5} points, {}",
                word(p, "id"),
                number(&p["points"]),
                word(p, "state")
            )
        }));
    }
    lines
}

pub fn delivery(d: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let when = if d["pushed"].is_null() {
        format!("hard stop {}", clock.day(&d["stop_at"]))
    } else {
        format!("pushed {} {}", clock.day(&d["pushed"]), word(d, "commit"))
    };
    let mut lines = vec![format!(
        "{} · {} · {when}",
        word(d, "id"),
        state(word(d, "state"))
    )];
    lines.extend(array(d, "tasks").iter().map(|s| {
        format!(
            "  {:<8} {:<9} {} · round {}",
            word(s, "id"),
            word(s, "key"),
            word(s, "state"),
            s["round"]
        )
    }));
    lines.extend(array(d, "issues").iter().map(|t| {
        let red = t["red"]
            .as_str()
            .map(|r| {
                format!(
                    " · {} ({})",
                    cut.text(r, 80),
                    cut.text(word(t, "cause"), 60)
                )
            })
            .unwrap_or_default();
        format!(
            "  {:<6} {:<11} {:<9} {}{red}",
            word(t, "issue"),
            word(t, "state"),
            state(t["outcome"].as_str().unwrap_or("in it")),
            cut.text(title(t), 60)
        )
    }));
    lines.extend(notices_block(d, clock));
    lines
}

/// The block `Public-surface notices: {n}` and the two lines of each notice; nothing when there is none.
fn notices_block(item: &Value, clock: Clock) -> Vec<String> {
    let list = array(item, "notices");
    if list.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![format!("Public-surface notices: {}", list.len())];
    for n in list {
        lines.push(notice_line(n, clock));
        lines.push(notice_line2(n));
    }
    lines
}

/// `#3 T1447-2 accepted ir.reports · run, java · MF, IBM · 1a2b3c4d5e · zhang-heng · 01-02 04:40`
pub fn notice_line(n: &Value, clock: Clock) -> String {
    let label = if !word(n, "surface").is_empty() {
        word(n, "surface").to_owned()
    } else if let Some(first) = array(n, "files").first().and_then(Value::as_str) {
        first.to_owned()
    } else {
        array(n, "codes")
            .first()
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let joined = |name: &str| {
        let all: Vec<&str> = array(n, name).iter().filter_map(Value::as_str).collect();
        if all.is_empty() {
            "none".to_owned()
        } else {
            all.join(", ")
        }
    };
    let commit = array(n, "commits")
        .first()
        .and_then(Value::as_str)
        .map(|c| c.chars().take(10).collect::<String>())
        .unwrap_or_else(|| "no commit".into());
    let at = if n["accepted"].is_null() {
        &n["submitted"]
    } else {
        &n["accepted"]
    };
    format!(
        "#{} {} {} {} · {} · {} · {} · {} · {}",
        n["number"],
        word(n, "task"),
        word(n, "state"),
        label,
        joined("fronts"),
        joined("dialects"),
        commit,
        word(&n["user"], "id"),
        clock.day(at)
    )
}

/// `  files: … · codes: … · consumers: …`
pub fn notice_line2(n: &Value) -> String {
    let all = |name: &str| {
        array(n, name)
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let files = all("files");
    let mut parts = vec![format!(
        "files: {}",
        if files.is_empty() {
            "none".into()
        } else {
            files
        }
    )];
    let codes = all("codes");
    if !codes.is_empty() {
        parts.push(format!("codes: {codes}"));
    }
    let consumers = all("consumers");
    if !consumers.is_empty() {
        parts.push(format!("consumers: {consumers}"));
    }
    format!("  {}", parts.join(" · "))
}

/// `1 b307 ...`: a problem with its one action.
pub fn problems(found: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let line = |p: &Value| {
        let taken = p["taken_by"]
            .as_str()
            .map(|u| format!(" (with {u})"))
            .unwrap_or_default();
        format!(
            "{:<4} {:<10} {}  {}{taken} → {}",
            p["number"],
            word(p, "kind"),
            clock.time(&p["since"]),
            cut.text(word(p, "words"), 220),
            word(p, "action")
        )
    };
    let lines: Vec<_> = array(found, "problems").iter().map(line).collect();
    if lines.is_empty() {
        vec!["nothing is wrong".into()]
    } else {
        lines
    }
}

fn run_of(r: &Value, clock: Clock, cut: &Cut) -> String {
    format!(
        "{:<22} since {}  {}",
        word(r, "name"),
        clock.time(&r["began"]),
        cut.text(word(r, "command"), 90)
    )
}

pub fn machines(m: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let all = array(m, "machines");
    let spent = m["spent"]
        .as_f64()
        .map(|s| format!(" · {s:.1} USD today"))
        .unwrap_or_default();
    let reported = if m["reported"].is_null() {
        "never reported".into()
    } else {
        format!("reported {}", clock.time(&m["reported"]))
    };
    let mut lines = vec![format!("{} machines · {reported}{spent}", all.len())];
    for one in all {
        let signs = [
            ("starting", "starting"),
            ("drained", "drained"),
            ("full_test", "full test"),
        ];
        let mut signs: Vec<_> = signs
            .iter()
            .filter(|(n, _)| one[*n] == true)
            .map(|(_, w)| (*w).to_owned())
            .collect();
        signs.extend(one["held_for"].as_str().map(|h| format!("held for {h}")));
        if one["answers"] != true {
            signs.push("NO ANSWER".into());
        }
        lines.push(format!(
            "{:<20} {:>2} cores  {:>3} % full  load {:>5}  disk {:>3} GB free  {:>3} min left  {}",
            word(one, "id"),
            one["size"],
            number(&one["full"]),
            number(&one["load"]),
            one["disk_free_gb"]
                .as_f64()
                .map_or("-".into(), |d| format!("{d:.0}")),
            one["left"],
            signs.join(", ")
        ));
        lines.extend(
            array(one, "runs")
                .iter()
                .map(|r| format!("  {}", run_of(r, clock, cut))),
        );
    }
    lines.extend(queue(m, clock, cut));
    let problems_ = array(m, "problems");
    if !problems_.is_empty() {
        lines.push(format!("problems {}", problems_.len()));
        lines.extend(problems(m, clock, cut).iter().map(|l| format!("  {l}")));
    }
    lines
}

fn queue(m: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let waiting = array(m, "queue");
    let line = |w: &Value| {
        format!(
            "  {} {:<20} since {}  {}: {}",
            w["place"],
            word(w, "name"),
            clock.time(&w["asked"]),
            cut.text(word(w, "command"), 60),
            cut.text(word(w, "reason"), 160)
        )
    };
    let head = (!waiting.is_empty()).then(|| format!("waiting {}", waiting.len()));
    head.into_iter().chain(waiting.iter().map(line)).collect()
}

pub fn tests(t: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let mut lines = queue(t, clock, cut);
    lines.extend(array(t, "tests").iter().map(|r| {
        let end = match (
            r["ended"].as_i64(),
            r["gone"].is_null(),
            r["began"].as_i64(),
        ) {
            (Some(end), _, began) => format!(
                "{} min, {}",
                (end - began.unwrap_or(end) + 59) / 60,
                r["exit_code"]
                    .as_i64()
                    .map_or("end not known".into(), |c| format!("exit {c}"))
            ),
            (None, false, _) => "killed".into(),
            (None, true, Some(_)) => "running".into(),
            (None, true, None) => "waiting".into(),
        };
        format!(
            "{} {:<20} {:<19} {end:<18} {}",
            clock.day(&r["asked"]),
            word(r, "name"),
            r["machine"].as_str().unwrap_or("-"),
            cut.text(word(r, "command"), 80)
        )
    }));
    if lines.is_empty() {
        vec!["no test in the last day".into()]
    } else {
        lines
    }
}

/// Everything a new agent needs, in the order in which it needs it (DESIGN.md, 2.3). What the user said and the last return
/// stand there whole, however long; each other part has its share of the 80 lines.
pub fn brief(b: &Value, clock: Clock, token: &str, cut: &Cut) -> Vec<String> {
    let mut lines = vec![
        format!(
            "You are {} ({}, {}), run {}.",
            word(b, "name"),
            word(b, "user"),
            word(b, "role"),
            word(b, "run")
        ),
        format!("Give this with every command: {PATH} -t {token}"),
    ];
    let Some(task) = b["task"].as_str() else {
        lines.push("You have no task now.".into());
        return lines;
    };
    let item = &b["item"];
    lines.push(format!(
        "{task} {} · {} · round {} · {} · since {}",
        word(b, "key"),
        word(b, "duty"),
        b["round"],
        word(b, "state"),
        clock.day(&b["since"])
    ));
    lines.push(format!(
        "{} {} · {} · {} h",
        word(item, "id"),
        word(item, "title"),
        word(item, "state"),
        number(&item["estimate_h"])
    ));
    for (name, words) in [("first", "First"), ("priority_told", "Priority")] {
        if let Some(told) = item[name].as_str() {
            lines.push(format!("{words}, in the words of the user: {told}"));
        }
    }
    let notices = array(b, "notices");
    let more = b["notices_more"].as_i64().unwrap_or(0);
    if !notices.is_empty() || more > 0 {
        lines.push(format!(
            "## Public-surface notices ({})",
            notices.len() as i64 + more
        ));
        for n in notices {
            lines.push(format!("  {}", notice_line(n, clock)));
            lines.push(format!("    {}", notice_line2(n).trim_start()));
        }
        if more > 0 {
            lines.push(format!(
                "  … {more} more: pm notices {}",
                word(b, "notices_term")
            ));
        }
    }
    let mut part = |head: String, all: Vec<String>, most: usize| {
        let shown = cut.rows(all.len(), most);
        if !all.is_empty() {
            lines.push(head);
            lines.extend(all.iter().take(shown).cloned());
        }
        if all.len() > shown {
            lines.push(format!("  … {} more lines", all.len() - shown));
        }
    };
    let last = &b["last_return"];
    let brief_text = word(&b["brief"], "text");
    let (brief_all, brief_most) = if brief::is_fixed(brief_text) {
        (brief_lines(brief_text), usize::MAX)
    } else {
        (inside(brief_text), 16)
    };
    part(
        format!("## Brief (version {})", b["brief"]["version"]),
        brief_all,
        brief_most,
    );
    let (user, others): (Vec<_>, Vec<_>) = array(b, "comments")
        .iter()
        .partition(|c| c["user"] == "human");
    for comment in user {
        let head = format!(
            "## The user, {} (comment {})",
            clock.day(&comment["at"]),
            comment["number"]
        );
        part(head, inside(word(comment, "text")), usize::MAX);
    }
    part(
        format!("## Where it stands (version {})", b["stands"]["version"]),
        inside(word(&b["stands"], "text")),
        10,
    );
    part(
        format!(
            "## Last return, by {} {}",
            word(last, "user"),
            clock.day(&last["at"])
        ),
        inside(word(last, "text")),
        usize::MAX,
    );
    part(
        "## The common cause of the returns".into(),
        inside(word(last, "cause")),
        usize::MAX,
    );
    let tree = &b["tree"];
    if tree["there"] == true {
        lines.push(format!("## Worktree {}", word(tree, "folder")));
        lines.push(format!(
            "  branch {} · {} · {} files uncommitted",
            word(tree, "branch"),
            cut.text(word(tree, "commit"), 80),
            tree["uncommitted"]
        ));
    } else if !tree.is_null() {
        lines.push(format!(
            "## Worktree {}: it is not there",
            word(tree, "folder")
        ));
    }
    let list = |name: &str, field: &str| {
        let mut all: Vec<_> = array(b, name).iter().map(|v| word(v, field)).collect();
        all.dedup(); // the issue and a task of it can have the same link
        all.join(", ")
    };
    for (head, words) in [
        ("## Claims", list("claims", "pattern")),
        ("## Links", list("links", "target")),
    ] {
        if !words.is_empty() {
            lines.push(format!("{head}: {}", cut.text(&words, 600)));
        }
    }
    for (name, head) in [
        (
            "reports",
            "## Reports, the newest of each task: pm file get <id>",
        ),
        ("counted", "## Logs of the last hand-over"),
    ] {
        let files = array(b, name);
        if !files.is_empty() {
            lines.push(head.into());
            lines.extend(files.iter().map(|f| format!("  {}", file(f, clock))));
        }
    }
    let left_out = b["comments_left_out"].as_i64().unwrap_or(0);
    if left_out > 0 {
        cut.used.set(true);
    }
    let comments: Vec<_> = others.iter().map(|c| entry(c, clock, cut, 300)).collect();
    let log: Vec<_> = array(b, "log")
        .iter()
        .map(|e| entry(e, clock, cut, 160))
        .collect();
    let test = |t: &Value| {
        let code = t["exit_code"]
            .as_i64()
            .map(|c| format!(" with {c}"))
            .unwrap_or_default();
        let on = t["machine"]
            .as_str()
            .map(|m| format!(" on {m}"))
            .unwrap_or_default();
        format!(
            "  {} {}{code}{on}: {}",
            clock.day(&t["asked"]),
            word(t, "state"),
            cut.text(word(t, "command"), 100)
        )
    };
    let tests = array(b, "tests");
    let shown = cut.rows(tests.len(), 3);
    let tests: Vec<_> = tests.iter().take(shown).map(test).collect();
    let comments_head = if left_out > 0 {
        format!("## Comments of the others, {left_out} older ones left out")
    } else {
        "## Comments of the others".into()
    };
    let log_head = if b["log_left_out"].as_i64().unwrap_or(0) > 0 {
        cut.used.set(true);
        "## Log, the last lines"
    } else {
        "## Log"
    };
    for (head, rows) in [
        (comments_head.as_str(), comments),
        (log_head, log),
        ("## Test runs", tests),
    ] {
        if !rows.is_empty() {
            lines.push(head.into());
            lines.extend(rows);
        }
    }
    lines.push(match (word(b, "duty"), word(b, "state")) {
        ("author", "review") => "Next: it is in review, wait.".into(),
        ("author", "doing") => "Next: go on. pm submit \"<commit, counts, logs>\" hands it over; keep where it stands current: pm stands -".into(),
        ("author", _) => "Next: pm start. Keep where it stands current: pm stands -".to_owned(),
        _ => "Next: pm start, then pm pass \"<what you read>\" or pm return \"<points>\".".into(),
    });
    lines
}

/// What an answer to `find` and `named` costs at most, in bytes; one line about the index or the name comes on top of it.
const ANSWER: usize = 2400;

/// At most so many characters, with a sign that there are more.
fn cut(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let shown: String = text.chars().take(most - 1).collect();
    format!("{shown}…")
}

/// `T1213:45  Threads › Result  (review, done, 12-30, 3 places)`
fn place(hit: &Value, clock: Clock) -> String {
    let heading = match word(hit, "heading") {
        "" => String::new(),
        heading => format!(" › {}", cut(heading, 80)),
    };
    let places = hit["places"].as_i64().unwrap_or(1);
    let mut facts = vec![word(hit, "what").to_owned(), word(hit, "state").to_owned()];
    if hit["at"].is_i64() {
        facts.push(clock.day(&hit["at"])[..5].to_owned());
    }
    if places > 1 {
        facts.push(format!("{places} places"));
    }
    facts.retain(|f| !f.is_empty());
    let title = cut(word(hit, "title"), 80);
    let (id, line) = (word(hit, "id"), &hit["line"]);
    format!("{id}:{line}  {title}{heading}  ({})", facts.join(", "))
}

/// So many of the entries as an answer may hold, and a last line about the rest.
fn few(
    entries: Vec<String>,
    count: usize,
    all: bool,
    rest: impl Fn(usize) -> String,
) -> Vec<String> {
    let mut lines = Vec::new();
    let mut bytes = rest(count).len() + 1;
    for entry in entries {
        bytes += entry.len() + 1;
        if bytes > ANSWER && !all {
            break;
        }
        lines.push(entry);
    }
    let more = count.saturating_sub(lines.len());
    if more > 0 {
        lines.push(rest(more));
    }
    lines
}

pub fn found(f: &Value, clock: Clock, all: bool) -> Vec<String> {
    let groups = array(f, "groups");
    let count_of = |g: &Value| g["count"].as_u64().unwrap_or(0) as usize;
    let count = groups.iter().map(count_of).sum();
    let mut lines = if count == 0 {
        let words = array(f, "alone").iter().map(|w| match w["texts"].as_u64() {
            Some(0) | None => format!("{} is in none of these texts", word(w, "word")),
            Some(n) => format!("{} is in {n}", word(w, "word")),
        });
        let words = cut(&words.collect::<Vec<_>>().join("; "), 600);
        vec![if words.is_empty() {
            "What is searched? Give a word.".into()
        } else {
            format!("nothing found: {words}")
        }]
    } else {
        // The best first, whatever it is.
        let mut hits: Vec<_> = groups.iter().flat_map(|g| array(g, "hits")).collect();
        hits.sort_by_key(|h| h["order"].as_i64());
        let told = |h: &&Value| match word(h, "text") {
            "" => place(h, clock),
            text => format!("{}\n    {text}", place(h, clock)),
        };
        let kinds: Vec<_> = groups
            .iter()
            .filter(|g| count_of(g) > 0)
            .map(|g| format!("{} {}", word(g, "kind"), count_of(g)))
            .collect();
        let how = if all { "" } else { "; more with --all" };
        few(hits.iter().map(told).collect(), count, all, |more| {
            format!(
                "… {more} more; of all: {}. Narrow it with --kind, --in, --since{how}",
                kinds.join(", ")
            )
        })
    };
    if f["whole"] == false {
        lines.push("The index is being built: not everything is in it yet.".into());
    }
    if f["behind"].is_object() {
        let (since, why) = (
            clock.day(&f["behind"]["since"]),
            cut(word(&f["behind"], "why"), 200),
        );
        lines.push(format!("The index knows nothing newer than {since}: {why}"));
    }
    lines
}

pub fn named(n: &Value, clock: Clock, all: bool) -> Vec<String> {
    let count = n["count"].as_u64().unwrap_or(0) as usize;
    let head = format!("{}  {}", word(n, "id"), cut(word(n, "title"), 120));
    if count == 0 {
        return vec![head, "named nowhere".into()];
    }
    let most = if all { 160 } else { 100 };
    let places = array(n, "named").iter();
    let places = places.map(|p| format!("{}: {}", place(p, clock), cut(word(p, "text"), most)));
    let mut lines = few(places.collect(), count, all, |more| {
        format!("… {more} more{}", if all { "" } else { ": --all" })
    });
    lines.insert(0, head);
    lines
}

/// So many headings are told; of a longer page those of the higher levels.
const HEADINGS: usize = 60;

pub fn page(p: &Value, clock: Clock) -> Vec<String> {
    if let Some(text) = p["text"].as_str() {
        return vec![text.to_owned()];
    }
    let mut facts = vec![
        word(p, "kind").to_owned(),
        word(p, "source").to_owned(),
        format!("{} lines", p["lines"]),
    ];
    if p["at"].is_i64() {
        facts.push(clock.day(&p["at"]));
    }
    let mut lines = vec![format!(
        "{}  {}  ({})",
        word(p, "id"),
        word(p, "title"),
        facts.join(", ")
    )];
    let headings = array(p, "headings");
    let level = |h: &Value| h["level"].as_i64().unwrap_or(1);
    let deepest = (1..=6)
        .rev()
        .find(|l| headings.iter().filter(|h| level(h) <= *l).count() <= HEADINGS);
    let deepest = deepest.unwrap_or(1);
    for h in headings.iter().filter(|h| level(h) <= deepest) {
        let step = "  ".repeat(level(h).max(1) as usize - 1);
        lines.push(format!(
            "{:>6}  {step}{}",
            h["line"].to_string(),
            cut(word(h, "name"), 120)
        ));
    }
    let left = headings.iter().filter(|h| level(h) > deepest).count();
    if left > 0 {
        lines.push(format!(
            "… {left} lower headings are left out: pm find … --in {}, or --json",
            word(p, "id")
        ));
    }
    if let Some(rows) = p["rows"].as_object() {
        lines.push(format!(
            "columns: {}",
            word(p, "columns").replace('\t', ", ")
        ));
        let id = |name: &str| rows[name].as_str().unwrap_or("-");
        lines.push(format!(
            "{} rows, {} to {}",
            rows["count"],
            id("first"),
            id("last")
        ));
    }
    lines
}

/// `D0412 log     tests.log  12.3 KB  12-31 14:50  T1213-3  java-a  newest, counted: T1213-3 round 2`
fn file(f: &Value, clock: Clock) -> String {
    let size = f["size"].as_f64().unwrap_or(0.0);
    let size = if size < 1024.0 {
        format!("{size:.0} B")
    } else if size < 1024.0 * 1024.0 {
        format!("{:.1} KB", size / 1024.0)
    } else {
        format!("{:.1} MB", size / 1024.0 / 1024.0)
    };
    let mut facts = Vec::new();
    if f["newest"] == false {
        facts.push("an older one".to_owned());
    }
    if let Some(counted) = f["counted"].as_str() {
        facts.push(format!("counted at {counted}"));
    }
    if f["utf8"] == false && f["kind"] != "picture" {
        facts.push("not UTF-8".into());
    }
    if let Some(n) = f["masked"].as_i64().filter(|n| *n > 0) {
        facts.push(format!("{n} taken out"));
    }
    format!(
        "{} {:<8} {}  {size}  {}  {}  {}  {}",
        word(f, "id"),
        word(f, "kind"),
        word(f, "name"),
        clock.day(&f["made"]),
        word(f, "item"),
        word(f, "user"),
        facts.join(", ")
    )
    .trim_end()
    .to_owned()
}

pub fn files(f: &Value, clock: Clock) -> Vec<String> {
    let lines: Vec<_> = array(f, "files").iter().map(|f| file(f, clock)).collect();
    if lines.is_empty() {
        return vec!["no files".into()];
    }
    lines
}

fn counts(c: &Value) -> String {
    format!(
        "todo {} doing {} review {} ready {} done {} dropped {}",
        c["states"]["todo"],
        c["states"]["doing"],
        c["states"]["review"],
        c["states"]["ready"],
        c["states"]["done"],
        c["states"]["dropped"]
    )
}

pub fn burn(b: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let points = array(b, "points");
    let last = points.last().unwrap_or(&Value::Null);
    let mut lines = vec![format!(
        "burn: {} points, open {} of which {} without estimate ({} high), {} h left",
        points.len(),
        number(&last["all"]["count"]["left"]),
        b["without_estimate"]["all"],
        b["without_estimate"]["high"],
        number(&last["all"]["hours"]["left"])
    )];
    let sprint = &b["sprint"];
    lines.push(format!(
        "sprint {} {} to {}: {} issues, {} without estimate, goal {}",
        word(sprint, "id"),
        clock.day(&sprint["begin"]),
        clock.time(&sprint["end"]),
        sprint["issues"],
        sprint["without_estimate"],
        sprint["goal"]
            .as_str()
            .map_or("-".into(), |g| cut.text(g, 100))
    ));
    for p in points.iter().rev() {
        lines.push(format!(
            "  {}  open {:>4}  {:>7} h  {}  | high {:>4} {:>7} h",
            clock.day(&p["at"]),
            number(&p["all"]["count"]["left"]),
            number(&p["all"]["hours"]["left"]),
            counts(&p["all"]),
            number(&p["high"]["count"]["left"]),
            number(&p["high"]["hours"]["left"])
        ));
    }
    lines
}

pub fn ages(a: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let took = if a["took"].is_null() {
        "took: too few finished".to_owned()
    } else {
        format!(
            "took: {} finished, median {} h, 85 % within {} h",
            a["took"]["count"],
            number(&a["took"]["median"]),
            number(&a["took"]["most"])
        )
    };
    let mut lines = vec![format!("ages since {}: {took}", clock.day(&a["begin"]))];
    for item in array(a, "items") {
        let since = if item["at_least"] == true {
            "at least since begin".to_owned()
        } else {
            format!("since {}", clock.day(&item["since"]))
        };
        let reason = item["reason"]
            .as_str()
            .filter(|r| !r.is_empty())
            .map(|r| format!("  ({})", cut.text(r, 60)))
            .unwrap_or_default();
        lines.push(format!(
            "  {:<6} {:<8} {:<11} {:<7} {}{reason}",
            word(item, "id"),
            word(item, "state"),
            since,
            if item["high"] == true { "high" } else { "" },
            cut.text(word(item, "title"), 70)
        ));
    }
    lines
}

pub fn load(l: &Value, clock: Clock, _cut: &Cut) -> Vec<String> {
    let mut lines = vec![format!("load since {}:", clock.day(&l["since"]))];
    for s in array(l, "stations") {
        lines.push(format!(
            "  station {:<12} {:>7} h  now {}",
            word(s, "label"),
            number(&s["hours"]),
            s["now"]
        ));
    }
    for r in array(l, "roles") {
        let at_work: Vec<_> = array(r, "at_work")
            .iter()
            .map(|t| word(t, "id"))
            .collect();
        let review: Vec<_> = array(r, "review")
            .iter()
            .map(|t| word(t, "id"))
            .collect();
        lines.push(format!(
            "  {:<22} at work {:<26} write {} ({} high)  review {}",
            word(r, "label"),
            if at_work.is_empty() { "-".into() } else { at_work.join(" ") },
            r["write"],
            r["write_high"],
            if review.is_empty() { "-".into() } else { review.join(" ") }
        ));
    }
    lines
}

pub fn returns(r: &Value, clock: Clock, cut: &Cut) -> Vec<String> {
    let begin = if r["begin"].is_null() {
        "-".into()
    } else {
        clock.day(&r["begin"])
    };
    let mut lines = vec![format!(
        "returns since {begin}: {} kinds, {} days, {} returns whose cause is named, {} unnamed",
        array(r, "kinds").len(),
        array(r, "days").len(),
        array(r, "items")
            .iter()
            .filter(|i| !array(i, "causes").is_empty())
            .count(),
        r["unnamed"]
    )];
    for k in array(r, "kinds") {
        lines.push(format!(
            "  {:<24} reviewed {:>4}  first pass {:>4}  returned {:>4}",
            word(k, "label"),
            k["reviewed"],
            k["first"],
            k["returned"]
        ));
    }
    let causes: Vec<_> = array(r, "causes")
        .iter()
        .filter(|c| c["count"].as_i64().unwrap_or(0) > 0)
        .map(|c| format!("{} {}", word(c, "label"), c["count"]))
        .collect();
    if !causes.is_empty() {
        lines.push(format!("  causes: {}", causes.join(", ")));
    }
    for item in array(r, "items") {
        let of = word(item, "task");
        lines.push(format!(
            "  {}  {:<6} {}  {}  {}{}",
            clock.day(&item["at"]),
            word(item, "issue"),
            word(item, "kind"),
            of,
            if array(item, "causes").is_empty() {
                String::new()
            } else {
                format!("[{}] ", array(item, "causes").iter().filter_map(Value::as_str).collect::<Vec<_>>().join(","))
            },
            cut.text(word(item, "text"), 160)
        ));
    }
    lines
}

pub fn path(p: &Value, _clock: Clock, _cut: &Cut) -> Vec<String> {
    let circle: Vec<_> = array(p, "circle")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    if !circle.is_empty() {
        return vec![format!("the path: a circle through {}", circle.join(", "))];
    }
    let mut lines = vec![format!(
        "path: {} issues, {} h left, {} h to the end",
        array(p, "items").len(),
        number(&p["left"]),
        number(&p["hours"])
    )];
    for item in array(p, "items") {
        let waits: Vec<String> = array(item, "waits")
            .iter()
            .chain(array(item, "after").iter())
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        lines.push(format!(
            "  {:<6} {:<8}{} {:>6} h  begin {:>5} end {:>5} slack {:>5}  {}{}",
            word(item, "id"),
            word(item, "state"),
            if item["critical"] == true { " *" } else { "  " },
            number(&item["left"]),
            number(&item["begin"]),
            number(&item["end"]),
            number(&item["slack"]),
            if item["without_estimate"] == true { "no estimate  " } else { "" },
            if waits.is_empty() { String::new() } else { format!("waits for {}", waits.join(" ")) }
        ));
    }
    lines
}

pub fn wbs(w: &Value, clock: Clock, cut: &Cut, id: Option<&str>) -> Vec<String> {
    let mut lines = Vec::new();
    if w["made"].is_null() {
        lines.push("wbs.md: no time of making".into());
    } else {
        lines.push(format!("wbs.md of {}", clock.day(&w["made"])));
    }
    let groups = array(w, "groups");
    for g in groups {
        lines.push(format!(
            "  {:<8} {:<40} listed {:>4}  finished {:>4}",
            word(g, "id"),
            cut.text(word(g, "title"), 50),
            g["listed"],
            g["finished"]
        ));
    }
    let mut items: Vec<&Value> = array(w, "items").iter().collect();
    if let Some(id) = id {
        let chosen: Vec<&Value> = items
            .iter()
            .copied()
            .filter(|i| word(i, "id") == id || word(i, "parent") == id)
            .collect();
        if !chosen.is_empty() {
            items = chosen;
        } else {
            lines.push(format!("  no issue {id} in the tree"));
        }
    }
    for i in items {
        let tasks: Vec<_> = array(i, "tasks")
            .iter()
            .map(|t| format!("{}({})", word(t, "key"), word(t, "state")))
            .collect();
        lines.push(format!(
            "  {:<6} {:<9} {:<10}{} {} h left  {:<8} {}{}  [{}]",
            word(i, "id"),
            word(i, "state"),
            match i["group"].as_str() {
                Some(g) => g,
                None => "-",
            },
            if i["high"] == true { " high" } else { "     " },
            number(&i["left"]),
            i["parent"].as_str().unwrap_or("-"),
            cut.text(word(i, "title"), 60),
            if i["blocked"] == true { " blocked" } else { "" },
            tasks.join(" ")
        ));
    }
    lines
}

pub fn cost(c: &Value, _clock: Clock, cut: &Cut) -> Vec<String> {
    let mut lines = vec![format!(
        "cost {}: {:.2} USD of {:.0}, {} h of runs, {} agents; output {}, input {}, cache read {}, cache write {}, {} tool uses{}",
        word(c, "day"),
        c["usd"].as_f64().unwrap_or(0.0),
        c["limit"].as_f64().unwrap_or(0.0),
        number(&c["hours"]),
        c["agents"],
        number(&c["output"]),
        number(&c["input"]),
        number(&c["cache_read"]),
        number(&c["cache_write"]),
        c["tool_uses"],
        if c["unknown"].as_i64().unwrap_or(0) > 0 {
            format!(", {} unknown", c["unknown"])
        } else {
            String::new()
        }
    )];
    for item in array(c, "items") {
        lines.push(format!(
            "  {:<10} {:<10} {:>6} h  {:>7} USD  {}",
            word(item, "id"),
            word(item, "issue"),
            number(&item["hours"]),
            item["usd"].as_f64().unwrap_or(0.0),
            cut.text(word(item, "title"), 60)
        ));
    }
    lines
}

pub fn report(burn: &Value, wake: &Value, next: Option<&Value>, clock: Clock, cut: &Cut) -> Vec<String> {
    let points = array(burn, "points");
    let last = points.last().unwrap_or(&Value::Null);
    let load = &wake["load"];
    let mut lines = vec![format!(
        "report {}: open {} ({} h left), in work {}, through, not pushed {}; sprint {} goal {}",
        clock.day(&wake["at"]),
        number(&last["all"]["count"]["left"]),
        number(&last["all"]["hours"]["left"]),
        load["in_work"],
        load["through"],
        word(&burn["sprint"], "id"),
        burn["sprint"]["goal"]
            .as_str()
            .map_or("-".into(), |g| cut.text(g, 100))
    )];
    lines.extend(warnings(wake));
    lines.extend(array(wake, "lines").iter().map(|l| {
        format!(
            "  {:<9} {:<18} {}",
            word(l, "kind"),
            format!("{} {}", word(l, "item"), word(l, "key")).trim(),
            cut.text(word(l, "text"), 160)
        )
    }));
    if let Some(n) = next {
        lines.push(format!(
            "next: in work {}, can be begun {}, refused {}, not through all tasks {}",
            array(n, "in_work").len(),
            array(n, "ready").len(),
            array(n, "refused").len(),
            n["not_through"]
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn times_of_the_machine() {
        let tokyo = Clock(9 * 3600);
        assert_eq!(
            (
                tokyo.day(&json!(1_798_700_000)),
                tokyo.time(&json!(1_798_700_000))
            ),
            ("12-31 15:53".into(), "15:53".into())
        );
        assert_eq!(
            (
                tokyo.day(&json!(1_798_730_000)),
                Clock(0).day(&json!(1_835_395_200))
            ),
            ("01-01 00:13".into(), "02-29 00:00".into())
        );
        assert_eq!(tokyo.time(&Value::Null), "--:--");
    }

    #[test]
    fn what_can_be_begun_is_not_pushed_out_by_what_is_in_work() {
        let many = |n: i64| -> Vec<Value> {
            (1..=n)
                .map(|i| json!({ "id": format!("T{i:04}") }))
                .collect()
        };
        let found = json!({ "in_work": many(46), "ready": many(20), "refused": many(9), "not_through": 30 });
        let shown = |all: bool, found: &Value| {
            let cut = Cut::new(all, "pm next --all");
            cut.lines(next(found, false, &cut), 40)
        };
        let lines = shown(false, &found);
        assert_eq!(lines.len(), 40);
        for line in [
            "in work: 46, the first 15",
            "can be begun: 20, the first 12",
            "a dispatch would be refused: 9, the first 8",
            "… more of what ends with … : pm next --all",
        ] {
            assert!(lines.iter().any(|l| l == line), "{lines:#?}");
        }
        assert_eq!(shown(true, &found).len(), 46 + 20 + 9 + 4);
        assert_eq!(shown(false, &json!({ "in_work": many(46) })).len(), 39);
    }

    /// Puts a long text of several lines, each with another end, into every field of a value which is a text.
    fn lengthen(value: &mut Value, ends: &mut Vec<String>) {
        match value {
            Value::String(text) if text.starts_with('?') => {
                let end = format!("END{}.", ends.len());
                *text = format!("{}\nsecond line\n{end}", "long words ".repeat(80));
                ends.push(end);
            }
            Value::Array(all) => all.iter_mut().for_each(|v| lengthen(v, ends)),
            Value::Object(all) => all.values_mut().for_each(|v| lengthen(v, ends)),
            _ => {}
        }
    }

    /// Every view: a text which is not there to its end is told, with the command; that command shows every text to its end.
    #[test]
    fn no_text_is_cut_without_the_way_to_the_rest() {
        let clock = Clock(0);
        let entries = |user: &str, n: usize| {
            vec![json!({ "user": user, "text": "?", "at": 1, "number": 1 }); n]
        };
        let change = |fields: Value| json!({ "seq": 1, "at": 1, "user": "pm", "verb": "x", "item": "T0001", "reason": "?", "fields": [fields] });
        type View = Box<dyn Fn(&Value, &Cut) -> Vec<String>>;
        let views: Vec<(&str, Value, View)> = vec![
            (
                "item",
                json!({ "sections": [{ "name": "Brief", "text": "?" }], "reviews": [{ "kind": "task", "text": "?" }], "comments": entries("pm", 12), "log": entries("pm", 12) }),
                Box::new(move |v, c| item(v, clock, c)),
            ),
            (
                "history",
                json!({ "changes": [
                    change(json!({ "table": "issue", "key": { "item": "T0001" }, "before": { "a": "?" }, "after": { "a": "?" } })),
                    change(json!({ "table": "entry", "before": null, "after": { "text": "?" } })),
                ] }),
                Box::new(move |v, c| history(v, clock, c)),
            ),
            (
                "wake",
                json!({ "lines": [{ "kind": "RED", "text": "?" }] }),
                Box::new(move |v, c| wake(v, clock, c)),
            ),
            (
                "next",
                json!({ "ready": [{ "id": "T0001", "action": "?", "title": "?" }] }),
                Box::new(|v, c| next(v, false, c)),
            ),
            (
                "machines",
                json!({ "machines": [{ "id": "i-1", "answers": true, "runs": [{ "name": "t1", "command": "?" }] }], "queue": [{ "command": "?", "reason": "?" }], "problems": [{ "words": "?" }] }),
                Box::new(move |v, c| machines(v, clock, c)),
            ),
            (
                "tests",
                json!({ "tests": [{ "command": "?" }] }),
                Box::new(move |v, c| tests(v, clock, c)),
            ),
            (
                "sprint",
                json!({ "goal": "?", "issues": [{ "title": "?", "red": "?" }] }),
                Box::new(move |v, c| sprint(v, clock, c)),
            ),
            (
                "delivery",
                json!({ "issues": [{ "title": "?", "red": "?", "cause": "?" }] }),
                Box::new(move |v, c| delivery(v, clock, c)),
            ),
            (
                "brief",
                json!({
                    "task": "T0001-1", "item": { "id": "T0001", "first": "?" }, "brief": { "text": "?" }, "stands": { "text": "?" },
                    "last_return": { "text": "?", "cause": "?" }, "tree": { "there": true, "commit": "?" }, "links": [{ "target": "?" }],
                    "comments": ([entries("pm", 1), entries("human", 7)].concat()), "log": entries("pm", 3), "tests": vec![json!({ "command": "?" }); 5],
                }),
                Box::new(move |v, c| brief(v, clock, "t", c)),
            ),
        ];
        for (name, mut value, view) in views {
            let mut ends = Vec::new();
            lengthen(&mut value, &mut ends);
            let shown = |all: bool, most: usize| {
                let cut = Cut::new(all, "THE COMMAND");
                cut.lines(view(&value, &cut), most).join("\n")
            };
            let (part, all) = (shown(false, usize::MAX), shown(true, 1));
            assert!(
                ends.iter().any(|e| !part.contains(e)),
                "{name} cuts nothing here"
            );
            assert!(part.ends_with("THE COMMAND"), "{name}: {part}");
            for end in &ends {
                assert!(all.contains(end), "{name}: --all lacks {end}: {all}");
            }
            assert!(
                !all.contains("THE COMMAND") && !all.contains('…'),
                "{name}: {all}"
            );
            if name == "brief" {
                let words = [
                    &value["last_return"]["text"],
                    &value["last_return"]["cause"],
                    &value["item"]["first"],
                ];
                let user = value["comments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|c| c["user"] == "human")
                    .map(|c| &c["text"]);
                for whole in words.into_iter().chain(user) {
                    let end = whole.as_str().unwrap().lines().last().unwrap();
                    assert!(
                        part.contains(end),
                        "what the user said and the last return stand whole: {end}"
                    );
                }
            }
        }
    }

    #[test]
    fn long_texts_are_cut_with_a_sign() {
        let cut = Cut::new(false, "x");
        assert_eq!(cut.text("\n abc \n", 5), "abc");
        assert!(cut.lines(vec!["a".into()], 1) == ["a"]);
        assert_eq!(
            (cut.text("a\nb", 10), cut.text("abcdef", 3)),
            ("a…".into(), "abc…".into())
        );
        assert_eq!(
            cut.lines(vec!["a".into(); 3], 1),
            ["a", "… 2 more lines: x"]
        );
    }
}

/// The section 聊天 of `pm brief` (DESIGN.md 16.11): at most 8 messages, then pm chat inbox.
pub fn brief_chat(b: &Value, clock: &Clock, cut: &Cut) -> Vec<String> {
    let Some(chat) = b.get("chat") else { return Vec::new() };
    let messages = chat["messages"].as_array().map(Vec::as_slice).unwrap_or_default();
    if messages.is_empty() && chat["unread"].as_i64().unwrap_or(0) == 0 {
        return Vec::new();
    }
    let mut lines = vec![format!("## 聊天 (unread {})", chat["unread"])];
    for m in messages {
        let author = &m["author"];
        let role = author["role"]["label"].as_str().map(|r| format!("（{r}）")).unwrap_or_default();
        lines.push(format!(
            "  {} #{} {} {}{}: {}",
            word(m, "key"),
            word(m, "channel"),
            clock.time(&m["at"]),
            word(author, "name"),
            role,
            cut.text(word(m, "text"), 200)
        ));
    }
    let count = chat["count"].as_i64().unwrap_or(messages.len() as i64);
    if count > messages.len() as i64 {
        lines.push(format!("  … and {} more: pm chat read", count - messages.len() as i64));
    }
    lines.push("  pm chat inbox".into());
    lines
}

#[cfg(test)]
mod chat_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn history_prints_the_words_of_the_user_from_chat() {
        let found = json!({ "changes": [
            { "seq": 1, "at": 1_798_700_000, "user": "pm", "verb": "set_fields", "item": "T0001", "reason": null, "fields": [], "told_from": "m1" },
            { "seq": 2, "at": 1_798_700_000, "user": "pm", "verb": "log", "item": "T0001", "reason": null, "fields": [] },
        ]});
        let clock = Clock(9 * 3600);
        let lines = history(&found, clock, &Cut::new(false, "pm history T0001"));
        // The line of the change, then `words from chat <key>`; no such line for a change without told_from.
        let at = lines.iter().position(|l| l.contains("set_fields")).expect("the change line");
        assert!(lines[at + 1].contains("words from chat m1"), "{:?}", lines);
        assert_eq!(lines.iter().filter(|l| l.contains("words from chat")).count(), 1);
    }
}

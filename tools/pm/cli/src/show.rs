//! Answers of the service as lines for a terminal.

use serde_json::Value;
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

pub fn print(lines: &[String], most: usize) {
    lines.iter().take(most).for_each(|l| out(l));
    if lines.len() > most {
        out(&format!("… {} more lines: --all", lines.len() - most));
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

/// The first line of a text, cut to a length; a sign tells that there is more.
fn short(text: &str, most: usize) -> String {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let line = lines.next().unwrap_or_default();
    if line.chars().count() <= most && lines.next().is_none() {
        line.to_owned()
    } else {
        format!("{}…", line.chars().take(most).collect::<String>())
    }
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

fn state(value: &str) -> String {
    value.replace('_', " ")
}

pub fn rows(found: &Value) -> Vec<String> {
    let line = |i: &Value| {
        let figures = if i["kind"] == "task" {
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

pub fn item(i: &Value, clock: Clock) -> Vec<String> {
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
        ("step", of("key")),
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
    for step in array(i, "steps") {
        let who = |duty: &str| {
            array(i, "users")
                .iter()
                .find(|u| u["step"] == step["id"] && u["duty"] == duty && u["until"].is_null())
                .map(|u| format!(" · {duty} {}", word(u, "user")))
                .unwrap_or_default()
        };
        let why = step["skipped_reason"]
            .as_str()
            .map(|r| format!(" ({r})"))
            .unwrap_or_default();
        lines.push(format!(
            "  {:<10} {:<9} {:<9} round {}{}{}{why}",
            word(step, "id"),
            word(step, "key"),
            word(step, "state"),
            step["round"],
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
        lines.extend(inside(word(section, "text")));
    }
    let reviews: Vec<_> = array(i, "reviews")
        .iter()
        .filter(|r| r["kind"] == "step")
        .map(|r| {
            format!(
                "  {} {} {} {}: {}",
                clock.day(&r["at"]),
                word(r, "item"),
                word(r, "verdict"),
                word(r, "user"),
                short(word(r, "text"), 140)
            )
        })
        .collect();
    for (head, rows) in [
        ("## Reviews", reviews),
        ("## Comments", last(array(i, "comments"), clock)),
        ("## Log", last(array(i, "log"), clock)),
    ] {
        if !rows.is_empty() {
            lines.push(head.into());
            lines.extend(rows);
        }
    }
    lines
}

/// The last ten, the oldest of them first.
fn last(entries: &[Value], clock: Clock) -> Vec<String> {
    entries[entries.len().saturating_sub(10)..]
        .iter()
        .map(|e| entry(e, clock, 200))
        .collect()
}

/// The human is marked as such: its words are those of the user.
fn name(user: &str) -> &str {
    if user == "human" { "用户" } else { user }
}

fn entry(e: &Value, clock: Clock, most: usize) -> String {
    let who = e["user"]
        .as_str()
        .map(|u| format!("{}: ", name(u)))
        .unwrap_or_default();
    format!(
        "  {} {who}{}",
        clock.day(&e["at"]),
        short(word(e, "text"), most)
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
pub fn history(found: &Value, clock: Clock) -> Vec<String> {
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
        Value::String(s) => short(s, 50),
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
                    .map(|t| format!(" {}", short(t, 80)))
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
            .map(|r| format!(" ({})", short(r, 80)))
            .unwrap_or_default();
        let parts: Vec<_> = array(c, "fields").iter().flat_map(|r| row(r, of)).collect();
        format!(
            "{} {} {}{whom} {} {of}{why}: {}",
            c["seq"],
            clock.day(&c["at"]),
            name(word(c, "user")),
            word(c, "verb"),
            short(&parts.join("; "), 160)
        )
    };
    let lines: Vec<_> = array(found, "changes").iter().map(line).collect();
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
                word(u, "step"),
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
    lines.extend(u["step"].as_str().map(|s| {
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

pub fn wake(w: &Value, clock: Clock) -> Vec<String> {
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
            short(word(l, "text"), 200)
        )
    }));
    lines
}

/// `all`: every task. Else each kind has its share of the 40 lines.
pub fn next(n: &Value, points: bool, all: bool) -> Vec<String> {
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
            short(word(t, "action"), 150),
            short(title(t), 60)
        )
    };
    let mut lines = Vec::new();
    let alone = array(n, "ready").is_empty() && array(n, "refused").is_empty();
    for (name, head, most) in [
        ("in_work", "in work", if alone { 36 } else { 16 }),
        ("ready", "can be begun", 12),
        ("refused", "a dispatch would be refused", 8),
    ] {
        let tasks = array(n, name);
        let most = if all { usize::MAX } else { most };
        if !tasks.is_empty() {
            let shown = if tasks.len() > most {
                format!(", the first {most} (--all)")
            } else {
                String::new()
            };
            lines.push(format!("{head}: {}{shown}", tasks.len()));
            lines.extend(tasks.iter().take(most).map(line));
        }
    }
    lines.push(format!(
        "in work and not through all steps: {}",
        n["not_through"]
    ));
    lines
}

pub fn sprint(s: &Value, clock: Clock) -> Vec<String> {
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
    lines.extend(array(s, "tasks").iter().map(|t| {
        let red = t["red"]
            .as_str()
            .map(|r| format!(" · red: {}", short(r, 80)))
            .unwrap_or_default();
        format!(
            "  {:<6} {:<6} {:<11} {}{red}",
            word(t, "task"),
            word(t, "chosen"),
            t["outcome"].as_str().unwrap_or(word(t, "state")),
            short(title(t), 60)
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

pub fn delivery(d: &Value, clock: Clock) -> Vec<String> {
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
    lines.extend(array(d, "steps").iter().map(|s| {
        format!(
            "  {:<8} {:<9} {} · round {}",
            word(s, "id"),
            word(s, "key"),
            word(s, "state"),
            s["round"]
        )
    }));
    lines.extend(array(d, "tasks").iter().map(|t| {
        let red = t["red"]
            .as_str()
            .map(|r| format!(" · {} ({})", short(r, 80), short(word(t, "cause"), 60)))
            .unwrap_or_default();
        format!(
            "  {:<6} {:<11} {:<9} {}{red}",
            word(t, "task"),
            word(t, "state"),
            state(t["outcome"].as_str().unwrap_or("in it")),
            short(title(t), 60)
        )
    }));
    lines
}

/// Everything a new agent needs, in the order in which it needs it (DESIGN.md, 2.3). Each part has its share of the 80 lines.
pub fn brief(b: &Value, clock: Clock, token: &str) -> Vec<String> {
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
    let Some(step) = b["step"].as_str() else {
        lines.push("You have no step now.".into());
        return lines;
    };
    let item = &b["item"];
    lines.push(format!(
        "{step} {} · {} · round {} · {} · since {}",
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
    let mut part = |head: String, words: &str, most: usize| {
        let all = inside(words);
        if !all.is_empty() {
            lines.push(head);
            lines.extend(all.iter().take(most).cloned());
        }
        if all.len() > most {
            lines.push(format!(
                "  … {} more lines: pm show {} --all",
                all.len() - most,
                word(item, "id")
            ));
        }
    };
    let last = &b["last_return"];
    part(
        format!("## Brief (version {})", b["brief"]["version"]),
        word(&b["brief"], "text"),
        16,
    );
    part(
        format!("## Where it stands (version {})", b["stands"]["version"]),
        word(&b["stands"], "text"),
        10,
    );
    part(
        format!(
            "## Last return, by {} {}",
            word(last, "user"),
            clock.day(&last["at"])
        ),
        word(last, "text"),
        8,
    );
    part(
        "## The common cause of the returns".into(),
        word(last, "cause"),
        3,
    );
    let tree = &b["tree"];
    if tree["there"] == true {
        lines.push(format!("## Worktree {}", word(tree, "folder")));
        lines.push(format!(
            "  branch {} · {} · {} files uncommitted",
            word(tree, "branch"),
            short(word(tree, "commit"), 80),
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
        all.dedup(); // the task and a step of it can have the same link
        all.join(", ")
    };
    for (head, words) in [
        ("## Claims", list("claims", "pattern")),
        ("## Links", list("links", "target")),
    ] {
        if !words.is_empty() {
            lines.push(format!("{head}: {}", short(&words, 600)));
        }
    }
    // The words of the user stand first.
    let mut comments: Vec<_> = array(b, "comments").iter().collect();
    comments.sort_by_key(|c| c["user"] != "human");
    let comments: Vec<_> = comments.iter().map(|c| entry(c, clock, 300)).collect();
    let log: Vec<_> = array(b, "log")
        .iter()
        .map(|e| entry(e, clock, 160))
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
            short(word(t, "command"), 100)
        )
    };
    let tests: Vec<_> = array(b, "tests").iter().take(3).map(test).collect();
    for (head, rows) in [
        ("## Comments", comments),
        ("## Log, the last lines", log),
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
        let lines = next(&found, false, false);
        assert_eq!(lines.len(), 40);
        for head in [
            "in work: 46, the first 16 (--all)",
            "can be begun: 20, the first 12 (--all)",
            "a dispatch would be refused: 9, the first 8 (--all)",
        ] {
            assert!(lines.iter().any(|l| l == head), "{lines:#?}");
        }
        assert_eq!(next(&found, false, true).len(), 46 + 20 + 9 + 4);
        assert_eq!(
            next(&json!({ "in_work": many(46) }), false, false).len(),
            38
        );
    }

    #[test]
    fn long_texts_are_cut_with_a_sign() {
        assert_eq!(
            (short("a\nb", 10), short("abcdef", 3), short("\n abc \n", 5)),
            ("a…".into(), "abc…".into(), "abc".into())
        );
    }
}

//! What the files say, as rows. Nothing here looks at the database.

use super::gates::{self, Line, OF_BATCH};
use super::parse::{BEFORE, IssueFile, Notice, TimeLine, claims, unquoted};
use super::side::Side;
use super::snapshot::Snapshot;
use crate::permissions::Roles;
use crate::rows::{Fields, fields};
use crate::templates::Template;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Rows of one table without their number, in their order.
pub(crate) type Rows = Vec<Fields>;

#[derive(Debug, Default)]
pub(crate) struct Issue {
    pub item: Fields,
    pub issue: Fields,
    pub parent: Option<String>,
    /// Key, label, and the fields of `item` and `task`.
    pub tasks: Vec<(String, String, Fields)>,
    /// Name and text.
    pub sections: Vec<(String, String)>,
    pub log: Rows,
    pub comments: Rows,
    pub sessions: Rows,
    /// What was handed over, as log lines of the tasks.
    pub handed: Rows,
    pub reviews: Rows,
    pub assignments: Rows,
    /// Only in `pm/`.
    pub files: Rows,
    pub counted: Rows,
    pub depends: Rows,
    pub claims: BTreeSet<String>,
    pub links: Rows,
    pub waivers: Rows,
    pub flags: Rows,
    pub mark: Option<Fields>,
    /// Day -> row of `sprint_issue`.
    pub sprints: BTreeMap<String, Fields>,
    /// From the rows which this service wrote: nothing is to be found out.
    pub exact: bool,
    /// Id -> role and first time.
    pub users: Old,
    pub lines: Vec<Line>,
    pub keys: Vec<String>,
    /// Why it is blocked: the last line of the log which says so.
    pub blocked_because: Option<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Delivery {
    pub state: &'static str,
    /// Issue -> its link with the delivery.
    pub issues: BTreeMap<String, Fields>,
    /// Kept by this service: its own row, when the old files have none.
    pub own: Fields,
    pub tasks: Vec<(String, String, Fields)>,
    /// What was handed over, as log lines of the tasks.
    pub handed: Rows,
    pub reviews: Rows,
    pub assignments: Rows,
    /// Only in `pm/`.
    pub files: Rows,
    pub counted: Rows,
    pub users: Old,
    pub lines: Vec<Line>,
    pub keys: Vec<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Model {
    pub issues: BTreeMap<String, Issue>,
    pub deliveries: BTreeMap<String, Delivery>,
    pub notices: Vec<Notice>,
    /// Issue files which could not be read now: they stay as they are.
    pub unreadable: Vec<String>,
    pub side: Side,
}

/// Local times of the files as UTC seconds.
pub(crate) type Clock<'c> = &'c dyn Fn(&str) -> i64;

/// The words of the ledger for the states, also the old ones.
pub(crate) fn state(word: &str) -> Option<&'static str> {
    Some(
        match word.split([' ', '#', '(']).next().unwrap_or_default() {
            "todo" | "planned" | "open" => "todo",
            "doing" | "running" | "review" | "study" | "design" | "code" | "unit" => "doing",
            "blocked" | "waiting" => "blocked",
            "merge-queue" | "ready-to-merge" => "merge-queue",
            "done" | "merged" => "done",
            "dropped" => "dropped",
            _ => return None,
        },
    )
}

/// The first number of a field, as `score.py` takes it, and the words behind it.
fn number(value: &str) -> Option<(f64, &str)> {
    let from = value.find(|c: char| c.is_ascii_digit())?;
    let rest = &value[from..];
    let to = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(rest.len());
    Some((
        rest[..to].trim_end_matches('.').parse().ok()?,
        rest[to..].trim(),
    ))
}

/// Who stands in the lines of an issue: role, and when first.
pub(crate) type Old = BTreeMap<String, (Option<String>, i64)>;

struct Maker<'m> {
    roles: &'m Roles,
    templates: &'m BTreeMap<String, (Template, i64)>,
    clock: Clock<'m>,
    notices: Vec<Notice>,
    side: &'m Side,
}

/// `runtime-engineer@T1213`: a name counts only within one issue, as `gate.py` compares it.
fn former(name: &str, of: &str) -> String {
    format!("{}@{of}", name.trim())
}

impl Maker<'_> {
    /// None: the name is no role. An agent id gets the role of its agent when it is written (`apply.rs`).
    fn role_of(&self, name: &str) -> Option<String> {
        let fits = |r: &&String| {
            name.starts_with(r.as_str()) && !name[r.len()..].starts_with(char::is_alphanumeric)
        };
        self.roles
            .role
            .keys()
            .filter(fits)
            .max_by_key(|r| r.len())
            .cloned()
    }

    fn user(&self, users: &mut Old, name: &str, of: &str, at: i64) -> String {
        if name.eq_ignore_ascii_case("pm") {
            return self.roles.pm.clone().unwrap_or_else(|| "pm".into());
        }
        // One of the team of this service, which wrote the line.
        if self.side.knows(name) {
            return name.to_owned();
        }
        let id = former(name, of);
        let entry = users
            .entry(id.clone())
            .or_insert_with(|| (self.role_of(name), at));
        entry.1 = entry.1.min(at);
        id
    }

    fn template(&self, file: &IssueFile, lines: &[Line]) -> Option<&(Template, i64)> {
        let phases = file.list("phases");
        let by_phases = self
            .templates
            .values()
            .find(|(t, _)| !phases.is_empty() && t.task.iter().map(|s| &s.key).eq(phases.iter()));
        by_phases
            .filter(|(t, _)| lines.iter().all(|l| t.task(&l.gate).is_some()))
            .or_else(|| {
                file.get("kind")
                    .filter(|k| phases.is_empty() && *k != "code")
                    .and_then(|k| self.templates.get(k))
            })
            .or_else(|| self.templates.get("software"))
    }

    /// Tasks, reviews and duties of an issue or batch from its lines.
    #[allow(clippy::type_complexity)]
    fn tasks(
        &self,
        of: &str,
        template: &Template,
        lines: &[Line],
        closed: bool,
        causes: &BTreeMap<String, Vec<String>>,
        users: &mut Old,
    ) -> (Vec<(String, String, Fields)>, Rows, Rows, Rows) {
        let keys: Vec<_> = template.task.iter().map(|s| s.key.clone()).collect();
        let states = gates::states(of, lines, lines.len(), &keys);
        let id = |key: &str| {
            keys.iter()
                .position(|k| k == key)
                .map(|n| crate::names::task_id(of, n + 1))
        };
        let (mut reviews, mut handed) = (Rows::new(), Rows::new());
        let mut duties: Vec<(String, String, &str, i64, i64)> = Vec::new();
        for (n, line) in lines.iter().enumerate() {
            let Some(task) = id(&line.gate) else { continue };
            let at = (self.clock)(&line.at);
            let user = self.user(users, &line.who, of, at);
            let duty = if line.verb == "submit" {
                "author"
            } else {
                "reviewer"
            };
            match duties
                .iter_mut()
                .find(|d| d.0 == user && d.1 == task && d.2 == duty)
            {
                Some(found) => (found.3, found.4) = (found.3.min(at), found.4.max(at)),
                None => duties.push((user.clone(), task.clone(), duty, at, at)),
            }
            if line.verb == "submit" {
                let words = format!("Submitted: {}", line.what);
                handed.push(fields(
                    json!({ "item": task, "at": at, "user": user, "kind": "log", "text": words }),
                ));
            } else {
                let round = gates::states(of, lines, n, &keys)
                    [keys.iter().position(|k| *k == line.gate).unwrap_or(0)]
                .round;
                let fault = Some(&line.to)
                    .filter(|to| **to != line.gate)
                    .and_then(|to| id(to));
                let batch = OF_BATCH.contains(&line.gate.as_str()) && !line.to.is_empty();
                reviews.push(fields(json!({
                    "kind": "task", "item": task, "delivery": null, "round": round, "user": user, "verdict": line.verb, "text": line.what,
                    "fault_task": fault, "fault": batch.then_some(&line.to), "cause": null, "at": at,
                })));
            }
        }
        // The common causes stand in the self-check, one for each return from the second on.
        for key in &keys {
            let task = id(key);
            let mut causes = causes.get(&format!("{of}-{key}")).into_iter().flatten();
            let returned = reviews.iter_mut().filter(|r| {
                r["verdict"] == "return"
                    && if r["fault_task"].is_null() {
                        json!(task) == r["item"]
                    } else {
                        json!(task) == r["fault_task"]
                    }
            });
            for review in returned.skip(1) {
                review.insert("cause".into(), json!(causes.next()));
            }
        }
        let assignments = duties.into_iter().map(|(user, task, duty, since, until)| fields(json!({ "user": user, "task": task, "duty": duty, "since": since, "until": until, "end_reason": "from gates.tsv" })));
        let tasks = template.task.iter().zip(states).map(|(task, s)| {
            let state = if closed && !matches!(s.state, "done" | "skipped") { "unrecorded" } else { s.state };
            let by = s.submitted_by.map(|name| self.user(users, &name, of, i64::MAX));
            (task.key.clone(), task.label.clone(), fields(json!({ "state": state, "round": s.round, "submitted_by": by, "skipped_reason": s.skipped })))
        });
        (tasks.collect(), handed, reviews, assignments.collect())
    }

    fn issue(&mut self, file: &IssueFile, lines: Vec<Line>, snapshot: &Snapshot) -> Option<Issue> {
        let id = file.id.as_str();
        let mut issue = Issue {
            lines,
            ..Issue::default()
        };
        let mut notice =
            |kind: &'static str, words: String| self.notices.push((kind, id.to_owned(), words));
        let word = file.get("state")?;
        // Its tasks have their states from gates.tsv: the issue is not lost for a wrong word.
        let state = state(word).unwrap_or_else(|| {
            notice("unknown state", word.to_owned());
            "todo"
        });
        if !matches!(
            word,
            "todo" | "doing" | "blocked" | "merge-queue" | "done" | "dropped"
        ) {
            notice("old word for the state", word.to_owned());
        }
        let mut comments: Vec<String> = Vec::new();

        let mut told = None;
        let priority = file.get("priority").and_then(|p| {
            let (first, rest) = p.split_once(' ').unwrap_or((p, ""));
            if !rest.is_empty() || first.len() == 1 {
                notice("priority of another form", p.to_owned());
            }
            if !rest.is_empty() {
                comments.push(format!("priority: {p}"));
                told = rest
                    .contains("user")
                    .then(|| rest.trim_matches(['(', ')']).to_owned());
            }
            ["high", "medium", "low"]
                .into_iter()
                .zip(["1", "2", "3"])
                .find(|(word, digit)| first == *word || first == *digit)
                .map(|p| p.0)
        });
        let size = file
            .get("size")
            .and_then(|s| s.split([' ', '(', ',']).next())
            .filter(|s| ["XS", "S", "M", "L", "XL"].contains(s));
        if file.get("size").is_some() && size != file.get("size") {
            notice(
                "size of another form",
                file.get("size").unwrap_or_default().to_owned(),
            );
            comments.push(format!("size: {}", file.get("size").unwrap_or_default()));
        }
        let estimate = file.get("estimate_h").and_then(number);
        if estimate.is_none() {
            notice("no estimate", String::new());
        } else if let Some((_, rest)) = estimate.filter(|e| !e.1.is_empty()) {
            notice("estimate with words", rest.to_owned());
            comments.push(format!(
                "estimate_h: {}",
                file.get("estimate_h").unwrap_or_default()
            ));
        }
        let owner = file.get("owner").filter(|o| {
            let role = self.roles.role.contains_key(*o);
            if !role {
                comments.push(format!("owner: {o}"));
            }
            role
        });
        comments.extend(
            file.loose
                .iter()
                .map(|l| format!("line without a field: {l}")),
        );

        // Tasks. A closed issue without a line in gates.tsv has none: nothing is made up.
        let closed = matches!(state, "done" | "dropped");
        let mut template = Value::Null;
        let mut version = Value::Null;
        if (!closed || !issue.lines.is_empty())
            && let Some((found, number)) = self.template(file, &issue.lines)
        {
            (template, version) = (json!(found.name), json!(number));
            issue.keys = found.task.iter().map(|s| s.key.clone()).collect();
            let (found, lines) = (found.clone(), std::mem::take(&mut issue.lines));
            (issue.tasks, issue.handed, issue.reviews, issue.assignments) = self.tasks(
                id,
                &found,
                &lines,
                closed,
                &snapshot.causes,
                &mut issue.users,
            );
            issue.lines = lines;
        }

        // Who is named in the log and in the times.
        let mut last = None;
        for line in &file.log {
            let at = line.at.as_deref().map(self.clock);
            if line.at.as_deref().is_none_or(|a| a.len() != 16) {
                self.notices.push((
                    "log line without date and time",
                    id.to_owned(),
                    line.text.chars().take(60).collect(),
                ));
            }
            last = at.or(last);
            let known = line.who.as_deref().filter(|w| {
                w.eq_ignore_ascii_case("pm")
                    || self.role_of(w).is_some()
                    || self.side.knows(w)
                    || issue.users.contains_key(&former(w, id))
            });
            let (user, text) = match (known, &line.who) {
                (Some(who), _) => (
                    json!(self.user(&mut issue.users, who, id, last.unwrap_or(i64::MAX))),
                    line.text.clone(),
                ),
                (None, Some(who)) => (Value::Null, format!("{who}: {}", line.text)),
                (None, None) => (Value::Null, line.text.clone()),
            };
            let lower = line.text.to_lowercase();
            if lower.starts_with("blocked")
                || lower.contains("blocked:")
                || line.text.contains("BLOCKED")
            {
                issue.blocked_because =
                    Some(line.text.lines().next().unwrap_or_default().to_owned());
            }
            issue.log.push(fields(
                json!({ "item": id, "at": last, "user": user, "kind": "log", "text": text }),
            ));
        }
        let mut sum = 0;
        for line in &file.time {
            match line {
                TimeLine::Session {
                    from,
                    to,
                    minutes,
                    who,
                } => {
                    let (begun, ended) = ((self.clock)(from), to.as_deref().map(self.clock));
                    let user = who
                        .as_deref()
                        .map(|w| self.user(&mut issue.users, w, id, begun));
                    let (mut ended, mut minutes) =
                        (ended, minutes.or(ended.map(|e| (e - begun) / 60)));
                    if ended.is_none() && closed {
                        // Nobody ended it: it was over with the last line of the log.
                        ended = Some(last.unwrap_or(begun).max(begun));
                        minutes = ended.map(|e| (e - begun) / 60);
                        self.notices.push((
                            "session left open in a closed issue",
                            id.to_owned(),
                            from.clone(),
                        ));
                    }
                    sum += minutes.unwrap_or(0);
                    issue.sessions.push(fields(json!({ "task": id, "user": user, "from": begun, "to": ended, "minutes": minutes, "source": "ledger" })));
                }
                TimeLine::Other(words) => {
                    self.notices.push((
                        "time line of another form",
                        id.to_owned(),
                        words.chars().take(60).collect(),
                    ));
                    comments.push(format!("time: {words}"));
                }
            }
        }
        let minutes = file.get("actual_min").and_then(number).map(|m| m.0 as i64);
        if minutes.is_some_and(|m| m != sum) {
            self.notices.push((
                "actual_min is not the sum of the sessions",
                id.to_owned(),
                format!("{} / {sum}", minutes.unwrap_or(0)),
            ));
        }
        issue.comments = comments
            .into_iter()
            .map(|c| {
                fields(
                    json!({ "item": id, "at": null, "user": null, "kind": "comment", "text": c }),
                )
            })
            .collect();

        issue.sections.clone_from(&file.sections);
        issue
            .sections
            .iter_mut()
            .filter(|s| s.0 == BEFORE)
            .for_each(|s| s.0 = "Before".into());
        for (name, kind) in [
            ("after", "after"),
            ("depends", "waits_for"),
            ("blocked_by", "waits_for"),
        ] {
            // Each number counts, as for score.py; words beside them are kept as well.
            let value = file.get(name).unwrap_or_default();
            let words = value
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|w| super::is_issue(w) && *w != id);
            for word in words {
                issue.depends.retain(|d| d["to"] != word);
                issue.depends.push(fields(
                    json!({ "from": id, "to": word, "kind": kind, "until": null }),
                ));
            }
            if value.contains(|c: char| c.is_ascii_lowercase()) {
                self.notices.push((
                    "dependency with words",
                    id.to_owned(),
                    format!("{name}: {value}"),
                ));
                let words = format!("{name}: {value}");
                issue.comments.push(fields(json!({ "item": id, "at": null, "user": null, "kind": "comment", "text": words })));
            }
        }
        issue.claims = file.list("claims").iter().flat_map(|c| claims(c)).collect();
        let mut links: BTreeSet<(&str, String)> = BTreeSet::new();
        if let Some(evidence) = file.get("evidence") {
            links.extend(
                evidence
                    .trim_matches(['[', ']'])
                    .split(';')
                    .map(|p| ("page", unquoted(p.trim()))),
            );
        }
        let hex = |c: &&str| c.len() >= 7 && c.bytes().all(|b| b.is_ascii_hexdigit());
        for commits in file.list("commits") {
            links.extend(
                commits
                    .split([' ', '/'])
                    .filter(hex)
                    .map(|c| ("commit", c.to_owned())),
            );
        }
        for path in snapshot
            .files
            .keys()
            .filter(|p| p.starts_with("tasks/") && !p.ends_with(".md"))
        {
            if path
                .rsplit('/')
                .next()
                .is_some_and(|n| n.starts_with(&format!("{id}-")))
            {
                links.insert(("file", path.clone()));
            }
        }
        issue.links = links
            .into_iter()
            .map(|(kind, target)| fields(json!({ "item": id, "kind": kind, "target": target })))
            .collect();
        for (name, outcome) in [("sprint", None), ("from_sprint", Some("back"))] {
            if let Some(day) = file
                .get(name)
                .filter(|d| d.len() == 10 && d.starts_with("20"))
            {
                issue.sprints.insert(
                    day.to_owned(),
                    fields(
                        json!({ "sprint": day, "issue": id, "chosen": "start", "outcome": outcome }),
                    ),
                );
            }
        }
        issue.parent = file.get("parent").map(str::to_owned);
        let when = |name: &str| {
            file.get(name)
                .filter(|t| t.starts_with("20"))
                .map(|t| (self.clock)(t.get(..16).unwrap_or(t)))
        };
        issue.item = fields(
            json!({ "title": unquoted(file.get("title").unwrap_or(id)), "short": file.get("short").map(unquoted), "state": state }),
        );
        issue.issue = fields(json!({
            "template": template, "template_version": version, "role_wanted": owner, "priority": priority, "priority_told": told, "small": gates::small(&issue.lines),
            "size": size, "estimate_h": estimate.map(|e| e.0), "imported_min": minutes, "worktree": file.get("worktree"), "branch": file.get("branch"),
            "started": when("started"), "finished": when("finished"),
        }));
        Some(issue)
    }
}

/// The number of a batch in a field: `306`; `B306` is one too.
fn batch(value: &str) -> Option<i64> {
    let digits = value.trim().trim_start_matches('B');
    (digits.len() < 6 && !digits.is_empty()).then(|| digits.parse().ok())?
}

impl Model {
    pub fn of(
        snapshot: &Snapshot,
        roles: &Roles,
        templates: &BTreeMap<String, (Template, i64)>,
        clock: Clock<'_>,
    ) -> Model {
        let (mut lines, notices) = gates::read(&snapshot.text("gates.tsv"));
        let side = Side::of(snapshot);
        let mut maker = Maker {
            roles,
            templates,
            clock,
            notices,
            side: &side,
        };
        let mut model = Model::default();
        let mut planned: BTreeMap<String, i64> = BTreeMap::new();
        let mut batches: BTreeMap<String, i64> = BTreeMap::new();
        let table = |path: &str| {
            snapshot
                .text(path)
                .split_inclusive('\n')
                .skip(1)
                .filter_map(|l| l.strip_suffix('\n'))
                .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };
        for row in table("batches.tsv") {
            if let [issue, number, ..] = row.as_slice()
                && let Some(number) = batch(number)
            {
                batches.insert(issue.clone(), number);
            }
        }
        for (id, path) in snapshot.issues() {
            let text = snapshot.text(&path);
            let Some(file) = IssueFile::parse(&text).filter(|f| f.id == id) else {
                maker
                    .notices
                    .push(("issue file which cannot be read", id.clone(), path));
                model.unreadable.push(id);
                continue;
            };
            maker.notices.extend(file.notices.iter().cloned());
            if let Some(number) = file.get("batch").and_then(batch) {
                batches.insert(id.clone(), number);
            }
            // `sprint: 306` was a mistake: it was meant for that delivery.
            if let Some(number) = file.get("sprint").and_then(batch) {
                planned.insert(id.clone(), number);
            }
            match maker.issue(&file, lines.remove(&id).unwrap_or_default(), snapshot) {
                Some(issue) => drop(model.issues.insert(id, issue)),
                None => model.unreadable.push(id),
            }
        }
        model.deliveries(&mut maker, &batches, &planned, &mut lines);
        // Those which this service had, and the old files do not name any more.
        for (id, dump) in side.dumps.iter().filter(|d| d.1.kind == "delivery") {
            let state = ["open", "pushed", "given_up"]
                .into_iter()
                .find(|s| dump.item["state"] == json!(s))
                .unwrap_or("pushed");
            model
                .deliveries
                .entry(id.clone())
                .or_insert_with(|| Delivery {
                    state,
                    ..Delivery::default()
                });
        }
        for id in lines.keys() {
            maker.notices.push((
                "gate lines of nothing that is there",
                id.clone(),
                String::new(),
            ));
        }
        model.first_reviews(&mut maker, table("returns.tsv"));
        model.marks(&mut maker, table("scores.tsv"));
        for issue in model.issues.keys().cloned().collect::<BTreeSet<_>>() {
            let known = |id: &String| model.issues.contains_key(id);
            let of = &model.issues[&issue];
            let lost: Vec<_> = of
                .depends
                .iter()
                .map(|d| crate::work::text(d, "to").to_owned())
                .chain(of.parent.clone())
                .filter(|id| !known(id))
                .collect();
            if !lost.is_empty() {
                maker.notices.push((
                    "names an issue which is not there",
                    issue.clone(),
                    lost.join(", "),
                ));
                let of = model.issues.get_mut(&issue).expect("it was there");
                of.depends.retain(|d| !lost.iter().any(|l| d["to"] == *l));
                of.parent = of.parent.take().filter(|p| !lost.contains(p));
            }
        }
        model.notices = maker.notices;
        side.complete(&mut model, snapshot);
        model.of_side(&side, snapshot);
        model.side = side;
        model
    }

    fn deliveries(
        &mut self,
        maker: &mut Maker<'_>,
        batches: &BTreeMap<String, i64>,
        planned: &BTreeMap<String, i64>,
        lines: &mut BTreeMap<String, Vec<Line>>,
    ) {
        let mut inside: BTreeMap<i64, BTreeSet<&String>> = BTreeMap::new();
        for (issue, number) in batches {
            if self.issues.contains_key(issue) {
                inside.entry(*number).or_default().insert(issue);
            } else {
                maker.notices.push((
                    "batch of an issue which is not there",
                    issue.clone(),
                    number.to_string(),
                ));
            }
        }
        // One which was planned, or tested and then lost all its issues.
        for number in planned.values().copied().chain(
            lines
                .keys()
                .filter_map(|id| id.strip_prefix('B').and_then(batch)),
        ) {
            inside.entry(number).or_default();
        }
        let state = |issue: &str| {
            self.issues
                .get(issue)
                .and_then(|t| t.item["state"].as_str())
                .unwrap_or_default()
                .to_owned()
        };
        // All issues of a batch become `merged` together, with its push.
        let pushed = |issues: &BTreeSet<&String>| issues.iter().any(|t| state(t) == "done");
        let newest = inside
            .iter()
            .filter(|(_, issues)| pushed(issues))
            .map(|(n, _)| *n)
            .max()
            .unwrap_or(0);
        for (number, issues) in &inside {
            let id = format!("B{number:03}");
            let over = *number <= newest;
            let mut delivery = Delivery {
                state: if !over {
                    "open"
                } else if pushed(issues) {
                    "pushed"
                } else {
                    "given_up"
                },
                ..Delivery::default()
            };
            for issue in issues {
                let (planned, until) = match (over, state(issue).as_str()) {
                    (true, "done") => (0, None),
                    (true, _) | (_, "dropped") => (0, Some(0)),
                    // Named in the file before it is through.
                    (false, "merge-queue") => (0, None),
                    (false, _) => (1, None),
                };
                delivery
                    .issues
                    .insert((*issue).clone(), contains(&id, issue, planned, until));
            }
            for (issue, _) in planned
                .iter()
                .filter(|(t, n)| *n == number && !batches.contains_key(*t))
            {
                if !over && !matches!(state(issue).as_str(), "done" | "dropped") {
                    delivery
                        .issues
                        .insert(issue.clone(), contains(&id, issue, 1, None));
                }
            }
            if let Some((template, _)) = maker.templates.get("delivery") {
                let lines = lines.remove(&format!("B{number}")).unwrap_or_default();
                (
                    delivery.tasks,
                    delivery.handed,
                    delivery.reviews,
                    delivery.assignments,
                ) = maker.tasks(
                    &id,
                    &template.clone(),
                    &lines,
                    over,
                    &BTreeMap::new(),
                    &mut delivery.users,
                );
                if delivery.state == "pushed"
                    && let Some(push) = delivery
                        .tasks
                        .iter_mut()
                        .find(|t| t.0 == crate::delivery::PUSH)
                {
                    push.2.insert("state".into(), json!("done"));
                }
                delivery.keys = template.task.iter().map(|s| s.key.clone()).collect();
                delivery.lines = lines;
            }
            self.deliveries.insert(id, delivery);
        }
        for (id, issue) in &mut self.issues {
            let of = self.deliveries.iter().find(|(_, d)| {
                d.issues
                    .get(id)
                    .is_some_and(|r| r["planned"] == json!(0) && r["until"].is_null())
            });
            issue
                .issue
                .insert("delivery".into(), json!(of.map(|d| d.0)));
        }
    }

    /// Deliveries as this service kept them: what the old files cannot say of them, and those which they do not know.
    fn of_side(&mut self, side: &Side, snapshot: &Snapshot) {
        for (id, dump) in side.dumps.iter().filter(|d| d.1.kind == "delivery") {
            let Some(delivery) = self.deliveries.get_mut(id) else {
                continue;
            };
            delivery.own.clone_from(&dump.own);
            delivery.files = dump.list("files");
            delivery.counted = dump.list("counted");
            // The old files know when it was pushed since; else its state is the one that was kept.
            if delivery.state != "pushed"
                && let Some(state) = ["open", "pushed", "given_up"]
                    .into_iter()
                    .find(|s| dump.item["state"] == json!(s))
            {
                delivery.state = state;
            }
            if dump.sum == super::side::sum(snapshot, id, None) {
                delivery.tasks = super::side::tasks_of(dump);
                delivery.reviews = dump.list("reviews");
                delivery.assignments = dump.list("assignments");
                delivery.handed = dump
                    .list("entries")
                    .into_iter()
                    .filter(|e| crate::work::text(e, "item") != id)
                    .collect();
            }
        }
        // The rows of its issues stand with the issues.
        for (id, dump) in side.dumps.iter().filter(|d| d.1.kind == "issue") {
            let exact = self.issues.get(id).is_some_and(|t| t.exact);
            for row in dump.list("deliveries") {
                let Some(delivery) = self.deliveries.get_mut(crate::work::text(&row, "from"))
                else {
                    continue;
                };
                if exact || !delivery.issues.contains_key(id) && !row["until"].is_null() {
                    delivery.issues.insert(id.clone(), row);
                }
            }
        }
    }

    fn first_reviews(&mut self, maker: &mut Maker<'_>, rows: Vec<Vec<String>>) {
        for row in rows {
            let [number, of, verdict, words, ..] = row.as_slice() else {
                maker.notices.push((
                    "line of returns.tsv of another form",
                    String::new(),
                    row.join(" "),
                ));
                continue;
            };
            // `T0858 (2nd)`: what stands behind the issue goes with the words.
            let (id, more) = of.split_once(' ').unwrap_or((of, ""));
            let words = format!("{more} {words}");
            let delivery = batch(number)
                .map(|n| format!("B{n:03}"))
                .filter(|b| self.deliveries.contains_key(b));
            let known = matches!(verdict.as_str(), "pass" | "return");
            let (item, words, reviews) =
                match (self.issues.get_mut(id).filter(|_| known), &delivery) {
                    (Some(issue), _) => {
                        (id.to_owned(), words.trim().to_owned(), &mut issue.reviews)
                    }
                    // `B302`, `join`, `IT case 23`: about the delivery itself.
                    (None, Some(of_it)) if known && !super::is_issue(id) => (
                        of_it.clone(),
                        format!("{of}: {}", words.trim()),
                        &mut self
                            .deliveries
                            .get_mut(of_it)
                            .expect("it was found")
                            .reviews,
                    ),
                    _ => {
                        maker.notices.push((
                            "line of returns.tsv of no issue",
                            of.clone(),
                            verdict.clone(),
                        ));
                        continue;
                    }
                };
            reviews.push(fields(json!({
                "kind": "first", "item": item, "delivery": delivery, "round": null, "user": null, "verdict": verdict, "text": words,
                "fault_task": null, "fault": null, "cause": null, "at": null,
            })));
        }
    }

    fn marks(&mut self, maker: &mut Maker<'_>, rows: Vec<Vec<String>>) {
        for row in rows {
            let marks: Vec<_> = row
                .iter()
                .skip(1)
                .take(5)
                .filter_map(|m| m.parse::<f64>().ok())
                .collect();
            let (Some(id), 5, Some(ground)) = (row.first(), marks.len(), row.get(6)) else {
                maker.notices.push((
                    "line of scores.tsv of another form",
                    String::new(),
                    row.join(" ").chars().take(60).collect(),
                ));
                continue;
            };
            let Some(issue) = self.issues.get_mut(id) else {
                maker
                    .notices
                    .push(("marks of no issue", id.clone(), String::new()));
                continue;
            };
            let whole = |n: usize| marks[n].round() as i64;
            if marks.iter().any(|m| m.fract() != 0.0) {
                maker
                    .notices
                    .push(("mark which is a fraction", id.clone(), row[1..6].join(" ")));
            }
            issue.mark = Some(fields(
                json!({ "c": whole(0), "m": whole(1), "r": whole(2), "g": whole(3), "u": whole(4), "ground": ground }),
            ));
        }
    }
}

/// `until` 0: it was taken out, and the files do not say when.
fn contains(delivery: &str, issue: &str, planned: i64, until: Option<i64>) -> Fields {
    fields(
        json!({ "from": delivery, "to": issue, "kind": "contains", "planned": planned, "until": until }),
    )
}

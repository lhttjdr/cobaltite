//! The board, the backlog and the page of an issue (DESIGN.md, 7.6 and 11.1): issues with their tasks by kind of work.
//!
//! Only reading. The rows below are still those of before (`task` for an issue, `step` for a task, `delivery`): what they mean as
//! issues and tasks, with the states of `workflow.toml`, is worked out here. What the files do not say is a notice, never a guess.

use crate::agents::{Agents, AtWork};
use crate::change::{shown, state_of};
use crate::facts::{Facts, is_being_joined, kind_of, of_the_pm, told};
use crate::keep::Begun;
use crate::ledger::TimeLine;
use crate::names::{owner_of, parts_of};
use crate::points;
use crate::rows::{Fields, query};
use crate::templates::{Finish, Kind, Template};
use crate::wake::set_at;
use crate::work::text;
use crate::workflow::Workflows;
use crate::{Reader, Result, bad};
use pm_api::board::*;
use rusqlite::ToSql;
use serde::Deserialize;
use serde_json::json;
use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap};

pub(crate) const DAY: i64 = 24 * 3600;
/// Without a sign of life for so long an agent is quiet, and after the second it is at work no more.
const QUIET: i64 = 30 * 60;
const GONE: i64 = 120 * 60;
/// An agent which ended longer ago says nothing about the work of now.
const LONG_AGO: i64 = 14 * DAY;
/// 大目标: `epics.toml`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Epics {
    #[serde(default)]
    epic: Vec<Epic>,
    #[serde(default)]
    issues: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Epic {
    id: String,
    label: String,
}

impl Epics {
    /// Those which were loaded last; none before.
    pub(crate) fn loaded(connection: &rusqlite::Connection) -> Result<Epics> {
        let sql = "SELECT text FROM setting WHERE name = 'epics' ORDER BY version DESC LIMIT 1";
        match query(connection, sql, &[])?.pop() {
            Some(row) => Epics::parse(text(&row, "text")),
            None => Ok(Epics::default()),
        }
    }

    pub(crate) fn is_one(&self, id: &str) -> bool {
        self.epic.iter().any(|e| e.id == id)
    }

    pub(crate) fn named(&self, id: &str) -> Option<Named> {
        let epic = self.epic.iter().find(|e| e.id == id)?;
        Some(named(&epic.id, &epic.label))
    }

    pub(crate) fn all(&self) -> Vec<Named> {
        self.epic.iter().map(|e| named(&e.id, &e.label)).collect()
    }

    /// The id of the 大目标 of an issue.
    pub(crate) fn id_of(&self, issue: &str) -> Option<&str> {
        self.issues.get(issue).map(String::as_str)
    }

    pub fn parse(text: &str) -> Result<Epics> {
        let epics: Epics = toml::from_str(text)
            .map_err(|e| bad(format!("epics.toml: {}", e.to_string().trim_end())))?;
        let unknown = epics
            .issues
            .iter()
            .find(|(_, e)| !epics.epic.iter().any(|k| k.id == **e));
        if let Some((issue, epic)) = unknown {
            return Err(bad(format!(
                "epics.toml: {issue} names {epic}, which is no epic."
            )));
        }
        Ok(epics)
    }

    fn of(&self, issue: &str) -> Option<Named> {
        let id = self.issues.get(issue)?;
        let epic = self.epic.iter().find(|e| e.id == *id)?;
        Some(named(&epic.id, &epic.label))
    }
}

/// What is not in the database.
pub struct Around<'a> {
    pub agents: &'a Agents,
    pub epics: &'a Epics,
    pub workflow_fault: Option<String>,
    /// What is wrong with `roles.toml` or `.claude/agents` on `main` (2.7).
    pub roles_fault: Option<String>,
    /// `.claude/ledger` and the main checkout.
    pub ledger: &'a std::path::Path,
    pub repository: &'a std::path::Path,
    /// When full tests of a delivery (`B309`) began, in their order: the files have no line of one.
    pub tests: BTreeMap<String, Vec<i64>>,
    pub now: i64,
}

pub(crate) fn named(id: &str, label: &str) -> Named {
    Named {
        id: id.into(),
        label: label.into(),
    }
}

/// An issue as all answers have it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Whole {
    pub id: String,
    pub version: Option<i64>,
    pub kind: String,
    /// A push ends it.
    pub by_push: bool,
    pub title: String,
    pub long_title: Option<String>,
    pub epic: Option<Named>,
    /// `todo`, `doing`, `blocked`, `merge-queue`, `done`, `dropped`: what the file says, in one set of words.
    pub file: String,
    /// The word itself.
    pub word: String,
    pub state: String,
    pub category: Category,
    pub since: Option<i64>,
    pub pushed: Option<i64>,
    pub not_pushed: bool,
    pub priority: Option<String>,
    pub points: Option<f64>,
    /// Its place in the order of work.
    pub place: usize,
    pub estimate_h: Option<f64>,
    pub flag: Option<Flag>,
    pub delivery: Option<String>,
    pub sprint: Option<String>,
    pub came_from: Option<String>,
    pub tasks: Vec<TaskRow>,
    /// Task -> why it was left out.
    pub left_out: HashMap<String, String>,
    pub notices: Vec<Notice>,
    /// Tasks whose state no row has: the files or an agent tell it.
    pub begun: Vec<Begun>,
}

/// A line of `gates.tsv`, as the import kept it.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub at: i64,
    pub verb: &'static str,
    /// The step at which it stands.
    pub step: String,
    /// Where a return went, when to another step.
    pub to: Option<String>,
    pub role: String,
    pub by: Option<String>,
    pub round: Option<i64>,
    pub text: String,
    pub cause: Option<String>,
}

impl Line {
    /// The step to which it gave its state.
    fn at_step(&self) -> &str {
        self.to.as_deref().unwrap_or(&self.step)
    }
}

/// A hand-over is of the round which the returns before it have reached.
pub(crate) fn rounds(lines: &mut [Line]) {
    let mut returns: HashMap<String, i64> = HashMap::new();
    for line in lines {
        let round = returns.entry(line.step.clone()).or_insert(1);
        line.round = line.round.or(Some(*round));
        if line.verb == "return" {
            *round += 1;
        }
    }
}

/// All that is read once for an answer.
pub(crate) struct Desk<'r> {
    pub reader: &'r Reader,
    pub around: &'r Around<'r>,
    pub flows: Workflows,
    pub version: i64,
    pub mirror: bool,
    pub templates: HashMap<(String, i64), Template>,
    pub roles: HashMap<String, String>,
    working: Vec<AtWork>,
    /// Who has which task, when this service rules.
    assigned: HashMap<(String, String), Fields>,
    /// Task -> since when somebody had it as its author, then.
    authors: HashMap<String, Vec<i64>>,
    pub facts: Facts,
    /// Issue -> its type and the version of it.
    types: HashMap<String, (String, i64)>,
    // What several parts of one answer need, read once.
    all_lines: OnceCell<HashMap<String, Vec<Line>>>,
    all_steps: OnceCell<Steps>,
    order: OnceCell<HashMap<String, (usize, Option<f64>)>>,
}

/// The rows of the tasks by issue, and of each issue those which are open: whose turn it is.
struct Steps {
    of: HashMap<String, Vec<Fields>>,
    turns: HashMap<String, Vec<String>>,
}

/// The value of a cell, worked out when it is asked for the first time.
fn once<T>(cell: &OnceCell<T>, make: impl FnOnce() -> Result<T>) -> Result<&T> {
    if cell.get().is_none() {
        let _ = cell.set(make()?);
    }
    Ok(cell.get().expect("it was set"))
}

pub(crate) fn number(row: &Fields, name: &str) -> Option<i64> {
    row[name].as_i64()
}

pub(crate) fn word(row: &Fields, name: &str) -> Option<String> {
    row[name].as_str().map(str::to_owned)
}

fn is_open(task: &TaskRow) -> bool {
    !matches!(task.category, Category::Done | Category::Out)
}

impl<'r> Desk<'r> {
    pub fn new(reader: &'r Reader, around: &'r Around<'r>) -> Result<Desk<'r>> {
        let rows = |sql: &str| query(reader.connection(), sql, &[]);
        let mut templates = HashMap::new();
        for row in rows("SELECT * FROM template ORDER BY version")? {
            let version = number(&row, "version").unwrap_or(0);
            templates.insert(
                (text(&row, "name").to_owned(), version),
                Template::parse(text(&row, "text"))?,
            );
        }
        let roles = rows("SELECT name, label FROM role")?
            .iter()
            .map(|r| (text(r, "name").to_owned(), text(r, "label").to_owned()))
            .collect();
        let loaded_roles = crate::permissions::Roles::of(reader.connection()).unwrap_or_default(); // `wake` tells of a fault
        let setting = |name: &str| -> Result<Option<Fields>> {
            let sql =
                "SELECT version, text FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1";
            Ok(query(reader.connection(), sql, &[&name])?.pop())
        };
        let mirror = setting("mode")?.is_some_and(|r| r["text"] == json!("mirror"));
        let mut authors: HashMap<String, Vec<i64>> = HashMap::new();
        let sql = "SELECT task, since FROM assignment WHERE duty = 'author' ORDER BY since";
        for row in rows(sql)? {
            let since = number(&row, "since").unwrap_or(0);
            authors
                .entry(text(&row, "task").to_owned())
                .or_default()
                .push(since);
        }
        let mut desk = Desk {
            flows: Workflows::of(reader.connection())?,
            version: setting(crate::workflow::SETTING)?
                .and_then(|r| number(&r, "version"))
                .unwrap_or(0),
            mirror,
            templates,
            roles,
            assigned: if mirror {
                HashMap::new()
            } else {
                crate::change::assigned(reader.connection())?
            },
            authors,
            working: around.agents.since(around.now - LONG_AGO, &loaded_roles),
            reader,
            around,
            facts: Facts::default(),
            types: rows("SELECT item, template, template_version FROM issue")?
                .iter()
                .filter_map(|r| {
                    let of = (word(r, "template")?, number(r, "template_version")?);
                    Some((text(r, "item").to_owned(), of))
                })
                .collect(),
            all_lines: OnceCell::new(),
            all_steps: OnceCell::new(),
            order: OnceCell::new(),
        };
        if mirror {
            desk.facts = reader.facts()?;
        }
        Ok(desk)
    }

    pub fn rows(&self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Vec<Fields>> {
        query(self.reader.connection(), sql, parameters)
    }

    /// `issues`: all which are open.
    pub fn head(&self, issues: &[Whole]) -> Result<Head> {
        let of_files = self.facts.notices.iter();
        let notices = of_files.chain(issues.iter().flat_map(|i| &i.notices));
        let notices = notices.cloned().collect();
        Ok(Head {
            not_pushed: issues.iter().filter(|i| i.not_pushed).count() as i64,
            change: self.reader.last_change()?,
            mode: if self.mirror { "mirror" } else { "service" }.into(),
            read_at: self.around.now,
            workflow: self.version,
            workflow_fault: self.around.workflow_fault.clone(),
            roles_fault: self.around.roles_fault.clone(),
            notices,
        })
    }

    pub fn role(&self, id: &str) -> Named {
        named(id, self.roles.get(id).map_or(id, String::as_str))
    }

    /// Who stands in a line: the role, or the duty of a name of the old ledger whose role nobody knows.
    pub fn role_in(&self, line: &Line) -> Named {
        match (line.role.as_str(), line.verb) {
            ("", "submit") => named("", "作者"),
            ("", _) => named("", "评审人"),
            (role, _) => self.role(role),
        }
    }

    pub fn category(&self, state: &str) -> Category {
        self.flows
            .state(state)
            .map_or(Category::Todo, |s| s.category)
    }

    /// The state of an issue is the first of its category.
    fn of_category(&self, category: Category) -> String {
        let states = &self.flows.for_kind("").states;
        states
            .iter()
            .find(|s| self.category(s) == category)
            .cloned()
            .unwrap_or_default()
    }

    /// The newest version of a type.
    pub fn newest(&self, name: &str) -> Option<&Template> {
        self.templates
            .iter()
            .filter(|(k, _)| k.0 == name)
            .max_by_key(|(k, _)| k.1)
            .map(|(_, t)| t)
    }

    /// The issues which `which` finds, a condition on `i` and `t`.
    pub fn issues(&self, which: &str, parameters: &[&dyn ToSql]) -> Result<Vec<Whole>> {
        let sql = format!(
            "SELECT i.*, t.template, t.template_version, t.priority, t.estimate_h, t.sprint, t.finished
            FROM item i JOIN issue t ON t.item = i.id WHERE {which} ORDER BY i.id"
        );
        let rows = self.rows(&sql, parameters)?;
        let lines = self.lines()?;
        let steps = self.steps()?;
        let pairs = |sql: &str| -> Result<HashMap<String, String>> {
            let rows = self.rows(sql, &[])?;
            let pair = |r: &Fields| (text(r, "issue").to_owned(), text(r, "of").to_owned());
            Ok(rows.iter().map(pair).collect())
        };
        // The later one counts.
        let carried = pairs(
            "SELECT d.\"to\" AS issue, d.\"from\" AS of FROM issue_link d JOIN item i ON i.id = d.\"from\"
            WHERE d.kind = 'contains' AND d.until IS NULL AND i.state <> 'given_up' ORDER BY length(d.\"from\"), d.\"from\"",
        )?;
        let back = pairs(
            "SELECT issue, sprint AS of FROM sprint_issue WHERE outcome = 'back' ORDER BY sprint",
        )?;
        let order = once(&self.order, || {
            let all = points::of(self.reader.connection())?;
            let one = |(n, p): (usize, points::Points)| (p.id, (n, p.points));
            Ok(all.into_iter().enumerate().map(one).collect())
        })?;
        let flags = crate::change::open_flags(self.reader.connection())?;
        let mut found = Vec::new();
        for row in rows {
            let id = text(&row, "id").to_owned();
            let (place, points) = order.get(&id).copied().unwrap_or((usize::MAX, None));
            let short = word(&row, "short").filter(|s| !s.is_empty());
            let long = text(&row, "title").to_owned();
            let kind = word(&row, "template").unwrap_or_else(|| "software".into());
            let version = number(&row, "template_version").unwrap_or(1);
            let head = self.facts.heads.get(&id);
            let template = self.templates.get(&(kind.clone(), version));
            let mut whole = Whole {
                kind,
                by_push: template.is_none_or(|t| t.finish == Finish::Push),
                long_title: short.is_some().then(|| long.clone()),
                title: short.unwrap_or(long),
                epic: self.around.epics.of(&id),
                file: text(&row, "state").into(),
                priority: word(&row, "priority"),
                points,
                place,
                estimate_h: row["estimate_h"].as_f64(),
                delivery: head
                    .and_then(|h| h.delivery.clone())
                    .or_else(|| carried.get(&id).cloned()),
                word: head
                    .map_or(text(&row, "state"), |h| h.state.as_str())
                    .into(),
                sprint: word(&row, "sprint"),
                came_from: back.get(&id).cloned(),
                id: id.clone(),
                version: number(&row, "version"),
                ..Whole::default()
            };
            let own = lines.get(&id).map(Vec::as_slice).unwrap_or_default();
            if whole.file == "blocked" {
                whole.flag = Some(self.flag(&id, &row)?);
            }
            // What a file says of its issue goes before what was marked here once.
            if let Some(flag) = flags
                .get(&id)
                .filter(|_| !self.mirror || whole.file != "blocked")
            {
                let waits = whole.flag.take().map(|f| f.r#for).unwrap_or_default();
                let mut flag = flag.clone();
                if flag.r#for.is_empty() {
                    flag.r#for = waits;
                }
                whole.flag = Some(Flag {
                    of_issue: true,
                    ..flag
                });
            }
            for step in steps.of.get(&id).into_iter().flatten() {
                let definition = template.and_then(|t| t.task(text(step, "key")));
                let mut task = self.task(step, definition, own, &mut whole);
                task.flag = flags.get(text(step, "id")).cloned();
                whole.tasks.push(task);
            }
            self.by_the_word(&mut whole, own);
            if let Some(template) = template {
                self.begun(&mut whole, template, own, lines, &steps.turns);
                self.holders(&mut whole, template);
            }
            self.worked_out(&mut whole, number(&row, "finished"));
            self.what_does_not_fit(&mut whole);
            found.push(whole);
        }
        Ok(found)
    }

    fn steps(&self) -> Result<&Steps> {
        once(&self.all_steps, || {
            let mut steps: HashMap<String, Vec<Fields>> = HashMap::new();
            for row in self.rows(
                "SELECT i.id, i.version, i.state, i.field_versions, i.parent, s.key, s.skipped_reason, s.workflow_state FROM item i JOIN task s ON s.item = i.id ORDER BY i.position",
                &[],
            )? {
                let owner = text(&row, "parent").to_owned();
                steps.entry(owner).or_default().push(row);
            }
            // Of each issue its open steps, in their order: whose turn it is.
            let turns: HashMap<String, Vec<String>> = steps
                .iter()
                .map(|(issue, all)| {
                    let open = all
                        .iter()
                        .filter(|s| !matches!(text(s, "state"), "done" | "skipped" | "unrecorded"));
                    (
                        issue.clone(),
                        open.map(|s| text(s, "id").to_owned()).collect(),
                    )
                })
                .collect();
            Ok(Steps { of: steps, turns })
        })
    }

    /// What was handed over, passed and returned, by issue.
    pub fn lines(&self) -> Result<&HashMap<String, Vec<Line>>> {
        once(&self.all_lines, || self.read_lines())
    }

    fn read_lines(&self) -> Result<HashMap<String, Vec<Line>>> {
        let sql = "SELECT r.at, r.verdict AS verb, r.item AS task, r.fault_task, u.role, r.user, r.round, r.text, r.cause, r.number AS n, 1 AS later
                FROM review r LEFT JOIN user u ON u.id = r.user WHERE r.kind = 'task'
            UNION ALL SELECT e.at, 'submit', e.item, NULL, u.role, e.user, NULL, e.text, NULL, e.number, 0
                FROM entry e JOIN task s ON s.item = e.item LEFT JOIN user u ON u.id = e.user WHERE e.kind = 'log' AND e.text LIKE 'Submitted: %'
            ORDER BY 1, 11, 10";
        let mut found: HashMap<String, Vec<Line>> = HashMap::new();
        for row in self.rows(sql, &[])? {
            let step = text(&row, "task").to_owned();
            let by = word(&row, "user");
            found
                .entry(owner_of(&step).to_owned())
                .or_default()
                .push(Line {
                    at: number(&row, "at").unwrap_or(0),
                    verb: match text(&row, "verb") {
                        "pass" => "pass",
                        "return" => "return",
                        _ => "submit",
                    },
                    to: word(&row, "fault_task").filter(|f| *f != step),
                    step,
                    role: text(&row, "role").into(),
                    // `runtime-engineer@T1268`: a name of the files.
                    by: by.map(|u| u.split('@').next().unwrap_or_default().to_owned()),
                    round: number(&row, "round"),
                    text: text(&row, "text").trim_start_matches("Submitted: ").into(),
                    cause: word(&row, "cause"),
                });
        }
        found.values_mut().for_each(|l| rounds(l));
        Ok(found)
    }

    /// 受阻, as the file says it.
    fn flag(&self, id: &str, row: &Fields) -> Result<Flag> {
        // The files say it in a field, or in a line of the PM; the history only when it was done here.
        let head = self.facts.heads.get(id).filter(|_| self.mirror);
        let reason = match head {
            Some(head) => head.waits.clone(),
            None => Some(self.reader.why_blocked(id)?).filter(|r| r != crate::wake::NO_REASON),
        };
        let since = set_at(self.reader.connection(), row, "state")?;
        let sql = "SELECT i.id FROM issue_link d JOIN item i ON i.id = d.\"to\" WHERE d.\"from\" = ?1 AND d.kind = 'waits_for' AND d.until IS NULL
            AND i.state NOT IN ('done', 'dropped', 'pushed', 'given_up') ORDER BY i.id";
        let waits = self.rows(sql, &[&id])?;
        let one = |r: &Fields| WaitsFor {
            item: word(r, "id"),
            ..WaitsFor::default()
        };
        Ok(Flag {
            since: (since > 0).then_some(since),
            reason,
            r#for: waits.iter().map(one).collect(),
            of_issue: true,
        })
    }

    /// A step as a task: its state by the `gates` of its workflow.
    fn task(
        &self,
        step: &Fields,
        definition: Option<&Kind>,
        lines: &[Line],
        whole: &mut Whole,
    ) -> TaskRow {
        let (id, key) = (text(step, "id"), text(step, "key"));
        let label = definition.map_or(key, |d| &d.label);
        let flow = self.flows.for_kind(key);
        let mine: Vec<_> = lines.iter().filter(|l| l.at_step() == id).collect();
        let last = |verb: &str| mine.iter().rev().find(|l| l.verb == verb).map(|l| l.at);
        let recorded = if self.mirror {
            Source::Gates
        } else {
            Source::Service
        };
        let (state, since, source) = match text(step, "state") {
            "review" => (&flow.gates.submit, last("submit"), recorded),
            "done" => (&flow.gates.pass, last("pass").or(last("submit")), recorded),
            "returned" => (&flow.gates.r#return, last("return"), recorded),
            // Since its first author has it, after whatever was last; or since that.
            "doing" | "blocked" => {
                let last = mine.iter().map(|l| l.at).max().unwrap_or(0);
                let since = self.authors.get(id).map_or(&[][..], Vec::as_slice);
                let first = since.iter().find(|s| **s >= last).copied();
                (&flow.gates.begun, first.or(Some(last)), recorded)
            }
            "skipped" => (&flow.gates.left_out, None, Source::Exception),
            "unrecorded" => {
                whole.notices.push(Notice {
                    item: id.to_owned(),
                    code: NoticeCode::NoPass,
                    text: format!("事项已关闭，{label}没有通过的记录"),
                });
                (&flow.gates.pass, None, Source::None)
            }
            _ => (&flow.start, None, Source::None),
        };
        let exact = state_of(flow, step);
        let (state, since) = if word(step, "workflow_state").as_deref() == Some(exact) {
            let since = set_at(self.reader.connection(), step, "workflow_state");
            (exact, since.ok())
        } else {
            (state.as_str(), since)
        };
        if let Some(why) = word(step, "skipped_reason") {
            whole.left_out.insert(id.to_owned(), why);
        }
        let handed = mine.iter().rev().find(|l| l.verb == "submit");
        TaskRow {
            id: id.to_owned(),
            version: number(step, "version"),
            kind: named(key, label),
            state: state.to_owned(),
            category: self.category(state),
            since: since.filter(|at| *at > 0),
            returned: mine.iter().filter(|l| l.verb == "return").count() as i64,
            handed_over_by: handed.map(|l| self.role_in(l)),
            source,
            ..TaskRow::default()
        }
    }

    /// Is this the own work of the role, in the type of its issue?
    fn is_author(&self, role: &str, task: &str) -> bool {
        let of = parts_of(task).and_then(|(issue, n)| {
            let template = self.templates.get(self.types.get(issue)?)?;
            template.task.get(n.checked_sub(1)?)
        });
        of.is_some_and(|k| k.author.iter().any(|a| a == role))
    }

    fn at_work(&self, agent: &AtWork) -> bool {
        !agent.finished && self.around.now - agent.seen < GONE
    }

    /// The PM says that it waits for the merge, and `gates.tsv` has no pass of it at all: it went another way, with the work of
    /// another issue or as a tool. The word of the PM counts, and is told.
    fn by_the_word(&self, whole: &mut Whole, own: &[Line]) {
        if !self.mirror || whole.file != "merge-queue" || own.iter().any(|l| l.verb == "pass") {
            return;
        }
        for task in whole.tasks.iter_mut().filter(|t| is_open(t)) {
            let pass = &self.flows.for_kind(&task.kind.id).gates.pass;
            task.state.clone_from(pass);
            task.category = self.category(pass);
            task.source = Source::None;
        }
        whole.notices.push(Notice {
            item: whole.id.clone(),
            code: NoticeCode::NoPass,
            text: "文件写着等待合并，没有任何通过的记录：按文件算完成".into(),
        });
    }

    /// What an agent began and no line has yet: the conditions of DESIGN.md, 11.1.
    fn begun(
        &self,
        whole: &mut Whole,
        template: &Template,
        own: &[Line],
        all: &HashMap<String, Vec<Line>>,
        turns: &HashMap<String, Vec<String>>,
    ) {
        if !self.mirror || !matches!(whole.file.as_str(), "todo" | "doing" | "blocked") {
            return;
        }
        let last_line = own.iter().map(|l| l.at).max().unwrap_or(0);
        self.with_time(whole, template);
        for agent in &self.working {
            // One which ended counts when it worked after the last line, and the file says that the issue is in work, or was and is
            // paused.
            let in_work = matches!(whole.file.as_str(), "doing" | "blocked");
            let ended = in_work && agent.seen >= last_line + 60;
            if !agent.issues.contains(&whole.id) || !(self.at_work(agent) || ended) {
                continue;
            }
            // A line has only its minute.
            let since = agent.begun - 60;
            // Its next own work there: the first open step which its role writes.
            let handed = |issue: &String| {
                let own = turns
                    .get(issue)
                    .and_then(|open| open.iter().find(|s| self.is_author(&agent.role, s)));
                own.is_none_or(|step| {
                    all.get(issue).is_some_and(|lines| {
                        lines
                            .iter()
                            .any(|l| l.verb == "submit" && l.at >= since && l.step == *step)
                    })
                })
            };
            // Of several issues the first which it has not handed over; when the file says that this one is in work, it is.
            if !in_work && agent.issues.iter().find(|i| !handed(i)) != Some(&whole.id) {
                continue;
            }
            let judged = |l: &Line| l.verb != "submit" && l.role == agent.role && l.at >= since;
            if own.iter().any(judged) {
                continue; // it is the reviewer
            }
            let is_its_own = |t: &TaskRow| {
                is_open(t)
                    && template
                        .task(&t.kind.id)
                        .is_some_and(|s| s.author.contains(&agent.role))
            };
            let Some(at) = whole.tasks.iter().position(is_its_own) else {
                continue;
            };
            if whole.tasks[at].category != Category::Todo {
                continue;
            }
            let begun = self
                .flows
                .for_kind(&whole.tasks[at].kind.id)
                .gates
                .begun
                .clone();
            let before = whole.tasks[..at]
                .iter()
                .find(|t| t.category == Category::Todo)
                .map(|t| t.kind.label.clone());
            let task = &mut whole.tasks[at];
            task.category = self.category(&begun);
            task.state = begun;
            task.since = Some(agent.begun);
            task.source = Source::Agent;
            whole.begun.push(Begun {
                task: task.id.clone(),
                state: "doing",
                since: task.since,
                role: Some(agent.role.clone()),
                words: String::new(),
            });
            if let Some(before) = before {
                let words = format!("{}已开始，之前的{before}没有记录", task.kind.label);
                whole.notices.push(Notice {
                    item: whole.id.clone(),
                    code: NoticeCode::OutOfOrder,
                    text: words,
                });
            }
        }
    }

    /// The file says that the issue is in work, and has hours of its first open task, or of somebody who writes it and is at it still.
    fn with_time(&self, whole: &mut Whole, template: &Template) {
        let Some(head) = self.facts.heads.get(&whole.id) else {
            return;
        };
        let Some(task) = whole.tasks.iter_mut().find(|t| is_open(t)) else {
            return;
        };
        let Some(kind) = template.task(&task.kind.id) else {
            return;
        };
        if whole.file != "doing" || task.category != Category::Todo {
            return;
        }
        let kinds: Vec<_> = template.task.iter().map(|t| t.key.as_str()).collect();
        let its = head.time.iter().find_map(|(line, words)| {
            let TimeLine::Session { from, to, who, .. } = line else {
                return None;
            };
            let writes = who.as_ref().is_some_and(|w| kind.author.contains(w));
            let is_it = match kind_of(words, &kinds) {
                Some(named) => named == kind.key,
                None => to.is_none() && writes,
            };
            is_it.then(|| (self.reader.utc(from), who.clone().filter(|_| writes)))
        });
        let Some((since, role)) = its else {
            return;
        };
        let begun = &self.flows.for_kind(&task.kind.id).gates.begun;
        task.category = self.category(begun);
        task.state.clone_from(begun);
        task.since = Some(since);
        task.source = Source::Gates;
        whole.begun.push(Begun {
            task: task.id.clone(),
            state: "doing",
            since: Some(since),
            role: role.or_else(|| kind.author.first().cloned()),
            words: String::new(),
        });
    }

    /// Whoever has the assignment, with its agent when one is known.
    fn has_it(&self, task: &TaskRow) -> Option<Holder> {
        let duty = if task.category == Category::Review {
            "reviewer"
        } else {
            "author"
        };
        let row = self.assigned.get(&(task.id.clone(), duty.to_owned()))?;
        let agent = word(row, "agent_id");
        let at_work = self
            .working
            .iter()
            .find(|a| Some(&a.agent) == agent.as_ref());
        Some(Holder {
            user: word(row, "name"),
            role: text(row, "role").into(),
            role_label: self.role(text(row, "role")).label,
            alive: at_work.is_some_and(|a| self.around.now - a.seen < QUIET),
            seen: at_work.map(|a| a.seen),
            agent,
        })
    }

    /// Who is at the tasks in work now.
    fn holders(&self, whole: &mut Whole, template: &Template) {
        for task in &mut whole.tasks {
            let Some(step) = template.task(&task.kind.id) else {
                continue;
            };
            let roles = match task.category {
                Category::Review => &step.reviewer,
                Category::Doing => &step.author,
                _ => continue,
            };
            if !self.mirror {
                task.holder = self.has_it(task);
                continue;
            }
            let is_it = |a: &&AtWork| {
                self.at_work(a) && roles.contains(&a.role) && a.issues.contains(&whole.id)
            };
            let holder = self.working.iter().filter(is_it).max_by_key(|a| a.begun);
            task.holder = holder.map(|a| Holder {
                user: None,
                role: a.role.clone(),
                role_label: self.role(&a.role).label,
                agent: Some(a.agent.clone()),
                alive: self.around.now - a.seen < QUIET,
                seen: Some(a.seen),
            });
        }
    }

    /// The state of the issue, from its tasks and the two decisions of the PM.
    fn worked_out(&self, whole: &mut Whole, finished: Option<i64>) {
        let count = |c: Category| whole.tasks.iter().filter(|t| t.category == c).count();
        let there = whole.tasks.len() - count(Category::Out);
        let all_done = there > 0 && count(Category::Done) == there;
        let closed = whole.file == "done";
        let some = count(Category::Todo) < there;
        whole.not_pushed = whole.by_push && all_done && !closed;
        whole.category = match whole.file.as_str() {
            "dropped" => Category::Out,
            "done" => Category::Done,
            _ if all_done && (self.flows.done_before_push || !whole.by_push) => Category::Done,
            _ if some => Category::Doing,
            _ => Category::Todo,
        };
        whole.state = self.of_category(whole.category);
        let times = || whole.tasks.iter().filter_map(|t| t.since);
        whole.since = match whole.category {
            Category::Todo => None,
            Category::Done if closed => finished,
            Category::Done => times().max(),
            _ => times().min(),
        };
        if closed && whole.by_push {
            whole.pushed = finished;
        }
        // The flag of an issue shows on each of its tasks which is not done.
        for task in whole.tasks.iter_mut().filter(|t| is_open(t)) {
            task.flag = task.flag.take().or_else(|| whole.flag.clone());
        }
    }

    fn what_does_not_fit(&self, whole: &mut Whole) {
        let mut said: Vec<(NoticeCode, String)> = Vec::new();
        if !matches!(whole.file.as_str(), "done" | "dropped") && whole.epic.is_none()
            // Made by the server at the end of a sprint, for no aim of its own.
            && whole.kind != "sprint"
        {
            said.push((NoticeCode::NoEpic, "没有大目标".into()));
        }
        let labels = |of: &dyn Fn(&TaskRow) -> bool| {
            let found = whole.tasks.iter().filter(|t| of(t));
            found
                .map(|t| t.kind.label.as_str())
                .collect::<Vec<_>>()
                .join("、")
        };
        let open = labels(&is_open);
        let begun = labels(&|t| !matches!(t.category, Category::Todo | Category::Out));
        if self.mirror {
            said.extend(match whole.file.as_str() {
                "merge-queue" if !open.is_empty() => Some((
                    NoticeCode::FileAhead,
                    format!("文件写着等待合并，{open}还没有通过"),
                )),
                "todo" if !begun.is_empty() => Some((
                    NoticeCode::FileBehind,
                    format!("文件写着待办，{begun}已经开始"),
                )),
                "doing" if whole.not_pushed => Some((
                    NoticeCode::FileBehind,
                    "各任务都已通过，文件还写着进行中".into(),
                )),
                "blocked" if whole.not_pushed => Some((
                    NoticeCode::FileBehind,
                    "各任务都已通过，文件还写着受阻".into(),
                )),
                "doing" if begun.is_empty() && !whole.tasks.is_empty() => Some((
                    NoticeCode::NoTaskBegun,
                    "文件写着进行中，没有哪个任务有开始的记录".into(),
                )),
                _ => None,
            });
        }
        let item = whole.id.clone();
        whole
            .notices
            .extend(said.into_iter().map(|(code, text)| Notice {
                item: item.clone(),
                code,
                text,
            }));
    }

    /// Deliveries as issues. `among`: these; else those which are not over, or were pushed since.
    pub fn deliveries(&self, among: Option<&[&str]>, since: i64) -> Result<Vec<Whole>> {
        let wanted = |id: &str, open: bool| among.map_or(open, |a| a.contains(&id));
        let lines = self.lines()?;
        let flags = crate::change::open_flags(self.reader.connection())?;
        let mut found = Vec::new();
        let sql = "SELECT i.id, i.version, i.state, d.pushed FROM item i JOIN delivery d ON d.item = i.id";
        for row in self.rows(sql, &[])? {
            let (id, state) = (text(&row, "id"), text(&row, "state"));
            let pushed = number(&row, "pushed").filter(|_| state == "pushed");
            if !wanted(id, state == "open" || pushed.is_some_and(|at| at > since)) {
                continue;
            }
            let steps = self.rows("SELECT i.id, i.version, i.state, i.field_versions, s.key, s.skipped_reason, s.workflow_state FROM item i JOIN task s ON s.item = i.id WHERE i.parent = ?1 ORDER BY i.position", &[&id])?;
            let own = lines.get(id).map(Vec::as_slice).unwrap_or_default();
            let mut whole = self.delivery(id, state, pushed, &steps, own, &flags);
            whole.version = number(&row, "version");
            found.push(whole);
        }
        found.sort_by_key(|w| (w.id.len(), w.id.clone()));
        Ok(found)
    }

    /// A full test which began after all that is said of the integration test, before that is handed over.
    fn full_test(
        &self,
        id: &str,
        task: &TaskRow,
        said: Option<(&str, Option<i64>)>,
    ) -> Option<i64> {
        let gates = &self.flows.for_kind(&task.kind.id).gates;
        let over = [&gates.submit, &gates.pass].contains(&&task.state)
            || said.is_some_and(|s| matches!(s.0, "done" | "doing"));
        if !self.mirror || over {
            return None;
        }
        let last = task.since.max(said.and_then(|s| s.1)).unwrap_or(0);
        let tests = self.around.tests.get(id)?;
        tests.iter().find(|at| **at > last).copied()
    }

    /// As long as the files rule, `gates.tsv` has lines for two of its tasks; of the others the PM writes some.
    fn delivery(
        &self,
        id: &str,
        state: &str,
        pushed: Option<i64>,
        steps: &[Fields],
        own: &[Line],
        flags: &HashMap<String, Flag>,
    ) -> Whole {
        let mut whole = Whole {
            kind: "delivery".into(),
            by_push: true,
            title: format!("交付 {}", id.trim_start_matches('B')),
            // The other work waits for it.
            priority: Some("high".into()),
            file: match state {
                "pushed" => "done",
                "given_up" => "dropped",
                _ => "doing",
            }
            .into(),
            word: state.into(),
            id: id.into(),
            ..Whole::default()
        };
        let template = self.newest("delivery");
        let of_test = steps.iter().find(|s| text(s, "key") == "it");
        let tested = of_test.is_some_and(|it| {
            own.iter()
                .any(|l| l.verb == "submit" && l.step == text(it, "id"))
        });
        let path = self.around.ledger.join(format!("it/{id}.md"));
        let file = if self.mirror && state == "open" {
            std::fs::read_to_string(&path).unwrap_or_default()
        } else {
            String::new()
        };
        let (told, other) = told(&file, &|at| self.reader.utc(at));
        for line in other {
            whole.notices.push(Notice {
                item: id.into(),
                code: NoticeCode::UnknownKind,
                text: format!("it/{id}.md 的 ## Tasks 里有一行看不懂：{line}"),
            });
        }
        for step in steps {
            let key = text(step, "key");
            let definition = template.and_then(|t| t.task(key));
            let gates = &self.flows.for_kind(key).gates;
            let mut task = self.task(step, definition, own, &mut whole);
            let label = task.kind.label.clone();
            let joined = || self.mirror && is_being_joined(self.around.repository, id);
            let said = of_the_pm(&told, key, task.since, tested, joined);
            let line_at = said.as_ref().map(|s| (s.0, s.1.map(|l| l.at)));
            let test = self.full_test(id, &task, line_at).filter(|_| key == "it");
            if state == "pushed" {
                task.state.clone_from(&gates.pass);
                task.source = Source::Pushed;
                task.since = task.since.or(pushed);
            } else if let Some(at) = test {
                task.state.clone_from(&gates.begun);
                task.source = Source::Gates;
                task.since = Some(at);
                whole.begun.push(Begun {
                    task: task.id.clone(),
                    state: "doing",
                    since: Some(at),
                    role: definition.and_then(|d| d.author.first().cloned()),
                    words: String::new(),
                });
            } else if let Some((row, line)) = said {
                task.state = shown(self.flows.for_kind(key), row).to_owned();
                task.source = Source::Gates;
                if let Some(line) = line {
                    task.since = Some(line.at);
                    let by = line.role.as_ref().filter(|_| row == "done");
                    task.handed_over_by = by.map(|r| self.role(r)).or(task.handed_over_by);
                    // After a switch and back a row has it too.
                    let known = own.iter().any(|l| l.verb == "return" && l.at == line.at);
                    task.returned += i64::from(row == "returned" && !known);
                }
                whole.begun.push(Begun {
                    task: task.id.clone(),
                    state: row,
                    since: line.map(|l| l.at),
                    role: line.and_then(|l| l.role.clone()),
                    words: line.map(|l| l.words.clone()).unwrap_or_default(),
                });
            } else if self.mirror && matches!(key, "merge" | "docscheck") {
                whole.notices.push(Notice {
                    item: task.id.clone(),
                    code: NoticeCode::NotRecorded,
                    text: format!("台账没有{label}的记录"),
                });
            }
            task.category = self.category(&task.state);
            task.flag = flags.get(&task.id).cloned();
            whole.tasks.push(task);
        }
        if state == "pushed" {
            // The push is the pass of all of them.
            whole.notices.retain(|n| n.code != NoticeCode::NoPass);
        }
        if let Some(flag) = flags.get(id) {
            whole.flag = Some(Flag {
                of_issue: true,
                ..flag.clone()
            });
        }
        if let Some(template) = template {
            self.holders(&mut whole, template);
        }
        self.worked_out(&mut whole, pushed);
        // The push is one of its own tasks.
        whole.not_pushed = false;
        whole
    }
}

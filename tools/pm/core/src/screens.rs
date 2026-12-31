//! The answers for the screens (DESIGN.md, 7.6), from the issues and tasks which `board.rs` works out.

use crate::board::{Around, DAY, Desk, Line, OF_DELIVERY, Whole, named, number, word};
use crate::facts::worked;
use crate::names::owner_of;
use crate::rows::query;
use crate::templates::Template;
use crate::work::text;
use crate::workflow::{BUILT_IN, HUMAN, SETTING};
use crate::{Reader, Result, bad, internal};
use pm_api::board::*;
use pm_api::{Code, Refusal};
use serde::Deserialize;
use serde_json::json;
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

/// 待办 and 完成 give so many cards at first; the columns between them all.
const CARDS: usize = 50;
/// The backlog gives so many issues at a time.
const ISSUES: usize = 100;

/// The issues of a sprint. One which was taken out is in it no more; after the end it stands there with what became of it.
const OF_SPRINT: &str = "i.id IN (SELECT s.issue FROM sprint_issue s JOIN item d ON d.id = s.sprint
    WHERE s.sprint = ?1 AND s.chosen <> 'not' AND (s.outcome IS NOT 'back' OR d.state IN ('closed', 'cancelled')))";

/// What a screen asks of the board.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct BoardQuestion {
    /// `running`, a day, or `all`.
    pub sprint: Option<String>,
    pub r#type: Option<String>,
    pub kind: Option<String>,
    /// A role or a user.
    pub holder: Option<String>,
    pub priority: Option<String>,
    /// `tasks` or `issues`.
    pub show: Option<String>,
    pub all_tasks: Option<u8>,
    pub column: Option<i64>,
    pub after: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct BacklogQuestion {
    pub q: Option<String>,
    pub r#type: Option<String>,
    pub priority: Option<String>,
    pub after: Option<String>,
    /// So many sprints of before.
    pub closed: Option<usize>,
}

/// Nothing is asked for, or this.
fn is(wanted: &Option<String>, have: Option<&str>) -> bool {
    match wanted.as_deref() {
        None | Some("") => true,
        some => some == have,
    }
}

fn row_of(whole: Whole) -> IssueRow {
    IssueRow {
        id: whole.id,
        version: whole.version,
        r#type: whole.kind,
        epic: whole.epic,
        title: whole.title,
        state: whole.state,
        category: whole.category,
        file_state: whole.word,
        not_pushed: whole.not_pushed,
        priority: whole.priority,
        points: whole.points,
        estimate_h: whole.estimate_h,
        flag: whole.flag,
        delivery: whole.delivery,
        came_from: whole.came_from,
        tasks: whole.tasks,
        notices: whole.notices,
    }
}

fn card_of_issue(whole: &Whole) -> Card {
    Card {
        id: whole.id.clone(),
        version: whole.version,
        issue: whole.id.clone(),
        title: whole.title.clone(),
        r#type: whole.kind.clone(),
        epic: whole.epic.clone(),
        state: whole.state.clone(),
        category: whole.category,
        file_state: whole.word.clone(),
        since: whole.since,
        returned: whole.tasks.iter().map(|t| t.returned).sum(),
        flag: whole.flag.clone(),
        priority: whole.priority.clone(),
        points: whole.points,
        estimate_h: whole.estimate_h,
        delivery: whole.delivery.clone(),
        not_pushed: whole.not_pushed,
        tasks: whole.tasks.clone(),
        notices: whole.notices.clone(),
        ..Card::default()
    }
}

fn card_of_task(whole: &Whole, task: &TaskRow) -> Card {
    let about = |n: &&Notice| n.item == task.id || n.item == whole.id;
    Card {
        id: task.id.clone(),
        version: task.version,
        kind: Some(task.kind.clone()),
        state: task.state.clone(),
        category: task.category,
        since: task.since,
        returned: task.returned,
        flag: task.flag.clone(),
        holder: task.holder.clone(),
        source: task.source,
        tasks: Vec::new(),
        notices: whole.notices.iter().filter(about).cloned().collect(),
        ..card_of_issue(whole)
    }
}

/// The cards of the issues, and per state how many tasks wait behind another one. `all`: also what is not of now.
fn cards_of(issues: &[Whole], by_issue: bool, all: bool, since: i64, scope: &mut Scope) -> Cards {
    let mut found = Cards::default();
    let of_sprint = scope.sprint.is_some();
    let recent = |at: Option<i64>| of_sprint || at.is_some_and(|at| at > since);
    for issue in issues {
        if by_issue {
            match issue.category {
                Category::Out => {}
                Category::Todo if !of_sprint && !all => scope.waiting += 1,
                Category::Done if !issue.not_pushed && !recent(issue.since) => {}
                _ => found.cards.push(card_of_issue(issue)),
            }
            continue;
        }
        if issue.category == Category::Todo && !of_sprint && !all {
            scope.waiting += 1;
            continue;
        }
        let mut waits = false;
        let done = issue.tasks.iter().filter(|t| t.category == Category::Done);
        let last = done
            .max_by_key(|t| t.since)
            .filter(|_| issue.not_pushed)
            .map(|t| &t.id);
        for task in &issue.tasks {
            match task.category {
                Category::Out => continue,
                // Of an issue which waits for its push the last one stays.
                Category::Done if !recent(task.since) && last.is_none_or(|l| *l != task.id) => {
                    continue;
                }
                Category::Todo if waits && !of_sprint && !all => {
                    *found.behind.entry(task.state.clone()).or_default() += 1;
                    continue;
                }
                _ => {}
            }
            waits |= task.category != Category::Done;
            let mut card = card_of_task(issue, task);
            if last == Some(&task.id) {
                card.flag = card.flag.or_else(|| issue.flag.clone());
            }
            found.cards.push(card);
        }
    }
    found
}

/// The list has changed since the part before: from the front again would give what is there already.
fn gone(after: &str) -> Refusal {
    bad(format!(
        "{after} is not in this list any more: ask for it from the beginning."
    ))
}

#[derive(Default)]
struct Cards {
    cards: Vec<Card>,
    behind: HashMap<String, i64>,
}

fn is_held_by(card: &Card, who: &str) -> bool {
    let tasks = card.tasks.iter().map(|t| &t.holder);
    tasks
        .chain([&card.holder])
        .flatten()
        .any(|h| h.role == who || h.user.as_deref() == Some(who))
}

impl Reader {
    /// The board.
    pub fn board(&self, asked: &BoardQuestion, around: &Around<'_>) -> Result<Board> {
        let _moment = self
            .connection()
            .unchecked_transaction()
            .map_err(internal)?;
        let desk = Desk::new(self, around)?;
        let by_issue = match asked.show.as_deref() {
            None | Some("tasks") => false,
            Some("issues") => true,
            Some(other) => return Err(bad(format!("show={other} is not known: tasks or issues."))),
        };
        let (mut scope, mut issues) = self.in_scope(asked, &desk)?;
        let head = desk.head(&issues)?;
        issues.retain(|i| {
            is(&asked.r#type, Some(&i.kind)) && is(&asked.priority, i.priority.as_deref())
        });
        issues.sort_by_key(|i| (i.place, i.id.clone()));
        let all = asked.all_tasks == Some(1);
        let mut found = cards_of(&issues, by_issue, all, around.now - DAY, &mut scope);
        if let Some(why) = &mut scope.why {
            why.push_str(&match scope.waiting {
                0 => "：显示所有未完成的事项".to_owned(),
                n => format!("：显示已开始的事项，另有 {n} 个还没有开始"),
            });
        }
        found.cards.retain(|c| {
            is(&asked.kind, c.kind.as_ref().map(|k| k.id.as_str()))
                && asked
                    .holder
                    .as_deref()
                    .is_none_or(|w| w.is_empty() || is_held_by(c, w))
        });

        let mut answer = Board {
            head,
            scope,
            ..Board::default()
        };
        for (n, (label, states)) in (1..).zip(desk.flows.columns()) {
            let of = |s: &&str, c: Category| desk.category(s) == c;
            let (first, last) = (
                states.iter().all(|s| of(s, Category::Todo)),
                states.iter().all(|s| of(s, Category::Done)),
            );
            let mut own: Vec<Card> = found
                .cards
                .iter()
                .filter(|c| states.contains(&c.state.as_str()))
                .cloned()
                .map(|c| Card { column: n, ..c })
                .collect();
            if last {
                own.sort_by_key(|c| Reverse(c.since));
            }
            let count = own.len();
            let wanted = asked.column.is_none_or(|c| c == n);
            let after = asked.after.as_ref().filter(|_| asked.column == Some(n));
            let from = after
                .map(|a| {
                    let at = own.iter().position(|c| c.id == *a);
                    at.map(|p| p + 1).ok_or_else(|| gone(a))
                })
                .transpose()?
                .unwrap_or(0);
            let most = if (first || last) && !by_issue {
                CARDS
            } else {
                usize::MAX
            };
            let own: Vec<_> = own.into_iter().skip(from).take(most).collect();
            let shown = if wanted { from + own.len() } else { 0 };
            answer.columns.push(Column {
                column: n,
                label: label.to_owned(),
                states: states.iter().map(|s| (*s).to_owned()).collect(),
                count: count as i64,
                more: (count - shown) as i64,
                waiting_behind: states.iter().filter_map(|s| found.behind.get(*s)).sum(),
            });
            if wanted {
                answer.cards.extend(own);
            }
        }
        Ok(answer)
    }

    /// The issues of the sprint which is asked for; without one, all which are open or were done within a day.
    fn in_scope(&self, asked: &BoardQuestion, desk: &Desk<'_>) -> Result<(Scope, Vec<Whole>)> {
        let running = "SELECT id FROM item WHERE kind = 'sprint' AND state = 'active'";
        let running = desk
            .rows(running, &[])?
            .pop()
            .map(|r| text(&r, "id").to_owned());
        let mut scope = Scope::default();
        let day = match asked.sprint.as_deref() {
            None | Some("running" | "") => {
                if running.is_none() {
                    scope.why = Some("没有进行中的 Sprint".into());
                }
                running
            }
            Some("all") => None,
            Some(day) => Some(day.to_owned()),
        };
        if let Some(day) = day {
            let mut issues = desk.issues(OF_SPRINT, &[&day])?;
            if !issues.is_empty() {
                let row = desk
                    .rows(
                        "SELECT s.*, i.version FROM sprint s JOIN item i ON i.id = s.item WHERE s.item = ?1",
                        &[&day],
                    )?
                    .pop();
                if let Some(row) = row {
                    scope.goal = word(&row, "goal");
                    scope.version = number(&row, "version");
                    (scope.from, scope.to) = (number(&row, "from"), number(&row, "to"));
                }
                scope.sprint = Some(day);
                // The deliveries under way are nobody's choice for a sprint, and belong to its day.
                issues.extend(desk.deliveries(None, desk.around.now - DAY)?);
                return Ok((scope, issues));
            }
            scope.why = Some(format!("Sprint {day} 没有事项"));
        }
        let since = desk.around.now - DAY;
        let mut issues = desk.issues(
            "i.state NOT IN ('done', 'dropped') OR i.state = 'done' AND t.finished > ?1",
            &[&since],
        )?;
        issues.extend(desk.deliveries(None, since)?);
        Ok((scope, issues))
    }

    /// Sprints with their issues, and all other open issues in their order.
    pub fn backlog(&self, asked: &BacklogQuestion, around: &Around<'_>) -> Result<Backlog> {
        let _moment = self
            .connection()
            .unchecked_transaction()
            .map_err(internal)?;
        let desk = Desk::new(self, around)?;
        let mut open = desk.issues("i.state NOT IN ('done', 'dropped')", &[])?;
        open.extend(
            desk.deliveries(None, i64::MAX)?
                .into_iter()
                .filter(|d| d.category != Category::Out),
        );
        let head = desk.head(&open)?;
        let words = asked.q.as_deref().unwrap_or_default().to_lowercase();
        let has = |i: &Whole| {
            let texts = [Some(&i.title), i.long_title.as_ref(), Some(&i.id)];
            texts
                .into_iter()
                .flatten()
                .any(|t| t.to_lowercase().contains(&words))
        };
        let mut placed: HashSet<String> = HashSet::new();
        let mut sprints = Vec::new();
        for (day, state, exists) in self.days(&desk, asked.closed.unwrap_or(0))? {
            let bounds = "SELECT coalesce((SELECT \"from\" FROM sprint WHERE item = ?1), unixepoch(?1 || ' 09:00', 'utc')) AS a,
                coalesce((SELECT \"to\" FROM sprint WHERE item = ?1), unixepoch(date(?1, '+1 day') || ' 09:00', 'utc')) AS b,
                (SELECT goal FROM sprint WHERE item = ?1) AS goal, (SELECT version FROM item WHERE id = ?1) AS version";
            let row = desk.rows(bounds, &[&day])?.pop().unwrap_or_default();
            let own = desk.issues(OF_SPRINT, &[&day])?;
            if matches!(state, "running" | "next" | "planned") {
                placed.extend(own.iter().map(|i| i.id.clone()));
            }
            let done = own.iter().filter(|i| i.category == Category::Done);
            sprints.push(Sprint {
                version: number(&row, "version"),
                state: state.into(),
                exists,
                from: number(&row, "a").unwrap_or(0),
                to: number(&row, "b").unwrap_or(0),
                goal: word(&row, "goal"),
                hours: own.iter().filter_map(|i| i.estimate_h).sum(),
                done: done.count() as i64,
                issues: own.into_iter().map(row_of).collect(),
                id: day,
            });
        }
        open.retain(|i| {
            has(i)
                && is(&asked.r#type, Some(&i.kind))
                && is(&asked.priority, i.priority.as_deref())
                && !placed.contains(&i.id)
        });
        open.sort_by_key(|i| (i.category == Category::Todo, i.place, i.id.clone()));
        let (over, open): (Vec<_>, Vec<_>) = open.into_iter().partition(|i| i.not_pushed);
        let open: Vec<_> = open
            .into_iter()
            .filter(|i| i.category != Category::Done)
            .collect();
        let count = open.len();
        let from = asked
            .after
            .as_ref()
            .map(|a| {
                let at = open.iter().position(|i| i.id == *a);
                at.map(|p| p + 1).ok_or_else(|| gone(a))
            })
            .transpose()?
            .unwrap_or(0);
        let issues: Vec<_> = open
            .into_iter()
            .skip(from)
            .take(ISSUES)
            .map(row_of)
            .collect();
        let more = from + issues.len() < count;
        Ok(Backlog {
            head,
            sprints,
            backlog: BacklogList {
                not_pushed: over.into_iter().map(row_of).collect(),
                count: count as i64,
                after: issues.last().filter(|_| more).map(|i| i.id.clone()),
                issues,
            },
        })
    }

    /// Day, state, whether it is stored: the one of now and the next are always there.
    fn days(&self, desk: &Desk<'_>, closed: usize) -> Result<Vec<(String, &'static str, bool)>> {
        // A sprint begins at 09:00 by the clock of this machine.
        let sql = "SELECT date(?1, 'unixepoch', 'localtime', '-9 hours') AS today, date(?1, 'unixepoch', 'localtime', '-9 hours', '+1 day') AS next";
        let now = desk
            .rows(sql, &[&desk.around.now])?
            .pop()
            .unwrap_or_default();
        let (today, next) = (text(&now, "today"), text(&now, "next"));
        let stored = desk.rows(
            "SELECT id, state FROM item WHERE kind = 'sprint' ORDER BY id",
            &[],
        )?;
        let is_there = |day: &str| stored.iter().any(|r| text(r, "id") == day);
        let after = desk
            .rows("SELECT date(?1, '+1 day') AS day", &[&next])?
            .pop()
            .map(|r| text(&r, "day").to_owned())
            .unwrap_or_default();
        // Before the first sprint nothing is running: that of today would have begun without a goal.
        let begun = stored.iter().any(|r| text(r, "id") <= today);
        // By hand it can begin a day before its time, or be over before it.
        let state_of = |day: &str| {
            let row = stored.iter().find(|r| text(r, "id") == day);
            row.map(|r| text(r, "state").to_owned())
        };
        let is_over = |day: &str| matches!(state_of(day).as_deref(), Some("closed" | "cancelled"));
        let running = stored.iter().find(|r| text(r, "state") == "active");
        let running = running.map(|r| text(r, "id").to_owned());
        let mut days = Vec::new();
        if let Some(day) = &running {
            days.push((day.clone(), "running", true));
        } else if begun && !is_over(today) {
            days.push((today.to_owned(), "running", is_there(today)));
        }
        if running.as_deref() != Some(next) && !is_over(next) {
            days.push((next.to_owned(), "next", is_there(next)));
        } else {
            days.push((after.clone(), "next", is_there(&after)));
        }
        if !begun && !days.iter().any(|d| d.0 == after) {
            days.push((after.clone(), "planned", is_there(&after)));
        }
        let there: Vec<String> = days.iter().map(|d| d.0.clone()).collect();
        let others = || {
            stored
                .iter()
                .map(|r| (text(r, "id"), text(r, "state")))
                .filter(|(id, _)| !there.iter().any(|d| d == id))
        };
        days.extend(
            others()
                .filter(|(_, s)| *s == "planned")
                .map(|(id, _)| (id.to_owned(), "planned", true)),
        );
        let over = others().filter_map(|(id, state)| match state {
            "closed" => Some((id.to_owned(), "closed", true)),
            "cancelled" => Some((id.to_owned(), "cancelled", true)),
            _ => None,
        });
        let over: Vec<_> = over.collect();
        days.extend(over.into_iter().rev().take(closed));
        Ok(days)
    }

    /// One issue with all of it.
    pub fn issue(&self, id: &str, around: &Around<'_>) -> Result<Issue> {
        let _moment = self
            .connection()
            .unchecked_transaction()
            .map_err(internal)?;
        let desk = Desk::new(self, around)?;
        let found = if id.starts_with('B') {
            desk.deliveries(Some(&[id]), 0)?.pop()
        } else {
            desk.issues("i.id = ?1", &[&id])?.pop()
        };
        let whole = found
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no issue {id}.")))?;
        let lines = match desk.facts.unknown.get(id) {
            Some(known) => known.lines.clone(),
            None => desk.lines()?.remove(id).unwrap_or_default(),
        };
        let hours = |sql: &str, of: &str| -> Result<Option<f64>> {
            let row = desk.rows(sql, &[&of])?.pop().unwrap_or_default();
            Ok(row["m"].as_f64().map(|m| m / 60.0))
        };
        // The present rows have the hours of the issue; which work a line of the file names stands only there.
        let kinds: Vec<_> = whole.tasks.iter().map(|t| t.kind.id.as_str()).collect();
        let worked = if desk.mirror {
            worked(&self.file_of(id)?, &kinds, &|at| self.utc(at))
        } else {
            BTreeMap::new()
        };
        let mut tasks = Vec::new();
        for task in &whole.tasks {
            let step = task.id.clone();
            let own = |l: &&Line| place_of(&whole, l) == task.id || l.to.as_ref() == Some(&step);
            let event = |l: &Line| Event {
                at: (l.at > 0).then_some(l.at),
                verb: l.verb.into(),
                by: l.by.clone(),
                role: match (l.role.as_str(), l.by.as_deref()) {
                    ("", Some(HUMAN)) => Some(named(HUMAN, "用户")),
                    ("", _) => None,
                    (role, _) => Some(desk.role(role)),
                },
                round: l.round,
                text: l.text.clone(),
                cause: l.cause.clone(),
                fault: l.to.clone(),
            };
            let mut events: Vec<_> = lines.iter().filter(own).map(event).collect();
            let mut stops = Some(HashMap::new());
            if !desk.mirror {
                let flow = desk.flows.for_kind(&task.kind.id);
                events.extend(crate::change::events(self.connection(), flow, &step)?);
                events.sort_by_key(|e| e.at);
                stops = match crate::change::stops(self.connection(), &step, around.now) {
                    // Not in the database: nothing can be done with it.
                    Err(r) if r.error == Code::NotFound => None,
                    other => Some(other?),
                };
            }
            let mut transitions = transitions(&desk, &task.kind.id, &task.state, stops);
            if !desk.mirror {
                // Where the checks of the type run, its confirmations are asked for.
                let confirm = crate::change::confirms(self.connection(), &task.id)?;
                let checked = |t: &&mut Transition| t.needs.contains(&Need::Checks);
                for way in transitions.iter_mut().filter(checked) {
                    way.confirm.clone_from(&confirm);
                }
            }
            tasks.push(Task {
                worked_h: match worked.get(&task.kind.id) {
                    Some(minutes) => Some(*minutes as f64 / 60.0),
                    None => hours(
                        "SELECT sum(minutes) AS m FROM session WHERE task = ?1",
                        &step,
                    )?,
                },
                left_out: whole.left_out.get(&task.id).cloned(),
                events,
                transitions,
                row: task.clone(),
            });
        }
        let worked_h = hours(
            "SELECT sum(minutes) AS m FROM session WHERE task = ?1 OR task LIKE ?1 || '-%'",
            id,
        )?;
        let mut notices = whole.notices.clone();
        if desk.mirror && worked_h.is_some() && tasks.iter().all(|t| t.worked_h.is_none()) {
            notices.push(Notice {
                item: id.into(),
                code: NoticeCode::NotRecorded,
                text: "工时只记在事项上，没有分到各个任务".into(),
            });
        }
        let row = desk
            .rows("SELECT * FROM issue WHERE item = ?1", &[&id])?
            .pop()
            .unwrap_or_default();
        let get = |name: &str| row.get(name).and_then(|v| v.as_str()).map(str::to_owned);
        let links = "SELECT kind, target, label FROM link WHERE item = ?1 OR item LIKE ?1 || '-%' ORDER BY kind, target";
        let claims = "SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern";
        let texts = "SELECT name, version, text FROM section WHERE item = ?1 AND trim(text, char(10, 32)) <> '' ORDER BY position";
        let reference = |l: &crate::rows::Fields| Reference {
            kind: text(l, "kind").into(),
            target: text(l, "target").into(),
            label: word(l, "label"),
        };
        let section = |s: &crate::rows::Fields| Text {
            name: text(s, "name").into(),
            version: number(s, "version").unwrap_or(1),
            text: text(s, "text").into(),
        };
        Ok(Issue {
            head: desk.head(std::slice::from_ref(&whole))?,
            links: self.links_of(&desk, id)?,
            references: desk.rows(links, &[&id])?.iter().map(reference).collect(),
            claims: desk
                .rows(claims, &[&id])?
                .iter()
                .map(|c| text(c, "pattern").to_owned())
                .collect(),
            sections: desk.rows(texts, &[&id])?.iter().map(section).collect(),
            comments: entries(&desk, id, "comment")?,
            log: entries(&desk, id, "log")?,
            without_record: whole.tasks.is_empty(),
            tasks,
            branch: get("branch"),
            worktree: get("worktree"),
            worked_h,
            id: whole.id,
            version: whole.version,
            r#type: whole.kind,
            epic: whole.epic,
            pushed: whole.pushed,
            title: whole.title,
            long_title: whole.long_title,
            state: whole.state,
            category: whole.category,
            file_state: whole.word,
            not_pushed: whole.not_pushed,
            priority: whole.priority,
            points: whole.points,
            estimate_h: whole.estimate_h,
            sprint: whole.sprint,
            delivery: whole.delivery,
            flag: whole.flag,
            notices,
            ..Issue::default()
        })
    }

    /// Both ends of each link, with the state of the other issue as the board has it.
    fn links_of(&self, desk: &Desk<'_>, id: &str) -> Result<Vec<IssueLink>> {
        let sql = "SELECT 'contains' AS kind, 1 AS out, issue AS other, outcome FROM delivery_issue WHERE delivery = ?1 AND outcome IS NOT 'taken_out'
            UNION ALL SELECT 'contains', 0, delivery, outcome FROM delivery_issue WHERE issue = ?1 AND outcome IS NOT 'taken_out'
            UNION ALL SELECT kind, 1, on_item, NULL FROM depends WHERE item = ?1
            UNION ALL SELECT kind, 0, item, NULL FROM depends WHERE on_item = ?1
            UNION ALL SELECT 'part', 1, parent, NULL FROM item WHERE id = ?1 AND parent IS NOT NULL
            UNION ALL SELECT 'part', 0, id, NULL FROM item WHERE kind = 'issue' AND (parent = ?1 OR parent LIKE ?1 || '-%')
            ORDER BY 1, 2 DESC, 3";
        let mut rows = desk.rows(sql, &[&id])?;
        // What only the head of a file says: planned until it waits for the merge.
        for (task, head) in &desk.facts.heads {
            let Some(delivery) = &head.delivery else {
                continue;
            };
            let (out, other) = if delivery == id {
                (1, task)
            } else if task == id {
                (0, delivery)
            } else {
                continue;
            };
            let planned = !matches!(head.state.as_str(), "merge-queue" | "ready-to-merge");
            let outcome = planned.then_some("planned");
            rows.retain(|r| text(r, "kind") != "contains" || text(r, "other") != other);
            rows.push(crate::rows::fields(
                json!({ "kind": "contains", "out": out, "other": other, "outcome": outcome }),
            ));
        }
        let mut ids: Vec<&str> = rows.iter().map(|r| owner_of(text(r, "other"))).collect();
        ids.dedup();
        let list = json!(ids).to_string();
        let among = "i.id IN (SELECT value FROM json_each(?1))";
        let mut others = desk.issues(among, &[&list])?;
        others.extend(desk.deliveries(Some(&ids), 0)?);
        let others: HashMap<_, _> = others.iter().map(|w| (w.id.as_str(), w)).collect();
        let mut found = Vec::new();
        for row in &rows {
            let Some(other) = others.get(owner_of(text(row, "other"))) else {
                continue; // a group of the old tree
            };
            let out = row["out"] == json!(1);
            let (kind, there, back) = match text(row, "kind") {
                "contains" => (LinkKind::Contains, "包含", "包含于"),
                "finish" => (LinkKind::WaitsFor, "等待", "被等待"),
                "order" => (LinkKind::After, "排在其后", "排在其前"),
                _ => (LinkKind::PartOf, "拆分自", "拆分出"),
            };
            found.push(IssueLink {
                kind,
                direction: if out { Direction::Out } else { Direction::In },
                label: if out { there } else { back }.into(),
                planned: row["outcome"] == json!("planned"),
                issue: text(row, "other").to_owned(),
                title: other.title.clone(),
                state: other.state.clone(),
                category: other.category,
            });
        }
        Ok(found)
    }

    /// The workflow in force, with all labels a screen needs.
    pub fn workflow(&self, around: &Around<'_>) -> Result<WorkflowAnswer> {
        let desk = Desk::new(self, around)?;
        let sql = "SELECT text FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1";
        let stored = query(self.connection(), sql, &[&SETTING])?.pop();
        let names: HashSet<&str> = desk.templates.keys().map(|k| k.0.as_str()).collect();
        let types: BTreeMap<&str, &Template> = names
            .into_iter()
            .filter_map(|n| Some((n, desk.newest(n)?)))
            .collect();
        let mut kinds: Vec<Named> = Vec::new();
        let of_types = types
            .values()
            .flat_map(|t| &t.task)
            .map(|s| (s.key.as_str(), s.label.as_str()));
        for (id, label) in of_types.chain(OF_DELIVERY) {
            if !kinds.iter().any(|k| k.id == id) {
                kinds.push(named(id, label));
            }
        }
        let mut roles: Vec<_> = desk.roles.keys().map(|r| desk.role(r)).collect();
        roles.push(named("human", "用户"));
        roles.sort_by(|a, b| a.id.cmp(&b.id));
        let columns: Vec<ColumnRow> = (1..)
            .zip(desk.flows.columns())
            .map(|(column, (label, states))| ColumnRow {
                column,
                label: label.to_owned(),
                states: states.into_iter().map(str::to_owned).collect(),
            })
            .collect();
        let column_of = |id: &String| {
            let own = columns.iter().find(|c| c.states.contains(id));
            own.map(|c| c.column)
        };
        Ok(WorkflowAnswer {
            head: desk.head(&[])?,
            states: desk
                .flows
                .states
                .iter()
                .map(|s| StateRow {
                    id: s.id.clone(),
                    label: s.label.clone(),
                    category: s.category,
                    column: column_of(&s.id),
                })
                .collect(),
            types: types.iter().map(|(n, t)| named(n, &t.label)).collect(),
            kinds,
            roles,
            flags: desk
                .flows
                .flags
                .iter()
                .map(|f| named(&f.id, &f.label))
                .collect(),
            workflows: desk
                .flows
                .workflows
                .iter()
                .map(|w| WorkflowRow {
                    name: w.name.clone(),
                    label: w.label.clone(),
                    kinds: w.kinds.clone(),
                    start: w.start.clone(),
                    states: w.states.clone(),
                    transitions: w
                        .transitions
                        .iter()
                        .map(|t| TransitionRow {
                            id: t.id.clone(),
                            label: t.label.clone(),
                            from: t.from.clone(),
                            to: t.to.clone(),
                            roles: t.roles.iter().cloned().collect(),
                            needs: t.needs.clone(),
                            counts: t.counts,
                        })
                        .collect(),
                })
                .collect(),
            text: stored.map_or(BUILT_IN.to_owned(), |r| text(&r, "text").to_owned()),
            columns,
        })
    }
}

/// The task at which a line stands. In a delivery the numbers are others than those of its steps.
fn place_of(whole: &Whole, line: &Line) -> String {
    if whole.kind != "delivery" {
        return line.step.clone();
    }
    let number = if line.step.ends_with("-1") { 1 } else { 3 };
    format!("{}-{number}", whole.id)
}

/// `stops`: what hinders the user at each; none at all: no transition.
fn transitions(
    desk: &Desk<'_>,
    kind: &str,
    state: &str,
    stops: Option<HashMap<String, Need>>,
) -> Vec<Transition> {
    let Some(stops) = stops else {
        return Vec::new();
    };
    let flow = desk.flows.for_kind(kind);
    let from_here = flow
        .transitions
        .iter()
        .filter(|t| t.from.iter().any(|f| f == state));
    from_here
        .map(|t| Transition {
            id: t.id.clone(),
            label: t.label.clone(),
            to: t.to.clone(),
            roles: t.roles.iter().cloned().collect(),
            needs: t.needs.clone(),
            counts: t.counts,
            confirm: Vec::new(),
            refused: if desk.mirror {
                Some(Need::Mirror)
            } else {
                stops.get(&t.id).copied()
            },
        })
        .collect()
}

/// The log or the comments, without the hand-overs, which stand at the tasks.
fn entries(desk: &Desk<'_>, id: &str, kind: &str) -> Result<Vec<Entry>> {
    let sql = "SELECT e.*, u.kind AS of FROM entry e LEFT JOIN user u ON u.id = e.user WHERE e.kind = ?2
        AND (e.item = ?1 OR e.item LIKE ?1 || '-%') AND e.text NOT LIKE 'Submitted: %' ORDER BY e.at, e.number";
    let one = |e: &crate::rows::Fields| Entry {
        number: number(e, "number").unwrap_or(0),
        at: number(e, "at"),
        by: word(e, "user").map(|u| u.split('@').next().unwrap_or_default().to_owned()),
        of_user: text(e, "of") == "human",
        item: text(e, "item").to_owned(),
        text: text(e, "text").into(),
    };
    Ok(desk.rows(sql, &[&id, &kind])?.iter().map(one).collect())
}

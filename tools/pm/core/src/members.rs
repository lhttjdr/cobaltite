//! The answers of the page 成员 (DESIGN.md, 9.8).

use crate::agents::Agents;
use crate::board::{Around, Desk, named, number, word};
use crate::rows::{Fields, query};
use crate::work::text;
use crate::{Reader, Result};
use pm_api::board::Named;
use pm_api::people::*;
use pm_api::{Code, Duty, Refusal};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

/// The columns of an entry of `people.toml`, with their words on the page.
const COLUMNS: [(&str, &str); 4] = [
    ("name", "姓名"),
    ("role", "角色"),
    ("good_at", "擅长"),
    ("active", "在队"),
];

impl Reader {
    fn members(
        &self,
        desk: &Desk<'_>,
        seen: &HashMap<String, i64>,
        agents: &Agents,
    ) -> Result<Vec<Member>> {
        let file = crate::people::in_file(self.connection())?;
        let kinds: HashMap<String, String> = desk
            .rows("SELECT item, key FROM task", &[])?
            .iter()
            .map(|r| (text(r, "item").to_owned(), text(r, "key").to_owned()))
            .collect();
        let team = self.team(None, seen, agents, desk.around.now)?;
        let all = team["users"].as_array().into_iter().flatten();
        let one = |u: &Value| -> Option<Member> {
            let row = u.as_object().filter(|u| u["kind"] == json!("agent"))?;
            let active = row["active"] == json!(1);
            let state = text(row, "state");
            let task = word(row, "task");
            let good = row["good_at"].as_array().into_iter().flatten();
            let since = match state {
                "retired" => number(row, "retired"),
                "free" => number(row, "free_since").or(number(row, "created")),
                _ => number(row, "since"),
            };
            Some(Member {
                id: text(row, "id").into(),
                name: text(row, "name").into(),
                role: desk.role(text(row, "role")),
                good_at: good
                    .filter_map(|g| desk.around.epics.named(g.as_str()?))
                    .collect(),
                active,
                version: number(row, "version"),
                state: (!desk.mirror || !active).then(|| state.to_owned()),
                kind: task
                    .as_ref()
                    .and_then(|t| self.kind_of(desk, kinds.get(t)?)),
                task,
                since: since.filter(|_| !desk.mirror || !active),
                sign: word(row, "sign"),
                in_file: file
                    .get(text(row, "id"))
                    .is_some_and(|f| COLUMNS.iter().all(|(c, _)| f[*c] == row[*c])),
            })
        };
        Ok(all.filter_map(one).collect())
    }

    fn kind_of(&self, desk: &Desk<'_>, key: &str) -> Option<Named> {
        let label = desk
            .templates
            .values()
            .find_map(|t| Some(&t.task(key)?.label));
        Some(named(key, label.map_or(key, String::as_str)))
    }

    /// `GET /api/people`
    pub fn people(&self, around: &Around<'_>, seen: &HashMap<String, i64>) -> Result<People> {
        let desk = Desk::new(self, around)?;
        let open = desk.issues("i.state NOT IN ('done', 'dropped')", &[])?;
        let mut at_work: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for task in open.iter().flat_map(|i| &i.tasks) {
            if let Some(holder) = task.holder.as_ref().filter(|h| h.user.is_none()) {
                let of = at_work.entry(holder.role.clone()).or_default();
                of.push(task.id.clone());
            }
        }
        let agents: HashMap<String, Fields> = desk
            .rows("SELECT name, path, description, tools, model, skills FROM agent", &[])?
            .into_iter()
            .map(|r| (text(&r, "name").to_owned(), r))
            .collect();
        let roles = desk.rows("SELECT name, label, agent, builtin FROM role ORDER BY rowid", &[])?;
        let roles = roles.iter().map(|r| RoleRow {
            role: desk.role(text(r, "name")),
            agent: agent_of(r, &agents),
            at_work: at_work.remove(text(r, "name")).unwrap_or_default(),
        });
        Ok(People {
            roles: roles.collect(),
            head: desk.head(&open)?,
            people: self.members(&desk, seen, around.agents)?,
            epics: around.epics.all(),
        })
    }

    /// `GET /api/roles/<role>`: the role, its agent metadata and its members, free first (DESIGN.md, 7.10, 9.8).
    pub fn role_page(
        &self,
        id: &str,
        around: &Around<'_>,
        seen: &HashMap<String, i64>,
    ) -> Result<RolePage> {
        let all = self.people(around, seen)?;
        let row = all
            .roles
            .into_iter()
            .find(|r| r.role.id == id)
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no role {id}.")))?;
        let mut members: Vec<Member> = all
            .people
            .into_iter()
            .filter(|m| m.role.id == id)
            .collect();
        members.sort_by_key(|m| m.state.as_deref() != Some("free"));
        Ok(RolePage {
            head: all.head,
            role: row.role,
            agent: row.agent,
            at_work: row.at_work,
            members,
        })
    }

    /// `GET /api/people/<id>`
    pub fn person(
        &self,
        id: &str,
        around: &Around<'_>,
        seen: &HashMap<String, i64>,
    ) -> Result<MemberPage> {
        let desk = Desk::new(self, around)?;
        let id = &crate::people::member(self.connection(), id)?;
        let mut all = self.members(&desk, seen, around.agents)?.into_iter();
        let member = all
            .find(|m| m.id == *id)
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no member {id}.")))?;
        let (mut tasks, mut record, mut runs) = (None, None, None);
        if !desk.mirror {
            tasks = Some(self.tasks_of(&desk, id)?);
            record = Some(self.record_of(id)?);
            runs = Some(self.runs_of(id)?);
        }
        Ok(MemberPage {
            head: desk.head(&[])?,
            tasks,
            record,
            changes: self.changes_of(&desk, id)?,
            runs,
            member,
        })
    }

    fn tasks_of(&self, desk: &Desk<'_>, id: &str) -> Result<Vec<MemberTask>> {
        let sql = "SELECT task, duty, max(since) AS at FROM assignment WHERE user = ?1 GROUP BY task, duty ORDER BY at DESC, task";
        let rows = desk.rows(sql, &[&id])?;
        let mut owners: Vec<_> = rows
            .iter()
            .map(|r| crate::names::owner_of(text(r, "task")))
            .collect();
        owners.sort_unstable();
        owners.dedup();
        let list = json!(owners).to_string();
        let mut wholes = desk.issues("i.id IN (SELECT value FROM json_each(?1))", &[&list])?;
        wholes.extend(desk.deliveries(Some(&owners), 0)?);
        let mut found = Vec::new();
        for row in &rows {
            let task = text(row, "task");
            let of = wholes.iter().find_map(|w| {
                let task = w.tasks.iter().find(|t| t.id == task)?;
                Some((w, task))
            });
            let Some((whole, at)) = of else { continue };
            found.push(MemberTask {
                task: task.into(),
                title: whole.title.clone(),
                kind: at.kind.clone(),
                duty: if text(row, "duty") == "author" {
                    Duty::Author
                } else {
                    Duty::Reviewer
                },
                state: at.state.clone(),
                category: at.category,
                at: number(row, "at").unwrap_or(0),
            });
        }
        Ok(found)
    }

    fn record_of(&self, id: &str) -> Result<Record> {
        let sql = "SELECT (SELECT count(DISTINCT task) FROM assignment WHERE user = ?1 AND duty = 'author') AS tasks,
            (SELECT count(*) FROM review r JOIN task t ON t.item = coalesce(r.fault_task, r.item) WHERE r.kind = 'task' AND r.verdict = 'return' AND t.submitted_by = ?1) AS returned,
            (SELECT count(*) FROM review WHERE kind = 'task' AND user = ?1) AS reviews,
            (SELECT sum(minutes) FROM session WHERE user = ?1) AS minutes";
        let row = query(self.connection(), sql, &[&id])?
            .pop()
            .unwrap_or_default();
        let count = |name: &str| number(&row, name).unwrap_or(0);
        Ok(Record {
            tasks: count("tasks"),
            returned: count("returned"),
            reviews: count("reviews"),
            worked_h: row["minutes"].as_f64().map(|m| m / 60.0),
            // The reports have both by issue, not by member.
            estimate_h: None,
            tokens: None,
        })
    }

    fn runs_of(&self, id: &str) -> Result<Vec<Attendance>> {
        let sql = "SELECT r.id, r.started, r.ended, (SELECT task FROM assignment a WHERE a.user = r.user AND a.since <= coalesce(r.ended, a.since)
                AND coalesce(a.until, r.started) >= r.started ORDER BY a.since DESC LIMIT 1) AS task
            FROM run r WHERE r.user = ?1 ORDER BY r.started DESC, r.id DESC";
        let one = |r: &Fields| Attendance {
            id: text(r, "id").into(),
            began: number(r, "started").unwrap_or(0),
            ended: number(r, "ended"),
            task: word(r, "task"),
            tokens: None,
            usd: None,
        };
        Ok(query(self.connection(), sql, &[&id])?
            .iter()
            .map(one)
            .collect())
    }

    /// The newest first.
    fn changes_of(&self, desk: &Desk<'_>, id: &str) -> Result<Vec<EntryChange>> {
        let sql = "SELECT c.at, c.verb, c.user, c.reason, c.fields, u.name FROM change c LEFT JOIN user u ON u.id = c.user
            WHERE c.verb IN ('load_people', 'add_person', 'set_person', 'retire_person', 'activate_person') AND c.fields LIKE ?1 ORDER BY c.seq DESC";
        let mut found = Vec::new();
        for change in desk.rows(sql, &[&format!("%\"{id}\"%")])? {
            let rows: Vec<Value> =
                serde_json::from_str(text(&change, "fields")).unwrap_or_default();
            let own = rows
                .iter()
                .filter(|r| r["table"] == "user" && r["key"]["id"] == json!(id));
            for row in own {
                let of_file = text(&change, "verb") == "load_people";
                let reason = word(&change, "reason");
                let commit = reason.as_deref().filter(|_| of_file);
                let commit = commit.and_then(|r| r.split(' ').next()).map(str::to_owned);
                found.push(EntryChange {
                    at: number(&change, "at").unwrap_or(0),
                    by: word(&change, "name").filter(|_| !of_file),
                    text: self.said(desk, row),
                    why: reason,
                    commit,
                });
            }
        }
        Ok(found)
    }

    /// `角色：语法工程师 → Java 工程师`
    fn said(&self, desk: &Desk<'_>, row: &Value) -> String {
        if row["before"].is_null() {
            return "成为成员".into();
        }
        let shown = |name: &str, value: &Value| match (name, value) {
            ("role", v) => desk.role(v.as_str().unwrap_or_default()).label,
            ("active", v) => if *v == json!(1) { "是" } else { "否" }.into(),
            ("good_at", v) => {
                let ids: Vec<String> =
                    serde_json::from_str(v.as_str().unwrap_or("[]")).unwrap_or_default();
                let labels = ids.iter().map(|i| {
                    let epic = desk.around.epics.named(i);
                    epic.map_or(i.clone(), |e| e.label)
                });
                let labels: Vec<_> = labels.collect();
                if labels.is_empty() {
                    "无".into()
                } else {
                    labels.join("、")
                }
            }
            (_, v) => v.as_str().unwrap_or_default().to_owned(),
        };
        let (before, after) = (&row["before"], &row["after"]);
        COLUMNS
            .iter()
            .filter(|(c, _)| after.get(c).is_some())
            .map(|(c, label)| {
                format!(
                    "{label}：{} → {}",
                    shown(c, &before[*c]),
                    shown(c, &after[*c])
                )
            })
            .collect::<Vec<_>>()
            .join("；")
    }
}

/// The agent metadata of a role row: from its `agent` row, or from the `role` row alone when there is none (2.7).
fn agent_of(role: &Fields, agents: &HashMap<String, Fields>) -> AgentInfo {
    let name = text(role, "name");
    let kind = role["agent"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| name.to_owned());
    let builtin = role["builtin"].as_i64() == Some(1);
    let (path, description, tools, model, skills) = match agents.get(&kind).filter(|_| !builtin) {
        Some(row) => {
            let list = |column: &str| -> Option<Vec<String>> {
                row[column]
                    .as_str()
                    .and_then(|t| serde_json::from_str::<Vec<String>>(t).ok())
            };
            (
                row["path"].as_str().map(str::to_owned),
                row["description"].as_str().map(str::to_owned),
                list("tools"),
                row["model"].as_str().map(str::to_owned),
                list("skills").unwrap_or_default(),
            )
        }
        None => (None, None, None, None, Vec::new()),
    };
    AgentInfo {
        kind,
        builtin,
        path,
        description,
        tools,
        model,
        skills,
    }
}

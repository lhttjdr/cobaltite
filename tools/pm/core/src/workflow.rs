//! States and transitions of tasks, as `workflow.toml` has them: what the file says, whether it can be right, and what a user
//! may do with a task now.

use crate::permissions::Roles;
use crate::rows::{Tx, query};
use crate::templates::Template;
use crate::work::text;
use crate::{Result, bad};
use pm_api::board::{Category, Need};
use pm_api::{Code, Refusal};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use toml::Spanned;

/// The setting under which the versions of the file are kept.
pub(crate) const SETTING: &str = "workflow";
/// In force until `main` gave one.
pub(crate) const BUILT_IN: &str = include_str!("../../workflow.toml");
/// Beside the roles of `roles.toml`: the user itself, who has none.
pub(crate) const HUMAN: &str = "human";

type Word = Spanned<String>;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawState {
    id: Word,
    label: Word,
    category: Category,
    column: Option<Word>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFlag {
    id: Word,
    label: Word,
    #[serde(default)]
    stops: bool,
    roles: Vec<Word>,
    #[serde(default)]
    needs: Vec<Need>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTransition {
    id: Word,
    label: Word,
    from: Vec<Word>,
    to: Word,
    roles: Spanned<Vec<Word>>,
    #[serde(default)]
    needs: Vec<Need>,
    #[serde(default)]
    counts: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGates {
    begun: Word,
    submit: Word,
    pass: Word,
    r#return: Word,
    left_out: Word,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawIssue {
    done_before_push: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWorkflow {
    name: Word,
    label: Word,
    #[serde(default)]
    kinds: Vec<Word>,
    start: Option<Word>,
    states: Vec<Word>,
    gates: Option<RawGates>,
    #[serde(default)]
    transition: Vec<RawTransition>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    state: Vec<RawState>,
    #[serde(default)]
    flag: Vec<RawFlag>,
    #[serde(default)]
    groups: BTreeMap<Word, Vec<Word>>,
    #[serde(default)]
    workflow: Vec<RawWorkflow>,
    issue: Option<RawIssue>,
    #[serde(default)]
    replaced: BTreeMap<Word, Word>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct State {
    pub id: String,
    pub label: String,
    pub category: Category,
    /// None: not on the board.
    pub column: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Flag {
    pub id: String,
    pub label: String,
    pub stops: bool,
    pub roles: BTreeSet<String>,
    pub needs: Vec<Need>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Transition {
    pub id: String,
    pub label: String,
    pub from: Vec<String>,
    pub to: String,
    pub roles: BTreeSet<String>,
    pub needs: Vec<Need>,
    /// One more return at the task.
    pub counts: bool,
}

/// The states which the files of the ledger give a task.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Gates {
    pub begun: String,
    pub submit: String,
    pub pass: String,
    pub r#return: String,
    pub left_out: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Workflow {
    pub name: String,
    pub label: String,
    /// Kinds of work; empty: for all which no other names.
    pub kinds: Vec<String>,
    pub start: String,
    pub states: Vec<String>,
    pub gates: Gates,
    pub transitions: Vec<Transition>,
}

/// The whole file, looked through.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Workflows {
    pub states: Vec<State>,
    pub flags: Vec<Flag>,
    pub workflows: Vec<Workflow>,
    /// An issue is done when its tasks are; else only with its push.
    pub done_before_push: bool,
    /// A state which is no more -> the one which its tasks get.
    pub replaced: BTreeMap<String, String>,
}

/// A task as it is now, and the user who looks at it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Asked<'a> {
    /// The kind of work: `code`.
    pub kind: &'a str,
    pub state: &'a str,
    pub flags: &'a [String],
    /// `human`, or the role of the agent.
    pub role: &'a str,
    /// The task is of this user.
    pub own: bool,
    /// This user did the work, or a part of it.
    pub worked: bool,
    /// It has a later task of the same issue.
    pub later: bool,
    /// The agent of the user who has the task has ended.
    pub ended: bool,
    pub before_open: bool,
    pub parts_open: bool,
    pub carried_open: bool,
}

/// A transition which a user may do now, or could if something else were so.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Move {
    pub id: String,
    pub label: String,
    pub to: String,
    /// What has to come with it: a reason, a summary; and that its checks find nothing.
    pub asks: Vec<Need>,
    /// What is missing; empty: it can be done now.
    pub missing: Vec<Need>,
}

pub(crate) struct Faults<'t> {
    text: &'t str,
    found: Vec<(usize, String)>,
}

impl<'t> Faults<'t> {
    pub(crate) fn of(text: &'t str) -> Faults<'t> {
        Faults {
            text,
            found: Vec::new(),
        }
    }

    pub(crate) fn add(&mut self, at: Range<usize>, what: String) {
        let line = self.text[..at.start.min(self.text.len())]
            .matches('\n')
            .count()
            + 1;
        self.found.push((line, what));
    }

    pub(crate) fn word(&mut self, word: &Word, what: String) {
        self.add(word.span(), what);
    }

    /// One refusal with all of them, by their lines.
    pub(crate) fn end(mut self, file: &str) -> Result<()> {
        if self.found.is_empty() {
            return Ok(());
        }
        self.found.sort();
        self.found.dedup();
        let lines: Vec<_> = self
            .found
            .iter()
            .map(|(line, what)| format!("line {line}: {what}"))
            .collect();
        Err(Refusal {
            message: format!("{file}, {}.", lines.join("; ")),
            details: lines,
            ..bad("")
        })
    }

    /// Each only once, and none empty.
    fn names<'w>(&mut self, what: &str, words: impl Iterator<Item = &'w Word>) {
        let mut seen = BTreeSet::new();
        for word in words {
            if word.get_ref().trim().is_empty() {
                self.word(word, format!("the name of a {what} is empty"));
            } else if !seen.insert(word.get_ref()) {
                self.word(word, format!("two {what}s are called {}", word.get_ref()));
            }
        }
    }
}

fn plain(words: &[Word]) -> Vec<String> {
    words.iter().map(|w| w.get_ref().clone()).collect()
}

/// The states which can be reached from some, along `next`.
fn reached<'s>(
    from: impl Iterator<Item = &'s str>,
    next: &dyn Fn(&str) -> Vec<&'s str>,
) -> BTreeSet<&'s str> {
    let mut open: Vec<_> = from.collect();
    let mut all = BTreeSet::new();
    while let Some(state) = open.pop() {
        if all.insert(state) {
            open.extend(next(state));
        }
    }
    all
}

impl Workflows {
    /// All faults at once, each with its line.
    ///
    /// `kinds`: those of all types; None: they were looked at when it was loaded.
    pub fn parse(text: &str, roles: &Roles, kinds: Option<&BTreeSet<String>>) -> Result<Workflows> {
        let raw: Raw = toml::from_str(text)
            .map_err(|e| bad(format!("workflow.toml: {}", e.to_string().trim_end())))?;
        let mut faults = Faults::of(text);
        let named: Vec<_> = raw
            .workflow
            .iter()
            .flat_map(|w| &w.kinds)
            .map(|k| (k.span(), k.get_ref().clone()))
            .collect();
        let made = Workflows::look_through(raw, roles, &mut faults);
        for (at, kind) in named {
            if kinds.is_some_and(|k| !k.contains(&kind)) {
                faults.add(at, format!("no type has work of the kind {kind}"));
            }
        }
        faults.end("workflow.toml")?;
        Ok(made)
    }

    fn look_through(raw: Raw, roles: &Roles, faults: &mut Faults<'_>) -> Workflows {
        faults.names("state", raw.state.iter().map(|s| &s.id));
        faults.names("flag", raw.flag.iter().map(|f| &f.id));
        faults.names("workflow", raw.workflow.iter().map(|w| &w.name));
        for label in raw
            .state
            .iter()
            .flat_map(|s| [Some(&s.label), s.column.as_ref()].into_iter().flatten())
            .chain(raw.flag.iter().map(|f| &f.label))
            .chain(raw.workflow.iter().map(|w| &w.label))
        {
            if label.get_ref().trim().is_empty() {
                faults.word(label, "a label is empty".into());
            }
        }
        for state in &raw.state {
            let id = state.id.get_ref();
            match (state.category, &state.column) {
                (Category::Out, Some(column)) => {
                    faults.word(column, format!("{id} is left out, and has no column"));
                }
                (Category::Out, None) | (_, Some(_)) => {}
                (_, None) => faults.word(&state.id, format!("the state {id} has no column")),
            }
        }
        let of_flags = raw.flag.iter().map(|f| (&f.id, &f.needs, true));
        let transitions = raw.workflow.iter().flat_map(|w| &w.transition);
        for (at, needs, of_flag) in of_flags.chain(transitions.map(|t| (&t.id, &t.needs, false))) {
            for need in needs {
                if *need == Need::Mirror || (*need == Need::For && !of_flag) {
                    let word = json!(need);
                    let word = word.as_str().unwrap_or_default();
                    faults.word(at, format!("{} cannot need this: {word}", at.get_ref()));
                }
            }
        }
        let is_role = |r: &str| r == HUMAN || roles.role.contains_key(r);
        let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (name, members) in &raw.groups {
            if is_role(name.get_ref()) {
                faults.word(name, format!("{} is a role, and no group", name.get_ref()));
            }
            for member in members.iter().filter(|m| !is_role(m.get_ref())) {
                faults.word(member, format!("there is no role {}", member.get_ref()));
            }
            groups.insert(
                name.get_ref(),
                members.iter().map(|m| m.get_ref().as_str()).collect(),
            );
        }
        let roles_in = |words: &[Word], faults: &mut Faults<'_>| -> BTreeSet<String> {
            let mut all = BTreeSet::new();
            for word in words {
                match groups.get(word.get_ref().as_str()) {
                    Some(members) => all.extend(members.iter().map(|m| (*m).to_owned())),
                    None if is_role(word.get_ref()) => drop(all.insert(word.get_ref().clone())),
                    None => faults.word(
                        word,
                        format!("there is no role and no group {}", word.get_ref()),
                    ),
                }
            }
            all
        };

        let flags = raw
            .flag
            .iter()
            .map(|f| Flag {
                id: f.id.get_ref().clone(),
                label: f.label.get_ref().clone(),
                stops: f.stops,
                roles: roles_in(&f.roles, faults),
                needs: f.needs.clone(),
            })
            .collect();

        let mut used: BTreeSet<&str> = BTreeSet::new();
        let mut kinds: BTreeMap<&str, &str> = BTreeMap::new();
        let mut workflows = Vec::new();
        for flow in &raw.workflow {
            for kind in &flow.kinds {
                if let Some(other) = kinds.insert(kind.get_ref(), flow.name.get_ref()) {
                    faults.word(
                        kind,
                        format!("{} has the workflow {other} already", kind.get_ref()),
                    );
                }
            }
            let transitions = flow
                .transition
                .iter()
                .map(|t| {
                    let roles = roles_in(t.roles.get_ref(), faults);
                    if t.roles.get_ref().is_empty() {
                        faults.add(
                            t.roles.span(),
                            format!("nobody may do {}: it has no role", t.id.get_ref()),
                        );
                    }
                    Transition {
                        id: t.id.get_ref().clone(),
                        label: t.label.get_ref().clone(),
                        from: plain(&t.from),
                        to: t.to.get_ref().clone(),
                        roles,
                        needs: t.needs.clone(),
                        counts: t.counts,
                    }
                })
                .collect();
            if flow.gates.is_none() {
                let name = flow.name.get_ref();
                faults.word(
                    &flow.name,
                    format!(
                        "the workflow {name} has no gates: which state a task gets by gates.tsv"
                    ),
                );
            }
            look_at_the_states(&raw, flow, faults);
            used.extend(flow.states.iter().map(|s| s.get_ref().as_str()));
            workflows.push(Workflow {
                name: flow.name.get_ref().clone(),
                label: flow.label.get_ref().clone(),
                kinds: plain(&flow.kinds),
                start: flow
                    .start
                    .as_ref()
                    .map(|s| s.get_ref().clone())
                    .unwrap_or_default(),
                states: plain(&flow.states),
                gates: flow.gates.as_ref().map_or_else(Gates::default, |g| {
                    let word = |w: &Word| w.get_ref().clone();
                    Gates {
                        begun: word(&g.begun),
                        submit: word(&g.submit),
                        pass: word(&g.pass),
                        r#return: word(&g.r#return),
                        left_out: word(&g.left_out),
                    }
                }),
                transitions,
            });
        }
        let mut others = raw.workflow.iter().filter(|w| w.kinds.is_empty());
        match (others.next(), others.next()) {
            (None, _) => faults.add(
                0..0,
                "no workflow is for all other kinds of work: leave out `kinds` in one".into(),
            ),
            (Some(first), Some(second)) => faults.word(
                &second.name,
                format!(
                    "{} and {} are both for all other kinds of work: name the kinds of one",
                    first.name.get_ref(),
                    second.name.get_ref()
                ),
            ),
            _ => {}
        }
        for state in raw
            .state
            .iter()
            .filter(|s| !used.contains(s.id.get_ref().as_str()))
        {
            faults.word(
                &state.id,
                format!("the state {} is in no workflow", state.id.get_ref()),
            );
        }
        let is_state = |id: &str| raw.state.iter().any(|s| s.id.get_ref() == id);
        for (old, new) in &raw.replaced {
            if is_state(old.get_ref()) {
                faults.word(old, format!("{} is still a state", old.get_ref()));
            }
            if !is_state(new.get_ref()) {
                faults.word(new, format!("there is no state {}", new.get_ref()));
            }
        }
        Workflows {
            states: raw
                .state
                .iter()
                .map(|s| State {
                    id: s.id.get_ref().clone(),
                    label: s.label.get_ref().clone(),
                    category: s.category,
                    column: s.column.as_ref().map(|c| c.get_ref().clone()),
                })
                .collect(),
            flags,
            workflows,
            done_before_push: raw.issue.is_none_or(|i| i.done_before_push),
            replaced: raw
                .replaced
                .iter()
                .map(|(a, b)| (a.get_ref().clone(), b.get_ref().clone()))
                .collect(),
        }
    }

    /// The one in force: the newest which was loaded, else the one of this program.
    pub(crate) fn of(connection: &Connection) -> Result<Workflows> {
        let roles = Roles::of(connection)?;
        let sql = "SELECT text FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1";
        let row = query(connection, sql, &[&SETTING])?.pop();
        // Without roles none can be looked up yet: those of this program go with its workflow.
        match row.as_ref().and_then(|r| r["text"].as_str()) {
            Some(text) => Workflows::parse(text, &roles, None),
            None => Workflows::built_in(),
        }
    }

    pub fn built_in() -> Result<Workflows> {
        Workflows::parse(
            BUILT_IN,
            &Roles::parse(include_str!("../../roles.toml"))?,
            None,
        )
    }

    pub fn state(&self, id: &str) -> Option<&State> {
        self.states.iter().find(|s| s.id == id)
    }

    /// The columns of the board, in their order, each with its states.
    pub fn columns(&self) -> Vec<(&str, Vec<&str>)> {
        let mut columns: Vec<(&str, Vec<&str>)> = Vec::new();
        for state in &self.states {
            let Some(name) = state.column.as_deref() else {
                continue;
            };
            match columns.iter_mut().find(|c| c.0 == name) {
                Some(column) => column.1.push(&state.id),
                None => columns.push((name, vec![&state.id])),
            }
        }
        columns
    }

    /// The workflow of a kind of work.
    pub fn for_kind(&self, kind: &str) -> &Workflow {
        let named = |w: &&Workflow| w.kinds.iter().any(|k| k == kind);
        self.workflows
            .iter()
            .find(named)
            .or_else(|| self.workflows.iter().find(|w| w.kinds.is_empty()))
            .expect("a file without one is refused")
    }

    /// The transitions of the role from the state in which the task is. Those which something hinders say what: a screen shows
    /// them grey.
    pub fn moves(&self, asked: &Asked<'_>) -> Vec<Move> {
        self.for_kind(asked.kind)
            .transitions
            .iter()
            .filter(|t| t.from.iter().any(|f| f == asked.state) && t.roles.contains(asked.role))
            .map(|t| Move {
                id: t.id.clone(),
                label: t.label.clone(),
                to: t.to.clone(),
                asks: t
                    .needs
                    .iter()
                    .copied()
                    .filter(|n| matches!(n, Need::Reason | Need::Summary | Need::Checks))
                    .collect(),
                missing: self.missing(&t.needs, asked),
            })
            .collect()
    }

    pub(crate) fn missing(&self, needs: &[Need], asked: &Asked<'_>) -> Vec<Need> {
        let stops = |id: &String| self.flags.iter().any(|f| f.id == *id && f.stops);
        let is_so = |need: &Need| match need {
            // Asked for when it is done.
            Need::Reason | Need::Summary | Need::Checks | Need::For | Need::Mirror => true,
            // The human is bound to no task. The PM acts for a user whose agent has ended.
            Need::Own => asked.own || asked.role == HUMAN || asked.role == "pm" && asked.ended,
            Need::OtherUser => !asked.worked,
            Need::Later => asked.later,
            Need::Free => !asked.flags.iter().any(stops),
            Need::BeforeDone => !asked.before_open,
            Need::PartsDone => !asked.parts_open,
            Need::CarriedDone => !asked.carried_open,
        };
        needs.iter().copied().filter(|n| !is_so(n)).collect()
    }

    /// May this be done now? `to`: the state which is wanted. Gives the transition.
    pub fn check(&self, asked: &Asked<'_>, to: &str, why: Option<&str>) -> Result<Move> {
        let all = self.moves(asked);
        let to_it: Vec<_> = all.iter().filter(|m| m.to == to).collect();
        let label = |id: &str| self.state(id).map_or(id.to_owned(), |s| s.id.clone());
        let Some(first) = to_it.first() else {
            let flow = self.for_kind(asked.kind);
            let there: Vec<_> = flow
                .transitions
                .iter()
                .filter(|t| t.to == to && t.from.iter().any(|f| f == asked.state))
                .flat_map(|t| t.roles.iter().map(String::as_str))
                .collect();
            if !there.is_empty() {
                return Err(Refusal::new(
                    Code::NotAllowed,
                    format!(
                        "{} may not bring it from {} to {}: {} may.",
                        asked.role,
                        label(asked.state),
                        label(to),
                        there.join(", ")
                    ),
                ));
            }
            let from_here: BTreeSet<_> = flow
                .transitions
                .iter()
                .filter(|t| t.from.iter().any(|f| f == asked.state))
                .map(|t| label(&t.to))
                .collect();
            return Err(Refusal::new(
                Code::BadTransition,
                format!(
                    "It is {}: from there only {}.",
                    label(asked.state),
                    from_here.into_iter().collect::<Vec<_>>().join(", ")
                ),
            ));
        };
        let Some(open) = to_it.iter().find(|m| m.missing.is_empty()) else {
            let (code, words) = match first.missing[0] {
                Need::Own => (Code::NotAssigned, "it is not yours"),
                Need::OtherUser => (Code::OwnWork, "you did the work: somebody else judges it"),
                Need::Free => (Code::BadTransition, "a flag stops it: take that away first"),
                Need::Later => (
                    Code::NotAssigned,
                    "only who has a later task of the issue returns it",
                ),
                Need::BeforeDone => (Code::TaskOrder, "a task before it is not done"),
                Need::PartsDone => (Code::OpenParts, "an issue cut from it is not done"),
                Need::CarriedDone => (
                    Code::DeliveryUnfinished,
                    "an issue which it carries is not done",
                ),
                Need::Reason | Need::Summary | Need::Checks | Need::For | Need::Mirror => {
                    (Code::BadRequest, "something is missing")
                }
            };
            return Err(Refusal::new(
                code,
                format!(
                    "{} ({}) cannot be done now: {words}.",
                    first.id, first.label
                ),
            ));
        };
        if open.asks.contains(&Need::Reason) && why.is_none_or(|w| w.trim().is_empty()) {
            return Err(Refusal::new(Code::ReasonMissing, "Say why: --why \"…\"."));
        }
        Ok((*open).clone())
    }

    /// Refuses a file which leaves out a state of the one before and does not say which one its tasks get.
    pub(crate) fn follows(&self, before: &Workflows) -> Result<()> {
        let lost: Vec<_> = before
            .states
            .iter()
            .map(|s| s.id.as_str())
            .filter(|id| self.state(id).is_none() && !self.replaced.contains_key(*id))
            .collect();
        if lost.is_empty() {
            return Ok(());
        }
        Err(bad(format!(
            "workflow.toml: {} was a state until now, and tasks can have it: name the state which they get, under [replaced].",
            lost.join(", ")
        )))
    }
}

/// Looks a new file through, against the roles of now and the file before.
pub(crate) fn load(tx: &Tx<'_>, new: &str) -> Result<()> {
    let mut kinds: BTreeSet<String> = BTreeSet::new();
    for row in tx.query("SELECT text FROM template", &[])? {
        let template = Template::parse(text(&row, "text"))?;
        kinds.extend(template.task.into_iter().map(|k| k.key));
    }
    let new = Workflows::parse(new, &Roles::of(tx.connection())?, Some(&kinds))?;
    // One which cannot be read any more, since a role went away, is no reason to keep a good one out.
    match Workflows::of(tx.connection()) {
        Ok(before) => new.follows(&before),
        Err(_) => Ok(()),
    }
}

/// The tasks in a state which the file before had get the one which the new file names for it. The row says what of the work is
/// done, so the category cannot change under a task.
pub(crate) fn move_along(tx: &mut Tx<'_>, before: Option<&Workflows>) -> Result<()> {
    let now = Workflows::of(tx.connection())?;
    let sql = "SELECT i.id, i.state, t.key, t.workflow_state FROM item i JOIN task t ON t.item = i.id WHERE t.workflow_state IS NOT NULL ORDER BY i.id";
    for task in tx.query(sql, &[])? {
        let had = text(&task, "workflow_state");
        let gets = now.replaced.get(had).map_or(had, String::as_str);
        let flow = now.for_kind(text(&task, "key"));
        let category = |flows: &Workflows, id: &str| flows.state(id).map(|s| s.category);
        let old = before.and_then(|b| category(b, had)).or_else(|| {
            let row = crate::change::shown(flow, text(&task, "state"));
            category(&now, row)
        });
        if !flow.states.iter().any(|s| s == gets) || category(&now, gets) != old {
            return Err(bad(format!(
                "workflow.toml: {} is in {had}, and {gets} is no state of the same category in the workflow {}.",
                text(&task, "id"),
                flow.name
            )));
        }
        let plain = crate::change::shown(flow, text(&task, "state")) == gets;
        tx.set_item(
            text(&task, "id"),
            json!({ "workflow_state": (!plain).then_some(gets) }),
        )?;
    }
    Ok(())
}

/// Start and end, and that each state lies on a way from the one to the other.
fn look_at_the_states(raw: &Raw, flow: &RawWorkflow, faults: &mut Faults<'_>) {
    let name = flow.name.get_ref();
    faults.names("state", flow.states.iter());
    faults.names("transition", flow.transition.iter().map(|t| &t.id));
    let is_in = |id: &str| flow.states.iter().any(|s| s.get_ref() == id);
    let state = |id: &str| raw.state.iter().find(|s| s.id.get_ref() == id);
    let mut whole = true;
    for word in &flow.states {
        if state(word.get_ref()).is_none() {
            faults.word(word, format!("there is no state {}", word.get_ref()));
            whole = false;
        }
    }
    let ends_of = |t: &'_ RawTransition| t.from.iter().chain([&t.to]).cloned().collect::<Vec<_>>();
    let of_gates = flow
        .gates
        .iter()
        .flat_map(|g| [&g.begun, &g.submit, &g.pass, &g.r#return, &g.left_out].map(Clone::clone));
    for word in flow
        .transition
        .iter()
        .flat_map(ends_of)
        .chain(flow.start.clone())
        .chain(of_gates)
    {
        if !is_in(word.get_ref()) {
            faults.word(
                &word,
                format!("{} is no state of the workflow {name}", word.get_ref()),
            );
            whole = false;
        }
    }
    let category = |id: &str| state(id).map(|s| s.category);
    for transition in &flow.transition {
        let mut from = transition.from.iter().map(|f| category(f.get_ref()));
        if from.any(|c| c == Some(Category::Review))
            && category(transition.to.get_ref()) == Some(Category::Done)
            && !transition.needs.contains(&Need::OtherUser)
        {
            faults.word(
                &transition.id,
                format!(
                    "{} passes a review: it needs other_user",
                    transition.id.get_ref()
                ),
            );
        }
    }
    let Some(start) = &flow.start else {
        faults.word(&flow.name, format!("the workflow {name} has no start"));
        return;
    };
    let ends: Vec<_> = flow
        .states
        .iter()
        .map(|s| s.get_ref().as_str())
        .filter(|s| state(s).is_some_and(|s| s.category == Category::Done))
        .collect();
    if ends.is_empty() {
        faults.word(
            &flow.name,
            format!("the workflow {name} has no end: no state of the category done"),
        );
        return;
    }
    if !whole {
        return; // what follows from a wrong name is no fault of its own
    }
    let forth = |at: &str| -> Vec<&str> {
        let from = |t: &&RawTransition| t.from.iter().any(|f| f.get_ref() == at);
        flow.transition
            .iter()
            .filter(from)
            .map(|t| t.to.get_ref().as_str())
            .collect()
    };
    let back = |at: &str| -> Vec<&str> {
        let to = |t: &&RawTransition| t.to.get_ref() == at;
        flow.transition
            .iter()
            .filter(to)
            .flat_map(|t| t.from.iter().map(|f| f.get_ref().as_str()))
            .collect()
    };
    let from_start = reached([start.get_ref().as_str()].into_iter(), &forth);
    let to_end = reached(ends.into_iter(), &back);
    for word in &flow.states {
        let id = word.get_ref().as_str();
        if !from_start.contains(id) {
            faults.word(
                word,
                format!("no way leads from {} to {id}", start.get_ref()),
            );
        }
        if !to_end.contains(id) && category(id) != Some(Category::Out) {
            faults.word(word, format!("no way leads from {id} to an end"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roles() -> Roles {
        Roles::parse(include_str!("../../roles.toml")).unwrap()
    }

    const SMALL: &str = r#"[[state]]
id = "a"
label = "A"
category = "todo"
column = "one"
[[state]]
id = "b"
label = "B"
category = "doing"
column = "two"
[[state]]
id = "c"
label = "C"
category = "done"
column = "two"
[[workflow]]
name = "w"
label = "W"
start = "a"
states = ["a", "b", "c"]
gates = { begun = "b", submit = "b", pass = "c", return = "b", left_out = "c" }
[[workflow.transition]]
id = "go"
label = "Go"
from = ["a"]
to = "b"
roles = ["pm"]
[[workflow.transition]]
id = "end"
label = "End"
from = ["b"]
to = "c"
roles = ["pm"]
"#;

    fn faults(text: &str) -> Vec<String> {
        Workflows::parse(text, &roles(), None).unwrap_err().details
    }

    #[test]
    fn each_fault_is_told_with_its_line() {
        assert!(Workflows::parse(SMALL, &roles(), None).is_ok());
        let last = SMALL.lines().count();
        let more = |words: &str| format!("{SMALL}{words}");
        let with = |from: &str, to: &str| {
            assert_eq!(SMALL.matches(from).count(), 1, "{from}");
            SMALL.replace(from, to)
        };
        for (text, wanted) in [
            (
                with("to = \"b\"", "to = \"x\""),
                vec!["line 26: x is no state of the workflow w".to_owned()],
            ),
            (
                with("[\"a\", \"b\", \"c\"]", "[\"a\", \"b\", \"c\", \"x\"]"),
                vec!["line 20: there is no state x".into()],
            ),
            (
                with("start = \"a\"\n", ""),
                vec!["line 17: the workflow w has no start".into()],
            ),
            (
                with("start = \"a\"", "start = \"x\""),
                vec!["line 19: x is no state of the workflow w".into()],
            ),
            (
                with("category = \"done\"", "category = \"doing\""),
                vec!["line 17: the workflow w has no end: no state of the category done".into()],
            ),
            // Without a way in, and without one out.
            (
                with("from = [\"a\"]", "from = [\"b\"]"),
                vec![
                    "line 20: no way leads from a to an end".into(),
                    "line 20: no way leads from a to b".into(),
                    "line 20: no way leads from a to c".into(),
                ],
            ),
            (
                with("from = [\"b\"]", "from = [\"a\"]"),
                vec!["line 20: no way leads from b to an end".into()],
            ),
            (
                with(
                    "id = \"end\"\nlabel = \"End\"\nfrom = [\"b\"]\nto = \"c\"\nroles = [\"pm\"]",
                    "id = \"end\"\nlabel = \"End\"\nfrom = [\"b\"]\nto = \"c\"\nroles = [\"cook\"]",
                ),
                vec![format!("line {last}: there is no role and no group cook")],
            ),
            (
                with("id = \"end\"", "id = \"go\""),
                vec!["line 29: two transitions are called go".into()],
            ),
            (
                with("id = \"b\"", "id = \"a\""),
                vec![
                    "line 20: there is no state b".into(),
                    "line 7: two states are called a".into(),
                ],
            ),
            (
                more("[groups]\nall = [\"pm\", \"cook\"]\npm = [\"human\"]\n"),
                vec![
                    format!("line {}: there is no role cook", last + 2),
                    format!("line {}: pm is a role, and no group", last + 3),
                ],
            ),
            (
                more("[replaced]\nold = \"x\"\na = \"b\"\n"),
                vec![
                    format!("line {}: there is no state x", last + 2),
                    format!("line {}: a is still a state", last + 3),
                ],
            ),
            (
                more("[[state]]\nid = \"d\"\nlabel = \"\"\ncategory = \"done\"\ncolumn = \"x\"\n"),
                vec![
                    format!("line {}: the state d is in no workflow", last + 2),
                    format!("line {}: a label is empty", last + 3),
                ],
            ),
        ] {
            let mut found = faults(&text);
            found.sort();
            assert_eq!(found, wanted, "{text}");
        }
        // Written wrongly: the reader of TOML names the line itself.
        for (text, line, word) in [
            (
                with("category = \"done\"", "category = \"later\""),
                "line 14",
                "later",
            ),
            (with("start = \"a\"", "begin = \"a\""), "line 19", "begin"),
            (more("[["), "line 34", ""),
            (
                more("[[flag]]\nid = \"f\"\nlabel = \"F\"\nroles = []\nneeds = [\"money\"]\n"),
                "line 38",
                "money",
            ),
        ] {
            let refused = Workflows::parse(&text, &roles(), None).unwrap_err().message;
            assert!(
                refused.contains(line) && refused.contains(word),
                "{line} {word}: {refused}"
            );
        }
    }

    #[test]
    fn each_kind_of_a_workflow_is_one_of_a_type() {
        let kinds = |more: &str| -> BTreeSet<String> {
            let all = ["review", "code", more];
            all.iter().map(|k| (*k).to_owned()).collect()
        };
        let text = SMALL.replace(
            "start = \"a\"",
            "kinds = [\"review\", \"reviw\"]\nstart = \"a\"",
        );
        let text = format!(
            "{text}{}",
            SMALL[SMALL.find("[[workflow]]").unwrap()..].replace("\"w\"", "\"v\"")
        );
        let refused = Workflows::parse(&text, &roles(), Some(&kinds("x"))).unwrap_err();
        assert_eq!(
            refused.details,
            ["line 19: no type has work of the kind reviw"]
        );
        assert!(Workflows::parse(&text, &roles(), Some(&kinds("reviw"))).is_ok());
    }

    #[test]
    fn what_a_state_and_a_transition_may_have() {
        let with = |from: &str, to: &str| SMALL.replacen(from, to, 1);
        let last = SMALL.lines().count();
        for (text, wanted) in [
            (
                with("category = \"todo\"", "category = \"out\""),
                "line 5: a is left out, and has no column".to_owned(),
            ),
            (
                with("column = \"one\"\n", ""),
                "line 2: the state a has no column".into(),
            ),
            (
                with("category = \"doing\"", "category = \"review\""),
                format!(
                    "line {}: end passes a review: it needs other_user",
                    last - 4
                ),
            ),
            (
                format!("{SMALL}needs = [\"for\"]\n"),
                format!("line {}: end cannot need this: for", last - 4),
            ),
            (
                with("return = \"b\"", "return = \"x\""),
                "line 21: x is no state of the workflow w".into(),
            ),
            (
                SMALL
                    .lines()
                    .filter(|l| !l.starts_with("gates"))
                    .map(|l| {
                        format!(
                            "{l}
"
                        )
                    })
                    .collect(),
                "line 17: the workflow w has no gates: which state a task gets by gates.tsv".into(),
            ),
        ] {
            assert_eq!(faults(&text), [wanted], "{text}");
        }
        assert!(
            Workflows::parse(SMALL, &roles(), None)
                .unwrap()
                .done_before_push
        );
        let later = format!("{SMALL}[issue]\ndone_before_push = false\n");
        assert!(
            !Workflows::parse(&later, &roles(), None)
                .unwrap()
                .done_before_push
        );
    }

    /// Work without a reviewer, a review alone, and the push.
    #[test]
    fn the_other_workflows() {
        let flows = Workflows::built_in().unwrap();
        for (kind, role, state, may) in [
            ("write", "docs-writer", "doing", "submit>done"),
            ("review", "rules-reviewer", "todo", "start>review"),
            ("verify", "test-reviewer", "review", "pass>done return>todo"),
            ("push", "merge-tester", "todo", "push>done"),
            ("push", "human", "done", ""),
            ("code", "java-engineer", "doing", "submit>review"),
        ] {
            let moves = flows.moves(&Asked {
                kind,
                role,
                state,
                own: true,
                ..Asked::default()
            });
            let of: Vec<_> = moves.iter().map(|m| format!("{}>{}", m.id, m.to)).collect();
            assert_eq!(of.join(" "), may, "{kind} {role} {state}");
        }
        for flow in &flows.workflows {
            assert!(!flow.gates.pass.is_empty(), "{} has no gates", flow.name);
        }
        let open = flows.moves(&Asked {
            kind: "push",
            role: "pm",
            state: "todo",
            before_open: true,
            carried_open: true,
            ..Asked::default()
        });
        assert_eq!(open[0].missing, [Need::BeforeDone, Need::CarriedDone]);
    }

    #[test]
    fn a_kind_of_work_has_one_workflow() {
        let second = SMALL
            .split_once("[[workflow]]\n")
            .map(|(_, w)| format!("[[workflow]]\n{w}"))
            .unwrap()
            .replace("name = \"w\"", "name = \"v\"");
        let both = format!("{SMALL}{second}");
        let line = SMALL.lines().count() + 2;
        assert_eq!(
            faults(&both),
            [format!(
                "line {line}: w and v are both for all other kinds of work: name the kinds of one"
            )]
        );
        let of_docs = both.replace("name = \"v\"", "name = \"v\"\nkinds = [\"docs\"]");
        let flows = Workflows::parse(&of_docs, &roles(), None).unwrap();
        assert_eq!(
            ["docs", "code", ""].map(|k| flows.for_kind(k).name.as_str()),
            ["v", "w", "w"]
        );
        assert_eq!(
            faults(&of_docs.replacen("name = \"w\"", "name = \"w\"\nkinds = [\"docs\"]", 1)),
            [
                "line 1: no workflow is for all other kinds of work: leave out `kinds` in one"
                    .to_owned(),
                format!("line {}: docs has the workflow w already", line + 2),
            ]
        );
        assert_eq!(
            faults("")[0],
            "line 1: no workflow is for all other kinds of work: leave out `kinds` in one"
        );
    }

    #[test]
    fn the_columns_stand_in_the_order_of_the_states() {
        assert_eq!(
            Workflows::parse(SMALL, &roles(), None).unwrap().columns(),
            [("one", vec!["a"]), ("two", vec!["b", "c"])]
        );
        let own = Workflows::built_in().unwrap();
        let columns: Vec<_> = own.columns().iter().map(|c| c.0).collect();
        assert_eq!(columns, ["待办", "进行中", "评审中", "完成"]);
    }

    /// The default workflow, each role in each state: what it may do.
    #[test]
    fn who_may_do_what() {
        let flows = Workflows::built_in().unwrap();
        let of = |role: &str, state: &str, more: Asked<'_>| -> String {
            let moves = flows.moves(&Asked {
                role,
                state,
                kind: "code",
                ..more
            });
            let one = |m: &Move| match m.missing.as_slice() {
                [] if m.asks.contains(&Need::Reason) => format!("{}!", m.id),
                [] => m.id.clone(),
                some => format!("{}{some:?}", m.id),
            };
            moves.iter().map(one).collect::<Vec<_>>().join(" ")
        };
        let (own, other) = (
            Asked {
                own: true,
                worked: true,
                ..Asked::default()
            },
            Asked::default(),
        );
        let blocked = ["blocked".to_owned()];
        for (role, state, more, may) in [
            ("java-engineer", "todo", own, "start"),
            ("java-engineer", "todo", other, "start[Own]"),
            ("java-engineer", "doing", own, "submit"),
            ("java-engineer", "review", own, ""),
            ("java-engineer", "done", own, "return_passed[Later]"),
            (
                "java-engineer",
                "done",
                Asked { later: true, ..own },
                "return_passed!",
            ),
            (
                "java-engineer",
                "todo",
                Asked {
                    before_open: true,
                    ..own
                },
                "start[BeforeDone]",
            ),
            ("rules-reviewer", "todo", other, ""),
            ("rules-reviewer", "review", other, "pass return!"),
            ("pm", "todo", other, "start[Own] leave_out!"),
            ("pm", "doing", other, "put_back! submit[Own] leave_out!"),
            (
                "pm",
                "doing",
                Asked {
                    ended: true,
                    ..other
                },
                "put_back! submit leave_out!",
            ),
            ("pm", "dropped", other, "take_back!"),
            ("pm", "review", other, ""),
            ("pm", "done", other, "reopen!"),
            ("human", "review", other, "pass return!"),
            ("human", "done", other, "reopen!"),
            ("human", "todo", other, "start leave_out!"),
            // It checks studies and may write designs: not both for one.
            (
                "feasibility-checker",
                "review",
                own,
                "pass[OtherUser] return[OtherUser]",
            ),
            (
                "java-engineer",
                "doing",
                Asked {
                    flags: &blocked,
                    parts_open: true,
                    ..own
                },
                "submit[Free, PartsDone]",
            ),
            (
                "rules-reviewer",
                "review",
                Asked {
                    flags: &blocked,
                    ..other
                },
                "pass[Free] return!",
            ),
            ("cook", "todo", own, ""),
            ("java-engineer", "nowhere", own, ""),
        ] {
            assert_eq!(of(role, state, more), may, "{role} {state} {more:?}");
        }
    }

    #[test]
    fn a_transition_is_refused_with_what_is_missing() {
        let flows = Workflows::built_in().unwrap();
        let base = Asked {
            kind: "code",
            state: "doing",
            role: "java-engineer",
            own: true,
            worked: true,
            ..Asked::default()
        };
        let try_it = |asked: Asked<'_>, to: &str, why: Option<&str>| {
            flows
                .check(&asked, to, why)
                .map(|m| m.id)
                .map_err(|r| (r.error, r.message))
        };
        assert_eq!(try_it(base, "review", None), Ok("submit".into()));
        let reviewer = Asked {
            role: "rules-reviewer",
            state: "review",
            own: false,
            worked: false,
            ..base
        };
        assert_eq!(
            try_it(reviewer, "doing", Some("row 3")),
            Ok("return".into())
        );
        for (asked, to, why, code, words) in [
            (
                base,
                "done",
                None,
                Code::BadTransition,
                "It is doing: from there only dropped, review, todo.",
            ),
            (
                base,
                "todo",
                None,
                Code::NotAllowed,
                "java-engineer may not bring it from doing to todo: human, pm may.",
            ),
            (
                Asked { own: false, ..base },
                "review",
                None,
                Code::NotAssigned,
                "submit (提交评审) cannot be done now: it is not yours.",
            ),
            (
                Asked {
                    worked: true,
                    ..reviewer
                },
                "done",
                None,
                Code::OwnWork,
                "pass (通过) cannot be done now: you did the work: somebody else judges it.",
            ),
            (
                reviewer,
                "doing",
                Some(" "),
                Code::ReasonMissing,
                "Say why: --why \"…\".",
            ),
            (
                Asked {
                    parts_open: true,
                    ..base
                },
                "review",
                None,
                Code::OpenParts,
                "submit (提交评审) cannot be done now: an issue cut from it is not done.",
            ),
            (
                Asked {
                    flags: &["blocked".into()],
                    ..base
                },
                "review",
                None,
                Code::BadTransition,
                "submit (提交评审) cannot be done now: a flag stops it: take that away first.",
            ),
        ] {
            assert_eq!(
                try_it(asked, to, why),
                Err((code, words.to_owned())),
                "{to}"
            );
        }
    }

    #[test]
    fn a_state_in_use_needs_a_successor() {
        let before = Workflows::parse(SMALL, &roles(), None).unwrap();
        let without = SMALL.replace("\"b\"", "\"x\"");
        let new = Workflows::parse(&without, &roles(), None).unwrap();
        assert_eq!(
            new.follows(&before).unwrap_err().message,
            "workflow.toml: b was a state until now, and tasks can have it: name the state which they get, under [replaced]."
        );
        let named = format!("{without}[replaced]\nb = \"x\"\n");
        let new = Workflows::parse(&named, &roles(), None).unwrap();
        assert!(new.follows(&before).is_ok());
    }
}

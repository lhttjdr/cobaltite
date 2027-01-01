//! Templates of issues: `templates/*.toml` (DESIGN.md, section 5).

use crate::rows::Tx;
use crate::{Result, bad, internal};
use pm_api::{Code, Duty, Refusal};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Finish {
    /// By the push of a delivery.
    Push,
    /// When all tasks have passed.
    Direct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum At {
    Submit,
    Pass,
}

/// A file which must be there, or a program which refuses by ending with 1.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub at: At,
    pub file: Option<String>,
    pub message: Option<String>,
    #[serde(default)]
    pub run: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub key: String,
    pub label: String,
    /// None: the pass of the reviewer closes the task.
    #[serde(default)]
    pub author: Vec<String>,
    /// None: the task is done when it is submitted.
    #[serde(default)]
    pub reviewer: Vec<String>,
    /// The tasks which have to be done before it begins, when these are not all before it.
    pub after: Option<Vec<String>>,
    /// Of the issue, in %, when this task is done.
    pub progress: i64,
    #[serde(default)]
    pub skip_if_small: bool,
    /// Where a return may be sent; empty: only to the task itself.
    #[serde(default)]
    pub fault: Vec<String>,
    #[serde(default)]
    pub fault_required: bool,
    /// Whoever has a later task may return it after its pass.
    #[serde(default)]
    pub reopen: bool,
    /// From here on the work counts as written.
    #[serde(default)]
    pub written: bool,
    #[serde(default)]
    pub check: Vec<Check>,
    /// Points which the hand-over has to confirm.
    #[serde(default)]
    pub confirm: Vec<String>,
    // Of a delivery only: they look into its issues.
    /// Handed over only when every issue has passed its tasks.
    #[serde(default)]
    pub needs_issues_passed: bool,
    /// A return names issues and these tasks of them, or `join`.
    #[serde(default)]
    pub fault_in_issues: Vec<String>,
    /// Who had one of these duties in an issue of the delivery is refused, or only told.
    #[serde(default)]
    pub apart_in_issues: InIssues,
    #[serde(default)]
    pub warn_in_issues: InIssues,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct InIssues {
    pub author: Vec<String>,
    pub reviewer: Vec<String>,
}

impl InIssues {
    pub fn of(&self, duty: Duty) -> &[String] {
        match duty {
            Duty::Author => &self.author,
            Duty::Reviewer => &self.reviewer,
        }
    }
}

impl Kind {
    pub fn roles(&self, duty: Duty) -> &[String] {
        match duty {
            Duty::Author => &self.author,
            Duty::Reviewer => &self.reviewer,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Apart {
    pub duties: [String; 2],
    #[serde(default)]
    pub unless_small: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    pub name: String,
    pub label: String,
    pub finish: Finish,
    #[serde(default)]
    pub change_files: Vec<String>,
    /// Points which the push has to confirm.
    #[serde(default)]
    pub confirm: Vec<String>,
    pub task: Vec<Kind>,
    #[serde(default)]
    pub apart: Vec<Apart>,
}

impl Template {
    pub fn parse(text: &str) -> Result<Template> {
        let template: Template = toml::from_str(text)
            .map_err(|e| bad(format!("The template is not well formed: {e}")))?;
        // With the line of the field which has the wrong word; the last one, as a second task of a name is the wrong one.
        let fault = |field: &str, word: &str, what: String| {
            let quoted = format!("\"{word}\"");
            let lines = || {
                text.lines()
                    .enumerate()
                    .filter(|(_, l)| l.contains(&quoted))
            };
            let line = lines()
                .filter(|(_, l)| l.trim_start().starts_with(field))
                .last()
                .or_else(|| lines().last());
            Err(bad(format!(
                "The template {}, line {}: {what}",
                template.name,
                line.map_or(1, |(n, _)| n + 1)
            )))
        };
        let mut keys: HashSet<&str> = HashSet::new();
        for task in &template.task {
            if !keys.insert(&task.key) {
                return fault(
                    "key",
                    &task.key,
                    format!("two tasks are called {}.", task.key),
                );
            }
            if task.author.is_empty() && task.reviewer.is_empty() {
                return fault(
                    "key",
                    &task.key,
                    format!("the task {} has no author and no reviewer.", task.key),
                );
            }
            if let Some(unknown) = task.fault.iter().find(|f| !keys.contains(f.as_str())) {
                return fault(
                    "fault",
                    unknown,
                    format!(
                        "fault of {} names {unknown}, which is no task before it.",
                        task.key
                    ),
                );
            }
            let after = task.after.iter().flatten();
            if let Some(unknown) = after.clone().find(|a| !keys.contains(a.as_str())) {
                return fault(
                    "after",
                    unknown,
                    format!(
                        "after of {} names {unknown}, which is no task before it.",
                        task.key
                    ),
                );
            }
            if let Some(check) = task
                .check
                .iter()
                .find(|c| c.file.is_some() != c.run.is_empty())
            {
                let word = check
                    .file
                    .as_deref()
                    .or(check.run.first().map(String::as_str))
                    .unwrap_or(&task.key);
                return fault(
                    "",
                    word,
                    format!(
                        "a check of {} has a file or a program, one of them.",
                        task.key
                    ),
                );
            }
        }
        if let Some(unknown) = template
            .change_files
            .iter()
            .find(|c| !keys.contains(c.as_str()))
        {
            return fault(
                "change_files",
                unknown,
                format!("change_files names {unknown}, which is no task."),
            );
        }
        for duty in template.apart.iter().flat_map(|a| &a.duties) {
            let known = duty.split_once(':').is_some_and(|(key, duty)| {
                keys.contains(key) && Duty::ALL.iter().any(|d| d.name() == duty)
            });
            if !known {
                return fault(
                    "duties",
                    duty,
                    format!("{duty} is no duty: write <task>:author or <task>:reviewer."),
                );
            }
        }
        Ok(template)
    }

    pub(crate) fn load(tx: &Tx<'_>, name: &str, version: i64) -> Result<Template> {
        let row = tx
            .row("template", json!({ "name": name, "version": version }))?
            .ok_or_else(|| internal(format!("no template {name} {version}")))?;
        Template::parse(row["text"].as_str().unwrap_or_default())
    }

    /// The newest version of a template.
    pub(crate) fn newest(tx: &Tx<'_>, name: &str) -> Result<(Template, i64)> {
        let Some(row) = tx
            .query(
                "SELECT * FROM template WHERE name = ?1 ORDER BY version DESC LIMIT 1",
                &[&name],
            )?
            .pop()
        else {
            let known: Vec<_> = tx
                .query("SELECT DISTINCT name FROM template ORDER BY name", &[])?
                .iter()
                .filter_map(|r| r["name"].as_str().map(str::to_owned))
                .collect();
            return Err(Refusal::new(
                Code::NotFound,
                format!(
                    "There is no template {name}. There are: {}.",
                    known.join(", ")
                ),
            ));
        };
        Ok((
            Template::parse(row["text"].as_str().unwrap_or_default())?,
            row["version"].as_i64().unwrap_or(0),
        ))
    }

    pub fn task(&self, key: &str) -> Option<&Kind> {
        self.task.iter().find(|s| s.key == key)
    }

    /// Does the later task build on the earlier one?
    pub fn builds_on(&self, later: &str, earlier: &str) -> bool {
        let at = |key: &str| self.task.iter().position(|t| t.key == key);
        if at(earlier) >= at(later) {
            return false;
        }
        let after = self.task(later).and_then(|t| t.after.as_ref());
        after.is_none_or(|a| a.iter().any(|k| k == earlier || self.builds_on(k, earlier)))
    }
}

/// Progress of an issue in %: that of the last task which is done; 100 when the issue is.
pub(crate) fn progress(
    template: Option<&Template>,
    issue_state: &str,
    tasks: impl Iterator<Item = (String, String)>,
) -> i64 {
    if issue_state == "done" {
        return 100;
    }
    let done = tasks
        .filter(|(_, state)| state == "done")
        .filter_map(|(key, _)| Some(template?.task(&key)?.progress));
    done.max().unwrap_or(0)
}

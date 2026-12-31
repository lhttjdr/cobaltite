//! Templates of tasks: `templates/*.toml` (DESIGN.md, section 5).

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
    /// When all steps have passed.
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
pub struct Step {
    pub key: String,
    pub label: String,
    /// None: the pass of the reviewer closes the step.
    #[serde(default)]
    pub author: Vec<String>,
    /// None: the step is done when it is submitted.
    #[serde(default)]
    pub reviewer: Vec<String>,
    /// Of the task, in %, when this step is done.
    pub progress: i64,
    #[serde(default)]
    pub skip_if_small: bool,
    /// Where a return may be sent; empty: only to the step itself.
    #[serde(default)]
    pub fault: Vec<String>,
    #[serde(default)]
    pub fault_required: bool,
    /// Whoever has a later step may return it after its pass.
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
    // Of a delivery only: they look into its tasks.
    /// Handed over only when every task has passed its steps.
    #[serde(default)]
    pub needs_tasks_passed: bool,
    /// A return names tasks and these steps of them, or `join`.
    #[serde(default)]
    pub fault_in_tasks: Vec<String>,
    /// Who had one of these duties in a task of the delivery is refused, or only told.
    #[serde(default)]
    pub apart_in_tasks: InTasks,
    #[serde(default)]
    pub warn_in_tasks: InTasks,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct InTasks {
    pub author: Vec<String>,
    pub reviewer: Vec<String>,
}

impl InTasks {
    pub fn of(&self, duty: Duty) -> &[String] {
        match duty {
            Duty::Author => &self.author,
            Duty::Reviewer => &self.reviewer,
        }
    }
}

impl Step {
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
    pub step: Vec<Step>,
    #[serde(default)]
    pub apart: Vec<Apart>,
}

impl Template {
    pub fn parse(text: &str) -> Result<Template> {
        let template: Template = toml::from_str(text)
            .map_err(|e| bad(format!("The template is not well formed: {e}")))?;
        // With the line of the field which has the wrong word; the last one, as a second step of a name is the wrong one.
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
        for step in &template.step {
            if !keys.insert(&step.key) {
                return fault(
                    "key",
                    &step.key,
                    format!("two steps are called {}.", step.key),
                );
            }
            if step.author.is_empty() && step.reviewer.is_empty() {
                return fault(
                    "key",
                    &step.key,
                    format!("the step {} has no author and no reviewer.", step.key),
                );
            }
            if let Some(unknown) = step.fault.iter().find(|f| !keys.contains(f.as_str())) {
                return fault(
                    "fault",
                    unknown,
                    format!(
                        "fault of {} names {unknown}, which is no step before it.",
                        step.key
                    ),
                );
            }
            if let Some(check) = step
                .check
                .iter()
                .find(|c| c.file.is_some() != c.run.is_empty())
            {
                let word = check
                    .file
                    .as_deref()
                    .or(check.run.first().map(String::as_str))
                    .unwrap_or(&step.key);
                return fault(
                    "",
                    word,
                    format!(
                        "a check of {} has a file or a program, one of them.",
                        step.key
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
                format!("change_files names {unknown}, which is no step."),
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
                    format!("{duty} is no duty: write <step>:author or <step>:reviewer."),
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

    pub fn step(&self, key: &str) -> Option<&Step> {
        self.step.iter().find(|s| s.key == key)
    }
}

/// Progress of a task in %: that of the last step which is done; 100 when the task is.
pub(crate) fn progress(
    template: Option<&Template>,
    task_state: &str,
    steps: impl Iterator<Item = (String, String)>,
) -> i64 {
    if task_state == "done" {
        return 100;
    }
    let done = steps
        .filter(|(_, state)| state == "done")
        .filter_map(|(key, _)| Some(template?.step(&key)?.progress));
    done.max().unwrap_or(0)
}

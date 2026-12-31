//! What the user writes on the board (DESIGN.md, 4.1, 4.4, 7.1): the bodies of these requests.

use serde::{Deserialize, Serialize};

/// `POST /api/tasks/T0001-2/move`: one transition of `workflow.toml`. What else it needs, the file says.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    /// Its id: `return`.
    pub transition: String,
    /// Who begins with the task, when somebody else says so.
    pub user: Option<String>,
    /// The reason.
    pub why: Option<String>,
    /// 要点: what was done.
    pub what: Option<String>,
    /// Of a push: the commit which was pushed. Left out it is the tip of `main`.
    pub commit: Option<String>,
    /// What the type asks to be confirmed, by the ids of `Transition.confirm`: said by whoever moves it, never made up.
    #[serde(default)]
    pub confirm: Vec<String>,
    /// That of the task when it was read. Its state was changed since: refused.
    pub version: Option<i64>,
}

/// `POST /api/items/T0001/flag`: 受阻 at an issue or a task.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetFlag {
    pub why: Option<String>,
    /// For whom or what it waits: `T0941`, `#5120`, `pm`, `java-a`, or words.
    pub r#for: Option<String>,
}

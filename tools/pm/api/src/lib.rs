//! What the service is asked and what it answers (DESIGN.md, sections 4.3 and 7). Fields have the names of the tables.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Who asks: always a user; the run stands beside it as a detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    pub user: String,
    pub run: Option<String>,
}

/// Each request that changes something. There is no other way to change anything.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "verb", rename_all = "snake_case")]
pub enum Request {
    NewRole(NewRole),
    NewUser(NewUser),
    NewTask(NewTask),
    /// Fields of a task or a step.
    SetFields {
        item: String,
        set: SetFields,
    },
    /// One long text, whole.
    WriteSection {
        item: String,
        name: String,
        write: WriteSection,
    },
    /// To the end of a long text.
    AppendSection {
        item: String,
        name: String,
        append: Text,
    },
    Log {
        item: String,
        text: Text,
    },
    Comment {
        item: String,
        text: Text,
    },
    AddLink {
        item: String,
        link: Link,
    },
    RemoveLink {
        item: String,
        link: LinkKey,
    },
}

impl Request {
    /// The verb as it stands in the history.
    pub fn verb(&self) -> &'static str {
        match self {
            Request::NewRole(_) => "new_role",
            Request::NewUser(_) => "new_user",
            Request::NewTask(_) => "new_task",
            Request::SetFields { .. } => "set_fields",
            Request::WriteSection { .. } => "write_section",
            Request::AppendSection { .. } => "append_section",
            Request::Log { .. } => "log",
            Request::Comment { .. } => "comment",
            Request::AddLink { .. } => "add_link",
            Request::RemoveLink { .. } => "remove_link",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewRole {
    /// `java-engineer`
    pub name: String,
    /// `Java 工程师`
    pub label: String,
    /// Begins the ids of its users: `java`
    pub short: String,
    /// One worker only, whose id has no letter: `pm`
    #[serde(default)]
    pub single: bool,
    #[serde(default)]
    pub permission_set: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewUser {
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewTask {
    pub title: String,
    #[serde(default)]
    pub short: Option<String>,
    /// A group, a task, or the step in which it was cut.
    #[serde(default)]
    pub parent: Option<String>,
    /// The text of the section Brief.
    #[serde(default)]
    pub brief: Option<String>,
    #[serde(default)]
    pub steps: Vec<NewStep>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewStep {
    /// Its name in the template: `code`
    pub key: String,
    pub title: String,
}

/// `version` is that of the item which was read. It is refused only when one of the same fields was changed since.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SetFields {
    #[serde(default)]
    pub version: Option<i64>,
    #[serde(default)]
    pub why: Option<String>,
    #[serde(flatten)]
    pub fields: Map<String, Value>,
}

/// `version` is that of the text which was read; not needed while there is none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteSection {
    #[serde(default)]
    pub version: Option<i64>,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub kind: LinkKind,
    pub target: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkKey {
    pub kind: LinkKind,
    pub target: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    File,
    Commit,
    Branch,
    Page,
    Url,
}

impl LinkKind {
    pub fn name(self) -> &'static str {
        match self {
            LinkKind::File => "file",
            LinkKind::Commit => "commit",
            LinkKind::Branch => "branch",
            LinkKind::Page => "page",
            LinkKind::Url => "url",
        }
    }
}

/// `change` is the number of the row in the history; none when everything was already as asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    /// The item, user or role which was made or changed.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// Of a log line or a comment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    pub change: Option<i64>,
}

/// The codes of section 4.3 which this slice has, and three which every request can get.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    BadRequest,
    NotFound,
    Internal,
    NoUser,
    VersionMissing,
    VersionConflict,
}

impl Code {
    pub fn status(self) -> u16 {
        match self {
            Code::BadRequest => 400,
            Code::NoUser => 401,
            Code::NotFound => 404,
            Code::VersionMissing | Code::VersionConflict => 409,
            Code::Internal => 500,
        }
    }
}

/// The body of every refusal. The message says what is wrong and what to do.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refusal {
    pub error: Code,
    pub message: String,
    #[serde(default)]
    pub details: Vec<String>,
    /// Always null: nothing was changed.
    pub change: Option<i64>,
    /// What is there now, after a conflict of versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<Value>,
}

impl Refusal {
    pub fn new(error: Code, message: impl Into<String>) -> Refusal {
        Refusal {
            error,
            message: message.into(),
            details: Vec::new(),
            change: None,
            current: None,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.error, self.message)
    }
}

impl std::error::Error for Refusal {}

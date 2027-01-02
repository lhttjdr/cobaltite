//! The public-surface notices of `GET /api/notices` (DESIGN.md, 18.5). Written into `web/src/api/types.ts` by the
//! ts-rs test of `board.rs`.

use crate::board::Head;
use serde::{Deserialize, Serialize};

/// State of a hand-over and of its notices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum SurfaceNoticeState {
    #[default]
    Pending,
    Accepted,
    Superseded,
}

/// Who made the hand-over: an id and the name shown.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SurfaceUser {
    pub id: String,
    pub name: String,
}

/// One changed surface of a hand-over, as a task announces it in its Result.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SurfaceNotice {
    pub number: i64,
    pub task: String,
    pub issue: String,
    pub state: SurfaceNoticeState,
    pub round: i64,
    pub user: SurfaceUser,
    pub commits: Vec<String>,
    pub surface: String,
    pub files: Vec<String>,
    pub codes: Vec<String>,
    pub fronts: Vec<String>,
    pub dialects: Vec<String>,
    pub consumers: Vec<String>,
    pub text: String,
    pub submitted: i64,
    pub accepted: Option<i64>,
}

/// `GET /api/notices`: the head of the screens, the notices newest by number, and where the next page begins.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SurfaceNoticesAnswer {
    pub head: Head,
    pub notices: Vec<SurfaceNotice>,
    pub next: Option<i64>,
}

/// The question of `GET /api/notices`: `q` may be given more than once, and all terms must match.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(deny_unknown_fields, default)]
pub struct SurfaceNoticesQuestion {
    pub q: Vec<String>,
    pub task: Option<String>,
    pub issue: Option<String>,
    pub state: Option<String>,
    pub after: Option<i64>,
    pub limit: Option<i64>,
}

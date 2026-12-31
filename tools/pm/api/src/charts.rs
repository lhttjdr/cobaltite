//! What the charts of the PM read: `GET /api/burn` (燃尽图, 新增与完成, 累积流量图), from the history of the ledger (DESIGN.md, 7.8).
//!
//! Times are UTC seconds. What is not recorded is null or counted apart, never 0.

use crate::board::Head;
use serde::{Deserialize, Serialize};

macro_rules! types {
    ($($(#[$doc:meta])* $name:ident { $($(#[$of:meta])* $field:ident: $type:ty),* $(,)? })*) => {
        $($(#[$doc])*
        #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
        #[cfg_attr(test, derive(ts_rs::TS))]
        pub struct $name { $($(#[$of])* pub $field: $type),* })*
    };
}

types! {
    /// left = left of the first point + added - done - dropped, each of them since the first point.
    Sums { left: f64, added: f64, done: f64, dropped: f64 }
    /// Issues by the state which their file says; `todo` has those which are blocked, `ready` waits for the push.
    StateCounts { todo: i64, doing: i64, review: i64, ready: i64, done: i64, dropped: i64 }
    /// `hours`: of the estimate what is left by the progress.
    Counts { count: Sums, hours: Sums, states: StateCounts }
    /// `high`: the issues which had the priority high at that time.
    BurnPoint { at: i64, all: Counts, high: Counts }
    /// Open issues which are not in the hours.
    WithoutEstimate { all: i64, high: i64 }
    /// Issues and hours of a sprint which are left.
    SprintPoint { at: i64, count: i64, hours: f64 }
    SprintBurn {
        id: String,
        begin: i64,
        end: i64,
        goal: Option<String>,
        issues: i64,
        without_estimate: i64,
        /// From its begin on.
        points: Vec<SprintPoint>,
    }
    /// `GET /api/burn`: a point for each hour in which the ledger was committed, and one for now.
    Burn { head: Head, points: Vec<BurnPoint>, without_estimate: WithoutEstimate, sprint: SprintBurn }
}

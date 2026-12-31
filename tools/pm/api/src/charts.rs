//! What the charts of the PM read: `GET /api/burn` (燃尽图, 新增与完成, 累积流量图), `/api/ages` (停留过久) and
//! `/api/returns` (退回分析), from the history of the ledger and the reviews (DESIGN.md, 7.8). `cargo test -p pm-api` writes these types
//! for the screens, into `web/src/api/charts.ts`.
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

    WaitingTask {
        id: String,
        /// 设计 …
        kind: String,
        /// `doing` or `review`
        state: String,
        since: Option<i64>,
        /// Somebody is at it now.
        held: bool,
    }
    Waiting {
        id: String,
        title: String,
        high: bool,
        /// `todo`, `doing`, `review`, `ready` (waits for the push) or `blocked`.
        state: String,
        since: i64,
        begun: Option<i64>,
        /// Since the data begins: it can be longer.
        at_least: bool,
        task: Option<WaitingTask>,
        /// Why it is blocked.
        reason: Option<String>,
        waits: Vec<String>,
    }
    /// Hours from the begin of the work to the end, of the issues finished within 7 days.
    Took {
        count: i64,
        median: f64,
        /// 85 % of them took no longer.
        most: f64,
    }
    /// `GET /api/ages`: how long each open issue stands in its state. `took` null: too few are finished to say.
    Ages { head: Head, begin: i64, items: Vec<Waiting>, took: Option<Took> }

    KindVerdicts {
        id: String,
        label: String,
        /// Tasks which had a review.
        reviewed: i64,
        /// Of these, passed at the first one.
        first: i64,
        returned: i64,
    }
    DayVerdicts { day: String, reviewed: i64, first: i64, returned: i64 }
    Cause { id: String, label: String, count: i64 }
    ReturnItem {
        at: i64,
        issue: String,
        task: Option<String>,
        title: Option<String>,
        kind: String,
        /// Ids of what its words speak of.
        causes: Vec<String>,
        text: String,
    }
    /// `GET /api/returns`: verdicts of the reviews. The causes come from words in the opinions, and one opinion can speak of several.
    Returns {
        head: Head,
        begin: Option<i64>,
        kinds: Vec<KindVerdicts>,
        days: Vec<DayVerdicts>,
        causes: Vec<Cause>,
        /// Returns which none of the causes fits.
        unnamed: i64,
        /// The newest first.
        items: Vec<ReturnItem>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ts_rs::{Config, TS};

    /// As the types of the board: when the file in git is another, the test fails.
    #[test]
    fn the_types_of_the_charts() {
        let config = Config::new().with_large_int("number");
        let mut all = String::from(
            "// Written by `cargo test -p pm-api` from api/src/charts.rs: change that file, not this one.\nimport type { Head } from \"./types\";\n",
        );
        macro_rules! write {
            ($($name:ident)*) => { $(all.push_str(&format!("\n{}export {}\n", $name::docs().unwrap_or_default(), $name::decl(&config)));)* };
        }
        write!(Sums StateCounts Counts BurnPoint WithoutEstimate SprintPoint SprintBurn Burn);
        write!(WaitingTask Waiting Took Ages KindVerdicts DayVerdicts Cause ReturnItem Returns);
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/src/api/charts.ts");
        let before = std::fs::read_to_string(path).unwrap_or_default();
        if before != all {
            std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
            std::fs::write(path, &all).unwrap();
            panic!("{path} was written anew: commit it");
        }
    }
}

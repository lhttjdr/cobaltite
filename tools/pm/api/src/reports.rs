//! What the pages 测试机, 成本 and 时间线 read: `GET /api/pool`, `/api/cost` and `/api/time` (DESIGN.md, 9.5, 9.9, 9.10).
//!
//! Times are UTC seconds, days those of the clock of this machine. What is not recorded is null, never 0. `cargo test -p pm-api`
//! writes these types for the screens, into `web/src/api/more.ts`.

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

/// What a stretch of time was spent on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum What {
    #[default]
    Work,
    Review,
}

types! {
    /// To what a run or an agent belongs.
    Of {
        /// An issue or a delivery, else a name which it gave itself. Empty: nothing was named.
        id: String,
        /// The same, when there is a page of it.
        issue: Option<String>,
        title: Option<String>,
    }
    /// A run on a test machine. Its command is not told: it can hold anything.
    Run {
        #[serde(flatten)]
        of: Of,
        request: String,
        /// Its kind, by the command: 提交前检查, 测试 …
        what: String,
        machine: Option<String>,
        asked: i64,
        began: Option<i64>,
        ended: Option<i64>,
        exit_code: Option<i64>,
        /// Its script is gone and reported no end.
        lost: bool,
    }
    Machine {
        id: String,
        cores: i64,
        state: String,
        since: i64,
        /// When it ends itself.
        until: i64,
        answers: bool,
        /// In percent. Null when it did not answer, as are the other measures.
        processor: Option<f64>,
        load: Option<f64>,
        /// The load which fills it.
        most: i64,
        places: i64,
        memory_free_gb: Option<f64>,
        disk_percent: Option<f64>,
        /// The delivery for which it is held. `drain`: it gets no more runs.
        held: Option<String>,
        runs: Vec<Run>,
        /// Time and load of the last two hours.
        history: Vec<(i64, f64)>,
    }
    /// What has to be seen to, by its kind.
    Trouble { number: i64, kind: String, of: String, since: i64 }
    /// What ran on a machine today, also on one which ended.
    MachineDay { machine: String, runs: i64, hours: f64 }
    /// `GET /api/pool`
    Pool {
        head: Head,
        /// When the reporter sent the last measures.
        reported: Option<i64>,
        /// Where `history` begins.
        from: i64,
        /// USD of today.
        spent: Option<f64>,
        limit: f64,
        /// So many machines at once.
        most: i64,
        /// So long a machine lives.
        hours: f64,
        machines: Vec<Machine>,
        queue: Vec<Run>,
        problems: Vec<Trouble>,
        /// The last ones of the `ended` runs of an hour, the newest first.
        recent: Vec<Run>,
        ended: i64,
        today: Vec<MachineDay>,
    }

    CostDay { day: String, usd: Option<f64>, output: Option<i64> }
    /// Machines and agents of an issue. The money of the day is laid on the runs by their minutes: a share, no bill.
    CostItem {
        #[serde(flatten)]
        of: Of,
        hours: Option<f64>,
        usd: Option<f64>,
        output: Option<i64>,
        cache_read: Option<i64>,
        tool_uses: Option<i64>,
    }
    CostRole { id: String, label: Option<String>, agents: i64, output: i64, cache_read: i64, tool_uses: i64 }
    /// `GET /api/cost?day=2027-01-01`: of a day with a record; of another one, or without: today. Tokens are counts, never a price.
    Cost {
        head: Head,
        day: String,
        today: bool,
        /// All days with a record.
        days: Vec<CostDay>,
        limit: f64,
        /// USD of the machines.
        usd: Option<f64>,
        hours: Option<f64>,
        agents: i64,
        input: i64,
        output: i64,
        cache_read: i64,
        cache_write: i64,
        tool_uses: i64,
        /// Counts which the transcripts do not show, and which the sums lack.
        unknown: i64,
        /// The sessions of the PM are in the sums, as the item and the role `pm`. Else nothing is recorded of them on this day. Those
        /// which were not begun as the PM are the item and the role `session`.
        pm: bool,
        items: Vec<CostItem>,
        roles: Vec<CostRole>,
    }

    Bar {
        what: What,
        from: i64,
        /// Null: it goes on.
        to: Option<i64>,
    }
    PastTask {
        id: String,
        kind: String,
        state: String,
        bars: Vec<Bar>,
        returns: Vec<i64>,
        passed: Option<i64>,
    }
    /// What is recorded of an open issue which was begun.
    Past {
        id: String,
        title: String,
        state: String,
        blocked: bool,
        /// Something of it goes on.
        at_work: bool,
        begin: i64,
        last: i64,
        /// All is done but the push.
        over: bool,
        tasks: Vec<PastTask>,
    }
    /// Hours from the time of the forecast on.
    Coming {
        id: String,
        title: String,
        state: String,
        hours: f64,
        begin: f64,
        end: f64,
        /// 0: on the critical path.
        slack: f64,
        waits: Vec<String>,
    }
    /// The shortest time, when nobody waits for machines or people.
    Forecast { at: i64, items: Vec<Coming> }
    /// `GET /api/time`
    Times { head: Head, issues: Vec<Past>, forecast: Option<Forecast> }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ts_rs::{Config, TS};

    /// As the types of the board: when the file in git is another, the test fails.
    #[test]
    fn the_types_of_the_reports() {
        let config = Config::new().with_large_int("number");
        let mut all = String::from(
            "// Written by `cargo test -p pm-api` from api/src/reports.rs: change that file, not this one.\nimport type { Head } from \"./types\";\n",
        );
        macro_rules! write {
            ($($name:ident)*) => { $(all.push_str(&format!("\n{}export {}\n", $name::docs().unwrap_or_default(), $name::decl(&config)));)* };
        }
        write!(Of Run Machine Trouble MachineDay Pool CostDay CostItem CostRole Cost What Bar PastTask Past Coming Forecast Times);
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/src/api/more.ts");
        let before = std::fs::read_to_string(path).unwrap_or_default();
        if before != all {
            std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
            std::fs::write(path, &all).unwrap();
            panic!("{path} was written anew: commit it");
        }
    }
}

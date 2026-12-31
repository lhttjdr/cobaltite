//! The tasks which START starts, one after the other: see
//! `cobaltite_description::cics::exec::Tasks` for which comes next.

use cobaltite_ir::BlockId;

use cobaltite_description::cics::exec::{Maps, Spools, Webs};

use super::{Level, Tasks};
use crate::{Machine, Result1};

impl Machine<'_> {
    /// The task has ended. Starts the next one which START started, if there is
    /// one: gives where it starts.
    pub(crate) fn next_task(&mut self) -> Result1<Option<BlockId>> {
        if self.cics.eib.is_none() {
            return Ok(None);
        }
        self.ends_web()?;
        self.no_open_report("the end of the task")?;
        self.cspg_after_task()?;
        // What is copied for the next task is only its bytes.
        if self.cics.state.starts.is_pending() {
            for (name, range) in self.cics.state.areas.kept() {
                self.check_known_at(&range, &name)?;
            }
        }
        let Some(s) = self.next_started() else { return Ok(None) };
        let program = s.program;
        // All that the task had is gone.
        self.unwind(0);
        self.cics.levels.clear();
        self.cics.task_storage.clear();
        self.cics.copies.clear();
        self.given = None;
        self.is_back = false;
        let channel = self.begins_started(s);
        self.give_up_memory(self.cics.base);
        self.loaded = self.programs.iter().map(|_| None).collect();
        self.there_by = vec![None; self.programs.len()];
        self.externals.clear();
        self.needs_eib(program)?;
        self.current = self.enters(program, None, 0)?;
        let level = Level {
            depth: 0, start: self.memory.len(), command: None, commarea: None, invoked_by: String::new(), loaded: Vec::new(), there_by: Vec::new(), externals: Vec::new(), length: 0, channel,
        };
        self.cics.levels.push(level);
        self.tell_addresses()?;
        Ok(Some(self.programs[program].entry))
    }
}

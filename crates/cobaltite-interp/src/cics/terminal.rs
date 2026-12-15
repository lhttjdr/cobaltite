//! The fields of maps, what starts other tasks, and ASSIGN.

use std::ops::Range;

use cobaltite_ir::{Area, Cics, CicsValue, Datum};
use cobaltite_runtime::{display_as, Kind};

use super::{has, quoted, wrong, Containers, Done, Executes, Store, Times};
use crate::{Machine, Result1};

impl Machine<'_> {
    /// The fields of a map which have something in them, as `NAME = 'A'`. Those
    /// with LOW-VALUES are not sent.
    pub(super) fn fields(&self, area: Area, record: &str, range: Range<usize>) -> Result1<Vec<String>> {
        let start = self.area_of(area)?.0;
        // As the program has it which it belongs to.
        let (up, own) = match area {
            Area::Outer(up) => (up, Area::Own),
            Area::OuterParameter(up, n) => (up, Area::Parameter(n)),
            other => (0, other),
        };
        let mut all: Vec<(usize, bool, String, &Datum)> = Vec::new();
        for d in self.programs[self.outer(up)].data.iter().filter(|d| d.area == own && !d.is_group && d.name != "FILLER") {
            let mut places = vec![(start + d.address, String::new())];
            for &(stride, max) in &d.tables {
                let mut next = Vec::new();
                for (a, subscripts) in &places {
                    let comma = if subscripts.is_empty() { "" } else { ", " };
                    next.extend((0..max as usize).map(|i| (a + i * stride, format!("{subscripts}{comma}{}", i + 1))));
                }
                places = next;
            }
            for (a, subscripts) in places.into_iter().filter(|p| p.0 >= range.start && p.0 + d.size <= range.end) {
                let name = if subscripts.is_empty() { d.name.clone() } else { format!("{}({subscripts})", d.name) };
                all.push((a, d.groups.last().is_none_or(|g| g != record), name, d));
            }
        }
        // Where several are at the same place, that of the record itself.
        all.sort_by_key(|x| (x.0, x.1));
        let (mut lines, mut end) = (Vec::new(), 0);
        for (a, _, name, d) in all {
            let bytes = &self.memory[a..a + d.size];
            if a < end || bytes.iter().all(|b| *b == 0) {
                continue;
            }
            end = a + d.size;
            let shown = match &*d.kind {
                Kind::Number(_) => match display_as(cobaltite_ir::style(self.rules()), &d.kind, bytes) {
                    Ok(t) => String::from_utf8_lossy(&t).into_owned(),
                    Err(_) => quoted(bytes),
                },
                _ => quoted(bytes),
            };
            lines.push(format!("{name} = {shown}"));
        }
        Ok(lines)
    }

    /// Whether any of the programs uses a field of the EIB.
    pub(super) fn is_eib_used(&self, field: &str) -> bool {
        self.programs.iter().any(|p| p.cics.as_ref().is_some_and(|a| a.uses.contains(&field)))
    }

    // -- other tasks ---------------------------------------------------------

    /// The task comes after this one, if its program is one of those which are
    /// executed.
    pub(super) fn starts(&mut self, c: &Cics) -> Done<()> {
        let seconds = self.seconds(c, if has(c, "TIME") { "TIME" } else { "INTERVAL" })?;
        match self.name_in(c, "REQID")? {
            Some(name) => self.eib_text("EIBREQID", name.as_bytes()),
            None if self.is_eib_used("EIBREQID") => {
                return wrong(format!("not supported: EIBREQID after START without REQID, as CICS makes it up: {}", c.text));
            }
            None => {}
        }
        // The task gets a copy of its containers as they are now.
        let channel = self.channel_for(c, "CHANNEL", false)?;
        let lines = self.told_containers(channel);
        self.tells(c, &lines)?;
        self.schedule(c, seconds, channel)
    }

    pub(super) fn assigns(&mut self, c: &Cics) -> Done<()> {
        let level = self.cics.levels.len().checked_sub(1);
        for (name, value) in &c.options {
            let CicsValue::Target(p) = value else { continue };
            let known = match (name.as_str(), level) {
                ("ABCODE", _) => Some((self.cics.abend.clone(), 4)),
                ("PROGRAM", Some(l)) => Some((self.program_of(l), 8)),
                ("INVOKINGPROG", Some(l)) => Some((self.cics.levels[l].invoked_by.clone(), 8)),
                ("RETURNPROG", Some(l)) => Some((l.checked_sub(1).map_or(String::new(), |l| self.program_of(l)), 8)),
                ("STARTCODE", _) if self.is_started() => self.start_code(c)?.map(|code| (code.to_string(), 2)),
                ("CHANNEL", _) => Some((self.current_channel().map_or(String::new(), |id| self.channel_name(id).to_string()), 16)),
                _ => None,
            };
            if let Some((text, size)) = known {
                self.puts_text_at(name, p, text.as_bytes(), size)?;
                continue;
            }
            let described = self.described.as_ref().and_then(|d| d.description.cics.as_ref()).and_then(|c| c.assigns.get(name));
            let Some(value) = described.cloned() else {
                return wrong(format!("the description of the input needs {name} in `cics.assign`: {}", c.text));
            };
            let (range, kind) = (self.range(p)?, p.kind.clone());
            self.give(&p.name, &kind, range, &value)?;
        }
        Ok(())
    }
}

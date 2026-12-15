//! The terminal, what starts other tasks, and ASSIGN.

use std::ops::Range;

use cobaltite_ir::{Area, Cics, CicsCommand, CicsValue, Datum, ANY_KEY};
use cobaltite_runtime::{display_as, Decimal, Kind};

use super::{has, option, quoted, raised, time, wrong, Done};
use crate::description::{Entered, Input, ItemName, Value};
use crate::{Machine, Problem, Result1};

impl Machine<'_> {
    pub(super) fn sends(&mut self, c: &Cics) -> Done<()> {
        self.needs_terminal(c)?;
        let lines = match option(c, "FROM") {
            Some(CicsValue::Area(a)) if c.command == CicsCommand::SendMap => {
                self.fields(a.place.area, &a.place.name, self.range(&a.place)?)?
            }
            _ => Vec::new(),
        };
        Ok(self.tells(c, &lines)?)
    }

    /// The fields of a map which have something in them, as `NAME = 'A'`. Those
    /// with LOW-VALUES are not sent.
    fn fields(&self, area: Area, record: &str, range: Range<usize>) -> Result1<Vec<String>> {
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
    fn is_eib_used(&self, field: &str) -> bool {
        self.programs.iter().any(|p| p.cics.as_ref().is_some_and(|a| a.uses.contains(&field)))
    }

    /// The next one of what comes from the terminal.
    fn input(&mut self, c: &Cics) -> Result1<Input> {
        let Some(d) = &mut self.described else { return wrong("there is no description of the input") };
        let Some(all) = d.description.cics.as_ref().and_then(|c| c.inputs.as_ref()) else {
            return wrong(format!("there is no `cics.input` in the description of the input: {}", c.text));
        };
        let Some(input) = all.get(d.inputs).cloned() else {
            return wrong(format!("the description of the input has {} inputs, but this needs another one: {}", all.len(), c.text));
        };
        d.inputs += 1;
        Ok(input)
    }

    pub(super) fn receives(&mut self, c: &Cics) -> Done<()> {
        self.needs_terminal(c)?;
        let input = self.input(c)?;
        let (key, byte) = input.key;
        self.eib_text("EIBAID", &[byte]);
        match input.cursor {
            Some(n) => self.eib_number("EIBCPOSN", n as i128),
            None if self.is_eib_used("EIBCPOSN") => {
                return wrong(format!("the program uses EIBCPOSN, so the input in line {} of its description needs `cursor`", input.line));
            }
            None => {}
        }
        // The data is there for the label as well.
        let keys = &self.handling().now.keys;
        let is_any = key == "CLEAR" || key.starts_with("PA") || key.starts_with("PF");
        let label = keys.get(key).or_else(|| keys.get(ANY_KEY).filter(|_| is_any)).copied().flatten();
        self.cics.key = label;
        let line = input.line;
        if c.command == CicsCommand::ReceiveMap {
            return match input.what {
                Entered::Nothing => raised("MAPFAIL", 0),
                Entered::Text(_) => wrong(format!("the input in line {line} of the description of the input has no `values` for a map: {}", c.text)),
                Entered::Fields(map, values) => {
                    let wanted = self.name_in(c, "MAP")?.unwrap_or_default();
                    if map.is_some_and(|m| !m.eq_ignore_ascii_case(&wanted)) {
                        return wrong(format!("the input in line {line} of the description of the input is for another map: {}", c.text));
                    }
                    if values.is_empty() { raised("MAPFAIL", 0) } else { Ok(self.puts_fields(c, &values)?) }
                }
            };
        }
        let data = match input.what {
            Entered::Nothing => Vec::new(),
            Entered::Text(t) => t,
            Entered::Fields(..) => {
                return wrong(format!("the input in line {line} of the description of the input is for a map: {}", c.text));
            }
        };
        match self.puts(c, &data, &["MAXLENGTH", "MAXFLENGTH", "LENGTH", "FLENGTH"])? {
            true if has(c, "NOTRUNCATE") => wrong(format!("not supported: NOTRUNCATE with more than there is room for: {}", c.text)),
            true => raised("LENGERR", 0),
            false => Ok(()),
        }
    }

    /// Puts the fields of a map into its record, and their lengths before them,
    /// as BMS does. All others have LOW-VALUES.
    fn puts_fields(&mut self, c: &Cics, values: &[(ItemName, Value)]) -> Result1<()> {
        let record = self.area_in(c, "INTO")?.expect("it was added");
        self.memory[record.clone()].fill(0);
        for (name, value) in values {
            let (_, d, range) = self.named(name)?;
            if range.start < record.start || range.end > record.end {
                return wrong(format!("in the description of the input, {} is not in the record of the map: {}", name.text, c.text));
            }
            let kind = d.kind.clone();
            let length = if let Value::Text(t) = value { t.len() } else { range.len() };
            self.give(&name.text, &kind, range, value)?;
            // NAMEL is the length of NAMEI.
            let Some(field) = name.name.strip_suffix('I') else { continue };
            let of_length = ItemName { name: format!("{field}L"), ..name.clone() };
            if values.iter().any(|(n, _)| n.name == of_length.name && n.subscripts == name.subscripts) {
                continue;
            }
            let Ok((_, d, range)) = self.named(&of_length) else { continue };
            let kind = d.kind.clone();
            if let (Kind::Number(n), true) = (&*kind, record.start <= range.start && range.end <= record.end) {
                n.put(&mut self.memory[range], Decimal::new(length as i128, 0), false, false);
            }
        }
        Ok(())
    }

    // -- other tasks ---------------------------------------------------------

    /// In a task which START started, what it gave. Else what the description of
    /// the input has.
    pub(super) fn retrieves(&mut self, c: &Cics) -> Done<()> {
        let r = match self.retrieve_started(c)? {
            Some(r) => r,
            None => {
                let Some(d) = &mut self.described else { return wrong("there is no description of the input") };
                let Some(all) = d.description.cics.as_ref().and_then(|c| c.retrieves.as_ref()) else {
                    return wrong(format!("there is no `cics.retrieve` in the description of the input, it can be []: {}", c.text));
                };
                let Some(r) = all.get(d.retrieves).cloned() else { return raised("ENDDATA", 0) };
                d.retrieves += 1;
                r
            }
        };
        let texts = [("RTRANSID", &r.transaction, 4), ("RTERMID", &r.terminal, 4), ("QUEUE", &r.queue, 8)];
        if texts.iter().any(|(name, text, _)| has(c, name) && text.is_none()) || (has(c, "INTO") && r.data.is_none()) {
            return raised("ENVDEFERR", 0);
        }
        for (name, text, size) in texts {
            self.puts_text(c, name, text.as_deref().unwrap_or_default().as_bytes(), size)?;
        }
        match r.data.filter(|_| has(c, "INTO")) {
            Some(data) if self.puts(c, &data, &["LENGTH"])? => raised("LENGERR", 0),
            _ => Ok(()),
        }
    }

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

    /// The seconds of HOURS, MINUTES and SECONDS, or of an option which has them
    /// as hhmmss.
    pub(super) fn seconds(&self, c: &Cics, packed: &str) -> Done<u64> {
        if let Some(n) = self.count(c, packed)? {
            return time::checked(n / 10000, n / 100 % 100, n % 100, false);
        }
        let one = |name| Ok::<_, Problem>(self.count(c, name)?.unwrap_or(0));
        let is_alone = ["HOURS", "MINUTES", "SECONDS"].iter().filter(|n| has(c, n)).count() == 1;
        time::checked(one("HOURS")?, one("MINUTES")?, one("SECONDS")?, is_alone)
    }
}

//! EXEC DLI, after "EXEC DLI commands" in IMS Application Programming APIs.

use std::ops::Range;

use cobaltite_ir::{BlockId, Dli, DliCommand, DliValue, DIB_FIELDS};

use super::store::{Level, Ordering2, Status, Test};
use super::{kind_of, quoted, segment_data, wrong, Function, BLANK};
use crate::description::cics::exec::Store;
use crate::description::dli::PcbKind;
use crate::{Machine, Problem, Result1};

/// Those which a program gets in DIBSTAT. The others end it.
const RETURNED: &[Status] = &[*b"  ", *b"BA", *b"BC", *b"FH", *b"FW", *b"GA", *b"GB", *b"GD", *b"GE", *b"GG", *b"GK", *b"II", *b"LB", *b"NI", *b"TG"];

fn option<'c>(c: &'c Dli, name: &str) -> Option<&'c DliValue> {
    c.options.iter().find(|o| o.0 == name).map(|o| &o.1)
}

fn operator(text: &str) -> Ordering2 {
    match text {
        "EQ" => Ordering2::Equal,
        "NE" => Ordering2::NotEqual,
        "GT" => Ordering2::Greater,
        "GE" => Ordering2::GreaterOrEqual,
        "LT" => Ordering2::Less,
        _ => Ordering2::LessOrEqual,
    }
}

impl<'a> Machine<'a> {
    pub(crate) fn dli(&mut self, c: &'a Dli, then: BlockId) -> Result1<Option<BlockId>> {
        if self.dli.ims.is_none() {
            return wrong("EXEC DLI needs `ims` in the description of the input, which tells what IMS has");
        }
        let status = self.dli_command(c)?;
        self.dib_text(c, "DIBSTAT", &status)?;
        let is_returned = RETURNED.contains(&status)
            || c.command == DliCommand::Query && matches!(&status, b"NA" | b"NU" | b"TH")
            || c.command == DliCommand::Schedule && option(c, "NODHABEND").is_some();
        if is_returned {
            return Ok(Some(then));
        }
        let shown = String::from_utf8_lossy(&status).to_string();
        if self.dli.is_cics {
            wrong(format!("the task ends with a DHxx abend, which no HANDLE ABEND gets here as its code is not known: the status {shown} after EXEC DLI {}", c.text))
        } else {
            wrong(format!("the program ends with the abend U1041: the status {shown} after EXEC DLI {}", c.text))
        }
    }

    fn dli_command(&mut self, c: &'a Dli) -> Result1<Status> {
        use DliCommand::*;
        let ims = self.dli.ims.clone().expect("there is one");
        let has_io = ims.pcbs.first().is_some_and(|p| matches!(p.kind, PcbKind::Io));
        match c.command {
            Schedule => {
                if !self.dli.is_cics {
                    return wrong("EXEC DLI SCHD is only for CICS: IMS schedules the PSB of a batch program");
                }
                if self.dli.scheduled {
                    return Ok(*b"TC");
                }
                let Some(psb) = &ims.psb else { return wrong("EXEC DLI SCHD needs `ims.psb` in the description of the input") };
                if self.dli_text(c, "PSB", 8)?.trim_end() != psb {
                    return Ok(*b"TA");
                }
                self.dli.scheduled = true;
                self.dli.sysserve = option(c, "SYSSERVE").is_some();
                self.dli.nodhabend = option(c, "NODHABEND").is_some();
                return Ok(BLANK);
            }
            Terminate => {
                if !self.dli.is_cics {
                    return wrong("EXEC DLI TERM is only for CICS");
                }
                if !self.dli.scheduled {
                    return Ok(*b"TG");
                }
                // It is a sync point of CICS.
                self.cics_commits();
                self.dli_commit()?;
                self.dli.scheduled = false;
                return Ok(BLANK);
            }
            _ if !self.dli.scheduled => return Ok(*b"TH"),
            Checkpoint | SymbolicCheckpoint | Restart | RollBack | Roll if self.dli.is_cics => {
                return wrong(format!("EXEC DLI {} is not for CICS", c.command.name()));
            }
            Checkpoint | SymbolicCheckpoint | Restart | RollBack | Roll | Log | Dequeue if !has_io || self.dli.is_cics && !self.dli.sysserve => {
                return Ok(*b"AD");
            }
            Load => return wrong("not supported: loading a database, with EXEC DLI LOAD"),
            _ => {}
        }
        Ok(match c.command {
            Accept => {
                let group = self.dli_text(c, "STATUSGROUP", 1)?;
                if !matches!(group.as_str(), "A" | "B") {
                    return wrong("STATUSGROUP of EXEC DLI ACCEPT is 'A' or 'B'");
                }
                BLANK
            }
            Checkpoint | SymbolicCheckpoint => {
                if c.command == SymbolicCheckpoint && !self.dli.restarted {
                    return wrong("EXEC DLI SYMCHKP needs XRST before it");
                }
                let id = self.dli_bytes(c, "ID", 8)?;
                self.dli_commit()?;
                writeln!(self.out, "DL/I {} {}", c.command.name(), quoted(&id))?;
                BLANK
            }
            Restart => {
                if let Some(DliValue::Area(a)) = option(c, "ID") {
                    let r = self.argument_range(a)?;
                    if self.memory[r.start..r.end.min(r.start + 14)].iter().any(|&b| b != b' ') {
                        return wrong("not supported: XRST which restarts the program from a checkpoint");
                    }
                }
                self.dli.restarted = true;
                self.dib_text(c, "DIBSEGM", b"")?;
                BLANK
            }
            RollBack => {
                self.dli.roll_back();
                writeln!(self.out, "DL/I ROLB")?;
                BLANK
            }
            Roll => return wrong("the program ends with the abend U0778, as it did ROLL"),
            Log => {
                let length = self.dli_count(c, "LENGTH")?;
                let Some(DliValue::Area(a)) = option(c, "FROM") else { unreachable!("it has FROM") };
                let r = self.argument_range(a)?;
                let length = length.unwrap_or(a.place.size);
                if length > r.len() {
                    return wrong(format!("LENGTH of EXEC DLI LOG is {length}, but FROM has {} bytes", r.len()));
                }
                writeln!(self.out, "DL/I LOG {}", quoted(&self.memory[r.start..r.start + length]))?;
                BLANK
            }
            Dequeue => match self.dli_text(c, "LOCKCLASS", 1)?.as_bytes() {
                [b'B'..=b'J'] => BLANK,
                _ => *b"GL",
            },
            Refresh => BLANK,
            Query => {
                let p = self.dli_pcb(c)?;
                let d = &ims.databases[self.dli.database(p).0];
                self.dib_text(c, "DIBDBDNM", d.name.as_bytes())?;
                self.dib_text(c, "DIBDBORG", d.organization.as_bytes())?;
                BLANK
            }
            Retrieve => {
                let p = self.dli_pcb(c)?;
                let (_, _, key) = self.dli.feedback(p);
                self.key_feedback(c, &key)?;
                self.dib_number(c, "DIBKFBL", key.len())?;
                BLANK
            }
            _ => self.dli_database(c)?,
        })
    }

    /// The commands for a database.
    fn dli_database(&mut self, c: &'a Dli) -> Result1<Status> {
        use DliCommand::*;
        let p = self.dli_pcb(c)?;
        let ims = self.dli.ims.clone().expect("there is one");
        let d = &ims.databases[self.dli.database(p).0];
        let mut names = Vec::new();
        for s in &c.segments {
            names.push(self.dli_value_text(&s.name, 8)?.trim_end().to_uppercase());
        }
        let words = self.dli_words(c.command.name(), p, &names);
        if let Some(status) = self.dli_forced(&words) {
            self.set_status(p, status);
            return Ok(status);
        }
        let mut levels = Vec::new();
        for (s, name) in c.segments.iter().zip(&names) {
            let Some(kind) = kind_of(d, name) else { return self.dli_status(p, *b"AC") };
            let segment = &d.segments[kind];
            let mut tests = Vec::new();
            for all in &s.conditions {
                let mut and = Vec::new();
                for condition in all {
                    let Some(field) = segment.field(&condition.field) else { return self.dli_status(p, *b"AK") };
                    let length = match &condition.length {
                        Some(e) => self.dli_number(e)?,
                        None => field.length,
                    };
                    let value = self.characters(&condition.value, length)?;
                    let is_key = segment.key.as_ref().is_some_and(|k| k.name == field.name);
                    and.push(Test { start: field.start, operator: operator(condition.operator), value, is_key });
                }
                tests.push(and);
            }
            let lock = match &s.lock {
                Some(v) => match self.dli_value_text(v, 1)?.as_bytes() {
                    [c @ b'A'..=b'J'] => Some(*c),
                    _ => return self.dli_status(p, *b"GL"),
                },
                None => None,
            };
            let concatenated = match &s.keys {
                Some((a, length)) => {
                    let r = self.argument_range(a)?;
                    let length = match length {
                        Some(e) => self.dli_number(e)?,
                        None => a.place.size,
                    };
                    Some(self.memory[r.start..r.start + length.min(r.len())].to_vec())
                }
                None => None,
            };
            levels.push(Level {
                kind,
                tests,
                first: s.is_first,
                last: s.is_last,
                current: s.is_current,
                lock,
                sets_parent: s.sets_parent,
                concatenated,
                ..Level::default()
            });
        }
        let status = match c.command {
            GetUnique | GetNext | GetNextInParent => {
                let count = levels.len();
                // INTO of a parent moves it as well.
                for (l, s) in levels.iter_mut().zip(&c.segments).take(count.saturating_sub(1)) {
                    l.moved = s.area.is_some();
                }
                let function = match c.command {
                    GetUnique => Function::GetUnique,
                    GetNext => Function::GetNext,
                    _ => Function::GetNextInParent,
                };
                let into = c.segments.last().map_or(option(c, "INTO").is_some(), |s| s.area.is_some());
                if !into {
                    return wrong(format!("EXEC DLI {} needs INTO for the segment it gets", c.text));
                }
                let (status, got) = self.dli.get(p, function, levels, true)?;
                if let Some(got) = got {
                    let target = *got.path.last().expect("it found one");
                    match c.segments.is_empty() {
                        true => {
                            let Some(DliValue::Area(a)) = option(c, "INTO") else { unreachable!("it has INTO") };
                            let data = self.dli.data(p, target).to_vec();
                            let r = self.argument_range(a)?;
                            self.dli_into(c, r, None, &data)?;
                        }
                        false => {
                            for s in &c.segments {
                                let Some(a) = &s.area else { continue };
                                let name = self.dli_value_text(&s.name, 8)?;
                                let kind = kind_of(d, &name).expect("it was found");
                                let n = got.path[d.segments[kind].level - 1];
                                let data = self.dli.data(p, n).to_vec();
                                let length = match &s.length {
                                    Some(e) => Some(self.dli_number(e)?),
                                    None => None,
                                };
                                let r = self.argument_range(a)?;
                                self.dli_into(c, r, length, &data)?;
                            }
                        }
                    }
                }
                status
            }
            Insert => {
                let first = c.segments.iter().position(|s| s.area.is_some()).expect("the last one has FROM");
                let mut data = Vec::new();
                for (s, l) in c.segments[first..].iter().zip(&levels[first..]) {
                    data.push(self.dli_from(c, s, d, l.kind)?);
                }
                self.dli.insert(p, levels, data)?
            }
            Replace => {
                let mut all = Vec::new();
                for (s, l) in c.segments.iter().zip(&levels) {
                    if s.area.is_some() {
                        all.push((l.kind, self.dli_from(c, s, d, l.kind)?));
                    }
                }
                self.dli.replace(p, all)?
            }
            _ => self.dli.delete(p, levels.first().map(|l| l.kind))?,
        };
        if matches!(c.command, GetUnique | GetNext | GetNextInParent | Insert) {
            self.set_feedback(p);
            let (level, name, key) = self.dli.feedback(p);
            self.dib_text(c, "DIBSEGM", name.as_bytes())?;
            self.dib_text(c, "DIBSEGLV", format!("{level:02}").as_bytes())?;
            self.dib_number(c, "DIBKFBL", key.len())?;
            if option(c, "KEYFEEDBACK").is_some() {
                self.key_feedback(c, &key)?;
            }
        }
        self.dli_status(p, status)
    }

    fn dli_status(&mut self, p: usize, status: Status) -> Result1<Status> {
        self.set_status(p, status);
        Ok(status)
    }

    /// The PCB of USING PCB, or the only DB PCB.
    fn dli_pcb(&self, c: &Dli) -> Result1<usize> {
        let ims = self.dli.ims();
        // In CICS the I/O PCB is only there with SYSSERVE.
        let hides_io = self.dli.is_cics && !self.dli.sysserve;
        let all: Vec<usize> = (0..ims.pcbs.len()).filter(|&i| !(hides_io && matches!(ims.pcbs[i].kind, PcbKind::Io))).collect();
        let is_db = |i: &usize| matches!(ims.pcbs[*i].kind, PcbKind::Database { .. });
        let p = match &c.pcb {
            Some(e) => {
                let n = self.dli_number(e)?;
                match all.get(n.wrapping_sub(1)) {
                    Some(&p) if n > 0 => p,
                    _ => return wrong(format!("PCB({n}) of EXEC DLI {} is not one of the {} PCBs of the PSB", c.command.name(), all.len())),
                }
            }
            None => match all.iter().filter(|i| is_db(i)).collect::<Vec<_>>()[..] {
                [&p] => p,
                _ => return wrong(format!("EXEC DLI {} needs USING PCB, as the PSB does not have only one DB PCB", c.command.name())),
            },
        };
        if !is_db(&p) {
            return wrong(format!("the PCB of EXEC DLI {} is not a DB PCB", c.command.name()));
        }
        Ok(p)
    }

    // -- the values of options -----------------------------------------------

    fn dli_value_text(&self, v: &DliValue, length: usize) -> Result1<String> {
        match v {
            DliValue::Text(operand) => {
                let mut bytes = self.characters(operand, length)?;
                bytes.truncate(length);
                Ok(String::from_utf8_lossy(&bytes).trim_end().to_string())
            }
            _ => Ok(String::new()),
        }
    }

    fn dli_text(&self, c: &Dli, name: &str, length: usize) -> Result1<String> {
        option(c, name).map_or(Ok(String::new()), |v| self.dli_value_text(v, length))
    }

    /// The first bytes of an area, or of a text.
    fn dli_bytes(&self, c: &Dli, name: &str, length: usize) -> Result1<Vec<u8>> {
        match option(c, name) {
            Some(DliValue::Area(a)) => {
                let r = self.argument_range(a)?;
                Ok(self.memory[r.start..r.end.min(r.start + length)].to_vec())
            }
            Some(v) => Ok(self.dli_value_text(v, length)?.into_bytes()),
            None => Ok(Vec::new()),
        }
    }

    fn dli_number(&self, e: &cobaltite_ir::Expression) -> Result1<usize> {
        match self.evaluate(e)?.to_integer().and_then(|n| usize::try_from(n).ok()) {
            Some(n) => Ok(n),
            None => wrong("a length or a number of a PCB in EXEC DLI is not a whole number from 0 on"),
        }
    }

    fn dli_count(&self, c: &Dli, name: &str) -> Result1<Option<usize>> {
        match option(c, name) {
            Some(DliValue::Number(e)) => self.dli_number(e).map(Some),
            _ => Ok(None),
        }
    }

    /// Puts a segment into INTO, which has SEGLENGTH bytes if that is there.
    fn dli_into(&mut self, c: &Dli, area: Range<usize>, length: Option<usize>, data: &[u8]) -> Result1<()> {
        let room = length.unwrap_or(area.len());
        if room > area.len() {
            return wrong(format!("SEGLENGTH of EXEC DLI {} is {room}, but INTO has only {} bytes", c.command.name(), area.len()));
        }
        if data.len() > room {
            return wrong(format!("the segment which EXEC DLI {} gets has {} bytes, but there are only {room} for it", c.text, data.len()));
        }
        self.memory[area.start..area.start + data.len()].copy_from_slice(data);
        Ok(())
    }

    /// The data of a segment in FROM.
    fn dli_from(&self, c: &Dli, s: &cobaltite_ir::DliSegment, d: &crate::description::dli::Database, kind: usize) -> Result1<Vec<u8>> {
        let a = s.area.as_ref().expect("it has FROM");
        let r = self.argument_range(a)?;
        let room = match &s.length {
            Some(e) => self.dli_number(e)?.min(r.len()),
            None => r.len(),
        };
        match segment_data(d, kind, &self.memory[r.start..r.start + room]) {
            Some(data) => Ok(data),
            None => Err(Problem::Text(format!("FROM of {} in EXEC DLI {} is shorter than the segment", d.segments[kind].name, c.command.name()))),
        }
    }

    /// KEYFEEDBACK, with FEEDBACKLEN bytes if that is there.
    fn key_feedback(&mut self, c: &Dli, key: &[u8]) -> Result1<()> {
        let Some(DliValue::Area(a)) = option(c, "KEYFEEDBACK") else { return Ok(()) };
        let r = self.argument_range(a)?;
        let room = self.dli_count(c, "FEEDBACKLEN")?.unwrap_or(a.place.size).min(r.len());
        if key.len() > room {
            return wrong(format!("the concatenated key after EXEC DLI {} has {} bytes, but KEYFEEDBACK has {room}", c.command.name(), key.len()));
        }
        self.memory[r.start..r.start + key.len()].copy_from_slice(key);
        Ok(())
    }

    // -- the DL/I interface block --------------------------------------------

    fn dib_field(&self, c: &Dli, name: &str) -> Result1<Range<usize>> {
        let dib = self.range(&c.block)?;
        let &(_, start, size) = DIB_FIELDS.iter().find(|f| f.0 == name).expect("it is in the DIB");
        Ok(dib.start + start..dib.start + start + size)
    }

    fn dib_text(&mut self, c: &Dli, name: &str, text: &[u8]) -> Result1<()> {
        let r = self.dib_field(c, name)?;
        let field = &mut self.memory[r];
        field.fill(b' ');
        let n = text.len().min(field.len());
        field[..n].copy_from_slice(&text[..n]);
        Ok(())
    }

    fn dib_number(&mut self, c: &Dli, name: &str, n: usize) -> Result1<()> {
        let r = self.dib_field(c, name)?;
        self.memory[r].copy_from_slice(&(n as u16).to_be_bytes());
        Ok(())
    }
}

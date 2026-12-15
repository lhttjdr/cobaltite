//! CALL 'CBLTDLI' and CALL 'AIBTDLI', after "DL/I calls reference" in IMS Application
//! Programming APIs.

use std::ops::Range;

use cobaltite_ir::Argument;
use cobaltite_runtime::{Kind, Repr};

use super::store::{Level, Ordering2, Status, Test};
use super::{chain, kind_of, quoted, segment_data, wrong, Function, BLANK};
use crate::description::dli::PcbKind;
use crate::{Machine, Result1};

/// The functions of DL/I which are not here.
const OTHERS: &[&str] = &[
    "APSB", "AUTH", "DPSB", "FLD", "GMSG", "GSCD", "ICAL", "ICMD", "INIT", "INQY", "POS", "RCMD", "ROLS", "SETO", "SETS", "SETU", "SNAP", "STAT",
    "CMD", "GCMD",
];

/// What the AIB has, by the start of each field.
const AIB_NAME: Range<usize> = 20..28;
const AIB_AREA_LENGTH: Range<usize> = 44..48;
const AIB_USED: Range<usize> = 48..52;
const AIB_RETURN: Range<usize> = 64..68;
const AIB_REASON: Range<usize> = 68..72;
const AIB_ADDRESS: Range<usize> = 76..80;

fn operator(text: &[u8]) -> Option<Ordering2> {
    Some(match text {
        b"= " | b" =" | b"EQ" => Ordering2::Equal,
        b">=" | b"=>" | b"GE" => Ordering2::GreaterOrEqual,
        b"<=" | b"=<" | b"LE" => Ordering2::LessOrEqual,
        b"> " | b" >" | b"GT" => Ordering2::Greater,
        b"< " | b" <" | b"LT" => Ordering2::Less,
        b"NE" => Ordering2::NotEqual,
        _ => return None,
    })
}

impl Machine<'_> {
    /// Does a call of DL/I, if the description has `ims` and does not tell what the
    /// program does itself. Gives whether it was one.
    pub(crate) fn call_dli(&mut self, name: &str, arguments: &[Argument]) -> Result1<bool> {
        let is_aib = match name.to_uppercase().as_str() {
            "CBLTDLI" => false,
            "AIBTDLI" => true,
            _ => return Ok(false),
        };
        let Some(d) = &self.described else { return Ok(false) };
        if d.description.ims.is_none() || d.description.calls.iter().any(|c| c.program.eq_ignore_ascii_case(name)) {
            return Ok(false);
        }
        if self.dli.is_cics {
            return wrong(format!("not supported: CALL '{name}' in CICS, which schedules the PSB with the call PCB and gives the PCBs in the UIB"));
        }
        let mut arguments = arguments;
        // A count of the rest can come first, as a binary fullword.
        if let Some(first) = arguments.first() {
            if matches!(&*first.place.kind, Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_) | Repr::Packed)) {
                let count = self.number(&first.place)?.to_integer();
                arguments = &arguments[1..];
                if count != Some(arguments.len() as i128) {
                    return wrong(format!("the count of CALL '{name}' is not that of the arguments after it, {}", arguments.len()));
                }
            }
        }
        if arguments.len() < 2 {
            return wrong(format!("CALL '{name}' needs a function and a PCB"));
        }
        let function = self.memory[self.argument_range(&arguments[0])?].get(..4).map(<[u8]>::to_vec);
        let Some(function) = function else { return wrong(format!("the function of CALL '{name}' needs 4 characters")) };
        let function = String::from_utf8_lossy(&function).trim_end().to_string();
        let block = self.argument_range(&arguments[1])?;
        let p = if is_aib {
            if block.len() < 128 || &self.memory[block.start..block.start + 8] != b"DFSAIB  " {
                return wrong("the AIB of CALL 'AIBTDLI' needs 128 bytes at least, and DFSAIB in AIBID");
            }
            let wanted = String::from_utf8_lossy(&self.memory[block.start + AIB_NAME.start..block.start + AIB_NAME.end]).trim_end().to_string();
            let ims = self.dli.ims();
            let found = ims.pcbs.iter().position(|pcb| match pcb.kind {
                PcbKind::Io => wanted == "IOPCB",
                _ => pcb.name.as_deref() == Some(&wanted),
            });
            match found {
                Some(p) => p,
                None => {
                    self.memory[block.start + AIB_RETURN.start..block.start + AIB_RETURN.end].copy_from_slice(&0x104u32.to_be_bytes());
                    self.memory[block.start + AIB_REASON.start..block.start + AIB_REASON.end].copy_from_slice(&0x208u32.to_be_bytes());
                    return Ok(true);
                }
            }
        } else {
            match self.dli.pcbs.iter().position(|s| s.start == block.start) {
                Some(p) => p,
                None => return wrong(format!("the second argument of CALL '{name}' {function} is not a PCB which IMS gave the program")),
            }
        };
        let area = match arguments.get(2) {
            Some(a) => Some(self.argument_range(a)?),
            None => None,
        };
        // How much of the I/O area can be used.
        let room = match (&area, is_aib) {
            (Some(a), true) => {
                let length = u32::from_be_bytes(self.memory[block.start + AIB_AREA_LENGTH.start..block.start + AIB_AREA_LENGTH.end].try_into().expect("4 bytes"));
                Some(a.start..a.start + (length as usize).min(a.len()))
            }
            (a, _) => a.clone(),
        };
        let (status, used) = self.dli_call(&function, p, room, &arguments[2.min(arguments.len())..])?;
        if is_aib {
            let at = |r: Range<usize>| block.start + r.start..block.start + r.end;
            // The address of the PCB, which the program can look at.
            let address = self.address_at(self.dli.pcbs[p].start, "the PCB")?;
            let Ok(address) = u32::try_from(address) else { return wrong("the address of the PCB does not fit into AIBRSA1") };
            self.memory[at(AIB_ADDRESS)].copy_from_slice(&address.to_be_bytes());
            if let Some(n) = used {
                self.memory[at(AIB_USED)].copy_from_slice(&(n as u32).to_be_bytes());
            }
            if matches!(&status, b"  " | b"GA" | b"GK") {
                self.memory[at(AIB_RETURN)].copy_from_slice(&0u32.to_be_bytes());
                self.memory[at(AIB_REASON)].copy_from_slice(&0u32.to_be_bytes());
            } else {
                self.memory[at(AIB_RETURN)].copy_from_slice(&0x900u32.to_be_bytes());
            }
        }
        Ok(true)
    }

    /// Does a function with a PCB. Gives the status, and how much of the I/O area it filled.
    fn dli_call(&mut self, function: &str, p: usize, area: Option<Range<usize>>, rest: &[Argument]) -> Result1<(Status, Option<usize>)> {
        let ims = self.dli.ims.clone().expect("there is one");
        let kind = ims.pcbs[p].kind.clone();
        let names: Vec<String> = match kind {
            PcbKind::Database { .. } => {
                let mut out = Vec::new();
                for a in rest.iter().skip(1) {
                    let r = self.argument_range(a)?;
                    out.push(String::from_utf8_lossy(&self.memory[r.start..r.end.min(r.start + 8)]).trim_end().to_string());
                }
                out
            }
            _ => Vec::new(),
        };
        let words = self.dli_words(function, p, &names);
        if let Some(status) = self.dli_forced(&words) {
            self.set_status(p, status);
            return Ok((status, None));
        }
        if OTHERS.contains(&function) {
            return wrong(format!("not supported: the call {function} of DL/I"));
        }
        let needs_area = |area: &Option<Range<usize>>| area.clone().ok_or_else(|| crate::Problem::Text(format!("{function} needs an I/O area")));
        let mut used = None;
        let status = match (&kind, function) {
            (PcbKind::Database { .. }, "GU" | "GHU" | "GN" | "GHN" | "GNP" | "GHNP") => {
                let area = needs_area(&area)?;
                let get = match function.trim_start_matches("GH").trim_start_matches('G') {
                    "U" => Function::GetUnique,
                    "N" => Function::GetNext,
                    _ => Function::GetNextInParent,
                };
                let levels = match self.ssas(p, &rest[1..])? {
                    Ok(l) => l,
                    Err(s) => return self.call_ends(p, s, None),
                };
                let (status, got) = self.dli.get(p, get, levels, function.starts_with("GH"))?;
                if let Some(got) = got {
                    let data: Vec<u8> = got.moved.iter().flat_map(|&n| self.dli.data(p, n).to_vec()).collect();
                    self.into_area(function, area, &data)?;
                    used = Some(data.len());
                }
                self.set_feedback(p);
                status
            }
            (PcbKind::Database { database, .. }, "ISRT") => {
                let area = needs_area(&area)?;
                let levels = match self.ssas(p, &rest[1..])? {
                    Ok(l) => l,
                    Err(s) => return self.call_ends(p, s, None),
                };
                if levels.is_empty() {
                    return self.call_ends(p, *b"AJ", None);
                }
                let first = levels.iter().position(|l| l.moved).unwrap_or(levels.len() - 1);
                let d = &ims.databases[*database];
                let mut data = Vec::new();
                let mut at = area.start;
                for l in &levels[first..] {
                    match segment_data(d, l.kind, &self.memory[at..area.end]) {
                        Some(bytes) => {
                            at += bytes.len();
                            data.push(bytes);
                        }
                        None => return self.call_ends(p, *b"V1", None),
                    }
                }
                let status = self.dli.insert(p, levels, data)?;
                self.set_feedback(p);
                status
            }
            (PcbKind::Database { .. }, "DLET") => {
                let levels = match self.ssas(p, &rest[1..])? {
                    Ok(l) => l,
                    Err(s) => return self.call_ends(p, s, None),
                };
                if levels.len() > 1 || levels.iter().any(|l| !l.tests.is_empty() || l.concatenated.is_some()) {
                    return self.call_ends(p, *b"AJ", None);
                }
                self.dli.delete(p, levels.first().map(|l| l.kind))?
            }
            (PcbKind::Database { database, .. }, "REPL") => {
                let area = needs_area(&area)?;
                let levels = match self.ssas(p, &rest[1..])? {
                    Ok(l) => l,
                    Err(s) => return self.call_ends(p, s, None),
                };
                if levels.iter().any(|l| !l.tests.is_empty() || l.concatenated.is_some()) {
                    return self.call_ends(p, *b"AJ", None);
                }
                let d = &ims.databases[*database];
                let mut all = Vec::new();
                let mut at = area.start;
                for k in self.dli.held(p) {
                    let Some(bytes) = segment_data(d, k, &self.memory[at..area.end]) else { return self.call_ends(p, *b"V1", None) };
                    at += bytes.len();
                    if !levels.iter().any(|l| l.kind == k && l.kept) {
                        all.push((k, bytes));
                    }
                }
                self.dli.replace(p, all)?
            }
            (PcbKind::Database { .. }, _) => *b"AD",
            (PcbKind::Io, "GU" | "GN") => match self.get_message(p, function == "GN")? {
                Ok(text) => {
                    self.into_area(function, needs_area(&area)?, &text)?;
                    used = Some(text.len());
                    BLANK
                }
                Err(s) => s,
            },
            (PcbKind::Io | PcbKind::Alternate { .. }, "ISRT" | "PURG") => {
                if function == "PURG" {
                    self.purge_message(p)?;
                }
                match area {
                    None if function == "PURG" => BLANK,
                    None => return wrong("ISRT needs an I/O area"),
                    Some(area) => {
                        let text = self.message_text(function, area)?;
                        let module = match rest.get(1) {
                            Some(a) => {
                                let r = self.argument_range(a)?;
                                Some(String::from_utf8_lossy(&self.memory[r.start..r.end.min(r.start + 8)]).trim_end().to_string())
                            }
                            None => None,
                        };
                        self.insert_message(p, text, module)?
                    }
                }
            }
            (PcbKind::Alternate { .. }, "CHNG") => {
                let area = needs_area(&area)?;
                let destination = self.memory[area.start..area.end.min(area.start + 8)].to_vec();
                self.change(p, &destination)
            }
            (PcbKind::Io, "CHKP") if rest.len() <= 1 => {
                let area = needs_area(&area)?;
                if ims.messages.is_some() {
                    self.dli_commit()?;
                    match self.get_message(p, false)? {
                        Ok(text) => {
                            self.into_area(function, area, &text)?;
                            used = Some(text.len());
                            BLANK
                        }
                        Err(s) => s,
                    }
                } else {
                    let id = self.memory[area.start..area.end.min(area.start + 8)].to_vec();
                    self.dli_commit()?;
                    writeln!(self.out, "DL/I CHKP {}", quoted(&id))?;
                    BLANK
                }
            }
            (PcbKind::Io, "CHKP") => {
                if !self.dli.restarted {
                    return wrong("a symbolic CHKP needs XRST before it");
                }
                let Some(a) = rest.get(1) else { return wrong("a symbolic CHKP needs the I/O area after its length") };
                let r = self.argument_range(a)?;
                let id = self.memory[r.start..r.end.min(r.start + 8)].to_vec();
                self.dli_commit()?;
                writeln!(self.out, "DL/I CHKP {}", quoted(&id))?;
                BLANK
            }
            (PcbKind::Io, "SYNC") => {
                self.dli_commit()?;
                writeln!(self.out, "DL/I SYNC")?;
                BLANK
            }
            (PcbKind::Io, "ROLB") => {
                self.dli.roll_back();
                writeln!(self.out, "DL/I ROLB")?;
                match (area, self.dli.message) {
                    (None, _) => BLANK,
                    (Some(_), None) => *b"QE",
                    (Some(area), Some((m, _))) => {
                        let text = super::framed(&ims.messages.as_ref().expect("there was one")[m].segments[0]);
                        self.dli.message = Some((m, 1));
                        self.into_area(function, area, &text)?;
                        used = Some(text.len());
                        BLANK
                    }
                }
            }
            (PcbKind::Io, "ROLL") => return wrong("the program ends with the abend U0778, as it did ROLL"),
            (PcbKind::Io, "LOG") => {
                let area = needs_area(&area)?;
                let text = self.message_text(function, area.clone())?;
                match text.split_first() {
                    Some((&code, text)) if code >= 0xA0 => {
                        writeln!(self.out, "DL/I LOG X'{code:02X}' {}", quoted(text))?;
                        BLANK
                    }
                    _ => *b"GL",
                }
            }
            (PcbKind::Io, "XRST") => {
                let Some(a) = rest.get(1) else { return wrong("XRST needs the I/O area after its length") };
                let r = self.argument_range(a)?;
                let id = &self.memory[r.start..r.end.min(r.start + 14)];
                if id.iter().any(|&b| b != b' ') {
                    return wrong("not supported: XRST which restarts the program from a checkpoint");
                }
                self.dli.restarted = true;
                BLANK
            }
            (PcbKind::Io, "DEQ") => {
                let area = needs_area(&area)?;
                match self.memory.get(area.start) {
                    Some(b'B'..=b'J') => BLANK,
                    _ => *b"GL",
                }
            }
            // Not for this PCB, or not a function.
            _ => *b"AD",
        };
        self.call_ends(p, status, used)
    }

    fn call_ends(&mut self, p: usize, status: Status, used: Option<usize>) -> Result1<(Status, Option<usize>)> {
        self.set_status(p, status);
        Ok((status, used))
    }

    /// Puts data into the I/O area.
    fn into_area(&mut self, function: &str, area: Range<usize>, data: &[u8]) -> Result1<()> {
        if data.len() > area.len() {
            return wrong(format!("the I/O area of {function} has {} bytes, but what it gets has {}", area.len(), data.len()));
        }
        self.memory[area.start..area.start + data.len()].copy_from_slice(data);
        Ok(())
    }

    /// The text of a segment of a message: after LL and ZZ.
    fn message_text(&self, function: &str, area: Range<usize>) -> Result1<Vec<u8>> {
        let bytes = &self.memory[area];
        let length = match bytes {
            [a, b, ..] => u16::from_be_bytes([*a, *b]) as usize,
            _ => 0,
        };
        if length < 4 || length > bytes.len() {
            return wrong(format!("the I/O area of {function} does not start with its length LL, from 4 to {}", bytes.len()));
        }
        Ok(bytes[4..length].to_vec())
    }

    /// The segment search arguments.
    fn ssas(&self, p: usize, all: &[Argument]) -> Result1<Result<Vec<Level>, Status>> {
        let ims = self.dli.ims.clone().expect("there is one");
        let d = &ims.databases[self.dli.database(p).0];
        let mut out = Vec::new();
        for a in all {
            let bytes = self.bytes_of_argument(a)?;
            let Some(kind) = bytes.get(..8).and_then(|n| kind_of(d, &String::from_utf8_lossy(n))) else { return Ok(Err(*b"AC")) };
            let mut level = Level { kind, ..Level::default() };
            let mut i = 8;
            let mut keys = false;
            if bytes.get(i) == Some(&b'*') {
                i += 1;
                loop {
                    match bytes.get(i) {
                        Some(b' ' | b'(') | None => break,
                        Some(b'D') => level.moved = true,
                        Some(b'F') => level.first = true,
                        Some(b'L') => level.last = true,
                        Some(b'N') => level.kept = true,
                        Some(b'P') => level.sets_parent = true,
                        Some(b'U') => level.here = true,
                        Some(b'V') => level.current = true,
                        Some(b'C') => keys = true,
                        Some(b'-') => {}
                        Some(b'Q') => {
                            i += 1;
                            match bytes.get(i) {
                                Some(&c @ b'A'..=b'J') => level.lock = Some(c),
                                _ => return Ok(Err(*b"GL")),
                            }
                        }
                        Some(_) => return Ok(Err(*b"AJ")),
                    }
                    i += 1;
                }
            }
            match bytes.get(i) {
                Some(b' ') | None if !keys => {}
                Some(b'(') if keys => {
                    let length: usize = chain(d, kind).iter().filter_map(|&k| d.segments[k].key.as_ref()).map(|k| k.length).sum();
                    match bytes.get(i + 1..i + 1 + length) {
                        Some(key) if bytes.get(i + 1 + length) == Some(&b')') => level.concatenated = Some(key.to_vec()),
                        _ => return Ok(Err(*b"AJ")),
                    }
                }
                Some(b'(') => {
                    i += 1;
                    let segment = &d.segments[kind];
                    let mut tests = vec![Vec::new()];
                    loop {
                        let Some(name) = bytes.get(i..i + 8) else { return Ok(Err(*b"AJ")) };
                        let Some(field) = segment.field(&String::from_utf8_lossy(name)) else { return Ok(Err(*b"AK")) };
                        let Some(operator) = bytes.get(i + 8..i + 10).and_then(operator) else { return Ok(Err(*b"AJ")) };
                        let Some(value) = bytes.get(i + 10..i + 10 + field.length) else { return Ok(Err(*b"AJ")) };
                        let is_key = segment.key.as_ref().is_some_and(|k| k.name == field.name);
                        tests.last_mut().expect("there is one").push(Test { start: field.start, operator, value: value.to_vec(), is_key });
                        i += 10 + field.length;
                        match bytes.get(i) {
                            Some(b')') => break,
                            Some(b'*' | b'&') => {}
                            Some(b'+' | b'|') => tests.push(Vec::new()),
                            Some(b'#') => return wrong("not supported: the independent AND # in a segment search argument"),
                            _ => return Ok(Err(*b"AJ")),
                        }
                        i += 1;
                    }
                    level.tests = tests;
                }
                _ => return Ok(Err(*b"AJ")),
            }
            out.push(level);
        }
        Ok(Ok(out))
    }

    fn bytes_of_argument(&self, a: &Argument) -> Result1<Vec<u8>> {
        Ok(self.memory[self.argument_range(a)?].to_vec())
    }
}

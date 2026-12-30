//! CALL 'CBLTDLI' and CALL 'AIBTDLI', after "DL/I calls reference" in IMS Application
//! Programming APIs.

use std::ops::Range;

use cobaltite_runtime::{statements, Kind};

use super::store::{Level, Ordering2, Status, Test};
use super::{chain, framed, kind_of, name_text, quoted, wrong, Done, Executes, Function, Pcbs, Session, Units, BLANK};
use crate::dli::{Database, PcbKind};
use crate::executing::Problem;
use crate::Description;

/// The functions of DL/I which are here, in [`Called::dli_call`].
const FUNCTIONS: &[&str] = &[
    "GU", "GHU", "GN", "GHN", "GNP", "GHNP", "ISRT", "DLET", "REPL", "PURG", "CHNG", "CHKP", "SYNC", "ROLB", "ROLL", "LOG", "XRST", "DEQ",
];

/// The functions of DL/I which are not here.
const OTHERS: &[&str] = &[
    "APSB", "AUTH", "DPSB", "FLD", "GMSG", "GSCD", "ICAL", "ICMD", "INIT", "INQY", "POS", "RCMD", "ROLS", "SETO", "SETS", "SETU", "SNAP", "STAT",
    "CMD", "GCMD",
];

/// What the AIB has, by the start of each field.
const AIB_ID: Range<usize> = 0..8;
const AIB_LENGTH: Range<usize> = 8..12;
const AIB_NAME: Range<usize> = 20..28;
const AIB_AREA_LENGTH: Range<usize> = 44..48;
const AIB_USED: Range<usize> = 48..52;
const AIB_RETURN: Range<usize> = 64..68;
const AIB_REASON: Range<usize> = 68..72;
const AIB_ADDRESS: Range<usize> = 76..80;

/// The spellings of each operator.
const OPERATORS: &[([&str; 3], Ordering2)] = &[
    (["= ", " =", "EQ"], Ordering2::Equal),
    ([">=", "=>", "GE"], Ordering2::GreaterOrEqual),
    (["<=", "=<", "LE"], Ordering2::LessOrEqual),
    (["> ", " >", "GT"], Ordering2::Greater),
    (["< ", " <", "LT"], Ordering2::Less),
    (["NE", "NE", "NE"], Ordering2::NotEqual),
];

fn operator(text: &[u8]) -> Option<Ordering2> {
    OPERATORS.iter().find(|(all, _)| all.iter().any(|o| o.as_bytes() == text)).map(|&(_, o)| o)
}

/// Whether a CALL of this program is one of DL/I, and of which: `Some(true)` for 'AIBTDLI'.
pub fn is_dli_call(name: &str) -> Option<bool> {
    match name.to_uppercase().as_str() {
        "CBLTDLI" => Some(false),
        "AIBTDLI" => Some(true),
        _ => None,
    }
}

/// Whether such a CALL is executed here: the description has `ims`, and does not tell itself what the program does.
pub fn is_executed(name: &str, description: &Description) -> bool {
    is_dli_call(name).is_some() && description.ims.is_some() && !description.calls.iter().any(|c| c.program.eq_ignore_ascii_case(name))
}

/// Whether a CALL of this name, which no program of the run has, asks itself for the bytes of its arguments which it uses
/// (design/dli.md, "Which call it holds for"). Else they are looked at whole, as for each program which is not there.
pub fn asks_itself(name: &str, description: &Description, session: &Session) -> bool {
    is_executed(name, description) && !session.is_cics
}

/// An argument of a CALL: where it is, up to the end of its record, and the name of its item.
#[derive(Clone, Debug)]
pub struct Given {
    pub range: Range<usize>,
    pub name: String,
}

impl Given {
    /// Its bytes from `from` on, `count` of them, or as many as it has.
    fn part(&self, from: usize, count: usize) -> Range<usize> {
        let at = |n: usize| (self.range.start + n).min(self.range.end);
        at(from)..at(from + count)
    }

    /// Whether it has `count` bytes from `from` on.
    fn has(&self, from: usize, count: usize) -> bool {
        from + count <= self.range.len()
    }
}

/// CALL 'CBLTDLI' and 'AIBTDLI'. Each byte which a call reads is asked for by [`Executes::argument_bytes`], before the first effect
/// (design/dli.md, "The bytes which a CALL uses").
pub trait Calls: Executes {
    /// Does a call of DL/I, `name`, which [`is_dli_call`] tells, with its arguments. If the first one is a binary number, it is
    /// the count of the rest, which is not in `arguments`, but in `count`: the range of the item alone, and its kind.
    fn call_dli(&mut self, name: &str, count: Option<(Given, &Kind)>, arguments: &[Given]) -> Done<()> {
        let is_aib = is_dli_call(name) == Some(true);
        if self.dli().is_cics {
            return wrong(format!("not supported: CALL '{name}' in CICS, which schedules the PSB with the call PCB and gives the PCBs in the UIB"));
        }
        if let Some((count, kind)) = count {
            let bytes = self.argument_bytes(count.range, &count.name)?;
            if statements::integer_of(kind, &bytes, &count.name).map_err(Problem::Text)? != arguments.len() as i128 {
                return wrong(format!("the count of CALL '{name}' is not that of the arguments after it, {}", arguments.len()));
            }
        }
        if arguments.len() < 2 {
            return wrong(format!("CALL '{name}' needs a function and a PCB"));
        }
        if !arguments[0].has(0, 4) {
            return wrong(format!("the function of CALL '{name}' needs 4 characters"));
        }
        let functions: Vec<&str> = FUNCTIONS.iter().chain(OTHERS).copied().collect();
        let function = name_text(&self.name_of(&arguments[0], 0, 4, &functions, <str>::eq)?);
        let aib = &arguments[1];
        let block = aib.range.clone();
        let at = |r: Range<usize>| block.start + r.start..block.start + r.end;
        let p = if is_aib {
            if block.len() < 128 || self.argument_bytes(at(AIB_ID), &aib.name)? != b"DFSAIB  " {
                return wrong("the AIB of CALL 'AIBTDLI' needs 128 bytes at least, and DFSAIB in AIBID");
            }
            // It has to be there, but its value is not judged.
            self.argument_bytes(at(AIB_LENGTH), &aib.name)?;
            let wanted = name_text(&self.argument_bytes(at(AIB_NAME), &aib.name)?);
            let ims = self.dli().ims();
            let found = ims.pcbs.iter().position(|pcb| match pcb.kind {
                PcbKind::Io => wanted == "IOPCB",
                _ => pcb.name.as_deref() == Some(&wanted),
            });
            match found {
                Some(p) => p,
                None => {
                    self.bytes_mut(at(AIB_RETURN)).copy_from_slice(&0x104u32.to_be_bytes());
                    self.bytes_mut(at(AIB_REASON)).copy_from_slice(&0x208u32.to_be_bytes());
                    return Ok(());
                }
            }
        } else {
            match self.dli().pcbs.iter().position(|s| s.start == block.start) {
                Some(p) => p,
                None => return wrong(format!("the second argument of CALL '{name}' {function} is not a PCB which IMS gave the program")),
            }
        };
        let area = arguments.get(2).cloned();
        // How much of the I/O area can be used. XRST does not use AIBOALEN, and SYNC and ROLL have no I/O area.
        let is_known = functions.contains(&function.as_str());
        let room = match area {
            Some(mut a) if is_aib && is_known && !matches!(function.as_str(), "XRST" | "SYNC" | "ROLL") => {
                let length = self.argument_bytes(at(AIB_AREA_LENGTH), &aib.name)?;
                let length = u32::from_be_bytes(length.try_into().expect("4 bytes")) as usize;
                a.range = a.part(0, length);
                Some(a)
            }
            a => a,
        };
        // The address of the PCB for AIBRSA1, which the program can look at.
        let address = match is_aib {
            true => match u32::try_from(self.address_of(self.dli().pcbs[p].start)?) {
                Ok(address) => Some(address),
                Err(_) => return wrong("the address of the PCB does not fit into AIBRSA1"),
            },
            false => None,
        };
        let (status, used) = self.dli_call(&function, p, room, &arguments[2.min(arguments.len())..])?;
        if let Some(address) = address {
            self.bytes_mut(at(AIB_ADDRESS)).copy_from_slice(&address.to_be_bytes());
            if let Some(n) = used {
                self.bytes_mut(at(AIB_USED)).copy_from_slice(&(n as u32).to_be_bytes());
            }
            if matches!(&status, b"  " | b"GA" | b"GK") {
                self.bytes_mut(at(AIB_RETURN)).copy_from_slice(&0u32.to_be_bytes());
                self.bytes_mut(at(AIB_REASON)).copy_from_slice(&0u32.to_be_bytes());
            } else {
                self.bytes_mut(at(AIB_RETURN)).copy_from_slice(&0x900u32.to_be_bytes());
            }
        }
        Ok(())
    }
}

impl<E: Executes + ?Sized> Calls for E {}

trait Called: Executes {
    /// Does a function with a PCB. Gives the status, and how much of the I/O area it filled.
    fn dli_call(&mut self, function: &str, p: usize, area: Option<Given>, rest: &[Given]) -> Done<(Status, Option<usize>)> {
        let ims = self.dli().ims.clone().expect("there is one");
        let kind = ims.pcbs[p].kind.clone();
        // An entry of `[[ims.status]]` can name the segments, whatever they are.
        if !ims.status.is_empty() {
            let mut names = Vec::new();
            if matches!(kind, PcbKind::Database { .. }) {
                for r in rest.iter().skip(1) {
                    names.push(name_text(&self.argument_bytes(r.part(0, 8), &r.name)?));
                }
            }
            let words = self.dli_words(function, p, &names);
            if let Some(status) = self.dli_forced(&words) {
                self.set_status(p, status);
                return Ok((status, None));
            }
        }
        if OTHERS.contains(&function) {
            return wrong(format!("not supported: the call {function} of DL/I"));
        }
        if matches!(kind, PcbKind::Database { .. }) && !matches!(function, "REPL" | "DLET") {
            self.dli_mut().release(p);
            if matches!(function, "GU" | "GHU" | "GN" | "GHN") {
                self.dli_mut().loses_parent(p);
            }
        }
        let needs_area = |area: &Option<Given>| area.clone().ok_or_else(|| Problem::Text(format!("{function} needs an I/O area")));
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
                let (status, got) = self.dli_mut().get(p, get, levels, function.starts_with("GH"))?;
                if let Some(got) = got {
                    let data: Vec<u8> = got.moved.iter().flat_map(|&n| self.dli().data(p, n).to_vec()).collect();
                    self.into_area(function, area.range, &data)?;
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
                    // "The ISRT call requires an SSA" (GC26-8739-05, p. 1020).
                    return self.call_ends(p, *b"AH", None);
                }
                let first = levels.iter().position(|l| l.moved).unwrap_or(levels.len() - 1);
                let d = &ims.databases[*database];
                let mut data = Vec::new();
                let mut segments = Segments { area, at: 0, is_settled: false };
                for l in &levels[first..] {
                    match self.next_segment(d, l.kind, false, &mut segments)? {
                        Some(bytes) => data.push(bytes),
                        None => return self.call_ends(p, *b"V1", None),
                    }
                }
                let status = self.dli_mut().insert(p, levels, data)?;
                self.set_feedback(p);
                status
            }
            (PcbKind::Database { .. }, "DLET") => {
                // The argument has to be there, whatever AIBOALEN leaves of it. Nothing of it is read.
                if rest.first().is_none_or(|a| a.range.is_empty()) {
                    return wrong("DLET needs an I/O area");
                }
                let levels = match self.ssas(p, &rest[1..])? {
                    Ok(l) => l,
                    Err(s) => return self.call_ends(p, s, None),
                };
                if levels.len() > 1 || levels.iter().any(|l| !l.tests.is_empty() || l.concatenated.is_some()) {
                    return self.call_ends(p, *b"AJ", None);
                }
                self.dli_mut().delete(p, levels.first().map(|l| l.kind))?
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
                let mut segments = Segments { area, at: 0, is_settled: false };
                for k in self.dli().held(p) {
                    let is_kept = levels.iter().any(|l| l.kind == k && l.kept);
                    let Some(bytes) = self.next_segment(d, k, is_kept, &mut segments)? else { return self.call_ends(p, *b"V1", None) };
                    if !is_kept {
                        all.push((k, bytes));
                    }
                }
                self.dli_mut().replace(p, all)?
            }
            (PcbKind::Database { .. }, _) => *b"AD",
            (PcbKind::Io, "GU" | "GN") => {
                let is_next = function == "GN";
                // Only a message segment needs an area, and it is asked for before a message is taken or a unit of work ends.
                let area = match self.dli().has_text(is_next) {
                    true => Some(needs_area(&area)?),
                    false => None,
                };
                match (self.get_message(p, is_next)?, area) {
                    (Ok(text), Some(area)) => {
                        self.into_area(function, area.range, &text)?;
                        used = Some(text.len());
                        BLANK
                    }
                    (Ok(_), None) => unreachable!("has_text tells of a message"),
                    (Err(s), _) => s,
                }
            }
            (PcbKind::Io | PcbKind::Alternate { .. }, "ISRT" | "PURG") => {
                let message = match area {
                    None if function == "PURG" => None,
                    None => return wrong("ISRT needs an I/O area"),
                    Some(area) => {
                        let text = self.message_text(function, &area)?;
                        let module = match rest.get(1) {
                            Some(r) => Some(name_text(&self.argument_bytes(r.part(0, 8), &r.name)?)),
                            None => None,
                        };
                        Some((text, module))
                    }
                };
                // All is read before the finished message goes out.
                if function == "PURG" {
                    self.purge_message(p)?;
                }
                match message {
                    None => BLANK,
                    Some((text, module)) => self.insert_message(p, text, module)?,
                }
            }
            (PcbKind::Alternate { .. }, "CHNG") => {
                let area = needs_area(&area)?;
                let destination = self.argument_bytes(area.part(0, 8), &area.name)?;
                // Names of IMS are ASCII; what CHNG does with other bytes, which no destination of the
                // description can be, is not looked up here.
                if !destination.trim_ascii_end().is_ascii() {
                    return wrong(format!("not supported: CHNG to the destination {}, whose bytes are not ASCII, which the names of IMS are", name_text(&destination)));
                }
                self.change(p, &destination)
            }
            (PcbKind::Io, "CHKP") if rest.len() <= 1 => {
                let area = needs_area(&area)?;
                let id = self.argument_bytes(area.part(0, 8), &area.name)?;
                if ims.messages.is_some() {
                    self.dli_commit()?;
                    match self.get_message(p, false)? {
                        Ok(text) => {
                            self.into_area(function, area.range, &text)?;
                            used = Some(text.len());
                            BLANK
                        }
                        Err(s) => s,
                    }
                } else {
                    self.dli_commit()?;
                    writeln!(self.out(), "DL/I CHKP {}", quoted(&id))?;
                    BLANK
                }
            }
            (PcbKind::Io, "CHKP") => {
                if !self.dli().restarted {
                    return wrong("a symbolic CHKP needs XRST before it");
                }
                let Some(r) = rest.get(1) else { return wrong("a symbolic CHKP needs the I/O area after its length") };
                let id = self.argument_bytes(r.part(0, 8), &r.name)?;
                self.area_lengths(rest)?;
                self.dli_commit()?;
                writeln!(self.out(), "DL/I CHKP {}", quoted(&id))?;
                BLANK
            }
            (PcbKind::Io, "SYNC") => {
                self.dli_commit()?;
                writeln!(self.out(), "DL/I SYNC")?;
                BLANK
            }
            (PcbKind::Io, "ROLB") => {
                self.dli_mut().roll_back();
                writeln!(self.out(), "DL/I ROLB")?;
                match (area, self.dli().message) {
                    (None, _) => BLANK,
                    (Some(_), None) => *b"QE",
                    (Some(area), Some((m, _))) => {
                        let text = framed(&ims.messages.as_ref().expect("there was one")[m].segments[0]);
                        self.dli_mut().message = Some((m, 1));
                        self.into_area(function, area.range, &text)?;
                        used = Some(text.len());
                        BLANK
                    }
                }
            }
            (PcbKind::Io, "ROLL") => return wrong("the program ends with the abend U0778, as it did ROLL"),
            (PcbKind::Io, "LOG") => {
                let area = needs_area(&area)?;
                let text = self.message_text(function, &area)?;
                match text.split_first() {
                    Some((&code, text)) if code >= 0xA0 => {
                        writeln!(self.out(), "DL/I LOG X'{code:02X}' {}", quoted(text))?;
                        BLANK
                    }
                    _ => *b"GL",
                }
            }
            (PcbKind::Io, "XRST") => {
                let Some(r) = rest.get(1) else { return wrong("XRST needs the I/O area after its length") };
                if self.argument_bytes(r.part(0, 14), &r.name)?.iter().any(|&b| b != b' ') {
                    return wrong("not supported: XRST which restarts the program from a checkpoint");
                }
                self.area_lengths(rest)?;
                self.dli_mut().restarted = true;
                BLANK
            }
            (PcbKind::Io, "DEQ") => {
                let area = needs_area(&area)?;
                match self.argument_bytes(area.part(0, 1), &area.name)?.first() {
                    Some(b'B'..=b'J') => BLANK,
                    _ => *b"GL",
                }
            }
            // Not for this PCB, or not a function.
            _ => *b"AD",
        };
        self.call_ends(p, status, used)
    }

    /// A name in an argument, `count` bytes from `from` on, which are there; `all` are those which it can be, compared by `is_same`.
    /// Where the first of these bytes are known and none of `all` begins so, nothing more is asked for: these known ones are given,
    /// which are no name either. With entries in `[[ims.status]]` all are asked for, as an entry can have any word.
    fn name_of(&self, given: &Given, from: usize, count: usize, all: &[&str], is_same: fn(&str, &str) -> bool) -> Done<Vec<u8>> {
        let part = given.part(from, count);
        if self.dli().ims().status.is_empty() {
            let known = self.known_argument_bytes(part.clone());
            let is_possible = |name: &&str| {
                let name = name.as_bytes();
                let same = |a: &[u8], b: &[u8]| matches!((std::str::from_utf8(a), std::str::from_utf8(b)), (Ok(a), Ok(b)) if is_same(a, b));
                name.get(..known.len()).is_some_and(|start| same(start, &known)) || same(name, known.trim_ascii_end())
            };
            if known.len() < part.len() && !all.iter().any(is_possible) {
                return Ok(known);
            }
        }
        self.argument_bytes(part, &given.name)
    }

    /// The length of each area of a symbolic CHKP or XRST, which has to be there. The areas are not saved, so they are not read.
    fn area_lengths(&self, rest: &[Given]) -> Done<()> {
        for r in rest.iter().skip(2).step_by(2) {
            self.argument_bytes(r.part(0, 4), &r.name)?;
        }
        Ok(())
    }

    /// The next segment in the I/O area, for ISRT and REPL, or `None` if it goes on behind the area. Of one which is kept (command
    /// code N) only LL is read. An LL which the DBD does not allow settles the status: then only its two bytes are given, and
    /// of the segments behind it only LL is read.
    fn next_segment(&self, d: &Database, kind: usize, is_kept: bool, segments: &mut Segments) -> Done<Option<Vec<u8>>> {
        let Segments { area, at, is_settled } = segments;
        let s = &d.segments[kind];
        let (start, mut bytes) = (*at, Vec::new());
        let length = match s.shortest {
            None => s.length,
            Some(_) if !area.has(start, 2) => return Ok(None),
            Some(_) => {
                bytes = self.argument_bytes(area.part(start, 2), &area.name)?;
                u16::from_be_bytes([bytes[0], bytes[1]]) as usize
            }
        };
        if !area.has(start, length) {
            return Ok(None);
        }
        *at += length;
        if !is_kept && s.shortest.is_some_and(|shortest| !(shortest..=s.length).contains(&length)) {
            *is_settled = true;
        }
        if !is_kept && !*is_settled {
            bytes.extend(self.argument_bytes(area.part(start + bytes.len(), length.saturating_sub(bytes.len())), &area.name)?);
        }
        Ok(Some(bytes))
    }

    fn call_ends(&mut self, p: usize, status: Status, used: Option<usize>) -> Done<(Status, Option<usize>)> {
        self.set_status(p, status);
        Ok((status, used))
    }

    /// Puts data into the I/O area.
    fn into_area(&mut self, function: &str, area: Range<usize>, data: &[u8]) -> Done<()> {
        if data.len() > area.len() {
            return wrong(format!("the I/O area of {function} has {} bytes, but what it gets has {}", area.len(), data.len()));
        }
        self.bytes_mut(area.start..area.start + data.len()).copy_from_slice(data);
        Ok(())
    }

    /// The text of a segment of a message: after LL and ZZ, which are read too.
    fn message_text(&self, function: &str, area: &Given) -> Done<Vec<u8>> {
        let room = area.range.len();
        let length = match self.argument_bytes(area.part(0, 2), &area.name)?[..] {
            [a, b] => u16::from_be_bytes([a, b]) as usize,
            _ => 0,
        };
        if length < 4 || length > room {
            return wrong(format!("the I/O area of {function} does not start with its length LL, from 4 to {room}"));
        }
        Ok(self.argument_bytes(area.part(2, length - 2), &area.name)?.split_off(2))
    }

    /// The segment search arguments, from the left: each part is asked for when it comes to it, and nothing behind the last.
    fn ssas(&self, p: usize, all: &[Given]) -> Done<Result<Vec<Level>, Status>> {
        let ims = self.dli().ims.clone().expect("there is one");
        let d = &ims.databases[self.dli().database(p).0];
        let kinds: Vec<&str> = d.segments.iter().map(|s| s.name.as_str()).collect();
        let mut out = Vec::new();
        for a in all {
            let byte = |i: usize| self.argument_bytes(a.part(i, 1), &a.name).map(|b| b.first().copied());
            if !a.has(0, 8) {
                return Ok(Err(*b"AC"));
            }
            let Some(kind) = kind_of(d, &name_text(&self.name_of(a, 0, 8, &kinds, <str>::eq_ignore_ascii_case)?)) else { return Ok(Err(*b"AC")) };
            let mut level = Level { kind, ..Level::default() };
            let mut i = 8;
            let mut keys = false;
            let mut next = byte(i)?;
            if next == Some(b'*') {
                loop {
                    i += 1;
                    next = byte(i)?;
                    match next {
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
                            match byte(i)? {
                                Some(c @ b'A'..=b'J') => level.lock = Some(c),
                                _ => return Ok(Err(*b"GL")),
                            }
                        }
                        Some(_) => return Ok(Err(*b"AJ")),
                    }
                }
            }
            match next {
                Some(b' ') | None if !keys => {}
                Some(b'(') if keys => {
                    let length: usize = chain(d, kind).iter().filter_map(|&k| d.segments[k].key.as_ref()).map(|k| k.length).sum();
                    if !a.has(i + 1, length) {
                        return Ok(Err(*b"AJ"));
                    }
                    let key = self.argument_bytes(a.part(i + 1, length), &a.name)?;
                    if byte(i + 1 + length)? != Some(b')') {
                        return Ok(Err(*b"AJ"));
                    }
                    level.concatenated = Some(key);
                }
                Some(b'(') => {
                    i += 1;
                    let segment = &d.segments[kind];
                    let fields: Vec<&str> = segment.key.iter().chain(&segment.fields).map(|f| f.name.as_str()).collect();
                    let operators: Vec<&str> = OPERATORS.iter().flat_map(|(all, _)| all).copied().collect();
                    let mut tests = vec![Vec::new()];
                    loop {
                        if !a.has(i, 8) {
                            return Ok(Err(*b"AJ"));
                        }
                        let name = self.name_of(a, i, 8, &fields, <str>::eq_ignore_ascii_case)?;
                        let Some(field) = segment.field(&name_text(&name)) else { return Ok(Err(*b"AK")) };
                        if !a.has(i + 8, 2) {
                            return Ok(Err(*b"AJ"));
                        }
                        let Some(operator) = operator(&self.name_of(a, i + 8, 2, &operators, <str>::eq)?) else { return Ok(Err(*b"AJ")) };
                        if !a.has(i + 10, field.length) {
                            return Ok(Err(*b"AJ"));
                        }
                        let value = self.argument_bytes(a.part(i + 10, field.length), &a.name)?;
                        let is_key = segment.key.as_ref().is_some_and(|k| k.name == field.name);
                        tests.last_mut().expect("there is one").push(Test { start: field.start, operator, value, is_key });
                        i += 10 + field.length;
                        match byte(i)? {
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
}

/// Where the segments of an I/O area are, one behind the other.
struct Segments {
    area: Given,
    /// Where the next one begins.
    at: usize,
    /// One before had an LL which the DBD does not allow, so the status is settled.
    is_settled: bool,
}

impl<E: Executes + ?Sized> Called for E {}

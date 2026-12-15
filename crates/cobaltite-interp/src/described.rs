//! What programs get from a [`Description`] of their input.

use std::cell::Cell;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;

use cobaltite_ir::{Area, Argument, Datum, Passing, Program, Returning};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::screen::Key;
use cobaltite_runtime::{move_to, Decimal, Figurative, Kind, Source};

use crate::description::{Accept, Clock, Description, Does, ItemName, Parameter, Rest, Value};
use crate::functions::written;
use crate::sql::Statement;
use crate::{Failure, Machine, Problem, Result1};

/// A description, and how much of it was used.
pub struct Described {
    pub(crate) description: Rc<Description>,
    accepted: usize,
    typed: usize,
    /// How often the program asked for the time, if that goes on by it.
    asked: Cell<u64>,
    /// How often each of the calls happened.
    calls: Vec<usize>,
    /// How often each of the answers to SQL statements was given.
    pub(crate) answers: Vec<usize>,
    pub(crate) statements: Option<Vec<Statement>>,
    /// How much the program got of what comes from the terminal, and by
    /// RETRIEVE.
    pub(crate) inputs: usize,
    pub(crate) retrieves: usize,
    /// How often each of the conditions of CICS happened.
    pub(crate) forced: Vec<usize>,
    /// The seconds which went by in EXEC CICS DELAY.
    pub(crate) delayed: Cell<u64>,
    /// How many of the messages of IMS the program got, and how often each status happened.
    pub(crate) messages: usize,
    pub(crate) dli_forced: Vec<usize>,
}

impl Described {
    pub fn new(description: Description) -> Described {
        let (calls, answers) = (vec![0; description.calls.len()], vec![0; description.sql.len()]);
        let forced = vec![0; description.cics.as_ref().map_or(0, |c| c.conditions.len())];
        let dli_forced = vec![0; description.ims.as_ref().map_or(0, |i| i.status.len())];
        Described { messages: 0, dli_forced, inputs: 0, retrieves: 0, forced, delayed: Cell::new(0), accepted: 0, typed: 0, asked: Cell::new(0), calls, answers, statements: None, description: Rc::new(description) }
    }

    /// Also keeps the SQL statements which are executed.
    pub fn recording(description: Description) -> Described {
        Described { statements: Some(Vec::new()), ..Described::new(description) }
    }

    /// The SQL statements which were executed, with [`recording`](Self::recording).
    pub fn statements(&self) -> &[Statement] {
        self.statements.as_deref().unwrap_or_default()
    }

    pub fn description(&self) -> &Description {
        &self.description
    }

    /// What is in the description, but was not needed. It can be a mistake.
    pub fn unused(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(Accept::Lines(all)) = &self.description.accept {
            if self.accepted < all.len() {
                out.push(format!("{} of the {} values for ACCEPT", all.len() - self.accepted, all.len()));
            }
        }
        if let Some(all) = self.description.keys.as_ref().filter(|all| self.typed < all.len()) {
            out.push(format!("{} of the {} values of keys", all.len() - self.typed, all.len()));
        }
        for (c, _) in self.description.calls.iter().zip(&self.calls).filter(|(_, n)| **n == 0) {
            out.push(format!("the call of {} in line {}", c.program, c.line));
        }
        for (a, _) in self.description.sql.iter().zip(&self.answers).filter(|(_, n)| **n == 0) {
            out.push(format!("the answer in line {}", a.line));
        }
        if let Some(cics) = &self.description.cics {
            let (inputs, retrieves) = (cics.inputs.iter().flatten(), cics.retrieves.iter().flatten().count());
            out.extend(inputs.skip(self.inputs).map(|i| format!("the input in line {}", i.line)));
            if self.retrieves < retrieves {
                out.push(format!("{} of the {retrieves} entries of cics.retrieve", retrieves - self.retrieves));
            }
            for (c, _) in cics.conditions.iter().zip(&self.forced).filter(|(_, n)| **n == 0) {
                out.push(format!("the condition in line {}", c.line));
            }
        }
        if let Some(ims) = &self.description.ims {
            out.extend(ims.messages.iter().flatten().skip(self.messages).map(|m| format!("the message in line {}", m.line)));
            for (s, _) in ims.status.iter().zip(&self.dli_forced).filter(|(_, n)| **n == 0) {
                out.push(format!("the status in line {}", s.line));
            }
        }
        out
    }

    /// Where a file is. `None` if the environment tells that.
    pub(crate) fn file(&self, assigned: &str) -> Result<Option<PathBuf>, String> {
        let files = &self.description.files;
        let other_case = || files.iter().find(|(name, _)| name.eq_ignore_ascii_case(assigned)).map(|(_, path)| path);
        match files.get(assigned).or_else(other_case) {
            None if !self.description.has_other_files => {
                Err(format!("the description of the input does not tell where the file {assigned} is"))
            }
            path => Ok(path.cloned()),
        }
    }
}

/// So many seconds after a time.
fn later(now: Now, seconds: u64) -> Result1<Now> {
    use chrono::{Datelike, Days, NaiveDate, Timelike};
    if seconds == 0 {
        return Ok(now);
    }
    let all = seconds + (now.hour as u64 * 60 + now.minute as u64) * 60 + now.second as u64;
    let first = NaiveDate::from_ymd_opt(now.year, now.month, now.day);
    let date = first.and_then(|d| d.checked_add_days(Days::new(all / 86400)));
    let time = chrono::NaiveTime::from_num_seconds_from_midnight_opt((all % 86400) as u32, 0);
    let (Some(date), Some(time)) = (date, time) else { return Err(Problem::Text("the time of the description went on too far".into())) };
    Ok(Now { year: date.year(), month: date.month(), day: date.day(), hour: time.hour(), minute: time.minute(), second: time.second(), ..now })
}

/// An area as a program sees it which is so many further in.
fn seen_from(area: Area, inside: usize) -> Area {
    match area {
        _ if inside == 0 => area,
        Area::Own => Area::Outer(inside),
        Area::Parameter(n) => Area::OuterParameter(inside, n),
        Area::Based(n) => Area::OuterBased(inside, n),
        other => other,
    }
}

/// Whether an area is that of a parameter, also if the program can set its address.
pub(crate) fn is_parameter(program: &Program, area: Area, number: usize) -> bool {
    match area {
        Area::Parameter(n) => n == number,
        Area::Based(n) => program.based[n].parameter == Some(number),
        _ => false,
    }
}

impl Machine<'_> {
    /// The time, which the program asks for. Each time a `tick` has passed.
    pub(crate) fn time(&self) -> Result1<Now> {
        let now = self.time_now()?;
        if let Some(d) = self.described.as_ref().filter(|d| d.description.tick > 0) {
            d.asked.set(d.asked.get() + 1);
        }
        Ok(now)
    }

    /// The same, without any time passing by it.
    pub(crate) fn time_now(&self) -> Result1<Now> {
        match self.described.as_ref().map(|d| d.description.now) {
            Some(Some(Clock::Stopped(now))) => {
                let d = self.described.as_ref().expect("it has the clock");
                later(now, d.asked.get() * d.description.tick as u64 + d.delayed.get())
            }
            None => Ok((self.now)()),
            Some(Some(Clock::Computer)) => later((self.now)(), self.described.as_ref().map_or(0, |d| d.delayed.get())),
            Some(None) => {
                Err(Problem::Text("the program needs the date or time, but there is no `now` in the description of the input".into()))
            }
        }
    }

    /// What the switches are at first.
    pub(crate) fn set_switches(&mut self, given: Vec<bool>) {
        let given = match &self.described {
            None => given,
            Some(d) => match &d.description.switches {
                None => return,
                Some(all) => all.clone(),
            },
        };
        let all = given.into_iter().chain(std::iter::repeat(false));
        self.switches.iter_mut().zip(all).for_each(|(s, on)| *s = Some(on));
    }

    /// Whether USE FOR DEBUGGING is in effect.
    pub(crate) fn set_debugging(&mut self, given: bool) {
        self.debugging = self.described.as_ref().map_or(Some(given), |d| d.description.debugging);
    }

    pub(crate) fn is_debugging(&self) -> Result1<bool> {
        self.debugging.ok_or_else(|| {
            Problem::Text("the program has USE FOR DEBUGGING, but there is no `debugging` in the description of the input".into())
        })
    }

    pub(crate) fn switch(&self, number: u8) -> Result1<bool> {
        self.switches[number as usize].ok_or_else(|| {
            Problem::Text(format!("the program needs switch {number}, but there are no `switches` in the description of the input"))
        })
    }

    /// What ACCEPT gets. `None` if it reads the standard input.
    /// Whether the standard input is for the program. With a description which
    /// has the lines itself nobody is there to answer.
    pub(crate) fn has_operator(&self) -> bool {
        self.described.as_ref().map_or(true, |d| matches!(d.description.accept, Some(Accept::Standard)))
    }

    /// The keys for the next ACCEPT on the screen, if a description has them.
    pub(crate) fn keys_for_accept(&mut self) -> Result1<Option<Vec<Key>>> {
        let Some(d) = &mut self.described else { return Ok(None) };
        let Some(all) = &d.description.keys else { return Ok(None) };
        match all.get(d.typed) {
            Some(keys) => {
                d.typed += 1;
                Ok(Some(keys.clone()))
            }
            None => Err(Problem::Text(format!("the description of the input has {} values of `keys`, but this ACCEPT is another one", all.len()))),
        }
    }

    pub(crate) fn described_line(&mut self) -> Result1<Option<Vec<u8>>> {
        let Some(d) = &mut self.described else { return Ok(None) };
        match &d.description.accept {
            Some(Accept::Standard) => Ok(None),
            None => Err(Problem::Text("there is no `accept` in the description of the input".into())),
            Some(Accept::Lines(all)) => match all.get(d.accepted) {
                Some(line) => {
                    d.accepted += 1;
                    Ok(Some(line.clone().into_bytes()))
                }
                None => {
                    let text = format!("the description of the input has {} values for ACCEPT, but this is another one", all.len());
                    Err(Problem::Text(text))
                }
            },
        }
    }

    // -- items ---------------------------------------------------------------

    /// An item of the current program, or of one around it, and where it is.
    pub(crate) fn named(&self, name: &ItemName) -> Result1<(Area, &Datum, Range<usize>)> {
        let wrong = |text: String| Err(Problem::Text(format!("in the description of the input, {text}")));
        let programs = std::iter::successors(Some(self.current.program), |&i| self.programs[i].parent);
        for (inside, id) in programs.enumerate() {
            let is_it = |d: &&Datum| {
                let mut around = d.groups.iter();
                d.name == name.name && name.groups.iter().all(|g| around.any(|x| x == g))
            };
            let mut found = self.programs[id].data.iter().filter(is_it);
            let Some(d) = found.next() else { continue };
            if found.next().is_some() {
                return wrong(format!("{} can be several items: name a group with OF", name.text));
            }
            if d.tables.len() != name.subscripts.len() {
                return wrong(format!("{} needs {} subscripts, not {}", name.text, d.tables.len(), name.subscripts.len()));
            }
            let area = seen_from(d.area, inside);
            let mut start = self.area_of(area)?.0 + d.address;
            for (&(stride, max), &n) in d.tables.iter().zip(&name.subscripts) {
                if n < 1 || n > max {
                    return wrong(format!("a subscript of {} has to be from 1 to {max}", name.text));
                }
                start += (n as usize - 1) * stride;
            }
            return Ok((area, d, start..start + d.size));
        }
        let program = &self.programs[self.current.program].name;
        wrong(format!("{} is not an item of {program}, or one which is not supported", name.text))
    }

    /// Puts a value into an item. It has to fit as it is.
    pub(crate) fn give(&mut self, name: &str, kind: &Kind, range: Range<usize>, value: &Value) -> Result1<()> {
        let target = &mut self.memory[range];
        let size = target.len();
        let wrong = |why: String| Err(Problem::Text(format!("in the description of the input, {why}")));
        match (value, kind) {
            (Value::Bytes(b), _) if b.len() == size => target.copy_from_slice(b),
            (Value::Bytes(b), _) => return wrong(format!("{name} has {size} bytes, not {}", b.len())),
            (_, Kind::Pointer(_)) => return wrong(format!("{name} is a pointer, and cannot get a value")),
            (Value::Text(_), Kind::Number(_) | Kind::Floating(_)) => return wrong(format!("{name} needs a number, not a text")),
            (Value::Text(t), k) if t.len() > size && !k.is_national() => return wrong(format!("{t:?} is too long for {name}, which has {size} bytes")),
            (Value::Text(t), k) if k.is_national() => {
                let t = cobaltite_runtime::national(t.as_bytes())?;
                if t.len() > size {
                    return wrong(format!("{value:?} is too long for {name}, which has {} characters", size / 2));
                }
                let kind = if *k == Kind::RightNational { k } else { &Kind::National };
                move_to(kind, target, Source::National(&t))?;
            }
            (Value::Text(t), Kind::RightText) => move_to(kind, target, Source::Text(t.as_bytes()))?,
            // That of an edited item is given as it is.
            (Value::Text(t), _) => move_to(&Kind::Text, target, Source::Text(t.as_bytes()))?,
            (Value::Number(n), Kind::Number(k)) => {
                if !k.put(target, *n, false, true) || k.get(target)?.compare(*n).is_ne() {
                    return wrong(format!("{} does not fit into {name}", written(*n)));
                }
            }
            (Value::Number(n), Kind::Floating(_)) => move_to(kind, target, Source::Literal(*n, 1))?,
            (Value::Number(_), _) => return wrong(format!("{name} needs a text, not a number")),
        }
        Ok(())
    }

    // -- the first program ---------------------------------------------------

    /// Makes what the first program is called with.
    pub(crate) fn main_parameters(&mut self) -> Result<(), Failure> {
        let Some(description) = self.described.as_ref().map(|d| d.description.clone()) else { return Ok(()) };
        self.make_parameters(&description).map_err(|p| match p {
            Problem::Output(e) => Failure::Output(e),
            Problem::Text(text) => Failure::Input(text),
            Problem::Fault(f) => Failure::Input(f.to_string()),
        })
    }

    fn make_parameters(&mut self, description: &Description) -> Result1<()> {
        if self.programs[0].cics.is_some() {
            return self.start_task(description);
        }
        if description.ims.is_some() {
            if description.parm.is_some() || !description.parameters.is_empty() {
                return Err(Problem::Text("a program for IMS gets its PCBs as parameters, so the description has no `parm` or `parameters`".into()));
            }
            return self.pcb_parameters();
        }
        let program = &self.programs[0];
        let names = &program.parameters;
        if let Some(parm) = &description.parm {
            if names.len() != 1 {
                let text = format!("there is a `parm` in the description of the input, but {} has {} parameters, not one", program.name, names.len());
                return Err(Problem::Text(text));
            }
            if program.by_value[0].is_some() {
                let text = format!("there is a `parm` in the description of the input, but {} has {} BY VALUE", program.name, names[0]);
                return Err(Problem::Text(text));
            }
            // Its length comes first, in two bytes.
            let start = self.memory.len();
            self.memory.extend((parm.len() as u16).to_be_bytes());
            self.memory.extend(parm.as_bytes());
            self.current.parameters = vec![Some(start..self.memory.len())];
            return self.tell_addresses();
        }
        let given = description.parameters.iter().map(|p| &p.name);
        if !given.clone().zip(names).all(|(a, b)| a.eq_ignore_ascii_case(b)) || given.len() > names.len() {
            let all = if names.is_empty() { "none".to_string() } else { names.join(", ") };
            let text = format!("the parameters in the description of the input are not those of {} in their order: {all}", program.name);
            return Err(Problem::Text(text));
        }
        for (i, p) in description.parameters.iter().enumerate() {
            let is_it = |d: &&Datum| is_parameter(program, d.area, i) && d.groups.is_empty() && !d.redefines;
            let Some(record) = program.data.iter().find(is_it) else {
                return Err(Problem::Text(format!("not supported: a value for the parameter {}", p.name)));
            };
            let start = self.memory.len();
            self.memory.resize(start + record.size, 0);
            self.current.parameters.push(Some(start..self.memory.len()));
            self.tell_addresses()?;
            self.fill_parameter(i, p, record, start)?;
        }
        Ok(())
    }

    pub(crate) fn fill_parameter(&mut self, number: usize, p: &Parameter, record: &Datum, start: usize) -> Result1<()> {
        let all = start..start + record.size;
        if let Some(value) = &p.value {
            return self.give(&p.name, &record.kind, all, value);
        }
        if matches!(p.rest, Some(Rest::Spaces | Rest::Initialized)) {
            self.memory[all].fill(b' ');
        }
        if p.rest == Some(Rest::Initialized) {
            let is_number = |k: &Kind| matches!(k, Kind::Number(_) | Kind::Floating(_)) || k.numeric_editing().is_some();
            let items = self.programs[0].data.iter().filter(|d| is_parameter(&self.programs[0], d.area, number) && !d.is_group && !d.redefines);
            for d in items.filter(|d| is_number(&d.kind)) {
                let mut places = vec![start + d.address];
                for &(stride, max) in &d.tables {
                    places = places.iter().flat_map(|a| (0..max as usize).map(move |n| a + n * stride)).collect();
                }
                for a in places {
                    move_to(&d.kind, &mut self.memory[a..a + d.size], Source::Figurative(&Figurative::Zero))?;
                }
            }
        }
        let mut is_told = vec![p.rest.is_some(); record.size];
        for (name, value) in &p.values {
            let (area, d, range) = self.named(name)?;
            if !is_parameter(&self.programs[0], area, number) {
                return Err(Problem::Text(format!("in the description of the input, {} is not in the parameter {}", name.text, p.name)));
            }
            is_told[range.start - start..range.end - start].fill(true);
            let kind = d.kind.clone();
            self.give(&name.text, &kind, range, value)?;
        }
        if let Some(i) = is_told.iter().position(|t| !t) {
            let text = format!(
                "the description of the input does not tell what is in {} from byte {} on: it needs more values, or `rest`",
                p.name,
                i + 1
            );
            return Err(Problem::Text(text));
        }
        Ok(())
    }

    // -- programs which are not there ----------------------------------------

    /// Whether the description tells what a program does.
    pub(crate) fn is_described(&self, name: &str) -> bool {
        let has_case = self.rules().program_names.has_case();
        let is_it = |p: &str| if has_case { p == name } else { p.eq_ignore_ascii_case(name) };
        self.described.as_ref().is_some_and(|d| d.description.calls.iter().any(|c| is_it(&c.program)))
    }

    /// Does what a program is described to do. Gives whether it can be called.
    pub(crate) fn call_described(&mut self, name: &str, arguments: &[Argument], returning: Option<&Returning>) -> Result1<bool> {
        let has_case = self.rules().program_names.has_case();
        let Some(d) = &mut self.described else { return Ok(false) };
        let description = d.description.clone();
        let is_it = |p: &str| if has_case { p == name } else { p.eq_ignore_ascii_case(name) };
        let all = || description.calls.iter().enumerate().filter(|(_, c)| is_it(&c.program));
        let Some((i, call)) = all().find(|(i, c)| c.repeats || d.calls[*i] == 0) else {
            let text = match all().count() {
                0 => format!("there is no program {name:?}, and nothing about it in the description of the input"),
                n => format!("the description of the input tells what {name:?} does {n} times, but this is another call"),
            };
            return Err(Problem::Text(text));
        };
        d.calls[i] += 1;
        let Does::Returns { sets, return_code, returns } = &call.does else { return Ok(false) };
        match (returning, returns, return_code) {
            (Some(Returning::Item(to)), None, _) => {
                let text = format!("the description of the input does not tell what {name} returns into {}: it needs `returning`", to.name);
                return Err(Problem::Text(text));
            }
            (None | Some(Returning::Nothing), Some(_), _) => {
                return Err(Problem::Text(format!("the description of the input tells what {name} returns, but the CALL does not take that")));
            }
            (Some(_), _, Some(_)) => {
                let text = format!("the description of the input has a `return-code` for {name}, but with RETURNING the CALL does not set RETURN-CODE");
                return Err(Problem::Text(text));
            }
            _ => {}
        }
        let by_reference = arguments.iter().filter(|a| matches!(a.passing, Passing::Reference));
        let reached = by_reference.map(|a| self.argument_range(a)).collect::<Result1<Vec<_>>>()?;
        for (item, value) in sets {
            let (_, d, range) = self.named(item)?;
            if !reached.iter().any(|r| r.start <= range.start && range.end <= r.end) {
                let text = format!("{name} cannot set {}, as it is not called with that BY REFERENCE", item.text);
                return Err(Problem::Text(text));
            }
            let kind = d.kind.clone();
            self.give(&item.text, &kind, range, value)?;
        }
        match (returning, returns) {
            (Some(Returning::Item(to)), Some(value)) => self.give(&to.name, &to.kind, self.range(to)?, value)?,
            (Some(_), _) => {}
            (None, _) => {
                let code = &self.programs[self.current.program].return_code;
                let range = self.range(code)?;
                self.give("RETURN-CODE", &code.kind, range, &Value::Number(return_code.unwrap_or(Decimal::new(0, 0))))?;
            }
        }
        Ok(true)
    }
}

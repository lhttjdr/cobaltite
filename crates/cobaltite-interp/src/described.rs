//! What programs get from a [`Description`] of their input.

use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;

use cobaltite_description::given::{self, Calls, Item};
use cobaltite_ir::{Area, Argument, Datum, Passing, Program, Returning};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::screen::Key;
use cobaltite_runtime::statements::Wrong;
use cobaltite_runtime::{Decimal, Kind};

use crate::description::{Description, Does, ItemName, Parameter, Value};
use crate::sql::Statement;
use crate::{Failure, Machine, Problem, Result1};

/// A description, and how much of it was used.
pub struct Described {
    pub(crate) description: Rc<Description>,
    accepted: usize,
    typed: usize,
    /// The time which has passed by what the program did.
    pub(crate) time: cobaltite_description::Time,
    /// How often each of the calls happened.
    calls: Calls,
    /// How often each of the answers to SQL statements was given.
    pub(crate) answers: Vec<usize>,
    pub(crate) statements: Option<Vec<Statement>>,
    /// How much the program got of what comes from the terminal, and by
    /// RETRIEVE.
    pub(crate) inputs: usize,
    pub(crate) retrieves: usize,
    /// How often each of the conditions of CICS happened.
    pub(crate) forced: Vec<usize>,

    /// How many of the messages of IMS the program got, and how often each status happened.
    pub(crate) messages: usize,
    pub(crate) dli_forced: Vec<usize>,
}

impl Described {
    pub fn new(description: Description) -> Described {
        let (calls, answers) = (Calls::new(&description), vec![0; description.sql.len()]);
        let forced = vec![0; description.cics.as_ref().map_or(0, |c| c.conditions.len())];
        let dli_forced = vec![0; description.ims.as_ref().map_or(0, |i| i.status.len())];
        Described { messages: 0, dli_forced, inputs: 0, retrieves: 0, forced, time: Default::default(), accepted: 0, typed: 0, calls, answers, statements: None, description: Rc::new(description) }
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
        out.extend(self.description.unused_lines(self.accepted));
        if let Some(all) = self.description.keys.as_ref().filter(|all| self.typed < all.len()) {
            out.push(format!("{} of the {} values of keys", all.len() - self.typed, all.len()));
        }
        out.extend(self.calls.unused(&self.description));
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
        self.description.file(assigned)
    }
}

/// So many seconds after a time.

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

/// An item as a description can name it.
fn item<'a>(program: &'a Program, d: &'a Datum) -> Item<'a> {
    let parameter = match d.area {
        Area::Parameter(n) => Some(n),
        Area::Based(n) => program.based[n].parameter,
        _ => None,
    };
    Item { name: &d.name, groups: &d.groups, address: d.address, size: d.size, kind: &d.kind, tables: &d.tables, is_group: d.is_group, redefines: d.redefines, parameter }
}

fn to_wrong(p: Problem) -> Wrong {
    match p {
        Problem::Text(t) => Wrong::Text(t),
        Problem::Fault(f) => Wrong::Fault(f),
        Problem::Output(e) => Wrong::Text(e.to_string()),
    }
}

fn from_wrong(w: Wrong) -> Problem {
    match w {
        Wrong::Text(t) => Problem::Text(t),
        Wrong::Fault(f) => Problem::Fault(f),
    }
}

impl Machine<'_> {
    /// The time, which the program asks for. Each time a `tick` has passed.
    pub(crate) fn time(&self) -> Result1<Now> {
        match &self.described {
            None => Ok((self.now)()),
            Some(d) => d.time.ask(Some(&d.description), self.now).map_err(Problem::Text),
        }
    }

    /// The same, without any time passing by it.
    pub(crate) fn time_now(&self) -> Result1<Now> {
        match &self.described {
            None => Ok((self.now)()),
            Some(d) => d.time.now(Some(&d.description), self.now).map_err(Problem::Text),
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
        self.described.as_ref().map_or(true, |d| d.description.has_operator())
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
        d.description.accepted_line(&mut d.accepted).map_err(Problem::Text)
    }

    // -- items ---------------------------------------------------------------

    /// An item of the current program, or of one around it, and where it is.
    pub(crate) fn named(&self, name: &ItemName) -> Result1<(Area, &Datum, Range<usize>)> {
        let ids: Vec<usize> = std::iter::successors(Some(self.current.program), |&i| self.programs[i].parent).collect();
        let all: Vec<Vec<Item>> = ids.iter().map(|&id| self.programs[id].data.iter().map(|d| item(&self.programs[id], d)).collect()).collect();
        let mut area = |inside: usize, i: usize| -> Result<usize, Wrong> {
            let id = ids[inside];
            let d = &self.programs[id].data[i];
            match d.area {
                // Also one of a program around this one.
                Area::External(n) => Ok(self.loaded[id].as_ref().expect("it and those around it were called").externals[n]),
                a => self.area_at(seen_from(a, inside), d.address).map(|a| a.0).map_err(to_wrong),
            }
        };
        let program = &self.programs[self.current.program].name;
        let (inside, i, range) = given::find(&all, program, name, &mut area).map_err(from_wrong)?;
        let d = &self.programs[ids[inside]].data[i];
        Ok((seen_from(d.area, inside), d, range))
    }

    /// Puts a value into an item. It has to fit as it is.
    pub(crate) fn give(&mut self, name: &str, kind: &Kind, range: Range<usize>, value: &Value) -> Result1<()> {
        given::give(name, kind, &mut self.memory[range], value).map_err(from_wrong)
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
        let parm = given::given(description, &program.name, &program.parameters, &|i| program.by_value[i].is_some()).map_err(Problem::Text)?;
        if let Some(parm) = parm {
            let start = self.memory.len();
            self.memory.extend(parm);
            self.current.parameters = vec![Some(start..self.memory.len())];
            return self.tell_addresses();
        }
        let items: Vec<Item> = program.data.iter().map(|d| item(program, d)).collect();
        for (i, p) in description.parameters.iter().enumerate() {
            let record = &program.data[given::parameter_record(&items, i, p).map_err(Problem::Text)?];
            let start = self.memory.len();
            self.memory.resize(start + record.size, 0);
            self.current.parameters.push(Some(start..self.memory.len()));
            self.tell_addresses()?;
            self.fill_parameter(i, p, record, start)?;
        }
        Ok(())
    }

    pub(crate) fn fill_parameter(&mut self, number: usize, p: &Parameter, record: &Datum, start: usize) -> Result1<()> {
        let program = &self.programs[0];
        let items: Vec<Item> = program.data.iter().map(|d| item(program, d)).collect();
        let record = program.data.iter().position(|d| std::ptr::eq(d, record)).expect("it is an item of the program");
        let mut bytes = self.memory[start..start + items[record].size].to_vec();
        // The area of an item which is named has to be there; the parameter starts at 0.
        let mut area = |_: usize, i: usize| self.area_of(program.data[i].area).map(|_| 0).map_err(to_wrong);
        given::fill_parameter(number, p, record, &items, &program.name, &mut bytes, &mut area).map_err(from_wrong)?;
        self.memory[start..start + bytes.len()].copy_from_slice(&bytes);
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
        let call = d.calls.next(&description, name, has_case).map_err(Problem::Text)?;
        let how = match returning {
            None => given::Returning::None,
            Some(Returning::Nothing) => given::Returning::Nothing,
            Some(Returning::Item(to)) => given::Returning::Item(&to.name),
        };
        given::check_returning(name, &call.does, how).map_err(Problem::Text)?;
        let Does::Returns { sets, return_code, returns } = &call.does else { return Ok(false) };
        let by_reference = arguments.iter().filter(|a| matches!(a.passing, Passing::Reference));
        let reached = by_reference.map(|a| self.argument_range(a)).collect::<Result1<Vec<_>>>()?;
        for (item, value) in sets {
            let (_, d, range) = self.named(item)?;
            if !reached.iter().any(|r| r.start <= range.start && range.end <= r.end) {
                return Err(Problem::Text(given::cannot_set(name, item)));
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

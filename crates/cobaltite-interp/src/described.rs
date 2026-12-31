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

use crate::description::cics::exec::Taken;
use crate::description::{Description, Does, ItemName, Parameter, Value};
use crate::memory::RETURNING;
use crate::sql::Statement;
use crate::{Failure, Machine, Problem, Result1};

/// A description, and how much of it was used.
pub struct Described {
    pub(crate) description: Rc<Description>,
    accepted: usize,
    typed: cobaltite_description::screens::Typed,
    /// The time which has passed by what the program did.
    pub(crate) time: cobaltite_description::Time,
    /// How often each of the calls happened.
    calls: Calls,
    /// How often each of the answers to SQL statements was given.
    pub(crate) answers: Vec<usize>,
    pub(crate) statements: Option<Vec<Statement>>,
    /// How much the program got of what comes from the terminal, and by
    /// RETRIEVE.
    pub(crate) taken: Taken,

    /// How much the program used of what the description has of IMS.
    pub(crate) dli: cobaltite_description::dli::exec::Counts,
}

impl Described {
    pub fn new(description: Description) -> Described {
        let (calls, answers) = (Calls::new(&description), vec![0; description.sql.len()]);
        let dli = cobaltite_description::dli::exec::Counts::new(&description);
        Described { dli, taken: Taken::new(&description), time: Default::default(), accepted: 0, typed: Default::default(), calls, answers, statements: None, description: Rc::new(description) }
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
        out.extend(self.typed.unused(&self.description));
        out.extend(self.calls.unused(&self.description));
        out.extend(cobaltite_description::sql::unused(&self.description, &self.answers));
        out.extend(self.taken.unused(&self.description));
        out.extend(self.dli.unused(&self.description));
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
        Problem::Output(e) => Wrong::Text(cobaltite_runtime::end_of_run::io_text(&e)),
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
        self.first_switches = self.switches;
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
        let switch = match self.programs[self.current.program].own_switches {
            true => self.loaded[self.current.program].as_ref().expect("it was called").switches[number as usize],
            false => {
                // [MF] SWITCH-TYPE"2": "if A ends before B is called, what A changed is lost" (HRCDRHCDIR6V), and what is
                // left the page does not tell. Those which were active when A ended see what it changed.
                if let Some((set_at, lowest)) = self.switch_setters[number as usize] {
                    if lowest < set_at && self.callers.len() > lowest {
                        return Err(Problem::Text(lost_switch(number)));
                    }
                }
                self.switches[number as usize]
            }
        };
        switch.ok_or_else(|| {
            Problem::Text(format!("the program needs switch {number}, but there are no `switches` in the description of the input"))
        })
    }

    /// [MF] After a SET of a switch: with SWITCH-TYPE"2" the program which set a shared switch is told, until another
    /// sets it (HRCDRHCDIR6V); see `switch`.
    pub(crate) fn set_by_program(&mut self, number: u8) {
        let programs = self.programs;
        let program = &programs[self.current.program];
        if !program.own_switches {
            let depth = self.callers.len();
            self.switch_setters[number as usize] = program.iso_switches.then_some((depth, depth));
        }
    }

    /// The program with `depth` programs before it is executed again, as those after it came back or were given up:
    /// they have ended, see `set_by_program`.
    pub(crate) fn came_back_to(&mut self, depth: usize) {
        for (_, lowest) in self.switch_setters.iter_mut().flatten() {
            *lowest = (*lowest).min(depth);
        }
    }

    /// The switch which SET changes: that of the program, if it has its own, or that of all.
    pub(crate) fn switch_of_program(&mut self, number: u8) -> &mut Option<bool> {
        match self.programs[self.current.program].own_switches {
            true => &mut self.loaded[self.current.program].as_mut().expect("it was called").switches[number as usize],
            false => &mut self.switches[number as usize],
        }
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
        d.typed.next(&d.description)
    }

    pub(crate) fn described_line(&mut self) -> Result1<Option<Vec<u8>>> {
        let Some(d) = &mut self.described else { return Ok(None) };
        let encoding = self.programs[self.current.program].source_encoding.as_deref();
        d.description.accepted_line_in(&mut d.accepted, encoding).map_err(Problem::Text)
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
                Area::External(n) => Ok(self.loaded[id].as_ref().expect("it and those around it were called").externals[n.own]),
                a => self.area_at(seen_from(a, inside), d.address).map(|a| a.0).map_err(to_wrong),
            }
        };
        let program = &self.programs[self.current.program].name;
        let (inside, i, range) = given::find(&all, program, name, &mut area).map_err(from_wrong)?;
        let d = &self.programs[ids[inside]].data[i];
        Ok((seen_from(d.area, inside), d, range))
    }

    /// Puts a value into an item. It has to fit as it is. A text goes in as its bytes in UTF-8.
    pub(crate) fn give(&mut self, name: &str, kind: &Kind, range: Range<usize>, value: &Value) -> Result1<()> {
        given::give(name, kind, &mut self.memory[range], value).map_err(from_wrong)
    }

    /// The same with a text of the description, which goes in in the encoding in which the source of the current
    /// program is read, as its literals (`given::give_in`).
    pub(crate) fn give_in_source(&mut self, name: &str, kind: &Kind, range: Range<usize>, value: &Value) -> Result1<()> {
        let encoding = self.programs[self.current.program].source_encoding.as_deref();
        given::give_in(name, kind, &mut self.memory[range], value, encoding).map_err(from_wrong)
    }

    // -- the first program ---------------------------------------------------

    /// Makes what the first program is called with.
    pub(crate) fn main_parameters(&mut self) -> Result<(), Failure> {
        let description = self.described.as_ref().map(|d| d.description.clone());
        // Before anything runs, also for the calls (CHARSET"EBCDIC", HRCDRHCDIR1T).
        if let Some(d) = &description {
            given::texts_in_ebcdic(d).map_err(Failure::Input)?;
            // The arguments in the encoding of the source, also before anything runs, as compiled programs read them
            // when they start.
            d.arguments_in(self.programs[0].source_encoding.as_deref()).map_err(Failure::Input)?;
        }
        let made = match description {
            _ if self.programs[0].command_line_linkage => self.command_line_parameter(description.as_deref()),
            Some(description) => self.make_parameters(&description),
            None => return Ok(()),
        };
        made.map_err(|p| match p {
            Problem::Output(e) => Failure::Output(e),
            Problem::Text(text) => Failure::Input(text),
            Problem::Fault(f) => Failure::Input(f.to_string()),
        })
    }

    /// See `Program::command_line_linkage` in cobaltite-ir.
    fn command_line_parameter(&mut self, description: Option<&Description>) -> Result1<()> {
        let program = &self.programs[0];
        let elsewhere = program.cics.is_some() || description.is_some_and(|d| d.ims.is_some());
        if given::gets_command_line(description, elsewhere, &program.name, &program.parameters, &|i| program.by_value[i].is_some(), &program.unspecified).map_err(Problem::Text)? {
            let line = self.changed.line(&self.all_arguments()?);
            let parm = given::command_line_parameter(&self.programs[0].name, &line).map_err(Problem::Text)?;
            let start = self.memory.len();
            self.memory.extend(parm);
            self.current.parameters = vec![Some(start..self.memory.len())];
            return self.tell_addresses();
        }
        Ok(())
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
        let encoding = program.source_encoding.clone();
        let parm = given::given(description, &program.name, &program.parameters, &|i| program.by_value[i].is_some(), encoding.as_deref()).map_err(Problem::Text)?;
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
            self.fill_parameter(i, p, record, start, encoding.as_deref())?;
        }
        // To find the statements of SQL, a parameter which the description does not have is
        // there, but what is in it is not known.
        if self.described.as_ref().is_some_and(|d| d.statements.is_some()) {
            let program = &self.programs[0];
            for (i, name) in program.parameters.iter().enumerate().skip(description.parameters.len()) {
                let is_it = |d: &Item| d.parameter == Some(i) && d.groups.is_empty() && !d.redefines;
                let Some(record) = items.iter().position(is_it) else { break };
                let start = self.memory.len();
                self.memory.resize(start + items[record].size, 0);
                self.current.parameters.push(Some(start..self.memory.len()));
                self.unknown.mark(start..self.memory.len(), &cobaltite_runtime::unknown::of_parameter(name));
            }
            self.tell_addresses()?;
        }
        Ok(())
    }

    pub(crate) fn fill_parameter(&mut self, number: usize, p: &Parameter, record: &Datum, start: usize, encoding: Option<&str>) -> Result1<()> {
        let program = &self.programs[0];
        let items: Vec<Item> = program.data.iter().map(|d| item(program, d)).collect();
        let record = program.data.iter().position(|d| std::ptr::eq(d, record)).expect("it is an item of the program");
        let mut bytes = self.memory[start..start + items[record].size].to_vec();
        // The area of an item which is named has to be there; the parameter starts at 0.
        let mut area = |_: usize, i: usize| self.area_of(program.data[i].area).map(|_| 0).map_err(to_wrong);
        let unknown = given::fill_parameter(number, p, record, &items, &program.name, &mut bytes, &mut area, encoding).map_err(from_wrong)?;
        self.memory[start..start + bytes.len()].copy_from_slice(&bytes);
        let why = cobaltite_runtime::unknown::of_rest(&p.name);
        for r in unknown {
            self.unknown.mark(start + r.start..start + r.end, &why);
        }
        Ok(())
    }

    // -- programs which are not there ----------------------------------------

    /// Whether the description tells what a program does.
    pub(crate) fn is_described(&self, name: &str) -> bool {
        let has_case = self.rules().program_names.has_case();
        self.described.as_ref().is_some_and(|d| given::tells_of(&d.description, name, has_case))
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
        // It only sets items and reads none of its arguments, so it needs no field of the EIB which it gets, also by
        // LINK and XCTL (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39; see `eib::outside`).
        let by_reference = arguments.iter().filter(|a| matches!(a.passing, Passing::Reference));
        let reached = by_reference.map(|a| self.argument_range(a)).collect::<Result1<Vec<_>>>()?;
        // What it sets can be a subscript of the item after RETURNING.
        let held = self.held_subscripts(returning)?;
        self.check_part_in_area(returning, &held)?;
        for (item, value) in sets {
            let (_, d, range) = self.named(item)?;
            if !reached.iter().any(|r| r.start <= range.start && range.end <= r.end) {
                return Err(Problem::Text(given::cannot_set(name, item)));
            }
            let kind = d.kind.clone();
            self.give_in_source(&item.text, &kind, range, value)?;
        }
        match (returning, returns) {
            (Some(Returning::Item(to)), Some(value)) => {
                let range = self.memory.during(RETURNING, || self.range_at(to, &held))?;
                self.defines(&range);
                self.give_in_source(&to.name, &to.kind, range, value)?
            }
            (Some(_), _) => {}
            (None, _) => {
                let code = &self.programs[self.current.program].return_code;
                let range = self.range(code)?;
                self.undefined.defines(range.clone());
                self.current.has_given_code = true;
                self.give("RETURN-CODE", &code.kind, range, &Value::Number(return_code.unwrap_or(Decimal::new(0, 0))))?;
            }
        }
        Ok(true)
    }
}

/// [MF] Why a switch is not read with SWITCH-TYPE"2" (HRCDRHCDIR6V), see `Machine::switch`.
pub(crate) fn lost_switch(number: u8) -> String {
    format!(
        "not supported: switch {number} is read by a program which was called after the program which set it last had ended: \
         with SWITCH-TYPE\"2\" of Micro Focus what that program changed is lost, and what is left its page does not tell (HRCDRHCDIR6V)"
    )
}

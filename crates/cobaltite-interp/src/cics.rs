//! EXEC CICS. There is no CICS: a [`Description`](crate::description::Description)
//! of the input has what it gives, and what goes out is told on the output.
//!
//! What commands do is after the API reference of CICS Transaction Server for
//! z/OS. There is one task at a time, so nothing is ever locked by another one.

mod terminal;
mod tasks;

use std::collections::BTreeSet;
use std::io::Write;
use std::ops::Range;

use cobaltite_runtime::programs::ByName;

use cobaltite_ir::{
    Address, Area, Argument, BlockId, Cics, CicsCommand, CicsValue, Expression, InProgram, Operand, Passing, Place, EIB,
    EIB_SIZE,
};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::{Decimal, Kind};

use crate::description::cics::exec::{
    eib, has, option, quoted, raised, wrong, Commands, Containers, Control, Done, Executes, Exit, Raise, State, Stop, Stores, Taken, Target, Tasks,
};
use crate::description::{Description, ItemName, Value};
use crate::memory::STORAGE;
use crate::{External, Frame, Loaded, Machine, Problem, Result1};

/// What there is of CICS while a task is executed.
#[derive(Default)]
pub(crate) struct Session<'a> {
    /// Where the EIB is in the memory.
    eib: Option<usize>,
    /// The programs which were started by LINK, from the first one of the
    /// task on, which is one as well.
    levels: Vec<Level<'a>>,
    /// Where the storage of GETMAIN is which is not given back.
    task_storage: BTreeSet<usize>,
    /// What the commands keep.
    state: State,
    /// Where the copies are which GET CONTAINER SET gave.
    copies: BTreeSet<usize>,
    /// Where the storage of a task starts.
    base: usize,
}

/// A program which LINK started, or XCTL from such a one, and all which it calls.
struct Level<'a> {
    /// How many frames are before that of its program.
    depth: usize,
    /// What its programs have in the memory starts here.
    start: usize,
    command: Option<&'a Cics>,
    commarea: Option<Range<usize>>,
    /// The program which started this one by LINK or XCTL.
    invoked_by: String,
    /// Of the level before: a program which is there twice has its data twice.
    loaded: Vec<Option<Loaded>>,
    there_by: Vec<Option<ByName>>,
    externals: Vec<(&'a External, usize)>,
    length: i128,
    /// The current channel of its programs.
    channel: Option<u64>,
}

/// Where control goes after a command.
enum Next {
    On,
    /// The command is done, or will be when the program comes back.
    To(Option<BlockId>),
}

impl Session<'_> {
    /// How many frames there are before those of the program which LINK
    /// started, so that only those after them are in its run unit.
    pub fn depth(&self) -> usize {
        self.levels.last().map_or(0, |l| l.depth)
    }

    /// A program came back: what it handled is over.
    pub fn left(&mut self, depth: usize) {
        self.state.left(depth);
    }
}

impl<'a> Session<'a> {
    /// The programs and EXTERNAL records of the programs before LINK.
    pub fn before_link(&self) -> impl Iterator<Item = (&[Option<Loaded>], &[(&'a External, usize)])> {
        self.levels.iter().map(|l| (&l.loaded[..], &l.externals[..]))
    }

    /// What has its own place in the memory: the EIB, and the areas which programs got.
    pub fn areas(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        self.eib.iter().map(|&e| e..e + EIB_SIZE).chain(self.levels.iter().filter_map(|l| l.commarea.clone()))
    }

    /// Where the memory of the program which LINK started begins.
    pub fn start(&self) -> usize {
        self.levels.last().map_or(0, |l| l.start)
    }

    /// Whether GETMAIN gave the storage which starts there, which it has not given back.
    /// Or GET CONTAINER SET gave it.
    pub fn is_task_storage(&self, at: usize) -> bool {
        self.task_storage.contains(&at) || self.copies.contains(&at)
    }

    /// The storage which starts there is given back.
    pub fn not_task_storage(&mut self, at: usize) {
        self.task_storage.remove(&at);
        self.copies.remove(&at);
    }
}

impl<'a> Machine<'a> {
    // -- the task ------------------------------------------------------------

    /// Makes the EIB, if a program needs one.
    /// The texts of `cics` are read again in the encoding of the source of the first program
    /// (`Description::with_cics_in`), as the program has its data.
    pub(crate) fn prepare_cics(&mut self) -> Result1<()> {
        if !self.programs.iter().any(|p| p.cics.is_some()) {
            return Ok(());
        }
        // The texts of `cics` are read once, in the encoding of the sources, which EXEC CICS takes for every program
        // (`source_encoding`): programs read in different encodings would need them in each, so they are refused.
        let encoding = self.programs[0].source_encoding.clone();
        if let Some(other) = self.programs.iter().find(|p| p.source_encoding != encoding) {
            return Err(Problem::Text(format!(
                "not supported: EXEC CICS with programs whose sources are read in different encodings: {} in {}, {} in {}",
                self.programs[0].name,
                encoding.as_deref().unwrap_or("UTF-8"),
                other.name,
                other.source_encoding.as_deref().unwrap_or("UTF-8")
            )));
        }
        // Before the run starts nobody else has the description, so `make_mut` changes it in place; were it shared,
        // the copy would be the one this run and its statements use, as they all take it from `described`.
        if let Some(d) = self.described.as_mut() {
            std::rc::Rc::make_mut(&mut d.description).with_cics_in(encoding.as_deref()).map_err(|e| Problem::Text(e.to_string()))?;
        }
        let description = self.described.as_ref().and_then(|d| d.description.cics.clone());
        let Some(cics) = description else { return Ok(()) };
        let start = self.memory.len();
        self.memory.resize(start + EIB_SIZE, 0);
        self.cics.eib = Some(start);
        self.cics.state.stores = Stores::new(&cics);
        let now = self.time_now().ok();
        self.cics.state.unknown = eib::first(&mut self.memory[start..start + EIB_SIZE], &cics, now.as_ref(), encoding.as_deref())?;
        Ok(())
    }

    /// Where the EIB is, for the EXTERNAL record which stands for it.
    pub(crate) fn eib(&self) -> Result1<usize> {
        self.cics.eib.ok_or_else(|| Problem::Text("the program needs CICS, but there is no `cics` in the description of the input".into()))
    }

    /// Whether what the program uses of the EIB is known.
    pub(crate) fn needs_eib(&self, id: usize) -> Result1<()> {
        let program = &self.programs[id];
        let Some(cics) = &program.cics else { return Ok(()) };
        self.eib()?;
        eib::known(&program.name, &cics.uses, &self.cics.state.unknown, self.cics.state.starts.is_started())
    }

    /// Starts the first program as the program of a transaction.
    pub(crate) fn start_task(&mut self, description: &Description) -> Result1<()> {
        if description.parm.is_some() || !description.parameters.is_empty() {
            return wrong("a program for CICS has no `parm` or `parameters`, but `cics.commarea`");
        }
        if let Some(c) = description.cics.as_ref() {
            eib::in_ebcdic(c)?;
        }
        self.cics.base = self.current.base;
        self.needs_eib(0)?;
        self.entered(0)?;
        let has_commarea = self.programs[0].cics.as_ref().is_some_and(|c| c.has_commarea);
        let commarea = match description.cics.as_ref().and_then(|c| c.commarea.as_ref()) {
            None => None,
            Some(c) => {
                let start = self.memory.len();
                let length = match &c.given.value {
                    Some(Value::Bytes(b)) => {
                        self.memory.extend(b);
                        b.len()
                    }
                    _ => {
                        let is_it = |d: &&cobaltite_ir::Datum| crate::described::is_parameter(&self.programs[0], d.area, 0) && d.groups.is_empty() && !d.redefines;
                        let Some(record) = self.programs[0].data.iter().filter(|_| has_commarea).find(is_it) else {
                            return wrong("the program has no DFHCOMMAREA, so `cics.commarea` can only have a value");
                        };
                        let length = c.length.unwrap_or(record.size);
                        if length > record.size {
                            return wrong(format!("the length of `cics.commarea` is {length}, but DFHCOMMAREA has {} bytes", record.size));
                        }
                        self.memory.resize(start + record.size, 0);
                        self.current.parameters.push(Some(start..self.memory.len()));
                        self.tell_addresses()?;
                        let encoding = self.programs[0].source_encoding.clone();
                        self.fill_parameter(0, &c.given, record, start, encoding.as_deref())?;
                        self.current.parameters.clear();
                        length
                    }
                };
                Some(start..start + length)
            }
        };
        let length = commarea.as_ref().map_or(0, |c| c.len() as i128);
        self.current.parameters = if has_commarea { vec![commarea.clone()] } else { Vec::new() };
        self.eib_number("EIBCALEN", length);
        let start = self.memory.len();
        let level = Level {
            depth: 0, start, command: None, commarea, invoked_by: String::new(), loaded: Vec::new(), there_by: Vec::new(), externals: Vec::new(), length: 0, channel: None,
        };
        self.cics.levels.push(level);
        self.tell_addresses()
    }

    /// Whether program `id`, which CICS enters, can be entered so: see [`eib::entered`].
    fn entered(&self, id: usize) -> Result1<()> {
        let p = &self.programs[id];
        let linkage = p.cics.as_ref().is_none_or(|c| c.linkage);
        Ok(eib::entered(&p.name, linkage, !p.parameters.is_empty())?)
    }

    /// Whether the argument is a COMMAREA which is not there, so that the program can pass it on.
    pub(crate) fn is_missing(&self, a: &Argument) -> bool {
        let is_for_cics = self.programs[self.current.program].cics.is_some() && a.place.part.is_none();
        let Area::Parameter(n) = a.place.area else { return is_for_cics && self.has_no_address(a.place.area) };
        is_for_cics && self.current.parameters.get(n).is_some_and(Option::is_none)
    }

    /// The arguments for the parameters of a program. Those which went through the translator
    /// get the EIB and DFHCOMMAREA before the rest.
    pub(crate) fn without_eib<'b>(&self, id: usize, arguments: &'b [Argument]) -> Result1<&'b [Argument]> {
        self.needs_eib(id)?;
        let callee = &self.programs[id];
        // With NOLINKAGE the translator did not put them into its USING phrase.
        Ok(match callee.cics.as_ref().filter(|c| callee.parent.is_none() && c.linkage) {
            None => arguments,
            Some(cics) => {
                let eib = self.eib()?;
                if arguments.len() < 2 || self.argument_range(&arguments[0])?.start != eib {
                    return wrong(format!("{} is a program for CICS, so it has to be called with {EIB} and DFHCOMMAREA first", callee.name));
                }
                &arguments[if cics.has_commarea { 1 } else { 2 }..]
            }
        })
    }

    /// What a program reads of the EIB which it gets as an argument, `CALL ... USING DFHEIBLK` or `USING EIBTRNID`, has to be known,
    /// as for a program for CICS (see `Program::eib_parameters` in cobaltite-ir).
    pub(crate) fn eib_arguments(&self, id: usize, arguments: &[Argument]) -> Result1<()> {
        let Some(eib) = self.cics.eib else { return Ok(()) };
        let callee = &self.programs[id];
        for (a, bytes) in arguments.iter().zip(&callee.eib_parameters) {
            if bytes.as_ref().is_some_and(Vec::is_empty) {
                continue;
            }
            let Some(offset) = self.into_eib(a, eib)? else { continue };
            let state = &self.cics.state;
            eib::through_argument(&callee.name, offset, bytes.as_deref(), &state.unknown, state.starts.is_started())?;
        }
        Ok(())
    }

    /// How far into the EIB, at `eib`, an argument which is passed BY REFERENCE starts, if it starts in it.
    fn into_eib(&self, a: &Argument, eib: usize) -> Result1<Option<usize>> {
        // What has no address is not the EIB: a COMMAREA which is not there, and for GnuCOBOL an item of the
        // LINKAGE SECTION without one, as `parameters_for` has them.
        let unaddressed = self.rules().has_gnucobol_pointers() && a.place.address == 0 && self.has_no_address(a.place.area);
        if !matches!(a.passing, Passing::Reference) || self.is_missing(a) || unaddressed {
            return Ok(None);
        }
        let start = self.argument_range(a)?.start;
        Ok((eib..eib + EIB_SIZE).contains(&start).then(|| start - eib))
    }

    /// The EIB, or a part of it, passed BY REFERENCE by CALL to a routine `name` which is not a program of this run,
    /// or by INVOKE to a method (`invoked`): what is read of it there cannot be told, see [`eib::outside`]. Only when
    /// the routine or the method is there: a CALL of a name which is nothing reads nothing.
    pub(crate) fn eib_outside(&self, name: &str, invoked: bool, arguments: &[Argument]) -> Result1<()> {
        let Some(eib) = self.cics.eib else { return Ok(()) };
        for a in arguments {
            if self.into_eib(a, eib)?.is_some() {
                return Ok(eib::outside(name, invoked, &self.cics.state.unknown)?);
            }
        }
        Ok(())
    }

    // -- commands ------------------------------------------------------------

    pub(crate) fn cics(&mut self, c: &'a Cics, then: BlockId) -> Result1<Option<BlockId>> {
        self.eib()?;
        self.begins(c)?;
        self.cics.state.key = None;
        let result = match self.forced(c)? {
            Some((condition, resp2)) => raised(condition, resp2),
            None => self.command(c, then),
        };
        let (condition, resp2) = match result {
            Ok(Next::To(to)) => return Ok(to),
            Ok(Next::On) => ("NORMAL", 0),
            Err(Stop::Raised(condition, resp2)) => (condition, resp2),
            Err(Stop::Problem(p)) => return Err(p),
        };
        self.ends(c, condition, resp2)?;
        if c.handled {
            return Ok(Some(then));
        }
        // It is before any condition.
        if let Some(label) = self.cics.state.key.take() {
            return Ok(Some(label));
        }
        if condition == "NORMAL" { Ok(Some(then)) } else { self.raises(c, condition, then) }
    }

    fn command(&mut self, c: &'a Cics, then: BlockId) -> Done<Next> {
        use CicsCommand::*;
        match c.command {
            Link => return self.link(c, then),
            Xctl => return self.transfer(c),
            Return => return self.returns(c),
            Abend => {
                let code = self.name_in(c, "ABCODE")?.unwrap_or_else(|| "????".into());
                let why = format!("{}: EXEC CICS {}", self.programs[self.current.program].name, c.text);
                return Ok(Next::To(Some(self.abends(&code, has(c, "CANCEL"), &why)?)));
            }
            HandleCondition | IgnoreCondition | HandleAid | HandleAbend | Push | Pop => self.handle(c)?,
            Start => self.starts(c)?,
            // The task ends, as by RETURN at link level 0, and CSPG shows the pages (dfhp320).
            SendPage if has(c, "RELEASE") => {
                let had = self.cics.state.message.is_some();
                self.common_command(c)?;
                if had && self.cics.state.paged.is_some() {
                    let depth = self.cics.levels.first().map_or(0, |l| l.depth);
                    self.unwind(depth);
                    return Ok(Next::To(None));
                }
            }
            Assign => self.assigns(c)?,
            _ => self.common_command(c)?,
        }
        Ok(Next::On)
    }

    // -- programs ------------------------------------------------------------

    /// COMMAREA with its length.
    fn commarea(&self, c: &Cics) -> Done<Option<Range<usize>>> {
        Ok(self.commarea_in(c)?.map(|(at, length)| at..at + length))
    }

    /// READ must not have left undefined what LINK and XCTL pass, as many bytes as LENGTH tells: the program started does not look for that,
    /// and the item can be a parameter of this one.
    fn commarea_is_defined(&self, c: &Cics, commarea: &Option<Range<usize>>) -> Result1<()> {
        if let (Some(passed), Some(CicsValue::Area(a))) = (commarea, option(c, "COMMAREA")) {
            if let Some(file) = self.undefined.left_by_read(passed) {
                return Err(Problem::Text(cobaltite_runtime::undefined::text(&a.place.name, file)));
            }
        }
        Ok(())
    }

    /// The program which LINK and XCTL start. `None` if the description tells what it
    /// did.
    fn program_for(&mut self, c: &'a Cics) -> Done<Option<usize>> {
        let name = self.name_in(c, "PROGRAM")?.unwrap_or_default();
        let found = self.programs.iter().position(|p| p.parent.is_none() && p.name.eq_ignore_ascii_case(&name));
        match found {
            Some(id) if self.programs[id].cics.is_none() => {
                wrong(format!("not supported: {} starts {name}, which has nothing of CICS", c.text))
            }
            Some(id) => {
                self.needs_eib(id)?;
                Ok(Some(id))
            }
            None => {
                let arguments: Vec<Argument> = match option(c, "COMMAREA") {
                    Some(CicsValue::Area(a)) => vec![a.clone()],
                    _ => Vec::new(),
                };
                // As many bytes as LENGTH passes.
                if let (Some(a), Some(passed)) = (arguments.first(), self.commarea(c)?) {
                    self.check_known_at(&passed, &a.place.name)?;
                }
                if self.call_described(&name, &arguments, None)? { Ok(None) } else { raised("PGMIDERR", 1) }
            }
        }
    }

    fn link(&mut self, c: &'a Cics, then: BlockId) -> Done<Next> {
        let commarea = self.commarea(c)?;
        self.commarea_is_defined(c, &commarea)?;
        let channel = self.channel_for(c, "CHANNEL", false)?;
        let Some(id) = self.program_for(c)? else { return Ok(Next::On) };
        let invoked_by = self.cics.levels.len().checked_sub(1).map_or(String::new(), |l| self.program_of(l));
        let fresh = self.programs.iter().map(|_| None).collect();
        let level = Level {
            depth: self.callers.len() + 1,
            start: self.memory.len(),
            command: Some(c),
            commarea: commarea.clone(),
            invoked_by,
            loaded: std::mem::replace(&mut self.loaded, fresh),
            there_by: std::mem::replace(&mut self.there_by, vec![None; self.programs.len()]),
            externals: std::mem::take(&mut self.externals),
            length: self.length_of_commarea(),
            channel,
        };
        self.cics.levels.push(level);
        let frame = self.enters(id, commarea, then)?;
        self.callers.push(std::mem::replace(&mut self.current, frame));
        self.tell_addresses()?;
        Ok(Next::To(Some(self.programs[id].entry)))
    }

    fn length_of_commarea(&mut self) -> i128 {
        let field = self.eib_field("EIBCALEN");
        i16::from_be_bytes([field[0], field[1]]) as i128
    }

    /// A program as it starts, with new data.
    fn enters(&mut self, id: usize, commarea: Option<Range<usize>>, then: BlockId) -> Result1<Frame<'a>> {
        self.entered(id)?;
        self.there_by[id] = Some(ByName::Own);
        let base = self.load(id)?;
        let length = commarea.as_ref().map_or(0, |c| c.len() as i128);
        self.eib_number("EIBCALEN", length);
        let has_commarea = self.programs[id].cics.as_ref().is_some_and(|c| c.has_commarea);
        let parameters = if has_commarea { vec![commarea] } else { Vec::new() };
        Ok(Frame { program: id, base, parameters, returning: None, performs: Vec::new(), ends: Default::default(), then, declarative: None, copies: Vec::new(), object: None, local: base, saved: Default::default(), again: None, given_null: Vec::new(), omitted_values: Vec::new(), first_returned: None, held: Vec::new(), invoke_held: Vec::new(), has_given_code: false, altered: None })
    }

    fn transfer(&mut self, c: &'a Cics) -> Done<Next> {
        let channel = self.channel_for(c, "CHANNEL", false)?;
        let commarea = self.commarea(c)?;
        self.commarea_is_defined(c, &commarea)?;
        let Some(id) = self.program_for(c)? else {
            // It does not come back here, but where it would go.
            return Ok(Next::To(self.comes_back()?));
        };
        let Some(level) = self.cics.levels.len().checked_sub(1) else { return wrong("XCTL in a program which CICS did not start") };
        Ok(Next::To(Some(self.restarts_level(level, id, channel, commarea)?)))
    }

    /// The programs of the link level leave, and it starts again with another one, which gets
    /// the channel and the COMMAREA: as XCTL, or HANDLE ABEND PROGRAM.
    fn restarts_level(&mut self, level: usize, id: usize, channel: Option<u64>, commarea: Option<Range<usize>>) -> Result1<BlockId> {
        let invoked_by = self.program_of(level);
        let (depth, start) = (self.cics.levels[level].depth, self.cics.levels[level].start);
        self.unwind(depth);
        self.cics.left(depth);
        self.cics.state.handles.retain(|h| h.depth < depth);
        // The channels of the program are gone, but the one which it passes.
        self.leave_channels(level, channel);
        self.cics.levels[level].channel = channel;
        // The one which the program got stays where it is, so that the one before
        // gets what is put into it.
        let is_same = commarea == self.cics.levels[level].commarea;
        let copy = commarea.clone().filter(|_| !is_same).map(|c| (self.unknown.taken(&c), self.memory.during(STORAGE, || self.memory[c].to_vec())));
        self.give_up_memory(start);
        let commarea = match copy {
            Some((taken, copy)) => {
                // What GETMAIN gave can be there after the start.
                let at = self.memory.len();
                self.memory.extend(&copy);
                self.unknown.put(&taken, at..at + copy.len());
                Some(at..at + copy.len())
            }
            None => commarea,
        };
        self.loaded = self.programs.iter().map(|_| None).collect();
        self.there_by = vec![None; self.programs.len()];
        self.externals.clear();
        let then = self.current.then;
        self.current = self.enters(id, commarea.clone(), then)?;
        let l = &mut self.cics.levels[level];
        (l.commarea, l.invoked_by) = (commarea, invoked_by);
        self.tell_addresses()?;
        Ok(self.programs[id].entry)
    }

    fn returns(&mut self, c: &Cics) -> Done<Next> {
        self.return_command(c)?;
        Ok(Next::To(self.comes_back()?))
    }

    /// The program which LINK started is done, or the task. Gives where the one
    /// before goes on.
    fn comes_back(&mut self) -> Result1<Option<BlockId>> {
        let Some(level) = self.cics.levels.last() else { return wrong("the program was not started by CICS") };
        let (depth, command) = (level.depth, level.command);
        self.unwind(depth);
        let Some(c) = command else { return Ok(None) };
        let then = self.current.then;
        self.unwind(depth - 1);
        self.begins(c)?;
        self.ends(c, "NORMAL", 0)?;
        Ok(Some(then))
    }

    /// For GOBACK and the like: the same, if it is in the program which LINK
    /// started.
    pub(crate) fn leaves_level(&mut self) -> Result1<Option<BlockId>> {
        let is_it = self.cics.levels.last().is_some_and(|l| l.command.is_some() && l.depth == self.callers.len());
        if is_it { self.comes_back() } else { Ok(None) }
    }

    /// Gives up all programs which were called after the one with so many before
    /// it. The frames of a link level which goes are dropped with it: what they have of the
    /// GO TOs which ALTER changed is not that of the level which stays, also where that one
    /// has the same program loaded.
    fn unwind(&mut self, depth: usize) {
        let leaving = self.cics.levels.iter().find(|l| l.depth > depth).map_or(usize::MAX, |l| l.depth);
        while let Some(l) = self.cics.levels.pop_if(|l| l.depth > depth) {
            (self.loaded, self.there_by, self.externals) = (l.loaded, l.there_by, l.externals);
            self.leave_channels(self.cics.levels.len(), None);
            self.give_up_memory(l.start);
            self.eib_number("EIBCALEN", l.length);
        }
        while self.callers.len() > depth {
            let at = self.callers.len();
            let left = std::mem::replace(&mut self.current, self.callers.pop().expect("there are more"));
            if at < leaving {
                if let (Some(altered), Some(loaded)) = (&left.altered, self.loaded.get_mut(left.program).and_then(|l| l.as_mut())) {
                    loaded.altered = altered.clone();
                }
            }
            // The frame of a GLOBAL declarative only looks at the storage of a call.
            if left.local != left.base && left.declarative.is_none() {
                self.for_calls -= self.programs[left.program].memory.len();
            }
        }
        self.cics.left(depth);
        self.came_back_to(depth);
    }

    // -- conditions and abends -----------------------------------------------

    /// Does what HANDLE CONDITION says, or else what CICS does by default.
    fn raises(&mut self, c: &Cics, condition: &'static str, then: BlockId) -> Result1<Option<BlockId>> {
        match self.raising(c, condition)? {
            Raise::To(to) => Ok(Some(to)),
            Raise::On => Ok(Some(then)),
            Raise::Abend(code, why) => self.abends(code, false, &why).map(Some),
        }
    }

    /// Goes to the label of HANDLE ABEND: that of the current program, or of those
    /// which started it by LINK. Without one the task ends.
    fn abends(&mut self, code: &str, cancels: bool, why: &str) -> Result1<BlockId> {
        match self.exit_for(code, cancels, why)? {
            (depth, Exit::Label(to)) => {
                self.unwind(depth);
                Ok(to)
            }
            // "The exit code then executes as an extension of the abending task, and runs at the same
            // level as the program that issued the HANDLE ABEND command that activated the exit"
            // ("How it works: Abend exit code"), with "the COMMAREA of the program that issued the
            // HANDLE ABEND command" ("HANDLE ABEND").
            (depth, Exit::Program(name)) => {
                let Some((id, _)) = self.program_named(&name) else {
                    return wrong(format!("not supported: HANDLE ABEND PROGRAM('{name}'), which is not among the sources, after the abend {code}: {why}"));
                };
                let level = self.cics.levels.iter().rposition(|l| l.depth <= depth).expect("the program is in a level");
                let (channel, commarea) = (self.cics.levels[level].channel, self.cics.levels[level].commarea.clone());
                let entry = self.restarts_level(level, id, channel, commarea)?;
                let depth = self.cics.levels[level].depth;
                self.cics.state.entered_exit(depth, name);
                Ok(entry)
            }
        }
    }
}

impl<'a> Executes for Machine<'a> {
    type Parts = InProgram;
    type At = usize;

    fn characters(&self, name: &Operand, longest: usize) -> Result1<Vec<u8>> {
        Machine::characters(self, name, longest)
    }

    fn number(&self, n: &Expression) -> Result1<Decimal> {
        self.evaluate(n)
    }

    fn set_count(&mut self, n: &Expression, value: Decimal) -> Result1<()> {
        match n {
            Expression::Item(p) => Executes::set_number(self, p, value),
            _ => Ok(()),
        }
    }

    fn area_size(&self, a: &Argument) -> Result1<usize> {
        Ok(self.range(&a.place)?.len())
    }

    fn area_at(&self, a: &Argument, length: usize) -> Result1<(usize, usize)> {
        let mut a = a.clone();
        // The rest may be missing, as for DFHCOMMAREA with the length EIBCALEN.
        if a.place.cut.is_none() && a.place.part.is_none() {
            a.place.size = a.place.size.min(length);
        }
        let start = self.range(&a.place)?.start;
        let end = self.argument_range(&a)?.end;
        Ok((start, end.saturating_sub(start)))
    }

    fn target<'t>(&'t self, p: &'t Place) -> Target<'t> {
        Target { name: &p.name, kind: &p.kind, size: p.size }
    }

    fn target_at(&self, p: &Place) -> Result1<(usize, usize)> {
        let range = self.range(p)?;
        Ok((range.start, range.len()))
    }

    /// What CICS puts there is not undefined any more, as with `bytes_mut`.
    fn set_number(&mut self, p: &Place, value: Decimal) -> Result1<()> {
        self.defines(&self.range(p)?);
        self.put(p, value, false, false)
    }

    fn bytes(&self, at: usize, length: usize) -> &[u8] {
        self.memory.during(STORAGE, || &self.memory[at..at + length])
    }

    /// Exactly the bytes sent, which can go on past the item (FROM with FROMLENGTH).
    fn sent(&self, a: &Argument, at: usize, length: usize) -> Result1<()> {
        self.undefined.check(at..at + length, &a.place.name, &self.programs[self.current.program].unspecified).map_err(Problem::Text)?;
        self.check_known_at(&(at..at + length), &a.place.name)
    }

    /// What CICS puts there is known and not undefined any more, and only that (`undefined::end_forgotten`).
    fn bytes_mut(&mut self, at: usize, length: usize) -> &mut [u8] {
        self.defines(&(at..at + length));
        &mut self.memory[at..at + length]
    }

    fn eib_bytes(&mut self) -> &mut [u8] {
        let start = self.cics.eib.expect("the task was started");
        &mut self.memory[start..start + EIB_SIZE]
    }

    fn time(&self) -> Result1<Now> {
        Machine::time(self)
    }

    fn description(&self) -> Option<&Description> {
        self.described.as_ref().map(|d| &*d.description)
    }

    fn delay(&mut self, seconds: u64) {
        if let Some(d) = &self.described {
            d.time.delayed.set(d.time.delayed.get() + seconds);
        }
    }

    fn state_mut(&mut self) -> &mut State {
        &mut self.cics.state
    }

    /// SET: what CICS puts there is not undefined any more, as with `bytes_mut`.
    fn put_pointer(&mut self, p: &Place, address: u64) -> Result1<()> {
        self.defines(&self.range(p)?);
        self.put_address(p, address)
    }

    fn pointer_in(&self, p: &Place) -> Result1<u64> {
        self.check_known(&[p])?;
        self.address(&Address::In(p.clone()))
    }

    fn address_of(&self, a: &Argument) -> Result1<u64> {
        self.address(&Address::Of(a.place.clone()))
    }

    fn get_storage(&mut self, size: u128) -> Option<(usize, u64)> {
        let (block, address) = self.new_storage(Decimal::new(size as i128, 0))?;
        self.cics.task_storage.insert(block.start);
        Some((block.start, address))
    }

    fn free_storage(&mut self, address: u64) -> bool {
        let is_storage = self.memory_at(address, "it").is_ok_and(|r| self.cics.task_storage.contains(&r.start));
        is_storage && self.give_back(address).is_some()
    }

    fn commarea_address(&self) -> Result1<Option<u64>> {
        let commarea = self.cics.levels.last().and_then(|l| l.commarea.clone()).filter(|r| !r.is_empty());
        commarea.map(|r| self.address_at(r.start, "DFHCOMMAREA")).transpose()
    }

    fn eib_address(&self) -> Result1<u64> {
        self.address_at(self.eib()?, EIB)
    }

    fn is_item(&self, n: &Expression) -> bool {
        matches!(n, Expression::Item(_))
    }

    fn state(&self) -> &State {
        &self.cics.state
    }

    fn out(&mut self) -> &mut dyn Write {
        &mut *self.out
    }

    fn ends_sql_unit(&mut self, rolls_back: bool) {
        self.ends_unit(rolls_back);
    }

    fn dli_syncs(&mut self, rolls_back: bool) -> Result1<()> {
        crate::description::dli::exec::Units::dli_sync_point(self, rolls_back)
    }

    fn is_eib_used(&self, field: &str) -> bool {
        Machine::is_eib_used(self, field)
    }

    fn taken(&mut self) -> Option<(&Description, &mut Taken)> {
        self.described.as_mut().map(|d| (&*d.description, &mut d.taken))
    }

    fn map_fields(&self, a: &Argument) -> Result1<Vec<String>> {
        self.fields(a.place.area, &a.place.name, self.range(&a.place)?)
    }

    fn item_named(&self, name: &ItemName) -> Result1<(usize, usize, Kind)> {
        let (_, d, range) = self.named(name)?;
        Ok((range.start, range.len(), (*d.kind).clone()))
    }

    fn link_level(&self) -> Option<usize> {
        self.cics.levels.len().checked_sub(1)
    }

    fn depth(&self) -> usize {
        self.callers.len()
    }

    fn is_nested(&self) -> bool {
        self.programs[self.current.program].parent.is_some()
    }

    fn level_depths(&self) -> Vec<usize> {
        self.cics.levels.iter().map(|l| l.depth).collect()
    }

    fn program_of(&self, level: usize) -> String {
        let depth = self.cics.levels[level].depth;
        let frame = self.callers.get(depth).unwrap_or(&self.current);
        self.programs[frame.program].name.clone()
    }

    fn invoked_by(&self, level: usize) -> String {
        self.cics.levels[level].invoked_by.clone()
    }

    fn program_named(&self, name: &str) -> Option<(usize, bool)> {
        let found = self.programs.iter().position(|p| p.parent.is_none() && p.name.eq_ignore_ascii_case(name))?;
        Some((found, self.programs[found].cics.is_some()))
    }

    fn source_encoding(&self) -> Option<&str> {
        self.programs[self.current.program].source_encoding.as_deref()
    }

    fn delayed(&self) -> u64 {
        self.described.as_ref().map_or(0, |d| d.time.delayed.get())
    }

    fn time_now(&self) -> Result1<Now> {
        Machine::time_now(self)
    }

    fn current_channel(&self) -> Option<u64> {
        self.link_level().and_then(|l| self.cics.levels[l].channel)
    }

    fn copy_storage(&mut self, size: u128) -> Option<(usize, u64)> {
        let (block, address) = self.new_storage(Decimal::new(size as i128, 0))?;
        self.cics.copies.insert(block.start);
        Some((block.start, address))
    }

    fn give_back_copy(&mut self, address: u64) {
        self.give_back(address);
    }

    fn program_uses(&self, field: &str) -> bool {
        self.programs[self.current.program].cics.as_ref().is_some_and(|a| a.uses.contains(&field))
    }
}

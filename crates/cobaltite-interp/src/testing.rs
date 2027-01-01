//! [MF] What `cobaltite test`, the runner of the Micro Focus Unit Testing Framework, needs of the
//! interpreter: calls of the entry points of the first program, one after the other in the same
//! run, and the library routines which tell that a test case failed (the unit test routines,
//! GUID-D6AC86CD of Visual COBOL 11.0).

use cobaltite_ir::{Argument, Expression, Passing, Position, Program, Returning};
use cobaltite_runtime::library::{text_up_to, End};

use crate::memory::STORAGE;
use crate::{start, At, Coverage, Failure, Frame, Machine, Problem, Result1, World};

/// How a call which the runner made ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    /// The program came back, with this RETURN-CODE.
    Back(i32),
    /// STOP RUN ended the run, with this RETURN-CODE.
    Stopped(i32),
}

/// What [`run_entries`] gave.
#[derive(Debug)]
pub struct Called {
    /// For the main entry point of the first program, and then each entry point which was called,
    /// in this order.
    pub came: Vec<Came>,
    /// What failed, after which nothing more was called.
    pub failure: Option<Failure>,
    /// The messages of MFU_ASSERT_FAIL and the other unit test routines, each with the number of
    /// the call in `came` during which it came.
    pub asserted: Vec<(usize, Vec<u8>)>,
}

/// Executes the first program, and then calls these of its entry points, one after the other,
/// as long as none fails and STOP RUN does not end the run. An entry point can only be called
/// after the main entry point was (HRPGRHPROG03 of Visual COBOL 11.0). Its WORKING-STORAGE stays
/// as the calls before left it.
pub fn run_entries<'a>(programs: &'a [Program], world: World<'a>, entries: &[&str]) -> Called {
    entries_run(programs, world, entries, None)
}

/// As [`run_entries`], counting coverage in all the calls, added to what `coverage` has, as
/// [`run_counted`](crate::run_counted) does for a run. The programs have to be lowered with
/// [`coverage`](cobaltite_ir::Options::coverage).
pub fn run_entries_counted<'a>(programs: &'a [Program], world: World<'a>, entries: &[&str], coverage: &'a mut Coverage) -> Called {
    coverage.fit(programs);
    entries_run(programs, world, entries, Some(coverage))
}

fn entries_run<'a>(programs: &'a [Program], world: World<'a>, entries: &[&str], coverage: Option<&'a mut Coverage>) -> Called {
    let mut called = Called { came: Vec::new(), failure: None, asserted: Vec::new() };
    let mut m = match start(programs, world) {
        Ok(m) => m,
        Err(f) => {
            called.failure = Some(f);
            return called;
        }
    };
    m.coverage = coverage;
    m.unit_test = true;
    let mut result = m.run();
    for name in entries.iter().map(Some).chain([None]) {
        called.asserted.extend(std::mem::take(&mut m.asserted).into_iter().map(|a| (called.came.len(), a)));
        match result {
            Ok(code) if m.has_stopped => {
                called.came.push(Came::Stopped(code));
                break;
            }
            Ok(code) => called.came.push(Came::Back(code)),
            Err(f) => {
                called.failure = Some(f);
                break;
            }
        }
        let Some(name) = name else { break };
        result = match programs[0].entries.iter().position(|e| e.name == *name) {
            Some(k) => m.called_by_runner(k),
            None => Err(Failure::Program { program: 0, position: Position::default(), text: format!("{} has no entry point {name}", programs[0].name) }),
        };
    }
    if let Err(f) = m.finish(Ok(0)) {
        called.failure.get_or_insert(f);
    }
    called
}

impl Machine<'_> {
    /// The first program, called again at its entry point `entry` by what runs the tests, which passes no arguments.
    fn called_by_runner(&mut self, entry: usize) -> Result<i32, Failure> {
        let base = self.load(0).map_err(|p| p.at(0, &Position::default()))?;
        self.current = Frame { program: 0, base, parameters: Vec::new(), returning: None, performs: Vec::new(), ends: Default::default(), then: 0, declarative: None, copies: Vec::new(), object: None, local: base, saved: Default::default(), again: None, given_null: Vec::new(), omitted_values: Vec::new(), first_returned: None, held: Vec::new(), invoke_held: Vec::new(), has_given_code: false, altered: None };
        (self.given, self.has_stopped) = (None, false);
        self.tell_addresses_at(Some(entry), &[]).map_err(|p| p.at(0, &Position::default()))?;
        self.run_at(self.programs[0].entries[entry].start)
    }

    /// CALL of a unit test routine (GUID-D6AC86CD of Visual COBOL 11.0). Gives whether it was one.
    pub(crate) fn call_unit_test(&mut self, name: &str, arguments: &[Argument], returning: Option<&Returning>) -> Result1<bool> {
        let Some(routine) = cobaltite_runtime::unit_test::routine(name) else { return Ok(false) };
        self.eib_outside(name, false, arguments)?;
        let fail = |text: String| Err(Problem::Text(text));
        let Some(with_length) = routine.with_length else { return fail(routine.not_run()) };
        if !self.unit_test {
            return fail(routine.outside());
        }
        self.returning_from(name, returning)?;
        let args: Vec<&Argument> = arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).collect();
        if args.len() != routine.count() || arguments.len() != routine.count() {
            return fail(routine.wrong_count(arguments.len()));
        }
        if !matches!(args[0].passing, Passing::Reference) {
            return fail(routine.not_by_reference());
        }
        let range = self.range(&args[0].place)?;
        let message = if with_length {
            // msg-len, binary-long, by value.
            if !matches!(args[1].passing, Passing::Value(_)) {
                return fail(routine.not_by_value());
            }
            self.argument_bytes(self.range(&args[1].place)?, &args[1].place.name).map_err(Problem::Text)?;
            let length = self.memory.during(STORAGE, || self.evaluate(&Expression::Item(args[1].place.clone())))?.to_integer();
            let Some(length) = length.and_then(|n| usize::try_from(n).ok()) else { return fail(routine.not_a_length()) };
            if length > range.len() {
                return fail(routine.too_long(length, range.len(), &args[0].place.name));
            }
            self.argument_bytes(range.start..range.start + length, &args[0].place.name).map_err(Problem::Text)?
        } else {
            let read = |from: usize, count: usize| self.argument_bytes(range.start + from..range.start + from + count, &args[0].place.name);
            let known = |from: usize, most: usize| self.known_argument_bytes(range.start + from..range.start + from + most);
            let mut bytes = text_up_to(End::Null, range.len(), &read, &known, &|b| vec![true; b.len()]).map_err(Problem::Text)?;
            if bytes.pop() != Some(0) {
                return fail(routine.no_null(&args[0].place.name));
            }
            bytes
        };
        self.asserted.push(message);
        Ok(true)
    }
}

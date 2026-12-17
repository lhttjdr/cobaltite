//! [MF] What `cobaltite test`, the runner of the Micro Focus Unit Testing Framework, needs of the
//! interpreter: calls of the entry points of the first program, one after the other in the same
//! run, and the library routines which tell that a test case failed (the unit test routines,
//! GUID-D6AC86CD of Visual COBOL 11.0).

use cobaltite_ir::{Argument, Expression, Passing, Position, Program};

use crate::{start, At, Failure, Frame, Machine, Problem, Result1, World};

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
    let mut called = Called { came: Vec::new(), failure: None, asserted: Vec::new() };
    let mut m = match start(programs, world) {
        Ok(m) => m,
        Err(f) => {
            called.failure = Some(f);
            return called;
        }
    };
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
        result = match programs[0].entries.iter().find(|e| e.name == *name) {
            Some(e) => m.called_by_runner(e.start),
            None => Err(Failure::Program { program: 0, position: Position::default(), text: format!("{} has no entry point {name}", programs[0].name) }),
        };
    }
    if let Err(f) = m.finish(Ok(0)) {
        called.failure.get_or_insert(f);
    }
    called
}

impl Machine<'_> {
    /// The first program, called again at an entry point by what runs the tests.
    fn called_by_runner(&mut self, at: cobaltite_ir::BlockId) -> Result<i32, Failure> {
        let base = self.load(0).map_err(|p| p.at(0, &Position::default()))?;
        self.current = Frame { program: 0, base, parameters: Vec::new(), returning: None, performs: Vec::new(), then: 0, declarative: None, copies: Vec::new(), object: None, local: base, saved: Vec::new(), again: None };
        (self.given, self.has_stopped) = (None, false);
        self.tell_addresses().map_err(|p| p.at(0, &Position::default()))?;
        self.run_at(at)
    }

    /// CALL of a unit test routine (GUID-D6AC86CD of Visual COBOL 11.0). Gives whether it was one.
    pub(crate) fn call_unit_test(&mut self, name: &str, arguments: &[Argument]) -> Result1<bool> {
        let routine = name.to_uppercase();
        let with_length = match routine.as_str() {
            // MFU_ASSERT_FAIL (GUID-4F11D926), and MFUFMSG for names of eight characters (GUID-7412461D).
            "MFU_ASSERT_FAIL" | "MFUFMSG" => true,
            // With a message which ends with a null: MFU_ASSERT_FAIL_Z (GUID-E42A30E9), MFUFMSGZ
            // (GUID-655B7E7E).
            "MFU_ASSERT_FAIL_Z" | "MFUFMSGZ" => false,
            // For data-driven tests, which are not run (GUID-232346CA, GUID-80E9EDC2).
            "MFU_GET_FILE" | "MFUGETF" => return Err(Problem::Text(format!("not supported: CALL \"{routine}\", which loads a file for data-driven tests, which `cobaltite test` does not run"))),
            _ => return Ok(false),
        };
        if !self.unit_test {
            return Err(Problem::Text(format!("not supported: CALL \"{routine}\" outside `cobaltite test`, as the pages tell only what it does in a test case which the Micro Focus Unit Testing Framework runs (GUID-D6AC86CD)")));
        }
        let args: Vec<&Argument> = arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).collect();
        let count = if with_length { 2 } else { 1 };
        if args.len() != count || arguments.len() != count {
            return Err(Problem::Text(format!("CALL \"{routine}\" needs {count} argument{}, not {}", if count == 1 { "" } else { "s" }, arguments.len())));
        }
        if !matches!(args[0].passing, Passing::Reference) {
            return Err(Problem::Text(format!("CALL \"{routine}\" takes the message by reference")));
        }
        let range = self.range(&args[0].place)?;
        let message = if with_length {
            // msg-len, binary-long, by value.
            if !matches!(args[1].passing, Passing::Value(_)) {
                return Err(Problem::Text(format!("CALL \"{routine}\" takes the length of the message by value")));
            }
            let length = self.evaluate(&Expression::Item(args[1].place.clone()))?.to_integer();
            let length = length.and_then(|n| usize::try_from(n).ok()).ok_or_else(|| Problem::Text(format!("CALL \"{routine}\": the length of the message is not a number of 0 or more")))?;
            if length > range.len() {
                return Err(Problem::Text(format!("CALL \"{routine}\": the length {length} is more than the {} bytes of {}", range.len(), args[0].place.name)));
            }
            self.memory[range.start..range.start + length].to_vec()
        } else {
            let bytes = &self.memory[range.clone()];
            let Some(end) = bytes.iter().position(|&b| b == 0) else {
                return Err(Problem::Text(format!("CALL \"{routine}\": {} has no null, which ends the message", args[0].place.name)));
            };
            bytes[..end].to_vec()
        };
        self.asserted.push(message);
        Ok(true)
    }
}

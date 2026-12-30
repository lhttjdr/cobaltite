//! [MF] CALL of the unit test routines of the Micro Focus Unit Testing Framework (GUID-D6AC86CD of
//! Visual COBOL 11.0) in a test suite which `cobaltite test --java` runs, with the checks of the
//! interpreter, in their order, and with what it says (`cobaltite_runtime::unit_test`). The
//! messages are kept by `CobolUnit`, whose `run` runs the test case for the driver, [`driver`].

use cobaltite_ir::{Expression, Operand, Passing};
use cobaltite_runtime::unit_test::Routine;

use crate::calls::Call;
use crate::numbers::Type;
use crate::statements::Reach;
use crate::syntax::Result;
use crate::texts::quoted;
use crate::Translator;

impl<'a> Translator<'a> {
    pub(crate) fn call_unit_routine(&mut self, routine: &Routine, call: &Call<'a>) -> Result<Reach> {
        if !self.world.unit_test {
            // Only the runner calls a test case, in which the routines are (GUID-D6AC86CD).
            return self.no(routine.outside().trim_start_matches("not supported: "));
        }
        // What the interpreter finds wrong when it executes the CALL.
        let fails = |t: &mut Self, text: String| -> Result<Reach> {
            t.method.line(format!("throw new IllegalStateException({});", crate::encoded::quoted_text(&text)));
            Ok(Reach::No)
        };
        let Some(with_length) = routine.with_length else { return fails(self, routine.not_run()) };
        if let Some(text) = self.returning_from(routine.name, call.returning) {
            return fails(self, text);
        }
        let arguments = call.arguments;
        let args: Vec<&cobaltite_ir::Argument> = arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).collect();
        if args.len() != routine.count() || arguments.len() != routine.count() {
            return fails(self, routine.wrong_count(arguments.len()));
        }
        if !matches!(args[0].passing, Passing::Reference) {
            return fails(self, routine.not_by_reference());
        }
        if with_length && !matches!(args[1].passing, Passing::Value(_)) {
            return fails(self, routine.not_by_value());
        }
        self.looks_of_routine(&call.without_returning())?;
        let name = quoted(routine.name.as_bytes());
        if !with_length {
            let message = self.arguments_of_library(routine.name, call, &args[..1])?;
            self.method.line(format!("CobolUnit.sayZ({name}, {message});"));
            return Ok(Reach::Yes);
        }
        let Passing::Value(length) = &args[1].passing else { unreachable!("another one ended the run") };
        let length = match length {
            Operand::Number(n, _) => match n.to_integer().filter(|n| *n >= 0) {
                Some(n) => format!("{n}L"),
                None => return fails(self, routine.not_a_length()),
            },
            Operand::Item(p) => {
                let n = self.number(&Expression::Item(p.clone()))?;
                if n.scale != 0 || n.kind == Type::Big {
                    return self.no(format!("CALL \"{}\" with the length of the message in {}, which is not an integer of 18 digits or fewer", routine.name, p.name));
                }
                format!("(long) {}", n.code)
            }
            _ => return self.no(format!("CALL \"{}\" with the length of the message which is not a number", routine.name)),
        };
        let message = self.arguments_of_library(routine.name, call, &args[..1])?;
        self.method.line(format!("CobolUnit.say({name}, {message}, {length});"));
        Ok(Reach::Yes)
    }
}

/// The name of the class which runs a test case of the suite.
pub const DRIVER: &str = "CobaltiteUnitTest";

/// The class which runs a test case of the suite, the first program of `world`: with
/// the numbers of the entry points to call after the program, as `cobaltite test --java` gives
/// them, as `CobolUnit.run` tells.
pub(crate) fn driver(world: &crate::calls::World, uses_files: bool) -> crate::Class {
    let (class, program) = (&world.classes[0], world.all[0].1);
    let is_counted = world.sharing.running.is_counted(0);
    let rule = program.rules.invalid_zoned;
    let mut lines = vec![
        "/** [MF] Runs a test case of the test suite, as the test runner of the Micro Focus Unit Testing Framework calls it (GUID-E3D17BF8, GUID-E6B7EBE0). */".to_string(),
        format!("public final class {DRIVER} {{"),
        "    public static void main(String[] args) {".into(),
        format!("        Cobol.readsLowBits = {};", rule == cobaltite_runtime::InvalidZoned::LowFourBits),
    ];
    if rule == cobaltite_runtime::InvalidZoned::Error163 {
        lines.push("        Cobol.stopsWith163 = true;".into());
    }
    lines.extend(crate::Translator::rules_of_numbers(world, 0));
    lines.extend(crate::letters::start(world, 0));
    if program.rules.rounds_moved_floats {
        lines.push("        Cobol.nearestFloats = true;".into());
    }
    // CALL "SQLROWIDGET": only then does the JDBC driver ask for the ROWIDs of INSERT and UPDATE.
    let uses_rowid = program.blocks.iter().any(|b| {
        matches!(&b.end, cobaltite_ir::End::Call { program: cobaltite_ir::Operand::Text(name), .. }
            if crate::sql::sqllib_routine(program, name).as_deref() == Some("SQLROWIDGET"))
    });
    if uses_rowid {
        lines.push("        CobolSql.rowidUsed = true;".into());
    }
    lines.push(format!("        {class} program = {class}.program;"));
    // For "active" of an entryCallback with its name (clentr01).
    if world.calls_back {
        lines.push("        Cobol.Objects.running(program, 0);".into());
    }
    let enter = match (program.entries.is_empty(), is_counted) {
        (true, _) => "entry -> { throw new IllegalArgumentException(\"no entry point \" + entry); }".to_string(),
        (false, true) => format!("entry -> Cobol.counted(\"{class}\", () -> program.enterAt(entry))"),
        (false, false) => "program::enterAt".to_string(),
    };
    // What the call gives back: the system area, else RETURN-CODE (HRLHLHPDF907).
    let cast = if program.return_code.size == 8 { "(int) " } else { "" };
    let marks = |code: String, marks: &str| if program.follows_statuses { format!("Cobol.told({code}, program.{marks})") } else { code };
    let code = match crate::calls::gives(program) {
        true => marks("(int) program.systemArea()".to_string(), crate::library::AREA_MARKS),
        false => marks(format!("{cast}program.returnCode"), crate::library::CODE_MARKS),
    };
    let end = if uses_files { "CobolFile::closeAll" } else { "() -> { }" };
    // [MF] The file handler configuration file, as in the main of a program (HRFLRHEXFH0P). The program itself refuses
    // the variable COBFSTATCONV before its first statement (HRCDRHCDIR1W).
    let run = match (crate::files::reads_handler_file(world, 0, true), is_counted) {
        (Some(reads), false) => format!("() -> {{ {reads} program.run(); }}"),
        (Some(reads), true) => format!("() -> {{ {reads} Cobol.counted(\"{class}\", program::run); }}"),
        (None, false) => "program::run".to_string(),
        (None, true) => format!("() -> Cobol.counted(\"{class}\", program::run)"),
    };
    lines.push(format!("        CobolUnit.run(args, {run}, {enter}, () -> {code}, {end});"));
    lines.push("    }".into());
    lines.push("}\n".into());
    crate::Class {
        table: String::new(),
        name: DRIVER.into(),
        source: lines.join("\n"),
        notes: Vec::new(),
        uses_files: false,
        uses_keys: false,
        uses_sort: false,
        uses_floats: false,
        uses_functions: false,
        uses_unit_test: true,
        uses_sql: false,
        uses_markup: false,
        uses_library: false,
    }
}

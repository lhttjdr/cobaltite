//! The number which a run gives the system when an error ends it (design/exit-status.md): 255 for a run-time error of Micro Focus
//! on UNIX, 32 on Windows (emrunt, 4.2.6 "Return-code Values", Server Express 2.0; RC 9583), and 3 for everything else, as what
//! Cobaltite does not do. The interpreter and compiled programs share it; Java has the same in `Cobol.error` and `Cobol.status`.
//!
//! A failure is a run-time error only where its place says so, by [`error`], [`fault_text`] or [`io_text`]. A place which does not
//! keeps 3, so nothing gets a new number by its words.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::io;

use cobaltite_rules::{RunRules, Surroundings};

use crate::Fault;

/// The number of an error which is none of the program, or of a program of another dialect: ours, as no page has one.
pub const OURS: i32 = 3;

/// How many texts are kept. Closing the files after an error makes some too, and a program can go on after others.
const MOST_TEXTS: usize = 256;

thread_local! {
    static OF_ERRORS: Cell<i32> = const { Cell::new(OURS) };
    static TEXTS: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) };
}

/// A run starts, and its first program is not entered yet: an error is that of nothing which was executed.
pub fn begins() {
    OF_ERRORS.set(OURS);
    TEXTS.with_borrow_mut(VecDeque::clear);
}

/// The first program of the run is entered, which has these rules: from here on a run-time error has its number. `windows` is
/// the platform of the rules, and without one it is that of the host.
pub fn enters(rules: &RunRules, windows: Option<bool>) {
    let is_windows = windows.unwrap_or(cfg!(windows));
    OF_ERRORS.set(match rules.surroundings {
        Surroundings::MicroFocus if is_windows => 32,
        Surroundings::MicroFocus => 255,
        _ => OURS,
    });
}

/// The text of a run-time error, as it is. The run which it ends has the number of one.
pub fn error(text: String) -> String {
    TEXTS.with_borrow_mut(|texts| {
        // Once each, the last one made at the end.
        texts.retain(|t| *t != text);
        if texts.len() == MOST_TEXTS {
            texts.pop_front();
        }
        texts.push_back(text.clone());
    });
    text
}

/// The text of a limit of ours which a run-time error can have too, as a subscript whose check the program does not ask for: none from now on.
pub fn limit(text: String) -> String {
    TEXTS.with_borrow_mut(|texts| texts.retain(|t| *t != text));
    text
}

/// What a fault tells: a run-time error for a number which is none (163) and a division by zero (048).
pub fn fault_text(fault: &Fault) -> String {
    let text = fault.to_string();
    match fault {
        Fault::NotNumeric | Fault::DivisionByZero => error(text),
        _ => text,
    }
}

/// What an error of input or output tells: a run-time error if it is one of the system, as of a full disk.
pub fn io_text(e: &io::Error) -> String {
    let text = e.to_string();
    if e.raw_os_error().is_some() { error(text) } else { text }
}

/// The number for the system of a run which ends with this text. Of what several files lost, a line for each, the first one counts.
pub fn status(text: &str) -> i32 {
    let first = text.lines().next().unwrap_or_default();
    match TEXTS.with_borrow(|texts| texts.iter().any(|t| t == text || t == first)) {
        true => OF_ERRORS.get(),
        false => OURS,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::statements::{self, Reach, Within};
    use crate::{files, performs, pointer, sorting};

    fn rules(surroundings: Surroundings) -> RunRules {
        let run = cobaltite_rules::Rules::of(cobaltite_rules::Dialect::GnuCobol).run.complete().unwrap_or_else(|all| panic!("{all:?}"));
        RunRules { surroundings, ..run }
    }

    /// The text of each function which makes a run-time error.
    fn errors() -> Vec<String> {
        let within = Within { from: 0, to: 3, reach: Reach::Table };
        let mut all = vec![
            statements::not_a_number("N", b"1 2"),
            statements::cannot_get("N", b"1 2"),
            statements::occurrence(Some(5), 3, "E").unwrap_err(),
            statements::occurrence_of(None, 3, "F", false).unwrap_err(),
            statements::reached(4, 1, within, 5, 3, "E").unwrap_err(),
            statements::reference_part(9, Some(1), 5, 1, false, false, "A").unwrap_err(),
            statements::no_program("NOSUCH"),
            statements::chain_no_program("NOSUCH"),
            statements::called_again("S"),
            statements::missing_parameter("L"),
            statements::beyond_parameter("L", 9, 3),
            pointer::beyond_address("L", 9, 3),
            pointer::Addresses::<u8>::default().storage_at(0, "L").unwrap_err(),
            files::failed_text("opening", "F", Path::new("not supported: x"), *b"35", false),
            files::not_closed_text("F"),
            sorting::failed_text("opening", "F", *b"35", false),
            performs::too_deep(),
            performs::no_room_for_call("S"),
            fault_text(&Fault::NotNumeric),
            fault_text(&Fault::DivisionByZero),
            io_text(&io::Error::from_raw_os_error(28)),
        ];
        // What several files lost: a line for each.
        all.push(format!("{}\n{}", files::not_closed_text("G"), "not supported: closing the file F"));
        all
    }

    /// Texts which are none, though some have the words of one.
    fn others() -> Vec<String> {
        let within = |reach| Within { from: 0, to: 3, reach };
        vec![
            statements::reached(4, 1, within(Reach::Record), 5, 3, "E").unwrap_err(),
            statements::reached(4, 1, within(Reach::Assumed), 5, 3, "E").unwrap_err(),
            statements::occurrence_of(Some(5), 3, "E", false).unwrap_err(),
            format!("{} (UDT060)", statements::missing_parameter("L")),
            format!("not supported: closing the file F\n{}", files::not_closed_text("F")),
            "there is no program \"NOSUCH\", and nothing about it in the description of the input".into(),
            fault_text(&Fault::TooLarge),
            fault_text(&Fault::NoPower),
            fault_text(&Fault::UndefinedDivision),
            fault_text(&Fault::OutOfRange),
            io_text(&io::Error::other("not supported: closing the file F (UFI020)")),
            statements::called_again_with_pointers("S"),
            pointer::storage_gone("L"),
        ]
    }

    /// EXS-051 (emrunt 4.2.6, Server Express 2.0; RC 9583): each place which makes a run-time error, before the first program is entered, with
    /// Micro Focus on UNIX, on Windows and on the host, and with IBM.
    #[test]
    fn a_run_time_error_has_the_number_of_micro_focus_emrunt() {
        let all = |expected: i32| {
            for text in errors() {
                assert_eq!(status(&text), expected, "{text}");
            }
            for text in others() {
                assert_eq!(status(&text), OURS, "{text}");
            }
        };
        begins();
        all(3);
        for (windows, expected) in [(Some(false), 255), (Some(true), 32), (None, if cfg!(windows) { 32 } else { 255 })] {
            begins();
            enters(&rules(Surroundings::MicroFocus), windows);
            all(expected);
        }
        for other in [Surroundings::GnuCobol, Surroundings::None] {
            enters(&rules(other), Some(false));
            all(3);
        }
        // The next run knows nothing of those of this one.
        enters(&rules(Surroundings::MicroFocus), Some(false));
        let text = statements::no_program("NOSUCH");
        assert_eq!(status(&text), 255);
        begins();
        enters(&rules(Surroundings::MicroFocus), Some(false));
        assert_eq!(status(&text), 3);
    }

    /// Many errors which end nothing push out the oldest one, and not one which was made again.
    #[test]
    fn the_last_errors_are_kept() {
        begins();
        enters(&rules(Surroundings::MicroFocus), Some(false));
        let (first, again) = (error("first".into()), error("again".into()));
        for i in 0..MOST_TEXTS - 1 {
            error(format!("error {i}"));
            error(again.clone());
        }
        assert_eq!((status(&first), status(&again)), (3, 255));
    }

    /// EXS-065: a literal which prints the number of an error of Micro Focus stands in a place which makes a run-time error, or before the run
    /// (error 079). A new one without it is red here, and not found by a reader.
    #[test]
    fn each_error_number_in_the_sources_is_that_of_a_run_time_error() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut found = Vec::new();
        for folder in ["cobaltite-runtime", "cobaltite-interp", "cobaltite-native", "cobaltite-llvm", "cobaltite-description", "cobaltite-java"] {
            for entry in std::fs::read_dir(crates.join(folder).join("src")).unwrap() {
                let path = entry.unwrap().path();
                let name = format!("{folder}/{}", path.file_name().unwrap().to_string_lossy());
                // The registry of points quotes pages; its texts are refusals.
                if !path.is_file() || ["cobaltite-runtime/end_of_run.rs", "cobaltite-java/Unspecified.java"].contains(&&*name) {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                // Tests of the sources quote them.
                let text = text.split("#[cfg(test)]").next().unwrap();
                let numbered = |l: &str| ["(error ", "COBRT"].iter().any(|w| l.match_indices(w).any(|(at, w)| l[at + w.len()..].starts_with(|c: char| c.is_ascii_digit())));
                let lines = text.lines().map(str::trim).filter(|l| !l.starts_with("//") && !l.starts_with('*') && !l.starts_with("/*") && l.contains('"') && numbered(l));
                found.extend(lines.map(|l| (name.clone(), l.to_string())));
            }
        }
        // Where the number is made: `error163` and `number` are only parts of texts, whose functions EXS-051 and the rows call.
        let known = [
            ("cobaltite-runtime/configuration.rs", "error 079 (COBRT079"),
            ("cobaltite-runtime/statements.rs", "let number = if crate::number::stops_with_163()"),
            ("cobaltite-runtime/performs.rs", "error(format!(\"PERFORM nested too deeply"),
            ("cobaltite-java/Cobol.java", "return stopsWith163 ? "),
            ("cobaltite-java/Cobol.java", "System.err.println(\"PERFORM or CALL nested too deeply"),
            ("cobaltite-java/CobolSql.java", "String error = Cobol.stopsWith163 ? "),
        ];
        let unknown: Vec<_> = found.iter().filter(|(file, line)| !known.iter().any(|(f, l)| file == f && line.contains(l))).collect();
        assert!(unknown.is_empty(), "an error number outside of a place which makes a run-time error (design/exit-status.md, section 3): {unknown:#?}");
        let unused: Vec<_> = known.iter().filter(|(f, l)| !found.iter().any(|(file, line)| file == f && line.contains(l))).collect();
        assert!(unused.is_empty(), "no longer there: {unused:?}");
        // Each user of the text of error 163 in Java makes a run-time error of it.
        let java = std::fs::read_to_string(crates.join("cobaltite-java/src/Cobol.java")).unwrap();
        for statement in java.split(';').filter(|s| s.contains("error163()") && !s.contains("private static String error163()")) {
            assert!(statement.contains("error(new ") || statement.contains("error(at("), "{statement}");
        }
        let sql = ["CobolSql.java", "CobolMarkup.java"].map(|f| std::fs::read_to_string(crates.join("cobaltite-java/src").join(f)).unwrap()).concat();
        for line in sql.lines().filter(|l| l.contains("notANumber(") && !l.contains("static String notANumber(")) {
            assert!(line.contains("Cobol.error(wrong("), "{line}");
        }
    }
}

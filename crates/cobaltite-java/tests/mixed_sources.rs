//! Programs of sources with different dialects, rules or encodings, translated together (T0372), as
//! `cobaltite java --project` translates the files of a project whose `[[override]]`s give them other
//! settings. Each source is analysed by its own dialect and lowered in its own encoding, as `cobaltite
//! run` does with each file; the rules of the whole run, `run.invalid-zoned` and `run.zoned-moves`, are
//! those of the program it starts with, as the interpreter takes them from the first program of the run
//! (`cobaltite_interp::run_in`). Each test runs the programs with the interpreter and in Java and compares
//! what they display, byte for byte.

mod common;

use cobaltite_semantics::Dialect;
use common::{interpreted_lowered, java_displayed, model_with};

/// A source with its dialect, rules in place of those of the dialect if it has some, and the encoding it is read in;
/// `None` for UTF-8.
struct Source {
    text: String,
    dialect: Dialect,
    encoding: Option<&'static str>,
    rules: Option<cobaltite_semantics::Rules>,
}

fn source(dialect: Dialect, encoding: Option<&'static str>, text: &str) -> Source {
    Source { text: text.to_string(), dialect, encoding, rules: None }
}

/// What `f` gives with the source encoding of the thread `encoding`, as when the source was read.
fn in_encoding<T>(encoding: Option<&str>, f: impl FnOnce() -> T) -> T {
    match encoding {
        Some(e) => common::with_encoding(e, f),
        None => f(),
    }
}

/// The model of each source, by its dialect or rules, read in its encoding.
fn models(sources: &[Source]) -> Vec<cobaltite_semantics::Model> {
    let options = |s: &Source| {
        let options = cobaltite_semantics::Options { encoding: s.encoding.map(str::to_string), ..cobaltite_semantics::Options::of(s.dialect) };
        match &s.rules {
            Some(rules) => cobaltite_semantics::Options { rules: rules.clone().into(), ..options },
            None => options,
        }
    };
    sources.iter().map(|s| in_encoding(s.encoding, || model_with(&s.text, options(s)))).collect()
}

/// The encodings of the sources, for `cobaltite_java::Options::encodings`.
fn encodings(sources: &[Source]) -> Vec<cobaltite_java::SourceEncoding> {
    sources.iter().map(|s| cobaltite_java::SourceEncoding { utf8: s.encoding.is_none(), name: s.encoding.unwrap_or("utf-8").to_string() }).collect()
}

/// The classes of the sources, translated together.
fn translated(sources: &[Source]) -> Result<Vec<cobaltite_java::Class>, Vec<String>> {
    let models = models(sources);
    let all: Vec<&cobaltite_semantics::Model> = models.iter().collect();
    let files = (0..sources.len()).map(common::source_name).collect();
    let options = cobaltite_java::Options { utf8: true, files, encodings: encodings(sources), ..Default::default() };
    cobaltite_java::translate(&all, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// The errors of sources which are refused together, each after the name of its source.
fn refused_in(sources: &[Source]) -> Vec<(String, String)> {
    let models = models(sources);
    let all: Vec<&cobaltite_semantics::Model> = models.iter().collect();
    let files = (0..sources.len()).map(common::source_name).collect();
    let options = cobaltite_java::Options { utf8: true, files, encodings: encodings(sources), ..Default::default() };
    let errors = cobaltite_java::translate(&all, options).err().unwrap();
    errors.into_iter().map(|e| (e.position.file.as_deref().unwrap_or_default().to_string(), e.text)).collect()
}

/// What the interpreter displays when the run starts with the first source: each lowered in its encoding.
fn interpreted(sources: &[Source]) -> String {
    let models = models(sources);
    let lower = |(m, s): (&cobaltite_semantics::Model, &Source)| {
        in_encoding(s.encoding, || cobaltite_ir::lower_debugging(m, cobaltite_ir::Options { utf8: s.encoding.is_none(), coverage: false }, false).unwrap())
    };
    interpreted_lowered(&cobaltite_ir::join(models.iter().zip(sources).map(lower).collect()))
}

/// Checks that Java, started with the class of the first source, displays what the interpreter does, and
/// gives that back.
fn check(what: &str, sources: &[Source]) -> String {
    let classes = translated(sources).unwrap_or_else(|e| panic!("{e:?}"));
    let ours = interpreted(sources);
    assert_eq!(java_displayed(what, &classes), ours, "{what}");
    ours
}

fn program(name: &str, data: &str, procedure: &str) -> String {
    common::source(name, data, procedure)
}

/// The length of a binary item of 2 digits, which depends on the dialect.
fn length_of_binary(name: &str, call: &str) -> String {
    program(name, "01 B PIC S9(2) COMP.\n01 N PIC 9(4).", &format!("MOVE FUNCTION LENGTH(B) TO N\nDISPLAY N\n{call}"))
}

/// Each source by its dialect: a binary item of 2 digits has 1 byte for Micro Focus (NOIBMCOMP, the default:
/// `storage.binary` of MF.toml) and 2 for IBM (a halfword), in the programs of one run. IBM calls Micro Focus here:
/// the other way the interpreter refuses the call, as the system area of a program of IBM has no known size there. The
/// interpreter executes each program by the rules of its own `ir::Program`; only `run.invalid-zoned` and `run.zoned-moves`
/// come from the first program of the run (cobaltite-interp lib.rs:252-253).
#[test]
fn each_source_by_its_dialect() {
    let sources = [
        source(Dialect::Ibm, None, &length_of_binary("MAIN", "CALL \"SUB\"\nSTOP RUN.")),
        source(Dialect::MicroFocus, None, &length_of_binary("SUB", "GOBACK.")),
    ];
    assert_eq!(check("mixed-dialects", &sources), "0002\n0001\n");
}

/// Each source in its encoding: a literal has the bytes of its characters in the encoding of its own source
/// (prnals 8.11 of Server Express 2.0), here Shift_JIS for the first and UTF-8 for the one it calls.
#[test]
fn each_source_in_its_encoding() {
    let shown = |name: &str, call: &str| program(name, "", &format!("DISPLAY \"日本\"\n{call}"));
    let sources = [
        source(Dialect::MicroFocus, Some("Shift_JIS"), &shown("MAIN", "CALL \"SUB\"\nSTOP RUN.")),
        source(Dialect::MicroFocus, None, &shown("SUB", "GOBACK.")),
    ];
    assert_eq!(check("mixed-encodings", &sources), "\u{93}\u{FA}\u{96}\u{7B}\n\u{E6}\u{97}\u{A5}\u{E6}\u{9C}\u{AC}\n");
}

/// An encoding which is not known is an error before anything is lowered.
#[test]
fn an_unknown_encoding_is_an_error() {
    let model = models(&[source(Dialect::MicroFocus, None, &program("MAIN", "", "STOP RUN."))]);
    let encodings = vec![cobaltite_java::SourceEncoding { utf8: false, name: "no-such-encoding".into() }];
    let made = cobaltite_java::translate(&[&model[0]], cobaltite_java::Options { encodings, ..Default::default() });
    let texts: Vec<String> = made.err().unwrap().into_iter().map(|e| e.text).collect();
    assert_eq!(texts, ["Unknown encoding: no-such-encoding"]);
}

/// A program of Micro Focus, which reads a number of USAGE DISPLAY whose characters are not all digits, and
/// moves one whose characters are digits to an item of characters.
const CALLED: &str = "01 G.\n    05 N PIC 99.\n01 R REDEFINES G PIC XX.\n01 X PIC XX.";
const CALLED_DOES: &str = "MOVE \"12\" TO R\nMOVE N TO X\nDISPLAY X\nMOVE \"1A\" TO R\nADD 1 TO N\nDISPLAY N\nGOBACK.";

/// The run reads numbers by the rule of the program it starts with (`run.invalid-zoned`), also in a program
/// of another dialect which it calls: GnuCOBOL reads the last four bits of each character (1A is 11), Micro
/// Focus ends the run with error 163 (HRRTRHRTSW0E, COBRT163; `run.invalid-zoned` of MF-run.toml), as the interpreter does with the first program of the
/// run.
#[test]
fn the_run_reads_numbers_by_the_program_it_starts_with() {
    let started_by = |dialect: Dialect| {
        [source(dialect, None, &program("MAIN", "", "CALL \"SUB\"\nSTOP RUN.")), source(Dialect::MicroFocus, None, &program("SUB", CALLED, CALLED_DOES))]
    };
    assert_eq!(check("run-rules-gc", &started_by(Dialect::GnuCobol)), "12\n12\n");
    assert_eq!(check("run-rules-mf", &started_by(Dialect::MicroFocus)), "12\nFAILED");
}

/// The run moves numbers of USAGE DISPLAY by the rule of the program it starts with (`run.zoned-moves`):
/// started by GnuCOBOL, which moves their characters, the program of Micro Focus checks them before its MOVE
/// (`zoned_move_guard`); started by Micro Focus, which moves their value, it does not.
#[test]
fn the_run_moves_numbers_by_the_program_it_starts_with() {
    let sub = |dialect: Dialect| {
        let classes = translated(&[source(dialect, None, &program("MAIN", "", "CALL \"SUB\"\nSTOP RUN.")), source(Dialect::MicroFocus, None, &program("SUB", CALLED, CALLED_DOES))]);
        classes.unwrap().into_iter().find(|c| c.name.eq_ignore_ascii_case("sub")).unwrap().source
    };
    assert!(sub(Dialect::GnuCobol).contains("(run.zoned-moves)"));
    assert!(!sub(Dialect::MicroFocus).contains("(run.zoned-moves)"));
}

/// A program which runs that start with programs of different rules for the whole run can reach is refused:
/// what it does depends on where the run started, as the interpreter takes those rules from the first program of the
/// run (cobaltite-interp lib.rs:252-253).
#[test]
fn a_program_of_runs_with_different_rules_is_refused() {
    let calls = |name: &str| program(name, "", "CALL \"SUB\"\nSTOP RUN.");
    let sources = [
        source(Dialect::GnuCobol, None, &calls("MAIN1")),
        source(Dialect::MicroFocus, None, &calls("MAIN2")),
        source(Dialect::GnuCobol, None, &program("SUB", "", "DISPLAY \"SUB\"\nGOBACK.")),
    ];
    let text = "not supported in Java: SUB can be called in a run which starts with MAIN1 and in one which starts with MAIN2, which have \
                different run.invalid-zoned and run.zoned-moves: a run has those of the program it starts with, as the interpreter does, \
                which the Java code of SUB cannot know";
    // Told of the source of SUB.
    assert_eq!(refused_in(&sources), [(common::source_name(2), text.to_string())]);
    // Started by programs with the same rules, it is translated.
    let same = [
        source(Dialect::GnuCobol, None, &calls("MAIN1")),
        source(Dialect::GnuCobol, None, &calls("MAIN2")),
        source(Dialect::MicroFocus, None, &program("SUB", "", "DISPLAY \"SUB\"\nGOBACK.")),
    ];
    assert_eq!(check("same-run-rules", &same), "SUB\n");
}

/// Programs which no program translated with them starts, as one with parameters which nobody calls: a program not
/// translated with them starts their runs, whose rules are not known, so they keep their own, and one which calls
/// another with other rules for the whole run is refused, as no run can have both (cobaltite-interp lib.rs:252-253).
#[test]
fn programs_started_from_elsewhere_need_the_same_rules_of_the_run() {
    let called = || program("B", "", "DISPLAY \"B\"\nGOBACK.");
    let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\nPROCEDURE DIVISION USING P.\n\
                  CALL \"B\"\nGOBACK.\n";
    let sources = [source(Dialect::MicroFocus, None, &called()), source(Dialect::GnuCobol, None, caller)];
    let text = "not supported in Java: A, whose runs start with a program which is not translated with it, can call B, which is \
                translated by other run.invalid-zoned and run.zoned-moves: a run has those of the program it starts with, as the \
                interpreter does, so that the two cannot be in one run";
    assert_eq!(refused_in(&sources), [(common::source_name(1), text.to_string())]);
    // With the same ones they are translated.
    assert!(translated(&[source(Dialect::GnuCobol, None, &called()), source(Dialect::GnuCobol, None, caller)]).is_ok());
}

/// [MF] A class whose inherited method is PRIVATE (UDT058, HRLHLHPDFX06), which only all classes of the run together
/// tell, is refused in its own source, the second one.
#[test]
fn what_all_classes_together_tell_has_its_source_udt058_hrlhlhpdfx06() {
    let class = |name: &str, above: &str, phrase: &str| {
        format!(
            "CLASS-ID. {name} INHERITS FROM {above}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {name} IS CLASS \"{name}\"\n    {above} IS CLASS \"{above}\".\n\
             OBJECT.\nMETHOD-ID. \"own\"{phrase}.\nPROCEDURE DIVISION.\n    EXIT METHOD.\nEND METHOD \"own\".\nEND OBJECT.\nEND CLASS {name}.\n"
        )
    };
    let sources = [source(Dialect::MicroFocus, None, &class("Account", "Base", " IS PRIVATE")), source(Dialect::MicroFocus, None, &class("Savings", "Account", ""))];
    let told = refused_in(&sources);
    assert!(matches!(told.as_slice(), [(file, text)] if *file == common::source_name(1) && text.contains("has a PRIVATE method of this name")), "{told:?}");
}

/// [MF] A class which a program invokes runs in the runs of that program: it is translated by the rules of the run
/// (cobaltite-interp lib.rs:252-253), here without the check of `run.zoned-moves = "by-characters"` which its own
/// rules have, as the program which invokes it moves zoned numbers by their value.
#[test]
fn a_class_which_is_invoked_has_the_rules_of_the_run() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Zoned IS CLASS \"zoned\".\n\
                PROCEDURE DIVISION.\n    INVOKE Zoned \"show\"\n    STOP RUN.\n";
    let class = format!(
        "CLASS-ID. Zoned INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Zoned IS CLASS \"zoned\"\n    Base IS CLASS \"base\".\n\
         CLASS-OBJECT.\nOBJECT-STORAGE SECTION.\n{CALLED}\nMETHOD-ID. \"show\".\nPROCEDURE DIVISION.\n    MOVE \"12\" TO R\n    MOVE N TO X\n\
         DISPLAY X\n    EXIT METHOD.\nEND METHOD \"show\".\nEND CLASS-OBJECT.\nEND CLASS Zoned.\n"
    );
    let mut by_characters = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    by_characters.run.zoned_moves = Some(cobaltite_rules::ZonedMoves::ByCharacters);
    let sources = [
        source(Dialect::MicroFocus, None, main),
        Source { rules: Some(by_characters), ..source(Dialect::MicroFocus, None, &class) },
    ];
    let classes = translated(&sources).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(classes.iter().all(|c| !c.source.contains("(run.zoned-moves)")));
    assert_eq!(check("invoked-class", &sources), "12\n");
    // A run which moves them by their characters has the check.
    let by_characters_run = [
        Source { rules: sources[1].rules.clone(), ..source(Dialect::MicroFocus, None, main) },
        Source { rules: sources[1].rules.clone(), ..source(Dialect::MicroFocus, None, &class) },
    ];
    assert!(translated(&by_characters_run).unwrap().iter().any(|c| c.source.contains("(run.zoned-moves)")));
}

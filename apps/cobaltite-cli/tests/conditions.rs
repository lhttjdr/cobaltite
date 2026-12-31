//! Conditional compilation, COPY and REPLACE which stop a program: each command which executes or translates it refuses it, and nothing runs before.
//! The forms themselves are rows of `design/cases/copy-replace.tsv` (`source_cases.rs`).

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Runs a command on `a.cbl` with this source and gives whether it ended well, its output and its messages.
fn told(name: &str, command: &str, options: &[&str], files: &[(&str, &str)]) -> (bool, String, String) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("conditions-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    for (file, text) in files {
        std::fs::write(folder.join(file), text).unwrap();
    }
    let mut run = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    run.args([command, "a.cbl", "--preprocess", "-I", "."]).args(options).current_dir(&folder).stdin(Stdio::null());
    if matches!(command, "java" | "compile") {
        run.args(["-o", "out"]);
    }
    // What is written with it is told before clang and the runtime of compiled programs are looked for.
    if command == "compile" {
        run.arg("--emit-llvm");
    }
    let o = run.output().unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// That each way of running it refuses the program with these words, and that `check` tells them, as a warning.
#[track_caller]
fn refused(name: &str, options: &[&str], files: &[(&str, &str)], words: &[&str]) {
    for command in ["run", "compile", "java", "check"] {
        let (ended_well, out, err) = told(&format!("{name}-{command}"), command, options, files);
        assert_eq!(ended_well, command == "check", "{name}, {command}: {out}{err}");
        assert!(!out.contains("shown"), "{name}, {command}: {out}");
        let all = format!("{out}{err}");
        assert!(words.iter().all(|w| all.contains(w)), "{name}, {command}: {words:?}\n{all}");
    }
}

fn program(body: &str) -> String {
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           DISPLAY \"shown\".\n{body}           STOP RUN.\n")
}

/// A second $ELSE (HRLHLHCOMP0L): no page tells what it does, so no level of the policy accepts it.
#[test]
fn a_second_else_usr011_hrlhlhcomp0l() {
    let second = program("      $IF U DEFINED\n           DISPLAY \"1\".\n      $ELSE\n           DISPLAY \"2\".\n      $ELSE\n           DISPLAY \"3\".\n      $END\n");
    for (level, options) in [("default", vec!["--dialect", "MF"]), ("measured", vec!["--dialect", "MF", "--unspecified", "measured"]), ("unguaranteed", vec!["--dialect", "MF", "--unspecified", "unguaranteed"])] {
        refused(&format!("second-{level}"), &options, &[("a.cbl", &second)], &["USR011", "a second $ELSE of one $IF"]);
    }
}

/// A quotient which is no integer (GUID-1B6133F8): no page tells what it becomes, so no level of the policy accepts it. At levels 11
/// and 12 "the result is truncated to the integer part" (lhcomp06 of Server Express 4.0 SP1).
#[test]
fn a_quotient_which_is_no_integer_usr014_guid_1b6133f8() {
    let condition = |calculation: &str| program(&format!("       >>IF {calculation}\n           DISPLAY \"true\".\n       >>ELSE\n           DISPLAY \"false\".\n       >>END-IF\n"));
    let sources = [
        ("if", condition("5 / 2 * 2 = 4")),
        ("define", program("       >>DEFINE V AS 5 / 2\n")),
        ("evaluate", program("       >>EVALUATE 5 / 2\n       >>WHEN 2\n           DISPLAY \"true\".\n       >>END-EVALUATE\n")),
    ];
    for (name, source) in &sources {
        for (level, options) in [("default", vec!["--dialect", "MF"]), ("measured", vec!["--dialect", "MF", "--unspecified", "measured"]), ("unguaranteed", vec!["--dialect", "MF", "--unspecified", "unguaranteed"])] {
            refused(&format!("quotient-{name}-{level}"), &options, &[("a.cbl", source)], &["USR014", "a quotient which is no integer"]);
        }
    }
    let taken = [(["--dialect", "MF", "--rules", "MF"], condition("6 / 3 * 2 = 4")), (["--dialect", "MF:LEVEL-11", "--rules", "MF"], condition("5 / 2 * 2 = 4")), (["--dialect", "MF:LEVEL-12", "--rules", "MF"], condition("5 / 2 * 2 = 4"))];
    for (options, source) in &taken {
        let (ended_well, out, err) = told(&format!("quotient-{}", options[1].replace(':', "-")), "run", options, &[("a.cbl", source)]);
        assert!(ended_well && out == "shown\ntrue\n", "{options:?}: {out}{err}");
    }
}

/// A $ELSE or $END without its $IF is ignored with COBCH0650 (ngz1742953186086 of the messages of Visual COBOL 12.0): what follows
/// it is a part of the program.
#[test]
fn else_and_end_without_if_are_ignored_ngz1742953186086() {
    let lone_else = program("      $ELSE\n           DISPLAY \"after\".\n");
    let lone_end = program("      $IF U DEFINED\n           DISPLAY \"left out\".\n      $END\n      $END\n           DISPLAY \"after\".\n");
    for (name, source, place) in [("else", &lone_else, "a.cbl: line 5: $ELSE"), ("end", &lone_end, "a.cbl: line 8: $END")] {
        for command in ["run", "compile", "java", "check"] {
            let (ended_well, out, err) = told(&format!("{name}-{command}"), command, &["--dialect", "MF"], &[("a.cbl", source)]);
            assert!(ended_well, "{name}, {command}: {out}{err}");
            assert!(format!("{out}{err}").contains(&format!("{place}: COBCH0650 No matching $IF - ignored")), "{name}, {command}: {out}{err}");
            assert!(command != "run" || out == "shown\nafter\n", "{name}: {out}");
        }
    }
}

/// Blocks without their end, or with a part in another text (HRLHLHCOMP0M, GUID-FA468BC8, GUID-6AF0F900).
#[test]
fn parts_of_a_block_hrlhlhcomp0m_guid_fa468bc8_guid_6af0f900() {
    let mf = ["--dialect", "MF"];
    refused("no-end", &mf, &[("a.cbl", &program("      $IF U DEFINED\n"))], &["it has no $END", "HRLHLHCOMP0M"]);
    refused("no-end-if", &mf, &[("a.cbl", &program("       >>IF U IS DEFINED\n"))], &["it has no >>END-IF", "GUID-FA468BC8"]);
    refused("no-end-evaluate", &mf, &[("a.cbl", &program("       >>EVALUATE 1\n       >>WHEN 1\n"))], &["it has no >>END-EVALUATE", "GUID-6AF0F900"]);
    refused("copybook", &mf, &[("a.cbl", &program("           COPY B.\n       >>END-IF\n")), ("B.cpy", "       >>IF U IS DEFINED\n")], &["all parts of such a directive have to be in one library text", "GUID-FA468BC8"]);
}

/// The other dialects refuse a condition which is not worked out, too, in place of compiling every branch.
#[test]
fn a_condition_not_worked_out_is_refused_in_other_dialects() {
    let source = program("       >>DEFINE V AS 1\n       >>IF V + 1 = 2\n           DISPLAY \"1\".\n       >>ELSE\n           DISPLAY \"2\".\n       >>END-IF\n");
    refused("ibm", &["--dialect", "IBM"], &[("a.cbl", &source)], &["not one which Cobaltite works out here"]);
}

/// What `run` refuses only after the text is put together: COPY and REPLACE in text which COPY REPLACING or REPLACE made
/// (HRLHLHCOMP02, HRLHLHCOMP03), a REPLACE with an operand which is not allowed in the data division, and EXEC SQL in a copybook of
/// COPY (GUID-0499C071 of the Programmer's Guide of Pro*COBOL).
#[test]
fn check_tells_what_run_refuses() {
    let mf = ["--dialect", "MF"];
    let copybook = ("B.cpy", "           DISPLAY \"shown\".\n");
    refused("made-copy", &mf, &[("a.cbl", &program("           REPLACE ==XX== BY ==COPY B.==.\n           XX\n")), copybook], &["COPY B.", "is not done", "HRLHLHCOMP03"]);
    refused("made-replace", &mf, &[("a.cbl", &program("           REPLACE ==XX== BY ==REPLACE OFF.==.\n           XX\n"))], &["REPLACE OFF.", "is not done", "HRLHLHCOMP03"]);
    let data = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           REPLACE ==== BY ==01==.\n       01 Z PIC X.\n       PROCEDURE DIVISION.\n           DISPLAY \"shown\".\n           STOP RUN.\n";
    refused("operand", &mf, &[("a.cbl", data)], &["REPLACE ====: the text to replace must have a text-word (HRLHLHCOMP03)"]);
    let sql = ("C.cpy", "           EXEC SQL COMMIT END-EXEC.\n");
    refused("sql", &["--dialect", "MF", "--sql", "oracle"], &[("a.cbl", &program("           COPY C.\n")), sql], &["EXEC SQL in a copybook of COPY", "GUID-0499C071"]);
}

/// The spaces at the end of a line are in the literal which the next one continues (HRLHLHCPRO01U070), so a hexadecimal literal has
/// them, too, which are no digits. `check` finds the literal wrong, whether it is on one line or two.
#[test]
fn a_hexadecimal_literal_with_spaces_hrlhlhcpro01u070() {
    for (name, literal) in [("two-lines", "X\"41\n      -    \"42\""), ("one-line", "X\"41 42\"")] {
        for command in ["run", "compile", "java", "check"] {
            let (ended_well, out, err) = told(&format!("hexadecimal-{name}-{command}"), command, &["--dialect", "MF"], &[("a.cbl", &program(&format!("           DISPLAY {literal}.\n")))]);
            assert!(!ended_well && !out.contains("shown"), "{name}, {command}: {out}{err}");
            assert!(format!("{out}{err}").contains("is not a hexadecimal literal"), "{name}, {command}: {out}{err}");
        }
    }
}

/// An odd number of hexadecimal digits is right for Micro Focus, with a zero before them (HRLHLHCLANU014F001), and for ACUCOBOL-GT,
/// with one after them (iCfMDn2pcNIdSX2dqfx_6w): `check` finds no error in what `run` takes. Without a page for it, as for IBM, both
/// refuse it.
#[test]
fn an_odd_hexadecimal_literal_hrlhlhclanu014f001_icfmdn2pcnidsx2dqfx_6w() {
    let source = |line: &str, literal: &str, same: &str| {
        format!("{line}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 X PIC XX VALUE {literal}.\n       PROCEDURE DIVISION.\n           IF X = {same} DISPLAY \"same\" ELSE DISPLAY \"other\" END-IF.\n           STOP RUN.\n")
    };
    for (name, text) in [("mf", source("", "X\"142\"", "X\"0142\"")), ("acu", source("      $SET DIALECT\"ACU\" DISPLAY\"CONSOLE\"\n", "X\"414\"", "X\"4140\""))] {
        for command in ["run", "compile", "java", "check"] {
            let (ended_well, out, err) = told(&format!("odd-{name}-{command}"), command, &["--dialect", "MF"], &[("a.cbl", &text)]);
            assert!(!format!("{out}{err}").contains("is not a hexadecimal literal"), "{name}, {command}: {out}{err}");
            // Java has no DIALECT"ACU" for another reason: its signs are those of SIGN"EBCDIC".
            let is_refused = (name, command) == ("acu", "java");
            assert!(ended_well != is_refused && is_refused == err.contains("not supported in Java: signs in digits"), "{name}, {command}: {out}{err}");
            assert!(command != "run" || out == "same\n", "{name}: {out}");
        }
    }
    for command in ["run", "compile", "java", "check"] {
        let (ended_well, out, err) = told(&format!("odd-ibm-{command}"), command, &["--dialect", "IBM"], &[("a.cbl", &source("", "X\"142\"", "X\"0142\""))]);
        assert!(!ended_well && !out.contains("same"), "{command}: {out}{err}");
        assert!(format!("{out}{err}").contains("is not a hexadecimal literal"), "{command}: {out}{err}");
    }
}

/// The text-words of GnuCOBOL, measured with cobc 3.2, and of IBM: `_` is a letter of its word (Enterprise COBOL 6.5 Language
/// Reference, p. 11), the colons of `:TAG:` are text-words of their own (p. 709), and a part of a word is one text-word (pp. 707 and
/// 717), so `LEADING ==:TAG:==` is refused by each way of running it, and `check` tells it.
#[test]
fn text_words_of_gnucobol_and_ibm_measured() {
    let source = |data: &str, body: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n{body}           STOP RUN.\n");
    let names = "       01 W_A PIC X VALUE \"a\".\n       01 V_A PIC X VALUE \"v\".\n       01 X-A PIC X VALUE \"x\".\n";
    let texts = [("==W== BY ==V==", "W_A", "a\n"), ("LEADING ==W== BY ==V==", "W_A", "v\n"), ("==W_A== BY ==V_A==", "W_A", "v\n"), ("==:TAG:== BY ==X==", ":TAG:-A", "x\n")];
    for (dialect, copy, replace) in [("GC", "a syntax error of cobc 3.2", "a syntax error of cobc 3.2"), ("IBM", "Enterprise COBOL 6.5 Language Reference, COPY statement", "Enterprise COBOL 6.5 Language Reference, REPLACE statement")] {
        for (at, (phrase, text, shown)) in texts.iter().enumerate() {
            let show = format!("           DISPLAY {text}.\n");
            let copied = source(names, &format!("           COPY B REPLACING {phrase}.\n"));
            let replaced = source(names, &format!("           REPLACE {phrase}.\n{show}"));
            for (way, program) in [("copy", &copied), ("replace", &replaced)] {
                let (ended_well, out, err) = told(&format!("words-{dialect}-{way}-{at}"), "run", &["--dialect", dialect], &[("a.cbl", program), ("B.cpy", &show)]);
                assert!(ended_well && out == *shown, "{dialect}, {way}, {phrase}: {out}{err}");
            }
        }
        let show = "           DISPLAY \"shown\" :TAG:-A.\n";
        let copied = source(names, "           COPY B REPLACING LEADING ==:TAG:== BY ==X==.\n");
        let replaced = source(names, &format!("           REPLACE LEADING ==:TAG:== BY ==X==.\n           DISPLAY \"shown\" X-A.\n"));
        refused(&format!("words-{dialect}-copy"), &["--dialect", dialect], &[("a.cbl", &copied), ("B.cpy", show)], &["which is one text-word", copy]);
        refused(&format!("words-{dialect}-replace"), &["--dialect", dialect], &[("a.cbl", &replaced)], &["which is one text-word", replace]);
    }
}

/// The Language Reference of RM/COBOL 12 has neither LEADING nor TRAILING in COPY and REPLACE (pdf 60) and so no rule that a part of a
/// word is one text-word, so `:TAG:` is taken after LEADING and TRAILING.
#[test]
fn parts_of_words_with_colons_of_rm() {
    let names = "       01 WS-AB PIC X VALUE \"t\".\n       01 AB-X PIC X VALUE \"l\".\n       01 WS-AB-X PIC X VALUE \"m\".\n       01 A PIC X VALUE \"a\".\n       01 B PIC X VALUE \"b\".\n";
    let source = |body: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{names}       PROCEDURE DIVISION.\n{body}           STOP RUN.\n");
    let texts = [
        ("TRAILING ==:TAG:== BY ==AB==", "WS-:TAG:", "t\n"),
        ("TRAILING ==:TAG:== BY ==B==", "A :TAG:", "ab\n"),
        ("LEADING ==:TAG:== BY ==AB==", ":TAG:-X", "l\n"),
        ("LEADING ==:TAG:== BY ==AB==", "WS-:TAG:-X", "m\n"),
        // Each placeholder of one name by an operand of its own.
        ("TRAILING ==:T:== BY ==X== ==:TAG:== BY ==AB==", "WS-:TAG:-:T:", "m\n"),
    ];
    for (at, (phrase, text, shown)) in texts.iter().enumerate() {
        let show = format!("           DISPLAY {text}.\n");
        let copied = source(&format!("           COPY B REPLACING\n           {phrase}.\n"));
        let replaced = source(&format!("           REPLACE {phrase}.\n{show}"));
        for (way, program) in [("copy", &copied), ("replace", &replaced)] {
            let (ended_well, out, err) = told(&format!("parts-rm-{way}-{at}"), "run", &["--dialect", "RM"], &[("a.cbl", program), ("B.cpy", &show)]);
            assert!(ended_well && out == *shown, "{way}, {phrase}, {text}: {out}{err}");
        }
    }
}

/// $DISPLAY (HRLHLHCOMP0K): its text is told once, and standard output has only what the program shows. The version of format 2 goes
/// into the object file, and a branch which is left out tells nothing.
#[test]
fn the_text_of_display_hrlhlhcomp0k() {
    let source = program("      $DISPLAY step one\n      $DISPLAY VCS = 1.7\n      $IF U DEFINED\n      $DISPLAY step two\n      $END\n");
    for command in ["run", "compile", "java", "check"] {
        let (ended_well, out, err) = told(&format!("display-{command}"), command, &["--dialect", "MF"], &[("a.cbl", &source)]);
        assert!(ended_well, "{command}: {out}{err}");
        let all = format!("{out}{err}");
        assert_eq!(all.matches("a.cbl: line 5: $DISPLAY: step one").count(), 1, "{command}: {all}");
        assert!(!all.contains("1.7") && !all.contains("step two"), "{command}: {all}");
        assert!(command != "run" || out == "shown\n", "{out}");
    }
}

/// A boolean value alone in >>IF: from 11.0 on with BINLIT"BOOLEAN" (YG_KLQcp4_rj44fxtt1Gug of Visual COBOL 11.0); the pages of 10.0
/// do not ask for it.
#[test]
fn a_boolean_condition_by_release_yg_klqcp4_rj44fxtt1gug() {
    let source = program("       >>DEFINE V AS B'1'\n       >>IF V\n           DISPLAY \"true\".\n       >>END-IF\n");
    for release in ["MF", "MF:VC-11.0", "MF:VC-12.0"] {
        refused(&format!("boolean-{}", release.replace(':', "-")), &["--dialect", release, "--rules", "MF"], &[("a.cbl", &source)], &["BINLIT\"BOOLEAN\"", "YG_KLQcp4_rj44fxtt1Gug"]);
    }
    let (ended_well, out, err) = told("boolean-taken", "run", &["--dialect", "MF:VC-10.0", "--rules", "MF"], &[("a.cbl", &source)]);
    assert!(ended_well && out == "shown\ntrue\n", "{out}{err}");
}

/// `check` and the graph of these files: what `check` tells, and the files of the graph as one text.
fn checked_and_graph(name: &str, options: &[&str], files: &[(String, String)]) -> (String, String) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("behind-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("p")).unwrap();
    for (file, text) in files {
        std::fs::write(folder.join("p").join(file), text).unwrap();
    }
    let cobaltite = |arguments: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(folder.join("p")).stdin(Stdio::null()).output().unwrap();
    let o = cobaltite(&[&["check", "a.cbl", "--preprocess", "-I", "."], options].concat());
    let told = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    // A project has the options in its file. A dialect without storage rules is its `syntax`, with the rules of another one.
    let has_rules = |dialect: &str| ["MF", "IBM", "RM", "FUJITSU", "ISO:1985", "HITACHI", "GC"].contains(&dialect);
    let setting = |o: &[&str]| match o {
        ["--dialect", dialect] if !has_rules(dialect) => format!("dialect = \"iso:1985\"\nsyntax = \"{dialect}\"\n"),
        [name, value] => format!("{} = \"{}\"\n", name.trim_start_matches('-'), value.to_lowercase()),
        _ => panic!("{o:?}"),
    };
    let settings: String = options.chunks(2).map(setting).collect();
    std::fs::write(folder.join("p/cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\n{settings}")).unwrap();
    let o = cobaltite(&["analyze", "--project", ".", "--compress", "none", "-o", "../graph"]);
    assert!(o.status.success(), "{name}: {}", String::from_utf8_lossy(&o.stderr));
    let graph = ["graph.ndjson", "manifest.json"].map(|f| std::fs::read_to_string(folder.join("graph").join(f)).unwrap()).join("\n");
    let _ = std::fs::remove_dir_all(&folder);
    (told, graph)
}

/// The files of a program of `source_cases.json`, and its options.
fn of_row(id: &str) -> (Vec<(String, String)>, Vec<String>) {
    let cases: serde_json::Value = serde_json::from_str(include_str!("source_cases.json")).unwrap();
    let case = cases.as_array().unwrap().iter().find(|c| c["id"] == id).unwrap_or_else(|| panic!("no {id}"));
    let lines = |l: &serde_json::Value| l.as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let files = case["files"].as_object().unwrap().iter().map(|(name, l)| (name.clone(), lines(l).join("\n"))).collect();
    let options = lines(&case["options"]);
    (files, if options.iter().any(|o| o == "--dialect") { options } else { ["--dialect".to_string(), "MF".to_string()].into_iter().chain(options).collect() })
}

/// What stands behind a REPLACE or an EXEC SQL INCLUDE on its line is read by `check` and the graph too: RPL-059, RPL-069 (HRLHLHCOMP03)
/// and PCS-020 to PCS-023 (Oracle Pro*COBOL Programmer's Guide 26, pp. 41 and 54), the programs which `source_cases` runs.
#[test]
fn check_and_graph_of_what_stands_behind_a_statement_hrlhlhcomp03() {
    let of = |id: &str| {
        let (files, options) = of_row(id);
        checked_and_graph(id, &options.iter().map(String::as_str).collect::<Vec<_>>(), &files)
    };
    for id in ["RPL-059", "RPL-069"] {
        let (told, graph) = of(id);
        assert_eq!(told, "", "{id}");
        assert!(graph.contains("\"id\":\"data:A/A1\"") && !graph.contains("not supported"), "{id}: {graph}");
    }
    let rows = [
        ("PCS-020a", "Missing SQL include file NO", "BV.cpy"),
        ("PCS-020b", "Missing SQL include file NO", "BV.cpy"),
        ("PCS-020c", "Missing SQL include file NO", "BV.cpy"),
        ("PCS-020d", "Missing SQL include file NO", "BV.cpy"),
        ("PCS-020e", "Missing SQL include file NO", "V.cpy"),
        ("PCS-020f", "Missing SQL include file NO", "V.cpy"),
        ("PCS-021a", "Recursive inclusion of SQL include file", "BV.cpy"),
        ("PCS-021b", "Missing SQL include file SQLDA", "BV.cpy"),
        ("PCS-022b", "Could not parse EXEC SQL INCLUDE A B END-EXEC", "BV.cpy"),
        ("PCS-022c", "Could not parse EXEC SQL INCLUDE A B END-EXEC", "BV.cpy"),
        ("PCS-023", "Missing SQL include file NO", "BV.cpy"),
    ];
    for (id, told_once, member) in rows {
        let (told, graph) = of(id);
        // The first statement alone is told, and nothing of an item of the second.
        assert!(told.contains(told_once) && told.lines().count() == 1, "{id}: {told}");
        assert!(graph.contains("\"id\":\"data:A/B1\"") && graph.contains(&format!("\"path\": \"{member}\"")), "{id}: {graph}");
    }
    // The graph has the place of an INCLUDE which does not parse, as of a COPY.
    let (_, graph) = of("PCS-022b");
    let manifest: serde_json::Value = serde_json::from_str(&graph[graph.find("\n{\n").unwrap()..]).unwrap();
    let warnings = manifest["units"]["a.cbl"]["warnings"].as_array().unwrap();
    let of_include = warnings.iter().find(|w| w["text"] == "Could not parse EXEC SQL INCLUDE A B END-EXEC.").unwrap_or_else(|| panic!("{warnings:?}"));
    assert_eq!((&of_include["position"]["line"], &of_include["position"]["column"]), (&5.into(), &8.into()), "{of_include}");
}

/// Up to where a REPLACE holds, by the page of each dialect: the end of its program (RPL-072), or of the source (RPL-090, RPL-091). The
/// second program has W2, and NOPE only if the REPLACE of the first one still holds there.
///
/// To the end of the program: X3.23-1985, XII-6; B1WD-3477-04, p. 434; RM/COBOL 8.0 Language Reference, p. 1-41; ACUCOBOL-GT 8.1.3
/// Reference Manual, p. 2-24; HPE COBOL Manual for TNS/E and TNS/X, p. 533. To the end of the source: FCD of 2001, 7.1.3, rule 5; N4561 of
/// 2010, 7.2.3, rule 5. ILE COBOL 7.5 Language Reference has both (pp. 18 and 562), and for Hitachi no page is here.
#[test]
fn where_replace_ends_by_dialect_hrlhlhcomp03() {
    let source = |between: &str| {
        let head = |name: &str, data: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n");
        let first = head("A", "") + "           GOBACK.\n       REPLACE ==DISPLAY W2== BY ==DISPLAY NOPE==.";
        format!("{first}{between}END PROGRAM A.\n{}           DISPLAY W2.\n           GOBACK.\n       END PROGRAM U.\n", head("U", "       01 W2 PIC X VALUE \"w\".\n"))
    };
    let of_program = ["MF", "IBM", "RM", "FUJITSU", "ACU", "TANDEM", "ISO:1985", ""];
    let of_source = ["ISO:2002", "ISO:2014", "ISO:2023", "ILE", "HITACHI", "GC"];
    for (at, between) in [" ", "\n       "].iter().enumerate() {
        for (dialect, ends) in of_program.iter().map(|d| (*d, true)).chain(of_source.iter().map(|d| (*d, false))) {
            let name = format!("{}-{at}", dialect.replace(':', "-"));
            // Without --dialect it is IBM.
            let options = if dialect.is_empty() { vec![] } else { vec!["--dialect", dialect] };
            let (told, graph) = checked_and_graph(&name, &options, &[("a.cbl".to_string(), source(between))]);
            assert_eq!(told.contains("NOPE is not defined"), !ends, "{name}: {told}");
            assert!(!ends || told.is_empty(), "{name}: {told}");
            assert_eq!(graph.contains("NOPE"), !ends, "{name}: {graph}");
        }
    }
}

/// A block of EXEC SQL which begins behind a REPLACE on its line: CREATE OR REPLACE on the next line is of the block (RPL-074; Oracle
/// Pro*COBOL Programmer's Guide 26, p. 41).
#[test]
fn a_block_behind_a_replace_on_its_line_rpl_074() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           EXEC SQL INCLUDE SQLCA END-EXEC.\n       PROCEDURE DIVISION.\n           REPLACE ==QQ== BY ==ZZ==. EXEC SQL\n           CREATE OR REPLACE VIEW V AS SELECT 1 A FROM DUAL\n           END-EXEC.\n           GOBACK.\n";
    let (told, graph) = checked_and_graph("block", &["--dialect", "MF", "--sql", "oracle"], &[("a.cbl".to_string(), source.to_string())]);
    assert_eq!(told, "");
    assert!(graph.contains("\"unit\":\"a.cbl\"") && !graph.contains("Could not parse") && !graph.contains("not supported"), "{graph}");
}

/// MIF-074: what `check` and `lint` tell of a condition on the platform, which is not known (HRLHLHCOMP0N, F_OHIvRdNqw_07PRG8U6Yw): one message at the
/// directive, uncertain, status 0; `check --for` tells beside it that each way refuses the program, status 1. With the platform nothing is told.
#[test]
fn a_condition_on_the_platform_in_check_and_lint_hrlhlhcomp0n() {
    let source = program("       >>IF __unix DEFINED\n           DISPLAY \"1\".\n       >>ELSE\n           DISPLAY \"2\".\n       >>END-IF\n");
    let words = "not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles (HRLHLHCOMP0N, HRLHLHCOMP0K, which tell it of $IF, and no page tells whether >>IF knows them), and it is not known: set `platform = 'windows'` or `'unix'` in a rule file, given by `--rules` or by `rules = [...]` in cobaltite.toml, or give --define __windows or --define __unix; read as on UNIX: the branch for Windows was not checked";
    let mf = ["--dialect", "MF"];
    for command in ["check", "lint"] {
        let (ended_well, out, err) = told(&format!("platform-{command}"), command, &mf, &[("a.cbl", &source)]);
        assert!(ended_well && out.lines().filter(|l| l.contains(": uncertain: ") || l.contains(": problem: ")).map(|l| l.rsplit_once("a.cbl:").unwrap().1).eq([format!("5:8: uncertain: {words}")]), "{command}: {out}{err}");
        for name in ["__unix", "__windows"] {
            let (ended_well, out, err) = told(&format!("platform-{command}-{name}"), command, &["--dialect", "MF", "--define", name], &[("a.cbl", &source)]);
            assert!(ended_well && !format!("{out}{err}").contains("uncertain"), "{command} {name}: {out}{err}");
        }
    }
    for (more, ids) in [(&[][..], &["check.unsupported.feature"][..]), (&["--for", "run,compile,java"], &["check.unsupported.feature", "run.program.not-executable"])] {
        let (ended_well, out, err) = told("platform-json", "check", &[&mf[..], &["--json"], more].concat(), &[("a.cbl", &source)]);
        assert_eq!(ended_well, more.is_empty(), "{out}{err}");
        let document: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{err}"));
        let told = document["diagnostics"].as_array().unwrap();
        assert!(told.iter().map(|d| d["id"].as_str().unwrap()).eq(ids.iter().copied()), "{out}");
        for d in told {
            assert!(d["text"].as_str().unwrap().contains(words) && d["position"]["line"] == 5 && d["position"]["column"] == 8, "{d}");
        }
        assert_eq!((&told[0]["severity"], &told[0]["position"]["end_line"], &told[0]["position"]["end_column"]), (&"warning".into(), &5.into(), &26.into()), "{out}");
    }
}

/// MIF-086: what shows a source has both branches of a condition on the platform (HRLHLHCOMP0N), which is not known: `unknown` lists what is not
/// understood in each, and `format` writes both.
#[test]
fn what_shows_a_source_has_both_branches_hrlhlhcomp0n() {
    let entry = |name: &str| format!("       01 {name} PIC X(4) VALU \"{name}\".\n");
    let source = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       >>IF __unix DEFINED\n{}       >>ELSE\n{}       >>END-IF\n       PROCEDURE DIVISION.\n           GOBACK.\n", entry("U"), entry("W"));
    let mf = ["--dialect", "MF"];
    let (ended_well, out, err) = told("both-unknown", "unknown", &mf, &[("a.cbl", &source)]);
    assert!(ended_well && out.contains("a.cbl:6:") && out.contains("a.cbl:8:"), "{out}{err}");
    // `check` reads one, and says so.
    let (_, out, err) = told("both-check", "check", &mf, &[("a.cbl", &source)]);
    assert!(out.contains("a.cbl:6:") && !out.contains("a.cbl:8:") && out.contains("; read as on UNIX: the branch for Windows was not checked"), "{out}{err}");
    let right = source.replace("VALU ", "VALUE ");
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("conditions-both-format-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("a.cbl"), &right).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["format", "a.cbl"]).args(mf).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    let laid_out = std::fs::read_to_string(folder.join("a.cbl")).unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    let words = |text: &str| text.split_whitespace().map(String::from).collect::<Vec<_>>();
    assert!(o.status.success() && words(&laid_out) == words(&right), "{o:?}\n{laid_out}");
}

const NOT_CHECKED: &str = "; read as on UNIX: the branch for Windows was not checked";

/// A folder with these files, and what a command does there: its status, its output and its messages.
fn in_folder(name: &str, files: &[(&str, &str)], commands: &[&[&str]]) -> Vec<(Option<i32>, String, String)> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("conditions-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    for (file, text) in files {
        std::fs::write(folder.join(file), text).unwrap();
    }
    let run = |command: &&[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(*command).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let done = commands.iter().map(run).collect();
    let _ = std::fs::remove_dir_all(&folder);
    done
}

/// MIF-087: a program whose branches parse on UNIX alone, with a mistake in the branch for Windows (HRLHLHCOMP0N). What tells no refusal of a program
/// does not take the text of one platform: it says that the source does not parse.
#[test]
fn no_reader_gets_one_platform_without_a_word_hrlhlhcomp0n() {
    let source = program("           IF 1 = 1\n       >>IF __unix DEFINED\n           DISPLAY \"u\"\n       >>ELSE\n           DISPLAY \"w\"\n           ELSE\n           DISPLAY \"n\" FROB\n       >>END-IF\n           ELSE\n           DISPLAY \"z\"\n           END-IF.\n");
    let mf = ["a.cbl", "--dialect", "MF"];
    let commands = [&["parse"][..], &["query", "//displayStatement"], &["unknown"], &["format"], &["layout"], &["flow"], &["uses"], &["batch"], &["dialects"], &["rules", "--sql", "oracle"]].map(|c| [c, &mf].concat());
    let commands: Vec<&[&str]> = commands.iter().map(Vec::as_slice).collect();
    for (command, (status, out, err)) in commands.iter().zip(in_folder("one-platform", &[("a.cbl", &source)], &commands)) {
        // `rules` reads the source only for its options, and has words of its own.
        let words = if command[0] == "rules" { "a.cbl: not parsed, so EXEC ORACLE OPTION may be missing here; see check" } else { "Incomplete parse" };
        assert!(status == Some(1) && format!("{out}{err}").contains(words) && !out.contains("DISPLAY"), "{command:?}: {status:?}\n{out}{err}");
    }
    // With the platform it parses.
    let (status, out, err) = in_folder("one-platform-given", &[("a.cbl", &source)], &[&["unknown", "a.cbl", "--dialect", "MF", "--define", "__unix"]]).remove(0);
    assert_eq!(status, Some(0), "{out}{err}");
}

/// MIF-088: `layout` and `uses` tell no refusal, so they show the items of both branches (HRLHLHCOMP0N), as does `flow`, and the index of a project has both.
#[test]
fn readers_which_tell_no_refusal_have_both_branches_hrlhlhcomp0n() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       >>IF __unix DEFINED\n       01 ON-UNIX PIC X.\n       >>ELSE\n       01 ON-WINDOWS PIC X.\n       >>END-IF\n       PROCEDURE DIVISION.\n           MOVE \"1\" TO ON-UNIX ON-WINDOWS.\n           GOBACK.\n";
    let project = "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n";
    let commands: [&[&str]; 2] = [&["layout", "a.cbl", "--dialect", "MF"], &["uses", "a.cbl", "--dialect", "MF"]];
    for (command, (status, out, err)) in commands.iter().zip(in_folder("both-shown", &[("a.cbl", source)], &commands)) {
        assert!(status == Some(0) && out.contains("ON-UNIX") && out.contains("ON-WINDOWS"), "{command:?}: {status:?}\n{out}{err}");
    }
    let performs = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n       MAIN-P.\n       >>IF __unix DEFINED\n           PERFORM ON-UNIX.\n       >>ELSE\n           PERFORM ON-WINDOWS.\n       >>END-IF\n           GOBACK.\n       ON-UNIX.\n           DISPLAY \"1\".\n       ON-WINDOWS.\n           DISPLAY \"2\".\n";
    let flow: &[&str] = &["flow", "a.cbl", "--dialect", "MF"];
    let (status, out, err) = in_folder("both-flow", &[("a.cbl", performs)], &[flow]).remove(0);
    assert!(status == Some(0) && out.contains("performs ON-UNIX") && out.contains("performs ON-WINDOWS"), "{status:?}\n{out}{err}");
    let calls = program("       >>IF __unix DEFINED\n           CALL \"ON-UNIX\".\n       >>ELSE\n           CALL \"ON-WINDOWS\".\n       >>END-IF\n");
    let find: &[&str] = &["find", "callees", "A", "--project", ".", "--no-cache"];
    let (status, out, err) = in_folder("both-indexed", &[("a.cbl", &calls), ("cobaltite.toml", project)], &[find]).remove(0);
    assert!(status == Some(0) && out.contains("ON-UNIX") && out.contains("ON-WINDOWS"), "{status:?}\n{out}{err}");
}

/// MIF-089: where the text parses on neither platform there is no refusal of the program, so the error says what was read (HRLHLHCOMP0N). A copybook by
/// itself is read with all its branches.
#[test]
fn what_parses_on_no_platform_says_what_was_read_hrlhlhcomp0n() {
    let source = program("       >>IF __unix DEFINED\n           THIS IS NOT COBOL.\n       >>ELSE\n           NEITHER IS THIS.\n       >>END-IF\n");
    let project = "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n";
    let mf = ["a.cbl", "--dialect", "MF"];
    let commands = [["check"], ["lint"], ["run"]].map(|c| [&c[..], &mf].concat());
    let mut commands: Vec<&[&str]> = commands.iter().map(Vec::as_slice).collect();
    commands.push(&["analyze", "--project", ".", "-o", "graph"]);
    for (command, (status, out, err)) in commands.iter().zip(in_folder("neither", &[("a.cbl", &source), ("cobaltite.toml", project)], &commands)) {
        let all = format!("{out}{err}");
        let told = all.lines().filter(|l| l.contains("Incomplete parse") && l.contains(&format!("compilationGroup{NOT_CHECKED}."))).count();
        assert!(told == 1 && all.matches(NOT_CHECKED).count() == 1 && (status == Some(1) || command[0] == "analyze"), "{command:?}: {status:?}\n{all}");
    }
    let copybook = "       >>IF __unix DEFINED\n       01 R PIC X.\n       >>ELSE\n       THIS IS NOT COBOL.\n       >>END-IF\n";
    let check: &[&str] = &["check", "--json", "r.cpy", "--dialect", "MF"];
    let (_, out, err) = in_folder("copybook-alone", &[("r.cpy", copybook)], &[check]).remove(0);
    let all = format!("{out}{err}");
    assert!(all.contains("check.syntax.copybook-part") && all.contains("Incomplete parse") && !all.contains("the branch for"), "{all}");
}

/// MIF-090: `$DISPLAY` in both branches of a condition on the platform (HRLHLHCOMP0K): each command tells that of the branch which it read, and the graph, which has
/// both, each.
#[test]
fn the_display_of_a_branch_which_was_not_read_hrlhlhcomp0k() {
    let source = program("      $IF __unix DEFINED\n      $DISPLAY of unix\n      $ELSE\n      $DISPLAY of windows\n      $END\n");
    let project = "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n";
    let mf = ["a.cbl", "--dialect", "MF"];
    let commands = [&["run"][..], &["compile", "--emit-llvm", "-o", "out"], &["java", "-o", "out"], &["check"], &["lint"]].map(|c| [c, &mf].concat());
    let mut commands: Vec<&[&str]> = commands.iter().map(Vec::as_slice).collect();
    commands.push(&["analyze", "--project", ".", "-o", "graph"]);
    for (command, (status, out, err)) in commands.iter().zip(in_folder("display", &[("a.cbl", &source), ("cobaltite.toml", project)], &commands)) {
        let all = format!("{out}{err}");
        assert!(all.contains("$DISPLAY: of unix") && all.contains("$DISPLAY: of windows") == (command[0] == "analyze") && all.contains("$IF __unix DEFINED"), "{command:?}: {status:?}\n{all}");
    }
}

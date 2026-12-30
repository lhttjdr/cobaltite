//! The user guide on which program a CALL finds (docs/using/program-names.md; the same examples in the three languages): each
//! program and command is run as it is there, with its message and its remedies, and so are the rows of its tables.

use std::path::PathBuf;
use std::process::Command;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/program-names.md"),
    include_str!("../../../docs/zh/using/program-names.md"),
    include_str!("../../../docs/ja/using/program-names.md"),
];

/// What `of` takes from a page, which has to be the same in the three languages.
fn same(of: impl Fn(&str) -> Vec<String>) -> Vec<String> {
    let [english, chinese, japanese] = PAGES.map(|p| of(&p.replace('\r', "")));
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

/// The one example between fences which has this text.
#[track_caller]
fn example(text: &str) -> String {
    let all = same(|page| page.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect());
    let found: Vec<String> = all.into_iter().filter(|e| e.contains(text)).collect();
    let [one] = &found[..] else { panic!("{text}: {found:?}") };
    one.clone()
}

/// The message in the tables of the page which has this text.
#[track_caller]
fn told(text: &str) -> String {
    let rows = same(|page| {
        let rows = page.lines().filter(|l| l.starts_with("| "));
        rows.flat_map(|l| l.split('`').skip(1).step_by(2)).filter(|m| [" program", "PROGRAM-ID of", " is called again ", " is cancelled "].iter().any(|t| m.contains(t))).map(str::to_string).collect()
    });
    rows.into_iter().find(|m| m.contains(text)).unwrap_or_else(|| panic!("{text}"))
}

/// `text` with the one place which has `old` changed.
#[track_caller]
fn changed(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old}: {text}");
    text.replace(old, new)
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-program-names-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// Runs a command of the guide in this folder: whether it ended well, its output and its errors.
    fn command(&self, command: &str) -> (bool, String, String) {
        let mut words = command.split_whitespace();
        assert_eq!(words.next(), Some("cobaltite"), "{command}");
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(&self.0).env_remove("COBDIR").env_remove("COBOPT").output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap().replace('\r', ""), String::from_utf8(out.stderr).unwrap())
    }

    /// The command with this source ends well and shows this.
    #[track_caller]
    fn shows(&self, command: &str, source: &str, expected: &str) {
        self.write(command.split_whitespace().last().unwrap(), source);
        let (ended, out, errors) = self.command(command);
        assert_eq!((ended, out.as_str()), (true, expected), "{command}: {errors}");
    }

    /// The command with this source shows `shown` and ends with this message of the guide, whose left out parts are "…".
    #[track_caller]
    fn tells(&self, command: &str, source: &str, shown: &str, message: &str) {
        self.write(command.split_whitespace().last().unwrap(), source);
        let (ended, out, errors) = self.command(command);
        assert_eq!((ended, out.as_str()), (false, shown), "{command}: {errors}");
        let mut rest = errors.as_str();
        for piece in message.trim().split('…').filter(|p| !p.is_empty()) {
            let Some((_, after)) = rest.split_once(piece) else { panic!("{command}: {piece}: {errors}") };
            rest = after;
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A program with AS.
const NAMES: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           CALL \"S2\"\n           STOP RUN.\n       END PROGRAM MAIN.\n\n\
                     \x20      IDENTIFICATION DIVISION.\n       PROGRAM-ID. S2 AS \"EXTY\".\n       PROCEDURE DIVISION.\n           DISPLAY \"found\"\n           GOBACK.\n       END PROGRAM S2.\n";

/// A program with AS is found by the literal alone (HRLHLHPDFX02; GnuCOBOL: measured with cobc 3.2), and AS cannot be in a contained
/// program (HRLHLHPDFX02), but for GnuCOBOL.
#[test]
fn names_after_as_hrlhlhpdfx02() {
    let f = Folder::new("as");
    for dialect in ["GC", "MF", "IBM"] {
        let run = format!("cobaltite run --dialect {dialect} NAMES.cbl");
        f.tells(&run, NAMES, "", &told("there is no program \"S2\""));
        f.shows(&run, &changed(NAMES, "CALL \"S2\"", "CALL \"EXTY\""), "found\n");
        f.shows(&run, &changed(NAMES, " AS \"EXTY\"", ""), "found\n");
    }
    f.tells("cobaltite run --dialect GC NAMES.cbl", &changed(NAMES, "CALL \"S2\"", "CALL \"exty\""), "", "there is no program \"exty\"");

    let (inner, run) = (example("INNER AS \"EXTI\"."), example("MF INNER.cbl"));
    f.tells(&run, &inner, "", &example("AS \"EXTI\" in the PROGRAM-ID"));
    f.shows(&run, &changed(&inner, " AS \"EXTI\"", ""), "found\n");
    for dialect in ["MF", "IBM"] {
        f.tells(&run.replace("MF", dialect), &inner, "", &told("cannot have it"));
    }
    f.shows(&run.replace("MF", "GC"), &changed(&inner, "CALL \"INNER\"", "CALL \"EXTI\""), "found\n");
}

/// One program has the name after AS of another one (HRLHLHPDFX02), which is refused before the run where a literal names it.
#[test]
fn as_with_the_name_of_another_program_hrlhlhpdfx02_hrlhlhclanu008() {
    let f = Folder::new("two");
    let (two, run, message) = (example("DISPLAY \"start\""), example("cobaltite run --dialect MF TWO.cbl"), example("there are several programs EXTY\n"));
    assert_eq!(told("there are several programs"), message.trim());
    f.tells(&run, &two, "", &message);
    f.shows(&run, &changed(&two, " AS \"EXTY\"", ""), "start\nEXTY\n");
    let unnamed = changed(&two, "           CALL \"EXTY\"\n", "");
    f.shows(&run, &unnamed, "start\n");
    // The translation to Java refuses what is refused before the run, and nothing else: `call_cases` runs what it makes.
    f.tells("cobaltite java --dialect MF -o out TWO.cbl", &two, "", &message);
    f.write("TWO.cbl", &unnamed);
    let (translated, _, errors) = f.command("cobaltite java --dialect MF -o out TWO.cbl");
    assert!(translated, "{errors}");
    // For GnuCOBOL, whose program has the name after AS alone, as well.
    f.tells(&run.replace("MF", "GC"), &two, "", &message);
    // Without AS the run stops where the name is used, and check warns of it (HRLHLHCLANU008).
    let same = changed(&two, "S2 AS \"EXTY\"", "EXTY").replace("END PROGRAM S2", "END PROGRAM EXTY");
    f.tells(&run, &same, "start\n", &message);
    f.shows(&run, &changed(&same, "           CALL \"EXTY\"\n", ""), "start\n");
    let (translated, _, errors) = f.command("cobaltite java --dialect MF -o out TWO.cbl");
    assert!(translated, "{errors}");
    // Copies with the same AS as well.
    let copies = changed(&changed(&two, "PROGRAM-ID. EXTY.", "PROGRAM-ID. S2 AS \"EXTY\"."), "END PROGRAM EXTY", "END PROGRAM S2");
    f.tells(&run, &copies, "start\n", &message);
    let (accepted, document, errors) = f.command(&example("check --json --for run,compile"));
    assert!(accepted, "{errors}");
    assert!(document.contains("run.program.shared-name"), "{document}");
    f.write("TWO.cbl", &same);
    let (accepted, document, errors) = f.command(&example("check --json --for run,compile"));
    assert!(accepted, "{errors}");
    for text in [example("there are several programs EXTY, so").trim(), "\"run.program.shared-name\""] {
        assert!(document.contains(text), "{text}: {document}");
    }
    let item = "       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC X(8) VALUE \"EXTY\".\n       PROCEDURE DIVISION.\n           DISPLAY \"start\"\n           CALL N\n";
    f.tells(&run, &changed(&two, "       PROCEDURE DIVISION.\n           DISPLAY \"start\"\n           CALL \"EXTY\"\n", item), "start\n", &message);
}

/// A contained program which calls its own name finds itself if it is recursive (HRLHLHCLANU008), for Micro Focus also by a
/// LOCAL-STORAGE SECTION in it or in a program around it (HRLHLHPDFX02), and for GnuCOBOL always (measured with cobc 3.2).
#[test]
fn a_contained_program_which_calls_its_own_name_hrlhlhclanu008() {
    let f = Folder::new("scope");
    let (scope, run) = (example("DISPLAY \"inner \" N"), example("MF SCOPE.cbl"));
    let again = told("T is called again before it came back");
    let without = |source: &str| source.split_once("END PROGRAM MAIN.\n").unwrap().0.to_string() + "END PROGRAM MAIN.\n";
    let storage = "       LOCAL-STORAGE SECTION.\n       01 L PIC X.\n";
    let plain = changed(&scope, storage, "");
    let itself = example("inner 1\ninner 2");

    f.shows(&run, &scope, &itself);
    f.shows(&run, &without(&scope), &itself);
    let around = plain.replacen("PROGRAM-ID. MAIN.\n", &format!("PROGRAM-ID. MAIN.\n       DATA DIVISION.\n{storage}"), 1);
    f.shows(&run, &around, &itself);
    // The separate program by another name, as the guide says.
    let (contained, separate) = scope.rsplit_once("       IDENTIFICATION DIVISION.\n").unwrap();
    let renamed = format!("{}       IDENTIFICATION DIVISION.\n{}", changed(contained, "IF N < 2 CALL \"T\"", "IF N < 2 CALL \"T2\""), separate.replace("PROGRAM-ID. T.", "PROGRAM-ID. T2.").replace("END PROGRAM T.", "END PROGRAM T2."));
    f.shows(&run, &renamed, "inner 1\nseparate\n");

    let common = plain.replacen("PROGRAM-ID. T.\n", "PROGRAM-ID. T IS COMMON.\n", 1);
    for dialect in ["MF", "IBM"] {
        let run = run.replace("MF", dialect);
        f.shows(&run, &common, "inner 1\nseparate\n");
        f.tells(&run, &without(&common), "inner 1\n", &told("there is no program \"T\""));
        f.shows(&run, &plain, "inner 1\nseparate\n");
    }
    for source in [&plain, &without(&plain), &common] {
        f.tells(&run.replace("MF", "GC"), source, "inner 1\n", &again);
    }
}

/// SET TO ENTRY of a missing program gives the address of an error procedure (HRLHLHPDFC03), and CANCEL of a program which has not
/// come back is an error (HRLHLHPDF805), in Java too.
#[test]
fn missing_and_active_programs_hrlhlhpdfc03_hrlhlhpdf805() {
    let f = Folder::new("missing");
    let (entry, run, shown) = (example("SET P TO ENTRY \"NOPE\""), example("MF ENTRY.cbl"), example("after SET\nP is called"));
    let (out, message) = shown.split_once('\n').unwrap();
    f.tells(&run, &entry, &format!("{out}\n"), message);
    f.shows(&run, &changed(&entry, "CALL P", "IF P NOT = NULL DISPLAY \"no NULL\" END-IF"), "after SET\nno NULL\n");
    let given = "\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NOPE.\n       PROCEDURE DIVISION.\n           DISPLAY \"called\"\n           GOBACK.\n       END PROGRAM NOPE.\n";
    f.shows(&run, &format!("{entry}{given}"), "after SET\ncalled\n");

    let cancel = |name: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           CALL \"SUB\"\n           STOP RUN.\n       END PROGRAM MAIN.\n\n\
             \x20      IDENTIFICATION DIVISION.\n       PROGRAM-ID. SUB.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC X(8) VALUE \"MAIN\".\n       PROCEDURE DIVISION.\n           CANCEL {name}\n           GOBACK.\n       END PROGRAM SUB.\n"
        )
    };
    for name in ["\"MAIN\"", "N"] {
        f.tells("cobaltite run --dialect MF CANCEL.cbl", &cancel(name), "", "MAIN is cancelled before it came back");
    }
    assert_eq!(told("is cancelled before"), "MAIN is cancelled before it came back");
    // The cases calls-032 and calls-384 run the classes, and calls-760 that of IBM.
    for name in ["\"MAIN\"", "N"] {
        f.write("CANCEL.cbl", &cancel(name));
        let (translated, _, errors) = f.command("cobaltite java --dialect MF -o out CANCEL.cbl");
        assert!(translated, "{errors}");
        let class = std::fs::read_to_string(f.0.join("out/Sub.java")).unwrap();
        assert!(class.contains("MAIN is cancelled before it came back"), "{class}");
    }
    f.shows("cobaltite run --dialect IBM CANCEL.cbl", &cancel("\"MAIN\""), "");
}

/// SET TO ENTRY of a routine of the run-time system: the CALL of the pointer tells the cause (HRLHLHPDFC03), and each remedy of the guide.
#[test]
fn a_routine_of_the_run_time_system_hrlhlhpdfc03() {
    let f = Folder::new("routine");
    let (source, run, shown) = (example("SET P TO ENTRY \"SQLPRC\""), example("oracle ROUTINE.cbl"), example("address set\nP is called"));
    let (out, message) = shown.split_once('\n').unwrap();
    let (out, warning) = (format!("{out}\n"), example("warning: SET ... TO ENTRY \"SQLPRC\""));
    f.tells(&run, &source, &out, message);
    f.tells(&run, &source, &out, &warning);
    f.tells(&run, &changed(&source, "PRE SCA\n", "PRE SCA ON EXCEPTION DISPLAY \"none\" END-CALL\n"), &out, message);
    f.shows(&run, &changed(&source, "CALL P USING LEN PRE SCA", "IF P NOT = NULL DISPLAY \"no NULL\" END-IF"), "address set\nno NULL\n+000000000\n");
    let given = "\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SQLPRC.\n       PROCEDURE DIVISION.\n           DISPLAY \"called\"\n           GOBACK.\n       END PROGRAM SQLPRC.\n";
    f.shows(&run, &format!("{source}{given}"), "address set\ncalled\n+000000000\n");
    f.write("in.toml", "format = 1\n\n[[calls]]\nprogram = \"SQLPRC\"\nreturn-code = 0\n");
    f.shows("cobaltite run --dialect MF --input in.toml ROUTINE.cbl", &source, "address set\n+000000000\n");
    // In a Pro*COBOL program the routine is executed itself; compiled too: PGA-167.
    f.shows("cobaltite run --dialect MF --sql oracle --input in.toml ROUTINE.cbl", &source, "address set\n+000000007\n");
    let written = same(|page| page.split('`').skip(1).step_by(2).filter(|w| w.starts_with("CALL \"SQLPRC\"")).map(str::to_string).collect());
    f.shows(&run, &changed(&source, "CALL P USING LEN PRE SCA", &written[0]), "address set\n+000000007\n");
    // The CALLs of the other names of its table, in each way: PGA-161, PGA-167 to 169; those of the MQI: mq_mode.rs, with a queue manager.
    // Names which are refused there too: PGA-164 to 166; an answer of `[[calls]]` helps for two of them, and not for a routine for unit tests.
    for (name, is_answered) in [("MQSUB", true), ("CBLDCADT", true), ("MFU_GET_FILE", false)] {
        f.write("in.toml", &format!("format = 1\n\n[[calls]]\nprogram = \"{name}\"\nreturn-code = 0\n"));
        f.write("ROUTINE.cbl", &source.replace("SQLPRC", name));
        let (ended, out, errors) = f.command("cobaltite run --dialect MF --input in.toml ROUTINE.cbl");
        assert_eq!((ended, out == "address set\n+000000000\n"), (is_answered, is_answered), "{name}: {errors}");
        f.shows("cobaltite run --dialect MF ROUTINE.cbl", &format!("{source}{given}").replace("SQLPRC", name), "address set\ncalled\n+000000000\n");
    }
}

/// Rules without that on names: a contained program is refused, other ones run, and the rule of the guide is enough.
/// HRLHLHPDFX02 and HRLHLHCLANU008 have what depends on it.
#[test]
fn a_rule_file_without_the_rule_hrlhlhpdfx02() {
    let f = Folder::new("rule");
    let nested = changed(&example("INNER AS \"EXTI\"."), " AS \"EXTI\"", "");
    f.write("without.toml", "format = 1\nname = 'without'\nextends = ['GC']\n[run]\nfinding-programs = 'unknown'\n");
    let line = same(|page| vec![page.rsplit("```toml\n").next().unwrap().split("```").next().unwrap().to_string()]).remove(0);
    f.write("with.toml", &format!("format = 1\nname = 'with'\n{line}"));
    f.tells("cobaltite run --rules without.toml RULE.cbl", &nested, "", &example("there is no rule for"));
    f.shows("cobaltite run --rules without.toml --rules with.toml RULE.cbl", &nested, "found\n");
    f.shows("cobaltite run --rules without.toml RULE.cbl", &changed(NAMES, "CALL \"S2\"", "CALL \"EXTY\""), "found\n");
}

/// With CASE no page settles the letters of a name without quotation marks (HRCDRHCDIR1R, HRLHLHCLANU005): the point UCA082, and each remedy
/// of the guide, in run and in Java.
#[test]
fn small_letters_with_case_hrcdrhcdir1r_hrlhlhclanu005() {
    let f = Folder::new("letters");
    let (small, run, message) = (example("PROGRAM-ID. sub.\n"), example("MF SMALL.cbl"), example("CALL of sub, which finds"));
    f.tells(&run, &small, "", &message);
    let quoted = changed(&changed(&small, "PROGRAM-ID. sub.", "PROGRAM-ID. \"sub\"."), "END PROGRAM sub.", "END PROGRAM \"sub\".");
    f.shows(&run, &quoted, "sub\nnone\n");
    f.shows(&run, &changed(&small, "$SET CASE", "$SET CASE FOLDCALLNAME\"UPPER\""), "sub\nsub\n");
    f.shows(&run, &changed(&small, "$SET CASE", "$SET NOCASE"), "sub\nsub\n");
    // A CALL without a phrase settles the name for what comes after it.
    f.shows(&run, &changed(&small, "CALL \"sub\" ON EXCEPTION DISPLAY \"none\" END-CALL", "CALL \"sub\""), "sub\nnone\n");
    f.shows("cobaltite run --dialect MF --unspecified UCA082=unguaranteed SMALL.cbl", &small, "sub\nnone\n");
    f.tells("cobaltite java --dialect MF --unspecified UCA082=unguaranteed -o out SMALL.cbl", &small, "", "UCA082 is accepted, which Java does not follow");
    assert!(!f.0.join("out").exists() || std::fs::read_dir(f.0.join("out")).unwrap().next().is_none(), "nothing is written");
    let check = same(|page| page.split('`').filter(|c| c.starts_with("cobaltite check --json --for run,compile")).map(str::to_string).collect()).remove(0);
    f.write("SMALL.cbl", &small);
    let (accepted, document, errors) = f.command(&format!("{check} --dialect MF SMALL.cbl"));
    assert!(accepted, "{errors}");
    assert_eq!(document.matches("\"run.program.letters\"").count(), 2, "{document}");
    // The capital letters of a SET ... TO ENTRY with FOLD-CALL-NAME"LOWER" are in `call_cases` (CALLS-1335, 1336).
}

/// The arguments of a CALL in check and lint with CASE (HRCDRHCDIR1R, HRLHLHCLANU005): the example of the guide, and its CALL in the letters of the program.
#[test]
fn arguments_with_case_hrcdrhcdir1r_hrlhlhclanu005() {
    let f = Folder::new("arguments");
    let (source, check, message) = (example("CALL \"SUB\" USING A"), example("MF LETTERS.cbl"), example("SUB uses 5 bytes of L"));
    f.shows("cobaltite run --dialect MF LETTERS.cbl", &source, "none\n");
    for (name, passes) in [("\"SUB\"", true), ("\"sub\"", false)] {
        f.write("LETTERS.cbl", &changed(&source, "CALL \"SUB\"", &format!("CALL {name}")));
        for command in [check.trim().to_string(), check.trim().replace("check", "lint")] {
            let (ended, out, errors) = f.command(&command);
            assert_eq!((ended, (out + &errors).contains(message.trim())), (passes, !passes), "{command} {name}: {errors}");
        }
    }
    // The same by an item (CALLS-1630).
    let statements = example("MOVE \"sub\" TO PGM");
    let by_item = changed(&source, "           CALL \"SUB\" USING A ON EXCEPTION DISPLAY \"none\" END-CALL\n", &statements);
    let by_item = changed(&by_item, "       01 A PIC X(2)", "       01 PGM PIC X(8).\n       01 A PIC X(2)");
    for (name, passes) in [("\"SUB\"", true), ("\"sub\"", false)] {
        f.write("LETTERS.cbl", &changed(&by_item, "MOVE \"sub\"", &format!("MOVE {name}")));
        for command in [check.trim().to_string(), check.trim().replace("check", "lint")] {
            let (ended, out, errors) = f.command(&command);
            assert_eq!((ended, (out + &errors).contains(message.trim())), (passes, !passes), "{command} {name} in an item: {errors}");
        }
    }
}

/// The graph of the same example (HRCDRHCDIR1R, HRLHLHCLANU005), and with the CALL in the letters of the program.
#[test]
fn graph_with_case_hrcdrhcdir1r_hrlhlhclanu005() {
    let f = Folder::new("graph");
    let source = example("CALL \"SUB\" USING A");
    f.write("cobaltite.toml", "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n");
    std::fs::create_dir_all(f.0.join("src")).unwrap();
    for (name, is_called) in [("\"SUB\"", false), ("\"sub\"", true)] {
        f.write("src/LETTERS.cbl", &changed(&source, "CALL \"SUB\"", &format!("CALL {name}")));
        let out = format!("out-{is_called}");
        let (ended, _, errors) = f.command(&format!("cobaltite analyze --compress none --project . -o {out}"));
        assert!(ended, "{errors}");
        let graph: Vec<serde_json::Value> = std::fs::read_to_string(f.0.join(out).join("graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let called: Vec<&serde_json::Value> = graph.iter().filter(|v| v["label"] == "CALLS").map(|v| &v["end"]["id"]).collect();
        assert_eq!(called, if is_called { vec!["program:SUB"] } else { vec![] });
        let is_told = graph.iter().any(|v| v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found")));
        assert_eq!((is_told, graph.iter().any(|v| v["id"] == "missing:SUB")), (!is_called, !is_called), "{name}");
    }
}

/// A program called by the name of its file (prcall of Server Express 2.0; HRLHLHPDF804): the example of the guide, the message for a second name, and the
/// remedies.
#[test]
fn a_program_called_by_its_file_hrlhlhpdf804() {
    let f = Folder::new("by-file");
    let (main, orders) = (example("CALL \"ORDERS\" ON EXCEPTION"), example("PROGRAM-ID. TAKE-ORDER."));
    let (command, message) = (example("MAIN.cbl ORDERS.cbl"), example("under its file name ORDERS"));
    let run = |main: &str| {
        f.write("MAIN.cbl", main);
        f.write("ORDERS.cbl", &orders);
        f.command(command.trim())
    };
    let stop = "           STOP RUN.\n";
    let after = |more: &str| changed(&main, stop, &format!("{more}{stop}"));
    let (ended, out, errors) = run(&main);
    assert_eq!((ended, out.as_str()), (true, "order\n"), "{errors}");
    let own = "           CALL \"TAKE-ORDER\"\n";
    let (ended, out, errors) = run(&after(own));
    assert_eq!((ended, out.as_str()), (false, "order\n"), "{errors}");
    assert!(errors.contains(message.trim()) && errors.contains("UCA083"), "{errors}");
    for (more, shown) in [(format!("           CANCEL \"ORDERS\"\n{own}"), "order\norder\n"), ("           CALL \"ORDERS\"\n".to_string(), "order\norder\n")] {
        let (ended, out, errors) = run(&after(&more));
        assert_eq!((ended, out.as_str()), (true, shown), "{more}: {errors}");
    }
    let (ended, _, errors) = run(&after("           CANCEL \"TAKE-ORDER\"\n"));
    assert!(!ended && errors.contains("CANCEL of TAKE-ORDER") && errors.contains("UCA083"), "{errors}");
}

/// ADDRESS OF PROGRAM (HRLHLHCLANU045F012): the example of the guide with its warning, and with the program given.
#[test]
fn address_of_program_hrlhlhclanu045f012() {
    let f = Folder::new("address");
    let (source, run) = (example("ADDRESS OF PROGRAM N\n"), example("MF ADDRESS.cbl"));
    f.write("ADDRESS.cbl", &source);
    let (ended, out, errors) = f.command(&run);
    assert_eq!((ended, out), (true, "no RATE\n".to_string()), "{errors}");
    assert!(errors.contains(example("warning: ADDRESS OF PROGRAM N").trim()), "{errors}");
    f.shows(&run, &(source + "       PROGRAM-ID. RATE.\n       PROCEDURE DIVISION.\n           DISPLAY \"rate\"\n           GOBACK.\n       END PROGRAM RATE.\n"), "rate\n");
}

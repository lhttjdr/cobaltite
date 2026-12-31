//! Rule files from what the programs of `probe` displayed with cobc 3.2.

use std::path::Path;

use cobaltite_rules::{probe, Rules};

const MEASURED: [(&str, &str, &[&str]); 3] = [
    ("default", include_str!("probe/cobc-3.2-default.txt"), &["GC"]),
    ("ibm", include_str!("probe/cobc-3.2-ibm.txt"), &["GC", "GC+IBM"]),
    ("mf", include_str!("probe/cobc-3.2-mf.txt"), &["GC", "GC+MF"]),
];

fn load(names: &[String]) -> Rules {
    Rules::load(names, Path::new("")).unwrap()
}

fn file(output: &str, extends: &[String]) -> String {
    probe::rules(output, "new", &load(extends), extends).unwrap()
}

/// cobc accepts the statements of the communication module, but they do nothing, so no
/// program can tell which rule it has. What `by-value` and `pointers` are about does not
/// compile, or crashes, where it is the other one. Classes and RECURSIVE are not executed for it. The others are for Micro Focus or options
/// of IBM, or need something from outside of the program. `run.remainder` was measured by hand with
/// -std=default, ibm, mf and cobol85: the whole quotient in all four (docs/dialects/compatibility/README.md).
/// `run.performs-left` was measured with programs of its own (apps/cobaltite-cli/tests/control_cases.txt, `dialect GC`).
/// `run.literals-of-add` with the programs of design/probes/gc-add-below-zero/receivers.txt, `run.renames-moves` with those of design/probes/renames-moves.
const NOT_MEASURED: &str = "\n# Not measured:\n#   run.remainder\n#   run.comp-5\n#   run.comp-5-moves\n#   run.binary-byte-order\n#   run.size-error-decimal\n#   run.size-error-binary\n#   run.size-error-bytes\n#   run.not-on-size-error-alone\n#   run.literals-of-add\n#   run.renames-moves\n#   run.zoned-moves\n#   run.sign-of-zero\n#   run.stop-with-text\n#   run.json-and-xml\n#   run.json-all-suppressed\n#   run.quote\n#   run.integer-dates\n#   run.screens\n#   run.environment\n#   run.performs-left\n#   run.external-record-names\n#   run.by-value\n#   run.pointers\n#   run.objects\n#   run.dbcs-environment\n#   run.recursion\n#   run.finding-programs\n#   run.fractional-position\n#   run.unstring\n#   run.numval-comma\n#   run.string-operands\n#   run.communication\n#   run.configuration\n#   run.files.variable-contents\n#   run.files.line-sequential\n#   run.files.longer-in-indd-outdd\n\n";

/// With -std=default nothing can follow a table with OCCURS DEPENDING ON.
const DOES_NOT_COMPILE: &str = "#   storage.after-variable-table\n";

fn is_all_the_same(file: &str) -> bool {
    let file = file.replace(DOES_NOT_COMPILE, "");
    // Nothing else is missing.
    // Those which are measured need no values of their own.
    file.matches("\n[").count() == 1 && file.contains("\n[evidence]") && file.contains(NOT_MEASURED)
}

#[test]
fn agrees_with_the_built_in_rules() {
    for (name, output, built_in) in MEASURED {
        let names: Vec<String> = built_in.iter().map(|n| n.to_string()).collect();
        let text = file(output, &names);
        assert!(is_all_the_same(&text), "{name}: {text}");
        assert_eq!(text.contains(DOES_NOT_COMPILE), name == "default", "{text}");

        // From any others, the new file makes all what was measured.
        for base in ["IBM", "HITACHI"] {
            let text = file(output, &[base.into()]);
            assert!(!is_all_the_same(&text), "{text}");
            let path = std::env::temp_dir().join(format!("cobaltite-probe-{}-{name}-{base}.toml", std::process::id()));
            std::fs::write(&path, &text).unwrap();
            let again = file(output, &[path.display().to_string()]);
            std::fs::remove_file(&path).unwrap();
            assert!(is_all_the_same(&again), "{name}: {text}\n{again}");
        }
    }
}

/// The other values of -std, where more is not measured, as their programs use what cobc then
/// does not have, or COMP-1, COMP-2 and COMP-5 stand for other usages. The last is what the
/// rule file has otherwise, on purpose: with -std=acu the programs were compiled with
/// -fno-console-is-crt, so ACCEPT was not on the screen, as it is with -std=acu alone.
const OTHERS: [(&str, &str, &str); 5] = [
    ("COBOL85", include_str!("probe/cobc-3.2-cobol85.txt"), ""),
    ("MVS", include_str!("probe/cobc-3.2-mvs.txt"), ""),
    ("RM", include_str!("probe/cobc-3.2-rm.txt"), ""),
    ("GCOS", include_str!("probe/cobc-3.2-gcos.txt"), ""),
    ("ACU", include_str!("probe/cobc-3.2-acu.txt"), "[run]\naccept = \"numbers\"\n"),
];

#[test]
fn agrees_with_the_rules_of_other_standards() {
    for (name, output, differs) in OTHERS {
        let names = vec!["GC".to_string(), format!("GC+{name}")];
        let text = file(output, &names);
        assert!(text.contains(differs), "{name}: {text}");
        let text = text.replacen(differs, "", 1);
        assert!(text.matches("\n[").count() == 1 && text.contains("\n[evidence]"), "{name}: {text}");
    }
}

#[test]
fn output_which_cannot_be_right() {
    let of = |output: &str| probe::rules(output, "new", &load(&["IBM".into()]), &["IBM".into()]).unwrap_err();
    assert!(of("hello").contains("no line has RULE in it"));
    assert!(of("RULE INDEX 01 0004\nRULE INDEX 01 0008").contains("two results for INDEX 1"));
    assert!(of("RULE COMP-S 01 0002").contains("the output for COMP-S is not complete"));
    assert!(of("RULE ADDRESS 01 0060").contains("could not measure ADDRESS 1"));
    assert!(of("RULE run.inspect by-phrase\nRULE run.inspect by-position").contains("different results for run.inspect"));
    assert!(of("RULE run.inspect sideways").contains("run.inspect must be"));
    assert!(of("RULE run.colour blue").contains("not what the programs display"));
    // There can be more on each line.
    let log = "12.01.07 JOB1 RULE INDEX 01 0008 ";
    assert!(probe::rules(log, "new", &load(&["IBM".into()]), &[]).unwrap().contains("[storage]\nindex = 8\n"));
}

#[test]
fn how_programs_are_executed() {
    let of = |output: &str, base: &str| probe::rules(output, "new", &load(&[base.into()]), &[base.into()]).unwrap();
    // It ended with an error.
    assert!(of("RULE run.division-by-zero started", "GC").contains("[run]\ndivision-by-zero = \"error\"\n"));
    assert!(of("RULE run.division-by-zero started", "IBM").contains("extends.\n[evidence]\n\"run.division-by-zero\" = \"measured\"\n"));
    assert!(of("RULE run.sort.return-after-end started", "GC").contains("[run.sort]\nreturn-after-end = \"error\"\n"));
    assert!(of("RULE run.sort.missing-files started", "GC").contains("[run.sort]\nmissing-files = \"error\"\n"));
    let closed = "RULE run.files.declaratives-after-close started";
    assert!(of(closed, "GC").contains("[run.files]\ndeclaratives-after-close = \"no\"\n"));
    // Neither of those which we know.
    assert!(of("RULE run.files.status other", "GC").contains("[run.files]\nstatus = \"unknown\"\n"));
    assert!(of("RULE run.inspect other", "GC").ends_with("[run]\ninspect = \"unknown\"\n"));
    assert!(of("RULE run.max-digits 18\nRULE run.max-digits 31", "GC").contains("[run]\nmax-digits = 31\n"));
    // Told by the user, as its program does not compile then.
    assert!(of("RULE run.debug-subjects procedures", "GC").contains("[run]\ndebug-subjects = \"procedures\"\n"));
    assert!(of("RULE run.length-digits 09", "GC").contains("[run]\nlength-digits = 9\n"));
    assert!(of("RULE run.display-comp-5 shown:001.50", "GC").contains("[run]\ndisplay-comp-5 = \"as-described\"\n"));
    // The sign of COMP-3 in front is what the rules of Micro Focus have already, and those of GnuCOBOL not (docs/evidence/micro-focus.md#mf-display-signs).
    assert!(!of("RULE run.display-numbers shown:-15", "MF").contains("display-numbers = "));
    assert!(of("RULE run.display-numbers shown:-15", "GC").contains("[run]\ndisplay-numbers = \"digits-and-sign\"\n"));
    // It cannot be told where DISPLAY has neither points nor signs.
    assert!(of("RULE run.display-comp-5 shown:0000000150", "IBM").contains("# Not measured:") && !of("RULE run.display-comp-5 shown:0000000150", "IBM").contains("[run]"));
}

#[test]
fn what_is_accepted() {
    let of = |output: &str, base: &str| probe::rules(output, "new", &load(&[base.into()]), &[base.into()]);
    let text = of("RULE MV0603 accepted\nRULE CM0309 refused\nRULE TY01 accepted", "IBM").unwrap();
    assert!(text.contains("\n[move.decimal]\nalphanumeric = true\n") && text.contains("\n[types]\nmove-decimal-literals = true\n"), "{text}");
    assert!(text.contains("\n[compare.alphanumeric]\nfloating-point = false\n") && text.contains("\"move.decimal.alphanumeric\" = \"measured\""));
    assert!(of("RULE MV0603 accepted\nRULE MV0603 refused", "IBM").unwrap_err().contains("both accepted and refused"));
    assert!(of("RULE MV0603 perhaps", "IBM").unwrap_err().contains("not what the programs display"));
}

/// In fixed format, the text ends in column 72.
#[test]
fn programs_fit_in_the_lines() {
    for (name, text) in probe::programs() {
        assert!(text.lines().all(|l| l.len() <= 72 && l.is_ascii()), "{name}");
        assert!(text.contains(&format!("PROGRAM-ID. {name}.")));
    }
}

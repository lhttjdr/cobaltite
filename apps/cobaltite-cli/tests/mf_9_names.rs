//! Micro Focus 9.0: the eight words newly reserved at 9.0 used as names without `--strict`, the strict widening of
//! `defined_names`, the messages of undefined reserved names and of FREE after a bare verb (ppu1743704978514), the
//! ASSIGN message of 9.0 (eci1743705375553, HRLHLHPDF209) and `::` on pointers below 10.0 (GUID-66AAEFB6;
//! design/mf-9-names.md, cases RAD-089 to RAD-149).

use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::{json, Value};

const TITLE9: &str = "Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22)";
const PAGE: &str = "ppu1743704978514";

/// The warning without `--strict` (design/mf-9-names.md, texts 1a and 1b).
fn warning(word: &str) -> String {
    let earlier = if word == "FREE" || word == "ALLOCATE" { "" } else { " or $SET MFLEVEL\"18\"" };
    format!("{word} is a reserved word of {TITLE9} and is used as a name. Give it another name, or put $SET REMOVE\"{word}\"{earlier} at the start of the source ({PAGE}).")
}

/// The old strict text, unchanged.
fn strict_text(word: &str) -> String {
    format!("{word} is a reserved word of {TITLE9}.")
}

/// The suffix of an undefined name which is one of the four words that reach it (text 2).
fn hint(word: &str) -> String {
    format!("{word} is not defined: {word} is a reserved word of {TITLE9}. Give it another name, or declare it and put $SET REMOVE\"{word}\" or $SET MFLEVEL\"18\" at the start of the source ({PAGE}).")
}

/// The suffix for `MOVE FREE TO X` and `ADD FREE TO X` (text 3).
fn free_hint(verb: &str) -> String {
    format!("TO is not defined: FREE is a reserved word of {TITLE9} and starts a FREE statement, so {verb} has no operand. To use FREE as a name, give it another name, or declare FREE and put $SET REMOVE\"FREE\" at the start of the source ({PAGE}).")
}

/// The reason of pointer dereferencing below 10.0 (text 5).
const POINTER: &str = "pointer dereferencing came with 10.0, level 23 (Cumulative Changes 12.0, p. 32); What's New 9.0 (GUID-66AAEFB6) names :: as a qualifier for data names and when dereferencing pointers, but no page of 9.0 gives its form";

/// `01 JSON` at 7:11, moved to X and shown: RAD-089.
const WARN: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 X PIC X(4).\n      * a comment\n       01 JSON PIC X(4) VALUE \"ABCD\".\n       PROCEDURE DIVISION.\n           MOVE JSON TO X.\n           DISPLAY X.\n           STOP RUN.\n";

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-9-names-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn run(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let out = self.command(args);
        (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
    }

    fn command(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&self.0).env_remove("COBDATA").output().unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A compilation unit in fixed format: each line starts at column 8; a `$SET` line at column 7.
fn unit(lines: &str) -> String {
    lines.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect()
}

/// `cobaltite` with the dialect `MF:VC-9.0` and `--rules MF` before the arguments.
fn mf9_call(f: &Folder, command: &str, more: &[&str]) -> (Option<i32>, String, String) {
    let mut args = vec![command];
    args.extend_from_slice(more);
    args.extend(["--dialect", "MF:VC-9.0", "--rules", "MF"]);
    f.run(&args)
}

/// The warning of `01 JSON` without `--strict` in `run`, `compile`, `java`, `check` and `lint` of the options: exit 0,
/// once, in the word shape of each, with `--json` as a diagnostic of kind syntax and id `check.syntax.warning`, with
/// `parse` and `batch`; `format` says nothing; with `--strict` the old text alone (RAD-089, RAD-105, RAD-120).
#[test]
fn warning_without_strict_in_the_options_commands_ppu1743704978514() {
    let f = Folder::new("options-warning");
    f.write("PROG.cbl", WARN);
    let w = warning("JSON");
    let at = format!("PROG.cbl: warning: 7:11: {w}");
    for command in ["run", "java"] {
        let (code, out, err) = mf9_call(&f, command, &["PROG.cbl"]);
        assert_eq!(code, Some(0), "{command}: {err}");
        assert_eq!(err.matches(&at).count(), 1, "{command}: {err}");
        if command == "run" {
            assert_eq!(out, "ABCD\n", "{err}");
        }
    }
    let (code, _, err) = mf9_call(&f, "compile", &["--emit-llvm", "-o", "PROG", "PROG.cbl"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(err.matches(&at).count(), 1, "{err}");
    assert!(f.0.join("PROG.ll").exists());
    for command in ["check", "lint"] {
        let (code, _, err) = mf9_call(&f, command, &["PROG.cbl"]);
        assert_eq!(code, Some(0), "{command}: {err}");
        assert_eq!(err.matches(&at).count(), 1, "{command}: {err}");
    }
    // --json: one diagnostic at 7:11, warning, kind syntax, id check.syntax.warning.
    for command in ["run", "check", "lint"] {
        let (code, out, err) = mf9_call(&f, command, &["--json", "PROG.cbl"]);
        assert_eq!(code, Some(0), "{command}: {err}");
        let document: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{command}: {e}: {out} {err}"));
        let found: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.syntax.warning").collect();
        assert_eq!(found.len(), 1, "{command}: {document}");
        let d = found[0];
        assert_eq!((&d["severity"], &d["kind"], &d["text"]), (&json!("warning"), &json!("syntax"), &json!(w)), "{command}: {d}");
        assert_eq!((&d["position"]["file"], &d["position"]["line"], &d["position"]["column"]), (&json!("PROG.cbl"), &json!(7), &json!(11)), "{command}: {d}");
    }
    // parse and batch print it; format says nothing.
    let (code, _, err) = mf9_call(&f, "parse", &["PROG.cbl"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(err.contains(&at), "{err}");
    let (code, out, err) = mf9_call(&f, "batch", &["PROG.cbl"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.lines().any(|l| l.starts_with("PROG.cbl\t") && l.contains(&format!("W@7:11 {w} | "))), "{out} {err}");
    let (code, out, err) = f.run(&["format", "--dialect", "MF:VC-9.0", "--rules", "MF", "PROG.cbl"]);
    assert_eq!((code, out.as_str()), (Some(0), ""), "{err}");
    assert!(!err.contains(&w), "{err}");
    assert!(std::fs::read_to_string(f.0.join("PROG.cbl")).unwrap().contains("01 JSON PIC X(4)"), "{err}");
    // --strict: old text alone, exit 1, the program not run.
    let s = strict_text("JSON");
    for command in ["run", "check", "lint", "java"] {
        let (code, out, err) = mf9_call(&f, command, &["--strict", "PROG.cbl"]);
        assert_eq!(code, Some(1), "{command}: {err}");
        assert_eq!(err.matches(&s).count(), 1, "{command}: {err}");
        assert!(!err.contains("and is used as a name"), "{command}: {err}");
        if command == "run" {
            assert_eq!(out, "", "{err}");
        }
    }
    let (code, _, err) = mf9_call(&f, "compile", &["--strict", "--emit-llvm", "-o", "STOPPED", "PROG.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(err.matches(&s).count(), 1, "{err}");
    assert!(!f.0.join("STOPPED.ll").exists());
}

/// A project with `dialect = "MF:VC-9.0"` and `rules = ["MF"]`: without strict every command prints the warning once
/// and exits 0 (`run`, `java` and `compile` as `PROG.cbl:7:11: <text>`, `check` and `lint` as `PROG.cbl: warning:
/// 7:11: <text>`); with strict = true `check` and `lint` exit 1, and `run`, `java` and `compile` print the old text
/// once and go on (RAD-119).
#[test]
fn warning_in_a_project_rad_119() {
    let f = Folder::new("project");
    f.write("PROG.cbl", WARN);
    let w = warning("JSON");
    let s = strict_text("JSON");
    let toml = |strict: bool| format!("[project]\nsources = [\".\"]\n\n[source]\ndialect = \"MF:VC-9.0\"\nrules = [\"MF\"]\nstrict = {strict}\n");
    f.write("cobaltite.toml", &toml(false));
    for command in ["run", "java"] {
        let (code, out, err) = f.run(&[command, "--project", ".", "PROG.cbl"]);
        assert_eq!(code, Some(0), "{command}: {err}");
        assert_eq!(err.matches(&format!("PROG.cbl:7:11: {w}")).count(), 1, "{command}: {err}");
        if command == "run" {
            assert_eq!(out, "ABCD\n", "{err}");
        } else {
            assert!(out.contains("public class Prog"), "{out}");
        }
    }
    let (code, _, err) = f.run(&["compile", "--emit-llvm", "-o", "PROG", "--project", ".", "PROG.cbl"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(err.matches(&format!("PROG.cbl:7:11: {w}")).count(), 1, "{err}");
    assert!(f.0.join("PROG.ll").exists());
    for command in ["check", "lint"] {
        let (code, _, err) = f.run(&[command, "--project", ".", "PROG.cbl"]);
        assert_eq!(code, Some(0), "{command}: {err}");
        assert_eq!(err.matches(&format!("PROG.cbl: warning: 7:11: {w}")).count(), 1, "{command}: {err}");
    }
    f.write("cobaltite.toml", &toml(true));
    for command in ["check", "lint"] {
        let (code, _, err) = f.run(&[command, "--project", ".", "PROG.cbl"]);
        assert_eq!(code, Some(1), "{command}: {err}");
        assert_eq!(err.matches(&format!("PROG.cbl: warning: 7:11: {s}")).count(), 1, "{command}: {err}");
        assert!(!err.contains("and is used as a name"), "{command}: {err}");
    }
    for command in ["run", "java"] {
        let (code, out, err) = f.run(&[command, "--project", ".", "PROG.cbl"]);
        assert_eq!(code, Some(0), "{command}: {err}");
        assert_eq!(err.matches(&format!("PROG.cbl:7:11: {s}")).count(), 1, "{command}: {err}");
        assert!(!err.contains("and is used as a name"), "{command}: {err}");
        if command == "run" {
            assert_eq!(out, "ABCD\n", "{err}");
        }
    }
    let (code, _, err) = f.run(&["compile", "--emit-llvm", "-o", "PROGS", "--project", ".", "PROG.cbl"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(err.matches(&format!("PROG.cbl:7:11: {s}")).count(), 1, "{err}");
    assert!(f.0.join("PROGS.ll").exists());
}

/// `DECLARE JSON AS BINARY-LONG.` in the PROCEDURE DIVISION at 9.0: without `--strict` it runs and prints
/// `+0000000001`, with one warning at the name of DECLARE; with `--strict` the old text alone (RAD-098).
#[test]
fn declare_json_in_procedure_division_rad_098() {
    let f = Folder::new("declare-json");
    f.write("PROG.cbl", &unit("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(4).\nPROCEDURE DIVISION.\nDECLARE JSON AS BINARY-LONG.\nMOVE 1 TO JSON.\nDISPLAY JSON.\nSTOP RUN."));
    let (code, out, err) = mf9_call(&f, "run", &["PROG.cbl"]);
    assert_eq!((code, out.as_str()), (Some(0), "+0000000001\n"), "{err}");
    assert_eq!(err.matches(&format!("PROG.cbl: warning: 7:16: {}", warning("JSON"))).count(), 1, "{err}");
    for command in ["check", "lint", "run"] {
        let (code, out, err) = mf9_call(&f, command, &["--strict", "PROG.cbl"]);
        assert_eq!(code, Some(1), "{command}: {err}");
        assert_eq!(err.matches(&strict_text("JSON")).count(), 1, "{command}: {err}");
        if command == "run" {
            assert_eq!(out, "", "{err}");
        }
    }
}

/// The sixteen positions which `defined_names` gains: without `--strict` a name of the eight warns once; with
/// `--strict` the old text alone; and `ACCESS`, outside the eight, is reported under `--strict` only, in all sixteen
/// positions, which were silent before (RAD-099 to RAD-103, RAD-141 to RAD-146).
#[test]
fn new_positions_and_access_strict_widening_rad_141_to_146() {
    let f = Folder::new("positions");
    let json: [(&str, &str); 16] = [
        ("decljson", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(4).\nPROCEDURE DIVISION.\nDECLARE JSON AS BINARY-LONG.\nMOVE 1 TO JSON.\nDISPLAY JSON.\nSTOP RUN."),
        ("func", "IDENTIFICATION DIVISION.\nFUNCTION-ID. JSON.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC 9.\nPROCEDURE DIVISION RETURNING X.\nMOVE 1 TO X\nGOBACK.\nEND FUNCTION JSON."),
        ("rd", "IDENTIFICATION DIVISION.\nPROGRAM-ID. RJ.\nDATA DIVISION.\nREPORT SECTION.\nRD JSON.\n01 G PIC X.\nPROCEDURE DIVISION.\nSTOP RUN."),
        ("rg", "IDENTIFICATION DIVISION.\nPROGRAM-ID. RJ.\nDATA DIVISION.\nREPORT SECTION.\nRD R1.\n01 JSON PIC X.\nPROCEDURE DIVISION.\nSTOP RUN."),
        ("class", "IDENTIFICATION DIVISION.\nCLASS-ID. JSON.\nPROCEDURE DIVISION.\nSTOP RUN.\nEND CLASS JSON."),
        ("iface", "IDENTIFICATION DIVISION.\nINTERFACE-ID. JSON.\nPROCEDURE DIVISION.\nMETHOD-ID. M1.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Y PIC X.\nPROCEDURE DIVISION.\nGOBACK.\nEND METHOD M1.\nEND INTERFACE JSON."),
        ("method", "IDENTIFICATION DIVISION.\nMETHOD-ID. JSON.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Y PIC X.\nPROCEDURE DIVISION.\nGOBACK.\nEND METHOD JSON."),
        ("prop", "IDENTIFICATION DIVISION.\nCLASS-ID. C1.\nPROCEDURE DIVISION.\nPROPERTY-ID. JSON BINARY-LONG.\nEND PROPERTY JSON.\nEND CLASS C1."),
        ("deleg", "IDENTIFICATION DIVISION.\nDELEGATE-ID. JSON.\nPROCEDURE DIVISION.\nEND DELEGATE JSON."),
        ("enum", "IDENTIFICATION DIVISION.\nENUM-ID. JSON.\n78 RED VALUE 1.\nEND ENUM JSON."),
        ("iter", "IDENTIFICATION DIVISION.\nITERATOR-ID. JSON.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION RETURNING L.\nMOVE \"A\" TO L.\nGOBACK.\nEND ITERATOR JSON."),
        ("vtype", "IDENTIFICATION DIVISION.\nVALUETYPE-ID. JSON.\nPROCEDURE DIVISION.\nEND VALUETYPE JSON."),
        ("attr", "IDENTIFICATION DIVISION.\nATTRIBUTE-ID. JSON.\nPROCEDURE DIVISION.\nEND ATTRIBUTE JSON."),
        ("prot", "IDENTIFICATION DIVISION.\nPROGRAM-ID. JSON IS PROTOTYPE.\nPROCEDURE DIVISION.\nEND PROGRAM JSON."),
        ("fprot", "IDENTIFICATION DIVISION.\nFUNCTION-ID. JSON IS PROTOTYPE.\nPROCEDURE DIVISION.\nEND FUNCTION JSON."),
        ("callprot", "IDENTIFICATION DIVISION.\nPROGRAM-ID. JSON IS EXTERNAL PROGRAM.\nPROCEDURE DIVISION.\nEND PROGRAM JSON."),
    ];
    for (name, text) in json {
        let file = format!("{name}.cbl");
        f.write(&file, &unit(text));
        for command in ["check", "lint"] {
            let (code, _, err) = mf9_call(&f, command, &[file.as_str()]);
            assert_eq!(code, Some(0), "{name} {command}: {err}");
            assert_eq!(err.matches(&warning("JSON")).count(), 1, "{name} {command}: {err}");
            let (code, _, err) = mf9_call(&f, command, &["--strict", file.as_str()]);
            assert_eq!(code, Some(1), "{name} {command}: {err}");
            assert_eq!(err.matches(&strict_text("JSON")).count(), 1, "{name} {command}: {err}");
        }
    }
    // run, compile and Java: the warning, then the refusal which the program has as today (RAD-141 to RAD-145).
    for (name, refused) in [
        ("iter", "not supported: what starts here is not a program, as it has no PROGRAM-ID, and only the first one of a file can have the name of the file (HRLHLHPDFX01)"),
        ("vtype", "not supported: JSON is not a program"),
        ("attr", "not supported: what starts here is not a program, as it has no PROGRAM-ID, and only the first one of a file can have the name of the file (HRLHLHPDFX01)"),
        ("prot", "there is no program, only prototypes, which are never executed (HRLHLHPDF601)"),
        ("fprot", "not supported yet: the function JSON is a prototype; define the function in front of the program"),
        ("callprot", "there is no program, only prototypes, which are never executed (HRLHLHPDF601)"),
    ] {
        let file = format!("{name}.cbl");
        for command in ["run", "java"] {
            let (code, _, err) = mf9_call(&f, command, &[file.as_str()]);
            assert_eq!(code, Some(1), "{name} {command}: {err}");
            assert_eq!(err.matches(&warning("JSON")).count(), 1, "{name} {command}: {err}");
            assert!(err.contains(refused), "{name} {command}: {err}");
        }
        let (code, _, err) = mf9_call(&f, "compile", &["--emit-llvm", "-o", name, file.as_str()]);
        assert_eq!(code, Some(1), "{name} compile: {err}");
        assert_eq!(err.matches(&warning("JSON")).count(), 1, "{name} compile: {err}");
        assert!(err.contains(refused), "{name} compile: {err}");
        assert!(!f.0.join(format!("{name}.ll")).exists());
    }
    // ACCESS, not one of the eight, in the sixteen positions: silent without --strict, old text with it (RAD-146).
    let access: [(&str, &str); 16] = [
        ("declacc", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(4).\nPROCEDURE DIVISION.\nDECLARE ACCESS AS BINARY-LONG.\nMOVE 1 TO ACCESS.\nDISPLAY ACCESS.\nSTOP RUN."),
        ("classacc", "IDENTIFICATION DIVISION.\nCLASS-ID. ACCESS.\nPROCEDURE DIVISION.\nEND CLASS ACCESS."),
        ("ifaceacc", "IDENTIFICATION DIVISION.\nINTERFACE-ID. ACCESS.\nPROCEDURE DIVISION.\nEND INTERFACE ACCESS."),
        ("rdacc", "IDENTIFICATION DIVISION.\nPROGRAM-ID. RJ.\nDATA DIVISION.\nREPORT SECTION.\nRD ACCESS.\n01 G PIC X.\nPROCEDURE DIVISION.\nSTOP RUN."),
        ("rgacc", "IDENTIFICATION DIVISION.\nPROGRAM-ID. RJ.\nDATA DIVISION.\nREPORT SECTION.\nRD R1.\n01 ACCESS PIC X.\nPROCEDURE DIVISION.\nSTOP RUN."),
        ("funcacc", "IDENTIFICATION DIVISION.\nFUNCTION-ID. ACCESS.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC 9.\nPROCEDURE DIVISION RETURNING X.\nMOVE 1 TO X\nGOBACK.\nEND FUNCTION ACCESS."),
        ("methodacc", "IDENTIFICATION DIVISION.\nMETHOD-ID. ACCESS.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Y PIC X.\nPROCEDURE DIVISION.\nGOBACK.\nEND METHOD ACCESS."),
        ("propacc", "IDENTIFICATION DIVISION.\nCLASS-ID. C1.\nPROCEDURE DIVISION.\nPROPERTY-ID. ACCESS BINARY-LONG.\nEND PROPERTY ACCESS.\nEND CLASS C1."),
        ("delegacc", "IDENTIFICATION DIVISION.\nDELEGATE-ID. ACCESS.\nPROCEDURE DIVISION.\nEND DELEGATE ACCESS."),
        ("enumacc", "IDENTIFICATION DIVISION.\nENUM-ID. ACCESS.\n78 RED VALUE 1.\nEND ENUM ACCESS."),
        ("iteracc", "IDENTIFICATION DIVISION.\nITERATOR-ID. ACCESS.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION RETURNING L.\nMOVE \"A\" TO L.\nGOBACK.\nEND ITERATOR ACCESS."),
        ("vtypeacc", "IDENTIFICATION DIVISION.\nVALUETYPE-ID. ACCESS.\nPROCEDURE DIVISION.\nEND VALUETYPE ACCESS."),
        ("attracc", "IDENTIFICATION DIVISION.\nATTRIBUTE-ID. ACCESS.\nPROCEDURE DIVISION.\nEND ATTRIBUTE ACCESS."),
        ("protacc", "IDENTIFICATION DIVISION.\nPROGRAM-ID. ACCESS IS PROTOTYPE.\nPROCEDURE DIVISION.\nEND PROGRAM ACCESS."),
        ("fprotacc", "IDENTIFICATION DIVISION.\nFUNCTION-ID. ACCESS IS PROTOTYPE.\nPROCEDURE DIVISION.\nEND FUNCTION ACCESS."),
        ("callprotacc", "IDENTIFICATION DIVISION.\nPROGRAM-ID. ACCESS IS EXTERNAL PROGRAM.\nPROCEDURE DIVISION.\nEND PROGRAM ACCESS."),
    ];
    for (name, text) in access {
        let file = format!("{name}.cbl");
        f.write(&file, &unit(text));
        for command in ["check", "lint"] {
            let (code, _, err) = mf9_call(&f, command, &[file.as_str()]);
            assert_eq!(code, Some(0), "{name} {command}: {err}");
            assert!(!err.contains("is a reserved word"), "{name} {command}: {err}");
            let (code, _, err) = mf9_call(&f, command, &["--strict", file.as_str()]);
            assert_eq!(code, Some(1), "{name} {command}: {err}");
            assert_eq!(err.matches(&strict_text("ACCESS")).count(), 1, "{name} {command}: {err}");
        }
    }
    // DECLARE local ACCESS ran with --strict before and now stops in run, compile and Java; without strict it runs.
    let (code, out, err) = mf9_call(&f, "run", &["declacc.cbl"]);
    assert_eq!((code, out.as_str()), (Some(0), "+0000000001\n"), "{err}");
    assert!(!err.contains("is a reserved word"), "{err}");
    for command in ["run", "java"] {
        let (code, _, err) = mf9_call(&f, command, &["--strict", "declacc.cbl"]);
        assert_eq!(code, Some(1), "{command}: {err}");
        assert!(err.contains(&strict_text("ACCESS")), "{command}: {err}");
    }
    let (code, _, err) = mf9_call(&f, "compile", &["--strict", "--emit-llvm", "-o", "declacc", "declacc.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains(&strict_text("ACCESS")), "{err}");
    assert!(!f.0.join("declacc.ll").exists());
}

/// The undefined-name messages of the eight words at 9.0 in run, check, lint and Java (text 2), and of `MOVE FREE TO
/// X` and `ADD FREE TO X` (text 3), with the boundaries which keep their messages and their exit codes, and the
/// dialects which have none of it (RAD-109 to RAD-117, RAD-138, RAD-139).
#[test]
fn undefined_messages_and_boundaries_rad_109_to_117() {
    let f = Folder::new("undefined");
    let program = |data: &str, procedure: &str| unit(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN."));
    let check_all = |file: &str, expected: &str| {
        for command in ["run", "check", "lint", "java"] {
            let (code, out, err) = mf9_call(&f, command, &[file]);
            let told = format!("{out}{err}");
            assert_eq!(code, Some(1), "{file} {command}: {told}");
            assert!(told.contains(expected), "{file} {command}: {told}");
            assert!(!told.contains("is used as a name"), "{file} {command}: {told}");
        }
    };
    // RAD-109 to RAD-112: DISPLAY of the four words.
    for word in ["JSON", "END-JSON", "DECLARE", "POINTER-32"] {
        let file = format!("{word}.cbl");
        f.write(&file, &program("01 X PIC X(4).", &format!("DISPLAY {word}.")));
        check_all(&file, &hint(word));
        let (_, _, err) = mf9_call(&f, "run", &[file.as_str()]);
        assert_eq!(err.matches(&hint(word)).count(), 1, "{word}: {err}");
    }
    // RAD-113: MOVE X TO JSON and FREE JSON.
    for (name, procedure) in [("movejson", "MOVE X TO JSON."), ("freejson", "FREE JSON.")] {
        let file = format!("{name}.cbl");
        f.write(&file, &program("01 X PIC X(4).", procedure));
        check_all(&file, &hint("JSON"));
    }
    // RAD-138, RAD-139: qualified names.
    f.write("qualjson.cbl", &program("01 G PIC X(4).", "DISPLAY JSON OF G."));
    for command in ["run", "check", "lint", "java"] {
        let (code, out, err) = mf9_call(&f, command, &["qualjson.cbl"]);
        let told = format!("{out}{err}");
        assert_eq!(code, Some(1), "{command}: {told}");
        assert!((told.contains("JSON OF G is not defined") || told.contains(&hint("JSON"))) && told.contains("ppu1743704978514"), "{command}: {told}");
    }
    f.write("xofjson.cbl", &program("", "DISPLAY X OF JSON."));
    for command in ["run", "check", "lint", "java"] {
        let (code, out, err) = mf9_call(&f, command, &["xofjson.cbl"]);
        let told = format!("{out}{err}");
        assert_eq!(code, Some(1), "{command}: {told}");
        assert!(told.contains("X OF JSON is not defined") || told.contains("X is not defined"), "{command}: {told}");
        assert!(!told.contains("reserved word"), "{command}: {told}");
    }
    // RAD-116: MOVE FREE TO X and ADD FREE TO X.
    for verb in ["MOVE", "ADD"] {
        let file = format!("{}free.cbl", verb.to_lowercase());
        f.write(&file, &program("01 X PIC X(4).", &format!("{verb} FREE TO X.")));
        for command in ["run", "check", "lint", "java"] {
            let (code, out, err) = mf9_call(&f, command, &[file.as_str()]);
            let told = format!("{out}{err}");
            assert_eq!(code, Some(1), "{verb} {command}: {told}");
            assert!(told.contains(&free_hint(verb)), "{verb} {command}: {told}");
        }
        let (_, _, err) = mf9_call(&f, "run", &[file.as_str()]);
        assert_eq!(err.matches(&free_hint(verb)).count(), 1, "{verb}: {err}");
        assert!(err.contains(&format!("not supported: {verb}")), "{verb}: {err}");
    }
    // With 01 FREE declared, the warning of RAD-095 appears too.
    f.write("free_decl.cbl", &program("01 FREE PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE FREE TO X."));
    let (code, _, err) = mf9_call(&f, "run", &["free_decl.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains(&free_hint("MOVE")) && err.matches(&warning("FREE")).count() == 1, "{err}");
    // RAD-117: the boundaries.
    f.write("freep1.cbl", &program("01 X PIC X.", "FREE P1."));
    for command in ["run", "check", "lint", "compile", "java"] {
        let more: &[&str] = if command == "compile" { &["-o", "freep1", "freep1.cbl"] } else { &["freep1.cbl"] };
        let (code, out, err) = mf9_call(&f, command, more);
        let told = format!("{out}{err}");
        assert_eq!(code, Some(1), "FREE P1 {command}: {told}");
        assert!(told.contains("P1 is not defined") && !told.contains("reserved word"), "FREE P1 {command}: {told}");
        if command == "lint" {
            assert!(told.contains("DAT010"), "FREE P1 lint: {told}");
        }
    }
    f.write("movealloc.cbl", &program("01 X PIC X(4).", "MOVE ALLOCATE TO X."));
    for command in ["run", "compile", "java"] {
        let more: &[&str] = if command == "compile" { &["-o", "movealloc", "movealloc.cbl"] } else { &["movealloc.cbl"] };
        let (code, _, err) = mf9_call(&f, command, more);
        assert_eq!(code, Some(1), "MOVE ALLOCATE {command}: {err}");
        assert!(err.contains("not understood: TO X") && err.contains("not supported: MOVE") && err.contains("not supported: ALLOCATE"), "MOVE ALLOCATE {command}: {err}");
    }
    for command in ["check", "lint"] {
        let (code, _, err) = mf9_call(&f, command, &["movealloc.cbl"]);
        assert_eq!(code, Some(0), "MOVE ALLOCATE {command}: {err}");
        assert_eq!(err, "", "MOVE ALLOCATE {command}: {err}");
    }
    f.write("dispfree.cbl", &program("01 X PIC X(4).", "DISPLAY FREE."));
    for command in ["run", "compile", "java"] {
        let more: &[&str] = if command == "compile" { &["-o", "dispfree", "dispfree.cbl"] } else { &["dispfree.cbl"] };
        let (code, _, err) = mf9_call(&f, command, more);
        assert_eq!(code, Some(1), "DISPLAY FREE {command}: {err}");
        assert!(err.contains("not supported: DISPLAY") && err.contains("not supported: FREE"), "DISPLAY FREE {command}: {err}");
    }
    let (code, out, err) = mf9_call(&f, "check", &["dispfree.cbl"]);
    assert_eq!((code, format!("{out}{err}").as_str()), (Some(0), ""), "DISPLAY FREE check");
    let (code, out, err) = mf9_call(&f, "lint", &["dispfree.cbl"]);
    let told = format!("{out}{err}");
    assert_eq!(code, Some(0), "DISPLAY FREE lint: {told}");
    assert!(!told.contains("reserved word"), "{told}");
    f.write("freetox.cbl", &program("01 X PIC X.", "FREE TO X."));
    for command in ["run", "check", "lint", "compile", "java"] {
        let more: &[&str] = if command == "compile" { &["-o", "freetox", "freetox.cbl"] } else { &["freetox.cbl"] };
        let (code, out, err) = mf9_call(&f, command, more);
        let told = format!("{out}{err}");
        assert_eq!(code, Some(1), "FREE TO X {command}: {told}");
        assert!(told.contains("TO is not defined") && !told.contains("reserved word"), "FREE TO X {command}: {told}");
        if command == "lint" {
            assert!(told.contains("DAT001"), "FREE TO X lint: {told}");
        }
    }
    f.write("perfjson.cbl", &program("", "PERFORM JSON."));
    for command in ["check", "lint", "run", "compile", "java"] {
        let more: &[&str] = if command == "compile" { &["-o", "perfjson", "perfjson.cbl"] } else { &["perfjson.cbl"] };
        let (code, out, err) = mf9_call(&f, command, more);
        let told = format!("{out}{err}");
        assert_eq!(code, Some(1), "PERFORM JSON {command}: {told}");
        assert!(told.contains("there is no section or paragraph JSON") && !told.contains("reserved word"), "PERFORM JSON {command}: {told}");
        if matches!(command, "run" | "compile" | "java") {
            assert!(told.contains("JSON is not defined"), "PERFORM JSON {command}: {told}");
        }
    }
    // RAD-106: FUJITSU has no rule for run, and no Micro Focus 9.0 warning in check and lint.
    f.write("fuj.cbl", &program("01 JSON PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE JSON TO X.\nDISPLAY X."));
    for command in ["check", "lint"] {
        let (code, _, err) = f.run(&[command, "--dialect", "FUJITSU", "fuj.cbl"]);
        assert_eq!(code, Some(0), "FUJITSU {command}: {err}");
        assert!(!err.contains("Micro Focus Visual COBOL and Enterprise Developer 9.0"), "FUJITSU {command}: {err}");
    }
    let (code, out, err) = f.run(&["run", "--dialect", "FUJITSU", "fuj.cbl"]);
    assert_eq!((code, out.as_str()), (Some(1), ""), "{err}");
    assert!(err.contains("it is not known how FUJITSU executes programs: there are no rules for run.division-by-zero, run.remainder and 35 others"), "{err}");
    assert!(!err.contains("Micro Focus Visual COBOL and Enterprise Developer 9.0"), "{err}");
    // RAD-106: 2.3 Update 2, LEVEL-18, IBM:6.4, GC and ISO:1985 run it with no warning.
    for version in ["MF:VC-2.3-U2", "MF:LEVEL-18", "IBM:6.4", "GC", "ISO:1985"] {
        let (code, out, err) = f.run(&["run", "--dialect", version, "fuj.cbl"]);
        assert_eq!((code, out.as_str()), (Some(0), "ABCD\n"), "{version}: {err}");
        assert!(!err.contains("reserved word"), "{version}: {err}");
    }
}

/// The remedies in the messages, tried exactly as written: declaration with `REMOVE"JSON"` or `MFLEVEL"18"`,
/// declaration of FREE with `REMOVE"FREE"`, and that `MFLEVEL"18"` does not stop the 9.0 grammar from reading
/// `MOVE FREE TO X` and `MOVE ALLOCATE TO X` as the statement (RAD-147 to RAD-149).
#[test]
fn remedies_tried_as_written_rad_147_to_149() {
    let f = Folder::new("remedies");
    let program = |options: &str, data: &str, procedure: &str| {
        let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
        set + &unit(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN."))
    };
    // RAD-147: DISPLAY JSON with 01 JSON and REMOVE"JSON" or MFLEVEL"18" runs ABCD, and check, lint and strict are clean.
    for options in ["REMOVE\"JSON\"", "MFLEVEL\"18\""] {
        f.write("PROG.cbl", &program(options, "01 JSON PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "DISPLAY JSON."));
        let (code, out, err) = mf9_call(&f, "run", &["PROG.cbl"]);
        assert_eq!((code, out.as_str()), (Some(0), "ABCD\n"), "{options}: {err}");
        assert!(!err.contains("reserved word") && !err.contains("is not defined"), "{options}: {err}");
        for command in ["check", "lint"] {
            let (code, _, err) = mf9_call(&f, command, &["--strict", "PROG.cbl"]);
            assert_eq!((code, err.as_str()), (Some(0), ""), "{options} {command}");
        }
    }
    // Without the declaration either directive leaves the plain JSON is not defined, exit 1.
    for options in ["REMOVE\"JSON\"", "MFLEVEL\"18\""] {
        f.write("PROG.cbl", &program(options, "01 X PIC X(4).", "DISPLAY JSON."));
        let (code, _, err) = mf9_call(&f, "run", &["PROG.cbl"]);
        assert_eq!(code, Some(1), "{options}: {err}");
        assert!(err.contains("JSON is not defined") && !err.contains("reserved word"), "{options}: {err}");
    }
    // The qualified form with 05 JSON in G and REMOVE"JSON".
    f.write("QUAL.cbl", &program("REMOVE\"JSON\"", "01 G.\n05 JSON PIC X(4) VALUE \"ABCD\".", "DISPLAY JSON OF G."));
    let (code, out, err) = mf9_call(&f, "run", &["QUAL.cbl"]);
    assert_eq!((code, out.as_str()), (Some(0), "ABCD\n"), "{err}");
    let (code, _, err) = mf9_call(&f, "check", &["--strict", "QUAL.cbl"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "qualified strict");
    // RAD-148: MOVE FREE TO X and ADD FREE TO X with 01 FREE and REMOVE"FREE"; the failures without it.
    f.write("MOVE.cbl", &program("REMOVE\"FREE\"", "01 FREE PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE FREE TO X.\nDISPLAY X."));
    let (code, out, err) = mf9_call(&f, "run", &["MOVE.cbl"]);
    assert_eq!((code, out.as_str()), (Some(0), "ABCD\n"), "{err}");
    let (code, _, err) = mf9_call(&f, "check", &["--strict", "MOVE.cbl"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "MOVE FREE strict");
    f.write("ADD.cbl", &program("REMOVE\"FREE\"", "01 FREE PIC 9(2) VALUE 3.\n01 X PIC 9(2) VALUE 0.", "ADD FREE TO X.\nDISPLAY X."));
    let (code, out, err) = mf9_call(&f, "run", &["ADD.cbl"]);
    assert_eq!((code, out.as_str()), (Some(0), "03\n"), "{err}");
    let (code, _, err) = mf9_call(&f, "check", &["--strict", "ADD.cbl"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "ADD FREE strict");
    // REMOVE"FREE" without the declaration still splits the statement, without the hint (FREE is no reserved word).
    f.write("SPLIT.cbl", &program("REMOVE\"FREE\"", "01 X PIC X(4).", "MOVE FREE TO X."));
    let (code, _, err) = mf9_call(&f, "run", &["SPLIT.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("TO is not defined") && err.contains("not supported: MOVE") && !err.contains("reserved word"), "{err}");
    // MFLEVEL"18" with 01 FREE still splits, and --strict says that FREE is no reserved word with MF"18".
    f.write("LEV.cbl", &program("MFLEVEL\"18\"", "01 FREE PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE FREE TO X."));
    let (code, _, err) = mf9_call(&f, "run", &["LEV.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("TO is not defined") && err.contains("not supported: MOVE") && !err.contains("reserved word"), "{err}");
    let (code, _, err) = mf9_call(&f, "check", &["--strict", "LEV.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("FREE is no reserved word of Micro Focus with MF\"18\", so it cannot be used as one."), "{err}");
    // RAD-149: the warning of FREE and ALLOCATE with REMOVE (works) and MFLEVEL"18" (takes the declaration warning away only).
    for word in ["FREE", "ALLOCATE"] {
        for options in [format!("REMOVE\"{word}\""), "MFLEVEL\"18\"".to_string()] {
            f.write("DECL.cbl", &program(&options, &format!("01 {word} PIC X(4) VALUE \"WXYZ\".\n01 X PIC X(4) VALUE \"WXYZ\"."), "DISPLAY X."));
            let (code, out, err) = mf9_call(&f, "run", &["DECL.cbl"]);
            assert_eq!((code, out.as_str()), (Some(0), "WXYZ\n"), "{word} {options}: {err}");
            assert!(!err.contains("is a reserved word"), "{word} {options}: {err}");
            let (code, _, err) = mf9_call(&f, "check", &["--strict", "DECL.cbl"]);
            assert_eq!((code, err.as_str()), (Some(0), ""), "{word} {options} strict");
        }
    }
    // MFLEVEL"18" does not stop the split of MOVE ALLOCATE TO X; REMOVE"ALLOCATE" with 01 ALLOCATE makes it copy ABCD.
    f.write("ALLOCLEV.cbl", &program("MFLEVEL\"18\"", "01 ALLOCATE PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE ALLOCATE TO X."));
    let (code, _, err) = mf9_call(&f, "run", &["ALLOCLEV.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("not understood: TO X") && err.contains("not supported: MOVE") && !err.contains("reserved word"), "{err}");
    let (code, _, err) = mf9_call(&f, "check", &["--strict", "ALLOCLEV.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("ALLOCATE is no reserved word of Micro Focus with MF\"18\", so it cannot be used as one."), "{err}");
    f.write("ALLOCREM.cbl", &program("REMOVE\"ALLOCATE\"", "01 ALLOCATE PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE ALLOCATE TO X.\nDISPLAY X."));
    let (code, out, err) = mf9_call(&f, "run", &["ALLOCREM.cbl"]);
    assert_eq!((code, out.as_str()), (Some(0), "ABCD\n"), "{err}");
    let (code, _, err) = mf9_call(&f, "check", &["--strict", "ALLOCREM.cbl"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "MOVE ALLOCATE strict");
}

/// `::` on pointers at 9.0 (below 10.0): run, check, lint and Java exit 1 with the message of text 5, and check
/// --json gives `check.dereference.level`; at 10.0 it runs; the AT form and the pointer with subscripts give the
/// same text at 9.0 (RAD-132 to RAD-135).
#[test]
fn pointer_dereferencing_message_rad_132_to_135() {
    let f = Folder::new("pointer");
    let program = |data: &str, procedure: &str| unit(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. PTR.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN."));
    let p1 = program(
        "01 T1 TYPEDEF.\n05 C1 PIC X(8).\n01 P1 POINTER T1.\n01 G1 T1.",
        "SET P1 TO ADDRESS OF G1\nMOVE \"AB\" TO P1::C1\nDISPLAY P1::C1.",
    );
    f.write("PTR.cbl", &p1);
    let expected = format!("P1::C1: {POINTER}");
    for command in ["run", "check", "lint", "java"] {
        let (code, out, err) = mf9_call(&f, command, &["PTR.cbl"]);
        let told = format!("{out}{err}");
        assert_eq!(code, Some(1), "{command}: {told}");
        assert!(told.contains(&expected), "{command}: {told}");
    }
    let (code, out, err) = mf9_call(&f, "check", &["--json", "PTR.cbl"]);
    assert_eq!(code, Some(1), "{err}");
    let document: Value = serde_json::from_str(&out).unwrap();
    let found: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.dereference.level").collect();
    assert_eq!(found.len(), 2, "{document}");
    assert!(found.iter().all(|d| d["severity"] == "error" && d["text"].as_str().unwrap().ends_with(&expected)), "{document}");
    // At 10.0 it runs and prints AB.
    let (code, out, err) = f.run(&["run", "--dialect", "MF:VC-10.0", "--rules", "MF", "PTR.cbl"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out.trim(), "AB", "{err}");
    // The AT form and the pointer with subscripts at 9.0.
    f.write(
        "AT.cbl",
        &program(
            "01 T1 TYPEDEF.\n05 ARRAY1 PIC X(5) OCCURS 3.\n01 P1 POINTER T1.\n01 G1 T1.",
            "SET P1 TO ADDRESS OF G1\nDISPLAY ARRAY1(2) AT P1.",
        ),
    );
    let (code, out, err) = mf9_call(&f, "check", &["AT.cbl"]);
    let told = format!("{out}{err}");
    assert_eq!(code, Some(1), "{told}");
    assert!(told.contains(&format!("ARRAY1(2): {POINTER}")), "{told}");
    f.write(
        "SUB.cbl",
        &program(
            "01 T1 TYPEDEF.\n05 ARRAY1 PIC X(5) OCCURS 3.\n01 P1 POINTER T1.\n01 G1 T1.",
            "SET P1 TO ADDRESS OF G1\nMOVE \"abcd\" TO P1::ARRAY1(2)(2:4)\nDISPLAY P1::ARRAY1(2)(2:1).",
        ),
    );
    let (code, out, err) = mf9_call(&f, "check", &["SUB.cbl"]);
    let told = format!("{out}{err}");
    assert_eq!(code, Some(1), "{told}");
    assert!(told.contains(&format!("P1::ARRAY1(2)(2:4): {POINTER}")) && told.contains(&format!("P1::ARRAY1(2)(2:1): {POINTER}")), "{told}");
}

/// Each of the eight words as a data name runs and warns at 9.0 without `--strict` in run, check, lint, the Java
/// translation and compile (with its output: ABCD, and WXYZ for FREE and ALLOCATE), and with `--strict` stops; the
/// group, table item and REDEFINES item named JSON print AB; `01 ACCESS` is no warning without `--strict` and the old
/// text with it (RAD-089 to RAD-096, RAD-105, RAD-107, RAD-122, RAD-140).
#[test]
fn all_eight_words_items_and_access_data_rad_089_to_096_122_140() {
    let f = Folder::new("all-words");
    for word in ["JSON", "END-JSON", "DECLARE", "POINTER-32", "JSON-CODE", "JSON-STATUS", "FREE", "ALLOCATE"] {
        let file = format!("{word}.cbl");
        let (data, procedure, shown) = if word == "FREE" || word == "ALLOCATE" {
            (format!("01 {word} PIC X(4) VALUE \"WXYZ\".\n01 X PIC X(4) VALUE \"WXYZ\"."), "DISPLAY X.", "WXYZ")
        } else {
            (format!("01 {word} PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4)."), &format!("MOVE {word} TO X.\nDISPLAY X.")[..], "ABCD")
        };
        let source = unit(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN."));
        f.write(&file, &source);
        let w = warning(word);
        for command in ["run", "java"] {
            let (code, out, err) = mf9_call(&f, command, &[file.as_str()]);
            assert_eq!(code, Some(0), "{word} {command}: {err}");
            assert_eq!(err.matches(&w).count(), 1, "{word} {command}: {err}");
            if command == "run" {
                assert_eq!(out.trim(), shown, "{word}: {err}");
            }
        }
        let (code, _, err) = mf9_call(&f, "compile", &["--emit-llvm", "-o", word, file.as_str()]);
        assert_eq!(code, Some(0), "{word} compile: {err}");
        assert_eq!(err.matches(&w).count(), 1, "{word} compile: {err}");
        for command in ["check", "lint"] {
            let (code, _, err) = mf9_call(&f, command, &[file.as_str()]);
            assert_eq!(code, Some(0), "{word} {command}: {err}");
            assert_eq!(err.matches(&w).count(), 1, "{word} {command}: {err}");
            let (code, _, err) = mf9_call(&f, command, &["--strict", file.as_str()]);
            assert_eq!(code, Some(1), "{word} {command} strict: {err}");
            assert!(err.contains(&strict_text(word)), "{word} {command} strict: {err}");
        }
    }
    // RAD-107: $SET REMOVE"JSON" or $SET MFLEVEL"18" take the warning away, and --strict is clean.
    for options in ["REMOVE\"JSON\"", "MFLEVEL\"18\""] {
        let source = format!("      $SET {options}\n{}", unit("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 JSON PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).\nPROCEDURE DIVISION.\nMOVE JSON TO X.\nDISPLAY X.\nSTOP RUN."));
        f.write("RF.cbl", &source);
        let (code, out, err) = mf9_call(&f, "run", &["RF.cbl"]);
        assert_eq!((code, out.trim()), (Some(0), "ABCD"), "{options}: {err}");
        assert!(!err.contains("is used as a name"), "{options}: {err}");
        let (code, _, err) = mf9_call(&f, "check", &["--strict", "RF.cbl"]);
        assert_eq!((code, err.as_str()), (Some(0), ""), "{options} strict");
    }
    // RAD-122: a group, a table item and a REDEFINES item named JSON print AB; one in LINKAGE warns in check and lint.
    for (name, data, action) in [
        ("GROUP", "01 JSON.\n05 A PIC XX VALUE \"AB\".\n01 X PIC XX.", "MOVE JSON TO X."),
        ("TABLE", "01 T.\n05 JSON PIC XX VALUE \"AB\" OCCURS 2.\n01 X PIC XX.", "MOVE JSON(1) TO X."),
        ("REDEF", "01 X PIC XX.\n01 A PIC XX VALUE \"AB\".\n01 JSON REDEFINES A PIC XX.", "MOVE JSON TO X."),
    ] {
        let file = format!("{name}.cbl");
        let source = unit(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{action}\nDISPLAY X.\nSTOP RUN."));
        f.write(&file, &source);
        let (code, out, err) = mf9_call(&f, "run", &[file.as_str()]);
        assert_eq!((code, out.trim()), (Some(0), "AB"), "{name}: {err}");
        assert_eq!(err.matches(&warning("JSON")).count(), 1, "{name}: {err}");
        for command in ["check", "lint"] {
            let (code, _, err) = mf9_call(&f, command, &[file.as_str()]);
            assert_eq!(code, Some(0), "{name} {command}: {err}");
            assert_eq!(err.matches(&warning("JSON")).count(), 1, "{name} {command}: {err}");
        }
        let (code, _, err) = mf9_call(&f, "check", &["--strict", file.as_str()]);
        assert_eq!(code, Some(1), "{name} strict: {err}");
        assert!(err.contains(&strict_text("JSON")), "{name} strict: {err}");
    }
    let linkage = unit("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nLINKAGE SECTION.\n01 JSON PIC X(4).\nPROCEDURE DIVISION USING JSON.\nGOBACK.");
    f.write("LINK.cbl", &linkage);
    for command in ["check", "lint"] {
        let (code, _, err) = mf9_call(&f, command, &["LINK.cbl"]);
        assert_eq!(code, Some(0), "LINK {command}: {err}");
        assert_eq!(err.matches(&warning("JSON")).count(), 1, "LINK {command}: {err}");
        let (code, _, err) = mf9_call(&f, command, &["--strict", "LINK.cbl"]);
        assert_eq!(code, Some(1), "LINK {command} strict: {err}");
        assert!(err.contains(&strict_text("JSON")), "LINK {command} strict: {err}");
    }
    // RAD-140: an ordinary data name ACCESS is no warning without strict, and the old text with it.
    f.write("ACCESS.cbl", &unit("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 ACCESS PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).\nPROCEDURE DIVISION.\nMOVE ACCESS TO X.\nDISPLAY X.\nSTOP RUN."));
    let (code, out, err) = mf9_call(&f, "run", &["ACCESS.cbl"]);
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "{err}");
    assert!(!err.contains("is a reserved word"), "{err}");
    for command in ["check", "lint"] {
        let (code, _, err) = mf9_call(&f, command, &["ACCESS.cbl"]);
        assert_eq!((code, err.as_str()), (Some(0), ""), "ACCESS {command}");
        let (code, _, err) = mf9_call(&f, command, &["--strict", "ACCESS.cbl"]);
        assert_eq!(code, Some(1), "ACCESS {command} strict: {err}");
        assert_eq!(err.matches(&strict_text("ACCESS")).count(), 1, "ACCESS {command} strict: {err}");
    }
}

/// RAD-107: `REMOVE"JSON"` from outside the source also takes the 9.0 warning away: `--directives 'REMOVE"JSON"'` on
/// the command line, and `[source] directives = ['REMOVE"JSON"']` of a project. run prints ABCD, exit 0, with no
/// reserved-word warning; check and lint exit 0; with `--strict` exit 0 and no warning (ppu1743704978514).
#[test]
fn directives_from_outside_the_source_take_the_warning_away_rad_107() {
    let f = Folder::new("outside-directives");
    let source = unit("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 JSON PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).\nPROCEDURE DIVISION.\nMOVE JSON TO X.\nDISPLAY X.\nSTOP RUN.");
    f.write("PROG.cbl", &source);
    // On the command line: `--directives 'REMOVE"JSON"'` (the quote is passed as written).
    let directive = ["--directives", "REMOVE\"JSON\"", "PROG.cbl"];
    let (code, out, err) = mf9_call(&f, "run", &directive);
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "--directives run: {err}");
    assert!(!err.contains("is used as a name"), "--directives run: {err}");
    let (code, out, err) = mf9_call(&f, "run", &["--strict", &directive[0], &directive[1], &directive[2]]);
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "--directives run strict: {err}");
    assert_eq!(err, "", "--directives run strict: {err}");
    for command in ["check", "lint"] {
        let (code, _, err) = mf9_call(&f, command, &directive);
        assert_eq!((code, err.as_str()), (Some(0), ""), "--directives {command}");
        let (code, _, err) = mf9_call(&f, command, &["--strict", "--directives", "REMOVE\"JSON\"", "PROG.cbl"]);
        assert_eq!((code, err.as_str()), (Some(0), ""), "--directives {command} strict");
    }
    // In a project: `[source] directives = ['REMOVE"JSON"']`.
    let toml = |strict: bool| format!("[project]\nsources = [\".\"]\n\n[source]\ndialect = \"MF:VC-9.0\"\nrules = [\"MF\"]\nstrict = {strict}\ndirectives = ['REMOVE\"JSON\"']\n");
    f.write("cobaltite.toml", &toml(false));
    let (code, out, err) = f.run(&["run", "--project", ".", "PROG.cbl"]);
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "project run: {err}");
    assert!(!err.contains("is used as a name"), "project run: {err}");
    for command in ["check", "lint"] {
        let (code, _, err) = f.run(&[command, "--project", ".", "PROG.cbl"]);
        assert_eq!((code, err.as_str()), (Some(0), ""), "project {command}");
    }
    f.write("cobaltite.toml", &toml(true));
    for command in ["check", "lint"] {
        let (code, _, err) = f.run(&[command, "--project", ".", "PROG.cbl"]);
        assert_eq!((code, err.as_str()), (Some(0), ""), "project strict {command}");
    }
    let (code, out, err) = f.run(&["run", "--project", ".", "PROG.cbl"]);
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "project strict run: {err}");
    assert_eq!(err, "", "project strict run: {err}");
}

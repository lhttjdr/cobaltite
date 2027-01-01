//! The examples of the user guide on strict mode (docs/using/strict.md; the same ones in the three languages): the program and
//! the commands are run as they are there, with the messages and the remedies. Micro Focus: the value of a level 78 before 5.0
//! (HRLHLHPDF40R).

use std::path::PathBuf;
use std::process::Command;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/strict.md"),
    include_str!("../../../docs/zh/using/strict.md"),
    include_str!("../../../docs/ja/using/strict.md"),
];

/// The examples between fences, which have to be the same in the three languages, in their order.
fn examples() -> Vec<String> {
    let of = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect() };
    let [english, chinese, japanese] = PAGES.map(of);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

/// Whether a line has this message of the guide, whose left out parts are "…".
fn has(errors: &str, message: &str) -> bool {
    let pieces: Vec<&str> = message.split('…').map(str::trim).filter(|p| !p.is_empty()).collect();
    errors.lines().any(|line| {
        let mut rest = line;
        pieces.iter().all(|piece| match rest.split_once(piece) {
            Some((_, after)) => {
                rest = after;
                true
            }
            None => false,
        })
    })
}

struct Folder(PathBuf);

impl Folder {
    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// Runs a command of the guide in this folder: its exit code, its output and its errors.
    fn command(&self, command: &str) -> (Option<i32>, String, String) {
        let mut words = command.split_whitespace();
        assert_eq!(words.next(), Some("cobaltite"), "{command}");
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(&self.0).output().unwrap();
        (out.status.code(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    }

    /// The command finds no problem, and nothing which came with a later version.
    #[track_caller]
    fn passes(&self, command: &str) {
        let (code, out, errors) = self.command(command);
        assert_eq!(code, Some(0), "{command}: {out}{errors}");
        assert!(!errors.contains("which came with"), "{command}: {errors}");
    }

    /// The command fails, with this message.
    #[track_caller]
    fn tells(&self, command: &str, message: &str) {
        let (code, out, errors) = self.command(command);
        assert_ne!(code, Some(0), "{command}: {out}{errors}");
        assert!(has(&errors, message), "{command}: {message}: {errors}");
    }

    /// The command has this message and goes on.
    #[track_caller]
    fn warns(&self, command: &str, message: &str) {
        let (code, out, errors) = self.command(command);
        assert_eq!(code, Some(0), "{command}: {out}{errors}");
        assert!(has(&errors, message), "{command}: {message}: {errors}");
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A folder of its own with the program of the guide, and the examples.
fn with_program(name: &str) -> (Folder, [String; 26]) {
    let all: [String; 26] = examples().try_into().unwrap_or_else(|all| panic!("{all:?}"));
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-strict-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let f = Folder(dir);
    f.write("SIZES.cbl", &all[0]);
    (f, all)
}

/// The commands which execute or translate, with --strict; compile writes SIZES.ll, for which it needs no clang.
const EXECUTING: [&str; 3] = [
    "cobaltite run --strict --dialect MF:VC-2.3 SIZES.cbl",
    "cobaltite java --strict --dialect MF:VC-2.3 SIZES.cbl",
    "cobaltite compile --emit-llvm -o SIZES --strict --dialect MF:VC-2.3 SIZES.cbl",
];

/// --strict: the program is reported at 2.3 by check and lint, and not executed or translated by run, java and compile. Without
/// strict mode and without a version nothing is reported.
#[test]
fn level_78_of_a_later_version_hrlhlhpdf40r() {
    let (f, [_, check, messages, ..]) = with_program("option");
    let check = check.trim();
    assert_eq!(messages.lines().count(), 2);
    for message in messages.lines() {
        f.tells(check, message);
        f.tells(&check.replace("check", "lint"), message);
        for command in EXECUTING {
            f.tells(command, message);
        }
    }
    for command in EXECUTING {
        assert_eq!(f.command(command).1, "", "{command}");
    }
    assert!(!f.0.join("SIZES.ll").exists());

    f.passes(&check.replace("--strict ", ""));
    f.passes(&check.replace("MF:VC-2.3", "MF"));
    for command in EXECUTING {
        f.passes(&command.replace("--strict ", ""));
        f.passes(&command.replace("MF:VC-2.3", "MF"));
    }
    assert!(f.0.join("SIZES.ll").exists());
    let (_, out, errors) = f.command(&EXECUTING[0].replace("--strict ", ""));
    assert_eq!(out.trim(), "20 4", "{errors}");
}

/// The guide names CBL_AND and the like for programs before the bitwise operators (HRLHLPDF603S002), and each of the four runs:
/// 6 and 3 have the bits 2, 7 and 5, and the inverse of 3 is 65532 in two bytes (HRCLRHCALL0E).
#[test]
fn the_routines_for_bits_run_hrlhlpdf603s002() {
    let (f, _) = with_program("routines");
    for page in PAGES {
        let row = page.lines().find(|l| l.contains("`B-EXOR`")).unwrap();
        assert!(["CBL_AND", "CBL_OR", "CBL_XOR", "CBL_NOT"].iter().all(|r| row.contains(&format!("`{r}`"))) && row.contains("(library-routines.md)"), "{row}");
    }
    for (routine, operands, shows) in [("CBL_AND", "A B", "00002"), ("CBL_OR", "A B", "00007"), ("CBL_XOR", "A B", "00005"), ("CBL_NOT", "B", "65532")] {
        f.write("BITS.cbl", &format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. BITS.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC XX COMP-5 VALUE 6.\n       01 B PIC XX COMP-5 VALUE 3.\n       PROCEDURE DIVISION.\n           CALL \"{routine}\" USING {operands} BY VALUE 2\n           DISPLAY B\n           GOBACK.\n"
        ));
        let (_, out, errors) = f.command("cobaltite run --dialect MF BITS.cbl");
        assert_eq!(out.trim(), shows, "{routine}: {errors}");
    }
}

/// strict = true in a project: check and lint fail at 2.3, run, java and compile give the messages as warnings and go on. The
/// cobaltite.toml and the commands of the guide for 5.0 pass, and run executes. --strict is not taken with --project.
#[test]
fn strict_in_a_project() {
    let (f, [_, _, messages, project, newer, ..]) = with_program("project");
    f.write("cobaltite.toml", &project);
    assert_eq!(newer.lines().count(), 4);
    for command in newer.lines() {
        f.passes(command);
        if command.starts_with("cobaltite run ") {
            let (_, out, errors) = f.command(command);
            assert_eq!(out.trim(), "20 4", "{command}: {errors}");
        }
    }

    f.write("cobaltite.toml", &project.replace("MF:VC-5.0", "MF:VC-2.3"));
    for message in messages.lines() {
        f.tells("cobaltite check --project . SIZES.cbl", message);
        f.tells("cobaltite lint --project . SIZES.cbl", message);
        for command in ["run", "java", "compile --emit-llvm -o SIZES"] {
            f.warns(&format!("cobaltite {command} --project . SIZES.cbl"), message);
        }
    }
    let (_, out, errors) = f.command("cobaltite run --project . SIZES.cbl");
    assert_eq!(out.trim(), "20 4", "{errors}");
    assert!(f.0.join("SIZES.ll").exists());
    let (code, out, _) = f.command("cobaltite run --strict --project . SIZES.cbl");
    assert!(code != Some(0) && out.is_empty(), "{code:?} {out}");

    f.write("cobaltite.toml", &project.replace("MF:VC-5.0", "MF:VC-2.3").replace("strict = true", "strict = false"));
    f.passes("cobaltite check --project . SIZES.cbl");
}

/// A version whose storage rules are not known: run, java and compile stop with the message of the guide without rules, check
/// warns. Not at the versions which the guide names. Rules change nothing of what strict mode reports.
#[test]
fn versions_whose_storage_rules_are_not_known() {
    let (f, [_, check, messages, project, _, _, unknown, ..]) = with_program("storage");
    let unknown = unknown.trim();
    for command in EXECUTING {
        let without = command.replace("--strict ", "");
        f.tells(&without.replace("MF:VC-2.3", "MF:VC-5.0"), unknown);
        f.tells(&command.replace("MF:VC-2.3", "MF:VC-5.0"), unknown);
        for version in ["MF:VC-3.0", "MF:VC-7.0"] {
            let (code, out, errors) = f.command(&without.replace("MF:VC-2.3", version));
            assert!(code != Some(0) && out.is_empty() && errors.contains(" are not known: give them with --rules"), "{version}: {command}: {out}{errors}");
            f.passes(&without.replace("MF:VC-2.3", &format!("{version} --rules MF")));
        }
        for version in ["MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-8.0", "MF:VC-9.0", "MF:VC-10.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
            f.passes(&without.replace("MF:VC-2.3", version));
            f.passes(&without.replace("MF:VC-2.3", &format!("{version} --rules MF")));
        }
        f.passes(&without.replace("MF:VC-2.3", "MF:VC-5.0 --rules MF"));
        f.passes(&without.replace("MF:VC-2.3", "MF:VC-4.0 --rules MF"));
    }
    // From 8.0 on the rules change nothing, so they can stay.
    for version in ["MF:VC-8.0", "MF:VC-9.0", "MF:VC-10.0"] {
        for rules in ["", " --rules MF"] {
            let (code, out, errors) = f.command(&format!("cobaltite run --dialect {version}{rules} SIZES.cbl"));
            assert_eq!((code, out.trim()), (Some(0), "20 4"), "{version}{rules}: {errors}");
        }
    }
    f.warns("cobaltite check --dialect MF:VC-5.0 SIZES.cbl", unknown);
    f.write("cobaltite.toml", &project.replace("rules = [\"MF\"]\n", ""));
    f.tells("cobaltite run --project . SIZES.cbl", unknown);
    for message in messages.lines() {
        f.tells(&check.trim().replace("MF:VC-2.3", "MF:VC-2.3 --rules MF"), message);
    }
}

/// The lines which the guide gives have the same values, and pass at every version.
#[test]
fn level_78_lines_for_every_version_hrlhlhpdf40r() {
    let (f, [program, check, _, _, _, lines, ..]) = with_program("lines");
    let old = "       78 MAX-LEN VALUE (2 + 3) * 4.\n       78 CODE-LEN VALUE SIZE OF CODE-NO.\n";
    assert_eq!(program.matches(old).count(), 1);
    f.write("SIZES.cbl", &program.replace(old, &lines));
    for version in ["MF:OC-4.1", "MF:LEVEL-12", "MF:VC-2.3", "MF:VC-4.0", "MF:VC-5.0", "MF"] {
        f.passes(&check.trim().replace("MF:VC-2.3", version));
        let run = format!("cobaltite run --strict --dialect {version} --rules MF SIZES.cbl");
        let (code, out, errors) = f.command(&run);
        assert_eq!((code, out.trim()), (Some(0), "20 4"), "{run}: {errors}");
    }
}

/// The section "Names which Micro Focus 9.0 reserves" of strict.md: the programs and the commands run as they are
/// written there, in the three languages, with their messages and their output (ppu1743704978514; RAD-089, RAD-105,
/// RAD-107, RAD-109, RAD-114, RAD-116, RAD-118, RAD-138, RAD-146).
#[test]
fn names_which_micro_focus_9_0_reserves_ppu1743704978514() {
    let (f, all) = with_program("names");
    let run = |block: usize, file: &str| {
        f.write(file, &all[block]);
        f.command(all[block + 1].trim())
    };
    // The warning of NAMES and its output.
    let (code, out, err) = run(7, "NAMES.cbl");
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "{err}");
    assert!(has(&err, all[9].trim()), "{err}");
    assert_eq!(err.matches(all[9].trim()).count(), 1, "{err}");
    // With $SET REMOVE"JSON": ABCD, no warning.
    let (code, out, err) = run(10, "NAMES.cbl");
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "{err}");
    assert!(!err.contains("is used as a name") && !err.contains("is a reserved word"), "{err}");
    // The warning of FREE names REMOVE only.
    assert_eq!(all[12].trim(), "FREE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE\"FREE\" at the start of the source (ppu1743704978514).");
    // ALLOCATE: the warning with REMOVE only, and the output WXYZ.
    let (code, out, err) = run(13, "ALLOC.cbl");
    assert_eq!((code, out.trim()), (Some(0), "WXYZ"), "{err}");
    assert!(has(&err, all[15].trim()), "{err}");
    // DISPLAY JSON undefined: the message with the word as the reason.
    let (code, _, err) = run(16, "UNDEF.cbl");
    assert_eq!(code, Some(1), "{err}");
    assert!(has(&err, all[18].trim()), "{err}");
    // DISPLAY JSON with 01 JSON and $SET REMOVE"JSON": ABCD.
    let (code, out, err) = run(19, "DECL.cbl");
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "{err}");
    assert!(!err.contains("is used as a name") && !err.contains("is not defined"), "{err}");
    // MOVE FREE TO X: the message names FREE and MOVE; with 01 FREE and REMOVE"FREE" it prints ABCD.
    let (code, _, err) = run(21, "FRX.cbl");
    assert_eq!(code, Some(1), "{err}");
    assert!(has(&err, all[23].trim()), "{err}");
    let (code, out, err) = run(24, "FR.cbl");
    assert_eq!((code, out.trim()), (Some(0), "ABCD"), "{err}");
    assert!(!err.contains("is used as a name") && !err.contains("is not defined"), "{err}");
}

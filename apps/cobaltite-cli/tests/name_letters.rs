//! [MF] The letters of a program name with CASE (HRCDRHCDIR1R), and the point UCA082 only for a capital letter in `SET ... TO ENTRY` or
//! `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"`, where the other cases of `call_cases.txt` cannot show it: its levels, the
//! description of the input, and what `check` tells (design/mf-names-of-programs.md, CALLS-1301, 1308 to 1310, 1332, 1333, 1352, 1403, 1404).
//! Each is `run` and the compiled program; Java refuses an accepted level only where such a statement exists.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod native;

struct Folder(PathBuf);

impl Folder {
    /// With these programs of the design (`design/probes/names-of-programs`).
    fn with(name: &str, programs: &[&str]) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("name-letters-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/probes/names-of-programs");
        for p in programs {
            std::fs::copy(from.join(p), dir.join(p)).unwrap();
        }
        Folder(dir)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn cobaltite(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&self.0).env_remove("COBDIR").env_remove("COBOPT").output().unwrap()
    }

    /// `run`, and the compiled program with the same options, which has to do the same: whether it ended well, what it shows and tells.
    fn both(&self, options: &[&str], program: &str) -> (bool, String, String) {
        let text = |o: &Output| (o.status.success(), String::from_utf8_lossy(&o.stdout).replace('\r', ""), String::from_utf8_lossy(&o.stderr).to_string());
        let given: Vec<&str> = options.iter().flat_map(|o| o.splitn(2, if o.starts_with("--input=") { "=" } else { "\n" })).collect();
        let run = text(&self.cobaltite(&[&["run", "--dialect", "MF"], &given[..], &[program]].concat()));
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(native) => {
                let (described, others): (Vec<&str>, Vec<&str>) = options.iter().partition(|o| o.starts_with("--input="));
                let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--dialect", "MF"]).args(others).args(native).args(["-o", "program", program]).current_dir(&self.0).output().unwrap();
                assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
                let mut program = Command::new(self.0.join("program"));
                if let Some(d) = described.first() {
                    program.env("COBALTITE_INPUT", d.trim_start_matches("--input="));
                }
                let compiled = text(&program.current_dir(&self.0).output().unwrap());
                assert_eq!((run.0, &run.1), (compiled.0, &compiled.1), "{}\n{}", run.2, compiled.2);
                for point in ["UCA082", "UCA019"] {
                    assert_eq!(run.2.matches(point).count() > 0, compiled.2.matches(point).count() > 0, "{}\n{}", run.2, compiled.2);
                }
            }
        }
        run
    }

    /// The program M translated to Java, with this description of the input: whether it ended well, what it shows and tells.
    fn java(&self, program: &str, described: &str) -> (bool, String, String) {
        let made = self.cobaltite(&["java", "--dialect", "MF", "-o", "java", program]);
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let folder = self.0.join("java");
        let files: Vec<String> = std::fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
        let built = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn"]).args(files).current_dir(&folder).output().expect("javac has to be on the PATH");
        assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
        let o = Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", "java", "M"]).env("COBALTITE_INPUT", described).current_dir(&self.0).output().unwrap();
        (o.status.success(), String::from_utf8_lossy(&o.stdout).replace('\r', ""), String::from_utf8_lossy(&o.stderr).to_string())
    }

    fn java_refuses(&self, program: &str) {
        let o = self.cobaltite(&["java", "--dialect", "MF", "--unspecified", "UCA082=unguaranteed", "-o", "out", program]);
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(!o.status.success() && errors.contains("UCA082 is accepted, which Java does not follow"), "{errors}");
        assert!(!self.0.join("out").exists() || std::fs::read_dir(self.0.join("out")).unwrap().next().is_none());
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const ACCEPTED: &[&str] = &["--unspecified", "UCA082=unguaranteed"];

/// CALLS-1308, 1309: the name in a SET ... TO ENTRY with NOCASE and FOLD-CALL-NAME"LOWER" is the point UCA082: accepted, the name is as it is
/// written, with one warning for the run, and the missing address ends the run at CALL P (HRLHLHPDFC03). Java refuses the accepted level.
#[test]
fn accepted_names_are_as_they_are_written_hrcdrhcdir1r() {
    let f = Folder::with("accepted", &["fold-lower-set-capitals.cbl", "fold-lower-set-phrase.cbl"]);
    for program in ["fold-lower-set-capitals.cbl", "fold-lower-set-phrase.cbl"] {
        let (ended, out, errors) = f.both(ACCEPTED, program);
        assert!(!ended && out.is_empty(), "{program}: {out} {errors}");
        assert_eq!(errors.lines().filter(|l| l.contains("UCA082")).count(), 1, "{program}: {errors}");
        assert!(errors.contains("there was no program \"SUB\" when SET gave it the address"), "{program}: {errors}");
        if program == "fold-lower-set-capitals.cbl" {
            f.java_refuses(program);
        }
    }
    // With CASE no level of UCA082 changes a CALL, CANCEL, SET or ADDRESS, warns or stops Java.
    let f = Folder::with("case-levels", &["second.cbl", "plain-then-other.cbl", "set.cbl"]);
    for (program, out) in [("second.cbl", "sub N=1\nsub N=2\nnone\n"), ("plain-then-other.cbl", "sub N=1\nnone\n"), ("set.cbl", "sub N=1\n")] {
        for options in [&[][..], ACCEPTED, &["--unspecified", "UCA082=measured"]] {
            let (ended, shown, errors) = f.both(options, program);
            assert_eq!((ended, shown.as_str()), (true, out), "{program} {options:?}: {errors}");
            assert!(!errors.contains("UCA082"), "{program} {options:?}: {errors}");
        }
        let made = f.cobaltite(&["java", "--dialect", "MF", "--unspecified", "UCA082=unguaranteed", "-o", "java", program]);
        assert!(made.status.success(), "{program}: {}", String::from_utf8_lossy(&made.stderr));
        let folder = f.0.join("java");
        let files: Vec<String> = std::fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
        let built = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn"]).args(files).current_dir(&folder).output().expect("javac has to be on the PATH");
        assert!(built.status.success(), "{program}: {}", String::from_utf8_lossy(&built.stderr));
        let o = Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", "java", "M"]).current_dir(&f.0).output().unwrap();
        assert_eq!((o.status.success(), String::from_utf8_lossy(&o.stdout).replace('\r', "").as_ref()), (true, out), "{program} java: {}", String::from_utf8_lossy(&o.stderr));
    }
}

/// "active" of an entryCallback with CASE: the name is as written, so no program is executing under "SUB" (clentr01 of Server Express 4.0 SP2).
#[test]
fn active_with_the_point_accepted_clentr01() {
    let f = Folder::with("active", &[]);
    let source = "      $set case\n       program-id. sub.\n       environment division.\n       object section.\n       class-control.\n           entryCallback is class \"entrycll\".\n       data division.\n       working-storage section.\n       01 c object reference.\n       01 f pic 99 comp-5.\n       01 n pic x(80) value \"SUB\".\n       procedure division.\n           invoke entryCallback \"new\" using n returning c\n           invoke c \"active\" returning f\n           display f\n           stop run.\n";
    std::fs::write(f.0.join("active.cbl"), source).unwrap();
    let (ended, out, errors) = f.both(ACCEPTED, "active.cbl");
    assert_eq!((ended, out.as_str()), (true, "000\n"), "{errors}");
    assert!(!errors.contains("UCA082"), "{errors}");
}

/// CALLS-1310: Micro Focus has no source which may be measured: the name in the SET with FOLD-CALL-NAME"LOWER" stops the run.
#[test]
fn measured_has_no_source_hrlhlhclanu005() {
    let f = Folder::with("measured", &["fold-lower-set-capitals.cbl"]);
    let (ended, out, errors) = f.both(&["--unspecified", "UCA082=measured"], "fold-lower-set-capitals.cbl");
    assert!(!ended && out.is_empty() && errors.contains("UCA082") && errors.contains("measured"), "{errors}");
}

/// CALLS-1352: PROGRAM-ID sub and PROGRAM-ID "SUB" with the call convention 1024, CALL "SUB": with CASE the names are as written, so the program
/// "SUB" is found and the call convention is refused (UCA019, HRLHLHPDF804 of Visual COBOL 11.0), with no UCA082.
#[test]
fn accepted_and_then_checked_hrlhlhpdf804() {
    let f = Folder::with("checked", &["two-conventions.cbl"]);
    let of = |o: &std::process::Output| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    for options in [&[][..], ACCEPTED] {
        let o = f.cobaltite(&[&["run", "--dialect", "MF"], options, &["two-conventions.cbl"]].concat());
        let said = of(&o);
        assert!(!o.status.success() && o.stdout.is_empty() && said.contains("UCA019") && !said.contains("UCA082"), "run {options:?}: {said}");
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(native) => {
                let native: Vec<&str> = native.iter().map(String::as_str).collect();
                let o = f.cobaltite(&[&["compile", "--dialect", "MF"], options, &native[..], &["-o", "program", "two-conventions.cbl"]].concat());
                let said = of(&o);
                assert!(!o.status.success() && said.contains("UCA019") && !said.contains("UCA082"), "compile {options:?}: {said}");
            }
        }
    }
    // Java refuses the call convention 1024 itself.
    assert!(!f.cobaltite(&["java", "--dialect", "MF", "-o", "out", "two-conventions.cbl"]).status.success());
}

/// CALLS-1301: a description of the input which answers the name: with CASE the name is as revealed, the description answers SUB and the run goes on.
#[test]
fn description_which_answers_the_name_hrcdrhcdir1r() {
    let f = Folder::with("described", &["plain-capitals.cbl", "answers.toml"]);
    let (ended, out, errors) = f.both(&["--input=answers.toml"], "plain-capitals.cbl");
    assert!(ended && out.is_empty() && !errors.contains("UCA082"), "{out} {errors}");
    // CALLS-1783: with the default CASE on UNIX (HRCDRHCDIR1R), a description which answers "SUB" no longer answers CALL "sub";
    // one which answers "sub" does. The program is described by the input only, with no program of that name in the source.
    let g = Folder::with("described-default", &[]);
    std::fs::write(g.0.join("unix.toml"), "format = 1\nname = 'unix'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    std::fs::write(g.0.join("capital.toml"), "format = 1\n\n[[calls]]\nprogram = \"SUB\"\n").unwrap();
    std::fs::write(g.0.join("small.toml"), "format = 1\n\n[[calls]]\nprogram = \"sub\"\n").unwrap();
    std::fs::write(g.0.join("plain.cbl"), "       identification division.\n       program-id. M.\n       procedure division.\n           call \"sub\"\n           stop run.\n       end program M.\n").unwrap();
    std::fs::write(g.0.join("phrase.cbl"), "       identification division.\n       program-id. M.\n       procedure division.\n           call \"sub\" on exception display \"none\" end-call\n           stop run.\n       end program M.\n").unwrap();
    let (ended, out, errors) = g.both(&["--rules", "unix.toml", "--input=capital.toml"], "plain.cbl");
    assert!(!ended && out.is_empty() && errors.contains("there is no program \"sub\"") && !errors.contains("UCA082"), "SUB answers: {out} {errors}");
    let (ended, out, errors) = g.both(&["--rules", "unix.toml", "--input=capital.toml"], "phrase.cbl");
    assert!(!ended && out.is_empty() && errors.contains("there is no program \"sub\"") && !errors.contains("UCA082"), "SUB answers, with a phrase: {out} {errors}");
    let (ended, out, errors) = g.both(&["--rules", "unix.toml", "--input=small.toml"], "plain.cbl");
    assert!(ended && out.is_empty(), "sub answers: {out} {errors}");
}

/// CALLS-1292: `CALL` of an item with `"SUB"` of `PROGRAM-ID sub.` without a phrase ends the run: `there is no program "SUB"`, status 3.
#[test]
fn item_name_of_another_case_hrcdrhcdir1r() {
    let f = Folder::with("item-missing", &["item.cbl"]);
    let (ended, out, errors) = f.both(&[], "item.cbl");
    assert!(!ended && out.is_empty() && errors.contains("there is no program \"SUB\""), "{errors}");
}

/// CALLS-1358: with a description of the input which does not tell of the name, a CALL with ON EXCEPTION which finds no program ends the run: so only one
/// reading lets it go on, and it settles the name as a CALL without the phrase does.
#[test]
fn description_without_the_name_and_a_phrase_hrcdrhcdir1r() {
    let f = Folder::with("not-told", &["second.cbl"]);
    std::fs::write(f.0.join("empty.toml"), "format = 1\n").unwrap();
    for (way, (ended, out, errors)) in [("run and compiled", f.both(&["--input=empty.toml"], "second.cbl")), ("java", f.java("second.cbl", "empty.toml"))] {
        assert_eq!((ended, out.as_str()), (false, "sub N=1\nsub N=2\n"), "{way}: {errors}");
        assert!(errors.contains("there is no program \"SUB\", and nothing about it in the description of the input") && !errors.contains("UCA082"), "{way}: {errors}");
    }
}

/// CASE and UCA082 accepted: Java refuses only where a statement of `Doubt::NameOfSet` exists. A name in an item is that only in
/// `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` of a program whose rules are lower-case (`NOCASE` with `FOLD-CALL-NAME"LOWER"`), not for
/// `CALL` or `CANCEL` (HRCDRHCDIR3F, HRCDRHCDIR1R).
#[test]
fn java_refuses_an_accepted_name_in_an_item_only_for_a_lower_case_set_hrcdrhcdir3f() {
    let f = Folder::with("java-set-item", &[]);
    let lower = "      $set foldcallname\"LOWER\"\n       program-id. M.\n       data division.\n       working-storage section.\n       01 n pic x(8) value \"SUB\".\n       01 p procedure-pointer.\n       procedure division.\n";
    let end = "       stop run.\n       end program M.\n       program-id. sub.\n       procedure division.\n       display \"sub\"\n       goback.\n       end program sub.\n";
    for (k, statement) in ["call n\n", "cancel n\n"].into_iter().enumerate() {
        std::fs::write(f.0.join("p.cbl"), format!("{lower}           {statement}{end}")).unwrap();
        let out = format!("out{k}");
        let o = f.cobaltite(&["java", "--dialect", "MF", "--unspecified", "UCA082=unguaranteed", "-o", &out, "p.cbl"]);
        assert!(o.status.success(), "{statement}: {}", String::from_utf8_lossy(&o.stderr));
        let folder = f.0.join(&out);
        let files: Vec<String> = std::fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
        let built = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn"]).args(files).current_dir(&folder).output().expect("javac has to be on the PATH");
        assert!(built.status.success(), "{statement}: {}", String::from_utf8_lossy(&built.stderr));
        let o = Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", &out, "M"]).current_dir(&f.0).output().unwrap();
        assert!(o.status.success(), "{statement}: {}", String::from_utf8_lossy(&o.stderr));
    }
    for (k, statement) in ["set p to entry n\n", "set p to address of program n\n"].into_iter().enumerate() {
        std::fs::write(f.0.join("p.cbl"), format!("{lower}           {statement}{end}")).unwrap();
        let out = format!("refused{k}");
        let o = f.cobaltite(&["java", "--dialect", "MF", "--unspecified", "UCA082=unguaranteed", "-o", &out, "p.cbl"]);
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(!o.status.success() && errors.contains("UCA082 is accepted, which Java does not follow"), "{statement}: {errors}");
        assert!(!f.0.join(&out).exists() || std::fs::read_dir(f.0.join(&out)).unwrap().next().is_none(), "{statement}: nothing is written");
    }
}

/// CALLS-1332, 1333: `check --json --for run,compile` warns with `run.program.letters` only for a name with a capital letter in
/// `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"` (`Doubt::NameOfSet`), none for a CALL, CANCEL or
/// SET with CASE; and `CALL "SUB"` of `PROGRAM-ID sub.` finds no program, so check has no `check.calls.size`.
#[test]
fn check_tells_before_the_run_hrcdrhcdir1r_hrlhlhclanu005() {
    let f = Folder::with("check", &["second.cbl", "set.cbl", "plain-then-other.cbl", "plain-small.cbl", "cancel-first.cbl", "short-argument.cbl", "fold-lower-set-capitals.cbl", "fold-lower-set-small.cbl", "unreached.cbl"]);
    let of = |id: &str, options: &[&str], program: &str| {
        let o = f.cobaltite(&[&["check", "--json", "--for", "run,compile", "--dialect", "MF"], options, &[program]].concat());
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stderr)));
        let all = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == id).cloned();
        all.collect::<Vec<_>>()
    };
    let told = |options: &[&str], program: &str| of("run.program.letters", options, program);
    let all = told(&[], "fold-lower-set-capitals.cbl");
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0]["position"]["line"], 7, "{all:?}");
    assert!(all[0]["severity"] == "warning" && all[0].get("refused_by").is_none() && all[0]["text"].as_str().unwrap().ends_with(", so a run which gets to this statement can end there"), "{all:?}");
    assert_eq!(told(ACCEPTED, "fold-lower-set-capitals.cbl").len(), 0);
    // No CASE statement is the point, whatever the level of UCA082.
    for program in ["fold-lower-set-small.cbl", "second.cbl", "set.cbl", "plain-small.cbl", "plain-then-other.cbl", "cancel-first.cbl", "unreached.cbl", "short-argument.cbl"] {
        for options in [&[][..], ACCEPTED] {
            assert_eq!(told(options, program).len(), 0, "{program} {options:?}");
        }
    }
    let o = f.cobaltite(&["check", "--json", "--dialect", "MF", "short-argument.cbl"]);
    assert!(!String::from_utf8_lossy(&o.stdout).contains("check.calls.size"), "{}", String::from_utf8_lossy(&o.stdout));
}

/// A program in fixed format with these statements, and one with the name `own`, whose PROGRAM-ID has no quotation marks.
fn with_program(statements: &str, own: &str) -> String {
    let lines: String = statements.lines().map(|l| format!("           {l}\n")).collect();
    format!("      $set case\n       program-id. M.\n       procedure division.\n{lines}           stop run.\n       end program M.\n{}", program(own))
}

fn program(own: &str) -> String {
    format!("       program-id. {own}.\n       procedure division.\n           display \"called\"\n           goback.\n       end program {own}.\n")
}

/// With CASE no level of UCA082 applies to a CALL: `check` warns of no `run.program.letters` for a CALL whose name is also a routine or an answer
/// of the description, and the run calls the program of that name (HRCDRHCDIR1R).
#[test]
fn check_knows_what_answers_a_name_hrcdrhcdir1r() {
    let f = Folder::with("answered", &[]);
    for (name, options) in [("sqlglm", &["--sql", "oracle"][..]), ("sqlglm", &[]), ("mqopen", &[]), ("cbltdli", &[]), ("cbldcrpc", &[]), ("cbl_or", &[]), ("other", &[])] {
        std::fs::write(f.0.join("p.cbl"), with_program(&format!("call \"{name}\""), name)).unwrap();
        let o = f.cobaltite(&[&["check", "--json", "--for", "run,compile", "--dialect", "MF"], options, &["p.cbl"]].concat());
        let text = String::from_utf8_lossy(&o.stdout);
        assert_eq!(text.matches("\"run.program.letters\"").count(), 0, "{name} {options:?}: {text}");
    }
    std::fs::write(f.0.join("p.cbl"), with_program("display \"start\"\ncall \"sqlglm\"", "sqlglm")).unwrap();
    for options in [&["--sql", "oracle"][..], &[][..]] {
        let (ended, out, errors) = f.both(options, "p.cbl");
        assert_eq!((ended, out.as_str()), (true, "start\ncalled\n"), "{options:?}: {errors}");
    }
}

/// With CASE the program of the name is found by the CALL even where a routine of the library has that name (HRCDRHCDIR1R): check has no shared
/// name and no point, and the run calls the program.
#[test]
fn two_programs_and_a_routine_hrlhlhclanu008() {
    let f = Folder::with("two-and-routine", &[]);
    std::fs::write(f.0.join("p.cbl"), with_program("call \"sqlglm\"", "sqlglm")).unwrap();
    let o = f.cobaltite(&["check", "--json", "--for", "run", "--dialect", "MF", "--sql", "oracle", "p.cbl"]);
    let text = String::from_utf8_lossy(&o.stdout);
    assert_eq!((text.matches("run.program.letters").count(), text.matches("run.program.shared-name").count()), (0, 0), "{text}");
    let (ended, out, errors) = f.both(&["--sql", "oracle"], "p.cbl");
    assert_eq!((ended, out.as_str()), (true, "called\n"), "{errors}");
}

/// A program of another file is found by its name as written: `run` and `java` warn of the routine only where no program has the name (HRCDRHCDIR1R).
#[test]
fn java_finds_the_programs_of_all_files_hrlhlhclanu005() {
    let f = Folder::with("other-file", &[]);
    let call = with_program("call \"CBL_THREAD_CREATE\"", "other");
    std::fs::write(f.0.join("m.cbl"), call).unwrap();
    for (own, warned) in [("cbl_thread_create", true), ("\"cbl_thread_create\"", true), ("CBL_THREAD_CREATE", false)] {
        std::fs::write(f.0.join("s.cbl"), format!("      $set case\n{}", program(own))).unwrap();
        for command in [&["run", "--dialect", "MF"][..], &["java", "--dialect", "MF", "-o", "out"]] {
            let o = f.cobaltite(&[command, &["m.cbl", "s.cbl"]].concat());
            let errors = String::from_utf8_lossy(&o.stderr);
            assert_eq!(errors.contains("warning: CALL \"CBL_THREAD_CREATE\": a routine of the Micro Focus library"), warned, "{own} {command:?}: {errors}");
        }
    }
}

/// CALLS-1350 (HRLHLHPDF804, HRLHLHPDFX02, HRCDRHCDIR1R): `CALL pp` of a program prototype whose word is pp without quotation marks
/// finds PROGRAM-ID "pp": the prototype and the program have one name, as written.
#[test]
fn program_prototype_without_as_calls_its_word_hrlhlhpdf804() {
    let f = Folder::with("prototype-word", &[]);
    let source = "      $set case\n       program-id. pp is prototype.\n       data division.\n       linkage section.\n       01 a pic x(4).\n       procedure division using a.\n       end program pp.\n       program-id. M.\n       environment division.\n       configuration section.\n       repository.\n           program pp.\n       data division.\n       working-storage section.\n       01 x pic x(4) value \"none\".\n       procedure division.\n           call pp using x\n           display x\n           stop run.\n       end program M.\n       program-id. \"pp\".\n       data division.\n       linkage section.\n       01 a pic x(4).\n       procedure division using a.\n           display \"pp\"\n           goback.\n       end program \"pp\".\n";
    std::fs::write(f.0.join("p.cbl"), source).unwrap();
    let (ended, out, errors) = f.both(&[], "p.cbl");
    assert_eq!((ended, out.trim_end()), (true, "pp\nnone"), "{errors}");
}

/// CALLS-1403, 1404: with CASE the names are as written. CALL "SUB" finds PROGRAM-ID "SUB", whose parameters have separate storages, and runs it;
/// CALL "sub" finds PROGRAM-ID sub, whose parameters share one storage by REDEFINES, and is refused before the run with UCA067.
#[test]
fn check_names_the_point_of_the_program_which_is_found_hrcdrhcdir1r_hrlhlhdpf602() {
    let f = Folder::with("two-storages", &[]);
    for (call, refused, run_out) in [("SUB", false, "SUB xxxxyyyy"), ("sub", true, "")] {
        let source = format!(r#"$set case
program-id. M.
data division.
working-storage section.
01 x pic x(4) value "xxxx".
01 y pic x(4) value "yyyy".
procedure division.
call "{call}" using x y
stop run.
end program M.
program-id. sub.
data division.
linkage section.
01 a pic x(4).
01 b redefines a pic x(4).
procedure division using a b.
display "sub " a b
exit program.
end program sub.
program-id. "SUB".
data division.
linkage section.
01 a pic x(4).
01 b pic x(4).
procedure division using a b.
display "SUB " a b
exit program.
end program "SUB".
"#);
        std::fs::write(f.0.join("m.cbl"), source).unwrap();
        let o = f.cobaltite(&["run", "--format", "free", "--dialect", "MF", "m.cbl"]);
        let (out, errors) = (String::from_utf8_lossy(&o.stdout).trim_end().to_string(), String::from_utf8_lossy(&o.stderr).to_string());
        assert_eq!((!o.status.success(), out.as_str()), (refused, run_out), "CALL \"{call}\": {errors}");
        assert_eq!(errors.contains("UCA067"), refused, "CALL \"{call}\": {errors}");
        assert!(!errors.contains("UCA082"), "CALL \"{call}\": {errors}");
        for way in [&["run"][..], &["check", "--json", "--for", "run,compile"]] {
            let o = f.cobaltite(&[way, &["--format", "free", "--dialect", "MF", "m.cbl"]].concat());
            let told = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            assert_eq!(told.contains("UCA067"), refused, "{way:?} CALL \"{call}\": {told}");
            assert!(!told.contains("UCA082"), "{way:?} CALL \"{call}\": {told}");
        }
    }
}

/// A file with a directive line, if any, and this text in fixed format.
fn file_of(directives: &str, text: &str) -> String {
    let set = if directives.is_empty() { String::new() } else { format!("      $set {directives}\n") };
    set + &text.lines().map(|l| format!("       {l}\n")).collect::<String>()
}

/// M: an item of 2 bytes, passed to what `name` finds.
fn passes(name: &str) -> String {
    format!("program-id. \"M\".\ndata division.\nworking-storage section.\n01 A pic x(2) value \"ab\".\n01 n pic x(8) value \"SUB\".\n01 x pic x(5).\nprocedure division.\n    call {name} using A on exception display \"none\" end-call\n    stop run.\nend program \"M\".\n")
}

/// A program with this heading and a parameter of `size` bytes, all of which it uses after it has shown its text.
fn takes(heading: &str, size: usize, shown: &str) -> String {
    format!("program-id. {heading}.\ndata division.\nworking-storage section.\n01 x pic x(5).\nlinkage section.\n01 l pic x({size}).\nprocedure division using l.\n    display \"{shown}\"\n    move l to x\n    goback.\n")
}

/// What `check` or `lint` gives for these files: whether it fails, and the texts with an ID.
fn told_by(f: &Folder, command: &str, dialect: &str, id: &str, files: &[&str]) -> (bool, Vec<String>) {
    let o = f.cobaltite(&[&[command, "--json", "--dialect", dialect], files].concat());
    let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stderr)));
    let of_id = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == id);
    (!o.status.success(), of_id.map(|d| d["text"].as_str().unwrap().to_string()).collect())
}

const FIVE_OF_TWO: &str = "uses 5 bytes of L, but A has only 2 bytes";

/// CALLS-1410 to 1426 (HRCDRHCDIR1R, HRLHLHCLANU005, HRCDRHCDIR3F, HRLHLHPDFX01, HRLHLHPDFX02, HRLHLHPDF902): `check` compares the arguments of
/// a CALL with the program which `run` calls, and with no other. Each line: the directives of the caller, the name in the CALL, the file sub.cbl,
/// what `run` shows first (`UCA082` for the point), and the name of the program whose size `check` tells, or "".
#[test]
fn check_joins_what_the_run_calls_hrcdrhcdir1r_hrlhlhclanu005_hrcdrhcdir3f() {
    let quoted = |directives: &str| file_of(directives, &takes("\"sub\"", 5, "sub"));
    let word = |name: &str| file_of("case", &takes(name, 5, name));
    let both = file_of("case", &format!("{}end program \"sub\".\n{}end program \"SUB\".\n", takes("\"sub\"", 5, "sub"), takes("\"SUB\"", 2, "SUB")));
    let open_and_capitals = file_of("case", &format!("{}end program sub.\n{}end program \"SUB\".\n", takes("sub", 5, "sub"), takes("\"SUB\"", 5, "SUB")));
    let entry = file_of("case", "program-id. \"other\".\ndata division.\nworking-storage section.\n01 x pic x(5).\nlinkage section.\n01 l pic x(5).\nprocedure division.\n    goback.\n    entry \"e\" using l.\n    display \"e\"\n    move l to x\n    goback.\n");
    let by_file = quoted("case").replace("       program-id. \"sub\".\n", "");
    let lines: Vec<(&str, &str, &str, String, &str, &str)> = vec![
        ("1410", "case", "\"SUB\"", quoted("case"), "none", ""),
        ("1410", "case", "\"sub\"", quoted("case"), "sub", "SUB"),
        ("1411", "case", "\"sub\"", both.clone(), "sub", "sub"),
        ("1411", "case", "\"SUB\"", both, "SUB", ""),
        ("1412", "case", "\"sub\"", word("sub"), "sub", "SUB"),
        ("1412", "case", "\"SUB\"", word("sub"), "none", ""),
        ("1412", "case", "\"sUb\"", word("Sub"), "none", ""),
        ("1413", "case", "\"SUB\"", open_and_capitals.clone(), "SUB", "SUB"),
        ("1413", "case", "\"sub\"", open_and_capitals, "sub", "sub"),
        ("1414", "case", "\"E\"", entry.clone(), "none", ""),
        ("1414", "case", "\"e\"", entry, "e", "E"),
        ("1415", "nocase", "\"sub\"", quoted("case"), "none", ""),
        ("1415", "case", "\"sub\"", quoted("nocase"), "sub", "SUB"),
        ("1415", "case", "\"SUB\"", quoted("nocase"), "sub", "SUB"),
        ("1416", "case foldcallname\"upper\"", "\"SUB\"", quoted("case foldcallname\"upper\""), "sub", "SUB"),
        ("1416", "case foldcallname\"lower\"", "\"SUB\"", quoted("case foldcallname\"lower\""), "sub", "SUB"),
        ("1416", "foldcallname\"lower\"", "\"SUB\"", quoted("foldcallname\"lower\""), "sub", "SUB"),
        ("1416", "foldcallname\"upper\"", "\"sub\"", quoted("nocase"), "sub", "SUB"),
        ("1416", "foldcallname\"lower\"", "\"SUB\"", quoted("nocase"), "sub", "SUB"),
        ("1417", "case", "\"SUB\"", file_of("case", &takes("other as \"sub\"", 5, "sub")), "none", ""),
        ("1417", "case", "\"sub\"", file_of("case", &takes("other as \"sub\"", 5, "sub")), "sub", "SUB"),
        ("1418", "case", "\"SUB\"", by_file.clone(), "none", ""),
        ("1418", "case", "\"sub\"", by_file, "sub", "SUB"),
        ("1419", "case", "z\"SUB\"", quoted("case"), "none", ""),
        ("1419", "case", "x\"535542\"", quoted("case"), "none", ""),
        ("1419", "case", "z\"sub\"", quoted("case"), "sub", "SUB"),
        ("1419", "case", "x\"737562\"", quoted("case"), "sub", "SUB"),
        ("1421", "nocase", "\"SUB\"", quoted("nocase"), "sub", "SUB"),
        ("1421", "", "\"Sub\"", quoted(""), "sub", "SUB"),
        ("1421", "nocase", "n", quoted("case"), "none", ""),
        ("1422", "case", "n", quoted("case"), "none", ""),
    ];
    let mut wrong = Vec::new();
    for (k, (row, directives, name, sub, shown, told)) in lines.into_iter().enumerate() {
        let f = Folder::with(&format!("joined-{k}"), &[]);
        // An ENTRY is only there after its program was called (HRPGRHPROG03).
        let first = if row == "1414" { "    call \"other\"\n    call" } else { "    call" };
        let main = file_of(directives, &passes(name).replace("    call", first));
        std::fs::write(f.0.join("m.cbl"), &main).unwrap();
        std::fs::write(f.0.join("sub.cbl"), &sub).unwrap();
        let o = f.cobaltite(&["run", "--dialect", "MF", "m.cbl", "sub.cbl"]);
        let (out, errors) = (String::from_utf8_lossy(&o.stdout).to_string(), String::from_utf8_lossy(&o.stderr).to_string());
        let runs = if shown == "UCA082" { out.is_empty() && errors.contains("UCA082") } else { out.lines().next() == Some(shown) };
        let expected: Vec<String> = Some(format!("{told} {FIVE_OF_TWO}")).filter(|_| !told.is_empty()).into_iter().collect();
        let in_two = told_by(&f, "check", "MF", "check.calls.size", &["m.cbl", "sub.cbl"]);
        // Lint gives the errors of check too.
        let in_lint = told_by(&f, "lint", "MF", "check.calls.size", &["m.cbl", "sub.cbl"]).1;
        // In one file, where both have the same directives and both a heading.
        let end = if sub.contains("end program") { "" } else { "\n" };
        let in_one = (sub.starts_with(&format!("      $set {directives}\n")) && sub.contains("program-id")).then(|| {
            std::fs::write(f.0.join("one.cbl"), format!("{main}{}{end}", sub.split_once('\n').unwrap().1)).unwrap();
            told_by(&f, "check", "MF", "check.calls.size", &["one.cbl"])
        });
        let is_right = |(fails, texts): &(bool, Vec<String>)| *fails != told.is_empty() && *texts == expected;
        if !runs || !is_right(&in_two) || in_lint != expected || in_one.as_ref().is_some_and(|x| !is_right(x)) {
            wrong.push(format!("CALLS-{row} {directives} {name}: run {out:?} {errors:?}, check {in_two:?}, lint {in_lint:?}, one file {in_one:?}, not {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// CALLS-1420, 1424 to 1426: what stays joined in any letters. A contained program (HRLHLHPDFX02 of Enterprise Developer 2.1) and one of CICS LINK, as
/// `run` finds them; IBM with PGMNAME(COMPAT) (Enterprise COBOL 6.4 Programming Guide, "PGMNAME"). With GnuCOBOL and PGMNAME(LONGMIXED) the letters
/// count for `run` and not yet for `check`.
#[test]
fn check_joins_other_programs_in_any_letters_hrlhlhpdfx02() {
    let f = Folder::with("any-letters", &[]);
    let inner = takes("In1", 5, "inner") + "end program In1.\n";
    let around = file_of("case", &passes("\"in1\"").replace("end program", &format!("{inner}end program")));
    std::fs::write(f.0.join("contained.cbl"), around).unwrap();
    assert_eq!(told_by(&f, "check", "MF", "check.calls.size", &["contained.cbl"]), (true, vec![format!("IN1 {FIVE_OF_TWO}")]));
    let o = f.cobaltite(&["run", "--dialect", "MF", "contained.cbl"]);
    assert_eq!(String::from_utf8_lossy(&o.stdout).lines().next(), Some("inner"), "{}", String::from_utf8_lossy(&o.stderr));

    let link = passes("\"SUB\"").replace("call \"SUB\" using A on exception display \"none\" end-call", "exec cics link program('SUB') commarea(A) end-exec").replace("stop run", "exec cics return end-exec");
    let linked = takes("\"sub\"", 5, "sub").replace(" using l", "").replace("01 l ", "01 dfhcommarea ").replace("move l", "move dfhcommarea").replace("goback", "exec cics return end-exec");
    std::fs::write(f.0.join("link.cbl"), file_of("case", &link)).unwrap();
    std::fs::write(f.0.join("linked.cbl"), file_of("case", &linked)).unwrap();
    let (fails, texts) = told_by(&f, "check", "MF", "check.cics.commarea-size", &["link.cbl", "linked.cbl"]);
    assert!(fails && texts.len() == 1 && texts[0].starts_with("SUB uses 5 bytes of DFHCOMMAREA"), "{texts:?}");

    for (dialect, directives, name, shown) in [("IBM", "", "sub", Some("sub")), ("GC", "", "\"sub\"", Some("none")), ("IBM", "       CBL PGMNAME(LONGMIXED)\n", "\"sub\"", None)] {
        std::fs::write(f.0.join("m.cbl"), format!("{directives}{}", file_of("", &passes("\"SUB\"").replace("\"M\"", "M")))).unwrap();
        std::fs::write(f.0.join("s.cbl"), format!("{directives}{}", file_of("", &takes(name, 5, "sub")))).unwrap();
        assert_eq!(told_by(&f, "check", dialect, "check.calls.size", &["m.cbl", "s.cbl"]), (true, vec![format!("SUB {FIVE_OF_TWO}")]), "{dialect} {directives}");
        if let Some(shown) = shown {
            let o = f.cobaltite(&["run", "--dialect", dialect, "m.cbl", "s.cbl"]);
            assert_eq!(String::from_utf8_lossy(&o.stdout).lines().next(), Some(shown), "{dialect}: {}", String::from_utf8_lossy(&o.stderr));
        }
    }
}

/// CALLS-1636 to 1638 (HRLHLHPDFX02, HRCDRHCDIR3F, HRCDRHCDIR1R): an item with "sub" and "SUB" where both find one program: a contained one, one whose
/// name does not count its letters, and that of a command of CICS. It is told once for the statement.
#[test]
fn an_item_with_two_spellings_of_one_program_hrlhlhpdfx02_hrcdrhcdir3f() {
    let f = Folder::with("two-spellings", &[]);
    let two = |text: String| text.replace("value \"SUB\"", "value \"sub\"").replace("procedure division.\n", "procedure division.\n    if A = \"zz\" move \"SUB\" to n end-if\n");
    let inner = takes("\"sub\"", 5, "inner") + "end program \"sub\".\n";
    for main in [passes("n"), two(passes("n"))] {
        f.write("m.cbl", &file_of("case", &main.replace("end program", &format!("{inner}end program"))));
        assert_eq!(told_by(&f, "check", "MF", "check.calls.size", &["m.cbl"]), (true, vec![format!("SUB {FIVE_OF_TWO}")]), "contained");
        let o = f.cobaltite(&["run", "--dialect", "MF", "m.cbl"]);
        assert_eq!(String::from_utf8_lossy(&o.stdout).lines().next(), Some("inner"), "{}", String::from_utf8_lossy(&o.stderr));
        for directives in ["nocase", "case foldcallname\"upper\"", "case foldcallname\"lower\""] {
            f.write("m.cbl", &file_of(directives, &main));
            f.write("s.cbl", &file_of(directives, &takes("\"sub\"", 5, "sub")));
            assert_eq!(told_by(&f, "check", "MF", "check.calls.size", &["m.cbl", "s.cbl"]), (true, vec![format!("SUB {FIVE_OF_TWO}")]), "{directives}");
            let o = f.cobaltite(&["run", "--dialect", "MF", "m.cbl", "s.cbl"]);
            assert_eq!(String::from_utf8_lossy(&o.stdout).lines().next(), Some("sub"), "{directives}: {}", String::from_utf8_lossy(&o.stderr));
        }
    }
    let link = passes("n").replace("call n using A on exception display \"none\" end-call", "exec cics link program(n) commarea(A) end-exec").replace("stop run", "exec cics return end-exec");
    let linked = takes("\"sub\"", 5, "sub").replace(" using l", "").replace("01 l ", "01 dfhcommarea ").replace("move l", "move dfhcommarea").replace("goback", "exec cics return end-exec");
    f.write("m.cbl", &file_of("case", &link));
    f.write("s.cbl", &file_of("case", &linked));
    let (fails, texts) = told_by(&f, "check", "MF", "check.cics.commarea-size", &["m.cbl", "s.cbl"]);
    assert!(fails && texts.len() == 1 && texts[0].starts_with("SUB uses 5 bytes of DFHCOMMAREA"), "{texts:?}");
}

/// CALLS-1639, 1655 (HRLHLHPDF804, HRCDRHCDIR1R; Enterprise COBOL 6.4 Programming Guide, "PGMNAME"; cobc 3.2): the name in the remark has its letters
/// where they count for Micro Focus, else capitals.
#[test]
fn letters_in_the_words_of_the_remark_hrcdrhcdir1r() {
    let f = Folder::with("words", &[]);
    let main = passes("n").replace("value \"SUB\"", "value \"sub\"").replace("procedure division.\n", "procedure division.\n    accept n\n").replace("\"M\"", "M");
    for (dialect, before, directives, name) in [("MF", "", "case", "sub"), ("MF", "", "nocase", "SUB"), ("IBM", "", "", "SUB"), ("IBM", "       CBL PGMNAME(LONGMIXED)\n", "", "SUB"), ("GC", "", "", "SUB")] {
        f.write("m.cbl", &(before.to_string() + &file_of(directives, &main)));
        for command in ["check", "lint"] {
            let o = f.cobaltite(&[command, "--json", "--dialect", dialect, "m.cbl"]);
            let text = String::from_utf8_lossy(&o.stdout).to_string();
            assert!(text.contains(&format!("n is set by ACCEPT; it can name {name}\"")) || text.contains(&format!("N is set by ACCEPT; it can name {name}\"")), "{dialect} {directives} {command}: {text}");
        }
    }
}

/// CALLS-1634 (HRLHLHPDFC03, HRLHLHCLANU045F012, HRCDRHCDIR3F): SET TO ENTRY and ADDRESS OF PROGRAM with an item: a routine of the library which is not
/// executed is told unless a program has the name in the letters of the item.
#[test]
fn addresses_by_the_letters_of_an_item_hrlhlhpdfc03_hrlhlhclanu045f012() {
    let f = Folder::with("address-items", &[]);
    f.write("s.cbl", &file_of("case", "program-id. \"cbl_thread_create\".\nprocedure division.\n    goback.\n"));
    for statement in ["set p to entry n", "set p to address of program n"] {
        for (name, count) in [("cbl_thread_create", 0), ("CBL_THREAD_CREATE", 1)] {
            f.write("m.cbl", &file_of("case", &format!("program-id. \"M\".\ndata division.\nworking-storage section.\n01 p procedure-pointer.\n01 n pic x(20) value \"{name}\".\nprocedure division.\n    {statement}\n    stop run.\n")));
            assert_eq!(told_by(&f, "lint", "MF", "CAL003", &["m.cbl", "s.cbl"]).1.len(), count, "{statement} {name}");
        }
    }
    // Compared in two ways, as a literal is.
    f.write("s.cbl", &file_of("case foldcallname\"lower\"", "program-id. \"cbl_thread_create\".\nprocedure division.\n    goback.\n"));
    for statement in ["set p to entry", "set p to address of program"] {
        for name in ["cbl_thread_create", "CBL_THREAD_CREATE"] {
            let count = |operand: &str| {
                f.write("m.cbl", &file_of("case foldcallname\"lower\"", &format!("program-id. \"M\".\ndata division.\nworking-storage section.\n01 p procedure-pointer.\n01 n pic x(20) value \"{name}\".\nprocedure division.\n    {statement} {operand}\n    stop run.\n")));
                told_by(&f, "lint", "MF", "CAL003", &["m.cbl", "s.cbl"]).1.len()
            };
            assert_eq!(count("n"), count(&format!("\"{name}\"")), "{statement} {name}");
        }
    }
}

/// CALLS-1423 (HRLHLHPDFX02, HRLHLHPDF804): CALL of a program prototype whose AS has the letters. `run` calls no program, or `sub`.
#[test]
fn check_joins_a_program_prototype_by_its_letters_hrlhlhpdf804_hrlhlhpdfx02() {
    let f = Folder::with("prototype-letters", &[]);
    for (name, shown, told) in [("SUB", "none", 0), ("sub", "sub", 1)] {
        let prototype = format!("program-id. pp as \"{name}\" is prototype.\nprocedure division.\nend program pp.\n");
        let main = passes("pp").replace("data division.", "environment division.\nconfiguration section.\nrepository.\n    program pp.\ndata division.").replace(" using A", "");
        std::fs::write(f.0.join("m.cbl"), file_of("case", &(prototype + &main))).unwrap();
        std::fs::write(f.0.join("sub.cbl"), file_of("case", &takes("\"sub\"", 5, "sub").replace("    move l to x\n", "").replace("    display", "    if address of l not = null move l to x end-if\n    display"))).unwrap();
        let o = f.cobaltite(&["run", "--dialect", "MF", "m.cbl", "sub.cbl"]);
        assert_eq!(String::from_utf8_lossy(&o.stdout).lines().next(), Some(shown), "{name}: {}", String::from_utf8_lossy(&o.stderr));
        std::fs::write(f.0.join("sub.cbl"), file_of("case", &takes("\"sub\"", 5, "sub"))).unwrap();
        let (_, texts) = told_by(&f, "check", "MF", "check.calls.missing", &["m.cbl", "sub.cbl"]);
        assert_eq!(texts.len(), told, "{name}: {texts:?}");
    }
}

/// CALLS-1427 and 1428 (HRCDRHCDIR1R, HRLHLHCLANU005): of a CALL which finds no program nothing is said of its arguments: what the program that has the
/// name in other letters does with them does not count (DAT001, DAT003), and a routine of the library which Cobaltite does not have is told (CAL003),
/// also at a SET ... TO ENTRY.
#[test]
fn lint_of_a_call_which_finds_no_program_hrcdrhcdir1r() {
    let f = Folder::with("lint-letters", &[]);
    let file = |name: &str, text: String| std::fs::write(f.0.join(name), file_of("case", &text)).unwrap();
    let texts = |id: &str| told_by(&f, "lint", "MF", id, &["m.cbl", "sub.cbl"]).1;
    for (name, count) in [("\"SUB\"", 0), ("\"sub\"", 1)] {
        file("m.cbl", passes(name).replace(" value \"ab\"", ""));
        file("sub.cbl", takes("\"sub\"", 2, "sub"));
        let found: Vec<String> = texts("DAT003").into_iter().chain(texts("DAT002")).filter(|t| t.starts_with("A ")).collect();
        assert_eq!(found.len(), count, "{name}: {found:?}");
        file("m.cbl", passes(name).replace(" value \"ab\"", "").replace("    call", "    move \"ab\" to A\n    call"));
        file("sub.cbl", takes("\"sub\"", 2, "sub").replace("    move l to x\n", ""));
        let found: Vec<String> = texts("DAT001").into_iter().filter(|t| t.starts_with("A ")).collect();
        assert_eq!(found.len(), count, "{name}: {found:?}");
    }
    for (statement, name, count) in [
        ("call \"CBL_THREAD_CREATE\"", "\"cbl_thread_create\"", 1),
        ("call \"CBL_THREAD_CREATE\"", "\"CBL_THREAD_CREATE\"", 0),
        ("call \"CBL_THREAD_CREATE\"", "cbl_thread_create", 1),
        ("set p to entry \"CBL_THREAD_CREATE\"", "\"cbl_thread_create\"", 1),
        ("set p to entry \"cbl_thread_create\"", "\"cbl_thread_create\"", 0),
    ] {
        file("m.cbl", format!("program-id. \"M\".\ndata division.\nworking-storage section.\n01 p procedure-pointer.\nprocedure division.\n    {statement}\n    stop run.\n"));
        file("sub.cbl", format!("program-id. {name}.\nprocedure division.\n    goback.\n"));
        assert_eq!(texts("CAL003").len(), count, "{statement} {name}");
    }
}

/// CALLS-1480: with CASE only the CALL in the letters of "sub" is compared with it, and the argument `A OF G` is A, neither its group nor the A of another record.
#[test]
fn qualified_argument_with_case_hrcdrhcdir1r() {
    let f = Folder::with("qualified", &[]);
    let source = "$SET CASE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 H. 05 A PIC X(9).\n01 G. 05 A PIC X(2) VALUE \"ab\". 05 B PIC X(7).\nPROCEDURE DIVISION.\n    CALL \"sub\" USING A OF G ON EXCEPTION DISPLAY \"none\" END-CALL\n    STOP RUN.\nEND PROGRAM MAIN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"sub\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X(5).\nPROCEDURE DIVISION USING L.\n    DISPLAY L\n    GOBACK.\nEND PROGRAM \"sub\".\n";
    for (name, is_told) in [("sub", true), ("SUB", false)] {
        std::fs::write(f.0.join("main.cbl"), source.replace("CALL \"sub\"", &format!("CALL \"{name}\""))).unwrap();
        let o = f.cobaltite(&["check", "--format", "free", "--dialect", "MF", "main.cbl"]);
        let said = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert_eq!(said.contains("SUB uses 5 bytes of L, but A OF G has only 2 bytes"), is_told, "{name}: {said}");
        assert_eq!(said.contains("SUB uses"), is_told, "{name}: {said}");
        let o = f.cobaltite(&["lint", "--format", "free", "--dialect", "MF", "main.cbl"]);
        let said = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert_eq!(said.contains("A OF G has only 2 bytes") && said.contains("[CAL002]"), is_told, "{name}: {said}");
        // The graph passes A of G to L, or knows no program.
        std::fs::write(f.0.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
        let _ = std::fs::remove_dir_all(f.0.join("graph"));
        let o = f.cobaltite(&["analyze", "--project", ".", "--compress", "none", "-o", "graph"]);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let graph: Vec<serde_json::Value> = std::fs::read_to_string(f.0.join("graph/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let given: Vec<&str> = graph.iter().filter(|v| v["label"] == "PASSES" && v["end"]["id"] == "data:SUB/L").map(|v| v["start"]["id"].as_str().unwrap()).collect();
        assert_eq!(given, if is_told { vec!["data:MAIN/G.A"] } else { vec![] }, "{name}");
        let call = graph.iter().find(|v| v["id"] == "statement:MAIN//#1").unwrap();
        assert_eq!(call["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found")), !is_told, "{name}: {call}");
    }
}

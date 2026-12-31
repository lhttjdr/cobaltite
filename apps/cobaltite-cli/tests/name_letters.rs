//! [MF] The point UCA082, the letters of a program name without quotation marks with CASE (HRCDRHCDIR1R against HRLHLHCLANU005 of Enterprise
//! Developer 2.1), where the other cases of `call_cases.txt` cannot show it: its levels, the description of the input, and what `check` tells
//! (design/mf-names-of-programs.md, CALLS-1301, 1308 to 1310, 1332, 1333, 1352). Each is `run` and the compiled program; Java refuses a level which
//! accepts the point, and a description with answers.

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

/// CALLS-1308, 1309: accepted, the name is as it is written, with one warning for the run; settled by a CALL, nothing is left to accept.
#[test]
fn accepted_names_are_as_they_are_written_hrcdrhcdir1r() {
    let f = Folder::with("accepted", &["second.cbl", "plain-then-other.cbl"]);
    let (ended, out, errors) = f.both(ACCEPTED, "second.cbl");
    assert_eq!((ended, out.as_str()), (true, "sub N=1\nsub N=2\nnone\n"), "{errors}");
    assert_eq!(errors.lines().filter(|l| l.contains("UCA082")).count(), 1, "{errors}");
    f.java_refuses("second.cbl");
    let (ended, out, errors) = f.both(ACCEPTED, "plain-then-other.cbl");
    assert_eq!((ended, out.as_str()), (true, "sub N=1\nnone\n"), "{errors}");
    assert!(!errors.contains("UCA082"), "{errors}");
    f.java_refuses("plain-then-other.cbl");
}

/// "active" of an entryCallback with the point accepted: the name is as it is written, so no program is SUB (clentr01 of Server Express 4.0 SP2).
#[test]
fn active_with_the_point_accepted_clentr01() {
    let f = Folder::with("active", &[]);
    let source = "      $set case\n       program-id. sub.\n       environment division.\n       object section.\n       class-control.\n           entryCallback is class \"entrycll\".\n       data division.\n       working-storage section.\n       01 c object reference.\n       01 f pic 99 comp-5.\n       01 n pic x(80) value \"SUB\".\n       procedure division.\n           invoke entryCallback \"new\" using n returning c\n           invoke c \"active\" returning f\n           display f\n           stop run.\n";
    std::fs::write(f.0.join("active.cbl"), source).unwrap();
    let (ended, out, errors) = f.both(ACCEPTED, "active.cbl");
    assert_eq!((ended, out.as_str()), (true, "000\n"), "{errors}");
    assert_eq!(errors.lines().filter(|l| l.contains("UCA082")).count(), 1, "{errors}");
}

/// CALLS-1310: Micro Focus has no source which may be measured.
#[test]
fn measured_has_no_source_hrlhlhclanu005() {
    let f = Folder::with("measured", &["second.cbl"]);
    let (ended, out, errors) = f.both(&["--unspecified", "UCA082=measured"], "second.cbl");
    assert!(!ended && out.is_empty() && errors.contains("UCA082") && errors.contains("measured"), "{errors}");
}

/// CALLS-1352: the program which the accepted value finds is checked as any other (UCA019, HRLHLHPDF804 of Visual COBOL 11.0).
#[test]
fn accepted_and_then_checked_hrlhlhpdf804() {
    let f = Folder::with("checked", &["two-conventions.cbl"]);
    let (ended, out, errors) = f.both(&[], "two-conventions.cbl");
    assert!(!ended && out.is_empty() && errors.contains("UCA082") && !errors.contains("UCA019"), "{errors}");
    let (ended, out, errors) = f.both(ACCEPTED, "two-conventions.cbl");
    assert!(!ended && out.is_empty() && errors.contains("UCA082") && errors.contains("UCA019"), "{errors}");
    // Java refuses the call convention 1024 itself.
    assert!(!f.cobaltite(&["java", "--dialect", "MF", "-o", "out", "two-conventions.cbl"]).status.success());
}

/// CALLS-1301: a description of the input which answers the name makes a CALL without a phrase go on, so the CALL is the point.
#[test]
fn description_which_answers_the_name_hrcdrhcdir1r() {
    let f = Folder::with("described", &["plain-capitals.cbl", "answers.toml"]);
    let (ended, out, errors) = f.both(&["--input=answers.toml"], "plain-capitals.cbl");
    assert!(!ended && out.is_empty() && errors.contains("CALL of SUB, which finds the program sub only if its name is SUB and not sub") && errors.contains("UCA082"), "{errors}");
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

/// CALLS-1332: a warning for each statement which can end the run, none for a CALL which settles the name, and none where the policy accepts it.
/// CALLS-1333: the check of sizes takes either name.
#[test]
fn check_tells_before_the_run_hrcdrhcdir1r_hrlhlhclanu005() {
    let f = Folder::with("check", &["second.cbl", "set.cbl", "plain-then-other.cbl", "plain-small.cbl", "cancel-first.cbl", "short-argument.cbl", "prototype-word-program-quoted.cbl", "fold-lower-set-capitals.cbl", "fold-lower-set-small.cbl", "unreached.cbl"]);
    let two = |phrase: &str| format!("       program-id. M.\n       procedure division.\n           call \"sub\"{phrase}\n           stop run.\n       end program M.\n{0}{0}", "       program-id. sub.\n       procedure division.\n           goback.\n       end program sub.\n");
    std::fs::write(f.0.join("two.cbl"), format!("      $set case\n{}", two(""))).unwrap();
    std::fs::write(f.0.join("two-phrase.cbl"), format!("      $set case\n{}", two(" on exception display \"none\" end-call"))).unwrap();
    std::fs::write(f.0.join("cancel-only.cbl"), "      $set case\n       program-id. M.\n       procedure division.\n           cancel \"sub\"\n           stop run.\n       end program M.\n       program-id. sub.\n       procedure division.\n           goback.\n       end program sub.\n").unwrap();
    let of = |id: &str, options: &[&str], program: &str| {
        let o = f.cobaltite(&[&["check", "--json", "--for", "run,compile", "--dialect", "MF"], options, &[program]].concat());
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stderr)));
        let all = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == id).cloned();
        all.collect::<Vec<_>>()
    };
    let told = |options: &[&str], program: &str| of("run.program.letters", options, program);
    let lines = |all: &[serde_json::Value]| all.iter().map(|d| d["position"]["line"].as_u64().unwrap()).collect::<Vec<_>>();
    // Its CALLs and its CANCEL.
    let all = told(&[], "second.cbl");
    assert_eq!(lines(&all), [5, 6, 7, 8], "{all:?}");
    for d in &all {
        assert!(d["severity"] == "warning" && d.get("refused_by").is_none() && d["text"].as_str().unwrap().ends_with(", so a run which gets to this statement can end there"), "{d}");
    }
    assert_eq!(told(ACCEPTED, "second.cbl").len(), 0);
    // Only the second CALL, though a run goes on there, as the first settles the name.
    assert_eq!(told(&[], "plain-then-other.cbl").len(), 1);
    for (program, count) in [("set.cbl", 1), ("plain-small.cbl", 0), ("prototype-word-program-quoted.cbl", 1), ("fold-lower-set-capitals.cbl", 1), ("fold-lower-set-small.cbl", 0), ("unreached.cbl", 1)] {
        assert_eq!(told(&[], program).len(), count, "{program}");
    }
    // A CALL without a phrase of a name which two programs have ends the run by both readings: it is told as a shared name. With the phrase it is
    // the point.
    for (program, shared, letters) in [("two.cbl", 1, 0), ("two-phrase.cbl", 0, 1), ("cancel-only.cbl", 0, 0), ("cancel-first.cbl", 0, 1)] {
        assert_eq!((of("run.program.shared-name", &[], program).len(), told(&[], program).len()), (shared, letters), "{program}");
    }
    let o = f.cobaltite(&["check", "--json", "--dialect", "MF", "short-argument.cbl"]);
    assert!(String::from_utf8_lossy(&o.stdout).contains("check.calls.size"), "{}", String::from_utf8_lossy(&o.stdout));
}

/// A program in fixed format with these statements, and one with the name `own`, whose PROGRAM-ID has no quotation marks.
fn with_program(statements: &str, own: &str) -> String {
    let lines: String = statements.lines().map(|l| format!("           {l}\n")).collect();
    format!("      $set case\n       program-id. M.\n       procedure division.\n{lines}           stop run.\n       end program M.\n{}", program(own))
}

fn program(own: &str) -> String {
    format!("       program-id. {own}.\n       procedure division.\n           display \"called\"\n           goback.\n       end program {own}.\n")
}

/// What else can answer the name is the same for `check` as for the run: a routine of SQLLIB in Pro*COBOL, and a call of IBM MQ, DL/I or OpenTP1,
/// which a description of the input can have. Another name is settled by the CALL (HRCDRHCDIR1R, HRLHLHCLANU005; CALLS-1299).
#[test]
fn check_knows_what_answers_a_name_hrcdrhcdir1r() {
    let f = Folder::with("answered", &[]);
    for (name, options, told) in [("sqlglm", &["--sql", "oracle"][..], 1), ("sqlglm", &[], 0), ("mqopen", &[], 1), ("cbltdli", &[], 1), ("cbldcrpc", &[], 1), ("cbl_or", &[], 1), ("other", &[], 0)] {
        std::fs::write(f.0.join("p.cbl"), with_program(&format!("call \"{name}\""), name)).unwrap();
        let o = f.cobaltite(&[&["check", "--json", "--for", "run,compile", "--dialect", "MF"], options, &["p.cbl"]].concat());
        let text = String::from_utf8_lossy(&o.stdout);
        assert_eq!(text.matches("\"run.program.letters\"").count(), told, "{name} {options:?}: {text}");
    }
    // The run stops where the routine answers by the other reading.
    std::fs::write(f.0.join("p.cbl"), with_program("display \"start\"\ncall \"sqlglm\"", "sqlglm")).unwrap();
    let (ended, out, errors) = f.both(&["--sql", "oracle"], "p.cbl");
    assert!(!ended && out == "start\n" && errors.contains("UCA082"), "{out}{errors}");
    let (ended, out, errors) = f.both(&[], "p.cbl");
    assert_eq!((ended, out.as_str()), (true, "start\ncalled\n"), "{errors}");
}

/// Two programs without quotation marks and with an answer of the routine are not one name of several (HRLHLHCLANU008): the CALL is the point.
#[test]
fn two_programs_and_a_routine_hrlhlhclanu008() {
    let f = Folder::with("two-and-routine", &[]);
    std::fs::write(f.0.join("p.cbl"), with_program("call \"sqlglm\"", "sqlglm") + &program("sqlglm")).unwrap();
    let o = f.cobaltite(&["check", "--json", "--for", "run", "--dialect", "MF", "--sql", "oracle", "p.cbl"]);
    let text = String::from_utf8_lossy(&o.stdout);
    assert_eq!((text.matches("run.program.letters").count(), text.matches("run.program.shared-name").count()), (1, 0), "{text}");
    let (ended, _, errors) = f.both(&["--sql", "oracle"], "p.cbl");
    assert!(!ended && errors.contains("UCA082"), "{errors}");
}

/// A program of another file which the CALL finds by one reading is there: `java` warns of no missing routine, as `run` does not; one whose name is
/// certain in other letters is not found (HRLHLHCLANU005).
#[test]
fn java_finds_the_programs_of_all_files_hrlhlhclanu005() {
    let f = Folder::with("other-file", &[]);
    let call = with_program("call \"CBL_THREAD_CREATE\"", "other");
    std::fs::write(f.0.join("m.cbl"), call).unwrap();
    for (own, warned) in [("cbl_thread_create", false), ("\"cbl_thread_create\"", true), ("CBL_THREAD_CREATE", false)] {
        std::fs::write(f.0.join("s.cbl"), format!("      $set case\n{}", program(own))).unwrap();
        for command in [&["run", "--dialect", "MF"][..], &["java", "--dialect", "MF", "-o", "out"]] {
            let o = f.cobaltite(&[command, &["m.cbl", "s.cbl"]].concat());
            let errors = String::from_utf8_lossy(&o.stderr);
            assert_eq!(errors.contains("warning: CALL \"CBL_THREAD_CREATE\": a routine of the Micro Focus library"), warned, "{own} {command:?}: {errors}");
        }
    }
}

/// The second name of `CALL pp`: once a CALL has settled that names are in capitals it is PP, which the program `"pp"` has not, but an answer of the
/// description has, with an item which it sets (HRLHLHPDFX02, HRCDRHCDIR1R).
#[test]
fn description_answers_the_second_name_of_a_prototype_hrlhlhpdfx02() {
    let f = Folder::with("second-name", &[]);
    let source = "      $set case\n       program-id. pp is prototype.\n       data division.\n       linkage section.\n       01 a pic x(4).\n       procedure division using a.\n       end program pp.\n       program-id. M.\n       environment division.\n       configuration section.\n       repository.\n           program pp.\n       data division.\n       working-storage section.\n       01 x pic x(4) value \"none\".\n       procedure division.\n           call \"OTH\"\n           call pp using x\n           display x\n           stop run.\n       end program M.\n";
    std::fs::write(f.0.join("p.cbl"), format!("{source}{}       program-id. \"pp\".\n       data division.\n       linkage section.\n       01 a pic x(4).\n       procedure division using a.\n           display \"no\"\n           goback.\n       end program \"pp\".\n", program("oth"))).unwrap();
    std::fs::write(f.0.join("in.toml"), "format = 1\n[[calls]]\nprogram = \"PP\"\n[calls.sets]\nX = \"k\"\n").unwrap();
    let (ended, out, errors) = f.both(&["--input=in.toml"], "p.cbl");
    assert_eq!((ended, out.trim_end()), (true, "called\nk"), "{errors}");
}

/// CALLS-1403, 1404: of two programs whose names differ by the letters one has two parameters with one storage (UCA067, HRLHLHDPF602): `check` and `run`
/// name the point of the CALL, the letters where either can be meant, and the storage where only that program has the name.
#[test]
fn check_names_the_point_of_the_program_which_is_found_hrcdrhcdir1r_hrlhlhdpf602() {
    let f = Folder::with("two-storages", &[]);
    for (source, point, other) in [(r#"$set case
program-id. M.
data division.
working-storage section.
01 x pic x(4) value "xxxx".
01 y pic x(4) value "yyyy".
procedure division.
call "SUB" using x y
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
"#, "UCA082", "UCA067"), (r#"$set case
program-id. M.
data division.
working-storage section.
01 x pic x(4) value "xxxx".
01 y pic x(4) value "yyyy".
procedure division.
call "sub" using x y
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
"#, "UCA067", "UCA082")] {
        std::fs::write(f.0.join("m.cbl"), source).unwrap();
        for way in [&["run"][..], &["check", "--json", "--for", "run,compile"]] {
            let o = f.cobaltite(&[way, &["--format", "free", "--dialect", "MF", "m.cbl"]].concat());
            let told = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            // check has the letters under a name of their own.
            let is_told = told.contains(point) || way[0] == "check" && point == "UCA082" && told.contains("run.program.letters");
            assert!(is_told && !told.contains(other) && !told.contains("xxxx"), "{way:?}: {told}");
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
        ("1412", "case", "\"sub\"", word("sub"), "UCA082", "SUB"),
        ("1412", "case", "\"SUB\"", word("sub"), "UCA082", "SUB"),
        ("1412", "case", "\"sUb\"", word("Sub"), "none", ""),
        ("1413", "case", "\"SUB\"", open_and_capitals.clone(), "UCA082", ""),
        ("1413", "case", "\"sub\"", open_and_capitals, "UCA082", "sub"),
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
        ("call \"CBL_THREAD_CREATE\"", "cbl_thread_create", 0),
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

//! `cobaltite test`: the test runner of the Micro Focus Unit Testing Framework (GUID-E3D17BF8 of
//! Visual COBOL 11.0), with the copybook mfunit.cpy which Cobaltite has.

mod native;
mod parallel;

use std::path::PathBuf;
use std::process::Command;

/// A folder for a test, and how the tool is executed there.
struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Place {
        let folder = std::env::temp_dir().join(format!("cobaltite-unit-test-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        Place(folder)
    }

    fn write(&self, name: &str, text: &str) {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    fn has(&self, name: &str) -> bool {
        self.0.join(name).exists()
    }

    /// The exit status, what is displayed, and the messages.
    fn test(&self, arguments: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").arg("test").args(arguments).current_dir(&self.0).output().unwrap();
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
        (out.status.code().unwrap(), text(out.stdout), text(out.stderr))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// As the template of GUID-12770E56: the main entry point goes back, and the test cases are entry
/// points with the prefixes of mfunit.cpy (GUID-E6B7EBE0).
fn suite(procedure: &str) -> String {
    let lines = format!(
        "$set case\nprogram-id. TestCases.\ndata division.\nworking-storage section.\ncopy \"mfunit.cpy\".\n01 n pic 9 value 0.\nprocedure division.\ngoback.\n{procedure}\nend program TestCases.\n"
    );
    lines.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect()
}

const PASSING: &str = "entry MFU-TC-SETUP-PREFIX & \"One\".\nmove 5 to n\ngoback.\n\
entry MFU-TC-PREFIX & \"One\".\nif n not = 5\n  goback returning 1\nend-if\ndisplay \"one\"\ngoback returning MFU-PASS-RETURN-CODE.\n\
entry MFU-TC-TEARDOWN-PREFIX & \"One\".\ndisplay \"teardown\"\ngoback.\n\
entry MFU-TC-PREFIX & \"Two\".\ndisplay n\ngoback returning MFU-PASS-RETURN-CODE.";

/// Without the times, which vary.
fn timeless(report: &str) -> String {
    let times = ["Time taken in ms", "Total execution time"];
    report.lines().map(|l| if times.iter().any(|t| l.trim_start().starts_with(t)) { l.split(':').next().unwrap().to_string() + ": -" } else { l.to_string() }).collect::<Vec<_>>().join("\n")
}

/// GUID-F0EE10E3: the text report; GUID-E6B7EBE0: set-up, test case and teardown, each test case
/// as if the program had not run before (-isolate:true of GUID-E3D17BF8); CBVCEL00_1100_NAUT
/// p. 26: "Overall Result Passed". A test case passes with return code 0 and no routine of failure
/// (GUID-338FFB06, GUID-530BEEE6).
#[test]
fn test_cases_which_pass() {
    let p = Place::new("pass");
    p.write("suite.cbl", &suite(PASSING));
    let (code, out, err) = p.test(&["suite.cbl"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "one\nteardown\nMFUT_One: passed\n0\nMFUT_Two: passed\n2 run, 2 passed, 0 failed, 0 errored\n");
    assert_eq!(
        timeless(&p.read("suite-report.txt")),
        "Cobaltite - cobaltite test\nUnit Testing Framework, interpreted\n\n\
         Options : verbose=true,process=separate,junit=false,printfile=true\nTestsuite filename : suite.cbl\n\n\
         Test case                  : MFUT_One\n Status                    : Completed / Passed\n Time taken in ms          : -\n Return Code               : 000000000\n\n\
         Test case                  : MFUT_Two\n Status                    : Completed / Passed\n Time taken in ms          : -\n Return Code               : 000000000\n\n\
         Test Run Summary\n Overall Result            : Passed\n Tests run                 : 2\n Tests passed              : 2\n Tests failed              : 0\n Tests errored             : 0\n Total execution time      : -"
    );
    // -testcase: the names as the report shows them, as the sections of a test fixture file
    // (GUID-D730F1F8); -verbose:false; -reportfile and -outdir.
    let (code, out, _) = p.test(&["-testcase:MFUT_Two", "-verbose:false", "-reportfile:two.txt", "-outdir:out", "suite.cbl"]);
    assert_eq!((code, out.as_str()), (0, "0\n1 run, 1 passed, 0 failed, 0 errored\n"));
    assert!(p.read("out/two.txt").contains("Options : verbose=false,process=separate,junit=false,printfile=true\n"));
    // The error codes of GUID-C5A44CCA.
    assert_eq!(p.test(&["-testcase:MFUT_Three", "suite.cbl"]).0, 35);
    assert_eq!(p.test(&["-verbose:maybe", "suite.cbl"]).0, 32);
    assert_eq!(p.test(&["missing.cbl"]).0, 34);
    assert_eq!(p.test(&["-report:noprintfile", "-report:junit", "suite.cbl"]).0, 42);
    assert_eq!(p.test(&["-process:single", "suite.cbl"]).0, 42);
    assert_eq!(p.test(&["-isolate:false", "suite.cbl"]).0, 42);
    assert_eq!(p.test(&["-trait:smoke", "suite.cbl"]).0, 42);
    assert_eq!(p.test(&["-testcase:@list.txt", "suite.cbl"]).0, 42);
}

/// `cobaltite test` names the rules which are only assumed as `run` does, by what the suite uses: GOBACK RETURNING gives a number in the order of the
/// machine (HRLHLHPDF804), and DISPLAY of COMP is in no manual (HRLHLHPDF80D). `$set case` settles the names (HRCDRHCDIR1R).
#[test]
fn assumed_rules_are_told_for_a_suite() {
    let p = Place::new("assumed");
    p.write("machine.toml", "format = 1\nname = 'machine'\nextends = ['MF']\n[run]\nbyte-order = 'little-endian'\n");
    let note = "What the program does may depend on rules which are only assumed: ";
    for (options, statement, told) in [
        (&["suite.cbl"][..], "display 'x'", "run.byte-order"),
        (&["suite.cbl"], "display c", "run.byte-order, run.display-numbers"),
        (&["--rules", "machine.toml", "suite.cbl"], "display c", "run.display-numbers"),
        (&["--rules", "machine.toml", "suite.cbl"], "display 'x'", ""),
    ] {
        let source = suite(&format!("entry MFU-TC-PREFIX & \"One\".\n{statement}\ngoback returning MFU-PASS-RETURN-CODE."));
        p.write("suite.cbl", &source.replace("01 n pic 9 value 0.", "01 n pic 9 value 0.\n       01 c pic s9(4) comp value 1."));
        let (code, _, err) = p.test(options);
        let expected = if told.is_empty() { String::new() } else { format!("{note}{told}\n") };
        assert_eq!((code, err.as_str()), (0, expected.as_str()), "{options:?} {statement}");
    }
}

/// `test --java` starts javac and java without the performance file of the JVM, whose warning ("Cannot use file /tmp/hsperfdata_...") would be in the output of the
/// suite. Both show their flags here, as JAVA_TOOL_OPTIONS asks them to.
#[test]
fn a_suite_in_java_has_no_performance_file() {
    let p = Place::new("perf-data");
    p.write("suite.cbl", &suite(PASSING));
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .env_remove("ORACLE_HOME")
        .env("JAVA_TOOL_OPTIONS", "-XX:+PrintFlagsFinal")
        .args(["test", "--java", "-report:noprintfile", "-testcase:MFUT_One", "suite.cbl"])
        .current_dir(&p.0)
        .output()
        .unwrap();
    let shown = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let flags: Vec<&str> = shown.lines().filter(|l| l.split_whitespace().nth(1) == Some("UsePerfData")).collect();
    assert_eq!(flags.len(), 2, "javac and java: {flags:?}");
    assert!(flags.iter().all(|l| l.split_whitespace().nth(3) == Some("false")), "{flags:?}");
}

/// Every JVM which the tool and the tests start is started so: one of many tests at once failed when a JVM wrote that warning into its output.
#[test]
fn every_jvm_is_started_without_a_performance_file() {
    fn sources(folder: &std::path::Path, found: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if !path.ends_with("target") && !path.ends_with("node_modules") {
                    sources(&path, found);
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    sources(&root.join("apps"), &mut files);
    sources(&root.join("crates"), &mut files);
    let (mut count, mut wrong) = (0, Vec::new());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        // The second names are the constants of cobaltite-java's tests/common, which have the option.
        for (program, option, flags) in [("java", "\"-XX:-UsePerfData\"", "JAVA_FLAGS"), ("javac", "\"-J-XX:-UsePerfData\"", "JAVAC_FLAGS")] {
            for (at, start) in text.match_indices(&format!("Command::new(\"{program}\")")) {
                let rest: String = text[at + start.len()..].chars().take(400).collect();
                if rest.starts_with(".arg(\"-version\")") {
                    continue;
                }
                count += 1;
                if !rest.contains(option) && !rest.contains(flags) {
                    wrong.push(format!("{}:{}", file.display(), text[..at].lines().count()));
                }
            }
        }
    }
    // The scripts which write the golden files from the output of java.
    let mut scripts = 0;
    for script in ["golden/regen.sh", "golden-cobol/generate.sh", "golden-parser/regen.sh"] {
        let text = std::fs::read_to_string(root.join("tools").join(script)).unwrap();
        for (number, line) in text.lines().enumerate() {
            let line = line.trim_start();
            let option = if line.starts_with("javac ") {
                " -J-XX:-UsePerfData "
            } else if line.starts_with("java ") || line.starts_with("\"$JAVA\" ") {
                " -XX:-UsePerfData "
            } else {
                continue;
            };
            scripts += 1;
            if !line.contains(option) {
                wrong.push(format!("tools/{script}:{}", number + 1));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(count > 40, "{count}");
    assert_eq!(scripts, 7);
}

/// The JUnit report of GUID-8BC34B95: a file TEST-<package-name>-<test-case-name>.xml for each test
/// case (GUID-E3D17BF8), and an error element for a test case which errored (GUID-C5A44CCA: 1, one
/// or more errors).
#[test]
fn junit_reports() {
    let p = Place::new("junit");
    p.write("suite.cbl", &suite(&format!("{PASSING}\nentry MFU-TC-PREFIX & \"Bad\".\ncall \"NoSuchProgram\"\ngoback.")));
    let (code, _, _) = p.test(&["-report:junit", "-report:noprintfile", "-junit-packname:pkg", "suite.cbl"]);
    assert_eq!(code, 1);
    assert!(!p.has("suite-report.txt"));
    let one = p.read("TEST-pkg-MFUT_One.xml");
    assert!(one.starts_with("<?xml version=\"1.0\"?>\n<testsuite name=\"MFUT_One\" time=\"0000000000000000000000000000000000."), "{one}");
    assert!(one.contains("skipped=\"0\" errors=\"0\" failures=\"0\" tests=\"1\">\n  <testcase name=\"MFUT_One\" time=\"") && one.ends_with("classname=\"MFUT_One\">\n  </testcase>\n</testsuite>\n"), "{one}");
    let bad = p.read("TEST-pkg-MFUT_Bad.xml");
    assert!(bad.contains("errors=\"1\" failures=\"0\" tests=\"1\">") && bad.contains("    <error message=\""), "{bad}");
    let report = p.test(&["suite.cbl"]);
    assert_eq!(report.0, 1);
    let text = p.read("suite-report.txt");
    assert!(text.contains("Test case                  : MFUT_Bad\n Status                    : Errored\n"), "{text}");
    assert!(text.contains(" Fail message count        : 000000000\n\nTest Run Summary\n Overall Result            : Failed\n Tests run                 : 3\n Tests passed              : 2\n Tests failed              : 0\n Tests errored             : 1\n"), "{text}");
}

/// GUID-338FFB06: a test case fails with a return code which is not 0, or after MFU_ASSERT_FAIL.
/// How the reports tell it no page shows, so they are refused; without them it is told.
#[test]
fn test_cases_which_fail() {
    let p = Place::new("fail");
    let failing = "entry MFU-TC-PREFIX & \"Code\".\ngoback returning 4.\n\
                   entry MFU-TC-PREFIX & \"Asserts\".\ncall MFU-ASSERT-FAIL-Z using\n  by reference z\"Condition 6 has failed.\"\ngoback.";
    p.write("suite.cbl", &suite(failing));
    let (code, out, _) = p.test(&["-report:noprintfile", "suite.cbl"]);
    assert_eq!((code, out.as_str()), (1, "MFUT_Code: failed\n  RETURN-CODE 4\nMFUT_Asserts: failed\n  Condition 6 has failed.\n2 run, 0 passed, 2 failed, 0 errored\n"));
    let (code, _, err) = p.test(&["suite.cbl"]);
    assert_eq!(code, 42);
    assert!(err.contains("MFUT_Code: not supported: the Status line of the text report of a test case which failed"), "{err}");
    // -ignore-return-code:true (GUID-E3D17BF8).
    let (code, out, _) = p.test(&["-ignore-return-code", "-testcase:MFUT_Code", "suite.cbl"]);
    assert_eq!((code, out.as_str()), (0, "MFUT_Code: passed\n1 run, 1 passed, 0 failed, 0 errored\n"));
    assert!(p.read("suite-report.txt").contains(" Return Code               : 000000004\n"));
}

/// What `cobaltite test` does not run: metadata and data-driven tests (GUID-E6B7EBE0), STOP RUN.
#[test]
fn test_suites_which_are_refused() {
    let p = Place::new("refused");
    p.write("meta.cbl", &suite("entry MFU-TC-METADATA-SETUP-PREFIX & \"One\".\ngoback.\nentry MFU-TC-PREFIX & \"One\".\ngoback."));
    let (code, _, err) = p.test(&["meta.cbl"]);
    assert_eq!(code, 42);
    assert!(err.contains("not supported: ENTRY MFUM_One, the metadata of a test case (GUID-E6B7EBE0)"), "{err}");
    p.write("stop.cbl", &suite("entry MFU-TC-PREFIX & \"One\".\nstop run."));
    let (code, _, err) = p.test(&["stop.cbl"]);
    assert_eq!(code, 42);
    assert!(err.contains("MFUT_One: not supported: STOP RUN in ENTRY MFUT_One"), "{err}");
    // The teardown gives the RETURN-CODE which the test case left (HRLHLHCLANU020), unlike GIVING
    // of GOBACK, which is only of the call (HRLHLHPDF907); what the runner does with one which is
    // not 0 no page tells.
    p.write("teardown.cbl", &suite("entry MFU-TC-PREFIX & \"One\".\nmove 4 to return-code\ngoback.\nentry MFU-TC-TEARDOWN-PREFIX & \"One\".\ngoback."));
    let (code, _, err) = p.test(&["-report:noprintfile", "teardown.cbl"]);
    assert_eq!(code, 42);
    assert!(err.contains("MFUT_One: not supported: RETURN-CODE 4 of ENTRY MFUE_One;"), "{err}");
    p.write("none.cbl", &suite("entry \"Other\".\ngoback."));
    assert_eq!(p.test(&["none.cbl"]).0, 35);
    // Without -outdir the reports are where the tests were run by GUID-E3D17BF8, and where the test
    // suite is by GUID-F0EE10E3 (in Japanese of 11.0 and in English of 9.0): a suite in another
    // folder is refused, also when there is no report.
    p.write("sub/one.cbl", &suite("entry MFU-TC-PREFIX & \"One\".\ngoback."));
    let (code, _, err) = p.test(&["sub/one.cbl"]);
    assert_eq!(code, 42);
    assert!(err.contains("not supported: sub/one.cbl is not in the current folder, and without -outdir one page puts the reports where the tests were run (GUID-E3D17BF8) and another where the test suite is (GUID-F0EE10E3)"), "{err}");
    assert!(!p.has("one-report.txt") && !p.has("sub/one-report.txt"));
    assert_eq!(p.test(&["-outdir:.", "sub/one.cbl"]).0, 0);
    assert!(p.has("one-report.txt"));
    assert_eq!(p.test(&["-report:noprintfile", "sub/one.cbl"]).0, 0);
    // [MF] CHAIN is not executed in a test run of `cobaltite test` in this slice (D3): the run stops at the statement.
    let message = "not supported: CHAIN in a test run of cobaltite test is not yet executed: no page tells what the MFUnit runner does with CHAIN";
    p.write("chain.cbl", &suite("entry MFU-TC-PREFIX & \"One\".\nchain \"X\".\ngoback returning MFU-PASS-RETURN-CODE."));
    let (code, _, err) = p.test(&["-report:noprintfile", "chain.cbl"]);
    assert_eq!(code, 42);
    assert!(err.contains(message), "{err}");
    if let Ok(options) = native::options() {
        let mut args = vec!["--compiled", "-report:noprintfile"];
        args.extend(options.iter().map(String::as_str));
        args.push("chain.cbl");
        let (code, _, err) = p.test(&args);
        assert_eq!(code, 42, "{err}");
        assert!(err.contains(message), "{err}");
    }
}

/// `cobaltite test --compiled`: the test suite is compiled, and each test case runs as a process of
/// its own, as -process:separate, the default of GUID-E3D17BF8, has it ("the parent test runner
/// process can log errors and continue with the test run in the event of a test case failure").
/// What comes of it is what comes of the interpreter: the output, the messages, the exit code
/// (GUID-C5A44CCA) and the text report (GUID-F0EE10E3), but for the line which tells how it ran.
/// The unit test routines are those of GUID-4F11D926, GUID-7412461D, GUID-E42A30E9 and
/// GUID-655B7E7E; MFU_GET_FILE (GUID-232346CA) is refused as in the interpreter. With `--java` the
/// suite is translated to Java, and each test case runs in a JVM of its own, with the same
/// outcome and messages, which tell where an error happened as the interpreter does.
#[test]
fn test_suites_do_the_same_compiled_and_in_java() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let routines = "entry MFU-TC-PREFIX & \"Routines\".\n\
                    call \"MFU_ASSERT_FAIL\" using\n    by reference \"Condition 4 has failed.\"\n    by value 23\nend-call\n\
                    call MFU-ASSERT-FAIL-Z using\n  by reference z\"Condition 6 has failed.\"\n\
                    move 3 to n\ncall \"MFUFMSG\" using by reference \"Too short.\" by value n\n\
                    call \"MFUFMSGZ\" using by reference z\"Z\"\ngoback.";
    let suites: &[(&str, String, &[&str])] = &[
        ("pass", PASSING.to_string(), &[]),
        ("fail", format!("entry MFU-TC-PREFIX & \"Code\".\ngoback returning 4.\n{routines}"), &["-report:noprintfile"]),
        ("fail-report", format!("entry MFU-TC-PREFIX & \"Code\".\ngoback returning 4.\n{routines}"), &[]),
        ("ignored", "entry MFU-TC-PREFIX & \"Code\".\ngoback returning 4.".to_string(), &["-ignore-return-code"]),
        ("errored", format!("{PASSING}\nentry MFU-TC-PREFIX & \"Bad\".\ncall \"NoSuchProgram\"\ngoback."), &[]),
        ("length", "entry MFU-TC-PREFIX & \"One\".\ncall \"MFU_ASSERT_FAIL\" using by reference \"abcd\" by value 5\ngoback.".to_string(), &[]),
        ("no-null", "entry MFU-TC-PREFIX & \"One\".\ncall \"MFU_ASSERT_FAIL_Z\" using by reference \"abcd\"\ngoback.".to_string(), &[]),
        ("count", "entry MFU-TC-PREFIX & \"One\".\ncall \"MFU_ASSERT_FAIL\" using by reference \"abcd\"\ngoback.".to_string(), &[]),
        ("get-file", "entry MFU-TC-PREFIX & \"One\".\ncall \"MFU_GET_FILE\" using by reference \"abcd\"\ngoback.".to_string(), &[]),
        ("stop", "entry MFU-TC-PREFIX & \"One\".\nstop run.".to_string(), &[]),
        ("teardown", "entry MFU-TC-PREFIX & \"One\".\nmove 4 to return-code\ngoback.\nentry MFU-TC-TEARDOWN-PREFIX & \"One\".\ngoback.".to_string(), &["-report:noprintfile"]),
    ];
    let p = Place::new("compiled");
    for (name, procedure, _) in suites {
        // For what comes below, which runs them again in this folder.
        p.write(&format!("{name}.cbl"), &suite(procedure));
    }
    // Each suite in its own folder, each way of running it one after the other; the suites run at
    // once, and what each came to is compared in the order of the suites, as before.
    let ran_all = parallel::each(suites, || (), |_, (name, procedure, arguments)| {
        let mut ran = Vec::new();
        for how in ["interpreted", "compiled", "in Java"] {
            let place = Place::new(&format!("compiled-{name}-{}", how.replace(' ', "_")));
            let file = format!("{name}.cbl");
            place.write(&file, &suite(procedure));
            let mut all: Vec<&str> = arguments.to_vec();
            match how {
                "compiled" => {
                    all.push("--compiled");
                    all.extend(options.iter().map(String::as_str));
                }
                "in Java" => all.push("--java"),
                _ => {}
            }
            all.push(&file);
            let (code, out, err) = place.test(&all);
            let report_file = format!("{name}-report.txt");
            let report = place.has(&report_file).then(|| timeless(&place.read(&report_file)).replace(&format!("Unit Testing Framework, {how}"), "Unit Testing Framework, interpreted"));
            ran.push((code, out, err, report));
        }
        ran
    });
    for ((name, _, _), ran) in suites.iter().zip(ran_all) {
        assert_eq!(ran[1], ran[0], "{name}, compiled");
        if *name == "errored" {
            // A CALL of a program which is not given ends the run in Java as in the interpreter; the
            // translation notes it, as a description of the input could tell of the program.
            let (code, out, err, report) = &ran[2];
            assert_eq!((code, out, report), (&ran[0].0, &ran[0].1, &ran[0].3), "{name}, in Java");
            let note = "errored.cbl:25:8: note: CALL of NoSuchProgram, which is not among the given programs, does what cobaltite run does";
            assert!(err.starts_with(ran[0].2.as_str()) && err.contains(note), "{err}");
        } else {
            assert_eq!(ran[2], ran[0], "{name}, in Java");
        }
    }
    // What each came to, which the interpreter's tests tell more of.
    let code = |name: &str| p.test(&["--compiled", "-report:noprintfile", options[0].as_str(), options[1].as_str(), options[2].as_str(), options[3].as_str(), &format!("{name}.cbl")]);
    let (status, out, _) = code("fail");
    assert_eq!(
        (status, out.as_str()),
        (1, "MFUT_Code: failed\n  RETURN-CODE 4\nMFUT_Routines: failed\n  Condition 4 has failed.\n  Condition 6 has failed.\n  Too\n  Z\n2 run, 0 passed, 2 failed, 0 errored\n")
    );
    let (status, out, _) = code("length");
    assert_eq!(status, 1);
    assert!(out.contains(": the length 5 is more than the 4 bytes of "), "{out}");
    let (status, _, err) = code("get-file");
    assert_eq!(status, 42);
    assert!(err.contains("not supported: CALL \"MFU_GET_FILE\", which loads a file for data-driven tests"), "{err}");
    // Options of compile which test takes only with --compiled.
    assert_eq!(p.test(&[options[0].as_str(), options[1].as_str(), "pass.cbl"]).0, 32);
    assert_eq!(p.test(&["--compiled", "-o", "x", "pass.cbl"]).0, 32);
}

/// The suite is running while a test case is: an entryCallback (clentr08) for it ends the test case as in the interpreter, in Java too
/// (CALL, HRLHLHPDF804; entry points as test cases, GUID-E6B7EBE0). calls-504.
#[test]
fn a_suite_which_the_class_library_enters_again_hrlhlhpdf804_guid_e6b7ebe0() {
    let classes = "ooctrl(-w)\n       program-id. TestCases.\n       environment division.\n       object section.\n       class-control.\n           \
                   entryCallback is class \"entrycll\".";
    let text = suite("entry MFU-TC-PREFIX & \"One\".\ndisplay \"one\"\ninvoke entryCallback \"new\" using \"TestCases\" returning e\n\
                      invoke e \"invoke\"\ndisplay \"not here\"\ngoback.");
    let text = text.replacen("$set case\n       program-id. TestCases.", &format!("$set case {classes}"), 1).replacen("01 n pic 9 value 0.", "01 n pic 9 value 0.\n       01 e object reference.", 1);
    let p = Place::new("entered-again");
    p.write("suite.cbl", &text);
    let ran = p.test(&["-report:noprintfile", "suite.cbl"]);
    assert_eq!(ran.0, 1, "{ran:?}");
    assert!(ran.1.starts_with("one\nMFUT_One: errored\n") && ran.1.contains(": TestCases is called again before it came back, but it is not RECURSIVE\n"), "{ran:?}");
    let java = p.test(&["--java", "-report:noprintfile", "suite.cbl"]);
    assert_eq!((java.0, java.1), (ran.0, ran.1));
}

/// UDI016 in the length of the message of MFUFMSG and MFU_ASSERT_FAIL (GUID-7412461D, GUID-4F11D926), an item of COMP with
/// COMP"UNPACKED" BY VALUE which has a byte that is neither a digit nor its sign (zms1742952256573): the test case ends
/// there, compiled as in the interpreter, at the default level and at one which asks for more.
#[test]
fn length_of_a_message_comp_unpacked_not_valid_udi016_guid_7412461d() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let procedure = "entry MFU-TC-PREFIX & \"One\".\ncall \"MFUFMSG\" using by reference \"abcd\" by value len\ndisplay \"READ\"\nmove x\"0000001F\" to g\n\
                     call \"MFUFMSG\" using by reference \"abcd\" by value len\ndisplay \"NOT HERE\"\ngoback.";
    let text = suite(procedure).replacen("$set case", "$set case comp\"unpacked\"", 1).replacen("01 n pic 9 value 0.", "01 g.\n          05 len pic 9(4) comp value 2.\n       01 n pic 9 value 0.", 1);
    let p = Place::new("comp-unpacked");
    p.write("one.cbl", &text);
    for level in [&[][..], &["--unspecified", "unguaranteed"]] {
        let run = |more: &[&str]| p.test(&[level, more, &["-report:noprintfile", "one.cbl"]].concat());
        let ran = run(&[]);
        let mut compiled = vec!["--compiled"];
        compiled.extend(options.iter().map(String::as_str));
        assert_eq!(run(&compiled), ran, "{level:?}");
        let told = format!("{}{}", ran.1, ran.2);
        assert!(ran.0 != 0 && told.contains("READ") && !told.contains("NOT HERE"), "{ran:?}");
        assert!(told.contains("not supported: reading a COMP item with COMP\"UNPACKED\" of Micro Focus which has the byte X\"1F\"") && told.contains("(UDI016 "), "{ran:?}");
        assert_eq!(told.contains("; unguaranteed was asked, but no choice is recorded;"), !level.is_empty(), "{ran:?}");
    }
}

/// MLM-131, MLM-132 and MLM-139 of design/cases/mf-library-memory.tsv: the routines for unit tests need the bytes of the message which they
/// read, up to the length (GUID-4F11D926, GUID-7412461D) or to x"00" (GUID-E42A30E9, GUID-655B7E7E), and the length whole; what CBL_ALLOC_MEM
/// gave (HRCLRHCALL1B), and the details of a missing file after CBL_CHECK_FILE_EXIST (HRCLRHCALL1I), are not known; the buffer after flags 128
/// of CBL_READ_FILE is as before (HRCLRHCALL3K, MLB-020). In all three ways. The suite is a called
/// program, whose record of LINKAGE Java keeps only with STICKY-LINKAGE (HRCDRHCDIR6S).
#[test]
fn messages_in_memory_which_is_not_filled_hrclrhcall1b_guid_4f11d926() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let memory = "call \"CBL_ALLOC_MEM\" using p by value 64 0\nset address of g to p\nmove \"abcd\" to a(1:4)\n";
    let size = "call \"CBL_CREATE_FILE\" using nm acc z z h\nmove 4 to blen\nmove 128 to z\ncall \"CBL_READ_FILE\" using h off cnt z buf\nmove 0 to z\ncall \"CBL_CLOSE_FILE\" using h\n";
    let details = "call \"CBL_CHECK_FILE_EXIST\" using \"none\" buf\n";
    let unknown = "memory of CBL_ALLOC_MEM which nothing was put into (HRCLRHCALL1B)";
    let cases: [(&str, &str, &str, Result<&str, &str>); 12] = [
        ("Four", memory, "\"MFU_ASSERT_FAIL\" using by reference a by value 4", Ok("abcd")),
        ("Five", memory, "\"MFU_ASSERT_FAIL\" using by reference a by value 5", Err(unknown)),
        ("Length", memory, "\"MFU_ASSERT_FAIL\" using by reference a by value len", Err(unknown)),
        ("Msg", memory, "\"MFUFMSG\" using by reference a by value 4", Ok("abcd")),
        ("MsgFive", memory, "\"MFUFMSG\" using by reference a by value 5", Err(unknown)),
        ("MsgLength", memory, "\"MFUFMSG\" using by reference a by value len", Err(unknown)),
        ("Null", memory, "\"MFU_ASSERT_FAIL_Z\" using by reference a", Ok("abcd")),
        ("NoNull", memory, "\"MFU_ASSERT_FAIL_Z\" using by reference a", Err(unknown)),
        ("MsgNull", memory, "\"MFUFMSGZ\" using by reference a", Ok("abcd")),
        ("MsgNoNull", memory, "\"MFUFMSGZ\" using by reference a", Err(unknown)),
        ("Kept", size, "\"MFU_ASSERT_FAIL\" using by reference \"abcd\" by value blen", Ok("abcd")),
        ("MsgKept", size, "\"MFUFMSG\" using by reference \"abcd\" by value blen", Ok("abcd")),
    ];
    // A point which is refused ends the suite, so each of these is one of its own.
    let refused = [("Details", "MFU_ASSERT_FAIL"), ("MsgDetails", "MFUFMSG")].map(|(name, routine)| (name, format!("\"{routine}\" using by reference \"abcd\" by value blen")));
    let entry = |(name, before, call, ends): &(&str, &str, &str, Result<&str, &str>)| {
        let null = if ends.is_ok() && name.ends_with("Null") { "move x\"00\" to a(5:1)\n" } else { "" };
        format!("entry MFU-TC-PREFIX & \"{name}\".\n{before}{null}call {call}\ngoback.\n")
    };
    let data = "01 p pointer.\n       01 nm pic x(20) value \"a.dat\".\n       01 acc pic x comp-x value 3.\n       01 z pic x comp-x value 0.\n       \
                01 h pic x(4) comp-5 value 0.\n       01 off pic x(8) comp-x value 0.\n       01 cnt pic x(4) comp-x value 4.\n       01 buf.\n       \
                03 blen pic x(4) comp-5.\n       03 pic x(12).\n       linkage section.\n       01 g.\n       03 a pic x(32).\n       03 len pic x(4) comp-5.";
    let whole = |entries: &str| suite(entries).replacen("$set case", "$set case sticky-linkage\"2\"", 1).replacen("01 n pic 9 value 0.", data, 1);
    let p = Place::new("messages-in-memory");
    p.write("suite.cbl", &whole(&cases.iter().map(entry).collect::<String>()));
    for (name, call) in &refused {
        p.write(&format!("{name}.cbl"), &whole(&entry(&(name, details, call, Err("")))));
    }
    let mut compiled = vec!["--compiled"];
    compiled.extend(options.iter().map(String::as_str));
    for how in [&[][..], &compiled, &["--java"]] {
        for (name, _) in &refused {
            let (code, out, err) = p.test(&[how, &["-report:noprintfile", &format!("{name}.cbl")]].concat());
            let told = format!("{out}{err}");
            assert!(code == 42 && told.contains(&format!("MFUT_{name}: ")) && told.contains("CBL_CHECK_FILE_EXIST") && told.contains("(UCA059 "), "{name}, {how:?}: {code} {told}");
        }
        let (code, out, err) = p.test(&[how, &["-report:noprintfile", "suite.cbl"]].concat());
        // What is told of a test case: the lines up to that of the next one.
        let mut told: Vec<(String, String)> = Vec::new();
        for line in out.lines() {
            match line.strip_prefix("MFUT_") {
                Some(first) => told.push((first.to_string(), String::new())),
                None => told.iter_mut().last().into_iter().for_each(|t| t.1 += line),
            }
        }
        assert_eq!((code, told.len()), (1, cases.len()), "{how:?}: {out}\n{err}");
        for ((name, _, _, ends), (first, rest)) in cases.iter().zip(&told) {
            let is_right = match ends {
                Ok(message) => *first == format!("{name}: failed") && rest.trim().starts_with(message),
                Err(why) => *first == format!("{name}: errored") && rest.contains(why),
            };
            assert!(is_right, "{name}, {how:?}: {out}\n{err}");
        }
    }
}

/// UCA040: the routines for unit tests give no value back (GUID-4F11D926 MFU_ASSERT_FAIL, GUID-E42A30E9 MFU_ASSERT_FAIL_Z,
/// GUID-7412461D MFUFMSG, GUID-655B7E7E MFUFMSGZ), and "It is an error to specify the GIVING phrase for a called program that
/// does not return a value" (HRLHLHPDF804): with an item after RETURNING the test case ends at the CALL, before the routine
/// does anything, compiled and in Java as in the interpreter. `unguaranteed` runs it with the warning in all three.
#[test]
fn returning_of_a_unit_test_routine_uca040_hrlhlhpdf804_guid_4f11d926_guid_e42a30e9_guid_7412461d_guid_655b7e7e() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let routines = [("MFU_ASSERT_FAIL", "\"Bad\"\n  by value 3"), ("MFU_ASSERT_FAIL_Z", "z\"Bad\""), ("MFUFMSG", "\"Bad\"\n  by value 3"), ("MFUFMSGZ", "z\"Bad\"")];
    let mut compile = vec!["--compiled"];
    compile.extend(options.iter().map(String::as_str));
    let wrong: Vec<String> = parallel::each(&routines, || (), |_, (name, message)| {
        let mut wrong = Vec::new();
        let p = Place::new(&format!("returning-{name}"));
        p.write("one.cbl", &suite(&format!("entry MFU-TC-PREFIX & \"One\".\ndisplay \"start\"\ncall \"{name}\" using\n  by reference {message}\n  returning n\ngoback.")));
        let run = |level: &[&str], more: &[&str]| p.test(&[level, more, &["-report:noprintfile", "one.cbl"]].concat());
        for level in [&[][..], &["--unspecified", "measured"]] {
            let ran = run(level, &[]);
            for how in [&compile[..], &["--java"]] {
                let other = run(level, how);
                if other != ran {
                    wrong.push(format!("{name} {level:?} {}: {other:?}\ninterpreted: {ran:?}", how[0]));
                }
            }
            let place = format!("not supported: n after RETURNING of CALL {name:?}, a routine of the run-time system, which gives no value back: ");
            let is_right = ran.0 != 0 && ran.1 == "start\n" && ran.2.to_uppercase().contains(&place.to_uppercase()) && ran.2.contains("(UCA040 unspecified.calls.returning-from-run-time-routine-mf, undefined: ");
            if !is_right || ran.2.contains("measured was asked") == level.is_empty() {
                wrong.push(format!("{name} {level:?}: {ran:?}"));
            }
        }
        let accepted = ["--unspecified", "UCA040=unguaranteed"];
        let ran = run(&accepted, &[]);
        if ran.0 != 1 || !ran.1.starts_with("start\nMFUT_One: failed\n  Bad\n") || !ran.2.contains("warning: UCA040 ") {
            wrong.push(format!("{name} accepted: {ran:?}"));
        }
        for how in [&compile[..], &["--java"]] {
            let other = run(&accepted, how);
            if other != ran {
                wrong.push(format!("{name} accepted, {}: {other:?}\ninterpreted: {ran:?}", how[0]));
            }
        }
        // With --json the interpreter tells the point in `unspecified` of the test case, with its place; what a process of
        // its own wrote is in `errors`, and `unspecified` is null.
        for (how, in_errors) in [(&[][..], false), (&compile[..], true), (&["--java"][..], true)] {
            let (_, out, errors) = run(&accepted, &[how, &["--json"]].concat());
            let document = serde_json::from_str::<serde_json::Value>(&out).unwrap_or_default();
            let case = &document["cases"][0];
            let points = &case["unspecified"];
            let is_told = if in_errors {
                points.is_null()
            } else {
                points.as_array().is_some_and(|p| p.len() == 1)
                    && points[0]["id"] == "UCA040"
                    && points[0]["name"] == "unspecified.calls.returning-from-run-time-routine-mf"
                    && points[0]["level"] == "unguaranteed"
                    && points[0]["count"] == 1
                    && points[0]["position"]["file"] == "one.cbl"
                    && points[0]["position"]["line"].as_u64().is_some()
            };
            if !is_told || case["errors"].as_str().map(|e| e.contains("warning: UCA040 ")) != Some(in_errors) || errors.contains("UCA040") {
                wrong.push(format!("{name} accepted, {how:?} --json: {out}\n{errors}"));
            }
        }
        // Refused, the point is the `id` of the error or ends the run without a document, and is not in the list.
        let (_, out, _) = run(&[], &["--json"]);
        let case = serde_json::from_str::<serde_json::Value>(&out).unwrap_or_default()["cases"][0].clone();
        if !out.is_empty() && case["unspecified"] != serde_json::json!([]) {
            wrong.push(format!("{name} refused, --json: {out}"));
        }
        wrong
    }).into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// UCA040 accepted, in a test case which reaches it with a routine of SQLLIB (Pro*COBOL Programmer's Guide 10.2, A-2) and with
/// one for unit tests (GUID-655B7E7E): one warning, with how often it was reached, interpreted, compiled and in Java. The
/// same where the second of them ends the run with an error, as its message has no null (GUID-655B7E7E).
#[test]
fn warning_uca040_of_two_kinds_of_routines_is_told_once_guid_655b7e7e_a_2() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let mut compile = vec!["--compiled"];
    compile.extend(options.iter().map(String::as_str));
    let p = Place::new("returning-two-kinds");
    for (name, message, outcome) in [("fails", "z\"Bad\"", "start\nMFUT_One: failed\n  Bad\n"), ("ends", "\"Bad\"", "start\nMFUT_One: errored\n")] {
        let file = format!("{name}.cbl");
        let calls = format!("entry MFU-TC-PREFIX & \"One\".\ndisplay \"start\"\ncall \"SQLPRC\" using len pre sca returning n\ncall \"MFUFMSGZ\" using\n  by reference {message}\n  returning n\ngoback.");
        let data = "       01 len pic s9(9) comp value 1794.\n       01 pre pic s9(9) comp.\n       01 sca pic s9(9) comp.\n       procedure division.\n";
        p.write(&file, &suite(&calls).replace("       procedure division.\n", data));
        let run = |how: &[&str]| p.test(&[&["--sql", "oracle", "--unspecified", "UCA040=unguaranteed"][..], how, &["-report:noprintfile", file.as_str()]].concat());
        let ran = run(&[]);
        assert!(ran.0 == 1 && ran.1.starts_with(outcome), "{name}: {ran:?}");
        let warnings: Vec<&str> = ran.2.lines().filter(|l| l.contains("warning: UCA040 ")).collect();
        assert!(warnings.len() == 1 && warnings[0].ends_with(" (reached 2 times)"), "{name}: {ran:?}");
        for how in [&compile[..], &["--java"]] {
            assert_eq!(run(how), ran, "{name} {}", how[0]);
        }
    }
}

/// The statements of DISPLAY and CALL in the file of coverage, by session, as `session line count`.
fn counted(file: &str) -> Vec<String> {
    let all: serde_json::Value = serde_json::from_str(file).unwrap();
    assert_eq!(all["format"], "cobaltite-coverage");
    let mut shown = Vec::new();
    for p in all["programs"].as_array().unwrap() {
        for s in p["statements"].as_array().unwrap() {
            if ["displayStatement", "callStatement"].contains(&s["kind"].as_str().unwrap()) {
                shown.push(format!("{} {} {}", p["session"].as_str().unwrap_or("-"), s["position"]["line"], s["count"]));
            }
        }
    }
    shown
}

/// COV-044: with the agent of JaCoCo and `-Dcobaltite.record` each test case of a suite in Java leaves a whole record, also one which fails by a
/// run-time error, as the driver of the suite gives its errors to the record. The folder of the classes is gone after the suite, and what
/// `classdumpdir` keeps has no text, so only what was executed is told.
#[test]
fn records_of_test_cases_in_java() {
    let lib = std::env::var_os("JACOCO_LIB").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join("jacoco/lib")));
    let Some(lib) = lib.filter(|l| l.join("jacocoagent.jar").is_file()) else { return eprintln!("Skipped: jacocoagent.jar is not in JACOCO_LIB or ~/jacoco/lib.") };
    let p = Place::new("java-record");
    let bad = "\nentry MFU-TC-PREFIX & \"Bad\".\ncall \"NoSuchProgram\"\ngoback.";
    p.write("suite.cbl", &suite(&format!("{PASSING}{bad}")));
    let agent = format!("-javaagent:{}=destfile={},classdumpdir={}", lib.join("jacocoagent.jar").display(), p.0.join("j.exec").display(), p.0.join("dumped").display());
    let options = format!("{agent} -Dcobaltite.record={}", p.0.join("r.txt").display());
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").env("JAVA_TOOL_OPTIONS", options).args(["test", "--java", "-report:noprintfile", "suite.cbl"]).current_dir(&p.0).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stderr));
    let record = p.read("r.txt");
    let runs: Vec<&str> = record.lines().filter(|l| l.starts_with("run ")).collect();
    // javac is a JVM with these options too, but does not load the runtime.
    assert_eq!(runs.len(), 3, "{record}");
    assert!(runs.iter().all(|r| r.split(' ').nth(2) == Some("whole")), "{record}");
    let report = Command::new("java").arg("-XX:-UsePerfData").arg("-jar").arg(lib.join("jacococli.jar")).args(["report", "j.exec", "--classfiles", "dumped", "--xml", "j.xml"]).current_dir(&p.0).output().unwrap();
    assert!(report.status.success(), "{}", String::from_utf8_lossy(&report.stderr));
    let told = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["coverage", "jacoco", "j.xml", "dumped", "--record", "r.txt", "-o", "java.json", "--dialect", "MF", "--preprocess", "suite.cbl"]).current_dir(&p.0).output().unwrap();
    let said = String::from_utf8_lossy(&told.stderr);
    assert!(told.status.success() && said.contains(".java, as cobaltite java --classes writes it, is not beside"), "{said}");
    let counts: Vec<u64> = p.read("java.json").lines().filter_map(|l| l.trim().strip_prefix("\"count\": ")?.trim_end_matches(',').parse().ok()).collect();
    assert!(!counts.is_empty() && counts.iter().all(|n| *n == 1), "{counts:?}");
}

/// `cobaltite test --coverage[=<file>]` and `COBALTITE_COVERAGE`, Cobaltite's own (docs/execution/coverage.md,
/// "Unit tests"): each test case is counted alone, in the session of its name, as each runs as if
/// in a process of its own (-process:separate and -isolate:true, GUID-E3D17BF8); the program and
/// the set-up, test case and teardown entry points of GUID-E6B7EBE0 are counted, also when the test
/// case errored. Compiled, the runtime writes the same file; in Java JaCoCo counts.
#[test]
fn test_cases_count_coverage() {
    let p = Place::new("coverage");
    let bad = "\nentry MFU-TC-PREFIX & \"Bad\".\ncall \"NoSuchProgram\"\ngoback.";
    p.write("suite.cbl", &suite(&format!("{PASSING}{bad}")));
    let (code, out, err) = p.test(&["--coverage=cov.json", "-report:noprintfile", "-verbose:false", "suite.cbl"]);
    assert_eq!((code, out.as_str()), (1, "one\nteardown\n0\n3 run, 2 passed, 0 failed, 1 errored\n"), "{err}");
    let interpreted = p.read("cov.json");
    // Line 16 is the DISPLAY of MFUT_One, 19 that of its teardown, 22 that of MFUT_Two, 25 the CALL
    // of MFUT_Bad.
    let expected = [
        "MFUT_One 16 1", "MFUT_One 19 1", "MFUT_One 22 0", "MFUT_One 25 0",
        "MFUT_Two 16 0", "MFUT_Two 19 0", "MFUT_Two 22 1", "MFUT_Two 25 0",
        "MFUT_Bad 16 0", "MFUT_Bad 19 0", "MFUT_Bad 22 0", "MFUT_Bad 25 1",
    ];
    assert_eq!(counted(&interpreted), expected);
    // A test case alone, with the report of coverage: lines of the source which it executed.
    let report = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(["coverage", "report", "--format", "lcov", "--session", "MFUT_Two", "cov.json"]).current_dir(&p.0).output().unwrap();
    let lcov = String::from_utf8(report.stdout).unwrap();
    assert!(lcov.contains("DA:22,1") && lcov.contains("DA:16,0"), "{lcov}");
    // Counts are added, as with `run --coverage`; COBALTITE_COVERAGE names the file and a session,
    // before the name of the test case, and append=false makes the file again at the first.
    let (code, _, _) = p.test(&["--coverage=cov.json", "-report:noprintfile", "suite.cbl"]);
    assert_eq!(code, 1);
    assert!(counted(&p.read("cov.json")).contains(&"MFUT_One 16 2".to_string()));
    let with_env = |options: &str, arguments: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").arg("test").args(arguments).env("COBALTITE_COVERAGE", options).current_dir(&p.0).output().unwrap();
        (out.status.code().unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    for _ in 0..2 {
        assert_eq!(with_env("destfile=env.json,append=false,sessionid=ci", &["-report:noprintfile", "suite.cbl"]).0, 1);
    }
    assert_eq!(counted(&p.read("env.json")), expected.map(|e| format!("ci/{e}")));
    // What test does not do with it.
    let (code, _, err) = p.test(&["--java", "--coverage", "-report:noprintfile", "suite.cbl"]);
    assert_eq!(code, 32, "{err}");
    assert!(err.contains("test --java takes no --coverage"), "{err}");
    let (code, err) = with_env("destfile=t.json,output=tcpserver", &["-report:noprintfile", "suite.cbl"]);
    assert_eq!(code, 32, "{err}");
    assert!(err.contains("output= of COBALTITE_COVERAGE is for run"), "{err}");
    let (code, err) = with_env("destfile=j.json", &["--java", "-report:noprintfile", "suite.cbl"]);
    assert_eq!(code, 32, "{err}");
    assert!(err.contains("test --java does not count with COBALTITE_COVERAGE"), "{err}");
    assert!(!p.has("j.json"));
    let (code, _, err) = p.test(&["--coverage=a,b.json", "-report:noprintfile", "suite.cbl"]);
    assert_eq!(code, 32, "{err}");
    assert!(err.contains("the file of coverage of test has no comma"), "{err}");
    assert!(!p.has("a,b.json"));
    // Compiled, each test case is a process of its own, whose runtime adds its counts to the
    // same file, with the same ids, positions, hash and sessions.
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let mut arguments = vec!["--compiled", "--coverage=compiled.json", "-report:noprintfile", "-verbose:false"];
    arguments.extend(options.iter().map(String::as_str));
    arguments.push("suite.cbl");
    let (code, out, err) = p.test(&arguments);
    assert_eq!((code, out.as_str()), (1, "one\nteardown\n0\n3 run, 2 passed, 0 failed, 1 errored\n"), "{err}");
    let compiled: serde_json::Value = serde_json::from_str(&p.read("compiled.json")).unwrap();
    assert_eq!(compiled, serde_json::from_str::<serde_json::Value>(&interpreted).unwrap());
}

/// The same suite interpreted, in Java, and compiled where the native options are there: the arguments for each.
fn ways() -> Vec<(&'static str, Vec<&'static str>)> {
    let mut ways = vec![("interpreted", Vec::new()), ("in Java", vec!["--java"])];
    match native::options() {
        Ok(options) => ways.push(("compiled", ["--compiled"].into_iter().chain(options.iter().map(String::as_str)).collect())),
        Err(why) => eprintln!("Skipped, compiled: {why}."),
    }
    ways
}

/// A program with the file F, named `data`.
fn with_file(program: &str, organization: &str) -> String {
    program.replace(
        "       data division.\n",
        &format!(
            "       environment division.\n       input-output section.\n       file-control.\n           select F assign to \"data\"\n           organization {organization}.\n\
             \x20      data division.\n       file section.\n       fd F.\n       01 R pic x(5).\n"
        ),
    )
}

/// The document of `test --json`, whose only test case errored: the text of the error, and what the test case wrote to standard error.
fn errored_document(out: &str) -> (String, String) {
    let document: serde_json::Value = serde_json::from_str(out).unwrap_or_else(|e| panic!("{e}: {out}"));
    let case = &document["cases"][0];
    assert_eq!((&document["summary"]["errored"], &document["exit"]), (&serde_json::json!(1), &serde_json::json!(1)), "{document}");
    (case["error"]["text"].as_str().unwrap().to_string(), case["errors"].as_str().unwrap().to_string())
}

/// A run-time error in a test case, here a message longer than its item (GUID-4F11D926), ends it as a run: the files which it left open are
/// closed, so that the records of a relative file are there after it, in each way.
#[test]
fn files_left_open_at_an_error_are_saved_guid_4f11d926() {
    let procedure = "entry MFU-TC-PREFIX & \"One\".\nopen output F\nmove 1 to n\nwrite R from \"kept!\"\ncall \"MFU_ASSERT_FAIL\" using by reference \"abcd\" by value 5\ngoback.";
    let text = with_file(&suite(procedure), "relative access dynamic relative key n");
    let message = "the length 5 is more than the 4 bytes of";
    for (how, arguments) in ways() {
        let place = Place::new(&format!("left-open-{}", how.replace(' ', "_")));
        place.write("suite.cbl", &text);
        for json in [false, true] {
            let _ = std::fs::remove_file(place.0.join("data"));
            let all: Vec<&str> = arguments.iter().copied().chain(json.then_some("--json")).chain(["-report:noprintfile", "suite.cbl"]).collect();
            let (code, out, err) = place.test(&all);
            assert_eq!(code, 1, "{how}: {out}{err}");
            let told = if json { errored_document(&out).0 } else { out };
            assert!(told.contains(message), "{how}: {told}{err}");
            let data = std::fs::read(place.0.join("data")).unwrap();
            assert!(String::from_utf8_lossy(&data).contains("kept!"), "{how}: {data:?}");
        }
    }
}

/// A file left open which cannot be written, as the disk is full: the test case errored, and tells it without a place, at its end and at CANCEL.
/// After a run-time error that one is told, and after STOP RUN the runner refuses it as ever, as no page tells what it does then (GUID-E3D17BF8).
/// Each way gives the same, also the warning that records may be missing.
#[cfg(target_os = "linux")]
#[test]
fn files_left_open_which_cannot_be_written_guid_e3d17bf8() {
    let leaves = "open output F\nwrite R from \"lost!\"\n";
    let of_suite = |then: &str| with_file(&suite(&format!("entry MFU-TC-PREFIX & \"One\".\n{leaves}{then}")), "sequential");
    let sub: String = format!("program-id. Sub.\ndata division.\nworking-storage section.\n01 n pic 9.\nprocedure division.\n{leaves}goback.\nend program Sub.\n").lines().map(|l| format!("       {l}\n")).collect();
    let cancels = suite("entry MFU-TC-PREFIX & \"One\".\ncall \"Sub\"\ncancel \"Sub\"\ndisplay \"after\"\ngoback returning MFU-PASS-RETURN-CODE.") + &with_file(&sub, "sequential");
    let not_written = "F could not be written";
    let too_long = "the length 5 is more than the 4 bytes of";
    let cases = [
        ("end", of_suite("goback returning MFU-PASS-RETURN-CODE."), not_written),
        ("cancel", cancels, not_written),
        ("error", of_suite("call \"MFU_ASSERT_FAIL\" using by reference \"abcd\" by value 5\ngoback."), too_long),
        ("stop", of_suite("stop run."), "STOP RUN in ENTRY"),
    ];
    // The reason of the system is told in other words by Java.
    let warning = "warning: the end of the file F (data) could not be written, so records may be missing in it although their WRITE was successful: ";
    let without_reason = |errors: &str| -> String { errors.lines().map(|l| if l.starts_with(warning) { format!("{warning}\n") } else { format!("{l}\n") }).collect() };
    for (name, text, told) in &cases {
        let mut first: Option<(i32, String, String)> = None;
        for (how, arguments) in ways() {
            let what = format!("{name}, {how}");
            let place = Place::new(&format!("not-written-{name}-{}", how.replace(' ', "_")));
            place.write("suite.cbl", text);
            std::os::unix::fs::symlink("/dev/full", place.0.join("data")).unwrap();
            let ran = |json: Option<&'static str>| {
                let all: Vec<&str> = arguments.iter().copied().chain(json).chain(["-report:noprintfile", "suite.cbl"]).collect();
                let (code, out, err) = place.test(&all);
                (code, out, without_reason(&err))
            };
            let plain = ran(None);
            assert_eq!(plain.2.matches(warning).count(), 1, "{what}: {plain:?}");
            let (code, out, err) = &plain;
            match *name {
                "stop" => assert!(*code == 42 && err.contains(told), "{what}: {plain:?}"),
                "error" => assert!(*code == 1 && out.contains(told) && !out.contains(not_written), "{what}: {plain:?}"),
                _ => assert_eq!((*code, out.as_str()), (1, "MFUT_One: errored\n  F could not be written\n1 run, 0 passed, 0 failed, 1 errored\n"), "{what}: {err}"),
            }
            assert_eq!(&plain, first.get_or_insert_with(|| plain.clone()), "{what}");
            let (code, out, err) = ran(Some("--json"));
            if *name == "stop" {
                assert!(code == 42 && err.contains(told), "{what}: {out}{err}");
                continue;
            }
            let (error, errors) = errored_document(&out);
            assert_eq!((code, errors.matches(warning).count()), (1, 1), "{what}: {out}{err}");
            assert!(if *name == "error" { error.contains(told) } else { error == *told }, "{what}: {out}");
        }
    }
}

/// A test suite, too, does nothing where WRITETHRU of the file handler configuration file is neither ON nor OFF (HRFLRHEXFH26), in each way.
#[test]
fn a_suite_with_another_value_of_writethru_is_refused_hrflrhexfh26() {
    let text = with_file(&suite("entry MFU-TC-PREFIX & \"One\".\nopen output F\nclose F\ngoback returning MFU-PASS-RETURN-CODE."), "sequential");
    for (how, arguments) in ways() {
        let place = Place::new(&format!("writethru-{}", how.replace(' ', "_")));
        place.write("suite.cbl", &text);
        place.write("extfh.cfg", "[XFH-DEFAULT]\nWRITETHRU=on\n");
        let all: Vec<&str> = arguments.iter().copied().chain(["-report:noprintfile", "suite.cbl"]).collect();
        let (code, out, err) = place.test(&all);
        assert!(code != 0 && format!("{out}{err}").contains("as WRITETHRU is ON or OFF (HRFLRHEXFH26)"), "{how}: {code} {out}{err}");
        assert!(!place.has("data"), "{how}");
    }
}

/// A test suite which opens an indexed file does nothing where the file handler configuration file has another format (HRFLRHEXFH15), or
/// KEYCHECK=ON against its NOKEYCHECK (HRFLRHEXFH1C, HRCDRHCDIR3Z), in each way.
#[test]
fn a_suite_with_an_indexed_file_is_refused_by_the_handler_file_hrflrhexfh15_hrflrhexfh1c() {
    let text = with_file(&suite("entry MFU-TC-PREFIX & \"One\".\nopen output F\nclose F\ngoback returning MFU-PASS-RETURN-CODE."), "indexed record key R");
    for (how, arguments) in ways() {
        for (name, set, entry, told) in [
            ("idxformat", "", "IDXFORMAT=3", "opening F, an indexed file, as the file handler configuration file extfh.cfg has IDXFORMAT=3 under [XFH-DEFAULT]"),
            ("keycheck", "      $set nokeycheck\n", "KEYCHECK=ON", "opening F, an indexed file, with NOKEYCHECK, as the file handler configuration file extfh.cfg has KEYCHECK=ON"),
        ] {
            let place = Place::new(&format!("handler-{name}-{}", how.replace(' ', "_")));
            place.write("suite.cbl", &format!("{set}{text}"));
            place.write("extfh.cfg", &format!("[XFH-DEFAULT]\n{entry}\n"));
            let all: Vec<&str> = arguments.iter().copied().chain(["-report:noprintfile", "suite.cbl"]).collect();
            let (code, out, err) = place.test(&all);
            assert!(code != 0 && format!("{out}{err}").contains(told), "{how}, {name}: {code} {out}{err}");
            assert!(!place.has("data"), "{how}, {name}");
        }
    }
}

/// [MF] A program which a test case calls first, and which describes an EXTERNAL record longer than the suite
/// (HRLHLHPDF409: the same length), ends the test case with the message of the interpreter (`external_record` of
/// cobaltite-runtime). In Java its object is made in the initializer of its class, and the runner of `--java`
/// (`CobolUnit.run`) tells the failure inside the ExceptionInInitializerError as the generated main does (T0312,
/// T0317): the same outcome, messages and report as interpreted.
#[test]
fn external_record_longer_in_a_called_program_in_java_hrlhlhpdf409() {
    let procedure = "entry MFU-TC-PREFIX & \"One\".\nmove \"abcd\" to shared\ndisplay \"before\"\ncall \"Sub\"\ndisplay \"after\"\ngoback returning MFU-PASS-RETURN-CODE.";
    let called = "program-id. Sub.\ndata division.\nworking-storage section.\n01 shared pic x(6) external.\nprocedure division.\ndisplay \"in sub \" shared\ngoback.\nend program Sub.\n";
    let text = suite(procedure).replace("01 n pic 9 value 0.", "01 n pic 9 value 0.\n       01 shared pic x(4) external.");
    let text = text + &called.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let mut ran = Vec::new();
    for how in ["interpreted", "in Java"] {
        let place = Place::new(&format!("external-{}", how.replace(' ', "_")));
        place.write("suite.cbl", &text);
        let mut arguments = vec!["-report:noprintfile"];
        if how == "in Java" {
            arguments.push("--java");
        }
        arguments.push("suite.cbl");
        ran.push(place.test(&arguments));
    }
    let (code, out, _) = &ran[0];
    assert_eq!(*code, 1, "{out}");
    assert!(out.starts_with("before\n") && out.contains("the EXTERNAL record SHARED has 6 bytes in Sub, but 4 bytes in the program before") && !out.contains("after"), "{out}");
    assert_eq!(ran[1], ran[0], "in Java");
}

/// What is told of the settings is in the document of `test --json` too, once (docs/using/json.md).
#[test]
fn what_is_told_of_a_patch_in_json() {
    let p = Place::new("patch-json");
    p.write("suite.cbl", &suite(PASSING));
    let (code, out, errors) = p.test(&["--json", "--dialect", "MF:VC-2.3-U2-HF07", "-report:noprintfile", "suite.cbl"]);
    let document: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{errors}"));
    let told: Vec<_> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.dialect.patch-unlisted").collect();
    assert!(code == 0 && told.len() == 1 && told[0]["position"].is_null(), "{code} {document}{errors}");
}

/// The runner calls the entry points of the suite, so what a test case gives back is no status of a run (UCA041): the runner gets it as
/// RETURN-CODE after a CALL without GIVING, by a MOVE (HRLHLHPDF804), and a code which is not 0 fails the test case (GUID-338FFB06).
/// EXIT PROGRAM goes back too. Alike in each way.
#[test]
fn a_test_case_gives_back_to_the_runner_as_to_a_caller_hrlhlhpdf804_guid_338ffb06() {
    let data = "01 B pic s9(9) comp value 4.\n01 Z pic s9(7) comp-3 value 0.\n01 T pic x(8) value \"0012abcd\".\n01 V pic s9(7)v99 comp-5 value 5.99.\n01 P usage pointer.\n";
    let cases = "entry MFU-TC-PREFIX & \"Binary\".\ngoback returning B.\n\
                 entry MFU-TC-PREFIX & \"Packed\".\ngoback returning Z.\n\
                 entry MFU-TC-PREFIX & \"Part\".\ngoback returning T(1:4).\n\
                 entry MFU-TC-PREFIX & \"Decimals\".\ngoback returning V.\n\
                 entry MFU-TC-PREFIX & \"Register\".\nmove 3 to return-code\ngoback returning return-code.\n\
                 entry MFU-TC-PREFIX & \"Exit\".\nexit program giving B.\ndisplay \"never\".\n\
                 entry MFU-TC-PREFIX & \"Leaves\".\nexit program.\ndisplay \"never\".\n\
                 entry MFU-TC-PREFIX & \"Letters\".\ngoback returning T(5:4).\n\
                 entry MFU-TC-PREFIX & \"Pointer\".\ngoback returning P.\n\
                 entry MFU-TC-PREFIX & \"Address\".\ngoback returning address of B.";
    let with = |set: &str, data: &str, cases: &str| {
        let data: String = data.lines().map(|l| format!("       {l}\n")).collect();
        let text = suite(cases).replace("       procedure division.\n", &format!("{data}       procedure division.\n"));
        format!("{set}{text}")
    };
    let p = Place::new("given-back");
    p.write("s.cbl", &with("", data, cases));
    // The size is that which a caller needs, whatever RTNCODE-SIZE says (HRLHLHPDF804).
    let two = "      $set rtncode-size\"2\"\n";
    p.write("fits.cbl", &with(two, "01 F pic s9(9) comp-5 value 6.\n", "entry MFU-TC-PREFIX & \"Fits\".\ngoback returning F."));
    p.write("stop.cbl", &with("", data, "entry MFU-TC-PREFIX & \"Stop\".\nstop run giving B."));
    p.write("short.cbl", &with(two, "01 F pic s9(4) comp-5 value 6.\n", "entry MFU-TC-PREFIX & \"Short\".\ngoback returning F."));
    // The suite of docs/using/status.md, and what it shows.
    let guide = include_str!("../../../docs/using/status.md").replace('\r', "");
    let blocks: Vec<&str> = guide.split("```").skip(1).step_by(2).collect();
    let at = blocks.iter().rposition(|b| b.starts_with("cobol\n")).unwrap();
    p.write("guide.cbl", blocks[at].strip_prefix("cobol\n").unwrap());
    for (way, arguments) in ways() {
        let test = |file: &str| p.test(&arguments.iter().copied().chain(["-report:noprintfile", file]).collect::<Vec<_>>());
        let (code, out, err) = test("s.cbl");
        let told = |name: &str, what: &str| {
            let from = out.find(&format!("MFUT_{name}:")).unwrap_or_else(|| panic!("{way}, {name}: {out}{err}"));
            let to = out[from + 1..].find("MFUT_").map_or(out.len(), |n| from + 1 + n);
            assert!(out[from..to].contains(what), "{way}, {name}: {out}{err}");
        };
        for (name, n) in [("Binary", 4), ("Part", 12), ("Decimals", 5), ("Register", 3), ("Exit", 4)] {
            told(name, &format!("MFUT_{name}: failed\n  RETURN-CODE {n}\n"));
        }
        told("Letters", "(error 163, COBRT163: ");
        told("Pointer", "P does not have a valid number in it");
        told("Address", "address of B does not have a valid number in it");
        assert!(out.ends_with("10 run, 2 passed, 5 failed, 3 errored\n") && !out.contains("never") && !err.contains("UCA041"), "{way}: {out}{err}");
        assert_eq!(code, 1, "{way}");
        let (code, out, err) = test("guide.cbl");
        assert_eq!((code, out), (1, format!("{}1 run, 0 passed, 1 failed, 0 errored\n", &blocks[at + 1][1..])), "{way}: {err}");
        let (code, out, err) = test("fits.cbl");
        assert_eq!((code, out.as_str()), (1, "MFUT_Fits: failed\n  RETURN-CODE 6\n1 run, 0 passed, 1 failed, 0 errored\n"), "{way}: {err}");
        let (code, out, err) = test("short.cbl");
        assert!(code == 36 && out.is_empty() && err.contains("F after GIVING has to have the 4 bytes of the system area"), "{way}: {code} {out}{err}");
        // STOP RUN gives the status of the run, also here.
        let (code, out, err) = test("stop.cbl");
        assert!(code == 36 && out.is_empty() && err.contains("B after GIVING as the status of the run, as it is not COMP-5 (UCA041 "), "{way}: {code} {out}{err}");
    }
}

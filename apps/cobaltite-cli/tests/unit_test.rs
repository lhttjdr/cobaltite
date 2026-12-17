//! `cobaltite test`: the test runner of the Micro Focus Unit Testing Framework (GUID-E3D17BF8 of
//! Visual COBOL 11.0), with the copybook mfunit.cpy which Cobaltite has.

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
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("test").args(arguments).current_dir(&self.0).output().unwrap();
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
/// p. 26: "Overall Result Passed".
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
    assert_eq!(p.test(&["-trait:smoke", "suite.cbl"]).0, 42);
    assert_eq!(p.test(&["-testcase:@list.txt", "suite.cbl"]).0, 42);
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
}

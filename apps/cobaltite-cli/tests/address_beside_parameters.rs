//! The address of a record of the LINKAGE SECTION beside several parameters with one storage by REDEFINES: the point UCA078 at each
//! level, what no level accepts, what `check` and `lint` tell, and the program of the guide (docs/using/calls.md, "An address beside
//! parameters with one storage"). The programs which run are in `call_cases.txt` and `address_cases.txt`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{json, Value};

mod native;

/// Addresses of 4 bytes, as `call_cases.rs` has them.
const RULES: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n";
const DIALECTS: [&str; 2] = ["ibm", "mf"];
const LEVELS: [&[&str]; 2] = [&[], &["--unspecified", "UCA078=unguaranteed"]];
/// UCA067 is for Micro Focus: whether two arguments may be given to two parameters with one storage.
const BOTH: [&str; 4] = ["--unspecified", "UCA078=unguaranteed", "--unspecified", "UCA067=unguaranteed"];
const JAVA: &str = "not supported in Java: S has an item after USING beside one with the same storage";

fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("address-beside-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.toml"), RULES).unwrap();
    dir
}

fn told(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn cobaltite(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(dir).output().unwrap()
}

/// `command` for the program, which is written to P.cbl in fixed format, with the rules of the dialect and more options.
fn done(dir: &Path, command: &[&str], dialect: &str, more: &[&str], source: &str) -> Output {
    std::fs::write(dir.join("P.cbl"), source).unwrap();
    let rules: &[&str] = if dialect == "mf" { &["--rules", "rules.toml"] } else { &[] };
    cobaltite(dir, &[command, &["--dialect", dialect], rules, more, &["P.cbl"]].concat())
}

/// `run`, `java`, and `compile` where programs can be compiled: each refuses before anything runs, and what it tells.
fn refusals_of_each(dir: &Path, dialect: &str, more: &[&str], source: &str) -> Vec<String> {
    let mut all = vec![done(dir, &["run"], dialect, more, source), done(dir, &["java", "-o", "made"], dialect, more, source)];
    if let Ok(options) = native::options() {
        let options: Vec<&str> = options.iter().map(String::as_str).collect();
        all.push(done(dir, &[&["compile", "-o", "program"][..], &options].concat(), dialect, more, source));
    }
    // 3: `run` by a CALL whose arguments are refused, also before anything runs.
    all.iter().for_each(|o| assert!(matches!(o.status.code(), Some(1 | 3)) && o.stdout.is_empty(), "{dialect} {more:?}: {:?}\n{}\n{source}", o.status.code(), told(o)));
    all.iter().map(told).collect()
}

fn fixed(text: &str) -> String {
    text.lines().map(|l| if l.is_empty() { "\n".to_string() } else { format!("       {l}\n") }).collect()
}

/// A main program with X, "abcd", and Y, "1234", which calls S.
fn programs(call: &str, linkage: &str, using: &str, procedure: &str) -> String {
    fixed(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(4) VALUE \"abcd\".\n01 Y PIC X(4) VALUE \"1234\".\nPROCEDURE DIVISION.\n    DISPLAY \"M\"\n    CALL \"S\" USING {call}\n    GOBACK.\nEND PROGRAM MAIN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q POINTER.\n01 N PIC 99.\n01 W PIC X(4) VALUE \"WXYZ\".\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION USING {using}.\n{procedure}\n    GOBACK.\nEND PROGRAM S.\n"
    ))
}

const AB: &str = "01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 C PIC X(4).";
const OF_ONE: &str = "01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 C REDEFINES A PIC X(4).";
const SET: &str = "    SET ADDRESS OF A TO ADDRESS OF C\n    DISPLAY A B";

/// The warnings of points, by their codes.
fn accepted(o: &Output) -> Vec<String> {
    let code = |l: &str| l.split_once(": warning: ").and_then(|(_, w)| w.get(..6)).filter(|c| cobaltite_rules::unspecified::is_code(c)).map(str::to_string);
    told(o).lines().filter_map(code).collect()
}

/// CALLS-1061, CALLS-1140, CALLS-1155 to CALLS-1159, CALLS-1266 (Enterprise COBOL 6.4 Language Reference, pp. 261, 264; HRLHLHPDFC03): the text with
/// the code and the line of the item, and accepted one warning for the program, also where two storages are concerned.
#[test]
fn the_point_uca078_and_its_warning_hrlhlhpdfc03() {
    let dir = folder("point");
    let text = |item: &str, names: &str| format!("not supported: the address of {item}, as the parameters {names} have one storage by REDEFINES: no page tells where each of them is then (UCA078 unspecified.calls.address-beside-redefined-parameters, unknown: ");
    let two = "01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 C PIC X(4).\n01 D REDEFINES C PIC X(4).";
    let reads = "    SET Q TO ADDRESS OF A\n    SET Q TO ADDRESS OF B\n    SET Q TO ADDRESS OF C\n    DISPLAY A B C D";
    let set_to_w = "    SET ADDRESS OF A TO ADDRESS OF W\n    DISPLAY A B C";
    for (source, line, expected, out) in [
        (programs("X X Y", AB, "A B C", SET), 20, vec![text("A", "A and B")], "M\n12341234\n"),
        (programs("X Y", OF_ONE, "B C", set_to_w), 20, vec![text("A", "B and C")], "M\nWXYZWXYZWXYZ\n"),
        (programs("X X Y Y", two, "A B C D", reads), 20, vec![text("A", "A and B"), text("C", "C and D")], "M\nabcdabcd12341234\n"),
    ] {
        for dialect in DIALECTS {
            for errors in refusals_of_each(&dir, dialect, LEVELS[0], &source) {
                assert!(expected.iter().all(|e| errors.contains(e)) && errors.matches("(UCA078 ").count() == expected.len(), "{dialect}: {errors}");
                assert!(errors.contains(&format!("P.cbl:{line}:")), "{dialect}: {errors}");
            }
            let ran = done(&dir, &["run"], dialect, &BOTH, &source);
            assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace('\r', "").as_str()), (Some(0), out), "{dialect}: {}", told(&ran));
            assert_eq!(accepted(&ran).iter().filter(|c| *c == "UCA078").count(), 1, "{dialect}: {}", told(&ran));
            let warning = "UCA078 unspecified.calls.address-beside-redefined-parameters, unknown: where the records are which have one storage by REDEFINES, when the address of one is set or read, and several of them are parameters or STICKY-LINKAGE keeps the link of one: own-until-set is used, which no manual guarantees (each parameter has its own argument until a statement gives an address, which all records of the storage then have; with STICKY-LINKAGE their link is that of the parameter)";
            assert!(told(&ran).contains(warning), "{dialect}: {}", told(&ran));
            let made = done(&dir, &["java", "-o", "made"], dialect, &BOTH, &source);
            assert!(!made.status.success() && told(&made).contains(JAVA), "{dialect}: {}", told(&made));
        }
    }
    // One parameter with the storage: no warning (CALLS-946, CALLS-1171).
    for (using, call) in [("B C", "X Y"), ("A C", "X Y")] {
        for dialect in DIALECTS {
            let ran = done(&dir, &["run"], dialect, &[], &programs(call, AB, using, SET));
            assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace('\r', "").as_str(), accepted(&ran)), (Some(0), "M\n12341234\n", Vec::new()), "{dialect}: {}", told(&ran));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-1267 to CALLS-1271: with STICKY-LINKAGE one parameter is enough where the item which it redefines is used too, or its
/// address is only read: the item keeps its link (HRCDRHCDIR6S) and is one storage with the parameter (HRLHLHPDF40K). It is no
/// point where only one of them is used, nor without the directive.
#[test]
fn sticky_linkage_and_one_parameter_hrcdrhcdir6s_hrlhlhpdf40k() {
    let dir = folder("sticky");
    let text = "not supported: the address of A, as the parameter B has the same storage by REDEFINES and STICKY-LINKAGE keeps the link of A apart from that of B: no page tells where each of them is then";
    let of = |directive: &str, procedure: &str| format!("{directive}{}", programs("X Y", AB, "B C", procedure));
    let set = |show: &str| format!("    SET ADDRESS OF A TO ADDRESS OF C\n    DISPLAY {show}");
    let read = "    SET Q TO ADDRESS OF A";
    for directive in ["      $SET STICKY-LINKAGE\"1\"\n", "      $SET STICKY-LINKAGE\"2\"\n"] {
        for procedure in [&set("A B"), read] {
            for errors in refusals_of_each(&dir, "mf", LEVELS[0], &of(directive, procedure)) {
                assert!(errors.contains(&format!("{text} (UCA078 ")) && errors.contains("P.cbl:21:") && errors.matches("(UCA078 ").count() == 1, "{directive}: {errors}");
            }
        }
        for (procedure, level, warnings, out) in [(set("A B"), LEVELS[1], 1, "M\n12341234\n"), (read.to_string(), LEVELS[1], 1, "M\n"), (set("A"), LEVELS[0], 0, "M\n1234\n"), (set("B"), LEVELS[0], 0, "M\n1234\n")] {
            let ran = done(&dir, &["run"], "mf", level, &of(directive, &procedure));
            assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace('\r', "").as_str(), accepted(&ran).len()), (Some(0), out, warnings), "{directive}{procedure}: {}", told(&ran));
            let made = done(&dir, &["java", "-o", "made"], "mf", level, &of(directive, &procedure));
            assert_eq!((made.status.code(), accepted(&made).len()), (Some(0), warnings), "{directive}{procedure}: {}", told(&made));
        }
    }
    let ran = done(&dir, &["run"], "mf", LEVELS[0], &of("", &set("A B")));
    assert_eq!((ran.status.code(), accepted(&ran).len()), (Some(0), 0), "{}", told(&ran));
    // The guide has the message, in each language.
    for page in [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")] {
        assert!(page.contains(&format!("`{text}`")));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-1161, CALLS-1262: another program or CICS sets the address (Enterprise COBOL 6.4 Language Reference, p. 264; CICS TS 5.3 Application Programming
/// Guide SC34-7401-00, p. 30). It is refused at each level, and nobody is told to accept the point.
#[test]
fn an_address_which_another_program_sets_is_refused_at_each_level_hrlhlhpdf804() {
    let dir = folder("elsewhere");
    let passed = "    CALL \"T\" USING BY REFERENCE ADDRESS OF A";
    let text = |names: &str| format!("not supported yet: BY REFERENCE ADDRESS OF A, as {names} are parameters with one storage: the called program sets one address, and each of them has its own");
    for (source, expected) in [
        (programs("X X Y", AB, "A B C", &format!("{passed}\n    DISPLAY A B")), text("A and B")),
        (programs("X Y", OF_ONE, "B C", passed), text("B and C")),
    ] {
        for dialect in DIALECTS {
            for level in LEVELS {
                for errors in refusals_of_each(&dir, dialect, level, &source) {
                    assert!(errors.contains(&expected) && !errors.contains("UCA078"), "{dialect} {level:?}: {errors}");
                }
            }
        }
    }
    let getmain = programs("X X Y", AB, "A B C", "    EXEC CICS GETMAIN SET(ADDRESS OF A) FLENGTH(4) END-EXEC\n    DISPLAY A B");
    let expected = "not supported yet: EXEC CICS GETMAIN SET(ADDRESS OF A), as A and B are parameters with one storage: the command sets one address, and each of them has its own";
    for dialect in DIALECTS {
        for level in LEVELS {
            let o = done(&dir, &["check", "--json", "--for", "run,compile,java"], dialect, level, &getmain);
            let all = format!("{}{}", String::from_utf8_lossy(&o.stdout), told(&o));
            assert!(o.status.code() == Some(1) && all.contains(expected) && !all.contains("UCA078"), "{dialect} {level:?}: {all}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-1162, CALLS-1261: two arguments for two parameters with one storage are the point UCA067 of Micro Focus, which is asked for itself (HRLHLHDPF602).
/// CALLS-1255: INVOKE with BY REFERENCE ADDRESS OF is refused for each item and at each level (HRLHLHPDF90D).
#[test]
fn the_other_refusals_stay_their_own_hrlhlhdpf602_hrlhlhpdf90d() {
    let dir = folder("others");
    let ran = refusals_of_each(&dir, "mf", LEVELS[1], &programs("X Y Y", AB, "A B C", SET)).remove(0);
    assert!(ran.contains("(UCA067 ") && !ran.contains("(UCA078 "), "{ran}");
    let read = "    SET Q TO ADDRESS OF A\n    IF Q = ADDRESS OF A DISPLAY A END-IF";
    let ran = refusals_of_each(&dir, "mf", LEVELS[0], &programs("X Y Y", AB, "A B C", read)).remove(0);
    assert!(ran.contains("(UCA067 ") && !ran.contains("UCA078"), "{ran}");
    let expected = "not supported: INVOKE K \"m\" USING BY REFERENCE ADDRESS OF A C";
    for (using, call) in [("B C", "X Y"), ("A B C", "X X Y")] {
        let source = programs(call, AB, using, "    INVOKE K \"m\" USING BY REFERENCE ADDRESS OF A C\n    DISPLAY B")
            .replace("       PROGRAM-ID. S.\n", "       PROGRAM-ID. S.\n       ENVIRONMENT DIVISION.\n       OBJECT SECTION.\n       CLASS-CONTROL.\n           K IS CLASS \"k\".\n");
        for level in LEVELS {
            for errors in refusals_of_each(&dir, "mf", level, &source) {
                assert!(errors.contains(expected) && !errors.contains("UCA078"), "{using} {level:?}: {errors}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-1169 (HRCDRHCDIR92): where the length of an address is not known, `FUNCTION LENGTH(ADDRESS OF A)` is refused as with one parameter, for P64,
/// and the point does not count.
#[test]
fn the_length_of_an_address_which_is_not_known_hrcdrhcdir92() {
    let dir = folder("length");
    let length = "    MOVE FUNCTION LENGTH(ADDRESS OF A) TO N\n    DISPLAY A B";
    let told_of = |using: &str, call: &str| {
        std::fs::write(dir.join("P.cbl"), programs(call, AB, using, length)).unwrap();
        let o = cobaltite(&dir, &["run", "--dialect", "mf", "P.cbl"]);
        assert!(!o.status.success() && o.stdout.is_empty(), "{using}: {}", told(&o));
        let line = told(&o).lines().find(|l| l.contains("P64")).unwrap_or_else(|| panic!("{using}: {}", told(&o))).to_string();
        assert!(!told(&o).contains("UCA078"), "{using}: {}", told(&o));
        line
    };
    assert_eq!(told_of("A B", "X X"), told_of("A", "X"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-1148, CALLS-1149 (Enterprise COBOL 6.4 Language Reference, pp. 261, 264): `check` without `--for` and `lint` look at names, descriptions and
/// calls and tell none of these refusals. `check --for` tells each, with the commands which refuse it.
#[test]
fn check_for_tells_the_refusals_and_check_and_lint_do_not_p264() {
    let dir = folder("check");
    let only_read = "    SET Q TO ADDRESS OF A\n    DISPLAY A";
    for (source, line, expected) in [
        (programs("X Y", OF_ONE, "B C", "    SET ADDRESS OF A TO ADDRESS OF W\n    DISPLAY A B C"), 20, "not supported: the address of A, as the parameters B and C have one storage by REDEFINES: "),
        (programs("X Y", AB, "B C", only_read), 25, "not supported: A (P.cbl:"),
        (programs("X X", AB, "A B", SET), 20, "not supported: the address of A, as the parameters A and B have one storage by REDEFINES: "),
    ] {
        // The start of the text of the second one, without the place of its description.
        let expected = expected.split(" (P.cbl:").next().unwrap();
        for command in ["check", "lint"] {
            let o = done(&dir, &[command], "ibm", &[], &source);
            let all = format!("{}{}", String::from_utf8_lossy(&o.stdout), told(&o));
            assert!(!all.contains("not supported") && !all.contains("UCA078"), "{command}: {all}");
        }
        let o = done(&dir, &["check", "--json", "--for", "run,compile,java"], "ibm", &[], &source);
        let document: Value = serde_json::from_slice(&o.stdout).unwrap();
        let refused: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).collect();
        assert_eq!((o.status.code(), refused.len()), (Some(1), 1), "{document}");
        assert_eq!((&refused[0]["refused_by"], &refused[0]["position"]["line"]), (&json!(["run", "compile", "java"]), &json!(line)), "{document}");
        assert!(refused[0]["text"].as_str().unwrap().starts_with(expected), "{document}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The program of the guide, in each language: refused with the message which the page has, corrected as it says it runs without a warning, and accepted
/// it shows the same with one (Enterprise COBOL 6.4 Language Reference, pp. 261, 264; HRLHLHPDFC03).
#[test]
fn the_guide_on_an_address_beside_parameters_hrlhlhpdfc03() {
    let dir = folder("guide");
    for page in [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")] {
        let page = page.replace("\r\n", "\n");
        let section = page.split_once("<a id=\"address-beside-redefined-parameters\"></a>").unwrap().1;
        let source = section.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0;
        let mut blocks = section.split_once("```cobol\n").unwrap().1.split("```\n").skip(2).step_by(2);
        let (message, out) = (blocks.next().unwrap(), blocks.next().unwrap());
        let message = message.trim_end().strip_suffix(" …)").unwrap();
        let corrected = source.replace("USING FIRST-NAME FIRST-NAME SECOND-NAME", "USING FIRST-NAME SECOND-NAME").replace("USING NAME-IN NAME-R NEXT-NAME", "USING NAME-IN NEXT-NAME");
        assert_ne!(source, corrected);
        for dialect in DIALECTS {
            for errors in refusals_of_each(&dir, dialect, LEVELS[0], source) {
                assert!(errors.contains(message), "{dialect}: {errors}");
            }
            for (source, level, warnings) in [(source, LEVELS[1], 1), (corrected.as_str(), LEVELS[0], 0)] {
                let ran = done(&dir, &["run"], dialect, level, source);
                assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace('\r', "").as_str(), accepted(&ran).len()), (Some(0), out, warnings), "{dialect}: {}", told(&ran));
                if let Ok(options) = native::options() {
                    let options: Vec<&str> = options.iter().map(String::as_str).collect();
                    let made = done(&dir, &[&["compile", "-o", "program"][..], &options].concat(), dialect, level, source);
                    assert_eq!((made.status.code(), accepted(&made).len()), (Some(0), warnings), "{dialect}: {}", told(&made));
                    let ran = Command::new(dir.join("program")).current_dir(&dir).output().unwrap();
                    assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace('\r', "").as_str()), (Some(0), out), "{dialect}: {}", told(&ran));
                }
                // The translated program of the corrected one is that of CALLS-1171.
                let made = done(&dir, &["java", "-o", "made"], dialect, level, source);
                assert_eq!(made.status.success(), warnings == 0, "{dialect}: {}", told(&made));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-1181, CALLS-1197, CALLS-1870, CALLS-1922, CALLS-1923, CALLS-1927: the program of the guide (docs/using/calls.md, "Setting the address of an item which REDEFINES
/// another"), in each language, in run, compiled programs and Java, and the messages which the page gives for what stays refused
/// (Enterprise COBOL 6.4 Language Reference, pp. 225, 443; HRLHLHPDF40K, HRLHLHPDFC03, ED 2.1 en).
#[test]
fn the_guide_on_setting_the_address_of_a_redefining_item_p443() {
    let dir = folder("redefining");
    for page in [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")] {
        let page = page.replace("\r\n", "\n");
        for message in [
            "the address of B cannot be set: it has to be a whole record, one of the LINKAGE SECTION",
            "not supported: A, as it does not have storage of its own, nor is it a parameter",
            "B after USING has REDEFINES, which a parameter cannot have (measured with cobc 3.2)",
            "B has to be BASED for ALLOCATE",
            "not supported yet: setting the address of B, as it redefines A, which is after RETURNING",
            "not supported yet: setting the address of B, as it redefines A, which is a parameter of a method",
            "not supported yet: setting the address of D, as it redefines A, and the parameter B of the method has the same storage",
        ] {
            assert!(page.contains(&format!("`{message}`")), "{message}");
        }
        let section = page.split_once("<a id=\"setting-the-address-of-a-redefining-item\"></a>").unwrap().1;
        let source = section.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0;
        let out = section.split_once("```text\n").unwrap().1.split_once("```").unwrap().0.trim_end().to_string();
        assert_eq!(out, "A 1234 B 1234");
        for dialect in ["ibm", "mf", "gc"] {
            let d = dir.join(dialect);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("rules.toml"), RULES).unwrap();
            let ran = done(&d, &["run"], dialect, &[], source);
            assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace('\r', "").trim_end()), (Some(0), out.as_str()), "{dialect}: {}", told(&ran));
            if let Ok(options) = native::options() {
                let options: Vec<&str> = options.iter().map(String::as_str).collect();
                let made = done(&d, &[&["compile", "-o", "program"][..], &options].concat(), dialect, &[], source);
                assert!(made.status.success(), "{dialect}: {}", told(&made));
                let ran = Command::new(d.join("program")).current_dir(&d).output().unwrap();
                assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace('\r', "").trim_end()), (Some(0), out.as_str()), "{dialect}: {}", told(&ran));
            }
            let made = done(&d, &["java", "-o", "made"], dialect, &[], source);
            assert!(made.status.success(), "{dialect}: {}", told(&made));
            let java_dir = d.join("made");
            let files: Vec<String> = std::fs::read_dir(&java_dir).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
            let built = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]).args(&files).current_dir(&java_dir).output().unwrap();
            assert!(built.status.success(), "{dialect}: {}", String::from_utf8_lossy(&built.stderr));
            let ran = Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", ".", "Main"]).current_dir(&java_dir).output().unwrap();
            assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n").trim_end()), (Some(0), out.as_str()), "{dialect}: {}", String::from_utf8_lossy(&ran.stderr));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-2105, CALLS-2106: the program of the guide (docs/using/calls.md, "The address of a parameter of an IBM method") in each language, what it
/// shows, and with the line which the page says; and what `D` behind the parameter is told (Enterprise COBOL 6.4 Language Reference, pp. 262, 264, 364).
#[test]
fn the_guide_on_the_address_of_a_parameter_of_an_ibm_method_p262() {
    let dir = folder("ibm-method");
    for page in [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")] {
        let page = page.replace("\r\n", "\n");
        let section = page.split_once("<a id=\"address-of-a-parameter-of-an-ibm-method\"></a>").unwrap().1.split_once("<a id=").unwrap().0;
        let source = section.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0;
        let out = section.split_once("```text\n").unwrap().1.split_once("```").unwrap().0.trim_end().to_string();
        let shown = |source: &str| {
            let ran = done(&dir, &["run"], "ibm", &[], source);
            assert_eq!(ran.status.code(), Some(0), "{}", told(&ran));
            String::from_utf8_lossy(&ran.stdout).replace('\r', "").trim_end().to_string()
        };
        assert_eq!(shown(source), out);
        let test = "if address of a = null\n           set address of a to address of w\n       end-if\n";
        assert!(source.contains(test) && section.contains("`SET ADDRESS OF A TO ADDRESS OF W`"));
        let set = shown(&source.replace(test, "set address of a to address of w\n"));
        assert!(set.starts_with("A 000000042\n") && section.contains("`A 000000042`"), "{set}");
        // B is the parameter, and D is on its storage.
        let behind = source.replace("01 a pic s9(9) binary.", "01 a pic s9(9) binary.\n       01 b redefines a pic s9(9) binary.\n       01 d redefines a pic s9(9) binary.");
        let behind = behind.replace("using by value a.", "using by value b.").replace(test, "if address of d = null display \"null\" else display d end-if\n").replace("display \"A \" a\n", "");
        let refused = done(&dir, &["run"], "ibm", &[], &behind);
        let message = section.split("`not supported: D").nth(1).unwrap().split_once('`').unwrap().0;
        assert!(refused.status.code() == Some(1) && told(&refused).contains(&format!("not supported: D{message}")), "{}", told(&refused));
        let remedy = shown(&behind.replace("if address of d = null display", "set address of d to address of b\n       if address of d = null display"));
        assert!(remedy.starts_with("000000007\n"), "{remedy}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-1198, CALLS-1889, CALLS-1890: `check --json --for` tells the changed message of an item with REDEFINES outside the LINKAGE
/// SECTION, and nothing of a redefining parameter; `check` without `--for` and `lint` tell nothing of either (Enterprise COBOL 6.4
/// Language Reference, p. 443; HRLHLHPDFC03, ED 2.1 en).
#[test]
fn check_for_tells_the_changed_message_p443() {
    let dir = folder("check-redefining");
    let a_param = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 C PIC X(4).\n\
                   PROCEDURE DIVISION USING A C.\nSET ADDRESS OF B TO ADDRESS OF C.\nDISPLAY \"A \" A \" B \" B.\n");
    let ws = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE \"WXYZ\".\n\
              01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\nPROCEDURE DIVISION.\nSET ADDRESS OF B TO ADDRESS OF W.\nDISPLAY \"B \" B.\n");
    for (dialect, what) in [("ibm", "one of the LINKAGE SECTION"), ("mf", "one of the LINKAGE SECTION"), ("gc", "a BASED one or one of the LINKAGE SECTION")] {
        let o = done(&dir, &["check", "--json", "--for", "run,compile,java"], dialect, &[], &a_param);
        let document: Value = serde_json::from_slice(&o.stdout).unwrap();
        let refused: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).collect();
        assert_eq!((o.status.code(), refused.len()), (Some(0), 0), "{dialect}: {document}");
        let o = done(&dir, &["check", "--json", "--for", "run,compile,java"], dialect, &[], &ws);
        let document: Value = serde_json::from_slice(&o.stdout).unwrap();
        let refused: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).collect();
        assert_eq!((o.status.code(), refused.len()), (Some(1), 1), "{dialect}: {document}");
        assert_eq!(&refused[0]["refused_by"], &json!(["run", "compile", "java"]), "{dialect}: {document}");
        let expected = format!("the address of B cannot be set: it has to be a whole record, {what}");
        assert!(refused[0]["text"].as_str().unwrap().starts_with(&expected), "{dialect}: {document}");
        for source in [&a_param, &ws] {
            for command in ["check", "lint"] {
                let o = done(&dir, &[command], dialect, &[], source);
                let all = format!("{}{}", String::from_utf8_lossy(&o.stdout), told(&o));
                assert!(!all.contains("not supported") && !all.contains("cannot be set") && !all.contains("UCA078"), "{dialect} {command}: {all}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CALLS-1877, CALLS-1883, CALLS-1900: in GnuCOBOL a parameter with REDEFINES keeps its header refusal, and nothing is told of the
/// storage of the others, which all have the one address (cobc 3.2 measured: a parameter with REDEFINES is refused, and BY REFERENCE
/// passes a copy of the address).
#[test]
fn gnucobol_refusals_keep_every_message_p443() {
    let dir = folder("gc-redefining");
    let take = "B after USING has REDEFINES, which a parameter cannot have (measured with cobc 3.2)";
    for (source, expected) in [
        (programs("X Y", AB, "B C", "    ALLOCATE B\n    MOVE \"new4\" TO B\n    DISPLAY \"B \" B"), vec![take.to_string(), "B has to be BASED for ALLOCATE".to_string()]),
        (programs("X Y", OF_ONE, "B C", "    SET ADDRESS OF B TO ADDRESS OF W\n    DISPLAY B C"), vec![take.to_string()]),
        (programs("X Y Z", AB, "A B C", "    CALL \"P\" USING BY REFERENCE ADDRESS OF B\n    DISPLAY A B"), vec![take.to_string()]),
        (programs("X Y", OF_ONE, "B C", "    CALL \"P\" USING BY REFERENCE ADDRESS OF B\n    DISPLAY B C"), vec![take.to_string()]),
    ] {
        for errors in refusals_of_each(&dir, "gc", &[], &source) {
            for e in &expected {
                assert!(errors.contains(e), "{errors}");
            }
            assert!(!errors.contains("storage of its own"), "{errors}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

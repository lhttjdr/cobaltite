//! Programs and groups whose names are those of classes which the Java of cobaltite uses, such as `SHORT`,
//! `STRING` or `BIG-DECIMAL`: a class of that name in the same package, or in the class of the program, hides the one of Java (Java
//! Language Specification 17, 6.4.1), and javac refused the runtime. All of the runtime is compiled here with them, which the tests of
//! cobaltite-java do not do. `names::tests::the_runtime_uses_these_of_java_lang` keeps the list of names whole.

mod native;

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// As COBOL has them: `RUNTIME-EXCEPTION` is `RuntimeException`.
const NAMES: [&str; 50] = [
    "ARITHMETIC-EXCEPTION", "ASSERTION-ERROR", "AUTO-CLOSEABLE", "BOOLEAN", "CHARACTER", "CLASS", "CLASS-CAST-EXCEPTION", "CLASS-NOT-FOUND-EXCEPTION",
    "COMPARABLE", "DOUBLE", "ERROR", "EXCEPTION", "EXCEPTION-IN-INITIALIZER-ERROR", "FLOAT", "ILLEGAL-ARGUMENT-EXCEPTION", "ILLEGAL-STATE-EXCEPTION",
    "INDEX-OUT-OF-BOUNDS-EXCEPTION", "INTEGER", "INTERRUPTED-EXCEPTION", "LINKAGE-ERROR", "LONG", "MATH", "NUMBER", "NUMBER-FORMAT-EXCEPTION", "OBJECT",
    "OVERRIDE", "PROCESS-BUILDER", "PROCESS-HANDLE", "REFLECTIVE-OPERATION-EXCEPTION", "RUNNABLE", "RUNTIME", "RUNTIME-EXCEPTION", "SAFE-VARARGS", "SHORT",
    "STACK-OVERFLOW-ERROR", "STACK-TRACE-ELEMENT", "STRING", "STRING-BUILDER", "SUPPRESS-WARNINGS", "SYSTEM", "THREAD", "THROWABLE",
    "UNSUPPORTED-OPERATION-EXCEPTION", "BIG-DECIMAL", "ROUNDING-MODE", "LOCAL-DATE", "ARRAYS", "OBJECTS",
    // The runtime has them in full or imports them, so their classes keep these names.
    "PROCESS", "LIST",
];

/// What a program does which uses much of the runtime: a table of groups, numbers with decimals, and a number as characters.
fn body(prefix: &str, name: &str) -> String {
    format!(
        "data division.\nworking-storage section.\n01 {prefix}{name}.\n 05 T occurs 2.\n  10 A pic x(3) value 'abc'.\n  10 N pic s9(9)v99 comp-3 value 1.5.\n\
         01 JAVA pic 9(4) value 7.\n01 R pic -(9)9.99.\nprocedure division.\n\
         compute r rounded = function max(n(all)) * java / 2\nmove r to a(2)\ndisplay '{name} ' r ' ' a(1) a(2) ' ' {prefix}{name}(1:3)\n"
    )
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn programs_and_groups_named_as_classes_of_java() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("java-names-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    // The file of the first program brings the parts of the runtime for files, keys and sorting.
    // GnuCOBOL has a routine SYSTEM, which a CALL takes and not the program (cobc --list-system): it is only translated.
    let called = || NAMES.iter().filter(|n| **n != "SYSTEM");
    let calls: String = called().map(|n| format!("call '{n}'\n")).collect();
    let first = format!(
        "identification division.\nprogram-id. FIRSTONE.\nenvironment division.\ninput-output section.\nfile-control.\n\
         select f assign to 'f.dat' organization indexed access dynamic record key k.\nselect s assign to 's.tmp'.\n\
         data division.\nfile section.\nfd f.\n01 fr.\n 05 k pic x(3).\nsd s.\n01 sr pic x(3).\nprocedure division.\n\
         open output f move 'one' to k write fr close f\nsort s ascending key sr using f giving f\n{calls}stop run.\n"
    );
    let mut files = vec!["first.cbl".to_string()];
    fs::write(work.join("first.cbl"), first).unwrap();
    for (i, name) in NAMES.iter().enumerate() {
        files.push(format!("p{i}.cbl"));
        // WS- is not in the name of the class of the group.
        fs::write(work.join(&files[i + 1]), format!("identification division.\nprogram-id. '{name}'.\n{}goback.\n", body("WS-", name))).unwrap();
    }
    let cobaltite = |command: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(["--format", "FREE", "--dialect", "GC"]).current_dir(&work).stdin(Stdio::null());
        c
    };
    let expected: String = called().map(|n| format!("{n}          5.25 abc    abc\n")).collect();
    let is_right = |o: &Output| o.status.success() && String::from_utf8_lossy(&o.stdout) == expected;
    let run = cobaltite("run").args(&files).output().unwrap();
    assert!(is_right(&run), "{}", shown(&run));
    let made = cobaltite("java").args(["--classes", "-o", "java"]).args(&files).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let java = Command::new("java").args(["-XX:-UsePerfData", "-cp", "java", "Firstone"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert!(is_right(&java), "{}", shown(&java));
    // A number after the name, or the name as it is where the runtime has the one of Java in full.
    ["Short2", "String2", "System2", "BigDecimal2", "Process", "List", "Error", "InterruptedException", "ProcessBuilder", "ProcessHandle", "Runnable", "SafeVarargs", "StackOverflowError", "UnsupportedOperationException"].iter().for_each(|c| assert!(work.join(format!("java/{c}.class")).is_file(), "{c}"));
    if let Ok(options) = native::options() {
        let made = cobaltite("compile").args(options).args(["-o", "program"]).args(&files).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let compiled = Command::new(work.join("program")).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert!(is_right(&compiled), "{}", shown(&compiled));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The last program of docs/using/other-results.md, translated and started as the page has it.
#[test]
fn the_guide_on_names_of_classes() {
    let page = include_str!("../../../docs/using/other-results.md").replace('\r', "");
    let section = page.split("## Names of classes of Java").nth(1).expect("the section of the guide").split("\n## ").next().unwrap();
    let blocks: Vec<&str> = section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1).collect();
    let [.., program, commands, shows] = &blocks[..] else { panic!("{blocks:?}") };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("java-names-guide-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("LOCAL-DATE.cbl"), program).unwrap();
    let outs: Vec<Output> = commands.lines().map(|line| {
        let words: Vec<&str> = line.split(' ').collect();
        let name = if words[0] == "cobaltite" { env!("CARGO_BIN_EXE_cobaltite") } else { words[0] };
        Command::new(name).args(&words[1..]).current_dir(&work).stdin(Stdio::null()).output().unwrap()
    }).collect();
    assert!(outs.len() == 2 && outs.iter().all(|o| o.status.success()), "{}", outs.iter().map(shown).collect::<String>());
    assert_eq!(String::from_utf8_lossy(&outs[1].stdout), *shows);
    fs::remove_dir_all(&work).unwrap();
}

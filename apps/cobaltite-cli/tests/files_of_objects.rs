//! Files which the OBJECT and CLASS-OBJECT paragraph describe, where a case of `file_cases.txt` cannot hold it: classes of IBM, CHAIN, and
//! the example of the guide. "Each factory or instance object of each of these subclasses has its own file connector unless the
//! EXTERNAL clause is specified for the file in the original class" ("Files in OO Programs", opclap of Server Express 4.0 SP2).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod native;

fn folder(name: &str, source: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("files-of-objects-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("m.cbl"), source).unwrap();
    // Line sequential files need the platform.
    std::fs::write(dir.join("unix.toml"), "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    dir
}

fn cobaltite(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(dir).output().unwrap()
}

fn told(o: &Output) -> String {
    format!("{:?} {}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// The files of the program, which end in `.dat`; they are removed.
fn data(dir: &Path) -> BTreeMap<String, String> {
    let all = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "dat"));
    all.map(|p| {
        let text = std::fs::read_to_string(&p).unwrap();
        std::fs::remove_file(&p).unwrap();
        (p.file_name().unwrap().to_str().unwrap().to_string(), text)
    })
    .collect()
}

/// What `m.cbl` shows with `run` and compiled, and with `java` where `class` is that of its first program, and the files it leaves.
fn does(dir: &Path, options: &[&str], class: Option<&str>, shown: &str, files: &[(&str, &str)]) {
    let files: BTreeMap<String, String> = files.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect();
    let is = |way: &str, o: Output| {
        assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).trim_end()), (Some(0), shown), "{way}: {}", told(&o));
        assert_eq!(data(dir), files, "{way}");
    };
    is("run", cobaltite(dir, &[&["run"], options, &["m.cbl"]].concat()));
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(native) => {
            let native: Vec<&str> = native.iter().map(String::as_str).collect();
            let made = cobaltite(dir, &[&["compile"], options, &native[..], &["-o", "program", "m.cbl"]].concat());
            assert!(made.status.success(), "{}", told(&made));
            is("compiled", Command::new(dir.join("program")).current_dir(dir).output().unwrap());
        }
    }
    let Some(class) = class else { return };
    let made = cobaltite(dir, &[&["java"], options, &["-o", "java", "m.cbl"]].concat());
    assert!(made.status.success(), "{}", told(&made));
    let sources: Vec<PathBuf> = std::fs::read_dir(dir.join("java")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(sources).current_dir(dir).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", told(&made));
    is("java", Command::new("java").args(["-XX:-UsePerfData", "-cp", "java", class]).current_dir(dir).output().unwrap());
}

/// A program of IBM and its class C, whose paragraph is `paragraph`: `described` there, `in_method` and `does` in its method.
fn of_ibm(paragraph: &str, described: &str, in_method: &str, does: &str) -> String {
    let object = if paragraph == "OBJECT" { "INVOKE C NEW RETURNING O\n    INVOKE O \"m1\"" } else { "INVOKE C \"m1\"" };
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    CLASS C IS \"C\".\nDATA DIVISION.\n\
         WORKING-STORAGE SECTION.\n01 O USAGE OBJECT REFERENCE C.\nPROCEDURE DIVISION.\n    {object}\n    GOBACK.\nEND PROGRAM T.\n\
         IDENTIFICATION DIVISION.\nCLASS-ID. C INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    CLASS Base IS \"java.lang.Object\"\n    CLASS C IS \"C\".\n\
         IDENTIFICATION DIVISION.\n{paragraph}.\n{described}PROCEDURE DIVISION.\n\
         IDENTIFICATION DIVISION.\nMETHOD-ID. \"m1\".\n{in_method}PROCEDURE DIVISION.\n    {does}\nEND METHOD \"m1\".\nEND {paragraph}.\nEND CLASS C.\n"
    )
}

const FILE: &str = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT G ASSIGN TO \"g.dat\" FILE STATUS ST.\nDATA DIVISION.\n\
                    FILE SECTION.\nFD G.\n01 GR PIC X(4).\nWORKING-STORAGE SECTION.\n01 ST PIC XX.\n";
const WRITES: &str = "OPEN OUTPUT G\n    MOVE \"AA\" TO GR\n    WRITE GR\n    CLOSE G\n    DISPLAY ST.";

/// FILES-1559: the format of a factory and object definition has no FILE SECTION, that of a method has (Enterprise COBOL 6.4 Language
/// Reference, p. 162). So it is refused at the section, whether something uses the file or not, before anything is shown.
#[test]
fn file_section_of_a_paragraph_of_ibm_p_162() {
    for paragraph in ["OBJECT", "FACTORY"] {
        let text = format!("the {paragraph} paragraph has no FILE SECTION, only a program and a method have one (Enterprise COBOL 6.4 Language Reference, p. 162): describe the file in the method");
        for (n, does) in [WRITES, "DISPLAY \"unused\"."].into_iter().enumerate() {
            let source = of_ibm(paragraph, FILE, "", does);
            let place = format!("m.cbl:{}:", source.lines().position(|l| l == "FILE SECTION.").unwrap() + 1);
            let dir = folder(&format!("ibm-{paragraph}-{n}"), &source);
            for command in [&["run"][..], &["check", "--json", "--for", "run"], &["java", "-o", "java"]] {
                let o = cobaltite(&dir, &[command, &["--dialect", "IBM", "--format", "FREE", "m.cbl"]].concat());
                let said = told(&o);
                assert!(o.status.code() == Some(1) && said.lines().any(|l| (l.contains(&place) || command[0] == "check") && l.contains(&text)), "{command:?} {paragraph} {n}: {said}");
                assert!(!said.contains("unused") && data(&dir).is_empty());
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// FILES-1560: what the refusal says to do: the file in the method (the same page).
#[test]
fn file_of_a_method_of_ibm_p_162() {
    for paragraph in ["OBJECT", "FACTORY"] {
        let dir = folder(&format!("ibm-method-{paragraph}"), &of_ibm(paragraph, "", FILE, WRITES));
        let o = cobaltite(&dir, &["run", "--dialect", "IBM", "--format", "FREE", "m.cbl"]);
        assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).trim_end()), (Some(0), "00"), "{}", told(&o));
        assert_eq!(data(&dir)["g.dat"], "AA  ");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// CHAIN cancels all programs (HRLHLHPDF806), and CANCEL closes the files which are open (HRLHLHPDF805): so the program which follows opens
/// the file which an object had open (FILES-1553). Java refuses CHAIN.
#[test]
fn chain_closes_the_files_of_objects_hrlhlhpdf805() {
    let source = "PROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCLASS-CONTROL.\n    C IS CLASS \"c\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
        \x20   INVOKE C \"new\" RETURNING O\n    INVOKE O \"fill\"\n    CHAIN \"N\".\nEND PROGRAM M.\n\
        PROGRAM-ID. N.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"g.dat\" ORGANIZATION LINE SEQUENTIAL FILE STATUS ST.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR PIC X(4).\n\
        WORKING-STORAGE SECTION.\n01 ST PIC XX.\nPROCEDURE DIVISION.\n    OPEN I-O F DISPLAY ST CLOSE F\n    OPEN INPUT F READ F DISPLAY FR ST CLOSE F\n    STOP RUN.\nEND PROGRAM N.\n\
        CLASS-ID. C INHERITS FROM Base.\nENVIRONMENT DIVISION.\nCLASS-CONTROL.\n    Base IS CLASS \"base\"\n    C IS CLASS \"c\".\nOBJECT.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        \x20   SELECT G ASSIGN TO \"g.dat\" ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD G.\n01 GR PIC X(4).\n\
        METHOD-ID. \"fill\".\nPROCEDURE DIVISION.\n    OPEN OUTPUT G MOVE \"AA\" TO GR WRITE GR\n    EXIT METHOD.\nEND METHOD \"fill\".\nEND OBJECT.\nEND CLASS C.\n";
    let dir = folder("chain", source);
    does(&dir, &["--dialect", "MF", "--format", "FREE", "--rules", "unix.toml"], None, "00\nAA  00", &[("g.dat", "AA\n")]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The program of docs/using/other-results.md on files of objects, the same in the three languages: each object has its own file, and with
/// EXTERNAL, as the page says, all have one, which one object opens and another one uses (FILES-1530, FILES-1540; opclap).
#[test]
fn the_guide_on_files_of_objects_opclap() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let pages = ["", "zh/", "ja/"].map(|l| std::fs::read_to_string(docs.join(l).join("using/other-results.md")).unwrap().replace("\r\n", "\n"));
    let blocks = pages.each_ref().map(|p| {
        let section = p.split_once("<a id=\"files-of-objects\"></a>").expect("the section").1.split("\n## ").nth(1).unwrap();
        section.split("```").skip(1).step_by(2).map(str::to_string).collect::<Vec<_>>()
    });
    assert!(blocks[0].len() == 5 && blocks.iter().all(|b| *b == blocks[0]), "{blocks:?}");
    let [program, rules, command, shown, external] = [0, 1, 2, 3, 4].map(|n| blocks[0][n].split_once('\n').unwrap());
    assert_eq!([program.0, rules.0, command.0, shown.0, external.0], ["cobol", "toml", "sh", "text", "cobol"]);
    // The command of the page, whose rule file names the platform.
    let options: Vec<&str> = command.1.trim().strip_prefix("cobaltite run ").unwrap().strip_suffix(" twofiles.cbl").unwrap().split(' ').collect();
    let dir = folder("guide", program.1);
    std::fs::write(dir.join("unix.toml"), rules.1).unwrap();
    does(&dir, &options, Some("Twofiles"), shown.1.trim_end(), &[("one.dat", "first\n"), ("two.dat", "second\n")]);
    let fd = external.1.trim_end();
    let of_all = program.1.replace("FD G.", fd).replace("ASSIGN TO G-NAME", "ASSIGN TO \"one.dat\"");
    assert_ne!(of_all, program.1);
    std::fs::write(dir.join("m.cbl"), of_all).unwrap();
    // The second OPEN finds the file open, and each record goes to the one file.
    does(&dir, &options, Some("Twofiles"), "OPEN one.dat 00\nOPEN two.dat 41\nWRITE one.dat 00\nWRITE two.dat 00\nCLOSE one.dat 00\nCLOSE two.dat 42", &[("one.dat", "first\nsecond\n")]);
    let _ = std::fs::remove_dir_all(&dir);
}

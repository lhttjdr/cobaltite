//! The examples of the user guide on REPLACE (docs/using/replace.md; the same ones in the three languages): the programs and
//! commands are run as they are there, and more cases of the same rules.

use std::path::PathBuf;
use std::process::Command;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/replace.md"),
    include_str!("../../../docs/zh/using/replace.md"),
    include_str!("../../../docs/ja/using/replace.md"),
];

/// The examples between fences, which have to be the same in the three languages, in their order.
fn examples() -> Vec<String> {
    let of = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect() };
    let [english, chinese, japanese] = PAGES.map(of);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-replace-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// Runs a command in this folder: its exit code, its output and its errors.
    fn command(&self, command: &str) -> (Option<i32>, String, String) {
        let mut words = command.split_whitespace();
        assert_eq!(words.next(), Some("cobaltite"), "{command}");
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(&self.0).env_remove("COBCPY").output().unwrap();
        (out.status.code(), String::from_utf8(out.stdout).unwrap().replace('\r', ""), String::from_utf8(out.stderr).unwrap())
    }

    /// What the program displays.
    fn shows(&self, options: &str, source: &str) -> String {
        self.write("P.cbl", source);
        let (code, out, errors) = self.command(&format!("cobaltite run --dialect MF {options} --preprocess P.cbl"));
        assert_eq!(code, Some(0), "{source}\n{errors}");
        out
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// REPLACE up to the end of the program and not in comment-entries (HRLHLHCOMP03), text-words (HRLHLHGLOS01), and a closed literal
/// which is continued (HRLHLHCPRO01U070).
#[test]
fn what_replace_changes_hrlhlhcomp03_hrlhlhglos01_hrlhlhcpro01u070() {
    let all = examples();
    let folder = Folder::new("changes");
    folder.write("ORDERS.cbl", &all[0]);
    let (code, out, errors) = folder.command(all[1].trim());
    assert_eq!((code, out), (Some(0), all[2].clone()), "{errors}");
}

/// REPLACE of text in EXEC SQL is the point USR013: GUID-0499C071 of Pro*COBOL tells of COPY alone, and HRPPRHPREP0F of a
/// preprocessor which returns information on the effects of REPLACE.
#[test]
fn replace_in_exec_sql_usr013_guid_0499c071_hrpprhprep0f() {
    let all = examples();
    let folder = Folder::new("sql");
    folder.write("CLEANUP.cbl", &all[3]);
    let (_, out, errors) = folder.command(all[4].trim());
    assert!(format!("{out}{errors}").contains(all[5].trim()), "{out}{errors}");
    // Nothing is executed.
    let (code, out, errors) = folder.command(&all[4].trim().replace(" check ", " run "));
    assert!(code != Some(0) && out.is_empty(), "{code:?} {out} {errors}");
    assert!(errors.contains(all[5].trim()) && errors.contains("USR013"), "{errors}");
    // Accepted, with a warning which names the text.
    let (code, out, errors) = folder.command(all[6].trim());
    let told = format!("{out}{errors}");
    assert_eq!(code, Some(0), "{told}");
    assert!(told.contains("REPLACE of text in EXEC SQL, at CLEANUP.cbl:8:33") && !told.contains("not supported"), "{told}");
    // The remedy: REPLACE OFF before it.
    folder.write("CLEANUP.cbl", &all[3].replace("           EXEC SQL DELETE", "           REPLACE OFF.\n           EXEC SQL DELETE"));
    let (code, out, errors) = folder.command(all[4].trim());
    assert_eq!((code, out.as_str(), errors.as_str()), (Some(0), "", ""));
}

/// REPLACE of text in the entry of a host variable is the same point: no page tells whether Pro*COBOL (GUID-0499C071) reads it before or
/// after that. Both remedies of the page run, and so does the program with the point accepted.
#[test]
fn replace_in_the_entry_of_a_host_variable_usr013_guid_0499c071() {
    let all = examples();
    let folder = Folder::new("entry");
    folder.write("NAMES.cbl", &all[7]);
    folder.write("in.toml", "format = 1\n[[sql]]\nstatement = \"SELECT C ...\"\nrows = [[\"PARIS\"]]\n");
    let run = "cobaltite run --dialect MF --sql oracle --preprocess --input in.toml NAMES.cbl";
    // The page has the file without its folder.
    let here = format!("{}{}", folder.0.canonicalize().unwrap().display(), std::path::MAIN_SEPARATOR);
    let (code, out, errors) = folder.command(run);
    assert!(code == Some(1) && out.is_empty() && errors.replace(&here, "").contains(all[8].trim()) && errors.contains("USR013"), "{code:?} {out} {errors}");
    for command in ["check", "lint"] {
        let (_, out, errors) = folder.command(&format!("cobaltite {command} --dialect MF --sql oracle --preprocess NAMES.cbl"));
        assert!(format!("{out}{errors}").replace(&here, "").contains(all[8].trim()), "{command}: {out}{errors}");
    }
    let (code, out, errors) = folder.command(&run.replace("--preprocess", "--preprocess --unspecified USR013=unguaranteed"));
    assert!(code == Some(0) && out.trim_end() == "PARIS" && errors.contains("USR013"), "{code:?} {out} {errors}");
    let entry = "       01 CITY TEXT5.\n";
    let whole = "       01 CITY PIC X(5).\n";
    assert!(all[7].contains(entry));
    for remedy in [all[7].replace(entry, whole), all[7].replace(entry, &format!("           REPLACE OFF.\n{whole}"))] {
        folder.write("NAMES.cbl", &remedy);
        let (code, out, errors) = folder.command(run);
        assert!(code == Some(0) && out.trim_end() == "PARIS" && !errors.contains("USR013"), "{code:?} {out} {errors}");
    }
}

/// With OSVS a COPY in a comment-entry is processed, without it not (HRLHLHCOMP02).
#[test]
fn copy_in_a_comment_entry_with_osvs_hrlhlhcomp02() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       REMARKS. COPY NOTHERE.\n       PROCEDURE DIVISION.\n           DISPLAY \"ran\".\n           STOP RUN.\n";
    let folder = Folder::new("osvs");
    folder.write("P.cbl", source);
    let missing = |options: &str| {
        let (code, out, errors) = folder.command(&format!("cobaltite check --dialect MF {options} --preprocess P.cbl"));
        assert!(code.is_some(), "{out}{errors}");
        format!("{out}{errors}").contains("Missing copybook NOTHERE")
    };
    assert!(!missing(""));
    assert!(missing("--directives OSVS"));
}

/// A program within another does not end REPLACE; its END PROGRAM is not that of the compilation unit (HRLHLHCOMP03).
#[test]
fn replace_goes_on_after_a_nested_program_hrlhlhcomp03() {
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       PROCEDURE DIVISION.
           REPLACE ==\"old\"== BY ==\"new\"==.
           CALL \"INNER\".
           CALL \"SECOND\".
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           DISPLAY \"old\".
       END PROGRAM INNER.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SECOND.
       PROCEDURE DIVISION.
           DISPLAY \"old\".
       END PROGRAM SECOND.
       END PROGRAM OUTER.
";
    assert_eq!(Folder::new("nested").shows("", source), "new\nnew\n");
}

/// `:TAG:` is three text-words, next to the colon of a reference modifier, which is one of its own (HRLHLHCLANU904, HRLHLHGLOS01).
#[test]
fn a_tag_between_colons_hrlhlhclanu904() {
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           REPLACE ==:TAG:== BY ==WS== ==(1:== BY ==(2:==.
       01 :TAG:-NAME PIC X(4) VALUE \"abcd\".
       PROCEDURE DIVISION.
           DISPLAY :TAG:-NAME(1:2).
           STOP RUN.
";
    assert_eq!(Folder::new("tag").shows("", source), "bc\n");
}

/// The row of `==:TAG==`, `==TAG:==` and `==:==`, with what matched before (HRLHLHCLANU904), and `LEADING ==:TAG:==`, three
/// text-words, which is refused (HRLHLHCOMP03).
#[test]
fn a_part_of_a_tag_hrlhlhclanu904_hrlhlhcomp03() {
    let program = |data: &str, body: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n{body}           STOP RUN.\n");
    let folder = Folder::new("part-of-tag");
    let w = "       01 W PIC XX VALUE \"ab\".\n       01 N PIC 9.\n";
    let cases = [
        ("==:TAG== BY ==(1==", "DISPLAY W:TAG:1).", "a\n"),
        ("==TAG:== BY ==1)==", "DISPLAY W(1:TAG:.", "a\n"),
        ("==TAG== BY ==1== ==:== BY ==+==", "COMPUTE N = 3 :TAG: 2. DISPLAY N.", "6\n"),
        ("==:TAG:== BY ==W==", "DISPLAY :TAG:.", "ab\n"),
    ];
    for (phrases, text, shown) in cases {
        assert_eq!(folder.shows("", &program(w, &format!("           REPLACE {phrases}.\n           {text}\n"))), shown, "{phrases}");
    }
    folder.write("P.cbl", &program(w, "           DISPLAY \"ran\".\n           REPLACE LEADING ==:TAG:== BY ==X==.\n"));
    let (code, out, errors) = folder.command("cobaltite run --dialect MF --preprocess P.cbl");
    assert!(code != Some(0) && out.is_empty() && errors.contains("not supported") && errors.contains("HRLHLHCOMP03"), "{code:?} {out} {errors}");
}

/// The other dialects of the guide: `==W==` leaves `W_A` as it is with GC, IBM and RM, and the remedies change it.
#[test]
fn underscores_in_other_dialects_measured() {
    let program = |phrase: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 W_A PIC X VALUE \"a\".\n       01 V_A PIC X VALUE \"v\".\n       PROCEDURE DIVISION.\n           REPLACE {phrase}.\n           DISPLAY W_A.\n           STOP RUN.\n");
    let folder = Folder::new("other-dialects");
    for dialect in ["MF", "GC", "IBM", "RM"] {
        for (phrase, shown) in [("==W== BY ==V==", "a\n"), ("==W_A== BY ==V_A==", "v\n"), ("LEADING ==W== BY ==V==", "v\n")] {
            folder.write("P.cbl", &program(phrase));
            let (code, out, errors) = folder.command(&format!("cobaltite run --dialect {dialect} --preprocess P.cbl"));
            assert_eq!((code, out.as_str()), (Some(0), shown), "{dialect}, {phrase}: {errors}");
        }
    }
}

/// REPLACE of a separator comma alone (HRLHLHCOMP03): the message of the guide, from `run`, `java` and `check`, and the remedy.
#[test]
fn a_comma_alone_is_refused_hrlhlhcomp03() {
    let all = examples();
    let folder = Folder::new("comma");
    folder.write("LISTING.cbl", &all[9]);
    let (code, out, errors) = folder.command(all[10].trim());
    assert!(code != Some(0) && out.is_empty() && errors.contains(all[11].trim()), "{code:?} {out} {errors}");
    let (code, out, errors) = folder.command(&format!("{} -o out", all[10].trim().replace(" run ", " java ")));
    assert!(code != Some(0) && format!("{out}{errors}").contains(all[11].trim()), "{code:?} {out} {errors}");
    let (_, out, errors) = folder.command(&all[10].trim().replace(" run ", " check "));
    assert!(format!("{out}{errors}").contains(all[11].trim()), "{out} {errors}");
    let remedy = all[9].replace("           REPLACE ==,== BY ====.\n", "");
    assert_ne!(remedy, all[9]);
    assert_eq!(folder.shows("", &remedy), "ab\n");
}

/// A line of free format has at most 256 bytes (HRLHLHINTR01U008): the message of the guide, from `run`, `java` and `check`, and
/// the remedy.
#[test]
fn a_long_line_of_free_format_is_refused_hrlhlhintr01u008() {
    let all = examples();
    let [program, command, message, remedy, shown] = &all[12..17] else { panic!("{} examples", all.len()) };
    let folder = Folder::new("long-line");
    folder.write("TOTALS.cbl", program);
    let (code, out, errors) = folder.command(command.trim());
    assert!(code != Some(0) && out.is_empty() && errors.contains(message.trim()), "{code:?} {out} {errors}");
    let (code, out, errors) = folder.command(&format!("{} -o out", command.trim().replace(" run ", " java ")));
    assert!(code != Some(0) && format!("{out}{errors}").contains(message.trim()), "{code:?} {out} {errors}");
    let (_, out, errors) = folder.command(&command.trim().replace(" run ", " check "));
    assert!(format!("{out}{errors}").contains(message.trim()), "{out} {errors}");
    folder.write("TOTALS.cbl", remedy);
    let (code, out, errors) = folder.command(command.trim());
    assert_eq!((code, out.trim_end()), (Some(0), shown.trim()), "{errors}");
    // Spaces at the end of a line do not count.
    folder.write("TOTALS.cbl", &remedy.replace("DISPLAY N.", &format!("DISPLAY N.{}", " ".repeat(300))));
    assert_eq!(folder.command(command.trim()).0, Some(0));
}

/// REPLACE ends at an END PROGRAM on one line with the sentence before it (HRLHLHCOMP03).
#[test]
fn replace_ends_at_end_program_within_a_line_hrlhlhcomp03() {
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       PROCEDURE DIVISION.
           REPLACE ==\"old\"== BY ==\"new\"==.
           DISPLAY \"old\".
           CALL \"TAIL\".
           GOBACK. END PROGRAM ORDERS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAIL.
       PROCEDURE DIVISION.
           DISPLAY \"old\".
       END PROGRAM TAIL.
";
    assert_eq!(Folder::new("one-line").shows("", source), "new\nold\n");
}

/// The other forms of the table: what is refused, with its page, and that what the guide says to write is taken.
#[test]
fn forms_refused_hrlhlhcomp02_hrlhlhcomp03_hrlhlhcpro01u070_hrlhlhintr01u008() {
    let program = |body: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{body}           DISPLAY \"ran\".\n           STOP RUN.\n");
    let free = |body: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n{body}DISPLAY \"ran\".\nSTOP RUN.\n");
    let folder = Folder::new("forms");
    folder.write("OUTER.cpy", "           COPY INNER REPLACING ==B== BY ==\"b\"==.\n");
    folder.write("PLAIN.cpy", "           COPY INNER.\n");
    folder.write("INNER.cpy", "           DISPLAY A.\n");
    let long = "A".repeat(250);
    let cases = [
        ("", program("           REPLACE ==== BY ==X==.\n"), "HRLHLHCOMP03"),
        ("", program("           COPY INNER REPLACING ==== BY ==X==.\n"), "HRLHLHCOMP02"),
        ("", program("           REPLACE LEADING ==\"r\"== BY ==X==.\n"), "HRLHLHCOMP03"),
        ("", program("           COPY INNER REPLACING LEADING ==A B== BY ==X==.\n"), "HRLHLHCOMP02"),
        ("", program("           COPY OUTER REPLACING ==A== BY ==\"a\"==.\n"), "HRLHLHCOMP02"),
        ("", program("           REPLACE ==XX== BY ==COPY INNER.==.\n           XX\n"), "HRLHLHCOMP03"),
        ("", program("           DISPLAY \"ab\n      -  \"cd\".\n"), "HRLHLHCPRO01U070"),
        ("--format FREE", free(&format!("DISPLAY \"{long}\".\n")), "HRLHLHINTR01U008"),
    ];
    for (options, source, page) in &cases {
        folder.write("P.cbl", source);
        let (code, out, errors) = folder.command(&format!("cobaltite run --dialect MF {options} -I . --preprocess P.cbl"));
        assert!(code != Some(0) && out.is_empty() && errors.contains("not supported") && errors.contains(page), "{source}{code:?} {out} {errors}");
    }
    let shown = [
        ("-I .", program("           COPY PLAIN REPLACING ==A== BY ==\"a\"==.\n"), "a\nran\n".to_string()),
        ("--format FREE", free(&format!("DISPLAY\n\"{long}\".\n*> {}\n", "x".repeat(300))), format!("{long}\nran\n")),
    ];
    for (options, source, expected) in &shown {
        assert_eq!(&folder.shows(options, source), expected, "{source}");
    }
}

/// The row of `W_A` and `#pid`: `_` is a letter of a word (HRLHLHCLANU005) and `#` before a data name belongs to it
/// (tzq1742952433174 of Visual COBOL 12.0), in REPLACE and in COPY REPLACING.
#[test]
fn signs_of_a_word_hrlhlhclanu005_maifin4xy6ipjgwv_m5oza() {
    let program = |body: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 W_A PIC X VALUE \"a\".\n       01 #pid PIC X VALUE \"p\".\n       PROCEDURE DIVISION.\n{body}           STOP RUN.\n")
    };
    let folder = Folder::new("signs");
    folder.write("SHOW.cpy", "           DISPLAY W_A W #pid pid.\n");
    let replace = program("           REPLACE ==W== BY ==\"w\"== ==pid== BY ==\"z\"==.\n           DISPLAY W_A W #pid pid.\n");
    assert_eq!(folder.shows("", &replace), "awpz\n");
    for phrases in ["==W== BY ==\"w\"== ==pid== BY ==\"z\"==", "W BY \"w\" pid BY \"z\""] {
        assert_eq!(folder.shows("-I .", &program(&format!("           COPY SHOW REPLACING {phrases}.\n"))), "awpz\n", "{phrases}");
    }
}

/// The two lengths of the table: a text-word of REPLACE (HRLHLHCOMP03), which COPY does not limit, and a line of free format before
/// and from 3.0 on (HRLHLHINTR01U008).
#[test]
fn lengths_hrlhlhcomp03_hrlhlhintr01u008() {
    // A literal of so many characters with its quotation marks, continued on lines of fixed format.
    let literal = |start: &str, length: usize, end: &str| {
        let (mut line, mut rest) = (format!("           {start}"), format!("\"{}\"", "a".repeat(length - 2)));
        let mut out = String::new();
        while rest.len() >= 72 - line.len() {
            let next = rest.split_off(72 - line.len());
            out += &format!("{line}{rest}\n");
            (line, rest) = ("      -    \"".to_string(), next);
        }
        format!("{out}{line}{rest}{end}\n")
    };
    let program = |body: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{body}           STOP RUN.\n");
    let folder = Folder::new("lengths");
    folder.write("SHOW.cpy", "           DISPLAY XX.\n");
    let replace = |length: usize| program(&format!("{}           DISPLAY XX.\n", literal("REPLACE ==XX== BY ==", length, "==.")));
    let refused = |options: &str, source: &str, page: &str| {
        folder.write("P.cbl", source);
        let (code, out, errors) = folder.command(&format!("cobaltite run {options} --preprocess P.cbl"));
        assert!(code != Some(0) && out.is_empty() && errors.contains("not supported") && errors.contains(page), "{options} {code:?} {out} {errors}");
    };
    assert_eq!(folder.shows("", &replace(322)), format!("{}\n", "a".repeat(320)));
    refused("--dialect MF", &replace(323), "HRLHLHCOMP03");
    let copy = program(&literal("COPY SHOW REPLACING ==XX== BY ==", 323, "==."));
    assert_eq!(folder.shows("-I .", &copy), format!("{}\n", "a".repeat(321)));
    let free = |length: usize| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n   *> {}\nDISPLAY \"{}\".\nSTOP RUN.\n", "x".repeat(300), "a".repeat(length - 11));
    for (release, longest) in [("MF:VC-2.3", 250), ("MF:VC-3.0", 256)] {
        let options = format!("--dialect {release} --rules MF --format FREE");
        folder.write("P.cbl", &free(longest));
        let (code, out, errors) = folder.command(&format!("cobaltite run {options} --preprocess P.cbl"));
        assert!(code == Some(0) && out.trim_end() == "a".repeat(longest - 11), "{release} {code:?} {out} {errors}");
        refused(&options, &free(longest + 1), "HRLHLHINTR01U008");
    }
}

/// Where REPLACE ends by dialect, and what stands behind it on its line: the program of the guide and its remedy, with IBM (Enterprise COBOL 6.4
/// Language Reference, p. 700), with Micro Focus (HRLHLHCOMP03), and with GnuCOBOL, where it holds to the end of the source (cobc 3.2, measured).
#[test]
fn where_replace_ends_by_dialect_hrlhlhcomp03() {
    let all = examples();
    let [program, command, shown, remedy, as_before] = &all[17..] else { panic!("{} examples", all.len()) };
    let folder = Folder::new("ends");
    let run = |source: &str, dialect: &str| {
        folder.write("BILLS.cbl", source);
        let (code, out, errors) = folder.command(&command.trim().replace("IBM", dialect));
        assert!(code == Some(0) && !errors.contains("REPLACE"), "{dialect}: {out}{errors}");
        out
    };
    for dialect in ["IBM", "MF"] {
        assert_eq!(run(program, dialect), *shown, "{dialect}");
    }
    assert_eq!(run(program, "GC"), shown.replace("tax", "duty"));
    for dialect in ["IBM", "MF", "GC"] {
        assert_eq!(run(remedy, dialect), *as_before, "{dialect}");
    }
}

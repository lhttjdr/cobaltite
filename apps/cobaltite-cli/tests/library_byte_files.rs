//! The routines of Micro Focus for byte-stream files where a case needs more than its program: files which are there, variables of the
//! environment, rights, an encoding (rows of design/cases/mf-library-byte-streams.tsv). The others are in `library_byte_cases.txt`; two
//! runs at once are in `two_runs.rs`. Each program runs with `run`, compiled and in Java.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

mod library;
mod made;
mod native;

use library::{shown, work};
use made::{is, names, Made, MF};

const DATA: &str = "identification division.
program-id. M.
data division.
working-storage section.
01 nm pic x(20) value \"a.dat\".
01 acc pic x comp-x value 1.
01 z pic x comp-x value 0.
01 h pic x(4) comp-5 value 0.
01 off pic x(8) comp-x value 0.
01 cnt pic x(4) comp-x value 5.
01 buf pic x(5) value \"HELLO\".
01 rc pic 9(5).
procedure division.
";

/// The example of the chapter, HRCLRHCALL7C, completed as the row MLB-036 tells: it copies a file byte by byte.
#[test]
fn the_example_copies_a_file_hrclrhcall7c() {
    let source = "identification division.
program-id. M.
data division.
working-storage section.
78 fals value 0.
78 tru value 1.
78 in-buff-len value 4096.
01 in-buff pic x(in-buff-len).
01 infilename pic x(64).
01 infile-handle pic x(4) comp-5.
01 infile-offset pic x(8) comp-x value 0.
01 infile-len pic x(8) comp-x.
01 in-buff-ptr pic x(2) comp-x.
01 in-buff-end pic x(4) comp-x value in-buff-len.
78 out-buff-len value 4096.
01 out-buff pic x(out-buff-len).
01 outfilename pic x(64).
01 outfile-handle pic x(4) comp-5.
01 outfile-offset pic x(8) comp-x value 0.
01 out-buff-ptr pic x(2) comp-x.
01 out-buff-end pic x(4) comp-x value in-buff-len.
01 bs-misc.
  03 eof-flag pic x comp-x value fals.
    88 eof value tru.
  03 last-block-flag pic x comp-x value fals.
    88 last-block value tru.
  03 next-byte pic x.
01 k-0 pic x comp-x value 0.
01 k-1 pic x comp-x value 1.
01 k-2 pic x comp-x value 2.
01 k-128 pic x comp-x value 128.
procedure division.
aa-control section.
perform ca-initial
perform cc-process
perform ce-final
stop run.
ca-initial section.
move \"inbyte.dat\" to infilename
move \"outbyte.dat\" to outfilename
perform open-in-file
perform open-out-file.
cc-process section.
perform get-byte
perform until eof
evaluate next-byte
when \".\"
perform put-byte
perform get-byte
when other
perform put-byte
perform get-byte
end-evaluate
end-perform.
ce-final section.
perform close-in-file
perform close-out-file.
open-in-file section.
call \"CBL_OPEN_FILE\" using infilename k-1 k-0 k-0 infile-handle
if return-code not = 0
display \"Open failed: \" infilename
stop run
end-if
call \"CBL_READ_FILE\" using infile-handle infile-offset in-buff-end k-128 in-buff
move infile-offset to infile-len
move 0 to infile-offset
move in-buff-len to in-buff-ptr
add 1 to in-buff-ptr
move fals to last-block-flag
move fals to eof-flag.
get-byte section.
if in-buff-ptr > in-buff-end
if last-block
set eof to true
move x\"ff\" to next-byte
else
perform get-next-block
if in-buff-end = 0
set eof to true
move x\"ff\" to next-byte
end-if
end-if
end-if
if not eof
move in-buff(in-buff-ptr:1) to next-byte
add 1 to in-buff-ptr
end-if.
get-next-block section.
call \"CBL_READ_FILE\" using infile-handle infile-offset in-buff-end k-0 in-buff end-call
move 1 to in-buff-ptr
add in-buff-end to infile-offset
if infile-offset > infile-len
subtract infile-len from infile-offset
subtract infile-offset from in-buff-end
move tru to last-block-flag
end-if.
close-in-file section.
call \"CBL_CLOSE_FILE\" using infile-handle.
open-out-file section.
call \"CBL_CREATE_FILE\" using outfilename k-2 k-0 k-0 outfile-handle
if return-code not = 0
display \"Open failed: \" outfilename
stop run
end-if
move 1 to out-buff-ptr.
put-byte section.
move next-byte to out-buff(out-buff-ptr:1)
add 1 to out-buff-ptr
if out-buff-ptr > out-buff-len
perform write-block
move 1 to out-buff-ptr
end-if.
write-block section.
call \"CBL_WRITE_FILE\" using outfile-handle outfile-offset out-buff-end k-0 out-buff end-call
add out-buff-end to outfile-offset.
close-out-file section.
if out-buff-ptr > 1
move out-buff-ptr to out-buff-end
subtract 1 from out-buff-end
perform write-block
end-if
call \"CBL_CLOSE_FILE\" using outfile-handle.
";
    let work = work("library-bytes-copy");
    let made = Made::new(&work, source.as_bytes(), &[]);
    for size in [0usize, 4096, 5000] {
        // Every byte there is, in an order which no block repeats.
        let bytes: Vec<u8> = (0..size).map(|i| (i + i / 256) as u8).collect();
        made.each(&[], &|here| fs::write(here.join("inbyte.dat"), &bytes).unwrap(), &|way, here, out| {
            is(way, out, "");
            assert!(fs::read(here.join("outbyte.dat")).unwrap() == bytes, "{way}: {size}");
            assert_eq!(names(here), ["inbyte.dat", "outbyte.dat"], "{way}");
        });
    }
    fs::remove_dir_all(&work).unwrap();
}

/// MLB-032: "Any byte-stream file open when a STOP RUN is executed is automatically closed" (HRCLRHCALL1K). No lock stays.
#[test]
fn stop_run_closes_the_files_hrclrhcall1k() {
    let work = work("library-bytes-stop");
    let source = format!("{DATA}move 3 to acc\ncall \"CBL_CREATE_FILE\" using nm acc z z h\ncall \"CBL_WRITE_FILE\" using h off cnt z buf\nstop run.\n");
    Made::new(&work, source.as_bytes(), &[]).each(&[], &|_| (), &|way, here, out| {
        is(way, out, "");
        assert_eq!((names(here), fs::read(here.join("a.dat")).unwrap()), (vec!["a.dat".to_string()], b"HELLO".to_vec()), "{way}");
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLB-062 and MLB-015: the filename mapping (BKFHFHNAMEU002; BKFHFHNAMES009 for the list of folders; gkf1742952583527 of Visual COBOL
/// 12.0 names both routines).
#[test]
#[cfg(unix)]
fn names_are_mapped_as_for_open_bkfhfhnameu002_bkfhfhnames009() {
    let work = work("library-bytes-names");
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    let source = format!(
        "{DATA}move \"dir/a.dat\" to nm
call \"CBL_OPEN_FILE\" using nm acc z z h
call \"CBL_READ_FILE\" using h off cnt z buf
display buf
move \"$data/b.dat\" to nm
call \"CBL_OPEN_FILE\" using nm acc z z h
call \"CBL_READ_FILE\" using h off cnt z buf
display buf
move \"$data/new.dat\" to nm
call \"CBL_CREATE_FILE\" using nm acc z z h
move return-code to rc
display rc
stop run.
"
    );
    let made = Made::new(&work.join("p"), source.as_bytes(), &["--rules", rules.to_str().unwrap()]);
    let before = |here: &Path| {
        for folder in ["one", "two"] {
            fs::create_dir(here.join(folder)).unwrap();
        }
        fs::write(here.join("one/a.dat"), "in one").unwrap();
        fs::write(here.join("two/b.dat"), "in two").unwrap();
    };
    made.each(&[("dd_dir", "one"), ("data", "one;two")], &before, &|way, here, out| {
        is(way, out, "in on\nin tw\n00000\n");
        assert_eq!((names(&here.join("one")), names(&here.join("two"))), (vec!["a.dat".to_string(), "new.dat".to_string()], vec!["b.dat".to_string()]), "{way}");
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLB-058: without the right to the file or the folder the status is not 0, and its number is UCA053 (HRCLRHCALL7J, HRERRHRERR13).
#[test]
#[cfg(unix)]
fn without_the_rights_hrclrhcall7j() {
    use std::os::unix::fs::PermissionsExt;
    let work = work("library-bytes-rights");
    let source = format!(
        "{DATA}move 3 to acc
call \"CBL_OPEN_FILE\" using nm acc z z h
if return-code not = 0 display \"failed\" end-if
move return-code to rc
display rc
move \"dir/b.dat\" to nm
call \"CBL_CREATE_FILE\" using nm acc z z h
move return-code to rc
display rc
move 0 to return-code
stop run.
"
    );
    let set = |path: PathBuf, mode: u32| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    let before = |here: &Path| {
        fs::write(here.join("a.dat"), "x").unwrap();
        set(here.join("a.dat"), 0o444);
        fs::create_dir(here.join("dir")).unwrap();
        set(here.join("dir"), 0o555);
    };
    fs::write(work.join("probe"), "").unwrap();
    set(work.join("probe"), 0o444);
    if fs::OpenOptions::new().write(true).open(work.join("probe")).is_ok() {
        eprintln!("Skipped: this user can write every file.");
        return;
    }
    Made::new(&work.join("p"), source.as_bytes(), &["--unspecified", "UCA053=unguaranteed"]).each(&[], &before, &|way, here, out| {
        set(here.join("dir"), 0o755);
        is(way, out, "failed\n14629\n14629\n");
    });
    Made::new(&work.join("q"), source.as_bytes(), &[]).each(&[], &before, &|way, here, out| {
        set(here.join("dir"), 0o755);
        assert!(!out.status.success() && out.stdout.starts_with(b"failed") && shown(out).contains("UCA053"), "{way}: {}", shown(out));
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLB-063: "表", X"955C" of Shift_JIS, whose second byte is that of the separator of Windows, as OPEN has it (BKFHFHNAMEU002). On UNIX the
/// name of the file has the bytes of the program.
#[test]
#[cfg(target_os = "linux")]
fn a_name_in_shift_jis_bkfhfhnameu002() {
    use std::os::unix::ffi::OsStringExt;
    let work = work("library-bytes-sjis");
    let source = format!("{DATA}move \"@.dat\" to nm\nmove 3 to acc\ncall \"CBL_CREATE_FILE\" using nm acc z z h\nmove return-code to rc\ndisplay rc\nstop run.\n");
    for (encoding, bytes) in [("Shift_JIS", &b"\x95\x5C"[..]), ("UTF-8", "表".as_bytes())] {
        let at = source.find('@').unwrap();
        let text = [&source.as_bytes()[..at], bytes, &source.as_bytes()[at + 1..]].concat();
        Made::new(&work.join(encoding), &text, &["--encoding", encoding]).each(&[("LC_ALL", "C.UTF-8")], &|_| (), &|way, here, out| {
            let is_told = shown(out).contains("not supported in Java") && way == "java" && encoding == "Shift_JIS";
            if is_told {
                // The JVM cannot give a file system these bytes: it says so and makes no file.
                assert!(names(here).is_empty() && !out.status.success(), "{}", shown(out));
                return;
            }
            is(way, out, "00000\n");
            let all: Vec<Vec<u8>> = fs::read_dir(here).unwrap().flatten().map(|e| e.file_name().into_vec()).collect();
            assert_eq!(all, [[bytes, b".dat"].concat()], "{way}");
        });
    }
    fs::remove_dir_all(&work).unwrap();
}

/// MLB-041, MLB-042, MLB-043 and MLB-070: what the routines read and write of their arguments (HRCLRHCALL1O, HRCLRHCALL3G, HRCLRHCALL3K,
/// HRCLRHCALL57, HRCLRHCALL1K, HRCLRHCALL25), and an item of another type, which check names (HRLHLHPDF804).
#[test]
fn graph_and_check_of_the_byte_stream_routines() {
    let work = work("library-bytes-graph");
    let source = format!(
        "{DATA}call \"CBL_CREATE_FILE\" using nm acc z z h
call \"CBL_OPEN_FILE\" using nm acc z z h
call \"CBL_READ_FILE\" using h off cnt z buf
call \"CBL_WRITE_FILE\" using h off cnt z buf
call \"CBL_CLOSE_FILE\" using h
call \"CBL_FLUSH_FILE\" using h
stop run.
"
    );
    fs::create_dir_all(work.join("p/src")).unwrap();
    fs::write(work.join("p/src/m.cbl"), &source).unwrap();
    fs::write(work.join("p/cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let command = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    let out = command(&["analyze", "--compress", "none", "--project", "p", "-o", "out"]);
    assert_eq!(out.status.code(), Some(0), "{}", shown(&out));
    let lines = |file: &str| fs::read_to_string(work.join("out").join(file)).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<Value>>();
    let graph = [lines("graph.ndjson"), lines("links.jsonl")].concat();
    let of_open: &[(&str, &str)] = &[("ACC", "read"), ("H", "write"), ("NM", "read"), ("Z", "read")];
    let all: [(&str, &[(&str, &str)]); 6] = [
        ("CBL_CREATE_FILE", of_open),
        ("CBL_OPEN_FILE", of_open),
        ("CBL_READ_FILE", &[("BUF", "write"), ("CNT", "read"), ("H", "read"), ("OFF", "update"), ("Z", "read")]),
        ("CBL_WRITE_FILE", &[("BUF", "read"), ("CNT", "read"), ("H", "read"), ("OFF", "read"), ("Z", "read")]),
        ("CBL_CLOSE_FILE", &[("H", "read")]),
        ("CBL_FLUSH_FILE", &[("H", "read")]),
    ];
    for (name, expected) in all {
        let call = graph.iter().find(|v| v["label"] == "CALLS" && v["end"]["id"] == format!("routine:{name}")).unwrap_or_else(|| panic!("{name}"));
        let uses = graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == call["start"]["id"]);
        let mut uses: Vec<(String, String)> =
            uses.map(|v| (v["end"]["id"].as_str().unwrap().rsplit(['/', '.']).next().unwrap().to_string(), v["properties"]["access"].as_str().unwrap().to_string())).collect();
        uses.sort();
        assert_eq!(uses.iter().map(|(i, a)| (i.as_str(), a.as_str())).collect::<Vec<_>>(), expected, "{name}");
    }
    // MLM-136: with X"80" for flags file-offset only gets the size, and byte-count is not looked at (HRCLRHCALL3K).
    fs::write(work.join("p/src/m.cbl"), format!("{DATA}call \"CBL_READ_FILE\" using h off cnt x\"80\" buf\nstop run.\n")).unwrap();
    let out = command(&["analyze", "--compress", "none", "--project", "p", "-o", "out"]);
    assert_eq!(out.status.code(), Some(0), "{}", shown(&out));
    let graph = [lines("graph.ndjson"), lines("links.jsonl")].concat();
    let call = graph.iter().find(|v| v["label"] == "CALLS" && v["end"]["id"] == "routine:CBL_READ_FILE").unwrap();
    let uses = graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == call["start"]["id"]);
    let mut uses: Vec<(&str, &str)> =
        uses.map(|v| (v["end"]["id"].as_str().unwrap().rsplit(['/', '.']).next().unwrap(), v["properties"]["access"].as_str().unwrap())).collect();
    uses.sort_unstable();
    // MLB-042: the buffer is as it was, so that the CALL has no edge to it.
    assert_eq!(uses, [("H", "read"), ("OFF", "write")]);
    // What the CALL with these flags uses, how many definitions it makes, and whether the MOVE before it still reaches the DISPLAY.
    let edges = |items: &str, statements: &str| {
        fs::write(work.join("p/src/m.cbl"), format!("{}{statements}\nstop run.\n", DATA.replace("procedure division.", &format!("{items}procedure division.")))).unwrap();
        let out = command(&["analyze", "--compress", "none", "--project", "p", "-o", "out"]);
        assert_eq!(out.status.code(), Some(0), "{statements}: {}", shown(&out));
        let graph = [lines("graph.ndjson"), lines("links.jsonl")].concat();
        let call = graph.iter().find(|v| v["label"] == "CALLS" && v["end"]["id"] == "routine:CBL_READ_FILE").unwrap_or_else(|| panic!("{statements}"))["start"]["id"].clone();
        let name = |v: &Value| v.as_str().unwrap().rsplit(['/', '.']).next().unwrap().to_string();
        let mut uses: Vec<String> =
            graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == call).map(|v| format!("{} {}", name(&v["end"]["id"]), v["properties"]["access"].as_str().unwrap())).collect();
        uses.sort();
        let defines = graph.iter().filter(|v| v["label"] == "DEFINES_INTO" && v.to_string().contains(call.as_str().unwrap())).count();
        let reaches = graph.iter().filter(|v| v["label"] == "REACHES" && v.to_string().to_lowercase().contains("buf")).count();
        (uses, defines, reaches)
    };
    let kept = vec!["H read".to_string(), "OFF write".to_string()];
    let call = |flags: &str| format!("move \"WORLD\" to buf\ncall \"CBL_READ_FILE\" using h off cnt {flags} buf\ndisplay buf");
    let items = "01 fl pic x comp-x value 0.\n01 rn pic x(13) value \"CBL_READ_FILE\".\n78 k value x\"80\".\n";
    for flags in ["x\"80\"", "x'80'", "x\"8000\"", "by content x\"80\" by reference"] {
        // The CALL defines nothing, and the MOVE before it still reaches the DISPLAY.
        assert_eq!(edges(items, &call(flags)), (kept.clone(), 0, 1), "{flags}");
    }
    // The item with the name of the routine is read.
    assert_eq!(edges(items, "call rn using h off cnt x\"80\" buf").0, ["H read", "OFF write", "RN read"]);
    for flags in ["x\"00\"", "128", "h\"80\"", "0", "fl", "k", "\"é\""] {
        let (uses, defines, _) = edges(items, &call(flags));
        assert_eq!(defines, 1, "{flags}");
        assert!(uses.contains(&"buf write".to_string()) || uses.contains(&"BUF write".to_string()), "{flags}: {uses:?}");
    }
    // A group, a part and an element of a table as the buffer.
    let tables = "01 g.\n  03 gx pic x(5).\n01 t.\n  03 te pic x(5) occurs 2.\n";
    for buffer in ["g", "buf(1:2)", "te(1)"] {
        assert_eq!(edges(tables, &format!("call \"CBL_READ_FILE\" using h off cnt x\"80\" {buffer}")).0, kept, "{buffer}");
    }
    // MLB-081: what check and lint tell of a buffer without a value (HRCLRHCALL3K).
    let found = |way: &str, items: &str, statements: &str| {
        let data = DATA.replace("01 buf pic x(5) value \"HELLO\".", "01 buf pic x(5).").replace("procedure division.", &format!("{items}procedure division."));
        fs::write(work.join("m.cbl"), format!("{data}{statements}\nstop run.\n")).unwrap();
        let out = command(&[&[way, "--json"][..], &MF, &["m.cbl"]].concat());
        let all: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&out)));
        let told: Vec<String> = all["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| ["DAT001", "DAT002", "DAT003"].iter().any(|c| d.to_string().contains(c)))
            .map(|d| format!("{} {} {}", d["id"].as_str().unwrap(), d["severity"].as_str().unwrap(), d["text"].as_str().unwrap()))
            .collect();
        (out.status.code(), told)
    };
    let read = "call \"CBL_READ_FILE\" using h off cnt x\"80\" buf end-call";
    let never = "BUF is used, but never given a value";
    let after = format!("{read}\ndisplay buf");
    assert_eq!(found("check", "", &after), (Some(0), vec![format!("DAT003 info {never}")]));
    assert_eq!(found("lint", "", &after), (Some(1), vec![format!("DAT003 warning {never}")]));
    assert_eq!(found("check", "", &format!("display buf\n{read}")), (Some(0), vec![format!("DAT003 info {never}")]));
    assert_eq!(found("check", "", &format!("move \"WORLD\" to buf\n{read}")), (Some(0), vec!["DAT001 info BUF is given a value, but it is never used".to_string()]));
    for silent in [format!("move \"WORLD\" to buf\n{read}\ndisplay buf"), read.to_string()] {
        assert_eq!(found("check", "", &silent).1, [""; 0], "{silent}");
    }
    assert_eq!(found("check", "", &read.replace("x\"80\" buf", "x\"00\" buf\ndisplay buf")).1, [""; 0]);
    for (buffer, name) in [("g", "G"), ("te(1)", "TE")] {
        let told = found("check", tables, &format!("{}\ndisplay {buffer}", read.replace("buf end", &format!("{buffer} end")))).1;
        assert!(told.iter().any(|t| t.starts_with("DAT003") && t.contains(name)), "{buffer}: {told:?}");
    }
    // The CALL is still listed by `uses` among the lines which set or use the buffer.
    fs::write(work.join("m.cbl"), format!("{DATA}{after}\nstop run.\n")).unwrap();
    let out = command(&[&["uses"][..], &MF, &["m.cbl"]].concat());
    let listed = String::from_utf8(out.stdout).unwrap();
    let buffer = listed.lines().find(|l| l.to_lowercase().contains(" buf ")).unwrap_or_else(|| panic!("{listed}"));
    assert!(buffer.ends_with("used: 15  set or used: 14"), "{listed}");
    // MLB-082: through a program which forwards its parameter to the buffer.
    let through = |flags: &str| {
        let head = |name: &str| format!("identification division.\nprogram-id. {name}.\ndata division.\nworking-storage section.\n01 h pic x(4) comp-5 value 0.\n01 off pic x(8) comp-x value 0.\n01 cnt pic x(4) comp-x value 5.\n");
        fs::write(work.join("p/src/m.cbl"), format!("{}01 a pic x(5).\nprocedure division.\ncall \"SUB\" using a end-call\ndisplay a\nstop run.\n", head("MAIN"))).unwrap();
        let sub = format!("{}linkage section.\n01 p pic x(5).\nprocedure division using p.\ncall \"CBL_READ_FILE\" using h off cnt {flags} p end-call\ngoback.\n", head("SUB"));
        fs::write(work.join("p/src/sub.cbl"), sub).unwrap();
        let out = command(&[&["check", "--json"][..], &MF, &["p/src/m.cbl", "p/src/sub.cbl"]].concat());
        let told = String::from_utf8(out.stdout).unwrap();
        let out = command(&["analyze", "--compress", "none", "--project", "p", "-o", "out"]);
        assert_eq!(out.status.code(), Some(0), "{}", shown(&out));
        let graph = [lines("graph.ndjson"), lines("links.jsonl")].concat();
        let has = |label: &str, end: &str| graph.iter().filter(|v| v["label"] == label && v["end"]["id"].as_str().is_some_and(|id| id.to_uppercase().ends_with(end))).count();
        (told.contains("A is used, but never given a value"), has("USES", "SUB/P"), has("PASSES", "SUB/P"), has("PASSES", "MAIN/A"))
    };
    let (told, uses, forward, back) = through("x\"80\"");
    assert!(told && uses == 0 && forward > 0 && back > 0, "{:?}", (told, uses, forward, back));
    let (told, uses, forward, back) = through("x\"00\"");
    assert!(!told && uses > 0 && forward > 0 && back > 0, "{:?}", (told, uses, forward, back));
    fs::remove_file(work.join("p/src/sub.cbl")).unwrap();
    let check = |source: &str| {
        fs::write(work.join("m.cbl"), source).unwrap();
        let out = command(&[&["check", "--json"][..], &MF, &["m.cbl"]].concat());
        String::from_utf8(out.stdout).unwrap()
    };
    assert!(!check(&source).contains("the routine takes its bytes as they are"));
    // MDN-076: COMP-5 with the number of its bytes is COMP-5 (HRLHLHPDF40Q); COMP is not, whatever its bytes.
    let handle = "is not X(4) COMP-5: the routine takes its bytes as they are";
    assert!(!check(&source.replace("01 h pic x(4) comp-5 value 0", "01 h pic 9(8) comp-5 (4) value 0")).contains(handle));
    assert!(check(&source.replace("01 h pic x(4) comp-5 value 0", "01 h pic 9(8) comp (4) value 0")).contains(handle));
    let told = check(&source.replace("01 z pic x comp-x", "01 z pic 9").replace("01 h pic x(4) comp-5 value 0", "01 h pic x(4)"));
    for text in ["z, which is passed for flags of CALL \\\"CBL_READ_FILE\\\", is not X COMP-X", "h, which is passed for file-handle of CALL \\\"CBL_CLOSE_FILE\\\", is not X(4) COMP-5"] {
        assert!(told.contains(text), "{text}: {told}");
    }
    fs::remove_dir_all(&work).unwrap();
}

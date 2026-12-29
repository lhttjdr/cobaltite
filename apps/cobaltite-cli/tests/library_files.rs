//! The routines of Micro Focus for files, folders and names of files where a case needs more than its program: times and rights of
//! files, links, variables of the environment, an encoding (rows of design/cases/mf-library-files.tsv). The others are in
//! `library_file_cases.txt`; a file which another run has is in `two_runs.rs`. Each program runs with `run`, compiled and in Java.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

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
01 a pic x(20) value \"a.dat\".
01 b pic x(20) value \"b.dat\".
01 d.
03 d-size pic x(8) comp-x.
03 d-day pic x comp-x.
03 d-month pic x comp-x.
03 d-year pic x(2) comp-x.
03 d-hours pic x comp-x.
03 d-minutes pic x comp-x.
03 d-seconds pic x comp-x.
03 d-hundredths pic x comp-x.
01 rc pic 9(5).
";

fn program(more: &str, procedure: &str) -> Vec<u8> {
    format!("{DATA}{more}procedure division.\n{procedure}move 0 to return-code stop run.\n").into_bytes()
}

/// MLF-004: the example of HHCLCHCALL17, with the group of cbltypes.cpy written out.
#[test]
fn the_example_tells_the_size_hhclchcall17() {
    let work = work("library-files-mymain");
    let source = "program-id. MYMAIN.
working-storage section.
01  .
05  file-details.
07 cblte-fe-filesize pic x(8) comp-x.
07 cblte-fe-date.
09 cblte-fe-day pic x comp-x.
09 cblte-fe-month pic x comp-x.
09 cblte-fe-year pic x(2) comp-x.
07 cblte-fe-time.
09 cblte-fe-hours pic x comp-x.
09 cblte-fe-minutes pic x comp-x.
09 cblte-fe-seconds pic x comp-x.
09 cblte-fe-hundredths pic x comp-x.
procedure division.
call 'CBL_CHECK_FILE_EXIST' using 'mymain.cbl '
file-details
if  return-code not = 0
display 'File mymain.cbl does not exist (or error)'
else
display 'File mymain.cbl size is '
cblte-fe-filesize of file-details
end-if
move 0 to return-code
end program MYMAIN.
";
    // The name of the class in Java.
    // What Micro Focus shows of an X(8) COMP-X item is not known, so a rule has to tell it.
    let rules = work.join("shown.toml");
    fs::write(&rules, "format = 1\nname = 'shown'\nextends = ['MF']\n\n[run]\ndisplay-numbers = 'readable'\n").unwrap();
    let made = Made::new(&work.join("p"), source.replace("MYMAIN", "M").as_bytes(), &["--rules", rules.to_str().unwrap()]);
    made.each(&[], &|here| fs::write(here.join("mymain.cbl"), vec![b'x'; 1234]).unwrap(), &|way, _, out| {
        let text = String::from_utf8_lossy(&out.stdout);
        let size = text.trim_end().strip_prefix("File mymain.cbl size is ").unwrap_or_else(|| panic!("{way}: {}", shown(out)));
        assert_eq!((size.parse(), out.status.success()), (Ok(1234), true), "{way}: {size}");
    });
    made.each(&[], &|_| (), &|way, _, out| is(way, out, "File mymain.cbl does not exist (or error)\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-002 and MLF-007: the time is that of the last change (HRCLRHCALL1I), cut to hundredths, in the time zone of the run.
#[test]
fn the_time_of_the_last_change_hrclrhcall1i() {
    let work = work("library-files-time");
    let items = "01 q pic 99.\n01 y pic 9(4).\n";
    let shows: String = ["day", "month", "hours", "minutes", "seconds", "hundredths"].iter().map(|i| format!("move d-{i} to q display q\n")).collect();
    let made = Made::new(&work, &program(items, &format!("call \"CBL_CHECK_FILE_EXIST\" using a d\nmove d-year to y display y\n{shows}")), &[]);
    let before = |here: &Path| {
        let file = fs::File::create(here.join("a.dat")).unwrap();
        // 2001-02-03 20:05:06.789 UTC.
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_millis(981_230_706_789)).unwrap();
    };
    made.each(&[("TZ", "UTC")], &before, &|way, _, out| is(way, out, "2001\n03\n02\n20\n05\n06\n78\n"));
    if cfg!(unix) {
        made.each(&[("TZ", "Asia/Tokyo")], &before, &|way, _, out| is(way, out, "2001\n04\n02\n05\n05\n06\n78\n"));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-013: a target which "exists as a read-only file" is 9/37 (mgcblr of Server Express 4.0 SP2), and stays. MLF-035: the number of a
/// failure for want of a right to the folder is UCA057 (HRCLRHCALL7J, HRERRHRERR13).
#[test]
#[cfg(unix)]
fn without_the_rights_hrerrhrerr13() {
    use std::os::unix::fs::PermissionsExt;
    let work = work("library-files-rights");
    let set = |path: &Path, mode: u32| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    fs::write(work.join("probe"), "").unwrap();
    set(&work.join("probe"), 0o444);
    if fs::OpenOptions::new().write(true).open(work.join("probe")).is_ok() {
        eprintln!("Skipped: this user can write every file.");
        return;
    }
    let before = |here: &Path| {
        fs::write(here.join("a.dat"), "new").unwrap();
        fs::write(here.join("b.dat"), "old").unwrap();
        set(&here.join("b.dat"), 0o444);
        fs::create_dir(here.join("dir")).unwrap();
        fs::write(here.join("dir/c.dat"), "c").unwrap();
        set(&here.join("dir"), 0o555);
    };
    let read_only = "call \"CBL_COPY_FILE\" using a b\nmove return-code to rc display rc\n";
    let of_folder = "call \"CBL_COPY_FILE\" using a \"dir/a.dat\"\nmove return-code to rc display rc
call \"CBL_DELETE_FILE\" using \"dir/c.dat\"\nmove return-code to rc display rc
call \"CBL_RENAME_FILE\" using \"dir/c.dat\" \"dir/d.dat\"\nmove return-code to rc display rc
call \"CBL_CREATE_DIR\" using \"dir/e\"\nmove return-code to rc display rc\n";
    let look = |here: &Path| {
        set(&here.join("dir"), 0o755);
        assert_eq!((fs::read(here.join("b.dat")).unwrap(), names(&here.join("dir"))), (b"old".to_vec(), vec!["c.dat".to_string()]));
    };
    Made::new(&work.join("p"), &program("", read_only), &[]).each(&[], &before, &|way, here, out| {
        look(here);
        is(way, out, "14629\n");
    });
    Made::new(&work.join("q"), &program("", of_folder), &["--unspecified", "UCA057=unguaranteed"]).each(&[], &before, &|way, here, out| {
        look(here);
        is(way, out, "14629\n14629\n14629\n14629\n");
    });
    Made::new(&work.join("r"), &program("", of_folder), &[]).each(&[], &before, &|way, here, out| {
        look(here);
        assert!(!out.status.success() && out.stdout.is_empty() && shown(out).contains("UCA057"), "{way}: {}", shown(out));
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-035: a full disk is 9/007 with `unguaranteed` (HRERRHRERR0A).
#[test]
#[cfg(target_os = "linux")]
fn a_full_disk_hrerrhrerr0a() {
    let work = work("library-files-full");
    let source = program("", "call \"CBL_COPY_FILE\" using a \"/dev/full\"\nmove return-code to rc display rc\n");
    Made::new(&work, &source, &["--unspecified", "UCA057=unguaranteed"]).each(&[], &|here| fs::write(here.join("a.dat"), "x").unwrap(), &|way, _, out| is(way, out, "14599\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-101: a copy which fails half way leaves the target without what it had. Reading /proc/self/mem from its beginning fails after the open.
#[test]
#[cfg(target_os = "linux")]
fn a_copy_which_fails_has_emptied_the_target_hrclrhcall1m() {
    let work = work("library-files-half");
    let source = program("", "display \"start\"\ncall \"CBL_COPY_FILE\" using \"/proc/self/mem\" b\ndisplay \"after\"\n");
    Made::new(&work, &source, &[]).each(&[], &|here| fs::write(here.join("b.dat"), "old").unwrap(), &|way, here, out| {
        assert_eq!(String::from_utf8_lossy(&out.stdout), "start\n", "{way}: {}", shown(out));
        assert!(!out.status.success() && shown(out).contains("CBL_COPY_FILE"), "{way}: {}", shown(out));
        assert_eq!((fs::read(here.join("b.dat")).unwrap(), names(here)), (Vec::new(), vec!["b.dat".to_string()]), "{way}");
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-102 and MLB-077: "a.dat/" is no name of a file, for each routine which gets one, also after CBL_CHANGE_DIR: nothing is deleted, emptied or
/// written (UCA053, UCA057: HRCLRHCALL7J, HRERRHRERR0B); "link/" is the folder which the link names (HRERRHRERR0N).
#[test]
#[cfg(unix)]
fn a_separator_at_the_end_names_a_folder_hrclrhcall7j() {
    let work = work("library-files-separator");
    let items = "01 three pic x comp-x value 3.\n01 z pic x comp-x value 0.\n01 h pic x(4) comp-5 value 0.\n";
    let calls = [
        "\"CBL_DELETE_FILE\" using \"a.dat/\"",
        "\"CBL_CHECK_FILE_EXIST\" using \"a.dat/\" d",
        "\"CBL_COPY_FILE\" using \"a.dat/\" \"new\"",
        "\"CBL_COPY_FILE\" using b \"a.dat/\"",
        "\"CBL_COPY_FILE\" using b \"new/\"",
        "\"CBL_RENAME_FILE\" using \"a.dat/\" \"a.dat/x\"",
        "\"CBL_OPEN_FILE\" using \"a.dat/\" three z z h",
        "\"CBL_CREATE_FILE\" using \"a.dat/\" three z z h",
        "\"CBL_CREATE_FILE\" using \"new/\" three z z h",
        "\"CBL_DELETE_FILE\" using \"link/\"",
        "\"CBL_CHANGE_DIR\" using \"dir\"",
        "\"CBL_DELETE_FILE\" using \"../a.dat/\"",
        "\"CBL_CREATE_FILE\" using \"../a.dat/\" three z z h",
    ];
    let procedure: String = calls.iter().map(|call| format!("call {call}\nmove return-code to rc display rc\n")).collect();
    let made = Made::new(&work, &program(items, &procedure), &["--unspecified", "UCA053=unguaranteed", "--unspecified", "UCA057=unguaranteed"]);
    let before = |here: &Path| {
        fs::write(here.join("a.dat"), "1234567").unwrap();
        fs::write(here.join("b.dat"), "b").unwrap();
        fs::create_dir(here.join("dir")).unwrap();
        std::os::unix::fs::symlink("dir", here.join("link")).unwrap();
    };
    made.each(&[], &before, &|way, here, out| {
        is(way, out, &format!("{}14613\n00000\n14601\n14601\n", "14601\n".repeat(9)));
        assert_eq!(names(here), ["a.dat", "b.dat", "dir", "link"], "{way}");
        assert_eq!((fs::read(here.join("a.dat")).unwrap(), fs::read(here.join("b.dat")).unwrap()), (b"1234567".to_vec(), b"b".to_vec()), "{way}");
    });
    fs::remove_dir_all(&work).unwrap();
}

/// The name of a folder as the system gives the current one: on Windows without the "\\\\?\\" of `canonicalize`.
fn whole(folder: &Path) -> String {
    let name = fs::canonicalize(folder).unwrap().to_str().unwrap().to_string();
    name.strip_prefix(r"\\?\").map_or(name.clone(), String::from)
}

/// MLF-029 to MLF-033 and MLF-066: the name of the current folder. CBL_GET_CURRENT_DIR puts one with a space into quotation marks, which
/// count for its length (HRCLRHCALL2C); CBL_READ_DIR does not (fhdire of Server Express 4.0 SP2).
#[test]
fn the_name_of_the_current_folder_hrclrhcall2c_fhdire() {
    let work = work("library-files-current");
    let items = "01 e pic x(300).\n01 n pic x(4) comp-5 value 300.\n01 fl pic x(4) comp-5 value 0.\n01 k pic x comp-x value 255.\n01 l pic x(255).\n";
    let get = "call \"CBL_GET_CURRENT_DIR\" using by value fl by value n by reference e\nmove return-code to rc display rc display e(1:250)\n";
    let procedure = format!(
        "{get}perform varying n from 300 by -1 until e(n:1) not = space continue end-perform
move spaces to e
{get}subtract 1 from n
move all \".\" to e
{get}call \"CBL_READ_DIR\" using l k
move return-code to rc display rc display l(1:250)
"
    );
    let made = Made::new(&work.join("p"), &program(items, &procedure), &[]);
    let spaced = Made::new(&work.join("q"), &program(items, &format!("call \"CBL_CHANGE_DIR\" using '\"a b\"'\n{procedure}")), &[]);
    let line = |text: &str| format!("{text:<250}\n");
    made.each(&[], &|_| (), &|way, here, out| {
        let folder = whole(here);
        assert!(folder.len() < 200 && !folder.contains(' '), "{folder}");
        is(way, out, &format!("00000\n{0}00000\n{0}00128\n{1}00000\n{0}", line(&folder), line(&".".repeat(250))));
    });
    spaced.each(&[], &|here| fs::create_dir(here.join("a b")).unwrap(), &|way, here, out| {
        let folder = whole(&here.join("a b"));
        let quoted = line(&format!("\"{folder}\""));
        is(way, out, &format!("00000\n{quoted}00000\n{quoted}00128\n{1}00000\n{0}", line(&folder), line(&".".repeat(250))));
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-026: OPEN finds its files in the folder which CBL_CHANGE_DIR made the current one (HRCLRHCALL1H), a file which is open stays where it
/// is, and a command which OPEN starts (BKFHFHNAMES014) is in it too.
#[test]
#[cfg(unix)]
fn open_after_a_change_of_the_folder_hrclrhcall1h_bkfhfhnames014() {
    let work = work("library-files-change");
    let source = "identification division.
program-id. M.
environment division.
input-output section.
file-control.
select f assign to \"f.txt\" organization line sequential.
select g assign to \"g.txt\" organization line sequential.
select p assign to \"<ls\" organization line sequential.
data division.
file section.
fd f.
01 f-r pic x(5).
fd g.
01 g-r pic x(5).
fd p.
01 p-r pic x(20).
working-storage section.
01 rc pic 9(5).
procedure division.
open output f
call \"CBL_CHANGE_DIR\" using \"dir\"
move return-code to rc display rc
move \"outer\" to f-r write f-r
open output g
move \"inner\" to g-r write g-r
close f g
open input p
read p at end display \"none\" not at end display p-r end-read
close p
open input g
read g at end display \"none\" not at end display g-r end-read
close g
stop run.
";
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    Made::new(&work.join("p"), source.as_bytes(), &["--rules", rules.to_str().unwrap()]).each(&[], &|here| fs::create_dir(here.join("dir")).unwrap(), &|way, here, out| {
        is(way, out, "00000\ng.txt               \ninner\n");
        assert_eq!((names(here), names(&here.join("dir"))), (vec!["dir".to_string(), "f.txt".to_string()], vec!["g.txt".to_string()]), "{way}");
        assert_eq!(fs::read_to_string(here.join("f.txt")).unwrap(), "outer\n", "{way}");
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-026: a Filename of the class library (clflnm0c of Server Express 4.0 SP2) is looked for in the changed folder (HRCLRHCALL1H) too.
#[test]
fn filename_after_a_change_of_the_folder_clflnm0c() {
    let work = work("library-files-filename");
    let source = "identification division.
program-id. M.
environment division.
object section.
class-control.
Filename is class \"filename\".
data division.
working-storage section.
01 f object reference.
01 r pic 99 comp-5.
01 q pic 99.
01 name-of-file pic x(6) value z\"a.dat\".
procedure division.
invoke Filename \"withValue\" using name-of-file returning f
invoke f \"exists\" returning r
move r to q display q
call \"CBL_CHANGE_DIR\" using \"dir\"
invoke f \"exists\" returning r
move r to q display q
stop run.
";
    let before = |here: &Path| {
        fs::create_dir(here.join("dir")).unwrap();
        fs::write(here.join("dir/a.dat"), "x").unwrap();
    };
    Made::new(&work, source.as_bytes(), &[]).each(&[], &before, &|way, _, out| is(way, out, "00\n01\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-082: a link is what is deleted or renamed; its file is what is copied and told of (HRCLRHCALL0A).
#[test]
#[cfg(unix)]
fn symbolic_links_hrclrhcall0a() {
    let work = work("library-files-links");
    let source = program(
        "",
        "call \"CBL_CHECK_FILE_EXIST\" using a d
move d-size to rc display rc
call \"CBL_COPY_FILE\" using a b
call \"CBL_RENAME_FILE\" using a \"c.dat\"
move return-code to rc display rc
call \"CBL_DELETE_FILE\" using \"other\"
move return-code to rc display rc
",
    );
    let before = |here: &Path| {
        fs::write(here.join("file"), "1234567").unwrap();
        for link in ["a.dat", "other"] {
            std::os::unix::fs::symlink("file", here.join(link)).unwrap();
        }
    };
    Made::new(&work, &source, &[]).each(&[], &before, &|way, here, out| {
        is(way, out, "00007\n00000\n00000\n");
        assert_eq!(names(here), ["b.dat", "c.dat", "file"], "{way}");
        assert!(fs::symlink_metadata(here.join("c.dat")).unwrap().is_symlink() && !fs::symlink_metadata(here.join("b.dat")).unwrap().is_symlink(), "{way}");
        assert_eq!(fs::read(here.join("b.dat")).unwrap(), b"1234567", "{way}");
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-083: the mapping of file names counts for each routine of files (BKFHFHNAMEU002), also after CBL_CHANGE_DIR (HRCLRHCALL1H), and not
/// for the names of folders.
#[test]
#[cfg(unix)]
fn names_are_mapped_as_for_open_bkfhfhnameu002() {
    let work = work("library-files-names");
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    let source = program(
        "",
        "call \"CBL_CHECK_FILE_EXIST\" using \"$data/a.dat\" d
move d-size to rc display rc
call \"CBL_COPY_FILE\" using \"$data/a.dat\" \"$data/b.dat\"
move return-code to rc display rc
call \"CBL_RENAME_FILE\" using \"$data/a.dat\" \"$data/c.dat\"
move return-code to rc display rc
call \"CBL_DELETE_FILE\" using \"$data/b.dat\"
move return-code to rc display rc
call \"CBL_CREATE_DIR\" using \"name\"
move return-code to rc display rc
call \"CBL_CHANGE_DIR\" using \"one\"
call \"CBL_CHECK_FILE_EXIST\" using \"name\" d
move d-size to rc display rc
",
    );
    let before = |here: &Path| {
        fs::create_dir(here.join("one")).unwrap();
        fs::write(here.join("one/a.dat"), "abc").unwrap();
    };
    let made = Made::new(&work.join("p"), &source, &["--rules", rules.to_str().unwrap()]);
    made.each(&[("data", "one"), ("dd_name", "c.dat")], &before, &|way, here, out| {
        is(way, out, "00003\n00000\n00000\n00000\n00000\n00003\n");
        assert_eq!((names(here), names(&here.join("one"))), (vec!["name".to_string(), "one".to_string()], vec!["c.dat".to_string()]), "{way}");
    });
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-053: the program SPLTJOIN of HRCLRHCALL0B, on Windows with environ "dos", as printed, else with "unix"; the group of cbltypes.cpy is written out with 24 bytes.
#[test]
fn the_example_splits_and_joins_hrclrhcall0b() {
    let source = "$set constant environ \"ENVIRON\"
identification division.
program-id. M.
environment division.
data division.
working-storage section.
01 split-buffer                     pic x(65).
01 split-params.
03  cblte-sj-param-length            pic x(2) comp-x value 24.
03  cblte-sj-split-join-flag1        pic x comp-x value 0.
03  cblte-sj-split-join-flag2        pic x comp-x.
03  cblte-sj-device-offset           pic x(2) comp-x.
03  cblte-sj-device-length           pic x(2) comp-x.
03  cblte-sj-basename-offset         pic x(2) comp-x.
03  cblte-sj-basename-length         pic x(2) comp-x.
03  cblte-sj-extension-offset        pic x(2) comp-x.
03  cblte-sj-extension-length        pic x(2) comp-x.
03  cblte-sj-total-length            pic x(2) comp-x.
03  cblte-sj-split-buf-len           pic x(2) comp-x value 65.
03  cblte-sj-join-buf-len            pic x(2) comp-x value 65.
03  cblte-sj-first-component-length  pic x(2) comp-x.
01 join-buffer              pic x(65).
01 path-buffer              pic x(65).
01 basename-buffer          pic x(65).
01 extension-buffer         pic x(3) value \"cbl\".
procedure division.
move 65 to cblte-sj-split-buf-len
cblte-sj-join-buf-len
move 1 to cblte-sj-split-join-flag1
$if environ = \"unix\"
move \"/dir/file.ext\" to split-buffer
$else
move \"a:\\dir\\file.ext\" to split-buffer
$end
move 1 to cblte-sj-split-join-flag1
move 24 to cblte-sj-param-length
call \"CBL_SPLIT_FILENAME\" using split-params
split-buffer
move 1 to cblte-sj-extension-offset
move 3 to cblte-sj-extension-length
call \"CBL_JOIN_FILENAME\" using split-params
join-buffer
split-buffer
split-buffer
extension-buffer
$if environ = \"unix\"
if join-buffer = \"/DIR/FILE.CBL\" then
$else
if join-buffer = \"A:\\DIR\\FILE.CBL\" then
$end
display \"first test passed\"
else
display \"first test failed\"
end-if
move 1 to cblte-sj-device-offset
cblte-sj-basename-offset
cblte-sj-extension-offset
move length of path-buffer to cblte-sj-device-length
move length of basename-buffer
to cblte-sj-basename-length
move length of extension-buffer
to cblte-sj-extension-length
move length of join-buffer to cblte-sj-join-buf-len
move 0 to cblte-sj-split-join-flag1
move 24 to cblte-sj-param-length
$if environ = \"unix\"
move \"/path\" to path-buffer
$else
move \"c:\\path\" to path-buffer
$end
move \"basename\" to basename-buffer
move \"ext\" to extension-buffer
call \"CBL_JOIN_FILENAME\" using split-params
join-buffer
path-buffer
basename-buffer
extension-buffer
$if environ = \"unix\"
if join-buffer = \"/path/basename.ext\" then
$else
if join-buffer = \"c:\\path\\basename.ext\" then
$end
display \"second test passed\"
else
display \"second test failed\"
end-if
stop run.
";
    let source = source.replacen("ENVIRON", if cfg!(windows) { "dos" } else { "unix" }, 1);
    let work = work("library-files-spltjoin");
    Made::new(&work, source.as_bytes(), &[]).each(&[], &|_| (), &|way, _, out| is(way, out, "first test passed\nsecond test passed\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-086: "表", X"955C" of Shift_JIS, whose second byte is that of a backslash: it separates nothing (BKFHFHNAMEU002), and the second
/// byte of "ヂ", X"8361", is no letter.
#[test]
#[cfg(target_os = "linux")]
fn names_in_shift_jis_bkfhfhnameu002() {
    use std::os::unix::ffi::OsStringExt;
    let work = work("library-files-sjis");
    let items = "01 sb pic x(20) value \"/d/@.dat\".
01 jb pic x(20).
01 sj.
03 filler pic x(2) comp-x value 24.
03 f1 pic x comp-x value 1.
03 filler pic x comp-x value 0.
03 p-o pic x(2) comp-x.
03 p-l pic x(2) comp-x.
03 filler pic x(8).
03 filler pic x(2) comp-x.
03 filler pic x(2) comp-x value 20.
03 filler pic x(2) comp-x value 20.
03 filler pic x(2) comp-x.
";
    let procedure = "call \"CBL_SPLIT_FILENAME\" using sj sb
move p-l to rc display rc
call \"CBL_JOIN_FILENAME\" using sj jb sb sb sb
display jb
call \"CBL_COPY_FILE\" using \"@.dat\" b
move return-code to rc display rc
";
    let source = String::from_utf8(program(items, procedure)).unwrap();
    for (encoding, bytes) in [("Shift_JIS", &b"\x95\x5C\x83\x61"[..]), ("UTF-8", "表ヂ".as_bytes())] {
        let mut text = Vec::new();
        for (i, part) in source.split('@').enumerate() {
            if i > 0 {
                text.extend_from_slice(bytes);
            }
            text.extend_from_slice(part.as_bytes());
        }
        let name = std::ffi::OsString::from_vec([bytes, b".dat"].concat());
        let made = Made::new(&work.join(encoding), &text, &["--encoding", encoding]);
        made.each(&[("LC_ALL", "C.UTF-8")], &|here| fs::write(here.join(&name), "x").unwrap(), &|way, here, out| {
            let mut joined = [b"/D/", bytes, b".DAT"].concat();
            joined.resize(20, b' ');
            let split = [b"00002\n", &joined[..], b"\n"].concat();
            assert!(out.stdout.starts_with(&split), "{way} {encoding}: {}", shown(out));
            if way == "java" && encoding == "Shift_JIS" {
                // The JVM cannot give a file system these bytes: it says so and makes no file.
                assert!(!out.status.success() && shown(out).contains("not supported in Java") && !here.join("b.dat").exists(), "{}", shown(out));
                return;
            }
            assert!(out.status.success() && out.stdout.ends_with(b"\n00000\n") && here.join("b.dat").exists(), "{way} {encoding}: {}", shown(out));
        });
    }
    fs::remove_dir_all(&work).unwrap();
}

/// MLF-064 and MLF-097: what the routines read and write of their arguments (HRCLRHCALL1I, HRCLRHCALL1M, HRCLRHCALL1S, HRCLRHCALL3R,
/// HRCLRHCALL1N, HRCLRHCALL1R, HRCLRHCALL1H, HRCLRHCALL2C, HRCLRHCALL4D, HRCLRHCALL2S, HRCLRHCALL2T, fhdire).
#[test]
fn graph_of_the_file_routines() {
    let work = work("library-files-graph");
    let items = "01 fl pic x(4) comp-5 value 0.\n01 n pic x(4) comp-5 value 20.\n01 k pic x comp-x value 20.\n01 g pic x(24).\n01 c pic x(20).\n01 u pic x comp-x.\n01 v pic x comp-x.\n01 w pic x comp-x.\n";
    let calls = "call \"CBL_CHECK_FILE_EXIST\" using a d
call \"CBL_COPY_FILE\" using a b
call \"CBL_DELETE_FILE\" using a
call \"CBL_RENAME_FILE\" using a b
call \"CBL_CREATE_DIR\" using a
call \"CBL_DELETE_DIR\" using a
call \"CBL_CHANGE_DIR\" using a
call \"CBL_READ_DIR\" using a k
call \"CBL_GET_CURRENT_DIR\" using by value fl by value n by reference a
call \"CBL_SPLIT_FILENAME\" using g a
call \"CBL_JOIN_FILENAME\" using g a b c d
call \"CBL_LOCATE_FILE\" using a u g v w
";
    fs::create_dir_all(work.join("p/src")).unwrap();
    fs::write(work.join("p/src/m.cbl"), program(items, calls)).unwrap();
    fs::write(work.join("p/cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let command = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    let out = command(&["analyze", "--compress", "none", "--project", "p", "-o", "out"]);
    assert_eq!(out.status.code(), Some(0), "{}", shown(&out));
    let lines = |file: &str| fs::read_to_string(work.join("out").join(file)).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<Value>>();
    let graph = [lines("graph.ndjson"), lines("links.jsonl")].concat();
    let all: [(&str, &[(&str, &str)]); 12] = [
        ("CBL_CHECK_FILE_EXIST", &[("A", "read"), ("D", "write")]),
        ("CBL_COPY_FILE", &[("A", "read"), ("B", "read")]),
        ("CBL_DELETE_FILE", &[("A", "read")]),
        ("CBL_RENAME_FILE", &[("A", "read"), ("B", "read")]),
        ("CBL_CREATE_DIR", &[("A", "read")]),
        ("CBL_DELETE_DIR", &[("A", "read")]),
        ("CBL_CHANGE_DIR", &[("A", "read")]),
        ("CBL_READ_DIR", &[("A", "write"), ("K", "read")]),
        ("CBL_GET_CURRENT_DIR", &[("A", "write"), ("FL", "read"), ("N", "read")]),
        ("CBL_SPLIT_FILENAME", &[("A", "update"), ("G", "update")]),
        ("CBL_JOIN_FILENAME", &[("A", "write"), ("B", "read"), ("C", "read"), ("D", "read"), ("G", "update")]),
        ("CBL_LOCATE_FILE", &[("A", "read"), ("G", "update"), ("U", "read"), ("V", "write"), ("W", "update")]),
    ];
    for (name, expected) in all {
        let call = graph.iter().find(|v| v["label"] == "CALLS" && v["end"]["id"] == format!("routine:{name}")).unwrap_or_else(|| panic!("{name}"));
        let uses = graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == call["start"]["id"]);
        let mut uses: Vec<(String, String)> =
            uses.map(|v| (v["end"]["id"].as_str().unwrap().rsplit(['/', '.']).next().unwrap().to_string(), v["properties"]["access"].as_str().unwrap().to_string())).collect();
        uses.sort();
        // The status of each goes to RETURN-CODE too (HRCLRHCALL18).
        let mut expected = [expected, &[("RETURN-CODE", "write")][..]].concat();
        expected.sort();
        assert_eq!(uses.iter().map(|(i, a)| (i.as_str(), a.as_str())).collect::<Vec<_>>(), expected, "{name}");
    }
    // `check` has nothing to say of them, and names an argument which is too short (HRCLRHCALL1I).
    let check = |source: &[u8]| {
        fs::write(work.join("m.cbl"), source).unwrap();
        String::from_utf8(command(&[&["check", "--json"][..], &MF, &["m.cbl"]].concat()).stdout).unwrap()
    };
    let told = check(&program(items, calls));
    assert!(!told.contains("a routine of the Micro Focus library"), "{told}");
    let told = check(&program("01 short pic x(14).\n", "call \"CBL_CHECK_FILE_EXIST\" using a short\n"));
    assert!(told.contains("with an item for file-details which is shorter than its 16 bytes (HRCLRHCALL1I)"), "{told}");
    fs::remove_dir_all(&work).unwrap();
}

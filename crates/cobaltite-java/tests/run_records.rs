//! What two runs tell each other of a file which both have open: a run in Java and one of `cobaltite run` or a compiled program see the same bytes
//! (`RunRecords` in CobolFile.java, `run_records` of cobaltite-runtime). For a record which another file has locked: BKFHFHSHAFS012.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use cobaltite_runtime::run_records::{Area, Member, RunRecords};

mod common;

/// Does what each line says, and answers with a line.
const PROBE: &str = r#"
import java.io.*;
import java.nio.file.*;

public class RecordsProbe {
    public static void main(String[] names) throws Exception {
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in));
        Path path = Paths.get(names[0]);
        CobolFile.RunRecords runs = null;
        CobolFile.RunRecords.Member member = null;
        for (String line = in.readLine(); line != null; line = in.readLine()) {
            String[] w = line.split(" ");
            String answer = "ok";
            try {
                switch (w[0]) {
                    case "join":
                        try (CobolFile.RunRecords.Turn turn = CobolFile.RunRecords.join(path)) {
                            runs = turn.runs;
                            member = runs.member();
                            for (int i = 1; i < w.length; i++) {
                                member.enter(CobolFile.RunRecords.Area.valueOf(w[i]));
                            }
                        }
                        break;
                    case "leave":
                        member.leave();
                        break;
                    case "layout":
                        member.enterLayout(Long.parseLong(w[1]));
                        break;
                    case "differ":
                        answer = "" + runs.othersDiffer(Long.parseLong(w[1]));
                        break;
                    case "others":
                        answer = "";
                        for (CobolFile.RunRecords.Area area : CobolFile.RunRecords.Area.values()) {
                            answer += runs.others(area) ? 1 : 0;
                        }
                        break;
                    case "unnumbered":
                        // As on Windows, where the system gives files no number.
                        java.lang.reflect.Field numbered = CobolFile.RunRecords.class.getDeclaredField("file");
                        numbered.setAccessible(true);
                        numbered.set(runs, null);
                        break;
                    case "hold":
                        runs.hold();
                        break;
                    case "place":
                        answer = "" + runs.isAtItsPlace();
                        break;
                    case "changes":
                        answer = "" + runs.changes();
                        break;
                    case "locked":
                        answer = "" + runs.locked(Long.parseLong(w[1]));
                        break;
                    case "later":
                        answer = "" + CobolFile.RunRecords.isOfLaterVersion(path.resolveSibling(w[1]));
                        break;
                    case "order":
                        // Each file has its number in it.
                        java.util.List<Path> files = new java.util.ArrayList<>();
                        try (DirectoryStream<Path> all = Files.newDirectoryStream(path.resolveSibling("names"))) {
                            all.forEach(files::add);
                        }
                        files.sort(CobolFile.RunRecords::order);
                        answer = "";
                        for (Path file : files) {
                            answer += Files.readString(file);
                        }
                        break;
                    case "publish":
                        runs.publish(Long.parseLong(w[1]), Integer.parseInt(w[2]));
                        break;
                    case "badchecksum":
                        Path badPath = path.resolveSibling("bad-records");
                        try (java.nio.channels.FileChannel ch = java.nio.channels.FileChannel.open(badPath, StandardOpenOption.READ, StandardOpenOption.WRITE, StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING)) {
                            CobolFile.RunRecords.Description d = new CobolFile.RunRecords.Description(0, 4, new long[0], new long[0], new boolean[0], new int[0]);
                            CobolFile.RunRecords.writeHeader(ch, new CobolFile.RunRecords.Header(d, new long[] {4, 0}, new long[] {0, 0}));
                            CobolFile.RunRecords.writeVersion2(ch);
                            CobolFile.RunRecords.Entry entry = new CobolFile.RunRecords.Entry(CobolFile.RunRecords.WRITE, 0, 4, new byte[] {'a', 'b', 'c', 'd'});
                            CobolFile.RunRecords.appendEntry(ch, CobolFile.RunRecords.entriesAt(d), entry);
                            byte[] all = Files.readAllBytes(badPath);
                            all[all.length - 1] ^= 1;
                            Files.write(badPath, all);
                            CobolFile.RunRecords.readEntries(ch, CobolFile.RunRecords.entriesAt(d), 4);
                            answer = "ok";
                        } catch (IOException e) {
                            answer = "error";
                        }
                        break;
                    case "between":
                        // The data file has the changes, and the run stops after the entries were cut: nothing is written any more.
                        Path between = path.resolveSibling("between-records");
                        try (java.nio.channels.FileChannel ch = java.nio.channels.FileChannel.open(between, StandardOpenOption.READ, StandardOpenOption.WRITE, StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING)) {
                            CobolFile.RunRecords.Description d = new CobolFile.RunRecords.Description(0, 4, new long[0], new long[0], new boolean[0], new int[0]);
                            long at = CobolFile.RunRecords.entriesAt(d);
                            CobolFile.RunRecords.writeHeader(ch, new CobolFile.RunRecords.Header(d, new long[] {4, 1}, new long[] {8, 2}));
                            CobolFile.RunRecords.writeVersion2(ch);
                            CobolFile.RunRecords.appendEntry(ch, at, new CobolFile.RunRecords.Entry(CobolFile.RunRecords.WRITE, 0, 4, new byte[] {'a', 'b', 'c', 'd'}));
                            try {
                                CobolFile.RunRecords.beginAgain(new Stopping(ch), d, new long[] {8, 2});
                                answer = "not stopped";
                            } catch (IOException e) {
                                CobolFile.RunRecords.Header h = CobolFile.RunRecords.readHeader(ch);
                                answer = e.getMessage() + " " + (ch.size() - at) + " " + h.a[0] + " " + h.a[1] + " " + h.b[0] + " " + h.b[1];
                            }
                            CobolFile.RunRecords.beginAgain(ch, d, new long[] {8, 2});
                            CobolFile.RunRecords.Header h = CobolFile.RunRecords.readHeader(ch);
                            answer += ", " + (ch.size() - at) + " " + h.a[0] + " " + h.a[1] + " " + h.b[0] + " " + h.b[1];
                        }
                        break;
                    case "count":
                        for (int i = 0; i < Integer.parseInt(w[1]); i++) {
                            try (CobolFile.RunRecords.Turn turn = runs.turn(true)) {
                                Path number = turn.runs.path().resolveSibling("number");
                                Files.writeString(number, "" + (Integer.parseInt(Files.readString(number)) + 1));
                            }
                        }
                        break;
                    default:
                        answer = "?";
                }
            } catch (IOException e) {
                answer = e.getMessage();
            }
            System.out.println(answer);
        }
    }

    /** A file of a run which is killed at the first thing it writes. */
    static class Stopping extends java.nio.channels.FileChannel {
        final java.nio.channels.FileChannel of;
        Stopping(java.nio.channels.FileChannel of) { this.of = of; }
        @Override public int write(java.nio.ByteBuffer b, long at) throws IOException { throw new IOException("stopped"); }
        @Override public int write(java.nio.ByteBuffer b) throws IOException { throw new IOException("stopped"); }
        @Override public long write(java.nio.ByteBuffer[] b, int from, int n) throws IOException { throw new IOException("stopped"); }
        @Override public long transferFrom(java.nio.channels.ReadableByteChannel c, long at, long n) throws IOException { throw new IOException("stopped"); }
        @Override public int read(java.nio.ByteBuffer b) throws IOException { return of.read(b); }
        @Override public long read(java.nio.ByteBuffer[] b, int from, int n) throws IOException { return of.read(b, from, n); }
        @Override public int read(java.nio.ByteBuffer b, long at) throws IOException { return of.read(b, at); }
        @Override public long position() throws IOException { return of.position(); }
        @Override public java.nio.channels.FileChannel position(long at) throws IOException { of.position(at); return this; }
        @Override public long size() throws IOException { return of.size(); }
        @Override public java.nio.channels.FileChannel truncate(long at) throws IOException { of.truncate(at); return this; }
        @Override public void force(boolean all) throws IOException { of.force(all); }
        @Override public long transferTo(long at, long n, java.nio.channels.WritableByteChannel c) throws IOException { return of.transferTo(at, n, c); }
        @Override public java.nio.MappedByteBuffer map(MapMode mode, long at, long n) throws IOException { return of.map(mode, at, n); }
        @Override public java.nio.channels.FileLock lock(long at, long n, boolean shared) throws IOException { return of.lock(at, n, shared); }
        @Override public java.nio.channels.FileLock tryLock(long at, long n, boolean shared) throws IOException { return of.tryLock(at, n, shared); }
        @Override protected void implCloseChannel() { }
    }
}
"#;

struct Java {
    run: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
}

impl Java {
    fn say(&mut self, line: &str) {
        writeln!(self.to, "{line}").unwrap();
        self.to.flush().unwrap();
    }

    fn answer(&mut self) -> String {
        let mut answer = String::new();
        self.from.read_line(&mut answer).unwrap();
        answer.trim_end().to_string()
    }

    fn ask(&mut self, line: &str) -> String {
        self.say(line);
        self.answer()
    }
}

fn own(path: &std::path::Path, areas: &[Area]) -> Member {
    let (runs, _turn) = RunRecords::join(path).unwrap();
    let member = runs.member();
    areas.iter().for_each(|a| member.enter(*a).unwrap());
    member
}

fn sets(all: &[u8]) -> BTreeSet<u8> {
    all.iter().copied().collect()
}

/// The order in which the gates of several names are taken is the same in both, that of the bytes, also for names which are no text in the encoding of the system; and a pipe with
/// the name of the file does not stop the look at it.
#[cfg(target_os = "linux")]
fn names_and_pipes(java: &mut Java, folder: &std::path::Path) {
    use std::os::unix::ffi::OsStrExt;
    let mut names: Vec<&[u8]> = vec![b"a\xe3\x81\x82", b"a\xff", b"ab", b"a\x83\x5c", b"a", b"a\xf0\xa0\xae\xb7", b"a\xef\xbd\xb1"];
    std::fs::create_dir_all(folder.join("names")).unwrap();
    names.iter().enumerate().for_each(|(i, name)| std::fs::write(folder.join("names").join(std::ffi::OsStr::from_bytes(name)), i.to_string()).unwrap());
    let given = names.clone();
    names.sort();
    let sorted: String = names.iter().map(|name| given.iter().position(|n| n == name).unwrap().to_string()).collect();
    assert_eq!(java.ask("order"), sorted);
    assert!(Command::new("mkfifo").arg(folder.join("pipe")).status().unwrap().success());
    assert!(!cobaltite_runtime::run_records::is_of_later_version(&folder.join("pipe")));
    assert_eq!(java.ask("later pipe"), "false");
}

/// The folder of a test and the classes with the probe in it.
fn probe(name: &str) -> (std::path::PathBuf, std::ffi::OsString) {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("RecordsProbe.java"), PROBE).unwrap();
    let classes = std::env::join_paths([common::runtime_classes(), folder.as_path()]).unwrap();
    let made = Command::new("javac").args(common::JAVAC_FLAGS).args(["-encoding", "UTF-8", "-cp"]).arg(&classes).arg("RecordsProbe.java").current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    (folder, classes)
}

fn started(classes: &std::ffi::OsStr, path: &std::path::Path) -> Java {
    let mut run = Command::new("java").args(common::JAVA_FLAGS).arg("-cp").arg(classes).arg("RecordsProbe").arg(path)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    Java { to: run.stdin.take().unwrap(), from: BufReader::new(run.stdout.take().unwrap()), run }
}

/// A run finds that its file was removed and another one made with the name, also where the system gives files no number (Windows): else its changes would be
/// lost without a word (HRLHLHCPRO01U019, HRLHLHPDFA07). It does not lose its locks by looking.
#[test]
fn a_file_made_anew_is_another_one_without_numbers_of_files_hrlhlhcpro01u019_hrlhlhpdfa07() {
    let (folder, classes) = probe("run-records-anew");
    for has_number in [true, false] {
        let path = folder.join(format!("records-{has_number}"));
        let mut java = started(&classes, &path);
        assert_eq!(java.ask("join OPEN LOCKS"), "ok");
        if !has_number {
            assert_eq!(java.ask("unnumbered"), "ok");
        }
        let here = own(&path, &[Area::Open]);
        for _ in 0..2 {
            assert_eq!(java.ask("place"), "true", "{has_number}");
            assert!(here.runs.others(Area::Open).unwrap() && here.runs.others(Area::Locks).unwrap(), "{has_number}");
        }
        std::fs::remove_file(&path).unwrap();
        assert_eq!(java.ask("place"), "null", "{has_number}");
        // At once, so on Windows it has the time of the removed one.
        let anew = own(&path, &[Area::Open]);
        assert_eq!(java.ask("place"), "false", "{has_number}");
        assert!(!anew.runs.others(Area::Open).unwrap() && here.runs.others(Area::Open).unwrap(), "{has_number}");
        drop((java.to, anew, here));
        java.run.wait().unwrap();
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Where it cannot be told which file has the name, that is said: with one number for all files, as on some drives of a network, which two names of one file
/// show here; and an OPEN does not join the file which the run had open, but tells why it cannot open the one which is there (HRLHLHCPRO01U019, HRLHLHPDFA07).
#[cfg(unix)]
#[test]
fn a_file_which_is_not_known_is_not_taken_for_the_open_one_hrlhlhcpro01u019_hrlhlhpdfa07() {
    use std::os::unix::fs::PermissionsExt;
    let (folder, classes) = probe("run-records-unknown");
    let path = folder.join("data.cobaltite-records");
    let mut java = started(&classes, &path);
    assert_eq!((java.ask("join OPEN"), java.ask("unnumbered"), java.ask("place")), ("ok".into(), "ok".into(), "true".into()));
    std::fs::write(folder.join("data"), "").unwrap();
    assert_eq!(java.ask("place"), "true");
    std::fs::remove_file(folder.join("data")).unwrap();
    std::fs::hard_link(&path, folder.join("data")).unwrap();
    assert_eq!(java.ask("place"), "null");
    std::fs::remove_file(folder.join("data")).unwrap();

    // The run keeps the file open, but is no user any more; another run is one.
    let here = own(&path, &[Area::Open]);
    assert_eq!((java.ask("hold"), java.ask("leave")), ("ok".into(), "ok".into()));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0)).unwrap();
    assert_eq!((java.ask("place"), java.ask("join OPEN")), ("null".into(), path.display().to_string()));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(java.ask("join OPEN"), "ok");
    assert!(here.runs.others(Area::Open).unwrap());
    drop((java.to, here));
    java.run.wait().unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_run_in_java_and_another_one_see_the_same_locks_bkfhfhshafs012() {
    let (folder, classes) = probe("run-records");
    let path = folder.join("records");
    let start = || started(&classes, &path);
    let mut java = start();

    #[cfg(target_os = "linux")]
    names_and_pipes(&mut java, &folder);

    // Who is there: open, replaces, locks, unknown, differs, blind.
    assert_eq!(java.ask("join OPEN LOCKS DIFFERS"), "ok");
    assert_eq!(java.ask("others"), "000000");
    let here = own(&path, &[Area::Open, Area::Replaces, Area::Unknown, Area::Blind]);
    assert_eq!(java.ask("others"), "110101");
    let seen = [Area::Open, Area::Replaces, Area::Locks, Area::Unknown, Area::Differs, Area::Blind].map(|a| here.runs.others(a).unwrap());
    assert_eq!(seen, [true, false, true, false, true, false]);
    // A look at the file, as each OPEN has one, loses none of the locks of the run, on its files and on records.
    assert_eq!(java.ask("publish 7 1"), "ok");
    assert_eq!(java.ask("later records"), "false");
    assert!(here.runs.others(Area::Open).unwrap() && here.runs.others(Area::Locks).unwrap());
    assert_eq!(here.runs.locked(7).unwrap(), [0]);
    assert_eq!(java.ask("publish 7 0"), "ok");
    // The number which grows, from both.
    assert_eq!(java.ask("changes"), "1");
    here.enter_layout(80).unwrap();
    assert_eq!((java.ask("differ 80"), java.ask("differ 81"), java.ask("differ 4294967297")), ("false".into(), "true".into(), "true".into()));
    assert_eq!(java.ask("layout 4294967297"), "ok");
    assert!(here.runs.others_differ(80).unwrap() && !here.runs.others_differ((1 << 32) + 1).unwrap());

    // Records: the first, one in the middle and the last which there can be.
    for record in [0u64, 160, (1 << 49) - 1] {
        here.runs.publish(record, &sets(&[0, 5])).unwrap();
        assert_eq!((java.ask(&format!("locked {record}")), java.ask(&format!("locked {}", record / 2 + 1))), ("33".into(), "0".into()));
        assert_eq!(java.ask(&format!("publish {record} 1")), "no lock is free");
        assert_eq!(java.ask(&format!("publish {record} 160")), "ok");
        assert_eq!(here.runs.locked(record).unwrap(), [5, 7]);
        here.runs.publish(record, &sets(&[])).unwrap();
        assert_eq!(java.ask(&format!("locked {record}")), "0");
        assert_eq!(java.ask(&format!("publish {record} 1")), "ok");
        assert_eq!(here.runs.locked(record).unwrap(), [0]);
        assert!(here.runs.publish(record, &sets(&[0])).is_err());
    }
    assert_eq!(java.ask(&format!("publish {} 1", 1u64 << 49)), "the file is too long for locks on its records");

    // The gate: neither loses what the other one writes.
    std::fs::write(folder.join("number"), "0").unwrap();
    java.say("count 300");
    for _ in 0..300 {
        let _turn = here.runs.turn(true).unwrap();
        let number: u32 = std::fs::read_to_string(folder.join("number")).unwrap().parse().unwrap();
        std::fs::write(folder.join("number"), (number + 1).to_string()).unwrap();
    }
    assert_eq!((java.answer().as_str(), std::fs::read_to_string(folder.join("number")).unwrap().as_str()), ("ok", "600"));

    // A full entry with a wrong checksum is refused in Java too.
    assert_eq!(java.ask("badchecksum"), "error");
    // A run which stops while it begins again with a data file which has the changes: the entries are gone and the header still tells both states, so that
    // the next one does not apply them again (`begin_again` of cobaltite-runtime).
    assert_eq!(java.ask("between"), "stopped 0 4 1 8 2, 0 8 2 0 0");
    // The locks of a run which is killed are free, and the one which is left removes the file.
    java.run.kill().unwrap();
    java.run.wait().unwrap();
    assert!(here.runs.locked(160).unwrap().is_empty() && !here.runs.others(Area::Open).unwrap());
    drop(here);
    assert!(!path.exists());

    // The same the other way: Java leaves last, and takes over what a killed run left.
    std::fs::write(&path, [&b"cobrec1\n"[..], &7u64.to_be_bytes()].concat()).unwrap();
    let mut java = start();
    assert_eq!(java.ask("join OPEN REPLACES"), "ok");
    assert_eq!(java.ask("changes"), "8");
    let here = own(&path, &[Area::Open]);
    assert_eq!(here.runs.changes().unwrap(), 8);
    drop(here);
    assert!(path.exists());
    assert_eq!((java.ask("leave").as_str(), path.exists()), ("ok", false));
    std::fs::write(&path, "text").unwrap();
    assert_eq!(java.ask("join OPEN"), "the file is not one of these files with locks");
    // What a later version keeps there is not removed or written over, also if it comes while the file is open; and a part of the beginning is as a new file.
    std::fs::write(&path, "cobr").unwrap();
    assert_eq!((java.ask("join OPEN REPLACES"), java.ask("changes")), ("ok".into(), "1".into()));
    std::fs::write(&path, b"cobrec3\n\0\0\0\0\0\0\0\x04entries").unwrap();
    assert_eq!(java.ask("leave"), "ok");
    assert_eq!(std::fs::read(&path).unwrap(), b"cobrec3\n\0\0\0\0\0\0\0\x04entries");
    drop(java.to);
    java.run.wait().unwrap();
    let _ = std::fs::remove_dir_all(&folder);
}

/// The lock on a file in Java, as `run_lock` and its tests in cobaltite-runtime have it: one which was lost while it was changed is not had again, though the file is empty and nobody has it (FBR-204);
/// and whether another run has a lock which this one has too.
const LOCK_PROBE: &str = r#"
import java.nio.channels.FileLock;
import java.nio.file.*;

public class LockProbe {
    static void is(boolean what, String text) {
        if (!what) {
            throw new AssertionError(text);
        }
    }

    public static void main(String[] names) throws Exception {
        Path path = Paths.get(names[0]);
        CobolFile.RunLock one = CobolFile.RunLock.take(path, false, 20);
        is(!one.isWithOthers(1) && one.isHeld(), "alone");
        java.lang.reflect.Field field = CobolFile.RunLock.class.getDeclaredField("lock");
        field.setAccessible(true);
        ((FileLock) field.get(one)).release();
        field.set(one, null);
        is(Files.size(path) == 0, "empty");
        is(!one.strengthen() && !one.isHeld() && one.isWithOthers(1), "lost");
        one.free();
        one = CobolFile.RunLock.take(path, true, 20);
        is(one != null && !one.isWithOthers(1), "taken anew");
        one.free();
        one = CobolFile.RunLock.take(path, false, 20);
        System.out.println("reads");
        System.in.read();
        is(one.isWithOthers(1) && one.isHeld(), "beside another run");
        System.out.println("asked");
        System.in.read();
        is(!one.isWithOthers(1) && one.isHeld(), "alone again");
        System.out.println("done");
    }
}
"#;

#[test]
fn a_lock_which_was_lost_and_one_which_another_run_has_too() {
    use cobaltite_runtime::run_lock::{take, Taken};
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("lock-probe-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("LockProbe.java"), LOCK_PROBE).unwrap();
    let classes = std::env::join_paths([common::runtime_classes(), folder.as_path()]).unwrap();
    let made = Command::new("javac").args(common::JAVAC_FLAGS).args(["-encoding", "UTF-8", "-cp"]).arg(&classes).arg("LockProbe.java").current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let path = folder.join("lock");
    let mut run = Command::new("java").args(common::JAVA_FLAGS).arg("-cp").arg(&classes).arg("LockProbe").arg(&path).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let (mut to, mut from) = (run.stdin.take().unwrap(), BufReader::new(run.stdout.take().unwrap()));
    let mut line = || {
        let mut line = String::new();
        from.read_line(&mut line).unwrap();
        line.trim_end().to_string()
    };
    assert_eq!(line(), "reads");
    let Taken::Lock(lock) = take(&path, false, 20).unwrap() else { panic!("both read") };
    to.write_all(b"x").unwrap();
    assert_eq!(line(), "asked");
    drop(lock);
    to.write_all(b"x").unwrap();
    assert_eq!(line(), "done");
    assert!(run.wait().unwrap().success());
    std::fs::remove_dir_all(&folder).unwrap();
}

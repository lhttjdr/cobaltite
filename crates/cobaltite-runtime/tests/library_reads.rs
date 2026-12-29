//! MLM-134 and MLM-119 of design/cases/mf-library-memory.tsv: which bytes of its arguments each routine of the library asks for, by the list
//! `library_calls/calls.txt`. crates/cobaltite-java/tests/library_reads.rs has the same for the Java runtime.

mod library_calls;

use std::cell::RefCell;
use std::path::PathBuf;

use cobaltite_rules::libraries::{all_executed, executed, Executed, Library, Reach, Usage};
use cobaltite_rules::unspecified::Policy;
use cobaltite_runtime::byte_files::{self, Caller, Located};
use cobaltite_runtime::library::{self, At};
use library_calls::{calls, Call, Given};

struct Asked<'a> {
    arguments: Vec<&'a [u8]>,
    folder: PathBuf,
    reads: RefCell<Vec<(usize, usize, usize)>>,
    policy: Policy,
}

impl Caller for Asked<'_> {
    fn read(&self, which: usize, from: usize, count: usize) -> Result<Vec<u8>, String> {
        self.reads.borrow_mut().push((which, from, count));
        Ok(self.arguments[which][from..from + count].to_vec())
    }

    fn known(&self, which: usize, from: usize, most: usize) -> Vec<u8> {
        self.arguments[which][from..from + most].to_vec()
    }

    fn starts(&self, bytes: &[u8]) -> Vec<bool> {
        vec![true; bytes.len()]
    }

    fn locate(&self, name: &[u8], _: bool) -> Result<Located, String> {
        Ok(Located::Path(self.folder.join(std::str::from_utf8(name).unwrap())))
    }

    fn folder(&self, name: &[u8]) -> Result<Option<PathBuf>, String> {
        Ok(Some(self.folder.join(std::str::from_utf8(name).unwrap())))
    }

    fn variable(&self, _: &[u8]) -> Result<Option<Vec<u8>>, String> {
        Ok(None)
    }

    fn policy(&self) -> &Policy {
        &self.policy
    }
}

/// What the routine asks for, and whether the call is refused.
fn asked(e: &Executed, call: &Call, folder: &std::path::Path) -> (Vec<(usize, usize, usize)>, Option<String>) {
    let of_bytes = |g: &'_ Given| matches!(g, Given::Bytes(_));
    let arguments: Vec<&[u8]> = call.arguments.iter().filter_map(|g| if let Given::Bytes(b) = g { Some(&b[..]) } else { None }).collect();
    assert_eq!(call.arguments.len(), e.parameters.len(), "line {}", call.line);
    for (p, g) in e.parameters.iter().zip(&call.arguments) {
        assert_eq!(p.usage != Usage::Length, of_bytes(g), "line {}: {}", call.line, p.name);
    }
    let values: Vec<i128> = call.arguments.iter().filter_map(|g| if let Given::Value(n) = g { Some(*n) } else { None }).collect();
    let at: Vec<At> = arguments.iter().map(|a| At { start: 0, size: a.len(), room: a.len() }).collect();
    let caller = Asked { arguments, folder: folder.to_path_buf(), reads: RefCell::default(), policy: Policy::default() };
    let refused = if e.does.is_file() {
        byte_files::execute(e, &at, &values, &caller).err()
    } else {
        // Each argument in a storage of its own.
        let mut start = 0;
        let apart: Vec<At> = at.iter().map(|a| { let here = At { start, ..*a }; start += a.size; here }).collect();
        library::execute(e, &apart, values.first().copied(), &|which, from, n| caller.read(which, from, n), &|| None, &caller.policy).err()
    };
    (caller.reads.into_inner(), refused)
}

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        byte_files::close_all();
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn folder(what: &str) -> Folder {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("library-reads-{what}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    Folder(folder)
}

/// MLM-134: HRCLRHCALL57 "the number of bytes to write", HRCLRHCALL53 "positions beyond this are unchanged", HRCLRHCALL3K, HRCLRHCALL4D, HRCLRHCALL2S,
/// HRCLRHCALL2T: only what the routine uses in this call, each field once, in this order. All routines are on the list but
/// CBL_ALLOC_MEM and CBL_FREE_MEM: their numbers and the address come BY VALUE, and they read no argument BY REFERENCE.
#[test]
fn the_bytes_which_each_routine_asks_for_hrclrhcall57_hrclrhcall53_hrclrhcall3k() {
    let folder = folder("asked");
    let mut wrong = Vec::new();
    let calls = calls();
    for call in &calls {
        let e = executed(Some(Library::MicroFocus), &call.routine).unwrap_or_else(|| panic!("line {}: {}", call.line, call.routine));
        let (reads, refused) = asked(e, call, &folder.0);
        for (i, r) in reads.iter().enumerate() {
            assert!(!reads[..i].contains(r), "line {}: twice {r:?}", call.line);
        }
        let mut text = reads.iter().map(|(which, from, n)| format!("{which} {from} {n}")).collect::<Vec<_>>().join(", ");
        if refused.is_some() {
            text.push_str(if text.is_empty() { "!" } else { " !" });
        }
        if text != call.reads {
            wrong.push(format!("line {}: {} asks for {text}, not {} ({refused:?})", call.line, call.routine, call.reads));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let missing: Vec<&str> = all_executed().iter().filter(|e| !e.does.is_memory()).map(|e| e.routine.name).filter(|n| !calls.iter().any(|c| c.routine == *n)).collect();
    assert_eq!(missing, Vec::<&str>::new(), "routines without a call on the list");
}

/// MLM-119: the table of parameters, on which check, lint and graph rest, tells for an argument that is read as many bytes as the execution
/// asks for (HRCLRHCALL53, HRCLRHCALL1E, HRCLRHCALL57, HRCLRHCALL4D, HRCLRHCALL2S); and only one with [`Reach::Storage`] goes behind its item.
#[test]
fn the_table_of_parameters_has_the_bytes_which_are_used_hrclrhcall53_hrclrhcall57() {
    let folder = folder("table");
    let mut counted = std::collections::BTreeSet::new();
    for call in &calls() {
        let e = executed(Some(Library::MicroFocus), &call.routine).unwrap();
        let (reads, refused) = asked(e, call, &folder.0);
        for (i, p) in e.parameters.iter().enumerate() {
            let Some(count) = p.count else { continue };
            let number = match &call.arguments[count.argument] {
                Given::Value(n) => *n,
                Given::Bytes(b) => {
                    let field = &b[count.from..count.size.map_or(b.len(), |n| count.from + n)];
                    field.iter().fold(0, |n, b| n << 8 | i128::from(*b))
                }
            };
            let Given::Bytes(item) = &call.arguments[i] else { panic!("a number is not counted") };
            let which = e.parameters[..i].iter().filter(|p| p.usage != Usage::Length).count();
            // Its own number, as buffer-len of CBL_LOCATE_FILE, is not one of the bytes which are counted.
            let own = if count.argument == i { count.size.unwrap() } else { 0 };
            for (_, from, n) in reads.iter().filter(|r| r.0 == which && !(own > 0 && r.1 == 0 && r.2 == own)) {
                assert!((*n as i128) <= number, "line {}: {n} bytes of {} from {from}, and the table has {number}", call.line, p.name);
                counted.insert((e.routine.name, p.name));
            }
            // The storage ends with the item here, so each routine refuses more.
            if number > item.len() as i128 {
                assert!(refused.is_some(), "line {}: {number} bytes of {}, which has {}", call.line, p.name, item.len());
            }
        }
    }
    for e in all_executed() {
        for p in e.parameters.iter().filter(|p| p.count.is_some() && p.usage != Usage::Written && e.does != cobaltite_rules::libraries::Does::LocateFile) {
            assert!(counted.contains(&(e.routine.name, p.name)), "{} {} is never counted", e.routine.name, p.name);
        }
    }
    // An item of 2 bytes in a storage of 6, and the number 4.
    let memory = b"abcdefABCDEF";
    for e in all_executed().iter().filter(|e| e.parameters.iter().any(|p| p.count.is_some())) {
        let behind = e.parameters.iter().any(|p| p.count.is_some_and(|c| c.reach == Reach::Storage));
        assert_eq!(behind, !e.does.is_file(), "{}", e.routine.name);
        if behind {
            let n = e.parameters.iter().filter(|p| p.count.is_some()).count();
            let at: Vec<At> = (0..n).map(|i| At { start: 6 * i, size: 2, room: 6 }).collect();
            let read = |which: usize, from: usize, n: usize| Ok(memory[at[which].start + from..at[which].start + from + n].to_vec());
            let changed = library::execute(e, &at, Some(4), &read, &|| None, &Policy::default()).unwrap();
            assert_eq!(changed.bytes.len(), 4, "{}", e.routine.name);
        }
    }
}

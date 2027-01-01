//! The link levels of CICS. In the interpreter a program which LINK starts, and all which it
//! calls, have new storage of their own in its memory, and it is given up when the program comes
//! back. A compiled program has one memory, `@m`, and the EXTERNAL records one each, `@x`. So a
//! level which uses a program or an EXTERNAL record that a level before it uses keeps what that
//! one has, and makes it as at first; when the level ends it puts it back. For a program that is
//! its bytes, where ALTER made its GO TOs go, its files and what the runtime knows of its calls.
//!
//! That cannot be done when something still uses the storage where it is: when it has the
//! COMMAREA of a link level, or addresses of it were given. Then the run ends: that is not
//! supported.

use std::collections::BTreeSet;

use cobaltite_runtime::connection::Connection;

use crate::meta::FileMeta;
use crate::{Connector, Ctx};

/// A program which LINK started, or XCTL from such a one, and all which it calls; or the first
/// program of the task, which is at link level 0.
pub(crate) struct Level {
    /// How many programs called the program of the level.
    pub(crate) depth: usize,
    /// LINK, in [`crate::Meta::cics`]: none at link level 0.
    pub(crate) command: Option<u32>,
    /// Where the COMMAREA of its program is, and its length.
    pub(crate) commarea: Option<(usize, usize)>,
    /// The program which started its program by LINK or XCTL.
    pub(crate) invoked_by: String,
    pub(crate) program: usize,
    /// EIBCALEN of the level before.
    pub(crate) length: i128,
    /// The current channel of its programs.
    pub(crate) channel: Option<u64>,
    /// What its program is called with: DFHCOMMAREA, if it has that.
    pub(crate) args: Box<[*mut u8]>,
    pub(crate) lens: Box<[u64]>,
    /// The copy of the COMMAREA which XCTL passed.
    pub(crate) copy: Option<Box<[u8]>>,
    /// What the level before has of each program. None at link level 0.
    below: Option<Below>,
    /// What the levels before have, which this one uses.
    kept: Vec<Kept>,
    /// Where the storage of ALLOCATE starts which is there from before the level.
    allocations: BTreeSet<usize>,
}

impl Level {
    pub(crate) fn new(depth: usize, command: Option<u32>, program: usize, invoked_by: String, length: i128, channel: Option<u64>) -> Level {
        Level {
            depth,
            command,
            commarea: None,
            invoked_by,
            program,
            length,
            channel,
            args: Box::new([]),
            lens: Box::new([]),
            copy: None,
            below: None,
            kept: Vec::new(),
            allocations: BTreeSet::new(),
        }
    }
}

/// What the runtime knows of the calls of each program, for one level.
struct Below {
    loaded: Vec<bool>,
    there_by: Vec<Option<cobaltite_runtime::programs::ByName>>,
    active: Vec<u32>,
    called: Vec<bool>,
    renew: Vec<bool>,
    activations: Vec<Vec<Box<[u8]>>>,
    altered: Vec<Vec<Vec<i32>>>,
    has_given_code: Vec<bool>,
    first_records: Vec<Option<u64>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Owner {
    Program(usize),
    External(usize),
}

/// What a level before has of a program or an EXTERNAL record.
struct Kept {
    owner: Owner,
    bytes: Box<[u8]>,
    alters: Vec<i32>,
    files: Vec<(usize, Connector)>,
    /// The level which has it, as [`Holders`] counts.
    holder: usize,
}

/// Which level has each program and EXTERNAL record, as the number of levels there were when it
/// first used it; and which of them are not as at first, as a level which is gone used them.
#[derive(Default)]
pub(crate) struct Holders {
    programs: Vec<Option<usize>>,
    used: Vec<bool>,
    externals: Vec<Option<usize>>,
    externals_used: Vec<bool>,
    /// Where the GO TOs which ALTER changes go, of each program: see `cbl_alters`.
    pub(crate) alters: Vec<Vec<*mut i32>>,
    /// The files of programs of levels which are gone, which are closed at the end.
    pub(crate) retired: Vec<(usize, Connector)>,
}

/// The connector for a file, as at first.
pub(crate) fn fresh(m: &FileMeta) -> Connector {
    Connection::new(&m.shape, m.is_for_sort.then_some(None))
}

impl Ctx {
    fn level_count(&self) -> usize {
        self.cics.levels.len()
    }

    fn external_size(&self, g: usize) -> usize {
        self.meta.programs.iter().flat_map(|p| &p.externals).filter(|e| e.0 as usize == g).map(|e| e.2 as usize).max().unwrap_or(0)
    }

    fn range_of(&self, owner: Owner) -> std::ops::Range<usize> {
        let (at, size) = match owner {
            Owner::Program(id) => (self.memories[id] as usize, self.meta.programs[id].size as usize),
            Owner::External(g) => (self.externals[g] as usize, self.external_size(g)),
        };
        at..at + size
    }

    fn name_of(&self, owner: Owner) -> String {
        match owner {
            Owner::Program(id) => self.meta.programs[id].name.clone(),
            Owner::External(g) => {
                let name = self.meta.programs.iter().flat_map(|p| &p.externals).find(|e| e.0 as usize == g).map_or("", |e| &e.1);
                format!("the EXTERNAL record {name}")
            }
        }
    }

    /// The files of a program which are its own.
    fn own_files(&self, id: usize) -> Vec<usize> {
        (0..self.files.len()).filter(|&f| self.meta.files[f].program == id as u32 && !self.meta.files[f].is_external).collect()
    }

    /// The first link level: that of the first program of the task. What was used before is its.
    pub(crate) fn first_level(&mut self, level: Level) {
        self.cics.levels.push(level);
        let h = &mut self.cics.holders;
        for holder in h.programs.iter_mut().chain(h.externals.iter_mut()).flatten() {
            *holder = 1;
        }
    }

    /// LINK starts a level: its programs start without calls.
    pub(crate) fn push_level(&mut self, mut level: Level) {
        let n = self.meta.programs.len();
        let records = self.first_records.len();
        level.below = Some(Below {
            loaded: std::mem::replace(&mut self.loaded, vec![false; n]),
            there_by: std::mem::replace(&mut self.there_by, vec![None; n]),
            active: std::mem::replace(&mut self.active, vec![0; n]),
            called: std::mem::replace(&mut self.called, vec![false; n]),
            renew: std::mem::replace(&mut self.renew, vec![false; n]),
            activations: std::mem::replace(&mut self.activations, (0..n).map(|_| Vec::new()).collect()),
            altered: std::mem::replace(&mut self.altered, (0..n).map(|_| Vec::new()).collect()),
            has_given_code: std::mem::replace(&mut self.has_given_code, vec![false; n]),
            first_records: std::mem::replace(&mut self.first_records, vec![None; records]),
        });
        level.allocations = self.storage.addresses.block_starts().collect();
        self.cics.levels.push(level);
    }

    /// Program `id` is used for the first time in the current level, before it starts: if a
    /// level before has it, that keeps what it has, and it starts as at first. The same for its
    /// EXTERNAL records, which start with what `ExternalStart` says.
    pub(crate) fn held(&mut self, id: usize) {
        let count = self.level_count();
        let h = &mut self.cics.holders;
        h.programs.resize(self.meta.programs.len(), None);
        h.used.resize(self.meta.programs.len(), false);
        let records = self.first_records.len();
        h.externals.resize(records, None);
        h.externals_used.resize(records, false);
        match h.programs[id] {
            Some(holder) if holder < count => {
                self.keep_for_level(Owner::Program(id), holder);
                self.renew[id] = true;
            }
            _ => {
                if std::mem::take(&mut h.used[id]) {
                    self.renew[id] = true;
                }
            }
        }
        self.cics.holders.programs[id] = Some(count);
        let eib = self.eib_record();
        let externals: Vec<_> = self.meta.programs[id].externals.iter().map(|e| (e.0 as usize, e.3.clone())).filter(|e| Some(e.0) != eib).collect();
        for (g, start) in externals {
            let h = &mut self.cics.holders;
            let is_new = match h.externals[g] {
                Some(holder) if holder < count => {
                    self.keep_for_level(Owner::External(g), holder);
                    true
                }
                _ => std::mem::take(&mut h.externals_used[g]),
            };
            if is_new {
                let range = self.range_of(Owner::External(g));
                // SAFETY: the EXTERNAL record, which has its size.
                start.fill(unsafe { std::slice::from_raw_parts_mut(range.start as *mut u8, range.len()) });
            }
            self.cics.holders.externals[g] = Some(count);
        }
    }

    /// The current level keeps what a level before has of a program or an EXTERNAL record.
    fn keep_for_level(&mut self, owner: Owner, holder: usize) {
        let range = self.range_of(owner);
        let has_commarea = self.cics.levels.iter().filter_map(|l| l.commarea).any(|(at, length)| at < range.end && range.start < at + length.max(1));
        if has_commarea {
            let text = format!("not supported when compiling: {} is used in a program which LINK started, while its storage has the COMMAREA of a link level", self.name_of(owner));
            self.fail(&text);
        }
        if self.storage.addresses.has_given(range.clone()) {
            let text = format!("not supported when compiling: {} is used in a program which LINK started, after an address of its storage was given", self.name_of(owner));
            self.fail(&text);
        }
        // What is kept is put back without what was not known of it.
        if self.undefined.check_known(range.start as *const u8, range.len(), "").is_err() {
            let text = format!("not supported when compiling: {} is used in a program which LINK started, while something in its storage is not known after a statement of SQL", self.name_of(owner));
            self.fail(&text);
        }
        // SAFETY: the memory of the program, or the EXTERNAL record.
        let bytes: Box<[u8]> = unsafe { crate::bytes(range.start as *const u8, range.len() as u64) }.into();
        let (mut alters, mut files) = (Vec::new(), Vec::new());
        if let Owner::Program(id) = owner {
            // SAFETY: the globals of ALTER of the program, which `cbl_alters` told.
            alters = self.cics.holders.alters.get(id).map_or_else(Vec::new, |all| all.iter().map(|&a| unsafe { *a }).collect());
            for f in self.own_files(id) {
                let new = fresh(&self.meta.files[f]);
                files.push((f, std::mem::replace(&mut self.files[f], new)));
            }
        }
        let kept = Kept { owner, bytes, alters, files, holder };
        self.cics.levels.last_mut().expect("a level keeps it").kept.push(kept);
    }

    /// What the programs and EXTERNAL records which level `count` used first have is gone: the
    /// next level which uses them makes them as at first. So is what ALLOCATE gave in it, but not
    /// the storage of the task.
    fn release(&mut self, count: usize, allocations: &BTreeSet<usize>) {
        for id in 0..self.cics.holders.programs.len() {
            if self.cics.holders.programs[id] != Some(count) {
                continue;
            }
            self.cics.holders.programs[id] = None;
            self.cics.holders.used[id] = true;
            let range = self.range_of(Owner::Program(id));
            self.forget(range);
            for f in self.own_files(id) {
                let new = fresh(&self.meta.files[f]);
                let old = std::mem::replace(&mut self.files[f], new);
                self.cics.holders.retired.push((f, old));
            }
        }
        for g in 0..self.cics.holders.externals.len() {
            if self.cics.holders.externals[g] == Some(count) {
                self.cics.holders.externals[g] = None;
                self.cics.holders.externals_used[g] = true;
                let range = self.range_of(Owner::External(g));
                self.forget(range);
            }
        }
        let gone: Vec<usize> = self.storage.addresses.block_starts().filter(|at| !allocations.contains(at) && !self.cics.is_task_storage(*at)).collect();
        for start in gone {
            if let Some((block, kept)) = self.storage.addresses.release(start) {
                self.forget(block.clone());
                self.storage.addresses.free.entry(kept).or_default().push(block.start);
            }
        }
    }

    /// The current level ends: the level before has again what it had.
    pub(crate) fn pop_level(&mut self) -> Level {
        let count = self.level_count();
        let mut level = self.cics.levels.pop().expect("there is a level");
        let below = level.below.take().expect("LINK started it");
        let allocations = std::mem::take(&mut level.allocations);
        self.release(count, &allocations);
        for k in std::mem::take(&mut level.kept) {
            let range = self.range_of(k.owner);
            // SAFETY: as in `keep`.
            unsafe { std::ptr::copy_nonoverlapping(k.bytes.as_ptr(), range.start as *mut u8, range.len()) };
            match k.owner {
                Owner::Program(id) => {
                    if let Some(all) = self.cics.holders.alters.get(id) {
                        for (&a, v) in all.iter().zip(&k.alters) {
                            // SAFETY: as in `keep`.
                            unsafe { *a = *v };
                        }
                    }
                    for (f, c) in k.files {
                        self.files[f] = c;
                    }
                    self.cics.holders.programs[id] = Some(k.holder);
                    self.cics.holders.used[id] = false;
                }
                Owner::External(g) => {
                    self.cics.holders.externals[g] = Some(k.holder);
                    self.cics.holders.externals_used[g] = false;
                }
            }
        }
        self.loaded = below.loaded;
        self.there_by = below.there_by;
        self.active = below.active;
        self.called = below.called;
        self.renew = below.renew;
        self.activations = below.activations;
        self.altered = below.altered;
        self.has_given_code = below.has_given_code;
        self.first_records = below.first_records;
        level
    }

    /// XCTL: the current level starts again with another program. What the level before has
    /// stays kept.
    pub(crate) fn restart_level(&mut self) {
        let count = self.level_count();
        let allocations = std::mem::take(&mut self.cics.levels.last_mut().expect("there is a level").allocations);
        self.release(count, &allocations);
        self.cics.levels.last_mut().expect("there is a level").allocations = allocations;
        let n = self.meta.programs.len();
        self.loaded = vec![false; n];
        self.there_by = vec![None; n];
        self.active = vec![0; n];
        self.called = vec![false; n];
        self.renew = vec![false; n];
        self.activations = (0..n).map(|_| Vec::new()).collect();
        self.altered = (0..n).map(|_| Vec::new()).collect();
        self.has_given_code = vec![false; n];
        self.first_records = vec![None; self.first_records.len()];
    }

    /// Where the GO TOs which ALTER changes go, for each program.
    pub(crate) fn alters(&mut self, table: *const *mut i32) {
        let counts: Vec<usize> = self.meta.programs.iter().map(|p| p.alters as usize).collect();
        // SAFETY: the table of the program, with one array of `alters` for each program.
        self.cics.holders.alters = counts.iter().enumerate().map(|(i, &n)| unsafe { if n == 0 { Vec::new() } else { std::slice::from_raw_parts(*table.add(i) as *const *mut i32, n).to_vec() } }).collect();
    }

    /// Closes the files of the levels which are gone, as the interpreter closes all at the end. `result`: that of the others.
    /// `is_text_lost`: see [`crate::refused_left`].
    pub(crate) fn close_retired(&mut self, mut result: std::io::Result<()>, is_text_lost: bool) -> std::io::Result<()> {
        for (f, c) in &mut self.cics.holders.retired {
            if c.opened.is_on_pipe() {
                result = result.and(std::io::Write::flush(&mut self.out)).and(std::io::Write::flush(&mut self.errors));
            }
            if c.opened.is_open() && c.opened.close_left() != cobaltite_runtime::files::OK {
                result = result.and(Err(std::io::Error::other(cobaltite_runtime::files::not_closed_text(&self.meta.files[*f].name))));
            }
            if let Some(why) = c.opened.take_refusal() {
                result = crate::refused_left(why, result, is_text_lost, &mut self.errors, std::io::Error::other);
            }
            if let Some(text) = c.opened.take_unsaved() {
                result = result.and(std::io::Write::write_all(&mut self.errors, text.as_bytes()));
            }
        }
        result
    }
}

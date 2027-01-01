//! The user files of OpenTP1: `CALL 'CBLDCDAM'` (DAM files, blocks by their number; PCBL0038 to PCBL0048 of 3000-3-D55-A0)
//! and `CALL 'CBLDCTAM'` (TAM tables, records by their key; PCBL0132 to PCBL0137), with `[[opentp1.dam]]` and
//! `[[opentp1.tam]]` of the description, which have what `damfile` and `tamtable` of the system definition
//! (DEFI0107, DEFI0109 of 3000-3-D52-E0) and the commands `damload` and `tamcre` (OPER0423, OPER0586 of
//! 3000-3-D53-C0) tell OpenTP1.
//!
//! A DAM file is a file of the host with its blocks one after another, a TAM table one with its records. What a
//! transaction changes goes to them when it commits; its locks are released then. The rules of transactions
//! and locks are in the guide (プログラム作成の手引 3000-3-D51-A0): PROG0143 to PROG0147 for DAM, PROG0151 to PROG0156 for TAM.
//!
//! These locks are those of one run. Separate runs have a file together only as long as all of them read it ([`Call::has_file`]).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{Read as _, Seek, SeekFrom, Write};
use std::ops::Bound;
use std::path::{Path, PathBuf};

use toml_edit::{Item, TableLike};

use super::super::mq::WholeArguments as Arguments;
use super::super::{choice, integer, tables, text, unknown, yes_or_no, Read};
use super::{field, long_at, refusal, set_long_at, set_status, Around, Does, OpenTp1, Session, State, REQUESTS};
use cobaltite_rules::unspecified::{registry, Policy};
use cobaltite_runtime::one_path::{changes_beside, Apart};

// -- the description ----------------------------------------------------------

/// What the description tells of the user files, with the operands of the DAM and TAM service definitions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileServices {
    /// `[[opentp1.dam]]`; `None` if the description does not tell them, `dam = []` is for none.
    pub dam: Option<Vec<DamFile>>,
    /// `[[opentp1.tam]]`, likewise.
    pub tam: Option<Vec<TamTable>>,
    /// `dam-update-block`: `dam_update_block`, ((1〜32768))《8》 (DEFI0104).
    dam_update_block: Option<i32>,
    /// `dam-update-block-over = "flush"`: `dam_update_block_over`, flush|《error》 (DEFI0104).
    dam_flush: bool,
    /// `dam-transaction-access = "global"`: `dam_transaction_access`, global|《branch》 (DEFI0104).
    dam_global: bool,
    /// `tam-cbl-level`: `tam_cbl_level`, ((0〜2))《0》 (DEFI0108).
    tam_cbl_level: i32,
    /// `all-linked`: every UAP is linked with the resource managers DAM and TAM, so that the branch of a synchronous
    /// CALL is prepared by its client and its process is free at once (2.3.5 (3) of 3000-3-D51-A0, PROG0063).
    all_linked: bool,
}

/// `[[opentp1.dam]]`: a logical file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamFile {
    name: String,
    file: PathBuf,
    block_length: usize,
    /// Not with `-n` of `damfile`, 回復対象外.
    recoverable: bool,
    /// `-d`, ディファード更新処理.
    deferred: bool,
    /// `-f`, キャッシュレスアクセス.
    cacheless: bool,
    /// What CBLDCDAM('STAT') gives as the physical file.
    physical_name: Option<String>,
}

/// `-a` of `tamtable` (DEFI0109).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Access {
    /// 参照型
    Read,
    /// 追加・削除できない更新型
    Rewrite,
    /// 追加・削除できる更新型
    Write,
    /// テーブル排他を確保しない，追加・削除できる更新型
    RecordLocks,
}

/// `[[opentp1.tam]]`: a TAM table, with the options of `tamcre` (OPER0586).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TamTable {
    name: String,
    file: PathBuf,
    /// `-r`: the length of a record of the file, with its key.
    record_length: usize,
    /// `-l`
    key_length: usize,
    /// `-k`: the bytes before the key.
    key_offset: usize,
    /// `-m`
    most: usize,
    /// `-t`; else hash.
    is_tree: bool,
    access: Access,
    /// `-s`: the programs get the record without its key.
    without_key: bool,
}

impl TamTable {
    /// The length of a record of the programs: "オプションで指定したレコード長-キー領域長" with `-s` (OPER0586).
    fn length(&self) -> usize {
        self.record_length - if self.without_key { self.key_length } else { 0 }
    }

    fn key<'r>(&self, record: &'r [u8]) -> &'r [u8] {
        &record[self.key_offset..self.key_offset + self.key_length]
    }

    /// The record of the file for one of the programs.
    fn stored(&self, key: &[u8], record: &[u8]) -> Vec<u8> {
        if self.without_key { [key, record].concat() } else { record.to_vec() }
    }

    /// The record of the programs for one of the file.
    fn given<'r>(&self, stored: &'r [u8]) -> &'r [u8] {
        &stored[if self.without_key { self.key_length } else { 0 }..]
    }

    /// Whether a statement locks the table too (table 4-9 of PROG0155, table 4-10 of PROG0156). That of a table whose records
    /// are not added or deleted, which `tam_tbl_lock_mode` can leave out, is always for reference, and never contends.
    fn locks_table(&self) -> bool {
        self.access == Access::Write
    }
}

/// "先頭がアルファベットの英数字列", 識別子 of the system definition (3000-3-D52-E0), of at most `most` characters.
fn is_name(t: &[u8], most: usize) -> bool {
    t.len() <= most && t.first().is_some_and(u8::is_ascii_alphabetic) && t.iter().all(u8::is_ascii_alphanumeric)
}

fn name_of(key: &str, item: &Item, most: usize) -> Read<String> {
    let t = text(key, item)?;
    if !is_name(t.as_bytes(), most) {
        return Err((format!("{key} must be 1 to {most} letters and digits of ASCII, the first a letter, as the system definition takes it (DEFI0107, DEFI0109)"), item.span()));
    }
    Ok(t)
}

fn number(key: &str, item: &Item, least: i32, most: i32) -> Read<usize> {
    let n = integer(key, item)?;
    if !(least..=most).contains(&n) {
        return Err((format!("{key} must be {least} to {most}"), item.span()));
    }
    Ok(n as usize)
}

impl FileServices {
    /// Reads `key` of `[opentp1]`, if it is one of the user files. The paths start from `folder`.
    pub(super) fn entry(&mut self, key: &str, item: &Item, folder: &Path) -> Read<bool> {
        match key {
            "dam-update-block" => self.dam_update_block = Some(number(key, item, 1, 32768)? as i32),
            "dam-update-block-over" => self.dam_flush = choice(key, item, &[("error", false), ("flush", true)], "")?,
            "dam-transaction-access" => self.dam_global = choice(key, item, &[("branch", false), ("global", true)], "")?,
            "tam-cbl-level" => self.tam_cbl_level = number(key, item, 0, 2)? as i32,
            "all-linked" => self.all_linked = yes_or_no(key, item)?,
            "dam" => {
                let mut all: Vec<DamFile> = Vec::new();
                for (t, span) in tables(key, item)? {
                    let f = DamFile::read(t, span.clone(), folder)?;
                    if all.iter().any(|o| o.name == f.name) {
                        return Err((format!("dam has the logical file {} more than once", f.name), span));
                    }
                    all.push(f);
                }
                self.dam = Some(all);
            }
            "tam" => {
                let mut all: Vec<TamTable> = Vec::new();
                for (t, span) in tables(key, item)? {
                    let f = TamTable::read(t, span.clone(), folder)?;
                    if all.iter().any(|o| o.name == f.name) {
                        return Err((format!("tam has the table {} more than once", f.name), span));
                    }
                    all.push(f);
                }
                self.tam = Some(all);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Whether there is a file or table.
    pub fn is_empty(&self) -> bool {
        self.dam().is_empty() && self.tam().is_empty()
    }

    fn dam(&self) -> &[DamFile] {
        self.dam.as_deref().unwrap_or_default()
    }

    fn tam(&self) -> &[TamTable] {
        self.tam.as_deref().unwrap_or_default()
    }

    /// The files of the host, with what they are for messages.
    fn paths(&self) -> impl Iterator<Item = (&Path, String)> {
        let dam = self.dam().iter().map(|f| (f.file.as_path(), format!("the DAM file {} of [[opentp1.dam]]", f.name)));
        dam.chain(self.tam().iter().map(|t| (t.file.as_path(), format!("the TAM table {} of [[opentp1.tam]]", t.name))))
    }

    /// Which file of the description is the file at `path`, which `real` makes comparable.
    pub fn has_path(&self, path: &Path, real: impl Fn(&Path) -> PathBuf) -> Option<String> {
        let this = real(path);
        self.paths().find(|(p, _)| real(p) == this).map(|(_, what)| what)
    }
}

impl DamFile {
    fn read(table: &dyn TableLike, span: Option<std::ops::Range<usize>>, folder: &Path) -> Read<DamFile> {
        let (mut name, mut file, mut block_length, mut recoverable, mut deferred, mut cacheless, mut physical_name) = (None, None, None, true, false, false, None);
        for (key, item) in table.iter() {
            match key {
                "name" => name = Some(name_of(key, item, 8)?),
                "file" => file = Some(folder.join(text(key, item)?)),
                "block-length" => {
                    // "セクタ長×n−8", 512 for a file of the system, at most 32760 (OPER0423).
                    let n = number(key, item, 504, 32760)?;
                    if (n + 8) % 512 != 0 {
                        return Err(("block-length must be a multiple of 512 less 8, such as 504 or 1016, as the block length of damload is (OPER0423)".into(), item.span()));
                    }
                    block_length = Some(n);
                }
                "recoverable" => recoverable = yes_or_no(key, item)?,
                "deferred" => deferred = yes_or_no(key, item)?,
                "cacheless" => cacheless = yes_or_no(key, item)?,
                "physical-name" => {
                    let t = text(key, item)?;
                    if t.is_empty() || t.len() > 63 || !t.bytes().all(|b| b.is_ascii_graphic()) {
                        return Err(("physical-name must be a path of 1 to 63 characters of ASCII, as that of damfile is (DEFI0107)".into(), item.span()));
                    }
                    physical_name = Some(t);
                }
                _ => return Err(unknown(key, "a DAM file of opentp1", item)),
            }
        }
        let (Some(name), Some(file), Some(block_length)) = (name, file, block_length) else { return Err(("a DAM file of opentp1 needs name, file and block-length".into(), span)) };
        // damfile 〔-{d|n〔-f〕}〕
        if deferred && !recoverable || cacheless && recoverable {
            return Err(("deferred is only for a recoverable file, and cacheless only for one with recoverable = false: damfile has -d or -n, and -f only with -n (DEFI0107)".into(), span));
        }
        Ok(DamFile { name, file, block_length, recoverable, deferred, cacheless, physical_name })
    }
}

impl TamTable {
    fn read(table: &dyn TableLike, span: Option<std::ops::Range<usize>>, folder: &Path) -> Read<TamTable> {
        const MOST: i32 = 1_000_000_000;
        let (mut name, mut file, mut record_length, mut key_length, mut key_offset, mut most, mut is_tree) = (None, None, None, None, None, None, None);
        let (mut access, mut without_key) = (Access::Read, false);
        for (key, item) in table.iter() {
            match key {
                "name" => name = Some(name_of(key, item, 32)?),
                "file" => file = Some(folder.join(text(key, item)?)),
                "record-length" => record_length = Some(number(key, item, 1, MOST)?),
                "key-length" => key_length = Some(number(key, item, 1, MOST)?),
                "key-offset" => key_offset = Some(number(key, item, 0, MOST)?),
                "records" => most = Some(number(key, item, 1, MOST)?),
                "index" => is_tree = Some(choice(key, item, &[("hash", false), ("tree", true)], "")?),
                "access" => {
                    let all = [("read", Access::Read), ("rewrite", Access::Rewrite), ("write", Access::Write), ("reclck", Access::RecordLocks)];
                    access = choice(key, item, &all, "")?;
                }
                "key-in-data" => without_key = !yes_or_no(key, item)?,
                _ => return Err(unknown(key, "a TAM table of opentp1", item)),
            }
        }
        let (Some(name), Some(file), Some(record_length), Some(key_length), Some(key_offset), Some(most), Some(is_tree)) = (name, file, record_length, key_length, key_offset, most, is_tree) else {
            return Err(("a TAM table of opentp1 needs name, file, record-length, key-length, key-offset, records and index".into(), span));
        };
        if key_offset + key_length > record_length {
            return Err(("the key, key-offset and key-length, must be inside record-length".into(), span));
        }
        if without_key && (key_offset != 0 || key_length == record_length) {
            return Err(("with key-in-data = false key-offset must be 0 (OPER0586), and the record must be longer than its key".into(), span));
        }
        Ok(TamTable { name, file, record_length, key_length, key_offset, most, is_tree, access, without_key })
    }
}

// -- the files of a run -------------------------------------------------------

/// To whom a lock or a change which is not committed belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Owner {
    /// A process: DAM files which are not recoverable (table 4-6 of PROG0147).
    Process(usize),
    /// A branch of a transaction: DAM files, where nothing says `global` (PROG0146).
    Branch(u64, u64),
    /// A global transaction: TAM tables (PROG0155), and DAM files with `global`.
    Transaction(u64),
}

impl Owner {
    fn transaction(self) -> Option<u64> {
        match self {
            Owner::Process(_) => None,
            Owner::Branch(t, _) | Owner::Transaction(t) => Some(t),
        }
    }
}

/// What can be locked.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum What {
    File(usize),
    Block(usize, u32),
    Table(usize),
    Record(usize, Vec<u8>),
}

/// What an owner did with a block (tables 4-1 and 4-3 of PROG0143 and PROG0147).
#[derive(Clone, Copy, Debug, Default)]
struct Done {
    /// READ for update, without REWT or WRIT after it; and whether it was read for reference since. The tables go by the call
    /// before (前回呼び出した関数), so that REWT gives 01605 then and WRIT is possible; the block still counts as read for update.
    pending: Option<bool>,
    /// REWT or WRIT.
    updated: bool,
}

/// How many blocks an owner used, against `dam_update_block` (DEFI0104).
#[derive(Clone, Debug, Default)]
struct Counts {
    /// Blocks of READ for update, of WRIT (of a process: after such a READ), and of REWT.
    inputs: u64,
    outputs: u64,
    rewritten: u64,
    /// The blocks read for update and not cancelled, or written.
    blocks: BTreeSet<(usize, u32)>,
}

/// A DAM file which a process has open.
#[derive(Clone, Debug)]
struct Opened {
    process: usize,
    descriptor: i32,
    file: usize,
    /// ファイル排他
    whole: bool,
    /// Data name G is 'W'.
    waits: bool,
    /// The transaction in which a recoverable file was opened, whose end closes it.
    transaction: Option<u64>,
}

/// The committed records of a TAM table.
#[derive(Clone, Debug, Default)]
struct Records {
    /// As in the file, in its order.
    stored: Vec<Vec<u8>>,
    by_key: BTreeMap<Vec<u8>, usize>,
    /// Some key has, or had, a byte from X"80" on.
    high: bool,
}

impl Records {
    fn of(t: &TamTable, stored: Vec<Vec<u8>>) -> Records {
        let by_key: BTreeMap<Vec<u8>, usize> = stored.iter().enumerate().map(|(i, r)| (t.key(r).to_vec(), i)).collect();
        let high = by_key.keys().any(|k| is_high(k));
        Records { stored, by_key, high }
    }

    /// The records of the file. `end` tells for a message what was not executed.
    fn read(t: &TamTable, end: &str) -> Result<Records, String> {
        let bytes = std::fs::read(&t.file).map_err(|e| format!("the TAM table {}: cannot read {}: {e}; {end}", t.name, t.file.display()))?;
        let n = bytes.len() / t.record_length;
        if bytes.len() % t.record_length != 0 || n > t.most {
            return Err(format!("the TAM table {}: {} has {} bytes, which are not at most {} records of {} bytes; {end}", t.name, t.file.display(), bytes.len(), t.most, t.record_length));
        }
        let records = Records::of(t, bytes.chunks(t.record_length).map(<[u8]>::to_vec).collect());
        if records.by_key.len() != n {
            return Err(format!("the TAM table {}: {} has two records with the same key; {end}", t.name, t.file.display()));
        }
        Ok(records)
    }

    /// Whether these are still the records of the file.
    fn are_in(&self, t: &TamTable) -> bool {
        let is_same = |bytes: Vec<u8>| bytes.len() == self.stored.len() * t.record_length && bytes.chunks(t.record_length).eq(self.stored.iter().map(Vec::as_slice));
        std::fs::read(&t.file).is_ok_and(is_same)
    }
}

/// What a message of a file read at its first use says.
const END: &str = "nothing of the call was executed";

/// How many blocks the DAM file has. `end` as in [`Records::read`].
fn blocks_of(f: &DamFile, end: &str) -> Result<u32, String> {
    let size = std::fs::metadata(&f.file).map_err(|e| format!("the DAM file {}: cannot read {}: {e}; {end}", f.name, f.file.display()))?.len();
    let n = size / f.block_length as u64;
    if n == 0 || size % f.block_length as u64 != 0 || n > i32::MAX as u64 {
        return Err(format!("the DAM file {}: {} has {size} bytes, which are not 1 or more blocks of {} bytes; {end}", f.name, f.file.display(), f.block_length));
    }
    Ok(n as u32)
}

/// What keeps other runs from a file which this run uses, until it ends.
#[derive(Debug)]
enum FromRuns {
    Apart(Apart),
    /// No lock can be had beside the file; whether that was told.
    Unlocked(bool),
}

/// The user files of the run, which all of its processes share.
#[derive(Debug, Default)]
pub struct Files {
    /// How many blocks each DAM file has.
    blocks: Vec<u32>,
    tables: Vec<Records>,
    /// The processes which called CBLDCDAM('STRT').
    started: HashSet<usize>,
    opened: Vec<Opened>,
    last_descriptor: i32,
    locks: HashMap<What, Vec<(Owner, bool)>>,
    /// The blocks of recoverable files changed and not committed.
    changed_blocks: BTreeMap<(usize, u32), (Owner, Vec<u8>)>,
    done: HashMap<(Owner, usize, u32), Done>,
    counts: HashMap<Owner, Counts>,
    /// The records changed and not committed, as in the file; `None` for one which was deleted.
    changed_records: BTreeMap<(usize, Vec<u8>), (u64, Option<Vec<u8>>)>,
    /// Some key of them has, or had, a byte from X"80" on.
    changed_high: bool,
    /// The files which the run uses, TAM tables with `true`.
    from_runs: HashMap<(bool, usize), FromRuns>,
    /// What the run has to be told, with the next call.
    warnings: Vec<String>,
    /// The transactions which used a TAM table.
    tam_transactions: HashSet<u64>,
    /// The branches and the processes which used recoverable DAM files (`false`) or TAM tables (`true`).
    branches: HashSet<(u64, bool)>,
    processes: HashSet<(usize, bool)>,
}

/// The part of `path` which `blocks` has, one block after another.
fn read_blocks(path: &Path, length: usize, blocks: &[u32]) -> Result<Vec<u8>, String> {
    let failed = |e: std::io::Error| format!("cannot read {}: {e}", path.display());
    let mut file = std::fs::File::open(path).map_err(failed)?;
    let mut out = vec![0; blocks.len() * length];
    for (part, &b) in out.chunks_mut(length).zip(blocks) {
        file.seek(SeekFrom::Start(u64::from(b) * length as u64)).map_err(failed)?;
        file.read_exact(part).map_err(failed)?;
    }
    Ok(out)
}

/// What a commit does to one file of the host. All of them are prepared, with every file open for writing, before the first one is
/// changed, so that a file which cannot be written leaves all of them as they were.
#[derive(Debug)]
enum Change {
    /// Parts of the file: where, what comes there, and what is there now, less or nothing at the end of the file.
    Parts { path: PathBuf, file: std::fs::File, size: u64, parts: Vec<(u64, Vec<u8>, Vec<u8>)> },
    /// All of it: `new` is the file which takes its place, and `old` a copy of the one which is there now. So nothing has to be written to take
    /// the change back, which a full disk would not let.
    Whole { path: PathBuf, new: PathBuf, old: PathBuf, step: Step },
}

/// Where a [`Change::Whole`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Prepared,
    Applied,
    /// The old file could not be put back: it stays as the copy.
    Kept,
}

impl Change {
    fn parts(path: &Path, parts: Vec<(u64, Vec<u8>)>) -> std::io::Result<Change> {
        let mut file = std::fs::OpenOptions::new().read(true).write(true).open(path)?;
        let size = file.metadata()?.len();
        let mut all = Vec::with_capacity(parts.len());
        for (at, bytes) in parts {
            let mut old = vec![0; size.saturating_sub(at).min(bytes.len() as u64) as usize];
            if !old.is_empty() {
                file.seek(SeekFrom::Start(at))?;
                file.read_exact(&mut old)?;
            }
            all.push((at, bytes, old));
        }
        Ok(Change::Parts { path: path.to_path_buf(), file, size, parts: all })
    }

    fn whole(path: &Path, content: &[u8]) -> std::io::Result<Change> {
        // A rename does not ask everywhere whether the file itself can be written.
        std::fs::OpenOptions::new().write(true).open(path)?;
        // Of a link the file it leads to is replaced.
        let path = std::fs::canonicalize(path)?;
        let change = Change::Whole { new: beside(&path, "new"), old: copy_beside(&path)?, path, step: Step::Prepared };
        if let Change::Whole { path, new, .. } = &change {
            write_as(path, new, content)?;
        }
        Ok(change)
    }

    fn path(&self) -> &Path {
        match self {
            Change::Parts { path, .. } | Change::Whole { path, .. } => path,
        }
    }

    fn apply(&mut self) -> std::io::Result<()> {
        match self {
            Change::Parts { file, parts, .. } => {
                for (at, bytes, _) in parts.iter() {
                    file.seek(SeekFrom::Start(*at))?;
                    file.write_all(bytes)?;
                }
            }
            Change::Whole { path, new, step, .. } => {
                cobaltite_runtime::run_lock::replace(new, path)?;
                *step = Step::Applied;
            }
        }
        Ok(())
    }

    /// Puts back what the file had before `apply`, which may have failed in the middle.
    fn undo(&mut self) -> std::io::Result<()> {
        match self {
            Change::Parts { file, size, parts, .. } => {
                for (at, _, old) in parts.iter() {
                    file.seek(SeekFrom::Start(*at))?;
                    file.write_all(old)?;
                }
                if file.metadata()?.len() > *size {
                    file.set_len(*size)?;
                }
            }
            Change::Whole { path, old, step, .. } if *step == Step::Applied => {
                *step = Step::Kept;
                cobaltite_runtime::run_lock::replace(old, path)?;
                *step = Step::Prepared;
            }
            Change::Whole { .. } => {}
        }
        Ok(())
    }

    /// What a message tells of what the file had before, after `undo` failed.
    fn before(&self) -> String {
        match self {
            Change::Whole { old, .. } => format!("what it had before the transaction is in {}", old.display()),
            Change::Parts { .. } => "there is no copy of what it had before the transaction".into(),
        }
    }
}

impl Drop for Change {
    /// The files beside are gone, but the old one if it could not be put back.
    fn drop(&mut self) {
        if let Change::Whole { new, old, step, .. } = self {
            let _ = std::fs::remove_file(new);
            if *step != Step::Kept {
                let _ = std::fs::remove_file(old);
            }
        }
    }
}

/// Removes a file which a killed run with the same process number left at `path`. It has its own permissions, and who has it open would read
/// what is written into it.
fn remove_left(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Writes the file `new`, which nobody can read who cannot read the one at `path`: it has the permissions of that one before anything is in it.
fn write_as(path: &Path, new: &Path, content: &[u8]) -> std::io::Result<()> {
    remove_left(new)?;
    let permissions = std::fs::metadata(path)?.permissions();
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(permissions.mode() & 0o777);
    }
    let mut file = options.open(new)?;
    // The mode at the creation loses what the umask has.
    #[cfg(unix)]
    file.set_permissions(permissions)?;
    file.write_all(content)?;
    // Elsewhere the only one is read-only, which keeps nobody from reading.
    #[cfg(not(unix))]
    std::fs::set_permissions(new, permissions)?;
    Ok(())
}

/// Makes a copy of the file at `path` beside it, which has its name only once it is whole. It is no hard link: after a kill that would change with
/// the file. A copy which is there stays as it is, as it can have what an earlier run could not put back.
fn copy_beside(path: &Path) -> std::io::Result<PathBuf> {
    let mut n = 1;
    let old = loop {
        let old = beside(path, &if n == 1 { "old".into() } else { format!("old{n}") });
        if std::fs::symlink_metadata(&old).is_err() {
            break old;
        }
        n += 1;
    };
    let part = beside(path, "new");
    remove_left(&part)?;
    if let Err(e) = std::fs::copy(path, &part).and_then(|_| std::fs::rename(&part, &old)) {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    Ok(old)
}

/// The name of the file which is written before it takes the place of `path`, as at the CLOSE of an indexed file.
fn beside(path: &Path, end: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.{end}", std::process::id()));
    path.with_file_name(name)
}

/// What a commit says of a file which it cannot write.
fn not_written(path: &Path, e: &std::io::Error) -> String {
    format!("cannot write {}: {e}", path.display())
}

const NOTHING_WRITTEN: &str = "; the transaction was not committed, and no file has a change of it";

/// Changes the files. If one fails, those before it get back what they had.
fn apply_all(mut changes: Vec<Change>) -> Result<(), String> {
    for k in 0..changes.len() {
        let Err(e) = changes[k].apply() else { continue };
        let text = not_written(changes[k].path(), &e);
        return Err(take_back(&mut changes[..=k], text));
    }
    Ok(())
}

/// Gives the files back what they had, the last one first. `text` tells why, and gets what became of them.
fn take_back(changes: &mut [Change], mut text: String) -> String {
    let mut is_whole = true;
    for c in changes.iter_mut().rev() {
        let Err(e) = c.undo() else { continue };
        is_whole = false;
        text += &format!("; what the transaction changed in {} could not be taken back: {e}; {}", c.path().display(), c.before());
    }
    if is_whole { text + NOTHING_WRITTEN } else { text }
}

/// Writes parts of a file, each at its place.
fn write_parts<'p>(path: &Path, parts: impl Iterator<Item = (u64, &'p [u8])>) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("cannot write {}: {e}", path.display());
    let mut file = std::fs::OpenOptions::new().write(true).open(path).map_err(failed)?;
    for (at, bytes) in parts {
        file.seek(SeekFrom::Start(at)).map_err(failed)?;
        file.write_all(bytes).map_err(failed)?;
    }
    Ok(())
}

impl Files {
    /// Looks at the files of the description before the run starts.
    pub fn new(o: &OpenTp1) -> Result<Files, String> {
        let mut files = Files::default();
        let mut seen: HashMap<PathBuf, String> = HashMap::new();
        for (path, what) in o.files.paths() {
            let real = std::fs::canonicalize(path).map_err(|e| format!("{what}: cannot read {}: {e}; nothing was executed", path.display()))?;
            if let Some(other) = seen.insert(real, what.clone()) {
                return Err(format!("{what} and {other} have the same file {}; nothing was executed", path.display()));
            }
        }
        const END: &str = "nothing was executed";
        for f in o.files.dam() {
            files.blocks.push(blocks_of(f, END)?);
        }
        for t in o.files.tam() {
            // Another run which writes the table now can have a part of it there. Then nothing is known of it before this run has it for
            // itself, which reads it again.
            let records = Records::read(t, END).or_else(|e| match Apart::take(&t.file, false) {
                Ok(None) => Ok(Records::default()),
                _ => Records::read(t, END).map_err(|_| e),
            })?;
            files.tables.push(records);
        }
        Ok(files)
    }

    /// The global transaction `ended` has ended: with `commits` its changes go to the files, else they are gone. Its locks are
    /// released, and the files which were opened in it are closed (PCBL0039, PROG0143, PROG0155).
    pub fn ended(&mut self, o: &OpenTp1, ended: u64, commits: bool) -> Result<(), String> {
        let written = if commits { self.commit(o, ended) } else { Ok(()) };
        self.changed_blocks.retain(|_, (owner, _)| owner.transaction() != Some(ended));
        self.changed_records.retain(|_, (t, _)| *t != ended);
        self.done.retain(|(owner, ..), _| owner.transaction() != Some(ended));
        self.counts.retain(|owner, _| owner.transaction() != Some(ended));
        self.release_all(|owner| owner.transaction() == Some(ended));
        self.opened.retain(|f| f.transaction != Some(ended));
        self.tam_transactions.remove(&ended);
        written
    }

    fn commit(&mut self, o: &OpenTp1, ended: u64) -> Result<(), String> {
        let not_prepared = |path: &Path, e: std::io::Error| not_written(path, &e) + NOTHING_WRITTEN;
        let mut changes: Vec<Change> = Vec::new();
        for (i, f) in o.files.dam().iter().enumerate() {
            let changed = self.changed_blocks.range((i, 0)..=(i, u32::MAX)).filter(|(_, (owner, _))| owner.transaction() == Some(ended));
            let parts: Vec<(u64, Vec<u8>)> = changed.map(|((_, b), (_, bytes))| (u64::from(*b) * f.block_length as u64, bytes.clone())).collect();
            if !parts.is_empty() {
                changes.push(Change::parts(&f.file, parts).map_err(|e| not_prepared(&f.file, e))?);
            }
        }
        // What the tables have after it: the records which changed or came, or all of them where some went.
        let mut updated: Vec<(usize, Vec<(usize, Vec<u8>)>, Vec<(Vec<u8>, Vec<u8>)>)> = Vec::new();
        let mut rewritten: Vec<(usize, Records)> = Vec::new();
        for (i, t) in o.files.tam().iter().enumerate() {
            let records = &self.tables[i];
            let (mut changed, mut added, mut deleted) = (Vec::new(), Vec::new(), HashSet::new());
            for ((_, key), (_, record)) in self.changed_records.range((i, Vec::<u8>::new())..(i + 1, Vec::<u8>::new())).filter(|(_, (owner, _))| *owner == ended) {
                match (records.by_key.get(key).copied(), record) {
                    (Some(at), Some(r)) => changed.push((at, r.clone())),
                    (None, Some(r)) => added.push((key.clone(), r.clone())),
                    (Some(at), None) => {
                        deleted.insert(at);
                    }
                    (None, None) => {}
                }
            }
            if !deleted.is_empty() {
                let mut all = records.stored.clone();
                for (at, r) in changed {
                    all[at] = r;
                }
                all.extend(added.into_iter().map(|(_, r)| r));
                let kept: Vec<Vec<u8>> = all.into_iter().enumerate().filter(|(at, _)| !deleted.contains(at)).map(|(_, r)| r).collect();
                changes.push(Change::whole(&t.file, &kept.concat()).map_err(|e| not_prepared(&t.file, e))?);
                rewritten.push((i, Records::of(t, kept)));
            } else if !changed.is_empty() || !added.is_empty() {
                let end = records.stored.len();
                let places = changed.iter().map(|(at, r)| (*at, r)).chain(added.iter().enumerate().map(|(k, (_, r))| (end + k, r)));
                let parts: Vec<(u64, Vec<u8>)> = places.map(|(at, r)| (at as u64 * t.record_length as u64, r.clone())).collect();
                changes.push(Change::parts(&t.file, parts).map_err(|e| not_prepared(&t.file, e))?);
                updated.push((i, changed, added));
            }
        }
        apply_all(changes)?;
        for (i, records) in rewritten {
            self.tables[i] = records;
        }
        for (i, changed, added) in updated {
            let records = &mut self.tables[i];
            for (at, r) in changed {
                records.stored[at] = r;
            }
            for (key, r) in added {
                records.high |= is_high(&key);
                records.by_key.insert(key, records.stored.len());
                records.stored.push(r);
            }
        }
        Ok(())
    }

    /// What keeps the process of a service group after a synchronous CALL: its branch used a resource manager, with which its
    /// client is not known to be linked, so that the branch waits for the end of the transaction itself (2.3.5 (1) to (3)
    /// of 3000-3-D51-A0, PROG0063).
    pub(super) fn keeps(&self, services: &FileServices, client: &Session, server: &Session) -> bool {
        !services.all_linked && [false, true].into_iter().any(|tam| self.branches.contains(&(server.branch_id, tam)) && !self.processes.contains(&(client.process, tam)))
    }

    /// Whether the transaction has changed something which its commit writes.
    pub fn changes(&self, transaction: u64) -> bool {
        self.changed_blocks.values().any(|(owner, _)| owner.transaction() == Some(transaction)) || self.changed_records.values().any(|(t, _)| *t == transaction)
    }

    /// Whether the transaction used a TAM table.
    pub(super) fn used_tam(&self, transaction: u64) -> bool {
        self.tam_transactions.contains(&transaction)
    }

    fn uses(&mut self, session: &Session, tam: bool) {
        self.branches.insert((session.branch_id, tam));
        self.processes.insert((session.process, tam));
    }

    // -- locks

    /// Whether another owner keeps `what` from being locked, for updates or not.
    fn kept(&self, owner: Owner, what: &What, updates: bool) -> bool {
        self.locks.get(what).is_some_and(|all| all.iter().any(|(o, u)| *o != owner && (*u || updates)))
    }

    fn lock(&mut self, owner: Owner, what: What, updates: bool) {
        let all = self.locks.entry(what).or_default();
        match all.iter_mut().find(|(o, _)| *o == owner) {
            Some((_, u)) => *u |= updates,
            None => all.push((owner, updates)),
        }
    }

    /// Releases a lock of `owner`; with `only_shared` one for updates stays.
    fn release(&mut self, owner: Owner, what: &What, only_shared: bool) {
        if let Some(all) = self.locks.get_mut(what) {
            all.retain(|(o, u)| *o != owner || only_shared && *u);
            if all.is_empty() {
                self.locks.remove(what);
            }
        }
    }

    fn release_all(&mut self, of: impl Fn(Owner) -> bool) {
        self.locks.retain(|_, all| {
            all.retain(|(o, _)| !of(*o));
            !all.is_empty()
        });
    }

    /// Of a process: only what it read for update and did not rewrite stands against the limit, with what it wrote since then.
    /// Once there is no such block, the count starts again.
    fn forget_blocks(&mut self, owner: Owner) {
        self.done.retain(|(o, ..), d| *o != owner || d.pending.is_some());
        if !self.done.keys().any(|(o, ..)| *o == owner) {
            self.counts.remove(&owner);
        }
    }

    /// Whether another owner has a lock of the DAM file or of a block of it.
    fn file_kept(&self, owner: Owner, file: usize) -> bool {
        self.locks.iter().any(|(what, all)| matches!(what, What::File(f) | What::Block(f, _) if *f == file) && all.iter().any(|(o, _)| *o != owner))
    }
}

// -- a call -------------------------------------------------------------------

/// How a call ends other than with 00000.
enum Stop {
    /// With this status code.
    Status(&'static str),
    /// It is refused.
    Refused(String),
}

impl From<String> for Stop {
    fn from(text: String) -> Stop {
        Stop::Refused(text)
    }
}

type Ends<T> = Result<T, Stop>;

fn status<T>(code: &'static str) -> Ends<T> {
    Err(Stop::Status(code))
}

fn refused<T>(text: String) -> Ends<T> {
    Err(Stop::Refused(text))
}

/// What a call has around it.
struct Call<'c> {
    /// The program with its request code and page, for messages.
    what: String,
    services: &'c FileServices,
    policy: &'c Policy,
    atomic_update: Option<bool>,
    /// `Around::has_sql`
    has_sql: bool,
}

impl Call<'_> {
    /// Refuses the call by the point `code`.
    fn decide<T>(&self, code: &str, why: &str) -> Ends<T> {
        refused(refusal(registry().decide(code, self.policy), format!("{} {why}", self.what)))
    }

    /// Before the first change which waits for a commit: with EXEC SQL in the run no end of the transaction is executed (CBLDCTRN),
    /// so that the change could only be lost.
    fn can_be_committed(&self) -> Ends<()> {
        if !self.has_sql {
            return Ok(());
        }
        refused(format!(
            "not supported: {} changes a recoverable DAM file or a TAM table in a run with EXEC SQL, whose database would be a resource manager of the transaction, which the run does not commit or roll back with it; nothing of the call was executed, but what the run did before it stays, also what EXEC SQL committed",
            self.what
        ))
    }

    /// Whether the UAP has the transaction attribute.
    fn attribute(&self) -> Ends<bool> {
        match self.atomic_update {
            Some(a) => Ok(a),
            None => refused(format!("{} depends on the transaction attribute of the UAP, atomic_update of its user service definition, which the description of the input does not tell: atomic-update in [opentp1]", self.what)),
        }
    }

    /// A lock which another owner has is waited for.
    fn waits<T>(&self) -> Ends<T> {
        refused(format!(
            "not supported: {} waits for what a transaction or a UAP which goes on only later in the run has locked, until that releases it or the time of the lock service is over: the run has no such time; nothing of the call was executed",
            self.what
        ))
    }

    /// Before the first use of a file, and before the first one which locks it for updates: keeps other runs from it until this run ends. As long
    /// as all of them only read, they have it together. No page tells of two systems with one file, so this is no status code.
    ///
    /// What another run wrote before that is read now, and once more where the lock is made one for updates, as another run can come between where the
    /// system has to give the lock back for that. Where the lock cannot be made, as in a folder which is read-only, the run goes on, and an update
    /// is told, as at the OPEN of a file of COBOL.
    fn has_file(&self, tam: bool, file: usize, updates: bool, files: &mut Files) -> Ends<()> {
        let (path, name) = match tam {
            true => (&self.services.tam()[file].file, format!("the TAM table {}", self.services.tam()[file].name)),
            false => (&self.services.dam()[file].file, format!("the DAM file {}", self.services.dam()[file].name)),
        };
        let elsewhere = || {
            refused(format!(
                "not supported: {} uses {name} ({}), which another run has: separate runs can have it together only as long as all of them read it, and each one has it until it ends; nothing of the call was executed",
                self.what,
                path.display()
            ))
        };
        // No program reaches this: the lock was had for reading, and to change it needs nothing new of the system.
        let no_lock = |e: std::io::Error| Stop::Refused(format!("internal error: the lock on {name} ({}) cannot be changed: {e}", path.display()));
        let warning = |e: Option<std::io::Error>| {
            let why = e.map(|e| format!(": {e}")).unwrap_or_default();
            format!("warning: other runs are not kept from {name} ({}), so what one of them writes can be lost: no lock can be had beside it{why}", path.display())
        };
        // Where the system had to give back a lock to change it, another run can have come between.
        if matches!(files.from_runs.get(&(tam, file)), Some(FromRuns::Apart(a)) if !a.is_held()) {
            files.from_runs.remove(&(tam, file));
        }
        match files.from_runs.get_mut(&(tam, file)) {
            Some(FromRuns::Apart(a)) if !updates || a.is_for_updates() => return Ok(()),
            Some(FromRuns::Apart(a)) => {
                if !a.for_updates().map_err(no_lock)? {
                    return elsewhere();
                }
                return self.read_again(tam, file, files);
            }
            Some(FromRuns::Unlocked(is_told)) => {
                if updates && !std::mem::replace(is_told, true) {
                    files.warnings.push(warning(None));
                }
                return Ok(());
            }
            None => {}
        }
        let had = match Apart::take(path, updates) {
            Ok(Some(apart)) => FromRuns::Apart(apart),
            Ok(None) => return elsewhere(),
            Err(e) => {
                if updates {
                    files.warnings.push(warning(Some(e)));
                }
                FromRuns::Unlocked(updates)
            }
        };
        // With the lock, as at every OPEN of a file of COBOL: no run is in the middle of it, and what a killed one left beside it is not in the file.
        if let Some(why) = changes_beside(path) {
            return refused(format!("not supported: {} uses {name} ({}): {why}; nothing of the call was executed", self.what, path.display()));
        }
        self.read_again(tam, file, files)?;
        files.from_runs.insert((tam, file), had);
        Ok(())
    }

    /// Counts the blocks of a DAM file, or reads a TAM table if the file has something else.
    fn read_again(&self, tam: bool, file: usize, files: &mut Files) -> Ends<()> {
        if !tam {
            files.blocks[file] = blocks_of(&self.services.dam()[file], END)?;
        } else if !files.tables[file].are_in(&self.services.tam()[file]) {
            files.tables[file] = Records::read(&self.services.tam()[file], END)?;
        }
        Ok(())
    }

    /// Refuses an access after the rollback of the branch: whether it finds what the branch changed, and its locks, no page tells.
    fn not_rolled_back(&self, session: &Session) -> Ends<()> {
        if session.in_transaction && session.branch_rolled_back {
            return self.decide("UTP022", "after CBLDCTRN('U-ROLL  ') of a branch of the transaction other than its root, which leaves the branch in the transaction (PCBL0145)");
        }
        Ok(())
    }
}

/// The request code of CBLDCDAM and CBLDCTAM, the first item of their second parameter (PCBL0042, PCBL0134).
pub(super) fn request_code(args: &dyn Arguments) -> Result<String, String> {
    if args.count() < 2 || args.is_omitted(1) {
        return Ok(String::new());
    }
    let second = args.bytes(1)?;
    Ok(String::from_utf8_lossy(&second[..second.len().min(4)]).trim_end_matches(' ').to_string())
}

/// Executes a call of CBLDCDAM or CBLDCTAM, whose request code is `code`.
pub(super) fn execute(name: &str, code: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<(), String> {
    let is_dam = name == "CBLDCDAM";
    let policy = around.policy;
    let of_page = |given: usize, page: &str| refusal(registry().decide("UTP004", policy), format!("CALL '{name}' with {given} arguments, where {page}"));
    let given = (0..args.count()).filter(|&i| !args.is_omitted(i)).count();
    if args.count() < 2 || args.is_omitted(1) {
        return Err(of_page(given, "the second has the request code (PCBL0042, PCBL0134)"));
    }
    let put = |args: &mut dyn Arguments, status: &str| if is_dam { set_status(args, status) } else { args.set_bytes(0, 4, status.as_bytes()) };
    // PCBL0042: 01690, "インタフェースコード（データ名A）が間違っています".
    if is_dam && field(args, policy, 0, 0..8)? != b"DCDAMSVC" {
        return put(args, "01690");
    }
    let Some(request) = REQUESTS.iter().find(|r| r.program == name && r.code == code) else {
        // 01691 of each page of CBLDCDAM, 01708 of those of CBLDCTAM: the request code is wrong.
        return put(args, if is_dam { "01691" } else { "01708" });
    };
    if let Does::Refused(why) = request.does {
        return Err(format!("not supported: CALL '{name}' with the request code '{code}' of OpenTP1 (3000-3-D55-A0 {}): {why}; nothing of the call was executed", request.page));
    }
    let what = format!("CALL '{name}' with the request code '{code}' ({})", request.page);
    // The form of STRT and END has three parameters, but describes two (PCBL0047, PCBL0040): both are taken.
    let (least, most) = match (is_dam, code) {
        (true, "OPEN" | "CLOS") => (2, 2),
        (true, "STRT" | "END") => (2, 3),
        (true, _) => (3, 3),
        (false, _) => (4, 4),
    };
    if !(least..=most).contains(&args.count()) || given != args.count() {
        return Err(refusal(registry().decide("UTP004", policy), format!("{what} with {given} arguments, where its page has {most}")));
    }
    // Each page of CBLDCDAM has 01600 for "CBLDCRPC('OPEN    ')を呼び出していません"; those of CBLDCTAM have no code for it.
    if is_dam && !session.open_called {
        return put(args, "01600");
    }
    if session.state == State::NotOpened {
        return Err(refusal(registry().decide("UTP001", policy), format!("{what} without a successful CBLDCRPC('OPEN    ') before it (PCBL0124)")));
    }
    let services = &around.opentp1.files;
    let is_told = if is_dam { services.dam.is_some() } else { services.tam.is_some() };
    if !is_told {
        let (key, what_they_are) = if is_dam { ("dam", "DAM files") } else { ("tam", "TAM tables") };
        return Err(format!("{what} needs the {what_they_are} of the system, which the description of the input does not tell: [[opentp1.{key}]], or {key} = [] in [opentp1] for none; nothing of the call was executed"));
    }
    let call = Call { what, services, policy, atomic_update: around.atomic_update, has_sql: around.has_sql };
    let files = &mut *around.files;
    let done = if is_dam { call.dam(code, args, session, files) } else { call.tam(code, args, session, files) };
    for line in files.warnings.drain(..) {
        writeln!(around.log, "{line}").map_err(|e| e.to_string())?;
    }
    match done {
        Ok(()) => put(args, "00000"),
        Err(Stop::Status(s)) => put(args, s),
        Err(Stop::Refused(text)) => Err(text),
    }
}

// -- DAM ----------------------------------------------------------------------

/// The blocks of a call of READ, REWT or WRIT.
struct Blocks {
    opened: Opened,
    owner: Option<Owner>,
    blocks: Vec<u32>,
    /// Their bytes.
    length: usize,
    /// Data name E.
    given: i64,
}

impl Call<'_> {
    /// CBLDCDAM: id1 has the logical file name C at byte 16, D at 24, E at 28 and the descriptor H at 32; id2 the
    /// request code, items of one byte from 4 on, Z at 8 and the ranges of blocks from 12 on; id3 the data.
    fn dam(&self, code: &str, args: &mut dyn Arguments, session: &Session, files: &mut Files) -> Ends<()> {
        if long_at(args, self.policy, 1, 8)? != 0 {
            return self.decide("UTP013", "with a data name Z which is not 0, for which the page has no status code");
        }
        match code {
            "STRT" => {
                if !files.started.insert(session.process) {
                    return status("01647");
                }
                Ok(())
            }
            "END" => {
                if !files.started.remove(&session.process) {
                    return status("01605");
                }
                // The descriptors are valid until END (4.1.8 (2) of PROG0147), and so are the locks (table 4-6).
                let owner = Owner::Process(session.process);
                files.opened.retain(|f| f.process != session.process || self.services.dam()[f.file].recoverable);
                files.done.retain(|(o, ..), _| *o != owner);
                files.counts.remove(&owner);
                files.release_all(|o| o == owner);
                Ok(())
            }
            "OPEN" => self.dam_open(args, session, files),
            "CLOS" => self.dam_close(args, session, files),
            "READ" => self.dam_read(args, session, files),
            "REWT" => self.dam_rewrite(args, session, files),
            "WRIT" => self.dam_write(args, session, files),
            _ => self.dam_status(args, session, files),
        }
    }

    /// The file of data name C: 01610 for a name which is none, 01601 for one which is not defined.
    fn dam_file(&self, args: &dyn Arguments) -> Ends<usize> {
        let c = field(args, self.policy, 0, 16..24)?;
        let name = trimmed(&c);
        if !is_name(name, 8) {
            return status("01610");
        }
        if let Some(i) = self.services.dam().iter().position(|f| f.name.as_bytes() == name) {
            return Ok(i);
        }
        if self.services.tam().iter().any(|t| t.name.as_bytes() == name) {
            return refused(format!("not supported: {} with the name of a TAM table, whose records the calls of DAM can use as blocks (4.2.9 of 3000-3-D51-A0, PROG0158), which is not executed; nothing of the call was executed", self.what));
        }
        status("01601")
    }

    /// The owner of what the process does with a recoverable file now; `None` outside a transaction.
    fn branch(&self, session: &Session) -> Option<Owner> {
        let t = session.transaction;
        session.in_transaction.then_some(if self.services.dam_global { Owner::Transaction(t) } else { Owner::Branch(t, session.branch_id) })
    }

    fn dam_open(&self, args: &mut dyn Arguments, session: &Session, files: &mut Files) -> Ends<()> {
        let file = self.dam_file(args)?;
        let kinds = field(args, self.policy, 1, 4..6)?;
        let (whole, waits) = match (kinds[0], kinds[1]) {
            (f @ (b'B' | b'F'), g @ (b'W' | b'N' | b' ')) => (f == b'F', g == b'W'),
            _ => return status("01611"),
        };
        let recoverable = self.services.dam()[file].recoverable;
        let owner = if recoverable {
            if !self.attribute()? {
                return status("01600");
            }
            self.not_rolled_back(session)?;
            let branch = self.branch(session);
            if whole && (branch.is_none() || self.services.dam_global) {
                return status("01600");
            }
            branch
        } else {
            if !files.started.contains(&session.process) {
                return status(if self.attribute()? { "01605" } else { "01600" });
            }
            Some(Owner::Process(session.process))
        };
        if files.opened.iter().any(|f| f.process == session.process && f.file == file) {
            return status("01608");
        }
        if let Some(owner) = owner.filter(|_| whole) {
            if files.file_kept(owner, file) {
                // A recoverable file never waits at OPEN (PCBL0042).
                return if waits && !recoverable { self.waits() } else { status("01602") };
            }
        }
        if owner.is_some() && whole {
            self.has_file(false, file, true, files)?;
        }
        field(args, self.policy, 0, 32..36)?;
        let descriptor = files.last_descriptor + 1;
        set_long_at(args, 0, 32, descriptor)?;
        files.last_descriptor = descriptor;
        if let Some(owner) = owner.filter(|_| whole) {
            files.lock(owner, What::File(file), true);
        }
        let transaction = session.in_transaction.then_some(session.transaction).filter(|_| recoverable);
        files.opened.push(Opened { process: session.process, descriptor, file, whole, waits, transaction });
        Ok(())
    }

    /// Which open file data name H names; data name C has to be its name.
    fn opened(&self, args: &dyn Arguments, session: &Session, files: &Files) -> Ends<usize> {
        let c = field(args, self.policy, 0, 16..24)?;
        let h = long_at(args, self.policy, 0, 32)?;
        let named = self.services.dam().iter().find(|f| f.name.as_bytes() == trimmed(&c));
        let Some(at) = files.opened.iter().position(|f| f.process == session.process && f.descriptor == h) else {
            // 01600 is for a file which is not recoverable without STRT before it, which nothing can have opened then.
            return status(if named.is_some_and(|f| !f.recoverable) && !files.started.contains(&session.process) { "01600" } else { "01603" });
        };
        if named != Some(&self.services.dam()[files.opened[at].file]) {
            return self.decide("UTP012", "with a data name C which is not the name of the file which the descriptor of data name H is for");
        }
        Ok(at)
    }

    fn dam_close(&self, args: &mut dyn Arguments, session: &Session, files: &mut Files) -> Ends<()> {
        let at = self.opened(args, session, files)?;
        let f = files.opened[at].clone();
        // "トランザクションの範囲外でオープンしているDAMファイルを，トランザクションの範囲内でクローズしています".
        let recoverable = self.services.dam()[f.file].recoverable;
        if recoverable && f.transaction.is_none() && session.in_transaction {
            return status("01600");
        }
        // The lock of a whole file which is not recoverable ends here, that of others with the transaction (table 4-6 of PROG0147).
        if !recoverable && f.whole {
            files.release(Owner::Process(session.process), &What::File(f.file), false);
        }
        files.opened.remove(at);
        Ok(())
    }

    /// The blocks which a call names: D pairs of the first and the last block, I and J, from byte 12 of id2.
    fn dam_blocks(&self, args: &dyn Arguments, session: &Session, files: &mut Files) -> Ends<Blocks> {
        let opened = files.opened[self.opened(args, session, files)?].clone();
        let file = &self.services.dam()[opened.file];
        let (d, e) = (long_at(args, self.policy, 0, 24)?, long_at(args, self.policy, 0, 28)?);
        if d < 1 {
            return status("01609");
        }
        let mut parts = Vec::new();
        for k in 0..d as usize {
            let (i, j) = (long_at(args, self.policy, 1, 12 + 8 * k)?, long_at(args, self.policy, 1, 16 + 8 * k)?);
            // J = 0 is for the block I only.
            let last = if j == 0 { i } else { j };
            if i < 0 || last < i {
                return status("01606");
            }
            parts.push(i as u32..=last as u32);
        }
        // How many blocks the file has is known only once no other run can change it.
        self.has_file(false, opened.file, false, files)?;
        if parts.iter().any(|p| *p.end() >= files.blocks[opened.file]) {
            return status("01606");
        }
        let blocks: Vec<u32> = parts.into_iter().flatten().collect();
        let owner = if file.recoverable { self.branch(session) } else { Some(Owner::Process(session.process)) };
        if file.recoverable {
            self.not_rolled_back(session)?;
        }
        let length = blocks.len() * file.block_length;
        Ok(Blocks { opened, owner, blocks, length, given: e.into() })
    }

    /// [`Call::has_file`] for updates of the blocks. Where the system had to give back the lock to change it, another run can have left a shorter file.
    fn has_blocks(&self, b: &Blocks, files: &mut Files) -> Ends<()> {
        self.has_file(false, b.opened.file, true, files)?;
        if b.blocks.iter().any(|&k| k >= files.blocks[b.opened.file]) {
            return status("01606");
        }
        Ok(())
    }

    /// Whether the call waits for a lock: `item` of the call, or data name G of OPEN for a space.
    fn dam_waits(item: u8, opened: &Opened) -> bool {
        item == b'W' || item == b' ' && opened.waits
    }

    fn most_blocks(&self) -> u64 {
        self.services.dam_update_block.unwrap_or(8) as u64
    }

    /// The limit of `dam_update_block`, before `b` is read for update or written (`writes`).
    fn dam_limit(&self, b: &Blocks, owner: Owner, writes: bool, files: &Files) -> Ends<()> {
        let most = self.most_blocks();
        let none = Counts::default();
        let had = files.counts.get(&owner).unwrap_or(&none);
        let new: BTreeSet<(usize, u32)> = b.blocks.iter().map(|&k| (b.opened.file, k)).collect();
        let n = b.blocks.len() as u64;
        let pending: BTreeSet<(usize, u32)> = files.done.iter().filter(|((o, ..), d)| *o == owner && d.pending.is_some()).map(|((_, f, k), _)| (*f, *k)).collect();
        let (is_pending, with_new) = (pending.len() as u64, pending.union(&new).count() as u64);
        // The fewest and the most blocks which the call makes, by the readings of DEFI0104.
        let (fewest, greatest, over) = if let Owner::Process(_) = owner {
            // "D": the blocks of one call; "E + F − G": read for update, written after that, and rewritten.
            let all = had.inputs + if had.inputs > 0 || !writes { had.outputs + n } else { 0 };
            let now = if writes && is_pending > 0 { is_pending + n } else if writes { n } else { with_new };
            (now, now.max(n).max(all.saturating_sub(had.rewritten)), "01648")
        } else if self.services.dam_flush {
            // Only the blocks read for update and not rewritten stand against it.
            let now = if writes && is_pending < most { 0 } else if writes { most + 1 } else { with_new };
            let greatest = if writes { is_pending + n } else if is_pending >= most { most + 1 } else { with_new };
            (now, greatest, "01613")
        } else {
            (had.blocks.union(&new).count() as u64, had.inputs + had.outputs + n, "01613")
        };
        if fewest > most {
            return status(over);
        }
        if greatest > most {
            return self.decide("UTP015", &format!("where the blocks of the transaction or the UAP are {fewest} by one reading of dam_update_block, whose value is {most}, and {greatest} by another (DEFI0104); the value is dam-update-block in [opentp1], and with a greater one no reading may be over it"));
        }
        Ok(())
    }

    fn dam_read(&self, args: &mut dyn Arguments, session: &Session, files: &mut Files) -> Ends<()> {
        let kinds = field(args, self.policy, 1, 4..7)?;
        let (for_update, locks) = match (kinds[0], kinds[1]) {
            (b'M', _) => (true, true),
            (b'R', b'E') => (false, true),
            (b'R', b'N' | b' ') => (false, false),
            _ => return status("01611"),
        };
        let b = self.dam_blocks(args, session, files)?;
        let file = &self.services.dam()[b.opened.file];
        if b.owner.is_none() && locks {
            return status("01600");
        }
        if b.given < b.length as i64 {
            return status("01604");
        }
        field(args, self.policy, 2, 0..b.length)?;
        let blocks = || b.blocks.iter().map(|&k| What::Block(b.opened.file, k));
        if let Some(owner) = b.owner.filter(|_| locks) {
            if !b.opened.whole {
                if !matches!(kinds[2], b'W' | b'N' | b' ') {
                    return self.decide("UTP013", "with a data name M which is not 'W', 'N' or a space, for which the page has no status code");
                }
                if files.kept(owner, &What::File(b.opened.file), for_update) || blocks().any(|w| files.kept(owner, &w, for_update)) {
                    if Self::dam_waits(kinds[2], &b.opened) {
                        return self.waits();
                    }
                    blocks().for_each(|w| files.release(owner, &w, true));
                    return status("01602");
                }
            }
            if for_update {
                if let Err(stop) = self.dam_limit(&b, owner, false, files) {
                    // The locks which READ for reference had are released too (PCBL0043).
                    blocks().for_each(|w| files.release(owner, &w, true));
                    return Err(stop);
                }
            }
        } else if !file.recoverable && b.blocks.len() as u64 > self.most_blocks() {
            return self.decide("UTP015", &format!("with {} blocks to read for reference in one call, where dam_update_block is {}: DEFI0104 counts the blocks of one call of any kind, PCBL0043 has 01648 only for reading for update; the value is dam-update-block in [opentp1]", b.blocks.len(), self.most_blocks()));
        } else if let Some(k) = b.blocks.iter().find(|&&k| files.changed_blocks.get(&(b.opened.file, k)).is_some_and(|(o, _)| Some(*o) != b.owner)) {
            return self.decide("UTP017", &format!("without a lock of the block {k}, which another branch of a transaction has changed and not committed: what is read depends on the state of that (PCBL0043)"));
        }
        if for_update {
            self.has_blocks(&b, files)?;
        }
        let mut data = read_blocks(&file.file, file.block_length, &b.blocks)?;
        for (part, &k) in data.chunks_mut(file.block_length).zip(&b.blocks) {
            if let Some((_, bytes)) = files.changed_blocks.get(&(b.opened.file, k)) {
                part.copy_from_slice(bytes);
            }
        }
        args.set_bytes(2, 0, &data)?;
        let Some(owner) = b.owner else { return Ok(()) };
        if file.recoverable {
            files.uses(session, false);
        }
        // The lock of READ for reference of a file which is not recoverable ends with the call (table 4-6 of PROG0147).
        if locks && !b.opened.whole && (for_update || file.recoverable) {
            blocks().for_each(|w| files.lock(owner, w, for_update));
        }
        for &k in &b.blocks {
            if for_update {
                files.done.entry((owner, b.opened.file, k)).or_default().pending = Some(false);
            } else if let Some(done) = files.done.get_mut(&(owner, b.opened.file, k)) {
                done.pending = done.pending.map(|_| true);
            }
        }
        if for_update {
            let counts = files.counts.entry(owner).or_default();
            counts.inputs += b.blocks.len() as u64;
            counts.blocks.extend(b.blocks.iter().map(|&k| (b.opened.file, k)));
        }
        Ok(())
    }


    fn dam_rewrite(&self, args: &mut dyn Arguments, session: &Session, files: &mut Files) -> Ends<()> {
        let kind = field(args, self.policy, 1, 4..5)?[0];
        if !matches!(kind, b'U' | b'C') {
            return status("01611");
        }
        let b = self.dam_blocks(args, session, files)?;
        let Some(owner) = b.owner else { return status("01600") };
        let file = &self.services.dam()[b.opened.file];
        let updates = kind == b'U';
        if b.given != b.length as i64 {
            if !updates {
                return self.decide("UTP013", "of a cancel ('C') with a data name E which is not the length of the blocks: the page does not tell whether it counts then");
            }
            return status(if b.given < b.length as i64 { "01604" } else { "01641" });
        }
        let mut seen = HashSet::new();
        for &k in &b.blocks {
            match files.done.get(&(owner, b.opened.file, k)).and_then(|d| d.pending) {
                Some(false) if seen.insert(k) => {}
                _ => return status("01605"),
            }
        }
        let data = if updates { field(args, self.policy, 2, 0..b.length)? } else { Vec::new() };
        if updates {
            self.dam_store(&b, owner, &data, files)?;
        }
        for &k in &b.blocks {
            let done = files.done.entry((owner, b.opened.file, k)).or_default();
            done.pending = None;
            done.updated |= updates;
            let keeps = done.updated;
            // The lock ends with a cancel, and for a file which is not recoverable also with an update (table 4-6 of PROG0147);
            // that of a block which the transaction updated before stays until its end.
            if !file.recoverable || !keeps {
                files.release(owner, &What::Block(b.opened.file, k), false);
            }
            if !keeps {
                files.counts.entry(owner).or_default().blocks.remove(&(b.opened.file, k));
            }
        }
        if updates {
            files.counts.entry(owner).or_default().rewritten += b.blocks.len() as u64;
        }
        if !file.recoverable {
            files.forget_blocks(owner);
        }
        Ok(())
    }

    fn dam_write(&self, args: &mut dyn Arguments, session: &Session, files: &mut Files) -> Ends<()> {
        let b = self.dam_blocks(args, session, files)?;
        let Some(owner) = b.owner else { return status("01600") };
        let file = &self.services.dam()[b.opened.file];
        let kind = field(args, self.policy, 1, 4..5)?[0];
        // With a lock of the whole file the value has no meaning (PCBL0048).
        if !b.opened.whole && !matches!(kind, b'W' | b'N' | b' ') {
            return status("01611");
        }
        if b.given != b.length as i64 {
            return status(if b.given < b.length as i64 { "01604" } else { "01641" });
        }
        let data = field(args, self.policy, 2, 0..b.length)?;
        if file.recoverable && b.blocks.iter().any(|&k| files.done.get(&(owner, b.opened.file, k)).is_some_and(|d| d.pending == Some(false))) {
            return status("01605");
        }
        if !b.opened.whole && (files.kept(owner, &What::File(b.opened.file), true) || b.blocks.iter().any(|&k| files.kept(owner, &What::Block(b.opened.file, k), true))) {
            return if Self::dam_waits(kind, &b.opened) { self.waits() } else { status("01602") };
        }
        self.dam_limit(&b, owner, true, files)?;
        self.dam_store(&b, owner, &data, files)?;
        for &k in &b.blocks {
            files.done.insert((owner, b.opened.file, k), Done { pending: None, updated: true });
            if !file.recoverable {
                files.release(owner, &What::Block(b.opened.file, k), false);
            } else if !b.opened.whole {
                files.lock(owner, What::Block(b.opened.file, k), true);
            }
        }
        let counts = files.counts.entry(owner).or_default();
        if file.recoverable || counts.inputs > 0 {
            counts.outputs += b.blocks.len() as u64;
        }
        if file.recoverable {
            counts.blocks.extend(b.blocks.iter().map(|&k| (b.opened.file, k)));
            files.uses(session, false);
        } else {
            files.forget_blocks(owner);
        }
        Ok(())
    }

    /// Writes blocks: at once, or where the file is recoverable with the commit.
    fn dam_store(&self, b: &Blocks, owner: Owner, data: &[u8], files: &mut Files) -> Ends<()> {
        let file = &self.services.dam()[b.opened.file];
        if file.recoverable {
            self.can_be_committed()?;
        }
        self.has_blocks(b, files)?;
        let parts = data.chunks(file.block_length).zip(&b.blocks);
        if file.recoverable {
            for (part, &k) in parts {
                files.changed_blocks.insert((b.opened.file, k), (owner, part.to_vec()));
            }
        } else {
            write_parts(&file.file, parts.map(|(part, &k)| (u64::from(k) * file.block_length as u64, part)))?;
        }
        Ok(())
    }

    /// CBLDCDAM('STAT') (PCBL0046): the block length F at byte 28 of id1, the number of blocks G at 32, and H, I and J from 40 on;
    /// the physical file name K in id3.
    fn dam_status(&self, args: &mut dyn Arguments, session: &Session, files: &Files) -> Ends<()> {
        let i = self.dam_file(args)?;
        let file = &self.services.dam()[i];
        if long_at(args, self.policy, 0, 24)? != 0 {
            return status("01611");
        }
        let is_possible = if file.recoverable { self.attribute()? } else { files.started.contains(&session.process) };
        if !is_possible {
            return status("01600");
        }
        let (codes, k) = (field(args, self.policy, 0, 40..43)?, field(args, self.policy, 2, 0..64)?);
        if codes.iter().chain(&k).any(|&c| c != b' ') {
            // "OpenTP1から値が返されるデータ名に設定した値が間違っているか，空白が設定されていません"; F and G are numbers.
            return status("01612");
        }
        let Some(name) = &file.physical_name else {
            return refused(format!("{} needs the physical file name of the logical file {}, which the description of the input does not tell: physical-name; nothing of the call was executed", self.what, file.name));
        };
        // It takes no lock, as it uses no data: before the first use of the file another run can have changed its length.
        let count = if files.from_runs.contains_key(&(false, i)) { files.blocks[i] } else { blocks_of(file, END)? };
        set_long_at(args, 0, 28, file.block_length as i32)?;
        set_long_at(args, 0, 32, count as i32)?;
        let attribute = match file {
            DamFile { deferred: true, .. } => b'D',
            DamFile { cacheless: true, .. } => b'C',
            DamFile { recoverable: false, .. } => b'N',
            _ => b'Q',
        };
        args.set_bytes(0, 40, &[b'N', attribute, b'N'])?;
        args.set_bytes(2, 0, name.as_bytes())?;
        Ok(())
    }
}

/// Without the spaces after it.
fn trimmed(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1)]
}

// -- TAM ----------------------------------------------------------------------

/// What a request code of CBLDCTAM asks for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asks {
    /// FxxR, VxxR (`false`), FxxU, VxxU (`true`) with the search.
    Read(Search, bool),
    /// ERS, ZRS, and ERSR, ZRSR (`true`).
    Erase(bool),
    /// MFY, WFY; MFYS, WFYS; STR, YTR: whether a record can be there, and whether it can be added.
    Store { there: bool, adds: bool },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Search {
    Equal,
    /// The nearest key which is greater, or less (`false`), and whether the same key does too.
    Nearest(bool, bool),
    First,
    Next,
}

impl Asks {
    fn of(code: &str) -> Asks {
        match code {
            "ERS" | "ZRS" => Asks::Erase(false),
            "ERSR" | "ZRSR" => Asks::Erase(true),
            "MFY" | "WFY" => Asks::Store { there: true, adds: false },
            "MFYS" | "WFYS" => Asks::Store { there: true, adds: true },
            "STR" | "YTR" => Asks::Store { there: false, adds: true },
            // PCBL0134: 'キー値＜＝' is a record whose key is the given one or greater.
            _ => {
                let search = match &code[1..3] {
                    "CH" => Search::Equal,
                    "GE" => Search::Nearest(true, true),
                    "GT" => Search::Nearest(true, false),
                    "LE" => Search::Nearest(false, true),
                    "LT" => Search::Nearest(false, false),
                    "TP" => Search::First,
                    _ => Search::Next,
                };
                Asks::Read(search, code.ends_with('U'))
            }
        }
    }

    fn updates(self) -> bool {
        !matches!(self, Asks::Read(_, false))
    }

    /// It can change which records there are.
    fn adds_or_erases(self) -> bool {
        matches!(self, Asks::Erase(_) | Asks::Store { adds: true, .. })
    }
}

/// Whether a key has a byte whose place in the order depends on whether bytes are signed.
fn is_high(key: &[u8]) -> bool {
    key.iter().any(|&b| b >= 0x80)
}

/// A key as an order of signed bytes sees it.
fn signed(key: &[u8]) -> Vec<u8> {
    key.iter().map(|b| b ^ 0x80).collect()
}

impl Files {
    /// The record which the transaction finds under a key: what it changed itself, else what is committed.
    fn record(&self, table: usize, transaction: u64, key: &[u8]) -> Option<&Vec<u8>> {
        match self.changed_records.get(&(table, key.to_vec())) {
            Some((t, record)) if *t == transaction => record.as_ref(),
            _ => self.tables[table].by_key.get(key).map(|&at| &self.tables[table].stored[at]),
        }
    }

    /// The first or the last key which the transaction finds between two bounds, in the order of their bytes.
    fn end_key(&self, table: usize, transaction: u64, from: Bound<&[u8]>, to: Bound<&[u8]>, last: bool) -> Option<Vec<u8>> {
        let bound = |b: Bound<&[u8]>, none: Bound<(usize, Vec<u8>)>| match b {
            Bound::Included(k) => Bound::Included((table, k.to_vec())),
            Bound::Excluded(k) => Bound::Excluded((table, k.to_vec())),
            Bound::Unbounded => none,
        };
        let range = (bound(from, Bound::Included((table, Vec::<u8>::new()))), bound(to, Bound::Excluded((table + 1, Vec::<u8>::new()))));
        let is_mine = |k: &Vec<u8>| self.changed_records.get(&(table, k.clone())).is_some_and(|(t, _)| *t == transaction);
        let mut committed = self.tables[table].by_key.range::<[u8], _>((from, to)).map(|(k, _)| k).filter(|k| !is_mine(k));
        let mut changed = self.changed_records.range(range).filter(|(_, (t, r))| *t == transaction && r.is_some()).map(|((_, k), _)| k);
        match last {
            true => committed.next_back().max(changed.next_back()).cloned(),
            false => [committed.next(), changed.next()].into_iter().flatten().min().cloned(),
        }
    }

    /// Every key which the transaction finds.
    fn all_keys(&self, table: usize, transaction: u64) -> Vec<&[u8]> {
        let committed = self.tables[table].by_key.keys().map(Vec::as_slice).filter(|k| self.record(table, transaction, k).is_some());
        let added = self.changed_records.range((table, Vec::<u8>::new())..(table + 1, Vec::<u8>::new())).filter(|((_, k), (t, r))| *t == transaction && r.is_some() && !self.tables[table].by_key.contains_key(k));
        committed.chain(added.map(|((_, k), _)| k.as_slice())).collect()
    }
}

impl Call<'_> {
    /// CBLDCTAM: id1 has the status code at byte 4, the table name C at 12, the length D, PIC S9(4) COMP, at 112 and J, PIC S9(9)
    /// COMP, at 116; id2 the request code, F at 4 and I at 7; id3 the key; id4 the record.
    fn tam(&self, code: &str, args: &mut dyn Arguments, session: &Session, files: &mut Files) -> Ends<()> {
        let asks = Asks::of(code);
        let is_long = code.starts_with(['V', 'W', 'Y', 'Z']);
        let items = field(args, self.policy, 1, 0..8)?;
        let c = field(args, self.policy, 0, 12..44)?;
        let name = trimmed(&c);
        if !is_name(name, 32) {
            return status("01701");
        }
        let Some(table) = self.services.tam().iter().position(|t| t.name.as_bytes() == name) else { return status("01710") };
        let t = &self.services.tam()[table];
        // Data name F is for reading for reference only, data name I with tam_cbl_level = 2 only.
        if let Asks::Read(_, updates) = asks {
            match items[4] {
                b' ' => {}
                b'D' | b'N' if !updates => {}
                _ if !updates => return status("01708"),
                _ => return self.decide("UTP013", "with a data name F which is not a space: it is for reading for reference, and whether another value is wrong here the page does not tell"),
            }
        }
        let waits = match (self.services.tam_cbl_level, items[7]) {
            (0, _) | (2, b'W') => true,
            (1, _) | (2, b'N') => false,
            _ => return status("01708"),
        };
        // 01721: no transaction attribute, or "TAMテーブルへアクセスする順序が間違っています", as every access is in a transaction (PROG0151).
        if !self.attribute()? || !session.in_transaction {
            return status("01721");
        }
        self.not_rolled_back(session)?;
        if session.without_answer {
            return self.decide("UTP021", "in a transaction with RPC without an answer, whose access to a TAM table is not guaranteed (4.2.2 (2) of 3000-3-D51-A0, PROG0151)");
        }
        if let Asks::Read(search, _) = asks {
            // Table 2-3 of PCBL0134.
            if t.is_tree == matches!(search, Search::First | Search::Next) && search != Search::Equal {
                return status("01729");
            }
        }
        match t.access {
            Access::Read if asks.updates() => return status("01730"),
            Access::Rewrite if asks == (Asks::Store { there: true, adds: true }) => {
                return self.decide("UTP019", "of a table whose records are updated, but not added or deleted (access = \"rewrite\"): whether 'update or add' can update there the pages do not tell");
            }
            Access::Rewrite if asks.adds_or_erases() => return status("01730"),
            _ => {}
        }
        let length = t.length();
        if is_long && length <= 32767 {
            return self.decide("UTP019", "of a table whose records have 32767 bytes or less, for which the page has the other request codes, without a status code for this one");
        }
        let has_area = asks != Asks::Erase(false);
        if has_area {
            let given = if is_long { long_at(args, self.policy, 0, 116)? } else { self.short(args, 112)?.into() };
            if i64::from(given) < length as i64 {
                return status(if matches!(asks, Asks::Store { .. }) { "01707" } else { "01705" });
            }
        } else if !is_long && length > 32767 {
            return self.decide("UTP019", "of a table whose records have more than 32767 bytes, for which the page has the other request codes, without a status code for this one");
        }
        let key = field(args, self.policy, 2, 0..t.key_length)?;
        let area = if has_area { field(args, self.policy, 3, 0..length)? } else { Vec::new() };
        if matches!(asks, Asks::Store { .. }) && !t.without_key && t.key(&area) != key {
            return status("01706");
        }
        self.has_file(true, table, asks.updates(), files)?;
        let transaction = session.transaction;
        let owner = Owner::Transaction(transaction);
        let locks_table = t.locks_table();
        let all = What::Table(table);
        // Adding and deleting lock the whole table, unless it has locks of records only (tables 4-9 and 4-10).
        let whole = asks.adds_or_erases() && locks_table;
        let locks = !matches!(asks, Asks::Read(_, false)) || items[4] != b'N';
        if locks && locks_table && files.kept(owner, &all, whole) {
            return if waits { self.waits() } else { status("01736") };
        }
        // What a statement which fails after this had locked for reference is locked for updates (PCBL0134, PCBL0137, PCBL0133).
        let failed = |files: &mut Files, key: Option<&[u8]>, code: &'static str| {
            let what = if whole { Some(all.clone()) } else { key.map(|k| What::Record(table, k.to_vec())) };
            if let Some(w) = what.filter(|w| asks.updates() && files.locks.get(w).is_some_and(|l| l.iter().any(|(o, _)| *o == owner))) {
                files.lock(owner, w, true);
            }
            status(code)
        };
        let key = match asks {
            Asks::Read(search, _) => match self.search(search, table, &key, locks, transaction, files)? {
                Some(found) => found,
                None => return failed(files, None, "01731"),
            },
            _ => key,
        };
        let record = What::Record(table, key.clone());
        if locks && !whole && files.kept(owner, &record, asks.updates()) {
            return if waits { self.waits() } else { status("01736") };
        }
        let had = files.record(table, transaction, &key).cloned();
        let store = match (asks, &had) {
            (Asks::Store { there: false, .. }, Some(_)) => return failed(files, Some(&key), "01735"),
            (Asks::Store { adds: true, .. }, None) => {
                self.has_room(table, &key, transaction, files)?;
                Some(Some(t.stored(&key, &area)))
            }
            (Asks::Store { .. }, Some(_)) => Some(Some(t.stored(&key, &area))),
            (_, None) => return failed(files, Some(&key), "01731"),
            (Asks::Erase(_), Some(_)) => Some(None),
            (Asks::Read(..), Some(_)) => None,
        };
        if store.is_some() {
            self.can_be_committed()?;
        }
        if let (Asks::Read(..) | Asks::Erase(true), Some(r)) = (asks, &had) {
            args.set_bytes(3, 0, t.given(r))?;
        }
        // With 'D' the locks end with the statement.
        if locks && !(matches!(asks, Asks::Read(_, false)) && items[4] == b'D') {
            if locks_table {
                files.lock(owner, all, whole);
            }
            if !whole {
                files.lock(owner, record, asks.updates());
            }
        }
        if let Some(value) = store {
            files.changed_high |= is_high(&key);
            files.changed_records.insert((table, key), (transaction, value));
        }
        files.tam_transactions.insert(transaction);
        files.uses(session, true);
        Ok(())
    }

    /// The PIC S9(4) COMP at `offset` of id1.
    fn short(&self, args: &dyn Arguments, offset: usize) -> Ends<i16> {
        let b = field(args, self.policy, 0, offset..offset + 2)?;
        let b = [b[0], b[1]];
        Ok(if args.is_little(0, offset, 2)? { i16::from_le_bytes(b) } else { i16::from_be_bytes(b) })
    }

    /// The key of the record which a search finds. A search for the same key gives that key, also if no record has it.
    fn search(&self, search: Search, table: usize, key: &[u8], locks: bool, transaction: u64, files: &Files) -> Ends<Option<Vec<u8>>> {
        if search == Search::Equal {
            return Ok(Some(key.to_vec()));
        }
        // Only a table with locks of records can have records which another transaction added or deleted.
        let others = self.services.tam()[table].access == Access::RecordLocks && files.changed_records.range((table, Vec::<u8>::new())..(table + 1, Vec::<u8>::new())).any(|((_, k), (t, r))| *t != transaction && (r.is_none() || !files.tables[table].by_key.contains_key(k)));
        if locks && others {
            return self.decide("UTP017", "with a search over a table in which another transaction has added or deleted records and not committed: which record it finds the pages do not tell");
        }
        let first = |from: Bound<&[u8]>| files.end_key(table, transaction, from, Bound::Unbounded, false);
        let last = |to: Bound<&[u8]>| files.end_key(table, transaction, Bound::Unbounded, to, true);
        match search {
            Search::Nearest(greater, same) => {
                let bound = if same { Bound::Included(key) } else { Bound::Excluded(key) };
                let found = if greater { first(bound) } else { last(bound) };
                // Keys with bytes from X"80" on have another order where bytes are signed.
                if found.as_deref() == Some(key) || !is_high(key) && !files.has_high(table) {
                    return Ok(found);
                }
                let this = signed(key);
                let all = files.all_keys(table, transaction).into_iter().map(signed);
                let other = match greater {
                    true => all.filter(|k| *k > this).min(),
                    false => all.filter(|k| *k < this).max(),
                };
                if other.map(|k| signed(&k)) != found {
                    return self.decide("UTP023", "with keys which have bytes from X\"80\" on, whose order the pages do not tell: signed and unsigned bytes find different records");
                }
                Ok(found)
            }
            _ => {
                let next = search == Search::Next;
                let (smallest, greatest) = (first(Bound::Unbounded), last(Bound::Unbounded));
                // With one record there is no question of the order.
                if smallest.is_none() || smallest == greatest && (!next || smallest.as_deref() == Some(key)) {
                    return Ok(smallest.filter(|_| !next));
                }
                let place = format!("{} of a hash table with more than one record, or after a key which none has: the order of the records is that of the hash (PCBL0134)", self.what);
                match registry().decide("UTP018", self.policy).noted() {
                    Err(r) => refused(r.with(&place)),
                    // "key-order"
                    Ok(_) if next => Ok(first(Bound::Excluded(key))),
                    Ok(_) => Ok(smallest),
                }
            }
        }
    }

    /// 01763, "TAMテーブルに空きレコードがありません", for a record which is added.
    fn has_room(&self, table: usize, key: &[u8], transaction: u64, files: &Files) -> Ends<()> {
        let t = &self.services.tam()[table];
        let committed = &files.tables[table].by_key;
        let changed = || files.changed_records.range((table, Vec::<u8>::new())..(table + 1, Vec::<u8>::new()));
        if committed.len() + files.changed_records.len() < t.most {
            return Ok(());
        }
        let used = committed.len() + changed().filter(|((_, k), _)| !committed.contains_key(k)).count();
        if used < t.most {
            return Ok(());
        }
        let deleted = changed().filter(|(_, (_, r))| r.is_none()).count();
        // A record deleted in the transaction has its place until the commit, but for one with the same key: 4.2.7 (3)(b) of
        // 3000-3-D51-A0 (PROG0156), of tables with locks of records only.
        let again = files.changed_records.get(&(table, key.to_vec())).is_some_and(|(t, r)| *t == transaction && r.is_none());
        match t.access {
            _ if deleted == 0 => status("01763"),
            Access::RecordLocks if again => Ok(()),
            Access::RecordLocks => status("01763"),
            _ => self.decide("UTP020", "of a full table, in which the transaction deleted records: whether their place is free before the commit is told only of tables without locks of the whole table (PROG0156)"),
        }
    }
}

impl Files {
    /// Whether a key of the table can have a byte from X"80" on.
    fn has_high(&self, table: usize) -> bool {
        self.tables[table].high || self.changed_high
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A commit changes all files or none: a file which cannot take the place of the old one after others were changed, whose blocks,
    /// added records and renamed files then get back what they had. No file beside them stays.
    #[test]
    fn a_commit_which_fails_is_taken_back() {
        let folder = std::env::temp_dir().join(format!("cobaltite-opentp1-commit-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let at = |name: &str| folder.join(name);
        let write = |name: &str, text: &str| std::fs::write(at(name), text).unwrap();
        let read = |name: &str| std::fs::read_to_string(at(name)).unwrap();
        let prepare = || {
            write("blocks", "aabbcc");
            write("renamed", "old");
            write("last", "last");
            let parts = Change::parts(&at("blocks"), vec![(2, b"XX".to_vec()), (6, b"YY".to_vec())]).unwrap();
            vec![parts, Change::whole(&at("renamed"), b"renewed").unwrap(), Change::whole(&at("last"), b"").unwrap()]
        };
        let all = || [read("blocks"), read("renamed"), read("last")];
        let count = || std::fs::read_dir(&folder).unwrap().count();
        let changes = prepare();
        assert_eq!(all(), ["aabbcc", "old", "last"]);
        std::fs::remove_file(beside(&std::fs::canonicalize(at("last")).unwrap(), "new")).unwrap();
        let text = apply_all(changes).unwrap_err();
        assert!(text.starts_with("cannot write ") && text.ends_with(NOTHING_WRITTEN), "{text}");
        assert_eq!((all(), count()), (["aabbcc", "old", "last"].map(String::from), 3));
        apply_all(prepare()).unwrap();
        assert_eq!((all(), count()), (["aaXXccYY", "renewed", ""].map(String::from), 3));
        // The copy is no other name of the file: after a kill at this point an update in place leaves it as it is.
        let prepared = prepare();
        write("renamed", "NEW");
        assert_eq!(std::fs::read_to_string(beside(&std::fs::canonicalize(at("renamed")).unwrap(), "old")).unwrap(), "old");
        write("renamed", "old");
        // Prepared and not applied.
        drop(prepared);
        assert_eq!((all(), count()), (["aabbcc", "old", "last"].map(String::from), 3));
        // The old table cannot be put back, here as a folder has its name meanwhile: it stays beside it, and the message names it. Nor does a
        // second failure overwrite it.
        for name in ["old", "old2"] {
            let mut changes = prepare();
            changes[..2].iter_mut().for_each(|c| c.apply().unwrap());
            std::fs::remove_file(at("renamed")).unwrap();
            std::fs::create_dir_all(at("renamed").join("in")).unwrap();
            let text = take_back(&mut changes, "it failed".into());
            drop(changes);
            let old = beside(&std::fs::canonicalize(&folder).unwrap().join("renamed"), name);
            assert!(text.starts_with("it failed; what the transaction changed in ") && text.ends_with(&format!("; what it had before the transaction is in {}", old.display())), "{text}");
            assert_eq!((read("blocks"), std::fs::read_to_string(old).unwrap(), read("last")), ("aabbcc".into(), "old".into(), "last".into()));
            std::fs::remove_dir_all(at("renamed")).unwrap();
        }
        assert_eq!(count(), 4);
        // Blocks which cannot be put back, here as the file is open for reading only, have no copy.
        let file = std::fs::File::open(at("blocks")).unwrap();
        let mut changes = [Change::Parts { path: at("blocks"), file, size: 6, parts: vec![(0, b"XX".to_vec(), b"aa".to_vec())] }];
        let text = take_back(&mut changes, "it failed".into());
        assert!(text.contains("blocks could not be taken back: ") && text.ends_with("; there is no copy of what it had before the transaction"), "{text}");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// The files beside a table which only its owner can read are never open to others: the new one has the mode before it has a record, also where one
    /// was left there, and the copy of the old one too.
    #[cfg(unix)]
    #[test]
    fn files_beside_a_table_have_its_mode() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("cobaltite-opentp1-mode-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let folder = std::fs::canonicalize(folder).unwrap();
        let table = folder.join("table");
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        for wanted in [0o600, 0o640, 0o666] {
            std::fs::write(&table, "old").unwrap();
            std::fs::set_permissions(&table, std::fs::Permissions::from_mode(wanted)).unwrap();
            // A left one which all can read, and which somebody has open.
            let (new, old) = (beside(&table, "new"), beside(&table, "old"));
            write_as(&table, &new, b"").unwrap();
            std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o644)).unwrap();
            let mut left = std::fs::File::open(&new).unwrap();
            write_as(&table, &new, b"secret").unwrap();
            let mut seen = Vec::new();
            left.read_to_end(&mut seen).unwrap();
            assert_eq!((seen, mode(&new)), (Vec::new(), wanted), "{wanted:o}");
            // The copy of the old one goes through the same name.
            std::fs::write(&new, "").unwrap();
            std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o644)).unwrap();
            let mut left = std::fs::File::open(&new).unwrap();
            let copy = copy_beside(&table).unwrap();
            let mut seen = Vec::new();
            left.read_to_end(&mut seen).unwrap();
            assert_eq!((seen, mode(&copy), std::fs::read(&copy).unwrap()), (Vec::new(), wanted, b"old".to_vec()), "{wanted:o}");
            std::fs::remove_file(&copy).unwrap();
            let mut change = Change::whole(&table, b"renewed").unwrap();
            assert_eq!((mode(&new), mode(&old)), (wanted, wanted), "{wanted:o}");
            change.apply().unwrap();
            drop(change);
            assert_eq!((mode(&table), std::fs::read_to_string(&table).unwrap().as_str()), (wanted, "renewed"), "{wanted:o}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

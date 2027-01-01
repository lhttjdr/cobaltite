//! OPEN, CLOSE, READ, WRITE and REWRITE. What only files with keys have is in
//! `keyed.rs`.

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::undefined;
use cobaltite_ir::{Advance, Area, Closing, Expression, File, FileId, Operand, Operation, Place, Reading};
use cobaltite_rules::unspecified::{registry, Decision};
use cobaltite_rules::PerformsLeft;
use cobaltite_runtime::files::{OpenMode, Organization, PlainRecord};
use cobaltite_runtime::one_path::{Locking, Shares};
use cobaltite_runtime::record_locks::{Locks, ReadLock, ReadLocking};
use cobaltite_runtime::{Kind, UnusedHalf};
use cobaltite_semantics::{Category, Definition, ItemId};

use crate::data::{is_inside, is_national, is_text, size_of};
use crate::areas::assigned;
use crate::looks::Form;
use crate::names::class_name;
use crate::numbers::{Num, Type, PRIMARY};
use crate::places::number_of;
use crate::statements::Reach;
use crate::stored::Format;
use crate::syntax::{body, unsupported, Result};
use crate::texts::{no_valid_number, quoted, Text};
use crate::{comments, Translator};

/// The field with what the policy of the program decides at the points of its files.
const POINTS: &str = "POINTS_OF_FILES";
/// Every point which an object of CobolFile or KeyedFile asks for, in the order of the codes.
const POINTS_OF_OBJECTS: [&str; 28] = [
    "UFI009", "UFI019", "UFI020", "UFI021", "UFI022", "UFI024", "UFI025", "UFI028", "UFI030", "UFI033", "UFI034", "UFI035", "UFI036", "UFI037", "UFI038",
    "UFI045", "UFI046", "UFI047", "UFI049", "UFI055", "UFI056", "UFI061", "UFI064", "UFI066", "UFI067", "UFI069", "URR054", "URR055",
];
/// INTO of READ and RETURN, by the operations behind the one which reads.
struct ForInto<'a> {
    s: Rc<Tree>,
    /// The text which ends the run where the record is shorter than the value which is sent.
    too_short: Option<&'a str>,
    /// The move of the bytes which were read, where the record is shorter than the value.
    short: Option<&'a Operation>,
    /// The others: one MOVE, with what it needs.
    moves: Vec<&'a Operation>,
}

/// [MF] The fields with what is decided at UFI039, UFI040 and UFI041, of HOSTFD (HRCDRHCDIR8S, HRLHLHPDFB02).
pub(crate) const HOSTFD_NOT_OPEN: &str = "POINT_OF_HOSTFD_NOT_OPEN";
pub(crate) const HOSTFD_AFTER_OPEN: &str = "POINT_OF_HOSTFD_AFTER_OPEN";
pub(crate) const HOSTFD_REST: &str = "POINT_OF_HOSTFD_REST";

/// [MF, IBM] The field with what is decided at URR061, of operands which share storage.
pub(crate) const SHARED: &str = "POINT_OF_SHARED_STORAGE";

/// [MF] The same at URR068, of STRING of a part of an item into the item.
pub(crate) const MOVED_DELIMITER: &str = "POINT_OF_MOVED_DELIMITER";

const WITH_ADVANCING: &str = "whether it is written with ADVANCING";

/// [MF] What is decided at UFI052 for `file` of `program`, which only another program writes with ADVANCING. `None`: it is no point.
fn plain_write_decided(program: &cobaltite_ir::Program, file: &File) -> Option<Decision<'static>> {
    use cobaltite_ir::externals::{plain_write, PlainWrite, PLAIN_WRITE};
    (plain_write(program, file) == PlainWrite::Point).then(|| registry().decide(PLAIN_WRITE, &program.unspecified))
}

/// How an EXTERNAL file is written which this program has only WRITEs without ADVANCING for, and another one some with it.
enum Elsewhere {
    /// [MF] The record area alone where a file on disk is open; UFI052 is asked elsewhere.
    WholeArea,
    /// [MF] As with AFTER ADVANCING 1 LINE: UFI052 is accepted, with this text.
    NextLine(String),
}

/// Whether `program` does nothing with its record sequential `file` of fixed length but to write it: what else it does is
/// refused by the interpreter where it is reached, as the file is written with ADVANCING. Not where `is_global`,
/// as a program in it can use it too.
fn only_writes(program: &cobaltite_ir::Program, file: &File, is_global: bool) -> bool {
    let is_it = |f: FileId| std::ptr::eq(&program.files[f], file);
    let writes = |o: &Operation| match o {
        Operation::Open { file, mode, .. } => !is_it(*file) || matches!(mode, OpenMode::Output | OpenMode::Extend),
        Operation::SortUsing { from, .. } => !is_it(*from),
        Operation::SortGiving { to, .. } => !is_it(*to),
        _ => true,
    };
    file.organization == Organization::Fixed && !is_global && program.blocks.iter().flat_map(|b| &b.operations).all(|(o, _)| writes(o))
}

impl<'a> Translator<'a> {
    /// `.sharesFile(...)` for a file of Micro Focus, by `File::shares_file`.
    fn shares_file(&self, file: &File) -> String {
        if !matches!(file.mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. }) {
            return String::new();
        }
        format!(".sharesFile({})", self.shares(file.shares_file))
    }

    /// [MF] `.writesThrough()` for a file with WRITETHROUGH.
    fn writes_through(file: &File) -> &'static str {
        if file.writes_through { ".writesThrough()" } else { "" }
    }

    /// [MF] Whether the file can be open together with another one so that they lock records: only if a clause, a directive or an OPEN tells that it
    /// is shared. Of an EXTERNAL one another program can tell it.
    fn can_lock(&self, id: FileId) -> bool {
        let (owner, home) = self.home_of(self.id, id);
        let file = &self.world.all[owner].1.files[home];
        let is_opened_so = || {
            (0..self.world.all.len()).filter(|&i| self.world.is_in(i, owner)).any(|i| {
                let mut all = self.world.all[i].1.blocks.iter().flat_map(|b| &b.operations);
                all.any(|(o, _)| matches!(*o, Operation::Open { file, locking: Some(_), .. } if self.home_of(i, file) == (owner, home)))
            })
        };
        file.record_locks.is_some() && (file.shares_file.is_some() || cobaltite_ir::externals::external_name(file).is_some() || is_opened_so())
    }

    /// `.locksRecords(...)` for such a file, by `File::record_locks`.
    fn locks_records(&self, id: FileId) -> String {
        let Some(l) = self.ir.files[id].record_locks.filter(|_| self.can_lock(id)) else { return String::new() };
        let by = match l.by {
            Locks::Manual => "MANUAL",
            Locks::Automatic => "AUTOMATIC",
            Locks::Unknown => "UNKNOWN",
        };
        format!(".locksRecords(CobolFile.Locks.{by}, {}, {}, {})", l.is_multiple, l.on_write, l.detects)
    }

    /// How a file is shared.
    fn shares(&self, how: Option<Shares>) -> String {
        let how = match how {
            None => "NONE",
            Some(Shares::Directive) => "DIRECTIVE",
            Some(Shares::Records) => "RECORDS",
            Some(Shares::LockMode) => "LOCK_MODE",
            Some(Shares::NoOther) => "NO_OTHER",
            Some(Shares::ReadOnly) => "READ_ONLY",
            Some(Shares::AllOther) => "ALL_OTHER",
        };
        format!("CobolFile.Shares.{how}")
    }

    /// Whether a shorter record leaves something in the rest of the area, so
    /// that it matters what was there before.
    fn keeps_rest(&self, f: &File) -> bool {
        // Lines always have spaces after them.
        let is_text = matches!(f.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing);
        let rules = &self.ir.rules;
        (if f.is_for_sort { rules.sorts_whole_area } else { rules.keeps_rest_of_area() }) && f.smallest < f.record.size && !is_text
    }

    /// Whether a READ can leave what was in the record area before behind what it read, so that Java has to be told what that was: with
    /// records of several lengths, and where the last record of a file with records of one length is cut off
    /// (design/probes/short-last-record; X3.23-1985 VII-3).
    pub(crate) fn can_leave_rest(&self, file: FileId) -> bool {
        let f = &self.ir.files[file];
        let is_fixed = f.organization == Organization::Fixed && f.keyed.is_none() && !f.is_for_sort && self.printed_elsewhere(file).is_none();
        self.keeps_rest(f) && !self.has_whole_area(f) || is_fixed && self.ir.rules.keeps_rest_of_area()
    }

    /// Whether all of the area goes to the file, whatever the length of the
    /// record is, and comes back from it.
    pub fn has_whole_area(&self, f: &File) -> bool {
        self.keeps_rest(f) && (f.is_for_sort || f.keyed.as_ref().is_some_and(|k| k.keys.is_empty()))
    }

    /// Whether the record area of a file is longer than one of its records in a way which
    /// only an area keeps: RECORD CONTAINS says more characters than its longest record has,
    /// or all records have the length of the clause and one is shorter. The interpreter's
    /// storage for the records is as long as the clause (`Lowerer::longest_by_clause`), and
    /// READ fills all of it.
    pub(crate) fn has_longer_area(&self, file: FileId) -> bool {
        let (f, described) = (&self.ir.files[file], &self.program.files[file]);
        let lengths = described.records.iter().filter_map(|&r| self.program.items[r].layout).map(|l| l.total() as usize);
        !f.has_reports && lengths.clone().any(|n| n < f.record.size) && (lengths.max() < Some(f.record.size) || f.smallest == f.record.size)
    }

    /// Whether WRITE and REWRITE of this record give all of the record area to the file: a
    /// record which is shorter than all records of a file have, or which OCCURS DEPENDING ON can make
    /// so, in a file which is not one of lines (HRLHLHPDFC0E). The rest is what the area has after it
    /// (`connection::record_bytes` with no length).
    fn writes_whole_area(&self, f: &File, record: &Place) -> bool {
        let is_text = matches!(f.organization, Organization::Lines | Organization::Print);
        let can_be_shorter = record.size < f.smallest || record.cut.is_some();
        f.length.is_none() && can_be_shorter && f.smallest == f.record.size && !is_text
    }

    /// Whether OCCURS DEPENDING ON can make this record shorter than the shortest one of the file, which is then not written
    /// (`connection::record_bytes` with no length).
    fn can_be_too_short(&self, f: &File, record: &Place, cut: &cobaltite_ir::Cut) -> bool {
        let is_text = matches!(f.organization, Organization::Lines | Organization::Print);
        !is_text && f.smallest < f.record.size && record.size - (cut.max as usize * cut.stride).min(record.size) < f.smallest
    }

    /// What a WRITE without ADVANCING does to the file, if a WRITE of the run has it, see [`cobaltite_ir::externals::agreed`].
    fn plain_record(&self, id: FileId) -> PlainRecord {
        let (owner, home) = self.home_of(self.id, id);
        let program = self.world.all[owner].1;
        cobaltite_ir::externals::agreed(self.world.all.iter().map(|&(_, l)| l), program, &program.files[home])
    }

    /// The area of the records of a file, and only as much of it as the file has: files
    /// with the same record area can have records of other lengths.
    pub(crate) fn record_area(&self, file: FileId) -> Option<(String, usize)> {
        let area = self.fields.file_records[file].and_then(|r| self.fields.areas.with(r))?;
        let size = self.ir.files[file].record.size;
        Some(match area.size > size {
            true => (format!("{}.part(1, {size})", area.name), size),
            false => (area.name.clone(), area.size),
        })
    }

    /// All of the record area, whichever record is named.
    pub(crate) fn area_text(&mut self, file: FileId) -> Result<Text> {
        let r = self.fields.file_records[file].expect("has one which is used");
        match self.record_area(file) {
            Some((area, size)) => Ok(Text::known(format!("{area}.text()"), size)),
            None => self.bytes_of(&self.place_of_item(r)),
        }
    }

    /// Records which only WRITE ... FROM and READ ... INTO use: what is in
    /// them goes right to the file, or comes from it.
    pub fn find_passing_records(&mut self) {
        let p = self.program;
        let mut direct: Vec<Rc<Tree>> = Vec::new();
        // Not one which can get undefined bytes, which only its area keeps (`cobaltite_ir::undefined::watched`).
        let mut watched: HashSet<ItemId> = HashSet::new();
        for s in p.named(&["writeStatement", "rewriteStatement", "releaseStatement"]) {
            let operations = self.operations(&s);
            let has_from = operations.iter().any(|o| matches!(o, Operation::Move { .. }));
            direct.extend(s.child_named("recordName").filter(|_| has_from));
            for o in operations {
                if let Operation::Move { to, .. } = o {
                    watched.extend(to.iter().filter(|t| cobaltite_ir::undefined::is_watched(self.ir, t)).filter_map(|t| t.item));
                }
            }
        }
        // The keys of SORT need no field either.
        for s in p.named(&["sortStatement", "mergeStatement"]) {
            direct.extend(s.children_named("key"));
        }
        let mut others: HashSet<ItemId> = HashSet::new();
        let elsewhere = p.references.iter().filter(|(name, _)| !direct.iter().any(|d| is_inside(name, d)));
        for d in elsewhere.map(|(_, d)| d).chain(&p.used_inside) {
            let item = match *d {
                Definition::Item(i) => i,
                Definition::Condition(c) => p.conditions[c].item,
                _ => continue,
            };
            others.insert(self.fields.chain(p, item)[0]);
        }
        // Those with a length of their own are written as they are in storage,
        // and so are those with an OCCURS DEPENDING ON.
        // Nor are those of files which can leave bytes undefined, whose records are areas, or
        // whose area is longer than a record (`has_longer_area`), nor those of HOSTFD.
        let files = p.files.iter().zip(&self.ir.files).enumerate();
        let files = files.filter(|(i, (_, l))| l.length.is_none() && !self.keeps_rest(l) && !self.tracks_file(*i) && !l.area_while_open && !self.has_longer_area(*i));
        // Nor where something else has the same storage: SAME RECORD AREA, an EXTERNAL file, or a record of the file which is used by itself.
        let files = files.map(|(_, f)| f).filter(|(f, l)| !l.shares_record && l.external.is_none() && !f.records.iter().any(|r| others.contains(r)));
        for r in files.flat_map(|(f, _)| f.records.clone()).collect::<Vec<_>>() {
            let i = &p.items[r];
            if !p.has(r) || self.table_in(r).is_some() {
                continue;
            }
            // The MOVE of FROM and INTO changes no characters only for these.
            let is_plain = is_text(i) && !i.justified && !is_national(i) && i.picture.as_ref().is_some_and(|p| matches!(p.category, Category::Alphabetic | Category::Alphanumeric));
            if !watched.contains(&r) && (i.is_group() || is_plain) {
                self.fields.passing.insert(r);
            }
        }
    }

    /// The fields for the files, and which record each has.
    pub fn find_files(&mut self, used: &HashSet<ItemId>) {
        self.fields.files.clear();
        self.fields.file_fields.clear();
        self.fields.file_records.clear();
        for (f, file) in self.program.files.iter().zip(&self.ir.files) {
            if let Some((up, there)) = file.outer {
                let (files, records) = &self.outer_files[up - 1];
                self.fields.files.push(files[there].clone());
                self.fields.file_fields.push(String::new());
                self.fields.file_records.push(records[there]);
                continue;
            }
            // [MF] Those of INDD and OUTDD have no name in the source.
            let named = match &file.external {
                Some(e) if file.by_directive => if e.starts_with("INDD ") { "accepted-file" } else { "displayed-file" },
                _ => &file.name,
            };
            let name = self.fields.top.add_item(named);
            self.fields.file_fields.push(name.clone());
            // An EXTERNAL file is one object for all programs: each statement asks for it with the points of its program.
            let is_shared = cobaltite_ir::externals::external_name(file).is_some() && !file.is_for_sort;
            let used_as = if is_shared { format!("{}()", self.fields.methods.add_method(named, false)) } else { name };
            self.fields.files.push(used_as);
            let records: Vec<ItemId> = f.records.iter().copied().filter(|r| used.contains(r)).collect();
            // SAME RECORD AREA: what is read is also in the records of the other files, which may be the only ones that are named.
            let at = (&file.record.area, file.record.address);
            let together = self.program.files.iter().zip(&self.ir.files).filter(|(_, l)| file.shares_record && l.outer.is_none() && l.shares_record && (&l.record.area, l.record.address) == at);
            let mut others = together.flat_map(|(g, _)| &g.records).copied().filter(|r| used.contains(r));
            self.fields.file_records.push(records.first().copied().or_else(|| others.next()));
        }
    }

    /// [MF] Whether the name of the file, or what an environment variable maps it to, can start a process on UNIX
    /// (BKFHFHNAMES012), so that the program needs what is decided at the points of it.
    fn can_be_pipe(file: &cobaltite_ir::File) -> bool {
        use cobaltite_runtime::files::{Mapping, MappingVersion as V};
        let on_unix = matches!(file.mapping, Mapping::MicroFocus { windows: Some(false), version, .. } if !matches!(version, V::ObjectCobol | V::Older));
        on_unix && file.keyed.is_none() && !file.is_for_sort && matches!(file.organization, Organization::Lines | Organization::Fixed | Organization::Print | Organization::LineAdvancing)
    }

    /// The code of a point, whether it is accepted, and the text, as the policy of the program decides it when it is
    /// translated: three strings of Java.
    pub fn decided_point(&self, code: &str) -> String {
        decided_by(code, &self.ir.unspecified)
    }

    /// The statement with which `main` tells the runtime what is decided about the numbers of the run: `micro_focus_numbers`, and
    /// for the others, if the run has an item with one, what becomes of the unused half byte of packed numbers: the point UAR027, or that
    /// it is left out, for GnuCOBOL.
    pub(crate) fn rules_of_numbers(world: &crate::calls::World, id: usize) -> Option<String> {
        let program = world.all[id].1;
        let of_others = || {
            if program.unused_half == UnusedHalf::LeftOut {
                return "        Cobol.leavesOutUnusedHalf = true;".to_string();
            }
            let half = decided_by("UAR027", &program.unspecified);
            format!("        Cobol.unusedHalfByte(new String[] {{{half}}}, {});", program.unused_half == UnusedHalf::Numeric)
        };
        Self::micro_focus_numbers(program).or_else(|| has_unused_half(world).then(of_others))
    }

    /// The same for a program which is started without the `main` of a translated one, as by Java code: before its first statement, if
    /// nobody told the runtime what becomes of an unused half byte. Only if the run has an item with one.
    pub(crate) fn rules_without_main(world: &crate::calls::World, id: usize) -> Option<String> {
        let rules = Self::rules_of_numbers(world, id).filter(|_| has_unused_half(world))?;
        Some(format!("        if (!Cobol.knowsUnusedHalf()) {}", rules.trim_start()))
    }

    /// [MF] The statement with which `main` tells the runtime the rules of the numbers of Micro Focus
    /// (HRLHLHDPF60RS005), with what is decided at the points UAR020 and UAR022.
    pub(crate) fn micro_focus_numbers(program: &cobaltite_ir::Program) -> Option<String> {
        let (half, zero) = points_of_numbers(program);
        (program.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus).then(|| format!("        Cobol.microFocusNumbers({half}, {zero});"))
    }

    /// The statement with which a program of another dialect that keeps the sign of a zero tells it, before its first statement: also one
    /// which Java code starts, without a `main`.
    pub(crate) fn sign_of_zero(program: &cobaltite_ir::Program) -> Option<String> {
        let is_mf = program.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus;
        (keeps_sign_of_zero(program) && !is_mf).then(|| format!("        Cobol.keepsSignOfZero({});", points_of_numbers(program).1))
    }

    /// [MF] The most that KEYCHECK=ON of the file handler configuration file is for the programs which describe the file: an EXTERNAL one is one
    /// object for all of them.
    pub fn key_check_of_handler(&self, id: FileId) -> cobaltite_runtime::handler::KeyCheck {
        let (ir, file) = (self.ir, &self.ir.files[id]);
        let others = self.world.all.iter().flat_map(|(_, l)| l.files.iter()).filter(|g| cobaltite_ir::externals::is_same_file(ir, file, g));
        let all = others.chain([file]).filter_map(|g| g.keyed.as_ref().map(|k| k.key_check_of_handler));
        all.max().unwrap_or_default()
    }

    /// [MF] An indexed file begins with the record of its keys, which only a line sequential file is not told to find with 39.
    fn is_lines_of_micro_focus(&self, id: FileId) -> bool {
        let file = &self.ir.files[id];
        let is_text = matches!(file.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing);
        is_text && file.keyed.is_none() && matches!(file.mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. })
    }

    /// The points which a statement of this program can reach at a file, in the order of their codes.
    fn points_of(&self, id: FileId) -> Vec<&'static str> {
        let file = &self.ir.files[id];
        if file.is_for_sort {
            return Vec::new();
        }
        // The object of an EXTERNAL file asks by the dialect and the clauses of the program which made it, which can be another
        // one, also one which is translated by itself.
        if cobaltite_ir::externals::external_name(file).is_some() {
            return POINTS_OF_OBJECTS.to_vec();
        }
        let mut codes = Vec::new();
        if file.rm_statuses && file.status.is_some() {
            codes.push(cobaltite_runtime::rm_statuses::NO_COUNTERPART);
        }
        if Self::can_be_pipe(file) {
            codes.extend(["UFI019", "UFI020", "UFI021", "UFI022"]);
        }
        // The other file which has the path can be of another program, whose description asks for them.
        if matches!(file.mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. }) {
            // Another SELECT, which can be of another program too, can have closed the file WITH LOCK.
            codes.extend(["UFI024", "UFI025", "UFI064"]);
            if file.keyed.is_none() && matches!(file.organization, Organization::Varying | Organization::Counted | Organization::Headed) {
                codes.push("UFI067");
            }
            if self.has_operation_on(id, |o| match *o {
                Operation::Open { file, reversed: true, .. } => Some(file),
                _ => None,
            }) {
                codes.push("UFI066");
            }
            if self.has_operation_on(id, |o| match *o {
                Operation::DeleteFile { file } => Some(file),
                _ => None,
            }) {
                codes.push("UFI069");
            }
            // OPEN in a folder which is not there.
            codes.push("UFI055");
        }
        codes.extend(self.points_of_keys(id));
        if self.is_lines_of_micro_focus(id) {
            codes.push("UFI046");
            // REWRITE of a line by a shorter one.
            codes.push("UFI009");
        }
        if file.keyed.is_none() && self.ir.rules.has_gnucobol_statuses {
            codes.push("UFI049");
        }
        if self.can_lock(id) {
            codes.extend(["UFI033", "UFI034", "UFI035", "UFI036", "UFI037"]);
        }
        // Only where the length of a record can be one which the file does not have.
        let has_lengths = file.length.is_some() || file.smallest < file.record.size || self.has_whole_area(file);
        if !self.ir.rules.has_gnucobol_statuses && has_lengths {
            codes.push("UFI056");
        }
        codes.sort_unstable();
        codes
    }

    /// Whether some program has an operation of which `file_of` gives this file.
    fn has_operation_on(&self, id: FileId, file_of: impl Fn(&Operation) -> Option<FileId>) -> bool {
        self.world.all.iter().enumerate().any(|(program, (_, l))| {
            let all = l.blocks.iter().flat_map(|b| &b.operations);
            all.filter_map(|(o, _)| file_of(o)).any(|f| self.home_of(program, f) == (self.id, id))
        })
    }

    /// The constant with those of all its files: for each its code, whether it is accepted, and the text, as the policy
    /// of the program decides them when it is translated.
    fn declare_points(&self, out: &mut Vec<String>) {
        let own = (0..self.ir.files.len()).filter(|&id| self.ir.files[id].outer.is_none());
        let codes: std::collections::BTreeSet<&str> = own.flat_map(|id| self.points_of(id)).collect();
        if codes.is_empty() {
            return;
        }
        out.push("    /** What is decided where no manual tells what a statement on a file does. */".into());
        out.push(format!("    private final String[][] {POINTS} = {{"));
        out.extend(codes.iter().map(|code| format!("        {{{}}},", self.decided_point(code))));
        out.push("    };".into());
    }

    pub fn declare_files(&mut self, out: &mut Vec<String>) {
        self.declarative_fields(out);
        // [MF] HOSTFD (HRCDRHCDIR8S): before the fields of files, which are made anew in the statements of OPEN.
        if self.ir.files.iter().any(|f| f.area_while_open) {
            out.push("    /** [MF] HOSTFD: UFI039, for an item of the record area of a file used while the file is not open. */".into());
            out.push(format!("    static final String[] {} = {{{}}};", HOSTFD_NOT_OPEN, self.decided_point("UFI039")));
            out.push("    /** [MF] HOSTFD: UFI040, for bytes of the record area which nothing has filled since OPEN. */".into());
            out.push(format!("    static final String[] {} = {{{}}};", HOSTFD_AFTER_OPEN, self.decided_point("UFI040")));
            out.push("    /** [MF] HOSTFD: UFI041, for the rest of the record area after a shorter record. */".into());
            out.push(format!("    static final String[] {} = {{{}}};", HOSTFD_REST, self.decided_point("UFI041")));
        }
        if self.ir.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| matches!(o, Operation::Shares { .. })) {
            out.push("    /** URR061: for a statement of which two operands share storage. */".into());
            out.push(format!("    static final String[] {SHARED} = {{{}}};", self.decided_point("URR061")));
        }
        let is_into_itself = |o: &Operation| {
            matches!(o, Operation::String { items, into, .. } if items.iter().any(|(item, d)| d.is_some() && cobaltite_ir::shared::goes_one_by_one(self.ir, item, into)))
        };
        if self.ir.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| is_into_itself(o)) {
            out.push("    /** [MF] URR068: for a STRING of a part of an item into the item, whose delimiter the moved characters change. */".into());
            out.push(format!("    static final String[] {MOVED_DELIMITER} = {{{}}};", self.decided_point("URR068")));
        }
        self.declare_points(out);
        let has_modes = self.ir.rules.closed_files_have_modes && self.has_mode_declaratives();
        for (id, file) in self.ir.files.iter().enumerate().filter(|(_, f)| f.outer.is_none()) {
            // Its characters in the encoding of the source: `translate` refused bytes which are none. One
            // with others than ASCII is named again where it is opened (`to_open`).
            let assigned = match &file.assigned {
                Operand::Text(t) => crate::encoded::quoted_text(&self.ir.name_of_bytes(t).unwrap_or_default()),
                _ => "\"\"".to_string(),
            };
            let (kind, more) = match &file.keyed {
                Some(k) => self.keyed_file(id, k),
                None => ("", String::new()),
            };
            let external = cobaltite_ir::externals::external_name(file);
            if external.is_some() {
                self.check_external(id);
            }
            // [MF] The file-name mapping of COBOL 3.2 (`cobol32_path` of cobaltite-runtime), which level 10 alone may have,
            // is not in CobolFile yet: refused before anything runs.
            use cobaltite_runtime::files::MappingVersion as V;
            if let cobaltite_runtime::files::Mapping::MicroFocus { version: version @ (V::Cobol32 | V::Level10), .. } = file.mapping {
                let which = if version == V::Level10 { ", which level 10 may have," } else { "" };
                let text = format!(
                    "not supported in Java: the file {}, as the file-name mapping of COBOL 3.2 (ch 11, p. 51 of the System \
                     Reference Vol 1, B2433-90044){which} is not translated to Java yet",
                    file.name
                );
                let node = &self.program.files[id].name_node;
                self.fail(crate::syntax::error::<()>(node, text).unwrap_err());
            }
            let is_printed_elsewhere = self.printed_elsewhere(id).is_some();
            let kind = match file.organization {
                _ if file.keyed.is_some() => kind,
                _ if is_printed_elsewhere => "print",
                Organization::Lines => "lines",
                Organization::Print => "print",
                Organization::LineAdvancing => "lineAdvancing",
                Organization::Varying => "varying",
                Organization::Counted => "counted",
                Organization::Headed => "headed",
                Organization::Fixed => "fixed",
            };
            let f = &self.program.files[id];
            let mut about = Vec::new();
            for n in [&f.select, &f.description].into_iter().flatten() {
                about.extend(self.comments.before(n));
                about.extend(self.comments.beside(n));
            }
            comments::javadoc(&about, "    ", out);
            let (field, name, size) = (&self.fields.file_fields[id].clone(), &file.name, file.record.size);
            if file.is_for_sort {
                let lengths = match file.smallest {
                    _ if self.ir.rules.sorts_whole_area => ".asGnuCobol()".into(),
                    n if n < size => format!(".lengthsFrom({n})"),
                    _ => String::new(),
                };
                out.push(format!("    private final CobolSort {field} = new CobolSort(\"{name}\", {size}){lengths};"));
                continue;
            }
            let status = match (file.status.is_some(), file.rm_file_errors) {
                (false, _) => String::new(),
                (true, 0) => ".withStatus()".into(),
                (true, level) => format!(".withStatus().stopsDespiteStatus({level})"),
            };
            let status = if file.rm_statuses { status + ".withRmStatuses()" } else { status };
            // Else each READ says what is in the field of the record, as one of an EXTERNAL file always does: each program which reads it has a field.
            let keeps_record = external.is_none() && self.fields.file_records[id].is_none() && self.can_leave_rest(id);
            let whole = if keeps_record { ".keepsRecord()" } else { "" };
            let gnucobol = if file.keyed.is_none() && self.ir.rules.has_gnucobol_statuses { ".asGnuCobol()" } else { "" };
            let is_text = file.organization == Organization::Lines && self.ir.rules.has_gnucobol_statuses;
            let text = if is_text { ".onlyText()" } else { "" };
            let directories = if file.keyed.is_none() && self.ir.rules.has_gnucobol_statuses { ".opensDirectories()" } else { "" };
            let optional = match () {
                _ if file.is_optional => ".optional()",
                _ if self.ir.rules.missing_for_update != cobaltite_ir::MissingForUpdate::Created => "",
                _ if file.is_not_optional => ".optionalForUpdate().notOptional()",
                _ => ".optionalForUpdate()",
            };
            let pages = match () {
                _ if file.linage.is_some() && self.ir.rules.pages_have_whole_lines => ".wholeLines()",
                _ if file.has_reports && self.ir.rules.report_pages_are_lines() => ".reportLines()",
                _ => "",
            };
            let modes = if has_modes || (external.is_some() && self.ir.rules.closed_files_have_modes) { ".keepsModes()" } else { "" };
            let needs_lengths = file.smallest < size && (file.length.is_some() || file.length_read.is_some() || self.is_sorted(id));
            let mut lengths = if needs_lengths { format!(".lengthsFrom({})", file.smallest) } else { String::new() };
            // [MF] IDXFORMAT"21" (HRCDRHCDIR3N), see `rm_cobol` of cobaltite-runtime.
            if file.keyed.as_ref().is_some_and(|k| k.index_format == Some(cobaltite_runtime::connection::RM_COBOL)) {
                lengths.push_str(".ofRmCobol()");
            }
            if self.is_lines_of_micro_focus(id) {
                lengths.push_str(".onIndexedFile(false)");
            }
            if file.keyed.is_none() && self.ir.rules.has_gnucobol_statuses {
                lengths.push_str(".onIndexedFile(true)");
            }
            if let Some((from, to)) = file.fits {
                lengths.push_str(&format!(".fits({from}, {to})"));
            }
            if file.has_control_byte && file.organization == Organization::Print {
                lengths.push_str(".withControlByte()");
            }
            if file.organization == Organization::Lines && self.ir.rules.lines_of_micro_focus {
                // Lines end by the platform of the rules (BKFHFHORGSS005); null: not told, as the machine has it.
                let windows = file.windows.map_or("null", |w| if w { "Boolean.TRUE" } else { "Boolean.FALSE" });
                lengths.push_str(&format!(".ofMicroFocus({windows})"));
            }
            // The header of a new file tells the length of the shortest record.
            let sizes = match file.organization {
                Organization::Headed if file.keyed.is_none() => format!("{size}, {}", file.smallest),
                _ => size.to_string(),
            };
            use cobaltite_runtime::files::{Allocated, Mapping};
            let allocated = match file.mapping {
                Mapping::Allocated(Allocated::Qsam) => ".allocatedAs(CobolFile.Allocated.QSAM)".to_string(),
                Mapping::Allocated(Allocated::LineSequential) => ".allocatedAs(CobolFile.Allocated.LINE_SEQUENTIAL)".to_string(),
                Mapping::Allocated(Allocated::Vsam) => ".allocatedAs(CobolFile.Allocated.VSAM)".to_string(),
                Mapping::ByName => String::new(),
                Mapping::AsWritten => ".asWritten()".to_string(),
                Mapping::MicroFocus { external, windows, item, version, subpaths } => {
                    let windows = windows.map_or("null".to_string(), |w| format!("Boolean.{}", if w { "TRUE" } else { "FALSE" }));
                    let version = format!("{version:?}");
                    format!(".mappedByMicroFocus({external}, {windows}, {item}, CobolFile.MappingVersion.{version}, {subpaths})")
                }
            };
            // The values of environment variables which the program sets are in the encoding of its source.
            let encoding = crate::encoded::encoding_arguments(self.ir);
            let names = if encoding.is_empty() { String::new() } else { format!(".namesIn({})", encoding.join(", ")) };
            let class = if file.keyed.is_some() { "KeyedFile" } else { "CobolFile" };
            let made = format!(
                "{class}.{kind}(\"{name}\", {}, {sizes}){more}{gnucobol}{lengths}{whole}{text}{pages}{directories}{optional}{modes}{allocated}{names}{status}",
                assigned,
            );
            let mut points = if self.points_of(id).is_empty() { String::new() } else { format!(".decidedBy({POINTS})") };
            // The message of a failed statement has the name which the item has then. Without a FILE STATUS, or with one which does
            // not keep the run from ending.
            let mut name_now = None;
            if file.status.is_none() || file.rm_file_errors > 0 {
                match self.name_of_item(id) {
                    Ok(None) => {}
                    Ok(Some(code)) => {
                        let method = self.fields.methods.add(&format!("nameOf{}", class_name(&file.name)));
                        points.push_str(&format!(".nameNow(this::{method})"));
                        name_now = Some(format!("    /** The name which the item of ASSIGN has now, for the message of a statement which failed. */\n    private String {method}() {{\n        return {code};\n    }}"));
                    }
                    Err(e) => self.fail(e),
                }
            }
            let made = made + &points;
            // [MF] An OPEN of a file which is open already, where a USE for a mode can be needed (X3.23-1985, VII-51).
            let made = match self.ir.rules.lines_of_micro_focus && (self.has_mode_declaratives() || external.is_some()) {
                true => format!("{made}.asksForSecondOpen({})", self.decided_point("UFI044")),
                false => made,
            };
            // [MF] What an OPEN does while another file of the run unit has the path open (`one_path` of cobaltite-runtime).
            let made = match file.mapping {
                Mapping::MicroFocus { version, .. } => {
                    // An EXTERNAL one has that of each program which was called.
                    let mut shares = if external.is_none() && file.shares_file.is_some() { self.shares_file(file) } else { String::new() };
                    if external.is_none() {
                        shares.push_str(&self.locks_records(id));
                        shares.push_str(Self::writes_through(file));
                    }
                    let point = if version.looks_at_one_path() { String::new() } else { ".untoldOnOnePath()".to_string() };
                    format!("{made}{shares}{point}")
                }
                _ => match cobaltite_ir::shape(file, self.ir).one_writer {
                    Some(w) => format!("{made}.forOneWriter({}, {})", w.refused.map_or("null".into(), |s| quoted(&s)), w.has_one_store),
                    None => made,
                },
            };
            let made = match external {
                Some(e) => {
                    let key = if self.ir.rules.external_files_have_case { e.to_string() } else { e.to_ascii_uppercase() };
                    let shares = if self.shares_when_it_runs() { String::new() } else { self.shares_file(file) + &self.locks_records(id) + Self::writes_through(file) };
                    format!("CobolFile.external({}, () -> {made}){shares}", quoted(key.as_bytes()))
                }
                None => made,
            };
            out.push(format!("    private final {class} {field} = {made};"));
            out.extend(name_now);
            let used_as = &self.fields.files[id];
            if used_as != field {
                out.push("    /** The same for a statement of this program, which decides its points. */".into());
                out.push(format!("    private {class} {used_as} {{\n        return {field}{points};\n    }}"));
            }
        }
    }

    /// Whether the object of the program is there before it is called, as it is in another one: then `run()` tells how
    /// it shares its EXTERNAL files with others, not their fields.
    fn shares_when_it_runs(&self) -> bool {
        self.world.parents[self.id].is_some() && self.ir.entries.is_empty()
    }

    /// The statements for that at the start of `run()`.
    pub fn external_shares(&self) -> Vec<String> {
        let files = self.ir.files.iter().enumerate().filter(|(_, f)| self.shares_when_it_runs() && cobaltite_ir::externals::external_name(f).is_some());
        files.map(|(id, f)| (id, self.shares_file(f) + &self.locks_records(id) + Self::writes_through(f))).filter(|(_, s)| !s.is_empty()).map(|(id, s)| format!("        {}{s};", self.fields.files[id])).collect()
    }

    /// An EXTERNAL file is one object, which the first program makes: what it
    /// is made with has to be the same in all of them. The interpreter finds
    /// other differences in the descriptions when a program is called.
    /// [MF] UFI052 is asked at a WRITE of it, and these are refused before the run, as Java has one object for the file; but not where all
    /// describe it so that the record area is written alone, as then `CobolFile.writeWhole` asks if no file on disk is open.
    fn check_external(&mut self, id: FileId) {
        let (ir, world) = (self.ir, self.world);
        let file = &ir.files[id];
        let programs = world.all.iter().map(|&(_, l)| l).filter(|l| !std::ptr::eq(*l, ir));
        let others = programs.flat_map(|l| l.files.iter().map(move |g| (l, g)));
        let is_alone = self.plain_record(id) == PlainRecord::WholeArea;
        let mut why = None;
        let mut refused = None;
        for (l, g) in others.filter(|(_, g)| cobaltite_ir::externals::is_same_file(ir, file, g)) {
            why = why.or(match () {
                _ if cobaltite_ir::externals::not_same_file((l, g), (ir, file)).is_some() => Some("its description"),
                _ if g.status.is_some() != file.status.is_some() => Some("whether it has a FILE STATUS"),
                _ if (g.organization == Organization::Print) != (file.organization == Organization::Print) => {
                    let (plain, of_plain) = if file.organization == Organization::Print { (l, g) } else { (ir, file) };
                    let is_global = world.all.iter().flat_map(|(_, l)| &l.files).any(|f| f.outer.is_some() && f.name.eq_ignore_ascii_case(&file.name));
                    match plain_write_decided(plain, of_plain) {
                        _ if is_alone => (!only_writes(plain, of_plain, is_global)).then_some(WITH_ADVANCING),
                        Some(Decision::Accept { .. }) if only_writes(plain, of_plain, is_global) => None,
                        Some(Decision::Refuse(r)) => {
                            refused = Some(r);
                            Some(WITH_ADVANCING)
                        }
                        _ => Some(WITH_ADVANCING),
                    }
                }
                _ => None,
            });
        }
        if let Some(what) = why {
            let text = format!("not supported in Java: the EXTERNAL file {}, as {what} is not the same in all programs", file.name);
            let text = refused.filter(|_| what == WITH_ADVANCING).map_or(text.clone(), |r| r.with(&text));
            let node = &self.program.files[id].name_node;
            self.fail(crate::syntax::error::<()>(node, text).unwrap_err());
        }
    }

    /// [MF] For a file of this program which only another one writes with ADVANCING, what a WRITE here does: it is an object of that kind then.
    fn printed_elsewhere(&self, id: FileId) -> Option<Elsewhere> {
        let file = &self.ir.files[id];
        let others = self.world.all.iter().map(|&(_, l)| l).filter(|l| !std::ptr::eq(*l, self.ir)).flat_map(|l| &l.files);
        let mut same = others.filter(|g| cobaltite_ir::externals::is_same_file(self.ir, file, g));
        if file.organization == Organization::Print || !same.any(|g| g.organization == Organization::Print) {
            return None;
        }
        if self.plain_record(id) == PlainRecord::WholeArea {
            return Some(Elsewhere::WholeArea);
        }
        match plain_write_decided(self.ir, file) {
            Some(Decision::Accept { notice, .. }) => Some(Elsewhere::NextLine(notice.text)),
            _ => None,
        }
    }

    /// Whether this program or one in it has a declarative for files opened in
    /// some mode.
    fn has_mode_declaratives(&self) -> bool {
        let mut all = self.programs_below().into_iter().flat_map(|(_, l)| l.files.iter().flat_map(|f| &f.declaratives));
        all.any(|d| d.mode.is_some())
    }

    /// Whether this program has declaratives for what is done with a file.
    pub fn declares(&self, file: FileId) -> bool {
        !self.ir.files[file].declaratives.is_empty()
    }

    /// `declaring(...).`, with the declaratives which this program has for
    /// a file, the first one for its mode is taken. Nothing if there are none.
    pub fn declaring(&self, file: FileId) -> String {
        let world = self.world;
        let field = |d: &cobaltite_ir::Declarative| match d.outer {
            0 => self.declaratives[&d.last].clone(),
            // A GLOBAL one of a program around this one, whose class is around this one's.
            up => {
                let owner = (0..up).fold(self.id, |i, _| world.parents[i].expect("there are as many"));
                let field = format!("{}.this.{}", world.classes[owner], self.interfaces[owner].declaratives[&d.last]);
                match self.ir.rules.performs_left {
                    // Each PERFORM has what it needs in the methods.
                    PerformsLeft::Stay => field,
                    PerformsLeft::End | PerformsLeft::StayWithOneCount | PerformsLeft::AnyEndComesBack => field + ".apart()",
                }
            }
        };
        let all: Vec<String> = self.ir.files[file].declaratives.iter().map(field).collect();
        if all.is_empty() { String::new() } else { format!("declaring({}).", all.join(", ")) }
    }

    /// Whether it is for USING or GIVING.
    fn is_sorted(&self, id: FileId) -> bool {
        self.programs_below().into_iter().any(|(program, l)| {
            l.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| match *o {
                Operation::SortUsing { from: file, .. } | Operation::SortGiving { to: file, .. } => {
                    self.home_of(program, file) == (self.id, id)
                }
                _ => false,
            })
        })
    }

    /// The statement which gives an item the length of what was read.
    fn length_read(&mut self, file: FileId) -> Result<Option<String>> {
        let Some(place) = &self.ir.files[file].length else { return Ok(None) };
        // The header of a record has room for this.
        let number = Num::new(format!("{}.length()", self.fields.files[file]), PRIMARY, Type::Int, 0xFFFF, 0, false);
        let value = self.stored(number, place, false)?;
        let target = self.path(place)?;
        Ok(Some(assigned(&target, &value) + ";"))
    }

    /// Sets the item with the FILE STATUS, if there is one.
    pub fn set_status(&mut self, file: FileId) -> Result<()> {
        let Some(status) = &self.ir.files[file].status else { return Ok(()) };
        // [MF] FILETYPE"21": the statuses of RM/COBOL (BKCGCGRMSCS003).
        let shown = if self.ir.files[file].rm_statuses { "rmStatus" } else { "status" };
        let value = format!("{}.{shown}()", self.fields.files[file]);
        let code = self.put_bytes(status, &value)?;
        self.method.line(code + ";");
        Ok(())
    }

    pub fn open_or_close(&mut self, s: &Rc<Tree>) -> Result<()> {
        for o in self.operations(s) {
            let (file, method) = match o {
                Operation::Open { file, mode, .. } => (*file, match mode {
                    OpenMode::Input => "openInput",
                    OpenMode::Output => "openOutput",
                    OpenMode::Extend => "openExtend",
                    OpenMode::Both => "openInputOutput",
                }),
                Operation::Close { file, how } => (*file, match how {
                    Closing::Simple => "close",
                    Closing::Lock => "closeWithLock",
                    Closing::NoRewind => "closeNoRewind",
                    Closing::Reel => "closeReel",
                }),
                Operation::DeleteFile { file } => (*file, "deleteFile"),
                _ => return unsupported(s),
            };
            let is_open = matches!(o, Operation::Open { .. });
            let is_deletion = matches!(o, Operation::DeleteFile { .. });
            // DELETE FILE looks for the file by its name too.
            let file_code = if is_open || is_deletion { self.to_open(file)? } else { self.fields.files[file].clone() };
            let no_rewind = match o {
                Operation::Open { no_rewind: true, .. } => "noRewind().",
                Operation::Open { reversed: true, .. } => "reversed().",
                _ => "",
            };
            // [MF] LOCKING of the OPEN itself, with MS, SHARING or WITH LOCK.
            let locking = match o {
                Operation::Open { locking: Some(Locking::Records { is_manual }), .. } => format!("lockingRecords({is_manual})."),
                Operation::Open { locking: Some(own), .. } => {
                    let own = match own {
                        Locking::Exclusive => None,
                        Locking::Records { .. } => Some(Shares::Records),
                        Locking::NoOther => Some(Shares::NoOther),
                        Locking::ReadOnly => Some(Shares::ReadOnly),
                        Locking::AllOther => Some(Shares::AllOther),
                    };
                    format!("locking({}).", self.shares(own))
                }
                _ => String::new(),
            };
            let paged = match self.paged(file)? {
                Some(paged) if is_open => paged + ".",
                _ => String::new(),
            };
            self.method.line(format!("{file_code}.{}{paged}{no_rewind}{locking}{method}();", self.declaring(file)));
            self.set_status(file)?;
            if self.declares(file) {
                self.method.line(format!("{}.declare();", self.fields.files[file]));
            }
            // [MF] HOSTFD (HRCDRHCDIR8S): with a successful OPEN, nothing has filled the record area since; after CLOSE it
            // is no longer there.
            if self.ir.files[file].area_while_open && !is_deletion {
                if let Some((area, _)) = self.record_area(file) {
                    let field = self.fields.files[file].clone();
                    let mark = if is_open {
                        let name = crate::encoded::quoted_text(&self.ir.files[file].name);
                        format!("if ({field}.status().startsWith(\"0\")) Cobol.opened({area}, {name}, {});", HOSTFD_AFTER_OPEN)
                    } else {
                        format!("if (!{field}.isOpen()) Cobol.closed({area});")
                    };
                    self.method.line(mark);
                }
            }
        }
        Ok(())
    }

    /// Before a WRITE to a file with LINAGE: if it goes to the next page, the file gets the values which LINAGE has now. Only then
    /// must they be known and not have undefined bytes (`undefined::page_uses`). Gives the lines which it advances by, where they
    /// are worked out here and not in the call.
    fn next_page(&mut self, file: FileId, advance: Option<&Advance>) -> Result<Option<String>> {
        let Some(paged) = self.paged(file)? else { return Ok(None) };
        let ir = self.ir;
        let name = self.fields.files[file].clone();
        let mut lines = None;
        let by = match advance {
            None => "1".to_string(),
            Some(Advance::Page) => String::new(),
            Some(Advance::Lines(n)) => {
                // A function is called once.
                if !matches!(n, Expression::Item(_) | Expression::Number(_)) {
                    lines = Some(format!("{name}.advancing()"));
                }
                self.integer(n)?.code
            }
        };
        self.method.open(&format!("if ({name}.turnsPage({by}))"));
        if self.tracks_undefined() {
            for line in self.defined_places(&cobaltite_ir::undefined::page_uses(&ir.files[file]), crate::looks::Form::Before)? {
                self.method.line(line);
            }
        }
        if self.tracks_unknown() {
            for line in self.known_places(&cobaltite_ir::unknown::page_places(&ir.files[file]), crate::looks::Form::Before)? {
                self.method.line(line);
            }
        }
        self.method.line(format!("{name}.{paged};"));
        self.method.close("");
        Ok(lines)
    }

    /// `paged(...)`, with the values which LINAGE has now, for the page which OPEN or WRITE begins. Nothing without LINAGE.
    fn paged(&mut self, file: FileId) -> Result<Option<String>> {
        let ir = self.ir;
        let Some(l) = &ir.files[file].linage else { return Ok(None) };
        let mut all = vec![self.page_number(&l.lines)?];
        if let Some(footing) = &l.footing {
            all.push(self.page_number(footing)?);
        }
        all.push(self.page_number(&l.top)?);
        all.push(self.page_number(&l.bottom)?);
        Ok(Some(format!("paged({})", all.join(", "))))
    }

    /// One of the values of LINAGE. One which is not an integer makes the
    /// page not valid, as a negative one does.
    fn page_number(&mut self, e: &Expression) -> Result<String> {
        let n = self.number(e)?;
        Ok(match n.kind {
            Type::Int | Type::Long if n.scale == 0 => n.code,
            _ => format!("CobolFile.lineNumber({})", n.argument()),
        })
    }

    /// UNLOCK, which sets the status, and frees the locks for records of Micro Focus.
    pub fn unlock(&mut self, s: &Rc<Tree>) -> Result<()> {
        for o in self.operations(s) {
            let Operation::Unlock { file, open_needed } = *o else { return unsupported(s) };
            self.method.line(format!("{}.unlock({open_needed});", self.fields.files[file]));
            self.set_status(file)?;
        }
        Ok(())
    }

    /// The name which the item of ASSIGN has when the code runs, if it is in one.
    fn name_of_item(&mut self, file: FileId) -> Result<Option<String>> {
        let name @ Operand::Item(_) = &self.ir.files[file].assigned else { return Ok(None) };
        let mut chars = self.text(name, 1)?.code;
        // [MF] DISK FROM: while the item is all spaces, the name after SELECT (HRLHLHPDF209).
        if let Some(other) = &self.ir.files[file].if_blank {
            chars = format!("Cobol.namedOr({chars}, {})", quoted(other));
        }
        Ok(Some(self.name_in_item(&chars, crate::encoded::Named::File, &self.ir.files[file].name)?))
    }

    /// A file which is opened next: with its name, if that is in an item.
    pub fn to_open(&mut self, file: FileId) -> Result<String> {
        let code = self.fields.files[file].clone();
        if let Some(name) = self.name_of_item(file)? {
            return Ok(format!("{code}.named({name})"));
        }
        Ok(match &self.ir.files[file].assigned {
            // On UNIX its bytes go to the file system, which `Cobol.toSystem` checks: see `encoded.rs`. In ISO-2022-JP a
            // character beyond ASCII is bytes of ASCII after an escape sequence (WHATWG Encoding Standard 12.2.1), which
            // `Cobol.nameOf` cannot read: refused there, as the interpreter gives the file system those bytes.
            Operand::Text(name) if !name.is_ascii() || name.contains(&0x1B) => {
                let named = crate::encoded::Named::File;
                format!("{code}.named({})", self.name_in_item(&quoted(name), named, &self.ir.files[file].name)?)
            }
            _ => code,
        })
    }

    pub fn read(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let operations = self.operations(s);
        let (file, by, handled, lock, of_sort) = match operations.first().copied() {
            Some(&Operation::Read { file, by, handled, lock, .. }) => (file, by, handled, lock, false),
            // That there are no more is not an error.
            Some(&Operation::Return { file }) => (file, Reading::Next, true, ReadLocking::default(), true),
            _ => return unsupported(s),
        };
        let into = self.for_into(&operations[1..], file, s);
        let name = self.fields.files[file].clone();
        let has_status = self.ir.files[file].status.is_some();
        let has_record = self.fields.file_records[file].is_some() || into.is_some();
        let (at_end, not_at_end) = match by {
            Reading::Next | Reading::Previous => (body(s, "atEnd"), body(s, "notAtEnd")),
            Reading::Key(_) => (body(s, "invalidKey"), body(s, "notInvalidKey")),
        };
        let is_over = !of_sort && self.can_leave_rest(file);
        let over = match self.fields.file_records[file].filter(|_| is_over) {
            Some(_) => format!("over({}).", self.area_text(file)?.full),
            None => String::new(),
        };
        let can_lock = !of_sort && self.can_lock(file);
        let over = if can_lock { over + &self.locking_read(file, by, lock)? } else { over };
        // Then the end of the file or an invalid key is not an error by itself.
        let declares = !of_sort && self.declares(file);
        let looks = has_status || declares;
        let mut declaring = self.declaring(file);
        // RM-FILE-ERRORS"2" makes an invalid key an error, unless the statement has a phrase for it.
        if (declares || self.ir.files[file].rm_file_errors == 2) && !handled {
            declaring.push_str("unexpected().");
        }
        // With null if there is none, and with an error.
        let (read, next) = match by {
            _ if of_sort => (format!("{name}.next()"), String::new()),
            Reading::Next => (format!("{name}.{declaring}{over}read()"), format!("{name}.{over}next()")),
            Reading::Previous => (format!("{name}.{declaring}{over}readPrevious()"), format!("{name}.{over}previous()")),
            Reading::Key(key) => {
                let is_named = matches!(operations.first(), Some(&Operation::Read { is_named: true, .. }));
                let at = self.unnamed_key(file, is_named).to_string() + &self.at_key(file, key, None)?;
                (format!("{name}.{declaring}{over}{at}find()"), format!("{name}.{over}{at}get()"))
            }
        };
        let is_none_there = match by {
            Reading::Next | Reading::Previous => format!("{name}.isAtEnd()"),
            Reading::Key(_) => format!("{name}.isInvalidKey()"),
        };
        // What gets the length and the number of the record.
        let mut after: Vec<String> = self.length_read(file)?.into_iter().collect();
        if matches!(by, Reading::Next | Reading::Previous) {
            after.extend(self.number_after(file, false)?);
        }

        if !handled && !looks {
            // The end of the file is an error.
            if into.is_some() {
                let text = self.method.names.add("text");
                self.method.line(format!("String {text} = {next};"));
                self.set_record(file, into.as_ref(), &text, &after, true)?;
            } else if has_record {
                self.set_record(file, None, &next, &after, true)?;
            } else {
                self.method.line(format!("{next};"));
                after.iter().for_each(|n| self.method.line(n));
            }
            return Ok(self.phrase(not_at_end.as_ref()));
        }
        let mut text = String::new();
        if has_record {
            text = self.method.names.add("text");
            self.method.line(format!("String {text} = {read};"));
        } else if looks {
            self.method.line(format!("{read};"));
        }
        self.set_status(file)?;
        // [MF] The record area has also a record which another file has locked, for a declarative too (BKFHFHSHAFS010). Without a status and one
        // the program has ended.
        if can_lock && looks && self.fields.file_records[file].is_some() {
            self.method.open(&format!("if ({name}.isRecordLocked())"));
            self.set_record(file, None, &format!("{name}.lockedRecord()"), &[], true)?;
            self.method.close("");
        }
        // After a declarative the rest of the statement is left out.
        if declares {
            self.method.open(&format!("if (!{name}.declare())"));
        }
        let reach = 'rest: {
            if !has_record && not_at_end.is_none() && after.is_empty() {
                if !looks && at_end.is_none() {
                    self.method.line(format!("{read};"));
                }
                if at_end.is_some() {
                    let is_none = if looks { is_none_there } else { format!("{read} == null") };
                    self.method.open(&format!("if ({is_none})"));
                    self.phrase(at_end.as_ref());
                    self.method.close("");
                }
                break 'rest Reach::Yes;
            }
            let is_there = match (has_record, looks) {
                (true, _) => format!("{text} != null"),
                (false, true) => format!("{name}.status().startsWith(\"0\")"),
                (false, false) => format!("{read} != null"),
            };
            self.method.open(&format!("if ({is_there})"));
            if has_record {
                self.set_record(file, into.as_ref(), &text, &after, true)?;
            } else {
                after.iter().for_each(|n| self.method.line(n));
            }
            let first = self.phrase(not_at_end.as_ref());
            let mut reach = Reach::Yes;
            if at_end.is_some() {
                // With a FILE STATUS it can also be an error, which is neither.
                let other = if looks { format!(" else if ({is_none_there})") } else { " else".into() };
                self.method.close(&format!("{other} {{"));
                self.method.indent += 1;
                let start = self.method.lines.len();
                let second = self.phrase(at_end.as_ref());
                if self.method.lines.len() == start {
                    // Nothing is done at the end, as in AT END CONTINUE.
                    self.method.lines.pop();
                }
                if !looks {
                    reach = first.or(second);
                }
            }
            self.method.close("");
            reach
        };
        if declares {
            self.method.close("");
        }
        Ok(reach)
    }

    /// [MF] The phrase of a READ for locks, whether it waits by RETRYLOCK, and the RELATIVE KEY, at which a READ NEXT or PREVIOUS of a locked record looks: UFI037.
    fn locking_read(&mut self, file: FileId, by: Reading, lock: ReadLocking) -> Result<String> {
        let phrase = match lock.phrase {
            ReadLock::None => "NONE",
            ReadLock::NoLock => "NO_LOCK",
            ReadLock::Lock => "LOCK",
            ReadLock::Wait => "WAIT",
            ReadLock::Ignore => "IGNORE",
        };
        let mut out = match lock.waits() {
            Some(false) => format!("reading(CobolFile.ReadLock.{phrase}, true)."),
            _ if lock.phrase == ReadLock::None => String::new(),
            _ => format!("reading(CobolFile.ReadLock.{phrase})."),
        };
        if !matches!(by, Reading::Key(_)) {
            if let Some(number) = self.relative_key(file)? {
                let followed = self.followed_number(file, by)?.map_or(String::new(), |f| format!(", {f}"));
                out += &format!("relativeKey(() -> {number}{followed}).");
            }
        }
        Ok(out)
    }

    /// FDCLEAR: all of the record area gets the one byte of DEFAULTBYTE, unless the condition `unless` holds, which is
    /// that the WRITE left the area as it is (HRLHLHPDFC0E).
    pub(crate) fn clear_record(&mut self, file: FileId, pieces: &[(usize, Vec<u8>)], unless: Option<&str>, s: &Rc<Tree>) -> Result<()> {
        let size = self.ir.files[file].record.size;
        let [(0, bytes)] = pieces else { return unsupported(s) };
        if bytes.len() != size || bytes.windows(2).any(|w| w[0] != w[1]) {
            return unsupported(s);
        }
        let text = format!("{}.repeat({size})", quoted(&bytes[..1]));
        let Some(unless) = unless else { return self.set_record(file, None, &text, &[], false) };
        self.method.open(&format!("if ({})", unless.strip_prefix('!').map_or(format!("!{unless}"), str::to_string)));
        self.set_record(file, None, &text, &[], false)?;
        self.method.close("");
        Ok(())
    }

    /// What INTO does by the operations behind the one which reads. `None` without INTO.
    fn for_into(&self, operations: &[&'a Operation], file: FileId, s: &Rc<Tree>) -> Option<ForInto<'a>> {
        let f = &self.ir.files[file];
        let is_length = |p: &Place| f.length_read.as_ref().is_some_and(|l| l.area == p.area && l.address == p.address);
        let is_as_read = |p: &Place| matches!(p.cut.as_deref(), Some(cut) if matches!(&cut.count, Expression::Item(n) if is_length(n)));
        // The length is a number of the program itself: Java asks the file for it.
        let mut moves: Vec<&'a Operation> = operations.iter().copied().filter(|o| !matches!(o, Operation::Move { to, .. } if is_length(&to[0]))).collect();
        if moves.is_empty() {
            return None;
        }
        let sent = |o: &&'a Operation| match o {
            Operation::Move { from: Operand::Item(p), .. } if f.record.area == p.area && f.record.address == p.address => Some(p),
            _ => None,
        };
        let records: Vec<&'a Place> = moves.iter().filter_map(sent).collect();
        // Only this text, and no other which ends a run.
        let is_too_short = |o: &&'a Operation| matches!(o, Operation::Fail(text) if records.iter().any(|p| *text == undefined::message(&p.name, &f.name)));
        let too_short = moves.iter().position(|o| is_too_short(o)).map(|i| moves.remove(i)).and_then(|o| if let Operation::Fail(text) = o { Some(text.as_str()) } else { None });
        let short = match records[..] {
            [first, second] if is_as_read(first) && !is_as_read(second) => moves.iter().position(|o| sent(o).is_some()).map(|i| moves.remove(i)),
            _ => None,
        };
        Some(ForInto { s: s.clone(), too_short, short, moves })
    }

    /// What was read goes to the record, and to the item of INTO. `after` is
    /// done between them.
    /// `read`: it is what READ gave, which can be shorter than the area.
    fn set_record(&mut self, file: FileId, into: Option<&ForInto<'a>>, text: &str, after: &[String], read: bool) -> Result<()> {
        if let Some((area, _)) = self.record_area(file) {
            let line = format!("{area}.set({text});");
            let marks = self.read_to(file, &area);
            self.method.line(line);
            match marks {
                Some(m) => self.method.line(m),
                // [MF] HOSTFD: what is after a shorter record is undefined (HRLHLHPDFB02), UFI041.
                None if read && undefined::rest_in_doubt(&self.ir.files[file]) => {
                    let name = &self.fields.files[file];
                    let of = crate::encoded::quoted_text(&self.ir.files[file].name);
                    self.method.line(format!("Cobol.readTo({area}, {name}.length(), {of}, {HOSTFD_REST});"));
                }
                // [MF] HOSTFD (HRCDRHCDIR8S): lines are followed by spaces, and FDCLEAR fills the area with its byte.
                None if self.ir.files[file].area_while_open => self.method.line(format!("Cobol.defines({area});")),
                None => {}
            }
        } else if let Some(record) = self.fields.file_records[file] {
            let place = self.place_of_item(record);
            self.note_numbers(&place);
            match self.put_bytes(&place, text) {
                Ok(code) => self.method.line(code + ";"),
                Err(e) => {
                    // What the MOVE of INTO refuses is told too, as a program which reads and then moves tells it.
                    if let Some(into) = into {
                        let saved = self.method.lines.len();
                        if let Err(also) = self.into(file, into, text) {
                            self.fail(also);
                        }
                        self.method.lines.truncate(saved);
                    }
                    return Err(e);
                }
            }
        }
        // A shorter record whose rest is not followed ends the program
        // (`cobaltite_ir::undefined::refused_short`).
        if let Some(refused) = read.then(|| undefined::refused_short(&self.ir.rules, &self.ir.files[file])).flatten() {
            let name = &self.fields.files[file];
            let size = self.ir.files[file].record.size;
            self.method.line(format!("Cobol.shortRead({name}.length(), {size}, {});", crate::encoded::quoted_text(&refused)));
        }
        after.iter().for_each(|n| self.method.line(n));
        if let Some(into) = into {
            self.into(file, into, text)?;
        }
        Ok(())
    }

    /// The moves of INTO, after the record has its characters.
    fn into(&mut self, file: FileId, into: &ForInto<'a>, text: &str) -> Result<()> {
        let name = self.fields.files[file].clone();
        let record = self.ir.files[file].record.clone();
        let is_record = |o: &Operand| matches!(o, Operand::Item(p) if p.area == record.area && p.address == record.address);
        let all: Vec<&'a Operation> = into.short.iter().copied().chain(into.moves.iter().copied()).collect();
        let sender = all.iter().rev().find_map(|o| match o {
            Operation::Move { from: Operand::Item(p), to } if is_record(&Operand::Item(p.clone())) => Some((p, &to[0])),
            _ => None,
        });
        if let Some((from, to)) = sender {
            // What is not there because the record is too short is asked first, then what the item needs, as `run` has it.
            if let Some(text) = into.too_short {
                self.method.line(format!("Cobol.shortRead({name}.length(), {}, {});", from.size, crate::encoded::quoted_text(text)));
            }
            for o in &all {
                if let Operation::Move { from, to } = o {
                    self.reach_of_operands([from])?;
                    self.reach_of_places([&to[0]])?;
                    break;
                }
            }
            if into.short.is_none() {
                self.record_defined(file, from)?;
            }
            for line in self.into_checks(to)? {
                self.method.line(line);
            }
        }
        if let Some(short) = into.short {
            let size = match sender {
                Some((p, _)) if p.cut.is_some() || p.slides.is_some() => self.length_now(p)?,
                Some((p, _)) => p.size.to_string(),
                None => record.size.to_string(),
            };
            self.method.open(&format!("if ({name}.length() < {size})"));
            self.moves_of_into(&[short], &into.s, |t, from, to| t.sends_record(file, from, to, text, &into.s))?;
            self.method.close(" else {");
            self.method.indent += 1;
        }
        self.moves_of_into(&into.moves, &into.s, |t, from, to| t.sends_record(file, from, to, text, &into.s))?;
        if into.short.is_some() {
            self.method.close("");
        }
        Ok(())
    }

    /// [MF] HOSTFD: before a value is moved which is the record: what is behind a shorter one is not to be used (UFI041). `undefined_before` leaves the
    /// sender to this place, as nothing is read there.
    fn record_defined(&mut self, file: FileId, from: &Place) -> Result<()> {
        if from.cut.is_none() && undefined::rest_in_doubt(&self.ir.files[file]) {
            for line in self.defined_places(&[from], Form::Before)? {
                self.method.line(line);
            }
        }
        Ok(())
    }

    /// Writes the move of INTO, if it sends the characters of the record: they are what was read, as the record need not have a field. A value is moved
    /// from its item, as by any MOVE (`false`).
    fn sends_record(&mut self, file: FileId, from: &'a Operand, to: &'a Place, text: &str, s: &Rc<Tree>) -> Result<bool> {
        let record = &self.ir.files[file].record;
        let Operand::Item(p) = from else { return Ok(false) };
        let is_as_read = self.ir.files[file].length_read.as_ref().is_some_and(|l| matches!(p.cut.as_deref(), Some(cut) if matches!(&cut.count, Expression::Item(n) if n.area == l.area && n.address == l.address)));
        // An item with an OCCURS DEPENDING ON has its own length: it goes as the written MOVE has it.
        let has_text = is_as_read
            || p.cut.is_none() && p.slides.is_none() && (matches!(&*p.kind, Kind::Text | Kind::RightText) || p.item.is_none_or(|i| p.size != size_of(&self.program.items[i])));
        if p.area != record.area || p.address != record.address || !has_text {
            return Ok(false);
        }
        let (area, name) = (record.size, self.fields.files[file].clone());
        // [MF] HOST-NUMMOVE: of a number whose bytes go to a group, as `operation` has it for a MOVE.
        if !is_as_read {
            if let Some(guard) = self.host_num_move_guard(from, s)? {
                self.method.line(guard);
            }
        }
        // A record can be longer than what INTO sends of it. A sender with a table in it has its own length.
        let size = if is_as_read || p.cut.is_none() { p.size } else { area };
        let length = is_as_read.then(|| format!("Math.min({name}.length(), {size})"));
        let text = match &length {
            // Exactly what was read.
            Some(length) => {
                let read = format!("{name}.whole({text}).substring(0, {length})");
                Text { code: format!("Cobol.strip({read})"), varies: true, ..Text::known(read, size) }
            }
            // Only as many occurrences as the record says.
            None if p.cut.is_some() => self.text_of(p)?,
            None if size < area => Text::of(format!("Cobol.left({text}, {size})"), size),
            None => Text::of(text.to_string(), size),
        };
        let text = self.read_into(from, to, text, length)?;
        // A number is made of the characters which national ones stand for; `moved` takes it from an item.
        let is_number = number_of(to).is_some() || to.kind.numeric_editing().is_some();
        let code = if p.kind.is_national() && is_number {
            let narrow = format!("Cobol.narrow({})", text.full);
            self.moved_text(Text { code: format!("Cobol.strip({narrow})"), varies: true, ..Text::known(narrow, size / 2) }, to)?
        } else {
            self.moved_from_text(from, to, text)?
        };
        self.method.line(code + ";");
        Ok(true)
    }

    /// An item which is not in a table.
    pub fn place_of_item(&self, item: ItemId) -> Place {
        let i = &self.program.items[item];
        let kind = self.format(item).map_or(Kind::Text, Format::kind);
        Place {
            name: i.name.clone().unwrap_or_default(),
            area: Area::Own,
            size: size_of(i),
            kind: Rc::new(kind),
            item: Some(item),
            ..self.ir.return_code.clone()
        }
    }

    /// WRITE, REWRITE and RELEASE.
    pub fn write(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let mut from = None;
        // FDCLEAR of Micro Focus: the record area gets these bytes after the WRITE.
        let clear = self.operations(s).iter().find_map(|o| match o {
            Operation::Fill { pieces, .. } => Some(pieces.clone()),
            _ => None,
        });
        let is_guard = |o: &Operation, text: &str| matches!(o, Operation::Move { from: Operand::Item(p), .. } if text == no_valid_number(&p.name));
        let all = self.operations(s);
        for &o in &all {
            #[allow(clippy::wildcard_enum_match_arm, reason = "What WRITE, REWRITE and RELEASE do not have is refused.")]
            let (file, record) = match o {
                // The guard of HOST-NUMMOVE is written with the move, as in `move_statement`.
                Operation::Fail(text) if all.iter().any(|o| is_guard(o, text)) => continue,
                // [GC] The number of a function.
                Operation::Compute { .. } => {
                    self.declare_number_for_return_code(o)?;
                    self.operation(o, s)?;
                    continue;
                }
                Operation::Move { from: f, to } => {
                    if let Some(guard) = self.host_num_move_guard(f, s)? {
                        self.method.line(guard);
                    }
                    self.declare_number_for_return_code(o)?;
                    if to[0].item.is_some_and(|i| self.fields.passing.contains(&i)) {
                        from = Some(f);
                    } else {
                        self.move_to_all(f, &to[..1])?;
                        // The record gets the marks of the undefined bytes which FROM moves, before it is written.
                        if self.carry(o, 0)? {
                            self.method.line("Cobol.carried();");
                            // WRITE and REWRITE look at what they write of it (`writing`). RELEASE takes all of the record.
                            if all.iter().any(|o| matches!(o, Operation::Release { .. })) {
                                for line in self.defined_places(&[&to[0]], Form::Before)? {
                                    self.method.line(line);
                                }
                            }
                        }
                    }
                    continue;
                }
                Operation::Write { file, record, .. }
                | Operation::Rewrite { file, record, .. }
                | Operation::Release { file, record } => (*file, record),
                Operation::Fill { .. } if clear.is_some() => continue,
                _ => return unsupported(s),
            };
            let mut text = match from {
                Some(f) => self.text(f, record.size)?,
                None => self.bytes_of(record)?,
            };
            if text.size > record.size {
                let size = record.size;
                self.note(format!("{} has room for {size} of {} characters", record.name, text.size));
                text = Text::of(format!("Cobol.left({}, {size})", text.code), size);
            }
            let description = &self.ir.files[file];
            // It is the start of the storage, whichever record is named.
            let length = match &description.length {
                Some(place) => {
                    text = self.area_text(file)?;
                    let n = self.number(&Expression::Item(place.clone()))?;
                    let is_large = n.max > record.size as u128;
                    let code = if n.kind == Type::Big { format!("{}.longValue()", n.primary()) } else { n.code };
                    let (size, largest) = (record.size, description.record.size);
                    match o {
                        Operation::Release { .. } => format!("withLength({code})."),
                        _ if !self.ir.rules.cuts_lengths => format!("withLength({code})."),
                        // Only WRITE cuts any length, and in a sequential file
                        // REWRITE needs that of the record.
                        Operation::Rewrite { .. } if description.keyed.is_none() => format!("withLength({code}, {size})."),
                        Operation::Rewrite { .. } if size < largest && is_large => {
                            format!("withLength({code} > {largest} ? {code} : Math.min({code}, {size})).")
                        }
                        Operation::Write { .. } if is_large => format!("withLength(Math.min({code}, {size}))."),
                        _ => format!("withLength({code})."),
                    }
                }
                None if self.has_whole_area(description) => {
                    let size = self.length_now(record)?;
                    text = self.area_text(file)?;
                    if description.is_for_sort { String::new() } else { format!("withLength({size}).") }
                }
                None if !matches!(o, Operation::Release { .. }) && self.writes_whole_area(description, record) => {
                    // The text of the area does not look at the number of occurrences, which ends the run if the table cannot have it.
                    if let Some(cut) = &record.cut {
                        self.check_counts(&record.name, cut)?;
                    }
                    text = self.area_text(file)?;
                    String::new()
                }
                // Those of a file whose records have one length are all of its area.
                None => match &record.cut {
                    Some(cut) if self.can_be_too_short(description, record, cut) && !matches!(o, Operation::Release { .. }) => {
                        format!("tooShort({} < {}).", self.length_after(0, record, cut)?, description.smallest)
                    }
                    _ => String::new(),
                },
            };
            // Only those which are in the record itself say how long it is.
            let is_short = text.size < record.size || (text.varies && from.is_some());
            // The file itself adds the spaces if all records have them.
            let printed = if matches!(o, Operation::Write { .. }) { self.printed_elsewhere(file) } else { None };
            let code = match description.organization {
                _ if !length.is_empty() || printed.is_some() => text.full,
                Organization::Lines | Organization::Fixed => text.code,
                _ if is_short => format!("Cobol.pad({}, {})", text.code, record.size),
                _ => text.full,
            };
            // [MF] The record area alone: what is written where no WRITE of the file has ADVANCING. A record which is shorter, or can be, has the
            // rest of the area behind it (`connection::record_bytes`).
            let is_printed = description.organization == Organization::Print || matches!(printed, Some(Elsewhere::WholeArea));
            let is_alone = matches!(o, Operation::Write { advance: None, .. }) && is_printed && self.plain_record(file) == PlainRecord::WholeArea;
            let has_rest = record.size < description.record.size || record.cut.is_some();
            let whole = if is_alone && has_rest { self.area_text(file)?.full + ", " } else { String::new() };
            if let Some(Elsewhere::NextLine(text)) = &printed {
                self.method.line(format!("Cobol.noted({});", crate::encoded::quoted_text(text)));
            }
            let lines = match o {
                Operation::Write { advance, .. } => self.next_page(file, advance.as_ref())?,
                _ => None,
            };
            let call = match o {
                Operation::Write { advance: Some(a), before, .. } => {
                    let when = if *before { "Before" } else { "After" };
                    match a {
                        Advance::Page => format!("write{when}Page({code})"),
                        Advance::Lines(n) => {
                            let lines = match lines {
                                Some(lines) => lines,
                                None => self.integer(n)?.code,
                            };
                            // [MF] For 0 lines, and for more than 1 on Windows, the file asks at the point when it happens.
                            match *before && description.organization == Organization::Lines {
                                true => format!("writeBefore({lines}, {code}, new String[] {{{}}})", self.decided_point("UFI042")),
                                false => format!("write{when}({lines}, {code})"),
                            }
                        }
                    }
                }
                Operation::Write { .. } if is_alone => match printed {
                    // Elsewhere than on disk the file asks at the point when it happens.
                    Some(_) => format!("writeWhole({whole}{code}, new String[] {{{}}})", self.decided_point("UFI052")),
                    None => format!("writeWhole({whole}{code})"),
                },
                Operation::Write { .. } if description.organization == Organization::Print && description.plain_write == PlainRecord::Alone => {
                    format!("writeOnLine({code})")
                }
                Operation::Write { .. } => format!("write({code})"),
                Operation::Release { .. } => format!("add({code})"),
                _ => format!("rewrite({code})"),
            };
            let length = match o {
                Operation::Write { .. } | Operation::Rewrite { .. } => format!("{length}{}", self.writing(record)?),
                _ => length,
            };
            if self.ir.files[file].keyed.is_some() {
                return self.write_by_key(s, o, &length, &call, clear.as_deref());
            }
            let name = self.fields.files[file].clone();
            self.method.line(format!("{name}.{}{length}{call};", self.declaring(file)));
            if let Some(pieces) = &clear {
                let goes_on = self.ir.files[file].status.is_some() || self.declares(file);
                let kept = format!("{name}.leavesRecordArea()");
                self.clear_record(file, pieces, goes_on.then_some(kept.as_str()), s)?;
            }
            self.set_status(file)?;
            let (at_end, not_at_end) = (body(s, "atEndOfPage"), body(s, "notAtEndOfPage"));
            if at_end.is_some() || not_at_end.is_some() {
                self.end_of_page(file, at_end.as_ref(), not_at_end.as_ref());
            } else if self.declares(file) {
                self.method.line(format!("{name}.declare();"));
            }
        }
        Ok(Reach::Yes)
    }

    /// The phrases END-OF-PAGE and NOT END-OF-PAGE. After another error, or a
    /// declarative, there is neither of them.
    fn end_of_page(&mut self, file: FileId, at_end: Option<&Rc<Tree>>, not_at_end: Option<&Rc<Tree>>) {
        let name = self.fields.files[file].clone();
        let declares = self.declares(file);
        if declares {
            self.method.open(&format!("if (!{name}.declare())"));
        }
        self.method.open(&format!("if ({name}.isAtEndOfPage())"));
        self.phrase(at_end);
        if not_at_end.is_some() {
            self.method.close(&format!(" else if ({name}.status().startsWith(\"0\")) {{"));
            self.method.indent += 1;
            self.phrase(not_at_end);
        }
        self.method.close("");
        if declares {
            self.method.close("");
        }
    }

    /// For a group which is set from any characters.
    pub fn note_numbers(&mut self, to: &Place) {
        if number_of(to).is_none() && to.item.is_some_and(|i| self.has_numbers(i)) {
            self.note(format!(
                "there are numbers in {}: spaces in them become zeros here, and anything else which is not a number ends the program",
                to.name
            ));
        }
    }
}

/// The code of a point, whether it is accepted, and the text, as `policy` decides it when the program is translated.
pub(crate) fn decision(code: &str, policy: &cobaltite_rules::unspecified::Policy) -> [String; 3] {
    use cobaltite_rules::unspecified::{registry, Decision};
    let (is_accepted, text) = match registry().decide(code, policy) {
        Decision::Accept { notice, .. } => ("accept", notice.text),
        Decision::Refuse(r) => ("refuse", r.text),
    };
    [code.to_string(), is_accepted.to_string(), text]
}

/// The same as three strings of Java.
fn decided_by(code: &str, policy: &cobaltite_rules::unspecified::Policy) -> String {
    let [code, is_accepted, text] = decision(code, policy);
    format!("\"{code}\", \"{is_accepted}\", {}", crate::encoded::quoted_text(&text))
}

/// Whether some program of the run has a packed item with a half byte which no digit uses.
fn has_unused_half(world: &crate::calls::World) -> bool {
    world.all.iter().any(|(p, _)| crate::unused_half::has_item(p))
}

fn keeps_sign_of_zero(program: &cobaltite_ir::Program) -> bool {
    program.rules.sign_of_zero != cobaltite_rules::SignOfZero::Dropped
}

/// What the program decides at the points of its numbers, as two arrays of Java: UAR020 for Micro Focus and UAR027 for the others; UAR022
/// where an edited item can show a zero as negative, else null.
fn points_of_numbers(program: &cobaltite_ir::Program) -> (String, String) {
    let decided = |code| format!("new String[] {{{}}}", decided_by(code, &program.unspecified));
    let is_mf = program.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus;
    let is_edited = program.rules.sign_of_zero == cobaltite_rules::SignOfZero::Kept;
    (decided(if is_mf { "UAR020" } else { "UAR027" }), if is_edited { decided("UAR022") } else { "null".into() })
}

/// The statement with which a program takes its own decisions at those points, and the end of the block around the
/// others, if some program of the run decides otherwise: the policy is that of the source file of the statement.
pub(crate) fn takes_points_of_numbers(world: &crate::calls::World, id: usize) -> Option<(String, [String; 3])> {
    let is_mf = world.all.iter().any(|(_, l)| l.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus);
    let has_point = is_mf || world.all.iter().any(|(p, l)| matches!(l.unused_half, UnusedHalf::NotTold | UnusedHalf::Numeric) && crate::unused_half::has_item(p));
    // Those which keep the sign of a zero, and those which do not.
    let has_point = has_point || world.all.iter().any(|(_, l)| keeps_sign_of_zero(l));
    let own = points_of_numbers(world.all[id].1);
    let keeps = keeps_sign_of_zero(world.all[id].1);
    if !has_point || world.all.iter().all(|(_, l)| points_of_numbers(l) == own && keeps_sign_of_zero(l) == keeps) {
        return None;
    }
    let after = ["        } finally {".into(), "            Cobol.pointsOfNumbersAgain(numbers$);".into(), "        }".into()];
    Some((format!("        String[][] numbers$ = Cobol.pointsOfNumbers({}, {}, {keeps});", own.0, own.1), after))
}

/// The method which reads the file handler configuration file, see [`handler_method`].
pub(crate) const READ_HANDLER_FILE: &str = "readHandlerFile";

/// The first program which is in no other: its class has [`handler_method`] for all.
fn has_handler_method(world: &crate::calls::World, id: usize) -> bool {
    let is_program = |i: usize| world.parents[i].is_none() && matches!(world.all[i].1.unit, cobaltite_ir::Unit::Program);
    is_program(id) && !(0..id).any(is_program)
}

/// The class with that method, if `id` is a program and some program of the run has the rules for the file.
fn handler_class<'w>(world: &'w crate::calls::World, id: usize) -> Option<&'w str> {
    let reads = world.all.iter().any(|(_, l)| l.rules.reads_configuration) && matches!(world.all[id].1.unit, cobaltite_ir::Unit::Program);
    (0..world.all.len()).find(|&i| reads && has_handler_method(world, i)).map(|i| world.classes[i].as_str())
}

/// [MF] The call of that method for the program `id`, if its rules have the file: with `starts` where a run surely starts with it, which reads the
/// file anew.
pub(crate) fn reads_handler_file(world: &crate::calls::World, id: usize, starts: bool) -> Option<String> {
    let first = &world.all[id].1;
    let class = handler_class(world, id).filter(|_| first.rules.reads_configuration)?;
    Some(format!("{class}.{READ_HANDLER_FILE}({}, {starts});", crate::procedures::on_windows(first.windows)))
}

/// A run which starts with the program `id`, of other rules, does not read the file, nor do the programs which it calls: the statement before
/// those of its `run`, and the end of the block around them.
pub(crate) fn reads_no_handler_file(world: &crate::calls::World, id: usize) -> Option<(String, [String; 3])> {
    let class = handler_class(world, id).filter(|_| !world.all[id].1.rules.reads_configuration)?;
    let after = ["        } finally {".into(), format!("            if (isFirst$) Cobol.HANDLED.remove(\"{class}\");"), "        }".into()];
    Some((format!("        boolean isFirst$ = Cobol.HANDLED.add(\"{class}\");"), after))
}

/// [MF] The method which reads the file handler configuration file when the run starts, and refuses it for the files which some statement
/// of the programs opens, before anything runs (HRFLRHEXFH15, HRFLRHEXFH1C, HRFLRHEXFH26, GUID-D5474B13). A program which Java code starts without a main
/// calls it too, and one which another program called finds that the files were checked. It is once in the classes, with the files of all programs:
/// those of another translation have their own.
pub(crate) fn handler_method(world: &crate::calls::World, id: usize) -> Vec<String> {
    use cobaltite_runtime::handler::{Directive, FileKind, KeyCheck, LINES_OF_RM};
    if !has_handler_method(world, id) || !world.all.iter().any(|(_, l)| l.rules.reads_configuration) {
        return Vec::new();
    }
    let mut out = vec![
        String::new(),
        "    /** [MF] Reads the file handler configuration file and checks the files of these programs, before the first statement of a run. */".into(),
        format!("    static void {READ_HANDLER_FILE}(Boolean onWindows, boolean starts) {{"),
        format!("        if (!starts && Cobol.HANDLED.contains(\"{}\")) {{", world.classes[id]),
        "            return;".into(),
        "        }".into(),
        "        Cobol.handlerConfiguration(onWindows);".into(),
    ];
    // `Program::parent` counts from the first program of its source, `parents` from that of all.
    let programs: Vec<&cobaltite_ir::Program> = world.all.iter().map(|(_, l)| *l).collect();
    let files = cobaltite_ir::handled_files(&programs, &world.parents);
    if !files.is_empty() {
        out.push("        KeyedFile.refusedByHandler(".into());
    }
    for (i, f) in files.iter().enumerate() {
        let p = programs[f.program];
        let directive = match f.directive {
            Directive::None => "NONE",
            Directive::Loses => "LOSES",
            Directive::IsZero => "IS_ZERO",
            Directive::Untold => "UNTOLD",
            Directive::Wins => "WINS",
        };
        let key_check = match f.key_check {
            KeyCheck::Same => "SAME",
            KeyCheck::Untold => "UNTOLD",
            KeyCheck::Wins => "WINS",
        };
        let kind = match f.kind {
            FileKind::Fixed => "FIXED",
            FileKind::Varying => "VARYING",
            FileKind::Lines => "LINES",
            FileKind::Printed => "PRINTED",
            FileKind::Relative => "RELATIVE",
            FileKind::Indexed => "INDEXED",
        };
        let is_indexed = f.kind == FileKind::Indexed;
        let point = |is_asked: bool, code: &str| if is_asked { format!("new String[] {{{}}}", decided_by(code, &p.unspecified)) } else { "null".into() };
        out.push(format!(
            "            new KeyedFile.Handled({}, KeyedFile.FileKind.{kind}, {}, KeyedFile.Directive.{directive}, {}, KeyedFile.KeyCheck.{key_check}, {}){}",
            crate::encoded::quoted_text(&p.files[f.file].name),
            point(matches!(f.kind, FileKind::Lines | FileKind::Printed), LINES_OF_RM),
            point(is_indexed && f.directive == Directive::Untold, "UFI050"),
            point(is_indexed && f.key_check == KeyCheck::Untold, "UFI051"),
            if i + 1 < files.len() { "," } else { ");" }
        ));
    }
    out.push(format!("        Cobol.HANDLED.add(\"{}\");", world.classes[id]));
    out.push("    }".into());
    out
}

#[cfg(test)]
mod tests {
    /// A program with an EXTERNAL file decides all that its object can ask for: a code which is asked and not here would end the run.
    #[test]
    fn points_of_objects_are_those_which_the_runtime_asks_for() {
        let sources = [include_str!("CobolFile.java"), include_str!("KeyedFile.java")].concat();
        let asked: std::collections::BTreeSet<&str> = sources.match_indices("\"U").filter(|(at, _)| ["UFI", "URR"].contains(&&sources[at + 1..at + 4])).map(|(at, _)| &sources[at + 1..at + 7]).collect();
        assert_eq!(asked.into_iter().collect::<Vec<_>>(), super::POINTS_OF_OBJECTS);
    }
}

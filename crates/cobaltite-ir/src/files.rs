//! Files, and the statements for them.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::{FirstValue, RecordHeader, RecordLengths, VariableContents};
use cobaltite_runtime::files::{Mapping, PlainRecord};
use cobaltite_runtime::one_path::{Locking, Shares};
use cobaltite_runtime::record_locks::{Locks, ReadLock, ReadLocking, RecordLocks};
use cobaltite_runtime::{Number, Repr};
use cobaltite_semantics::assigned::{device_of, AssignedTo, Device, FileIdClause, OnlyAssigned};
use cobaltite_semantics::{Definition, ItemId, Outcome, Section, Target, Usage};

use crate::conditions::relation;
use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::{address_untold, Value};
use crate::statements::{part, Context};
use crate::syntax::{error, has_word, internal, nodes, only, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// The most bytes of the name of a file on Linux (NAME_MAX) and characters on Windows, the "maximum length the operating
/// system allows" of ASSIGN-PRINTER (sej1742953123279).
const LONGEST_FILE_NAME: usize = 255;
/// What the lines and pages of a printer depend on: WRITE with ADVANCING, and LINAGE.
const RULES_OF_LINES: [&str; 2] = ["run.files.write-without-advancing", "run.files.lines-of-page"];

/// What can only be told when all statements are known. `rewrites_lines`: lines can be opened
/// I-O, as GnuCOBOL and Micro Focus have it.
pub(crate) fn wrong_files<'a>(blocks: &[Block], files: impl Fn(FileId) -> Option<&'a File>, rewrites_lines: bool) -> Vec<Error> {
    let mut errors = Vec::new();
    for (operation, at) in blocks.iter().flat_map(|b| &b.operations) {
        let (file, mode) = match operation {
            Operation::Open { file, mode, .. } => (file, mode),
            Operation::SortUsing { from, .. } => (from, &OpenMode::Input),
            Operation::SortGiving { to, .. } => (to, &OpenMode::Output),
            _ => continue,
        };
        let Some(f) = files(*file) else { continue };
        let text = match (f.organization, mode) {
            (Organization::Print, _) if matches!(operation, Operation::SortGiving { .. }) => {
                match () {
                    _ if f.linage.is_some() => "GIVING for a file with LINAGE",
                    _ if f.has_reports => "GIVING for a file with reports",
                    _ => "GIVING for a file which is written with ADVANCING",
                }
            }
            (Organization::Print, OpenMode::Input | OpenMode::Both) if f.linage.is_some() => "reading a file with LINAGE",
            (Organization::Print, OpenMode::Input | OpenMode::Both) if f.has_reports => "reading a file with reports",
            (Organization::Print, OpenMode::Input | OpenMode::Both) => "reading a file which is written with ADVANCING",
            (Organization::Lines, OpenMode::Both) if !rewrites_lines => "I-O for a file which is LINE SEQUENTIAL",
            // "Printer sequential files should not be opened for INPUT or I/O" (fhorgs of Net Express 3.1).
            (Organization::LineAdvancing, OpenMode::Input | OpenMode::Both) => "reading a line advancing file, which is for a printer",
            (Organization::LineAdvancing, _) if matches!(operation, Operation::SortGiving { .. }) => "GIVING for a line advancing file",
            _ if *mode == OpenMode::Extend && f.keyed.as_ref().is_some_and(|k| k.access != Access::Sequential) => {
                "EXTEND if the ACCESS MODE is not SEQUENTIAL"
            }
            _ => continue,
        };
        errors.push(Error { position: at.clone(), text: format!("not supported: {text}") });
    }
    errors
}

/// The place as a group, whose characters a MOVE takes as they are. One with JUSTIFIED stays so: a group move is one of characters to characters, and is
/// "aligned at the rightmost character position" there (Enterprise COBOL 6.5 Language Reference, pp. 203 and 418; HRLHLHPDFA02; X3.23-1985 IV-17, VI-105).
fn as_group(place: Place) -> Place {
    match *place.kind {
        Kind::RightText => place,
        _ => Place { kind: Rc::new(Kind::Text), ..place },
    }
}

/// Whether the file has lines, which end with spaces instead of having a length.
fn has_lines(file: &File) -> bool {
    matches!(file.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing)
}

/// What INTO sends.
enum Sent {
    /// Characters, also those of a group, as many as were read.
    Characters(Place),
    /// Characters or a group whose description has an OCCURS DEPENDING ON: as many as were read (`short`), or as its
    /// description has (`described`), whichever is shorter.
    CharactersByLength { short: Place, described: Place },
    /// The item, whole. `bytes`: what is sent instead where the record is shorter: characters, or a value if the receiver takes the bytes as they
    /// are. Without them a shorter record has no value.
    Item { item: Place, bytes: Option<Place> },
}

/// Where the number is by which a place of [`Sent`] is cut.
fn length_of_cut(p: &Place) -> Option<&Place> {
    match &p.cut.as_deref()?.count {
        Expression::Item(length) => Some(length),
        _ => None,
    }
}

fn is_at(a: &Place, b: &Place) -> bool {
    a.area == b.area && a.address == b.address
}

fn has_duplicates(key: &Tree) -> bool {
    // SUPPRESS can be before or behind it.
    let suppressed = key.child_named("suppressClause").map(|s| format!(" {}", upper(&s)));
    let text = suppressed.map_or_else(|| upper(key), |s| upper(key).replacen(&s, "", 1));
    text.ends_with(" DUPLICATES") && !text.ends_with(" NO DUPLICATES")
}

/// How many characters the RECORD clause says that records have, at least and at most; either can be left out. `CONTAINS n` is the most.
#[derive(Clone, Copy, Default)]
struct RecordNumbers {
    from: Option<usize>,
    to: Option<usize>,
}

/// [MF] Where RDW has the length of a record which was read: "4 バイトのレコード長フィールドが、そのファイルのレコード領域の直前に割り当てられます ...
/// このレコード領域の先頭 2 バイトに格納されます", for "可変長順編成ファイルから読み込まれたレコード" (HRCDRHCDIR95). Its number is that of the
/// `PIC 9(4) COMP` of the example. An EXTERNAL file has none here, as its record area is that of other programs too.
fn record_word_of(file: &File) -> Option<Place> {
    let varies = matches!(file.organization, Organization::Varying | Organization::Counted | Organization::Headed);
    let address = file.record.address.checked_sub(RECORD_WORD).filter(|_| varies && !file.is_for_sort && file.record.area == Area::Own)?;
    let kind = Rc::new(Kind::Number(Number { repr: Repr::WholeBinary, signed: false, ..Number::counter(4) }));
    Some(Place { kind, ..crate::lower::hidden("(length of the record, by RDW)", address, 4) })
}

impl Lowerer<'_> {
    /// The length of the longest record as the RECORD clause has it, which can be
    /// more than any record description has. 0 if it has none.
    pub fn longest_by_clause(&self, file: FileId) -> usize {
        self.numbers_of_clause(file).to.unwrap_or(0)
    }

    /// Those of a file without a RECORD clause, or with one that [`Self::describe_file`] refuses, are none.
    fn numbers_of_clause(&self, file: FileId) -> RecordNumbers {
        let file = &self.program.files[file];
        let clause = file.description.as_ref().and_then(|d| d.child_named("recordClause"));
        clause.and_then(|c| self.record_numbers(&c, &file.name).ok()).unwrap_or_default()
    }

    /// The numbers of a RECORD clause of the file `name`, literals and constants alike.
    fn record_numbers(&self, clause: &Tree, name: &str) -> Result<RecordNumbers> {
        let mut numbers = RecordNumbers::default();
        let varying = clause.child_named("recordIsVaryingClause");
        let Some(phrase) = varying.clone().or_else(|| clause.child_named("recordContainsClause")) else { return unsupported(clause) };
        let mut is_behind_to = false;
        for c in phrase.children() {
            if c.token().is_some_and(|t| t.text().eq_ignore_ascii_case("TO")) {
                is_behind_to = true;
            } else if c.is_node_named("integer") {
                let number = Some(self.integer_in_clause(&c, &format!("the RECORD clause of {name}"), "this entry")?);
                if is_behind_to { numbers.to = number } else { numbers.from = number }
            }
        }
        if varying.is_none() && numbers.to.is_none() {
            (numbers.from, numbers.to) = (None, numbers.from);
        }
        Ok(numbers)
    }

    pub fn describe_files(&mut self) {
        for i in 0..self.program.files.len() {
            // One for reports does not need records.
            let has_reports = self.program.files[i].description.as_ref().is_some_and(|d| d.has_child("reportClause"));
            let instead = (has_reports && self.program.files[i].records.is_empty())
                .then(|| {
                    let RecordNumbers { from, to } = self.numbers_of_clause(i);
                    self.temporary("(record of a report)", to.or(from).unwrap_or(1).max(1), crate::lower::Lifetime::Program)
                });
            let file = self.describe_linage(i).and_then(|linage| self.describe_file(i, linage, instead));
            let mut file = file.map_err(|e| self.fail(e)).ok();
            // INTO moves only what was read where the rest is not spaces. Where it is
            // undefined any record can be shorter, also one of a file of records of
            // one length; lines are always followed by spaces. [MF] With HOSTFD it is
            // undefined too (UFI041). With RECORD VARYING the spaces are not a part of
            // the record either: "The size of the current record is determined by rules
            // specified for the RECORD clause" (HRLHLHPDFB04; X3.23-1985 VII-45).
            let has_rest = |f: &File| match self.rules.rest_of_area {
                RestOfArea::Spaces => {
                    let is_sized = || cobaltite_semantics::into::is_group_move_by_clause(&self.program.files[i], self.rules.into_with_varying, has_lines(f));
                    crate::undefined::rest_in_doubt(f) || f.smallest != f.record.size && is_sized()
                }
                RestOfArea::Kept => f.smallest != f.record.size,
                RestOfArea::Undefined => !has_lines(f),
            };
            if let Some(f) = file.as_mut().filter(|f| !f.is_for_sort && has_rest(f)) {
                f.length_read = Some(self.counter("(length of the record)", 9, crate::lower::Lifetime::Program));
            }
            if let Some(f) = file.as_mut().filter(|_| self.program.has_record_words(i)) {
                f.record_word = record_word_of(f);
            }
            self.files.push(file);
        }
    }

    fn describe_linage(&mut self, id: FileId) -> Result<Option<Linage>> {
        let description = self.program.files[id].description.as_ref();
        let Some(clause) = description.and_then(|d| d.child_named("linageClause")) else { return Ok(None) };
        self.needs_all(&RULES_OF_LINES, "LINAGE", &clause)?;
        let number = |l: &Self, n: &Rc<Tree>| match n.name().unwrap_or_default() {
            "dataName" => Ok(Expression::Item(l.number_of_bytes(n)?)),
            _ => l.number_of(l.number_value(n)?, n),
        };
        let Some(first) = nodes(&clause).into_iter().next() else { return unsupported(&clause) };
        let lines = number(self, &first)?;
        let phrase = |name: &str| clause.child_named(name).map(|p| number(self, &only(&p)?)).transpose();
        let (footing, top, bottom) = (phrase("footingClause")?, phrase("linesAtTopClause")?, phrase("linesAtBottomClause")?);
        let zero = || Expression::Number(Decimal::ZERO);
        let counter = match &lines {
            _ if self.rules.pages_have_whole_lines => {
                let number = Number { repr: Repr::Integer { is_little: self.rules.is_little_endian }, signed: false, ..Number::counter(10) };
                Place { kind: Rc::new(Kind::Number(number)), ..self.counter("LINAGE-COUNTER", 10, crate::lower::Lifetime::Program) }
            }
            Expression::Item(p) => {
                let place = self.temporary("LINAGE-COUNTER", p.size, crate::lower::Lifetime::Program);
                Place { kind: p.kind.clone(), ..place }
            }
            _ => {
                let place = self.counter("LINAGE-COUNTER", text_of(&first).trim().len() as u32, crate::lower::Lifetime::Program);
                let Kind::Number(n) = *place.kind else { unreachable!("is a counter") };
                Place { kind: Rc::new(Kind::Number(Number { repr: Repr::Binary, signed: false, ..n })), ..place }
            }
        };
        Ok(Some(Linage { lines, footing, top: top.unwrap_or_else(zero), bottom: bottom.unwrap_or_else(zero), counter }))
    }

    /// LINAGE-COUNTER, of the file whose name it has, or else of the only one.
    pub fn linage_counter(&self, node: &Rc<Tree>) -> Result<Place> {
        let file = match node.child_named("fileName") {
            Some(name) => match self.resolved(&name)? {
                Some(Target { program, definition: Definition::File(i) }) => Some((program, i)),
                _ => return error(&name, format!("{} is not a file", upper(&name))),
            },
            None => {
                let has_it = |l: &Self, i: &FileId| {
                    let f = l.program.files[*i].description.as_ref();
                    // [MF] The class initialization code uses the File Section of its class (17.4 of lrooxt in Object COBOL 4.1).
                    let is_of_class = self.is_class_initialization() && l.program.node.has_child("classDefinition");
                    let is_seen = l.id == self.id || is_of_class || f.is_some_and(|d| d.has_child("globalClause"));
                    is_seen && f.is_some_and(|d| d.has_child("linageClause"))
                };
                let all = |l: &Self| (0..l.program.files.len()).filter(|i| has_it(l, i)).map(|i| (l.id, i)).collect::<Vec<_>>();
                match self.outwards().map(all).find(|f| !f.is_empty()).as_deref() {
                    Some(&[one]) => Some(one),
                    Some(_) => return error(node, "LINAGE-COUNTER needs the name of a file here, as several have LINAGE"),
                    None => None,
                }
            }
        };
        let place = file.and_then(|(program, i)| {
            let (up, l) = self.around(program)?;
            let linage = l.files.get(i)?.as_ref()?.linage.as_ref()?;
            Some(self.seen(linage.counter.clone(), up))
        });
        place.map_or_else(|| error(node, "there is no LINAGE for this LINAGE-COUNTER"), Ok)
    }

    fn describe_file(&self, id: FileId, linage: Option<Linage>, instead: Option<Place>) -> Result<File> {
        let file = &self.program.files[id];
        let name = &file.name;
        // Every file depends on these, which RM/COBOL leaves unknown (rules/RM-run.toml).
        self.needs_all(&cobaltite_rules::FILE_RULES, &format!("the file {name}"), &file.name_node)?;
        let (Some(select), Some(description)) = (&file.select, &file.description) else {
            return error(&file.name_node, format!("{name} needs both a SELECT and an FD"));
        };
        let (mut assigned, mut organization, mut status) = (None, Organization::Fixed, None);
        let (mut access, mut is_indexed, mut is_relative) = (Access::Sequential, false, false);
        let (mut number, mut keys, mut is_optional, mut is_not_optional, mut delimiter) = (None, Vec::new(), false, false, None);
        let (mut locking, mut is_vsam_sequential, mut assigned_externally, mut device) = (None, false, false, None);
        let (mut lock_mode, mut sharing, mut is_told_record, mut is_binary) = (None, None, false, false);
        // [MF] DIALECT"RM", which alone has CODE-SET here and lets RECORD DELIMITER tell the organization (GUID-B364669E, GUID-C343BC7C).
        let is_rm_dialect = self.program.settings.rules.mf_is_dialect_of_rm(self.program.settings.mf_dialect);
        for c in nodes(select) {
            match c.name().unwrap_or_default() {
                "selectClause" => {
                    is_optional = upper(&c).starts_with("SELECT OPTIONAL ");
                    is_not_optional = upper(&c).starts_with("SELECT NOT OPTIONAL ");
                }
                // Nothing is kept in blocks here, and there are no tapes.
                "reserveClause" | "paddingClause" => {}
                "recordDelimiterClause" if self.rules.has_gnucobol_statuses || is_rm_dialect || self.program.settings.rules.mf_record_delimiter_disagrees() => delimiter = Some(c),
                "recordDelimiterClause" => {}
                // [MF] It is read as that of the FD; where both have it, the alphabet has to be the same (GUID-B364669E).
                "codeSetClause" if is_rm_dialect || self.program.settings.rules.mf_lacks_clauses_of_rm(self.program.settings.mf_dialect) => {
                    if !is_rm_dialect {
                        return error(
                            &c,
                            format!(
                                "not supported: {} in the SELECT of {name}, as CODE-SET is there only with DIALECT\"RM\" (GUID-B364669E, \
                                 sjz1742952238557): move it to the FD",
                                upper(&c)
                            ),
                        );
                    }
                    let alphabet = only(&c)?;
                    let other = nodes(description).into_iter().find(|d| d.is_node_named("codeSetClause")).map(|d| only(&d)).transpose()?;
                    if let Some(other) = other.filter(|o| upper(o) != upper(&alphabet)) {
                        return error(
                            &c,
                            format!(
                                "{} in the SELECT of {name}, and CODE-SET {} in its FD: they have to name the same alphabet (GUID-B364669E)",
                                upper(&c),
                                upper(&other)
                            ),
                        );
                    }
                    self.check_code_set(&alphabet)?;
                }
                "assignClause" => {
                    let word = upper(&c).rsplit(' ').next().unwrap_or_default().trim_matches(['\'', '"']).to_string();
                    is_vsam_sequential = cobaltite_runtime::files::is_vsam_sequential(&word);
                    device = self.program.device(&c).map(|(device, _)| device);
                    let (to, externally) = match self.program.named_by_file_id(file) {
                        Some(id) => (self.file_id(&id, name)?, false),
                        None => self.assigned(&c, select, name, file.is_sort_file)?,
                    };
                    (assigned, assigned_externally) = (Some(to), externally);
                }
                "organizationClause" => match upper(&c).trim_start_matches("ORGANIZATION ").trim_start_matches("IS ") {
                    "SEQUENTIAL" => {}
                    // [MF] "ORGANIZATION IS RECORD SEQUENTIAL": as SEQUENTIAL, but the directive SEQUENTIAL counts only for "ORGANIZATION
                    // IS SEQUENTIAL, without the qualifier LINE or RECORD" (fhform of Object COBOL 4.1, fhdfed of Net Express 3.0,
                    // BKFHFHORGSS004). cobc 3.2 has it too, and BINARY for the same (measured with -std default, mf and ibm).
                    "RECORD SEQUENTIAL" if self.program.settings.has_record_sequential() => is_told_record = true,
                    "BINARY SEQUENTIAL" | "RECORD BINARY SEQUENTIAL" if self.rules.has_gnucobol_statuses => {}
                    // [MF] "as if ORGANIZATION IS SEQUENTIAL", but "LINE SEQUENTIAL" with RM"ANSI" (HRLHLHDRMF01U904). With RM, and so with
                    // SEQUENTIAL"LINE", which it sets, it stays sequential (table of RM of the Compatibility Guide, compatibility-guide-102).
                    "BINARY SEQUENTIAL" if self.program.settings.has_binary_sequential() => {
                        if !self.program.settings.rules.mf_has_binary_sequential() {
                            return error(&c, format!("not supported: ORGANIZATION BINARY SEQUENTIAL of {name}, which came with level 4 (language level 2.0: compatibility-guide-102, language-reference-81)"));
                        }
                        (is_told_record, is_binary) = (true, true);
                        if self.program.settings.rm == Some(true) && !file.is_sort_file {
                            self.needs("run.files.line-sequential", &c)?;
                            organization = Organization::Lines;
                        }
                    }
                    "LINE SEQUENTIAL" => {
                        self.needs("run.files.line-sequential", &c)?;
                        organization = Organization::Lines;
                    }
                    "INDEXED" => is_indexed = true,
                    "RELATIVE" => is_relative = true,
                    _ => return unsupported(&c),
                },
                "accessModeClause" => match upper(&c).split(' ').next_back() {
                    Some("SEQUENTIAL") => {}
                    Some("RANDOM") => access = Access::Random,
                    Some("DYNAMIC") => access = Access::Dynamic,
                    _ => return unsupported(&c),
                },
                // No other program uses the files at the same time, see docs/dialects/compatibility/README.md.
                "lockModeClause" if self.rules.has_gnucobol_statuses && !upper(&c).ends_with("MASS-UPDATE") => {}
                "sharingClause" if self.rules.has_gnucobol_statuses => {}
                // [MF] They count where two files, of one run or of two, have one path (HRLHLHPDF209, see `one_path` of
                // cobaltite-runtime), and for the phrases of READ.
                "lockModeClause" if self.program.settings.locks_files => lock_mode = Some(c),
                "sharingClause" if self.program.settings.locks_files => sharing = Some(c),
                // MS: the locks of one run unit do nothing but where two of its files have one path (HRLHLHDMSO01U913, see
                // `one_path` of cobaltite-runtime).
                "lockingClause" if self.program.settings.ms => locking = Some(c),
                "relativeKeyClause" => number = Some(self.number_of_bytes(&only(&*part(&c, "recordKeyDefinition")?)?)?),
                "recordKeyClause" => keys.insert(0, (self.key_names(&c)?, has_duplicates(&c), c)),
                "alternateRecordKeyClause" => keys.push((self.key_names(&c)?, has_duplicates(&c), c)),
                "fileStatusClause" => {
                    let place = self.place(&only(&c)?, Length::Sent)?;
                    if place.size != 2 {
                        return error(&c, format!("{} has to have 2 characters", place.name));
                    }
                    if self.item_is_native_number(&place) {
                        return error(&c, format!("FILE STATUS {} must be USAGE DISPLAY (cobc 3.2, measured)", place.name));
                    }
                    status = Some(place);
                }
                _ => return unsupported(&c),
            }
        }
        if let Some(clause) = locking.as_ref().filter(|c| !is_indexed && !is_relative && !upper(c).ends_with("EXCLUSIVE")) {
            return error(clause, "a sequential file can only have LOCKING IS EXCLUSIVE");
        }
        if let (Some(clause), Some(_)) = (&locking, &lock_mode) {
            return error(clause, format!("{name} has both LOCKING, of Microsoft COBOL, and LOCK MODE"));
        }
        if let Some(clause) = delimiter.as_ref().filter(|_| self.rules.has_gnucobol_statuses) {
            // GnuCOBOL has one name there which does something.
            let is_sequential = !is_indexed && !is_relative;
            match upper(clause).split(' ').next_back() {
                Some("LINE-SEQUENTIAL") if is_sequential => organization = Organization::Lines,
                Some("STANDARD-1" | "BINARY-SEQUENTIAL") if organization == Organization::Lines => return unsupported(clause),
                _ if is_sequential => {}
                _ => return unsupported(clause),
            }
        }
        let is_printer = device == Some(Device::Printer);
        let is_line_advancing = device == Some(Device::LineAdvancing);
        // [MF] KEYBOARD, DISPLAY and FILE are only in the formats of sequential files (HRLHLHPDF206IMG, HRLHLHPDF207IMG), and that
        // of sort files, format 5, has no device at all (HRLHLHPDF210IMG): the drawings of HRLHLHPDF209.
        if let Some((what, device)) = device.and_then(|d| Some((d.words()?, d))) {
            let is_keyed = (is_indexed || is_relative) && device != Device::Disk;
            if file.is_sort_file || is_keyed {
                let kind = if is_keyed { "relative or indexed" } else { "sort" };
                return error(select, format!("not supported: ASSIGN TO {what} for {name}, as the format for a {kind} file does not have it (HRLHLHPDF209)"));
            }
            // Before a name the word "is ignored" (HRLHLHPDF209), so the organization is the one of the other clauses. In some
            // versions another page makes the file line sequential: UFI029, but where it is so in any case.
            let is_line_sequential = organization == Organization::Lines || self.program.settings.sequential_lines && !is_told_record;
            if device == Device::Console && !is_line_sequential && self.program.settings.rules.mf_console_devices_disagree() {
                let place = format!("not supported: ASSIGN TO {what} with the name of a file for {name}, which the language reference of this version ignores (lrpdf2, lhpdf209) and its chapter on devices makes line sequential (prdevc)");
                self.decide("UFI029", &place).or_else(|why| error(select, why))?;
                self.needs("run.files.line-sequential", select)?;
                organization = Organization::Lines;
            }
        }
        // [MF] With DIALECT"RM" RECORD DELIMITER tells the organization of a sequential file where the other clause does not tell which kind it is,
        // and is ignored where that does (GUID-C343BC7C).
        if let Some(clause) = delimiter.as_ref().filter(|_| is_rm_dialect && !is_told_record && !file.is_sort_file && !is_indexed && !is_relative) {
            match upper(clause).split(' ').next_back() {
                Some("LINE-SEQUENTIAL") => {
                    self.needs("run.files.line-sequential", select)?;
                    organization = Organization::Lines;
                }
                Some("BINARY-SEQUENTIAL") if organization == Organization::Fixed => is_told_record = true,
                _ => {}
            }
        }
        let is_told_lines = organization == Organization::Lines;
        // SEQUENTIAL"LINE" of Micro Focus, which RM sets: a sequential file, told so or not, is line
        // sequential (HRCDRHCDIR5X).
        let settings = &self.program.settings;
        if settings.sequential_lines && !is_told_record && !file.is_sort_file && !is_indexed && !is_relative && organization == Organization::Fixed {
            self.needs("run.files.line-sequential", select)?;
            organization = Organization::Lines;
        }
        // SEQUENTIAL"ADVANCING" of Micro Focus: a sequential file, told so or not, is a line advancing file
        // (HRCDRHCDIR5X), as LINE ADVANCING FILE makes it (HRLHLHPDF209).
        if settings.sequential_advancing && !is_told_record && !file.is_sort_file && !is_indexed && !is_relative && organization == Organization::Fixed {
            organization = Organization::LineAdvancing;
        }
        // [MF] No page tells whether SEQUENTIAL"ADVANCING" counts for BINARY SEQUENTIAL too: UFI054.
        if settings.sequential_advancing && is_binary && !file.is_sort_file && organization == Organization::Fixed {
            let place = format!("not supported: ORGANIZATION BINARY SEQUENTIAL of {name} with SEQUENTIAL\"ADVANCING\", as no page tells which of the two counts (HRLHLHDRMF01U904, HRCDRHCDIR5X)");
            self.decide("UFI054", &place).or_else(|why| error(select, why))?;
        }
        // [MF] From 4.0 on the pages disagree on whether RECORD DELIMITER tells the organization where the other clause does not tell which kind of
        // sequential file it is (HRLHLHPDF209 against GUID-C343BC7C of 4.0 to 11.0, and GUID-DE0AF376 of 8.0 and 11.0): UFI053, but where the file is of that organization in any case. No other
        // name does anything (GUID-C343BC7C), nor does a literal.
        if let Some(clause) = delimiter.filter(|_| !self.rules.has_gnucobol_statuses && !is_rm_dialect) {
            let is_open = !is_told_record && !is_told_lines && !file.is_sort_file && !is_indexed && !is_relative;
            let words = upper(&clause);
            let told = words.split(' ').next_back().unwrap_or_default();
            let is_same = match told {
                "LINE-SEQUENTIAL" => organization == Organization::Lines,
                "BINARY-SEQUENTIAL" => organization == Organization::Fixed,
                _ => true,
            };
            if is_open && !is_same {
                let place = format!(
                    "not supported: RECORD DELIMITER IS {told} of {name}, by which the file is of that organization in one page (HRLHLHPDF209), and in \
                     another only with DIALECT\"RM\" (GUID-C343BC7C); tell it by ORGANIZATION and leave the clause out"
                );
                self.decide("UFI053", &place).or_else(|why| error(&clause, why))?;
            }
        }
        // [MF] ASSIGN TO PRINTER, with the name of a file too, is "equivalent to specifying LINE ADVANCING" (16.2.1 of prdevc,
        // Object COBOL 4.1; 15.2.3 of Server Express 2.0): a printer sequential file (fhorgs of Server Express 2.0,
        // BKFHFHORGSS006), as `select prseq assign to printer "prseq.dat"` is one (HHFLCHFILE0F).
        // LINE ADVANCING FILE itself is the "file suitable for a printer" (HRLHLHPDF209), also with an ORGANIZATION which says SEQUENTIAL.
        if is_printer || is_line_advancing {
            let is_record_sequential = matches!(organization, Organization::Fixed | Organization::LineAdvancing);
            if file.is_sort_file || is_indexed || is_relative || !is_record_sequential {
                let what = if is_printer { "PRINTER" } else { "LINE ADVANCING FILE" };
                return error(select, format!("not supported: ASSIGN TO {what} for {name}, which is not a record sequential file"));
            }
            organization = Organization::LineAdvancing;
        }
        let is_lines = organization == Organization::Lines;
        let shares_file = match (&sharing, &lock_mode, &locking) {
            // "If a SHARING clause is specified in the file control entry", it determines the sharing mode completely
            // (HRLHLHCPRO01U019).
            (Some(c), ..) if has_word(c, "NO") => Some(Shares::NoOther),
            (Some(c), ..) if has_word(c, "READ") => Some(Shares::ReadOnly),
            (Some(_), ..) => Some(Shares::AllOther),
            // For a line sequential file LOCK MODE is documentary (HRLHLHPDF209).
            (None, Some(c), _) if !is_lines => Some(if has_word(c, "EXCLUSIVE") { Shares::NoOther } else { Shares::LockMode }),
            // LOCKING IS EXCLUSIVE of MS (HRLHLHDMSO01U913): "open to one run unit only", for INPUT too (HRLHLHPDF61F), which it can be
            // overridden to for all but line sequential files (HRLHLHPDF61FU904).
            (None, _, Some(c)) if has_word(c, "EXCLUSIVE") => (!is_lines).then_some(Shares::NoOther),
            // "相対ファイルおよび索引ファイルについては、デフォルトのロック方式は AUTOMATIC である" (HRLHLHDMSO01U913).
            _ if settings.ms && (is_indexed || is_relative) => Some(Shares::Records),
            _ if settings.shares_files => Some(Shares::Directive),
            // RM: as if LOCK MODE IS AUTOMATIC were told for each file without a syntax for locks (HRCDRHCDIR5R).
            _ if settings.rm.is_some() && !is_lines => Some(Shares::LockMode),
            _ => None,
        };
        // The records of a line sequential file cannot be locked (BKFHFHSHAFS003, HRLHLHPDF611).
        let record_locks = (settings.sees_record_locks && !is_lines && !file.is_sort_file).then(|| self.record_locks(&lock_mode, &locking));
        // With FILETYPE"21" the statuses are those of RM/COBOL for files of every organization: "FILETYPE=21 コンパイラ指令が有効になっている
        // 場合は、常に、RM/COBOL ファイル状態コードが返されます" (BKCGCGRMSCS003 of 2.3 Update 1 to 11.0, uxs1742952241456 of 12.0; HRLHLHDRMF01U923 of 2.3): 93
        // for 9/065, for example (`rm_statuses` of cobaltite-runtime). IDXFORMAT"21" alone does not give them. In 2.2 Update 2, which has the
        // directive too, HRLHLHDRMF01U923 names RM alone.
        let rm_statuses = self.program.settings_of_select(select).file_type == 21;
        if let Some(clause) = select.child_named("fileStatusClause").filter(|_| rm_statuses && !settings.rules.dialect().rm_file_statuses_told) {
            return error(
                &clause,
                format!(
                    "not supported: FILE STATUS of {name} with FILETYPE\"21\" in 2.2 Update 2, as the page there names only the directive RM for the \
                     statuses of RM/COBOL, and FILETYPE from 2.3 on (HRLHLHDRMF01U923)"
                ),
            );
        }
        // "$SET: 任意" and "構文チェック" (HRCDRHCDIR37): with FILETYPE"21" after its SELECT, or another value after one with 21, no page tells
        // whether the statuses are those for the SELECT or for the statement.
        let turned = self.program.turned.values().map(|s| s.file_type).find(|&t| (t == 21) != rm_statuses);
        if let Some((clause, turned)) = select.child_named("fileStatusClause").zip(turned) {
            return error(
                &clause,
                format!(
                    "not supported: FILE STATUS of {name} with FILETYPE\"{turned}\" after its SELECT, as no page tells whether the statuses are \
                     then those of RM/COBOL (HRCDRHCDIR37, BKCGCGRMSCS003): set FILETYPE before the SELECT"
                ),
            );
        }
        // With RM the statuses are "mapped onto their RM equivalents" up to Enterprise Developer 2.2 Update 2 (lhdrmf01 of
        // Net Express 5.0, HRLHLHDRMF01U923 of 2.1 and 2.2 Update 2); the table of those (fhscod of Server Express 1.0 and 2.0) is for
        // CONVERTSTATUS"rmstat", which needs NOANS85 (fhcnfg), so which they are is not told. From 2.3
        // on the same page gives them with FILETYPE"21", which DIALECT"RM" sets, and with another dialect only
        // through COBFSTATCONV or CONVERTSTATUS (HRLHLHDRMF01U923, BKCGCGRMSCS003 of 2.3 Update 1 to 11.0): RM alone keeps
        // the statuses there are.
        if let (Some(_), Some(clause)) = (settings.rm, select.child_named("fileStatusClause")) {
            if !settings.rules.dialect().rm_file_statuses_told {
                return error(&clause, "not supported: FILE STATUS with RM up to 2.2 Update 2, which maps the statuses onto those of RM/COBOL without telling which (HRLHLHDRMF01U923 of Enterprise Developer 2.1 to 2.2 Update 2)");
            }
        }
        let Some(assigned) = assigned else { return error(select, format!("{name} is not assigned to anything")) };
        if let Some(&r) = file.records.iter().find(|&&r| self.program.shows_untold_address(r)).filter(|_| !file.is_sort_file) {
            let record = self.program.items[r].name.as_deref().unwrap_or("FILLER");
            return error(description, address_untold(&format!("the record {record} of {name}, whose length depends on the size of a pointer")));
        }
        let mut records = file.records.iter().map(|&r| self.record(r, &file.name_node, Length::Sent)).collect::<Result<Vec<_>>>()?;
        records.extend(instead);
        let shortest = records.iter().map(Place::shortest).min().unwrap_or(0);
        let mut smallest = shortest;
        let largest = records.iter().map(|p| p.size).max().unwrap_or(0);
        let Some(record) = records.into_iter().next() else {
            return error(description, format!("{name} has no records"));
        };
        let kind = Rc::new(Kind::Text);
        let mut record = Place { name: name.clone(), size: largest, kind, cut: None, slides: None, item: None, ..record };
        // Each has its own length if the records say so, or a clause does.
        let (mut varies, mut says_fixed, mut length) = (smallest != largest, false, None);
        let (mut says_varying, mut is_varying, mut fixed_by_clause) = (false, false, false);
        let mut bounds = (None, None);
        for c in nodes(description) {
            match c.name().unwrap_or_default() {
                // [MF] A label record is a record outside of the file, which no name can qualify (HRLHLHPDF40C).
                "labelRecords" if c.has_child("qualifier") => {
                    return error(&c, format!("not supported: {}, as LABEL RECORD names records, and a qualified name is that of an item in one (HRLHLHPDF40C)", text_of(&c)));
                }
                // [MF] A record can be qualified by its file only (HRLHLHPDF304).
                "dataRecords" if c.children_named("qualifier").iter().any(|q| upper(q).split_whitespace().last() != Some(name.as_str())) => {
                    return error(&c, format!("{} has a name which is not qualified by the file {name}", upper(&c)));
                }
                "fileName" | "globalClause" | "blockContainsClause" | "labelRecords" | "dataRecords" => {}
                // FILE-ID names the file: see [`Lowerer::file_id`].
                "valueOf" | "valueOfFileId" => {}
                "codeSetClause" if c.children_named("identifier").is_empty() => self.check_code_set(&only(&c)?)?,
                "externalClause" if !file.is_sort_file && nodes(&c).is_empty() => {
                    if self.external_name(id).is_some_and(|n| n.bytes().any(|b| b.is_ascii_lowercase())) {
                        self.needs("run.files.external-names", &c)?;
                    }
                }
                "linageClause" if !file.is_sort_file => {}
                "reportClause" if !file.is_sort_file => self.needs("run.reports", &c)?,
                // GnuCOBOL goes by the lengths.
                "recordingMode" if self.rules.takes_longest_record() => {}
                "recordingMode" => match upper(&c).split(' ').next_back() {
                    Some("F" | "FIXED") => says_fixed = true,
                    Some("V" | "VARIABLE") => says_varying = true,
                    _ => return unsupported(&c),
                },
                "recordClause" => {
                    let says_varying = c.has_child("recordIsVaryingClause");
                    let RecordNumbers { from, to } = self.record_numbers(&c, name)?;
                    if says_varying {
                        bounds = (from, to);
                    }
                    if (from, to) == (None, Some(0)) && !says_varying && self.program.settings.length_from_catalog {
                        return error(&c, "not supported: RECORD CONTAINS 0 with HOSTCONTZERO, which takes the length of the records from the catalog of Enterprise Server");
                    }
                    let adapts = self.rules.takes_longest_record();
                    let fits = match (from, to) {
                        (None, None) => true,
                        // With 0 the length is found elsewhere, such as in the JCL.
                        (None, Some(n)) if !says_varying => n == 0 || adapts || n >= largest,
                        (None, Some(b)) => adapts || b >= largest,
                        (Some(a), None) => adapts || a <= smallest,
                        (Some(a), Some(b)) if adapts => a < b,
                        (Some(a), Some(b)) if says_varying => a <= smallest && b >= largest,
                        (Some(a), Some(b)) => a <= smallest && b == largest,
                    };
                    if !fits {
                        return error(&c, format!("the records of {name} have from {smallest} to {largest} bytes"));
                    }
                    match (from, to) {
                        (None, Some(n)) if !says_varying => {
                            record.size = largest.max(n);
                            let by_records = matches!(self.rules.record_lengths, RecordLengths::ByRecords | RecordLengths::ByRecordsOrRange);
                            fixed_by_clause = n > 0 && !adapts && (!by_records || smallest == largest);
                        }
                        (_, Some(b)) => {
                            record.size = largest.max(b);
                            // For IBM TO only tells what is known anyway; not for RECMODE"RMCOBOL".
                            varies |= says_varying || self.rules.record_lengths == RecordLengths::ByRecordsOrRange;
                            is_varying |= says_varying;
                        }
                        (_, None) => (varies, is_varying) = (true, true),
                    }
                    if let (true, Some(n)) = (adapts || varies, from) {
                        smallest = smallest.min(n);
                    }
                    let varying = c.child_named("recordIsVaryingClause").and_then(|v| v.child_named("fileName").or(v.child_named("qualifiedDataName")));
                    if let Some(on) = varying {
                        let on = if on.is_node_named("qualifiedDataName") { self.name(&on)?.node } else { on };
                        length = Some(self.number_of_bytes(&on)?);
                    }
                }
                _ => return unsupported(&c),
            }
        }
        if self.rules.takes_longest_record() {
            varies = record.size != smallest;
        }
        // It needs a clause for that.
        if self.rules.record_lengths == RecordLengths::Fixed && !is_varying && organization == Organization::Fixed {
            fixed_by_clause = true;
        }
        // All have the length of the clause, also if the program describes less.
        if fixed_by_clause && !says_varying && organization == Organization::Fixed {
            (varies, smallest) = (false, record.size);
        }
        // RECMODE"V": only RECORDING MODE F makes a sequential file fixed then, as with RECMODE"F".
        if self.rules.record_lengths == RecordLengths::Variable && organization == Organization::Fixed {
            (varies, smallest) = if says_fixed { (false, record.size) } else { (true, smallest) };
        }
        if (varies || says_varying) && organization == Organization::Fixed {
            if says_fixed {
                return error(description, format!("not supported: the records of {name} have different lengths"));
            }
            organization = match self.rules.record_header {
                RecordHeader::CountsItself => Organization::Varying,
                RecordHeader::CountsRecord => Organization::Counted,
                RecordHeader::MicroFocus => Organization::Headed,
            };
        }
        let first = keys.iter().filter(|k| k.2.is_node_named("recordKeyClause")).count();
        if first != usize::from(is_indexed) || (!is_indexed && !keys.is_empty()) || (number.is_some() && !is_relative) {
            return error(select, format!("the keys of {name} do not fit its ORGANIZATION"));
        }
        if access != Access::Sequential && !is_indexed && (!is_relative || number.is_none()) {
            return error(select, format!("{name} has no key for this ACCESS MODE"));
        }
        let split_names: Vec<Option<String>> = keys.iter().map(|k| k.0 .0.clone()).collect();
        let place_of = |((split, names), duplicates, clause): ((Option<String>, Vec<Rc<Tree>>), bool, Rc<Tree>)| {
            let suppressed = clause.child_named("suppressClause");
            if clause.has_child("passwordClause") || suppressed.is_some() && !self.program.settings.rules.mf_keys_can_be_sparse() {
                return unsupported(&clause);
            }
            if duplicates && clause.is_node_named("recordKeyClause") {
                return unsupported(&clause);
            }
            let node = &names[0];
            if split.is_some() {
                let mut parts = Vec::new();
                for n in &names {
                    parts.extend(self.parts_of_key(n, &record, smallest.min(shortest), &name)?);
                }
                let sparse = match suppressed {
                    // As for a key which is one item: one with the name and the size of the whole key, and the characters of its parts.
                    Some(s) => {
                        let items = names.iter().map(|n| self.first_of_part(n)).collect::<Result<Vec<_>>>()?;
                        let widest = items.iter().find(|p| p.kind.is_national() || matches!(*p.kind, Kind::Dbcs(..))).unwrap_or(&items[0]);
                        let whole = Place { name: split.clone().unwrap_or_default(), size: parts.iter().map(|p| p.len()).sum(), ..widest.clone() };
                        Some(self.suppressed_character(&s, &clause, &whole, duplicates, &name)?)
                    }
                    None => None,
                };
                let place = parts.remove(0);
                return Ok(Key { place, duplicates, sparse, more: parts });
            }
            let key = self.place(node, Length::Sent)?;
            let sparse = suppressed.map(|s| self.suppressed_character(&s, &clause, &key, duplicates, &name)).transpose()?;
            match self.within(&key, &record) {
                Some(place) if place.end <= smallest.min(shortest) => Ok(Key { place, duplicates, sparse, more: Vec::new() }),
                Some(_) => error(node, format!("{} is not in all records of {name}", key.name)),
                None => error(node, format!("{} is not in the records of {name}", key.name)),
            }
        };
        let keys = keys.into_iter().map(place_of).collect::<Result<Vec<_>>>()?;
        if organization == Organization::Lines && file.records.iter().any(|&r| self.has_national(r)) {
            return error(description, format!("the records of {name} have national characters, which are not for LINE SEQUENTIAL files"));
        }
        // [MF] NOKEYCHECK counts for indexed files only (HRCDRHCDIR3Z).
        let checks_keys = self.program.settings_of_select(select).checks_keys || !is_indexed;
        let index_format = self.program.settings_of_select(select).index_format.filter(|_| is_indexed);
        let edition = self.program.settings.rules.configuration_edition();
        let keyed = (is_indexed || is_relative).then_some(Keyed { access, keys, split_names, number, checks_keys, asks_for_key_check: self.program.settings_of_select(select).key_check_given && is_indexed, index_format, is_opened: false,
            edition,
            against_handler: crate::rules::against_handler(index_format, &self.program.settings.rules),
            key_check_of_handler: crate::rules::key_check_of_handler(checks_keys, &self.program.settings.rules),
            unchecked_as: crate::rules::unchecked_as(&self.program.settings.rules),
        });
        if keyed.is_some() && organization == Organization::Lines || file.is_sort_file && (keyed.is_some() || length.is_some() && self.rules.sorts_whole_area) {
            return unsupported(select);
        }
        let external = self.external_name(id);
        if organization == Organization::LineAdvancing {
            let what = match () {
                _ if linage.is_some() => Some("LINAGE"),
                _ if description.has_child("reportClause") => Some("REPORT"),
                _ => None,
            };
            if let Some(what) = what {
                let maker = match () {
                    _ if is_printer => "ASSIGN TO PRINTER",
                    _ if is_line_advancing => "ASSIGN TO LINE ADVANCING FILE",
                    _ => "SEQUENTIAL\"ADVANCING\"",
                };
                return error(description, format!("not supported: {what} for {name}, which {maker} makes a line advancing file, as no page tells what they do together"));
            }
        }
        if linage.is_some() {
            let is_lines = organization == Organization::Lines && !self.rules.pages_have_whole_lines;
            if keyed.is_some() || is_lines {
                return error(description, format!("LINAGE is not possible for {name}, as it is not a sequential file"));
            }
            if external.is_some() {
                return error(description, format!("not supported: LINAGE for the EXTERNAL file {name}"));
            }
            organization = Organization::Print;
        }
        let has_reports = description.has_child("reportClause");
        let has_control_byte = self.program.settings.has_control_byte;
        if has_control_byte && (linage.is_some() || has_reports) {
            let what = if has_reports { "REPORT" } else { "LINAGE" };
            return error(description, format!("not supported: {what} for {name} with NOADV, as the manual does not tell whether its records have a byte for the printer"));
        }
        // By VLR READ tells a record of another length than those of the program, or than
        // those of RECORD VARYING ("VLR" in the Programming Guide of 6.4). That is for
        // indexed and relative files as well: the Language Reference of 6.4 has it for
        // every READ ("READ statement notes", and 04 in "File status key"), and the
        // Migration Guide of 6.4 has 04 for VSAM files (table 11).
        let has_lengths = keyed.is_some() || matches!(organization, Organization::Varying | Organization::Counted | Organization::Headed);
        let fits = match self.program.settings.checks_varying.filter(|_| has_lengths) {
            Some(true) => Some((bounds.0.unwrap_or(shortest), bounds.1.unwrap_or(largest))),
            Some(false) => Some((shortest, largest)),
            None => None,
        };
        if has_reports {
            if keyed.is_some() || linage.is_some() || external.is_some() {
                return error(description, format!("not supported: REPORT for {name}, as it is not a plain sequential file"));
            }
            organization = Organization::Print;
        }
        // IBM wants this for the RELATIVE KEY. For the others it is not known which
        // of the items counts, or it is that of the program which was first.
        let number = keyed.as_ref().and_then(|k| k.number.as_ref());
        let name_in = if let Operand::Item(p) = &assigned { Some(p) } else { None };
        for place in [number, length.as_ref(), name_in].into_iter().flatten().filter(|_| external.is_some()) {
            if !matches!(place.area, Area::External(_)) {
                return error(select, format!("not supported: the file {name} is EXTERNAL, but {} is not", place.name));
            }
        }
        let is_for_sort = file.is_sort_file;
        let declaratives = Vec::new();
        let shares_record = self.shares_record(id);
        let area_while_open = crate::hostfd::area_while_open(self.program.settings.hostfd, external.is_some(), is_for_sort, shares_record);
        let mapping = match self.rules.variable_contents {
            VariableContents::Path => Mapping::ByName,
            // Which options of IBM an environment variable can have for it (pp. 144-145 of SC27-8713-03).
            VariableContents::Allocation => Mapping::Allocated(match () {
                _ if keyed.is_some() || is_vsam_sequential => cobaltite_runtime::files::Allocated::Vsam,
                _ if organization == Organization::Lines => cobaltite_runtime::files::Allocated::LineSequential,
                _ => cobaltite_runtime::files::Allocated::Qsam,
            }),
            VariableContents::MicroFocus => self.mapping_of_micro_focus(assigned_externally, matches!(assigned, Operand::Item(_))),
            VariableContents::NotUsed => Mapping::AsWritten,
        };
        let if_blank = self.name_if_blank(select, file.is_sort_file, description)?;
        let name = name.clone();
        let writes_through = self.program.settings_of_select(select).writes_through;
        let written = text_of(&file.name_node);
        let plain_write = self.plain_record(organization, keyed.is_some(), file);
        Ok(File { name, written, outer: None, external, is_optional, is_not_optional, assigned, if_blank, organization, plain_write, keyed, is_for_sort, area_while_open, record, shares_record, smallest, length, length_read: None, record_word: None, status, linage, has_reports, has_control_byte, rm_file_errors: self.program.settings.rm_file_errors, rm_statuses, is_opened: false, shares_file, record_locks, writes_through, windows: self.program.settings.rules.platform.map(|p| p == cobaltite_rules::Platform::Windows), mapping, fits, declaratives, by_directive: false, cuts_longer: false })
    }

    /// [MF] How the name of a file is mapped. The separator of the elements of a name is that of the platform (BKFHFHNAMEU002); the
    /// procedure is that of the version of the syntax, as MF:NE-4.0 (see `MappingVersion`). With DIALECT"ACU", a sub-path is looked
    /// for in the locations of COBDATA (HRENRHENVV01).
    pub(crate) fn mapping_of_micro_focus(&self, external: bool, item: bool) -> Mapping {
        let rules = &self.program.settings.rules;
        let windows = rules.platform.map(|p| p == cobaltite_rules::Platform::Windows);
        let version = rules.file_name_mapping();
        Mapping::MicroFocus { external, windows, item, version, subpaths: self.program.settings.mf_dialect == "ACU" }
    }

    /// [MF] The file which the `statement` ACCEPT reads with INDD (HRCDRHCDIR3O), or DISPLAY writes with OUTDD (HRCDRHCDIR4Z); `kind` is the
    /// name of the `directive`. It is one external file for all programs of the run unit, named as others with external names are;
    /// no file which a program describes itself is taken for it.
    pub(crate) fn file_of_directive(&mut self, kind: &str, directive: &str, statement: &str, s: &Rc<Tree>) -> Result<FileId> {
        let is_input = kind == "INDD";
        let told = cobaltite_rules::options::StatementFile::of(directive, if is_input { "SYSIN" } else { "SYSOUT" }, &self.program.settings.rules);
        // No name in a program has a space, so it is not that of an EXTERNAL file there.
        let external = Some(format!("{kind} {}", told.name));
        if let Some(id) = self.files.iter().position(|f| f.as_ref().is_some_and(|f| f.by_directive && f.external == external)) {
            return Ok(id);
        }
        self.needs_all(&cobaltite_rules::FILE_RULES, &format!("the file {}", told.name), s)?;
        self.needs("run.files.longer-in-indd-outdd", s)?;
        let organization = if told.is_lines { Organization::Lines } else { Organization::Fixed };
        if told.is_lines {
            self.needs("run.files.line-sequential", s)?;
        }
        // The files of a program with EBCDIC data: a line sequential one is ASCII, and a record sequential one has the bytes as they are.
        if self.is_ebcdic() && told.characters.is_some_and(|c| (c == 'E') == told.is_lines) {
            let does = if is_input { "reads" } else { "writes" };
            let (set, organized) = if told.is_lines { ("EBCDIC", "line sequential") } else { ("ASCII", "record sequential") };
            return error(s, format!("not supported: {statement} with {directive} and CHARSET\"EBCDIC\", with which it {does} a {organized} file in {set} ({kind}, cyadir)"));
        }
        let assigned = Operand::Text(self.alphanumeric_bytes_of(&told.name, s)?);
        let settings = &self.program.settings;
        let windows = settings.rules.platform.map(|p| p == cobaltite_rules::Platform::Windows);
        let mapping = self.mapping_of_micro_focus(true, false);
        let shares_file = settings.shares_files.then_some(Shares::Directive);
        let record_locks = (settings.sees_record_locks && !told.is_lines).then(|| self.record_locks(&None, &None));
        // Where the directive does not tell it.
        let size = told.size.unwrap_or(if is_input { Input::RECORD } else { crate::OUTPUT_LINE });
        let record = self.temporary(&format!("(record of {})", told.name), size, crate::lower::Lifetime::Program);
        let settings = &self.program.settings;
        let file = File {
            written: told.name.clone(),
            outer: None,
            external,
            name: told.name,
            // The first DISPLAY makes the file.
            is_optional: !is_input,
            is_not_optional: false,
            assigned,
            if_blank: None,
            organization,
            // No WRITE is for it.
            plain_write: PlainRecord::NextLine,
            keyed: None,
            is_for_sort: false,
            area_while_open: false,
            record,
            shares_record: false,
            smallest: size,
            length: None,
            length_read: None,
            record_word: None,
            status: None,
            linage: None,
            has_reports: false,
            has_control_byte: false,
            rm_file_errors: 0,
            rm_statuses: false,
            // The first ACCEPT or DISPLAY with it does.
            is_opened: true,
            shares_file,
            record_locks,
            writes_through: settings.writes_through,
            windows,
            mapping,
            fits: None,
            declaratives: Vec::new(),
            by_directive: true,
            cuts_longer: self.rules.cuts_directive_records,
        };
        self.files.push(Some(file));
        Ok(self.files.len() - 1)
    }

    /// [MF] DISK FROM: the name after SELECT, which the file has while the item is all spaces (HRLHLHPDF209 of Enterprise
    /// Developer 2.1). `None` for any other ASSIGN. The format of a sort file does not have DISK FROM, and VALUE OF
    /// FILE-ID "cannot be used" if ASSIGN has a data-name (HRLHLHPDF40S).
    fn name_if_blank(&self, select: &Rc<Tree>, is_sort_file: bool, description: &Rc<Tree>) -> Result<Option<Vec<u8>>> {
        let Some(clause) = nodes(select).into_iter().find(|c| c.is_node_named("assignClause")) else { return Ok(None) };
        if !matches!(self.program.assigned_to(&clause), AssignedTo::DiskFrom { .. }) {
            return Ok(None);
        }
        if is_sort_file {
            return error(&clause, "DISK FROM is not for a sort file, whose ASSIGN clause does not have it (HRLHLHPDF209)");
        }
        let names_file = |c: &Rc<Tree>| match c.name() {
            Some("valueOfFileId") => true,
            Some("valueOf") => upper(c).split(' ').any(|w| w == "FILE-ID"),
            _ => false,
        };
        if let Some(value) = nodes(description).iter().find(|c| names_file(c)) {
            return error(value, "VALUE OF FILE-ID cannot be used with a data-name in the ASSIGN clause, as DISK FROM has it (HRLHLHPDF40S)");
        }
        let Some(name) = select.child_named("selectClause").and_then(|s| s.child_named("fileName")) else {
            return internal(select, "a SELECT without the name of its file,");
        };
        Ok(Some(self.alphanumeric_bytes_of(&text_of(&name), &name)?))
    }

    /// The item which is a key, or [MF] the name of a split key and the items of which it consists, in their order (HRLHLHPDF209).
    fn key_names(&self, clause: &Rc<Tree>) -> Result<(Option<String>, Vec<Rc<Tree>>)> {
        let definition = part(clause, "recordKeyDefinition")?;
        match definition.child_named("identifier").filter(|_| self.dialect().file_forms_of_micro_focus) {
            Some(name) if definition.has_child("dataName") => Ok((Some(upper(&name)), definition.children_named("dataName").to_vec())),
            _ => Ok((None, vec![only(&*definition)?])),
        }
    }

    /// A part of a split key, the first occurrence if it is in a table.
    fn first_of_part(&self, name: &Rc<Tree>) -> Result<Place> {
        let Some(Target { program, definition: Definition::Item(i) }) = self.resolved(name)? else {
            return error(name, format!("{} is not an item, which a part of a split key has to be (HRLHLHPDF209)", upper(name)));
        };
        if program != self.id {
            return error(name, format!("{} is not in a record of the file (HRLHLHPDF209)", upper(name)));
        }
        let tables = self.tables(i)?;
        if let Some((table, ..)) = tables.iter().find(|t| self.program.items[t.0].occurs.as_ref().is_some_and(|o| o.variable)) {
            let table = self.program.items[*table].name.clone().unwrap_or_default();
            return error(name, format!("{} is in the table {table}, whose size is variable, so it cannot be a part of a key (HRLHLHPDF209)", upper(name)));
        }
        let ones = vec![Expression::Number(Decimal::new(1, 0)); tables.len()];
        self.place_in(self.resolved(name)?, name, ones, Length::Sent)
    }

    /// Where a part of a split key is in the record: of an item in a table "all occurrences", one after the other (HRLHLHPDF209).
    fn parts_of_key(&self, name: &Rc<Tree>, record: &Place, shortest: usize, file: &str) -> Result<Vec<std::ops::Range<usize>>> {
        let first = self.first_of_part(name)?;
        let word = &first.name;
        if first.varies() {
            return error(name, format!("{word} is an item whose size is variable, so it cannot be a part of a key (HRLHLHPDF209)"));
        }
        let Some(start) = first.address.checked_sub(record.address).filter(|_| first.area == record.area) else {
            return error(name, format!("{word} is not in the records of {file}"));
        };
        let mut starts = vec![start];
        for s in &first.subscripts {
            starts = starts.iter().flat_map(|at| (0..s.max as usize).map(move |n| at + n * s.stride)).collect();
        }
        let mut out: Vec<std::ops::Range<usize>> = Vec::new();
        for at in starts {
            match out.last_mut() {
                Some(last) if last.end == at => last.end += first.size,
                _ => out.push(at..at + first.size),
            }
        }
        let end = out.iter().map(|p| p.end).max().unwrap_or(0);
        match () {
            _ if end > record.size => error(name, format!("{word} is not in the records of {file}")),
            _ if end > shortest => error(name, format!("{word} is not in all records of {file}")),
            _ => Ok(out),
        }
    }

    /// The key of the file which this name of a split key means, in a READ or START.
    fn split_key(&self, file: FileId, name: &Rc<Tree>) -> Option<usize> {
        let names = &self.files[file].as_ref()?.keyed.as_ref()?.split_names;
        let words = upper(name);
        let mut words = words.split_whitespace();
        let first = words.next()?;
        // A qualifier can only be the file. More than that is no name of a key.
        let is_plain = matches!(words.next(), None | Some("OF" | "IN")) && words.count() <= 1;
        names.iter().position(|n| n.as_deref() == Some(first)).filter(|_| is_plain)
    }

    /// Where an item is in a record, if it is always at the same place in it.
    pub fn within(&self, item: &Place, record: &Place) -> Option<std::ops::Range<usize>> {
        let start = item.address.checked_sub(record.address).filter(|_| item.area == record.area)?;
        let is_fixed = item.subscripts.is_empty() && item.part.is_none() && !item.varies();
        (is_fixed && start + item.size <= record.size).then_some(start..start + item.size)
    }

    /// [MF] The character of SUPPRESS: a record whose alternate key has only this one gets no entry in the index of the key (fhmisc 11.4.1 of Server
    /// Express 4.0 SP2). The file handler has one byte for it (fhexfh of Server Express 2.0, offset 6), so what a literal of several characters or a key
    /// of DBCS characters does is UFI057, but for one character repeated over the whole key (system-reference-1-31, tfx1742953306603). Whether a
    /// key without DUPLICATES can be sparse is UFI058, as fhmisc says no and the diagram of HRLHLHPDF209 does not ask for them.
    fn suppressed_character(&self, suppress: &Rc<Tree>, clause: &Rc<Tree>, key: &Place, duplicates: bool, name: &str) -> Result<u8> {
        if clause.is_node_named("recordKeyClause") {
            return unsupported(clause);
        }
        let of_file = format!("of the alternate key {} of {name}", key.name);
        let value = match suppress.child_named("literal") {
            Some(literal) => self.literal(&literal)?,
            None if suppress.has_child("space") => Operand::Figurative(Figurative::Space),
            None => Operand::Figurative(Figurative::Zero),
        };
        // Without ALL a literal of several characters is the key only if it is as long.
        let fills_the_key = |text: &[u8]| has_word(suppress, "ALL") || text.len() == key.size;
        let bytes = match value {
            Operand::Text(text) | Operand::Figurative(Figurative::All(text)) if fills_the_key(&text) && text.iter().all(|&b| b == text[0]) => text.into_iter().take(1).collect(),
            Operand::Text(text) | Operand::Figurative(Figurative::All(text)) => text,
            Operand::Figurative(Figurative::AllNational(text)) | Operand::National(text) => text,
            Operand::Figurative(f) => cobaltite_runtime::figurative_bytes(&f, 1),
            _ => Vec::new(),
        };
        let is_wide = matches!(*key.kind, Kind::Dbcs(..));
        let [character] = bytes[..] else {
            let place = format!("not supported: {} {of_file}, whose value is not one alphanumeric character", text_of(suppress));
            return self.decide("UFI057", &place).map(|_| 0).or_else(|why| error(suppress, why));
        };
        if is_wide {
            let place = format!("not supported: {} {of_file}, which has DBCS characters", text_of(suppress));
            return self.decide("UFI057", &place).map(|_| 0).or_else(|why| error(suppress, why));
        }
        if !duplicates {
            let place = format!("not supported: {} {of_file}, which has no DUPLICATES", text_of(suppress));
            return self.decide("UFI058", &place).map(|_| character).or_else(|why| error(suppress, why));
        }
        Ok(character)
    }

    /// What a WRITE without ADVANCING does to a file which also has one with it, by its description: `organization` and `is_keyed` are as they
    /// are without ADVANCING.
    ///
    /// [MF] The record area alone for record sequential files whose records are without doubt of fixed format (HRLHLHPDFC0E;
    /// system-reference-2-54 of COBOL for UNIX 5.0): [`cobaltite_semantics::Program::has_fixed_format`], but for RECORDING MODE V and RECORD VARYING,
    /// which are other organizations here. The remark FIL003 finds the same by `writes_area_alone` of cobaltite-semantics.
    fn plain_record(&self, organization: Organization, is_keyed: bool, file: &cobaltite_semantics::File) -> PlainRecord {
        if !self.rules.writes_without_line {
            return PlainRecord::NextLine;
        }
        if !self.rules.lines_of_micro_focus {
            return PlainRecord::Alone;
        }
        let is_record_sequential = organization == Organization::Fixed && !is_keyed;
        if is_record_sequential && self.program.has_fixed_format(file) { PlainRecord::WholeArea } else { PlainRecord::NextLine }
    }

    fn has_national(&self, id: ItemId) -> bool {
        let item = &self.program.items[id];
        item.usage == Usage::National || item.children.iter().any(|&c| self.has_national(c))
    }

    fn number_of_bytes(&self, name: &Rc<Tree>) -> Result<Place> {
        let place = self.place_in(self.resolved(name)?, name, Vec::new(), Length::Sent)?;
        if crate::external_float::place_external_float(&place) {
            return error(name, crate::external_float::has_picture_refusal(self, &place));
        }
        match &*place.kind {
            Kind::Number(n) if n.scale == 0 => Ok(place),
            _ => error(name, format!("{} is not an integer", place.name)),
        }
    }

    /// A literal as it is, and of a name what the JCL calls the file: what is
    /// after the last hyphen. For GnuCOBOL it is an item which has the name,
    /// or if there is none, the name itself. A directive before the name can
    /// change that, see [`cobaltite_semantics::Program::assigned`].
    ///
    /// ASSIGN TO EXTERNAL of Micro Focus has a COBOL word, of which only what is after the last hyphen is
    /// used (HRLHLHPDF209 of Visual COBOL 11.0; 外部ファイル名割り当て, BKFHFHNAMES006 of Enterprise Developer
    /// 11.0), in upper case as other external names (HRLHLHCLANU005). With it, and with ASSIGN"EXTERNAL",
    /// which makes a name so (HRCDRHCDIR1D), the name is also mapped by itself (BKFHFHNAMEU002): the second of
    /// what this gives.
    ///
    /// ASSIGN TO DYNAMIC of Micro Focus has a data item, whose value is the name of the file (HRLHLHPDF209;
    /// ファイル名の動的割り当て, BKFHFHNAMES005, and its example, HHFLCHNAME02), mapped as the contents of other
    /// data items (BKFHFHNAMEU002); a literal is not allowed with it (HRLHLHPDF209). Where the program does not
    /// declare the item, the compiler makes one, PIC X(255) (BKFHFHNAMES005), as the semantics does here, also for a word
    /// without DYNAMIC, unless ASSIGN"EXTERNAL" is on (HRLHLHPDF209, HRCDRHCDIR1D). A word which nothing else in the program has is
    /// the name of the file where the page of the version says so, else the point UFI027:
    /// [`cobaltite_semantics::Program::only_assigned`].
    ///
    /// Of several names of Micro Focus, also after EXTERNAL and DYNAMIC, "the first assignment takes effect", and "subsequent
    /// assignments within any one ASSIGN clause are documentary only" (HRLHLHPDF209).
    ///
    /// "If any of the keywords DISK, KEYBOARD, DISPLAY, PRINTER or PRINTER-1 are followed by external-file-reference, data-name-1 or
    /// literal-1, that keyword is ignored" (HRLHLHPDF209), also after EXTERNAL and DYNAMIC, which its formats have before them: the
    /// name is as without the word. DISK and FILE before a name are not underlined there, so they are optional.
    ///
    /// ASSIGN TO PRINTER of Micro Focus: see [`Lowerer::assigned_to_printer`]. `select`: the SELECT of the clause.
    fn assigned(&self, clause: &Rc<Tree>, select: &Rc<Tree>, file: &str, is_for_sort: bool) -> Result<(Operand, bool)> {
        match self.program.assigned_to(clause) {
            AssignedTo::Printer(printer) => self.assigned_to_printer(clause, &printer, select),
            // [RM] A device without the name of a file: the file has the name of its SELECT when no other file access name
            // is given (RM/COBOL Language Reference Manual, second edition, p. 79).
            AssignedTo::Internal => {
                let Some(name) = select.child_named("selectClause").and_then(|s| s.child_named("fileName")) else {
                    return internal(select, "a SELECT without the name of its file,");
                };
                // [MF] "folded to upper case by the Compiler" (fhname of Object COBOL 4.1; system-reference-1-59 of COBOL for UNIX on
                // HP MPE/iX 5.0), of a file whose ASSIGN and FILE-ID give no name.
                let word = if self.dialect().file_forms_of_micro_focus { upper(&name) } else { text_of(&name) };
                Ok((Operand::Text(self.alphanumeric_bytes_of(&word, &name)?), false))
            }
            AssignedTo::Named(name) => self.assigned_name(clause, &name, file, is_for_sort),
            AssignedTo::Dynamic(name) => {
                let word = upper(&name);
                match name.name().unwrap_or_default() {
                    "name" | "dataName" => match self.assigned_item(&name, &word)? {
                        Some(item) => Ok((item, false)),
                        None => error(
                            &name,
                            format!(
                                "not supported: ASSIGN TO DYNAMIC {word}, which is not declared: the compiler of Micro Focus \
                                 makes it PIC X(255) (BKFHFHNAMES005); declare it"
                            ),
                        ),
                    },
                    "literal" => error(&name, "ASSIGN TO DYNAMIC has a data item, not a literal (HRLHLHPDF209)".to_string()),
                    _ => unsupported(clause),
                }
            }
            AssignedTo::External(name) => {
                let text = |t: &str| -> Result<Operand> { Ok(Operand::Text(self.alphanumeric_bytes_of(t, &name)?)) };
                let word = upper(&name);
                match cobaltite_runtime::files::external_name(&word) {
                    Some(_) if self.maps_whole_words() => Ok((text(&word)?, true)),
                    Some(after) => Ok((text(after)?, true)),
                    None => error(&name, format!("{word} has nothing after its last hyphen, which is the name (HRLHLHPDF209)")),
                }
            }
            AssignedTo::Qualified { name, qualifier, is_dynamic } => self.assigned_qualified(&name, &qualifier, is_dynamic || self.assigns_to_items(&name)),
            AssignedTo::ExternalQualified(name, qualifier) => {
                error(&name, format!("ASSIGN TO EXTERNAL {} {}, where a COBOL word names the file, not a data item with a qualifier (HRLHLHPDF209, BKFHFHNAMES006)", upper(&name), upper(&qualifier)))
            }
            AssignedTo::DiskFrom { name, qualifier } => {
                let word = qualifier.map_or_else(|| upper(&name), |q| format!("{} {}", upper(&name), upper(&q)));
                match self.resolved(&name)? {
                    item @ Some(Target { definition: Definition::Item(_), .. }) => Ok((self.name_in_item(item, &name, &word)?, false)),
                    _ => error(&name, format!("{word} is not a data item, which DISK FROM has (HRLHLHPDF209)")),
                }
            }
            AssignedTo::Other(node) => unsupported(&node),
        }
    }

    /// The name in VALUE OF FILE-ID, which is mapped as a literal or an item in ASSIGN is ("taken as the external file-name",
    /// HRLHLHPDF40S). "Data-name-1 must be defined in the Working-Storage Section", can be qualified, and is no index; the literal is
    /// "a nonnumeric literal and cannot be a figurative constant" (the same page). [RM] p. 107 of the Language Reference 12 has the
    /// same, but allows a figurative constant, which is not done.
    fn file_id(&self, id: &FileIdClause, file: &str) -> Result<Operand> {
        let (name, qualifier) = match id {
            FileIdClause::Named { name, qualifier } => (name, qualifier),
            FileIdClause::Printer(clause) => {
                return error(clause, format!(
                    "not supported: VALUE OF FILE-ID for {file} with ASSIGN TO PRINTER, as FILE-ID overrides only the name of a file in ASSIGN (HRLHLHPDF40S), and PRINTER without one is the printer (HRLHLHPDF209): write ASSIGN TO DISK for the file, or leave FILE-ID out for the printer"
                ));
            }
        };
        if name.is_node_named("literal") {
            return match self.name_with_dbcs(name, || self.literal(name))? {
                Operand::Text(t) => Ok(Operand::Text(t)),
                _ => error(name, format!("VALUE OF FILE-ID for {file} has a nonnumeric literal or a data-name (HRLHLHPDF40S)")),
            };
        }
        let word = qualifier.as_ref().map_or_else(|| upper(name), |q| format!("{} {}", upper(name), upper(q)));
        let target = match self.resolved(name)? {
            Some(target @ Target { program, definition: Definition::Item(i) }) => self.around(program).map(|(_, l)| (target, l.program.items[i].section)),
            _ => None,
        };
        match target {
            Some((target, Section::WorkingStorage)) => self.name_in_item(Some(target), name, &word),
            Some(_) => error(name, format!("{word} in VALUE OF FILE-ID has to be in the WORKING-STORAGE SECTION (HRLHLHPDF40S)")),
            None => error(name, format!("{word} in VALUE OF FILE-ID is not a data item; declare it in the WORKING-STORAGE SECTION (HRLHLHPDF40S)")),
        }
    }

    /// [MF] COBOL 3.2 and Object COBOL 4.1 (and level 10 alone, which is one of them) map an external name by what
    /// follows its final hyphen, but do not tell which file is opened when nothing maps it (ch 11, p. 51 of the System
    /// Reference Vol 1, B2433-90044; 2.3.2 of fhname of 4.1): the mapping takes the whole word (`cobol32_path` and
    /// `object_cobol_mapped` of cobaltite-runtime).
    fn maps_whole_words(&self) -> bool {
        use cobaltite_runtime::files::MappingVersion as V;
        let version = self.program.settings.rules.file_name_mapping();
        self.rules.variable_contents == VariableContents::MicroFocus && matches!(version, V::Cobol32 | V::Level10 | V::ObjectCobol)
    }

    /// Whether a name in an ASSIGN clause can be an item: the directive before it sets it, else it is as for the program.
    fn assigns_to_items(&self, node: &Rc<Tree>) -> bool {
        self.program.assigns_to_items(node).unwrap_or(self.rules.assigns_to_items)
    }

    /// What `name` in `clause` is, a literal or a word, without EXTERNAL or DYNAMIC: see [`Lowerer::assigned`].
    fn assigned_name(&self, clause: &Rc<Tree>, name: &Rc<Tree>, file: &str, is_for_sort: bool) -> Result<(Operand, bool)> {
        // In the characters of the program, as literals and items are (8.11.1 of prnals).
        let text = |t: &str| -> Result<Operand> { Ok(Operand::Text(self.alphanumeric_bytes_of(t, name)?)) };
        let whole = self.maps_whole_words();
        let to_items = self.assigns_to_items(name);
        // [MF] only_assigned is a rule of Micro Focus; an RM/COBOL ASSIGN data-name is an item which the semantics makes
        // (RM/COBOL Language Reference Manual, second edition, p. 80).
        let only_assigned = self
            .program
            .only_assigned(clause, name)
            .filter(|_| self.rules.variable_contents == VariableContents::MicroFocus && to_items && matches!(name.name(), Some("name" | "dataName")));
        if let Some(only) = only_assigned {
            if only == OnlyAssigned::Unsettled {
                let word = text_of(name);
                // At 9.0 the pages say that the compiler makes an item of PIC X(255), which the program must set
                // (eci1743705375553, HRLHLHPDF209; design/mf-9-names.md, text 4).
                let place = if self.program.settings.rules.mf_is_9_0() {
                    format!(
                        "not supported: a file assigned to {word}, which the program neither declares nor has anywhere else: at 9.0 the compiler makes \
                         an item of PIC X(255) for it, and the program must set it before OPEN (eci1743705375553, HRLHLHPDF209). Write the literal \
                         \"{word}\" in place of the word, declare {word} and move the name to it before OPEN, or write EXTERNAL before {word} (HRLHLHPDF209)"
                    )
                } else {
                    format!(
                        "not supported: a file assigned to {word}, which the program neither declares nor has anywhere else, so that it never gets \
                         the name of a file: if {word} is the name, write the literal \"{word}\" in place of the word, else declare {word} and move \
                         the name to it before OPEN (HRCDRHCDIR1D, HRLHLHPDF209)"
                    )
                };
                self.decide("UFI027", &place).or_else(|text| error(name, text))?;
            }
            return Ok((text(&text_of(name))?, false));
        }
        let operand = match name.name().unwrap_or_default() {
            // [MF] Also a DBCS literal, as its characters (HRLHLHDBCS0Q).
            "literal" => match self.name_with_dbcs(name, || self.literal(name))? {
                Operand::Text(t) => Ok(Operand::Text(t)),
                _ => unsupported(clause),
            },
            // It is a dataName after a device, such as PRINTER.
            "name" | "dataName" if to_items => match self.assigned_item(name, &upper(name))? {
                Some(item) => Ok(item),
                // [MF] A word which nothing declares is an item too (HRLHLHPDF209), which the semantics makes. This one names
                // something else than an item.
                None if self.rules.variable_contents == VariableContents::MicroFocus && !self.program.assigns_own_name(clause, name) => {
                    let word = upper(name);
                    return error(name, format!("{word} is not a data item, which has the name of a file (HRLHLHPDF209)"));
                }
                // [HI] A word which is no item, and not of an SD, is the name of a device, whose path the environment
                // variable CBL_<word> has (3021-3-602-50, p. 126).
                None if self.rules.variable_contents == VariableContents::NotUsed && !is_for_sort => {
                    let word = upper(name);
                    let variable = format!("CBL_{}", word.replace('-', "_"));
                    return error(
                        name,
                        format!(
                            "not supported: the file {file} is assigned to the device {word}, whose path is in the environment variable \
                             {variable} (3021-3-602-50, p. 126), which is not done yet: write the path as a literal, or move it to a data item \
                             and assign the file to that"
                        ),
                    );
                }
                None => text(&text_of(name)),
            },
            // The external name, after label- and S- or AS- (p. 142 of SC27-8713-03), and so with ASSIGN"EXTERNAL".
            "name" | "dataName" if whole && cobaltite_runtime::files::external_name(&upper(name)).is_some() => return Ok((text(&upper(name))?, true)),
            "name" | "dataName" => return Ok((text(cobaltite_runtime::files::external_name(&upper(name)).unwrap_or_default())?, true)),
            _ => unsupported(clause),
        };
        Ok((operand?, false))
    }

    /// [MF] The item `name` with its `qualifier`, which has the name of a file: "all data-names can be qualified" (HRLHLHPDF209).
    /// Without `to_items`, by ASSIGN"EXTERNAL", the name is one for the operating system (HRCDRHCDIR1D), a COBOL word
    /// (BKFHFHNAMES006), and no page tells what the qualifier does: the point UFI026, which no level accepts.
    fn assigned_qualified(&self, name: &Rc<Tree>, qualifier: &Rc<Tree>, to_items: bool) -> Result<(Operand, bool)> {
        let word = format!("{} {}", upper(name), upper(qualifier));
        if !to_items {
            let place = format!("not supported: a file assigned to {word} with ASSIGN\"EXTERNAL\", which makes the name one for the operating system (HRCDRHCDIR1D), as no page tells what its qualifier does there");
            return error(name, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UFI026", &self.program.settings.rules.unspecified), &place));
        }
        match self.resolved(name)? {
            item @ Some(Target { definition: Definition::Item(_), .. }) => Ok((self.name_in_item(item, name, &word)?, false)),
            _ => error(name, format!("{word} is not a data item, which has the name of a file (HRLHLHPDF209)")),
        }
    }

    /// [MF] ASSIGN TO PRINTER, and PRINTER-1, the second printer (HRLHLHPDF209), the only other one. With the name of a file
    /// "that keyword is ignored" for the name (HRLHLHPDF209 of Enterprise Developer 2.1), which is as after ASSIGN TO, and ASSIGN-PRINTER "has no effect" (sej1742953123279, HRCDRHCDIR1E).
    ///
    /// Without one, ASSIGN-PRINTER with the empty value has "the same behavior as including `select filename-1 assign to
    /// printer filename-1`. That is, the filename used in your COBOL program is also used as the filename for your output"
    /// (sej1742953123279), with the extension of PRINT-EXT (HRCDRHCDIR58). The filename mapping applies to that name: "to
    /// redirect the output, set dd_file-name" (BKCGCGRMCIS002F004 of Visual COBOL 8.0 and Enterprise Developer 11.0).
    /// "If the internal filename is too long for your operating system to handle, it is truncated": a name of COBOL has at
    /// most 128 bytes of UTF-8 (IDENTIFIERLEN, GUID-E0DE015B, checked by the lowering), so it is too long only in an encoding
    /// which needs more bytes, ISO-2022-JP with its escape sequences. The cut is not done: such a name is refused.
    ///
    /// With NOASSIGN-PRINTER, the default, it is the file LPT1 on UNIX (cyadir and 2.3 of fhname of Object COBOL 4.1): "a
    /// filename of LPT1 or LPT2 is assumed", "mapped to a disk file named LPT1 or LPT2 respectively in the current directory"
    /// (15.2.3 of prdevc, Server Express 2.0), which dd_LPT1 maps (BKCGCGRMCIS002F004). On Windows it is the device LST:
    /// (HRCDRHCDIR1E), refused. PRINTER-1 is LPT2 (15.2.3 of prdevc), and with ASSIGN-PRINTER(), whose pages tell only of
    /// ASSIGN TO PRINTER, the point UFI023. PRINT-EXT is only for ASSIGN-PRINTER() (HRCDRHCDIR58), and COBPRINTER only for
    /// DISPLAY UPON PRINTER (15.5 of prdevc; cyaenv of Server Express 4.0 SP2).
    ///
    /// ASSIGN-PRINTER with the name of a file "causes the output to be directed to the filename specified" (HRCDRHCDIR1E): the
    /// name is as a literal after PRINTER; PRINT-EXT is not for it, and PRINTER-1 is the point UFI023 here too.
    ///
    /// Of several names after the word "the first assignment takes effect", and "subsequent assignments within any one ASSIGN
    /// clause are documentary only" (HRLHLHPDF209). "All data-names can be qualified" (the same page), so a name with a qualifier
    /// is a data item; no page tells what the qualifier does with ASSIGN"EXTERNAL", which makes the name one for the operating
    /// system (HRCDRHCDIR1D): the point UFI026.
    fn assigned_to_printer(&self, clause: &Rc<Tree>, printer: &Rc<Tree>, select: &Rc<Tree>) -> Result<(Operand, bool)> {
        let settings = self.program.settings_of_assigned(printer);
        let is_second = device_of(printer) == "PRINTER-1";
        let (keyword, assumed) = if is_second { ("PRINTER-1", "LPT2") } else { ("PRINTER", "LPT1") };
        let Some(name) = select.child_named("selectClause").and_then(|s| s.child_named("fileName")) else {
            return internal(select, "a SELECT without the name of its file,");
        };
        let written = text_of(&name);
        if let Some(file) = &settings.printer_file {
            if is_second {
                let why = format!("not supported: ASSIGN TO {keyword} for {written} without the name of a file, which ASSIGN-PRINTER\"{file}\" gives, as its pages tell only of ASSIGN TO PRINTER (HRCDRHCDIR1E)");
                self.decide("UFI023", &why).or_else(|why| error(&name, why))?;
            }
            return Ok((Operand::Text(self.alphanumeric_bytes_of(file, clause)?), false));
        }
        if !settings.names_printer_files {
            let what = match is_second {
                false => "not supported: ASSIGN TO PRINTER without the name of a file, whose output NOASSIGN-PRINTER, the default, sends to the device LST: on Windows",
                true => "not supported: ASSIGN TO PRINTER-1 without the name of a file, whose output goes to the device LPT2 on Windows",
            };
            let (page, of_unix) = if is_second { ("15.2.3 of prdevc", "15.2.3 of prdevc") } else { ("HRCDRHCDIR1E", "BKCGCGRMCIS002F004") };
            let instead = if is_second { "name the file after PRINTER-1" } else { "ASSIGN-PRINTER() names a file after its SELECT" };
            return match settings.rules.platform {
                Some(cobaltite_rules::Platform::Unix) => Ok((Operand::Text(self.alphanumeric_bytes_of(assumed, clause)?), false)),
                Some(cobaltite_rules::Platform::Windows) => error(clause, format!("{what} ({page}), a printer, which is not done here; {instead}")),
                None => error(clause, format!("{what} ({page}) and to the file {assumed} on UNIX ({of_unix}), and the platform is not known: {}", cobaltite_rules::Platform::HOW_TO_SET)),
            };
        }
        let place = |why: &str| format!("not supported: ASSIGN TO {keyword} for {written} without the name of a file, which ASSIGN-PRINTER() names after its SELECT, {why}");
        if is_second {
            let why = place("as its pages tell only of ASSIGN TO PRINTER (HRCDRHCDIR1E)");
            self.decide("UFI023", &why).or_else(|why| error(&name, why))?;
        }
        if written.chars().any(char::is_lowercase) {
            // Its only value is the word as `ASSIGN TO PRINTER filename-1` has it here: as written, but in upper case with
            // ASSIGN"EXTERNAL", as in `assigned_name`.
            let why = place("as no page tells the case of the letters of the name of the file (HRCDRHCDIR1E)");
            self.decide("UFI016", &why).or_else(|why| error(&name, why))?;
        }
        let is_external = !self.assigns_to_items(printer);
        // Of a word with hyphens ASSIGN"EXTERNAL" takes what is after the last (HRLHLHPDF209), but the file has the name used in
        // the program (HRCDRHCDIR1E). That is so in every version: those whose mapping takes the whole word
        // (`maps_whole_words`) would decide it only at OPEN, or not at all where a variable maps the last part.
        if is_external && written.contains('-') {
            let place = place("as no page tells whether with ASSIGN\"EXTERNAL\" only what is after its last hyphen counts (HRCDRHCDIR1E, HRLHLHPDF209)");
            return error(&name, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UFI017", &self.program.settings.rules.unspecified), &place));
        }
        let word = if is_external { written.to_uppercase() } else { written.clone() };
        let mut bytes = self.alphanumeric_bytes_of(&word, &name)?;
        if bytes.len() > LONGEST_FILE_NAME {
            let encoding = self.source_encoding().unwrap_or_else(|| "UTF-8".to_string());
            let why = format!("as that name has {} bytes in {encoding}, the encoding of the source, and one longer than the {LONGEST_FILE_NAME} of the operating system is truncated (HRCDRHCDIR1E), which is not done here", bytes.len());
            return error(&name, place(&why));
        }
        if let Some(extension) = &settings.print_extension {
            let is_plain = !extension.contains(['.', '/', '\\', ':']) && !extension.contains(char::is_whitespace);
            let added = self.alphanumeric_bytes_of(&format!(".{extension}"), &name)?;
            if !is_plain || bytes.len() + added.len() > LONGEST_FILE_NAME {
                let place = place(&format!("as no page tells what the name is with PRINT-EXT\"{extension}\" (HRCDRHCDIR58)"));
                return error(&name, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UFI018", &self.program.settings.rules.unspecified), &place));
            }
            bytes.extend(added);
        }
        Ok((Operand::Text(bytes), is_external))
    }

    /// The item named `word` which a file is assigned to, of this program or GLOBAL in one around it; `None` if
    /// there is none. [MF] For one which the compiler makes in the levels before 10, no page tells the size: the point UFI032.
    fn assigned_item(&self, name: &Rc<Tree>, word: &str) -> Result<Option<Operand>> {
        let items = &self.program.items;
        let mut found = (0..items.len()).filter(|&i| items[i].name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(word)));
        let own = match (found.next(), found.next()) {
            (Some(_), Some(_)) => return error(name, format!("{word} is ambiguous")),
            (found, _) => found.map(|i| Target { program: self.id, definition: Definition::Item(i) }),
        };
        let is_made = matches!(own, Some(Target { definition: Definition::Item(i), .. }) if self.program.is_made_by_assign(&items[i]));
        if is_made && !self.program.settings.rules.knows_assigned_item_size() {
            // Its only value is the size which the semantics gives the item.
            let place = format!(
                "not supported: a file assigned to {word}, which the program does not declare, in a level before 10, as no page tells the size of the \
                 item which the compiler then makes, to which a longer name is cut: declare {word} (B2433-90044, 2.2.2 of fhname)"
            );
            self.decide("UFI032", &place).or_else(|text| error(name, text))?;
        }
        // It can be GLOBAL in a program around this one.
        let outer = match self.outcome(name) {
            Some(&Outcome::Resolved(t)) if t.program != self.id => Some(t),
            _ => None,
        };
        match own.or(outer) {
            None => Ok(None),
            item => self.name_in_item(item, name, word).map(Some),
        }
    }

    /// The item which has the name of a file, written as `word` at `name`.
    fn name_in_item(&self, item: Option<Target>, name: &Rc<Tree>, word: &str) -> Result<Operand> {
        match self.place_in(item, name, Vec::new(), Length::Sent)? {
            p if matches!(&*p.kind, Kind::Text) => Ok(Operand::Item(p)),
            _ => error(name, format!("not supported: a file assigned to {word}, which is not alphanumeric")),
        }
    }

    // -- statements ----------------------------------------------------------

    /// A file which can be opened.
    pub fn file(&self, name: &Rc<Tree>) -> Result<FileId> {
        match self.resolved(name)? {
            Some(Target { program, definition: Definition::File(i) }) => {
                let file = self.file_in(program, i);
                if self.described(file).1.is_sort_file {
                    return error(name, format!("{} is only for SORT and MERGE", upper(name)));
                }
                Ok(file)
            }
            _ => error(name, format!("{} is not a file", upper(name))),
        }
    }

    /// An indexed or relative file. `None` if it has errors already.
    fn keyed(&self, file: FileId, s: &Tree) -> Result<Option<&Keyed>> {
        match &self.files[file] {
            Some(File { keyed: None, name, .. }) => error(s, format!("{name} is not an indexed or relative file")),
            Some(f) => Ok(f.keyed.as_ref()),
            None => Ok(None),
        }
    }

    /// [MF] IDXFORMAT (HRCDRHCDIR3N of Visual COBOL 2.3 Update 2): "索引ファイルを作成または開く際に使用する形式".
    /// Indexed files are kept here in a format of their own, which stands for the default, "0", the format of the
    /// operating system, for "8", which the page makes the same ("8 と同等"), and for "21", that of RM/COBOL, with a warning at the OPEN,
    /// which refuses a file of RM/COBOL itself (`Shape::refused_file` of cobaltite-runtime). The other formats (C-ISAM,
    /// Btrieve, Vision, a database, ...) are not written or read here, so that opening an indexed file in one of them,
    /// by OPEN or by SORT or MERGE with USING or GIVING, is refused at that statement. A program which does not open
    /// an indexed file is not. It marks the file as opened (`File::is_opened`, `Keyed::is_opened`). FILETYPE sets IDXFORMAT with the same value
    /// (HRCDRHCDIR37).
    pub(crate) fn check_index_format(&mut self, file: FileId, at: &Rc<Tree>) -> Result<()> {
        if let Some(f) = self.files[file].as_mut() {
            f.is_opened = true;
            f.keyed.iter_mut().for_each(|k| k.is_opened = true);
        }
        let Some(f) = self.files[file].as_ref() else { return Ok(()) };
        let of_select = f.keyed.as_ref().and_then(|k| k.index_format);
        // "$SET: どこでも可" and "構文チェック": the SELECT and this statement can have different formats.
        let own = |format: Option<u8>| format.filter(|f| *f != 0 && *f != 8);
        let of_statement = self.program.settings_at(at).index_format;
        if f.keyed.as_ref().is_some_and(|k| !k.keys.is_empty()) && own(of_select) != own(of_statement) {
            let shown = |format: Option<u8>| own(format).unwrap_or(0);
            return error(
                at,
                format!(
                    "not supported: opening {}, an indexed file, whose SELECT has IDXFORMAT\"{}\" and this statement IDXFORMAT\"{}\", as no page \
                     tells which of them counts (HRCDRHCDIR3N, HRCDRHCDIR37): set it before the SELECT",
                    f.name,
                    shown(of_select),
                    shown(of_statement)
                ),
            );
        }
        // KEYCHECK too, whose page tells of the check which OPEN makes (HRCDRHCDIR3Z).
        let (of_select_checks, of_statement_checks) = (f.keyed.as_ref().is_none_or(|k| k.checks_keys), self.program.settings_at(at).checks_keys);
        if f.keyed.as_ref().is_some_and(|k| !k.keys.is_empty()) && of_select_checks != of_statement_checks {
            let shown = |checks: bool| if checks { "KEYCHECK" } else { "NOKEYCHECK" };
            return error(
                at,
                format!(
                    "not supported: opening {}, an indexed file, whose SELECT has {} and this statement {}, as no page tells which of them counts \
                     (HRCDRHCDIR3Z): set it before the SELECT",
                    f.name,
                    shown(of_select_checks),
                    shown(of_statement_checks)
                ),
            );
        }
        match of_select {
            Some(16) if self.program.settings.rules.mf_index_format_16_is_documentary() => error(
                at,
                format!(
                    "not supported: opening {}, an indexed file, with IDXFORMAT\"16\", which is documentary from 6.0 on, as its page \
                     does not tell in which format the file is then (HRCDRHCDIR3N)",
                    f.name
                ),
            ),
            Some(cobaltite_runtime::connection::RM_COBOL) if !self.program.settings.rules.mf_index_format_has_rm() => error(
                at,
                format!(
                    "not supported: opening {}, an indexed file, with IDXFORMAT\"21\": the values from 16 on are reserved before 2.2 Update 2 \
                     (HRCDRHCDIR3N, HRCDRHCDIR37), those from 15 on in Object COBOL and Server Express up to 2.2 (cyadir)",
                    f.name
                ),
            ),
            Some(format) if !matches!(format, 0 | 8 | cobaltite_runtime::connection::RM_COBOL) => error(
                at,
                format!(
                    "not supported: opening {}, an indexed file, with IDXFORMAT\"{format}\", as indexed files are kept here in \
                     a format of their own, which stands only for the default, IDXFORMAT\"0\", for IDXFORMAT\"8\", which is the \
                     same, and for IDXFORMAT\"21\", with a warning (HRCDRHCDIR3N)",
                    f.name
                ),
            ),
            _ => Ok(()),
        }
    }

    pub fn open(&mut self, s: &Rc<Tree>) -> Result<()> {
        let mut mode = None;
        let mut locking = None;
        // The SHARING phrase after the mode, for the files up to the next mode.
        let mut sharing = None;
        // Each with the words after it.
        let mut files: Vec<(OpenMode, Rc<Tree>, Option<Rc<Tree>>, Vec<String>)> = Vec::new();
        for p in parts(s) {
            let w = match p {
                Part::Word(w) => w,
                Part::Node(n) => {
                    match (mode, n.name().unwrap_or_default()) {
                        (Some(mode), "fileName") => files.push((mode, n, sharing.clone(), Vec::new())),
                        (_, "sharingPhrase" | "retryPhrase" | "exclusive") if self.rules.has_gnucobol_statuses => {}
                        (Some(_), "sharingPhrase") if self.program.settings.locks_files => sharing = Some(n),
                        // MS: NO LOCKING is EXCLUSIVE (HRLHLHDMSO01U914).
                        (None, "openLocking") if self.program.settings.ms => locking = Some(n),
                        _ => return unsupported(s),
                    }
                    continue;
                }
            };
            match (w.as_str(), files.last_mut()) {
                ("OPEN", None) => {}
                ("INPUT", _) => (mode, sharing) = (Some(OpenMode::Input), None),
                ("OUTPUT", _) => (mode, sharing) = (Some(OpenMode::Output), None),
                ("I-O", _) => (mode, sharing) = (Some(OpenMode::Both), None),
                ("EXTEND", _) => (mode, sharing) = (Some(OpenMode::Extend), None),
                (_, Some((.., words))) => words.push(w),
                _ => return unsupported(s),
            }
        }
        let is_shared = |n: &Rc<Tree>| ["MANUAL", "AUTOMATIC"].iter().any(|w| upper(n).ends_with(w));
        for (mode, name, sharing, words) in files {
            let file = self.file(&name)?;
            self.check_index_format(file, s)?;
            let is_sequential = self.files[file].as_ref().is_some_and(|f| f.keyed.is_none());
            if let Some(n) = locking.as_ref().filter(|n| is_sequential && is_shared(n)) {
                return error(n, format!("{} is sequential, so it can only have LOCKING IS EXCLUSIVE", upper(&name)));
            }
            let words: Vec<&str> = words.iter().map(String::as_str).filter(|w| *w != "WITH").collect();
            // GnuCOBOL does not look at it.
            let is_reversed = words == ["REVERSED"] && self.dialect().file_forms_of_micro_focus;
            let no_rewind = match words.as_slice() {
                [] => false,
                _ if is_reversed => false,
                ["NO", "REWIND"] => !self.rules.has_gnucobol_statuses,
                ["LOCK"] if self.rules.has_gnucobol_statuses || self.program.settings.locks_files => false,
                _ => return unsupported(s),
            };
            let with_lock = self.program.settings.locks_files && words == ["LOCK"];
            let locking = locking.as_ref().map(|n| match () {
                _ if is_shared(n) => Locking::Records { is_manual: upper(n).ends_with("MANUAL") },
                // As LOCKING IS EXCLUSIVE of the SELECT.
                _ if self.is_line_sequential(file) => Locking::Exclusive,
                _ => Locking::NoOther,
            });
            let how = self.sharing_of_open(file, mode, &sharing, with_lock)?.or(locking);
            if no_rewind && self.files[file].as_ref().is_some_and(|f| f.keyed.is_some()) {
                return error(s, format!("{} is not a sequential file", text_of(&name)));
            }
            if no_rewind && !matches!(mode, OpenMode::Input | OpenMode::Output) {
                return error(s, "NO REWIND is only for INPUT and OUTPUT");
            }
            if is_reversed {
                self.can_be_reversed(file, mode, s)?;
            }
            // NOT OPTIONAL has an effect for I-O only (HRLHLHPDF209).
            let is_asked = self.files[file].as_ref().is_some_and(|f| !f.is_optional && (mode == OpenMode::Extend || mode == OpenMode::Both && !f.is_not_optional));
            if is_asked {
                self.needs("run.files.missing-for-update", s)?;
            }
            self.add(Operation::Open { file, mode, no_rewind, locking: how, reversed: is_reversed }, s);
            self.debug_file(file, s)?;
            let done = self.declare(file, s);
            self.declared(done, s);
        }
        Ok(())
    }

    /// [MF] REVERSED "can be used only for" sequential files of fixed length opened INPUT (HRLHLHPDFA07).
    fn can_be_reversed(&self, file: FileId, mode: OpenMode, s: &Tree) -> Result<()> {
        let Some(f) = &self.files[file] else { return Ok(()) };
        let what = match f.organization {
            _ if mode != OpenMode::Input => "in another mode than INPUT",
            _ if f.keyed.is_some() || f.is_for_sort => "which is no sequential file",
            Organization::Fixed => return Ok(()),
            Organization::Lines => "which is line sequential",
            _ => "whose records are not of fixed length",
        };
        error(s, format!("not supported: OPEN REVERSED of {}, {what}: it is for the INPUT of record sequential files with records of fixed length (HRLHLHPDFA07)", f.name))
    }

    /// [MF] DELETE FILE (HRLHLHPDF80C).
    pub fn delete_files(&mut self, s: &Rc<Tree>) -> Result<()> {
        for name in s.children_named("fileName") {
            let file = self.file(&name)?;
            self.add(Operation::DeleteFile { file }, s);
            self.debug_file(file, s)?;
            let done = self.declare(file, s);
            self.declared(done, s);
        }
        Ok(())
    }

    /// [MF] What an OPEN tells of who else can have the file open: its SHARING phrase, else WITH LOCK, which is LOCK MODE IS
    /// EXCLUSIVE for this OPEN (HRLHLHPDFA07), unless the SELECT has a SHARING clause, which counts before it (HRLHLHCPRO01U019).
    fn sharing_of_open(&self, file: FileId, mode: OpenMode, phrase: &Option<Rc<Tree>>, with_lock: bool) -> Result<Option<Locking>> {
        let select = self.described(file).1.select.as_ref();
        let has_clause = |clause: &str| select.is_some_and(|c| c.has_child(clause));
        let Some(phrase) = phrase else {
            return Ok((with_lock && !has_clause("sharingClause")).then_some(Locking::NoOther));
        };
        let name = &self.described(file).1.name;
        if self.is_line_sequential(file) {
            return error(phrase, format!("{name} is line sequential, so its OPEN cannot have SHARING (HRLHLHPDFA07)"));
        }
        if has_word(phrase, "NO") {
            return Ok(Some(Locking::NoOther));
        }
        if has_word(phrase, "READ") {
            return Ok(Some(Locking::ReadOnly));
        }
        if mode != OpenMode::Input && !has_clause("lockModeClause") {
            return error(phrase, format!("SHARING WITH ALL OTHER without INPUT needs the LOCK MODE clause for {name} (HRLHLHPDFA07)"));
        }
        Ok(Some(Locking::AllOther))
    }

    /// [MF] Also where it is written with ADVANCING.
    fn is_line_sequential(&self, file: FileId) -> bool {
        let clause = self.described(file).1.select.as_ref().and_then(|c| c.child_named("organizationClause"));
        self.files[file].as_ref().is_some_and(|f| match f.organization {
            Organization::Lines => true,
            Organization::Print => match &clause {
                Some(c) if has_word(c, "LINE") => true,
                Some(c) if has_word(c, "BINARY") => self.program.settings.rm == Some(true),
                Some(c) if has_word(c, "RECORD") => false,
                _ => self.program.settings.sequential_lines,
            },
            _ => false,
        })
    }

    pub fn close(&mut self, s: &Rc<Tree>) -> Result<()> {
        if self.close_window(s)? {
            return Ok(());
        }
        // Each with the words after it.
        let mut files: Vec<(Rc<Tree>, Vec<String>)> = Vec::new();
        for p in parts(s) {
            match (p, files.last_mut()) {
                (Part::Word(w), None) if w == "CLOSE" => {}
                (Part::Word(w), Some((_, words))) => words.push(w),
                (Part::Node(n), _) if n.is_node_named("fileName") => files.push((n, Vec::new())),
                _ => return unsupported(s),
            }
        }
        for (name, words) in files {
            let file = self.file(&name)?;
            let is_keyed = self.files[file].as_ref().is_some_and(|f| f.keyed.is_some());
            let is_indexed = self.files[file].as_ref().and_then(|f| f.keyed.as_ref()).is_some_and(|k| !k.keys.is_empty());
            let words: Vec<&str> = words.iter().map(String::as_str).filter(|w| !matches!(*w, "WITH" | "FOR")).collect();
            let how = match words.as_slice() {
                [] => Closing::Simple,
                ["LOCK"] => Closing::Lock,
                ["NO", "REWIND"] => Closing::NoRewind,
                ["REEL" | "UNIT"] | ["REEL" | "UNIT", "REMOVAL"] | ["REEL" | "UNIT", "NO", "REWIND"] => Closing::Reel,
                _ => return unsupported(s),
            };
            let how = match how {
                Closing::NoRewind | Closing::Reel if is_keyed && !self.rules.has_gnucobol_statuses => {
                    return error(s, format!("{} is not a sequential file", text_of(&name)));
                }
                // GnuCOBOL does not look at these for indexed files.
                Closing::NoRewind | Closing::Reel if is_indexed => Closing::Simple,
                _ => how,
            };
            self.add(Operation::Close { file, how }, s);
            self.debug_file(file, s)?;
            let done = self.declare(file, s);
            self.declared(done, s);
        }
        Ok(())
    }

    pub fn read(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut file, mut into, mut on, mut key) = (None, None, None, None);
        let mut lock = false;
        // [MF] The words of its phrase for locks.
        let mut locks = Vec::new();
        for p in parts(s) {
            match p {
                Part::Word(w) if self.program.settings.locks_files && matches!(w.as_str(), "WITH" | "KEPT" | "NO" | "IGNORE" | "LOCK" | "WAIT") => {
                    if w != "WITH" {
                        locks.push(w);
                    }
                }
                Part::Word(w) if self.is_for_locks(&w) => lock |= matches!(w.as_str(), "LOCK" | "WAIT"),
                Part::Word(w) if w == "NEXT" => on = Some(Reading::Next),
                // GnuCOBOL and Micro Focus (HRLHLHPDFB03) have it. For IBM the parser does not accept it.
                Part::Word(w) if w == "PREVIOUS" && (self.rules.has_gnucobol_statuses || self.program.settings.locks_files) => on = Some(Reading::Previous),
                Part::Word(w) if matches!(w.as_str(), "READ" | "RECORD" | "INTO" | "KEY" | "IS") => {}
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "fileName" => file = Some(self.file(&n)?),
                    "identifier_format2" | "identifier" => into = Some((self.into_place(&n)?, n)),
                    // Fujitsu: KEY with more data names, which is not done.
                    "qualifiedDataName" if key.is_some() => return unsupported(s),
                    "qualifiedDataName" => key = Some(n),
                    "atEnd" | "notAtEnd" | "invalidKey" | "notInvalidKey" | "end" => {}
                    "retryPhrase" if self.rules.has_gnucobol_statuses => {}
                    _ => return unsupported(s),
                },
                _ => return unsupported(s),
            }
        }
        let Some(file) = file else { return unsupported(s) };
        if lock && !upper(s).contains(" ADVANCING ") {
            self.can_lock(file, s)?;
        }
        let access = self.files[file].as_ref().and_then(|f| f.keyed.as_ref()).map(|k| k.access);
        if on == Some(Reading::Previous) {
            if let Some(f) = self.files[file].as_ref().filter(|f| f.keyed.is_none() && !self.rules.has_gnucobol_statuses) {
                return error(s, format!("{} is a sequential file, and READ PREVIOUS is only for relative and indexed files (format 3 of HRLHLHPDFB03)", f.name));
            }
            if self.keyed(file, s)?.is_some_and(|k| k.keys.is_empty()) && self.rules.has_gnucobol_statuses {
                return error(s, "not supported: READ PREVIOUS for a relative file, as cobc 3.2 reads wrong records there");
            }
        }
        let by = match access {
            Some(Access::Random) if on.is_some() => return error(s, "NEXT and PREVIOUS are not possible with ACCESS MODE RANDOM"),
            Some(Access::Random | Access::Dynamic) if on.is_none() => Reading::Key(match &key {
                Some(k) => self.key_for(file, k, false)?.0,
                None => 0,
            }),
            _ if key.is_some() && self.files[file].is_some() => return error(s, "KEY is only for reading by a key"),
            _ => on.unwrap_or(Reading::Next),
        };
        self.check_locks(file, by, &locks, s)?;
        let lock = ReadLocking { phrase: self.phrase_for_locks(file, &locks), retries: self.repeats_read(file, s) };
        let (failed, succeeded, others) = match by {
            Reading::Next | Reading::Previous => ("atEnd", "notAtEnd", ["invalidKey", "notInvalidKey"]),
            Reading::Key(_) => ("invalidKey", "notInvalidKey", ["atEnd", "notAtEnd"]),
        };
        if others.iter().any(|o| s.has_child(o)) && self.files[file].is_some() {
            let text = match by {
                Reading::Next | Reading::Previous => "INVALID KEY is only for reading by a key",
                Reading::Key(_) => "AT END is only for reading the next record",
            };
            return error(s, text);
        }
        self.add(Operation::Read { file, by, handled: s.has_child(failed), lock, is_named: key.is_some() }, s);
        let done = self.declare(file, s);
        self.got_record(file, into, s)?;
        self.debug_read(file, s)?;
        self.either(s, failed, succeeded, context)?;
        self.declared(done, s);
        Ok(())
    }

    /// [MF] How a file which is not line sequential locks its records, by LOCK MODE (HRLHLHPDF209), LOCKING with MS (HRLHLHDMSO01U913), or without a clause AUTOLOCK
    /// (HRCDRHCDIR1F) and RM (HRCDRHCDIR5R); see `record_locks` of cobaltite-runtime.
    fn record_locks(&self, lock_mode: &Option<Rc<Tree>>, locking: &Option<Rc<Tree>>) -> RecordLocks {
        let settings = &self.program.settings;
        let (by, is_multiple) = match (lock_mode, locking) {
            (Some(c), _) => {
                let by = if has_word(c, "MANUAL") { Locks::Manual } else if has_word(c, "AUTOMATIC") { Locks::Automatic } else { Locks::Unknown };
                (by, has_word(c, "MULTIPLE") || has_word(c, "ROLLBACK"))
            }
            (None, Some(c)) if has_word(c, "MANUAL") => (Locks::Manual, true),
            (None, Some(c)) if has_word(c, "EXCLUSIVE") => (Locks::Unknown, false),
            _ if settings.ms || settings.shares_files || settings.rm.is_some() => (Locks::Automatic, false),
            _ => (Locks::Unknown, false),
        };
        RecordLocks { by, is_multiple, on_write: settings.write_locks, detects: settings.detects_locks }
    }

    /// [MF] Whether RETRYLOCK, "$SET: 任意", has this READ repeated until its record is free (HRCDRHCDIR5P): by the last directive before it, FILE STATUS of
    /// the file, and its declaratives. An EXTERNAL file goes by its description in the program with the READ, which no page tells.
    fn repeats_read(&self, file: FileId, s: &Tree) -> bool {
        let has_status = match &self.files[file] {
            Some(f) if f.record_locks.is_some() => f.status.is_some(),
            _ => return false,
        };
        self.program.settings_at(s).repeats_reads(has_status, self.has_declarative_for(file))
    }

    /// [MF] What the words of the phrase for locks of a READ, which [`Self::check_locks`] took, are. With MS, WAIT is documentary (HRLHLHDMSO01U915).
    fn phrase_for_locks(&self, file: FileId, words: &[String]) -> ReadLock {
        let has = |word: &str| words.iter().any(|w| w == word);
        let has_clause = || self.described(file).1.select.as_ref().is_some_and(|c| c.has_child("lockModeClause"));
        match () {
            _ if has("IGNORE") => ReadLock::Ignore,
            _ if has("NO") => ReadLock::NoLock,
            _ if has("LOCK") => ReadLock::Lock,
            _ if has("WAIT") && !(self.program.settings.ms && !has_clause()) => ReadLock::Wait,
            _ => ReadLock::None,
        }
    }

    /// [MF] The phrase for locks of a READ: whether the file can have it (HRLHLHPDFB03, and the messages of the compiler). What it does is in
    /// `record_locks` of cobaltite-runtime.
    fn check_locks(&self, file: FileId, by: Reading, words: &[String], s: &Rc<Tree>) -> Result<()> {
        let Some(f) = self.files[file].as_ref().filter(|_| !words.is_empty()) else { return Ok(()) };
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let phrase = format!("WITH {}", words.join(" "));
        let name = &f.name;
        let clause = self.described(file).1.select.as_ref().and_then(|c| c.child_named("lockModeClause"));
        let settings = &self.program.settings;
        // MS: WAIT is documentary (HRLHLHDMSO01U915), and LOCK is for the relative and indexed files, which it shares.
        if settings.ms && clause.is_none() {
            return match words.as_slice() {
                ["WAIT"] => Ok(()),
                ["LOCK"] | ["LOCK", "WAIT"] if f.keyed.is_some() && f.shares_file == Some(Shares::Records) => Ok(()),
                _ => error(s, format!("not supported: READ {phrase} for {name} with MS (HRLHLHDMSO01U915)")),
            };
        }
        if self.is_line_sequential(file) {
            return error(s, format!("{name} is line sequential, so its READ cannot have {phrase} (format 2 of HRLHLHPDFB03)"));
        }
        let is_multiple = clause.as_ref().is_some_and(|c| has_word(c, "MULTIPLE") || has_word(c, "ROLLBACK"));
        let mode = match &clause {
            Some(c) => ["EXCLUSIVE", "MANUAL", "AUTOMATIC"].into_iter().find(|w| has_word(c, w)),
            // AUTOLOCK, and RM, are LOCK MODE IS AUTOMATIC for the files without the clause (HRCDRHCDIR1F, HRCDRHCDIR5R).
            None => (settings.shares_files || settings.rm.is_some()).then_some("AUTOMATIC"),
        };
        let told = mode.map_or("no LOCK MODE clause".to_string(), |m| format!("LOCK MODE IS {m}"));
        match (words.as_slice(), mode) {
            (["WAIT"], _) => Ok(()),
            (["NO", "LOCK"], Some("MANUAL" | "AUTOMATIC")) => Ok(()),
            (["NO", "LOCK"], _) => error(s, format!("{name} has {told}, so its records are not locked and READ cannot have {phrase} (COBCH0350, HRERRHSERR9V; HRLHLHPDFB03)")),
            // With several records too, by HRLHLHPDF611.
            (["LOCK"], Some("MANUAL")) => Ok(()),
            (["KEPT", "LOCK"], Some("MANUAL")) if is_multiple => Ok(()),
            (["LOCK"] | ["KEPT", "LOCK"], Some("EXCLUSIVE")) => {
                error(s, format!("{name} has {told}, so READ cannot have {phrase} (COBCH0351, HRERRHSERR9W; HRLHLHPDFB03)"))
            }
            (["KEPT", "LOCK"], _) if !is_multiple => {
                error(s, format!("{name} does not lock several records, so READ cannot have {phrase} (COBCH0352, HRERRHSERR9X; HRLHLHPDFB03)"))
            }
            (["LOCK"] | ["KEPT", "LOCK"], _) => error(s, format!("{name} has {told}, and READ {phrase} is only for LOCK MODE IS MANUAL (HRLHLHPDFB03)")),
            (["IGNORE", "LOCK"], _) => {
                let is_indexed = f.keyed.as_ref().is_some_and(|k| !k.keys.is_empty());
                match f.keyed.is_some() && (is_indexed || !matches!(by, Reading::Key(_))) {
                    true => Ok(()),
                    false => error(s, format!("READ {phrase} is only for relative files read in sequence and for indexed files, not for {name} (formats 1 and 4 of HRLHLHPDFB03)")),
                }
            }
            _ => error(s, format!("not supported: READ {phrase}, which no format of READ has (HRLHLHPDFB03)")),
        }
    }

    /// Words of phrases for locks. They do nothing, as there is only one run unit.
    fn is_for_locks(&self, word: &str) -> bool {
        self.rules.has_gnucobol_statuses
            && matches!(word, "WITH" | "LOCK" | "NO" | "KEPT" | "IGNORE" | "IGNORING" | "WAIT" | "ADVANCING" | "ON")
    }

    /// With LOCK AUTOMATIC, GnuCOBOL has no phrases for locks.
    fn can_lock(&self, file: FileId, s: &Tree) -> Result<()> {
        let file = self.described(file).1;
        let clause = file.select.as_ref().and_then(|f| f.child_named("lockModeClause"));
        match clause.is_some_and(|c| upper(&c).split(' ').any(|w| w == "AUTOMATIC")) {
            true => error(s, format!("{} has LOCK AUTOMATIC, so there can be no phrase for locks", file.name)),
            false => Ok(()),
        }
    }

    /// For GnuCOBOL this only tells that it went well, also for a closed file.
    pub fn unlock(&mut self, s: &Rc<Tree>) -> Result<()> {
        // Micro Focus: UNLOCK frees all record locks which the run unit holds on the file (HRLHLHPDFC0A of
        // Visual COBOL 11.0), with MS those of LOCKING IS MANUAL (atamso of Server Express 4.0 SP2). The file has to be open.
        // [ACU] UNLOCK ALL, of all files (format 2, p. 6-363).
        if !s.has_child("fileName") {
            return unsupported(s);
        }
        let open_needed = !self.rules.has_gnucobol_statuses;
        if open_needed && !(self.dialect().unlock_statement || self.program.settings.ms) {
            return unsupported(s);
        }
        let name = part(s, "fileName")?;
        let file = self.file(&name)?;
        self.add(Operation::Unlock { file, open_needed }, s);
        Ok(())
    }

    /// The INTO phrase of READ and RETURN: design/files.md, "INTO of a file with one record description".
    pub fn got_record(&mut self, file: FileId, into: Option<(Place, Rc<Tree>)>, s: &Rc<Tree>) -> Result<()> {
        let Some((to, node)) = into else { return Ok(()) };
        // That it is not there is an error already.
        let Some(f) = self.files[file].clone() else {
            // The description failed (such as a record which is a bit data item): what the MOVE of INTO refuses is still told.
            let (program, description) = self.described(file);
            let (records, name) = (description.records.clone(), description.name.clone());
            if let ([one], Some((_, l))) = (&records[..], self.around(program)) {
                if l.is_bits(*one) {
                    if let Ok(place) = self.bits_place_of(program, *one, &node, Vec::new()) {
                        let place = Place { name: l.program.items[*one].name.clone().unwrap_or_else(|| name), ..place };
                        self.move_into(place, to, &node, false, true, s)?;
                    }
                }
            }
            return Ok(());
        };
        let (_, description) = self.described(file);
        if let Some(clause) = cobaltite_semantics::into::varying_clause(description) {
            self.needs("run.files.into-with-varying", &clause)?;
        }
        let is_group_move = cobaltite_semantics::into::is_group_move(self.program, description, s, self.rules.into_with_varying, has_lines(&f));
        let one = self.only_record(file, &node)?;
        // GnuCOBOL moves the characters of the record, whatever its description is, also a group (measured with cobc 3.2 and -std=default, ibm
        // and mf).
        let is_gnucobol = self.rules.surroundings == cobaltite_rules::Surroundings::GnuCobol;
        let is_characters = is_gnucobol && !one.as_ref().is_some_and(|p| p.kind.is_national());
        let is_number = matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) || to.kind.numeric_editing().is_some();
        if one.as_ref().is_some_and(|p| !matches!(&*p.kind, Kind::Text | Kind::RightText)) && !(is_group_move || is_characters) {
            self.needs_renames(&to, &node)?;
        }
        let sent = self.sent_by_into(&f, one.as_ref(), &to, is_group_move || is_characters);
        let to = if is_group_move { as_group(to) } else { to };
        let (yes, next) = (self.block(), self.block());
        self.end(End::Branch { condition: Condition::Succeeded, yes, no: next }, s, yes);
        let compared = |relation, length: &Place, n: usize| Condition::Numbers(Expression::Item(length.clone()), relation, Expression::Number(Decimal::new(n as i128, 0)));
        match (sent, &f.length_read) {
            (Sent::CharactersByLength { short, described }, Some(length)) => {
                // What was read is shorter than the description: only the bytes read are sent.
                let cut = described.cut.as_deref().expect("a description with an OCCURS DEPENDING ON");
                let num = |n: i128| Expression::Number(Decimal::new(n, 0));
                let missing = crate::operands::binary(Operator::Subtract, num(cut.max as i128), cut.count.clone());
                let bytes = crate::operands::binary(Operator::Multiply, missing, num(cut.stride as i128));
                let mut actual = crate::operands::binary(Operator::Subtract, num(described.size as i128), bytes);
                crate::operands::shape(&mut actual, 0, cobaltite_runtime::MAX_DIGITS);
                let condition = Condition::Numbers(Expression::Item(length.clone()), Relation::Less, actual);
                let (short_at, described_at, after) = (self.block(), self.block(), self.block());
                self.end(End::Branch { condition, yes: short_at, no: described_at }, s, short_at);
                let told = one.is_some() && !(is_group_move || is_characters);
                self.move_into(short, to.clone(), &node, is_number, told, s)?;
                self.end(End::Jump(after), s, described_at);
                self.move_into(described, to, &node, is_number, told, s)?;
                self.end(End::Jump(after), s, after);
            }
            // A description with an OCCURS DEPENDING ON, without the length read: its own length (not reached today).
            (Sent::CharactersByLength { described, .. }, None) => {
                let told = one.is_some() && !(is_group_move || is_characters);
                self.move_into(described, to, &node, is_number, told, s)?;
            }
            (Sent::Characters(from), length) => {
                // The record can be longer than what is sent.
                if let (Some(cut), Some(length)) = (&from.cut, length) {
                    let most = cut.max as usize;
                    if most < f.record.size && length_of_cut(&from).is_some_and(|l| is_at(l, length)) {
                        let set = Operation::Move { from: Operand::Number(Decimal::new(most as i128, 0), 9), to: vec![length.clone()] };
                        self.when(compared(Relation::Greater, length, most), s, |l| l.add(set, s));
                    }
                }
                self.move_into(from, to, &node, is_number, one.is_some() && !(is_group_move || is_characters), s)?;
            }
            // The bytes which were read are enough: of a whole record the item is moved, as MOVE does it.
            (Sent::Item { item, bytes: Some(bytes) }, Some(length)) => {
                let (short, whole, after) = (self.block(), self.block(), self.block());
                self.end(End::Branch { condition: compared(Relation::Less, length, item.size), yes: short, no: whole }, s, short);
                self.move_into(bytes, to.clone(), &node, is_number, true, s)?;
                self.end(End::Jump(after), s, whole);
                self.move_into(item, to, &node, is_number, true, s)?;
                self.end(End::Jump(after), s, after);
            }
            (Sent::Item { item, .. }, length) => {
                // A value: what READ left undefined is used, where the rest is not followed (`undefined::tracks`). HOSTFD has marks.
                if let Some(length) = length.as_ref().filter(|_| self.rules.rest_of_area == RestOfArea::Undefined) {
                    let text = crate::undefined::message(&item.name, &f.name);
                    self.when(compared(Relation::Less, length, item.size), s, |l| l.add(Operation::Fail(text), s));
                }
                self.move_into(item, to, &node, is_number, true, s)?;
            }
        }
        self.end(End::Jump(next), s, next);
        Ok(())
    }

    /// The MOVE of INTO, which is a written one: [`Self::move_checked`]. `is_told`: what MOVE cannot do is told with what
    /// INTO is, where [`crate::statements::check_move`] says so.
    fn move_into(&mut self, from: Place, to: Place, node: &Rc<Tree>, is_number: bool, is_told: bool, s: &Rc<Tree>) -> Result<()> {
        let verb = if s.is_node_named("returnStatement") { "RETURN" } else { "READ" };
        let is_other = |k: &Kind| matches!(k, Kind::Pointer(_) | Kind::Object | Kind::Dbcs(..));
        let refused = match is_told && !is_other(&from.kind) && !is_other(&to.kind) {
            true => crate::statements::check_move(&Operand::Item(from.clone()), &to.name, &to.kind, node).err(),
            false => None,
        };
        let name = from.name.clone();
        let from = Operand::Item(from);
        // A bit data item, a pointer or an index is handled in a MOVE by the statement itself; INTO does the same.
        if self.program.settings.rules.has_micro_focus_bits() {
            let has_bits = |p: &Place| matches!(&*p.kind, Kind::Bits(_));
            if matches!(&from, Operand::Item(p) if has_bits(p)) || has_bits(&to) {
                if matches!(&from, Operand::Item(p) if matches!(&*p.kind, Kind::Pointer(_))) {
                    return error(node, format!("not supported: moving {} to a bit data item", name));
                }
                if matches!(&*to.kind, Kind::Pointer(_)) {
                    return error(node, format!("{} is a pointer, and cannot be used here", to.name));
                }
                return self.move_bits(from, false, vec![(to, node.clone())], s);
            }
        }
        if matches!(&from, Operand::Item(p) if matches!(&*p.kind, Kind::Pointer(_))) {
            if self.move_address(|| name.clone(), &Value::Operand(from.clone()), std::slice::from_ref(node), s)?.is_some() {
                return Ok(());
            }
        }
        if self.program.settings.rules.run.surroundings == Some(cobaltite_rules::Surroundings::MicroFocus) {
            let is_index = |p: &Place| {
                p.item.is_some_and(|i| self.owner(p).program.items[i].usage == Usage::Index)
            };
            let indexed = match &from {
                Operand::Item(p) if is_index(p) => Some(p.name.clone()),
                _ if is_index(&to) => Some(to.name.clone()),
                _ => None,
            };
            if let Some(indexed) = indexed {
                return error(node, format!("{} is an index, which cannot be an operand of MOVE, only of SET (HRLHLHPDFA02)", indexed.to_uppercase()));
            }
        }
        if matches!(&*to.kind, Kind::Pointer(_)) {
            return error(node, format!("{} is a pointer, and cannot be used here", to.name));
        }
        self.move_checked(from, vec![(to, node.clone())], s).map_err(|e| match refused.is_some_and(|r| r.text == e.text) {
            true => Error { text: e.text + &cobaltite_semantics::into::as_move(verb, &name, is_number), ..e },
            false => e,
        })
    }

    /// The item of INTO: a bit data item or bit group as bits, as a MOVE takes it; otherwise as any name.
    pub(crate) fn into_place(&self, node: &Rc<Tree>) -> Result<Place> {
        if self.program.settings.rules.has_micro_focus_bits() {
            if let Some(place) = self.bits_place(node)? {
                return Ok(place);
            }
        }
        let place = self.any_place(node, Length::Received)?;
        if matches!(&*place.kind, Kind::Pointer(_)) {
            return Ok(place);
        }
        self.target(node)
    }

    /// The record of a file which has one description, with the name of that.
    fn only_record(&self, file: FileId, node: &Rc<Tree>) -> Result<Option<Place>> {
        let (program, description) = self.described(file);
        let (&[one], Some((_, l))) = (description.records.as_slice(), self.around(program)) else { return Ok(None) };
        let item = &l.program.items[one];
        let name = item.name.clone().unwrap_or_else(|| description.name.clone());
        let place = match l.is_bits(one) {
            true => self.bits_place_of(program, one, node, Vec::new())?,
            false => self.place_in(Some(Target { program, definition: Definition::Item(one) }), node, Vec::new(), Length::Sent)?,
        };
        Ok(Some(Place { name, ..place }))
    }

    /// What INTO sends to the item `to`. `as_characters`: the record as its characters, whatever `one`, its only description, is.
    fn sent_by_into(&self, f: &File, one: Option<&Place>, to: &Place, as_characters: bool) -> Sent {
        // As many as were read, where the rest of the area is not that of a record.
        let as_read = |kind: Rc<Kind>, size: usize, length: &Place| {
            let cut = Cut::of_length(length, size);
            // With its item, as characters which are none are taken for a group.
            let (item, name) = one.map_or((None, &f.record.name), |p| (p.item, &p.name));
            Place { kind, size, cut: Some(Box::new(cut)), item, name: name.clone(), ..f.record.clone() }
        };
        let whole = |kind: Rc<Kind>, size: usize| match one {
            // With as many occurrences as its table has.
            Some(item) if item.size == size => Place { kind, ..item.clone() },
            Some(item) => Place { kind, size, item: item.item, name: item.name.clone(), ..f.record.clone() },
            None => Place { kind, size, ..f.record.clone() },
        };
        let characters = |kind: Rc<Kind>, size: usize| match &f.length_read {
            Some(length) => as_read(kind, size, length),
            None => whole(kind, size),
        };
        let text = || Rc::new(Kind::Text);
        let Some(item) = one else {
            return Sent::Characters(characters(if as_characters { text() } else { f.record.kind.clone() }, f.record.size));
        };
        // IBM: "the record is truncated on the right to the maximum record definition size" (Enterprise COBOL 6.5 Language Reference, p. 439).
        let size = if self.rules.rest_of_area == RestOfArea::Undefined { item.size } else { f.record.size };
        if as_characters {
            let sent = characters(text(), size);
            // For GnuCOBOL it is no item, so that no group is found in it.
            let is_gnucobol = self.rules.surroundings == cobaltite_rules::Surroundings::GnuCobol;
            return Sent::Characters(Place { item: sent.item.filter(|_| !is_gnucobol), ..sent });
        }
        let is_dbcs = |p: &Place| matches!(&*p.kind, Kind::Dbcs(..));
        let is_value = matches!(&*item.kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_) | Kind::Object | Kind::Bits(_)) || item.kind.numeric_editing().is_some();
        if !is_value && !is_dbcs(item) {
            // MOVE to a DBCS item asks how long the sender is (`dbcs_move` of `moved.rs`): that of a whole record is known.
            return match f.length_read.as_ref().filter(|_| is_dbcs(to)) {
                Some(length) => Sent::Item { item: whole(item.kind.clone(), size), bytes: Some(as_read(item.kind.clone(), size, length)) },
                // Characters or a group whose description has an OCCURS DEPENDING ON: the shorter of the length read and the description.
                None if one.is_some_and(|p| p.slides.is_none() && p.cut.as_deref().is_some_and(|c| c.within.is_empty())) && f.length_read.is_some() => {
                    let length = f.length_read.as_ref().expect("is some");
                    let kind = item.kind.clone();
                    Sent::CharactersByLength { short: as_read(kind.clone(), size, length), described: Place { kind, ..item.clone() } }
                }
                None => Sent::Characters(characters(item.kind.clone(), size)),
            };
        }
        let is_number = matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) || to.kind.numeric_editing().is_some();
        let to_group = self.traits(to).is_group;
        // Its bytes are its characters: an unsigned integer of USAGE DISPLAY without P, and an edited one.
        let has_characters = match &*item.kind {
            Kind::Number(n) => matches!(n.repr, Repr::Zoned(_)) && !n.signed && n.scale == 0,
            Kind::Edited(_) => is_value,
            _ => false,
        };
        // The bytes which were read are enough where no number is needed.
        let takes_bytes = to_group || !is_number && has_characters && !is_dbcs(to);
        let bytes = f.length_read.as_ref().filter(|_| takes_bytes).map(|length| as_read(text(), item.size, length));
        Sent::Item { item: item.clone(), bytes }
    }

    /// The phrases for what can happen with a record.
    pub fn either(&mut self, s: &Rc<Tree>, failed: &str, succeeded: &str, context: Context) -> Result<()> {
        let cases = (crate::statements::case_of(failed), crate::statements::case_of(succeeded));
        let body = |n: &str| s.child_named(n).and_then(|p| p.child_named("nestedStatements"));
        let (failed, succeeded) = (body(failed), body(succeeded));
        if failed.is_none() && succeeded.is_none() {
            return Ok(());
        }
        // With any other error none is executed.
        let (after, otherwise) = (self.block(), self.block());
        let start = |l: &mut Self, body: &Option<Rc<Tree>>| if body.is_some() { l.block() } else { after };
        let starts = (start(self, &failed), start(self, &succeeded));
        self.cases = Some(crate::statements::Cases::yes(&cases.0));
        self.end(End::Branch { condition: Condition::Failed, yes: starts.0, no: otherwise }, s, otherwise);
        self.cases = Some(crate::statements::Cases::yes(&cases.1));
        self.end(End::Branch { condition: Condition::Succeeded, yes: starts.1, no: after }, s, after);
        for (start, body) in [(starts.0, failed), (starts.1, succeeded)] {
            self.body(start, body, after, s, context);
        }
        Ok(())
    }

    /// Whether there is an INVALID KEY, which only some files can have.
    fn handles_key(&self, file: FileId, s: &Rc<Tree>) -> Result<bool> {
        if s.has_child("invalidKey") || s.has_child("notInvalidKey") {
            self.keyed(file, s)?;
        }
        Ok(s.has_child("invalidKey"))
    }

    /// Which key of a file this is, and its length. With `or_part` it can also
    /// be the first part of one.
    fn key_for(&self, file: FileId, name: &Rc<Tree>, or_part: bool) -> Result<(usize, usize)> {
        if let Some(i) = self.split_key(file, name) {
            let key = &self.files[file].as_ref().and_then(|f| f.keyed.as_ref()).expect("it has the key").keys[i];
            return Ok((i, key.length()));
        }
        let place = self.place(name, Length::Sent)?;
        let Some(f) = &self.files[file] else { return Ok((0, 0)) };
        let Some(keyed) = &f.keyed else { return error(name, format!("{} has no keys", f.name)) };
        if let Some(number) = &keyed.number {
            if (number.area, number.address, number.size) == (place.area, place.address, place.size) {
                return Ok((0, place.size));
            }
        }
        if let Some(at) = self.within(&place, &f.record) {
            if let Some(i) = keyed.keys.iter().position(|k| k.more.is_empty() && k.place == at) {
                return Ok((i, at.len()));
            }
            let fits = |k: &&(usize, &Key)| or_part && k.1.more.is_empty() && k.1.place.start == at.start && at.end <= k.1.place.end;
            let found: Vec<_> = keyed.keys.iter().enumerate().filter(|k| fits(&k)).collect();
            if let &[(i, _)] = &found[..] {
                return Ok((i, at.len()));
            }
        }
        error(name, format!("{} is not a key of {}", place.name, f.name))
    }

    pub fn delete(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "DELETE" | "RECORD") => {}
                Part::Node(n) if n.is_node_named("retryPhrase") && self.rules.has_gnucobol_statuses => {}
                Part::Node(n) if matches!(n.name(), Some("fileName" | "invalidKey" | "notInvalidKey" | "end")) => {}
                _ => return unsupported(s),
            }
        }
        let file = self.file(&part(s, "fileName")?)?;
        self.keyed(file, s)?;
        self.add(Operation::Delete { file, handled: s.has_child("invalidKey") }, s);
        self.debug_file(file, s)?;
        self.either_key(file, s, context)
    }

    pub fn start(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut by, mut key, mut size) = (Relation::Equal, None, None);
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "START" | "KEY") => {}
                // MS: LOCK and WAIT are documentary (HRLHLHDMSO01U916).
                Part::Word(w) if matches!(w.as_str(), "LOCK" | "WAIT") && self.program.settings.ms => {}
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "fileName" | "invalidKey" | "notInvalidKey" | "end" => {}
                    "relop" => by = relation(&n)?,
                    // Fujitsu: KEY with more data names, which is not done.
                    "identifier" if key.is_some() => return unsupported(s),
                    "identifier" => key = Some(n),
                    "size" if self.dialect().file_forms_of_micro_focus => size = Some(n),
                    _ => return unsupported(s),
                },
                _ => return unsupported(s),
            }
        }
        let file = self.file(&part(s, "fileName")?)?;
        let Some(keyed) = self.keyed(file, s)? else { return Ok(()) };
        if keyed.access == Access::Random {
            return error(s, "START is not possible with ACCESS MODE RANDOM");
        }
        if keyed.keys.is_empty() && keyed.number.is_none() {
            return error(s, "START needs a RELATIVE KEY");
        }
        let first = keyed.keys.first().map_or(0, |k| k.length());
        let is_named = key.is_some();
        let (key, length) = key.map_or(Ok((0, first)), |k| self.key_for(file, &k, true))?;
        let relation = match by {
            Relation::Less => Start::Less,
            Relation::LessOrEqual => Start::LessOrEqual,
            Relation::Equal => Start::Equal,
            Relation::GreaterOrEqual => Start::GreaterOrEqual,
            Relation::Greater => Start::Greater,
            Relation::NotEqual => return unsupported(s),
        };
        let size = size.map(|n| self.size_of_key(file, key, &n)).transpose()?;
        // SIZE counts "the number of characters in the key" (HRLHLHPDFC05), of the whole one also where KEY names its first part.
        let length = match self.files[file].as_ref().and_then(|f| f.keyed.as_ref()?.keys.get(key)) {
            Some(whole) if size.is_some() => whole.length(),
            _ => length,
        };
        self.add(Operation::Start { file, key, length, size, relation, handled: s.has_child("invalidKey"), is_named }, s);
        self.debug_file(file, s)?;
        self.either_key(file, s, context)
    }

    /// [MF] WITH SIZE of a START: how many characters of the key are compared, an integer or an elementary integer item (HRLHLHPDFC05); "greater than
    /// zero and no bigger than the key being used" (fcd-key-length of fhexfh, Server Express 2.0, which is for indexed files).
    fn size_of_key(&self, file: FileId, key: usize, size: &Rc<Tree>) -> Result<Expression> {
        let Some(node) = nodes(size).into_iter().next() else { return unsupported(size) };
        let Some(f) = &self.files[file] else { return Ok(Expression::Number(Decimal::new(1, 0))) };
        let Some(key) = f.keyed.as_ref().and_then(|k| k.keys.get(key)) else {
            return error(size, format!("not supported: START WITH SIZE for {}, which is not an indexed file (fhexfh)", f.name));
        };
        let value = self.value(&node)?;
        if let Value::Operand(Operand::Item(p)) = &value {
            if !matches!(&*p.kind, Kind::Number(n) if n.scale == 0) {
                return error(&node, format!("not supported: START WITH SIZE {}, which is not an elementary integer item (HRLHLHPDFC05)", p.name));
            }
        }
        let e = self.integer_of(value, &node)?;
        if let Expression::Number(n) = &e {
            let policy = &self.program.settings.rules.unspecified;
            cobaltite_runtime::connection::key_size(n.to_integer(), key.length(), &f.name, policy).or_else(|why| error(size, why))?;
        }
        Ok(e)
    }

    /// The declarative, and the phrases for what can happen with a key.
    fn either_key(&mut self, file: FileId, s: &Rc<Tree>, context: Context) -> Result<()> {
        let done = self.declare(file, s);
        self.either(s, "invalidKey", "notInvalidKey", context)?;
        self.declared(done, s);
        Ok(())
    }

    /// The record of WRITE, REWRITE and RELEASE, after the MOVE of a FROM
    /// phrase.
    pub fn record_of(&mut self, s: &Rc<Tree>, from: Option<Rc<Tree>>, for_sort: bool) -> Result<(FileId, Place)> {
        let name = part(s, "recordName")?;
        let record = self.place(&only(&name)?, Length::Sent)?;
        let owner = self.owner(&record);
        let file = record.item.map(|i| &owner.program.items[i]).filter(|i| i.parent.is_none()).and_then(|i| i.file);
        let Some(file) = file else { return error(&name, format!("{} is not the record of a file", record.name)) };
        let file = self.file_in(owner.id, file);
        let description = self.described(file).1;
        if description.is_sort_file != for_sort {
            let text = if for_sort { "is not for SORT" } else { "is only for SORT and MERGE" };
            return error(&name, format!("{} {text}", description.name));
        }
        if let Some(from) = from {
            // "MOVE identifier-1 TO record-name-1" (Enterprise COBOL 6.4 Language Reference, WRITE statement; HRLHLHPDFC0E, HRLHLHPDFB05): the
            // record is a receiver, whatever number of occurrences it has until then.
            let to = only(&name)?;
            // [MF] NOIOCONV: WRITE FROM an item is a move of groups, of which nothing is asked (HRCDRHCDIR3U).
            let sent = match cobaltite_semantics::into::is_group_from(self.program, s) {
                true => self.sent_value(&from, s)?.0,
                false => return self.move_one(&from, vec![to], s).map(|()| (file, record)),
            };
            match sent {
                Value::Operand(Operand::Item(p)) if !matches!(*p.kind, Kind::Object) => {
                    let to = self.target(&to)?;
                    self.move_to(Operand::Item(as_group(p)), vec![(as_group(to), from)], s)?;
                }
                // An object reference is refused there.
                _ => self.move_one(&from, vec![to], s)?,
            }
        }
        Ok((file, record))
    }

    pub fn write(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut from, mut advance, mut before, mut lock) = (None, None, None, false);
        let mut after_one = false;
        for p in parts(s) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "WITH" | "NO" | "LOCK" if self.rules.has_gnucobol_statuses => lock = true,
                    "BEFORE" | "AFTER" => before = Some(w == "BEFORE"),
                    "PAGE" => advance = Some(Advance::Page),
                    "WRITE" | "FROM" | "ADVANCING" | "LINE" | "LINES" => {}
                    _ => return unsupported(s),
                },
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "recordName" | "invalidKey" | "notInvalidKey" | "atEndOfPage" | "notAtEndOfPage" | "end" => {}
                    "retryPhrase" if self.rules.has_gnucobol_statuses => {}
                    "identifier" | "literal" if before.is_none() => from = Some(n),
                    "identifier" | "mnemonicName" | "integer" | "zero" if before.is_some() => {
                        advance = Some(match self.channel(&n)? {
                            Some(crate::environment::Channel::Advance(advance)) => advance,
                            Some(crate::environment::Channel::AfterOne) => {
                                after_one = true;
                                Advance::Lines(Expression::Number(Decimal::new(1, 0)))
                            }
                            None => Advance::Lines(self.integer_of(self.number_value(&n)?, &n)?),
                        });
                    }
                    _ => return unsupported(s),
                },
            }
        }
        if before.is_some() != advance.is_some() {
            return unsupported(s);
        }
        if after_one {
            before = Some(false);
        }
        let (file, record) = self.record_of(s, from, false)?;
        if lock {
            self.can_lock(file, s)?;
        }
        let handled = self.handles_key(file, s)?;
        if let Some(f) = self.files[file].as_ref().filter(|f| f.has_reports) {
            return error(s, format!("WRITE is not possible for {}, as it is for reports", f.name));
        }
        let has_page = s.has_child("atEndOfPage") || s.has_child("notAtEndOfPage");
        if advance.is_some() || has_page {
            self.needs_all(&RULES_OF_LINES, "WRITE for lines and pages of a printer", s)?;
        }
        if let (true, Some(f)) = (has_page, &self.files[file]) {
            // For GnuCOBOL a page without LINAGE has no end.
            if f.keyed.is_some() || f.linage.is_none() && !self.rules.pages_have_whole_lines {
                return error(s, format!("END-OF-PAGE is not possible for {}, as it has no LINAGE", f.name));
            }
        }
        if let (Some(_), Some(f)) = (&advance, &mut self.files[file]) {
            if f.organization == Organization::Lines && !self.rules.lines_of_micro_focus {
                return error(s, "not supported: ADVANCING for a file which is LINE SEQUENTIAL");
            }
            if f.keyed.is_some() {
                return error(s, format!("ADVANCING is not possible for {}", f.name));
            }
            if !matches!(f.organization, Organization::LineAdvancing | Organization::Lines) {
                f.organization = Organization::Print;
            }
        }
        self.check_advance_of_lines(file, advance.as_ref(), before == Some(true), s)?;
        self.debug_record(s)?;
        self.add(Operation::Write { file, record, advance, before: before == Some(true), handled }, s);
        self.clear_after_write(file, s)?;
        if has_page {
            let done = self.declare(file, s);
            self.either(s, "atEndOfPage", "notAtEndOfPage", context)?;
            self.declared(done, s);
            return Ok(());
        }
        self.either_key(file, s, context)
    }

    /// [MF] Format 1 of WRITE is for files which are LINE SEQUENTIAL too, and BEFORE ADVANCING n LINES with n of 1 or more ends
    /// the line and leaves n - 1 empty ones (HRLHLHPDFC0E), each with x"0A" on UNIX; on Windows no page tells whether an empty one has
    /// x"0D0A" or x"0A". Other phrases put control characters there in addition to the end of the
    /// line (system-reference-2-54 of COBOL for UNIX 5.0), which no page tells: UFI042. Where the number is an item, the file asks when
    /// it is written. In COBOL 3.2 such a file must not have the phrase (file.1).
    fn check_advance_of_lines(&self, file: FileId, advance: Option<&Advance>, before: bool, s: &Tree) -> Result<()> {
        let Some(f) = self.files[file].as_ref().filter(|f| f.organization == Organization::Lines) else { return Ok(()) };
        if advance.is_some() && !self.program.settings.rules.mf_line_sequential_may_advance() {
            return error(s, format!("WRITE with ADVANCING is not possible for {}: in COBOL 3.2 and earlier a file which is LINE SEQUENTIAL must not have BEFORE or AFTER (File Formats, file.1); write the empty lines as records", f.name));
        }
        let what = match advance {
            Some(Advance::Page) if before => "BEFORE ADVANCING PAGE".to_string(),
            Some(Advance::Page) => "AFTER ADVANCING PAGE".to_string(),
            Some(_) if !before => "AFTER ADVANCING".to_string(),
            Some(Advance::Lines(Expression::Number(n))) => match n.to_integer().and_then(|n| usize::try_from(n).ok()) {
                Some(n) if cobaltite_runtime::files::is_untold_advance(n, f.windows == Some(true)) => format!("BEFORE ADVANCING {n} LINES"),
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        let place = format!("not supported: WRITE {what} for the file {}, which is LINE SEQUENTIAL", f.name);
        self.decide("UFI042", &place).map(drop).or_else(|why| error(s, why))
    }

    /// FDCLEAR of Micro Focus (HRCDRHCDIR35): after each WRITE the record area has the value of DEFAULTBYTE, unless the
    /// file has SAME RECORD AREA. A WRITE with an invalid key or beyond the boundaries of the file leaves the area as
    /// it is (HRLHLHPDFC0E); one which fails otherwise, as for a closed file, clears it: our reading. It is as at the
    /// SELECT of the file: with `$SET` before and after a SELECT it is for that file only.
    fn clear_after_write(&mut self, file: FileId, s: &Rc<Tree>) -> Result<()> {
        let (program, described) = self.described(file);
        let owner = self.around(program).map_or(self.program, |(_, l)| l.program);
        if !described.select.as_ref().map_or(&*owner.settings, |s| owner.settings_of_select(s)).clears_after_write {
            return Ok(());
        }
        let Some(f) = self.files[file].as_ref() else {
            return error(s, "not supported: FDCLEAR for the file of another program");
        };
        if f.shares_record {
            return Ok(());
        }
        let byte = match self.rules.first_value {
            FirstValue::Spaces => b' ',
            FirstValue::LowValues => 0,
            FirstValue::Byte(byte) => byte,
            FirstValue::Initialized => return error(s, "not supported: FDCLEAR without DEFAULTBYTE\"32\" or \"0\""),
        };
        let to = f.record.clone();
        let mut bytes = vec![byte; to.size];
        // The null bytes of COMP-6"1" are as at the start, where the area has the value of DEFAULTBYTE too.
        let records = described.records.clone();
        for (_, at) in self.around(program).map_or(&*self, |(_, l)| l).null_bytes_of(&records)? {
            if let Some(b) = bytes.get_mut(at) {
                *b = 0;
            }
        }
        let pieces = vec![(0, bytes)];
        let (fill, next) = (self.block(), self.block());
        self.end(End::Branch { condition: Condition::AreaKept, yes: next, no: fill }, s, fill);
        self.add(Operation::Fill { to, pieces }, s);
        self.end(End::Jump(next), s, next);
        Ok(())
    }

    pub fn rewrite(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut from, mut lock) = (None, false);
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "REWRITE" | "FROM") => {}
                Part::Word(w) if self.is_for_locks(&w) => lock = true,
                Part::Node(n) if n.is_node_named("retryPhrase") && self.rules.has_gnucobol_statuses => {}
                Part::Node(n) if matches!(n.name(), Some("recordName" | "invalidKey" | "notInvalidKey" | "end")) => {}
                Part::Node(n) if matches!(n.name(), Some("identifier" | "literal")) => from = Some(n),
                _ => return unsupported(s),
            }
        }
        let (file, record) = self.record_of(s, from, false)?;
        if lock {
            self.can_lock(file, s)?;
        }
        let handled = self.handles_key(file, s)?;
        self.debug_record(s)?;
        self.add(Operation::Rewrite { file, record, handled }, s);
        self.either_key(file, s, context)
    }
}

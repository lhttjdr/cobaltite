//! [MF] A WRITE without ADVANCING in a file which other WRITEs write with it. Where the file is record sequential with records of fixed format, such a
//! WRITE writes the record area alone, without a new line (HRLHLHPDFC0E; system-reference-2-54 of COBOL for UNIX 5.0). None of the pages calls that
//! wrong, so it is the remark FIL003. The conditions stand here, as the linter does not know the lowering, which asks [`Program::has_fixed_format`].

use std::path::Path;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::device_names::{is_below_dev, is_detected, is_printer_on_unix, starts_process};
use cobaltite_rules::run_time_files::MappingVersion;
use cobaltite_rules::RecordLengths;

use crate::assigned::{parts, AssignedTo, Device, FileName, Part};
use crate::syntax::{all_below, first_below, is_unit, says, text_of};
use crate::{calls, no_rewind, remarks, texts, Certainty, Definition, File, ItemId, Model, Program};

impl Program {
    /// [MF] Whether the records of `file` are without doubt of fixed format. What makes variable format is in file.1 of COBOL 3.2 and in
    /// HRCDRHCDIR5H: RECMODE other than "F", and OCCURS DEPENDING ON without RECORDING MODE F; RECORDING MODE V and RECORD VARYING are asked for
    /// where the organization is. ANY LENGTH is for items of the Linkage Section (HRLHLHPDF403), and no page tells the length of a record with it. With EBCDIC data the records would be in EBCDIC without the phrase and in ASCII with it, and no page tells
    /// what is written then.
    pub fn has_fixed_format(&self, file: &File) -> bool {
        let rules = &self.settings.rules;
        rules.run.record_lengths == Some(RecordLengths::Fixed)
            && (recording_mode(file).is_some_and(|m| matches!(m.as_str(), "F" | "FIXED")) || !file.records.iter().any(|&r| self.has_variable_table(r)))
            && !file.records.iter().any(|&r| self.has_any_length(r))
            && rules.storage.ebcdic != Some(true)
    }

    /// Whether the item has ANY LENGTH, or one below it.
    fn has_any_length(&self, id: ItemId) -> bool {
        let item = &self.items[id];
        item.node.has_child("anyLengthClause") || item.children.iter().any(|&c| self.has_any_length(c))
    }

    /// Whether the item has OCCURS DEPENDING ON, or one below it.
    fn has_variable_table(&self, id: ItemId) -> bool {
        let item = &self.items[id];
        item.occurs.as_ref().is_some_and(|o| o.variable) || item.children.iter().any(|&c| self.has_variable_table(c))
    }

    /// [MF] Whether a WRITE without ADVANCING writes the record area alone where another WRITE of `file` has the phrase, by the description of the
    /// file: what the lowering finds as `PlainRecord::WholeArea`. The levels of UFI029 and UFI054 are not asked.
    pub fn writes_area_alone(&self, file: &File) -> bool {
        let (Some(select), Some(description)) = (&file.select, &file.description) else { return false };
        // DIALECT"RM": `run` refuses every such program.
        if !self.writes_as_micro_focus() || self.settings.rules.mf_is_dialect_of_rm(self.settings.mf_dialect) {
            return false;
        }
        let organization = select.child_named("organizationClause");
        let is_told = |word: &str| organization.as_ref().is_some_and(|c| says(c, word));
        if file.is_sort_file || is_told("INDEXED") || is_told("RELATIVE") || is_told("XML") || no_rewind::is_line_sequential(self, file) {
            return false;
        }
        let device = select.child_named("assignClause").and_then(|c| self.device(&c)).map(|(device, _)| device);
        let is_elsewhere = match device {
            Some(Device::Printer | Device::LineAdvancing) => true,
            // Line sequential where UFI029 is accepted, and else refused.
            Some(Device::Console) => self.settings.rules.mf_console_devices_disagree(),
            _ => false,
        };
        let is_line_advancing = self.settings.sequential_advancing && !is_told("RECORD") && !is_told("BINARY");
        // `run` refuses the modes U and S. U is documentary only (HRLHLHPDF40J), and so is S in some versions; no page tells what S is in the others.
        let is_untold_mode = |m: &str| m == "S" && !self.settings.rules.mf_recording_mode_s_is_documentary();
        let varies = recording_mode(file).is_some_and(|m| matches!(m.as_str(), "V" | "VARIABLE") || is_untold_mode(&m))
            || description.children_named("recordClause").iter().any(|c| c.has_child("recordIsVaryingClause"));
        let has_pages = description.has_child("linageClause") || description.has_child("reportClause");
        !is_elsewhere && !is_line_advancing && !varies && !has_pages && !is_translated(description) && self.has_fixed_format(file)
    }

    /// Whether a WRITE without ADVANCING can write the record area alone, as Micro Focus has it.
    fn writes_as_micro_focus(&self) -> bool {
        let run = &self.settings.rules.run;
        run.writes_without_line == Some(true) && run.lines_of_micro_focus == Some(true)
    }

    /// Whether the source gives `file` a name which is no file on disk: a device, a printer or a process. A name known only when the program runs is
    /// taken as one of a file.
    fn is_named_after_a_device(&self, file: &File) -> bool {
        let assign = file.select.as_ref().and_then(|s| s.child_named("assignClause"));
        let to = assign.as_ref().and_then(|c| c.child_named("assignToClause"));
        // KEYBOARD and DISPLAY without a name are the console, and DISK is a file with the name of its SELECT (HRLHLHPDF209); PRINTER?
        // is no printer without DIALECT"RM" (sjz1742952238557), and no page tells what file it is.
        let is_disk = || assign.as_ref().and_then(|c| self.device(c)).is_some_and(|(device, _)| device == Device::Disk);
        let has_name = |words: &Tree| parts(words).iter().any(|p| matches!(p, Part::Node(_)));
        if to.as_ref().and_then(|t| t.child_named("diskClause")).is_some_and(|words| !has_name(&words) && !is_disk()) {
            return true;
        }
        // An XML stream in the storage of the program (HRLHLHXMLS01).
        if to.is_some_and(|t| t.has_child("xmlStream")) {
            return true;
        }
        let name = match self.name_of_file(file) {
            Some(FileName::Literal(literal)) => calls::characters_in(self, &literal),
            Some(FileName::Word(word)) => Some(word),
            Some(FileName::Unknown) | None => None,
        };
        let Some(name) = name else { return false };
        let name = name.trim_end_matches([' ', '\0']);
        // In these versions only an environment variable starts a process (2.3.6.1 of fhname, Object COBOL 4.1).
        let names_a_file = matches!(self.settings.rules.file_name_mapping(), MappingVersion::ObjectCobol | MappingVersion::Cobol32 | MappingVersion::Level10);
        is_detected(name.strip_suffix(':').unwrap_or(name))
            || is_below_dev(name.as_bytes())
            || Path::new(name).file_name().is_some_and(|n| is_printer_on_unix(n.as_encoded_bytes()))
            || starts_process(name) && !names_a_file
    }

    /// Whether LINE ADVANCING FILE can be written before the name in ASSIGN of `file` (HRLHLHPDF209) and changes this program alone.
    fn can_be_line_advancing(&self, file: &File) -> bool {
        let Some(clause) = file.select.as_ref().and_then(|s| first_below(s, "assignClause")) else { return false };
        let has_name = match self.assigned_to(&clause) {
            AssignedTo::Named(name) => !name.is_node_named("diskClause"),
            AssignedTo::External(_) | AssignedTo::Dynamic(_) | AssignedTo::Qualified { .. } => true,
            _ => false,
        };
        has_name && self.device(&clause).is_none() && external_name(file).is_none()
    }
}

/// Whether CODE-SET names an alphabet of other characters than ASCII, into which the records are translated (HRLHLHPDF406). `run` refuses it, and no page
/// tells what the phrase writes there, as with EBCDIC data.
fn is_translated(description: &Rc<Tree>) -> bool {
    let Some(name) = description.child_named("codeSetClause").and_then(|c| c.child_named("alphabetName")) else { return false };
    let name = text_of(&name);
    // That of the program itself comes before those of the programs in it, and of those around it.
    let is_it = |a: &Rc<Tree>| first_below(a, "identifier").is_some_and(|n| text_of(&n).eq_ignore_ascii_case(&name));
    let of = |around: Rc<Tree>| all_below(&around, "alphabetIs").into_iter().find(is_it);
    let Some(alphabet) = std::iter::successors(description.parent(), |n| n.parent()).find_map(of) else { return false };
    !["standard1AlphabetType", "standard2AlphabetType", "nativeAlphabetType", "asciiAlphabetType"].iter().any(|kind| first_below(&alphabet, kind).is_some())
}

/// The last word of RECORDING MODE, in capitals.
fn recording_mode(file: &File) -> Option<String> {
    let clause = file.description.as_ref()?.child_named("recordingMode")?;
    text_of(&clause).to_uppercase().split_whitespace().next_back().map(str::to_string)
}

/// The name by which the programs share an EXTERNAL file: that of its SELECT.
fn external_name(file: &File) -> Option<String> {
    file.description.as_ref().filter(|d| d.has_child("externalClause"))?;
    Some(text_of(&*file.select.as_ref()?.child_named("selectClause")?.child_named("fileName")?))
}

/// The WRITE statements of a program, also those in another one (END-OF-PAGE), without those of the programs in it.
fn writes(node: &Rc<Tree>, found: &mut Vec<Rc<Tree>>) {
    for c in node.children().into_iter().filter(|c| !is_unit(c)) {
        if c.is_node_named("writeStatement") {
            found.push(c.clone());
        }
        writes(&c, found);
    }
}

/// A file of the model: its program and its place there.
type Place = (usize, usize);

struct Write {
    /// The program of the statement.
    program: usize,
    node: Rc<Tree>,
    record: Rc<Tree>,
    file: Place,
    has_phrase: bool,
}

/// The WRITEs of program `id` whose record is known. Another name has its own error.
fn writes_of(model: &Model, id: usize) -> Vec<Write> {
    let p = &model.programs[id];
    let mut statements = Vec::new();
    writes(&p.node, &mut statements);
    if statements.is_empty() {
        return Vec::new();
    }
    let targets = calls::resolved(p);
    let of = |node: Rc<Tree>| {
        let record = node.child_named("recordName")?;
        let target = texts::target_in(&targets, &record)?;
        let Definition::Item(item) = target.definition else { return None };
        let owner = &model.programs[target.program];
        let file = owner.items[owner.record_of(item)].file?;
        // Its own words only: neither an item named R-AFTER nor TEST AFTER in a statement of END-OF-PAGE.
        let has_phrase = parts(&node).iter().any(|w| matches!(w, Part::Word(w) if w == "BEFORE" || w == "AFTER"));
        Some(Write { program: id, record, file: (target.program, file), has_phrase, node })
    };
    statements.into_iter().filter_map(of).collect()
}

/// The files which are the same as the one at `place`, with itself: an EXTERNAL one is shared by its name.
fn same_files(model: &Model, place: Place) -> Vec<Place> {
    let program = &model.programs[place.0];
    let Some(name) = external_name(&program.files[place.1]) else { return vec![place] };
    let has_case = program.settings.rules.run.external_files_have_case == Some(true);
    let is_same = |f: &File| external_name(f).is_some_and(|n| if has_case { n == name } else { n.eq_ignore_ascii_case(&name) });
    let of = |(p, program): (usize, &Program)| program.files.iter().enumerate().filter(|(_, f)| is_same(f)).map(|(f, _)| (p, f)).collect::<Vec<_>>();
    model.programs.iter().enumerate().flat_map(of).collect()
}

pub(crate) fn remark(model: &mut Model) {
    if !model.programs.iter().any(Program::writes_as_micro_focus) {
        return;
    }
    let all: Vec<Write> = (0..model.programs.len()).flat_map(|id| writes_of(model, id)).collect();
    let is_told = |(p, f): Place| {
        let program = &model.programs[p];
        let file = &program.files[f];
        program.writes_area_alone(file) && !program.is_named_after_a_device(file)
    };
    let mut found = Vec::new();
    for write in all.iter().filter(|w| !w.has_phrase) {
        let same = same_files(model, write.file);
        if !all.iter().any(|w| w.has_phrase && same.contains(&w.file)) || !same.iter().copied().all(is_told) {
            continue;
        }
        let program = &model.programs[write.file.0];
        let file = &program.files[write.file.1];
        let printed = match program.can_be_line_advancing(file) {
            true => "; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes",
            false => "",
        };
        let text = format!(
            "WRITE of {} without ADVANCING, while other WRITEs of the file {} have it: if the file is on disk, the record area is written alone, \
             without a new line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with \
             AFTER or all with BEFORE, as AFTER ADVANCING 1 LINE{printed} (docs/using/files.md)",
            text_of(&write.record),
            file.name.to_uppercase()
        );
        found.push((write.program, write.node.clone(), text));
    }
    for (id, node, text) in found {
        model.programs[id].issue(Certainty::Remark, remarks::PLAIN_WRITE, &node, text);
    }
}

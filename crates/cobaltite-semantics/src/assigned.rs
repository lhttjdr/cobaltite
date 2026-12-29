//! What a file is assigned to by the ASSIGN clause of its SELECT: the one rule for the lowering, which opens the file, and for
//! the graph, which joins the programs that share it.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_rules::{AssignDevices, VariableContents};

use crate::syntax::text_of;
use crate::{Definition, Outcome, Program};

/// How an ASSIGN clause names the file, before it is asked whether a word is a data item.
pub enum AssignedTo {
    /// A literal, or a word which is an item or a name ([`Program::assigns_to_items`]), also one after PRINTER.
    Named(Rc<Tree>),
    /// The word after EXTERNAL, of which what is after the last hyphen is the external name (HRLHLHPDF209).
    External(Rc<Tree>),
    /// [MF] What is after DYNAMIC: an item whose value is the name (HRLHLHPDF209).
    Dynamic(Rc<Tree>),
    /// [MF] The `diskClause` of PRINTER or PRINTER-1 without the name of a file.
    Printer(Rc<Tree>),
    /// [RM] A device without the name of a file (`ASSIGN TO DISC`, `ASSIGN TO SORT-WORK`, ...): the file has the name of its
    /// SELECT, when VALUE OF FILE-ID gives no name either (RM/COBOL Language Reference 12, p. 79): [`Program::named_by_file_id`].
    /// [MF] So DISK without a name: "the name of the disk file is assumed to be the same as file-name-1" (HRLHLHPDF209).
    Internal,
    /// [MF] A name and its qualifier, also after a device or DYNAMIC, which is a data item: "All data-names can be qualified"
    /// (HRLHLHPDF209). [RM] RM/COBOL too: "data-name-1 may be qualified" (Language Reference 12, p. 80).
    Qualified { name: Rc<Tree>, qualifier: Rc<Tree>, is_dynamic: bool },
    /// [MF] A word after EXTERNAL and its qualifier, which is refused: there is a COBOL word, not a data-name (HRLHLHPDF209).
    ExternalQualified(Rc<Tree>, Rc<Tree>),
    /// [MF] DISK FROM: a data item whose value at OPEN is the name; "if data-name-1 is all spaces", the name after SELECT is
    /// (HRLHLHPDF209 of Enterprise Developer 2.1).
    DiskFrom { name: Rc<Tree>, qualifier: Option<Rc<Tree>> },
    /// Something which is not executed, as several names of another dialect: the node which is refused.
    Other(Rc<Tree>),
}

/// [MF] The device types of RM/COBOL which DIALECT"RM" recognizes (sjz1742952238557): SORT-WORK, CARD-PUNCH,
/// CARD-READER, CASSETTE and DISC; and PRINTER and PRINTER-1 of RM/COBOL itself, which are documentary there (Language
/// Reference 12, p. 79).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RmDevice {
    SortWork,
    CardPunch,
    CardReader,
    Cassette,
    Disc,
    /// PRINTER or PRINTER-1 of RM/COBOL itself, which is no printer of Micro Focus.
    Printer,
}

/// [MF] The words before the name of a file in an ASSIGN clause: see [`Program::device`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Disk,
    /// DISK FILE, or FILE alone.
    DiskFile,
    /// KEYBOARD or DISPLAY.
    Console,
    /// PRINTER or PRINTER-1.
    Printer,
    /// LINE ADVANCING FILE, or LINE ADVANCING alone, whose names of files count as after ASSIGN TO: a file suitable for a printer (HRLHLHPDF209).
    LineAdvancing,
    /// [MF] A device type of RM/COBOL: with DIALECT"RM" SORT-WORK, CARD-PUNCH, CARD-READER, CASSETTE and DISC
    /// (sjz1742952238557); with RM/COBOL itself the five and PRINTER or PRINTER-1 (Language Reference 12, p. 79).
    Rm(RmDevice),
}

impl Device {
    /// The words for a message; `None` for PRINTER, which has checks of its own, and for RM devices, which are no
    /// keyword of Micro Focus and make no such check.
    pub fn words(self) -> Option<&'static str> {
        match self {
            Device::Disk => Some("DISK"),
            Device::DiskFile => Some("DISK FILE"),
            Device::Console => Some("KEYBOARD or DISPLAY"),
            Device::LineAdvancing => Some("LINE ADVANCING FILE"),
            Device::Printer | Device::Rm(_) => None,
        }
    }
}

/// [MF] The device types of RM/COBOL itself (Language Reference 12, p. 79; sjz1742952238557 for DIALECT"RM"):
/// SORT-WORK, CARD-PUNCH, CARD-READER, CASSETTE and DISC. It is no PRINTER with another character.
pub(crate) fn rm_device_word(word: &str) -> Option<Device> {
    match word {
        "SORT-WORK" => Some(Device::Rm(RmDevice::SortWork)),
        "CARD-PUNCH" => Some(Device::Rm(RmDevice::CardPunch)),
        "CARD-READER" => Some(Device::Rm(RmDevice::CardReader)),
        "CASSETTE" => Some(Device::Rm(RmDevice::Cassette)),
        "DISC" => Some(Device::Rm(RmDevice::Disc)),
        _ => None,
    }
}

/// [MF] With DIALECT"RM" also PRINTER with one character more (PRINTER1, PRINTER?, PRINTERA), which is a printer
/// (sjz1742952238557). RM/COBOL itself has no such device (Language Reference 12, p. 79).
pub(crate) fn dialect_rm_device_word(word: &str) -> Option<Device> {
    rm_device_word(word).or_else(|| word.strip_prefix("PRINTER").filter(|rest| rest.chars().count() == 1).map(|_| Device::Printer))
}

/// [MF] The device type of a word which an ASSIGN clause reads as a name, by the dialect: with DIALECT"RM" the types of
/// RM/COBOL and PRINTER with one character more; with RM/COBOL itself SORT-WORK, CARD-PUNCH, CARD-READER, CASSETTE
/// and DISC.
pub(crate) fn rm_assigned_device_word(settings: &crate::Settings, word: &str) -> Option<Device> {
    match settings.rules.assign_devices? {
        AssignDevices::RmAndPrinters => dialect_rm_device_word(word),
        AssignDevices::Rm => rm_device_word(word),
        AssignDevices::None => None,
    }
}

/// The name of the file which a program is assigned to, as far as the source tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileName {
    /// The text of a literal, in its quotes.
    Literal(String),
    /// A word which is the name.
    Word(String),
    /// Known only when the program runs, or not at all.
    Unknown,
}

/// What VALUE OF FILE-ID names a file by: see [`Program::named_by_file_id`].
pub enum FileIdClause {
    /// A literal, or a data-name and its qualifier.
    Named { name: Rc<Tree>, qualifier: Option<Rc<Tree>> },
    /// [MF] The clause beside ASSIGN TO PRINTER without a name, which has a file of its own (HRLHLHPDF209), so that two pages
    /// name the file.
    Printer(Rc<Tree>),
}

/// [MF] What a word stands for which only ASSIGN has: see [`Program::only_assigned`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnlyAssigned {
    /// Nothing: the work file of SORT and MERGE is not opened by a name.
    WorkFile,
    /// The file with the name of the word, by HRCDRHCDIR1D of this version.
    File(&'static str),
    /// No page tells: the point UFI027.
    Unsettled,
}

impl Program {
    /// What `clause`, an `assignClause` of a file of this program, assigns it to.
    ///
    /// [MF] "If any of the keywords DISK, KEYBOARD, DISPLAY, PRINTER or PRINTER-1 are followed by external-file-reference,
    /// data-name-1 or literal-1, that keyword is ignored" (HRLHLHPDF209), also after EXTERNAL and DYNAMIC, which its formats have
    /// before them. Of several names "the first assignment takes effect", "subsequent assignments within any one ASSIGN clause are
    /// documentary only" (HRLHLHPDF209 of Enterprise Developer 2.1).
    pub fn assigned_to(&self, clause: &Rc<Tree>) -> AssignedTo {
        let Some(to) = clause.child_named("assignToClause") else { return AssignedTo::Other(clause.clone()) };
        // [MF] The device types of RM/COBOL with DIALECT"RM" are no reserved words, so the grammar reads them as a name
        // (sjz1742952238557): from there on the keyword is ignored before the name of a file, as PRINTER is.
        if let Some((device, device_node, after)) = self.rm_assigned_device(&to) {
            if after.iter().any(|p| matches!(p, Part::Word(w) if w == "EXTERNAL" || w == "DYNAMIC")) {
                return AssignedTo::Other(clause.clone());
            }
            let names: Vec<Rc<Tree>> = after.iter().filter_map(|p| if let Part::Node(n) = p { Some(n.clone()) } else { None }).collect();
            if names.is_empty() {
                return match device {
                    Device::Printer => AssignedTo::Printer(device_node),
                    _ => AssignedTo::Internal,
                };
            }
            let name = match names.as_slice() {
                [name] => name.clone(),
                [name, qualifier, ..]
                    if qualifier.is_node_named("qualifier") && (self.maps_file_names() || self.has_rm_assign()) =>
                {
                    return AssignedTo::Qualified { name: name.clone(), qualifier: qualifier.clone(), is_dynamic: false };
                }
                [first, ..] if self.maps_file_names() => first.clone(),
                _ => return AssignedTo::Other(to),
            };
            return AssignedTo::Named(name);
        }
        // RM/COBOL has no PRINTER? device: the Micro Focus syntax after a PRINTER+1 character word is no ASSIGN there.
        if self.has_rm_assign() && to.child_named("diskClause").is_some() && self.device(clause).is_none() {
            return AssignedTo::Other(to);
        }
        if let Some(disk) = to.child_named("diskClause").filter(|d| self.maps_file_names() && device_of(d) == "DISKFROM") {
            // The format has neither EXTERNAL nor DYNAMIC before it.
            if parts(&to).iter().any(|p| matches!(p, Part::Word(w) if w != "TO")) {
                return AssignedTo::Other(clause.clone());
            }
            let Some(name) = disk.child_named("dataName") else { return AssignedTo::Other(clause.clone()) };
            return AssignedTo::DiskFrom { name, qualifier: disk.child_named("qualifier") };
        }
        let of_device = self.device(clause).map(|(device, words)| (device, nodes(&words), words));
        let words: Vec<String> = parts(&to).into_iter().filter_map(|p| if let Part::Word(w) = p { Some(w) } else { None }).filter(|w| w != "TO").collect();
        let word = match words.as_slice() {
            [] => "",
            [w] if w == "EXTERNAL" || w == "DYNAMIC" && self.maps_file_names() => w.as_str(),
            _ => return AssignedTo::Other(clause.clone()),
        };
        let names = match of_device {
            Some((Device::Printer, names, printer)) if names.is_empty() && word.is_empty() => {
                if self.has_rm_assign() {
                    return AssignedTo::Internal;
                }
                return AssignedTo::Printer(printer);
            }
            Some((Device::Rm(_), names, _)) if names.is_empty() && word.is_empty() => return AssignedTo::Internal,
            // The drawings of HRLHLHPDF209 have EXTERNAL and DYNAMIC before DISK alone too, where there is no name to which they can apply.
            Some((Device::Disk, names, _)) if names.is_empty() => return AssignedTo::Internal,
            Some((_, names, _)) if !names.is_empty() => names,
            // The device itself, which is refused, if it has no name.
            _ => nodes(&to),
        };
        let name = match names.as_slice() {
            [name] => name.clone(),
            [name, qualifier, ..]
                if qualifier.is_node_named("qualifier") && (self.maps_file_names() || self.has_rm_assign()) =>
            {
                let (name, qualifier) = (name.clone(), qualifier.clone());
                return match word {
                    "EXTERNAL" => AssignedTo::ExternalQualified(name, qualifier),
                    _ => AssignedTo::Qualified { name, qualifier, is_dynamic: word == "DYNAMIC" },
                };
            }
            [first, ..] if self.maps_file_names() => first.clone(),
            _ => return AssignedTo::Other(to),
        };
        match word {
            "" => AssignedTo::Named(name),
            "DYNAMIC" => AssignedTo::Dynamic(name),
            _ if matches!(name.name(), Some("name" | "dataName")) => AssignedTo::External(name),
            _ => AssignedTo::Other(clause.clone()),
        }
    }

    /// Whether ASSIGN has the device names of RM/COBOL itself, and its rules for the name after them (Language Reference
    /// 12, p. 79).
    fn has_rm_assign(&self) -> bool {
        self.settings.rules.assign_devices == Some(AssignDevices::Rm)
    }

    /// Whether files are named as Micro Focus has it.
    fn maps_file_names(&self) -> bool {
        self.settings.rules.run.variable_contents == Some(VariableContents::MicroFocus)
    }

    /// [MF] A device type of RM/COBOL in an ASSIGN clause, where the grammar reads it as a `name`: SORT-WORK, CARD-PUNCH,
    /// CARD-READER, CASSETTE and DISC; with DIALECT"RM" also PRINTER with one character more (PRINTER1, PRINTER?)
    /// (sjz1742952238557). The words after the device word are given as parts.
    fn rm_assigned_device(&self, to: &Rc<Tree>) -> Option<(Device, Rc<Tree>, Vec<Part>)> {
        let mut rest: Vec<Part> = parts(to).into_iter().collect();
        if matches!(rest.first(), Some(Part::Word(w)) if w == "TO") {
            rest.remove(0);
        }
        let (node, mut word) = match rest.first()? {
            Part::Node(n) if matches!(n.name(), Some("name" | "dataName")) => (n.clone(), text_of(n).to_uppercase()),
            _ => return None,
        };
        rest.remove(0);
        // `PRINTER?`: `?` is no character of a word, so it is a token of its own.
        if word == "PRINTER" && matches!(rest.first(), Some(Part::Word(q)) if q == "?") {
            word.push('?');
            rest.remove(0);
        }
        let device = rm_assigned_device_word(&self.settings, &word)?;
        Some((device, node, rest))
    }

    /// [MF] The device in an ASSIGN clause and its `diskClause`, with names of files after it or without (HRLHLHPDF209). `None`
    /// for MULTIPLE REEL or UNIT, and DISK FROM, which say something else.
    pub fn device(&self, clause: &Rc<Tree>) -> Option<(Device, Rc<Tree>)> {
        let to = clause.child_named("assignToClause")?;
        if let Some((device, _, _)) = self.rm_assigned_device(&to) {
            return Some((device, to));
        }
        let words = to.child_named("diskClause")?;
        let name = device_of(&words);
        if self.has_rm_assign() {
            // RM/COBOL: PRINTER and PRINTER-1 are documentary device names, no printer of Micro Focus (Language Reference
            // 12, p. 79). PRINTER? is a file access name of its default DEFINE-DEVICE table, not a device there.
            return match name.as_str() {
                "PRINTER" | "PRINTER-1" => Some((Device::Rm(RmDevice::Printer), words)),
                other => rm_device_word(other).map(|d| (d, words)),
            };
        }
        if !self.maps_file_names() {
            return None;
        }
        let device = match name.as_str() {
            "DISK" => Device::Disk,
            "DISKFILE" | "FILE" => Device::DiskFile,
            "KEYBOARD" | "DISPLAY" => Device::Console,
            "PRINTER" | "PRINTER-1" => Device::Printer,
            "LINEADVANCINGFILE" | "LINEADVANCING" => Device::LineAdvancing,
            other => rm_assigned_device_word(&self.settings, other)?,
        };
        Some((device, words))
    }

    /// Whether `name`, a word in an ASSIGN clause, can be an item, by the directive before it or as for the program, as
    /// ASSIGN"DYNAMIC" of Micro Focus has it; with ASSIGN"EXTERNAL" it is an external name (HRCDRHCDIR1D), and for IBM too.
    pub fn assigns_to_items(&self, name: &Rc<Tree>) -> Option<bool> {
        self.rules_of_assigned(name).run.assigns_to_items
    }

    /// The name in VALUE OF FILE-ID of `file`, where it names the file.
    ///
    /// [MF] "The character-string specified in literal-1 or data-name-1 is taken as the external file-name", and "the VALUE OF
    /// FILE-ID specification overrides the file control entry specification" where ASSIGN has an external file reference, a
    /// data-name or a literal (gJroH63ppU7bbgresYsPxw of Visual COBOL 12.0, HRLHLHPDF40S); DISK alone has its name from there
    /// (HRLHLHPDF209). PRINTER alone is none of these: [`FileIdClause::Printer`]. DISK FROM, KEYBOARD and DISPLAY alone are refused by the
    /// lowering in any case.
    ///
    /// [RM] The name of the ASSIGN clause "will take precedence", so FILE-ID counts only beside a device alone (p. 107 of the
    /// Language Reference 12).
    pub fn named_by_file_id(&self, file: &crate::File) -> Option<FileIdClause> {
        if file.is_sort_file {
            return None;
        }
        let clause = crate::syntax::first_below(file.description.as_ref()?, "valueOfFileId")?;
        let names = nodes(&clause);
        let id = FileIdClause::Named { name: names.first()?.clone(), qualifier: names.get(1).filter(|q| q.is_node_named("qualifier")).cloned() };
        let assign = crate::syntax::first_below(file.select.as_ref()?, "assignClause")?;
        if self.has_rm_assign() {
            return matches!(self.assigned_to(&assign), AssignedTo::Internal).then_some(id);
        }
        if !self.maps_file_names() {
            return None;
        }
        Some(match self.assigned_to(&assign) {
            AssignedTo::Internal | AssignedTo::External(_) | AssignedTo::Dynamic(_) | AssignedTo::Qualified { .. } | AssignedTo::ExternalQualified(..) => id,
            AssignedTo::Named(name) if !name.is_node_named("diskClause") => id,
            AssignedTo::Printer(_) => FileIdClause::Printer(clause),
            AssignedTo::Named(_) | AssignedTo::DiskFrom { .. } | AssignedTo::Other(_) => return None,
        })
    }

    /// [MF] A warning for each file whose name in ASSIGN counts for nothing, as VALUE OF FILE-ID has another one: the compiler gives
    /// COBCH1658 for "overriding the external-file-reference already specified in an ASSIGN clause" (HRLHLHPDF40S).
    pub(crate) fn check_file_ids(&mut self) {
        let mut found = Vec::new();
        for file in self.files.iter().filter(|_| self.maps_file_names() && !self.has_rm_assign()) {
            let Some(FileIdClause::Named { name, .. }) = self.named_by_file_id(file) else { continue };
            let Some(assign) = file.select.as_ref().and_then(|s| crate::syntax::first_below(s, "assignClause")) else { continue };
            let assigned = match self.assigned_to(&assign) {
                AssignedTo::External(n) | AssignedTo::Dynamic(n) | AssignedTo::Qualified { name: n, .. } | AssignedTo::ExternalQualified(n, _) => n,
                AssignedTo::Named(n) if !n.is_node_named("diskClause") => n,
                _ => continue,
            };
            // The same name, whatever the quotes of a literal and the case of a word.
            let (a, b) = (text_of(&assigned), text_of(&name));
            let inside = |t: &str| ['"', '\''].iter().find_map(|q| t.strip_prefix(*q)?.strip_suffix(*q).map(str::to_string));
            let is_same = match (inside(&a), inside(&b)) {
                (Some(a), Some(b)) => a == b,
                (None, None) => a.eq_ignore_ascii_case(&b),
                _ => false,
            };
            if !is_same {
                let text = format!(
                    "the file {} has the name in its VALUE OF FILE-ID, {}, and not the one in ASSIGN, {} (HRLHLHPDF40S, COBCH1658; docs/using/file-id.md)",
                    file.name, text_of(&name), text_of(&assigned)
                );
                found.push((name, text));
            }
        }
        for (node, text) in found {
            self.issue(crate::Certainty::Unsure, crate::ids::FILES_ID_OVERRIDES, &node, text);
        }
    }

    /// The name of `file` by its VALUE OF FILE-ID or its ASSIGN clause: see [`Program::named_by_file_id`] and
    /// [`Program::file_name`]. `None` without an ASSIGN clause.
    pub fn name_of_file(&self, file: &crate::File) -> Option<FileName> {
        let clause = crate::syntax::first_below(file.select.as_ref()?, "assignClause")?;
        Some(match self.named_by_file_id(file) {
            Some(FileIdClause::Named { name, .. }) if name.is_node_named("literal") => FileName::Literal(text_of(&name)),
            Some(_) => FileName::Unknown,
            None => self.file_name(&clause),
        })
    }

    /// The name of the file which `clause` tells, by the rule with which the lowering opens it: a literal, the external name of a
    /// word, in upper case (HRLHLHCLANU005), or a word which is no item, as it is written.
    ///
    /// [MF] A word which the program does not declare is an item all the same, which the compiler makes and the program sets
    /// before OPEN (HRLHLHPDF209; BKFHFHNAMES005): its value is not known here. Not so the name of the file itself, see
    /// [`Program::assigns_own_name`], and a word which nothing sets, where the page of the version or the policy makes it the
    /// name, see [`Program::only_assigned`].
    ///
    /// COBOL 3.2 and Object COBOL 4.1 map the external name by what is after the last hyphen too, though they do not tell which
    /// file is opened when nothing maps it.
    pub fn file_name(&self, clause: &Rc<Tree>) -> FileName {
        let external = |name: &Rc<Tree>| {
            cobaltite_rules::external_name(&text_of(name).to_uppercase()).map_or(FileName::Unknown, |n| FileName::Word(n.to_string()))
        };
        match self.assigned_to(clause) {
            AssignedTo::Named(name) => match name.name().unwrap_or_default() {
                "literal" => FileName::Literal(text_of(&name)),
                "name" | "dataName" => match self.assigns_to_items(&name) {
                    Some(true) if self.is_item(&name) => match self.only_assigned(clause, &name) {
                        Some(OnlyAssigned::File(_)) => FileName::Word(text_of(&name)),
                        Some(OnlyAssigned::Unsettled) if self.accepts_assigned_word() => FileName::Word(text_of(&name)),
                        _ => FileName::Unknown,
                    },
                    // It names something else, and the lowering refuses it.
                    Some(true) if self.maps_file_names() && !self.assigns_own_name(clause, &name) => FileName::Unknown,
                    Some(true) => FileName::Word(text_of(&name)),
                    Some(false) => external(&name),
                    None => FileName::Unknown,
                },
                // A device of another dialect with a name after it, such as DISK of RM/COBOL.
                _ => self.literal_of(&name),
            },
            AssignedTo::External(name) => external(&name),
            AssignedTo::Internal => {
                // [RM] The file has the name of its SELECT when no other file access name is given (RM/COBOL Language
                // Reference 12, p. 79). [MF] So has one ASSIGN TO DISK (HRLHLHPDF209).
                let mut around = clause.parent();
                while let Some(node) = around {
                    if let Some(file) = node.child_named("selectClause").and_then(|s| s.child_named("fileName")) {
                        let word = text_of(&file);
                        // [MF] In upper case (fhname of Object COBOL 4.1).
                        return FileName::Word(if self.has_rm_assign() { word } else { word.to_uppercase() });
                    }
                    around = node.parent();
                }
                FileName::Unknown
            }
            AssignedTo::Dynamic(_) | AssignedTo::DiskFrom { .. } | AssignedTo::Printer(_) | AssignedTo::Qualified { .. } | AssignedTo::ExternalQualified(..) | AssignedTo::Other(_) => FileName::Unknown,
        }
    }

    /// [MF] What `name`, a word in `clause` without EXTERNAL or DYNAMIC, stands for when the program neither declares it nor has it
    /// outside its ASSIGN clauses, so that it could never set it; `None` for any other word.
    ///
    /// The pages disagree on such a word. By HRLHLHPDF209 and BKFHFHNAMES005 it is an item, which "the program must give a value"
    /// before OPEN. HRCDRHCDIR1D of 2.3 Update 1, 2.3 Update 2 and 6.0 describes ASSIGN"DYNAMIC", the default, as the clause having
    /// an external file reference, and EXTERNAL as it having a data-name or literal; that of the other versions has them the other
    /// way round.
    pub fn only_assigned(&self, clause: &Rc<Tree>, name: &Rc<Tree>) -> Option<OnlyAssigned> {
        let word = text_of(name);
        let is_made = |i: &crate::DataItem| i.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&word)) && self.is_made_by_assign(i);
        let made = self.items.iter().position(is_made)?;
        let is_used = self.references.iter().any(|r| {
            r.name.eq_ignore_ascii_case(&word) && matches!(r.outcome, Outcome::Resolved(t) if t.definition == Definition::Item(made)) && !is_in_assign(&r.node)
        });
        // DYNAMIC before it in another SELECT makes it an item there, so it is one here.
        let clause_of = |f: &crate::File| crate::syntax::first_below(f.select.as_ref()?, "assignClause");
        let is_dynamic = |c: &Rc<Tree>| matches!(self.assigned_to(c), AssignedTo::Dynamic(n) if text_of(&n).eq_ignore_ascii_case(&word));
        if is_used || self.files.iter().filter_map(clause_of).any(|c| is_dynamic(&c)) {
            return None;
        }
        if self.files.iter().any(|f| f.is_sort_file && clause_of(f).is_some_and(|c| Rc::ptr_eq(&c, clause))) {
            return Some(OnlyAssigned::WorkFile);
        }
        Some(self.settings.rules.assigned_word_is_file().map_or(OnlyAssigned::Unsettled, OnlyAssigned::File))
    }

    /// [MF] Whether `item` is one which the compiler makes for a word in ASSIGN (BKFHFHNAMES005): it has that word as its declaration.
    pub fn is_made_by_assign(&self, item: &crate::DataItem) -> bool {
        item.name_node.as_ref().is_some_and(is_in_assign)
    }

    /// Whether the policy takes the word of UFI027 as the name of the file.
    fn accepts_assigned_word(&self) -> bool {
        use cobaltite_rules::unspecified::{registry, Decision};
        matches!(registry().decide("UFI027", &self.settings.rules.unspecified), Decision::Accept { .. })
    }

    /// The remark of each word which is the name of the file by the page of the version ([`OnlyAssigned::File`]): lint PRT004.
    pub(crate) fn remark_assigned_words(&mut self) {
        let mut found = Vec::new();
        for file in &self.files {
            let Some(clause) = file.select.as_ref().and_then(|s| crate::syntax::first_below(s, "assignClause")) else { continue };
            let AssignedTo::Named(name) = self.assigned_to(&clause) else { continue };
            if self.named_by_file_id(file).is_some() || !matches!(name.name(), Some("name" | "dataName")) || self.assigns_to_items(&name) != Some(true) {
                continue;
            }
            if let Some(OnlyAssigned::File(version)) = self.only_assigned(&clause, &name) {
                found.push((name, version));
            }
        }
        for (name, version) in found {
            let word = text_of(&name);
            let text = format!(
                "{word} is taken as the name of the file, as ASSIGN\"DYNAMIC\" makes it an external file reference (HRCDRHCDIR1D of {version}); \
                 in other versions it is a data item which the program has to set (HRCDRHCDIR1D, HRLHLHPDF209): write the name as a literal, \"{word}\", or declare \
                 {word} and move the name to it"
            );
            self.issue(crate::Certainty::Remark, crate::remarks::ASSIGNED_WORD, &name, text);
        }
    }

    /// Whether `name`, in the `assignClause` `clause`, is the file-name of its own SELECT. [MF] It is then the name of the file as
    /// it is written: `select filename-1 assign to printer filename-1` has "the filename used in your COBOL program" as "the
    /// filename for your output" (HRCDRHCDIR1E, sej1742953123279), and PRINTER before a name is ignored (HRLHLHPDF209).
    pub fn assigns_own_name(&self, clause: &Rc<Tree>, name: &Rc<Tree>) -> bool {
        let mut around = clause.parent();
        while let Some(node) = around {
            if let Some(file) = node.child_named("selectClause").and_then(|s| s.child_named("fileName")) {
                return text_of(&file).eq_ignore_ascii_case(&text_of(name));
            }
            around = node.parent();
        }
        false
    }

    /// The literal after a device, the only name there or, for Micro Focus, the first.
    fn literal_of(&self, device: &Rc<Tree>) -> FileName {
        let names = nodes(device);
        match names.as_slice() {
            [literal, rest @ ..] if literal.is_node_named("literal") && (rest.is_empty() || self.maps_file_names()) => FileName::Literal(text_of(literal)),
            _ => FileName::Unknown,
        }
    }

    /// Whether `name`, in an ASSIGN clause, is an item of this program, or a GLOBAL one around it, or one which GnuCOBOL makes of
    /// the word. The name of a file is none.
    fn is_item(&self, name: &Rc<Tree>) -> bool {
        let word = text_of(name);
        self.items.iter().any(|i| i.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&word)))
            || self.references.iter().any(|r| {
                Rc::ptr_eq(&r.node, name) && matches!(r.outcome, Outcome::Resolved(_) | Outcome::Ambiguous(_))
                    && !matches!(r.outcome, Outcome::Resolved(crate::Target { definition: Definition::File(_), .. }))
            })
    }
}

/// Whether `node` is in an ASSIGN clause.
fn is_in_assign(node: &Rc<Tree>) -> bool {
    node.ancestor("assignClause").is_some()
}

/// The nodes among the parts of `node`.
fn nodes(node: &Tree) -> Vec<Rc<Tree>> {
    parts(node).into_iter().filter_map(|p| if let Part::Node(n) = p { Some(n) } else { None }).collect()
}

/// The words of a `diskClause` without the names of files: `PRINTER-1` is two tokens, `PRINTER-` and `1`.
pub fn device_of(clause: &Tree) -> String {
    parts(clause).into_iter().filter_map(|p| if let Part::Word(w) = p { Some(w) } else { None }).collect()
}

/// A part of a node which matters: a node, or a word in upper case.
pub enum Part {
    Node(Rc<Tree>),
    Word(String),
}

/// Without statements which the preprocessor has applied, such as COPY, COPY RESOURCE, which puts no
/// text into the program (see [`crate::is_copied`]), and directives:
/// see [`crate::Program::refused`]. A word which goes on on the next line is one part.
pub fn parts(node: &Tree) -> Vec<Part> {
    let mut out = Vec::new();
    let mut continued = false;
    // A COPY in the procedure division is a compilerStatement of a sentence.
    let is_copy = |c: &Tree| crate::is_copied(c) || (c.is_node_named("compilerStatement") && c.child_named("copyStatement").is_some_and(|s| crate::is_copied(&s)));
    for c in node.children().into_iter().filter(|c| !is_copy(c) && !c.is_node_named("directive")) {
        if let Some(t) = c.token() {
            if is_text(t) {
                let text = t.text().to_uppercase();
                match out.last_mut().filter(|_| std::mem::take(&mut continued)) {
                    Some(Part::Word(before)) => before.push_str(&text),
                    _ => out.push(Part::Word(text)),
                }
            }
            // The hyphen before the rest of it, not what IDENTIFIERLEN has cut off, which ends the word.
            continued = (continued || t.has_tag(Tag::SKIPPED)) && !t.has_tag(Tag::CUT_OFF);
        } else if c.is_node() && !(c.is_node_named("unknown") && text_of(&c).is_empty()) {
            out.push(Part::Node(c));
            continued = false;
        }
    }
    out
}

fn is_text(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED])
        && !matches!(t.text().trim(), "" | "," | ";" | ".")
}

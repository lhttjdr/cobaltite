//! Files, and the statements for them.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::{Definition, Outcome, Target};

use crate::conditions::relation;
use crate::lower::Lowerer;
use crate::operands::as_number;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, only, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// What can only be told when all statements are known.
pub(crate) fn wrong_files<'a>(blocks: &[Block], files: impl Fn(FileId) -> Option<&'a File>) -> Vec<Error> {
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
                "GIVING for a file which is written with ADVANCING"
            }
            (Organization::Print, OpenMode::Input | OpenMode::Both) => "reading a file which is written with ADVANCING",
            (Organization::Lines, OpenMode::Both) => "I-O for a file which is LINE SEQUENTIAL",
            _ if *mode == OpenMode::Extend && f.keyed.as_ref().is_some_and(|k| k.access != Access::Sequential) => {
                "EXTEND if the ACCESS MODE is not SEQUENTIAL"
            }
            _ => continue,
        };
        errors.push(Error { position: at.clone(), text: format!("not supported: {text}") });
    }
    errors
}

fn has_duplicates(key: &Tree) -> bool {
    let text = upper(key);
    text.ends_with(" DUPLICATES") && !text.ends_with(" NO DUPLICATES")
}

impl Lowerer<'_> {
    pub fn describe_files(&mut self) {
        for i in 0..self.program.files.len() {
            let file = self.describe_file(i).map_err(|e| self.fail(e)).ok();
            self.files.push(file);
        }
    }

    fn describe_file(&self, id: FileId) -> Result<File> {
        let file = &self.program.files[id];
        let name = &file.name;
        let (Some(select), Some(description)) = (&file.select, &file.description) else {
            return error(&file.name_node, format!("{name} needs both a SELECT and an FD"));
        };
        let (mut assigned, mut organization, mut status) = (None, Organization::Fixed, None);
        let (mut access, mut is_indexed, mut is_relative) = (Access::Sequential, false, false);
        let (mut number, mut keys, mut is_optional) = (None, Vec::new(), false);
        for c in nodes(select) {
            match c.name().unwrap_or_default() {
                "selectClause" => is_optional = upper(&c).starts_with("SELECT OPTIONAL "),
                "reserveClause" => {}
                "assignClause" => assigned = Some(self.assigned(&c)?),
                "organizationClause" => match upper(&c).trim_start_matches("ORGANIZATION ").trim_start_matches("IS ") {
                    "SEQUENTIAL" => {}
                    "LINE SEQUENTIAL" => organization = Organization::Lines,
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
                "relativeKeyClause" => number = Some(self.number_of_bytes(&self.key_name(&c)?)?),
                "recordKeyClause" => keys.insert(0, (self.key_name(&c)?, has_duplicates(&c), c)),
                "alternateRecordKeyClause" => keys.push((self.key_name(&c)?, has_duplicates(&c), c)),
                "fileStatusClause" => {
                    let place = self.place(&only(&c)?)?;
                    if place.size != 2 {
                        return error(&c, format!("{} has to have 2 characters", place.name));
                    }
                    status = Some(place);
                }
                _ => return unsupported(&c),
            }
        }
        let Some(assigned) = assigned else { return error(select, format!("{name} is not assigned to anything")) };
        let records = file.records.iter().map(|&r| self.record(r, &file.name_node)).collect::<Result<Vec<_>>>()?;
        let shortest = |p: &Place| p.size - p.cut.as_ref().map_or(0, |c| c.max as usize * c.stride);
        let mut smallest = records.iter().map(shortest).min().unwrap_or(0);
        let largest = records.iter().map(|p| p.size).max().unwrap_or(0);
        let Some(record) = records.into_iter().next() else {
            return error(description, format!("{name} has no records"));
        };
        let kind = Rc::new(Kind::Text);
        let record = Place { name: name.clone(), size: largest, kind, cut: None, item: None, ..record };
        // Each has its own length if the records say so, or a clause does.
        let (mut varies, mut says_fixed, mut length) = (smallest != largest, false, None);
        for c in nodes(description) {
            match c.name().unwrap_or_default() {
                "fileName" | "globalClause" | "blockContainsClause" | "labelRecords" | "dataRecords" => {}
                "externalClause" if !file.is_sort_file && nodes(&c).is_empty() => {}
                "recordingMode" => match upper(&c).split(' ').next_back() {
                    Some("F" | "FIXED") => says_fixed = true,
                    Some("V" | "VARIABLE") => varies = true,
                    _ => return unsupported(&c),
                },
                "recordClause" => {
                    let text = upper(&c);
                    let before = text.split(" DEPENDING ").next().unwrap_or_default();
                    let numbers: Vec<usize> = before.split(' ').filter_map(|w| w.parse().ok()).collect();
                    varies |= text.contains("VARYING") || numbers.len() > 1;
                    let fits = match numbers[..] {
                        [] => true,
                        // With 0 the length is found elsewhere, such as in the JCL.
                        [n] if !text.contains("VARYING") => n == 0 || n == record.size,
                        [n] => n <= smallest,
                        [a, b] => a <= smallest && b == record.size,
                        _ => false,
                    };
                    if !fits {
                        return error(&c, format!("the records of {name} have from {smallest} to {} bytes", record.size));
                    }
                    if let (true, Some(&n)) = (varies, numbers.first()) {
                        smallest = n;
                    }
                    let varying = c.child_named("recordIsVaryingClause").and_then(|v| v.child_named("fileName"));
                    if let Some(on) = varying {
                        length = Some(self.number_of_bytes(&on)?);
                        // Any length can be written then.
                        smallest = if numbers.is_empty() { 0 } else { smallest };
                    }
                }
                _ => return unsupported(&c),
            }
        }
        if varies && organization == Organization::Fixed {
            if says_fixed {
                return error(description, format!("not supported: the records of {name} have different lengths"));
            }
            organization = if self.rules.counts_records_alone { Organization::Counted } else { Organization::Varying };
        }
        let first = keys.iter().filter(|k| k.2.is_node_named("recordKeyClause")).count();
        if first != usize::from(is_indexed) || (!is_indexed && !keys.is_empty()) || (number.is_some() && !is_relative) {
            return error(select, format!("the keys of {name} do not fit its ORGANIZATION"));
        }
        if access != Access::Sequential && !is_indexed && (!is_relative || number.is_none()) {
            return error(select, format!("{name} has no key for this ACCESS MODE"));
        }
        let place_of = |(node, duplicates, clause): (Rc<Tree>, bool, Rc<Tree>)| {
            if clause.has_child("suppressClause") || clause.has_child("passwordClause") {
                return unsupported(&clause);
            }
            if duplicates && clause.is_node_named("recordKeyClause") {
                return unsupported(&clause);
            }
            let key = self.place(&node)?;
            match self.within(&key, &record) {
                Some(place) if place.end <= smallest => Ok(Key { place, duplicates }),
                Some(_) => error(&node, format!("{} is not in all records of {name}", key.name)),
                None => error(&node, format!("{} is not in the records of {name}", key.name)),
            }
        };
        let keys = keys.into_iter().map(place_of).collect::<Result<Vec<_>>>()?;
        let keyed = (is_indexed || is_relative).then_some(Keyed { access, keys, number });
        if keyed.is_some() && organization == Organization::Lines || file.is_sort_file && (keyed.is_some() || length.is_some()) {
            return unsupported(select);
        }
        let external = self.external_name(id);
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
        let name = name.clone();
        Ok(File { name, outer: None, external, is_optional, assigned, organization, keyed, is_for_sort, record, shares_record, smallest, length, status, declaratives })
    }

    fn key_name(&self, clause: &Rc<Tree>) -> Result<Rc<Tree>> {
        only(&*part(clause, "recordKeyDefinition")?)
    }

    /// Where an item is in a record, if it is always at the same place in it.
    pub fn within(&self, item: &Place, record: &Place) -> Option<std::ops::Range<usize>> {
        let start = item.address.checked_sub(record.address).filter(|_| item.area == record.area)?;
        let is_fixed = item.subscripts.is_empty() && item.part.is_none() && item.cut.is_none();
        (is_fixed && start + item.size <= record.size).then_some(start..start + item.size)
    }

    fn number_of_bytes(&self, name: &Rc<Tree>) -> Result<Place> {
        let place = self.place_in(self.resolved(name)?, name, Vec::new())?;
        match &*place.kind {
            Kind::Number(n) if n.scale == 0 => Ok(place),
            _ => error(name, format!("{} is not an integer", place.name)),
        }
    }

    /// A literal as it is, and of a name what the JCL calls the file: what is
    /// after the last hyphen. For GnuCOBOL it is an item which has the name,
    /// or if there is none, the name itself.
    fn assigned(&self, clause: &Rc<Tree>) -> Result<Operand> {
        let to = part(clause, "assignToClause")?;
        if parts(&to).iter().any(|p| matches!(p, Part::Word(w) if w != "TO")) {
            return unsupported(clause);
        }
        let name = only(&to)?;
        let text = |t: &str| Ok(Operand::Text(t.as_bytes().to_vec()));
        match name.name().unwrap_or_default() {
            "literal" => match self.literal(&name)? {
                Operand::Text(t) => Ok(Operand::Text(t)),
                _ => unsupported(clause),
            },
            "name" if self.rules.assigns_to_items => {
                let word = upper(&name);
                let items = &self.program.items;
                let mut found = (0..items.len()).filter(|&i| items[i].name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&word)));
                let own = match (found.next(), found.next()) {
                    (Some(_), Some(_)) => return error(&name, format!("{word} is ambiguous")),
                    (found, _) => found.map(|i| Target { program: self.id, definition: Definition::Item(i) }),
                };
                // It can be GLOBAL in a program around this one.
                let outer = match self.outcome(&name) {
                    Some(&Outcome::Resolved(t)) if t.program != self.id => Some(t),
                    _ => None,
                };
                match own.or(outer) {
                    None => text(&text_of(&name)),
                    item => match self.place_in(item, &name, Vec::new())? {
                        p if matches!(&*p.kind, Kind::Text) => Ok(Operand::Item(p)),
                        _ => unsupported(clause),
                    },
                }
            }
            "name" => text(upper(&name).rsplit('-').next().unwrap_or_default()),
            _ => unsupported(clause),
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

    pub fn open(&mut self, s: &Rc<Tree>) -> Result<()> {
        let mut mode = None;
        // Each with the words after it.
        let mut files: Vec<(OpenMode, Rc<Tree>, Vec<String>)> = Vec::new();
        for p in parts(s) {
            let w = match p {
                Part::Word(w) => w,
                Part::Node(n) => {
                    let (Some(mode), "fileName") = (mode, n.name().unwrap_or_default()) else { return unsupported(s) };
                    files.push((mode, n, Vec::new()));
                    continue;
                }
            };
            match (w.as_str(), files.last_mut()) {
                ("OPEN", None) => {}
                ("INPUT", _) => mode = Some(OpenMode::Input),
                ("OUTPUT", _) => mode = Some(OpenMode::Output),
                ("I-O", _) => mode = Some(OpenMode::Both),
                ("EXTEND", _) => mode = Some(OpenMode::Extend),
                (_, Some((.., words))) => words.push(w),
                _ => return unsupported(s),
            }
        }
        for (mode, name, words) in files {
            let file = self.file(&name)?;
            let words: Vec<&str> = words.iter().map(String::as_str).filter(|w| *w != "WITH").collect();
            // GnuCOBOL does not look at it.
            let no_rewind = match words.as_slice() {
                [] => false,
                ["NO", "REWIND"] => !self.rules.has_gnucobol_statuses,
                _ => return unsupported(s),
            };
            if no_rewind && self.files[file].as_ref().is_some_and(|f| f.keyed.is_some()) {
                return error(s, format!("{} is not a sequential file", text_of(&name)));
            }
            if no_rewind && !matches!(mode, OpenMode::Input | OpenMode::Output) {
                return error(s, "NO REWIND is only for INPUT and OUTPUT");
            }
            self.add(Operation::Open { file, mode, no_rewind }, s);
            let done = self.declare(file, s);
            self.declared(done, s);
        }
        Ok(())
    }

    pub fn close(&mut self, s: &Rc<Tree>) -> Result<()> {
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
            let done = self.declare(file, s);
            self.declared(done, s);
        }
        Ok(())
    }

    pub fn read(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut file, mut into, mut next, mut key) = (None, None, false, None);
        for p in parts(s) {
            match p {
                Part::Word(w) if w == "NEXT" => next = true,
                Part::Word(w) if matches!(w.as_str(), "READ" | "RECORD" | "INTO" | "KEY" | "IS") => {}
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "fileName" => file = Some(self.file(&n)?),
                    "identifier_format2" => into = Some((self.target(&n)?, n)),
                    "qualifiedDataName" => key = Some(n),
                    "atEnd" | "notAtEnd" | "invalidKey" | "notInvalidKey" | "end" => {}
                    _ => return unsupported(s),
                },
                _ => return unsupported(s),
            }
        }
        let Some(file) = file else { return unsupported(s) };
        let access = self.files[file].as_ref().and_then(|f| f.keyed.as_ref()).map(|k| k.access);
        let by = match access {
            Some(Access::Random) if next => return error(s, "NEXT is not possible with ACCESS MODE RANDOM"),
            Some(Access::Random | Access::Dynamic) if !next => Reading::Key(match &key {
                Some(k) => self.key_for(file, k, false)?.0,
                None => 0,
            }),
            _ if key.is_some() => return error(s, "KEY is only for reading by a key"),
            _ => Reading::Next,
        };
        let (failed, succeeded, others) = match by {
            Reading::Next => ("atEnd", "notAtEnd", ["invalidKey", "notInvalidKey"]),
            Reading::Key(_) => ("invalidKey", "notInvalidKey", ["atEnd", "notAtEnd"]),
        };
        if others.iter().any(|o| s.has_child(o)) && self.files[file].is_some() {
            let text = match by {
                Reading::Next => "INVALID KEY is only for reading by a key",
                Reading::Key(_) => "AT END is only for reading the next record",
            };
            return error(s, text);
        }
        self.add(Operation::Read { file, by, handled: s.has_child(failed) }, s);
        let done = self.declare(file, s);
        self.got_record(file, into, s)?;
        self.either(s, failed, succeeded, context)?;
        self.declared(done, s);
        Ok(())
    }

    /// The INTO phrase of READ and RETURN.
    pub fn got_record(&mut self, file: FileId, into: Option<(Place, Rc<Tree>)>, s: &Rc<Tree>) -> Result<()> {
        if let Some((to, node)) = into {
            let (program, description) = self.described(file);
            let from = match (description.records.as_slice(), &self.files[file]) {
                (&[one], _) => self.place_in(Some(Target { program, definition: Definition::Item(one) }), &node, Vec::new())?,
                (_, Some(f)) => f.record.clone(),
                // That is an error already.
                (_, None) => return Ok(()),
            };
            let from = Operand::Item(from);
            let (yes, next) = (self.block(), self.block());
            self.end(End::Branch { condition: Condition::Succeeded, yes, no: next }, s, yes);
            self.move_to(from, vec![(to, node)], s)?;
            self.end(End::Jump(next), s, next);
        }
        Ok(())
    }

    /// The phrases for what can happen with a record.
    pub fn either(&mut self, s: &Rc<Tree>, failed: &str, succeeded: &str, context: Context) -> Result<()> {
        let body = |n: &str| s.child_named(n).and_then(|p| p.child_named("nestedStatements"));
        let (failed, succeeded) = (body(failed), body(succeeded));
        if failed.is_none() && succeeded.is_none() {
            return Ok(());
        }
        // With any other error none is executed.
        let (after, otherwise) = (self.block(), self.block());
        let start = |l: &mut Self, body: &Option<Rc<Tree>>| if body.is_some() { l.block() } else { after };
        let starts = (start(self, &failed), start(self, &succeeded));
        self.end(End::Branch { condition: Condition::Failed, yes: starts.0, no: otherwise }, s, otherwise);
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
        let place = self.place(name)?;
        let Some(f) = &self.files[file] else { return Ok((0, 0)) };
        let Some(keyed) = &f.keyed else { return error(name, format!("{} has no keys", f.name)) };
        if let Some(number) = &keyed.number {
            if (number.area, number.address, number.size) == (place.area, place.address, place.size) {
                return Ok((0, place.size));
            }
        }
        if let Some(at) = self.within(&place, &f.record) {
            if let Some(i) = keyed.keys.iter().position(|k| k.place == at) {
                return Ok((i, at.len()));
            }
            let fits = |k: &&(usize, &Key)| or_part && k.1.place.start == at.start && at.end <= k.1.place.end;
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
                Part::Node(n) if matches!(n.name(), Some("fileName" | "invalidKey" | "notInvalidKey" | "end")) => {}
                _ => return unsupported(s),
            }
        }
        let file = self.file(&part(s, "fileName")?)?;
        self.keyed(file, s)?;
        self.add(Operation::Delete { file, handled: s.has_child("invalidKey") }, s);
        self.either_key(file, s, context)
    }

    pub fn start(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut by, mut key) = (Relation::Equal, None);
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "START" | "KEY") => {}
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "fileName" | "invalidKey" | "notInvalidKey" | "end" => {}
                    "relop" => by = relation(&n)?,
                    "identifier" => key = Some(n),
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
        let first = keyed.keys.first().map_or(0, |k| k.place.len());
        let (key, length) = key.map_or(Ok((0, first)), |k| self.key_for(file, &k, true))?;
        let relation = match by {
            Relation::Less => Start::Less,
            Relation::LessOrEqual => Start::LessOrEqual,
            Relation::Equal => Start::Equal,
            Relation::GreaterOrEqual => Start::GreaterOrEqual,
            Relation::Greater => Start::Greater,
            Relation::NotEqual => return unsupported(s),
        };
        self.add(Operation::Start { file, key, length, relation, handled: s.has_child("invalidKey") }, s);
        self.either_key(file, s, context)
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
        let record = self.place(&only(&name)?)?;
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
            let value = self.operand(&from)?;
            self.move_to(value, vec![(record.clone(), from)], s)?;
        }
        Ok((file, record))
    }

    pub fn write(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut from, mut advance, mut before) = (None, None, None);
        for p in parts(s) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "BEFORE" | "AFTER" => before = Some(w == "BEFORE"),
                    "PAGE" => advance = Some(Advance::Page),
                    "WRITE" | "FROM" | "ADVANCING" | "LINE" | "LINES" => {}
                    _ => return unsupported(s),
                },
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "recordName" | "invalidKey" | "notInvalidKey" | "end" => {}
                    "identifier" | "literal" if before.is_none() => from = Some(n),
                    "identifier" | "mnemonicName" | "integer" | "zero" if before.is_some() => {
                        advance = Some(match self.channel(&n)? {
                            Some(advance) => advance,
                            None => Advance::Lines(as_number(self.value(&n)?, &n)?),
                        });
                    }
                    _ => return unsupported(s),
                },
            }
        }
        if before.is_some() != advance.is_some() {
            return unsupported(s);
        }
        let (file, record) = self.record_of(s, from, false)?;
        let handled = self.handles_key(file, s)?;
        if let (Some(_), Some(f)) = (&advance, &mut self.files[file]) {
            if f.organization == Organization::Lines {
                return error(s, "not supported: ADVANCING for a file which is LINE SEQUENTIAL");
            }
            if f.keyed.is_some() {
                return error(s, format!("ADVANCING is not possible for {}", f.name));
            }
            f.organization = Organization::Print;
        }
        self.add(Operation::Write { file, record, advance, before: before == Some(true), handled }, s);
        self.either_key(file, s, context)
    }

    pub fn rewrite(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let mut from = None;
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "REWRITE" | "FROM") => {}
                Part::Node(n) if matches!(n.name(), Some("recordName" | "invalidKey" | "notInvalidKey" | "end")) => {}
                Part::Node(n) if matches!(n.name(), Some("identifier" | "literal")) => from = Some(n),
                _ => return unsupported(s),
            }
        }
        let (file, record) = self.record_of(s, from, false)?;
        let handled = self.handles_key(file, s)?;
        self.add(Operation::Rewrite { file, record, handled }, s);
        self.either_key(file, s, context)
    }
}

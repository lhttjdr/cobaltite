//! Files, and the statements for them.

use std::rc::Rc;

use koopa_core::trees::Tree;
use koopa_semantics::Definition;

use crate::lower::Lowerer;
use crate::operands::as_number;
use crate::statements::{check_move, part, Context};
use crate::syntax::{error, nodes, only, parts, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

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
        if file.is_sort_file {
            return error(description, format!("not supported: {name} is a file for SORT"));
        }
        let (mut assigned, mut organization, mut status) = (None, Organization::Fixed, None);
        for c in nodes(select) {
            match c.name().unwrap_or_default() {
                "selectClause" if upper(&c).starts_with("SELECT OPTIONAL ") => return unsupported(&c),
                "selectClause" | "reserveClause" => {}
                "assignClause" => assigned = Some(self.assigned(&c)?),
                "organizationClause" => match upper(&c).trim_start_matches("ORGANIZATION ").trim_start_matches("IS ") {
                    "SEQUENTIAL" => {}
                    "LINE SEQUENTIAL" => organization = Organization::Lines,
                    _ => return unsupported(&c),
                },
                "accessModeClause" if upper(&c).ends_with(" SEQUENTIAL") => {}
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
        let mut record: Option<Place> = None;
        for &r in &file.records {
            let one = self.record(r, &file.name_node)?;
            match &mut record {
                None => record = Some(one),
                Some(all) if all.size != one.size && organization == Organization::Fixed => {
                    return error(description, format!("not supported: the records of {name} have different lengths"));
                }
                Some(all) => all.size = all.size.max(one.size),
            }
        }
        let Some(record) = record else { return error(description, format!("{name} has no records")) };
        let record = Place { name: name.clone(), kind: Rc::new(Kind::Text), item: None, ..record };
        for c in nodes(description) {
            match c.name().unwrap_or_default() {
                "fileName" | "blockContainsClause" | "labelRecords" | "dataRecords" => {}
                "recordingMode" if matches!(upper(&c).split(' ').next_back(), Some("F" | "FIXED")) => {}
                "recordClause" => {
                    let text = upper(&c);
                    let numbers: Vec<usize> = text.split(' ').filter_map(|w| w.parse().ok()).collect();
                    // With 0 the length is found elsewhere, such as in the JCL.
                    let fits = matches!(numbers[..], [n] if n == 0 || n == record.size);
                    if !fits || text.contains("VARYING") {
                        return unsupported(&c);
                    }
                }
                _ => return unsupported(&c),
            }
        }
        Ok(File { name: name.clone(), assigned, organization, record, status })
    }

    /// A literal as it is, and of a name what the JCL calls the file: what is
    /// after the last hyphen.
    fn assigned(&self, clause: &Rc<Tree>) -> Result<String> {
        let to = part(clause, "assignToClause")?;
        if parts(&to).iter().any(|p| matches!(p, Part::Word(w) if w != "TO")) {
            return unsupported(clause);
        }
        let name = only(&to)?;
        match name.name().unwrap_or_default() {
            "literal" => match self.literal(&name)? {
                Operand::Text(t) => Ok(String::from_utf8_lossy(&t).trim_end().to_string()),
                _ => unsupported(clause),
            },
            "name" => Ok(upper(&name).rsplit('-').next().unwrap_or_default().to_string()),
            _ => unsupported(clause),
        }
    }

    /// What can only be told when all statements are known.
    pub fn check_files(&mut self) {
        let mut errors = Vec::new();
        for (operation, at) in self.blocks.iter().flat_map(|b| &b.operations) {
            let Operation::Open { file, mode } = operation else { continue };
            let Some(f) = &self.files[*file] else { continue };
            let text = match (f.organization, mode) {
                (Organization::Print, OpenMode::Input | OpenMode::Both) => "reading a file which is written with ADVANCING",
                (Organization::Lines, OpenMode::Both) => "I-O for a file which is LINE SEQUENTIAL",
                _ => continue,
            };
            errors.push(Error { position: at.clone(), text: format!("not supported: {text}") });
        }
        errors.into_iter().for_each(|e| self.fail(e));
    }

    // -- statements ----------------------------------------------------------

    fn file(&self, name: &Rc<Tree>) -> Result<FileId> {
        match self.definition(name)? {
            Some(Definition::File(i)) => Ok(i),
            _ => error(name, format!("{} is not a file", upper(name))),
        }
    }

    pub fn open(&mut self, s: &Rc<Tree>) -> Result<()> {
        let mut mode = None;
        for p in parts(s) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "OPEN" => {}
                    "INPUT" => mode = Some(OpenMode::Input),
                    "OUTPUT" => mode = Some(OpenMode::Output),
                    "I-O" => mode = Some(OpenMode::Both),
                    "EXTEND" => mode = Some(OpenMode::Extend),
                    _ => return unsupported(s),
                },
                Part::Node(n) => {
                    let (Some(mode), "fileName") = (mode, n.name().unwrap_or_default()) else { return unsupported(s) };
                    let file = self.file(&n)?;
                    self.add(Operation::Open { file, mode }, s);
                }
            }
        }
        Ok(())
    }

    pub fn close(&mut self, s: &Rc<Tree>) -> Result<()> {
        for p in parts(s) {
            match p {
                Part::Word(w) if w == "CLOSE" => {}
                Part::Node(n) if n.is_node_named("fileName") => {
                    let file = self.file(&n)?;
                    self.add(Operation::Close { file }, s);
                }
                _ => return unsupported(s),
            }
        }
        Ok(())
    }

    pub fn read(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut file, mut into) = (None, None);
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "READ" | "NEXT" | "RECORD" | "INTO") => {}
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "fileName" => file = Some(self.file(&n)?),
                    "identifier_format2" => into = Some((self.place(&n)?, n)),
                    "atEnd" | "notAtEnd" | "end" => {}
                    _ => return unsupported(s),
                },
                _ => return unsupported(s),
            }
        }
        let Some(file) = file else { return unsupported(s) };
        let body = |n: &str| s.child_named(n).and_then(|p| p.child_named("nestedStatements"));
        let (at_end, not_at_end) = (body("atEnd"), body("notAtEnd"));
        self.add(Operation::Read { file, handled: at_end.is_some() }, s);
        if let Some((to, node)) = into {
            let from = match (self.program.files[file].records.as_slice(), &self.files[file]) {
                (&[one], _) => self.record(one, &node)?,
                (_, Some(f)) => f.record.clone(),
                // That is an error already.
                (_, None) => return Ok(()),
            };
            let from = Operand::Item(from);
            check_move(&from, &to.name, &to.kind, &node)?;
            let (yes, next) = (self.block(), self.block());
            self.end(End::Branch { condition: Condition::Succeeded, yes, no: next }, s, yes);
            self.add(Operation::Move { from, to: vec![to] }, s);
            self.end(End::Jump(next), s, next);
        }
        if at_end.is_none() && not_at_end.is_none() {
            return Ok(());
        }
        // With an error other than the end of the file none is executed.
        let (after, otherwise) = (self.block(), self.block());
        let start = |l: &mut Self, body: &Option<Rc<Tree>>| if body.is_some() { l.block() } else { after };
        let starts = (start(self, &at_end), start(self, &not_at_end));
        self.end(End::Branch { condition: Condition::Failed, yes: starts.0, no: otherwise }, s, otherwise);
        self.end(End::Branch { condition: Condition::Succeeded, yes: starts.1, no: after }, s, after);
        for (start, body) in [(starts.0, at_end), (starts.1, not_at_end)] {
            self.body(start, body, after, s, context);
        }
        Ok(())
    }

    /// The record of WRITE and REWRITE, after the MOVE of a FROM phrase.
    fn record_of(&mut self, s: &Rc<Tree>, from: Option<Rc<Tree>>) -> Result<(FileId, Place)> {
        let name = part(s, "recordName")?;
        let record = self.place(&only(&name)?)?;
        let file = record.item.map(|i| &self.program.items[i]).filter(|i| i.parent.is_none()).and_then(|i| i.file);
        let Some(file) = file else { return error(&name, format!("{} is not the record of a file", record.name)) };
        if let Some(from) = from {
            let value = self.operand(&from)?;
            check_move(&value, &record.name, &record.kind, &from)?;
            self.add(Operation::Move { from: value, to: vec![record.clone()] }, s);
        }
        Ok((file, record))
    }

    pub fn write(&mut self, s: &Rc<Tree>) -> Result<()> {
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
                    "recordName" | "end" => {}
                    "identifier" | "literal" if before.is_none() => from = Some(n),
                    "identifier" | "integer" | "zero" if before.is_some() => {
                        advance = Some(Advance::Lines(as_number(self.value(&n)?, &n)?));
                    }
                    _ => return unsupported(s),
                },
            }
        }
        if before.is_some() != advance.is_some() {
            return unsupported(s);
        }
        let (file, record) = self.record_of(s, from)?;
        if let (Some(_), Some(f)) = (&advance, &mut self.files[file]) {
            if f.organization == Organization::Lines {
                return error(s, "not supported: ADVANCING for a file which is LINE SEQUENTIAL");
            }
            f.organization = Organization::Print;
        }
        self.add(Operation::Write { file, record, advance, before: before == Some(true) }, s);
        Ok(())
    }

    pub fn rewrite(&mut self, s: &Rc<Tree>) -> Result<()> {
        let mut from = None;
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "REWRITE" | "FROM") => {}
                Part::Node(n) if matches!(n.name(), Some("recordName" | "end")) => {}
                Part::Node(n) if matches!(n.name(), Some("identifier" | "literal")) => from = Some(n),
                _ => return unsupported(s),
            }
        }
        let (file, record) = self.record_of(s, from)?;
        self.add(Operation::Rewrite { file, record }, s);
        Ok(())
    }
}

//! SORT and MERGE, and the statements in their procedures.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::Definition;

use crate::lower::Lowerer;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, parts, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

impl Lowerer<'_> {
    fn sort_file(&self, name: &Rc<Tree>) -> Result<FileId> {
        match self.definition(name)? {
            Some(Definition::File(i)) if self.program.files[i].is_sort_file => Ok(i),
            _ => error(name, format!("{} is not a file with an SD", upper(name))),
        }
    }

    pub fn sort(&mut self, s: &Rc<Tree>) -> Result<()> {
        let Some(name) = s.child_named("fileName") else {
            return error(s, "not supported: SORT for a table");
        };
        let file = self.sort_file(&name)?;
        let is_merge = s.is_node_named("mergeStatement");
        let mut keys = Vec::new();
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "key" => self.sort_keys(file, &n, &mut keys)?,
                // Those with the same keys always stay in order.
                "fileName" | "duplicates" | "input" | "using" | "output" | "giving" => {}
                _ => return unsupported(&n),
            }
        }
        let keys: Rc<[SortKey]> = keys.into();
        self.add(Operation::SortBegin { file }, s);
        if let Some(using) = s.child_named("using") {
            for n in using.children_named("fileName") {
                let from = self.file(&n)?;
                self.fits(from, file, &n)?;
                let merges = is_merge.then(|| keys.clone());
                self.add(Operation::SortUsing { file, from, merges }, &n);
            }
        }
        self.sort_procedure(s, "input")?;
        self.add(Operation::SortRecords { file, keys }, s);
        if let Some(giving) = s.child_named("giving") {
            for n in giving.children_named("fileName") {
                let to = self.file(&n)?;
                self.fits(file, to, &n)?;
                self.add(Operation::SortGiving { file, to }, &n);
            }
        }
        self.sort_procedure(s, "output")?;
        self.add(Operation::SortEnd { file }, s);
        Ok(())
    }

    fn sort_keys(&self, file: FileId, node: &Rc<Tree>, keys: &mut Vec<SortKey>) -> Result<()> {
        for n in node.children_named("qualifiedDataName") {
            let key = self.place(&n)?;
            let Some(f) = &self.files[file] else { continue };
            let Some(place) = self.within(&key, &f.record).filter(|p| p.end <= f.smallest) else {
                return error(&n, format!("{} is not in all records of {}", key.name, f.name));
            };
            keys.push(SortKey { name: key.name, place, kind: key.kind, descends: node.has_child("desc") });
        }
        Ok(())
    }

    /// Records must not lose anything on their way from one file to another.
    fn fits(&self, from: FileId, to: FileId, at: &Rc<Tree>) -> Result<()> {
        let (Some(from), Some(to)) = (&self.files[from], &self.files[to]) else { return Ok(()) };
        if from.record.size > to.record.size {
            return error(at, format!("not supported: the records of {} are longer than those of {}", from.name, to.name));
        }
        Ok(())
    }

    fn sort_procedure(&mut self, s: &Rc<Tree>, phrase: &str) -> Result<()> {
        let Some(phrase) = s.child_named(phrase) else { return Ok(()) };
        let names = phrase.children_named("procedureName");
        let (Some(first), Some(last)) = (names.first(), names.last()) else { return unsupported(&phrase) };
        let (first, last) = (self.procedure(first)?, self.procedure(last)?);
        if self.declarative_of(Some(first)).or(self.declarative_of(Some(last))).is_some() {
            return error(&phrase, "not supported: a section of the DECLARATIVES here");
        }
        let then = self.block();
        self.end(End::Perform { first: self.starts[first], last, then }, s, then);
        Ok(())
    }

    pub fn release(&mut self, s: &Rc<Tree>) -> Result<()> {
        let mut from = None;
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "RELEASE" | "FROM") => {}
                Part::Node(n) if n.is_node_named("recordName") => {}
                Part::Node(n) if matches!(n.name(), Some("identifier" | "literal")) => from = Some(n),
                _ => return unsupported(s),
            }
        }
        let (file, record) = self.record_of(s, from, true)?;
        self.add(Operation::Release { file, record }, s);
        Ok(())
    }

    pub fn return_statement(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "RETURN" | "RECORD") => {}
                Part::Node(n) if matches!(n.name(), Some("fileName" | "into" | "atEnd" | "notAtEnd" | "end")) => {}
                _ => return unsupported(s),
            }
        }
        let file = self.sort_file(&part(s, "fileName")?)?;
        let into = match s.child_named("into") {
            Some(into) => {
                let node = part(&into, "identifier")?;
                Some((self.target(&node)?, node))
            }
            None => None,
        };
        self.add(Operation::Return { file }, s);
        self.got_record(file, into, s)?;
        self.either(s, "atEnd", "notAtEnd", context)
    }
}

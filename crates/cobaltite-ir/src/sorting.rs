//! SORT and MERGE, and the statements in their procedures. SORT for tables.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::{Definition, ItemId, Target};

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
            return self.sort_table(s);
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
        let after = self.block();
        self.add(Operation::SortBegin { file, after }, s);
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
        self.end(End::Jump(after), s, after);
        Ok(())
    }

    /// After RELEASE and RETURN, with which 16 in SORT-RETURN ends the SORT.
    fn can_stop(&mut self, file: FileId, s: &Tree) {
        if self.sort_return.is_some() && !self.rules.sorts_without_files {
            let next = self.block();
            self.end(End::StopSort { file, next }, s, next);
        }
    }

    fn sort_table(&mut self, s: &Rc<Tree>) -> Result<()> {
        let (mut table, mut phrases) = (None, Vec::new());
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "qualifiedDataName" => table = Some(n),
                "key" => phrases.push(n),
                // Those with the same keys always stay in order.
                "duplicates" => {}
                _ => return unsupported(&n),
            }
        }
        let Some(node) = table else { return unsupported(s) };
        let name = self.name(&node)?;
        let Some(Target { program, definition: Definition::Item(id) }) = self.resolved(&name.node)? else {
            return error(&node, format!("{} is not a table", upper(&node)));
        };
        let Some((up, owner)) = self.around(program) else { return unsupported(&node) };
        let (table, stride) = owner.whole_table(id, &name.node, self.subscripts(&name.subscripts)?)?;
        let table = self.seen(table, up);
        // Those in the description of the table, if there are none here. That
        // can be in a TYPEDEF, also of another program.
        let written = phrases.is_empty().then(|| self.around(owner.origin(id).0)).flatten();
        let resolver = written.map_or(&*self, |w| w.1);
        if phrases.is_empty() {
            let clause = owner.program.items[id].node.child_named("occursClause");
            phrases = clause.map_or(Vec::new(), |c| c.children_named("keyIs").to_vec());
        }
        if phrases.is_empty() {
            return error(s, format!("there are no keys for {}", table.name));
        }
        let mut keys = Vec::new();
        for p in phrases {
            let descends = p.has_child("desc") || p.has_child("descending");
            let names = p.children_named("qualifiedDataName");
            if names.is_empty() {
                let kind = Rc::new(owner.kind_of(id)?);
                keys.push(SortKey { name: table.name.clone(), place: 0..stride, kind, descends });
            }
            for n in names.iter() {
                let name = resolver.name(n)?;
                let key = match resolver.resolved(&name.node)? {
                    Some(Target { program: p, definition: Definition::Item(key) }) if written.is_some() => {
                        let origin = self.around(p).map(|a| a.1.origin(key));
                        let is_it = |&i: &ItemId| Some(owner.origin(i)) == origin && owner.is_below(i, id);
                        let Some(key) = (0..owner.program.items.len()).find(is_it) else { return unsupported(n) };
                        key
                    }
                    Some(Target { program: p, definition: Definition::Item(key) })
                        if p == program && name.subscripts.is_empty() && name.modifier.is_none() =>
                    {
                        key
                    }
                    _ => return unsupported(n),
                };
                keys.push(owner.key_of_table(id, key, &name.node, descends)?);
            }
        }
        self.add(Operation::SortTable { table, stride, keys: keys.into() }, s);
        Ok(())
    }

    /// Whether an item is the group `around` or in it.
    fn is_below(&self, id: ItemId, around: ItemId) -> bool {
        std::iter::successors(Some(id), |&i| self.program.items[i].parent).any(|i| i == around)
    }

    /// A key which is in each occurrence of a table, or is that itself.
    fn key_of_table(&self, table: ItemId, id: ItemId, name: &Rc<Tree>, descends: bool) -> Result<SortKey> {
        let items = &self.program.items;
        let mut at = id;
        while at != table {
            let Some(parent) = items[at].parent.filter(|_| items[at].occurs.is_none() && items[at].renames.is_none()) else {
                let text = "is not an item of the table, or is in another table in it";
                return error(name, format!("{} {text}", upper(name)));
            };
            at = parent;
        }
        let (layout, whole) = (self.layout(id, name)?, self.layout(table, name)?);
        let start = (layout.offset - whole.offset) as usize;
        let kind = Rc::new(self.kind_of(id)?);
        if matches!(&*kind, Kind::Floating(_)) {
            return floating_key(name);
        }
        Ok(SortKey { name: upper(name), place: start..start + layout.size as usize, kind, descends })
    }

    fn sort_keys(&self, file: FileId, node: &Rc<Tree>, keys: &mut Vec<SortKey>) -> Result<()> {
        for n in node.children_named("qualifiedDataName") {
            let key = self.place(&n)?;
            if matches!(&*key.kind, Kind::Floating(_)) {
                return floating_key(&n);
            }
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
        self.can_stop(file, s);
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
        self.can_stop(file, s);
        self.got_record(file, into, s)?;
        self.either(s, "atEnd", "notAtEnd", context)
    }
}

fn floating_key<T>(name: &Tree) -> Result<T> {
    error(name, format!("not supported: the key {}, which is in floating point", upper(name)))
}

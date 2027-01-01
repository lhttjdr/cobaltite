//! SORT and MERGE, and the statements in their procedures. SORT for tables.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::{Definition, ItemId, ProgramId, Target};
use cobaltite_runtime::{Number, Repr};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, parts, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

impl Lowerer<'_> {
    pub(crate) fn sort_file(&self, name: &Rc<Tree>) -> Result<FileId> {
        // [MF] The class initialization code uses the File Section of its class (17.4 of lrooxt in Object COBOL 4.1).
        let found = match self.is_class_initialization() {
            true => self.resolved(name)?,
            false => self.definition(name)?.map(|definition| Target { program: self.id, definition }),
        };
        match found {
            Some(Target { program, definition: Definition::File(i) }) if self.around(program).is_some_and(|(_, l)| l.program.files[i].is_sort_file) => Ok(self.file_in(program, i)),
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
                "fileName" | "duplicates" | "sequence" | "input" | "using" | "output" | "giving" => {}
                _ => return unsupported(&n),
            }
        }
        let order = self.order_for_sort(s, self.order.clone())?;
        keys.iter_mut().for_each(|k| k.collation = order.clone());
        let keys: Rc<[SortKey]> = keys.into();
        let after = self.block();
        self.add(Operation::SortBegin { file, after }, s);
        if let Some(using) = s.child_named("using") {
            for n in using.children_named("fileName") {
                let from = self.file(&n)?;
                self.check_index_format(from, &n)?;
                self.fits(from, file, &n)?;
                let merges = is_merge.then(|| keys.clone());
                self.add(Operation::SortUsing { file, from, merges }, &n);
                self.after_file(file, from, is_merge, s, &n);
            }
        }
        self.sort_procedure(s, "input")?;
        self.add(Operation::SortRecords { file, keys }, s);
        if let Some(giving) = s.child_named("giving") {
            for n in giving.children_named("fileName") {
                let to = self.file(&n)?;
                self.check_index_format(to, &n)?;
                self.fits(file, to, &n)?;
                self.add(Operation::SortGiving { file, to, is_merge }, &n);
                self.after_file(file, to, is_merge, s, &n);
            }
        }
        self.sort_procedure(s, "output")?;
        self.add(Operation::SortEnd { file }, s);
        self.end(End::Jump(after), s, after);
        Ok(())
    }

    /// After USING and GIVING of the file `used`.
    fn after_file(&mut self, file: FileId, used: FileId, is_merge: bool, s: &Tree, n: &Tree) {
        if self.rules.lines_of_micro_focus {
            self.sort_declares(used, is_merge, n);
            self.can_stop_itself(file, is_merge, n);
        } else {
            self.after_use(file, used, s);
        }
    }

    /// Not for Micro Focus: performs its USE procedure of the file `used` if that is needed. 16 in SORT-RETURN then ends the SORT
    /// (HRLHLHCLANU020). Without that the program ends there: see [`cobaltite_runtime::sorting::after_use_text`].
    fn after_use(&mut self, file: FileId, used: FileId, s: &Tree) {
        if !self.rules.sort_performs_use() {
            return;
        }
        let Some(then) = self.declare(used, s) else { return };
        let next = self.block();
        self.end(End::Jump(next), s, then);
        self.back_at(s);
        self.can_stop(file, s);
        let name = self.files[used].as_ref().map(|f| f.name.clone()).unwrap_or_default();
        self.add(Operation::Fail(cobaltite_runtime::sorting::after_use_text(&name)), s);
        self.end(End::Jump(next), s, next);
    }

    /// [MF] After what was done with a file of USING or GIVING: "any associated USE AFTER EXCEPTION procedures are executed"
    /// (HRLHLHPDFC04, HRLHLHPDFA01). Then the SORT goes on, which closes the file, and that can need the procedure again.
    fn sort_declares(&mut self, file: FileId, is_merge: bool, n: &Tree) {
        let has_some = self.files[file].as_ref().is_some_and(|f| !f.declaratives.is_empty());
        if !has_some {
            return;
        }
        let (again, otherwise) = (self.block(), self.block());
        self.end(End::Declare { file, then: again, otherwise }, n, again);
        self.back_at(n);
        self.add(Operation::SortDeclared { file, is_merge }, n);
        self.end(End::Declare { file, then: again, otherwise }, n, otherwise);
    }

    /// After RELEASE and RETURN, with which 16 in SORT-RETURN ends the SORT.
    fn can_stop(&mut self, file: FileId, s: &Tree) {
        self.stops(file, false, s);
    }

    /// [MF] After a file of USING or GIVING. "You can set the SORT-RETURN special register to 16 in an error declarative or
    /// input/output procedure [...]. The operation is terminated on the next RETURN or RELEASE statement" (HRLHLHPDFC04), so also on
    /// one which the SORT does itself for its files. The page of MERGE has that for its output procedure only (HRLHLHPDFA01).
    fn can_stop_itself(&mut self, file: FileId, is_merge: bool, s: &Tree) {
        if !is_merge && self.rules.lines_of_micro_focus {
            self.stops(file, true, s);
        }
    }

    fn stops(&mut self, file: FileId, implied: bool, s: &Tree) {
        if self.sort_return.is_some() && !self.rules.sorts_without_files {
            let next = self.block();
            self.end(End::StopSort { file, implied, next }, s, next);
        }
    }

    fn sort_table(&mut self, s: &Rc<Tree>) -> Result<()> {
        self.needs("run.sort.tables", s)?;
        let (mut table, mut phrases) = (None, Vec::new());
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "qualifiedDataName" => table = Some(n),
                "key" => phrases.push(n),
                // Those with the same keys always stay in order.
                "duplicates" | "sequence" => {}
                _ => return unsupported(&n),
            }
        }
        let Some(node) = table else { return unsupported(s) };
        let name = self.name(&node)?;
        let Some(Target { program, definition: Definition::Item(id) }) = self.resolved(&name.node)? else {
            return error(&node, format!("{} is not a table", upper(&node)));
        };
        let Some((up, owner)) = self.around(program) else { return unsupported(&node) };
        let mut subscripts = self.subscripts(&name.subscripts)?;
        if subscripts.is_empty() && self.program.settings.rules.sort_table_by_indexes == Some(true) {
            subscripts = self.indexes_around(program, owner, id, &node)?;
        }
        let (table, stride) = owner.whole_table(id, &name.node, subscripts)?;
        let table = self.with_unset(self.seen(table, up));
        let mut keys = Vec::new();
        // Those in the description of the table, if there are none here.
        if phrases.is_empty() {
            for (key, name, descends) in self.keys_of_table(owner, id, &name.node)? {
                keys.push(owner.key_of_table(id, key, &name, descends)?);
            }
        }
        for p in phrases {
            let descends = p.has_child("desc");
            let names = p.children_named("qualifiedDataName");
            if names.is_empty() {
                let kind = Rc::new(owner.kind_of(id)?);
                self.floating_key(&kind, &p)?;
                keys.push(SortKey { name: table.name.clone(), place: 0..stride, kind, descends, collation: None });
            }
            for n in names.iter() {
                let name = self.name(n)?;
                let key = match self.resolved(&name.node)? {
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
        let order = self.order_for_sort(s, self.order.clone().filter(|_| self.rules.sorts_tables_by_collation))?;
        keys.iter_mut().for_each(|k| k.collation = order.clone());
        self.add(Operation::SortTable { table, stride, keys: keys.into() }, s);
        Ok(())
    }

    /// [MF] The occurrences of the tables around the one which SORT names without subscripts: "an index-name must be associated with each data
    /// item containing an OCCURS clause to which the data item referenced by data-name-2 is subordinate", and the first index of each tells
    /// which (HRLHLHPDFC04).
    fn indexes_around(&self, program: ProgramId, owner: &Lowerer, id: ItemId, node: &Rc<Tree>) -> Result<Vec<Expression>> {
        let mut all = owner.tables(id)?;
        all.pop();
        let index = |(table, ..): (ItemId, usize, u64)| {
            let Some(first) = owner.program.indexes.iter().position(|x| x.item == table) else {
                let around = owner.program.items[table].name.as_deref().unwrap_or("FILLER").to_uppercase();
                return error(node, format!("{around}, a table in which {} is, has no index, which SORT needs without a subscript", upper(node)));
            };
            Ok(Expression::Item(self.index_of(program, first, node)?))
        };
        all.into_iter().map(index).collect()
    }

    /// Whether an item is the group `around` or in it.
    pub fn is_below(&self, id: ItemId, around: ItemId) -> bool {
        std::iter::successors(Some(id), |&i| self.program.items[i].parent).any(|i| i == around)
    }

    /// A key which is in each occurrence of a table, or is that itself.
    pub fn key_of_table(&self, table: ItemId, id: ItemId, name: &Rc<Tree>, descends: bool) -> Result<SortKey> {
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
        self.floating_key(&kind, name)?;
        check_key(&kind, name)?;
        Ok(SortKey { name: upper(name), place: start..start + layout.size as usize, kind, descends, collation: None })
    }

    /// [MF] A key which is COMP-1 or COMP-2: "KEY data items can be floating-point items ... If the KEY data item is internal
    /// floating-point, the records are sorted in numeric order of key values", for all formats of SORT and for MERGE
    /// (HRLHLHPDFC04, HRLHLHPDFA01). So it is not the point UAR001 of a comparison. Not for the others.
    fn floating_key(&self, kind: &Kind, name: &Tree) -> Result<()> {
        // [MF] A key which is an external floating-point item: the page allows floating-point items (HRLHLHPDFC04,
        // HRLHLHPDFA01); slice 1b.
        if matches!(kind, Kind::ExternalFloat(_)) {
            return error(name, format!("not yet: SORT key {}, an external floating-point item: the page allows it (HRLHLHPDFC04, HRLHLHPDFA01)", upper(name)));
        }
        if !matches!(kind, Kind::Floating(_)) || self.rules.precision == Precision::Forty {
            return Ok(());
        }
        error(name, format!("not supported: the key {}, which is in floating point", upper(name)))
    }

    fn sort_keys(&self, file: FileId, node: &Rc<Tree>, keys: &mut Vec<SortKey>) -> Result<()> {
        for n in node.children_named("qualifiedDataName") {
            let key = self.place(&n, Length::Sent)?;
            self.floating_key(&key.kind, &n)?;
            check_key(&key.kind, &n)?;
            let Some(f) = &self.files[file] else { continue };
            let Some(place) = self.within(&key, &f.record).filter(|p| p.end <= f.smallest) else {
                return error(&n, format!("{} is not in all records of {}", key.name, f.name));
            };
            keys.push(SortKey { name: key.name, place, kind: key.kind, descends: node.has_child("desc"), collation: None });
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
        let verb = if s.is_node_named("mergeStatement") { "MERGE" } else { "SORT" };
        self.back_at(s);
        self.because(&format!("{verb} {}", if phrase.is_node_named("input") { "INPUT" } else { "OUTPUT" }), s);
        let then = self.block();
        self.end(End::Perform { first: self.starts[first], last, then, again: false }, s, then);
        self.back_at(s);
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
                Some((self.into_place(&node)?, node))
            }
            None => None,
        };
        self.add(Operation::Return { file }, s);
        self.can_stop(file, s);
        self.got_record(file, into, s)?;
        self.either(s, "atEnd", "notAtEnd", context)
    }
}

/// Those which the manual does not permit. A key of class DBCS of Micro Focus is compared as in a relation
/// condition (HRLHLHPDFC04), by its bytes, whatever the collating sequence (HRLHLHDBCS0ZU902).
fn check_key(kind: &Kind, node: &Rc<Tree>) -> Result<()> {
    match kind {
        Kind::Number(Number { repr: Repr::National(_), .. }) => error(node, "a key cannot be a number with USAGE NATIONAL"),
        Kind::Dbcs(None, ..) => error(node, "a key cannot have DBCS characters"),
        _ => Ok(()),
    }
}

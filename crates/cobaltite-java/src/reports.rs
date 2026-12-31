//! Reports. The places which only the statements for them use, and which no item has
//! ([`cobaltite_ir::ReportStorage`]), are fields: numbers such as LINE-COUNTER, and what is
//! known of the controls. Each line which is printed is a `Cobol.Area`, and its items have
//! methods, as the items of an area have.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{BlockId, End, Operation, Place};
use cobaltite_runtime::Kind;

use crate::areas::setter;
use crate::stored::Format;
use crate::statements::Method;
use crate::syntax::Result;
use crate::Translator;

/// An item of a line of a report.
#[derive(Clone)]
pub(crate) struct ReportItem {
    /// Of its method.
    name: String,
    /// Of the `Cobol.Area` of its line.
    line: String,
    /// Where it starts there, from 1.
    at: usize,
    place: Place,
}

/// The key of a place of a report: lines and their first items start at the same address.
pub(crate) fn key(p: &Place) -> (usize, String) {
    (p.address, p.name.clone())
}

impl Translator<'_> {
    /// Names the fields and methods for the places of reports.
    pub(crate) fn name_report_storage(&mut self) {
        let storage = &self.ir.report_storage;
        for p in &storage.places {
            let plain: String = p.name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
            let name = self.fields.top.add_item(plain.trim_matches('-'));
            self.fields.report_places.insert(key(p), name);
        }
        for (line, items) in &storage.lines {
            let name = self.fields.top.add("reportLine");
            for p in items {
                let method = self.fields.methods.add_method("REPORT-ITEM", false);
                self.fields.report_places.insert(key(p), format!("{method}()"));
                let item = ReportItem { name: method, line: name.clone(), at: p.address - line.address + 1, place: p.clone() };
                self.fields.report_items.push(item);
            }
            self.fields.report_places.insert(key(line), name.clone());
            self.fields.report_lines.push((name, line.size));
        }
    }

    /// The field for a place of a report, or the method for an item of a line.
    pub(crate) fn report_place(&self, p: &Place) -> Option<String> {
        self.fields.report_places.get(&key(p)).cloned()
    }

    /// Whether the field of a place of a report is a number.
    pub(crate) fn is_number_of_report(&self, p: &Place) -> bool {
        self.ir.report_storage.places.iter().any(|s| key(s) == key(p) && matches!(&*s.kind, Kind::Number(_)))
    }

    /// The fields for the places of reports, and the methods of the items of their lines.
    pub(crate) fn report_declarations(&self, out: &mut Vec<String>) -> Result<()> {
        let storage = &self.ir.report_storage;
        if storage.places.is_empty() && storage.lines.is_empty() {
            return Ok(());
        }
        out.push("    /** What the statements for reports know of them. */".into());
        for p in &storage.places {
            let name = &self.fields.report_places[&key(p)];
            match Format::of(p).and_then(|f| f.java(p.size)) {
                Some("BigDecimal") => out.push(format!("    private BigDecimal {name} = BigDecimal.ZERO;")),
                Some(java) => out.push(format!("    private {java} {name};")),
                None if matches!(&*p.kind, Kind::Text) => out.push(format!("    private String {name} = \" \".repeat({});", p.size)),
                None => return self.no(format!("{} of a report", p.name)),
            }
        }
        for (name, size) in &self.fields.report_lines {
            out.push(format!("    private final Cobol.Area {name} = new Cobol.Area({size});"));
        }
        for i in &self.fields.report_items {
            let (p, line, at) = (&i.place, &i.line, i.at);
            let get = format!("{line}.get({at}, {})", p.size);
            let (java, value, code) = match Format::of(p) {
                Some(f) => match (f.java(p.size), f.decoded(p.size, &get, &p.name), f.encoded(p.size, "value")) {
                    (Some(java), Some(value), Some(code)) => (java, value, code),
                    _ => return self.no("an item of this kind in a report"),
                },
                None => ("String", get, "value".to_string()),
            };
            let (name, set) = (&i.name, setter(&i.name));
            out.push(format!("\n    private {java} {name}() {{\n        return {value};\n    }}"));
            out.push(format!("\n    private void {set}({java} value) {{\n        {line}.put({at}, {}, {code});\n    }}", p.size));
        }
        Ok(())
    }
}

impl<'a> Translator<'a> {
    /// Whether this procedure of the IR is a routine of a report, which is no procedure of the program.
    fn is_routine(&self, procedure: usize) -> bool {
        procedure >= self.program.procedures.len()
    }

    /// Names a method for each routine of a report: what prints a group, goes to the next page,
    /// and what INITIATE, GENERATE and TERMINATE do.
    pub(crate) fn name_report_routines(&mut self) {
        for b in &self.ir.blocks {
            if let End::Perform { first, last, .. } = b.end {
                if self.is_routine(last) && !self.fields.report_routines.contains_key(&last) {
                    let plain: String = self.ir.procedures[last].chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
                    let name = self.fields.methods.add(&crate::names::camel(plain.trim_matches('-')));
                    self.fields.report_routines.insert(last, (first, name));
                }
            }
        }
    }

    /// The code which performs a routine of a report, or a section with USE BEFORE REPORTING.
    fn performed(&mut self, first: BlockId, last: usize) -> Result<Option<String>> {
        if self.is_routine(last) {
            return match self.fields.report_routines.get(&last) {
                Some((f, name)) if *f == first => Ok(Some(format!("{name}();"))),
                _ => self.no("a routine of a report which is performed from elsewhere"),
            };
        }
        Ok(self.call_procedure(last))
    }

    /// The methods of the routines of reports.
    pub(crate) fn report_routines(&mut self) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for (last, (first, name)) in self.fields.report_routines.clone() {
            self.method = Method::new(0, self.fields.top.clone());
            self.routine_body(first, last)?;
            out.push(String::new());
            out.push(format!("    /** {} */", self.ir.procedures[last]));
            out.push(format!("    private void {name}() {{"));
            out.extend(self.method.lines.take_marked());
            out.push("    }".into());
        }
        Ok(out)
    }

    /// Where control goes from a block of a routine. It ends at the end of `last`.
    fn next_blocks(&self, b: BlockId, last: usize) -> Vec<BlockId> {
        match &self.ir.blocks[b].end {
            End::Jump(to) => vec![*to],
            End::Branch { yes, no, .. } => vec![*yes, *no],
            End::Perform { then, .. } => vec![*then],
            End::Return { procedure, .. } if *procedure == last => Vec::new(),
            _ => Vec::new(),
        }
    }

    /// The blocks of a routine, as a `switch` in a loop where control goes back.
    fn routine_body(&mut self, first: BlockId, last: usize) -> Result<()> {
        let (mut all, mut seen) = (vec![first], HashSet::from([first]));
        let mut i = 0;
        while i < all.len() {
            for next in self.next_blocks(all[i], last) {
                if seen.insert(next) {
                    all.push(next);
                }
            }
            i += 1;
        }
        let mut comes_from: HashMap<BlockId, usize> = HashMap::new();
        for &b in &all {
            for next in self.next_blocks(b, last) {
                *comes_from.entry(next).or_default() += 1;
            }
        }
        // Those which only one other comes to are in that one.
        let own: HashSet<BlockId> = all.iter().copied().filter(|b| *b == first || comes_from.get(b).copied().unwrap_or(0) > 1).collect();
        if own.len() == 1 && !comes_from.contains_key(&first) {
            return self.routine_block(first, last, &own);
        }
        self.method.line(format!("int block = {first};"));
        self.method.open("while (true)");
        self.method.open("switch (block)");
        for &b in all.iter().filter(|b| own.contains(b)) {
            self.method.open(&format!("case {b}:"));
            self.routine_block(b, last, &own)?;
            self.method.close("");
        }
        self.method.line("default:");
        self.method.line("    throw new IllegalStateException(\"there is no such block\");");
        self.method.close("");
        self.method.close("");
        Ok(())
    }

    /// A block, and those after it which only it comes to.
    fn routine_block(&mut self, b: BlockId, last: usize, own: &HashSet<BlockId>) -> Result<()> {
        let ir = self.ir;
        let block = &ir.blocks[b];
        let node = self.program.node.clone();
        for (o, position) in &block.operations {
            self.position = position.clone();
            match o {
                Operation::Fail(text) => {
                    let text = crate::texts::quoted(text.as_bytes());
                    self.method.line(format!("throw new IllegalStateException({text});"));
                    return Ok(());
                }
                Operation::Print { file, lines, text } => {
                    let lines = self.integer(lines)?.code;
                    let text = match text {
                        Some(t) => format!("{}.text()", self.path(t)?),
                        None => "null".into(),
                    };
                    self.method.line(format!("{}.print({lines}, {text});", self.fields.files[*file]));
                }
                Operation::PrintPage { file, starts } => {
                    self.method.line(format!("{}.printPage({starts});", self.fields.files[*file]));
                }
                _ => {
                    self.defined_before_part(o)?;
                    self.operation(o, &node)?;
                }
            }
        }
        self.position = block.end_position.clone();
        let go = |t: &mut Self, to: BlockId| -> Result<()> {
            if own.contains(&to) {
                t.method.line(format!("block = {to};"));
                t.method.line("continue;");
                Ok(())
            } else {
                t.routine_block(to, last, own)
            }
        };
        match &block.end {
            End::Jump(to) => go(self, *to),
            End::Branch { condition, yes, no } => {
                let test = self.test(condition, false)?.code;
                self.method.open(&format!("if ({test})"));
                go(self, *yes)?;
                self.method.close("");
                go(self, *no)
            }
            End::Perform { first, last: performed, then, .. } => {
                if let Some(call) = self.performed(*first, *performed)? {
                    self.method.line(call);
                }
                go(self, *then)
            }
            End::Return { procedure, .. } if *procedure == last => {
                self.method.line("return;");
                Ok(())
            }
            _ => self.no("this in a routine of a report"),
        }
    }

    /// INITIATE, GENERATE and TERMINATE: they perform routines, and GENERATE adds to the
    /// counters of SUM.
    pub(crate) fn report_statement(&mut self, s: &Rc<Tree>) -> Result<()> {
        let start = crate::syntax::position(s);
        let at = crate::key(&start);
        let is_here = |p: &crate::Position| crate::key(p) == at;
        // What GENERATE adds to the counters of SUM is at the entries with SUM of the REPORT SECTION, whichever copybooks have the
        // entries and the statement; the statement behind it is at none of them.
        let entries = crate::syntax::all_named(&self.program.node, &["reportGroupDescriptionEntry"]);
        let sums: HashSet<_> = entries.iter().filter(|e| e.has_child("sumClause")).map(|e| crate::key(&crate::syntax::position(e))).collect();
        let is_addition = |p: &crate::Position| sums.contains(&crate::key(p));
        let Some(mut b) = self.ir.blocks.iter().position(|b| b.operations.iter().any(|o| is_here(&o.1)) || is_here(&b.end_position)) else {
            return self.no("internal error: a statement for a report without its operations");
        };
        let mut is_first = true;
        loop {
            let ir = self.ir;
            let block = &ir.blocks[b];
            // The first block has the statements before it, and the others those after it.
            let own = block.operations.iter().skip_while(|o| is_first && !is_here(&o.1)).take_while(|o| is_here(&o.1) || (!is_first && is_addition(&o.1)));
            for (o, position) in own {
                self.position = position.clone();
                if !is_here(position) {
                    self.defined_before_part(o)?;
                }
                self.operation(o, s)?;
            }
            is_first = false;
            if !is_here(&block.end_position) {
                return Ok(());
            }
            match &block.end {
                End::Perform { first, last, then, .. } => {
                    if let Some(call) = self.performed(*first, *last)? {
                        self.method.line(call);
                    }
                    b = *then;
                }
                End::Jump(to) => b = *to,
                _ => return self.no("this statement for a report"),
            }
        }
    }
}

impl Translator<'_> {
    /// The sections with USE BEFORE REPORTING, which the routines of reports perform.
    pub(crate) fn reporting_sections(&self) -> Vec<usize> {
        let is_reporting = |p: &crate::nest::Procedure| {
            p.node.is_node_named("declarativeSection") && !crate::syntax::all_named(&p.node, &["beforeReportingDeclarative"]).is_empty()
        };
        (0..self.program.procedures.len()).filter(|&i| is_reporting(&self.program.procedures[i])).collect()
    }
}

impl Translator<'_> {
    /// Whether it is the `Cobol.Area` of a line of a report.
    pub(crate) fn is_report_line(&self, p: &Place) -> bool {
        p.item.is_none() && self.fields.report_lines.iter().any(|(name, _)| self.fields.report_places.get(&key(p)) == Some(name))
    }
}

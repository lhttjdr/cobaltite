//! WITH DEBUGGING MODE: the sections of USE FOR DEBUGGING, and DEBUG-ITEM, which
//! tells these what they are performed for. Debugging lines are text or not before
//! this (design/debugging-lines.md).
//!
//! Such a section is performed before a procedure, and after ALTER. Except with IBM
//! also after statements with an item or a file. What it is told about a procedure is
//! only known from where control came to it, so two items for the program's own use
//! have the line of the last statement, and what control last did.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::Tag;
use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Figurative, Kind, Number, Signs, Repr, SignPlace};
use cobaltite_semantics::{Definition, ItemId};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::syntax::{below, error, nodes, parts, position, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// The fewest characters of DEBUG-CONTENTS. IBM does not tell how many it has.
const SHORTEST_CONTENTS: usize = 30;

/// The sections of USE FOR DEBUGGING, and what they are for.
pub(crate) struct Debugging {
    /// DEBUG-ITEM, and the parts of it.
    item: Place,
    line: Place,
    name: Place,
    subscripts: [Place; 3],
    contents: Place,
    /// The line of the last statement, and what control did to get to the next
    /// procedure.
    last_line: Place,
    cause: Place,
    /// These while a section is performed, which can perform other declaratives.
    kept: [Place; 2],
    /// Those for ALL PROCEDURES and for single ones.
    all: Option<ProcedureId>,
    procedures: HashMap<ProcedureId, ProcedureId>,
    /// With whether it is for ALL REFERENCES.
    items: HashMap<ItemId, (bool, ProcedureId)>,
    files: HashMap<FileId, ProcedureId>,
    /// By their place in the communication descriptions of the program.
    communications: HashMap<usize, ProcedureId>,
}

/// An item of USE FOR DEBUGGING which a statement names.
#[derive(Clone)]
pub(crate) struct Mention {
    node: Rc<Tree>,
    item: ItemId,
    /// ALL REFERENCES. Otherwise only if the statement changes it.
    always: bool,
    section: ProcedureId,
    is_subscript: bool,
    has_modifier: bool,
    /// Where else the statement names it.
    again: Vec<(Rc<Tree>, bool)>,
}

impl Mention {
    /// A subscript counts only for ALL REFERENCES, as it is not changed.
    pub fn counts(&self) -> bool {
        self.always || !self.is_subscript
    }
}

/// What has been found on debugging lines.
#[derive(Default)]
struct Lines {
    /// They were taken for comments.
    are_comments: bool,
    are_text: bool,
}

/// Those of a program, without empty ones.
fn debugging_lines(unit: &Rc<Tree>) -> Lines {
    let mut found = Lines::default();
    let mut is_one = false;
    for t in unit.tokens_after_preprocessing() {
        if t.has_tag(Tag::INDICATOR_AREA) {
            is_one = t.text().ends_with(['D', 'd']);
        } else if t.has_tag(Tag::END_OF_LINE) {
            is_one = false;
        } else if is_one && !t.text().trim().is_empty() && !t.has_any_tag(&[Tag::IDENTIFICATION_AREA, Tag::SEQUENCE_NUMBER_AREA]) {
            // A comment after some text is no line of its own.
            match t.has_tag(Tag::COMMENT) {
                true => found.are_comments |= !found.are_text,
                false => found.are_text = true,
            }
        }
    }
    found
}

/// Where items are looked for.
#[derive(Clone, Copy, PartialEq)]
enum Within {
    Statement,
    Search,
    /// Also for items whose condition names are there, as cobc does only here.
    Until,
}

/// The items which a statement names, and where what it does starts.
pub(crate) struct Mentions {
    all: Vec<Mention>,
    blocks: usize,
    start: (BlockId, usize),
}

impl Lowerer<'_> {
    /// The clause of this program, or of one around it.
    fn debugging_mode(&self) -> Option<Rc<Tree>> {
        self.outwards().find_map(|l| below(&l.program.node, "withDebuggingMode"))
    }

    /// For RM/COBOL, whose rule is not done yet (design/debugging-lines.md): refused where the clause is and a line before it was read
    /// as a comment. The other dialects refuse by [`crate::syntax::misread_line`].
    pub fn check_debugging_lines(&self) -> Result<()> {
        match self.debugging_mode() {
            Some(clause) if self.program.debugging_as_run && debugging_lines(&self.program.node).are_comments => {
                error(&clause, "not supported: debugging lines in a program WITH DEBUGGING MODE")
            }
            _ => Ok(()),
        }
    }

    /// Finds the sections, and makes DEBUG-ITEM. Gives what that has at first.
    /// Without WITH DEBUGGING MODE these sections are comments.
    pub fn describe_debugging(&mut self) -> Result<Option<(usize, Vec<u8>)>> {
        let mut sections = Vec::new();
        for &section in &self.program.flow.declaratives {
            let first = nodes(&self.program.procedures[section].node).into_iter().find(|n| n.is_node_named("sentence"));
            let using = first.and_then(|s| s.descendant(&["statement", "useStatement"]));
            if let Some(clause) = using.and_then(|u| u.child_named("debugDeclarative")) {
                sections.push((section, clause));
            }
        }
        let Some((_, first)) = sections.first().cloned() else { return Ok(None) };
        self.needs_all(&["run.debug-item", "run.debug-subjects"], "USE FOR DEBUGGING", &first)?;
        self.debug_sections = sections.iter().map(|s| s.0).collect();
        if !self.debugs {
            return Ok(None);
        }
        if self.debugging_mode().is_none() {
            let root = std::iter::successors(Some(self.program.node.clone()), |n| n.parent()).last().expect("at least itself");
            let is_before = |n: Rc<Tree>| position(&n).line < position(&self.program.node).line;
            // cobc makes C of them which does not compile.
            if !self.rules.debugs_by_cause && below(&root, "withDebuggingMode").is_some_and(is_before) {
                return error(&first, "USE FOR DEBUGGING in a program which follows one WITH DEBUGGING MODE, but does not have that itself");
            }
            return Ok(None);
        }
        if self.outer.is_some() {
            return error(&first, "USE FOR DEBUGGING is only possible in the outermost program");
        }
        let (mut all, mut procedures, mut items) = (None, HashMap::new(), HashMap::new());
        let (mut files, mut communications) = (HashMap::new(), HashMap::new());
        let mut size = SHORTEST_CONTENTS;
        for (section, clause) in sections {
            let mut always = false;
            for p in parts(&clause) {
                let node = match p {
                    Part::Word(w) => {
                        match w.as_str() {
                            "ALL" => always = true,
                            "PROCEDURES" if all.replace(section).is_some() => {
                                return error(&clause, "there is already a USE FOR DEBUGGING for ALL PROCEDURES");
                            }
                            "FOR" | "DEBUGGING" | "ON" | "REFERENCES" | "OF" => {}
                            "PROCEDURES" => always = false,
                            _ => return unsupported(&clause),
                        }
                        continue;
                    }
                    Part::Node(n) => n,
                };
                let always = std::mem::take(&mut always);
                let only_procedures = || match self.rules.debugs_all {
                    true => Ok(()),
                    false => error(&node, "for IBM, USE FOR DEBUGGING is only possible for procedures"),
                };
                let is_new = match self.debugged(&node)? {
                    Definition::Procedure(p) if !always => {
                        let its_section = self.program.procedures[p].section.unwrap_or(p);
                        if self.debug_sections.contains(&its_section) {
                            return error(&node, format!("{} is in a section for debugging itself", upper(&node)));
                        }
                        procedures.insert(p, section).is_none()
                    }
                    Definition::Item(i) => {
                        only_procedures()?;
                        if self.program.is_unbounded_group(i) {
                            return error(&node, format!("not supported: USE FOR DEBUGGING ON {}, which has OCCURS UNBOUNDED, as DEBUG-CONTENTS has the size of its maximum length", upper(&node)));
                        }
                        size = size.max(self.layout(i, &node)?.size as usize);
                        items.insert(i, (always, section)).is_none()
                    }
                    Definition::File(f) if !always && !self.program.files[f].is_sort_file => {
                        only_procedures()?;
                        let records = self.program.files[f].records.iter();
                        let longest = records.filter_map(|&r| self.program.items[r].layout).map(|l| l.total() as usize).max();
                        size = size.max(longest.unwrap_or(0)).max(self.longest_by_clause(f));
                        files.insert(f, section).is_none()
                    }
                    Definition::Other(i) if !always => {
                        only_procedures()?;
                        let Some(cd) = self.described_communication(i, &node)? else { return unsupported(&clause) };
                        size = size.max(self.communications[cd].area.size);
                        communications.insert(cd, section).is_none()
                    }
                    _ => return unsupported(&clause),
                };
                if !is_new {
                    return error(&node, format!("there are several USE FOR DEBUGGING for {}", upper(&node)));
                }
            }
        }
        if all.is_some() && !procedures.is_empty() {
            return error(&first, "USE FOR DEBUGGING is for ALL PROCEDURES, and for single ones as well");
        }
        // There is a space before each but the first.
        let item = self.temporary("DEBUG-ITEM", 56 + size, crate::lower::Lifetime::Program);
        let part = |name: &str, at: usize, size: usize| Place { name: name.into(), address: item.address + at, size, ..item.clone() };
        let number = Number { repr: Repr::Zoned(SignPlace::Leading), digits: 4, scale: 0, signed: true, signs: Signs::Ascii };
        let subscript = |name: &str, at: usize| Place { kind: Rc::new(Kind::Number(number)), ..part(name, at, 5) };
        let first = (item.address, vec![b' '; item.size]);
        let described = Debugging {
            line: part("DEBUG-LINE", 0, 6),
            name: part("DEBUG-NAME", 7, 30),
            subscripts: [subscript("DEBUG-SUB-1", 38), subscript("DEBUG-SUB-2", 44), subscript("DEBUG-SUB-3", 50)],
            contents: part("DEBUG-CONTENTS", 56, size),
            item,
            last_line: self.temporary("(last line)", 6, crate::lower::Lifetime::Program),
            cause: self.temporary("(cause)", SHORTEST_CONTENTS, crate::lower::Lifetime::Program),
            kept: [self.temporary("(kept line)", 6, crate::lower::Lifetime::Program), self.temporary("(kept cause)", SHORTEST_CONTENTS, crate::lower::Lifetime::Program)],
            all,
            procedures,
            items,
            files,
            communications,
        };
        self.debugging = Some(Rc::new(described));
        Ok(Some(first))
    }

    /// What a name in USE FOR DEBUGGING stands for.
    fn debugged(&self, node: &Rc<Tree>) -> Result<Definition> {
        if let Some(Ok(Some(target))) = self.outcome(node).map(|_| self.resolved(node)) {
            return Ok(target.definition);
        }
        let name = match node.child_named("name") {
            Some(name) if node.is_node_named("procedureName") => name,
            _ => {
                let name = self.name(node)?;
                if !name.subscripts.is_empty() || name.modifier.is_some() {
                    return unsupported(node);
                }
                name.node
            }
        };
        match self.definition(&name)? {
            Some(d) => Ok(d),
            None => unsupported(node),
        }
    }

    /// DEBUG-ITEM or a part of it, if there is one here.
    pub fn debug_item(&self, name: &str) -> Option<Place> {
        let d = self.debugging.as_ref().filter(|_| self.is_debugging || !self.rules.debugs_by_cause)?;
        let mut all = [&d.item, &d.line, &d.name, &d.contents].into_iter().chain(&d.subscripts);
        all.find(|p| p.name == name).cloned()
    }

    /// Whether a procedure is in a section for debugging, or is one.
    pub fn is_for_debugging(&self, procedure: ProcedureId) -> bool {
        self.debug_sections.contains(&self.program.procedures[procedure].section.unwrap_or(procedure))
    }

    /// What is to be told to the sections, if this is not in one of them.
    fn told(&self) -> Option<Rc<Debugging>> {
        self.debugging.clone().filter(|_| !self.is_debugging)
    }

    // -- how control gets to procedures ---------------------------------------

    fn remember(&mut self, place: Place, text: String, s: &Tree) {
        self.add(Operation::Move { from: Operand::Text(text.into_bytes()), to: vec![place] }, s);
    }

    /// From here on this is the last statement.
    pub fn at_line(&mut self, s: &Tree) {
        if let Some(d) = self.told() {
            let line = position(s).line;
            // cobc has spaces before it. IBM does not tell; its listings have zeros.
            let text = if self.rules.debugs_by_cause { format!("{line:06}") } else { format!("{line:6}") };
            self.remember(d.last_line.clone(), text, s);
        }
    }

    /// What is in DEBUG-CONTENTS for the procedure which comes next.
    pub fn because(&mut self, cause: &str, s: &Tree) {
        if let Some(d) = self.told() {
            self.remember(d.cause.clone(), if cause.is_empty() { " ".into() } else { cause.into() }, s);
        }
    }

    /// After something was performed, for IBM the statement which did that is the last
    /// one. For GnuCOBOL that is in what was performed.
    pub fn back_at(&mut self, s: &Tree) {
        if self.rules.debugs_by_cause {
            self.at_line(s);
        }
    }

    /// Where the procedures which are not DECLARATIVES start.
    pub fn starts_program(&mut self, division: &Rc<Tree>) {
        let Some(d) = self.told() else { return };
        self.because("START PROGRAM", division);
        let first = nodes(division).into_iter().find(|n| matches!(n.name(), Some("section" | "paragraph")));
        match first.filter(|_| self.rules.debugs_by_cause) {
            Some(first) => self.at_line(&first),
            None => self.remember(d.last_line.clone(), " ".into(), division),
        }
    }

    /// Control goes on to the next procedure. `header`: that of its section, if
    /// nothing is between them. For IBM this is also a way from one to the other.
    /// For GnuCOBOL both are told the same.
    pub fn falls_through(&mut self, header: Option<&Rc<Tree>>, s: &Tree) {
        match header {
            Some(_) if !self.rules.debugs_by_cause => return,
            Some(header) => self.at_line(header),
            None => {}
        }
        self.because("FALL THROUGH", s);
    }

    /// At the start of a procedure, however control gets there.
    pub fn debug_procedure(&mut self, procedure: ProcedureId, s: &Tree) {
        let Some(d) = self.told() else { return };
        if let Some(section) = d.all.or(d.procedures.get(&procedure).copied()) {
            let name = self.name_of_procedure(procedure);
            self.debug(section, &name, Vec::new(), Operand::Item(d.cause.clone()), s);
        }
    }

    /// After ALTER.
    pub fn debug_alter(&mut self, paragraph: ProcedureId, to: ProcedureId, s: &Tree) {
        let Some(d) = self.told() else { return };
        // ALL PROCEDURES is not for ALTER in other declaratives by the manual of IBM.
        let all = d.all.filter(|_| !self.rules.debugs_by_cause || self.declarative_of(Some(paragraph)).is_none());
        if let Some(section) = all.or(d.procedures.get(&paragraph).copied()) {
            let (name, to) = (self.name_of_procedure(paragraph), self.name_of_procedure(to));
            self.debug(section, &name, Vec::new(), Operand::Text(to.into_bytes()), s);
        }
    }

    /// For IBM with the section, if others have a paragraph with the same name.
    fn name_of_procedure(&self, procedure: ProcedureId) -> String {
        let all = &self.program.procedures;
        let p = &all[procedure];
        let is_same = |x: &&cobaltite_semantics::Procedure| x.name.eq_ignore_ascii_case(&p.name);
        match p.section.filter(|_| self.rules.debugs_by_cause && all.iter().filter(is_same).count() > 1) {
            Some(section) => format!("{} OF {}", p.name, all[section].name),
            None => self.spelled(&p.name_node),
        }
    }

    /// GnuCOBOL tells names as they are in the source.
    fn spelled(&self, name: &Tree) -> String {
        if self.rules.debugs_by_cause { upper(name) } else { text_of(name) }
    }

    /// The item or file around an item which a qualifier stands for.
    fn name_of_qualifier(&self, item: ItemId, node: &Rc<Tree>) -> String {
        let items = &self.program.items;
        let mut around = std::iter::successors(items[item].parent, |&i| items[i].parent);
        let name = around.find(|&i| items[i].name.as_ref().is_some_and(|n| *n == upper(node))).and_then(|i| items[i].name_node.clone());
        let file = || self.program.files.iter().find(|f| f.name.eq_ignore_ascii_case(&text_of(node))).map(|f| f.name_node.clone());
        self.spelled(&name.or_else(file).unwrap_or_else(|| node.clone()))
    }

    // -- statements with items and files ---------------------------------------

    /// What a statement names, without the statements in it.
    pub fn mentions(&self, s: &Rc<Tree>) -> Result<Vec<Mention>> {
        self.mentions_in(s, if s.is_node_named("searchStatement") { Within::Search } else { Within::Statement })
    }

    fn mentions_in(&self, s: &Rc<Tree>, within: Within) -> Result<Vec<Mention>> {
        let mut out: Vec<Mention> = Vec::new();
        if self.told().is_some_and(|d| !d.items.is_empty()) {
            if s.is_node_named("execSQLStatement") {
                return error(s, "not supported: EXEC SQL in a program with USE FOR DEBUGGING for items");
            }
            self.collect(s, false, false, within, &mut out)?;
        }
        Ok(out)
    }

    fn collect(&self, node: &Rc<Tree>, is_subscript: bool, has_modifier: bool, within: Within, out: &mut Vec<Mention>) -> Result<()> {
        let name = match node.name().unwrap_or_default() {
            "nestedStatements" => return Ok(()),
            "qualifiedDataName" => {
                // These come first, as with cobc.
                for n in node.children_named("subscript").iter() {
                    self.collect(n, true, false, within, out)?;
                }
                match node.child_named("dataName") {
                    Some(name) => name,
                    None => return Ok(()),
                }
            }
            _ => node.clone(),
        };
        let found = match self.outcome(&name) {
            Some(_) => self.resolved(&name)?,
            None => {
                let modifier = node.child_named("referenceModifier");
                for n in modifier.iter() {
                    self.collect(n, true, false, within, out)?;
                }
                for n in nodes(node).iter().filter(|n| !n.is_node_named("referenceModifier")) {
                    self.collect(n, is_subscript, has_modifier || modifier.is_some(), within, out)?;
                }
                return Ok(());
            }
        };
        let item = match found.filter(|t| t.program == self.id).map(|t| t.definition) {
            Some(Definition::Item(i)) => i,
            Some(Definition::Condition(c)) if within == Within::Until => self.program.conditions[c].item,
            _ => return Ok(()),
        };
        let d = self.debugging.as_ref().expect("there is one if something is looked for");
        let Some(&(always, section)) = d.items.get(&item) else { return Ok(()) };
        // SEARCH only names its table. What counts is the occurrence in WHEN.
        if within == Within::Search && node.children_named("subscript").is_empty() && !self.tables(item)?.is_empty() {
            return Ok(());
        }
        match out.iter_mut().find(|m| m.item == item) {
            Some(m) => m.again.push((node.clone(), has_modifier)),
            None => out.push(Mention { node: node.clone(), item, always, section, is_subscript, has_modifier, again: Vec::new() }),
        }
        Ok(())
    }

    /// At the start of a statement.
    pub fn mentioned(&mut self, s: &Rc<Tree>) -> Result<Option<Mentions>> {
        let mut all = self.mentions(s)?;
        match s.name().unwrap_or_default() {
            // It looks at them itself.
            "performStatement" => return Ok(None),
            // See `debug_record`.
            "writeStatement" | "rewriteStatement" => {
                let record = s.child_named("recordName");
                let is_in = |n: &Rc<Tree>| std::iter::successors(Some(n.clone()), |n| n.parent()).any(|n| record.as_ref().is_some_and(|r| Rc::ptr_eq(&n, r)));
                all.retain(|m| !is_in(&m.node));
            }
            _ => {}
        }
        let start = (self.current, self.blocks[self.current].operations.len());
        Ok((!all.is_empty()).then_some(Mentions { all, blocks: self.blocks.len(), start }))
    }

    /// After a statement, but before what is in its phrases: for all items which it
    /// names or changes.
    pub fn debug_mentioned(&mut self, mentions: Mentions, s: &Rc<Tree>) -> Result<()> {
        let kind = s.name().unwrap_or_default();
        let is_corresponding = s.has_child("corresponding");
        for m in mentions.all.iter().filter(|m| m.counts()) {
            let changed = if m.always { Vec::new() } else { self.changed_in(&mentions, m.item, s) };
            if !m.always && changed.is_empty() {
                continue;
            }
            // For the others cobc leaves some out, or tells what was there before.
            let is_known = match kind {
                "addStatement" | "subtractStatement" => !is_corresponding,
                "moveStatement" | "multiplyStatement" | "divideStatement" | "computeStatement" | "setStatement" | "initializeStatement" | "allocateStatement" | "freeStatement" => true,
                "ifStatement" | "evaluateStatement" | "goToStatement" | "displayStatement" | "exhibitStatement" | "searchStatement" | "callStatement"
                | "stringStatement" | "unstringStatement" | "inspectStatement" | "acceptStatement" => m.always,
                _ => false,
            };
            if !is_known {
                return not_here(m);
            }
            match m.always || m.again.is_empty() {
                true => self.debug_one(m, s)?,
                false => self.debug_one(&self.first_of(m, &changed)?, s)?,
            }
        }
        Ok(())
    }

    /// Of an item which is named several times, the first occurrence which is changed.
    /// cobc tells nothing of others.
    fn first_of(&self, m: &Mention, changed: &[Place]) -> Result<Mention> {
        let is_same = |a: &Place, b: &Place| {
            (a.area, a.address, a.size) == (b.area, b.address, b.size) && format!("{:?}", a.subscripts) == format!("{:?}", b.subscripts)
        };
        for c in changed {
            for (node, has_modifier) in std::iter::once(&(m.node.clone(), m.has_modifier)).chain(&m.again) {
                if is_same(c, &self.place_found(node)?) {
                    return Ok(Mention { node: node.clone(), has_modifier: *has_modifier, ..m.clone() });
                }
            }
        }
        not_here(m)
    }

    /// Where an item is which the statement names, as its operations have it. "If the reference to a data item that causes the debugging section to
    /// be executed is subscripted or indexed, the occurrence number of each level is entered in DEBUG-SUB-1" (HRLHLHDEBU0A; ANSI X3.23-1985, XV-8,
    /// rule 14): INITIALIZE has found it before it changed the subscript.
    fn place_found(&self, node: &Rc<Tree>) -> Result<Place> {
        let mut place = self.place(node, Length::Sent)?;
        if let Some(held) = &self.now_held {
            held.give(&mut place);
        }
        Ok(place)
    }

    /// The places in an item which are changed by what was added for a statement.
    fn changed_in(&self, mentions: &Mentions, item: ItemId, s: &Rc<Tree>) -> Vec<Place> {
        let at = position(s);
        // These can change the items in a group one by one.
        let in_parts = s.is_node_named("initializeStatement") || s.has_child("corresponding");
        let is_it = |p: &&Place| {
            std::ptr::eq(self.owner(p), self) && p.item.is_some_and(|i| i == item || in_parts && self.is_below(i, item))
        };
        let mut out: Vec<Place> = Vec::new();
        let (current, from) = mentions.start;
        let own = self.blocks[current..=current].iter().map(|b| (b, from)).chain(self.blocks[mentions.blocks..].iter().map(|b| (b, 0)));
        for (b, from) in own {
            for (o, _) in b.operations[from..].iter().filter(|(_, p)| *p == at) {
                out.extend(changed_by(o).into_iter().filter(is_it).cloned());
            }
            match &b.end {
                End::Call { arguments, .. } | End::Activate { arguments, .. } | End::Chain { arguments, .. } if b.end_position == at => out.extend(arguments.iter().map(|a| &a.place).filter(is_it).cloned()),
                _ => {}
            }
        }
        out
    }

    /// The section for an item, which tells the occurrence and what it has now.
    fn debug_one(&mut self, m: &Mention, s: &Tree) -> Result<()> {
        if m.has_modifier {
            return error(&m.node, format!("not supported: a part of {}, as there is USE FOR DEBUGGING for it", upper(&m.node)));
        }
        if self.is_declarative {
            return not_here(m);
        }
        let name = self.name(&m.node)?;
        let condition = self.condition_name(&m.node);
        let place = match condition {
            Some(c) => self.conditional_variable_shown(&m.node, c, Length::Sent)?,
            None => self.place_found(&m.node)?,
        };
        let mut text = self.program.items[m.item].name_node.as_ref().map_or(String::new(), |n| self.spelled(n));
        // Those of a condition name are not for the item.
        let qualifiers = m.node.child_named("qualifier").filter(|_| condition.is_none());
        for q in qualifiers.iter().flat_map(|q| cobaltite_semantics::qualifier_names(q)) {
            text += &format!(" OF {}", self.name_of_qualifier(m.item, &q));
        }
        let mut subscripts = self.subscripts(&name.subscripts)?;
        if let Some(held) = &self.now_held {
            subscripts.iter_mut().for_each(|e| held.give_number(e));
        }
        if subscripts.len() > 3 {
            return error(&m.node, "not supported: USE FOR DEBUGGING for items with more than three subscripts");
        }
        let contents = Operand::Item(Place { kind: Rc::new(Kind::Text), ..place });
        self.debug(m.section, &text, subscripts, contents, s);
        Ok(())
    }

    /// In PERFORM: after an item was set or tested. Only for items themselves, as
    /// cobc leaves out their subscripts.
    pub fn debug_loop(&mut self, mentions: &[Mention], s: &Tree) -> Result<()> {
        mentions.iter().try_for_each(|m| if m.is_subscript && m.always { not_here(m) } else { self.debug_one(m, s) })
    }

    /// For what cobc does not tell the sections about, though it should.
    pub fn no_mentions(&self, node: &Rc<Tree>) -> Result<()> {
        self.mentions(node)?.iter().find(|m| m.always).map_or(Ok(()), not_here)
    }

    /// Those in the condition of an UNTIL.
    pub fn tested(&self, until: &Rc<Tree>) -> Result<Vec<Mention>> {
        let mut all = until.child_named("condition").map_or(Ok(Vec::new()), |c| self.mentions_in(&c, Within::Until))?;
        all.retain(Mention::counts);
        Ok(all)
    }

    /// Before the record is written, after the MOVE of a FROM phrase.
    pub fn debug_record(&mut self, s: &Rc<Tree>) -> Result<()> {
        let Some(record) = s.child_named("recordName") else { return Ok(()) };
        self.mentions(&record)?.iter().try_for_each(|m| self.debug_one(m, s))
    }

    /// After a statement with a file.
    pub fn debug_file(&mut self, file: FileId, s: &Tree) -> Result<()> {
        self.debug_for_file(file, false, s)
    }

    /// After READ, if there is a record.
    pub fn debug_read(&mut self, file: FileId, s: &Tree) -> Result<()> {
        self.debug_for_file(file, true, s)
    }

    fn debug_for_file(&mut self, file: FileId, reads: bool, s: &Tree) -> Result<()> {
        // Those after the files of the program itself are of programs around it.
        let own = self.program.files.get(file);
        let (Some(d), Some(own)) = (self.told(), own) else { return Ok(()) };
        let (Some(&section), Some(described)) = (d.files.get(&file), &self.files[file]) else { return Ok(()) };
        if self.is_declarative {
            return error(s, format!("not supported: {} here, as there is USE FOR DEBUGGING for it", own.name));
        }
        let (name, record) = (self.spelled(&own.name_node), described.record.clone());
        if !reads {
            self.debug(section, &name, Vec::new(), Operand::Figurative(Figurative::Space), s);
            return Ok(());
        }
        // "The entire record read" (X3.23-1985 XV-7): spaces follow it, not what the record area has behind it (cobc 3.2).
        let cut = described.length_read.as_ref().map(|length| Box::new(crate::Cut::of_length(length, record.size)));
        self.debug_if_succeeded(section, &name, Place { kind: Rc::new(Kind::Text), cut: cut.or(record.cut.clone()), ..record }, s);
        Ok(())
    }

    /// After a statement with a CD. cobc accepts such a section, but does nothing for
    /// a CD, so this is what the COBOL 85 standard says.
    pub fn debug_communication(&mut self, cd: usize, receives: bool, s: &Tree) {
        let Some(d) = self.told() else { return };
        let Some(&section) = d.communications.get(&cd) else { return };
        let Communication { name, area, .. } = self.communications[cd].clone();
        let contents = Place { kind: Rc::new(Kind::Text), ..area };
        match receives {
            // Not if it goes on with NO DATA.
            true => self.debug_if_succeeded(section, &name, contents, s),
            false => self.debug(section, &name, Vec::new(), Operand::Item(contents), s),
        }
    }

    fn debug_if_succeeded(&mut self, section: ProcedureId, name: &str, contents: Place, s: &Tree) {
        let (yes, next) = (self.block(), self.block());
        self.end(End::Branch { condition: Condition::Succeeded, yes, no: next }, s, yes);
        self.debug(section, name, Vec::new(), Operand::Item(contents), s);
        self.end(End::Jump(next), s, next);
    }

    /// Performs a section, if the switch for debugging is on and this is not done
    /// for such a section already.
    fn debug(&mut self, section: ProcedureId, name: &str, subscripts: Vec<Expression>, contents: Operand, s: &Tree) {
        let d = self.debugging.clone().expect("it has the section");
        let (start, back, after) = (self.block(), self.block(), self.block());
        self.end(End::Branch { condition: Condition::Debugging, yes: start, no: after }, s, start);
        let copy = |l: &mut Self, from: Operand, to: &Place| l.add(Operation::Move { from, to: vec![to.clone()] }, s);
        let pairs = [(&d.last_line, &d.kept[0]), (&d.cause, &d.kept[1])];
        copy(self, Operand::Figurative(Figurative::Space), &d.item);
        copy(self, Operand::Item(d.last_line.clone()), &d.line);
        copy(self, Operand::Text(name.as_bytes().to_vec()), &d.name);
        copy(self, contents, &d.contents);
        for (now, kept) in pairs {
            copy(self, Operand::Item(now.clone()), kept);
        }
        // By its manual IBM leaves them as spaces, but it has no subscripts here anyway.
        let subscripts = d.subscripts.iter().cloned().zip(subscripts).collect();
        self.end(End::Debug { first: self.starts[section], last: section, then: back, subscripts }, s, back);
        for (now, kept) in pairs {
            copy(self, Operand::Item(kept.clone()), now);
        }
        self.end(End::Jump(after), s, after);
    }
}

fn not_here<T>(m: &Mention) -> Result<T> {
    error(&m.node, format!("not supported: {} here, as there is USE FOR DEBUGGING for it", upper(&m.node)))
}

/// What an operation changes, of what a program names itself.
fn changed_by(operation: &Operation) -> Vec<&Place> {
    match operation {
        Operation::Move { to, .. } => to.iter().collect(),
        Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
        Operation::Divide { quotient, remainder, .. } => vec![&quotient.to, remainder],
        Operation::Accept { to, .. } | Operation::Fill { to, .. } | Operation::Receive { into: to, .. } => vec![to],
        Operation::Point { to, .. } | Operation::Allocate { to, .. } => to.iter().collect(),
        Operation::PointBy { pointer, .. } | Operation::Free { pointer } => vec![pointer],
        Operation::String { into, pointer, .. } => std::iter::once(into).chain(pointer).collect(),
        Operation::Unstring { into, pointer, tally, .. } => {
            let fields = into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count));
            fields.chain(pointer).chain(tally).collect()
        }
        Operation::Tally { phrases, .. } => phrases.iter().map(|p| &p.1).collect(),
        Operation::Replace { item, .. } | Operation::Convert { item, .. } => vec![item],
        Operation::SortTable { table, .. } => vec![table],
        // These are for files, which `debug_mentioned` does not let pass, or change nothing.
        _ => Vec::new(),
    }
}

//! [MF] What the size of an address shows in, where neither a directive nor the platform tells whether it is 4 or 8 bytes
//! (`Settings::address_untold` of cobaltite-rules): P64 is the default on 64-bit UNIX, NOP64 on Windows (HRCDRHCDIR92,
//! sfv1742952353399 of Visual COBOL 12.0).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::Settings;
use cobaltite_rules::UsageSize;

use crate::picture::Category;
use crate::storage::{SqlPseudo, Usage};
use crate::syntax::{first_below, text_of};
use crate::{ids, Certainty, Definition, ItemId, Model, Outcome, Program, ProgramId, Target};

impl Program {
    /// Whether an item is as long as an address, or a group with such an item in it: "the pointer size increases from 4 bytes to
    /// 8 bytes in a 64-bit environment" (wxl1742952461947 of Visual COBOL 12.0). With COBOL370 a procedure-pointer has 8 bytes in
    /// both modes. False where the size of an address is told.
    pub fn has_untold_address(&self, id: ItemId) -> bool {
        self.settings.address_untold && self.holds_address(id)
    }

    fn holds_address(&self, id: ItemId) -> bool {
        let item = &self.items[id];
        if item.is_group() {
            return item.children.iter().any(|&c| self.holds_address(c));
        }
        let storage = &self.settings.rules.storage;
        match &item.usage {
            Usage::Pointer => true,
            Usage::ProcedurePointer => storage.procedure_pointer == Some(4),
            usage @ Usage::Other(text) => match usage.sql_pseudo() {
                Some(SqlPseudo::Context) => false,
                Some(_) => true,
                None => {
                    let word = text.split_whitespace().next().unwrap_or_default();
                    matches!(word, "PROGRAM-POINTER" | "THREAD-POINTER") && matches!(storage.usage(word), Some(UsageSize::Bytes(4)))
                }
            },
            _ => false,
        }
    }

    /// How many bytes at the start of a group which holds an address are the same with addresses of 4 and of 8 bytes: up to the
    /// first address in it. `None` for what holds none.
    pub fn bytes_before_address(&self, id: ItemId) -> Option<u64> {
        fn first(p: &Program, id: ItemId) -> Option<u64> {
            let item = &p.items[id];
            match item.is_group() {
                true => item.children.iter().filter_map(|&c| first(p, c)).min(),
                false => item.layout.filter(|_| p.holds_address(id)).map(|l| l.offset as u64),
            }
        }
        first(self, id)?.checked_sub(self.items[id].layout?.offset as u64)
    }

    /// Whether what is in an item depends on the untold size of an address: a group with an address in it, and what shares its
    /// storage with one by REDEFINES or RENAMES. An address itself does not: a pointer is set and compared as a whole.
    pub fn shows_untold_address(&self, id: ItemId) -> bool {
        if !self.settings.address_untold {
            return false;
        }
        let item = &self.items[id];
        if let Some((first, last)) = item.renames {
            return (first..=last).any(|i| self.holds_address(i));
        }
        if self.holds_address(id) {
            return item.is_group();
        }
        let base = |i: ItemId| std::iter::successors(Some(i), |&i| self.items[i].redefines).last();
        std::iter::successors(Some(id), |&i| self.items[i].parent).any(|around| {
            let own = base(around);
            let siblings: Vec<ItemId> = match self.items[around].parent {
                Some(parent) => self.items[parent].children.clone(),
                None => (0..self.items.len()).filter(|&i| self.items[i].parent.is_none()).collect(),
            };
            siblings.into_iter().any(|i| i != around && base(i) == own && self.holds_address(i))
        })
    }

    /// Whether the offset and whether the length of an item are not told, as the size of an address is not.
    pub fn untold_layout(&self, id: ItemId) -> (bool, bool) {
        if !self.settings.address_untold {
            return (false, false);
        }
        let size = self.holds_address(id) || self.items[id].renames.is_some() && self.shows_untold_address(id);
        let Some(own) = self.items[id].layout else { return (false, size) };
        let record = self.record_of(id);
        // The occurrences of a table with an address in it come after one another, so the items of the first one stay.
        let moved = (0..self.items.len()).any(|i| {
            let is_before = self.items[i].layout.is_some_and(|l| l.offset < own.offset);
            is_before && !self.items[i].is_group() && self.record_of(i) == record && self.holds_address(i)
        });
        (moved, size)
    }

    /// Tells once for each record that its length is not told, for check.
    pub(crate) fn tell_untold_addresses(&mut self) {
        if !self.settings.address_untold {
            return;
        }
        for id in (0..self.items.len()).filter(|&i| self.items[i].parent.is_none()).collect::<Vec<_>>() {
            if self.items[id].is_group() && self.holds_address(id) {
                let name = self.items[id].name.clone().unwrap_or_else(|| "FILLER".into());
                let text = format!("the length of {name} is not known, {}", Settings::address_untold_why());
                let node = self.items[id].node.clone();
                self.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, text);
            }
        }
    }
}

/// Tells where the digits of RETURN-CODE can be seen though it is not told how many it has: with P64 it is PIC S9(18) COMP
/// (HRCDRHCDIR5S), and 9 digits are shown of its 4 bytes. DISPLAY and a MOVE to characters go on, with a warning. A group gets its
/// bytes, 4 or 8, and such a MOVE is refused.
pub(crate) fn tell_return_code_digits(model: &mut Model) {
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        if !p.settings.return_code_untold {
            continue;
        }
        let codes = p.references.iter().filter(|r| r.name == "RETURN-CODE" && r.outcome == Outcome::BuiltIn);
        let found: Vec<(Certainty, Rc<Tree>, String)> = codes.flat_map(|r| digits_seen(model, id, &r.node)).collect();
        for (certainty, node, text) in found {
            let id_of_text = if certainty == Certainty::Sure { ids::LAYOUT_LENGTH } else { ids::LAYOUT_RETURN_CODE };
            model.programs[id].issue(certainty, id_of_text, &node, text);
        }
    }
}

/// What to tell of one use of RETURN-CODE.
fn digits_seen(model: &Model, id: ProgramId, code: &Rc<Tree>) -> Vec<(Certainty, Rc<Tree>, String)> {
    let why = Settings::address_untold_why();
    // The operand of the statement which is RETURN-CODE itself, not a subscript or a part of an expression.
    let around = |n: &Rc<Tree>| std::iter::successors(n.parent(), |n| n.parent());
    let Some(operand) = around(code).take_while(|n| text_of(n).eq_ignore_ascii_case("RETURN-CODE")).last() else { return Vec::new() };
    let Some(statement) = operand.parent() else { return Vec::new() };
    let to = match statement.name().unwrap_or_default() {
        "displayStatement" => {
            let text = format!("DISPLAY shows RETURN-CODE with 9 digits, and with 18 where it has 8 bytes, {why}");
            return vec![(Certainty::Unsure, code.clone(), text)];
        }
        "moveStatement" if operand.is_node_named("sending") => statement.children_named("identifier"),
        "writeStatement" | "rewriteStatement" | "releaseStatement" => statement.children_named("recordName"),
        _ => return Vec::new(),
    };
    to.iter().filter_map(|to| moved(model, id, to, &why).map(|(certainty, text)| (certainty, code.clone(), text))).collect()
}

/// The same for a MOVE of RETURN-CODE to `to`.
fn moved(model: &Model, id: ProgramId, to: &Rc<Tree>, why: &str) -> Option<(Certainty, String)> {
    let is_in = |node: &Rc<Tree>| std::iter::successors(Some(node.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, to));
    let r = model.programs[id].references.iter().find(|r| is_in(&r.node))?;
    let Outcome::Resolved(Target { program, definition: Definition::Item(item) }) = r.outcome else { return None };
    let item = &model.programs[program].items[item];
    let is_part = first_below(to, "referenceModifier").is_some();
    if item.is_group() && !is_part {
        return Some((Certainty::Sure, format!("not supported: moving RETURN-CODE to the group {}, which gets its 4 or 8 bytes, {why}", r.name)));
    }
    let is_text = item.picture.as_ref().is_some_and(|p| matches!(p.category, Category::Alphabetic | Category::Alphanumeric | Category::AlphanumericEdited));
    let text = || format!("{} gets RETURN-CODE with 9 digits, and with 18 where it has 8 bytes, so that others can be cut off, {why}", r.name);
    (is_text || is_part).then(|| (Certainty::Unsure, text()))
}

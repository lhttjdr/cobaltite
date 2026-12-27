//! [MF] Boolean data items and variable-length tables in a record with ODOSLIDE, which moves the items after such a table:
//! - no boolean data item after a variable-length table, and no data item after one which holds boolean data items
//!   (GUID-653C3E8B of Enterprise Developer 2.1 to 11.0);
//! - neither a variable-length table after a boolean data item nor a boolean data item after such a table (the note of
//!   HRCDRHCDIR4N from 5.0 on; up to 4.0 the page has no note).
//!
//! No page of a version before 2.1 speaks of boolean data items with ODOSLIDE: the first rule is taken to hold there too.

use std::collections::HashMap;

use cobaltite_rules::Rules;

use crate::picture::Category;
use crate::{ids, Certainty, ItemId, Program, Usage};

/// What comes in a record before an item, without the groups it is in.
#[derive(Clone, Copy, Default)]
struct Before {
    boolean: Option<ItemId>,
    table: Option<ItemId>,
    /// A variable-length table, and a boolean data item in it.
    table_with_boolean: Option<(ItemId, ItemId)>,
}

pub(crate) fn check(p: &mut Program, rules: &Rules) {
    if !rules.mf_odoslide() {
        return;
    }
    let refuses_table_after = rules.mf_odoslide_has_no_table_after_booleans();
    let records: Vec<ItemId> = (0..p.items.len()).filter(|&i| p.items[i].parent.is_none() && p.items[i].level != 66).collect();
    for r in records {
        let mut checker = Checker { p, refuses_table_after, starts: HashMap::new(), refused: None };
        checker.item(r, &mut Before::default());
        if let Some((id, text)) = checker.refused {
            let node = p.items[id].node.clone();
            p.issue(Certainty::Sure, ids::LAYOUT_BOOLEAN, &node, text);
        }
    }
}

struct Checker<'a> {
    p: &'a Program,
    refuses_table_after: bool,
    /// What comes before each item, for those which redefine it.
    starts: HashMap<ItemId, Before>,
    /// The first item of the record which cannot be where it is, and why.
    refused: Option<(ItemId, String)>,
}

impl Checker<'_> {
    fn item(&mut self, id: ItemId, before: &mut Before) {
        self.starts.insert(id, *before);
        let p = self.p;
        let item = &p.items[id];
        let is_boolean = self.is_boolean(id);
        let is_variable = item.occurs.is_some_and(|o| o.variable);
        let name = |i: ItemId| p.items[i].name.clone().unwrap_or_else(|| "FILLER".into());
        let text = match *before {
            Before { table: Some(t), .. } if is_boolean => Some(format!(
                "not supported: {}, a boolean data item after the variable-length table {} in the same record, which ODOSLIDE does not allow (GUID-653C3E8B; HRCDRHCDIR4N from 5.0 on)",
                name(id), name(t)
            )),
            Before { table_with_boolean: Some((t, b)), .. } if !item.is_group() => Some(format!(
                "not supported: {}, which is after the variable-length table {} in the same record, as that holds the boolean data item {}, which ODOSLIDE does not allow (GUID-653C3E8B)",
                name(id), name(t), name(b)
            )),
            Before { boolean: Some(b), .. } if is_variable && self.refuses_table_after => Some(format!(
                "not supported: {}, a variable-length table after the boolean data item {} in the same record, which ODOSLIDE does not allow (HRCDRHCDIR4N from 5.0 on)",
                name(id), name(b)
            )),
            _ => None,
        };
        if let Some(text) = text {
            self.refused.get_or_insert((id, text));
        }
        for &c in item.children.iter().filter(|&&c| p.items[c].level != 66) {
            match p.items[c].redefines.and_then(|t| self.starts.get(&t).copied()) {
                None => self.item(c, before),
                Some(mut start) => {
                    self.item(c, &mut start);
                    before.boolean = before.boolean.or(start.boolean);
                    before.table = before.table.or(start.table);
                    before.table_with_boolean = before.table_with_boolean.or(start.table_with_boolean);
                }
            }
        }
        if is_boolean {
            before.boolean = before.boolean.or(Some(id));
        }
        if is_variable {
            before.table = before.table.or(Some(id));
            before.table_with_boolean = before.table_with_boolean.or(self.boolean_in(id).map(|b| (id, b)));
        }
    }

    fn is_boolean(&self, id: ItemId) -> bool {
        let item = &self.p.items[id];
        !item.is_group() && (item.usage == Usage::Bit || item.picture.as_ref().is_some_and(|p| p.category == Category::Boolean))
    }

    /// The first boolean data item in `id`, which can be itself.
    fn boolean_in(&self, id: ItemId) -> Option<ItemId> {
        if self.is_boolean(id) { Some(id) } else { self.p.items[id].children.iter().find_map(|&c| self.boolean_in(c)) }
    }
}

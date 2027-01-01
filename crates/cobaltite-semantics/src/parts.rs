//! [MF] Parts of items of LINKAGE which go beyond their end: `L(1:N)` of `L PIC X`.
//!
//! Without SSRANGE"2" or "3" (HRCDRHCDIR6Q) the end of a part is not checked, and the result of one beyond the item is
//! undefined (HRLHLHCLANU045F005). The examples of the vendor use the bytes behind an item of LINKAGE, which are those of the
//! argument, or of the storage at the address (HRLHLHEXAM04). So what stands behind the argument in the caller can be used
//! and changed by a program which does so, without any name for it.
//!
//! A function of the user can also leave a parameter by a part of it, by a longer redefinition or by a table whose subscript is not
//! checked (design/mf-user-functions.md, slice 2b). [`use_leaves`] answers that once for the run, the analyses and the lowering.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::picture::Category;
use crate::syntax::name_of;
use crate::types::{characters_in, integer};
use crate::{ItemId, Program, Section, Usage};

/// Whether the part `modifier` of an item of `owner`, in a statement of `by`, goes beyond the end of the item and is let do
/// so: `Some(true)` if it always does, `Some(false)` if it can, as its numbers are only known when the program runs.
pub(crate) fn beyond(by: &Program, owner: &Program, item: ItemId, modifier: &Rc<Tree>) -> Option<bool> {
    if owner.items[item].section != Section::Linkage || !by.settings.lets_parts_leave_linkage() {
        return None;
    }
    // Without a length it ends where the item does.
    let bounds = modifier.children_named("arithmeticExpression");
    let [start, length] = bounds.as_slice() else { return None };
    // With an OCCURS DEPENDING ON the item is as long as all occurrences which there can be: each of these bytes has a name. One which is
    // unbounded has no end.
    let varies = || {
        let of = &owner.items[item];
        // Those of a national group are characters of two bytes.
        let width = if of.national_group { 2 } else { 1 };
        of.layout.filter(|_| !of.children.is_empty()).map(|l| if owner.is_unbounded(item) { u64::MAX - 1 } else { l.size / width })
    };
    match (integer(start), integer(length), characters_in(owner, item).or_else(varies)) {
        (Some(start), Some(length), Some(size)) => (start.saturating_add(length) > size + 1).then_some(true),
        _ => Some(false),
    }
}

/// The same for the name `node` of an item of `owner` in a statement of `by`, by its reference modification, if it has one.
pub(crate) fn name_goes_beyond(by: &Program, owner: &Program, item: ItemId, node: &Rc<Tree>) -> bool {
    let form = node.ancestor("identifier_format2").filter(|_| !crate::pro_cobol::is_inner_of(node, "identifier_format2"));
    form.and_then(|f| f.child_named("referenceModifier")).is_some_and(|m| beyond(by, owner, item, &m).is_some())
}

/// [MF] Which parameter of the header of `p`, or its returning item, owns the use of `item`: the first item in the chain from
/// `record_of(item)` through REDEFINES which is a parameter or the returning item (design/mf-user-functions.md, slice 2b).
pub(crate) fn owner_of(p: &Program, item: ItemId) -> Option<ItemId> {
    let header = crate::user_functions::header(p);
    let returning = header.returning.as_ref().and_then(|(_, i)| *i);
    let parameters: Vec<ItemId> = header.parameters.iter().filter_map(|q| q.item).collect();
    let record = p.record_of(item);
    std::iter::successors(Some(record), |&i| p.items[i].redefines).find(|&i| parameters.contains(&i) || returning == Some(i))
}

/// [MF] The number a subscript or a bound is, when it is fixed: digits, a number in parentheses or after `+` (as IR
/// `position_in_item` gives `Expression::Number`, `operands.rs:425-435`), or the name of a constant of `owner` whose value is an
/// integer: a constant entry of level 78 or of level 01 with CONSTANT (`01 K CONSTANT 1.`), both in `owner.constants`.
/// `None` for any other expression (a symbolic bound, as `beyond` `Some(false)`).
pub(crate) fn bound_number(owner: &Program, node: &Rc<Tree>) -> Option<u64> {
    let mut at = node.clone();
    loop {
        let name = at.name().unwrap_or_default();
        match name {
            "arithmeticExpression" | "nested" | "expression" | "term" | "factor" | "numericAtom" | "numeric" | "integer" | "subscript" | "directSubscript" | "identifierAtom" | "identifier" => {
                let children: Vec<Rc<Tree>> = at.children().into_iter().filter(|c| c.is_node()).collect();
                match children.as_slice() {
                    [one] => at = one.clone(),
                    _ => return None,
                }
            }
            "base" => {
                let children: Vec<Rc<Tree>> = at.children().into_iter().filter(|c| c.is_node()).collect();
                match children.as_slice() {
                    [sign, atom] if sign.is_node_named("pos") => at = atom.clone(),
                    [one] => at = one.clone(),
                    _ => return None,
                }
            }
            "integerLiteral" => return integer(&at),
            "identifier_format2" => {
                if at.child_named("referenceModifier").is_some() {
                    return None;
                }
                let qualified = at.child_named("qualifiedDataName")?;
                if qualified.children().iter().any(|c| c.is_node_named("subscript")) {
                    return None;
                }
                let data = qualified.child_named("dataName")?;
                let word = name_of(&data);
                let value = owner.constants.iter().rfind(|c| c.name == word)?.value.clone();
                return crate::constant_expressions::integer(&value).and_then(|n| u64::try_from(n).ok());
            }
            _ => return None,
        }
    }
}

/// Whether the use `node` of `item` in `owner` (a function) can touch bytes beyond `limit`'s storage (a parameter, or the
/// returning item, both level 01 of the same record) (design/mf-user-functions.md, slice 2b).
pub(crate) fn use_leaves(by: &Program, owner: &Program, item: ItemId, node: &Rc<Tree>, limit: ItemId) -> bool {
    let Some(lim) = owner.items[limit].layout.map(|l| l.total()) else { return true };
    let Some(layout) = owner.items[item].layout else { return true };
    let of = &owner.items[item];
    let width: u64 = match of.national_group || matches!(of.usage, Usage::National | Usage::Display1) || of.picture.as_ref().is_some_and(|p| p.category == Category::National) {
        true => 2,
        false => 1,
    };
    // The tables around the item, innermost first, and the subscripts written, outermost first.
    let tables: Vec<ItemId> = std::iter::successors(Some(item), |&i| owner.items[i].parent).filter(|&i| owner.items[i].occurs.is_some()).collect();
    let form = node.ancestor("identifier_format2").filter(|_| !crate::pro_cobol::is_inner_of(node, "identifier_format2"));
    let qualified = form.as_ref().and_then(|f| f.child_named("qualifiedDataName"));
    let subscripts: Vec<Rc<Tree>> = qualified.as_ref().map(|q| q.children_named("subscript")).unwrap_or_default();
    let numbers: Vec<Option<u64>> = subscripts.iter().map(|s| bound_number(owner, s)).collect();
    // The start of the last occurrence of all tables, and the ones which a fixed subscript picks.
    let mut last = Some(layout.offset);
    let mut base = Some(layout.offset);
    for (j, &t) in tables.iter().enumerate() {
        let Some(tl) = owner.items[t].layout else { return true };
        let (stride, occurrences) = (tl.size, tl.occurrences);
        let step = |n: u64, stride: u64| n.checked_sub(1).and_then(|k| k.checked_mul(stride));
        last = last.and_then(|l| step(occurrences, stride).and_then(|d| l.checked_add(d)));
        let paired = if numbers.len() > j { numbers.get(numbers.len() - 1 - j).copied().flatten() } else { None };
        match paired {
            Some(k) => {
                let most = owner.items[t].occurs.as_ref().and_then(|o| o.max);
                if k == 0 || most.is_some_and(|m| k > m) {
                    return true;
                }
                base = base.and_then(|b| step(k, stride).and_then(|d| b.checked_add(d)));
            }
            None => base = base.and_then(|b| step(occurrences, stride).and_then(|d| b.checked_add(d))),
        }
    }
    let (Some(last), Some(mut base)) = (last, base) else { return true };
    // More subscripts than tables: any occurrence of the tables which are known can be selected.
    if numbers.len() > tables.len() {
        base = last;
    }
    let Some(item_end) = base.checked_add(layout.size) else { return true };
    let is_free = by.settings.rules.composite_subscripts == Some(true) && !by.settings.checks_bounds && !by.settings.cuts_subscripts;
    let unchecked_table = !tables.is_empty() && is_free && (numbers.iter().any(Option::is_none) || numbers.len() < tables.len());
    let modifier = form.as_ref().and_then(|f| f.child_named("referenceModifier"));
    let Some(modifier) = modifier else { return item_end > lim || unchecked_table };
    let bounds = modifier.children_named("arithmeticExpression");
    let leaves_part = match bounds.as_slice() {
        [start, length] => {
            let (s, l) = (bound_number(owner, start), bound_number(owner, length));
            let end = || -> Option<u64> {
                let s = s?;
                let l = l?;
                let before = s.saturating_sub(1).checked_mul(width)?;
                let length = l.checked_mul(width)?;
                base.checked_add(before)?.checked_add(length)
            };
            if by.settings.lets_parts_leave_linkage() {
                match end() {
                    Some(end) => end > lim,
                    None => true,
                }
            } else {
                match end() {
                    Some(end) => end > lim && item_end > lim,
                    None => item_end > lim,
                }
            }
        }
        // `(start:)` ends where the item occurrence does.
        [_] => item_end > lim,
        _ => false,
    };
    leaves_part || unchecked_table
}

impl Program {
    /// Whether a part which the program uses of an item of LINKAGE of `owner` goes beyond the item, or can: the statement then
    /// uses bytes which have no name in the program, those behind the argument or at the address (HRLHLHEXAM04).
    pub fn goes_beyond_linkage(&self, owner: &Program, u: &crate::Use) -> bool {
        if crate::user_functions::is_function(self) {
            return std::ptr::eq(self, owner) && owner_of(self, u.item).is_some_and(|o| self.leaves_parameters.contains(&o));
        }
        name_goes_beyond(self, owner, u.item, &u.node)
    }

    /// Whether what this program gives away can be used beside the item which is named: only Micro Focus has it.
    pub fn gives_storage_around_items(&self) -> bool {
        self.settings.gives_storage_around_items()
    }
}

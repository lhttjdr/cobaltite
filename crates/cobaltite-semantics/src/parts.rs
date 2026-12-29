//! [MF] Parts of items of LINKAGE which go beyond their end: `L(1:N)` of `L PIC X`.
//!
//! Without SSRANGE"2" or "3" (HRCDRHCDIR6Q) the end of a part is not checked, and the result of one beyond the item is
//! undefined (HRLHLHCLANU045F005). The examples of the vendor use the bytes behind an item of LINKAGE, which are those of the
//! argument, or of the storage at the address (HRLHLHEXAM04). So what stands behind the argument in the caller can be used
//! and changed by a program which does so, without any name for it.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::types::{characters_in, integer};
use crate::{ItemId, Program, Section};

/// Whether the part `modifier` of an item of `owner`, in a statement of `by`, goes beyond the end of the item and is let do
/// so: `Some(true)` if it always does, `Some(false)` if it can, as its numbers are only known when the program runs.
pub(crate) fn beyond(by: &Program, owner: &Program, item: ItemId, modifier: &Rc<Tree>) -> Option<bool> {
    if owner.items[item].section != Section::Linkage || !by.settings.lets_parts_leave_linkage() {
        return None;
    }
    // Without a length it ends where the item does.
    let bounds = modifier.children_named("arithmeticExpression");
    let [start, length] = bounds.as_slice() else { return None };
    match (integer(start), integer(length), characters_in(owner, item)) {
        (Some(start), Some(length), Some(size)) => (start.saturating_add(length) > size + 1).then_some(true),
        _ => Some(false),
    }
}

/// The same for the name `node` of an item of `owner` in a statement of `by`, by its reference modification, if it has one.
pub(crate) fn name_goes_beyond(by: &Program, owner: &Program, item: ItemId, node: &Rc<Tree>) -> bool {
    let form = node.ancestor("identifier_format2").filter(|_| !crate::pro_cobol::is_inner_of(node, "identifier_format2"));
    form.and_then(|f| f.child_named("referenceModifier")).is_some_and(|m| beyond(by, owner, item, &m).is_some())
}

impl Program {
    /// Whether a part which the program uses of an item of LINKAGE of `owner` goes beyond the item, or can: the statement then
    /// uses bytes which have no name in the program, those behind the argument or at the address (HRLHLHEXAM04).
    pub fn goes_beyond_linkage(&self, owner: &Program, u: &crate::Use) -> bool {
        name_goes_beyond(self, owner, u.item, &u.node)
    }

    /// Whether a program which this one calls can use what stands behind an argument: only Micro Focus has it.
    pub fn is_micro_focus(&self) -> bool {
        cobaltite_rules::options::is_micro_focus(&self.settings.rules)
    }
}

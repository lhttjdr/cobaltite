//! What INITIALIZE gives a value, item by item: "FILLER" items, those with REDEFINES and index data items keep theirs, and
//! with REPLACING so do those of another category (HRLHLHPDF90B; INITIALIZE of the Enterprise COBOL 6.4 Language Reference).
//! An item of a type with CONSTANT keeps its value too, as it is no valid receiving operand of a MOVE (HRLHLHPDF90B).

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::picture::Category;
use crate::storage::Usage;
use crate::{ItemId, Program};

/// Whether a statement does something: not always known.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Is {
    Yes,
    No,
    /// It depends on an option, or no page tells.
    Maybe,
}

/// The elementary items to which an INITIALIZE of `item` gives a value, in their order, each with whether it surely does.
/// `statement` is the `initializeStatement`.
pub fn initialized(p: &Program, item: ItemId, statement: &Rc<Tree>) -> Vec<(ItemId, bool)> {
    let names = |n: &Rc<Tree>| n.children_named("categoryName").iter().map(|c| c.all_text().trim().to_uppercase()).collect::<Vec<_>>();
    let to_value = statement.child_named("toValue").map(|n| names(&n));
    let replacing = statement.child_named("replacing").map(|n| {
        n.children_named("entry").iter().flat_map(names).collect::<Vec<_>>()
    });
    let has_default = statement.has_child("toDefault") || to_value.is_none() && replacing.is_none();
    let has_filler = statement.has_child("withFiller");
    let gets = |i: ItemId| -> Is {
        let of = &p.items[i];
        let mut maybe = false;
        if let Some(names) = &to_value {
            let is_named = if names.iter().any(|n| n == "ALL") { Is::Yes } else { is_of(p, i, names) };
            let mut around = std::iter::successors(of.parent, |&up| p.items[up].parent);
            match is_named {
                Is::No => {}
                Is::Yes if of.value.is_some() => return Is::Yes,
                _ => maybe = of.value.is_some() || around.any(|up| p.items[up].value.is_some()),
            }
        }
        match replacing.as_ref().map_or(Is::No, |names| is_of(p, i, names)) {
            Is::Yes => return Is::Yes,
            Is::Maybe => maybe = true,
            Is::No => {}
        }
        // Whether they are set depends on the level and on INITPTR (HRLHLHPDF90B).
        let is_address = matches!(of.usage, Usage::Pointer | Usage::ProcedurePointer | Usage::ObjectReference | Usage::Other(_)) && !p.is_number(i);
        match has_default {
            true if is_address => Is::Maybe,
            true => Is::Yes,
            false if maybe => Is::Maybe,
            false => Is::No,
        }
    };
    let mut out = Vec::new();
    let mut todo = vec![item];
    while let Some(i) = todo.pop() {
        let of = &p.items[i];
        if of.is_group() {
            let is_left = |c: ItemId| p.items[c].redefines.is_some() || p.items[c].level == 66;
            todo.extend(of.children.iter().rev().copied().filter(|&c| !is_left(c)));
            continue;
        }
        if i != item && (of.usage == Usage::Index || of.keeps_constant || of.name.is_none() && !has_filler) {
            continue;
        }
        match gets(i) {
            Is::Yes => out.push((i, true)),
            Is::Maybe => out.push((i, false)),
            Is::No => {}
        }
    }
    out
}

/// Whether an elementary item is of one of the categories.
fn is_of(p: &Program, item: ItemId, names: &[String]) -> Is {
    let of = &p.items[item];
    let has = |all: &[&str]| names.iter().any(|n| all.contains(&n.as_str()));
    let sure = |name: &str| if has(&[name]) { Is::Yes } else { Is::No };
    let may = |all: &[&str]| if has(all) { Is::Maybe } else { Is::No };
    // Which of these names an item of two bytes a character has depends on the dialect and on the directive NCHAR.
    const WIDE: [&str; 6] = ["NATIONAL", "NATIONAL-EDITED", "DBCS", "EGCS", "NCHAR", "JAPANESE"];
    match &of.usage {
        Usage::Pointer | Usage::ProcedurePointer | Usage::ObjectReference => return may(&["DATA-POINTER", "PROGRAM-POINTER", "FUNCTION-POINTER", "OBJECT-REFERENCE"]),
        Usage::Bit => return sure("BOOLEAN"),
        Usage::Index => return Is::No,
        // `BINARY-LONG`, and `PIC X(2) COMP-X` of Micro Focus, whose picture has no digits.
        _ if of.picture.as_ref().is_none_or(|x| x.category == Category::Alphanumeric) && p.is_number(item) => return sure("NUMERIC"),
        Usage::Other(_) => return Is::Maybe,
        _ => {}
    }
    match of.picture.as_ref().map(|x| x.category) {
        Some(Category::Alphabetic) => sure("ALPHABETIC"),
        Some(Category::Alphanumeric) => sure("ALPHANUMERIC"),
        Some(Category::AlphanumericEdited) => sure("ALPHANUMERIC-EDITED"),
        Some(Category::Numeric) => sure("NUMERIC"),
        Some(Category::NumericEdited) => sure("NUMERIC-EDITED"),
        Some(Category::ExternalFloat) => may(&["NUMERIC", "NUMERIC-EDITED"]),
        Some(Category::National | Category::NationalEdited | Category::Dbcs) => may(&WIDE),
        Some(Category::Boolean) => sure("BOOLEAN"),
        None if matches!(of.usage, Usage::Display | Usage::Display1 | Usage::National) => Is::Maybe,
        None => sure("NUMERIC"),
    }
}

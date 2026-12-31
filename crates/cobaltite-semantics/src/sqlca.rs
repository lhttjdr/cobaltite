//! Where a program looks at the storage of the communication areas of embedded SQL, by any name of
//! it, and the warning of a program which moves the SQLCA as a whole, or passes it on.
//!
//! What SQL leaves in some fields of the SQLCA is not known, or not filled in by Cobaltite. A program
//! which looks at such a field is stopped; one which only has the SQLCA copied, or gives it to
//! another program, goes on, so it is told here which fields the copy cannot be asked for.

use std::rc::Rc;

use cobaltite_core::data::Access;
use cobaltite_core::trees::Tree;

use crate::syntax::{first_below, text_of};
use crate::uses::{self, share_storage};
use crate::{ids, AddedSqlca, Certainty, Definition, ItemId, Model, Outcome, Program, ProgramId, Reference};

/// A program and those around it, from the inside to the outside: what its names can stand for.
pub type Scope<'a> = [(ProgramId, &'a Program)];

/// What a reference does with the bytes of its item.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Does {
    /// It only gives them a value, asks how many they are, or declares something with them.
    Nothing,
    /// It moves them on as they are, or gives another program their address: MOVE, CALL, INVOKE and
    /// ADDRESS OF.
    Carries,
    /// The header of a program or ENTRY gets them from the program which calls, whose storage they are.
    Receives,
    Looks,
}

/// Where the program, the first of `scope`, looks at the storage of an item with such a name, by that
/// name or by another: at a group with it, at an item or a condition (level 88) under it, or at what
/// redefines it, if the bytes are the same. Of a table with `nth`, only at that element of it. Without
/// `wider`, not at what has it all and more, as SQLERRD has SQLERRD(1). Never at all of the SQLCA at
/// once, which is for [`whole_sqlca`]. Only giving it a value, as INITIALIZE does, LENGTH OF and
/// REDEFINES are no look at it.
pub fn look_at<'a>(scope: &Scope<'a>, named: &dyn Fn(&str) -> bool, nth: Option<u64>, wider: bool) -> Option<&'a Reference> {
    let &(_, own) = scope.first()?;
    let wanted: Vec<(ProgramId, &Program, Vec<ItemId>)> = scope
        .iter()
        .map(|&(id, p)| (id, p, (0..p.items.len()).filter(|&i| p.items[i].name.as_deref().is_some_and(named)).collect()))
        .collect();
    own.references.iter().find(|r| {
        let Outcome::Resolved(target) = &r.outcome else { return false };
        let Some((_, p, ids)) = wanted.iter().find(|(id, _, _)| *id == target.program) else { return false };
        let Some((item, is_condition)) = item_of(p, target.definition) else { return false };
        let is_there = |i: ItemId| {
            if !share_storage(p, i, item) {
                return false;
            }
            let (Some(all), Some(seen)) = (bytes_of(p, i), bytes_seen(p, item, is_condition, r)) else { return true };
            let part = match (nth, p.items[i].layout) {
                (Some(n), Some(l)) if p.items[i].occurs.is_some() => (l.offset + (n - 1) * l.size, l.offset + n * l.size),
                _ => all,
            };
            if sqlca_around(p, i).is_some_and(|area| seen.0 <= area.0 && area.1 <= seen.1) {
                return false;
            }
            let is_wider = seen.0 <= all.0 && all.1 <= seen.1 && seen != all;
            seen.0 < part.1 && part.0 < seen.1 && (wider || !is_wider)
        };
        ids.iter().any(|&i| is_there(i)) && matches!(does(p, r), Does::Carries | Does::Looks)
    })
}

/// How a program uses all of the SQLCA at once, by any name: the first reference which moves it on or
/// passes it, the first which gets it from the program which calls, and the first which looks at it, as DISPLAY SQLCA.
#[derive(Default)]
pub struct Whole<'a> {
    pub carried: Option<&'a Reference>,
    /// PROCEDURE DIVISION USING or ENTRY: the program which calls can have it by names of its own.
    pub received: Option<&'a Reference>,
    pub looked_at: Option<&'a Reference>,
}

/// See [`Whole`]. `is_generated`: the SQLCA is that of GEN-SQLCA, which is no item, so that only its
/// own name stands for it; a part of it counts as a look at all of it.
pub fn whole_sqlca<'a>(scope: &Scope<'a>, is_generated: bool) -> Whole<'a> {
    let mut out = Whole::default();
    let Some(&(_, own)) = scope.first() else { return out };
    let areas: Vec<(ProgramId, &Program, Vec<ItemId>)> = scope.iter().map(|&(id, p)| (id, p, sqlcas(p).collect())).collect();
    for r in &own.references {
        let does = match &r.outcome {
            Outcome::Resolved(target) => {
                let Some((_, p, sqlcas)) = areas.iter().find(|(id, _, _)| *id == target.program) else { continue };
                let Some((item, is_condition)) = item_of(p, target.definition) else { continue };
                let Some(seen) = bytes_seen(p, item, is_condition, r) else { continue };
                let is_all = |area: ItemId| share_storage(p, area, item) && bytes_of(p, area).is_some_and(|all| seen.0 <= all.0 && all.1 <= seen.1);
                if !sqlcas.iter().any(|&area| is_all(area)) {
                    continue;
                }
                does(p, r)
            }
            _ if is_generated && r.name == "SQLCA" => match does(own, r) {
                Does::Carries if inside_parentheses(r).is_some() => Does::Looks,
                other => other,
            },
            _ => continue,
        };
        match does {
            Does::Carries => out.carried = out.carried.or(Some(r)),
            Does::Receives => out.received = out.received.or(Some(r)),
            Does::Looks => out.looked_at = out.looked_at.or(Some(r)),
            Does::Nothing => {}
        }
    }
    out
}

/// The item which a name stands for, or that of a condition (level 88), and whether it is one.
fn item_of(p: &Program, definition: Definition) -> Option<(ItemId, bool)> {
    match definition {
        Definition::Item(i) => Some((i, false)),
        Definition::Condition(c) => Some((p.conditions[c].item, true)),
        _ => None,
    }
}

/// Each SQLCA: a group with an SQLCODE in it, of the name SQLCA or with another field of the SQLCA. A record of the
/// program's own with only an SQLCODE is none.
fn sqlcas(p: &Program) -> impl Iterator<Item = ItemId> + '_ {
    let is_field = |name: &str| matches!(name, "SQLCAID" | "SQLCABC" | "SQLSTATE" | "SQLEXT") || name.starts_with("SQLERR") || name.starts_with("SQLWARN");
    let has_field = move |area: ItemId| {
        let is_in = |item: ItemId| std::iter::successors(p.items[item].parent, |&i| p.items[i].parent).any(|i| i == area);
        (0..p.items.len()).any(|i| p.items[i].name.as_deref().is_some_and(is_field) && is_in(i))
    };
    let areas = p.items.iter().filter(|i| i.name.as_deref() == Some("SQLCODE")).filter_map(|i| i.parent);
    areas.filter(move |&area| p.items[area].name.as_deref() == Some("SQLCA") || has_field(area))
}

/// The bytes of the SQLCA which has the item in it.
fn sqlca_around(p: &Program, item: ItemId) -> Option<(u64, u64)> {
    let is_in = |area: ItemId| std::iter::successors(p.items[item].parent, |&i| p.items[i].parent).any(|i| i == area);
    sqlcas(p).find(|&area| is_in(area)).and_then(|area| bytes_of(p, area))
}

fn does(owner: &Program, r: &Reference) -> Does {
    let path = uses::path(&r.node);
    let has = |names: &[&str]| path.iter().any(|n| names.iter().any(|name| n.is_node_named(name)));
    let of_it: Vec<Access> = owner.uses.iter().filter(|u| Rc::ptr_eq(&u.node, &r.node)).map(|u| u.access).collect();
    if path.is_empty() {
        // Outside of the statements: the description of an item with REDEFINES or RENAMES, which has no use, and the
        // header of a program which gets it (PROCEDURE DIVISION USING).
        let is_header = std::iter::successors(r.node.parent(), |n| n.parent()).any(|n| n.is_node_named("header"));
        let is_used = of_it.iter().any(|a| !matches!(a, Access::Write | Access::Length));
        return match (is_header, is_used) {
            (true, _) => Does::Receives,
            (_, true) => Does::Looks,
            _ => Does::Nothing,
        };
    }
    if path[0].is_node_named("entryStatement") {
        return Does::Receives;
    }
    let accesses = if of_it.is_empty() { vec![uses::access(&r.node)] } else { of_it };
    if accesses.iter().all(|a| matches!(a, Access::Write | Access::Length)) {
        return Does::Nothing;
    }
    if has(&["addressOf", "dataAddressIdentifier"]) || has(&["moveStatement", "callStatement", "invokeStatement"]) && !has(&uses::VALUES) {
        return Does::Carries;
    }
    Does::Looks
}

/// The bytes of its record which an item has, from the first to the one after the last, with all of
/// its occurrences, or those of a table around it. `None` if that is not known.
fn bytes_of(p: &Program, item: ItemId) -> Option<(u64, u64)> {
    let table = std::iter::successors(Some(item), |&i| p.items[i].parent).filter(|&i| p.items[i].occurs.is_some()).last();
    let l = p.items[table.unwrap_or(item)].layout.filter(|l| !l.moves)?;
    Some((l.offset, l.offset + l.total()))
}

/// Those of [`bytes_of`] which a reference to an item, or to a condition of it, looks at: one element
/// of a table with a number as its only subscript, or the part of a reference modification with two
/// numbers.
fn bytes_seen(p: &Program, item: ItemId, is_condition: bool, r: &Reference) -> Option<(u64, u64)> {
    let all = bytes_of(p, item)?;
    let l = p.items[item].layout?;
    let is_in_table = std::iter::successors(p.items[item].parent, |&i| p.items[i].parent).any(|i| p.items[i].occurs.is_some());
    let part = inside_parentheses(r).filter(|_| !is_in_table).and_then(|t| match (p.items[item].occurs.is_some(), t.split_once(':')) {
        (true, None) => {
            let n = t.parse::<u64>().ok()?.checked_sub(1)?;
            let from = n.checked_mul(l.size)?.checked_add(l.offset)?;
            Some((from, from.checked_add(l.size)?))
        }
        (false, Some((from, length))) if !is_condition => {
            let from = from.parse::<u64>().ok()?.checked_sub(1)?.checked_add(l.offset)?;
            Some((from, from.checked_add(length.parse::<u64>().ok()?)?))
        }
        _ => None,
    });
    Some(part.unwrap_or(all))
}

/// What is in the first parentheses after a name and its qualifiers, without spaces: those of the name
/// itself, not of what comes after it in the statement or the condition.
fn inside_parentheses(r: &Reference) -> Option<String> {
    const NAMES: [&str; 5] = ["dataName", "qualifiedDataName", "identifier_format2", "functionWithoutKeyword", "identifier"];
    std::iter::successors(r.node.parent(), |n| n.parent())
        .take_while(|n| NAMES.iter().any(|name| n.is_node_named(name)))
        .map(|n| text_of(&n).to_uppercase().replace(' ', ""))
        .take_while(|t| t.starts_with(&r.name))
        .find_map(|t| t.split_once('(').map(|(_, rest)| rest.split(')').next().unwrap_or_default().to_string()))
}

/// Warns, once for a program, where it moves the SQLCA as a whole or passes it on: the copy cannot be
/// asked for the fields which are not filled, nor for those which are not known after some statements.
/// Not for HiRDB, whose preprocessor adds its own SQLCA.
pub(crate) fn warn_of_copies(model: &mut Model, hirdb: bool) {
    let has_sql = |n: &Rc<Tree>| first_below(n, "execSQLStatement").is_some();
    let is_db2 = !model.pro_cobol && !model.open_esql;
    if hirdb || model.sqlca != AddedSqlca::default() || is_db2 && !model.programs.iter().any(|p| has_sql(&p.node)) {
        return;
    }
    let mut found = Vec::new();
    for id in 0..model.programs.len() {
        let scope: Vec<(ProgramId, &Program)> = std::iter::successors(Some(id), |&i| model.programs[i].parent).map(|i| (i, &model.programs[i])).collect();
        let Some(r) = whole_sqlca(&scope, model.open_esql).carried else { continue };
        // A program which looks at one of them is refused, or, where the point USQ057 is accepted, has 0 in them.
        let is_filled = model.pro_cobol && [1, 2, 4, 6].into_iter().any(|n| look_at(&scope, &|name| name == "SQLERRD", Some(n), false).is_some());
        let text = if is_filled { None } else { Some(not_filled(model)) };
        found.push((id, r.node.clone(), copied(text, model)));
    }
    for (id, node, text) in found {
        model.programs[id].issue(Certainty::Unsure, ids::SQL_SQLCA_NOT_FILLED, &node, text);
    }
}

fn not_filled(model: &Model) -> &'static str {
    match (model.pro_cobol, model.open_esql) {
        (true, _) => "SQLERRD(1), SQLERRD(2), SQLERRD(4) and SQLERRD(6) are not filled, which Pro*COBOL reserves for future use (Programmer's Guide 19 and 23, 8.3.4.5, p. 8-9)",
        (_, true) => "SQLERRD(1), SQLERRD(2), SQLERRD(4), SQLERRD(5) and SQLERRD(6) are not filled, the first two of which are the number and the severity of an error of the server (HRDBRHESQL15 of Visual COBOL 11.0, iaf1742952518103 of 12.0)",
        _ => "SQLERRD(1), SQLERRD(4), SQLERRD(5) and SQLERRD(6) are not filled, nor is SQLERRD(2) except by a FETCH which tells the rows of a static cursor (Db2 12 for z/OS SQL Reference, SC27-8859-02, Table 236, p. 2423)",
    }
}

fn copied(not_filled: Option<&str>, model: &Model) -> String {
    let not_known = match (model.pro_cobol, model.open_esql) {
        (true, _) => "SQLERRD(3), SQLERRD(5), SQLWARN and SQLERRM",
        (_, true) => "SQLSTATE, SQLERRD(3) and SQLERRM",
        _ => "SQLSTATE and SQLERRD(3)",
    };
    let (answers, indicators) = match model.pro_cobol {
        true => ("`sqlstate`, `row-count` and `parse-offset`", ", and an indicator to each host variable which can get a NULL"),
        false => ("`sqlstate` and `row-count`", ""),
    };
    let filled = not_filled.map(|t| format!(" {t}: the copy holds what the program had in them.")).unwrap_or_default();
    format!(
        "the SQLCA goes as a whole to a copy or to another program.{filled} After some statements {not_known} can be not known: \
         the program then ends where something looks at them, in the copy too. \
         Nothing has to be done if the copy is only asked for SQLCODE and what is always known; otherwise give {answers} \
         in the answers of the description of the input{indicators}"
    )
}

//! [MF] The call convention of a CALL and of a PROCEDURE DIVISION header (HRLHLHPDF804, HRLHLHDPF602): the one which their
//! mnemonic name of CALL-CONVENTION names (HRLHLHPDF205), or that of DEFAULTCALLS (HRCDRHCDIR2M). Only 0 and 1024 are
//! taken (`cobaltite_rules::options::call_convention_of_micro_focus`). With 1024, bit 10, "The first parameter is always
//! the RETURNING item for the CALL" (HHMXCHMIXL19 of Visual COBOL 11.0, rmz1742952253454 of 12.0): the item of RETURNING
//! or GIVING of the CALL is passed BY REFERENCE before the arguments of USING, to the item of RETURNING of the header, which
//! is the first parameter. That of the CALL can be of any type then, that of the header only with DIALECT"RM" or a prototype,
//! which is not taken yet (sjz1742952238557, see `check_returned_item`). RETURN-CODE of the program which calls stays
//! as it is, as with every GIVING (HRLHLHPDF804).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::call_convention_of_micro_focus;
use cobaltite_rules::unspecified::{registry, Decision, Notice, Policy};
use cobaltite_semantics as sem;

use crate::lower::Lowerer;
use crate::programs::{find_entry, find_program};
use crate::syntax::{below, error, text_of, unsupported, upper, Result};
use crate::*;

/// [MF] The call convention of a CALL.
#[derive(Clone, Copy, Debug, Default)]
pub struct Convention {
    /// Bit 10, 1024: the item of RETURNING is the first parameter.
    pub returning_is_first: bool,
    /// Where the record of that item ends, see [`Argument::end`].
    pub end: Option<usize>,
}

/// What a program gets which is called with the convention 1024 where one of the two has RETURNING.
#[derive(Clone, Debug)]
pub struct ReturningFirst {
    pub arguments: Vec<Argument>,
    /// The CALL has an item after RETURNING, which gets nothing from the system area; nor does RETURN-CODE then
    /// ([`Returning::Nothing`]).
    pub has_item: bool,
    /// Of the point UCA018, if a level accepted it.
    pub notice: Option<Notice>,
}

/// The arguments of a CALL with `convention`, or `None` for a CALL as with the standard
/// convention: one without the bit, and one with it where neither program has RETURNING. `gives`: the header of `called`
/// has RETURNING, which is `false` for its ENTRY points, as those with RETURNING are refused.
/// - Programs with different conventions: "the COBOL system may become corrupt" (HRLHLHPDF804, HRLHLHDPF602), the point UCA019.
/// - RETURNING in only one of them: the point UCA018. `as-rm`: as in RM/COBOL, whose programs the convention is for, the
///   item of the CALL keeps its value, and that of the header is omitted (Language Reference Manual of RM/COBOL 12,
///   pp. 190-191, 283).
pub fn returning_first(called: &Program, gives: bool, convention: Convention, arguments: &[Argument], returning: Option<&Returning>, policy: &Policy) -> std::result::Result<Option<ReturningFirst>, String> {
    let number = |first: bool| if first { 1024 } else { 0 };
    let first = convention.returning_is_first;
    if called.returning_is_first != first {
        let place = format!(
            "not supported: {} has the call convention {}, but is called with {}, by which the COBOL system may become corrupt (HRLHLHPDF804, HRLHLHDPF602)",
            called.name,
            number(called.returning_is_first),
            number(first)
        );
        return Err(crate::syntax::refused_point(registry().decide("UCA019", policy), &place));
    }
    if !first {
        return Ok(None);
    }
    let item = match returning {
        Some(Returning::Item(place)) => Some(place),
        _ => None,
    };
    let mut all = Vec::with_capacity(arguments.len() + 1);
    let mut notice = None;
    match (item, gives) {
        (None, false) => return Ok(None),
        (Some(place), true) => all.push(Argument { place: place.clone(), passing: Passing::Reference, end: convention.end, is_copy: false, null: false }),
        (item, _) => {
            let what = match item {
                Some(item) => format!("the CALL has {} after RETURNING, but the PROCEDURE DIVISION which it calls has no RETURNING", item.name),
                None => "its PROCEDURE DIVISION has RETURNING, but the CALL has none".to_string(),
            };
            let place = format!("not supported: {} is called with the call convention 1024, by which the first parameter is always the item of RETURNING (HHMXCHMIXL19): {what}", called.name);
            match registry().decide("UCA018", policy) {
                Decision::Refuse(r) => return Err(r.with(&place)),
                Decision::Accept { notice: n, .. } => notice = Some(n),
            }
            if gives {
                let place = Place { size: 0, kind: Rc::new(Kind::Text), ..crate::lower::hidden("OMITTED", 0, 4) };
                all.push(Argument { place, passing: Passing::Omitted, end: None, is_copy: false, null: false });
            }
        }
    }
    all.extend(arguments.iter().cloned());
    Ok(Some(ReturningFirst { arguments: all, has_item: item.is_some(), notice }))
}

impl ReturningFirst {
    /// What is given back after the CALL, which had `returning`.
    pub fn returning<'a>(&self, returning: Option<&'a Returning>) -> Option<&'a Returning> {
        if self.has_item { Some(&Returning::Nothing) } else { returning }
    }
}

impl Program {
    /// The name of the item of RETURNING of its header, which is its first parameter with the call convention 1024.
    pub fn returned_by_header(&self) -> Option<&str> {
        match &self.returning {
            Some(r) => Some(&r.name),
            None => self.parameters.first().filter(|_| self.returning_is_first && self.has_giving).map(String::as_str),
        }
    }
}

/// Why a program cannot be called by the run-time system, with a CALL in no program: its header has RETURNING with the
/// convention 1024. The point UCA021.
pub fn check_called_by_system(called: &Program, what: &str, policy: &Policy) -> std::result::Result<(), String> {
    if !(called.returning_is_first && called.has_giving) {
        return Ok(());
    }
    let place = format!("not supported: {what} calls {}, which has RETURNING in its header and the call convention 1024 (HHMXCHMIXL19)", called.name);
    Err(crate::syntax::refused_point(registry().decide("UCA021", policy), &place))
}

/// Before the run: the first CALL of a program by a literal which [`returning_first`] refuses, or, with 1024, of a routine
/// which `routine` refuses: the index of the program, the position and why. A CALL of a name in an item or of a pointer is
/// checked when it is executed.
pub fn refused_call(programs: &[Program], routine: &dyn Fn(&str, &Policy) -> Option<String>) -> Option<(usize, Position, String)> {
    let policy = &programs.first()?.unspecified;
    for (i, p) in programs.iter().enumerate() {
        for b in &p.blocks {
            let End::Call { program: Operand::Text(bytes), arguments, returning, convention, .. } = &b.end else { continue };
            // What else is wrong with the name is told when the CALL is executed.
            let Ok(name) = p.name_of_bytes(bytes) else { continue };
            let name = name.trim_matches([' ', '\0']);
            let is_dynamic = !p.calls_statically;
            let found = match find_program(programs, i, name, is_dynamic) {
                Ok(Some(id)) => Some((id, programs[id].has_giving)),
                Ok(None) => match find_entry(programs, name, is_dynamic) {
                    Ok(found) => found.map(|(id, _)| (id, false)),
                    Err(_) => continue,
                },
                Err(_) => continue,
            };
            let refused = match found {
                Some((id, gives)) => returning_first(&programs[id], gives, *convention, arguments, returning.as_ref(), policy).err(),
                None if convention.returning_is_first => routine(name, policy),
                None => None,
            };
            if let Some(text) = refused {
                return Some((i, b.end_position.clone(), text));
            }
        }
    }
    None
}

/// The mnemonic names of CALL-CONVENTION and their numbers, of the program and of those which contain it, whose
/// SPECIAL-NAMES count for it too (HRLHLHPDF205); its own first.
pub(crate) fn conventions_of(model: &sem::Model, id: sem::ProgramId) -> Vec<(String, String)> {
    fn collect(node: &Rc<Tree>, out: &mut Vec<(String, String)>) {
        for c in node.children().iter().filter(|c| c.name().is_some()) {
            if !c.is_node_named("callConvention") {
                collect(c, out);
            } else if let (Some(number), Some(name)) = (c.child_named("integer"), c.child_named("mnemonicName")) {
                out.push((upper(&name), text_of(&number)));
            }
        }
    }
    let mut out = Vec::new();
    for i in std::iter::successors(Some(id), |&i| model.programs[i].parent) {
        if let Some(environment) = below(&model.programs[i].node, "environmentDivision") {
            collect(&environment, &mut out);
        }
    }
    out
}

impl Lowerer<'_> {
    /// Whether the call convention has bit 10, 1024: that of `named`, the mnemonic name in a CALL or a header, or that of
    /// DEFAULTCALLS. Without a value that is the convention which the header of the program names (HRCDRHCDIR2M).
    pub(crate) fn has_returning_first(&self, named: Option<&Rc<Tree>>) -> Result<bool> {
        if !self.is_micro_focus() {
            return named.map_or(Ok(false), |n| unsupported(n));
        }
        let Some(name) = named else {
            return match self.program.settings.default_returning_first {
                Some(first) => Ok(first),
                None => {
                    let header = below(&self.program.node, "procedureDivision").and_then(|d| d.child_named("header"));
                    match header.and_then(|h| h.child_named("mnemonicName")) {
                        Some(name) => self.has_returning_first(Some(&name)),
                        None => Ok(false),
                    }
                }
            };
        };
        let word = upper(name);
        let Some((_, number)) = self.call_conventions.iter().find(|(n, _)| *n == word) else {
            return error(name, format!("{word} is not a mnemonic name of CALL-CONVENTION in the SPECIAL-NAMES paragraph (HRLHLHPDF205, HRLHLHPDF804)"));
        };
        match call_convention_of_micro_focus(number, &self.program.settings.rules) {
            Ok(first) => Ok(first),
            Err(why) => error(name, format!("not supported: CALL-CONVENTION {number} IS {word}, {why}")),
        }
    }

    /// With the call convention 1024: the page on programs of RM/COBOL without DIALECT"RM": "Procedure Division headers that specify a nonnumeric returning or
    /// giving data item are not permitted unless there is a prototype that specifies the RM call-convention (1024)"
    /// (sjz1742952238557; GUID-DE0AF376 in Japanese has 文字データ項目, data items of characters, so pointers and object
    /// references are not meant). A prototype is not taken yet (T0657). With the standard convention the item can be of any class:
    /// the Language Reference has no rule on it (HRLHLHDPF602), but rules for groups (HRLHLHPDF620S007), and a sample returns a
    /// table (GUID-96D1FF11).
    pub(crate) fn check_returned_item(&self, item: &Place, node: &Tree) -> Result<()> {
        let is_other = matches!(&*item.kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_) | Kind::Object);
        if is_other || !self.is_micro_focus() || self.program.settings.mf_dialect == "RM" {
            return Ok(());
        }
        error(
            node,
            format!(
                "not supported: {} after RETURNING in the PROCEDURE DIVISION header, which is not a number: without DIALECT\"RM\" that is not permitted \
                 unless there is a prototype that specifies the call convention 1024 (sjz1742952238557), and prototypes are not supported yet",
                item.name
            ),
        )
    }

    /// Refuses `what`, which the run-time system does, with the call convention 1024: the point UCA021.
    pub(crate) fn no_returning_first<T>(&self, node: &Tree, what: &str) -> Result<T> {
        let place = format!("not supported: {what} with the call convention 1024 (HHMXCHMIXL19)");
        error(node, crate::syntax::refused_point(registry().decide("UCA021", &self.program.settings.rules.unspecified), &place))
    }
}

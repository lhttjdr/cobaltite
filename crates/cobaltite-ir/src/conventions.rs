//! [MF] The call convention of a CALL and of a PROCEDURE DIVISION header (HRLHLHPDF804, HRLHLHDPF602): the one which their
//! mnemonic name of CALL-CONVENTION names (HRLHLHPDF205), or that of DEFAULTCALLS (HRCDRHCDIR2M). Only 0 and 1024 are
//! taken (`cobaltite_rules::options::call_convention_of_micro_focus`). With 1024, bit 10, "The first parameter is always
//! the RETURNING item for the CALL" (HHMXCHMIXL19 of Visual COBOL 11.0, rmz1742952253454 of 12.0): the item of RETURNING
//! or GIVING of the CALL is passed BY REFERENCE before the arguments of USING, to the item of RETURNING of the header, which
//! is the first parameter. That of the CALL can be of any type then, that of the header only with DIALECT"RM" or a prototype
//! in the source with the convention 1024 (sjz1742952238557, see `check_returned_item`). RETURN-CODE of the program which calls
//! stays as it is, as with every GIVING (HRLHLHPDF804).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::call_convention_of_micro_focus;
use cobaltite_rules::unspecified::{registry, Decision, Notice, Policy};
use cobaltite_semantics as sem;

use crate::lower::Lowerer;
use crate::programs::{find_entry, find_program, is_shared_by_as, programs_named};
use crate::syntax::{below, error, unsupported, upper, Result};
use crate::*;
use cobaltite_runtime::programs::By;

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
        (Some(place), true) => all.push(Argument { place: place.clone(), passing: Passing::Reference, end: convention.end, is_copy: false, null: false, below_01: false }),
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
                all.push(Argument { place, passing: Passing::Omitted, end: None, is_copy: false, null: false, below_01: false });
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

/// A CALL, CANCEL or SET ... TO ENTRY with a literal which several programs or entry points have for a name.
pub struct SharedName {
    /// The index of the program which has the statement.
    pub program: usize,
    pub position: Position,
    /// What the run ends with where the statement is executed.
    pub text: String,
    /// AS gives one program the name of another one (HRLHLHPDFX02): refused before the run, see [`refused_calls`].
    pub is_by_as: bool,
    /// Entry points of ENTRY statements have it, and no program.
    pub is_of_entries: bool,
    /// The programs which have it are in others: contained programs of one compilation unit cannot have the same name (HRLHLHPDFX02).
    pub is_contained: bool,
}

/// All of them. Two programs which are not in others cannot have the same name (HRLHLHCLANU008), but two files can each bring
/// their own copy of one: only a statement which names it, and is executed, ends the run.
pub fn shared_names(programs: &[Program]) -> Vec<SharedName> {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        // A name which no program has can be that of an entry point, but not for CANCEL.
        let mut check = |bytes: &[u8], position: &Position, is_dynamic: bool, by: By| {
            // What else is wrong with the name is told when the statement is executed.
            let Ok(name) = p.called_name(bytes) else { return };
            let name = name.as_str();
            let found = find_program(programs, i, by, name, is_dynamic);
            let is_of_entries = by != By::Cancel && matches!(found, Ok(None));
            let text = if is_of_entries { find_entry(programs, i, by, name, is_dynamic).err() } else { found.err() };
            if let Some(text) = text {
                let is_by_as = is_shared_by_as(programs, i, by, name, is_dynamic);
                let is_contained = programs_named(programs, i, by, name, is_dynamic).iter().any(|&j| programs[j].parent.is_some());
                out.push(SharedName { program: i, position: position.clone(), text, is_by_as, is_of_entries, is_contained });
            }
        };
        for b in &p.blocks {
            for (o, position) in &b.operations {
                match o {
                    Operation::Cancel { programs } => {
                        for name in programs {
                            if let Operand::Text(bytes) = name {
                                check(bytes, position, true, By::Cancel);
                            }
                        }
                    }
                    Operation::Point { at: Address::Program(Operand::Text(bytes)), .. } => check(bytes, position, !p.calls_statically, By::Entry),
                    _ => {}
                }
            }
            if let End::Call { program: Operand::Text(bytes), .. } = &b.end {
                check(bytes, &b.end_position, !p.calls_statically, By::Call);
            }
        }
    }
    out
}

/// Before the run: each CALL, CANCEL and SET ... TO ENTRY with a literal which is the name of several programs only by AS
/// ([`SharedName::is_by_as`]); each CALL of a program by a literal which [`returning_first`] refuses, or which is known to give
/// one parameter two storages ([`taken`]), or, with 1024, of a routine which `routine` refuses: the index of the program, the position and why. A name in an item and a pointer are checked
/// when the statement is executed, and so is a name which several programs or entry points have without AS.
pub fn refused_calls(programs: &[Program], routine: &dyn Fn(&str, &Policy) -> Option<String>) -> Vec<(usize, Position, String)> {
    let mut out: Vec<_> = shared_names(programs).into_iter().filter(|s| s.is_by_as).map(|s| (s.program, s.position, s.text)).collect();
    for (i, p) in programs.iter().enumerate() {
        // That of the source file of the CALL.
        let policy = &p.unspecified;
        for b in &p.blocks {
            let End::Call { program: Operand::Text(bytes), arguments, returning, convention, .. } = &b.end else { continue };
            // What else is wrong with the name is told when the CALL is executed.
            let Ok(name) = p.called_name(bytes) else { continue };
            let name = name.as_str();
            let is_dynamic = !p.calls_statically;
            let found = match find_program(programs, i, By::Call, name, is_dynamic) {
                Ok(Some(id)) => Some((id, None, programs[id].has_giving)),
                Ok(None) => match find_entry(programs, i, By::Call, name, is_dynamic) {
                    Ok(found) => found.map(|(id, k)| (id, Some(k), false)),
                    Err(_) => continue,
                },
                Err(_) => continue,
            };
            let refused = match found {
                Some((id, entry, gives)) => match returning_first(&programs[id], gives, *convention, arguments, returning.as_ref(), policy) {
                    // [MF] Two storages for one parameter (UCA066, UCA067). An argument which does not fit its parameter is told by the CALL.
                    Ok(first) => {
                        let arguments = first.as_ref().map_or(arguments.as_slice(), |f| f.arguments.as_slice());
                        crate::taking::known_doubt(taken(p, &programs[id], entry, arguments).ok().flatten())
                    }
                    Err(text) => Some(text),
                },
                None if convention.returning_is_first => routine(name, policy),
                None => None,
            };
            if let Some(text) = refused {
                out.push((i, b.end_position.clone(), text));
            }
        }
    }
    out
}

/// [MF] Before the run: each CALL of MQOPEN, MQPUT or MQPUT1 with a group whose length is not told ([`Program::untold_arguments`])
/// where a program or an entry point of the run has that name, and so gets the whole group: the index of the program, the
/// position and why. What `calls` of a description answers sets items by their names, and needs no length.
pub fn untold_arguments(programs: &[Program]) -> Vec<(usize, Position, String)> {
    let is_given = |i: usize, name: &str| {
        let is_dynamic = !programs[i].calls_statically;
        !matches!(find_program(programs, i, By::Call, name, is_dynamic), Ok(None)) || !matches!(find_entry(programs, i, By::Call, name, is_dynamic), Ok(None))
    };
    let of = |i: usize| programs[i].untold_arguments.iter().filter(move |(name, ..)| is_given(i, name)).map(move |(_, position, text)| (i, position.clone(), text.clone()));
    (0..programs.len()).flat_map(of).collect()
}

pub(crate) use sem::prototypes::conventions_of;

impl Lowerer<'_> {
    /// Whether the call convention has bit 10, 1024: that of `named`, the mnemonic name in a CALL or a header, or that of
    /// DEFAULTCALLS where `at` is, the CALL or the header. Without a value that is the convention which the header of the program names (HRCDRHCDIR2M).
    pub(crate) fn has_returning_first(&self, named: Option<&Rc<Tree>>, at: &Tree) -> Result<bool> {
        if !self.dialect().call_conventions {
            return named.map_or(Ok(false), |n| unsupported(n));
        }
        let Some(name) = named else {
            return match self.program.settings_at(at).default_returning_first {
                Some(first) => Ok(first),
                None => {
                    let header = below(&self.program.node, "procedureDivision").and_then(|d| d.child_named("header"));
                    match header.and_then(|h| h.child_named("mnemonicName")) {
                        Some(name) => self.has_returning_first(Some(&name), at),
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
    /// references are not meant). The page does not tell the kind of the prototype, so one with IS EXTERNAL and one with IS
    /// PROTOTYPE both count (`Program::has_first_prototype`). With the standard convention the item can be of any class:
    /// the Language Reference has no rule on it (HRLHLHDPF602), but rules for groups (HRLHLHPDF620S007), and a sample returns a
    /// table (GUID-96D1FF11).
    pub(crate) fn check_returned_item(&self, item: &Place, node: &Tree) -> Result<()> {
        let is_other = matches!(&*item.kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_) | Kind::Object);
        if is_other || !self.dialect().call_conventions || self.program.settings.mf_dialect == "RM" || self.program.has_first_prototype {
            return Ok(());
        }
        error(
            node,
            format!(
                "{} after RETURNING in the PROCEDURE DIVISION header, which is not a number: without DIALECT\"RM\" that is not permitted unless there \
                 is a prototype that specifies the call convention 1024 (sjz1742952238557), and this source has none of {}",
                item.name, self.program.name
            ),
        )
    }

    /// Refuses `what`, which the run-time system does, with the call convention 1024: the point UCA021.
    pub(crate) fn no_returning_first<T>(&self, node: &Tree, what: &str) -> Result<T> {
        let place = format!("not supported: {what} with the call convention 1024 (HHMXCHMIXL19)");
        error(node, crate::syntax::refused_point(registry().decide("UCA021", &self.program.settings.rules.unspecified), &place))
    }
}

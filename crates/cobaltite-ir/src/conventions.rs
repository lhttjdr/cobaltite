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
use crate::programs::{called, can_find, named_by, program_addresses, find_entry, find_program, findings, is_extension, is_shared_by_as, programs_named};
use crate::syntax::{below, error, unsupported, upper, Result};
use crate::*;
use cobaltite_runtime::letters::{Finding, Reading, Wanted};
use cobaltite_runtime::programs::{several_programs, By};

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
        (Some(place), true) => all.push(Argument { length: ArgumentLength::OfPlace, place: place.clone(), passing: Passing::Reference, end: convention.end, is_copy: false, null: false, below_01: false  }),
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
                all.push(Argument { length: ArgumentLength::OfPlace, place, passing: Passing::Omitted, end: None, is_copy: false, null: false, below_01: false  });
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
    if let Some(p) = called.any_lengths.first() {
        let name = called.parameter_name(p.number);
        return Err(format!(
            "not supported: {what} calls {}, whose parameter {name} has ANY LENGTH, which is only for a CALL from COBOL (HRLHLHPDF403)",
            called.name
        ));
    }
    if !(called.returning_is_first && called.has_giving) {
        return Ok(());
    }
    let place = format!("not supported: {what} calls {}, which has RETURNING in its header and the call convention 1024 (HHMXCHMIXL19)", called.name);
    Err(crate::syntax::refused_point(registry().decide("UCA021", policy), &place))
}

/// A CALL, CHAIN, CANCEL or SET ... TO ENTRY with a literal which several programs or entry points have for a name.
pub struct SharedName {
    /// The index of the program which has the statement.
    pub program: usize,
    pub position: Position,
    /// What the run ends with where the statement is executed.
    pub text: String,
    /// AS gives one program the name of another one (HRLHLHPDFX02): refused before the run, see [`refused_calls`]. Not of a CHAIN, which ends
    /// only a run that gets to it.
    pub is_by_as: bool,
    /// Entry points of ENTRY statements have it, and no program.
    pub is_of_entries: bool,
    /// The programs which have it are in others: contained programs of one compilation unit cannot have the same name (HRLHLHPDFX02).
    pub is_contained: bool,
}

/// All of them. Two programs which are not in others cannot have the same name (HRLHLHCLANU008), but two files can each bring
/// their own copy of one: only a statement which names it, and is executed, ends the run.
///
/// `answers`: whether something else than a program can answer a CALL of the name in some run (`can_answer` of cobaltite-description).
/// `is_routine`: whether it is the name of a routine of the run-time system (`services::is_routine` there), before which no file comes.
pub fn shared_names(programs: &[Program], answers: &dyn Fn(&Program, &str) -> bool, is_routine: &dyn Fn(&str) -> bool) -> Vec<SharedName> {
    let answers = |p: &Program, name: &str| is_extension(programs, name) || answers(p, name);
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        // A name which no program has can be that of an entry point, but not for CANCEL.
        let mut check = |bytes: &[u8], position: &Position, is_dynamic: bool, by: By, has_phrase: bool| {
            // What else is wrong with the name is told when the statement is executed.
            let Ok(name) = p.called_name(bytes) else { return };
            let name = name.as_str();
            // Where the readings of a name without quotation marks do not agree, the statement is the point UCA082 or goes by the one settled
            // (`open_letters`); but a CALL which finds several programs or nothing ends the run by both.
            match &findings(programs, i, &Wanted { name, in_capitals: None, by, is_dynamic })[..] {
                // [MF] Two files with the name, which nothing else has (`by_file` of cobaltite-runtime).
                [Finding::Nothing] if by == By::Call => {
                    if !answers(p, name) && called(programs, i, &Wanted { name, in_capitals: None, by, is_dynamic }, is_routine) == [Finding::SeveralPrograms] {
                        out.push(SharedName { program: i, position: position.clone(), text: several_programs(name), is_by_as: false, is_of_entries: false, is_contained: false });
                    }
                    return;
                }
                [_] => {}
                all if by == By::Call && !has_phrase && !answers(p, name) && all.iter().all(|f| matches!(f, Finding::Nothing | Finding::SeveralPrograms)) => {
                    let text = several_programs(name);
                    out.push(SharedName { program: i, position: position.clone(), text, is_by_as: false, is_of_entries: false, is_contained: false });
                    return;
                }
                _ => return,
            }
            let found = find_program(programs, i, by, name, is_dynamic, Reading::AsWritten);
            let is_of_entries = by != By::Cancel && matches!(found, Ok(None));
            let text = if is_of_entries { find_entry(programs, i, by, name, is_dynamic).err() } else { found.err() };
            if let Some(text) = text {
                let is_by_as = by != By::Chain && is_shared_by_as(programs, i, by, name, is_dynamic);
                let is_contained = programs_named(programs, i, by, name, is_dynamic).iter().any(|&j| programs[j].parent.is_some());
                out.push(SharedName { program: i, position: position.clone(), text, is_by_as, is_of_entries, is_contained });
            }
        };
        for b in &p.blocks {
            for (o, position) in &b.operations {
                if let Operation::Cancel { programs } = o {
                    for name in programs {
                        if let Operand::Text(bytes) = name {
                            check(bytes, position, true, By::Cancel, false);
                        }
                    }
                }
            }
            if let End::Call { program: Operand::Text(bytes), otherwise, .. } = &b.end {
                check(bytes, &b.end_position, !p.calls_statically, By::Call, otherwise.is_some());
            }
            if let End::Chain { program: Operand::Text(bytes), otherwise, .. } = &b.end {
                check(bytes, &b.end_position, !p.calls_statically, By::Chain, otherwise.is_some());
            }
        }
        for (address, position) in program_addresses(p) {
            if let Some((Operand::Text(bytes), by, _)) = named_by(address) {
                check(bytes, position, !p.calls_statically, by, false);
            }
        }
    }
    out
}

/// [MF] The statements with a literal which can end the run with the point UCA082, as the readings of a name without quotation marks do not
/// agree: the index of the program, the position and the text. Not where the policy of the file accepts it. Whether one of them ends the run
/// only the run knows: a CALL before it can have settled the reading. `answers`: as for [`shared_names`].
pub fn open_letters(programs: &[Program], answers: &dyn Fn(&Program, &str) -> bool) -> Vec<(usize, Position, String)> {
    use cobaltite_runtime::letters::{self, Doubt, Goes};
    let mut out = Vec::new();
    // The programs which a statement can have entered before a CANCEL: the first one, and those which a CALL or a pointer names.
    let is_by_item = programs.iter().flat_map(|p| &p.blocks).any(|b| matches!(&b.end, End::Call { program: Operand::Item(_), .. }));
    let mut named = vec![0];
    for (i, p) in programs.iter().enumerate() {
        let mut name = |operand: &Operand, by: By| {
            let Operand::Text(bytes) = operand else { return };
            let Ok(name) = p.called_name(bytes) else { return };
            let found = findings(programs, i, &Wanted { name: &name, in_capitals: None, by, is_dynamic: !p.calls_statically });
            named.extend(found.into_iter().filter_map(|f| if let Finding::Program(id) = f { Some(id) } else { None }));
        };
        for b in &p.blocks {
            if let End::Call { program, .. } = &b.end {
                name(program, By::Call);
            }
        }
        program_addresses(p).into_iter().filter_map(|(address, _)| named_by(address)).for_each(|(operand, by, _)| name(operand, by));
    }
    for (i, p) in programs.iter().enumerate().filter(|(_, p)| !letters::is_accepted(&p.unspecified)) {
        let mut check = |operand: &Operand, by: By, has_phrase: bool, call: Option<&CallLetters>, position: &Position| {
            let Operand::Text(bytes) = operand else { return };
            let Ok(name) = p.called_name(bytes) else { return };
            if cobaltite_rules::libraries::is_before_programs(p.library, &name) {
                return;
            }
            let in_capitals = call.and_then(|c| c.name_in_capitals.as_ref());
            let wanted = Wanted { name: &name, in_capitals, by, is_dynamic: by == By::Cancel || !p.calls_statically };
            let (mut doubt, mut prototype) = (None, None);
            match letters::look(programs, &p.rules, i, &wanted, None) {
                Err(why) => doubt = Some(why),
                Ok(look) => {
                    let answers = is_extension(programs, &name) || answers(p, &name);
                    let is_entered = |id: usize| is_by_item || named.contains(&id);
                    if let Goes::Point(why) = letters::judge(&look, by, has_phrase || answers, is_entered, &mut None) {
                        doubt = Some(why);
                    } else if let Some(of) = call.and_then(|c| c.prototype.as_ref()).filter(|_| look.agrees() && look.written != Finding::Nothing) {
                        doubt = Some(Doubt::Prototype(of.counts));
                        prototype = Some((&*of.name, &of.in_capitals));
                    }
                }
            }
            if let Some(doubt) = doubt {
                out.push((i, position.clone(), letters::text(programs, &p.rules, i, &wanted, doubt, prototype)));
            }
        };
        for b in &p.blocks {
            for (o, position) in &b.operations {
                if let Operation::Cancel { programs } = o {
                    programs.iter().for_each(|name| check(name, By::Cancel, true, None, position));
                }
            }
            if let End::Call { program, otherwise, letters, .. } = &b.end {
                check(program, By::Call, otherwise.is_some(), letters.as_deref(), &b.end_position);
            }
        }
        for (address, position) in program_addresses(p) {
            if let Some((name, by, _)) = named_by(address) {
                check(name, by, true, None, position);
            }
        }
    }
    // A statement which is lowered more than once is told once.
    let mut seen = std::collections::HashSet::new();
    out.retain(|(i, at, text)| seen.insert((*i, format!("{at:?}"), text.clone())));
    out
}

/// Before the run: each CALL, CANCEL and SET ... TO ENTRY with a literal which is the name of several programs only by AS
/// ([`SharedName::is_by_as`]); each CALL of a program by a literal which [`returning_first`] refuses, or which is known to give
/// one parameter two storages ([`taken`]), or, with 1024, of a routine which `routine` refuses: the index of the program, the position and why. A name in an item and a pointer are checked
/// when the statement is executed, and so is a name which several programs or entry points have without AS. `answers`, `is_routine`: as for [`shared_names`].
pub fn refused_calls(programs: &[Program], routine: &dyn Fn(&str, &Policy) -> Option<String>, answers: &dyn Fn(&Program, &str) -> bool, is_routine: &dyn Fn(&str) -> bool) -> Vec<(usize, Position, String)> {
    let mut out: Vec<_> = shared_names(programs, answers, is_routine).into_iter().filter(|s| s.is_by_as).map(|s| (s.program, s.position, s.text)).collect();
    for (i, p) in programs.iter().enumerate() {
        // That of the source file of the CALL.
        let policy = &p.unspecified;
        for b in &p.blocks {
            // [MF] A reference to a function of the user which gives two storages to a parameter and its returning item (UCA067).
            if let End::Activate { function, arguments, .. } = &b.end {
                if let Some(id) = crate::programs::function_named(programs, i, function) {
                    // As for a CALL: an error of `taken` is not refused here (the header gates of a function refuse a name twice,
                    // BY VALUE and ANY LENGTH before); before the run only `known_doubt` and `not_told_for` are refused.
                    let mapped = crate::taking::taken(p, &programs[id], None, arguments);
                    let refused = if let Some(text) = crate::taking::known_doubt(mapped.clone().ok().flatten()) {
                        Some(text)
                    } else {
                        let given: Vec<Argument> = match mapped {
                            Ok(Some(t)) => t.arguments,
                            _ => arguments.clone(),
                        };
                        (0..given.len()).find_map(|k| crate::not_told_for(&programs[id], k, &given[k]))
                    };
                    if let Some(text) = refused {
                        out.push((i, b.end_position.clone(), text));
                    }
                }
                continue;
            }
            let End::Call { program: Operand::Text(bytes), arguments, returning, convention, otherwise, letters, .. } = &b.end else { continue };
            // What else is wrong with the name is told when the CALL is executed.
            let Ok(name) = p.called_name(bytes) else { continue };
            let name = name.as_str();
            let is_dynamic = !p.calls_statically;
            let refused_for = |id: usize, entry: Option<usize>, gives: bool| match returning_first(&programs[id], gives, *convention, arguments, returning.as_ref(), policy) {
                // [MF] Two storages for one parameter (UCA066, UCA067), or an argument whose length is not told for ANY LENGTH.
                // An argument which does not fit its parameter is told by the CALL.
                Ok(first) => {
                    let given = first.as_ref().map_or(arguments.as_slice(), |f| f.arguments.as_slice());
                    let mapped = taken(p, &programs[id], entry, given);
                    if let Some(text) = crate::taking::known_doubt(mapped.clone().ok().flatten()) {
                        return Some(text);
                    }
                    let mapped: Vec<Argument> = match mapped {
                        Ok(Some(t)) => t.arguments,
                        _ => given.to_vec(),
                    };
                    (0..mapped.len()).find_map(|i| crate::not_told_for(&programs[id], i, &mapped[i]))
                }
                Err(text) => Some(text),
            };
            let refused_by = |finding: &Finding| match *finding {
                Finding::Program(id) => refused_for(id, None, programs[id].has_giving),
                Finding::Entry(id, k) => refused_for(id, Some(k), false),
                Finding::Nothing if convention.returning_is_first => routine(name, policy),
                Finding::Nothing | Finding::SeveralPrograms | Finding::SeveralEntries => None,
            };
            let in_capitals = letters.as_ref().and_then(|l| l.name_in_capitals.as_ref());
            let refused = match &findings(programs, i, &Wanted { name, in_capitals, by: By::Call, is_dynamic })[..] {
                [one] => refused_by(one),
                // The readings of a name without quotation marks do not agree (UCA082): refused before the run only if no reading lets it go on.
                // The CALL is checked again when it is executed, for the program which is called then.
                all => {
                    let texts: Vec<Option<String>> = all.iter().map(|f| match f {
                        Finding::Nothing if otherwise.is_none() && !is_extension(programs, name) && !answers(p, name) => Some(String::new()),
                        f => refused_by(f),
                    }).collect();
                    let is_certain = texts.iter().all(Option::is_some);
                    texts.into_iter().flatten().find(|t| is_certain && !t.is_empty())
                }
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
        can_find(programs, i, By::Call, (name, None), is_dynamic)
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

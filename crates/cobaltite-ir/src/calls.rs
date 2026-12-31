//! Parameters, CALL and CANCEL.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::of_dialect::{CallProgram, Chain};
use cobaltite_rules::ByValue;
use cobaltite_runtime::{Decimal, Floating, Number, Repr};
use cobaltite_semantics::{Definition, ItemId, Outcome, Section, Target};

use crate::length::Length;
use crate::lower::{Lowerer, NamedProgram};
use crate::operands::{address_untold, Value};
use crate::pointers::pointer_in;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, only, parts, text_of, unsupported, upper, Result};
use crate::*;

/// What is in the header of the procedure division.
#[derive(Default)]
pub(crate) struct Header {
    pub parameters: Vec<ItemId>,
    /// Each name after USING in its order, and whether it is BY VALUE: one can be there twice.
    pub names: Vec<(ItemId, bool)>,
    /// See [`Program::copied_parameters`].
    pub copied: Vec<CopiedParameter>,
    pub returning: Option<ItemId>,
    /// See [`Program::has_giving`].
    pub has_giving: bool,
    /// See [`Program::returning_is_first`].
    pub returning_is_first: bool,
}

/// How the arguments of a phrase are passed.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum By {
    Reference,
    Content,
    Value,
}

pub use cobaltite_runtime::is_little;

/// What a program which is called gets for an argument, by its header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passed {
    /// The storage of the argument.
    AsIs,
    /// The first `size` bytes of the copy which was made BY VALUE, after their order was turned
    /// around if `reverses`.
    Value { size: usize, reverses: bool },
}

/// How the program `called` gets the argument `a` for its parameter `i`, or why it cannot get it.
/// `rule` is the [`ByValue`] of the program which calls; `values` is [`Program::by_value`], or that of [`taken`](crate::taken);
/// `has_storage`: the argument is not OMITTED, nor without storage.
pub fn passed(rule: ByValue, called: &Program, values: &[Option<Place>], i: usize, a: &Argument, has_storage: bool) -> std::result::Result<Passed, String> {
    passed_as(rule, called, i, values.get(i).map(Option::as_ref), a, has_storage)
}

/// The same with what the parameter is: `wanted` is `None` for an argument which no parameter takes.
pub(crate) fn passed_as(rule: ByValue, called: &Program, i: usize, wanted: Option<Option<&Place>>, a: &Argument, has_storage: bool) -> std::result::Result<Passed, String> {
    if has_storage {
        if let Some(text) = not_told_for(called, i, a) {
            return Err(text);
        }
    }
    let text = |how: &str, wants: &str| Err(format!("{} is passed {how}, but {} has the parameter {} {wants}", a.place.name, called.name, called.parameter_name(i)));
    match (&a.passing, wanted) {
        (Passing::Value(_), Some(Some(to))) if has_storage => by_value(rule, a, to),
        (Passing::Value(_), Some(None)) => text("BY VALUE", "BY REFERENCE"),
        (Passing::Reference, Some(Some(_))) => text("BY REFERENCE or BY CONTENT", "BY VALUE"),
        // One BY VALUE gets 0 for OMITTED after BY VALUE, see [`omitted_value`].
        (Passing::Omitted, Some(Some(_))) if !a.is_copy => text("as nothing", "BY VALUE"),
        _ => Ok(Passed::AsIs),
    }
}

/// [MF] What the parameter `i` of `called` gets for OMITTED after BY VALUE, if it is a parameter BY VALUE: 0 BY VALUE, which
/// the place of the argument has (HRLHLHPDF804). One BY REFERENCE gets a null address, as for any OMITTED.
pub fn omitted_value(values: &[Option<Place>], i: usize, a: &Argument) -> Option<Argument> {
    let is_value = matches!(a.passing, Passing::Omitted) && a.is_copy && matches!(values.get(i), Some(Some(_)));
    is_value.then(|| Argument { passing: Passing::Value(Operand::Number(Decimal::new(0, 0), 1)), ..a.clone() })
}

/// A copy BY VALUE in `from` for the parameter `to`: its bytes are in the other order if one
/// of the two binary numbers has the first byte last, and the other not.
fn by_value(rule: ByValue, a: &Argument, to: &Place) -> std::result::Result<Passed, String> {
    let from = &a.place;
    let is_shorter = rule == ByValue::Integers && to.size < from.size;
    let is_area = rule == ByValue::SystemArea;
    let has_order = match (&*from.kind, &*to.kind) {
        // For Micro Focus binary numbers are described in the same way but for their usage,
        // others in the same way (HRLHLHPDF804). A literal is COMP-5 without a picture, which
        // any binary parameter of its size can have.
        (Kind::Number(x), Kind::Number(y)) if is_area => match (is_little(x).zip(is_little(y)), &a.passing) {
            (Some((p, q)), Passing::Value(Operand::Number(..))) => Some(p == q),
            (Some((p, q)), _) => (x.digits == y.digits && x.scale == y.scale && x.signed == y.signed).then_some(p == q),
            (None, _) => (x == y).then_some(true),
        },
        (x, y) if is_area => (x == y).then_some(true),
        (Kind::Number(a), Kind::Number(b)) => is_little(a).zip(is_little(b)).map(|(a, b)| a == b),
        (Kind::Text, Kind::Text | Kind::RightText) | (Kind::National, Kind::National | Kind::RightNational) => Some(true),
        (Kind::Floating(a), Kind::Floating(b)) => (a == b).then_some(true),
        (Kind::ExternalFloat(a), Kind::ExternalFloat(b)) => (a == b).then_some(true),
        (Kind::Pointer(a), Kind::Pointer(b)) => (a == b).then_some(true),
        (Kind::Object, Kind::Object) => Some(true),
        _ => None,
    };
    let Some(has_order) = has_order.filter(|_| to.size == from.size || is_shorter) else {
        return Err(format!("{} is passed BY VALUE, but is not described as the parameter {}", from.name, to.name));
    };
    // With one byte there is no order.
    Ok(Passed::Value { size: to.size, reverses: !has_order && !is_shorter })
}

/// The arguments which `called` gets, with [`ByValue::GivingByReference`] as `rule`: those of
/// USING, and where the header of `called` has GIVING the item of GIVING of the CALL, BY
/// REFERENCE, or OMITTED if the CALL has none; arguments of USING which it lacks are OMITTED
/// before that. If the header has no GIVING, that of the CALL is left out, and its item is not
/// changed (Language Reference Manual of RM/COBOL 12, pp. 190-191, 283). With other rules the
/// arguments as they are.
pub fn with_giving(rule: ByValue, called: &Program, arguments: &[Argument], returning: Option<&Returning>) -> std::result::Result<Vec<Argument>, String> {
    if rule != ByValue::GivingByReference || !called.has_giving {
        return Ok(arguments.to_vec());
    }
    let using = called.parameters.len() - 1;
    if arguments.len() > using {
        return Err(format!("{} is called with {} arguments, but has {using} parameters before GIVING", called.name, arguments.len()));
    }
    let omitted = || {
        let place = Place { size: 0, kind: Rc::new(Kind::Text), ..crate::lower::hidden("OMITTED", 0, 4) };
        Argument { length: ArgumentLength::OfPlace, place, passing: Passing::Omitted, end: None, is_copy: false, null: false, below_01: false }
    };
    let mut out = arguments.to_vec();
    out.resize_with(using, omitted);
    out.push(match returning {
        Some(Returning::Item(place)) => Argument { length: ArgumentLength::OfPlace, place: place.clone(), passing: Passing::Reference, end: None, is_copy: false, null: false, below_01: false },
        _ => omitted(),
    });
    Ok(out)
}

/// The system area of a program of Micro Focus as a number: COMP-5 with a sign, of the size of
/// the area. So it gets the RETURN-CODE of a program which does not give anything else, and so
/// the program which called gets it in its own RETURN-CODE (HRLHLHPDF804, HRLHLHPDF907).
pub fn system_area(program: &Program) -> std::result::Result<(usize, Number), String> {
    let (size, digits) = match program.system_area {
        Some(4) => (4, 10),
        Some(8) => (8, 19),
        Some(size) => return Err(format!("not supported: a system area of {size} bytes")),
        None => return Err(format!("the size of the system area of {} is not known, as that of addresses is not", program.name)),
    };
    Ok((size, Number { repr: Repr::Native { is_little: program.rules.is_little_endian }, ..Number::counter(digits) }))
}

/// [MF] With NOPARAMCOUNTCHECK a program has to be called with all the parameters of its USING (HRCDRHCDIR51):
/// a CALL with fewer arguments is refused when it happens. `entry`: the entry point which is called, with its own USING.
pub fn check_parameter_count(called: &Program, entry: Option<usize>, arguments: usize) -> std::result::Result<(), String> {
    let wanted = match entry {
        Some(k) => called.entries[k].takes.numbers.len(),
        None => called.parameters.len().max(called.takes.numbers.len()),
    };
    if called.checks_parameter_count || arguments >= wanted {
        return Ok(());
    }
    // With the call convention 1024 the item of RETURNING, which is not of USING, is the first of both.
    let first = usize::from(entry.is_none() && called.returning_is_first && called.has_giving);
    let (parameters, arguments) = (wanted - first, arguments.saturating_sub(first));
    Err(format!(
        "not supported: {} is called with {arguments} of the {parameters} parameters of its USING, which it needs all of with \
         NOPARAMCOUNTCHECK (HRCDRHCDIR51)",
        called.name
    ))
}

/// [MF] A main program with a LINKAGE SECTION needs PARAMCOUNTCHECK (HRCDRHCDIR51). With NOPARAMCOUNTCHECK such a run
/// is refused before it starts, but only where parameters of its USING get no storage: `given` is how many got it, from
/// COMMAND-LINE-LINKAGE or `parm` and `parameters` of the description of the input. Items of the LINKAGE SECTION
/// which are not parameters get their addresses by SET, as in any program; the EIB and the COMMAREA of a program for
/// CICS are given by the run.
pub fn check_main_program(program: &Program, given: usize) -> std::result::Result<(), String> {
    let missing = program.parameters.len().saturating_sub(given);
    if program.checks_parameter_count || missing == 0 || program.cics.is_some() {
        return Ok(());
    }
    Err(format!(
        "not supported: {} as the main program, as {missing} of the {} parameters of its USING get no storage, which needs \
         PARAMCOUNTCHECK, not NOPARAMCOUNTCHECK (HRCDRHCDIR51)",
        program.name,
        program.parameters.len()
    ))
}

/// For Micro Focus the RETURN-CODE of a program which calls one without RETURNING gets what that
/// one leaves in the system area. If the two have RETURN-CODE of other sizes (RTNCODE-SIZE), some
/// of its bytes are undefined, or lost, by the size of each and the system (HRCDRHCDIR5S).
/// A program of another dialect has no system area, so the CALL is refused with the words of [`check_returning`].
pub fn check_return_codes(caller: &Program, called: &Program, returning: Option<&Returning>) -> std::result::Result<(), String> {
    let gets_area = caller.rules.by_value == ByValue::SystemArea && returning.is_none() && called.returning.is_none();
    if gets_area && called.rules.by_value != ByValue::SystemArea {
        system_area(called)?;
    }
    let (size, other) = (caller.return_code.size, called.return_code.size);
    // "S9(18) COMP" of the program which is called for one of 4 bytes: its low bytes come back (HRCDRHCDIR5S).
    let gets_low_bytes = caller.system_area == Some(8) && size == 4 && other == 8;
    if gets_area && size != other && !gets_low_bytes {
        let why = "as some of its bytes are then undefined or lost (RTNCODE-SIZE)";
        return Err(format!("not supported: {} calls {}, whose RETURN-CODE has {other} bytes and its own {size}, {why}", caller.name, called.name));
    }
    Ok(())
}

/// Whether two places have numbers of one description, byte order and size included, so that the bytes of one are the number in the other.
/// RETURN-CODE is `S9(4) BINARY` for IBM (Enterprise COBOL 6.4 Language Reference, p. 24) and `S9(9) COMP-5` for GnuCOBOL: between two
/// which are not alike the number goes by a MOVE.
pub fn is_same_number(from: &Place, to: &Place) -> bool {
    from.size == to.size && from.kind == to.kind
}

/// Why RETURN-CODE of `caller`, which called `called` without RETURNING, cannot get the item of RETURNING in the header of `called`: it has
/// another size. `None` if it has the same one, or if there is no such item. `given`: the bytes which it has now, as OCCURS DEPENDING ON can
/// make it shorter than its description.
pub fn refused_returning_item(caller: &Program, called: &Program, given: usize) -> Option<String> {
    let (item, size) = (called.returning.as_ref()?, caller.return_code.size);
    (given != size).then(|| {
        format!(
            "not supported: {} has RETURNING in its header, and is called without it: {1} has {given} bytes, and RETURN-CODE has {size}. Give the CALL \
             the phrase RETURNING, with a numeric item described as {1}, or with PIC 9 of its length where {1} has digits as characters",
            called.name, item.name
        )
    })
}

/// Whether it is the special register RETURN-CODE. In the system area of Micro Focus it is COMP-5 (HRLHLHPDF907), whatever
/// RTNCODE-TYPE makes of the register itself.
pub fn is_register_code(p: &Place) -> bool {
    p.item.is_none() && p.part.is_none() && p.name == "RETURN-CODE"
}

/// Both programs need RETURNING, with the same description. For GnuCOBOL programs do not have
/// it, and give their RETURN-CODE. For Micro Focus a program without it gives what is in the
/// system area, which has the size of an address, to an item of the same size (HRLHLHPDF804).
/// Whether that item also has the type and usage of what is given back is only known when the
/// program comes back: see [`is_of_type`].
/// `rule` is the [`ByValue`] of the program which calls, and `length` the bytes of the item where they are only known when the program is
/// executed: see [`Place::known_size`].
pub fn check_returning(rule: ByValue, called: &Program, returning: Option<&Returning>, length: Option<usize>) -> std::result::Result<(), String> {
    let name = &called.name;
    let Some(size) = given_size(rule, called)? else {
        return match (rule, returning) {
            (ByValue::AsDescribed | ByValue::SystemArea, Some(_)) => Err(format!("{name} is called with RETURNING, but does not have it")),
            // GIVING is an argument, which either program may leave out: see `with_giving`.
            _ => Ok(()),
        };
    };
    let own = |to: &Place| length.unwrap_or_else(|| returned_size(to));
    if rule == ByValue::SystemArea && called.returning.is_none() {
        return match returning {
            Some(Returning::Item(to)) if own(to) != size && !can_take_less(called, to, size) => Err(not_of_size(rule, called, to, own(to))),
            _ => Ok(()),
        };
    }
    match (returning, &called.returning) {
        (Some(Returning::Item(to)), Some(from)) if own(to) != size || to.kind != from.kind => Err(not_of_size(rule, called, to, own(to))),
        (Some(_), None) => Err(format!("{name} is called with RETURNING, but does not have it")),
        (None, Some(_)) => Err(format!("{name} has RETURNING, but is called without it")),
        _ => Ok(()),
    }
}

/// How many bytes a program gives back to a CALL with RETURNING or GIVING, or a method to INVOKE: those of its item of RETURNING, or for Micro
/// Focus those of the system area. None if it gives nothing, or by the rules of the dialect what a MOVE makes fit.
pub fn given_size(rule: ByValue, called: &Program) -> std::result::Result<Option<usize>, String> {
    Ok(match (rule, &called.returning) {
        (ByValue::Integers | ByValue::GivingByReference, _) => None,
        (_, Some(from)) => Some(from.size),
        (ByValue::SystemArea, None) => Some(system_area(called)?.0),
        (ByValue::AsDescribed, None) => None,
    })
}

/// Why the item after RETURNING or GIVING cannot take what the program gives back: its size `own`, or its description, is another one.
/// Compiled programs and Java, which know the size only when they are executed, give a mark for it.
pub fn not_of_size(rule: ByValue, called: &Program, to: &Place, own: impl std::fmt::Display) -> String {
    match (&called.returning, given_size(rule, called)) {
        (None, Ok(Some(size))) => format!("{} gives back {size} bytes, but {} after RETURNING has {own}", called.name, to.name),
        (Some(from), _) => format!("{} gives back {}, which is not described as {}", called.name, from.name, to.name),
        (None, _) => format!("{} is called with RETURNING, but does not have it", called.name),
    }
}

/// [MF] The refusal UCA022 of an item after RETURNING of a CALL which is not a number and is longer than the system area, which has `size`
/// bytes. `own`: as for [`not_of_size`].
pub fn beyond_system_area(to: &str, own: impl std::fmt::Display, size: usize, unspecified: &cobaltite_rules::unspecified::Policy) -> String {
    let place = format!("not supported: {to} after RETURNING, which is not a number and has {own} bytes, more than the {size} of the system area in which it comes back (HRLHLHPDF804, HRLHLHDPF602)");
    crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UCA022", unspecified), &place)
}

/// The bytes which the item after RETURNING or GIVING of a CALL or INVOKE takes: those of the part with reference modification. One whose
/// length is only known when the program is executed ([`Place::known_size`]) is asked for then.
pub fn returned_size(to: &Place) -> usize {
    to.known_size().unwrap_or(to.size)
}

/// Where the record ends which the item after RETURNING or GIVING is in, from the start of its area on: the program which is called can go
/// that far, as for [`Argument::end`]. `caller` has the area. `None` for parameters and what has an address, which know it themselves.
pub fn end_of_returned(caller: &Program, to: &Place) -> Option<usize> {
    match to.area {
        Area::Own | Area::Outer(_) => caller.records.iter().find(|r| r.contains(&to.address)).map(|r| r.end),
        Area::External(n) => Some(caller.externals[n.own].size),
        _ => None,
    }
}

/// Whether the subscripts of the item after RETURNING or GIVING of a CALL count as they are before the program is called, whatever that does
/// to them, and where its reference modification starts: for Micro Focus. "Unless otherwise specified by the rules for a statement, any
/// subscripting and reference modification are evaluated only once as the first operation of the execution of that statement" (ANSI
/// X3.23-1985, 4.3.8, page IV-18), and HRLHLHPDF804 has no other rule.
///
/// IBM has one: the item gets the value by the rules of MOVE or SET (Enterprise COBOL 6.4 Language Reference, page 323), and "any length
/// evaluation, subscripting, or reference-modification associated with a receiving field is evaluated immediately before the data is moved
/// into that receiving field" (page 401; page 442 for SET): when the program has come back. cobc 3.2 does so too (measured).
///
/// The page of ANSI names nothing else. So all the rest is found when the program has come back, for every dialect: the address of an item
/// of the LINKAGE SECTION, and what an OCCURS DEPENDING ON leaves out of the item (`cut`) or before it (`slides`).
pub fn holds_returning_subscripts(rules: &crate::Rules) -> bool {
    rules.by_value == ByValue::SystemArea
}

/// For Micro Focus the item after GIVING or RETURNING of a CALL has to have the type and usage
/// which the way the program gave back its value implies (HRLHLHPDF804): `given` is the system
/// area as GIVING of GOBACK or EXIT PROGRAM left it, or the RETURN-CODE, which is COMP-5
/// (HRLHLHPDF907). Of numbers only the usage counts; COMP-5 and COMP-X are told apart by the
/// order of their bytes, so not on a machine which has the highest byte first.
pub fn is_of_type(given: &Kind, to: &Kind, is_little_endian: bool) -> bool {
    #[derive(PartialEq)]
    enum Usage {
        Display,
        National,
        Packed,
        UnsignedPacked,
        Decimal,
        Binary,
        Comp5,
        CompX,
    }
    let usage = |n: &Number| match n.repr {
        Repr::Zoned(_) => Usage::Display,
        Repr::National(_) => Usage::National,
        Repr::Packed => Usage::Packed,
        Repr::UnsignedPacked => Usage::UnsignedPacked,
        Repr::Decimal => Usage::Decimal,
        Repr::Binary | Repr::WholeBinary => Usage::Binary,
        Repr::Native { .. } | Repr::Integer { .. } => Usage::Comp5,
        Repr::Wrapped { is_little } if is_little == is_little_endian => Usage::Comp5,
        Repr::Wrapped { .. } => Usage::CompX,
    };
    match (given, to) {
        (Kind::Number(a), Kind::Number(b)) => usage(a) == usage(b),
        (Kind::Text | Kind::RightText, Kind::Text | Kind::RightText) => true,
        (Kind::National | Kind::RightNational, Kind::National | Kind::RightNational) => true,
        (Kind::Floating(a), Kind::Floating(b)) => a == b,
        (Kind::ExternalFloat(a), Kind::ExternalFloat(b)) => a == b,
        (Kind::Pointer(a), Kind::Pointer(b)) => a.of_program == b.of_program,
        (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

/// Whether `to` after RETURNING of a CALL, an alphanumeric item shorter than the system area of `size` bytes, can get what
/// `called` gives back at one of its ends: as many positions "as is required to hold the return value" (HRLHLHPDF907), as in
/// the example HRLHLHEXAM03. Which end it was is known when the program comes back: see [`refused_given`]. A part whose length is
/// only known when the program is executed has to have the size of the area.
fn can_take_less(called: &Program, to: &Place, size: usize) -> bool {
    let given = called.blocks.iter().filter_map(|b| if let End::Leave { given: Some(g), .. } = &b.end { Some(g) } else { None });
    to.known_size().is_some_and(|own| own < size && given.into_iter().any(|g| takes_less(g, to, own)))
}

/// Whether `to`, whose `own` bytes are fewer than those of the system area, gets `given`: an alphanumeric item of its size, or an integer, of which it gets the
/// first bytes of the area.
fn takes_less(given: &Place, to: &Place, own: usize) -> bool {
    let is_text = |p: &Place| matches!(*p.kind, Kind::Text | Kind::RightText);
    is_text(to) && (is_text(given) && given.size == own || is_integer_given(given))
}

/// Whether what is in the system area is the integer which the statement has, and not an item: the place has the text of the
/// operand as its name, and no name of an item is a number, a literal in quotes or ZERO.
pub fn is_integer_given(given: &Place) -> bool {
    let name = given.name.to_ascii_uppercase();
    let is_literal = name.contains(['"', '\'']) || !name.contains(|c: char| c.is_alphabetic());
    matches!(*given.kind, Kind::Number(_)) && (is_literal || matches!(name.as_str(), "ZERO" | "ZEROS" | "ZEROES"))
}

/// Why `to` after RETURNING of the CALL cannot get what `called` gave back in `given`, its system area: another type or usage
/// (HRLHLHPDF804), or another size of an alphanumeric item.
pub fn refused_given(called: &Program, given: &Place, to: &Place) -> Option<String> {
    let own = to.known_size().or_else(|| system_area(called).ok().map(|a| a.0)).unwrap_or(to.size);
    if given.size != own {
        return (!takes_less(given, to, own)).then(|| match is_of_type(&given.kind, &to.kind, called.rules.is_little_endian) {
            true => format!("{} gives back {} with {} bytes, but {} after RETURNING has {}", called.name, given.name, given.size, to.name, own),
            false => not_of_type(&called.name, given, to),
        });
    }
    (!is_of_type(&given.kind, &to.kind, called.rules.is_little_endian)).then(|| not_of_type(&called.name, given, to))
}

/// Why the RETURN-CODE of the program which called `called` without RETURNING cannot get `given`, an alphanumeric item shorter
/// than the system area: the point UCA050, which no level accepts. `None` if it is not shorter.
pub fn refused_return_code(called: &Program, given: &Place, policy: &cobaltite_rules::unspecified::Policy) -> Option<String> {
    let is_text = matches!(*given.kind, Kind::Text | Kind::RightText);
    let size = system_area(called).ok()?.0;
    (is_text && given.size < size).then(|| {
        let place = format!(
            "not supported: RETURN-CODE after a CALL of {} without RETURNING, which gives back {} with {} of the {size} bytes of the system area, \
             as no page tells what the others have (HRLHLHPDF907, HRLHLHPDF804)",
            called.name, given.name, given.size
        );
        crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UCA050", policy), &place)
    })
}

/// Whether what goes back into an item after RETURNING is its bytes as they are, for Micro Focus: both have the same
/// description ([`check_returning`]), and a MOVE would edit an edited item again. The item of a CALL or INVOKE of a program
/// or method with RETURNING gets nothing at all, as both are the same storage ([`Program::returning_storage`]).
pub fn returns_bytes(rule: ByValue, to: &Kind) -> bool {
    rule == ByValue::SystemArea && !matches!(to, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_) | Kind::Pointer(_) | Kind::Object)
}

/// Why `to` after GIVING or RETURNING cannot get what `program` gave back in `given`.
pub fn not_of_type(program: &str, given: &Place, to: &Place) -> String {
    format!("{program} gives back {}, but {} after RETURNING does not have its type and usage", given.name, to.name)
}

impl Lowerer<'_> {
    pub fn header(&self, division: &Rc<Tree>) -> Result<Header> {
        let mut out = Header::default();
        let Some(header) = division.child_named("header") else { return unsupported(division) };
        let mut all = nodes(&header);
        // [MF] The call convention of the program, see `conventions.rs`.
        let convention = all.iter().position(|n| n.is_node_named("mnemonicName")).map(|i| all.remove(i));
        out.returning_is_first = self.has_returning_first(convention.as_ref(), &header)?;
        let bare = convention.as_ref().map_or("PROCEDURE DIVISION".to_string(), |c| format!("PROCEDURE DIVISION {}", upper(c)));
        let mut giving = None;
        let mut first = None;
        if self.rules.by_value == ByValue::GivingByReference {
            // RM has GIVING before or after USING; alone, or first, it is read as a `using` of
            // the format of Micro Focus with GIVING.
            let given = |n: &Rc<Tree>| n.is_node_named("returning") || n.is_node_named("using") && upper(n).starts_with("GIVING ");
            if let Some(i) = all.iter().position(given) {
                giving = Some(self.giving_in_header(&all.remove(i))?);
            }
        } else if let Some(r) = all.pop_if(|n| n.is_node_named("returning")) {
            let item = self.returned_by_header(&r)?;
            match out.returning_is_first {
                true if self.is_method() => return self.no_returning_first(&r, "RETURNING in the header of a method"),
                true => first = Some(item),
                false => out.returning = Some(item),
            }
        }
        let groups = match all.as_slice() {
            [] if out.returning.is_some() || first.is_some() || giving.is_some() || upper(&header).trim_end_matches(['.', ' ']) == bare => Vec::new(),
            [using] if using.is_node_named("using")
                && (upper(using).starts_with("USING ")
                    || upper(using).starts_with("CHAINING ") && self.dialect().chain == Chain::MicroFocus) =>
            {
                nodes(using)
            }
            _ => return unsupported(&header),
        };
        for g in groups {
            let by_value = g.is_node_named("byValue");
            if by_value {
                self.needs("run.by-value", &g)?;
            } else if !g.is_node_named("byReference") {
                return unsupported(&g);
            }
            for a in nodes(&g) {
                let name = only(&*only(&a)?)?;
                if !a.is_node_named("arg") || !name.is_node_named("dataName") {
                    return unsupported(&a);
                }
                let copied = self.copied_parameter(&name, out.parameters.len())?;
                let item = match copied {
                    Some(copied) => copied.item,
                    None => self.linkage_item(&name)?,
                };
                self.check_repeated(&out.names, item, &name)?;
                if out.returning.or(first) == Some(item) {
                    return error(&name, format!("{} cannot be a parameter and after RETURNING", upper(&name)));
                }
                // One which is there twice is one parameter, see `taking.rs`.
                if !out.parameters.contains(&item) {
                    out.copied.extend(copied);
                    out.parameters.push(item);
                }
                out.names.push((item, by_value));
            }
        }
        self.check_number_of_names(out.names.len(), &header)?;
        if let Some((item, node)) = giving {
            if out.parameters.contains(&item) {
                return error(&node, format!("{} cannot be after USING and after GIVING", upper(&node)));
            }
            out.parameters.push(item);
            out.names.push((item, false));
            out.has_giving = true;
        }
        if let Some(item) = first {
            out.parameters.insert(0, item);
            out.names.insert(0, (item, false));
            out.copied.iter_mut().for_each(|c| c.number += 1);
            out.has_giving = true;
        }
        Ok(out)
    }

    /// GIVING or RETURNING of the header with [`ByValue::GivingByReference`]: an item of level 01
    /// or 77 of the LINKAGE SECTION, without REDEFINES (Language Reference Manual of RM/COBOL 12,
    /// pp. 189-190).
    fn giving_in_header(&self, node: &Rc<Tree>) -> Result<(ItemId, Rc<Tree>)> {
        self.needs("run.by-value", node)?;
        let name = match nodes(node).as_slice() {
            [n] if n.is_node_named("dataName") => n.clone(),
            // GIVING read as a `using`: one argument BY REFERENCE, without BY or REFERENCE.
            [r] if r.is_node_named("byReference") && !upper(r).starts_with("BY ") && !upper(r).starts_with("REFERENCE ") => match nodes(r).as_slice() {
                [a] if a.is_node_named("arg") => {
                    let name = only(&*only(a)?)?;
                    if !name.is_node_named("dataName") {
                        return unsupported(node);
                    }
                    name
                }
                _ => return unsupported(node),
            },
            _ => return unsupported(node),
        };
        let item = self.linkage_item(&name)?;
        let i = &self.program.items[item];
        if i.parent.is_some() || i.redefines.is_some() {
            return error(node, format!("{} after GIVING must have level 01 or 77, and no REDEFINES", upper(&name)));
        }
        Ok((item, name))
    }

    /// [MF] The parameter `number`, if it is a level 01 or 77 of the WORKING-STORAGE or FILE SECTION, see [`CopiedParameter`].
    pub(crate) fn copied_parameter(&self, name: &Tree, number: usize) -> Result<Option<CopiedParameter>> {
        if self.rules.by_value != ByValue::SystemArea || self.is_method() {
            return Ok(None);
        }
        let Some(Definition::Item(i)) = self.header_definition(name)? else { return Ok(None) };
        let item = &self.program.items[i];
        match item.section {
            Section::WorkingStorage | Section::File if item.parent.is_some() || !matches!(item.level, 1 | 77) => {
                error(name, format!("the parameter {} must have level 01 or 77 (HRLHLHDPF602)", upper(name)))
            }
            Section::WorkingStorage | Section::File if self.program.settings.keeps_all_links => error(
                name,
                format!(
                    "not supported: the parameter {}, which is not in the LINKAGE SECTION, with STICKY-LINKAGE\"2\": the page tells of \
                     items of the LINKAGE SECTION, which keep their links (HRCDRHCDIR6S)",
                    upper(name)
                ),
            ),
            Section::WorkingStorage | Section::File => {
                let is_overwritten = self.program.is_initial && item.section == Section::WorkingStorage && !item.external;
                Ok(Some(CopiedParameter { number, item: i, is_overwritten }))
            }
            Section::LocalStorage => error(name, format!("PROCEDURE DIVISION USING {}, which is in the LOCAL-STORAGE SECTION, is not permitted (HRLHLHPDF306)", upper(name))),
            _ => Ok(None),
        }
    }

    /// [MF] Before the first statement: what [`CopiedParameter`] tells. Its bytes, as both items have the same description.
    pub fn copy_parameters(&mut self, division: &Rc<Tree>) {
        let Some(header) = division.child_named("header") else { return };
        self.copies_of_parameters(self.copied_parameters.clone(), &header);
    }

    /// [MF] The same before the first statement after an ENTRY statement `at`, for the names of its USING.
    pub(crate) fn copies_of_parameters(&mut self, copied: Vec<CopiedParameter>, at: &Rc<Tree>) {
        for c in copied.into_iter().filter(|c| !c.is_overwritten) {
            // The errors of the item itself are told where it is described.
            let Ok(to) = self.record(c.item, at, Length::Passed) else { continue };
            let Some(size) = self.program.items[c.item].layout.map(|l| l.total() as usize) else { continue };
            let to = Place { kind: Rc::new(Kind::Text), size, cut: None, slides: None, ..to };
            let from = Place { area: Area::Parameter(c.number), address: 0, item: None, ..to.clone() };
            self.add(Operation::Move { from: Operand::Item(from), to: vec![to] }, at);
        }
    }

    /// What a name in the header stands for. An item of a program around this one is no parameter here: IBM wants it "in the LINKAGE SECTION of
    /// the called subprogram" (Enterprise COBOL 6.4 Language Reference, PDF p. 288), and "the Linkage Section" of HRLHLHDPF602 does not say
    /// whose. GnuCOBOL takes one, which is not executed yet (CALLS-1510).
    fn header_definition(&self, name: &Tree) -> Result<Option<Definition>> {
        match self.outcome(name) {
            Some(Outcome::Resolved(t)) if t.program != self.id => {
                let item = upper(name);
                error(name, format!("not supported: {item}, which belongs to another program: describe {item} in the LINKAGE SECTION of {}", self.program.name))
            }
            _ => self.definition(name),
        }
    }

    fn linkage_item(&self, name: &Tree) -> Result<ItemId> {
        match self.header_definition(name)? {
            Some(Definition::Item(i)) if self.program.items[i].section == Section::Linkage => Ok(i),
            _ => error(name, format!("{} is not in the LINKAGE SECTION", upper(name))),
        }
    }

    /// [MF] A program in another one has it as a separate one: "The RETURNING phrase may be specified in a method definition, a program
    /// definition or a program prototype" (HRLHLHDPF602), and the item can be that "of a contained program" (HRLHLHPDF403).
    fn returned_by_header(&self, node: &Rc<Tree>) -> Result<ItemId> {
        self.needs("run.by-value", node)?;
        let name = only(node)?;
        if !upper(node).starts_with("RETURNING ") || !name.is_node_named("dataName") {
            return unsupported(node);
        }
        if self.rules.passes_integers() {
            return error(node, "not supported: RETURNING in the header, as cobc does not give its item any storage");
        }
        if self.rules.by_value == ByValue::AsDescribed && self.program.parent.is_some() && !self.is_method() {
            let text = "a program in another one cannot have RETURNING in its header (Enterprise COBOL 6.4 Language Reference, pp. 263-264, \"Nested programs\"): give";
            return error(node, format!("{text} {} back as a parameter after USING", upper(&name)));
        }
        let item = self.linkage_item(&name)?;
        let i = &self.program.items[item];
        if i.parent.is_some() || i.redefines.is_some() {
            return error(node, format!("{} after RETURNING must have level 01 or 77, and no REDEFINES", upper(&name)));
        }
        Ok(item)
    }

    /// What the header tells of parameters BY VALUE and RETURNING, when it is known where
    /// items are.
    pub fn passed_in_header(&self) -> Result<(Vec<Option<Place>>, Option<Place>)> {
        // Of a name which is there twice the last one counts (`taking.rs`).
        let by_value = |&i: &ItemId| {
            let is_value = self.names.iter().rev().find(|n| n.0 == i).is_some_and(|n| n.1);
            is_value.then(|| self.value_parameter(i)).transpose()
        };
        let returning = self.returning.map(|i| self.record(i, &self.program.items[i].node, Length::Sent)).transpose()?;
        // [MF] With the call convention 1024 the item of RETURNING is the first parameter.
        if let Some(&i) = self.parameters.first().filter(|_| self.returning_is_first && self.has_giving) {
            let node = &self.program.items[i].node;
            self.check_returned_item(&self.record(i, node, Length::Sent)?, node)?;
        }
        Ok((self.parameters.iter().map(by_value).collect::<Result<_>>()?, returning))
    }

    /// For each name of `parameters`, the place which describes it, if it has a layout: what a CHAIN USING moves into.
    pub fn parameter_places(&self) -> Vec<Option<crate::moved::Described>> {
        self.parameters
            .iter()
            .map(|&i| {
                let node = &self.program.items[i].node;
                let place = self.record(i, node, Length::Returned).ok()?;
                Some(crate::moved::Described { traits: self.traits(&place), place })
            })
            .collect()
    }

    /// What the parameter `i` BY VALUE is described as.
    pub(crate) fn value_parameter(&self, i: ItemId) -> Result<Place> {
        let node = &self.program.items[i].node;
        self.record(i, node, Length::Sent).and_then(|p| self.check_by_value(p, i, node))
    }

    /// [MF] Refuses 5 to 8 bytes in the system area, which has the size of an address (HRLHLHPDF804), where that is not told.
    pub(crate) fn fits_untold_area(&self, size: usize, what: &str, node: &Tree) -> Result<()> {
        match self.program.settings.address_untold && (5..=8).contains(&size) {
            true => error(node, address_untold(&format!("{what}, which has {size} bytes"))),
            false => Ok(()),
        }
    }

    fn check_by_value(&self, p: Place, item: ItemId, node: &Tree) -> Result<Place> {
        let area = self.address_size().unwrap_or(0);
        if crate::external_float::place_external_float(&p) {
            return error(node, format!(
                "not yet: CALL BY VALUE of the external floating-point item {}: BY VALUE takes a class numeric, object or pointer item (HRLHLHPDF804)",
                p.name
            ));
        }
        if self.rules.by_value == ByValue::SystemArea {
            // It is as the argument is described, which is passed in the system area.
            self.fits_untold_area(p.size, &format!("the parameter {} BY VALUE", p.name), node)?;
            if matches!(&*p.kind, Kind::Floating(_)) || p.size > area {
                return error(node, format!("the parameter {} is BY VALUE, and so has to have at most {area} bytes, and not be in floating point", p.name));
            }
            return Ok(p);
        }
        let is_right = match &*p.kind {
            // cobc gives others the bytes of a COMP-5 item as well, which are another number there.
            Kind::Number(n) if self.rules.passes_integers() => is_little(n).is_some_and(|little| little || p.size == 1) && p.size <= 8,
            Kind::Number(n) => is_little(n).is_some(),
            Kind::Floating(_) => true,
            Kind::Text | Kind::RightText => !self.rules.passes_integers() && p.size == 1 && !self.program.items[item].is_group(),
            // Only IBM has them.
            Kind::National | Kind::RightNational => p.size == 2 && !self.program.items[item].is_group(),
            Kind::Pointer(_) | Kind::Object => true,
            Kind::ExternalFloat(_) | Kind::Edited(_) | Kind::NationalEdited(_) | Kind::Dbcs(..) | Kind::Bits(_) => false,
        };
        if is_right {
            return Ok(p);
        }
        let what = if self.rules.passes_integers() { "COMP-5, COMP-1 or COMP-2" } else { "binary, COMP-1, COMP-2 or one character" };
        error(node, format!("the parameter {} is BY VALUE, and so has to be {what}", p.name))
    }

    /// The program which CALL names, or a pointer to it.
    fn called_program(&self, node: &Rc<Tree>) -> Result<Operand> {
        match self.pointer_target(node)? {
            Some(p) if pointer_in(&p).is_some_and(|p| p.of_program) => Ok(Operand::Item(p)),
            Some(p) => error(node, format!("{} cannot be called, as it is not a pointer to a program", p.name)),
            None => {
                let name = self.name_of_program(node)?;
                self.is_no_cut_program(&name, "CALL", node)?;
                self.cut_name(self.mapped(name, node)?, node)
            }
        }
    }

    /// The name of a program to call.
    pub fn name_of_program(&self, node: &Rc<Tree>) -> Result<Operand> {
        self.uses_unsettled("run.program-names");
        // [MF] A DBCS literal is a name of its characters (HRLHLHDBCS12, HRLHLHDBCS13).
        let name = self.name_with_dbcs(node, || {
            if matches!(node.name(), Some("alphanumericLiteral" | "alphanumeric")) { self.literal(node) } else { self.operand(node) }
        });
        let name = match name? {
            Operand::Item(p) if self.is_native_number(&p) => Operand::Item(self.bytes_of_native(&p)),
            other => other,
        };
        match name {
            Operand::Item(p) if matches!(&*p.kind, Kind::Dbcs(..)) => error(
                node,
                format!("not supported: the name of a program in {}, which is of class DBCS, as HRLHLHDBCS12 does not tell whether the DBCS spaces after it are part of it", p.name),
            ),
            Operand::Item(p) if !matches!(&*p.kind, Kind::Text) => {
                error(node, format!("{} cannot have the name of a program", p.name))
            }
            // The characters of a national literal are passed in the encoding of the source, in
            // which [`crate::Program::name_of_bytes`] reads them, as those of an alphanumeric one.
            Operand::National(t) => match cobaltite_runtime::characters_of_national(&t).ok().and_then(|t| String::from_utf8(t).ok()) {
                Some(t) => Ok(Operand::Text(self.bytes_of_name(&t, "the program", node)?)),
                None => unsupported(node),
            },
            // A literal is the name itself, in ASCII as on the system; an item is converted when
            // the program runs (prnals 8.11 of Server Express 2.0).
            // The number of a routine of the library, X"91", is no character: it stays as it is written (prcblr of Object
            // COBOL 4.1).
            Operand::Text(t) if self.is_ebcdic() && cobaltite_semantics::calls::number_of_routine(&self.literal_as_written(node), self.program.library()).is_some() => Ok(Operand::Text(t)),
            Operand::Text(t) if self.is_ebcdic() => Ok(Operand::Text(t.iter().map(|b| cobaltite_runtime::charset::to_ascii(*b)).collect())),
            name @ (Operand::Item(_) | Operand::Text(_)) => Ok(name),
            _ => unsupported(node),
        }
    }

    /// The source text of a literal, or of that which a constant stands for (HRLHLHPDF40R).
    fn literal_as_written(&self, node: &Rc<Tree>) -> String {
        let constant = self.name(node).ok().and_then(|name| match self.resolved(&name.node) {
            Ok(Some(Target { program, definition: Definition::Constant(i) })) => self.around(program).map(|(_, there)| there.program.constants[i].value.clone()),
            _ => None,
        });
        constant.unwrap_or_else(|| text_of(node))
    }

    /// MAPNAME of Micro Focus: the name of CALL with a literal is changed as that of the outermost
    /// programs (HRCDRHCDIR8X). Those of the programs in them are not, so a name of one which it
    /// changes is refused, as the page does not tell which of them CALL then calls.
    fn mapped(&self, name: Operand, node: &Rc<Tree>) -> Result<Operand> {
        self.mapped_what(name, node, "CALL")
    }

    /// `what`: CALL or CHAIN, the statement which names the program.
    fn mapped_what(&self, name: Operand, node: &Rc<Tree>, what: &'static str) -> Result<Operand> {
        self.mapname_is_known(&name, what, node)?;
        let Some((written, mapped)) = self.changed_by_mapname(&name) else { return Ok(name) };
        if self.nested_named.iter().any(|n| n.eq_ignore_ascii_case(&written)) {
            return error(node, format!("not supported: {what} of {written}, which MAPNAME makes {mapped}, as it is the name of a program in another and the page does not tell whether these names are changed"));
        }
        Ok(Operand::Text(self.bytes_of_name(&mapped, what, node)?))
    }

    /// [MF] A literal whose name MAPNAME would cut where no page tells: see [`Lowerer::refuses_mapname`].
    fn mapname_is_known(&self, name: &Operand, what: &str, node: &Rc<Tree>) -> Result<()> {
        let Operand::Text(t) = name else { return Ok(()) };
        if !self.program.settings.maps_names || t.is_ascii() {
            return Ok(());
        }
        let written = cobaltite_core::util::decode_bytes_with(t, self.source_encoding().as_deref());
        self.refuses_mapname(t, &written, what, node)
    }

    /// The name of a literal as it is written and as MAPNAME makes it, if it changes it.
    fn changed_by_mapname(&self, name: &Operand) -> Option<(String, String)> {
        let Operand::Text(t) = name else { return None };
        if !self.program.settings.maps_names {
            return None;
        }
        // As the backends take it: without the spaces and NULs at its ends.
        let from = t.iter().position(|b| !is_blank(*b)).unwrap_or(t.len());
        let to = t.iter().rposition(|b| !is_blank(*b)).map_or(from, |i| i + 1);
        // Its characters in the encoding of the source, as ENTRY and the program names have them.
        let written = cobaltite_core::util::decode_strict_with(&t[from..to], self.source_encoding().as_deref()).ok()?;
        let mapped = cobaltite_rules::options::mapped_name(&written);
        (mapped != written).then_some((written, mapped))
    }

    /// TRUNCCALLNAME of Micro Focus: the name of the program which CALL calls is cut to so many
    /// characters (HRCDRHCDIR99). The manual does not tell whether the names of the programs in
    /// the same source are cut as well. So a name which is cut is refused when such a program
    /// has the name it is cut to, and a name in an item is refused when there is such a program.
    fn cut_name(&self, name: Operand, node: &Rc<Tree>) -> Result<Operand> {
        self.cut_name_what(name, node, "CALL")
    }

    /// `what`: CALL or CHAIN, the statement which names the program.
    fn cut_name_what(&self, name: Operand, node: &Rc<Tree>, what: &'static str) -> Result<Operand> {
        let Some(most) = self.program.settings.call_names_cut else { return Ok(name) };
        let names = self.rules.program_names;
        let long = self.programs_named.iter().filter(|p| p.name.len() > most).collect::<Vec<_>>();
        match name {
            Operand::Text(mut t) => {
                // As the backends take it: without the spaces and NULs at its ends.
                let from = t.iter().position(|b| !is_blank(*b)).unwrap_or(t.len());
                let to = t.iter().rposition(|b| !is_blank(*b)).map_or(from, |i| i + 1);
                t.truncate(to.min(from + most));
                t.drain(..from);
                // Each byte as a character, so that names which are cut in the middle of one are
                // still compared by their bytes.
                let as_text = |bytes: &[u8]| bytes.iter().map(|b| *b as char).collect::<String>();
                let called = |is_outer: bool| names.referenced(&as_text(&t), is_outer, true);
                let is_cut = |p: &NamedProgram| names.referenced(&as_text(&p.name.as_bytes()[..most]), p.is_outer, true) == called(p.is_outer);
                if let Some(program) = long.iter().find(|p| is_cut(p)) {
                    let (called, program) = (called(program.is_outer), &program.name);
                    return error(node, format!("not supported: {what} of {called}, which is the name of {program} cut to {most} characters with TRUNCCALLNAME, as it is not known whether the names of programs in the same source are cut as well"));
                }
                Ok(Operand::Text(t))
            }
            Operand::Item(mut p) => {
                // With reference modification the name is what the part gives, which is not cut.
                let fits = |e: &Option<Expression>| matches!(e, Some(Expression::Number(n)) if n.to_integer().is_some_and(|n| n >= 0 && n as usize <= most));
                if p.part.is_some() && !fits(&p.part.as_ref().and_then(|part| part.length.clone())) {
                    return error(node, format!("not supported: {what} of a name in {} with reference modification with TRUNCCALLNAME\"{most}\"", p.name));
                }
                if p.size <= most {
                    return Ok(Operand::Item(p));
                }
                // The item can have the name of a program which is longer.
                if let Some(NamedProgram { name: program, .. }) = long.first() {
                    return error(node, format!("not supported: {what} of a name in {} with TRUNCCALLNAME\"{most}\", as it is not known whether the names of programs in the same source are cut as well, and {program} is in the same source", p.name));
                }
                if p.part.is_none() {
                    let number = |n: usize| Expression::Number(Decimal::new(n as i128, 0));
                    p.part = Some(Box::new(Part { start: number(1), length: Some(number(most)), width: 1, may_be_empty: false, can_leave_item: false }));
                }
                Ok(Operand::Item(p))
            }
            other => Ok(other),
        }
    }

    /// [MF] IDENTIFIERLEN cuts the word of PROGRAM-ID, but not the text of a literal nor what an item has: with the whole
    /// name of such a program the system does not find it, and looks for a file with that name (HRCDRHCDIR99, HRLHLHPDF902),
    /// which is not known here. An item which can have that name is refused too, as its contents are not known before the run.
    /// The other sources of the run are looked at when all are there, see [`crate::check_classes`].
    pub(crate) fn is_no_cut_program(&self, name: &Operand, what: &'static str, node: &Rc<Tree>) -> Result<()> {
        if self.program.settings.identifier_length.is_none() {
            return Ok(());
        }
        let encoding = self.source_encoding();
        let name = match name {
            Operand::Text(t) => {
                let from = t.iter().position(|b| !is_blank(*b)).unwrap_or(t.len());
                let to = t.iter().rposition(|b| !is_blank(*b)).map_or(from, |i| i + 1);
                NameGiven::Text(cobaltite_core::util::decode_bytes_with(&t[from..to], encoding.as_deref()))
            }
            Operand::Item(p) => NameGiven::Item(p.name.to_string(), p.size, encoding.as_deref().map(str::to_string)),
            _ => return Ok(()),
        };
        if let Some(place) = self.cut_programs.iter().find_map(|c| c.refused(&name, what)) {
            return self.decide("UDI080", &place).map(drop).or_else(|why| error(node, why));
        }
        let mut called = self.called_names.borrow_mut();
        if !called.iter().any(|c| c.name == name && c.what == what) {
            called.push(CalledName { name, what, position: crate::syntax::position(node) });
        }
        Ok(())
    }

    /// The names of CANCEL and ENTRY are not those which CALL calls, and TRUNCCALLNAME tells
    /// nothing of them. MAPNAME names ENTRY too (HRCDRHCDIR8X), so `micro_focus_entry` changes its
    /// name before this, and those of CANCEL and SET ... TO ENTRY are refused with it.
    pub(crate) fn not_cut(&self, name: Operand, node: &Rc<Tree>, what: &str) -> Result<Operand> {
        self.mapname_is_known(&name, what, node)?;
        if let Some((written, mapped)) = self.changed_by_mapname(&name) {
            return error(node, format!("not supported: {what} of {written} with MAPNAME, whose page tells of the program names, CALL with a literal and ENTRY, but not of {what}, so that it is not known whether {mapped} is meant"));
        }
        let Some(most) = self.program.settings.call_names_cut else { return Ok(name) };
        let length = match &name {
            Operand::Text(t) => t.iter().rposition(|b| !is_blank(*b)).map_or(0, |i| i + 1),
            // An item which can have a longer name, also with reference modification.
            Operand::Item(p) if p.size > most => p.size,
            _ => 0,
        };
        if length > most {
            return error(node, format!("not supported: {what} with a name of more than {most} characters with TRUNCCALLNAME, which tells only of the names which CALL calls"));
        }
        Ok(name)
    }

    /// [MF] CHAIN (HRLHLHPDF806): passes control to another program as the main program of a new run unit. The forms and
    /// refusals of this slice are those of design/calls.md, "CHAIN and the CHAINING header".
    pub fn chain(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        if self.dialect().chain != Chain::MicroFocus {
            return unsupported(s);
        }
        if self.program.parent.is_some() {
            return error(s, cobaltite_runtime::statements::chain_nested());
        }
        self.needs("run.program-names", s)?;
        let (mut program, mut arguments, mut senders, mut failed) = (None, Vec::new(), Vec::new(), None);
        let (mut is_item, mut has_using) = (false, false);
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "identifier" | "literal" | "alphanumericLiteral" | "numericLiteral" | "figurativeConstant" => {
                    if program.is_some() {
                        return unsupported(s);
                    }
                    let name = self.name_of_program(&n)?;
                    if matches!(name, Operand::Item(_)) {
                        is_item = true;
                    }
                    // As CALL's `called_program`: the same name helper for a literal and a name in an item.
                    self.is_no_cut_program(&name, "CHAIN", &n)?;
                    let mapped = self.mapped_what(name, &n, "CHAIN")?;
                    let name = self.cut_name_what(mapped, &n, "CHAIN")?;
                    program = Some(name);
                }
                "chainUsing" => {
                    has_using = true;
                    if is_item {
                        return error(&n, cobaltite_runtime::statements::chain_item_using());
                    }
                    (arguments, senders) = self.chain_using(&n, s)?;
                }
                "onException" | "onOverflow" if nodes(&n).len() == 1 => failed = Some(part(&n, "nestedStatements")?),
                "end" => {}
                _ => return unsupported(&n),
            }
        }
        let Some(program) = program else { return unsupported(s) };
        if is_item && has_using {
            return error(s, cobaltite_runtime::statements::chain_item_using());
        }
        let after = self.block();
        let otherwise = failed.is_some().then(|| self.block());
        self.cases = Some(crate::statements::Cases::yes("exception"));
        let moves = Box::new(crate::ChainMoves { senders, rules: self.move_rules(s) });
        self.end(End::Chain { program, arguments, moves, otherwise }, s, after);
        self.body(otherwise.unwrap_or(after), failed, after, s, context);
        Ok(())
    }

    /// The operands of `USING` of CHAIN: identifiers BY REFERENCE only in this slice; every other form is refused
    /// naming it (design/calls.md). Each with what the MOVE to its parameter asks of it.
    fn chain_using(&mut self, using: &Rc<Tree>, s: &Rc<Tree>) -> Result<(Vec<Argument>, Vec<crate::moved::Traits>)> {
        #[derive(Clone, Copy, PartialEq)]
        enum Mode {
            Reference,
            Content,
            Value,
        }
        let mut mode = Mode::Reference;
        let (mut out, mut senders) = (Vec::new(), Vec::new());
        for part in parts(using) {
            let n = match part {
                crate::syntax::Part::Word(word) => {
                    match word.as_str() {
                        "BY" | "USING" => {}
                        "REFERENCE" => mode = Mode::Reference,
                        "CONTENT" => mode = Mode::Content,
                        "VALUE" => mode = Mode::Value,
                        "OMITTED" => return error(using, cobaltite_runtime::statements::chain_using("OMITTED")),
                        _ => return unsupported(using),
                    }
                    continue;
                }
                crate::syntax::Part::Node(n) => n,
            };
            let form = match n.name().unwrap_or_default() {
                "identifier" if mode == Mode::Reference => {
                    let argument = self.argument_of(&n, By::Reference, None, s)?;
                    if matches!(&*argument.place.kind, Kind::Pointer(_)) {
                        return error(&n, cobaltite_runtime::statements::chain_using_pointer(&argument.place.name));
                    }
                    // It is moved, not passed: a group with OCCURS DEPENDING ON has the occurrences which there are.
                    let place = match self.sent_value(&n, s)?.0 {
                        Value::Operand(Operand::Item(place)) => place,
                        _ => return unsupported(&n),
                    };
                    // [MF] The parameter is not known yet, so an accepted level of UAR021 is told for each such operand.
                    let _ = self.digits_of_eight_bytes(&place, "moved to characters", &n);
                    // Nor whether it has characters.
                    self.needs_renames(&place, &n)?;
                    senders.push(self.traits(&place));
                    out.push(Argument { place, ..argument });
                    continue;
                }
                "identifier" if mode == Mode::Content => "BY CONTENT",
                "identifier" if mode == Mode::Value => "BY VALUE",
                "addressOf" => "ADDRESS OF",
                "omitted" => "OMITTED",
                "literal" | "alphanumericLiteral" | "numericLiteral" | "figurativeConstant" => "a literal",
                "integer" | "size" => "BY VALUE",
                _ => return unsupported(&n),
            };
            return error(&n, cobaltite_runtime::statements::chain_using(form));
        }
        Ok((out, senders))
    }

    pub fn call(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        self.refuses_call_program(s)?;
        // Which program a name finds.
        self.needs("run.program-names", s)?;
        let (mut program, mut arguments) = (None, Vec::new());
        let (mut failed, mut called, mut returning) = (None, None, None);
        // [MF] The call convention of this CALL, see `conventions.rs`.
        let convention = nodes(s).into_iter().find(|n| n.is_node_named("mnemonicName"));
        // [MF] What it takes from the call prototype of the name it calls, see `prototypes.rs`.
        let prototyped = self.program.prototyped.get(&(Rc::as_ptr(s) as usize)).cloned();
        let returning_is_first = match (&convention, &prototyped) {
            (None, Some(p)) => p.returning_is_first,
            _ => self.has_returning_first(convention.as_ref(), s)?,
        };
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "mnemonicName" if self.dialect().call_conventions => {}
                // [MF] CALL of a program prototype with nothing before AS (HRLHLHPDF804).
                "programName" => {
                    program = Some(match prototyped.as_ref().and_then(|p| p.program.as_ref()) {
                        Some(name) => {
                            let name = self.mapped(Operand::Text(self.bytes_of_name(name, "CALL", &n)?), &n)?;
                            self.cut_name(name, &n)?
                        }
                        None => self.called_program(&only(&n)?)?,
                    });
                }
                "programPrototypeName" if prototyped.is_some() => {}
                "using" => {
                    for group in nodes(&n) {
                        let by = match group.name().unwrap_or_default() {
                            "byReference" => By::Reference,
                            "byContent" => By::Content,
                            "byValue" => By::Value,
                            _ => return unsupported(&group),
                        };
                        let mut all = nodes(&group).into_iter().peekable();
                        while let Some(a) = all.next() {
                            if !a.is_node_named("arg") {
                                return unsupported(&a);
                            }
                            let derived = prototyped.as_ref().and_then(|p| p.arguments.get(arguments.len()));
                            let is_value = by == By::Value || derived.is_some_and(|d| d.passing == cobaltite_semantics::calls::Passing::Value);
                            let size = match all.next_if(|m| m.is_node_named("modifier") && is_value) {
                                Some(m) => Some(self.size_by_value(&m)?),
                                None => None,
                            };
                            let structure = match by {
                                By::Reference if derived.is_none() => self.mq_structure(program.as_ref(), arguments.len(), &a, s)?,
                                _ => None,
                            };
                            arguments.push(match (derived, structure) {
                                (_, Some(structure)) => structure,
                                (Some(d), None) => self.prototyped_argument(&a, d, size, s)?,
                                (None, None) => self.argument(&a, by, size, s)?,
                            });
                        }
                    }
                }
                "onException" | "onOverflow" if nodes(&n).len() == 1 => failed = Some(part(&n, "nestedStatements")?),
                "notOnException" => called = Some(part(&n, "nestedStatements")?),
                "giving" => returning = Some(self.returning_phrase(&n, returning_is_first)?),
                "end" => {}
                _ => return unsupported(&n),
            }
        }
        let Some(program) = program else { return unsupported(s) };
        if let Operand::Text(number) = &program {
            if returning_is_first && number.as_slice() == [0xAF] {
                return self.no_returning_first(s, "CALL X\"AF\", a routine of the run-time system,");
            }
            if self.call_for_screen(number, &arguments, s)? {
                // X"AF" has USING only (HRCLRHCALL6W), so there is no value for the item.
                if let Some(Returning::Item(to)) = &returning {
                    let place = format!("not supported: {} after RETURNING of CALL X\"AF\", a routine of the run-time system, which gives no value back (HRCLRHCALL6W)", to.name);
                    self.decide("UCA040", &place).or_else(|text| error(s, text))?;
                }
                return Ok(());
            }
            if number.eq_ignore_ascii_case(b"SQLADR") {
                self.sqladr_buffer(&arguments, s)?;
            }
        }
        if called.is_none() && failed.as_ref().and_then(misplaced).is_some() {
            self.needs("run.on-exception-after-display", s)?;
        }
        if let Some(phrase) = failed.as_ref().filter(|_| called.is_none() && !self.rules.display_has_exceptions).and_then(misplaced) {
            called = Some(part(&phrase, "nestedStatements")?);
            self.taken.push(phrase);
        }
        // [MF] What comes back as the prototype describes it, and is then moved into the item (PROTOTYPE"RELAXED").
        let mut stored = None;
        if let (Some(binary), Some(Returning::Item(to))) = (prototyped.as_ref().and_then(|p| p.returning.as_ref()), &returning) {
            let (place, store) = self.prototyped_returning(to, binary, returning_is_first, s)?;
            returning = Some(Returning::Item(place));
            stored = Some(store);
        }
        // The address which comes back is that of all records of one storage, where UCA078 is accepted (`one_storage.rs`).
        let mut also = None;
        if let (Some(Returning::Item(pointer)), Some(address)) = (&returning, s.child_named("giving").and_then(|g| g.child_named("addressOf"))) {
            let to = self.others_returned(&address)?;
            also = (!to.is_empty()).then(|| Operation::Point { to, at: crate::pointers::Address::In(pointer.clone()) });
        }
        let after = self.block();
        let returned = stored.or_else(|| returning.as_ref().and_then(|r| self.returned_object(r, s)));
        // The number is stored before the address goes on: both come from what the program gave back.
        let first: Vec<Operation> = returned.into_iter().chain(also).collect();
        let then = if called.is_some() || !first.is_empty() { self.block() } else { after };
        let otherwise = failed.is_some().then(|| self.block());
        self.cases = Some(crate::statements::Cases::both("exception", "not-exception"));
        let end = match &returning {
            Some(Returning::Item(place)) if returning_is_first => self.end_of(place),
            _ => None,
        };
        let letters = self.call_letters(prototyped.as_ref(), s)?;
        self.end(End::Call { program, arguments, returning, convention: Convention { returning_is_first, end }, then, otherwise, letters }, s, after);
        let mut then = then;
        // [MF] The object which came back is checked, the number stored, or the address given to the other records of its storage,
        // before the statements of NOT ON EXCEPTION.
        if !first.is_empty() {
            self.current = then;
            first.into_iter().for_each(|o| self.add(o, s));
            then = if called.is_some() { self.block() } else { after };
            self.end(End::Jump(then), s, after);
        }
        self.body(then, called, after, s, context);
        self.body(otherwise.unwrap_or(after), failed, after, s, context);
        Ok(())
    }

    /// [MF] The second name of a program prototype which is called, and a call prototype which is that of this CALL by one reading of
    /// UCA082 alone.
    fn call_letters(&self, prototyped: Option<&cobaltite_semantics::prototypes::Prototyped>, node: &Rc<Tree>) -> Result<Option<Box<CallLetters>>> {
        let Some(p) = prototyped else { return Ok(None) };
        let mut name_in_capitals = None;
        if let (Some(name), Some(capitals)) = (&p.program, &p.program_in_capitals) {
            // MAPNAME and TRUNCCALLNAME change it as the name itself.
            let name_of = |name: &str| -> Result<String> {
                let mapped = self.mapped(Operand::Text(self.bytes_of_name(name, "CALL", node)?), node)?;
                let Operand::Text(bytes) = self.cut_name(mapped, node)? else { unreachable!("a literal stays one") };
                self.name_of(&bytes, "CALL", node)
            };
            name_in_capitals = Some(InCapitals { name: name_of(capitals)?, program_id: name.clone() });
        }
        let prototype = p.letters.as_ref().map(|l| CallPrototype {
            counts: if l.in_capitals { cobaltite_runtime::letters::Reading::InCapitals } else { cobaltite_runtime::letters::Reading::AsWritten },
            name: l.name.clone(),
            in_capitals: InCapitals { name: l.capitals.clone(), program_id: l.name.clone() },
        });
        let is_open = name_in_capitals.is_some() || prototype.is_some();
        Ok(is_open.then(|| Box::new(CallLetters { name_in_capitals, prototype })))
    }

    /// `CALL PROGRAM`, which does not come back, as CHAIN: a statement of ACUCOBOL-GT and RM/COBOL, and of Micro Focus with the
    /// directive DG alone. Not a CALL with a mnemonic name, whose word is in a node, nor of an item with the name PROGRAM.
    fn refuses_call_program(&self, s: &Rc<Tree>) -> Result<()> {
        if !s.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("PROGRAM")) {
            return Ok(());
        }
        let why = match self.dialect().call_program {
            CallProgram::DataGeneral => "PROGRAM after CALL is syntax of Data General Interactive COBOL, which needs the directive DG (HRLHLHDDGI01U914, HRCDRHCDIR2O)",
            CallProgram::NotInFormat => "the CALL statement does not have PROGRAM (Enterprise COBOL 6.4 Language Reference, p. 318)",
            CallProgram::Refused => "cobc 3.2 does not take PROGRAM after CALL",
            CallProgram::Chain => "not supported: it does not come back from the program which it names, as CHAIN, and Cobaltite does not execute that",
        };
        error(s, format!("CALL PROGRAM: {why}"))
    }

    /// `SIZE integer-1` after a literal BY VALUE, for Micro Focus: the number of bytes in which
    /// it is passed (HRLHLHPDF804); also after LENGTH OF (HRCLRHCALL2C).
    fn size_by_value(&self, modifier: &Rc<Tree>) -> Result<usize> {
        let Some(size) = modifier.child_named("sizeIs").filter(|_| self.rules.by_value == ByValue::SystemArea) else { return unsupported(modifier) };
        let integer = only(&size)?;
        match text_of(&integer).trim().parse() {
            Ok(n) if integer.is_node_named("integer") => Ok(n),
            _ => unsupported(&size),
        }
    }

    /// `is_first`: with the call convention 1024 (`conventions.rs`).
    fn returning_phrase(&self, n: &Rc<Tree>, is_first: bool) -> Result<Returning> {
        self.needs("run.by-value", n)?;
        if n.has_child("omitted") {
            return Ok(Returning::Nothing);
        }
        let name = only(n)?;
        // For Micro Focus a SET ADDRESS OF from the system area, which the program which is
        // called has to have given an address (HRLHLHPDF804).
        if name.is_node_named("addressOf") && self.rules.by_value == ByValue::SystemArea {
            if is_first {
                let place = format!("not supported: {} with the call convention 1024, by which its item is the first parameter (HHMXCHMIXL19), as an address comes back in the system area (HRLHLHPDF804)", text_of(n));
                return error(n, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UCA020", &self.program.settings.rules.unspecified), &place));
            }
            let Some(pointer) = self.pointer_target(&name)? else { return unsupported(n) };
            return Ok(Returning::Item(pointer));
        }
        let is_plain = upper(n).starts_with("RETURNING ") && !upper(n).starts_with("RETURNING INTO ");
        if !(is_plain || self.rules.by_value != ByValue::AsDescribed) || !name.is_node_named("identifier") {
            return unsupported(n);
        }
        if let Some(p) = self.pointer_target(&name)? {
            if self.rules.passes_integers() {
                return error(&name, format!("not supported: the pointer {} after RETURNING, as it does not get an address from cobc", p.name));
            }
            return Ok(Returning::Item(p));
        }
        // An object reference gets that of the header, which is one too (HRLHLHPDF620S008).
        if self.rules.by_value == ByValue::SystemArea {
            if let Some(object) = self.object_target(&name)? {
                return Ok(Returning::Item(object));
            }
        }
        // Before what a receiver has to be: no accepted point (URR069) gives it a maximum length.
        if let Some(p) = self.any_place(&name, Length::Sent).ok().filter(|p| self.is_unbounded_group(p)) {
            return error(&name, format!("not supported: {} after RETURNING, as it has OCCURS UNBOUNDED and so no maximum length (HRLHLHPDF620S007)", p.name));
        }
        let to = self.target(&name)?;
        if to.part.is_some() {
            self.check_part_returned(&to, &name)?;
        }
        if self.rules.passes_integers() && !matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_)) {
            return error(&name, format!("{} after RETURNING has to be a number", to.name));
        }
        if self.rules.by_value == ByValue::SystemArea && !is_first && !matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_)) {
            self.check_nonnumeric(&to, &name)?;
            return Ok(Returning::Item(self.with_length(to, Length::Returned, &name)?));
        }
        Ok(Returning::Item(to))
    }

    /// Reference modification of the item after GIVING or RETURNING of a CALL.
    ///
    /// - Micro Focus: it "is allowed anywhere an identifier referencing a data item of the class alphanumeric or national is permitted",
    ///   unless otherwise specified (HRLHLHCLANU045F005), and HRLHLHPDF804 does not. The part has to have the size of what is given back:
    ///   where its length is no number that is checked at the CALL, see [`check_returning`].
    /// - RM/COBOL: the item is "functionally the same as any of the USING arguments" (Language Reference 12, page 283).
    /// - IBM: "identifier-5 must not be reference-modified" (Enterprise COBOL 6.4 Language Reference, page 323).
    /// - GnuCOBOL: cobc 3.2 has "invalid RETURNING field" for it (measured).
    fn check_part_returned(&self, to: &Place, name: &Rc<Tree>) -> Result<()> {
        match self.rules.by_value {
            ByValue::SystemArea | ByValue::GivingByReference => Ok(()),
            ByValue::AsDescribed => error(name, format!("a part of {} cannot be after RETURNING: \"identifier-5 must not be reference-modified\" (Enterprise COBOL 6.4 Language Reference, p. 323)", to.name)),
            ByValue::Integers => error(name, format!("a part of {} cannot be after RETURNING: cobc 3.2 does not take it", to.name)),
        }
    }

    /// An item after GIVING or RETURNING of a CALL which is not a number, for Micro Focus with the standard call
    /// convention. HRLHLHPDF804 and HRLHLHDPF602 have no rule for its class: it has the type and usage of what the program
    /// gives back, or is described as the item after RETURNING of its header (HRLHLHPDF620S007, HRLHLHPDF620S008). That it
    /// has to be a number tells only the page on moving programs from RM/COBOL (sjz1742952238557, GUID-DE0AF376), which is
    /// not followed against the language reference. The value comes back in the system area, which has the size of an
    /// address: with a longer item "the system" may become "catastrophically corrupt" (HRLHLHDPF602), the point UCA022.
    fn check_nonnumeric(&self, to: &Place, name: &Rc<Tree>) -> Result<()> {
        let Some(size) = self.address_size() else { return error(name, "the length of addresses is not known") };
        self.fits_untold_area(to.known_size().unwrap_or(0), &format!("{} after RETURNING", to.name), name)?;
        match to.known_size() {
            Some(own) if own > size => error(name, beyond_system_area(&to.name, own, size, &self.program.settings.rules.unspecified)),
            _ => Ok(()),
        }
    }

    /// [MF] An MQOD or MQPMO BY REFERENCE of a CALL of IBM MQ where the size of its pointers is not told (HRCDRHCDIR92). In the
    /// mode "ibm-mq" the call takes only version 1 of either, which ends before the first pointer: 168 bytes of MQOD (IBM MQ 9.4
    /// q098100_) and 128 of MQPMO (q098650_). So the call does not depend on that size if no pointer of the group is before that
    /// end. A program of the run with the name of the call gets the whole group: [`untold_arguments`] refuses it.
    fn mq_structure(&mut self, called: Option<&Operand>, which: usize, a: &Rc<Tree>, s: &Tree) -> Result<Option<Argument>> {
        if !self.program.settings.address_untold || a.has_child("omitted") {
            return Ok(None);
        }
        let Some(Operand::Text(name)) = called else { return Ok(None) };
        let name = String::from_utf8_lossy(name).trim().to_ascii_uppercase();
        let end = match (name.as_str(), which) {
            ("MQOPEN" | "MQPUT1", 1) => 168,
            ("MQPUT" | "MQPUT1", 3) => 128,
            _ => return Ok(None),
        };
        let node = only(a)?;
        if !node.is_node_named("identifier") {
            return Ok(None);
        }
        let Ok(place) = self.any_place(&node, Length::Sent) else { return Ok(None) };
        let Some(item) = place.item.filter(|_| place.part.is_none()) else { return Ok(None) };
        let program = self.owner(&place).program;
        if !program.shows_untold_address(item) || !program.bytes_before_address(item).is_some_and(|n| n >= end) {
            return Ok(None);
        }
        let why = address_untold(&format!("{}, whose length or contents depend on the size of a pointer", place.name));
        self.untold_arguments.push((name, crate::syntax::position(s), why));
        let place = self.with_length(place, Length::Passed, &node)?;
        Ok(Some(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: false, null: false, below_01: false }))
    }

    /// `size` is that of SIZE, which only follows something BY VALUE.
    pub(crate) fn argument(&mut self, a: &Rc<Tree>, by: By, size: Option<usize>, s: &Tree) -> Result<Argument> {
        if a.has_child("omitted") {
            // BY REFERENCE it is a null address, which has no bytes of its own.
            if by == By::Value { self.needs("run.by-value", a)? } else { self.has_rule("run.by-value", a)? }
            if by == By::Value && self.rules.by_value == ByValue::SystemArea {
                // "If BY REFERENCE does not immediately precede OMITTED, subsequent parameters are passed by the convention
                // previously in force and the omitted parameter is treated as if the program had specified BY VALUE 0"
                // (HRLHLHPDF804): see `omitted_value`.
                let place = Place { name: "OMITTED".into(), ..self.number_to_pass(Decimal::new(0, 0), 1, (false, true), None, a, s)? };
                return Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Omitted, is_copy: true, null: false, below_01: false });
            }
            if by == By::Value {
                return unsupported(a);
            }
            let place = self.temporary("OMITTED", 0);
            return Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Omitted, is_copy: false, null: false, below_01: false });
        }
        let node = only(a)?;
        if crate::pointers::is_null(&node) {
            return self.null_argument(&node, by, s);
        }
        self.argument_of(&node, by, size, s)
    }

    /// NULL as an argument of CALL, as in `CALL "SQLROWIDGET" USING NULL rowid` for the default
    /// runtime context of Pro*COBOL ("pass the figurative constant NULL as the first parameter",
    /// Programmer's Guide 10.2, 4-27, and 26ai, 4.8.1), which adds "If your compiler does not
    /// allow using the figurative constant NULL in a CALL statement" BY VALUE an item of S9(9)
    /// COMP VALUE 0: what is meant is a null address.
    /// - GnuCOBOL: cobc 3.2, with -std=default, mf, ibm, mvs, gcos, cobol2002, cobol2014, bs2000 and
    ///   rm (calls.null-arguments = "null-address"), passes a null address
    ///   for NULL BY REFERENCE, BY CONTENT and without either, as for OMITTED: the program which is
    ///   called finds ADDRESS OF its parameter NULL. BY VALUE NULL makes C which does not compile
    ///   ("invalid use of void expression"), except with -std=rm, which these rules do not tell.
    /// - Micro Focus: "literal-3, literal-4 and literal-5 cannot be figurative constants", the
    ///   literals of BY REFERENCE, BY CONTENT and BY VALUE (HRLHLHPDF804 of Visual COBOL and
    ///   Enterprise Developer 4.0 to 11.0; "literal-1, literal-2 and literal-3" in Enterprise
    ///   Developer 2.1 and Server Express 6.0), and NULL is a figurative constant
    ///   (HRLHLHCLANU014F004). OMITTED passes a null address there.
    /// - IBM: the literal BY CONTENT can be "a figurative constant (except ALL literal or
    ///   NULL/NULLS)", the one BY VALUE only numeric, ZERO or one character, and BY REFERENCE has
    ///   none (Enterprise COBOL 6.4 Language Reference, CALL statement, pp. 321-322; COBOL for
    ///   Linux on x86 1.2 the same).
    /// - Fujitsu: BY REFERENCE and BY VALUE take identifiers, BY CONTENT also "a nonnumeric
    ///   literal, hexadecimal nonnumeric literal, or national nonnumeric literal" (NetCOBOL 12.2
    ///   Language Reference, 6.4.6).
    /// - Hitachi: NULL is a constant only BY VALUE, and BY REFERENCE takes none (COBOL2002 言語
    ///   拡張仕様編 of 04-70, 25.4.5, syntax rule 1, p. 502; 25.1.4, general rule 1 (e)). It is
    ///   passed as a pointer of 4 bytes on AIX(32) and Linux(x86) and of 8 on AIX(64) and Linux(x64)
    ///   (使用の手引 手引編 3021-3-602-50, 17.1.3 (2), p. 345), whose table 17-1 allows index data,
    ///   address data and pointer items to receive it. Hitachi has no rule for run.by-value, so a
    ///   CALL BY VALUE is not executed yet.
    /// - RM/COBOL: NULL may be used "in the USING phrase of the CALL statement" (Language Reference
    ///   Manual, second edition, p. 26), BY CONTENT as a literal without a phrase (p. 282), which is
    ///   a pointer: "a 24-byte structure that includes address, offset, and length fields" which are
    ///   implementation-dependent (p. 145). What these bytes hold is not told.
    /// - COBOL 85 has no NULL (ANSI X3.23-1985, 4.2.2.2.3, IV-10), and cobc 3.2 -std=cobol85
    ///   refuses it: ISO1985 and GC+COBOL85. ISO NULL "may be used only ... as an argument in a
    ///   program-prototype format CALL statement" (ISO/IEC 1989 CD 1.2 of 2009, 8.4.2.10.2).
    fn null_argument(&mut self, node: &Rc<Tree>, by: By, s: &Tree) -> Result<Argument> {
        use cobaltite_rules::NullArguments;
        let page = "for the default runtime context of SQLROWIDGET, the Pro*COBOL Programmer's Guide passes 0 BY VALUE in an item of S9(9) COMP VALUE 0 (10.2, 4-27)";
        let rules = &self.program.settings.rules;
        let syntax = rules.dialect_for_texts().0.to_string();
        let null_arguments = rules.null_arguments;
        match null_arguments {
            Some(NullArguments::NullAddress) if by == By::Value => {
                error(node, format!("not supported: NULL BY VALUE as an argument of CALL, as cobc 3.2 makes C of it which does not compile, except with -std=rm; {page}"))
            }
            Some(NullArguments::NullAddress) => {
                let place = self.temporary("NULL", 0);
                Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Omitted, is_copy: false, null: true, below_01: false })
            }
            Some(NullArguments::PointerByValue) if by == By::Value => {
                self.needs("run.by-value", node)?;
                let platforms = "COBOL2002 passes it as a pointer of 4 bytes on AIX(32) and Linux(x86) and of 8 on AIX(64) and Linux(x64), and names no other (使用の手引 手引編 3021-3-602-50, 17.1.3 (2), p. 345)";
                match self.address_size() {
                    Some(4 | 8) => {}
                    Some(n) => return error(node, format!("not supported: NULL BY VALUE with addresses of {n} bytes, as {platforms}")),
                    None => return error(node, format!("not supported: NULL BY VALUE, as the length of addresses is not known, and {platforms}")),
                }
                let place = self.passed_address(node, Address::Null, s)?;
                Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place: place.clone(), passing: Passing::Value(Operand::Item(place)), is_copy: true, null: false, below_01: false })
            }
            Some(NullArguments::PointerByValue) => error(
                node,
                format!("NULL cannot be an argument of CALL other than BY VALUE: BY REFERENCE takes no constant, and NULL is a constant only BY VALUE (COBOL2002 言語 拡張仕様編 of 04-70, 25.4.5, syntax rule 1; 25.1.4, general rule 1 (e)); {page}"),
            ),
            Some(NullArguments::PointerByContent) => error(
                node,
                format!("not supported: NULL as an argument of CALL, which RM/COBOL passes BY CONTENT as a pointer (Language Reference Manual, second edition, pp. 26, 282), a 24-byte structure whose fields are implementation-dependent (p. 145), so what the program which is called finds is not told; {page}"),
            ),
            Some(NullArguments::Refused) => error(node, match syntax.as_str() {
                "MF" => format!("NULL cannot be an argument of CALL, as the literals of BY REFERENCE, BY CONTENT and BY VALUE cannot be figurative constants (HRLHLHPDF804, HRLHLHCLANU014F004); OMITTED passes a null address, and {page}"),
                "IBM" => format!("NULL cannot be an argument of CALL: the literal BY CONTENT cannot be NULL, the one BY VALUE is numeric, ZERO or one character, and BY REFERENCE takes none (Enterprise COBOL 6.4 Language Reference, CALL statement); {page}"),
                "FUJITSU" => format!("NULL cannot be an argument of CALL: BY CONTENT takes only nonnumeric, hexadecimal and national literals, and BY REFERENCE and BY VALUE only identifiers (NetCOBOL 12.2 Language Reference, 6.4.6); {page}"),
                // A file of `--rules` which extends HITACHI with "refused".
                "HITACHI" if by == By::Value => format!("not supported: NULL BY VALUE, which COBOL2002 takes (言語 拡張仕様編 of 04-70, 25.4.5, syntax rule 1; 25.1.4, general rule 1 (e)), as these rules have calls.null-arguments = \"refused\"; {page}"),
                "HITACHI" => format!("NULL cannot be an argument of CALL other than BY VALUE: BY REFERENCE takes no constant, and NULL is a constant only BY VALUE (COBOL2002 言語 拡張仕様編 of 04-70, 25.4.5, syntax rule 1; 25.1.4, general rule 1 (e)); {page}"),
                _ => format!("NULL cannot be an argument of CALL here: COBOL 85 has no figurative constant NULL (ANSI X3.23-1985, IV-10), and cobc 3.2 -std=cobol85 refuses it; {page}"),
            }),
            None => error(node, format!("not supported: NULL as an argument of CALL, as these rules have no calls.null-arguments; {page}")),
        }
    }

    /// An argument which is not OMITTED: `node` is what is passed.
    pub(crate) fn argument_of(&mut self, node: &Rc<Tree>, by: By, size: Option<usize>, s: &Tree) -> Result<Argument> {
        if by == By::Value {
            return self.value_argument(node, size, s);
        }
        let is_length = self.length_of(node).is_some();
        if by == By::Content && !is_length && self.any_place(node, Length::Sent).is_ok_and(|p| self.is_unbounded_group(&p)) {
            return error(node, format!("{} cannot be passed BY CONTENT, as it has OCCURS UNBOUNDED (HRLHLHPDF40F; Enterprise COBOL 6.5 Language Reference, p. 209)", upper(node)));
        }
        // COBOL2002 passes a constant BY CONTENT as if BY REFERENCE: an alphanumeric one as an
        // item of its length, a numeric one and ZERO as a binary item of 4 bytes, a floating-point
        // one as COMP-2 (言語 拡張仕様編 of 04-70, 25.4.5, general rule 3). Which constants it
        // takes is checked with the model (syntax rule 1).
        let is_hitachi = by == By::Content && self.program.settings.rules.numeric_arguments == Some(cobaltite_rules::NumericArguments::Hitachi);
        if let Some(n) = self.floating_literal(node).filter(|_| is_hitachi && !is_length) {
            self.refuses_double(node)?;
            let kind = Kind::Floating(if self.rules.has_binary_floats { Floating::Long } else { Floating::HexadecimalLong });
            return Ok(self.copied(node, 8, Rc::new(kind), Operand::Number(n?, 16), Passing::Reference, s));
        }
        // [MF] A DBCS literal as an alphanumeric one (HRLHLHDBCS01S014): its bytes.
        let value = self.value_or_dbcs_literal(node)?.0;
        if let Some(at) = self.as_address(&value) {
            return self.passed_pointer(node, at, by == By::Reference, s);
        }
        let Value::Operand(operand) = value else { return unsupported(node) };
        // Its 4 or 8 bytes, whose value depends on their number too where the highest is the first (HRCDRHCDIR5S).
        if matches!(&operand, Operand::Item(p) if self.program.settings.return_code_untold && self.is_return_code(p)) {
            let how = if by == By::Reference { "REFERENCE" } else { "CONTENT" };
            return error(node, address_untold(&format!("RETURN-CODE as an argument BY {how}")));
        }
        let mut length = ArgumentLength::OfPlace;
        let (size, from) = match operand {
            Operand::Item(place) if by == By::Reference => {
                let length = self.argument_length(&place, false);
                let place = self.with_length(place, Length::Passed, node)?;
                return Ok(Argument { length, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: false, null: false, below_01: false });
            }
            // Its bytes as they are. [MF] The copy of a part which goes beyond its item is as long as that. Where only the run knows how
            // long it is, the copy has the size of the item, and the part has to end within it.
            Operand::Item(mut p) => {
                length = self.argument_length(&p, true);
                let mut size = p.size;
                let known = p.known_size();
                if let Some(part) = p.part.as_mut().filter(|part| part.can_leave_item) {
                    match known {
                        Some(n) => size = size.max(n),
                        None => part.can_leave_item = false,
                    }
                }
                (size, Operand::Item(Place { kind: Rc::new(Kind::Text), ..p }))
            }
            Operand::Text(t) | Operand::National(t) => (t.len(), Operand::Text(t)),
            Operand::Number(n, digits) if is_length || self.rules.passes_integers() => {
                // Only the integers of GnuCOBOL are in the order of the machine: the others have the highest byte first (`number_to_pass`).
                if self.rules.passes_integers() { self.needs("run.by-value", node)? } else { self.has_rule("run.by-value", node)? }
                let place = self.number_to_pass(n, digits, (is_length, false), None, node, s)?;
                return Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: true, null: false, below_01: false });
            }
            // Micro Focus: an integer of 32 bits, in COMP-X if it is not negative and in COMP if
            // it is, without the decimal point (HRLHLHPDF804 of Visual COBOL and Enterprise
            // Developer 4.0 to 11.0). Also with addresses of 64 bits: the sentence has no condition,
            // while the one on BY VALUE beside it tells 32 and 64 bits apart.
            Operand::Number(n, _) if self.program.settings.rules.numeric_arguments == Some(cobaltite_rules::NumericArguments::MicroFocus) => {
                if !(-(1i128 << 31)..1i128 << 32).contains(&n.value) {
                    return error(node, format!("not supported: {}, which does not fit in the 32 bits in which it is passed", text_of(node)));
                }
                let number = Number { repr: Repr::Binary, signed: n.value < 0, ..Number::counter(9) };
                let place = Place { kind: Rc::new(Kind::Number(number)), ..self.temporary(&text_of(node), 4) };
                self.for_the_call(&place);
                self.add(Operation::Move { from: Operand::Number(Decimal::new(n.value, 0), 9), to: vec![place.clone()] }, s);
                return Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: true, null: false, below_01: false });
            }
            Operand::Number(n, digits) if is_hitachi && !is_length => {
                if n.scale != 0 || digits > 9 {
                    return error(node, format!("{} cannot be passed BY CONTENT: it has to be an integer of up to 9 digits without a decimal point (COBOL2002 言語 拡張仕様編 25.4.5, syntax rule 1)", text_of(node)));
                }
                return Ok(self.copied(node, 4, Rc::new(Kind::Number(Number { repr: Repr::Binary, signed: true, ..Number::counter(9) })), Operand::Number(n, 9), Passing::Reference, s));
            }
            Operand::Figurative(Figurative::Zero) if is_hitachi => {
                return Ok(self.copied(node, 4, Rc::new(Kind::Number(Number { repr: Repr::Binary, signed: true, ..Number::counter(9) })), Operand::Number(Decimal::new(0, 0), 9), Passing::Reference, s));
            }
            _ => return unsupported(node),
        };
        let mut argument = self.copied(node, size, Rc::new(Kind::Text), from, Passing::Reference, s);
        argument.length = length;
        Ok(argument)
    }

    /// With a copy for the program.
    pub(crate) fn copied(&mut self, node: &Tree, size: usize, kind: Rc<Kind>, from: Operand, passing: Passing, s: &Tree) -> Argument {
        let place = Place { kind, ..self.temporary(&text_of(node), size) };
        self.for_the_call(&place);
        self.copies_parameter(&place, &from);
        self.add(Operation::Move { from, to: vec![place.clone()] }, s);
        Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing, is_copy: true, null: false, below_01: false }
    }

    /// [MF] A copy of a whole formal parameter, which is not made while the parameter is omitted (HRLHLHPDF60L, general
    /// rule 1c, which names no way of passing): see `Program::parameter_copies`.
    pub(crate) fn copies_parameter(&mut self, place: &Place, from: &Operand) {
        let is_known = self.dialect().omitted_arguments == cobaltite_rules::of_dialect::OmittedArguments::MicroFocus;
        if let (true, Operand::Item(p)) = (is_known, from) {
            let whole = p.part.is_none() && p.subscripts.is_empty() && p.cut.is_none() && matches!(p.area, Area::Parameter(_) | Area::Based(_));
            // An item which the parameter redefines, and which is where it is, stands for it.
            let number = |i: ItemId| match p.area {
                Area::Based(n) => self.based[n].parameter.filter(|_| self.based[n].has(i)),
                _ => self.number_of_parameter(i),
            };
            if let Some(n) = p.item.filter(|_| whole && place.size > 0).and_then(number) {
                self.parameter_copies.push((place.address, n));
            }
        }
    }

    /// A copy for a program which is called is what each call of a RECURSIVE program has of
    /// its own, as the program which is called uses it until it comes back.
    pub(crate) fn for_the_call(&mut self, copy: &Place) {
        if self.is_recursive && copy.size > 0 {
            self.local.push(copy.address..copy.address + copy.size);
        }
    }

    /// [MF] Whether BY REFERENCE ADDRESS OF this item passes a pointer of its own: with an item that is not a record of the
    /// linkage section it is "equivalent to passing the item BY CONTENT; the address of identifier-3 cannot be modified by the
    /// called subprogram" (HRLHLHPDF804).
    fn is_address_of_copy(&self, place: &Place) -> bool {
        let item = place.item.map(|i| &self.owner(place).program.items[i]);
        let is_record = item.is_some_and(|i| i.parent.is_none() && i.section == cobaltite_semantics::Section::Linkage);
        self.rules.by_value == ByValue::SystemArea && !(is_record && place.part.is_none())
    }

    /// A pointer, ADDRESS OF or NULL.
    fn passed_pointer(&mut self, node: &Rc<Tree>, at: Address, by_reference: bool, s: &Tree) -> Result<Argument> {
        // The program gets the bytes of the address, also of the special register, which is no item of this program.
        self.uses_unsettled("run.byte-order");
        let below_01 = matches!(&at, Address::In(p) if p.item.is_some_and(|i| self.owner(p).program.items[i].parent.is_some()));
        // Its length is not told under rules without a platform (a pointer or an address whose size is not known).
        let length = match &at {
            Address::In(p) => self.argument_length(p, !by_reference),
            _ => ArgumentLength::OfPlace,
        };
        let place = match (&at, by_reference) {
            (Address::In(p), true) => p.clone(),
            // The program gets the special register, and can change it.
            (Address::Of(p), true) if !self.rules.has_gnucobol_pointers() && !self.is_address_of_copy(p) => self.passed_register(node)?,
            // For cobc it does not.
            (Address::In(_) | Address::Of(_), _) => {
                let place = self.passed_address(node, at, s)?;
                return Ok(Argument { length, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: true, null: false, below_01: false });
            }
            _ => return unsupported(node),
        };
        Ok(Argument { length, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: false, null: false, below_01 })
    }

    /// A numeric literal or the length of an item, as the number which a program gets: for
    /// GnuCOBOL a COMP-5 item of 4 or 8 bytes without the decimal point, and BY VALUE always
    /// of 8. For Micro Focus BY VALUE one of COMP-5 with a sign, which fills the system area,
    /// also without the decimal point (HRLHLHPDF804); with `size`, of SIZE, it has that many
    /// bytes. Otherwise a binary one of 4 bytes, which for IBM is unsigned for a length.
    pub(crate) fn number_to_pass(&mut self, mut n: Decimal, digits: u32, (is_length, is_value): (bool, bool), size: Option<usize>, node: &Tree, s: &Tree) -> Result<Place> {
        let is_integer = self.rules.passes_integers() || is_value && self.rules.by_value == ByValue::SystemArea;
        let (number, size, digits) = if self.rules.passes_integers() {
            if i64::try_from(n.value).is_err() {
                return error(node, format!("{} is too large to be passed", text_of(node)));
            }
            let is_short = !is_value && n.scale <= 0 && i32::try_from(n.value).is_ok();
            let (digits, size) = if is_short { (9, 4) } else { (18, 8) };
            (self.native(digits), size, digits)
        } else if is_integer {
            // One paragraph of the manual has signed BINARY in place of COMP-5, but the syntax
            // rules tell COMP-5, and that a program which describes it without a sign gets a
            // large number for a negative one: that is the order of the bytes of COMP-5. The
            // example HRLHLHEXAM02 passes 99 to 9(4) COMP-5, and older manuals, such as that of
            // Net Express 3.0, tell COMP-5 also where they tell of integers.
            // SIZE tells how many bytes it has, else it fills the system area (HRLHLHPDF804, and
            // Visual COBOL 3.0 and 6.0, which tell COMP-5 here too). The syntax rules allow no
            // more than the area has.
            let Some(area) = self.address_size() else { return error(node, "the length of addresses is not known") };
            if !matches!(area, 4 | 8) {
                return error(node, format!("not supported: a system area of {area} bytes"));
            }
            // LITVAL-SIZE"1" to "3" (HRCDRHCDIR47): a numeric literal without SIZE has that many bytes. Its options
            // refuse it with addresses of 8 bytes, unless P64 came after it; a given "4" is kept as such for this.
            let literal_size = self.program.settings_at(s).literal_value_size.filter(|_| !is_length && size.is_none());
            if literal_size.is_some() && area == 8 {
                let why = "as the page of LITVAL-SIZE does not tell whether it or the system area of 8 bytes counts (HRCDRHCDIR47, HRLHLHPDF804)";
                // The point UDI038 of the registry, as where the options refuse LITVAL-SIZE after P64 (ledger T0361).
                let place = format!("not supported: {} BY VALUE without SIZE with LITVAL-SIZE, {why}", text_of(node));
                return error(node, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UDI038", &self.program.settings.rules.unspecified), &place));
            }
            self.fits_untold_area(size.unwrap_or(0), &format!("{} BY VALUE", text_of(node)), node)?;
            if size.or(literal_size).is_none() && !(i32::MIN as i128..1 << 32).contains(&n.value) {
                self.fits_untold_area(8, &format!("{} BY VALUE", text_of(node)), node)?;
            }
            let size = size.or(literal_size).unwrap_or(area);
            if !(1..=area).contains(&size) {
                return error(node, format!("{} cannot be passed BY VALUE in {size} bytes: it has to be from 1 to {area}", text_of(node)));
            }
            // A program which describes it with a sign can take the highest bit as one, and one which does not gets a large number
            // for a negative one (HRLHLHPDF804): so the bytes can hold all that they hold without a sign too.
            let largest = (1i128 << (8 * size - 1)) - 1;
            let all = 1i128 << (8 * size);
            if !(-largest - 1..all).contains(&n.value) {
                let bytes = if size == 1 { "byte" } else { "bytes" };
                return error(node, format!("{} does not fit in the {size} {bytes} in which it is passed BY VALUE", text_of(node)));
            }
            if n.value > largest {
                n.value -= all;
            }
            let digits = largest.to_string().len() as u32;
            (self.native(digits), size, digits)
        } else {
            if n.scale > 0 || digits > 9 {
                return error(node, format!("{} cannot be passed BY VALUE: it has to be an integer with at most 9 digits", text_of(node)));
            }
            let signed = !is_length || self.rules.by_value == ByValue::SystemArea;
            (Number { repr: Repr::Binary, signed, ..Number::counter(9) }, 4, 9)
        };
        let place = Place { kind: Rc::new(Kind::Number(number)), ..self.temporary(&text_of(node), size) };
        self.for_the_call(&place);
        let from = Operand::Number(Decimal::new(n.value, if is_integer { 0 } else { n.scale }), digits);
        self.add(Operation::Move { from, to: vec![place.clone()] }, s);
        Ok(place)
    }

    /// `size` is that of SIZE, which only a numeric literal can have (HRLHLHPDF804).
    fn value_argument(&mut self, node: &Rc<Tree>, size: Option<usize>, s: &Tree) -> Result<Argument> {
        self.needs("run.by-value", node)?;
        if let Some(p) = self.any_place(node, Length::Sent).ok().filter(crate::external_float::place_external_float) {
            return error(node, format!(
                "not yet: CALL BY VALUE of the external floating-point item {}: BY VALUE takes a class numeric, object or pointer item (HRLHLHPDF804)",
                p.name
            ));
        }
        // [MF] Not yet, as the other ways to pass it.
        if cobaltite_semantics::is_program_address(node) || only(node).is_ok_and(|n| cobaltite_semantics::is_program_address(&n)) {
            return unsupported(node);
        }
        let text = text_of(node);
        let is_length = self.length_of(node).is_some();
        // "Use the BY VALUE LENGTH OF directory-name SIZE 4 construct" (HRCLRHCALL2C); HRLHLHPDF804 has SIZE after a literal.
        if size.is_some() && !is_length && !matches!(self.number_value(node)?, Value::Operand(Operand::Number(..))) {
            return error(node, format!("SIZE can only follow a numeric literal, and not {text}"));
        }
        if let Some(n) = self.floating_literal(node).filter(|_| !is_length) {
            self.refuses_double(node)?;
            if self.rules.passes_integers() {
                return error(node, "not supported: a literal in floating point BY VALUE, as cobc passes something else");
            }
            if self.rules.by_value == ByValue::SystemArea {
                return error(node, "a number in floating point cannot be passed BY VALUE");
            }
            let kind = Kind::Floating(if self.rules.has_binary_floats { Floating::Long } else { Floating::HexadecimalLong });
            let from = Operand::Number(n?, 16);
            return Ok(self.copied(node, 8, Rc::new(kind), from.clone(), Passing::Value(from), s));
        }
        // A b"" literal too: SIZE, LITVAL-SIZE or the system area tells its bytes (HRLHLHPDF804), not its digits.
        let value = self.number_value(node)?;
        if let Some(at) = self.as_address(&value) {
            if self.rules.has_gnucobol_pointers() && !matches!(at, Address::In(_)) {
                return error(node, "not supported: an address BY VALUE which is not in a pointer, as cobc passes something else");
            }
            let from = match &at {
                Address::In(p) => p.clone(),
                _ => Place { name: text.clone(), ..self.passed_address(node, at.clone(), s)? },
            };
            let place = self.passed_address(node, at, s)?;
            return Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Value(Operand::Item(from)), is_copy: true, null: false, below_01: false });
        }
        let Value::Operand(operand) = value else { return unsupported(node) };
        let given = match operand {
            Operand::Figurative(Figurative::Zero) => Operand::Number(Decimal::new(0, 0), 1),
            other => other,
        };
        let (size, kind, from) = match &given {
            Operand::Number(n, digits) => {
                let place = self.number_to_pass(*n, *digits, (is_length, true), size, node, s)?;
                return Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Value(given.clone()), is_copy: true, null: false, below_01: false });
            }
            Operand::Item(p) if self.rules.by_value == ByValue::SystemArea => {
                let area = self.address_size().unwrap_or(0);
                if crate::external_float::place_external_float(p) {
                    return error(node, format!(
                        "not yet: CALL BY VALUE of the external floating-point item {}: BY VALUE takes a class numeric, object or pointer item (HRLHLHPDF804)",
                        p.name
                    ));
                }
                if matches!(&*p.kind, Kind::Floating(_)) {
                    return error(node, format!("{text} cannot be passed BY VALUE, as it is in floating point"));
                }
                if p.part.is_some() {
                    return error(node, format!("not supported: a part of {} BY VALUE", p.name));
                }
                if self.program.settings.return_code_untold && self.is_return_code(p) {
                    return error(node, address_untold("RETURN-CODE as an argument BY VALUE"));
                }
                self.fits_untold_area(p.size, &format!("{text} BY VALUE"), node)?;
                if p.size > area {
                    return error(node, format!("{text} cannot be passed BY VALUE, as it has more than {area} bytes"));
                }
                // Binary numbers become COMP-5, and the program which is called has them in the
                // usage of its parameter: the same as giving them that usage at once. The bytes
                // are copied as they are, as a MOVE could cut a binary number to its picture.
                let bytes = Operand::Item(Place { kind: Rc::new(Kind::Text), ..p.clone() });
                let mut a = self.copied(node, p.size, Rc::new(Kind::Text), bytes, Passing::Value(given.clone()), s);
                a.place.kind = p.kind.clone();
                return Ok(a);
            }
            Operand::Item(p) => match (&*p.kind, self.rules.passes_integers()) {
                (Kind::Floating(_), _) => (p.size, p.kind.clone(), given.clone()),
                (Kind::Number(n), true) => {
                    if n.digits > 18 {
                        return error(node, format!("not supported: {text} BY VALUE, as it has more than 18 digits"));
                    }
                    // The decimal point does not count, and of most items only 4 bytes are used.
                    let mut from = Place { kind: Rc::new(Kind::Number(Number { scale: 0, ..*n })), ..p.clone() };
                    if is_little(n).is_none() {
                        let short = self.counter(&text, 9);
                        self.add(Operation::Move { from: Operand::Item(from), to: vec![short.clone()] }, s);
                        from = short;
                    }
                    (8, Rc::new(Kind::Number(self.native(18))), Operand::Item(from))
                }
                // cobc takes it as BY CONTENT, and says so.
                (_, true) => {
                    let from = Operand::Item(Place { kind: Rc::new(Kind::Text), ..p.clone() });
                    return Ok(self.copied(node, p.size, Rc::new(Kind::Text), from, Passing::Reference, s));
                }
                (Kind::Number(n), false) if is_little(n).is_some() => (p.size, p.kind.clone(), given.clone()),
                (Kind::Text | Kind::RightText | Kind::National | Kind::RightNational | Kind::Number(_), false) if self.is_one_character(p) => {
                    let kind = Rc::new(if p.kind.is_national() { Kind::National } else { Kind::Text });
                    let from = Operand::Item(Place { kind: kind.clone(), ..p.clone() });
                    (width(p), kind, from)
                }
                _ => return error(node, format!("{text} cannot be passed BY VALUE: it has to be binary, COMP-1, COMP-2 or one character")),
            },
            Operand::Text(t) if self.rules.passes_integers() => {
                return Ok(self.copied(node, t.len(), Rc::new(Kind::Text), given.clone(), Passing::Reference, s));
            }
            // Both rules of HRLHLHPDF804 hold (since Visual COBOL 6.0; 4.0 and 5.0 only have the
            // first): fewer than 8 characters, and at most the bytes of the system area, 4 or 8.
            // With 4 the second is the stricter one; with 8 the first refuses 8 alphanumeric
            // characters.
            Operand::Text(t) | Operand::National(t) if self.rules.by_value == ByValue::SystemArea => {
                let area = self.address_size().unwrap_or(0);
                self.fits_untold_area(t.len(), &format!("{text} BY VALUE"), node)?;
                if t.len() > area {
                    return error(node, format!("{text} cannot be passed BY VALUE, as it has more than {area} bytes"));
                }
                let characters = if matches!(given, Operand::National(_)) { t.len() / 2 } else { t.len() };
                if characters >= 8 {
                    return error(node, format!("{text} cannot be passed BY VALUE, as it has 8 characters or more"));
                }
                let kind = if matches!(given, Operand::National(_)) { Kind::National } else { Kind::Text };
                (t.len(), Rc::new(kind), given.clone())
            }
            Operand::Text(t) if t.len() == 1 => (1, Rc::new(Kind::Text), given.clone()),
            Operand::National(t) if t.len() == 2 => (2, Rc::new(Kind::National), given.clone()),
            Operand::Figurative(_) if self.rules.by_value == ByValue::AsDescribed => (1, Rc::new(Kind::Text), given.clone()),
            _ => return unsupported(node),
        };
        Ok(self.copied(node, size, kind, from, Passing::Value(given.clone()), s))
    }

    /// An alphanumeric or national item of one character, or such a part of an item.
    fn is_one_character(&self, p: &Place) -> bool {
        match &p.part {
            Some(part) => matches!(&part.length, Some(Expression::Number(n)) if n.to_integer() == Some(1)),
            None => {
                let is_group = p.item.is_some_and(|i| self.owner(p).program.items[i].is_group());
                p.size == width(p) && !is_group && !matches!(&*p.kind, Kind::Number(_))
            }
        }
    }

    pub fn cancel(&mut self, s: &Rc<Tree>) -> Result<()> {
        // [ACU] CANCEL ALL and CANCEL SORT (formats 2 and 3, p. 6-118) name no program.
        if nodes(s).is_empty() {
            return unsupported(s);
        }
        self.needs("run.program-names", s)?;
        // NODYNAM of Micro Focus.
        if self.program.settings.ignores_cancel {
            // The names must still be those of programs.
            return nodes(s).iter().try_for_each(|n| self.name_of_program(n).map(drop));
        }
        let named = |n: &Rc<Tree>| {
            let name = self.name_of_program(n)?;
            self.is_no_cut_program(&name, "CANCEL", n)?;
            self.not_cut(name, n, "CANCEL")
        };
        let programs = nodes(s).iter().map(named).collect::<Result<Vec<_>>>()?;
        self.add(Operation::Cancel { programs }, s);
        Ok(())
    }
}

pub(crate) fn is_blank(b: u8) -> bool {
    b == b' ' || b == 0
}

/// The bytes of one character.
fn width(p: &Place) -> usize {
    if p.kind.is_national() { 2 } else { 1 }
}

/// For IBM a DISPLAY does not have this phrase, so one after it belongs to the
/// CALL. The grammar, which is for all dialects, gives it to the DISPLAY.
pub fn misplaced(body: &Rc<Tree>) -> Option<Rc<Tree>> {
    let last = nodes(body).pop().filter(|n| n.is_node_named("statement"))?;
    last.child_named("displayStatement")?.child_named("notOnException")
}

impl CutName {
    /// What is not supported if a statement has `name`, where that is, or can be, the whole name of this program.
    pub(crate) fn refused(&self, name: &NameGiven, what: &str) -> Option<String> {
        let CutName { written, cut, most } = self;
        let of_item = match name {
            NameGiven::Text(text) => written.eq_ignore_ascii_case(text).then(String::new)?,
            NameGiven::Item(item, size, encoding) => {
                let length = cobaltite_core::util::encode_with(written, encoding.as_deref()).map_or(written.len(), |b| b.len());
                (length <= *size).then(|| format!("a name in {item}, which can have "))?
            }
        };
        Some(format!(
            "not supported: {what} of {of_item}{written}, the word of PROGRAM-ID which IDENTIFIERLEN\"{most}\" cuts to {cut} (GUID-E0DE015B), \
             while this name is not cut (HRCDRHCDIR99): the system then looks for a file with that name (HRLHLHPDF902), which is not known here"
        ))
    }
}

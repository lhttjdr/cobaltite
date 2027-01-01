//! An item moved to an item, by the rules of MOVE: with which kinds the runtime moves the bytes, or why it cannot be. No [`Lowerer`] is needed for
//! the question, as the receiver can be in another program, which is known only when those of a run are together (design/move-arithmetic.md; its
//! first such user is design/calls.md, "The values of CHAIN USING").
//!
//! [`Lowerer::traits`] tells what the items are, [`Lowerer::move_rules`] what the dialect and the directives say at a statement; [`of_items`]
//! answers for a pair, [`stops`] tells at which values the statement ends, and [`cut_number`] through which number the value goes.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::unspecified::{registry, Decision, Policy};
use cobaltite_rules::Surroundings;
use cobaltite_runtime::{Class, DbcsForm, Figurative, Kind, Number, Repr, Signs};
use cobaltite_semantics as sem;

use crate::conditions::{has_space, is_zoned};
use crate::lower::Lowerer;
use crate::syntax::Result;
use crate::statements::{can_move, is_number_for_de_edit, not_all_digits};
use crate::{Condition, Operand, Place};

/// Or why not.
pub(crate) type Answer<T> = std::result::Result<T, String>;

/// What MOVE asks of an item and its [`Place`] does not tell.
#[derive(Clone, Debug, Default)]
pub struct Traits {
    /// A declared group, or the result of a function which is one: its bytes are moved.
    pub is_group: bool,
    /// See [`Lowerer::is_plain_group`]: also a record which is described more than once, and others without an item.
    pub is_plain_group: bool,
    /// See [`Lowerer::is_group_of`].
    pub sends_group: bool,
    /// USAGE BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE.
    pub is_binary_char: bool,
    /// A number with USAGE COMP-5 and a numeric picture.
    pub is_comp_5: bool,
    /// What the table of MOVE takes it for.
    pub in_table: Option<sem::moves::InTable>,
}

/// A place with its traits, for who keeps both.
#[derive(Clone, Debug)]
pub struct Described {
    pub place: Place,
    pub traits: Traits,
}

impl Described {
    pub fn seen(&self) -> Seen<'_> {
        Seen { place: &self.place, traits: &self.traits }
    }

    /// How many bytes the packed number has through which a value can go to it, see [`cut_number`].
    pub fn cut_size(&self) -> Option<usize> {
        cut_number(false, self.seen(), true).map(|(_, size)| size)
    }
}

/// The same, borrowed.
#[derive(Clone, Copy)]
pub struct Seen<'a> {
    pub place: &'a Place,
    pub traits: &'a Traits,
}

/// What a MOVE at a statement asks the dialect and the directives.
#[derive(Clone, Debug)]
pub struct MoveRules {
    is_micro_focus: bool,
    /// [MF] SIGNDISCARD
    sign_discard: bool,
    /// [MF] RM
    pub(crate) rm: bool,
    /// [MF] NCHAR
    pub(crate) nchar: bool,
    /// [MF] TRUNC"ACU"
    cuts_comp_5: bool,
    /// [MF] PIC X(8) COMP-X has 18 digits, as the page of the edition tells.
    eight_bytes_have_18_digits: bool,
    /// [MF] DE-EDIT"1"
    ignores_pictures: bool,
    /// [MF] HOST-NUMMOVE
    host_num_move: bool,
    /// [MF] SPZERO
    spaces_zero: bool,
    is_ebcdic: bool,
    /// Which kinds the dialect moves to which.
    pub(crate) table: cobaltite_rules::Pairs,
}

/// How the bytes are moved.
#[derive(Clone, Debug)]
pub(crate) struct Kinds {
    pub from: Rc<Kind>,
    pub to: Rc<Kind>,
    /// [MF] DE-EDIT"1": the sending item has to have only digits, see [`all_digits`].
    pub has_digits_only: bool,
    /// [MF] The bytes of DBCS characters, by the rules of these.
    pub is_dbcs: bool,
    /// [MF] By the point UAR021, which the policy accepts.
    pub by_accepted_point: bool,
}

/// The answer for an item moved to an item.
#[derive(Clone, Debug)]
pub(crate) enum Moved {
    Moves(Kinds),
    /// The page allows it and the runtime does it, but MOVE does not do it yet, in these words.
    NotInMove(Kinds, String),
    Refused(String),
}

/// `kind`, as the item which is moved is taken for characters.
fn raw(kind: &Rc<Kind>) -> Rc<Kind> {
    match &**kind {
        Kind::Text | Kind::RightText => kind.clone(),
        _ => Rc::new(Kind::Text),
    }
}

/// How `from` is moved to `to`. If one of the two is a group, the bytes are moved as they are, even if the other one is a number: only
/// JUSTIFIED still counts. A national group is like an item with its characters.
pub(crate) fn of_items(from: Seen, to: Seen, rules: &MoveRules, policy: &Policy) -> Moved {
    match kinds(from, to, rules, policy) {
        Ok(kinds) => Moved::Moves(kinds),
        Err(text) => match only_not_in_move(from, to, rules, policy) {
            Some(kinds) => Moved::NotInMove(kinds, text),
            None => Moved::Refused(text),
        },
    }
}

fn kinds(from: Seen, to: Seen, rules: &MoveRules, policy: &Policy) -> Answer<Kinds> {
    let (a, b) = (from.place, to.place);
    binary_to_characters(from, b, rules)?;
    let is_dbcs = dbcs_move(&Operand::Item(a.clone()), (b, to.traits.is_group), false, rules.nchar)?;
    let (mut sent, mut got) = (a.kind.clone(), b.kind.clone());
    let mut has_digits_only = false;
    if !is_dbcs {
        let is_wide = |k: &Kind| k.is_national() || matches!(k, Kind::Dbcs(..));
        let is_signed_zoned = is_zoned(a) && matches!(&*a.kind, Kind::Number(n) if n.signed);
        if from.traits.is_group || is_wide(&got) && from.traits.is_plain_group {
            got = raw(&got);
        } else if to.traits.is_group && rules.sign_discard && is_signed_zoned {
            // SIGNDISCARD of Micro Focus (GUID-FC4EC52A): the group is taken as an alphanumeric item.
        } else if to.traits.is_group || is_wide(&sent) && to.traits.is_plain_group {
            sent = raw(&sent);
        }
        if rules.ignores_pictures && sent.numeric_editing().is_some() && is_number_for_de_edit(&got) {
            sent = digits_as_they_stand(a, policy)?;
            has_digits_only = true;
        }
        if let Some(kind) = right_text_with_rm(matches!(&*sent, Kind::Text | Kind::RightText), &b.name, &got, rules.rm)? {
            got = kind;
        }
        can_move(&Operand::Item(Place { kind: sent.clone(), ..a.clone() }), &b.name, &got)?;
    }
    let is_number = matches!(&*got, Kind::Number(_) | Kind::Floating(_)) || got.numeric_editing().is_some();
    let by_accepted_point = !is_number && has_eight_bytes(&sent, a.size, rules.is_micro_focus, rules.eight_bytes_have_18_digits);
    if by_accepted_point {
        digits_of_eight_bytes(&a.name, "moved to characters", policy)?;
    }
    if matches!(&*got, Kind::Dbcs(None, ..)) && b.part.is_none() && a.part.is_none() && a.size < b.size {
        let text = "as it is not known which spaces DBCS items have";
        return Err(format!("not supported: moving the shorter {} to {}, {text}", a.name, b.name));
    }
    Ok(Kinds { from: sent, to: got, has_digits_only, is_dbcs, by_accepted_point })
}

/// The pairs of [`Moved::NotInMove`], which the table of HRLHLHPDFA02 has with "Yes": characters and numeric-edited items to COMP-1 and COMP-2,
/// and to an external floating-point item the numbers which only as the sender to characters are refused.
fn only_not_in_move(from: Seen, to: Seen, rules: &MoveRules, policy: &Policy) -> Option<Kinds> {
    if from.traits.is_group || to.traits.is_group {
        return None;
    }
    let (sent, got) = (&from.place.kind, &to.place.kind);
    let as_they_are = |from: Rc<Kind>, has_digits_only| Some(Kinds { from, to: got.clone(), has_digits_only, is_dbcs: false, by_accepted_point: false });
    match (&**sent, &**got) {
        // The point UDI033 is refused here as at any number.
        (k, Kind::Floating(_)) if k.numeric_editing().is_some() && rules.ignores_pictures => as_they_are(digits_as_they_stand(from.place, policy).ok()?, true),
        (k, Kind::Floating(_)) if k.numeric_editing().is_some() || matches!(k, Kind::Text | Kind::RightText) => as_they_are(sent.clone(), false),
        (Kind::Number(_), Kind::ExternalFloat(_)) => as_they_are(sent.clone(), false),
        _ => None,
    }
}

/// [MF] "If identifier-1 is a data item described with USAGE BINARY-CHAR, USAGE BINARY-SHORT, USAGE BINARY-LONG or USAGE
/// BINARY-DOUBLE, identifier-2 must be a numeric or numeric-edited item" (HRLHLHPDFA02), so a group is none either.
fn binary_to_characters(from: Seen, to: &Place, rules: &MoveRules) -> Answer<()> {
    let is_number = matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) || to.kind.numeric_editing().is_some();
    if !rules.is_micro_focus || is_number || from.place.part.is_some() || !from.traits.is_binary_char {
        return Ok(());
    }
    Err(format!(
        "{} cannot be moved to {}: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a \
         numeric or numeric-edited item (HRLHLHPDFA02)",
        from.place.name, to.name
    ))
}

/// With RM of Micro Focus characters go to a numeric item as to one which is alphanumeric and justified right, filled with spaces on the left
/// (BKCGCGRMCIS002F002 of Visual COBOL 8.0, HRLHLHDRMF01U917). The pages show it for USAGE DISPLAY only. `None`: the kind stays.
pub(crate) fn right_text_with_rm(is_characters: bool, name: &str, kind: &Kind, rm: bool) -> Answer<Option<Rc<Kind>>> {
    match kind {
        Kind::Number(n) if is_characters && rm => match n.repr {
            Repr::Zoned(_) => Ok(Some(Rc::new(Kind::RightText))),
            _ => Err(format!("not supported: moving characters to {name} with RM, as it is not of USAGE DISPLAY")),
        },
        _ => Ok(None),
    }
}

/// [MF] Whether it is PIC X(8) COMP-X or COMP-5 where the point UAR021 holds: from 4.0 on HRLHLHPDF40Q has 17 numbers of digits for 16 sizes, and
/// both 18 and 19 can be that of 8 bytes.
pub(crate) fn has_eight_bytes(kind: &Kind, size: usize, is_micro_focus: bool, have_18_digits: bool) -> bool {
    is_micro_focus
        && !have_18_digits
        && size == 8
        && matches!(kind, Kind::Number(n) if matches!(n.repr, Repr::Wrapped { .. }) && n.scale == 0 && n.digits == Number::digits_held(8))
}

/// Where UAR021 is asked, with what is done with the item: `how`.
pub(crate) fn eight_bytes(name: &str, how: &str) -> String {
    format!("not supported: {name}, PIC X(8) COMP-X or COMP-5, {how}, as it is not told whether it has 18 or 19 digits (HRLHLHPDF40Q)")
}

/// The point UAR021, whose value is 18. Who can tell a warning does so where it is accepted.
fn digits_of_eight_bytes(name: &str, how: &str, policy: &Policy) -> Answer<()> {
    match registry().decide("UAR021", policy) {
        Decision::Accept { .. } => Ok(()),
        Decision::Refuse(refusal) => Err(refusal.with(&eight_bytes(name, how))),
    }
}

/// The refusal of the point UDI033 at `place`: it has no value which a level could accept.
pub(crate) fn de_edit_refusal(place: &str, policy: &Policy) -> String {
    crate::syntax::refused_point(registry().decide("UDI033", policy), place)
}

/// [MF] The edited item `p` as the sender of a MOVE to a number or an edited number with DE-EDIT"1", which "ignores the
/// PICTURE clause of the sending field" (HRCDRHCDIR2K): the unsigned integer whose digits it holds. What it does with
/// other characters is not told, the point UDI033: refused here where the picture always has one, and else when the MOVE
/// runs ([`all_digits`]).
fn digits_as_they_stand(p: &Place, policy: &Policy) -> Answer<Rc<Kind>> {
    let refused = |why: &str| Err(de_edit_refusal(&format!("not supported: moving {} with DE-EDIT\"1\", {why}", p.name), policy));
    match &*p.kind {
        Kind::Edited(e) if !e.can_be_all_digits() => refused("as its picture always has a character which is no digit"),
        Kind::Edited(_) if p.size > 38 => refused("as it has more than 38 digits"),
        Kind::Edited(e) => Ok(Rc::new(Kind::Edited(e.clone().with_digits_as_they_stand()))),
        // A national edited item is refused for Micro Focus before this (`national.rs`).
        _ => unreachable!("an edited item of Micro Focus"),
    }
}

/// [MF] The condition under which a move with [`Kinds::has_digits_only`] ends the run, and in which words.
pub(crate) fn all_digits(p: &Place, rules: &MoveRules, policy: &Policy) -> (Condition, String) {
    let zero = if rules.is_ebcdic { 0xF0 } else { b'0' };
    let digits: Vec<u8> = (zero..=zero + 9).collect();
    let place = Place { kind: Rc::new(Kind::Text), ..p.clone() };
    (Condition::Not(Box::new(Condition::Characters(place, digits.into()))), not_all_digits(&p.name, policy))
}

/// HOST-NUMMOVE of Micro Focus: a numeric item of USAGE DISPLAY which is moved stops the
/// program if its characters are not a valid number, as the page tells only that it is like
/// the mainframe for "a subset" of such moves (HRCDRHCDIR8U): what they give is not known.
/// These are the conditions, in their order, each with the words in which the run ends.
pub(crate) fn stops(p: &Place, rules: &MoveRules) -> Vec<(Condition, String)> {
    let mut out = Vec::new();
    if !rules.host_num_move || !is_zoned(p) {
        return out;
    }
    // [MF] With SPZERO too: no page tells which of the two counts for spaces (HRCDRHCDIR8U, HRCDRHCDIR64).
    if rules.spaces_zero {
        let text = format!("not supported: moving {} with spaces in it, with HOST-NUMMOVE and SPZERO of Micro Focus, as no page tells which of the two counts then (HRCDRHCDIR8U, HRCDRHCDIR64)", p.name);
        out.push((has_space(rules.is_ebcdic, p), text));
    }
    let text = format!("not supported: moving {} with HOST-NUMMOVE, as its characters are not a valid number", p.name);
    out.push((Condition::Not(Box::new(Condition::Class(p.clone(), Class::Numeric))), text));
    out
}

/// With `run.comp-5-moves = "picture"` (`TRUNC"ACU"` of Micro Focus, `cuts`) a MOVE to a COMP-5 item cuts the number to the digits of its picture,
/// in decimal. It goes there through this packed number ([`packed_number`]) of so many bytes. A group which is sent makes it a move of bytes, which
/// cuts nothing.
pub(crate) fn cut_number(sends_group: bool, to: Seen, cuts: bool) -> Option<(Rc<Kind>, usize)> {
    let Kind::Number(n) = &*to.place.kind else { return None };
    if !cuts || sends_group || !to.traits.is_comp_5 {
        return None;
    }
    Some((Rc::new(Kind::Number(packed_number(n))), n.digits as usize / 2 + 1))
}

/// The packed number which cuts a value to the digits of `n`, of `digits / 2 + 1` bytes. For a number which wraps it has a sign, which stays on the way,
/// as it would get it even with an unsigned picture.
pub(crate) fn packed_number(n: &Number) -> Number {
    Number { repr: Repr::Packed, signed: n.signed || matches!(n.repr, Repr::Wrapped { .. }), signs: Signs::Ascii, ..*n }
}

/// Whether an item of this kind is a number with USAGE COMP-5 and a numeric picture, which [`cut_number`] is for.
pub(crate) fn is_comp_5(item: &sem::DataItem, kind: &Kind) -> bool {
    let is_numeric = item.picture.as_ref().is_some_and(|p| p.category == sem::Category::Numeric);
    item.usage == sem::Usage::NativeBinary && is_numeric && matches!(kind, Kind::Number(_))
}

/// Why an object reference is not moved.
pub(crate) fn object_sent(name: &str) -> String {
    format!("{name} is an object reference, which is set with SET, not moved")
}

/// Why nothing is moved to one.
pub(crate) fn object_received(name: &str) -> String {
    format!("{name} is an object reference, which only SET, INVOKE and conditions can have")
}

/// How an operand of CHAIN USING is moved to its parameter.
#[derive(Clone, Debug)]
pub struct Value {
    /// The conditions under which the run ends before it is moved, each with its words.
    pub stops: Vec<(Condition, String)>,
    pub from: Rc<Kind>,
    /// The number through which it goes, with the bytes it has.
    pub through: Option<(Rc<Kind>, usize)>,
    pub to: Rc<Kind>,
    /// The bytes of the parameter.
    pub size: usize,
    /// The bytes of a longer record which redefines the parameter, where the move copies characters from the left: those of the operand
    /// behind the parameter are there then.
    pub most: Option<usize>,
}

impl Value {
    /// How many bytes the parameter has in the new run unit, `passed` being those of the operand: as many as it has itself, and what was passed as
    /// far as a longer record over it shows it (HRLHLHDPF602: what a description has beyond "the corresponding data item" is unpredictable). Behind
    /// a value which was converted nothing is told.
    pub fn storage(&self, passed: usize) -> usize {
        self.most.map_or(self.size, |most| passed.clamp(self.size, most))
    }
}

/// [MF] What the MOVE of the operand `from` of a CHAIN to the parameter `to` does (HRLHLHPDF806), or why it cannot be. `rules` are those of the
/// CHAIN. What the page allows and only MOVE does not do yet is done. `longest`: the bytes of the longest record at the parameter.
pub(crate) fn of_chain(from: Seen, to: Seen, longest: usize, rules: &MoveRules, policy: &Policy) -> Answer<Value> {
    let (a, b) = (from.place, to.place);
    match (&*a.kind, &*b.kind) {
        (Kind::Object, Kind::Object) => {}
        (Kind::Object, _) => return Err(object_sent(&a.name)),
        (_, Kind::Object) => return Err(object_received(&b.name)),
        _ => {}
    }
    // What `check` asks for a written MOVE, whose error stops the program.
    if let (Some(x), Some(y)) = (&from.traits.in_table, &to.traits.in_table) {
        if let Some(text) = sem::moves::refused(&rules.table, (&a.name, x), (&b.name, y)) {
            return Err(text);
        }
    }
    // Also from a group, of which the bytes would be moved.
    if matches!(&*b.kind, Kind::Pointer(_)) {
        can_move(&Operand::Item(a.clone()), &b.name, &b.kind)?;
    }
    let through = cut_number(from.traits.sends_group, to, rules.cuts_comp_5);
    let moved = match &through {
        Some((kind, size)) => {
            let place = Place { kind: kind.clone(), size: *size, ..b.clone() };
            of_items(from, Seen { place: &place, traits: &Traits::default() }, rules, policy)
        }
        None => of_items(from, to, rules, policy),
    };
    let kinds = match moved {
        Moved::Moves(kinds) | Moved::NotInMove(kinds, _) => kinds,
        Moved::Refused(text) => return Err(text),
    };
    let mut stops = stops(a, rules);
    stops.extend(kinds.has_digits_only.then(|| all_digits(a, rules, policy)));
    let from_the_left = match (&*kinds.from, &*kinds.to) {
        (_, Kind::Text) | (Kind::Dbcs(_, DbcsForm::Left, _), Kind::Dbcs(_, DbcsForm::Left, _)) => through.is_none(),
        _ => false,
    };
    let to = if through.is_some() { b.kind.clone() } else { kinds.to };
    Ok(Value { stops, from: kinds.from, through, to, size: b.size, most: (from_the_left && longest > b.size).then_some(longest) })
}

/// Whether MOVE takes the item for a group: a group, and a level 66 which "RENAMES ... THRU" several items or renames a group (HRLHLHPDF40L;
/// Enterprise COBOL 6.4 Language Reference, p. 257; X3.23-1985 in FIPS 21-2, PDF p. 271). Without the rule `run.renames-moves = "group"` a level 66 is an
/// alphanumeric item, as cobc 3.2 takes it.
pub(crate) fn is_group_item(program: &sem::Program, item: sem::ItemId, renames_are_groups: bool) -> bool {
    let item = &program.items[item];
    match item.renames {
        Some((first, last)) if renames_are_groups => first != last || is_group_item(program, first, renames_are_groups),
        _ => item.is_group(),
    }
}

impl Lowerer<'_> {
    /// What the items tell of a place, for [`of_items`].
    pub(crate) fn traits(&self, p: &Place) -> Traits {
        let program = |i: sem::ItemId| (self.owner(p).program, i);
        let is_text = *p.kind == Kind::Text && p.part.is_none();
        let is_item = |(program, i)| is_group_item(program, i, self.rules.renames_move_as_groups);
        let is_binary_char = |(program, i): (&sem::Program, sem::ItemId)| match &program.items[i].usage {
            sem::Usage::Other(u) => u.split_whitespace().next().is_some_and(|u| ["BINARY-CHAR", "BINARY-SHORT", "BINARY-LONG", "BINARY-DOUBLE"].contains(&u)),
            _ => false,
        };
        let is_number = matches!(&*p.kind, Kind::Number(_));
        Traits {
            is_group: is_text && (self.result_is_group(p) == Some(true) || p.item.map(program).is_some_and(is_item)),
            is_plain_group: self.is_plain_group(p),
            sends_group: self.is_group_of(p),
            is_binary_char: is_number && p.item.map(program).is_some_and(is_binary_char),
            is_comp_5: self.item_described(p).is_some_and(|i| is_comp_5(i, &p.kind)),
            in_table: p.item.map(program).and_then(|(program, i)| sem::moves::in_table(program, i, p.part.is_some())),
        }
    }

    /// An error if it is not known whether the level 66 at `p`, one of several items or of a group, is a group: to be asked where that decides what
    /// is moved. Nothing for any other place.
    pub(crate) fn needs_renames(&self, p: &Place, node: &Tree) -> Result<()> {
        let program = self.owner(p).program;
        let decides = |i: sem::ItemId| program.items[i].renames.is_some() && is_group_item(program, i, true);
        match p.part.is_none() && *p.kind == Kind::Text && p.item.is_some_and(decides) {
            true => self.needs("run.renames-moves", node),
            false => Ok(()),
        }
    }

    /// The same where [`Lowerer::is_plain_group`] or [`Lowerer::is_group_of`] is asked for anything but a MOVE. There a level 66 of several items is a
    /// group by both values, so that the rule decides only for one of a single group.
    pub(crate) fn needs_plain_group(&self, p: &Place, node: &Tree) -> Result<()> {
        let items = &self.owner(p).program.items;
        match p.item.is_some_and(|i| items[i].renames.is_some_and(|(first, last)| first == last)) {
            true => self.needs_renames(p, node),
            false => Ok(()),
        }
    }

    /// The same for both operands of a comparison.
    pub(crate) fn needs_plain_groups(&self, a: &Operand, b: &Operand, node: &Tree) -> Result<()> {
        [a, b].into_iter().try_for_each(|o| if let Operand::Item(p) = o { self.needs_plain_group(p, node) } else { Ok(()) })
    }

    /// The same for a move of `from` to `to`. Between characters both values of the rule move the same.
    pub(crate) fn needs_renames_between(&self, from: &Operand, to: &Place, node: &Tree) -> Result<()> {
        let is_text = |p: &Place| matches!(&*p.kind, Kind::Text | Kind::RightText);
        match from {
            Operand::Item(p) if is_text(p) && is_text(to) => Ok(()),
            Operand::Item(p) => self.needs_renames(p, node).and_then(|()| self.needs_renames(to, node)),
            Operand::National(_) | Operand::Figurative(Figurative::AllNational(_)) => self.needs_renames(to, node),
            Operand::Function(call) if self.native_function_item(call).is_some() => self.needs_renames(to, node),
            Operand::Text(_) | Operand::Number(..) | Operand::Figurative(_) | Operand::Function(_) => Ok(()),
        }
    }

    /// What the dialect and the directives say of a MOVE at the statement `s`.
    pub(crate) fn move_rules(&self, s: &Tree) -> MoveRules {
        let (settings, here) = (&self.program.settings, self.program.settings_at(s));
        MoveRules {
            is_micro_focus: self.rules.surroundings == Surroundings::MicroFocus,
            sign_discard: settings.sign_discard,
            rm: settings.rm.is_some(),
            nchar: settings.nchar,
            cuts_comp_5: self.rules.cuts_comp_5_moves,
            eight_bytes_have_18_digits: settings.rules.mf_eight_bytes_have_18_digits(),
            ignores_pictures: here.de_edit_ignores_picture,
            host_num_move: here.host_num_move,
            spaces_zero: self.spaces_zero == Some(true),
            is_ebcdic: self.is_ebcdic(),
            table: settings.rules.moves.clone(),
        }
    }
}

/// [MF] Whether a MOVE is one with an item or literal of class DBCS of the directive DBCS, which it
/// checks. Items of class DBCS and alphanumeric or alphabetic items mix, and the bytes are moved as they
/// are, padded with DBCS spaces (HRLHLHDBCS16). A literal which is moved to one is a DBCS literal, or
/// SPACE, the only figurative constant which is one (HRLHLHDBCS01U777). A DBCS literal moved to another
/// item is refused, as the page does not mix them.
///
/// An alphanumeric item which would be padded: with NODBSPACE a DBCS space is x"2020", two single-byte
/// spaces (HRCDRHCDIR2J), so the DBCS spaces of HRLHLHDBCS16 and the single-byte spaces of mixed data
/// items (40QTXoFe5w1Rp8oV1~mJeQ) are the same bytes: it is padded with x"20", by `move_to` of
/// cobaltite-runtime. An odd number of them would be half a DBCS space, which no page tells. With
/// DBSPACE the pages conflict: DBCS spaces (HRLHLHDBCS16), the single-byte space
/// (40QTXoFe5w1Rp8oV1~mJeQ), or no such MOVE (coCjRdkXPXzYULBDaoBD8g), so that is refused.
pub(crate) fn dbcs_move(from: &Operand, (place, is_group): (&Place, bool), is_literal: bool, nchar: bool) -> Answer<bool> {
    if !matches!(*place.kind, Kind::Dbcs(Some(_), ..)) && from.dbcs_space().is_none() && !is_literal {
        return Ok(false);
    }
    if nchar {
        return nchar_move(from, (place, is_group), is_literal);
    }
    let size = |o: &Operand| match o {
        Operand::Item(p) if p.part.is_none() && p.has_fixed_length() => Some(p.size),
        Operand::Text(t) => Some(t.len()),
        _ => None,
    };
    match (&*place.kind, from) {
        (Kind::Dbcs(None, ..), _) => Ok(false),
        (Kind::Dbcs(Some(_), ..), Operand::Item(p)) if matches!(*p.kind, Kind::Dbcs(Some(_), ..) | Kind::Text | Kind::RightText) => {
            if size(from).is_some_and(|n| n < place.size && (place.size - n) % 2 != 0) && place.has_fixed_length() {
                return Err(format!("not supported: moving {} to {}, which would be padded with half a DBCS space", p.name, place.name));
            }
            Ok(true)
        }
        (Kind::Dbcs(Some(_), ..), Operand::Text(_) | Operand::Figurative(Figurative::All(_))) if is_literal => Ok(true),
        (Kind::Dbcs(Some(_), ..), Operand::Figurative(Figurative::Space)) => Ok(true),
        (Kind::Dbcs(Some(_), ..), _) => Err(format!("this cannot be moved to {}, which is of class DBCS: only an item of class DBCS, an alphanumeric or alphabetic item, a DBCS literal or SPACE can (HRLHLHDBCS16, HRLHLHDBCS01U777)", place.name)),
        _ if is_literal => Err(format!("not supported: moving a DBCS literal to {}, which is not of class DBCS, as the page does not mix them (HRLHLHDBCS16)", place.name)),
        // To a group, as any MOVE to one, see `move_to`.
        (Kind::Text, Operand::Item(_)) if is_group => Ok(false),
        (Kind::Text, Operand::Item(p)) => {
            // x"20" is the single-byte space here, as DBCS items are refused with CHARSET"EBCDIC" (`kind_of`).
            let nodbspace = from.dbcs_space() == Some([b' ', b' ']);
            match (size(from), (place.part.is_none() && place.has_fixed_length()).then_some(place.size)) {
                (Some(n), Some(m)) if n >= m => Ok(true),
                (Some(n), Some(m)) if nodbspace && (m - n) % 2 == 0 => Ok(true),
                (Some(_), Some(_)) if nodbspace => Err(format!(
                    "not supported: moving {} to {}, which would be padded with an odd number of bytes, half a DBCS space, which no page tells (HRLHLHDBCS16, HRCDRHCDIR2J)",
                    p.name, place.name
                )),
                (Some(_), Some(_)) => Err(format!(
                    "not supported: moving {} to {}, which would be padded: with DBSPACE the pages conflict, as MOVE (DBCS) pads with DBCS spaces (HRLHLHDBCS16), \
                     Mixed Data Items has single-byte spaces in an alphanumeric item (40QTXoFe5w1Rp8oV1~mJeQ), and the general MOVE allows no such MOVE \
                     (coCjRdkXPXzYULBDaoBD8g); with NODBSPACE a DBCS space is x\"2020\" (HRCDRHCDIR2J), and it is padded with x\"20\"",
                    p.name, place.name
                )),
                // Whether it is padded, and with how many bytes, is only known when it runs.
                (None, _) => Err(format!(
                    "not supported: moving {} to {}, as the sending item {} has no fixed length (reference modification or a variable length), so it could be \
                     padded, with DBCS spaces as MOVE (DBCS) says (HRLHLHDBCS16), or with half of one",
                    p.name, place.name, p.name
                )),
                (Some(_), None) => Err(format!(
                    "not supported: moving {} to {}, as the receiving item {} has no fixed length (reference modification or a variable length), so it could be \
                     padded, with DBCS spaces as MOVE (DBCS) says (HRLHLHDBCS16), or with half of one",
                    p.name, place.name, place.name
                )),
            }
        }
        _ => Err(format!("not supported: moving DBCS characters to {}, which is not alphanumeric (HRLHLHDBCS16)", place.name)),
    }
}

/// [MF] NCHAR: a MOVE with an item or literal of class NCHAR, by the table and rules of HRLHLHEDBC0Y; whether
/// `move_to` of cobaltite-runtime makes it, by the kind of the receiver.
/// - NCHAR to NCHAR, NCHAR-EDITED or JUSTIFIED NCHAR: the bytes unchanged, padded with DBCS spaces (G3, G4, G5).
/// - NCHAR to alphanumeric: the bytes unchanged, padded with single-byte spaces (G2).
/// - Alphanumeric, alphabetic or group to NCHAR or NCHAR-EDITED (the note of the table counts groups among
///   the senders): DBCS characters unchanged, the single-byte ones converted (G1, G4). The runtime moves
///   them by `nchar_converted`, which stops the program at a character other than a space, whose
///   "equivalent double-byte character" no manual gives. A literal is converted here, see `nchar_literal`.
/// - An NCHAR-EDITED sender (S1), and another than NCHAR to JUSTIFIED NCHAR (S2), are errors.
fn nchar_move(from: &Operand, (place, is_group): (&Place, bool), is_literal: bool) -> Answer<bool> {
    let is_nchar = |k: &Kind| matches!(k, Kind::Dbcs(Some(_), _, Some(_)));
    if let Operand::Item(p) = from {
        if matches!(&*p.kind, Kind::Dbcs(_, DbcsForm::Edited(_), _)) {
            return Err(format!("{} is NCHAR-EDITED, which cannot be the sending item of a MOVE (HRLHLHEDBC0Y S1)", p.name));
        }
    }
    if !is_nchar(&place.kind) {
        return match (&*place.kind, from) {
            // To a group, as any MOVE to one, see `move_to`.
            (Kind::Text, Operand::Item(_)) if is_group => Ok(false),
            (Kind::Text, Operand::Item(_) | Operand::Text(_)) => Ok(true),
            (_, Operand::Item(p)) => Err(format!(
                    "not supported: moving {}, which is of class NCHAR, to {}, as the table of HRLHLHEDBC0Y moves NCHAR only to \
                     alphanumeric items without JUSTIFIED and to items of class NCHAR",
                    p.name, place.name
                ),
            ),
            _ => Err(format!(
                    "not supported: moving an NCHAR literal to {}, as the table of HRLHLHEDBC0Y moves NCHAR only to alphanumeric items \
                     without JUSTIFIED and to items of class NCHAR",
                    place.name
                ),
            ),
        };
    }
    let sends_nchar = match from {
        Operand::Item(p) => is_nchar(&p.kind),
        Operand::Text(_) | Operand::Figurative(Figurative::All(_)) => is_literal,
        Operand::Figurative(Figurative::Space) => true,
        _ => false,
    };
    if matches!(&*place.kind, Kind::Dbcs(_, DbcsForm::Right, _)) && !sends_nchar {
        return Err(format!("{} is JUSTIFIED and of class NCHAR, so what is moved to it has to be of class NCHAR (HRLHLHEDBC0Y S2)", place.name));
    }
    match from {
        _ if sends_nchar => Ok(true),
        Operand::Item(p) if matches!(*p.kind, Kind::Text | Kind::RightText) => Ok(true),
        Operand::Figurative(f) => {
            let name = match f {
                Figurative::Zero => "ZERO",
                Figurative::HighValue => "HIGH-VALUE",
                Figurative::LowValue => "LOW-VALUE",
                Figurative::Quote => "QUOTE",
                _ => "this figurative constant",
            };
            Err(format!(
                    "not supported: moving {name} to {}, which is of class NCHAR: as an alphanumeric figurative constant its characters \
                     of one byte are converted into \"the equivalent double-byte characters\" (HRLHLHEDBC0Y), whose table no manual has; \
                     Net Express 5.1 WP1 gives NCHAR values only where nothing but an NCHAR literal is allowed (lhedbc01.htm \"Figurative \
                     Constants\"), which a MOVE to NCHAR is not, and Visual COBOL makes only SPACE a DBCS literal (HRLHLHDBCS01U777)",
                    place.name
                ),
            )
        }
        _ => Err(format!(
                "not supported: moving this to {}, which is of class NCHAR, as the table of HRLHLHEDBC0Y has only alphanumeric, \
                 alphabetic and NCHAR senders",
                place.name
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
    use cobaltite_semantics::{analyze, Dialect, Options, Rules};

    use super::*;

    /// A level 66 of several items or of a group is a group for MOVE, one of an elementary item is not, and none is for GnuCOBOL (cobc 3.2, measured):
    /// here for Fujitsu, whose programs are not executed (b1wd-3304-05enz0, PDF p. 204). The dialects which are have their programs in
    /// `level_66_cases.txt` of cobaltite-cli.
    #[test]
    fn a_level_66_is_a_group_but_not_for_gnucobol() {
        let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n 05 G.\n  10 B PIC X.\n  10 C PIC X.\n 05 H PIC 9.\n\
                      66 A RENAMES B THRU C.\n66 K RENAMES G.\n66 E RENAMES H.\nPROCEDURE DIVISION.\nSTOP RUN.\n";
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}", results.errors);
        let model = analyze(&results.tree.unwrap(), Options { rules: Rules::of(Dialect::Fujitsu), ..Options::of(Dialect::Fujitsu) });
        let program = &model.programs[0];
        let is_group = |name: &str, renames_are_groups: bool| is_group_item(program, program.items.iter().position(|i| i.name.as_deref() == Some(name)).unwrap(), renames_are_groups);
        assert_eq!(["R", "G", "B", "A", "K", "E"].map(|n| is_group(n, true)), [true, true, false, true, true, false]);
        assert_eq!(["R", "G", "B", "A", "K", "E"].map(|n| is_group(n, false)), [true, true, false, false, false, false]);
        assert_eq!(program.settings.rules.run.renames_move_as_groups, Some(true));
        assert_eq!(Rules::of(Dialect::GnuCobol).run.renames_move_as_groups, Some(false));
    }
}

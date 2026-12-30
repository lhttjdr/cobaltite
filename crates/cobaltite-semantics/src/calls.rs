//! Between programs: what each is called with, and what it does with that.
//!
//! [`summarize`] puts what matters to other programs into a [`Unit`], which
//! does not need the syntax tree any more, so that those of all files of a
//! project can be kept. [`link`] finds which program each CALL goes to, and
//! reports arguments which do not fit the parameters. It also decides on the
//! remarks about values which depend on what a called program does.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::libraries::{self, Library};
use cobaltite_rules::unspecified::{registry, Decision};

use crate::flow::{StepId, StepKind};
use crate::given::{self, Way};
use crate::letters::{Letters, Readings, Stored, Wanted};
use crate::picture::Category;
use crate::syntax::*;
use crate::*;
use crate::ids;

/// How an argument gets to the program which is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passing {
    Reference,
    /// A copy, so changes do not come back.
    Content,
    Value,
}

/// A CALL statement, or a command of CICS which starts a program: LINK, XCTL,
/// RETURN TRANSID or START. The only argument of these is the COMMAREA, if
/// there is one.
#[derive(Clone, Debug)]
pub struct Call<P = Rc<Tree>> {
    pub by_cics: bool,
    /// It names a transaction, not a program. Which program that starts is in
    /// [`Options::transactions`].
    pub is_transaction: bool,
    /// The programs it can call, upper case. Empty if that is not known.
    pub to: Vec<String>,
    /// Why the programs it can call are not known, if they are not.
    pub unknown: Option<String>,
    /// Programs it can call, found before what made the others unknown: at least these, if
    /// [`Call::unknown`] is set. Not in [`Call::to`], so that nothing takes them as certain.
    pub candidates: Vec<String>,
    /// As it is written.
    pub text: String,
    /// The name of the program.
    pub place: P,
    /// `None` if these are not known.
    pub arguments: Option<Vec<Argument<P>>>,
    /// [MF] The name of the item after RETURNING or GIVING, which is passed by reference: the item of RETURNING in the header
    /// has the storage of this one (HRLHLHDPF602), with the call convention 1024 as the first parameter (HHMXCHMIXL19). A
    /// program without RETURNING in its header gives it a value (HRLHLHPDF804). Its [`ArgumentId`] is [`RETURNED`].
    pub returned: Option<P>,
    /// [MF] It has RETURNING or GIVING, of an item or of anything else, as ADDRESS OF.
    pub has_returning: bool,
    /// The places of two arguments, or [`RETURNED`], which are passed by reference and share storage: `USING A A`.
    pub(crate) shared: Vec<(usize, usize)>,
    /// [MF] Whether its call convention is 1024. `None` for one which cannot be executed.
    pub returning_is_first: Option<bool>,
    /// What else the program can get.
    pub parcels: Vec<Parcel<P>>,
    /// The channel which it passes, if it is always the same one.
    pub channel: Option<String>,
    /// It passes the current channel of the program, the one which the program was started
    /// with: it names the channel by an item which only ASSIGN CHANNEL gives a value
    /// ("The current channel", dfhp3_ch_curif; ASSIGN, dfhp4_assign).
    pub passes_current: bool,
    /// The statement, a step of the flow of its program, as [`Local::step`].
    pub step: StepId,
    /// Whether [`link`] tells that it is of a routine of the library which Cobaltite does not have.
    pub tells_library: bool,
    /// [MF] What is wrong with it, by the ID of the rule, if it is of a routine which Cobaltite executes
    /// ([`libraries::executed`]), as far as the text tells it.
    pub misused: Vec<Misused>,
    /// [MF] The flags of a CBL_READ_FILE are a literal whose first byte is not X"80", so that it does not change its file-offset (HRCLRHCALL3K).
    pub(crate) keeps_offset: bool,
    /// [MF] They are a literal which begins with X"80", with which it only gives the size of the file in file-offset: it reads neither that nor
    /// byte-count (HRCLRHCALL3K).
    pub(crate) asks_size: bool,
    /// [MF] The arguments, by their places, in which the routine of the library that it names is proved to stay, by the table of
    /// `cobaltite_rules::libraries`. `None` if the table does not have the routine, or if the run refuses the CALL.
    pub(crate) stays_in: Option<Vec<usize>>,
    /// What it looks for, by the name in [`Call::to`] or [`Call::candidates`]. A name which is not here is found in any letters: that of a
    /// command of CICS, and one in an item whose letters count, which are not known.
    pub wanted: Vec<(String, Wanted)>,
}

/// A program whose address SET ... TO ENTRY or [MF] ADDRESS OF PROGRAM takes.
#[derive(Clone, Debug)]
pub struct Addressed<P = Rc<Tree>> {
    /// As [`Call::to`]; for a name in an item also those which [`Call::candidates`] would have.
    pub names: Vec<String>,
    /// The name as it is written.
    pub text: String,
    /// The word ENTRY with the name, or ADDRESS OF PROGRAM.
    pub place: P,
    /// `SET ... TO ENTRY` or `ADDRESS OF PROGRAM`.
    pub statement: &'static str,
    /// As [`Call::tells_library`].
    pub tells_library: bool,
    /// As [`Call::wanted`].
    pub wanted: Vec<(String, Wanted)>,
}

/// What [`link`] tells of a CALL of a routine which is executed, if no program has the name.
#[derive(Clone, Debug)]
pub struct Misused {
    pub id: &'static str,
    pub certainty: Certainty,
    pub text: String,
}

/// Data which a program leaves for another one: in a container of the channel
/// which it passes, or with START.
#[derive(Clone, Debug)]
pub struct Parcel<P = Rc<Tree>> {
    pub place: P,
    pub text: String,
    /// The channel and the container. `None` for the data of START.
    pub container: Option<(String, String)>,
    /// Bytes.
    pub size: u64,
}

/// How much a program can take of such data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The channel, if it is not just the one which was passed, and the
    /// container. `None` for the data of START.
    pub container: Option<(Option<String>, String)>,
    /// Bytes. `None` if that is not known, or if it takes all.
    pub size: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct Argument<P = Rc<Tree>> {
    pub text: String,
    pub place: P,
    pub passing: Passing,
    pub is_omitted: bool,
    /// Bytes, if known.
    pub size: Option<u64>,
    /// Bytes from its start to the end of the storage it is in. `None` if that
    /// is not known, as for what the program itself gets as a parameter.
    pub room: Option<u64>,
    pub number: Option<Number>,
    /// Whether these depend on rules which are only assumed.
    pub assumed: bool,
    /// It is a numeric literal.
    pub is_number: bool,
    /// The name, if it is an item passed by reference.
    pub(crate) name: Option<P>,
}

/// What an elementary numeric item is stored as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Number {
    pub form: Form,
    pub scale: i32,
    /// COMP-5: the order of its bytes is that of the machine.
    pub is_native: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Display,
    Binary,
    Packed,
    /// A digit in each byte: COMP-2 with COMP2"DECIMAL".
    Decimal,
    Float,
}

impl Form {
    fn text(self) -> &'static str {
        match self {
            Form::Display => "DISPLAY",
            Form::Binary => "binary",
            Form::Packed => "packed decimal",
            Form::Decimal => "decimal",
            Form::Float => "floating point",
        }
    }
}

/// An argument: the index of the call in its program, and its own, or [`RETURNED`].
pub type ArgumentId = (usize, usize);

/// In an [`ArgumentId`]: the item after RETURNING, [`Call::returned`].
pub const RETURNED: usize = usize::MAX;

/// Something which is so, or which is if it is for one of the arguments with
/// which other programs are called.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Depends {
    pub always: bool,
    pub on: Vec<ArgumentId>,
}

/// What a program does with a parameter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effect {
    /// It uses its value, for more than to change it.
    pub reads: Depends,
    /// It can give it another value.
    pub writes: Depends,
    /// It uses the value which it has at the start.
    pub needs: Depends,
    /// It may use the value which it has at the start, if only to change it: on some path nothing gives all of it another before.
    pub takes: Depends,
    /// Statements use that many bytes of it; it can be more.
    pub extent: u64,
    /// The same for the arguments it, or a part of it, is passed on as; with
    /// where in the parameter they start.
    pub extent_on: Vec<(ArgumentId, u64)>,
    /// That it reads and writes is only what is possible: what it does is not
    /// known.
    pub is_guess: bool,
}

/// What other programs, or those they call, do with an argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Done {
    /// They may use the value which it has at the call, if only to change it.
    pub reads: bool,
    pub writes: bool,
}

/// For the arguments of a call, and for [`Call::returned`]. `None` if it is not known.
#[derive(Clone, Debug, Default)]
pub struct Passed {
    pub arguments: Vec<Option<Done>>,
    pub returned: Option<Done>,
}

/// The programs which can be called from any file, without what is in them:
/// each says itself what others do for it. By whether CICS calls them, and by
/// name in capitals: more than one where several have it, also in other letters.
pub type Settled = HashMap<(bool, String), Vec<Unit<()>>>;

#[derive(Clone, Debug)]
pub struct Parameter {
    pub name: String,
    pub by_value: bool,
    /// The program can do without: OPTIONAL, or it looks at its address.
    pub is_optional: bool,
    /// `None` if not known, or if it varies.
    pub size: Option<u64>,
    pub number: Option<Number>,
    /// Whether these depend on rules which are only assumed.
    pub assumed: bool,
    pub effect: Effect,
}

/// Where a program can be entered: at its start, or at an ENTRY statement.
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    /// It is the start, when CICS calls the program. The only parameter is then
    /// DFHCOMMAREA; there is none if the program does not use that.
    pub by_cics: bool,
    /// `None` if these are not known.
    pub parameters: Option<Vec<Parameter>>,
    /// [MF] The item of RETURNING in its header, see [`Call::returned`].
    pub returned: Option<Parameter>,
    /// The name after RETURNING or GIVING of its header, or of the ENTRY, in every dialect.
    pub gives: Option<String>,
    /// The program has RETURNING, or GIVING, but its dialect does not tell what a CALL of Micro Focus gets from it.
    pub returns_unknown: bool,
    /// The item after RETURNING or GIVING is no record of the LINKAGE SECTION of this program: what is done with the item of
    /// the CALL is not known. In every dialect.
    pub returns_elsewhere: bool,
    /// The header of the procedure division is a COPY of a missing copybook, so neither its parameters nor its result are known.
    pub is_missing: bool,
    /// As [`Call::returning_is_first`]. `None` too where no page tells what comes back: an ENTRY with RETURNING, or one in a
    /// program whose header has it.
    pub returning_is_first: Option<bool>,
    /// What it takes of the data which are left for it. `None` if not all is
    /// known. Only for CICS.
    pub takes: Option<Vec<Taken>>,
    /// The containers which it changes, as in [`Taken`], so that what it passes on is
    /// not what it got. `None` if not all are known. Only for CICS.
    pub changes: Option<Vec<(Option<String>, String)>>,
    /// The name by which a CALL finds it.
    pub stored: Stored,
}

/// A remark about an item which is only right if the programs which are
/// called do, or do not do, something.
#[derive(Clone, Debug)]
pub struct Pending<P = Rc<Tree>> {
    pub place: P,
    pub text: String,
    /// The ID of the rule of the remark, one of [`crate::remarks::ALL`].
    pub rule: &'static str,
    pub(crate) item: ItemId,
    /// The groups it is in.
    pub(crate) groups: Vec<ItemId>,
    /// Whether it is about a value which is never used.
    pub(crate) is_unused: bool,
    pub(crate) if_none_reads: Vec<ArgumentId>,
    pub(crate) if_none_writes: Vec<ArgumentId>,
    /// [MF] What else can reach the storage of the item, which the text tells if a program can leave an item of LINKAGE.
    pub(crate) unless: Vec<Way>,
    pub(crate) if_needed: Option<ArgumentId>,
    /// The item after RETURNING which gets the value: the program gives it one, and needs none.
    pub(crate) if_set: Option<ArgumentId>,
}

/// What matters of a program to others.
#[derive(Clone, Debug)]
pub struct Unit<P = Rc<Tree>> {
    /// The index, in the same file, of the program which contains it.
    pub parent: Option<usize>,
    /// The library of run-time routines of its dialect.
    pub library: Option<Library>,
    pub is_common: bool,
    /// It finds itself by its name, and so do those in it if it is COMMON: as `is_seen_inside` of `cobaltite_ir::Program`.
    pub is_seen_inside: bool,
    /// Nothing is missing or was not understood, so it does nothing else with
    /// its parameters.
    pub is_complete: bool,
    /// Whether a program which it calls gets the storage around an argument.
    pub gives_storage_around_items: bool,
    /// See [`Program::can_leave`].
    pub can_leave: bool,
    /// Empty for what cannot be called.
    pub entries: Vec<Entry>,
    pub calls: Vec<Call<P>>,
    pub addressed: Vec<Addressed<P>>,
    pub pending: Vec<Pending<P>>,
}

impl Unit {
    /// The same without syntax trees.
    pub fn at<P>(&self, place: &dyn Fn(&Rc<Tree>) -> P) -> Unit<P> {
        let argument = |a: &Argument| Argument {
            text: a.text.clone(),
            place: place(&a.place),
            passing: a.passing,
            is_omitted: a.is_omitted,
            size: a.size,
            room: a.room,
            number: a.number,
            assumed: a.assumed,
            is_number: a.is_number,
            name: None,
        };
        let parcel =
            |p: &Parcel| Parcel { place: place(&p.place), text: p.text.clone(), container: p.container.clone(), size: p.size };
        let call = |c: &Call| Call {
            by_cics: c.by_cics,
            is_transaction: c.is_transaction,
            to: c.to.clone(),
            unknown: c.unknown.clone(),
            candidates: c.candidates.clone(),
            text: c.text.clone(),
            place: place(&c.place),
            arguments: c.arguments.as_ref().map(|a| a.iter().map(argument).collect()),
            returned: c.returned.as_ref().map(place),
            has_returning: c.has_returning,
            shared: c.shared.clone(),
            returning_is_first: c.returning_is_first,
            parcels: c.parcels.iter().map(parcel).collect(),
            channel: c.channel.clone(),
            passes_current: c.passes_current,
            step: c.step,
            tells_library: c.tells_library,
            keeps_offset: c.keeps_offset,
            asks_size: c.asks_size,
            misused: c.misused.clone(),
            stays_in: c.stays_in.clone(),
            wanted: c.wanted.clone(),
        };
        let pending = |r: &Pending| Pending {
            place: place(&r.place),
            text: r.text.clone(),
            rule: r.rule,
            item: r.item,
            groups: r.groups.clone(),
            is_unused: r.is_unused,
            if_none_reads: r.if_none_reads.clone(),
            if_none_writes: r.if_none_writes.clone(),
            unless: r.unless.clone(),
            if_needed: r.if_needed,
            if_set: r.if_set,
        };
        Unit {
            parent: self.parent,
            library: self.library,
            is_common: self.is_common,
            is_seen_inside: self.is_seen_inside,
            is_complete: self.is_complete,
            gives_storage_around_items: self.gives_storage_around_items,
            can_leave: self.can_leave,
            entries: self.entries.clone(),
            calls: self.calls.iter().map(call).collect(),
            addressed: self.addressed.iter().map(|a| Addressed { names: a.names.clone(), text: a.text.clone(), place: place(&a.place), statement: a.statement, tells_library: a.tells_library, wanted: a.wanted.clone() }).collect(),
            pending: self.pending.iter().map(pending).collect(),
        }
    }
}

// -- in one program ----------------------------------------------------------

/// An entry of which only the items are known, not yet what is done with them.
#[derive(Debug)]
pub(crate) struct Header {
    pub name: String,
    /// See [`Entry::by_cics`].
    pub by_cics: bool,
    pub step: StepId,
    pub parameters: Option<Vec<Declared>>,
    /// See [`Entry::returned`].
    pub returned: Option<Declared>,
    /// See [`Entry::gives`].
    pub gives: Option<Declared>,
    /// See [`Entry::returns_unknown`].
    pub returns_unknown: bool,
    /// See [`Entry::returns_elsewhere`].
    pub returns_elsewhere: bool,
    /// See [`Entry::is_missing`].
    pub is_missing: bool,
    /// An ENTRY which has RETURNING, or whose program has it in the header.
    pub is_unsettled: bool,
    /// The name with its letters as they are written, see [`outside_letters`].
    pub letters: String,
    /// Its other name, if that is open: see [`open_capitals`].
    pub in_capitals: Option<String>,
    /// It is an ENTRY statement.
    pub is_entry: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Declared {
    pub node: Rc<Tree>,
    pub item: Option<ItemId>,
    pub by_value: bool,
    pub is_optional: bool,
}

/// The calls of a program. Which programs these call is only known for literals
/// yet, see [`names_in_items`].
pub(crate) fn find(model: &Model, id: ProgramId, options: &Options) -> Vec<Call> {
    let p = &model.programs[id];
    let targets = resolved(p);
    let mut out = Vec::new();
    for (step, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(statement) = &s.kind else { continue };
        if let Some(exec) = statement.child_named("execCICSStatement") {
            out.extend(command(model, &targets, &exec, step, options));
            continue;
        }
        let Some(call) = statement.child_named("callStatement") else { continue };
        let Some(name) = call.child_named("programName") else { continue };
        let literal = name.child_named("alphanumericLiteral").filter(|_| !name.has_child("concatenatedLiteral"));
        // [MF] CALL of a program prototype alone calls the program which that names (HRLHLHPDF804).
        let by_prototype = || p.prototyped.get(&(Rc::as_ptr(&call) as usize)).and_then(|x| Some((x.program.clone()?, x.program_in_capitals.clone())));
        let written = literal.and_then(|l| letters_in(p, &text_of(&l))).map(|name| (name, None)).or_else(by_prototype);
        let readings = readings_of(model, p, &call, written.as_ref().map(|(name, _)| name.as_str()));
        let looked_for = written.iter().filter_map(|(name, in_capitals)| Some((name.to_uppercase(), wanted(p, name, in_capitals.as_deref(), readings)?))).collect();
        let to: Vec<String> = written.into_iter().map(|(name, _)| name.to_uppercase()).collect();
        let arguments = match call.child_named("using") {
            None => Some(Vec::new()),
            Some(u) if u.has_child("copyStatement") || has_skipped(&u) => None,
            Some(u) => Some(arguments(model, &targets, &u, &p.settings.rules, p.prototyped.get(&(Rc::as_ptr(&call) as usize)))),
        };
        let returned = returned(p, &targets, &call);
        let has_returning = p.settings.passes_returning && call.has_child("giving");
        let shared = shared(model, &targets, arguments.as_deref().unwrap_or_default(), returned.as_ref());
        let misused = misused(model, p, &targets, &to, arguments.as_deref(), &call);
        let flags = arguments.as_ref().and_then(|a| a.get(3)).and_then(|flags| flags.place.child_named("literal")).and_then(|l| first_byte(&text_of(&l)));
        let (keeps_offset, asks_size) = (flags.is_some_and(|b| b != 128), flags == Some(128));
        let is_refused = misused.iter().any(|m| m.certainty == Certainty::Sure);
        let stays_in = to.first().filter(|_| !is_refused).zip(arguments.as_deref()).and_then(|(name, all)| crate::given::stays_in(model, p.library(), &targets, name, all));
        out.push(Call { by_cics: false, is_transaction: false, parcels: Vec::new(), channel: None, passes_current: false, to, unknown: None, candidates: Vec::new(), text: text_of(&name), place: name, arguments, returned, has_returning, shared, returning_is_first: crate::prototypes::returning_is_first(model, id, &call), tells_library: true, misused, keeps_offset, asks_size, stays_in, wanted: looked_for, step });
    }
    out
}

/// The first byte of a literal which is passed BY REFERENCE or BY CONTENT: a numeric one, H"" too, is passed in 4 bytes of COMP-X (HRLHLHPDF804),
/// so 128 begins with x"00" and is not X"80". `None` for another form.
fn first_byte(literal: &str) -> Option<u8> {
    let text = literal.trim();
    let start = text.chars().next()?;
    let quoted = |text: &str| -> Option<String> {
        let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        text[1..].split_once(quote).map(|(inside, _)| inside.to_string())
    };
    let of_number = |n: u64| u32::try_from(n).ok().map(|n| n.to_be_bytes()[0]);
    match start {
        '"' | '\'' => quoted(text)?.bytes().next().filter(u8::is_ascii),
        'x' | 'X' => u8::from_str_radix(quoted(&text[1..])?.get(..2)?, 16).ok(),
        'h' | 'H' => of_number(u64::from_str_radix(&quoted(&text[1..])?, 16).ok()?),
        '0'..='9' | '+' => of_number(text.parse().ok()?),
        _ => None,
    }
}

/// What is wrong with the arguments of a CALL of a routine of the library which is executed (design/mf-library-text-logic.md).
fn misused(model: &Model, p: &Program, targets: &HashMap<*const Tree, Target>, to: &[String], arguments: Option<&[Argument]>, call: &Rc<Tree>) -> Vec<Misused> {
    let (Some(e), Some(arguments)) = (to.first().and_then(|name| libraries::executed(p.library(), name)), arguments) else { return Vec::new() };
    let name = libraries::shown(e.routine.name);
    let certain = |id, text: String| vec![Misused { id, certainty: Certainty::Sure, text: format!("{text}; it is refused") }];
    if let Some(page) = e.does.not_with_ebcdic().filter(|_| p.settings.rules.storage.ebcdic == Some(true)) {
        return certain(ids::CALLS_ROUTINE, format!("CALL {name} with CHARSET\"EBCDIC\", with which this routine is not supported ({page})"));
    }
    let address = p.settings.rules.storage.address;
    // An item, and whether it is taken as text: a group, characters, or a part of any item.
    let item = |node: &Rc<Tree>| match named(targets, node)?.1 {
        Target { program, definition: Definition::Item(i), .. } => Some(&model.programs[program].items[i]),
        _ => None,
    };
    let is_text = |node: &Rc<Tree>, i: &DataItem| first_below(node, "referenceModifier").is_some() || i.is_group() || number(i).is_none() && i.usage == Usage::Display;
    // Of ADDRESS OF, NULL and a pointer whose size is not known it is not told.
    let is_pointer = |a: &Argument| match a.place.child_named("identifier") {
        Some(node) => item(&node).and_then(|i| {
            let is_data = i.usage == Usage::Pointer || matches!(&i.usage, Usage::Other(u) if u.starts_with("POINTER-32"));
            let is_whole = first_below(&node, "referenceModifier").is_none();
            let is_long = i.layout.is_none_or(|l| address.is_none_or(|bytes| l.size == bytes));
            Some(is_data && is_whole && is_long)
        }),
        None => (a.is_number || a.place.has_child("lengthOf") || first_below(&a.place, "alphanumericLiteral").is_some()).then_some(false),
    };
    let given = |a: &Argument| {
        // A literal or LENGTH OF is as long as it has to be, but for SIZE.
        let is_length = match (a.is_number, &a.number, a.size) {
            // Characters, as 'abcd'.
            (false, None, _) if a.place.child_named("literal").is_some_and(|l| first_below(&l, "alphanumericLiteral").is_some()) => Some(false),
            (false, Some(n), Some(size)) => Some(n.form == Form::Binary && n.scale == 0 && libraries::is_length(size, address)),
            _ => a.place.child_named("identifier").and_then(|n| match item(&n)? {
                i if is_text(&n, i) => Some(false),
                // X(4) COMP-5 has no number of digits.
                i if matches!(i.usage, Usage::Binary | Usage::NativeBinary | Usage::CompX) => a.size.map(|size| libraries::is_length(size, address)),
                _ => None,
            }),
        };
        let passed = match a.passing {
            _ if a.is_omitted => libraries::Passed::Omitted,
            Passing::Value => libraries::Passed::Value,
            _ => libraries::Passed::Reference,
        };
        let is_short = match (&a.number, a.place.child_named("identifier").and_then(|n| item(&n).map(|i| !is_text(&n, i)))) {
            (Some(n), Some(true) | None) => n.form == Form::Binary && n.scale == 0 && matches!(a.size, Some(1 | 2)),
            _ => false,
        };
        libraries::Given { passed, size: a.size, is_length, is_short, is_pointer: is_pointer(a) }
    };
    let given: Vec<_> = arguments.iter().map(given).collect();
    if let Some((fault, text)) = e.fault(&given) {
        use libraries::Fault;
        let id = match fault {
            Fault::TooFew | Fault::Omitted => ids::CALLS_MISSING,
            Fault::TooMany => ids::CALLS_ROUTINE,
            Fault::Passing => ids::CALLS_PASSING,
            Fault::Length => ids::CALLS_NUMBERS,
            Fault::Size => ids::CALLS_SIZE,
            Fault::Pointer => ids::CALLS_NUMBERS,
        };
        return certain(id, text);
    }
    // "Must be level 01" (HRCLRHCALL1B); 77 is a record of its own too.
    if e.does == libraries::Does::AllocMem {
        let pointer = arguments[0].place.child_named("identifier").filter(|_| arguments[0].passing == Passing::Reference);
        if pointer.is_some_and(|n| item(&n).is_some_and(|i| i.parent.is_some())) {
            if let Decision::Refuse(r) = registry().decide("UCA074", &p.settings.rules.unspecified) {
                return vec![Misused { id: ids::CALLS_ROUTINE, certainty: Certainty::Sure, text: r.with(&libraries::below_level_01(&arguments[0].text)) }];
            }
        }
    }
    // The status is an integer (HRCLRHCALL18).
    let status = call.child_named("giving").filter(|_| p.settings.passes_returning).and_then(|g| g.child_named("identifier"));
    if let Some((node, i)) = status.and_then(|n| item(&n).map(|i| (n, i))) {
        if is_text(&node, i) || number(i).is_some_and(|n| n.form == Form::Float) {
            return certain(ids::CALLS_ROUTINE, format!("{} after RETURNING of CALL {name}, which is no fixed-point number: the status is one (HRCLRHCALL18)", text_of(&node)));
        }
    }
    // BY CONTENT passes a copy (HRLHLHPDF804). The offset of CBL_READ_FILE is given back only with flags 128, for which a program asks by
    // an item (HRCLRHCALL3K).
    let is_changed = |usage| matches!(usage, libraries::Usage::Changed | libraries::Usage::Written) && !(e.does.is_byte_stream() && usage == libraries::Usage::Changed);
    // The address of a record of LINKAGE is passed itself, that of another item as a copy (HRLHLHPDF804).
    let is_register = |a: &Argument| {
        let of = a.place.child_named("addressOf").filter(|_| a.passing == Passing::Reference);
        of.and_then(|n| item(&n)).is_some_and(|i| i.section == Section::Linkage && i.parent.is_none())
    };
    let lost = e.parameters.iter().zip(arguments).filter(|(q, a)| is_changed(q.usage) && a.name.is_none() && !is_register(a));
    let mut out: Vec<Misused> = lost
        .map(|(q, a)| {
            let text = format!("CALL {name} changes only a copy of {}, which is passed for {}: what it gives is lost", a.text, q.name);
            Misused { id: crate::remarks::ARGUMENTS, certainty: Certainty::Remark, text }
        })
        .collect();
    // The numbers of the routines for byte-stream files are COMP-X, and the handle COMP-5 (HRCLRHCALL3G, HRCLRHCALL3K): others are taken by
    // their bytes, as "0" by X"30". So are the flags of one byte of the routines for whole files; their groups are no numbers.
    if e.does.is_file() {
        for (q, a) in e.parameters.iter().zip(arguments).filter(|(q, _)| e.does.is_byte_stream() || q.bytes == Some(1)) {
            let (Some(bytes), Some(node)) = (q.bytes, a.place.child_named("identifier")) else { continue };
            let Some(i) = item(&node) else { continue };
            let is_handle = q.name == "file-handle";
            let is_wanted = if is_handle { i.usage.is_comp_5() } else { i.usage == Usage::CompX };
            let is_byte = bytes == 1 && matches!(i.usage, Usage::Binary | Usage::NativeBinary | Usage::CompX);
            if is_text(&node, i) || !is_wanted && !is_byte {
                let picture = if bytes == 1 { "X".to_string() } else { format!("X({bytes})") };
                let of = if is_handle { "COMP-5" } else { "COMP-X" };
                let text = format!("{}, which is passed for {} of CALL {name}, is not {picture} {of}: the routine takes its bytes as they are ({})", a.text, q.name, e.routine.page);
                out.push(Misused { id: crate::remarks::ARGUMENTS, certainty: Certainty::Remark, text });
            }
        }
    }
    out
}

/// What the names in a program are.
pub(crate) fn resolved(p: &Program) -> HashMap<*const Tree, Target> {
    let target = |r: &Reference| if let Outcome::Resolved(t) = r.outcome { Some((Rc::as_ptr(&r.node), t)) } else { None };
    p.references.iter().filter_map(target).collect()
}

fn has_skipped(node: &Rc<Tree>) -> bool {
    node.children().iter().any(|c| is_skipped_text(c) || c.is_node_named("unknown") || (c.is_node() && has_skipped(c)))
}

/// A command which starts a program.
fn command(model: &Model, targets: &HashMap<*const Tree, Target>, exec: &Rc<Tree>, step: StepId, all: &Options) -> Option<Call> {
    let s = first_below(exec, "cicsStatement")?;
    let (passing, is_transaction) = match name_of(&*s.child_named("command")?).as_str() {
        "LINK" => (Passing::Reference, false),
        // The program does not come back, so nothing which is changed does.
        "XCTL" => (Passing::Content, false),
        "RETURN" | "START" => (Passing::Content, true),
        _ => return None,
    };
    let options = embedded::cics_options(&s);
    let option = |name: &str| options.iter().find(|(n, _)| n == name);
    let place = option(if is_transaction { "TRANSID" } else { "PROGRAM" })?.1.clone()?;
    let arguments = match option("COMMAREA") {
        _ if !not_understood(exec).is_empty() || first_below(exec, "copyStatement").is_some() => None,
        // It can tell by how the transaction was started.
        None if is_transaction => None,
        None => Some(Vec::new()),
        Some((_, None)) => None,
        Some((_, Some(area))) => {
            let mut a = commarea(model, targets, area, passing);
            // Without it that is the length of the area.
            if let Some((_, length)) = option("LENGTH") {
                a.size = length.as_ref().and_then(|l| stated_length(model, targets, l));
            }
            Some(vec![a])
        }
    };
    let name = unquoted(&text_of(&place));
    let to = if is_transaction { name.and_then(|n| all.transactions.get(&n).cloned()) } else { name };
    let to = to.into_iter().collect();
    Some(Call { by_cics: true, stays_in: None, is_transaction, parcels: Vec::new(), channel: None, passes_current: false, to, unknown: None, candidates: Vec::new(), text: text_of(&place), place, arguments, returned: None, has_returning: false, shared: Vec::new(), returning_is_first: Some(false), tells_library: false, misused: Vec::new(), keeps_offset: false, asks_size: false, wanted: Vec::new(), step })
}

fn commarea(model: &Model, targets: &HashMap<*const Tree, Target>, area: &Rc<Tree>, passing: Passing) -> Argument {
    let mut a = Argument {
        text: text_of(area),
        place: area.clone(),
        passing,
        is_omitted: false,
        size: None,
        room: None,
        number: None,
        assumed: false,
        is_number: false,
        name: None,
    };
    if let Some((name, owner, i)) = item_in(model, targets, area) {
        // It can be a part of it.
        if !a.text.contains('(') {
            a.size = owner.greatest_length(i);
            a.room = room(owner, i);
            a.number = number(&owner.items[i]);
        }
        a.name = Some(name).filter(|_| passing == Passing::Reference);
    }
    a
}

/// The item of which the name comes first in the value of an option. Not for
/// `ADDRESS OF A` and the like.
fn item_in<'a>(model: &'a Model, targets: &HashMap<*const Tree, Target>, value: &Rc<Tree>) -> Option<(Rc<Tree>, &'a Program, ItemId)> {
    let name = value.child_named("cobolWord")?;
    match targets.get(&Rc::as_ptr(&name))? {
        Target { program, definition: Definition::Item(i) } => Some((name, &model.programs[*program], *i)),
        _ => None,
    }
}

/// What a LENGTH option says, if that is a number or the LENGTH OF an item.
fn stated_length(model: &Model, targets: &HashMap<*const Tree, Target>, value: &Rc<Tree>) -> Option<u64> {
    let text = text_of(value);
    if let Ok(n) = text.parse() {
        return Some(n);
    }
    let words = value.children_named("cobolWord");
    let of = match &words[..] {
        [length, of, name, ..] if name_of(length) == "LENGTH" && name_of(of) == "OF" => name,
        [length, name, ..] if name_of(length) == "LENGTH" => name,
        _ => return None,
    };
    match targets.get(&Rc::as_ptr(of))? {
        Target { program, definition: Definition::Item(i) } if !text.contains('(') => {
            let p = &model.programs[*program];
            p.items[*i].layout.filter(|_| !varies(p, *i)).map(|l| l.total())
        }
        _ => None,
    }
}

/// What programs of CICS leave for each other without a COMMAREA. Needs
/// [`Program::uses`].
struct Parcels<'a> {
    model: &'a Model,
    id: ProgramId,
    targets: HashMap<*const Tree, Target>,
}

/// The options of a command, by name.
type CicsOptions = Vec<(String, Option<Rc<Tree>>)>;

impl Parcels<'_> {
    fn commands(&self) -> impl Iterator<Item = (StepId, String, CicsOptions)> + '_ {
        (0..self.model.programs[self.id].flow.steps.len()).filter_map(|step| self.command_at(step).map(|(c, o)| (step, c, o)))
    }

    /// The command of CICS of a step, if it is one.
    fn command_at(&self, step: StepId) -> Option<(String, CicsOptions)> {
        let StepKind::Statement(statement) = &self.model.programs[self.id].flow.steps[step].kind else { return None };
        let s = first_below(&statement.child_named("execCICSStatement")?, "cicsStatement")?;
        Some((name_of(&*s.child_named("command")?), embedded::cics_options(&s)))
    }

    /// Whether the value of an option at a step is the name of the current channel of the
    /// program: an item into which only ASSIGN CHANNEL has put a value whenever the step
    /// is reached. "A program's current channel is the channel - if there is one - with
    /// which it was invoked", and it "does not change" in that invocation ("The current
    /// channel", dfhp3_ch_curif); ASSIGN CHANNEL "Returns the 16-character name of the
    /// current channel of the program, if one exists; otherwise blanks" (ASSIGN,
    /// dfhp4_assign; "Discovering which containers were passed to a program",
    /// dfhp3_ch_whichcon).
    fn is_current(&self, step: StepId, value: &Rc<Tree>) -> bool {
        let p = &self.model.programs[self.id];
        let Some((_, owner, item)) = item_in(self.model, &self.targets, value) else { return false };
        if !std::ptr::eq(owner, p) || text_of(value).contains('(') {
            return false;
        }
        let x = &p.items[item];
        let is_text = x.usage == Usage::Display && !x.justified && x.picture.as_ref().is_some_and(|pic| pic.category == Category::Alphanumeric);
        let in_table = std::iter::successors(Some(item), |&i| p.items[i].parent).any(|i| p.items[i].occurs.is_some());
        // ASSIGN gives 16 characters; a shorter item has no room for them.
        let is_long = x.layout.is_some_and(|l| l.size >= 16 && !l.moves);
        if x.is_group() || !is_text || in_table || !is_long || !matches!(x.section, Section::WorkingStorage | Section::LocalStorage) {
            return false;
        }
        let names_it = |v: &Option<Rc<Tree>>| {
            v.as_ref().and_then(|v| item_in(self.model, &self.targets, v)).is_some_and(|(_, q, i)| std::ptr::eq(q, p) && i == item)
        };
        let assigns = |s: StepId, u: &crate::uses::Use| {
            u.item == item
                && u.access == Access::Write
                && !u.implicit
                && self.command_at(s).is_some_and(|(command, options)| {
                    command == "ASSIGN" && options.iter().filter(|(_, v)| names_it(v)).map(|(n, _)| n.as_str()).eq(["CHANNEL"])
                })
        };
        crate::texts::only_set_by(p, self.id, item, step, assigns)
    }

    /// The calls which pass the current channel of the program, see [`Parcels::is_current`].
    fn current(&self) -> HashSet<StepId> {
        let passes = |(step, _, options): &(StepId, String, CicsOptions)| {
            option(options, "CHANNEL").and_then(Option::as_ref).is_some_and(|v| self.names(v).is_none() && self.is_current(*step, v))
        };
        self.commands().filter(passes).map(|(step, _, _)| step).collect()
    }

    /// The names which an option can have. `None` if these are not known.
    fn names(&self, value: &Rc<Tree>) -> Option<Vec<String>> {
        let text = text_of(value);
        let names = match text_in(&text) {
            Some(name) => vec![name],
            None if text.contains('(') => return None,
            None => texts(&self.model.programs, self.id, *self.targets.get(&Rc::as_ptr(&value.child_named("cobolWord")?))?)?,
        };
        Some(names.into_iter().map(|n| n.trim_end().to_string()).collect())
    }

    fn area(&self, value: &Rc<Tree>) -> Option<u64> {
        let (_, p, i) = item_in(self.model, &self.targets, value)?;
        p.items[i].layout.filter(|_| !text_of(value).contains('(') && !varies(p, i)).map(|l| l.total())
    }

    fn length(&self, value: &Rc<Tree>) -> Option<u64> {
        stated_length(self.model, &self.targets, value)
    }

    /// What is sent with FROM, if nothing changes how long that is.
    fn sent(&self, options: &CicsOptions, length: &str) -> Option<(Rc<Tree>, u64)> {
        let from = option(options, "FROM")?.clone()?;
        let size = match option(options, length) {
            Some(l) => self.length(l.as_ref()?)?,
            None => self.area(&from)?,
        };
        (!is_converted(options)).then_some((from, size))
    }

    /// How much there is room for with INTO. A length in an item is taken to be
    /// right, so that there is no room for more than the area has.
    fn room(&self, options: &CicsOptions, length: &str) -> Option<u64> {
        let into = option(options, "INTO")?.as_ref()?;
        let stated = option(options, length).and_then(|l| self.length(l.as_ref()?));
        stated.or_else(|| self.area(into)).filter(|_| !is_converted(options))
    }

    fn left(&self) -> Vec<(Option<StepId>, Parcel)> {
        let mut out = Vec::new();
        for (step, command, options) in self.commands() {
            let is_start = match command.as_str() {
                "START" => true,
                "PUT" if option(&options, "APPEND").is_none() => false,
                _ => continue,
            };
            let Some((place, size)) = self.sent(&options, if is_start { "LENGTH" } else { "FLENGTH" }) else { continue };
            let parcel = |container| Parcel { text: text_of(&place), place: place.clone(), container, size };
            if is_start {
                out.push((Some(step), parcel(None)));
                continue;
            }
            let names = |name: &str| self.names(option(&options, name)?.as_ref()?);
            let (Some(channels), Some(containers)) = (names("CHANNEL"), names("CONTAINER")) else { continue };
            for channel in &channels {
                out.extend(containers.iter().map(|c| (None, parcel(Some((channel.clone(), c.clone()))))));
            }
        }
        out
    }

    fn taken(&self) -> Option<Vec<Taken>> {
        let mut out = Vec::new();
        for (_, command, options) in self.commands() {
            match command.as_str() {
                "RETRIEVE" if ["INTO", "SET"].iter().any(|o| option(&options, o).is_some()) => {
                    out.push(Taken { container: None, size: self.room(&options, "LENGTH") });
                }
                // This one only asks for the length.
                "GET" if option(&options, "CONTAINER").is_some() && option(&options, "NODATA").is_none() => {
                    let size = self.room(&options, "FLENGTH");
                    let containers = self.names(option(&options, "CONTAINER")?.as_ref()?)?;
                    let channels = match option(&options, "CHANNEL") {
                        None => vec![None],
                        Some(c) => self.names(c.as_ref()?)?.into_iter().map(Some).collect(),
                    };
                    for channel in &channels {
                        out.extend(containers.iter().map(|c| Taken { container: Some((channel.clone(), c.clone())), size }));
                    }
                }
                _ => {}
            }
        }
        Some(out)
    }

    fn changed(&self) -> Option<Vec<(Option<String>, String)>> {
        let mut out = Vec::new();
        for (_, command, options) in self.commands() {
            if !matches!(command.as_str(), "PUT" | "MOVE" | "DELETE") {
                continue;
            }
            let names = |names: [&str; 2]| -> Option<Vec<String>> {
                let values = names.iter().filter_map(|n| option(&options, n));
                values.map(|v| self.names(v.as_ref()?)).collect::<Option<Vec<_>>>().map(|n| n.concat())
            };
            let (containers, channels) = (names(["CONTAINER", "AS"])?, names(["CHANNEL", "TOCHANNEL"])?);
            if containers.is_empty() && !channels.is_empty() {
                return None; // All which are in there.
            }
            let channels: Vec<_> = if channels.is_empty() { vec![None] } else { channels.into_iter().map(Some).collect() };
            out.extend(channels.iter().flat_map(|h| containers.iter().map(|c| (h.clone(), c.clone()))));
        }
        Some(out)
    }

    /// The channels which each of the calls passes.
    fn channels(&self) -> HashMap<StepId, Vec<String>> {
        let channel = |(step, _, options): (StepId, String, CicsOptions)| Some((step, self.names(option(&options, "CHANNEL")?.as_ref()?)?));
        self.commands().filter_map(channel).collect()
    }
}

fn option<'a>(options: &'a CicsOptions, name: &str) -> Option<&'a Option<Rc<Tree>>> {
    options.iter().find(|(n, _)| n == name).map(|(_, v)| v)
}

/// The data can get another length, or only a part of it is meant.
fn is_converted(options: &CicsOptions) -> bool {
    ["FROMCCSID", "FROMCODEPAGE", "INTOCCSID", "INTOCODEPAGE", "BYTEOFFSET", "FMH"].iter().any(|o| option(options, o).is_some())
}

/// Finds out what the programs which a program starts with CICS get besides a
/// COMMAREA. Gives [`Entry::takes`] and [`Entry::changes`].
#[allow(clippy::type_complexity)]
pub(crate) fn parcels(model: &mut Model, id: ProgramId) -> (Option<Vec<Taken>>, Option<Vec<(Option<String>, String)>>) {
    if !model.programs[id].calls.iter().any(|c| c.by_cics) && !cics::is_used(&model.programs[id].node) {
        return (Some(Vec::new()), Some(Vec::new()));
    }
    let all = Parcels { model, id, targets: resolved(&model.programs[id]) };
    let (left, channels, taken, changed, current) = (all.left(), all.channels(), all.taken(), all.changed(), all.current());
    for call in model.programs[id].calls.iter_mut().filter(|c| c.by_cics) {
        let passed = channels.get(&call.step).map(Vec::as_slice).unwrap_or_default();
        let is_for = |(step, parcel): &&(Option<StepId>, Parcel)| match &parcel.container {
            // If it can be one of several, it is not known what is in it.
            Some((channel, _)) => matches!(passed, [one] if one == channel),
            None => *step == Some(call.step),
        };
        call.parcels = left.iter().filter(is_for).map(|(_, p)| p.clone()).collect();
        if let [one] = passed {
            call.channel = Some(one.clone());
        }
        call.passes_current = current.contains(&call.step);
    }
    (taken, changed)
}

/// Reports a DATALENGTH which is more than the COMMAREA has. CICS checks that
/// only if the program is in another region.
pub(crate) fn check_data_lengths(model: &mut Model, id: ProgramId) {
    let all = Parcels { model, id, targets: resolved(&model.programs[id]) };
    let wrong = |(_, command, options): (StepId, String, CicsOptions)| {
        let length = option(&options, "DATALENGTH").filter(|_| command == "LINK")?.clone()?;
        let area = option(&options, "COMMAREA")?.as_ref()?;
        let has = match option(&options, "LENGTH") {
            Some(l) => all.length(l.as_ref()?)?,
            None => all.area(area)?,
        };
        let says = all.length(&length).filter(|&n| n > has)?;
        Some((length, format!("DATALENGTH is {says}, but the COMMAREA has only {}", bytes(has))))
    };
    let wrong: Vec<_> = all.commands().filter_map(wrong).collect();
    for (place, text) in wrong {
        model.programs[id].issue(Certainty::Remark, crate::remarks::COMMAREA, &place, text);
    }
}

/// See [`Argument::room`].
fn room(p: &Program, item: ItemId) -> Option<u64> {
    let layout = p.items[item].layout.filter(|l| !l.moves && has_own_storage(p, item))?;
    Some(end_of_record(p, item)?.saturating_sub(layout.offset))
}

/// `prototyped`: [MF] what the CALL takes from its call prototype, which tells how each argument is passed.
fn arguments(model: &Model, targets: &HashMap<*const Tree, Target>, using: &Rc<Tree>, rules: &Rules, prototyped: Option<&crate::prototypes::Prototyped>) -> Vec<Argument> {
    let mut out = Vec::new();
    for group in using.children().into_iter().filter(|c| c.is_node()) {
        let by_phrase = match group.name() {
            Some("byContent") => Passing::Content,
            Some("byValue") => Passing::Value,
            _ => Passing::Reference,
        };
        for place in group.children_named("arg") {
            let passing = prototyped.and_then(|p| p.arguments.get(out.len())).map_or(by_phrase, |d| d.effective());
            let mut a = Argument {
                text: text_of(&place),
                place: place.clone(),
                passing,
                is_omitted: place.has_child("omitted"),
                size: None,
                room: None,
                number: None,
                assumed: false,
                is_number: false,
                name: None,
            };
            if let Some(identifier) = place.child_named("identifier") {
                let target = named(targets, &identifier);
                if let Some((name, Target { program, definition: Definition::Item(i) })) = target {
                    if first_below(&identifier, "referenceModifier").is_none() {
                        let owner = &model.programs[program];
                        let is_element = first_below(&identifier, "subscript").is_some();
                        let layout = owner.items[i].layout;
                        a.size = if is_element { layout.map(|l| l.size) } else { owner.greatest_length(i) };
                        a.room = match passing {
                            Passing::Reference => room(owner, i),
                            _ => a.size,
                        };
                        a.number = number(&owner.items[i]);
                    }
                    a.name = Some(name).filter(|_| passing == Passing::Reference);
                }
            } else if let Some(l) = place.child_named("literal").filter(|l| first_below(l, "concatenatedLiteral").is_none()) {
                a.size = first_below(&l, "alphanumericLiteral").and_then(|l| length(&text_of(&l)));
                a.is_number = first_below(&l, "numericLiteral").is_some_and(|l| !l.has_child("identifier"));
                match rules.numeric_arguments {
                    Some(NumericArguments::GnuCobol) if a.is_number => (a.size, a.number) = numeric_literal(&text_of(&l)).unzip(),
                    // An integer of 32 bits, in COMP-X if it is not negative and in COMP if it is,
                    // without the decimal point (HRLHLHPDF804).
                    Some(NumericArguments::MicroFocus) if a.is_number && passing != Passing::Value => {
                        (a.size, a.number) = (Some(4), Some(Number { form: Form::Binary, scale: 0, is_native: false }));
                    }
                    // COBOL2002 BY CONTENT: a numeric constant and ZERO as a binary item of 4
                    // bytes, a floating-point one as COMP-2 (言語 拡張仕様編 25.4.5, general rule 3).
                    Some(NumericArguments::Hitachi) if passing == Passing::Content => {
                        let is_zero = first_below(&l, "figurativeConstant").is_some_and(|f| matches!(text_of(&f).to_ascii_uppercase().as_str(), "ZERO" | "ZEROS" | "ZEROES"));
                        if first_below(&l, "floatingPoint").is_some() {
                            (a.size, a.number) = (Some(8), Some(Number { form: Form::Float, scale: 0, is_native: false }));
                        } else if a.is_number || is_zero {
                            (a.size, a.number) = (Some(4), Some(Number { form: Form::Binary, scale: 0, is_native: false }));
                        }
                    }
                    _ => {}
                }
                a.room = a.size;
            }
            out.push(a);
        }
    }
    out
}

/// See [`Call::returned`]. `None` for ADDRESS OF, which is no item that the program can change.
fn returned(p: &Program, targets: &HashMap<*const Tree, Target>, call: &Rc<Tree>) -> Option<Rc<Tree>> {
    let giving = call.child_named("giving").filter(|_| p.settings.passes_returning)?;
    match named(targets, &giving.child_named("identifier")?)? {
        (name, Target { definition: Definition::Item(_), .. }) => Some(name),
        _ => None,
    }
}

/// See [`Call::shared`].
fn shared(model: &Model, targets: &HashMap<*const Tree, Target>, arguments: &[Argument], returned: Option<&Rc<Tree>>) -> Vec<(usize, usize)> {
    let item = |name: &Rc<Tree>| match named(targets, name)?.1 {
        Target { program, definition: Definition::Item(i), .. } => Some((program, i)),
        _ => None,
    };
    let names = arguments.iter().enumerate().filter_map(|(i, a)| Some((i, a.name.as_ref()?))).chain(returned.map(|n| (RETURNED, n)));
    let places: Vec<(usize, (ProgramId, ItemId))> = names.filter_map(|(i, n)| Some((i, item(n)?))).collect();
    let mut out = Vec::new();
    for (k, &(i, (program, a))) in places.iter().enumerate() {
        let shares = |&&(_, (other, b)): &&(usize, (ProgramId, ItemId))| other == program && crate::uses::share(&model.programs[program], a, b);
        out.extend(places[k + 1..].iter().filter(shares).map(|&(j, _)| (i, j)));
    }
    out
}

/// The name in an identifier, outside of its subscripts and qualifiers.
pub(crate) fn named(targets: &HashMap<*const Tree, Target>, node: &Rc<Tree>) -> Option<(Rc<Tree>, Target)> {
    if let Some(&t) = targets.get(&Rc::as_ptr(node)) {
        return Some((node.clone(), t));
    }
    let skip = ["subscript", "referenceModifier", "qualifier"];
    node.children()
        .into_iter()
        .filter(|c| c.is_node() && !skip.iter().any(|s| c.is_node_named(s)))
        .find_map(|c| named(targets, &c))
}

/// Where the storage ends which an item is in: that of its record, or of one
/// which shares it.
fn end_of_record(p: &Program, item: ItemId) -> Option<u64> {
    let record = p.record_of(item);
    let first = |mut i: ItemId| {
        while let Some(r) = p.items[i].redefines {
            i = r;
        }
        i
    };
    let all: Vec<ItemId> = match p.items[record].file {
        Some(f) => p.files[f].records.clone(),
        None => (0..p.items.len()).filter(|&i| p.items[i].parent.is_none() && first(i) == first(record)).collect(),
    };
    all.into_iter().map(|i| p.greatest_length(i)).collect::<Option<Vec<_>>>()?.into_iter().max()
}

/// Whether the storage of an item is as long as its record says. For what is
/// somewhere else that is up to who made it.
fn has_own_storage(p: &Program, item: ItemId) -> bool {
    let record = &p.items[p.record_of(item)];
    !matches!(record.section, Section::Linkage | Section::Other) && first_below(&record.node, "basedClause").is_none()
}

/// The bytes which GnuCOBOL passes for a number, and what they are: COMP-5,
/// with the digits after the point as if it was not there. `None` for anything
/// else than digits, a point and a sign. Measured with cobc 3.2.
fn numeric_literal(text: &str) -> Option<(u64, Number)> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (whole, decimals) = digits.split_once(['.', ',']).unwrap_or((digits, ""));
    if digits.is_empty() || !whole.chars().chain(decimals.chars()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    // Four bytes if it fits; never if it has a point.
    let size = if text.parse::<i32>().is_ok() { 4 } else { 8 };
    Some((size, Number { form: Form::Binary, scale: decimals.len() as i32, is_native: true }))
}

/// Reports numeric literals which the compiler does not know how to pass,
/// whatever program gets them.
pub(crate) fn check_literals(p: &mut Program, rules: &Rules) {
    let all = || p.calls.iter().flat_map(|c| c.arguments.iter().flatten()).filter(|a| a.is_number).cloned().collect::<Vec<Argument>>();
    match rules.numeric_arguments {
        Some(NumericArguments::OnlyByValue) => {
            for a in all().into_iter().filter(|a| a.passing != Passing::Value) {
                p.issue(Certainty::Remark, crate::remarks::NOT_ALL_COMPILERS, &a.place, format!("{} is a number, which not all compilers can pass other than BY VALUE", a.text));
            }
        }
        Some(NumericArguments::Hitachi) => {
            let constants = p.calls.iter().flat_map(|c| c.arguments.iter().flatten()).filter_map(|a| Some((a.clone(), a.place.child_named("literal")?))).collect::<Vec<_>>();
            for (a, literal) in constants {
                if let Some(why) = hitachi_constant(&a, &literal) {
                    p.issue(Certainty::Sure, ids::CALLS_LITERAL, &a.place, format!("{} cannot be an argument of CALL, as {why} (COBOL2002 言語 拡張仕様編 25.4.5, syntax rule 1)", a.text));
                }
            }
        }
        // NetCOBOL: literal-2 must be a nonnumeric literal (6.4.6 of the Language Reference).
        Some(NumericArguments::Fujitsu) => {
            for a in all() {
                p.issue(Certainty::Sure, ids::CALLS_LITERAL, &a.place, format!("not supported: {}, as NetCOBOL has no numeric literal among the arguments of CALL", a.text));
            }
        }
        _ => {}
    }
}

/// Why COBOL2002 does not take a constant as an argument of CALL, if it does not. The format of
/// 25.4.5 of the 言語 拡張仕様編 (04-70, p. 502) has `定数3` BY CONTENT and `定数4` BY VALUE and
/// none BY REFERENCE; syntax rule 1: "定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字
/// 定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数
/// NULL も指定できる". NULL is checked where CALL is lowered.
fn hitachi_constant(a: &Argument, literal: &Rc<Tree>) -> Option<&'static str> {
    let figurative = first_below(literal, "figurativeConstant").map(|f| text_of(&f).to_ascii_uppercase());
    if figurative.as_deref().is_some_and(|f| matches!(f, "NULL" | "NULLS")) {
        return None;
    }
    if a.passing == Passing::Reference {
        return Some("COBOL2002 takes no constant BY REFERENCE");
    }
    if let Some(f) = figurative {
        return (!matches!(f.as_str(), "ZERO" | "ZEROS" | "ZEROES")).then_some("the only figurative constants which COBOL2002 takes there are ZERO, and NULL BY VALUE");
    }
    if let Some(number) = first_below(literal, "numericLiteral").filter(|_| first_below(literal, "concatenatedLiteral").is_none()) {
        if first_below(&number, "floatingPoint").is_some() {
            return None;
        }
        let text = text_of(&number);
        let digits = text.chars().filter(char::is_ascii_digit).count();
        return (text.contains(['.', ',']) || digits > 9).then_some("a numeric constant there is an integer of up to 9 digits without a decimal point, or floating-point");
    }
    let alphanumeric = first_below(literal, "alphanumericLiteral").is_some_and(|l| {
        let text = text_of(&l).to_ascii_uppercase();
        text.strip_prefix('X').unwrap_or(&text).starts_with(['"', '\''])
    });
    (!alphanumeric).then_some("the constants which COBOL2002 takes there are alphanumeric, numeric, floating-point and ZERO")
}

/// The characters in a literal.
fn length(text: &str) -> Option<u64> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\'') && text.is_ascii())?;
    let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
    Some((inner.len() - inner.matches(quote).count() / 2) as u64)
}

fn number(item: &DataItem) -> Option<Number> {
    if item.is_group() {
        return None;
    }
    if item.layout.is_some_and(|l| item.usage.as_native(l.size).is_some()) {
        return Some(Number { form: Form::Binary, scale: 0, is_native: true });
    }
    let form = match item.usage {
        Usage::Display => Form::Display,
        Usage::Binary | Usage::NativeBinary | Usage::CompX => Form::Binary,
        Usage::Packed => Form::Packed,
        Usage::Decimal | Usage::Unpacked => Form::Decimal,
        Usage::Float | Usage::Double => Form::Float,
        _ => return None,
    };
    let is_native = item.usage == Usage::NativeBinary;
    match &item.picture {
        Some(p) if p.category == Category::Numeric => Some(Number { form, scale: p.scale, is_native }),
        None if form != Form::Display => Some(Number { form, scale: 0, is_native }),
        _ => None,
    }
}

/// Its length depends on an item.
pub(crate) fn varies(p: &Program, item: ItemId) -> bool {
    let x = &p.items[item];
    x.occurs.as_ref().is_some_and(|o| o.variable) || x.children.iter().any(|&c| varies(p, c))
}

/// Where a program can be entered.
pub(crate) fn headers(p: &Program) -> Vec<Header> {
    let Some(definition) = p.node.child_named("programDefinition") else { return Vec::new() };
    let items: HashMap<*const Tree, ItemId> = p
        .references
        .iter()
        .filter_map(|r| match r.outcome {
            Outcome::Resolved(Target { definition: Definition::Item(i), .. }) => Some((Rc::as_ptr(&r.node), i)),
            _ => None,
        })
        .collect();
    let declared = |node: Rc<Tree>, by_value, is_optional| {
        let item = items.get(&Rc::as_ptr(&node)).copied();
        Declared { node, item, by_value, is_optional }
    };
    let entries: Vec<(StepId, Option<Rc<Tree>>)> = p
        .flow
        .entries
        .iter()
        .map(|&e| match &p.flow.steps[e].kind {
            StepKind::Statement(s) => (e, s.child_named("entryStatement")),
            _ => (e, None),
        })
        .collect();
    let mut out = Vec::new();
    // It comes after the ENTRY statements.
    let start = p.flow.entries.last().copied();
    let header = definition.child_named("procedureDivision").and_then(|d| d.child_named("header"));
    // A COPY of a missing copybook leaves the header unknown: neither the parameters nor the result are known. An applied COPY
    // stays in the tree as a node, and the text which it brought is parsed around it, so only one left is missing.
    let is_missing = header.as_ref().is_some_and(|h| all_below(h, "copyStatement").iter().any(|c| is_left(c)));
    let using = header.filter(|_| !is_missing);
    // GIVING alone, format 3 of the header, is read as `using`. It names the result and no parameter (HRLHLHDPF602; RM/COBOL Language
    // Reference 12, pp. 189, 190).
    let is_passed = p.settings.passes_returning;
    let is_giving = |using: &Rc<Tree>| using.tokens().iter().map(|t| t.text().trim().to_uppercase()).find(|t| !t.is_empty()).is_some_and(|t| t == "GIVING");
    let result_name = using.as_ref().and_then(|h| match h.child_named("returning") {
        Some(returning) => returning.child_named("dataName"),
        None => h.children_named("using").into_iter().find(is_giving).and_then(|u| first_below(&u, "dataName")),
    });
    // A record of level 01 or 77 of the LINKAGE SECTION of this program, and nothing else: an item of WORKING-STORAGE, of a program
    // around, or one not defined.
    let is_elsewhere = |name: &Rc<Tree>| match items.get(&Rc::as_ptr(name)) {
        Some(&i) => {
            let x = &p.items[i];
            x.section != Section::Linkage || x.parent.is_some() || !matches!(x.level, 1 | 77)
        }
        None => true,
    };
    let returns_elsewhere = result_name.as_ref().is_some_and(is_elsewhere);
    let gives = result_name.map(|n| declared(n, false, false));
    let result = gives.clone().filter(|_| is_passed);
    let returns_unknown = !is_passed && (gives.is_some() || using.as_ref().is_some_and(|h| h.has_child("returning")));
    let parameters = using.and_then(|h| {
        let Some(using) = h.children_named("using").into_iter().find(|u| !is_giving(u)) else { return Some(Vec::new()) };
        if using.has_child("repeated") || has_skipped(&using) || first_below(&using, "any").is_some() {
            return None;
        }
        let mut out = Vec::new();
        for group in using.children().into_iter().filter(|c| c.is_node()) {
            for a in group.children_named("arg") {
                let name = a.child_named("value")?.child_named("dataName")?;
                out.push(declared(name, group.is_node_named("byValue"), a.has_child("optional")));
            }
        }
        // Something is there which was not understood.
        if out.is_empty() { None } else { Some(out) }
    });
    // The translator of CICS gives a program without USING the header USING DFHEIBLK DFHCOMMAREA (CICS TS 5.3
    // Application Programming Guide SC34-7401-00, pp. 34, 89), and these are not declared in the source.
    let by_translator = p.parent.is_none() && p.settings.cics_linkage && parameters.as_ref().is_some_and(Vec::is_empty) && cics::is_used(&p.node);
    let has_returning = result.is_some();
    if let Some(step) = start {
        let name = entry_name(p);
        let by_cics = p.parent.is_none().then(|| commarea_parameter(p, parameters.as_deref()));
        let parameters = parameters.filter(|_| !by_translator);
        let (letters, in_capitals) = (outside_letters(p), open_capitals(p));
        out.push(Header { name: name.clone(), by_cics: false, step, parameters, returned: result, gives, returns_unknown, returns_elsewhere, is_missing, is_unsettled: false, letters: letters.clone(), in_capitals: in_capitals.clone(), is_entry: false });
        if let Some(parameters) = by_cics {
            out.push(Header { name, by_cics: true, step, parameters, returned: None, gives: None, returns_unknown: false, returns_elsewhere: false, is_missing, is_unsettled: false, letters, in_capitals, is_entry: false });
        }
    }
    for (step, entry) in entries {
        let Some(entry) = entry else { continue };
        let Some(letters) = entry.child_named("literal").and_then(|l| letters_in(p, &text_of(&l))) else { continue };
        let name = letters.to_uppercase();
        let names = entry.children_named("dataName");
        let is_known = !says(&entry, "ANY") && !says(&entry, "REPEATED") && !has_skipped(&entry);
        let has_result = says(&entry, "GIVING") || says(&entry, "RETURNING");
        let count = names.len() - usize::from(has_result && !names.is_empty());
        let returns_elsewhere = names.last().filter(|_| has_result).is_some_and(is_elsewhere);
        let gives = names.last().filter(|_| has_result).map(|n| declared(n.clone(), false, false));
        let result = gives.clone().filter(|_| is_passed);
        let mut by_value = false;
        let mut parameters = Vec::new();
        for c in entry.children().into_iter().filter(|c| c.is_node()) {
            match c.name() {
                Some("byValue") => by_value = true,
                Some("byReference" | "byContent") => by_value = false,
                Some("dataName") if parameters.len() < count => parameters.push(declared(c, by_value, false)),
                _ => {}
            }
        }
        let is_unsettled = has_returning || result.is_some();
        out.push(Header { name, by_cics: false, step, parameters: Some(parameters).filter(|_| is_known), returned: result, gives, returns_unknown: !is_passed && (has_result || returns_unknown), returns_elsewhere, is_missing: false, is_unsettled, letters, in_capitals: None, is_entry: true });
    }
    out
}

/// What CICS gives a program: DFHCOMMAREA, if the program uses it. `using`: the parameters of its header, if
/// they are known.
fn commarea_parameter(p: &Program, using: Option<&[Declared]>) -> Option<Vec<Declared>> {
    // With this command it gets the address without naming the item.
    let asks = |s: &Rc<Tree>| {
        s.child_named("command").is_some_and(|c| name_of(&c) == "ADDRESS")
            && embedded::cics_options(s).iter().any(|(n, _)| n == "COMMAREA")
    };
    if !p.gaps.is_empty() || all_below(&p.node, "cicsStatement").iter().any(asks) {
        return None;
    }
    // With NOLINKAGE or LINKAGE=NO the translator does not "supply missing DFHEIBLK and DFHCOMMAREA statements"
    // (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91; HRCORHCPRE04): CICS passes the EIB and the
    // COMMAREA to the first two parameters which the header has, USING DFHEIBLK DFHCOMMAREA, so the COMMAREA goes
    // to the second. Only for a program which uses CICS, as before.
    if !p.settings.cics_linkage {
        if !cics::is_used(&p.node) && !mentions(&p.node, &["DFHEIBLK", "DFHCOMMAREA"]) {
            return None;
        }
        return match using? {
            [] | [_] => Some(Vec::new()),
            [_, commarea] => {
                let is_optional = mentions(&p.node, &["EIBCALEN"]);
                Some(vec![Declared { node: commarea.node.clone(), item: commarea.item, by_value: commarea.by_value, is_optional }])
            }
            // CICS passes only two.
            _ => None,
        };
    }
    let is_it = |x: &DataItem| x.section == Section::Linkage && x.parent.is_none() && x.name.as_deref() == Some("DFHCOMMAREA");
    if let Some(i) = p.items.iter().position(is_it) {
        let node = p.items[i].name_node.clone()?;
        // It knows by its length whether there is one.
        let is_optional = mentions(&p.node, &["EIBCALEN", "DFHEIBLK"]);
        return Some(vec![Declared { node, item: Some(i), by_value: false, is_optional }]);
    }
    // The translator of CICS declares it then. Without CICS it can be any
    // parameter.
    (cics::is_used(&p.node) && !mentions(&p.node, &["DFHCOMMAREA"])).then(Vec::new)
}

/// Whether one of these words is in a program, or in one which it contains.
fn mentions(node: &Rc<Tree>, words: &[&str]) -> bool {
    let is_one = |text: &str| words.iter().any(|w| text.eq_ignore_ascii_case(w));
    node.children().iter().any(|c| match c.token() {
        Some(t) => counts(t) && is_one(t.text()),
        // A name is several tokens where a digit follows a letter: EIBCALEN2 does not have the word EIBCALEN.
        None if c.is_node_named("cobolWord") => is_one(&text_of(c)),
        None => mentions(c, words),
    })
}

/// The bytes of a hexadecimal literal, `X"43424C5F"`, also of one with an odd number of digits where the dialect has them.
fn hexadecimal(settings: &Settings, text: &str) -> Option<Vec<u8>> {
    let digits = text_in(text.trim().strip_prefix(['X', 'x'])?)?;
    crate::syntax::hexadecimal_bytes(&digits, crate::syntax::OddDigits::of(settings))
}

/// The name which the literal of a CALL gives, upper case: without the spaces and NULs around it, as the run takes it, so
/// that `Z"SUB"` is SUB, but `C"SUB\n"` is not. For one byte from X"80" on it is the literal itself, `X"91"`, the number
/// of a routine of the library. `None` where it is not known.
pub(crate) fn name_in(p: &Program, literal: &str) -> Option<String> {
    letters_in(p, literal).map(|name| name.to_uppercase())
}

/// The same with the letters as they are written.
pub(crate) fn letters_in(p: &Program, literal: &str) -> Option<String> {
    if let Some(name) = as_written(literal) {
        return Some(name);
    }
    let bytes = hexadecimal(&p.settings, literal).filter(|_| p.library().is_some());
    let mut inside = bytes.iter().flatten().copied().filter(|b| !matches!(b, b' ' | 0));
    if let (Some(n @ 0x80..=0xFF), None) = (inside.next(), inside.next()) {
        return Some(format!("X\"{n:02X}\""));
    }
    name_with_prefix(&p.settings, literal)
}

/// The name of a program or an entry point in a literal with a prefix, `Z"Sub"`, `C"Sub"` or `X"537562"`, upper and lower case, and
/// without the spaces and NULs around it. `None` for another literal or a word, and where the characters are not known here.
pub fn name_with_prefix(settings: &Settings, literal: &str) -> Option<String> {
    let text = Some(literal.trim()).filter(|t| !t.starts_with(['"', '\''])).and_then(|t| characters_of(settings, t))?;
    Some(text.trim_matches([' ', '\0']).to_string()).filter(|t| !t.is_empty())
}

/// The characters of an alphanumeric literal, also of one with a prefix: `Z"SUB"` with its null (HRLHLHCLANU014F001),
/// the control literal `C"SUB"` (8kfo6_Dgq24rHRNIhKKfRg) and `X"535542"`. `None` where they are not known: for a literal
/// which is refused, and for hexadecimal digits which are no ASCII, or of a program whose characters are EBCDIC.
pub(crate) fn characters_in(p: &Program, literal: &str) -> Option<String> {
    characters_of(&p.settings, literal)
}

fn characters_of(settings: &Settings, literal: &str) -> Option<String> {
    let literal = literal.trim();
    let quoted = literal.get(1..).unwrap_or_default().trim_start();
    match literal.chars().next()? {
        '"' | '\'' => text_in(literal),
        'Z' | 'z' => text_in(quoted).filter(|t| !t.is_empty()).map(|t| t + "\0"),
        'C' | 'c' => {
            let text = crate::syntax::control_literal(quoted).ok()?;
            crate::syntax::control_literal_refused(literal, &settings.rules).is_none().then_some(text)
        }
        'X' | 'x' if settings.rules.storage.ebcdic != Some(true) => {
            String::from_utf8(hexadecimal(settings, literal)?).ok().filter(|t| t.is_ascii())
        }
        _ => None,
    }
}

/// The text of a literal, as the name of a program. A national or DBCS literal has `N` or `G`
/// before its quotes (Micro Focus: HRLHLHDBCS01; Program-ID. 日本 in `names_of_programs`). In capitals.
pub(crate) fn unquoted(text: &str) -> Option<String> {
    as_written(text).map(|t| t.to_uppercase())
}

/// The same with the letters as they are written.
fn as_written(text: &str) -> Option<String> {
    let text = text.trim();
    let rest = match text.chars().next()? {
        '"' | '\'' => text,
        c if matches!(c, 'N' | 'n' | 'G' | 'g') => {
            let after = text[c.len_utf8()..].trim_start();
            if after.starts_with('"') || after.starts_with('\'') {
                after
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let quote = rest.chars().next()?;
    Some(rest.strip_prefix(quote)?.strip_suffix(quote)?.trim().to_string())
}

/// The programs which an item can name: all of them, or some and why there may be others
/// (`Ok` with a reason), or why none can be told (`Err`).
pub(crate) type Found = Result<(Vec<String>, Option<String>), String>;

/// For a call with an item: the programs which that can name. They are known if it only
/// gets literals, from its VALUE clause and MOVE statements, also by MOVE from another item
/// of which that is known. Where it gets something else, the literals are kept as
/// candidates, with the reason why there can be other programs.
pub(crate) fn names_in_items(model: &Model, id: ProgramId, options: &Options) -> Vec<Found> {
    let p = &model.programs[id];
    let targets = resolved(p);
    let name = |text: String| text.trim_matches([' ', '\0']).to_uppercase();
    let of = |call: &Call| -> Found {
        let unnamed = || format!("{} is not the name of an item", call.text);
        let target = if call.by_cics {
            let name = call.place.child_named("cobolWord").filter(|_| !call.text.contains('(')).ok_or_else(unnamed)?;
            *targets.get(&Rc::as_ptr(&name)).ok_or_else(unnamed)?
        } else {
            return in_item(model, id, &targets, &call.place, &call.text);
        };
        let (names, why) = values(&model.programs, id, target)?;
        let mut names: Vec<String> = names.into_iter().map(name).collect();
        if call.is_transaction {
            let program = |n: &String| options.transactions.get(n).cloned().ok_or_else(|| format!("which program the transaction {n} starts is not told"));
            names = names.iter().map(program).collect::<Result<_, _>>()?;
        }
        names.sort();
        names.dedup();
        Ok((names, why))
    };
    p.calls.iter().map(|c| if c.to.is_empty() { of(c) } else { Ok((c.to.clone(), None)) }).collect()
}

/// The name in the literal of a CALL as it is written, upper and lower case: also of `Z"..."` and `C"..."`.
pub(crate) fn written_name(literal: &str) -> Option<String> {
    let literal = literal.trim();
    let text = match literal.strip_prefix(['C', 'c']) {
        Some(quoted) => crate::syntax::control_literal(quoted.trim_start()).ok(),
        None => text_in(literal.strip_prefix(['Z', 'z']).unwrap_or(literal).trim_start()),
    };
    text.map(|t| t.trim_matches([' ', '\0']).to_string())
}

/// The programs which the item in `place`, written as `text`, can name.
fn in_item(model: &Model, id: ProgramId, targets: &HashMap<*const Tree, Target>, place: &Rc<Tree>, text: &str) -> Found {
    let unnamed = || format!("{text} is not the name of an item");
    let identifier = place.child_named("identifier").ok_or_else(unnamed)?;
    if first_below(&identifier, "referenceModifier").is_some() {
        return Err(format!("{text} is part of an item"));
    }
    let target = named(targets, &identifier).ok_or_else(unnamed)?.1;
    // An entry of a table of names.
    if first_below(&identifier, "subscript").is_some() {
        let Definition::Item(i) = target.definition else { return Err(unnamed()) };
        let p = &model.programs[id];
        if target.program != id {
            return Err(format!("{text} is in a program around this one"));
        }
        if !p.flow.complete || !p.gaps.is_empty() {
            return Err("the flow of the program is not known in full".to_string());
        }
        return names_of(table_values(p, targets, &identifier, i, &mut HashSet::new()));
    }
    // A constant is its literal, also one written as X"91" or X"4142".
    if let Definition::Constant(c) = target.definition {
        let value = &model.programs[target.program].constants[c].value;
        if let Some(name) = hexadecimal(&model.programs[id].settings, value).and_then(|_| name_in(&model.programs[id], value)) {
            return Ok((vec![name], None));
        }
    }
    let (names, why) = values(&model.programs, id, target)?;
    let mut names: Vec<String> = names.into_iter().map(|n| n.trim_matches([' ', '\0']).to_uppercase()).collect();
    names.sort();
    names.dedup();
    Ok((names, why))
}

/// The programs whose address SET ... TO ENTRY or ADDRESS OF PROGRAM takes, as far as their names are known. Needs [`Program::uses`].
pub(crate) fn addressed(model: &Model, id: ProgramId) -> Vec<Addressed> {
    let p = &model.programs[id];
    let targets = resolved(p);
    let mut out = Vec::new();
    for s in &p.flow.steps {
        let StepKind::Statement(statement) = &s.kind else { continue };
        let mut places = Vec::new();
        places.extend(statement.child_named("setStatement").and_then(|s| first_below(&s, "entry")).map(|place| (place, "SET ... TO ENTRY")));
        program_addresses(statement, &mut places);
        for (place, statement) in places {
            let Some(name) = place.child_named("literal").or_else(|| place.child_named("identifier")) else { continue };
            let text = text_of(&name);
            let written = place.child_named("literal").map(|_| letters_in(p, &text));
            let names: Vec<String> = match &written {
                Some(name) => name.iter().map(|name| name.to_uppercase()).collect(),
                None => in_item(model, id, &targets, &place, &text).map(|(names, _)| names).unwrap_or_default(),
            };
            let wanted = names.iter().filter_map(|name| Some((name.clone(), pointed(p, written.as_ref().and_then(|w| w.as_deref()), name)?))).collect();
            out.push(Addressed { names, text, place, statement, tells_library: true, wanted });
        }
    }
    out
}

/// Each ADDRESS OF PROGRAM in a statement, but not those of the statements in it, which are steps of their own.
fn program_addresses(node: &Rc<Tree>, out: &mut Vec<(Rc<Tree>, &'static str)>) {
    for c in node.children().into_iter().filter(|c| c.is_node() && !c.is_node_named("statement")) {
        match crate::syntax::is_program_address(&c) {
            true => out.push((c, "ADDRESS OF PROGRAM")),
            false => program_addresses(&c, out),
        }
    }
}

/// The number of a routine of the library, as X"91", if the literal `text` is written as one: the byte stands for the
/// routine, not for a character, whatever the characters of the program are.
pub fn number_of_routine(text: &str, library: Option<Library>) -> Option<u8> {
    let digits = text_in(text.trim().strip_prefix(['X', 'x'])?)?;
    let [n @ 0x80..=0xFF] = crate::syntax::hexadecimal_bytes(&digits, crate::syntax::OddDigits::Refused)?[..] else { return None };
    let name = format!("X\"{n:02X}\"");
    let is_there = library.is_some_and(Library::has_numbers) && (libraries::routine(library, &name).is_some() || libraries::executed(library, &name).is_some());
    is_there.then_some(n)
}

/// What is in a literal, as it is written.
pub(crate) fn text_in(literal: &str) -> Option<String> {
    let quote = literal.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let inner = literal.strip_prefix(quote)?.strip_suffix(quote)?;
    let twice: String = [quote, quote].iter().collect();
    let rest = inner.replace(&twice, "");
    // More than one literal, as in 'A' & 'B'.
    (!rest.contains(quote)).then(|| inner.replace(&twice, &quote.to_string()))
}

/// The texts which something can stand for in a program. `None` if these are
/// not all known. Needs [`Program::uses`].
pub(crate) fn texts(programs: &[Program], id: ProgramId, of: Target) -> Option<Vec<String>> {
    values(programs, id, of).ok().filter(|(_, why)| why.is_none()).map(|(names, _)| names)
}

/// The same, or some and why there may be others, or why none are known.
fn values(programs: &[Program], id: ProgramId, of: Target) -> Found {
    let (owner, p) = (&programs[of.program], &programs[id]);
    match of.definition {
        Definition::Constant(c) => {
            let constant = &owner.constants[c];
            names_of(characters_in(owner, &constant.value).map(|t| (vec![t], None)).ok_or_else(|| format!("{} is not a constant with an alphanumeric literal", constant.name)))
        }
        Definition::Item(i) if of.program != id => Err(format!("{} is in a program around this one", owner.items[i].name.as_deref().unwrap_or("FILLER"))),
        Definition::Item(_) if !p.flow.complete || !p.gaps.is_empty() => Err("the flow of the program is not known in full".to_string()),
        Definition::Item(i) => names_of(item_values(p, &resolved(p), i, &mut HashSet::new())),
        _ => Err("it is not an item".to_string()),
    }
}

/// The values of the items of a group, or the entries of a table, are combined into at most
/// this many; with more, none is told.
const MOST: usize = 64;

/// The names which values give: without trailing spaces and NULs, none empty.
fn names_of(found: Found) -> Found {
    let (values, why) = found?;
    let mut names: Vec<String> = values.iter().map(|v| v.trim_end_matches([' ', '\0']).to_string()).filter(|v| !v.is_empty()).collect();
    names.sort();
    names.dedup();
    Ok((names, why))
}

/// Keeps the first reason.
fn first(why: &mut Option<String>, reason: impl FnOnce() -> String) {
    if why.is_none() {
        *why = Some(reason());
    }
}

/// The values an item can have, each as wide as the item: all of them, if they only come
/// from literals; else those and why there can be others, or why none can be told. A group
/// has the values of its items one after the other, which come from their VALUE and MOVE
/// statements, also of the group or of one in it. `seen`: the items which are already being
/// looked at, as items can be moved to each other.
fn item_values(p: &Program, targets: &HashMap<*const Tree, Target>, item: ItemId, seen: &mut HashSet<ItemId>) -> Found {
    if !seen.insert(item) {
        return Ok((Vec::new(), None));
    }
    let x = &p.items[item];
    let name = x.name.as_deref().unwrap_or("FILLER");
    let record = &p.items[p.record_of(item)];
    if !matches!(x.section, Section::WorkingStorage | Section::LocalStorage) {
        return Err(format!("{name} is not in the WORKING-STORAGE or LOCAL-STORAGE SECTION"));
    }
    if x.global || record.global || record.external {
        return Err(format!("{name} is GLOBAL or EXTERNAL, so other programs can change it"));
    }
    let leaves = leaves_of(p, item)?;
    let (mut values, mut why) = (vec![String::new()], None);
    for leaf in leaves {
        let (own, reason) = leaf_values(p, targets, leaf, item, seen)?;
        if let Some(reason) = reason {
            first(&mut why, || reason);
        }
        values = values.iter().flat_map(|v| own.iter().map(move |o| format!("{v}{o}"))).collect();
        values.sort();
        values.dedup();
        if values.len() > MOST {
            return Err(format!("{name} can have more than {MOST} values, from the values of its items"));
        }
    }
    Ok((values, why))
}

/// The elementary items of a group which fill it, one after the other, or the item itself.
/// Those which redefine others share their storage, and are not taken.
fn leaves_of(p: &Program, item: ItemId) -> Result<Vec<ItemId>, String> {
    let x = &p.items[item];
    let name = x.name.as_deref().unwrap_or("FILLER");
    let layout = x.layout.ok_or_else(|| format!("the size of {name} is not known"))?;
    if layout.moves {
        return Err(format!("the place of {name} depends on an OCCURS DEPENDING ON"));
    }
    if !x.is_group() {
        return Ok(vec![item]);
    }
    let mut out = Vec::new();
    let mut todo: Vec<ItemId> = x.children.iter().rev().copied().collect();
    while let Some(c) = todo.pop() {
        let child = &p.items[c];
        if child.redefines.is_some() || child.renames.is_some() || child.level == 66 {
            continue;
        }
        if child.occurs.is_some() {
            return Err(format!("{name} has a table in it, {}", child.name.as_deref().unwrap_or("FILLER")));
        }
        if child.is_group() {
            todo.extend(child.children.iter().rev().copied());
        } else {
            out.push(c);
        }
    }
    // Each one right after the one before, without slack bytes.
    let mut at = layout.offset;
    for &l in &out {
        let Some(own) = p.items[l].layout.filter(|own| own.offset == at) else {
            return Err(format!("the items of {name} do not fill it one after the other"));
        };
        at += own.size;
    }
    if at != layout.offset + layout.size {
        return Err(format!("the items of {name} do not fill it one after the other"));
    }
    Ok(out)
}

/// How a value is put into an elementary item.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Characters from the left, with spaces after them.
    Text,
    /// An unsigned integer of USAGE DISPLAY: digits from the right, with zeros before them.
    Digits,
}

/// The values of an elementary item in `top`, which is the item itself or a group around it,
/// each as wide as the item.
fn leaf_values(p: &Program, targets: &HashMap<*const Tree, Target>, leaf: ItemId, top: ItemId, seen: &mut HashSet<ItemId>) -> Found {
    let x = &p.items[leaf];
    let name = x.name.as_deref().unwrap_or("FILLER");
    let size = x.layout.ok_or_else(|| format!("the size of {name} is not known"))?.size as usize;
    let kind = match &x.picture {
        Some(pic) if x.usage == Usage::Display && matches!(pic.category, Category::Alphanumeric | Category::Alphabetic) && !x.justified => Kind::Text,
        Some(pic) if x.usage == Usage::Display && pic.category == Category::Numeric && !pic.signed && pic.scale == 0 => Kind::Digits,
        _ => return Err(format!("{name} is no alphanumeric item without JUSTIFIED, nor an unsigned integer of USAGE DISPLAY")),
    };
    // The item and the groups around it, up to the one whose values are wanted.
    let mut chain = vec![leaf];
    while let Some(&last) = chain.last().filter(|&&l| l != top) {
        let Some(parent) = p.items[last].parent else { break };
        chain.push(parent);
    }
    // What a value as wide as `at` puts into the item.
    let slice = |text: &str, at: ItemId| -> Option<String> {
        let a = p.items[at].layout?;
        let start = (x.layout?.offset - a.offset) as usize;
        let mut whole: String = text.chars().take(a.size as usize).collect();
        whole.extend(std::iter::repeat_n(' ', (a.size as usize).saturating_sub(whole.chars().count())));
        Some(whole.chars().skip(start).take(size).collect())
    };
    // A text into the item itself.
    let fit = |text: &str| -> Option<String> {
        match kind {
            Kind::Text => {
                let mut t: String = text.chars().take(size).collect();
                t.extend(std::iter::repeat_n(' ', size.saturating_sub(t.chars().count())));
                Some(t)
            }
            Kind::Digits => {
                let digits = text.trim_end();
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                let cut = &digits[digits.len().saturating_sub(size)..];
                Some(format!("{cut:0>size$}"))
            }
        }
    };
    // A literal, or a figurative constant, put into `at`.
    let literal = |text: &str, at: ItemId| -> Option<String> {
        let upper = text.trim().to_uppercase();
        let at_size = p.items[at].layout.map_or(0, |l| l.size as usize);
        let whole = match upper.as_str() {
            "SPACE" | "SPACES" => " ".repeat(at_size),
            "ZERO" | "ZEROS" | "ZEROES" if at == leaf && kind == Kind::Digits => return Some("0".repeat(size)),
            _ => match characters_in(p, text) {
                Some(t) if t.is_ascii() => t,
                // A number, into an integer item.
                _ if at == leaf && kind == Kind::Digits && !upper.is_empty() && upper.bytes().all(|b| b.is_ascii_digit()) => return fit(&upper),
                _ => return None,
            },
        };
        if at == leaf { fit(&whole) } else { slice(&whole, at) }
    };
    // Why the literal `text` gives no name: with EBCDIC the byte of a number is also a letter, whose program the CALL finds.
    let no_name = |text: &str| match number_of_routine(text, p.library()).filter(|_| p.settings.rules.storage.ebcdic == Some(true)) {
        Some(n) => format!("X\"{n:02X}\", which is the number of a routine of the library and a letter of EBCDIC"),
        None => String::new(),
    };
    let mut why: Option<String> = None;
    let mut out: Vec<String> = Vec::new();
    for &a in &chain {
        if let Some(v) = &p.items[a].value {
            match literal(v, a) {
                Some(t) => out.push(t),
                None => first(&mut why, || {
                    let of = p.items[a].name.as_deref().unwrap_or("FILLER");
                    match no_name(v) {
                        n if n.is_empty() => format!("the VALUE of {of} is not an alphanumeric literal"),
                        n => format!("the VALUE of {of} is {n}"),
                    }
                }),
            }
        }
    }
    for u in uses::of_storage(p, leaf) {
        let other = match u.access {
            Access::Read | Access::Length => continue,
            Access::Write if chain.contains(&u.item) && !u.implicit => {
                let at = u.item;
                let target = p.items[at].name.as_deref().unwrap_or("FILLER");
                let set = || format!("{target} is set by {}", statement_of(p, u.step));
                let Some(StepKind::Statement(s)) = u.step.map(|s| &p.flow.steps[s].kind) else { first(&mut why, set); continue };
                let Some(m) = s.child_named("moveStatement") else { first(&mut why, set); continue };
                if let Some(l) = m.child_named("literal") {
                    let text = text_of(&l);
                    match literal(&text, at) {
                        Some(t) => out.push(t),
                        None => first(&mut why, || match no_name(&text) {
                            n if n.is_empty() => format!("{target} is given {text}, which is not an alphanumeric literal"),
                            n => format!("{target} is given {n}"),
                        }),
                    }
                    continue;
                }
                let Some(from) = m.child_named("sending").and_then(|s| s.child_named("identifier")) else { first(&mut why, set); continue };
                let what = text_of(&from);
                if first_below(&from, "referenceModifier").is_some() {
                    first(&mut why, || format!("{target} is given part of {what}"));
                    continue;
                }
                let moved = match named(targets, &from) {
                    Some((_, Target { definition: Definition::Item(i), program })) if program == u.program => match first_below(&from, "subscript") {
                        Some(_) => table_values(p, targets, &from, i, seen),
                        None => item_values(p, targets, i, seen),
                    },
                    Some((_, Target { definition: Definition::Constant(c), .. })) => {
                        characters_in(p, &p.constants[c].value).map(|t| (vec![t], None)).ok_or_else(|| format!("{what} is not a constant with an alphanumeric literal"))
                    }
                    _ => Err(format!("{what} is not an item of this program")),
                };
                let given = |reason: String| format!("{target} is given the value of {what}, and {reason}");
                match moved {
                    Ok((values, reason)) => {
                        for v in values {
                            match if at == leaf { fit(&v) } else { slice(&v, at) } {
                                Some(t) => out.push(t),
                                None => first(&mut why, || given(format!("{} is not an unsigned integer", v.trim_end()))),
                            }
                        }
                        if let Some(reason) = reason {
                            first(&mut why, || given(reason));
                        }
                    }
                    Err(reason) => first(&mut why, || given(reason)),
                }
                continue;
            }
            Access::Write | Access::Update | Access::ReadWrite if !chain.contains(&u.item) || u.implicit => {
                format!("{name} is set where it is not named, as with {}", p.items[u.item].name.as_deref().unwrap_or("FILLER"))
            }
            Access::Any if u.argument.is_some() => format!("{name} is passed to a program, which may change it"),
            _ => format!("{name} is set by {}", statement_of(p, u.step)),
        };
        first(&mut why, || other);
    }
    out.sort();
    out.dedup();
    Ok((out, why))
}

/// The values of an entry of a table of names: a table in an item which REDEFINES another
/// one, whose values give those of the entries. A literal subscript is that entry; another
/// one can be any entry, so all are candidates.
fn table_values(p: &Program, targets: &HashMap<*const Tree, Target>, identifier: &Rc<Tree>, item: ItemId, seen: &mut HashSet<ItemId>) -> Found {
    let text = text_of(identifier);
    let x = &p.items[item];
    let name = x.name.as_deref().unwrap_or("FILLER");
    let up: Vec<ItemId> = std::iter::successors(Some(item), |&i| p.items[i].parent).collect();
    let tables: Vec<ItemId> = up.iter().copied().filter(|&i| p.items[i].occurs.is_some()).collect();
    let [table] = tables[..] else { return Err(format!("{name} is not in a table of one dimension")) };
    let t = &p.items[table];
    if t.occurs.as_ref().is_some_and(|o| o.variable) {
        return Err(format!("{name} is in a table with OCCURS DEPENDING ON"));
    }
    let Some(over) = up.iter().copied().find(|&i| p.items[i].redefines.is_some()).filter(|&r| up.iter().position(|&i| i == r) >= up.iter().position(|&i| i == table)) else {
        return Err(format!("{name} is in a table which does not REDEFINE items with its values"));
    };
    let under = p.items[over].redefines.unwrap();
    let (Some(own), Some(entry), Some(base)) = (x.layout, t.layout, p.items[under].layout) else { return Err(format!("the size of {name} is not known")) };
    if own.offset < base.offset {
        // The FILLER byte before an item with SYNCHRONIZED RIGHT of RM/COBOL is redefined with it (`layout.rs`).
        return Err(format!("{name} has a FILLER byte whose value is not known"));
    }
    let count = entry.occurrences as usize;
    let subscripts = all_below(identifier, "subscript");
    let (entries, mut why): (Vec<usize>, Option<String>) = match &subscripts[..] {
        [s] if text_of(s).trim().bytes().all(|b| b.is_ascii_digit()) => {
            let k: usize = text_of(s).trim().parse().map_err(|_| format!("{text} has no subscript which is known"))?;
            if k == 0 || k > count {
                return Err(format!("{k} is no subscript of {name}, which has {count} entries"));
            }
            (vec![k], None)
        }
        _ => ((1..=count).collect(), Some(format!("the subscript of {text} is not a literal"))),
    };
    let (whole, reason) = item_values(p, targets, under, seen)?;
    if let Some(reason) = reason {
        first(&mut why, || reason);
    }
    let mut values = Vec::new();
    for w in &whole {
        for &k in &entries {
            let start = (own.offset + (k as u64 - 1) * entry.size - base.offset) as usize;
            values.push(w.chars().skip(start).take(own.size as usize).collect::<String>());
        }
    }
    values.sort();
    values.dedup();
    if values.len() > MOST {
        return Err(format!("{text} can have more than {MOST} values"));
    }
    Ok((values, why))
}

/// The verb of a statement, as `ACCEPT`.
fn statement_of(p: &Program, step: Option<StepId>) -> String {
    let verb = match step.map(|s| &p.flow.steps[s].kind) {
        Some(StepKind::Statement(s)) => s.children().into_iter().find(|c| c.is_node()).and_then(|c| c.children().into_iter().find(|t| t.is_token()).map(|t| text_of(&t).to_uppercase())),
        _ => None,
    };
    verb.unwrap_or_else(|| "something else than a statement".to_string())
}

/// Whether the PROGRAM-ID paragraph of a program has this word.
fn is_said(p: &Program, word: &str) -> bool {
    let paragraph = p.node.child_named("programDefinition").and_then(|d| first_below(&d, "programIdParagraph"));
    paragraph.is_some_and(|i| says(&i, word))
}

/// Whether a program in another has COMMON.
pub fn is_common(p: &Program) -> bool {
    is_said(p, "COMMON")
}

/// Whether a program in another finds itself by its name, and those in it do if it is COMMON: if it is recursive, by
/// RECURSIVE or, for Micro Focus, by a LOCAL-STORAGE SECTION, in it or in a program around it (HRLHLHCLANU008, HRLHLHPDFX02).
/// For GnuCOBOL always (measured with cobc 3.2).
pub fn is_seen_inside(model: &Model, p: &Program) -> bool {
    let rules = &p.settings.rules;
    let is_micro_focus = rules.run.recursion == Some(cobaltite_rules::Recursion::MicroFocus);
    let has_storage = |p: &Program| p.node.child_named("programDefinition").is_some_and(|d| d.child_named("dataDivision").is_some_and(|d| first_below(&d, "localStorageSection").is_some()));
    // As `is_recursive` of the lowering: what is around it counts for Micro Focus only.
    let mut around = std::iter::successors(Some(p), |p| Some(&model.programs[p.parent?]));
    rules.run.finds_like_gnucobol == Some(true) || is_said(p, "RECURSIVE") || is_micro_focus && around.any(|p| is_said(p, "RECURSIVE") || has_storage(p))
}

/// What the other programs need to know of those in a model.
pub fn summarize(model: &Model) -> Vec<Unit> {
    let of = |p: &Program| {
        Unit {
            parent: p.parent,
            library: p.library(),
            is_common: is_common(p),
            is_seen_inside: is_seen_inside(model, p),
            is_complete: p.flow.complete && p.gaps.is_empty(),
            gives_storage_around_items: p.gives_storage_around_items(),
            can_leave: p.can_leave,
            entries: p.entries.clone(),
            calls: p.calls.clone(),
            addressed: p.addressed.clone(),
            pending: p.pending.clone(),
        }
    };
    model.programs.iter().map(of).collect()
}

/// The parameters of an entry, with what the program does with each. `returning_is_first`: of its program.
pub(crate) fn entry(p: &Program, header: &Header, returning_is_first: Option<bool>, effect: &dyn Fn(ItemId, StepId, bool) -> (Effect, bool)) -> Entry {
    let parameter = |d: &Declared| {
        let item = d.item.map(|i| &p.items[i]);
        let (effect, is_tested) = match d.item {
            // [MF] "The contents of that data item were moved to data-name-1 prior to executing the first statement"
            // (HRLHLHDPF602): all of the argument is read, and nothing goes back.
            // But "in an initial program, these values are overwritten".
            Some(i) if p.is_initial && p.items[i].section == Section::WorkingStorage && !p.items[i].external => (Effect::default(), false),
            Some(i) if matches!(p.items[i].section, Section::WorkingStorage | Section::File) => {
                let extent = p.items[i].layout.map_or(0, |l| l.total());
                (Effect { reads: Depends { always: true, on: Vec::new() }, needs: Depends { always: true, on: Vec::new() }, extent, ..Default::default() }, false)
            }
            Some(i) => effect(i, header.step, d.by_value),
            None => (Effect::unknown(), true),
        };
        Parameter {
            name: name_of(&d.node),
            by_value: d.by_value,
            is_optional: d.is_optional || is_tested,
            size: item.filter(|_| !varies(p, d.item.unwrap_or_default())).and_then(|x| x.layout).map(|l| l.total()),
            number: item.and_then(number),
            assumed: false,
            effect,
        }
    };
    Entry { name: header.name.clone(), by_cics: header.by_cics, takes: None, changes: None, parameters: header.parameters.as_ref().map(|ps| ps.iter().map(parameter).collect()), returned: header.returned.as_ref().map(parameter), gives: header.gives.as_ref().map(|d| name_of(&d.node)), returns_unknown: header.returns_unknown, returns_elsewhere: header.returns_elsewhere, is_missing: header.is_missing, returning_is_first: returning_is_first.filter(|_| !header.is_unsettled), stored: stored(p, header) }
}

impl Effect {
    fn unknown() -> Effect {
        let yes = || Depends { always: true, on: Vec::new() };
        Effect { reads: yes(), writes: yes(), is_guess: true, ..Default::default() }
    }
}

// -- between them ------------------------------------------------------------

/// Something to report about a program, where it is in its file.
#[derive(Clone, Debug)]
pub struct Finding<P> {
    /// See [`crate::ids`].
    pub id: &'static str,
    pub place: P,
    pub certainty: Certainty,
    pub text: String,
}

/// File, unit, and entry.
type EntryId = (usize, usize, usize);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Does {
    reads: bool,
    writes: bool,
    needs: bool,
    /// It needs it also if other places of the call have the same storage: none of them is given a value. Not in [`Settled`].
    is_needed: bool,
    /// See [`Effect::takes`].
    takes: bool,
    /// See [`Effect::extent`].
    extent: u64,
    /// See [`Effect::is_guess`].
    is_guess: bool,
}

struct Linker<'a, P> {
    files: &'a [Vec<Unit<P>>],
    /// Those which can be called from everywhere, by [`Entry::by_cics`] and name.
    public: HashMap<(bool, &'a str), Vec<EntryId>>,
    does: HashMap<(EntryId, usize), Does>,
}

/// By what a statement looks for a program.
#[derive(Clone, Copy)]
struct Asked<'a> {
    by_cics: bool,
    /// See [`Call::wanted`].
    wanted: &'a [(String, Wanted)],
}

impl<'a> Asked<'a> {
    fn by<P>(call: &'a Call<P>) -> Self {
        Asked { by_cics: call.by_cics, wanted: &call.wanted }
    }
}

/// Checks the calls between the programs of some files, each with its units.
/// Gives what there is to report for each of the files.
pub fn link<P: Clone>(files: &[Vec<Unit<P>>]) -> Vec<Vec<Finding<P>>> {
    link_all(files).0
}

/// As [`link`], and gives what is needed for [`passed`].
pub fn link_all<P: Clone>(files: &[Vec<Unit<P>>]) -> (Vec<Vec<Finding<P>>>, Settled) {
    let l = Linker::new(files);
    let can_leave = l.can_leave();
    let findings = (0..files.len()).map(|f| (0..files[f].len()).flat_map(|u| l.findings(f, u, can_leave)).collect()).collect();
    let settled = l.public.iter().map(|(&(by_cics, name), ids)| ((by_cics, name.to_string()), ids.iter().map(|&id| l.settled(id)).collect())).collect();
    (findings, settled)
}

/// Where a CALL goes in its own file.
#[derive(Clone, Debug)]
pub struct Local {
    /// The statement, a step of the flow of the program.
    pub step: StepId,
    /// The entries of programs of the file which it can go to: the program and the step in its flow.
    pub to: Vec<(ProgramId, StepId)>,
    /// These are all, and it always gets to one of them and waits for it: no program of another file, no phrase for a
    /// CALL which fails, no thread of its own.
    pub only_these: bool,
    /// The names of the programs, those known.
    pub names: Vec<String>,
    /// For each of `names`, in their order, the entry of the file which it goes to; `None` for one which no program of the file has in
    /// its scope.
    pub found: Vec<Option<(ProgramId, StepId)>>,
    /// It may go to a program of another file.
    pub elsewhere: bool,
}

/// For each program of a model where its calls go in it. Not those of CICS, whose programs run apart.
pub fn within(model: &Model) -> Vec<Vec<Local>> {
    let files = [summarize(model)];
    let l = Linker::names(&files);
    let headers: Vec<Vec<Header>> = model.programs.iter().map(headers).collect();
    let of = |u: usize, c: &Call| {
        let names = if c.to.is_empty() { &c.candidates } else { &c.to };
        let found: Vec<Option<EntryId>> = names.iter().map(|n| l.find(0, u, Asked::by(c), n)).collect();
        let entries: Vec<Option<(ProgramId, StepId)>> = found.iter().map(|id| id.and_then(|(_, i, e)| Some((i, headers[i].get(e)?.step)))).collect();
        let to = entries.iter().flatten().copied().collect();
        let fails = match &model.programs[u].flow.steps[c.step].kind {
            StepKind::Statement(s) => ["onOverflow", "onException", "threadPhrase"].iter().any(|n| first_below(s, n).is_some()),
            _ => true,
        };
        let all_here = c.unknown.is_none() && !names.is_empty() && found.iter().all(Option::is_some);
        Local { step: c.step, to, only_these: all_here && !fails, names: names.clone(), found: entries, elsewhere: !all_here }
    };
    files[0].iter().enumerate().map(|(u, unit)| unit.calls.iter().filter(|c| !c.by_cics && !c.is_transaction).map(|c| of(u, c)).collect()).collect()
}

/// The records which the callers of a program pass for each of its entries, with the item of RETURNING.
pub fn parameters(p: &Program) -> HashMap<StepId, HashSet<ItemId>> {
    let mut out: HashMap<StepId, HashSet<ItemId>> = HashMap::new();
    for h in headers(p, id) {
        out.entry(h.step).or_default().extend(h.parameters.iter().flatten().chain(&h.gives).filter_map(|d| d.item));
    }
    out
}

/// The literal after AS in PROGRAM-ID: "Literal-1, if specified, is the name of the program that is externalized to the
/// operating environment" (HRLHLHPDFX02), so CALL and CANCEL find the program by it and not by its own name (cobc 3.2 too,
/// measured). Only of a program which is not in another, as "Literal-1 must not be specified in a program that is contained
/// within another program"; for GnuCOBOL also of one which is (measured with cobc 3.2). The letters are as written: whether they
/// count, the rule of the names of programs tells.
pub fn outside_name(p: &Program) -> Option<String> {
    let has_it = p.parent.is_none() || p.settings.rules.run.finds_like_gnucobol == Some(true);
    let definition = p.node.child_named("programDefinition").filter(|_| has_it)?;
    let literal = first_below(&definition, "programIdParagraph")?.child_named("literal")?;
    let text = text_of(&literal);
    as_written(&text).or_else(|| name_with_prefix(&p.settings, &text)).or_else(|| name_in(p, &text))
}

/// The name by which a CALL finds a program, in capitals: that of its entry. Without the spaces at the ends of a literal, as `"Inner "`:
/// the run finds such a program too.
pub fn entry_name(p: &Program) -> String {
    let name = outside_name(p).or_else(|| unquoted(&p.name)).unwrap_or_else(|| p.name.clone());
    name.trim().to_uppercase()
}

/// The name in the PROGRAM-ID of a program or a prototype with its letters as they are written: the word, or the literal. [MF] That of a
/// program without the paragraph is the basename of its file (HRLHLHPDFX01), as the file is written.
pub fn letters_of_name(p: &Program) -> String {
    let paragraph = ["programIdParagraph", "programPrototypeIdParagraph", "callPrototypeIdParagraph"].iter().find_map(|n| crate::build::part(&p.node, n));
    let name = paragraph.and_then(|i| i.child_named("programName").or_else(|| i.child_named("name"))).map(|n| text_of(&n));
    let Some(text) = name else { return crate::build::letters_by_file(p).unwrap_or_else(|| p.name.clone()) };
    // Of a word IDENTIFIERLEN can have cut the end.
    letters_in(p, &text).unwrap_or_else(|| text.trim().chars().take(p.name.chars().count()).collect())
}

/// The name in capitals of a program or a prototype whose name for the system no page settles with CASE, the point UCA082: that of one which
/// is not in another program, given by a word with a small letter, without AS.
pub fn open_capitals(p: &Program) -> Option<String> {
    let has_case = p.settings.rules.run.program_names == Some(cobaltite_rules::ProgramNames::OuterCase);
    let paragraph = ["programIdParagraph", "programPrototypeIdParagraph", "callPrototypeIdParagraph"].iter().find_map(|n| crate::build::part(&p.node, n));
    let paragraph = paragraph.filter(|_| has_case && p.parent.is_none())?;
    let name = paragraph.child_named("programName").or_else(|| paragraph.child_named("name"))?;
    let is_word = letters_in(p, &text_of(&name)).is_none() && first_below(&name, "alphanumericLiteral").is_none() && !paragraph.has_child("literal");
    let letters = letters_of_name(p);
    let capitals = letters.to_ascii_uppercase();
    (is_word && capitals != letters).then_some(capitals)
}

/// The name of a program or a prototype for the system (HRLHLHPDFX02), with its letters: the literal after AS, or its own.
pub fn outside_letters(p: &Program) -> String {
    let paragraph = crate::build::part(&p.node, "programPrototypeIdParagraph").filter(|_| p.is_prototype());
    let literal = paragraph.and_then(|i| i.child_named("literal")).and_then(|l| letters_in(p, &text_of(&l)));
    literal.or_else(|| outside_name(p)).unwrap_or_else(|| letters_of_name(p))
}

/// [`Entry::stored`].
fn stored(p: &Program, header: &Header) -> Stored {
    let is_micro_focus = p.gives_storage_around_items();
    // The run has no ENTRY of another dialect.
    let is_known = p.parent.is_none() && !header.by_cics && (is_micro_focus || !header.is_entry);
    let names = p.settings.rules.run.program_names.filter(|_| is_known);
    Stored {
        is_micro_focus,
        is_entry: header.is_entry,
        has_case: names.is_some_and(|names| names.has_case()),
        letters: names.map(|names| Letters::new(names.defined(&header.letters, true), header.in_capitals.clone())),
    }
}

/// Whether the level of UCA082 in the file of a program accepts the point: then the name is as it is written.
fn accepts_open_names(p: &Program) -> bool {
    matches!(registry().decide("UCA082", &p.settings.rules.unspecified), Decision::Accept { .. })
}

/// By which readings of UCA082 a CALL of a name goes, as `judge` of `cobaltite_runtime::letters`: a phrase, or a routine which has the name, lets the run go on where
/// no program is found. What a description of the input answers is not known here.
fn readings_of(model: &Model, p: &Program, call: &Rc<Tree>, name: Option<&str>) -> Readings {
    if !accepts_open_names(p) {
        return Readings::Either;
    }
    let is_answered = |name: &str| libraries::executed(p.library(), name).is_some() || model.pro_cobol && crate::return_code::SQLLIB.contains(&name.to_uppercase().as_str());
    match ["onOverflow", "onException"].iter().any(|n| call.has_child(n)) || name.is_some_and(is_answered) {
        true => Readings::Written,
        false => Readings::WrittenFirst,
    }
}

/// What a CALL in a program looks for by a name, written so. `in_capitals`: the other name of a program prototype.
fn wanted(p: &Program, written: &str, in_capitals: Option<&str>, readings: Readings) -> Option<Wanted> {
    let names = p.settings.rules.run.program_names?;
    let letters = Letters::new(names.referenced(written, true, !p.settings.calls_statically()), in_capitals.map(str::to_string));
    Some(Wanted { is_micro_focus: p.gives_storage_around_items(), letters: vec![letters], written: Some(written.to_string()), readings })
}

/// [`Call::wanted`] of names in an item, which are in capitals here: only where the letters do not count.
pub(crate) fn wanted_by_items(p: &Program, names: &[String]) -> Vec<(String, Wanted)> {
    let Some(rule) = p.settings.rules.run.program_names else { return Vec::new() };
    let of = |name: &str| rule.referenced(name, true, true);
    let is_known = |name: &&String| of(name) == of(&name.to_lowercase());
    let one = |name: &String| Wanted { is_micro_focus: p.gives_storage_around_items(), letters: vec![Letters::new(of(name), None)], written: None, readings: Readings::Either };
    names.iter().filter(is_known).map(|name| (name.clone(), one(name))).collect()
}

/// The same for the name of a SET ... TO ENTRY or an ADDRESS OF PROGRAM ([`cobaltite_rules::ProgramNames::pointed`]), `written` if it is a
/// literal, else `name` in capitals.
fn pointed(p: &Program, written: Option<&str>, name: &str) -> Option<Wanted> {
    let names = p.settings.rules.run.program_names?;
    let of = |name: &str| names.pointed(name, true, true);
    if written.is_none() && of(name) != of(&name.to_lowercase()) {
        return None;
    }
    let is_accepted = accepts_open_names(p);
    // The stored names which are put in capitals before they are compared are those in small letters. With the point accepted the name is as it is written.
    let one = |x: cobaltite_rules::Pointed| Letters::new(if x.folds_program { x.name.to_ascii_lowercase() } else { x.name }, None);
    let letters = of(written.unwrap_or(name)).into_iter().filter(|x| !is_accepted || !x.folds_program).map(one).collect();
    let readings = if is_accepted { Readings::Written } else { Readings::Either };
    Some(Wanted { is_micro_focus: p.gives_storage_around_items(), letters, written: written.map(str::to_string), readings })
}

/// The name of the storage which a record or a file with EXTERNAL has in the run unit, if its entry has that clause: the
/// characters of the literal of AS or BY, or its own name in capitals (HRLHLHPDF409, HRLHLHCLANU005). Where capitals and small letters are
/// the same (`run.external-record-names`), all of it is in capitals. A literal whose characters are not known here has its text.
pub fn external_name(settings: &Settings, entry: &Rc<Tree>, name: &str) -> Option<String> {
    let clause = first_below(entry, "externalClause")?;
    let Some(literal) = first_below(&clause, "literal") else { return Some(name.to_uppercase()) };
    // Each part of "re" & "c" is a node of its own, all but the first in a node with the operator.
    let of_node = |n: &Rc<Tree>| match n.is_node_named("concatenatedLiteral") {
        true => n.children().iter().find(|c| c.is_node()).map(|c| text_of(c)),
        false => Some(text_of(n)),
    };
    let joined: Option<String> = match literal.has_child("concatenatedLiteral") {
        true => literal.children().iter().filter(|c| c.is_node()).map(|n| characters_of(settings, &of_node(n)?)).collect(),
        false => characters_of(settings, &text_of(&literal)),
    };
    let external = joined.unwrap_or_else(|| text_of(&literal).trim().to_string());
    Some(if settings.rules.run.external_records_have_case == Some(true) { external } else { external.to_uppercase() })
}

/// What is done with the arguments of each call in each program of a model,
/// given what there is in other files.
pub fn passed(model: &Model, others: &Settled) -> Vec<Vec<Passed>> {
    let own: Vec<Unit<()>> = summarize(model).iter().map(|u| u.at(&|_| ())).collect();
    let names: HashSet<(bool, String)> =
        own.iter().flat_map(|u| &u.calls).flat_map(|c| c.to.iter().map(|n| (c.by_cics, n.clone()))).collect();
    let others: Vec<Vec<Unit<()>>> = names.iter().filter_map(|n| others.get(n)).flatten().map(|u| vec![u.clone()]).collect();
    let files: Vec<Vec<Unit<()>>> = [own].into_iter().chain(others).collect();
    let l = Linker::new(&files);
    let of = |u: usize, c: usize| -> Passed {
        let arguments = files[0][u].calls[c].arguments.iter().flatten().enumerate();
        let done = |a: usize| {
            let d = l.effect(0, u, (c, a));
            (!d.is_guess).then_some(Done { reads: d.takes, writes: d.writes })
        };
        Passed { arguments: arguments.map(|(a, _)| done(a)).collect(), returned: done(RETURNED) }
    };
    files[0].iter().enumerate().map(|(u, unit)| (0..unit.calls.len()).map(|c| of(u, c)).collect()).collect()
}

/// [MF] What a routine of the library which is executed does with an argument, or with the item after RETURNING
/// ([`RETURNED`]), by its page, if the CALL goes to it as far as the file of the program tells. `None` for any other call.
pub fn of_executed_routine(model: &Model, program: ProgramId, (c, a): ArgumentId) -> Option<Done> {
    let p = model.programs.get(program)?;
    libraries::executed(p.library(), p.calls.get(c)?.to.first()?)?;
    let files = [summarize(model)];
    let l = Linker::names(&files);
    l.of_routine(0, program, &files[0][program].calls[c], a).map(|d| Done { reads: d.reads, writes: d.writes })
}

/// [MF] Whether it is known what a CALL and the program which it calls do with their items after RETURNING, if there are any. Not
/// with different call conventions, by which "the COBOL system may become corrupt" (HRLHLHPDF804), nor with 1024 if only one of
/// the two has RETURNING: no page tells which parameters the program gets then, and what the item (UCA018, UCA019).
fn agrees<P>(call: &Call<P>, entry: &Entry) -> bool {
    match (call.has_returning, entry.returned.is_some() || entry.returns_unknown) {
        (false, false) => true,
        (of_call, of_entry) => match (call.returning_is_first, entry.returning_is_first) {
            (Some(false), Some(false)) => true,
            (Some(true), Some(true)) => of_call && of_entry,
            _ => false,
        },
    }
}

impl<'a, P: Clone> Linker<'a, P> {
    fn new(files: &'a [Vec<Unit<P>>]) -> Self {
        let mut l = Linker::names(files);
        l.settle();
        l
    }

    /// Only to find programs by their names.
    fn names(files: &'a [Vec<Unit<P>>]) -> Self {
        let mut l = Linker { files, public: HashMap::new(), does: HashMap::new() };
        for (f, units) in files.iter().enumerate() {
            for (u, unit) in units.iter().enumerate().filter(|(_, unit)| unit.parent.is_none()) {
                for (e, entry) in unit.entries.iter().enumerate() {
                    l.public.entry((entry.by_cics, &entry.name)).or_default().push((f, u, e));
                }
            }
        }
        l
    }

    fn settled(&self, id: EntryId) -> Unit<()> {
        let mut entry = self.entry(id).clone();
        for (i, p) in entry.parameters.iter_mut().flatten().enumerate().chain(entry.returned.iter_mut().map(|p| (RETURNED, p))) {
            let does = self.does.get(&(id, i)).copied().unwrap_or_default();
            let so = |always: bool| Depends { always, on: Vec::new() };
            p.effect = Effect {
                reads: so(does.reads),
                writes: so(does.writes),
                needs: so(does.needs),
                takes: so(does.takes),
                extent: does.extent,
                extent_on: Vec::new(),
                is_guess: does.is_guess,
            };
        }
        let unit = self.unit(id);
        Unit {
            parent: None,
            library: unit.library,
            is_common: unit.is_common,
            is_seen_inside: unit.is_seen_inside,
            is_complete: unit.is_complete,
            gives_storage_around_items: unit.gives_storage_around_items,
            can_leave: unit.can_leave,
            entries: vec![entry],
            calls: Vec::new(),
            addressed: Vec::new(),
            pending: Vec::new(),
        }
    }

    fn unit(&self, (f, u, _): EntryId) -> &'a Unit<P> {
        &self.files[f][u]
    }

    fn entry(&self, id: EntryId) -> &'a Entry {
        &self.unit(id).entries[id.2]
    }

    /// The separate programs and entry points which a name finds, by each reading ([`crate::letters::found`]). `name` is in capitals.
    fn named(&self, asked: Asked, name: &str) -> [Vec<EntryId>; 2] {
        let all = self.public.get(&(asked.by_cics, name)).map_or(&[][..], Vec::as_slice);
        let stored: Vec<&Stored> = all.iter().map(|&id| &self.entry(id).stored).collect();
        let wanted = asked.wanted.iter().find(|(n, _)| n == name).map(|(_, w)| w);
        crate::letters::found(wanted, &stored).map(|found| found.into_iter().map(|i| all[i]).collect())
    }

    /// Whether a separate program or entry point has the name by any reading.
    fn is_public(&self, asked: Asked, name: &str) -> bool {
        self.named(asked, name).iter().any(|found| !found.is_empty())
    }

    /// The program with a name, as seen from another one. `None` if there is
    /// none, or if it is not known which of several it is. A contained one is found in any letters (HRLHLHPDFX02).
    fn find(&self, f: usize, from: usize, asked: Asked, name: &str) -> Option<EntryId> {
        let units = &self.files[f];
        // CICS does not know the programs which are in others.
        let mut scope = Some(from).filter(|_| !asked.by_cics);
        while let Some(s) = scope {
            // As `is_in_scope` of `cobaltite_runtime::programs` (HRLHLHCLANU008).
            let is_inside = |i: usize| std::iter::successors(Some(from), |&j| units[j].parent).any(|j| j == i);
            let nested = |i: usize, u: &Unit<P>| u.parent == Some(s) && (s == from || (u.is_common || i == from) && (u.is_seen_inside || !is_inside(i)));
            let found = units.iter().enumerate().filter(|(i, u)| nested(*i, u)).find_map(|(i, u)| {
                let e = u.entries.iter().position(|e| !e.by_cics && e.name == name)?;
                Some((f, i, e))
            });
            if found.is_some() {
                return found;
            }
            scope = units[s].parent;
        }
        let one = |found: &[EntryId]| match found {
            [one] => Some(*one),
            several => {
                let mut here = several.iter().filter(|id| id.0 == f);
                here.next().copied().filter(|_| here.next().is_none())
            }
        };
        // As `Look::one` of `cobaltite_runtime::letters`: what both readings find, or the only one which finds something.
        let [written, capitals] = self.named(asked, name);
        match (written.is_empty(), capitals.is_empty()) {
            (_, true) => one(&written),
            (true, _) => one(&capitals),
            _ => one(&written).filter(|id| one(&capitals) == Some(*id)),
        }
    }

    /// The name of a program in what is told of it: with its letters where others have the same one in other letters.
    fn shown(&self, id: EntryId) -> &'a str {
        let entry = self.entry(id);
        let others = self.public.get(&(entry.by_cics, entry.name.as_str())).into_iter().flatten();
        match &entry.stored.letters {
            Some(own) if entry.stored.is_micro_focus && others.filter_map(|&o| self.entry(o).stored.letters.as_ref()).any(|l| l != own) => &own.as_written,
            _ => &entry.name,
        }
    }

    /// The entries a call can go to, if all are known.
    fn targets(&self, f: usize, u: usize, call: &Call<P>) -> Option<Vec<EntryId>> {
        let found: Option<Vec<EntryId>> = call.to.iter().map(|n| self.find(f, u, Asked::by(call), n)).collect();
        found.filter(|t| !t.is_empty())
    }

    /// What is done with an argument by the programs it is passed to.
    fn effect(&self, f: usize, u: usize, (c, a): ArgumentId) -> Does {
        const UNKNOWN: Does = Does { reads: true, writes: true, needs: false, is_needed: false, takes: true, extent: 0, is_guess: true };
        let call = &self.files[f][u].calls[c];
        let Some(targets) = self.targets(f, u, call) else { return self.of_routine(f, u, call, a).unwrap_or(UNKNOWN) };
        let mut out = Does { reads: false, writes: false, needs: true, is_needed: true, takes: false, extent: u64::MAX, is_guess: false };
        for t in targets {
            let entry = self.entry(t);
            let of = |a: usize| match &entry.parameters {
                _ if !agrees(call, entry) || a == RETURNED && entry.returns_unknown => UNKNOWN,
                // Without RETURNING in its header it gets what is in the system area when the program comes back.
                Some(_) if a == RETURNED && self.unit(t).is_complete && entry.returned.is_none() => Does { writes: true, ..Default::default() },
                Some(p) if self.unit(t).is_complete => match p.get(a) {
                    // It is passed another way than is expected.
                    Some(x) if x.by_value => UNKNOWN,
                    _ => self.does.get(&(t, a)).copied().unwrap_or_default(),
                },
                _ => UNKNOWN,
            };
            let mut does = of(a);
            // The parameters of one storage are one: the value which it needs can be that which it gives another of them.
            let others = call.shared.iter().filter_map(|&(x, y)| if x == a { Some(y) } else { Some(x).filter(|_| y == a) });
            // What comes from the system area is there only when the program has ended.
            let is_after = |o: usize| o == RETURNED && entry.returned.is_none() && !entry.returns_unknown;
            does.is_needed &= !others.into_iter().any(|o| of(o).writes && !is_after(o));
            out = Does {
                reads: out.reads | does.reads,
                writes: out.writes | does.writes,
                needs: out.needs & does.needs,
                is_needed: out.is_needed & does.is_needed,
                takes: out.takes | does.takes,
                extent: out.extent.min(does.extent),
                is_guess: out.is_guess | does.is_guess,
            };
        }
        out
    }

    /// [MF] The same for a CALL which only goes to a routine of the library which is executed: its page tells it. `None` for
    /// any other one, and for one which is refused.
    fn of_routine(&self, f: usize, u: usize, call: &Call<P>, a: usize) -> Option<Does> {
        let [name] = &call.to[..] else { return None };
        let is_given = self.find(f, u, Asked::by(call), name).is_some() || self.is_public(Asked::by(call), name);
        let is_refused = call.returning_is_first != Some(false) || call.misused.iter().any(|m| m.certainty == Certainty::Sure);
        if call.by_cics || is_given || is_refused {
            return None;
        }
        let e = libraries::executed(self.files[f][u].library, name)?;
        // The status (HRCLRHCALL18).
        if a == RETURNED {
            return Some(Does { writes: true, ..Default::default() });
        }
        // With 128 the offset only gets the size, and byte-count is not looked at (HRCLRHCALL3K).
        if e.does == libraries::Does::ReadFile && call.asks_size {
            match e.parameters.get(a)?.name {
                "file-offset" => return Some(Does { writes: true, extent: 8, ..Default::default() }),
                "byte-count" => return Some(Does::default()),
                _ => {}
            }
        }
        let usage = match e.parameters.get(a)?.usage {
            // The offset gets the size of the file only where flags is 128 (HRCLRHCALL3K), which a literal tells.
            libraries::Usage::Changed if e.does == libraries::Does::ReadFile && call.keeps_offset => libraries::Usage::Read,
            usage => usage,
        };
        let reads = usage != libraries::Usage::Written;
        let writes = matches!(usage, libraries::Usage::Changed | libraries::Usage::Written);
        // CBL_LOCATE_FILE reads the path-flag only with user-mode 2 (HRCLRHCALL2T).
        let needs = reads && e.parameters[a].name != "path-flag";
        Some(Does { reads, writes, needs, is_needed: needs, takes: reads, extent: e.parameters[a].bytes.unwrap_or(0), is_guess: false })
    }

    /// What each program does with its parameters, also through others.
    fn settle(&mut self) {
        loop {
            let mut next = HashMap::new();
            for (f, units) in self.files.iter().enumerate() {
                for (u, unit) in units.iter().enumerate() {
                    for (e, entry) in unit.entries.iter().enumerate() {
                        for (i, p) in entry.parameters.iter().flatten().enumerate().chain(entry.returned.iter().map(|p| (RETURNED, p))) {
                            let is = |d: &Depends, of: fn(Does) -> bool| d.always || d.on.iter().any(|&a| of(self.effect(f, u, a)));
                            let unknown = |d: &Depends| !d.always && d.on.iter().any(|&a| self.effect(f, u, a).is_guess);
                            // More than it has itself is up to the one it is passed on to.
                            let limit = p.size.unwrap_or(0);
                            let passed_on = p.effect.extent_on.iter().filter_map(|&(a, start)| {
                                let extent = self.effect(f, u, a).extent;
                                (extent > 0).then(|| (start + extent).min(limit))
                            });
                            let does = Does {
                                reads: is(&p.effect.reads, |d| d.reads),
                                writes: is(&p.effect.writes, |d| d.writes),
                                needs: is(&p.effect.needs, |d| d.needs),
                                is_needed: is(&p.effect.needs, |d| d.is_needed),
                                takes: is(&p.effect.takes, |d| d.takes),
                                extent: passed_on.chain([p.effect.extent]).max().unwrap_or(0),
                                is_guess: p.effect.is_guess || unknown(&p.effect.reads) || unknown(&p.effect.writes),
                            };
                            next.insert(((f, u, e), i), does);
                        }
                    }
                }
            }
            if next == self.does {
                return;
            }
            self.does = next;
        }
    }

    /// Whether a program with a name is in the files, also if it is not known which of several it is, and a CALL gets to it.
    fn is_there(&self, f: usize, u: usize, asked: Asked, name: &str) -> bool {
        let is_routine = !asked.by_cics && libraries::is_before_programs(self.files[f][u].library, name);
        !is_routine && (self.find(f, u, asked, name).is_some() || self.is_public(asked, name))
    }

    /// [MF] Whether something in the files can leave an item of LINKAGE, or gives storage to what is not in them and can do so
    /// (HRLHLHEXAM04). It is not looked for which of them a program reaches.
    fn can_leave(&self) -> bool {
        let goes_out = |f: usize, u: usize, c: &Call<P>| {
            let is_out = c.to.is_empty() || c.to.iter().any(|name| !self.is_there(f, u, Asked::by(c), name));
            !c.is_transaction && is_out && !given::is_kept(c)
        };
        let of = |f: usize, u: usize, unit: &Unit<P>| unit.can_leave || unit.gives_storage_around_items && unit.calls.iter().any(|c| goes_out(f, u, c));
        self.files.iter().enumerate().any(|(f, units)| units.iter().enumerate().any(|(u, unit)| of(f, u, unit)))
    }

    /// `can_leave`: see [`Linker::can_leave`].
    fn findings(&self, f: usize, u: usize, can_leave: bool) -> Vec<Finding<P>> {
        let unit = &self.files[f][u];
        let mut out: Vec<Finding<P>> = unit.addressed.iter().filter(|a| a.tells_library).flat_map(|a| self.lacking(f, u, (&a.names, &a.wanted), &a.text, a.statement, &a.place)).collect();
        for call in &unit.calls {
            out.extend(self.of_library(f, u, call));
            for name in &call.to {
                match self.find(f, u, Asked::by(call), name) {
                    Some(t) if call.by_cics => {
                        self.compare_commarea(call, t, &mut out);
                        for parcel in &call.parcels {
                            self.compare_parcel(parcel, t, None, &mut out);
                            self.follow(parcel, t, &mut out);
                        }
                    }
                    Some(t) => self.compare(call, t, &mut out),
                    None => {}
                }
            }
        }
        let (mut done, mut unused): (HashSet<ItemId>, HashSet<ItemId>) = (HashSet::new(), HashSet::new());
        for r in &unit.pending {
            let holds = r.if_none_reads.iter().all(|&a| !self.effect(f, u, a).reads)
                && r.if_none_writes.iter().all(|&a| !self.effect(f, u, a).writes)
                && r.if_needed.is_none_or(|a| self.effect(f, u, a).is_needed)
                && r.if_set.is_none_or(|a| self.effect(f, u, a).writes && r.if_none_reads.iter().all(|&a| !self.effect(f, u, a).needs));
            if !holds || done.contains(&r.item) || (r.is_unused && r.groups.iter().any(|g| unused.contains(g))) {
                continue;
            }
            done.insert(r.item);
            if r.is_unused {
                unused.insert(r.item);
            }
            // A routine which stays in its argument reaches nothing beside it, but a program of the files with its name can.
            // The CALL can be in another program of the file, if the item is GLOBAL.
            let calls = || self.files[f].iter().flat_map(|unit| &unit.calls).filter(|c| !c.by_cics);
            let is_reached = |name: &String| calls().any(|c| c.to.contains(name) && self.is_there(f, u, Asked::by(c), name));
            let reaches = |w: &&Way| w.kept_by.as_ref().is_none_or(is_reached);
            let unless = if can_leave { given::unless(r.unless.iter().filter(reaches)) } else { String::new() };
            out.push(Finding { id: r.rule, place: r.place.clone(), certainty: Certainty::Remark, text: format!("{}{unless}", r.text) });
        }
        out
    }

    /// The routines of the library among `names`, written as `text` in a CALL or SET ... TO ENTRY, which Cobaltite does not
    /// have, as far as no program of the files has the name.
    fn lacking(&self, f: usize, u: usize, (names, wanted): (&[String], &[(String, Wanted)]), text: &str, statement: &str, place: &P) -> Vec<Finding<P>> {
        let library = self.files[f][u].library;
        // The case of a literal is as it is written; that of a name in an item is not known here.
        let written = written_name(text);
        let told = names.iter().filter_map(|name| {
            let name = written.as_ref().filter(|w| w.eq_ignore_ascii_case(name)).unwrap_or(name);
            let is_given = self.find(f, u, Asked { by_cics: false, wanted }, &name.to_uppercase()).is_some();
            if is_given && !libraries::is_before_programs(library, name) {
                return None;
            }
            let text = libraries::warned(library, name, statement, is_given)?;
            Some(Finding { id: crate::remarks::LIBRARY_ROUTINE, place: place.clone(), certainty: Certainty::Remark, text })
        });
        told.collect()
    }

    /// What there is to say of a CALL of routines of the library which Cobaltite does not have: those it goes to, or can go
    /// to, as far as no program of the files has the name. And what is wrong with one of a routine which it executes.
    fn of_library(&self, f: usize, u: usize, call: &Call<P>) -> Vec<Finding<P>> {
        if call.by_cics {
            return Vec::new();
        }
        let names = if call.to.is_empty() { &call.candidates } else { &call.to };
        let is_refused_there = !call.to.is_empty() && call.to.iter().any(|name| libraries::has_functions(name));
        let told = if call.tells_library && !is_refused_there { self.lacking(f, u, (names, &call.wanted), &call.text, "CALL", &call.place) } else { Vec::new() };
        let is_given = call.to.iter().any(|name| self.find(f, u, Asked::by(call), name).is_some());
        let misused = call.misused.iter().filter(|_| !is_given);
        told.into_iter().chain(misused.map(|m| Finding { id: m.id, place: call.place.clone(), certainty: m.certainty, text: m.text.clone() })).collect()
    }

    /// Whether the arguments of a call fit the parameters.
    fn compare(&self, call: &Call<P>, to: EntryId, out: &mut Vec<Finding<P>>) {
        let entry = self.entry(to);
        if !agrees(call, entry) {
            return;
        }
        let (Some(arguments), Some(parameters)) = (&call.arguments, &entry.parameters) else { return };
        let name = self.shown(to);
        let mut report = |place: &P, id, certainty, text| out.push(Finding { id, place: place.clone(), certainty, text });
        if arguments.len() > parameters.len() {
            let text = format!("{name} has only {}, but gets {}", many(parameters.len() as u64, "parameter"), many(arguments.len() as u64, "argument"));
            report(&call.place, crate::remarks::ARGUMENTS, Certainty::Remark, text);
        }
        let is_complete = self.unit(to).is_complete;
        for (i, p) in parameters.iter().enumerate() {
            let does = self.does.get(&(to, i)).copied().unwrap_or_default();
            let is_used = does.reads || does.writes || does.needs;
            let Some(a) = arguments.get(i).filter(|a| !a.is_omitted) else {
                if is_used && is_complete && !p.is_optional {
                    let what = if i < arguments.len() { "is OMITTED" } else { "is not given" };
                    let text = format!("{name} uses its parameter {}, which {what}", p.name);
                    report(arguments.get(i).map_or(&call.place, |a| &a.place), ids::CALLS_MISSING, Certainty::Sure, text);
                }
                continue;
            };
            if p.by_value != (a.passing == Passing::Value) {
                let how = |v: bool| if v { "by value" } else { "by reference" };
                let text = format!("{} is passed {}, but {name} expects {} {}", a.text, how(!p.by_value), p.name, how(p.by_value));
                report(&a.place, ids::CALLS_PASSING, Certainty::Sure, text);
                continue;
            }
            if p.by_value {
                continue; // It is converted.
            }
            let sure = if a.assumed || p.assumed { Certainty::Unsure } else { Certainty::Sure };
            if let (Some(size), Some(needed)) = (a.size, p.size) {
                // That is wrong only if it uses more than there is: it may get
                // the length in another parameter.
                let extent = if is_complete { does.extent } else { 0 };
                if extent > size {
                    let is_beyond = a.room.is_some_and(|r| extent > r);
                    let text = format!(
                        "{name} uses {} of {}, but {} has only {}{}",
                        bytes(extent),
                        p.name,
                        a.text,
                        bytes(size),
                        if is_beyond || a.room.is_none() { "" } else { ", so also what comes after it" }
                    );
                    let id = if is_beyond { ids::CALLS_SIZE } else { crate::remarks::ARGUMENTS };
                    report(&a.place, id, if is_beyond { sure } else { Certainty::Remark }, text);
                    continue;
                }
                if needed > size {
                    let text = format!("{} has {}, but {} of {name} has {}", a.text, bytes(size), p.name, bytes(needed));
                    report(&a.place, crate::remarks::ARGUMENTS, Certainty::Remark, text);
                    continue;
                }
            }
            let certainty = if is_used && is_complete { sure } else { Certainty::Remark };
            if let Some((certainty, text)) = compare_numbers(a, p, name, certainty) {
                let id = if certainty == Certainty::Remark { crate::remarks::ARGUMENTS } else { ids::CALLS_NUMBERS };
                report(&a.place, id, certainty, text);
            }
        }
    }

    /// Whether there is room for what is left for a program. It can get that
    /// through another one.
    fn compare_parcel(&self, parcel: &Parcel<P>, to: EntryId, through: Option<EntryId>, out: &mut Vec<Finding<P>>) {
        let entry = self.entry(to);
        let Some(takes) = entry.takes.as_ref().filter(|_| self.unit(to).is_complete) else { return };
        let is_it = |t: &&Taken| match (&t.container, &parcel.container) {
            (Some((channel, name)), Some((c, n))) => name == n && channel.as_ref().is_none_or(|x| x == c),
            (None, None) => true,
            _ => false,
        };
        let rooms: Option<Vec<u64>> = takes.iter().filter(is_it).map(|t| t.size).collect();
        // The others can be for something else.
        let Some(room) = rooms.and_then(|r| r.into_iter().max()).filter(|&r| r < parcel.size) else { return };
        let what = parcel.container.as_ref().map_or("data of START".to_string(), |(_, n)| format!("container {n}"));
        let through = through.map_or(String::new(), |t| format!(", which it gets through {}", self.entry(t).name));
        let text = format!("{} has room for only {} of the {what}{through}, but {} has {}", entry.name, bytes(room), parcel.text, bytes(parcel.size));
        out.push(Finding { id: crate::remarks::COMMAREA, place: parcel.place.clone(), certainty: Certainty::Remark, text });
    }

    /// Compares a container with the programs to which the one which gets it passes
    /// it on, and so forth. For that, they have to name the channel, as a command
    /// without one passes none: with a literal, an item with a known value, or an item
    /// which only ASSIGN CHANNEL set, as the channel with which a program is reached is
    /// its current channel ("The current channel", dfhp3_ch_curif).
    fn follow(&self, parcel: &Parcel<P>, to: EntryId, out: &mut Vec<Finding<P>>) {
        let Some((channel, name)) = &parcel.container else { return };
        let mut seen = HashSet::from([to]);
        let mut open = vec![to];
        while let Some(id) = open.pop() {
            let unit = self.unit(id);
            let changes = self.entry(id).changes.as_ref().filter(|_| unit.is_complete);
            let is_it = |(h, c): &(Option<String>, String)| c == name && h.as_ref().is_none_or(|h| h == channel);
            if changes.is_none_or(|c| c.iter().any(is_it)) {
                continue; // It may be something else from here on.
            }
            for call in unit.calls.iter().filter(|c| c.channel.as_ref() == Some(channel) || c.passes_current) {
                for next in call.to.iter().filter_map(|n| self.find(id.0, id.1, Asked::by(call), n)) {
                    if seen.insert(next) {
                        self.compare_parcel(parcel, next, Some(id), out);
                        open.push(next);
                    }
                }
            }
        }
    }

    /// The same for what CICS passes.
    fn compare_commarea(&self, call: &Call<P>, to: EntryId, out: &mut Vec<Finding<P>>) {
        let entry = self.entry(to);
        let (Some(arguments), Some(parameters)) = (&call.arguments, &entry.parameters) else { return };
        let name = &entry.name;
        let is_complete = self.unit(to).is_complete;
        let does = self.does.get(&(to, 0)).copied().unwrap_or_default();
        let is_used = does.reads || does.writes || does.needs;
        let mut report = |place: &P, id, certainty, text| out.push(Finding { id, place: place.clone(), certainty, text });
        let (a, p) = match (arguments.first(), parameters.first()) {
            (Some(a), Some(p)) => (a, p),
            (Some(a), None) => return report(&a.place, crate::remarks::COMMAREA, Certainty::Remark, format!("{name} does not use DFHCOMMAREA, but gets {}", a.text)),
            (None, Some(p)) => {
                // It may know that by something else, such as the transaction.
                if is_used && is_complete && !p.is_optional {
                    report(&call.place, crate::remarks::COMMAREA, Certainty::Remark, format!("{name} uses DFHCOMMAREA, but gets no COMMAREA"));
                }
                return;
            }
            _ => return,
        };
        let sure = if a.assumed || p.assumed { Certainty::Unsure } else { Certainty::Sure };
        if let Some(size) = a.size {
            // CICS tells the program how much there is, in EIBCALEN. If it does
            // not look at that, it takes the length for granted.
            let extent = if is_complete { does.extent } else { 0 };
            if extent > size {
                let is_sure = !p.is_optional && a.room.is_some_and(|r| extent > r);
                let text = format!("{name} uses {} of DFHCOMMAREA, but gets only {} of {}", bytes(extent), bytes(size), a.text);
                let id = if is_sure { ids::CICS_COMMAREA_SIZE } else { crate::remarks::COMMAREA };
                return report(&a.place, id, if is_sure { sure } else { Certainty::Remark }, text);
            }
            if let Some(needed) = p.size.filter(|&n| n > size && !p.is_optional) {
                let text = format!("{name} gets {} of {}, but its DFHCOMMAREA has {}", bytes(size), a.text, bytes(needed));
                return report(&a.place, crate::remarks::COMMAREA, Certainty::Remark, text);
            }
        }
        let certainty = if is_used && is_complete && !p.is_optional { sure } else { Certainty::Remark };
        if let Some((certainty, text)) = compare_numbers(a, p, name, certainty) {
            let id = if certainty == Certainty::Remark { crate::remarks::COMMAREA } else { ids::CALLS_NUMBERS };
            report(&a.place, id, certainty, text);
        }
    }
}

/// What is wrong if a number is not stored as the program which gets it expects.
fn compare_numbers<P>(a: &Argument<P>, p: &Parameter, name: &str, certainty: Certainty) -> Option<(Certainty, String)> {
    let (x, y) = (a.number?, p.number?);
    if x.form != y.form {
        return Some((certainty, format!("{} is {}, but {} of {name} is {}", a.text, x.form.text(), p.name, y.form.text())));
    }
    if x.scale != y.scale && x.form != Form::Float {
        let decimals = many(x.scale.max(0), "decimal");
        return Some((certainty, format!("{} has {decimals}, but {} of {name} has {}", a.text, p.name, y.scale.max(0))));
    }
    // The order is not another one on all machines.
    let text = || format!("{} is passed as COMP-5, but {} of {name} is not, so its bytes may be in another order", a.text, p.name);
    (a.is_number && x.is_native && !y.is_native).then(|| (Certainty::Remark, text()))
}

fn many(n: impl Into<i128>, what: &str) -> String {
    let n = n.into();
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

fn bytes(n: u64) -> String {
    many(n, "byte")
}

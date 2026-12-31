//! Between programs: what each is called with, and what it does with that.
//!
//! [`summarize`] puts what matters to other programs into a [`Unit`], which
//! does not need the syntax tree any more, so that those of all files of a
//! project can be kept. [`link`] finds which program each CALL goes to, and
//! reports arguments which do not fit the parameters. It also decides on the
//! remarks about values which depend on what a called program does.

use std::collections::{BTreeSet, HashMap, HashSet};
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
    /// [MF] The flags of a CBL_READ_FILE are a literal whose first byte is known and not X"80", so that it does not change its file-offset
    /// (HRCLRHCALL3K). Of a literal whose first byte is not ASCII it is not known.
    pub(crate) keeps_offset: bool,
    /// [MF] They are a literal which begins with X"80", with which it only gives the size of the file in file-offset: it reads neither that nor
    /// byte-count (HRCLRHCALL3K) and leaves the buffer as it was.
    pub(crate) asks_size: bool,
    /// [MF] The arguments, by their places, in which the routine of the library that it names is proved to stay, by the table of
    /// `cobaltite_rules::libraries`. `None` if the table does not have the routine, or if the run refuses the CALL.
    pub(crate) stays_in: Option<Vec<usize>>,
    /// What it looks for, by the name in [`Call::to`] or [`Call::candidates`]: more than one for a name which an item has in several spellings.
    /// A name which is not here is found in any letters, as that of a command of CICS.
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
    /// [MF] See [`Program::file_name`].
    pub file_name: Option<String>,
    /// [MF] See [`Program::file_without_id`].
    pub file_without_id: Option<String>,
    /// See [`name_without_as`].
    pub name_without_as: Option<String>,
    /// [MF] A CALL by `file_name` finds it. Not in [`passed`] where it is there by its own name already.
    pub is_in_files: bool,
    /// [MF] A CALL in it finds a file in any letters: for Windows, where letters do not count.
    pub finds_any_file: bool,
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
            file_name: self.file_name.clone(),
            file_without_id: self.file_without_id.clone(),
            name_without_as: self.name_without_as.clone(),
            is_in_files: self.is_in_files,
            finds_any_file: self.finds_any_file,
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
        let flags = arguments.as_ref().and_then(|a| a.get(3)).and_then(|flags| flags.place.child_named("literal")).and_then(|l| first_byte(&text_of(&l)));
        let (keeps_offset, asks_size) = (flags.is_some_and(|b| b != 128), flags == Some(128));
        let misused = misused(model, p, &targets, &to, arguments.as_deref(), &call, asks_size);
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
fn misused(model: &Model, p: &Program, targets: &HashMap<*const Tree, Target>, to: &[String], arguments: Option<&[Argument]>, call: &Rc<Tree>, asks_size: bool) -> Vec<Misused> {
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
    let is_text = |node: &Rc<Tree>, i: &DataItem| has_part(node) || i.is_group() || number(i).is_none() && i.usage == Usage::Display;
    // Of ADDRESS OF, NULL and a pointer whose size is not known it is not told.
    let is_pointer = |a: &Argument| match a.place.child_named("identifier") {
        Some(node) => item(&node).and_then(|i| {
            let is_data = i.usage == Usage::Pointer || matches!(&i.usage, Usage::Other(u) if u.starts_with("POINTER-32"));
            let is_whole = !has_part(&node);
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
    // BY CONTENT passes a copy (HRLHLHPDF804). With the literal 128 for flags CBL_READ_FILE gives back its file-offset and not its buffer
    // (HRCLRHCALL3K); with other flags, or where they are not known, the buffer.
    let is_changed = |q: &libraries::Parameter| {
        matches!(q.usage, libraries::Usage::Changed | libraries::Usage::Written)
            && match (e.does == libraries::Does::ReadFile, q.name) {
                (true, "buffer") => !asks_size,
                (true, "file-offset") => asks_size,
                _ => !(e.does.is_byte_stream() && q.usage == libraries::Usage::Changed),
            }
    };
    // The address of a record of LINKAGE is passed itself, that of another item as a copy (HRLHLHPDF804).
    let is_register = |a: &Argument| {
        let of = a.place.child_named("addressOf").filter(|_| a.passing == Passing::Reference);
        of.and_then(|n| item(&n)).is_some_and(|i| i.section == Section::Linkage && i.parent.is_none())
    };
    let lost = e.parameters.iter().zip(arguments).filter(|(q, a)| is_changed(q) && a.name.is_none() && !is_register(a));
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
            let is_wanted = if is_handle { i.usage == Usage::NativeBinary } else { i.usage == Usage::CompX };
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
                    if !has_part(&identifier) {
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

/// Where a program can be entered. `id`: the number of the program. A name in a header can find a GLOBAL item of a program around it, whose
/// number counts there: that is no parameter of this one, and has no item here, as a name which is not defined ([`Declared::item`]).
pub(crate) fn headers(p: &Program, id: ProgramId) -> Vec<Header> {
    let Some(definition) = p.node.child_named("programDefinition") else { return Vec::new() };
    let items: HashMap<*const Tree, ItemId> = p
        .references
        .iter()
        .filter_map(|r| match r.outcome {
            Outcome::Resolved(Target { program, definition: Definition::Item(i) }) if program == id => Some((Rc::as_ptr(&r.node), i)),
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

/// For a call with an item: the programs which that can name, in the letters of the item, and what the statement looks for by them. They are
/// known if it only gets literals, from its VALUE clause and MOVE statements, also by MOVE from another item
/// of which that is known. Where it gets something else, the literals are kept as
/// candidates, with the reason why there can be other programs. For a command of CICS, which finds any letters, they are in capitals.
pub(crate) fn names_in_items(model: &Model, id: ProgramId, options: &Options) -> Vec<(Found, Vec<(String, Wanted)>)> {
    let p = &model.programs[id];
    let targets = resolved(p);
    let mut held = Held::new(p, &targets);
    let mut of = |call: &Call| -> Found {
        if !call.by_cics {
            return in_item(model, id, &mut held, &call.place, &call.text);
        }
        let unnamed = || format!("{} is not the name of an item", call.text);
        let name = call.place.child_named("cobolWord").filter(|_| !call.text.contains('(')).ok_or_else(unnamed)?;
        let target = *targets.get(&Rc::as_ptr(&name)).ok_or_else(unnamed)?;
        let (names, why) = values(&model.programs, &mut held, id, target)?;
        let mut names = in_capitals(&trimmed(names));
        if call.is_transaction {
            let program = |n: &String| options.transactions.get(n).cloned().ok_or_else(|| format!("which program the transaction {n} starts is not told"));
            names = names.iter().map(program).collect::<Result<_, _>>()?;
            names.sort();
            names.dedup();
        }
        Ok((names, why))
    };
    let mut all = Vec::new();
    for c in &p.calls {
        if !c.to.is_empty() {
            all.push((Ok((c.to.clone(), None)), c.wanted.clone()));
            continue;
        }
        let found = of(c);
        let statement = match &p.flow.steps[c.step].kind {
            StepKind::Statement(s) => s.child_named("callStatement").filter(|_| !c.by_cics),
            _ => None,
        };
        let names = found.as_ref().map_or(&[][..], |(names, _)| names);
        let looked_for = statement.map(|s| spellings(names, |name| wanted(p, name, None, readings_of(model, p, &s, Some(name)))));
        all.push((found, looked_for.unwrap_or_default()));
    }
    all
}

/// Names without the spaces and NULs around them, each once.
fn trimmed(names: Vec<String>) -> Vec<String> {
    let names: BTreeSet<String> = names.into_iter().map(|n| n.trim_matches([' ', '\0']).to_string()).collect();
    names.into_iter().collect()
}

/// The keys of names in [`Call::to`], each once.
pub(crate) fn in_capitals(names: &[String]) -> Vec<String> {
    let names: BTreeSet<String> = names.iter().map(|n| n.to_uppercase()).collect();
    names.into_iter().collect()
}

/// Names in an item as they are told: with their letters where those count for Micro Focus (HRCDRHCDIR1R), else in capitals.
pub(crate) fn as_told(p: &Program, names: &[String]) -> Vec<String> {
    let rule = p.settings.rules.run.program_names.filter(|_| p.gives_storage_around_items());
    let counts = |name: &str| rule.is_some_and(|r| r.referenced(&name.to_uppercase(), true, true) != r.referenced(&name.to_lowercase(), true, true));
    let names: BTreeSet<String> = names.iter().map(|n| if counts(n) { n.clone() } else { n.to_uppercase() }).collect();
    names.into_iter().collect()
}

/// [`Call::wanted`] for the names in an item: one for each spelling, but for those which look for the same.
fn spellings(names: &[String], of: impl Fn(&str) -> Option<Wanted>) -> Vec<(String, Wanted)> {
    let mut out: Vec<(String, Wanted)> = Vec::new();
    for name in names {
        let Some(wanted) = of(name) else { continue };
        let key = name.to_uppercase();
        // How it is written counts only for the ENTRY of another dialect.
        let is_same = |(k, w): &(String, Wanted)| *k == key && (&w.letters, w.readings) == (&wanted.letters, wanted.readings) && (w.is_micro_focus || w.written == wanted.written);
        if !out.iter().any(is_same) {
            out.push((key, wanted));
        }
    }
    out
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

/// The programs which the item in `place`, written as `text`, can name, in the letters of the item.
fn in_item(model: &Model, id: ProgramId, held: &mut Held, place: &Rc<Tree>, text: &str) -> Found {
    let unnamed = || format!("{text} is not the name of an item");
    let identifier = place.child_named("identifier").ok_or_else(unnamed)?;
    if has_part(&identifier) {
        return Err(format!("{text} is part of an item"));
    }
    let target = named(held.targets, &identifier).ok_or_else(unnamed)?.1;
    let named_so = |(names, why): (Vec<String>, Option<String>)| (trimmed(names).into_iter().filter(|n| !n.is_empty()).collect(), why);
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
        return held.entry(&identifier, i).map(named_so);
    }
    // A constant is its literal, also one written as X"91" or X"4142".
    if let Definition::Constant(c) = target.definition {
        let value = &model.programs[target.program].constants[c].value;
        if let Some(name) = hexadecimal(&model.programs[id].settings, value).and_then(|_| letters_in(&model.programs[id], value)) {
            return Ok((vec![name], None));
        }
    }
    values(&model.programs, held, id, target).map(named_so)
}

/// The programs whose address SET ... TO ENTRY or ADDRESS OF PROGRAM takes, as far as their names are known. Needs [`Program::uses`].
pub(crate) fn addressed(model: &Model, id: ProgramId) -> Vec<Addressed> {
    let p = &model.programs[id];
    let targets = resolved(p);
    let mut held = Held::new(p, &targets);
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
            let names: Vec<String> = match written {
                Some(name) => name.into_iter().collect(),
                None => in_item(model, id, &mut held, &place, &text).map(|(names, _)| names).unwrap_or_default(),
            };
            let wanted = spellings(&names, |name| pointed(p, name));
            out.push(Addressed { names: in_capitals(&names), text, place, statement, tells_library: true, wanted });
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
    let targets = resolved(&programs[id]);
    values(programs, &mut Held::new(&programs[id], &targets), id, of).ok().filter(|(_, why)| why.is_none()).map(|(names, _)| names)
}

/// The same, or some and why there may be others, or why none are known.
fn values(programs: &[Program], held: &mut Held, id: ProgramId, of: Target) -> Found {
    let (owner, p) = (&programs[of.program], &programs[id]);
    match of.definition {
        Definition::Constant(c) => {
            let constant = &owner.constants[c];
            names_of(characters_in(owner, &constant.value).map(|t| (vec![t], None)).ok_or_else(|| format!("{} is not a constant with an alphanumeric literal", constant.name)))
        }
        Definition::Item(i) if of.program != id => Err(format!("{} is in a program around this one", owner.items[i].name.as_deref().unwrap_or("FILLER"))),
        Definition::Item(_) if !p.flow.complete || !p.gaps.is_empty() => Err("the flow of the program is not known in full".to_string()),
        Definition::Item(i) => names_of(held.item(i)),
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

fn kind_of(p: &Program, leaf: ItemId) -> Result<Kind, String> {
    let x = &p.items[leaf];
    match &x.picture {
        Some(pic) if (x.usage == Usage::Display || p.stays_characters(leaf)) && matches!(pic.category, Category::Alphanumeric | Category::Alphabetic) && !x.justified => Ok(Kind::Text),
        Some(pic) if x.usage == Usage::Display && pic.category == Category::Numeric && !pic.signed && pic.scale == 0 => Ok(Kind::Digits),
        _ => Err(format!("{} is no alphanumeric item without JUSTIFIED, nor an unsigned integer of USAGE DISPLAY", x.name.as_deref().unwrap_or("FILLER"))),
    }
}

/// A text as it is in a receiver of `size` bytes. `None` for one without digits alone, for an unsigned integer.
fn fit(text: &str, size: usize, is_digits: bool) -> Option<String> {
    if !is_digits {
        let mut t: String = text.chars().take(size).collect();
        t.extend(std::iter::repeat_n(' ', size.saturating_sub(t.chars().count())));
        return Some(t);
    }
    let digits = text.trim_end();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let cut = &digits[digits.len().saturating_sub(size)..];
    Some(format!("{cut:0>size$}"))
}

/// The text of a literal or a figurative constant, which [`fit`] puts into a receiver.
fn literal_text(p: &Program, text: &str, is_digits: bool) -> Option<String> {
    let upper = text.trim().to_uppercase();
    match upper.as_str() {
        "SPACE" | "SPACES" => Some(String::new()),
        "ZERO" | "ZEROS" | "ZEROES" if is_digits => Some("0".to_string()),
        _ => match characters_in(p, text) {
            Some(t) if t.is_ascii() => Some(t),
            // A number, into an integer item.
            _ if is_digits && !upper.is_empty() && upper.bytes().all(|b| b.is_ascii_digit()) => Some(upper),
            _ => None,
        },
    }
}

/// Why the literal `text` gives no name: with EBCDIC the byte of a number is also a letter, whose program the CALL finds.
fn no_name(p: &Program, text: &str) -> String {
    match number_of_routine(text, p.library()).filter(|_| p.settings.rules.storage.ebcdic == Some(true)) {
        Some(n) => format!("X\"{n:02X}\", which is the number of a routine of the library and a letter of EBCDIC"),
        None => String::new(),
    }
}

fn too_many_in(what: &str) -> String {
    format!("{what} can have more than {MOST} values")
}

fn given_with(to: &str, what: &str, reason: &str) -> String {
    format!("{to} is given the value of {what}, and {reason}")
}

/// So often the answers for items which are moved to each other are worked out again.
const ROUNDS: usize = 64;

/// The names which some bytes can have: from what is there at the start, `None` for a byte without a value, and from what is put into them,
/// each a text and where it starts. And why these are not all, behind the name of the item. The order of the statements is not known, so a name
/// which not every order gives must not be among those which are all (the table in design/names-in-items.md).
fn names_from(start: &[Option<char>], gifts: &BTreeSet<(usize, String)>) -> (BTreeSet<String>, Option<&'static str>) {
    type Gift = (usize, String);
    let end = |(at, t): &Gift| at + t.chars().count();
    let put = |into: &[Option<char>], (at, t): &Gift| -> Vec<Option<char>> {
        let mut out = into.to_vec();
        out.iter_mut().skip(*at).zip(t.chars()).for_each(|(byte, c)| *byte = Some(c));
        out
    };
    let name = |bytes: &[Option<char>]| bytes.iter().copied().collect::<Option<String>>();
    let (whole, mut parts): (Vec<&Gift>, Vec<&Gift>) = gifts.iter().partition(|g| (g.0, end(g)) == (0, start.len()));
    let mut names: BTreeSet<String> = whole.iter().map(|(_, t)| t.clone()).collect();
    names.extend(name(start));
    if names.is_empty() && parts.is_empty() {
        return (names, None);
    }
    let all = |parts: &[&Gift]| parts.iter().fold(start.to_vec(), |bytes, part| put(&bytes, part));
    let is_kept = |n: &String| {
        let bytes: Vec<Option<char>> = n.chars().map(Some).collect();
        parts.iter().all(|part| name(&put(&bytes, part)).is_some_and(|n| names.contains(&n)))
    };
    // Without a value at the start, parts could fill the bytes before a whole text comes.
    let is_filled = !start.contains(&None) || parts.is_empty() || all(&parts).contains(&None);
    if !names.is_empty() && is_filled && names.iter().all(is_kept) {
        return (names, None);
    }
    if !whole.is_empty() {
        return (names, Some("is given values in parts"));
    }
    // A part which gives what is there at the start changes nothing, unless another one changes the same bytes.
    let changing: Vec<&Gift> = parts.iter().copied().filter(|part| put(start, part) != start).collect();
    let meet = |a: &Gift, b: &Gift| a.0 < end(b) && b.0 < end(a);
    parts.retain(|part| changing.iter().any(|c| c == part || meet(c, part)));
    let ranges: BTreeSet<(usize, usize)> = parts.iter().map(|part| (part.0, end(part))).collect();
    if ranges.len() == 1 {
        if let Some(changed) = parts.iter().map(|part| name(&put(start, part))).collect::<Option<Vec<_>>>() {
            names.extend(changed);
            return (names, None);
        }
    }
    let is_apart = ranges.iter().zip(ranges.iter().skip(1)).all(|(a, b)| a.1 <= b.0);
    if ranges.len() == parts.len() && is_apart && ranges.iter().all(|&(from, to)| start[from..to].iter().all(Option::is_none)) {
        if let Some(n) = name(&all(&parts)) {
            return (BTreeSet::from([n]), None);
        }
    }
    let why = if names.is_empty() { "is given a value only in a part" } else { "is given values in parts" };
    (names, Some(why))
}

/// Of a graph, for each node those which it asks: the groups which ask each other, each after those which it asks.
fn groups(asks: &[Vec<usize>]) -> Vec<Vec<usize>> {
    // Each node behind those which it asks, but for circles.
    let mut done = Vec::new();
    let mut seen = vec![false; asks.len()];
    for first in 0..asks.len() {
        let mut open = if std::mem::replace(&mut seen[first], true) { Vec::new() } else { vec![(first, 0)] };
        while let Some((n, next)) = open.last_mut() {
            match asks[*n].get(*next) {
                Some(&to) => {
                    *next += 1;
                    if !std::mem::replace(&mut seen[to], true) {
                        open.push((to, 0));
                    }
                }
                None => {
                    done.push(*n);
                    open.pop();
                }
            }
        }
    }
    let mut asked_by = vec![Vec::new(); asks.len()];
    asks.iter().enumerate().for_each(|(n, all)| all.iter().for_each(|&to| asked_by[to].push(n)));
    let mut out = Vec::new();
    for &first in done.iter().rev() {
        if !std::mem::replace(&mut seen[first], false) {
            continue;
        }
        let (mut group, mut next) = (vec![first], 0);
        while let Some(&n) = group.get(next) {
            next += 1;
            group.extend(asked_by[n].iter().copied().filter(|&by| std::mem::replace(&mut seen[by], false)));
        }
        out.push(group);
    }
    out.reverse();
    out
}

/// The bytes of an entry of a table of names: a table in an item which REDEFINES another
/// one, whose values give those of the entries. A literal subscript is that entry; another
/// one can be any entry, so all are candidates.
fn entries_of(p: &Program, identifier: &Rc<Tree>, item: ItemId) -> Result<(Vec<Bytes>, Option<String>), String> {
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
    let (entries, why): (Vec<usize>, Option<String>) = match &subscripts[..] {
        [s] if text_of(s).trim().bytes().all(|b| b.is_ascii_digit()) => {
            let k: usize = text_of(s).trim().parse().map_err(|_| format!("{text} has no subscript which is known"))?;
            if k == 0 || k > count {
                return Err(format!("{k} is no subscript of {name}, which has {count} entries"));
            }
            (vec![k], None)
        }
        _ => ((1..=count).collect(), Some(format!("the subscript of {text} is not a literal"))),
    };
    let of = |k: usize| Bytes { item: under, start: (own.offset + (k as u64 - 1) * entry.size - base.offset) as usize, size: own.size as usize };
    Ok((entries.into_iter().map(of).collect(), why))
}

/// Bytes of an item, counted from its start: all of it, or those which an entry of a table has that redefines it. These can go beyond its
/// end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Bytes {
    item: ItemId,
    start: usize,
    size: usize,
}

/// A MOVE which puts something into the bytes that are asked for, or into some of them.
struct Gift {
    /// The name of the receiver.
    to: String,
    /// Where the receiver, or the part of it which is named, starts, counted from the first byte that is asked for, and its size.
    start: isize,
    size: usize,
    is_digits: bool,
    from: Sender,
}

enum Sender {
    Text(String),
    /// The questions for the bytes of an item, one, or of each entry of a table which it can be, and how the statement names it.
    Items(Vec<usize>, String),
}

/// What else than a VALUE clause tells of some bytes, in the order of the program.
enum Given {
    Gift(Gift),
    /// Why not all names are known.
    Reason(String),
}

/// A question for some bytes, and its answer.
struct Question {
    bytes: Bytes,
    /// Why nothing at all can be told.
    fails: Option<String>,
    /// By the VALUE clauses. `None` for a byte without one, which is no space.
    start: Vec<Option<char>>,
    given: Vec<Given>,
    names: BTreeSet<String>,
    /// Whether these are not all.
    is_open: bool,
    /// Why, if that comes from all of its gifts together.
    together: Option<String>,
    /// It gets its own value back, changed or cut ([`Held::leave`]).
    is_circle: bool,
    is_answered: bool,
}

impl Question {
    fn is_unset_in_part(&self) -> bool {
        self.start.iter().any(Option::is_none) && self.start.iter().any(Option::is_some)
    }

    fn is_whole(&self, gift: &Gift) -> bool {
        (gift.start, gift.size) == (0, self.bytes.size)
    }
}

/// What items can hold, for the programs which they name: from their VALUE clauses, and from what MOVE gives them, wherever the
/// statement stands (design/names-in-items.md). The answers are kept for further questions.
struct Held<'a> {
    p: &'a Program,
    targets: &'a HashMap<*const Tree, Target>,
    questions: Vec<Question>,
    numbers: HashMap<Bytes, usize>,
    leaves: HashMap<ItemId, Rc<Result<Vec<(ItemId, Kind)>, String>>>,
    /// The VALUE clauses by the first record of their storage, which those that redefine it share ([`uses::first_there`]).
    values: HashMap<ItemId, Rc<Vec<Valued>>>,
}

/// An item with a VALUE, and what [`Held::value_of`] gives for it.
struct Valued {
    item: ItemId,
    text: Option<(usize, Vec<char>)>,
}

impl<'a> Held<'a> {
    fn new(p: &'a Program, targets: &'a HashMap<*const Tree, Target>) -> Self {
        Held { p, targets, questions: Vec::new(), numbers: HashMap::new(), leaves: HashMap::new(), values: HashMap::new() }
    }

    /// The names in an item, each as wide as the item: all of them, or some and why there can be others, or why none can be told.
    fn item(&mut self, item: ItemId) -> Found {
        let n = self.number(self.all_of(item));
        self.answer();
        self.found(n)
    }

    /// The same for an entry of a table, whose subscript need not be known.
    fn entry(&mut self, identifier: &Rc<Tree>, item: ItemId) -> Found {
        let (entries, why) = entries_of(self.p, identifier, item)?;
        let numbers: Vec<usize> = entries.into_iter().map(|b| self.number(b)).collect();
        self.answer();
        let (mut names, mut why) = (BTreeSet::new(), why);
        for n in numbers {
            let (own, reason) = self.found(n)?;
            names.extend(own);
            why = why.or(reason);
        }
        if names.len() > MOST {
            return Err(too_many_in(&text_of(identifier)));
        }
        Ok((names.into_iter().collect(), why))
    }

    fn found(&self, n: usize) -> Found {
        let q = &self.questions[n];
        match &q.fails {
            Some(reason) => Err(reason.clone()),
            None => Ok((q.names.iter().cloned().collect(), q.is_open.then(|| self.why(n)))),
        }
    }

    fn all_of(&self, item: ItemId) -> Bytes {
        Bytes { item, start: 0, size: self.p.items[item].layout.map_or(0, |l| l.size as usize) }
    }

    fn name(&self, item: ItemId) -> &'a str {
        self.p.items[item].name.as_deref().unwrap_or("FILLER")
    }

    fn number(&mut self, bytes: Bytes) -> usize {
        if let Some(&n) = self.numbers.get(&bytes) {
            return n;
        }
        let n = self.questions.len();
        let (start, given, names) = (vec![None; bytes.size], Vec::new(), BTreeSet::new());
        self.questions.push(Question { bytes, fails: None, start, given, names, is_open: false, together: None, is_circle: false, is_answered: false });
        self.numbers.insert(bytes, n);
        n
    }

    /// Answers what is asked, and all that this asks in turn.
    fn answer(&mut self) {
        let first = self.questions.iter().position(|q| !q.is_answered).unwrap_or(self.questions.len());
        let mut n = first;
        while n < self.questions.len() {
            if let Err(reason) = self.read(n) {
                let q = &mut self.questions[n];
                (q.fails, q.is_open) = (Some(reason), true);
                q.given.clear();
            }
            n += 1;
        }
        // Those before the first one ask nothing which is not answered.
        let senders = |q: &Question| -> Vec<usize> {
            let of = |g: &Given| if let Given::Gift(Gift { from: Sender::Items(all, _), .. }) = g { all.clone() } else { Vec::new() };
            q.given.iter().flat_map(of).filter(|&s| s >= first).map(|s| s - first).collect()
        };
        let asks: Vec<Vec<usize>> = self.questions[first..].iter().map(senders).collect();
        for group in groups(&asks) {
            let is_circle = group.len() > 1 || asks[group[0]].contains(&group[0]);
            let group: Vec<usize> = group.into_iter().map(|n| n + first).collect();
            self.settle(&group, is_circle);
            for n in group {
                self.questions[n].is_answered = true;
            }
        }
    }

    /// The elementary items of an item, which are all of characters or unsigned integers.
    fn leaves(&mut self, item: ItemId) -> Rc<Result<Vec<(ItemId, Kind)>, String>> {
        let p = self.p;
        let of = || {
            let x = &p.items[item];
            let (name, record) = (x.name.as_deref().unwrap_or("FILLER"), &p.items[p.record_of(item)]);
            if !matches!(x.section, Section::WorkingStorage | Section::LocalStorage) {
                return Err(format!("{name} is not in the WORKING-STORAGE or LOCAL-STORAGE SECTION"));
            }
            if x.global || record.global || record.external {
                return Err(format!("{name} is GLOBAL or EXTERNAL, so other programs can change it"));
            }
            leaves_of(p, item)?.into_iter().map(|leaf| Ok((leaf, kind_of(p, leaf)?))).collect()
        };
        self.leaves.entry(item).or_insert_with(|| Rc::new(of())).clone()
    }

    /// The VALUE clauses of the storage which an item is in, in the order of the data description. Each text is worked out once.
    fn values(&mut self, item: ItemId) -> Rc<Vec<Valued>> {
        let p = self.p;
        let root = |i: ItemId| uses::first_there(p, p.record_of(i));
        let first = root(item);
        if let Some(all) = self.values.get(&first) {
            return all.clone();
        }
        let of = |i: ItemId| Valued { item: i, text: self.value_of(i).map(|(at, t)| (at, t.chars().collect())) };
        let all: Rc<Vec<Valued>> = Rc::new((0..p.items.len()).filter(|&i| p.items[i].value.is_some() && root(i) == first).map(of).collect());
        self.values.insert(first, all.clone());
        all
    }

    /// The text which a VALUE clause of an item puts into the storage where it starts, if that is one place with characters or digits: not of an
    /// item in a table, nor of one of another kind.
    fn value_of(&self, item: ItemId) -> Option<(usize, String)> {
        let (p, x) = (self.p, &self.p.items[item]);
        let at = x.layout.filter(|l| !l.moves)?.offset as usize;
        if std::iter::successors(Some(item), |&i| p.items[i].parent).any(|i| p.items[i].occurs.is_some()) {
            return None;
        }
        let is_digits = !x.is_group() && kind_of(p, item).ok()? == Kind::Digits;
        Some((at, literal_text(p, x.value.as_ref()?, is_digits).and_then(|t| fit(&t, self.all_of(item).size, is_digits))?))
    }

    /// Reads what the VALUE clauses and the statements tell of the bytes of a question.
    fn read(&mut self, n: usize) -> Result<(), String> {
        let p = self.p;
        let bytes = self.questions[n].bytes;
        let all = self.leaves(bytes.item);
        let leaves = (*all).as_ref().map_err(String::clone)?;
        let layout = p.items[bytes.item].layout.ok_or_else(|| format!("the size of {} is not known", self.name(bytes.item)))?;
        // From the start of the record.
        let from = layout.offset as usize + bytes.start;
        let end = |item: ItemId| p.items[item].layout.map_or(0, |l| (l.offset + l.size) as usize);
        let mut done: HashSet<*const uses::Use> = HashSet::new();
        let values = self.values(bytes.item);
        for &(leaf, kind) in leaves {
            let Some(own) = p.items[leaf].layout.map(|l| l.offset as usize) else { continue };
            if own >= from + bytes.size || end(leaf) <= from {
                continue;
            }
            // The item and all groups around it.
            let chain: Vec<ItemId> = std::iter::successors(Some(leaf), |&i| p.items[i].parent).collect();
            // In the order of the data description: the VALUE of an item in a group is put over that of the group, and what redefines an item
            // has the VALUE of that. Of one of these which is not known the bytes are as without a VALUE.
            for &Valued { item: a, ref text } in values.iter() {
                if let Some((at, text)) = text {
                    for b in own.max(from).max(*at)..end(leaf).min(from + bytes.size).min(at + text.len()) {
                        self.questions[n].start[b - from] = Some(text[b - at]);
                    }
                } else if chain.contains(&a) {
                    let (of, value) = (self.name(a), p.items[a].value.as_deref().unwrap_or_default());
                    self.questions[n].given.push(Given::Reason(match no_name(p, value) {
                        why if why.is_empty() => format!("the VALUE of {of} is not an alphanumeric literal"),
                        why => format!("the VALUE of {of} is {why}"),
                    }));
                    // The bytes have no known value then.
                    for b in own.max(from)..end(leaf).min(from + bytes.size) {
                        self.questions[n].start[b - from] = None;
                    }
                }
            }
            for u in uses::of_storage(p, leaf) {
                if matches!(u.access, Access::Read | Access::Length) {
                    continue;
                }
                // A MOVE to the item, to one in it or to a group around it, which names that. One to what redefines a part of it is none.
                let is_named = chain.contains(&u.item) && !u.implicit;
                let is_asked = is_named && !self.is_around(u.item, bytes.item);
                // One which reads the item too, as `MOVE I TO I (4:1)`, is an update.
                if matches!(u.access, Access::Write | Access::Update) && is_named {
                    if !done.insert(u as *const uses::Use) {
                        continue;
                    }
                    if let Some(given) = self.gift(u, (from, bytes.size), u.item == leaf && kind == Kind::Digits) {
                        self.questions[n].given.extend(given);
                        continue;
                    }
                }
                let name = self.name(leaf);
                let reason = match u.access {
                    Access::Write if is_asked => format!("{} is set by {}", self.name(u.item), statement_of(p, u.step)),
                    Access::Write | Access::Update | Access::ReadWrite if !is_asked => format!("{name} is set where it is not named, as with {}", self.name(u.item)),
                    Access::Any if u.argument.is_some() => format!("{name} is passed to a program, which may change it"),
                    _ => format!("{name} is set by {}", statement_of(p, u.step)),
                };
                self.questions[n].given.push(Given::Reason(reason));
            }
        }
        // Bytes behind its end belong to what redefines it: each change of that is one of them.
        if bytes.start + bytes.size > layout.size as usize {
            let is_other = |u: ItemId| u != bytes.item && !self.is_around(u, bytes.item) && !self.is_around(bytes.item, u);
            let changes = |u: &&uses::Use| !matches!(u.access, Access::Read | Access::Length) && is_other(u.item);
            if let Some(u) = uses::of_storage(p, bytes.item).find(changes) {
                let reason = format!("{} is set where it is not named, as with {}", self.name(bytes.item), self.name(u.item));
                self.questions[n].given.push(Given::Reason(reason));
            }
        }
        Ok(())
    }

    /// Whether `group` is one around `item`.
    fn is_around(&self, group: ItemId, item: ItemId) -> bool {
        std::iter::successors(self.p.items[item].parent, |&i| self.p.items[i].parent).any(|i| i == group)
    }

    /// What a use gives, which is one by a MOVE that names its receiver, or why that is not known; nothing if it is none of the bytes, `size`
    /// from `from` on. `None` for another use.
    fn gift(&mut self, u: &uses::Use, (from, size): (usize, usize), is_digits: bool) -> Option<Vec<Given>> {
        let p = self.p;
        let Some(StepKind::Statement(s)) = u.step.map(|s| &p.flow.steps[s].kind) else { return None };
        let m = s.child_named("moveStatement")?;
        let receiver = m.children_named("identifier").into_iter().find(|i| crate::texts::is_within(&u.node, i))?;
        if own_below(&receiver, &["subscript"]).is_some() {
            return None;
        }
        let literal = m.child_named("literal");
        let sending = m.child_named("sending").and_then(|s| s.child_named("identifier"));
        if literal.is_none() && sending.is_none() {
            return None;
        }
        let to = self.name(u.item).to_string();
        let because = |reason: String| Some(vec![Given::Reason(reason)]);
        let layout = p.items[u.item].layout?;
        let part = match own_part(&receiver) {
            None => None,
            Some(m) => match crate::texts::part(&m, layout.size as usize).filter(|&(_, length)| length > 0) {
                Some(_) if is_digits => return because(format!("{to} is given a value in a part")),
                Some(part) => Some(part),
                None => return because(format!("{to} is given a value in a part whose place is not known here")),
            },
        };
        let (at, length) = part.unwrap_or((0, layout.size as usize));
        let start = (layout.offset as usize + at) as isize - from as isize;
        if start >= size as isize || start + length as isize <= 0 {
            return Some(Vec::new());
        }
        let gift = |from: Sender| Given::Gift(Gift { to: to.clone(), start, size: length, is_digits, from });
        if let Some(l) = literal {
            let text = text_of(&l);
            return match literal_text(p, &text, is_digits).filter(|t| fit(t, length, is_digits).is_some()) {
                Some(t) => Some(vec![gift(Sender::Text(t))]),
                None => because(match no_name(p, &text) {
                    why if why.is_empty() => format!("{to} is given {text}, which is not an alphanumeric literal"),
                    why => format!("{to} is given {why}"),
                }),
            };
        }
        let sending = sending?;
        let what = text_of(&sending);
        if has_part(&sending) {
            return because(format!("{to} is given part of {what}"));
        }
        let given = |reason: String| Given::Reason(given_with(&to, &what, &reason));
        Some(match named(self.targets, &sending) {
            Some((_, Target { definition: Definition::Item(i), program })) if program == u.program => {
                let (all, why) = match first_below(&sending, "subscript") {
                    None => (vec![self.all_of(i)], None),
                    Some(_) => match entries_of(p, &sending, i) {
                        Ok(entries) => entries,
                        Err(reason) => return Some(vec![given(reason)]),
                    },
                };
                let numbers = all.into_iter().map(|b| self.number(b)).collect();
                why.map(given).into_iter().chain([gift(Sender::Items(numbers, what.clone()))]).collect()
            }
            Some((_, Target { definition: Definition::Constant(c), .. })) => match characters_in(p, &p.constants[c].value) {
                Some(t) if fit(&t, length, is_digits).is_some() => vec![gift(Sender::Text(t))],
                Some(t) => vec![given(format!("{} is not an unsigned integer", t.trim_end()))],
                None => vec![given(format!("{what} is not a constant with an alphanumeric literal"))],
            },
            _ => vec![given(format!("{what} is not an item of this program"))],
        })
    }

    /// The names which a gift has, and what about itself makes them not all known.
    fn sent<'b>(&'b self, gift: &'b Gift) -> (BTreeSet<&'b str>, Option<String>) {
        let (all, what) = match &gift.from {
            Sender::Text(t) => return (BTreeSet::from([t.as_str()]), None),
            Sender::Items(all, what) => (all, what),
        };
        let names: BTreeSet<&str> = all.iter().flat_map(|&s| &self.questions[s].names).map(String::as_str).collect();
        let given = |reason: String| Some(given_with(&gift.to, what, &reason));
        if names.len() > MOST {
            return (BTreeSet::new(), given(too_many_in(what)));
        }
        // Of one whose names are not all known the reason of that is told.
        if all.iter().any(|&s| self.questions[s].is_unset_in_part() && !self.questions[s].is_open) {
            return (names, given(format!("{what} has bytes without a value")));
        }
        let other = names.iter().find(|t| fit(t, gift.size, gift.is_digits).is_none());
        let why = other.and_then(|t| given(format!("{} is not an unsigned integer", t.trim_end())));
        (names, why)
    }

    /// What a gift puts into the bytes of a question, and from where on.
    fn put(&self, q: &Question, gift: &Gift, text: &str) -> Option<(usize, String)> {
        let text = fit(text, gift.size, gift.is_digits)?;
        let before = (-gift.start).max(0) as usize;
        let at = gift.start.max(0) as usize;
        let length = (gift.size - before).min(q.bytes.size - at);
        Some((at, text.chars().skip(before).take(length).collect()))
    }

    /// The names in the bytes of a question, whether there can be others, and why, if that comes from all gifts together: from the answers
    /// which there are so far.
    fn work_out(&self, n: usize) -> (BTreeSet<String>, bool, Option<String>) {
        let q = &self.questions[n];
        let mut is_open = false;
        let mut gifts = BTreeSet::new();
        for given in &q.given {
            let Given::Gift(gift) = given else { is_open = true; continue };
            let (names, why) = self.sent(gift);
            is_open |= why.is_some() || matches!(&gift.from, Sender::Items(all, _) if all.iter().any(|&s| self.questions[s].is_open));
            gifts.extend(names.into_iter().filter_map(|t| self.put(q, gift, t)));
        }
        let (names, why) = names_from(&q.start, &gifts);
        let together = why.map(|why| format!("{} {why}", self.name(q.bytes.item)));
        (names, is_open || together.is_some(), together)
    }

    /// Answers the questions of a group which ask each other, or a single one. All that they ask besides is answered.
    fn settle(&mut self, group: &[usize], is_circle: bool) {
        let mut circle: BTreeSet<usize> = BTreeSet::new();
        if is_circle {
            let changes = |&n: &usize| self.questions[n].given.iter().any(|g| {
                let Given::Gift(gift) = g else { return false };
                let Sender::Items(all, _) = &gift.from else { return false };
                let size = self.questions[n].bytes.size;
                all.iter().any(|s| group.contains(s) && (!self.questions[n].is_whole(gift) || self.questions[*s].bytes.size != size))
            });
            if group.iter().any(changes) {
                circle.extend(group);
            }
        }
        loop {
            for &n in &circle {
                if self.questions[n].fails.is_none() {
                    self.leave(n, group);
                }
            }
            let mut changed: Vec<usize> = Vec::new();
            for _ in 0..ROUNDS {
                changed = Vec::new();
                let answers: Vec<_> = group.iter().filter(|n| !circle.contains(n) && self.questions[**n].fails.is_none()).map(|&n| (n, self.work_out(n))).collect();
                for (n, (names, is_open, together)) in answers {
                    let is_too_much = names.len() > MOST;
                    let q = &mut self.questions[n];
                    if is_too_much {
                        // For good, as the others of the group would else get these names and lose them in turn.
                        let name = self.p.items[q.bytes.item].name.as_deref().unwrap_or("FILLER");
                        q.fails = Some(format!("{}, from the values of its items", too_many_in(name)));
                        (q.names, q.is_open) = (BTreeSet::new(), true);
                        changed.push(n);
                        continue;
                    }
                    if (&q.names, q.is_open) != (&names, is_open) {
                        changed.push(n);
                    }
                    (q.names, q.is_open, q.together) = (names, is_open, together);
                }
                if changed.is_empty() || !is_circle {
                    return;
                }
            }
            circle.extend(changed);
        }
    }

    /// The answer for bytes which get their own value back, changed or cut: what the text alone says fills them.
    fn leave(&mut self, n: usize, group: &[usize]) {
        let q = &self.questions[n];
        let mut names: BTreeSet<String> = q.start.iter().copied().collect::<Option<String>>().into_iter().collect();
        let mut through = None;
        for given in &q.given {
            match given {
                Given::Gift(gift @ Gift { from: Sender::Text(t), .. }) if q.is_whole(gift) || gift.start <= 0 && gift.start + gift.size as isize >= q.bytes.size as isize => {
                    names.extend(self.put(q, gift, t).map(|(_, t)| t));
                }
                Given::Gift(Gift { from: Sender::Items(all, what), to, .. }) if through.is_none() && all.iter().any(|s| group.contains(s)) => {
                    let what = if all.contains(&n) { "itself" } else { what.as_str() };
                    through = Some(format!("{to} is given its own value through {what}"));
                }
                _ => {}
            }
        }
        let q = &mut self.questions[n];
        if names.len() > MOST {
            names.clear();
        }
        (q.names, q.is_open, q.together, q.is_circle) = (names, true, through, true);
    }

    /// Why the names of a question are not all known: the first reason, in the order of the program.
    fn why(&self, n: usize) -> String {
        let own = self.reason(n, &mut HashSet::new());
        own.unwrap_or_else(|| format!("{} is given its own value", self.name(self.questions[n].bytes.item)))
    }

    /// `seen`: the questions which are looked at already, as they can ask each other.
    fn reason(&self, n: usize, seen: &mut HashSet<usize>) -> Option<String> {
        let q = &self.questions[n];
        if !seen.insert(n) {
            return None;
        }
        if q.fails.is_some() {
            return q.fails.clone();
        }
        for given in &q.given {
            let gift = match given {
                Given::Reason(reason) => return Some(reason.clone()),
                Given::Gift(gift) => gift,
            };
            if let (_, Some(why)) = self.sent(gift) {
                return Some(why);
            }
            let Sender::Items(all, what) = &gift.from else { continue };
            // Of the others in its circle the reason is the circle.
            for &s in all.iter().filter(|&&s| self.questions[s].is_open && !(q.is_circle && self.questions[s].is_circle)) {
                if let Some(reason) = self.reason(s, seen) {
                    return Some(given_with(&gift.to, what, &reason));
                }
            }
        }
        q.together.clone()
    }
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

/// [MF] Whether a CALL in a program finds a file in any letters (article 10994 of the vendor's community): for Windows, unless letters count.
pub fn finds_any_file(p: &Program) -> bool {
    let rules = &p.settings.rules;
    rules.platform == Some(cobaltite_rules::Platform::Windows) && rules.run.program_names.is_some_and(|names| !names.has_case())
}

/// [MF] Whether no file is looked for by a name, in capitals: that of a routine of the library or of the run-time system comes before it.
pub fn is_no_file(library: Option<Library>, name: &str) -> bool {
    libraries::routine(library, name).is_some() || libraries::executed(library, name).is_some() || is_run_time_routine(name)
}

/// Whether a name, in capitals, is one of a routine of the run-time system which is in no library of a compiler.
pub fn is_run_time_routine(name: &str) -> bool {
    libraries::RUN_TIME_ROUTINES.contains(&name)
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
            file_name: p.file_name.clone(),
            file_without_id: p.file_without_id.clone(),
            name_without_as: name_without_as(p),
            is_in_files: true,
            finds_any_file: finds_any_file(p),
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
    /// [MF] The programs whose file has a name of its own, by that in capitals.
    files_named: HashMap<String, Vec<EntryId>>,
    does: HashMap<(EntryId, usize), Does>,
}

/// By what a statement looks for a program.
#[derive(Clone, Copy)]
struct Asked<'a> {
    by_cics: bool,
    /// One of [`Call::wanted`]; `None` for any letters.
    wanted: Option<&'a Wanted>,
    /// It is a CALL, which finds a program by the name of its file too; SET ... TO ENTRY and ADDRESS OF PROGRAM name none (HRLHLHPDFC03).
    is_call: bool,
}

impl<'a> Asked<'a> {
    /// What a CALL looks for by one of its names, each of its spellings.
    fn of<P>(call: &'a Call<P>, name: &str) -> Vec<Self> {
        Asked::among(call.by_cics, &call.wanted, name).into_iter().map(|asked| Asked { is_call: !call.by_cics, ..asked }).collect()
    }

    fn among(by_cics: bool, wanted: &'a [(String, Wanted)], name: &str) -> Vec<Self> {
        let all: Vec<Self> = wanted.iter().filter(|(n, _)| n == name).map(|(_, w)| Asked { by_cics, wanted: Some(w), is_call: false }).collect();
        if all.is_empty() { vec![Asked { by_cics, wanted: None, is_call: false }] } else { all }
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
    let mut settled: Settled = l.public.iter().map(|(&(by_cics, name), ids)| ((by_cics, name.to_string()), ids.iter().map(|&id| l.settled(id)).collect())).collect();
    // [MF] Under the name of its file too, which the unit has as `Unit::file_name`. A program whose own name is that of its file
    // is there under one name, as `by_file` is asked only where nothing has the name.
    for (file, ids) in &l.files_named {
        let units = settled.entry((false, file.clone())).or_default();
        let own = l.public.get(&(false, file.as_str())).map_or(&[][..], Vec::as_slice);
        for &id in ids.iter().filter(|id| !own.contains(id)) {
            units.push(l.settled(id));
        }
    }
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
    let headers: Vec<Vec<Header>> = model.programs.iter().enumerate().map(|(id, p)| headers(p, id)).collect();
    let of = |u: usize, c: &Call| {
        let names = if c.to.is_empty() { &c.candidates } else { &c.to };
        let found_all: Vec<Option<EntryId>> = names.iter().flat_map(|n| l.find_each(0, u, c, n)).collect();
        let mut seen = HashSet::new();
        let to = found_all.iter().flatten().filter(|id| seen.insert(**id)).filter_map(|&(_, i, e)| Some((i, headers[i].get(e)?.step))).collect();
        let found: Vec<Option<EntryId>> = names.iter().map(|n| l.find_each(0, u, c, n).into_iter().flatten().next()).collect();
        let entries: Vec<Option<(ProgramId, StepId)>> = found.iter().map(|id| id.and_then(|(_, i, e)| Some((i, headers[i].get(e)?.step)))).collect();
        let fails = match &model.programs[u].flow.steps[c.step].kind {
            StepKind::Statement(s) => ["onOverflow", "onException", "threadPhrase"].iter().any(|n| first_below(s, n).is_some()),
            _ => true,
        };
        let all_here = c.unknown.is_none() && !names.is_empty() && found_all.iter().all(Option::is_some);
        Local { step: c.step, to, only_these: all_here && !fails, names: names.clone(), found: entries, elsewhere: !all_here }
    };
    files[0].iter().enumerate().map(|(u, unit)| unit.calls.iter().filter(|c| !c.by_cics && !c.is_transaction).map(|c| of(u, c)).collect()).collect()
}

/// The records which the callers of a program pass for each of its entries, with the item of RETURNING.
pub fn parameters(p: &Program, id: ProgramId) -> HashMap<StepId, HashSet<ItemId>> {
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

/// The name which a program would have for the system without the literal after AS, by the rules of its file, if it has one.
pub fn name_without_as(p: &Program) -> Option<String> {
    outside_name(p)?;
    let letters = letters_of_name(p);
    Some(p.settings.rules.run.program_names.map_or_else(|| letters.clone(), |names| names.defined(&letters, p.parent.is_none())))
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

/// Whether a program or a prototype has a second name in capitals: `None` for every program. With CASE a separate program or prototype has
/// one name, as it is written (HRCDRHCDIR1R): its name by [`cobaltite_rules::ProgramNames::defined`] of the rules of its file.
pub fn open_capitals(_p: &Program) -> Option<String> {
    None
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

/// The same for the name of a SET ... TO ENTRY or an ADDRESS OF PROGRAM ([`cobaltite_rules::ProgramNames::pointed`]), written so in a
/// literal or an item.
fn pointed(p: &Program, written: &str) -> Option<Wanted> {
    let names = p.settings.rules.run.program_names?;
    let is_accepted = accepts_open_names(p);
    // The stored names which are put in capitals before they are compared are those in small letters. With the point accepted the name is as it is written.
    let one = |x: cobaltite_rules::Pointed| Letters::new(if x.folds_program { x.name.to_ascii_lowercase() } else { x.name }, None);
    let letters = names.pointed(written, true, true).into_iter().filter(|x| !is_accepted || !x.folds_program).map(one).collect();
    let readings = if is_accepted { Readings::Written } else { Readings::Either };
    Some(Wanted { is_micro_focus: p.gives_storage_around_items(), letters, written: Some(written.to_string()), readings })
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
    // One which is there by its own name does not count for that of its file as well: only a name which nothing has finds it so.
    let is_named = |n: &(bool, String), u: &Unit<()>| u.entries.iter().any(|e| (e.by_cics, &e.name) == (n.0, &n.1));
    let found = |n: &(bool, String)| {
        let own = |u: &&Unit<()>| is_named(n, u);
        let all: Vec<Unit<()>> = others.get(n).into_iter().flatten().cloned().collect();
        let has_own = all.iter().any(|u| own(&u));
        all.into_iter().filter(move |u| !has_own || is_named(n, u)).map(move |u| if is_named(n, &u) { Unit { is_in_files: false, ..u } } else { u }).collect::<Vec<_>>()
    };
    let others: Vec<Vec<Unit<()>>> = names.iter().flat_map(found).map(|u| vec![u]).collect();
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
        let mut l = Linker { files, public: HashMap::new(), files_named: HashMap::new(), does: HashMap::new() };
        for (f, units) in files.iter().enumerate() {
            for (u, unit) in units.iter().enumerate().filter(|(_, unit)| unit.parent.is_none()) {
                for (e, entry) in unit.entries.iter().enumerate() {
                    l.public.entry((entry.by_cics, &entry.name)).or_default().push((f, u, e));
                }
                if let Some(file) = unit.file_name.as_ref().filter(|_| unit.is_in_files && !unit.entries.is_empty()) {
                    let own = l.main_entry(f, u);
                    l.files_named.entry(file.to_uppercase()).or_default().push((f, u, own));
                }
            }
        }
        l
    }

    /// The entry of a program itself, not one of its ENTRY statements or for CICS.
    fn main_entry(&self, f: usize, u: usize) -> usize {
        self.files[f][u].entries.iter().position(|e| !e.by_cics && !e.stored.is_entry).unwrap_or(0)
    }

    /// [MF] The programs whose file has the name of a CALL in a program, as `by_file` of cobaltite_runtime::programs: asked where nothing else
    /// has the name, in capitals.
    fn by_file(&self, f: usize, from: usize, asked: Asked, name: &str) -> &[EntryId] {
        let unit = &self.files[f][from];
        let Some(wanted) = asked.wanted.filter(|w| asked.is_call && w.is_micro_focus) else { return &[] };
        let Some(all) = self.files_named.get(name).filter(|_| !is_no_file(unit.library, name)) else { return &[] };
        let has_name = |id: &EntryId| unit.finds_any_file || wanted.letters.iter().any(|l| self.unit(*id).file_name.as_ref() == Some(&l.as_written));
        // Two files whose names differ by their letters are not told apart where only one of them has the name: then it is not known which.
        match all.iter().all(has_name) {
            true => all,
            false => all.iter().position(|id| has_name(id)).filter(|_| all.iter().filter(|id| has_name(id)).count() == 1).map_or(&[], |i| &all[i..=i]),
        }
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
        let is_main = id.2 == self.main_entry(id.0, id.1);
        Unit {
            parent: None,
            library: unit.library,
            is_common: unit.is_common,
            is_seen_inside: unit.is_seen_inside,
            is_complete: unit.is_complete,
            gives_storage_around_items: unit.gives_storage_around_items,
            can_leave: unit.can_leave,
            file_name: unit.file_name.clone().filter(|_| is_main),
            file_without_id: unit.file_without_id.clone().filter(|_| is_main),
            name_without_as: unit.name_without_as.clone(),
            is_in_files: true,
            finds_any_file: unit.finds_any_file,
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
        crate::letters::found(asked.wanted, &stored).map(|found| found.into_iter().map(|i| all[i]).collect())
    }

    /// Whether a separate program or entry point has the name by any reading.
    fn is_public(&self, asked: Asked, name: &str) -> bool {
        self.named(asked, name).iter().any(|found| !found.is_empty())
    }

    /// [MF] Of several separate programs which a CALL finds by one PROGRAM-ID, that in the file of the name: as `ranked` of
    /// cobaltite_runtime::programs. Else all of them.
    fn ranked(&self, f: usize, from: usize, asked: Asked, name: &str, found: Vec<EntryId>) -> Vec<EntryId> {
        let Some(wanted) = asked.wanted.filter(|w| asked.is_call && w.is_micro_focus && found.len() > 1) else { return found };
        let file = |id: &EntryId| self.unit(*id).file_name.as_ref().or(self.unit(*id).file_without_id.as_ref());
        let own = |id: &EntryId| {
            let (unit, entry) = (self.unit(*id), self.entry(*id));
            unit.name_without_as.as_ref().or(entry.stored.letters.as_ref().map(|l| &l.as_written)).unwrap_or(&entry.name)
        };
        if !found.iter().all(|id| !self.entry(*id).stored.is_entry && file(id).is_some() && own(id) == own(&found[0])) {
            return found;
        }
        let is_any = self.files[f][from].finds_any_file;
        let has_it = |id: &EntryId| file(id).is_some_and(|file| is_any && file.to_uppercase() == name || wanted.letters.iter().any(|l| l.as_written == *file));
        let one: Vec<EntryId> = found.iter().copied().filter(has_it).collect();
        if one.len() == 1 { one } else { found }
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
        let [written, capitals] = self.named(asked, name).map(|found| self.ranked(f, from, asked, name, found));
        match (written.is_empty(), capitals.is_empty()) {
            (true, true) => one(self.by_file(f, from, asked, name)),
            (_, true) => one(&written),
            (true, _) => one(&capitals),
            _ => one(&written).filter(|id| one(&capitals) == Some(*id)),
        }
    }

    /// The program which a CALL finds by a name, for each of its spellings.
    fn find_each(&self, f: usize, from: usize, call: &Call<P>, name: &str) -> Vec<Option<EntryId>> {
        Asked::of(call, name).into_iter().map(|asked| self.find(f, from, asked, name)).collect()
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
        let found: Option<BTreeSet<EntryId>> = call.to.iter().flat_map(|n| self.find_each(f, u, call, n)).collect();
        found.filter(|t| !t.is_empty()).map(|t| t.into_iter().collect())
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
        let [asked] = Asked::of(call, name)[..] else { return None };
        let is_given = self.find(f, u, asked, name).is_some() || self.is_public(asked, name);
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
                "byte-count" | "buffer" => return Some(Does::default()),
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
            let is_out = c.to.is_empty() || c.to.iter().any(|name| Asked::of(c, name).into_iter().any(|asked| !self.is_there(f, u, asked, name)));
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
            let mut seen = HashSet::new();
            for found in call.to.iter().flat_map(|name| self.find_each(f, u, call, name)) {
                match found.filter(|t| seen.insert(*t)) {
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
            let is_reached = |name: &String| calls().any(|c| c.to.contains(name) && Asked::of(c, name).into_iter().any(|asked| self.is_there(f, u, asked, name)));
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
        // The case of a literal is as it is written; a name in an item is told in capitals.
        let written = written_name(text);
        let told = names.iter().filter_map(|name| {
            let name = written.as_ref().filter(|w| w.eq_ignore_ascii_case(name)).unwrap_or(name);
            let key = name.to_uppercase();
            let is_given = Asked::among(false, wanted, &key).into_iter().all(|asked| self.find(f, u, asked, &key).is_some());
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
        let is_given = call.to.iter().any(|name| self.find_each(f, u, call, name).iter().all(Option::is_some));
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
                for next in call.to.iter().flat_map(|n| self.find_each(id.0, id.1, call, n)).flatten() {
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

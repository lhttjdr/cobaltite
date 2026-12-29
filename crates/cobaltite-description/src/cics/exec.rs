//! Executing EXEC CICS, for the interpreter and for compiled programs. There is no CICS: a
//! description of the input has what it gives, and what goes out is told on the output. What
//! commands do is after the API reference of CICS Transaction Server for z/OS. There is one task
//! at a time, so nothing is ever locked by another one.
//!
//! What executes the program implements [`Executes`]: where the options of a command are, and
//! what it has of the run. The commands are provided for each of those, by the traits here, and so
//! is what HANDLE, START and ASSIGN keep. Which program runs, and where control goes, is up to it:
//! LINK, XCTL, RETURN, abends and the labels of HANDLE.

mod channels;
mod bms;
mod commands;
mod control;
mod documents;
pub mod eib;
mod spool;
mod storage;
mod store;
mod tasks;
mod terminal;
mod time;
mod web;

pub use bms::{Chain, Maps, Message, Paged};
pub use channels::{Channels, Container, Containers, Passed};
pub use commands::{by_default, Commands, IGNORED};
pub use documents::Docs;
pub use control::{Control, Exit, Handle, Handles, Handling, Label, Raise, ANY_KEY};
pub use spool::Spools;
pub use storage::Storage;
pub use store::{Store, Stores};
pub use tasks::{Started, Starts, Task, Tasks};
pub use terminal::Terminal;
pub use time::{checked, Times};
pub use web::Webs;

use channels::is_container_name;

use std::collections::HashSet;
use std::io::Write;
use std::ops::Add;

use cobaltite_rules::unspecified::{registry, Decision, Policy};
use cobaltite_runtime::cics::{Command, Parts, Value};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::{Decimal, Kind, Repr};

use crate::executing::Problem;
use crate::{Description, ItemName};

/// What the commands keep of a task.
#[derive(Default)]
pub struct State {
    /// The addresses of that which FREEMAIN gave back.
    pub freed: HashSet<u64>,
    pub stores: store::Stores,
    pub channels: channels::Channels,
    /// What the programs said by HANDLE and the like, by how many programs called them.
    pub handles: Vec<Handles>,
    /// The code of the last abend.
    pub abend: String,
    /// Where HANDLE AID goes to after what was just received.
    pub key: Option<Label>,
    /// The fields of the EIB which are not known.
    pub unknown: Vec<&'static str>,
    pub starts: Starts,
    pub areas: storage::Areas,
    pub spool: spool::Spool,
    pub documents: documents::Documents,
    pub web: web::Web,
    /// The screen of the terminal, as SEND MAP with the macros of the mapset left it.
    pub screen: Option<crate::cics::bms::Screen>,
    /// The logical message of ACCUM which is being built.
    pub message: Option<Message>,
    /// The logical messages of PAGING which SEND PAGE completed, for CSPG: the levels of the
    /// chain, and those queued after them.
    pub paged: Option<Chain>,
}

impl State {
    /// A program which so many programs called came back: what those after it said is over.
    pub fn left(&mut self, depth: usize) {
        self.handles.retain(|h| h.depth <= depth);
    }

    /// The program which HANDLE ABEND PROGRAM named starts, as that which so many programs called, for an abend: the exit of its
    /// level is this program, inactive until it says HANDLE ABEND RESET. "CICS deactivates the exit upon entry to the exit
    /// routine or program", and RESET reactivates it "at the logical level of the issuing program" (SC34-7401-00, p. 372).
    pub fn entered_exit(&mut self, depth: usize, program: String) {
        self.handles.retain(|h| h.depth < depth);
        let now = Handling { exit: Some((Exit::Program(program), false)), ..Handling::default() };
        self.handles.push(Handles { depth, now, pushed: Vec::new() });
    }
}

/// How much a run got of the description of the input.
pub struct Taken {
    /// What came from the terminal.
    pub inputs: usize,
    /// By RETRIEVE.
    pub retrieves: usize,
    /// How often each of the conditions happened.
    pub forced: Vec<usize>,
}

impl Taken {
    pub fn new(description: &Description) -> Taken {
        let forced = vec![0; description.cics.as_ref().map_or(0, |c| c.conditions.len())];
        Taken { inputs: 0, retrieves: 0, forced }
    }

    /// What of `cics` in the description was not needed.
    pub fn unused(&self, description: &Description) -> Vec<String> {
        let Some(cics) = &description.cics else { return Vec::new() };
        let (inputs, retrieves) = (cics.inputs.iter().flatten(), cics.retrieves.iter().flatten().count());
        let mut out: Vec<String> = inputs.skip(self.inputs).map(|i| format!("the input in line {}", i.line)).collect();
        if self.retrieves < retrieves {
            out.push(format!("{} of the {retrieves} entries of cics.retrieve", retrieves - self.retrieves));
        }
        for (c, _) in cics.conditions.iter().zip(&self.forced).filter(|(_, n)| **n == 0) {
            out.push(format!("the condition in line {}", c.line));
        }
        out
    }
}

/// The longest COMMAREA.
pub const LONGEST: i128 = 32763;

/// Why a command did not do what it should.
pub enum Stop {
    Problem(Problem),
    /// A condition, and RESP2.
    Raised(&'static str, i32),
}

impl<T: Into<Problem>> From<T> for Stop {
    fn from(p: T) -> Stop {
        Stop::Problem(p.into())
    }
}

pub type Done<T> = Result<T, Stop>;

pub fn raised<T>(condition: &'static str, resp2: i32) -> Done<T> {
    Err(Stop::Raised(condition, resp2))
}

pub fn wrong<T, E: From<Problem>>(text: impl Into<String>) -> Result<T, E> {
    Err(Problem::Text(text.into()).into())
}

/// What the resolver decides at a point of CICS or DL/I which no manual settles, found while running
/// (docs/unspecified-behaviour.md; the points are in `cics.toml` and `dli.toml` of `crates/cobaltite-rules/unspecified`).
///
/// It decides without the policy of the program, which does not reach the runtime: no point of
/// them has a level which accepts it (no source may be measured for CICS or DL/I, and none has a recorded
/// choice), so every policy refuses them alike, and the text of `refuse` says that none accepts it.
/// `crates/cobaltite-rules/tests/unspecified_cics.rs` keeps it so; a point which gets a choice needs
/// the policy of the program here first.
pub fn decide(code: &str) -> Decision<'static> {
    registry().decide(code, &Policy::default())
}

/// The text of a refusal by [`decide`]: the text the place had, with the code of the point and what
/// was searched.
pub fn unsettled_text(decision: Decision, place: &str) -> String {
    match decision {
        Decision::Refuse(r) => r.with(place),
        Decision::Accept { notice, .. } => unreachable!("{}: the policy of refuse accepts no point", notice.code),
    }
}

/// Refuses at a point which no manual settles, as [`wrong`] refuses: with the text of the place, the
/// code of the point and what was searched.
pub fn unsettled<T, E: From<Problem>>(decision: Decision, place: impl Into<String>) -> Result<T, E> {
    wrong(unsettled_text(decision, &place.into()))
}

pub fn option<'c, P: Parts>(c: &'c Command<P>, name: &str) -> Option<&'c Value<P>> {
    c.options.iter().find(|o| o.0 == name).map(|o| &o.1)
}

pub fn has<P: Parts>(c: &Command<P>, name: &str) -> bool {
    option(c, name).is_some()
}

/// What an item is which a command sets.
pub struct Target<'a> {
    pub name: &'a str,
    pub kind: &'a Kind,
    pub size: usize,
}

/// The parts of the commands of what executes them.
pub type Name<E> = <<E as Executes>::Parts as Parts>::Name;
pub type Area<E> = <<E as Executes>::Parts as Parts>::Area;
pub type Count<E> = <<E as Executes>::Parts as Parts>::Number;
pub type Item<E> = <<E as Executes>::Parts as Parts>::Target;

/// What executes a program with EXEC CICS.
pub trait Executes {
    type Parts: Parts;
    /// Where bytes start in the storage of the run.
    type At: Copy + Ord + Add<usize, Output = Self::At> + From<usize> + Into<usize>;

    // -- what it has to give ---------------------------------------------------

    /// The characters of a name, of `longest` at most.
    fn characters(&self, name: &Name<Self>, longest: usize) -> Result<Vec<u8>, Problem>;
    /// The value of a number.
    fn number(&self, n: &Count<Self>) -> Result<Decimal, Problem>;
    /// Puts a number into the item which a number is, if it is one: LENGTH is set by some commands.
    fn set_count(&mut self, n: &Count<Self>, value: Decimal) -> Result<(), Problem>;
    /// How many bytes an area has.
    fn area_size(&self, a: &Area<Self>) -> Result<usize, Problem>;
    /// Where the first `length` bytes of an area start, and how many bytes there are from there
    /// to the end of its record. The rest of the area may be missing, as for DFHCOMMAREA with the
    /// length EIBCALEN.
    fn area_at(&self, a: &Area<Self>, length: usize) -> Result<(Self::At, usize), Problem>;
    fn target<'t>(&'t self, t: &'t Item<Self>) -> Target<'t>;
    /// Where an item which is set starts, and how many bytes it has.
    fn target_at(&self, t: &Item<Self>) -> Result<(Self::At, usize), Problem>;
    /// Puts a number into an item, as MOVE does.
    fn set_number(&mut self, t: &Item<Self>, value: Decimal) -> Result<(), Problem>;
    fn bytes(&self, at: Self::At, length: usize) -> &[u8];
    fn bytes_mut(&mut self, at: Self::At, length: usize) -> &mut [u8];
    /// Checks the bytes which a command sends from an area: those whose values are not
    /// defined, as the rest of a record after a short READ, are refused.
    fn sent(&self, a: &Area<Self>, at: Self::At, length: usize) -> Result<(), Problem> {
        let _ = (a, at, length);
        Ok(())
    }
    /// The EIB of the task.
    fn eib_bytes(&mut self) -> &mut [u8];
    /// The time, which passes by asking for it.
    fn time(&self) -> Result<Now, Problem>;
    fn description(&self) -> Option<&Description>;
    /// The time passes by so many seconds.
    fn delay(&mut self, seconds: u64);
    /// What the commands keep of the task.
    fn state_mut(&mut self) -> &mut State;
    /// Whether a number is an item, which can be set.
    fn is_item(&self, n: &Count<Self>) -> bool;
    fn state(&self) -> &State;
    fn out(&mut self) -> &mut dyn Write;
    /// The unit of work of SQL ends.
    fn ends_sql_unit(&mut self, rolls_back: bool);
    /// A sync point of DL/I, if the program uses it.
    fn dli_syncs(&mut self, rolls_back: bool) -> Result<(), Problem>;
    /// Whether any of the programs uses a field of the EIB.
    fn is_eib_used(&self, field: &str) -> bool;
    /// Whether the program which executes the command uses a field of the EIB.
    fn program_uses(&self, field: &str) -> bool;
    /// How much the program got of the description of the input, which it has.
    fn taken(&mut self) -> Option<(&Description, &mut Taken)>;
    /// The fields of a map which have something in them, as `NAME = 'A'`. Those
    /// with LOW-VALUES are not sent. FILLER is not a field; the bytes of each field which is read
    /// are checked as `sent` does, and only those.
    fn map_fields(&self, a: &Area<Self>) -> Result<Vec<String>, Problem>;
    /// An item which the description of the input names: where it is, its size and kind.
    fn item_named(&self, name: &ItemName) -> Result<(Self::At, usize, Kind), Problem>;
    /// The link level of the program, from 0 on, if it is in a task.
    fn link_level(&self) -> Option<usize>;
    /// How many programs called the current one, with those whose GLOBAL declaratives it
    /// executes.
    fn depth(&self) -> usize;
    /// Whether the current program is in another one.
    fn is_nested(&self) -> bool;
    /// Of each link level, from the first on: how many programs called the one which it started.
    fn level_depths(&self) -> Vec<usize>;
    /// The name of the program which a link level started with.
    fn program_of(&self, level: usize) -> String;
    /// The name of the program which started a link level by LINK or XCTL.
    fn invoked_by(&self, level: usize) -> String;
    /// The program which is not in another one with this name, as LINK, XCTL and START find
    /// it, and whether it went through the translator of CICS.
    fn program_named(&self, name: &str) -> Option<(usize, bool)>;
    /// The encoding in which the source of the program which executes the command is read (None:
    /// UTF-8), as `cobaltite_ir::Program::source_encoding`: the names which it gives at run time
    /// are the bytes of their characters in it, as those which CALL gives.
    fn source_encoding(&self) -> Option<&str>;
    /// How many seconds the clock went on by DELAY and the like.
    fn delayed(&self) -> u64;
    /// The time, without any time passing by it.
    fn time_now(&self) -> Result<Now, Problem>;
    /// The current channel of the program.
    fn current_channel(&self) -> Option<u64>;
    /// New storage for a copy of a container, with where it is and its address.
    fn copy_storage(&mut self, size: u128) -> Option<(Self::At, u64)>;
    /// Gives back such a copy.
    fn give_back_copy(&mut self, address: u64);
    /// Puts an address into a pointer.
    fn put_pointer(&mut self, t: &Item<Self>, address: u64) -> Result<(), Problem>;
    /// The address which a pointer has.
    fn pointer_in(&self, t: &Item<Self>) -> Result<u64, Problem>;
    /// The address of an area.
    fn address_of(&self, a: &Area<Self>) -> Result<u64, Problem>;
    /// New storage of the task, with where it is and its address. `None` if
    /// it is not known whether there is room for it.
    fn get_storage(&mut self, size: u128) -> Option<(Self::At, u64)>;
    /// Gives back storage of the task, which has to start there. Whether it was.
    fn free_storage(&mut self, address: u64) -> bool;
    /// The address of DFHCOMMAREA, if the program has one which is not empty.
    fn commarea_address(&self) -> Result<Option<u64>, Problem>;
    fn eib_address(&self) -> Result<u64, Problem>;

    // -- the values of options -------------------------------------------------

    fn name_in(&self, c: &Command<Self::Parts>, name: &str) -> Result<Option<String>, Problem> {
        Ok(self.name_with_bytes_in(c, name)?.map(|(text, _)| text))
    }

    /// The name of an option, as [`Executes::name_in`], with its bytes, in ASCII with CHARSET"EBCDIC", without the
    /// spaces after it: those go into the EIB as they are, also those of a character which another code stands for
    /// too (X'8790' and X'81E0' of Shift_JIS), which the characters would not give back.
    fn name_with_bytes_in(&self, c: &Command<Self::Parts>, name: &str) -> Result<Option<(String, Vec<u8>)>, Problem> {
        let Some(Value::Name(operand, longest)) = option(c, name) else { return Ok(None) };
        let mut bytes = self.characters(operand, *longest)?;
        bytes.truncate(*longest);
        // With CHARSET"EBCDIC" the name is EBCDIC, and what it is compared with ASCII.
        let mut bytes = cobaltite_runtime::charset::to_ascii_bytes(&bytes);
        // The characters of the bytes in the encoding of the source, as CALL reads the name of a
        // program: bytes which are no character of it are refused, naming them, as they would name
        // another resource, or none.
        let what = format!("{name} of EXEC CICS {}", c.command.name());
        let text = cobaltite_core::util::decode_strict_with(&bytes, self.source_encoding())
            .map_err(|why| Problem::Text(format!("not supported: {what}: {why}, the encoding in which the source is read")))?;
        while bytes.last().is_some_and(|b| matches!(b, b' ' | 0)) {
            bytes.pop();
        }
        Ok(Some((text.trim_end_matches([' ', '\0']).to_string(), bytes)))
    }

    /// The characters of what the operator typed, an input of `cics.input` in line `line` of the description,
    /// whose bytes are in the encoding in which the source is read (see `Description::with_cics_in`). Bytes which
    /// are no character of it, from `hex`, are refused, naming them.
    fn typed_text(&self, t: &[u8], line: u32) -> Result<String, Problem> {
        cobaltite_core::util::decode_strict_with(t, self.source_encoding()).map_err(|why| {
            Problem::Text(format!("not supported: the input in line {line} of the description of the input for CSPG: {why}, the encoding in which the source is read"))
        })
    }

    /// The bytes of a text which CICS puts into the data of the program, such as the name of a program or of a
    /// transaction: those of its characters in the encoding in which the source is read, as the literals of the
    /// program have them (HRLHLHPDF902 for the name of a program). A character which the encoding has no code for,
    /// or more than one, is refused, naming `what`.
    fn text_in_program(&self, what: &str, text: &str) -> Result<Vec<u8>, Problem> {
        let encoding = self.source_encoding();
        cobaltite_core::util::encode_with(text, encoding).map_err(|ch| {
            let encoding = encoding.unwrap_or("UTF-8");
            Problem::Text(format!("not supported: {what} is {text:?}, with {ch:?}, for which {encoding}, the encoding in which the source is read, has no code, or more than one"))
        })
    }

    fn count(&self, c: &Command<Self::Parts>, name: &str) -> Result<Option<i128>, Problem> {
        match option(c, name) {
            Some(Value::Number(e)) => match self.number(e)?.to_integer() {
                // An item of more than 8 bytes, or of more than 18 digits, can hold more than a doubleword, the largest
                // binary number of a command; as a length it would else be cut or taken as 0.
                Some(n) if i64::try_from(n).is_err() => wrong(format!("{name} is {n}, which does not fit into the 8 bytes of a doubleword, the largest binary number of a command")),
                Some(n) => Ok(Some(n)),
                None => wrong(format!("{name} is not an integer")),
            },
            _ => Ok(None),
        }
    }

    /// How many bytes an area has, if it is there.
    fn area_in(&self, c: &Command<Self::Parts>, name: &str) -> Result<Option<usize>, Problem> {
        match option(c, name) {
            Some(Value::Area(a)) => self.area_size(a).map(Some),
            _ => Ok(None),
        }
    }

    /// The first bytes of an area, which can go on up to the end of its record.
    fn part_of(&self, c: &Command<Self::Parts>, name: &str, length: usize) -> Result<Self::At, Problem> {
        let Some(Value::Area(a)) = option(c, name) else { unreachable!("{name} has to be there") };
        let (at, room) = self.area_at(a, length)?;
        if length > room {
            return wrong(format!("{name} of {} has {length} bytes, but there are only {room} in its record", c.text));
        }
        Ok(at)
    }

    /// The bytes which a command sends from an area, checked first.
    fn sent_bytes(&self, c: &Command<Self::Parts>, name: &str, at: Self::At, length: usize) -> Result<&[u8], Problem> {
        if let Some(Value::Area(a)) = option(c, name) {
            self.sent(a, at, length)?;
        }
        Ok(self.bytes(at, length))
    }

    /// Those of FROM and so on, by LENGTH if that is there. Without it, or if it is
    /// not known how long they can be, `None` is not given but all of the item.
    fn bytes_of(&self, c: &Command<Self::Parts>, name: &str) -> Result<Vec<u8>, Problem> {
        let length = match self.count(c, "LENGTH")?.or(self.count(c, "FLENGTH")?) {
            Some(n) => usize::try_from(n).unwrap_or(0),
            None => self.area_in(c, name)?.unwrap_or(0),
        };
        let at = self.part_of(c, name, length)?;
        Ok(self.sent_bytes(c, name, at, length)?.to_vec())
    }

    /// Puts data into INTO as far as there is room, and its length into LENGTH.
    /// Gives whether it was too long.
    fn puts(&mut self, c: &Command<Self::Parts>, data: &[u8], room: &[&str]) -> Result<bool, Problem> {
        let mut most = None;
        for option in room {
            most = most.or(self.count(c, option)?);
        }
        let most = match most {
            Some(n) => usize::try_from(n).unwrap_or(0),
            None => self.area_in(c, "INTO")?.unwrap_or(0),
        };
        let n = data.len().min(most);
        let at = self.part_of(c, "INTO", n)?;
        self.bytes_mut(at, n).copy_from_slice(&data[..n]);
        for option_name in ["LENGTH", "FLENGTH"] {
            if let Some(Value::Number(e)) = option(c, option_name) {
                self.set_count(e, Decimal::new(data.len() as i128, 0))?;
            }
        }
        Ok(data.len() > most)
    }

    /// Puts a number into an item which CICS takes to be binary.
    fn puts_number(&mut self, c: &Command<Self::Parts>, name: &str, n: i128, size: usize) -> Result<(), Problem> {
        let Some(Value::Target(p)) = option(c, name) else { return Ok(()) };
        let t = self.target(p);
        let is_binary = matches!(t.kind, Kind::Number(n) if n.scale == 0 && !matches!(n.repr, Repr::Zoned(_) | Repr::Packed | Repr::UnsignedPacked | Repr::Decimal));
        if !is_binary || t.size != size {
            return wrong(format!("{name} needs a binary number of {size} bytes, not {}", t.name));
        }
        self.set_number(p, Decimal::new(n, 0))
    }

    /// Puts a text into an item which CICS takes to have this size.
    fn puts_text(&mut self, c: &Command<Self::Parts>, name: &str, text: &[u8], size: usize) -> Result<(), Problem> {
        let Some(Value::Target(p)) = option(c, name) else { return Ok(()) };
        self.puts_text_at(name, p, text, size)
    }

    fn puts_text_at(&mut self, name: &str, p: &Item<Self>, text: &[u8], size: usize) -> Result<(), Problem> {
        let (at, length) = self.target_at(p)?;
        if length < size {
            return wrong(format!("{name} sets {size} characters, but {} has only {length}", self.target(p).name));
        }
        // CICS makes the text in the characters of the program: EBCDIC with CHARSET"EBCDIC".
        let text = cobaltite_runtime::charset::from_ascii_bytes(text);
        if text.len() > size {
            return wrong(format!("not supported: {name} gives {size} bytes, but the text has {} in the encoding in which the source is read", text.len()));
        }
        let target = self.bytes_mut(at, size);
        target.fill(cobaltite_runtime::charset::local(b' '));
        target[..text.len()].copy_from_slice(&text);
        Ok(())
    }

    // -- the EIB ---------------------------------------------------------------

    fn eib_field(&mut self, name: &str) -> &mut [u8] {
        eib::field(self.eib_bytes(), name)
    }

    fn eib_text(&mut self, name: &str, text: &[u8]) -> Result<(), Problem> {
        eib::put_text(self.eib_bytes(), name, text)
    }

    fn eib_number(&mut self, name: &str, n: i128) {
        eib::put_number(self.eib_bytes(), name, n);
    }
}


/// `'A'`, or `X'00'` if it cannot be read.
pub fn quoted(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(t) if !t.chars().any(char::is_control) => format!("'{}'", t.replace('\'', "''")),
        _ => format!("X'{}'", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>()),
    }
}

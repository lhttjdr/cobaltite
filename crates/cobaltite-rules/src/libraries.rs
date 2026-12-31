//! The routines of the run-time libraries of the compilers which Cobaltite does not have
//! (`libraries.tsv`; design/library-routines.md): a CALL of one is told, and ends the run where it is
//! reached. The list is one for `run`, compiled programs, Java, `check`, `lint` and the graph.
//! Those which it has ([`executed`]; design/mf-library-text-logic.md) are told here with their parameters, for all of these.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

const LIST: &str = include_str!("../libraries.tsv");

/// Whose library it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Library {
    MicroFocus,
    GnuCobol,
    Ibm,
    Rm,
    Acu,
}

/// A line of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Routine {
    pub library: Library,
    /// As the book writes it; `X"91"` for one which is called by number.
    pub name: &'static str,
    /// The page which has it, or its chapter.
    pub page: &'static str,
    pub book: &'static str,
    /// The systems for which the page has it, if it limits them.
    pub systems: Option<&'static str>,
}

/// A routine which Cobaltite executes. It is not on the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Executed {
    pub routine: Routine,
    pub does: Does,
    /// The one form of its page: none can be left out.
    pub parameters: &'static [Parameter],
    /// Without RETURNING its status goes to RETURN-CODE (HRCLRHCALL18). The logic routines leave that as it is
    /// (HRCLRHCALL0E).
    pub sets_return_code: bool,
}

/// What it does with the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    Upper,
    Lower,
    And,
    Or,
    Xor,
    Eq,
    Imp,
    Not,
    /// X"F4": eight bytes into the bits of one.
    Pack,
    /// X"F5": the other way.
    Unpack,
    /// The byte-stream files (design/mf-library-byte-streams.md).
    CreateFile,
    OpenFile,
    ReadFile,
    WriteFile,
    CloseFile,
    FlushFile,
    /// Files, folders and names of files (design/mf-library-files.md).
    CheckFile,
    CopyFile,
    DeleteFile,
    RenameFile,
    CreateDir,
    DeleteDir,
    ChangeDir,
    ReadDir,
    CurrentDir,
    SplitName,
    JoinName,
    LocateFile,
    /// Memory (design/mf-library-memory.md).
    AllocMem,
    FreeMem,
}

/// A parameter as its page has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: &'static str,
    pub usage: Usage,
    /// How many bytes of it are used, if it is not the length which tells that.
    pub bytes: Option<u64>,
    /// It is a pointer: with [`Usage::Length`] the address in it, BY VALUE.
    pub is_pointer: bool,
    /// Where the number of the bytes is which are used of it, if an argument has that.
    pub count: Option<Count>,
    pub address: AddressUse,
}

/// Where the number of the bytes of an argument is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    /// The argument which has it, from 0; it can be the one which is counted.
    pub argument: usize,
    /// The place of the number in that argument, from 0.
    pub from: usize,
    /// Its size there; `None`: that item is the number, BY VALUE or of any integer type.
    pub size: Option<usize>,
    pub reach: Reach,
}

/// How far the bytes can go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Not behind the item: more is refused, or the item is the limit.
    Item,
    /// To the end of the storage which the item is in.
    Storage,
}

/// What a routine does with the address of an argument, or with the one in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressUse {
    No,
    /// The address of the argument itself is given out.
    GivenOut,
    /// The argument gets an address.
    Given,
    /// The address in it ends.
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    Read,
    /// What it had counts for what it gets.
    Changed,
    Written,
    /// The number of bytes, or another number, BY VALUE.
    Length,
}

/// How an argument is passed to one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Given {
    pub passed: Passed,
    /// Its bytes, if they are always as many.
    pub size: Option<u64>,
    /// BY VALUE: whether it is an integer of a size which a length can have ([`is_length`]). `None` if not known.
    pub is_length: Option<bool>,
    /// BY VALUE: whether it is a binary integer of 1 or 2 bytes, which the flags of CBL_ALLOC_MEM can be.
    pub is_short: bool,
    /// Whether it is a pointer to data which has as many bytes as an address. `None` if not known.
    pub is_pointer: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passed {
    /// Also BY CONTENT.
    Reference,
    Value,
    Omitted,
}

/// What is wrong with a CALL of one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    TooFew,
    TooMany,
    Omitted,
    Passing,
    Length,
    Size,
    Pointer,
}

const fn of_micro_focus(name: &'static str, page: &'static str) -> Routine {
    Routine { library: Library::MicroFocus, name, page, book: "Enterprise Developer 11.0", systems: None }
}

const fn parameter(name: &'static str, usage: Usage) -> Parameter {
    Parameter { name, usage, bytes: None, is_pointer: false, count: None, address: AddressUse::No }
}

const fn of_bytes(name: &'static str, usage: Usage, bytes: u64) -> Parameter {
    Parameter { bytes: Some(bytes), ..parameter(name, usage) }
}

/// `length`, the argument from 0, tells how many bytes of it are used, also behind the item: "No size checking is done"
/// (BKPPPPLIBRS092).
const fn of_length(name: &'static str, usage: Usage, length: usize) -> Parameter {
    Parameter { count: Some(Count { argument: length, from: 0, size: None, reach: Reach::Storage }), ..parameter(name, usage) }
}

/// The number is the whole item of that argument, and the bytes stay in the item.
const fn of_number(name: &'static str, usage: Usage, argument: usize) -> Parameter {
    Parameter { count: Some(Count { argument, from: 0, size: None, reach: Reach::Item }), ..parameter(name, usage) }
}

/// The number is in these bytes of that argument, and the bytes stay in the item.
const fn counted(name: &'static str, usage: Usage, argument: usize, from: usize, size: usize) -> Parameter {
    Parameter { count: Some(Count { argument, from, size: Some(size), reach: Reach::Item }), ..parameter(name, usage) }
}

const LENGTH: Parameter = parameter("length", Usage::Length);
const OF_TEXT: &[Parameter] = &[of_length("string", Usage::Changed, 1), LENGTH];
const OF_LOGIC: &[Parameter] = &[of_length("source", Usage::Read, 2), of_length("target", Usage::Changed, 2), LENGTH];
const OF_NOT: &[Parameter] = &[of_length("target", Usage::Changed, 1), LENGTH];
const OF_PACK: &[Parameter] = &[of_bytes("byte", Usage::Written, 1), of_bytes("array", Usage::Read, 8)];
const OF_UNPACK: &[Parameter] = &[of_bytes("byte", Usage::Read, 1), of_bytes("array", Usage::Written, 8)];

const fn text(name: &'static str, page: &'static str, does: Does) -> Executed {
    Executed { routine: of_micro_focus(name, page), does, parameters: OF_TEXT, sets_return_code: true }
}

const fn logic(name: &'static str, page: &'static str, does: Does) -> Executed {
    Executed { routine: of_micro_focus(name, page), does, parameters: OF_LOGIC, sets_return_code: false }
}

const HANDLE: Parameter = of_bytes("file-handle", Usage::Read, 4);
const OF_OPEN: &[Parameter] = &[
    parameter("filename", Usage::Read),
    of_bytes("access-mode", Usage::Read, 1),
    of_bytes("deny-mode", Usage::Read, 1),
    of_bytes("device", Usage::Read, 1),
    of_bytes("file-handle", Usage::Written, 4),
];
/// The offset gets the size of the file where flags is 128; the rest of the buffer stays behind the bytes which were read.
const OF_READ: &[Parameter] =
    &[HANDLE, of_bytes("file-offset", Usage::Changed, 8), of_bytes("byte-count", Usage::Read, 4), of_bytes("flags", Usage::Read, 1), counted("buffer", Usage::Written, 2, 0, 4)];
const OF_WRITE: &[Parameter] =
    &[HANDLE, of_bytes("file-offset", Usage::Read, 8), of_bytes("byte-count", Usage::Read, 4), of_bytes("flags", Usage::Read, 1), counted("buffer", Usage::Read, 2, 0, 4)];
const OF_HANDLE: &[Parameter] = &[HANDLE];

const OF_CHECK: &[Parameter] = &[parameter("filename", Usage::Read), of_bytes("file-details", Usage::Written, 16)];
const OF_COPY: &[Parameter] = &[parameter("filename1", Usage::Read), parameter("filename2", Usage::Read)];
const OF_DELETE: &[Parameter] = &[parameter("filename", Usage::Read)];
const OF_RENAME: &[Parameter] = &[parameter("old-filename", Usage::Read), parameter("new-filename", Usage::Read)];
const OF_DIR: &[Parameter] = &[parameter("pathname", Usage::Read)];
const OF_READ_DIR: &[Parameter] = &[counted("path-name", Usage::Written, 1, 0, 1), of_bytes("path-name-length", Usage::Read, 1)];
const OF_CURRENT_DIR: &[Parameter] = &[parameter("flags", Usage::Length), parameter("name-length", Usage::Length), of_number("directory-name", Usage::Written, 1)];
/// The group has 24 bytes; one of 23, as an older example declares it, is asked at the CALL (UCA065).
const SPLIT_JOIN: Parameter = of_bytes("sj-param", Usage::Changed, 23);
const OF_SPLIT: &[Parameter] = &[SPLIT_JOIN, counted("split-buffer", Usage::Changed, 0, 18, 2)];
const OF_JOIN: &[Parameter] = &[
    SPLIT_JOIN,
    counted("join-buffer", Usage::Written, 0, 20, 2),
    counted("path-buffer", Usage::Read, 0, 6, 2),
    counted("basename-buffer", Usage::Read, 0, 10, 2),
    counted("extension-buffer", Usage::Read, 0, 14, 2),
];
const OF_LOCATE: &[Parameter] = &[
    parameter("user-file-spec", Usage::Read),
    of_bytes("user-mode", Usage::Read, 1),
    // Behind its own number, buffer-len.
    Parameter { bytes: Some(3), ..counted("actual-file-spec", Usage::Changed, 2, 0, 2) },
    of_bytes("exist-flag", Usage::Written, 1),
    of_bytes("path-flag", Usage::Changed, 1),
];

const fn file(name: &'static str, page: &'static str, does: Does, parameters: &'static [Parameter]) -> Executed {
    Executed { routine: of_micro_focus(name, page), does, parameters, sets_return_code: true }
}

const OF_ALLOC: &[Parameter] = &[Parameter { is_pointer: true, address: AddressUse::Given, ..parameter("mem-pointer", Usage::Written) }, parameter("mem-size", Usage::Length), parameter("flags", Usage::Length)];
const OF_FREE: &[Parameter] = &[Parameter { is_pointer: true, address: AddressUse::Ended, ..parameter("mem-pointer", Usage::Length) }];

const fn memory(name: &'static str, page: &'static str, does: Does, parameters: &'static [Parameter]) -> Executed {
    Executed { routine: of_micro_focus(name, page), does, parameters, sets_return_code: true }
}

const OF_SQLADR: &[Parameter] = &[Parameter { address: AddressUse::GivenOut, ..of_bytes("BUFFER", Usage::Read, 0) }, parameter("ADDRESS", Usage::Written)];
const OF_SQLNUL: &[Parameter] = &[parameter("VALUE-TYPE", Usage::Read), parameter("TYPE-CODE", Usage::Written), parameter("NULL-STATUS", Usage::Written)];
const OF_SQLPRC: &[Parameter] = &[parameter("LENGTH", Usage::Read), parameter("PRECISION", Usage::Written), parameter("SCALE", Usage::Written)];
const OF_SQLGLM: &[Parameter] = &[of_number("MSG-TEXT", Usage::Written, 1), parameter("MAX-SIZE", Usage::Read), parameter("MSG-LENGTH", Usage::Written)];
const OF_SQLGLS: &[Parameter] = &[of_number("SQLSTM", Usage::Written, 1), parameter("STMLEN", Usage::Changed), parameter("SQLFC", Usage::Written)];
const OF_SQLROWIDGET: &[Parameter] = &[parameter("context", Usage::Read), parameter("ROWID", Usage::Read)];
const OF_MESSAGE: &[Parameter] = &[of_number("message", Usage::Read, 1), LENGTH];
const OF_MESSAGE_Z: &[Parameter] = &[parameter("message", Usage::Read)];

/// The routines which Cobaltite answers and which are no part of the libraries above: SQLLIB of Pro*COBOL (Programmer's Guide 10.2,
/// 11-10, 11-14, 11-15, 8-9, 8-16, 4-27) and those of the unit tests (GUID-4F11D926, GUID-7412461D, GUID-E42A30E9, GUID-655B7E7E).
static ANSWERED: [(&str, &[Parameter]); 11] = [
    ("SQLADR", OF_SQLADR),
    ("SQLNUL", OF_SQLNUL),
    ("SQLPRC", OF_SQLPRC),
    ("SQLPR2", OF_SQLPRC),
    ("SQLGLM", OF_SQLGLM),
    ("SQLGLS", OF_SQLGLS),
    ("SQLROWIDGET", OF_SQLROWIDGET),
    ("MFU_ASSERT_FAIL", OF_MESSAGE),
    ("MFUFMSG", OF_MESSAGE),
    ("MFU_ASSERT_FAIL_Z", OF_MESSAGE_Z),
    ("MFUFMSGZ", OF_MESSAGE_Z),
];

static EXECUTED: [Executed; 30] = [
    text("CBL_TOUPPER", "HRCLRHCALL53", Does::Upper),
    text("CBL_TOLOWER", "HRCLRHCALL52", Does::Lower),
    logic("CBL_AND", "HRCLRHCALL1E", Does::And),
    logic("CBL_OR", "HRCLRHCALL3I", Does::Or),
    logic("CBL_XOR", "HRCLRHCALL5H", Does::Xor),
    logic("CBL_EQ", "HRCLRHCALL1T", Does::Eq),
    logic("CBL_IMP", "HRCLRHCALL2Q", Does::Imp),
    Executed { parameters: OF_NOT, ..logic("CBL_NOT", "HRCLRHCALL3F", Does::Not) },
    Executed { routine: of_micro_focus("X\"F4\"", "HRCLRHCALL74"), does: Does::Pack, parameters: OF_PACK, sets_return_code: true },
    Executed { routine: of_micro_focus("X\"F5\"", "HRCLRHCALL75"), does: Does::Unpack, parameters: OF_UNPACK, sets_return_code: true },
    file("CBL_CREATE_FILE", "HRCLRHCALL1O", Does::CreateFile, OF_OPEN),
    file("CBL_OPEN_FILE", "HRCLRHCALL3G", Does::OpenFile, OF_OPEN),
    file("CBL_READ_FILE", "HRCLRHCALL3K", Does::ReadFile, OF_READ),
    file("CBL_WRITE_FILE", "HRCLRHCALL57", Does::WriteFile, OF_WRITE),
    file("CBL_CLOSE_FILE", "HRCLRHCALL1K", Does::CloseFile, OF_HANDLE),
    file("CBL_FLUSH_FILE", "HRCLRHCALL25", Does::FlushFile, OF_HANDLE),
    file("CBL_CHECK_FILE_EXIST", "HRCLRHCALL1I", Does::CheckFile, OF_CHECK),
    file("CBL_COPY_FILE", "HRCLRHCALL1M", Does::CopyFile, OF_COPY),
    file("CBL_DELETE_FILE", "HRCLRHCALL1S", Does::DeleteFile, OF_DELETE),
    file("CBL_RENAME_FILE", "HRCLRHCALL3R", Does::RenameFile, OF_RENAME),
    file("CBL_CREATE_DIR", "HRCLRHCALL1N", Does::CreateDir, OF_DIR),
    file("CBL_DELETE_DIR", "HRCLRHCALL1R", Does::DeleteDir, OF_DIR),
    file("CBL_CHANGE_DIR", "HRCLRHCALL1H", Does::ChangeDir, OF_DIR),
    Executed {
        routine: Routine { book: "Server Express 4.0 SP2", ..of_micro_focus("CBL_READ_DIR", "fhdire") },
        ..file("CBL_READ_DIR", "fhdire", Does::ReadDir, OF_READ_DIR)
    },
    file("CBL_GET_CURRENT_DIR", "HRCLRHCALL2C", Does::CurrentDir, OF_CURRENT_DIR),
    file("CBL_SPLIT_FILENAME", "HRCLRHCALL4D", Does::SplitName, OF_SPLIT),
    file("CBL_JOIN_FILENAME", "HRCLRHCALL2S", Does::JoinName, OF_JOIN),
    file("CBL_LOCATE_FILE", "HRCLRHCALL2T", Does::LocateFile, OF_LOCATE),
    memory("CBL_ALLOC_MEM", "HRCLRHCALL1B", Does::AllocMem, OF_ALLOC),
    memory("CBL_FREE_MEM", "HRCLRHCALL27", Does::FreeMem, OF_FREE),
];

impl Does {
    /// CBL_TOUPPER and CBL_TOLOWER, which "are not supported when CHARSET"EBCDIC" is in effect" (HRCLRHCALL13).
    pub fn is_text(self) -> bool {
        matches!(self, Does::Upper | Does::Lower)
    }

    /// The routines for files, folders and their names: `cobaltite_runtime::byte_files` executes them, and their status can be one
    /// which is not told.
    pub fn is_file(self) -> bool {
        self.is_byte_stream() || self.is_whole_file()
    }

    /// Whole files, folders and names (HRCLRHCALL0A).
    pub fn is_whole_file(self) -> bool {
        use Does::*;
        matches!(self, CheckFile | CopyFile | DeleteFile | RenameFile | CreateDir | DeleteDir | ChangeDir | ReadDir | CurrentDir | SplitName | JoinName | LocateFile)
    }

    /// The routines for byte-stream files.
    pub fn is_byte_stream(self) -> bool {
        matches!(self, Does::CreateFile | Does::OpenFile | Does::ReadFile | Does::WriteFile | Does::CloseFile | Does::FlushFile)
    }

    /// Memory: `cobaltite_runtime::memory` executes them.
    pub fn is_memory(self) -> bool {
        matches!(self, Does::AllocMem | Does::FreeMem)
    }

    /// The page which has the routine as "not supported when CHARSET"EBCDIC" is in effect".
    pub fn not_with_ebcdic(self) -> Option<&'static str> {
        match self {
            _ if self.is_text() => Some("HRCLRHCALL13"),
            _ if self.is_byte_stream() => Some("HRCLRHCALL04"),
            _ if self.is_whole_file() => Some("HRCLRHCALL0A"),
            _ => None,
        }
    }
}

impl Executed {
    /// What is wrong with a CALL with these arguments, and the text of it, which names the page: found before the run for a
    /// literal, and at the CALL for a name in an item. It is refused, as no page tells what the routine does then.
    pub fn fault(&self, given: &[Given]) -> Option<(Fault, String)> {
        let name = shown(self.routine.name);
        let page = self.routine.page;
        if given.len() != self.parameters.len() {
            let all: Vec<String> = self.parameters.iter().map(|p| if p.usage == Usage::Length { format!("BY VALUE {}", p.name) } else { p.name.to_string() }).collect();
            let fault = if given.len() < self.parameters.len() { Fault::TooFew } else { Fault::TooMany };
            return Some((fault, format!("CALL {name} with {} of the {} parameters of its page: {} ({page})", given.len(), all.len(), all.join(", "))));
        }
        let mut each = self.parameters.iter().zip(given);
        each.find_map(|(p, g)| {
            let what = p.name;
            let is_length = p.usage == Usage::Length;
            Some(match (g.passed, is_length) {
                (Passed::Omitted, _) => (Fault::Omitted, format!("CALL {name} with OMITTED for {what}, which its page does not make optional ({page})")),
                (Passed::Reference, true) => (Fault::Passing, format!("CALL {name} with {what} BY REFERENCE, which its page has BY VALUE ({page})")),
                (Passed::Value, false) => (Fault::Passing, format!("CALL {name} with {what} BY VALUE, which its page has BY REFERENCE ({page})")),
                (Passed::Value | Passed::Reference, _) if p.is_pointer => {
                    // "If pointers are expected by an API, then pointers must be provided" (utsc64 of Server Express 4.0 SP2).
                    let text = format!("CALL {name} with {what} in an item which is no POINTER with as many bytes as an address: its page has a pointer ({page})");
                    return (g.is_pointer == Some(false)).then_some((Fault::Pointer, text));
                }
                // The class library of the vendor passes the flags in one byte (persist.cbl of Personal COBOL 1.1).
                (Passed::Value, true) if self.does == Does::AllocMem && what == "flags" && g.is_short => return None,
                (Passed::Value, true) if g.is_length == Some(false) => {
                    let text = format!("CALL {name} with {what} in an item which is no binary integer of 4 bytes, or of 8 in a program for 64 bits: it is X(4) COMP-5 or X(8) COMP-5 ({page})");
                    (Fault::Length, text)
                }
                (Passed::Reference, false) if p.bytes.zip(g.size).is_some_and(|(needed, size)| size < needed) => (Fault::Size, self.shorter(p)),
                _ => return None,
            })
        })
    }

    /// An argument which has fewer bytes than the routine uses of it.
    pub fn shorter(&self, p: &Parameter) -> String {
        let bytes = p.bytes.unwrap_or_default();
        format!("CALL {} with an item for {} which is shorter than its {bytes} byte{} ({})", shown(self.routine.name), p.name, if bytes == 1 { "" } else { "s" }, self.routine.page)
    }
}

/// The place of the refusal UCA074, with the way out.
pub fn below_level_01(pointer: &str) -> String {
    format!(
        "not supported: CALL \"CBL_ALLOC_MEM\" with {pointer}, which is below level 01: its page has \"Must be level 01\" for mem-pointer and does not tell what \
         happens else (HRCLRHCALL1B); allocate into a pointer at level 01, then SET {pointer} TO it"
    )
}

/// Whether a binary integer of `size` bytes can be a length: X(4) COMP-5, and X(8) COMP-5 "(64-bit native programs only)"
/// (HRCLRHCALL53). COMP, COMP-4 and COMP-X are passed BY VALUE as COMP-5 with the same number (HRLHLHPDF804).
/// `address`: the bytes of an address in the program.
pub fn is_length(size: u64, address: Option<u64>) -> bool {
    size == 4 || size == 8 && address == Some(8)
}

/// The routine of a library which a CALL names, if Cobaltite executes it. The case of the name does not count: ours, as an
/// example of the vendor calls "cbl_thread_prog_lock" (HRCLRHCALL79), against "must be coded in upper case" (HRCLRHCALL18).
pub fn executed(library: Option<Library>, name: &str) -> Option<&'static Executed> {
    let name = name.trim_matches([' ', '\0']);
    EXECUTED.iter().find(|e| Some(e.routine.library) == library && e.routine.name.eq_ignore_ascii_case(name))
}

/// The bytes above 127 which begin a character of two bytes whose second one can be a letter of ASCII, in the encoding of
/// the source: X"83" of Shift_JIS, as "ア" is X"8341". CBL_TOUPPER and CBL_TOLOWER leave both bytes as they are where a level
/// accepts such a letter (UCA042). None where the encoding is UTF-8 or not told: data can have characters of two bytes all the same.
pub fn leads(encoding: Option<&str>) -> Option<Vec<u8>> {
    let encoding = Some(encoding?);
    let is_one = |first: u8, second: u8| cobaltite_core::util::decode_strict_with(&[first, second], encoding).is_ok_and(|t| t.chars().count() == 1);
    let letters = || (b'A'..=b'Z').chain(b'a'..=b'z');
    Some((0x80..=0xFF).filter(|&first| letters().any(|second| is_one(first, second))).collect())
}

/// The parameters of a routine of SQLLIB or of the unit tests. The first are those of a program with Pro*COBOL only.
pub fn answered(name: &str) -> Option<&'static [Parameter]> {
    let name = name.trim_matches([' ', '\0']);
    ANSWERED.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, p)| *p)
}

/// Whether a routine which is answered is one of SQLLIB: the run takes it only in a program with Pro*COBOL, and else as any program.
pub fn is_of_sqllib(name: &str) -> bool {
    answered(name).is_some() && name.trim_start().get(..3).is_some_and(|n| n.eq_ignore_ascii_case("SQL"))
}

/// The parameters of a routine of either list, for a CALL whose name no program or entry point has. `None`: not known, as for a
/// program, which is not the same as a routine that does nothing with an argument.
pub fn parameters(library: Option<Library>, name: &str) -> Option<&'static [Parameter]> {
    executed(library, name).map(|e| e.parameters).or_else(|| answered(name))
}

/// Whether the routine gives out the address of this argument, from 0, as SQLADR does. `None`: not known.
pub fn gives_address(library: Option<Library>, name: &str, argument: usize) -> Option<bool> {
    Some(parameters(library, name)?.get(argument)?.address == AddressUse::GivenOut)
}

/// The number, if the routine uses as many bytes of this argument, from 0, as it tells, also behind the item. `None`: not known.
pub fn reaches_behind(library: Option<Library>, name: &str, argument: usize) -> Option<Option<Count>> {
    Some(parameters(library, name)?.get(argument)?.count.filter(|c| c.reach == Reach::Storage))
}

/// All which Cobaltite executes.
pub fn all_executed() -> &'static [Executed] {
    &EXECUTED
}

/// Who refuses the CALL: each names only what helps there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// `cobaltite run` and compiled programs.
    Run,
    /// The translation to Java, which takes no `[[calls]]`.
    Java,
}

impl Library {
    /// That of a dialect as the grammars name it, `MF:LEVEL-12`.
    pub fn of(syntax: Option<&str>) -> Option<Library> {
        Some(match syntax?.split(':').next()? {
            "MF" => Library::MicroFocus,
            "GC" => Library::GnuCobol,
            "IBM" => Library::Ibm,
            "RM" => Library::Rm,
            "ACU" => Library::Acu,
            _ => return None,
        })
    }

    fn of_list(word: &str) -> Library {
        match word {
            "mf" => Library::MicroFocus,
            "gc" => Library::GnuCobol,
            "ibm" => Library::Ibm,
            "rm" => Library::Rm,
            "acu" => Library::Acu,
            _ => unreachable!("libraries.tsv has the library {word:?}"),
        }
    }

    /// As messages name it.
    pub fn title(self) -> &'static str {
        match self {
            Library::MicroFocus => "the Micro Focus library",
            Library::GnuCobol => "the GnuCOBOL library",
            Library::Ibm => "the libraries of IBM (Language Environment, COBOL)",
            Library::Rm => "the RM/COBOL library",
            Library::Acu => "the ACUCOBOL-GT library",
        }
    }

    /// The `kind` of its routines in the graph.
    pub fn kind(self) -> &'static str {
        match self {
            Library::MicroFocus => "mf-library",
            Library::GnuCobol => "gc-library",
            Library::Ibm => "ibm-library",
            Library::Rm => "rm-library",
            Library::Acu => "acu-library",
        }
    }

    /// Whether the case of the letters counts: `cobc` finds its routines only in capitals (measured,
    /// docs/evidence/README.md). Micro Focus wants capitals ("The name of the routine must be coded in upper case",
    /// chapter prcblr of Server Express 2.0) and does not tell what another case does; IBM makes the names capitals.
    fn has_case(self) -> bool {
        self == Library::GnuCobol
    }

    /// Whether its routines can be called by number.
    pub fn has_numbers(self) -> bool {
        matches!(self, Library::MicroFocus | Library::GnuCobol)
    }
}

/// The whole list.
pub fn routines() -> &'static [Routine] {
    static ALL: OnceLock<Vec<Routine>> = OnceLock::new();
    ALL.get_or_init(|| {
        let lines = LIST.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty());
        lines
            .map(|l| {
                let mut cells = l.split('\t');
                let mut next = || cells.next().unwrap_or_else(|| panic!("libraries.tsv: {l:?} has too few cells"));
                Routine { library: Library::of_list(next()), name: next(), page: next(), book: next(), systems: cells.next().filter(|s| !s.is_empty()) }
            })
            .collect()
    })
}

/// The routine of a library which a CALL names, if Cobaltite does not have it.
pub fn routine(library: Option<Library>, name: &str) -> Option<&'static Routine> {
    let library = library?;
    let name = name.trim_matches([' ', '\0']);
    routines().iter().filter(|r| r.library == library).find(|r| if library.has_case() { r.name == name } else { r.name.eq_ignore_ascii_case(name) })
}

/// The routines of the run-time system which are in no library of a compiler, in capitals: those for unit tests, of DL/I, SQLLIB, OpenTP1 and
/// the MQI. As `services::routines` of cobaltite-description, for those who do not know it: a test there compares both.
pub const RUN_TIME_ROUTINES: [&str; 80] = [
    "AIBTDLI", "CBLDCADM", "CBLDCADT", "CBLDCDAM", "CBLDCDMB", "CBLDCIST", "CBLDCJNL", "CBLDCJUP", "CBLDCLCK", "CBLDCLOG",
    "CBLDCMCF", "CBLDCPRF", "CBLDCRAP", "CBLDCRPC", "CBLDCRSV", "CBLDCRTS", "CBLDCTAM", "CBLDCTRN", "CBLDCUTO", "CBLDCXAT",
    "CBLTDLI", "MFUFMSG", "MFUFMSGZ", "MFUGETF", "MFU_ASSERT_FAIL", "MFU_ASSERT_FAIL_Z", "MFU_GET_FILE", "MQBACK", "MQBEGIN",
    "MQBUFMH", "MQCB", "MQCLOSE", "MQCMIT", "MQCONN", "MQCONNX", "MQCRTMH", "MQCTL", "MQDISC", "MQDLTMH", "MQDLTMP", "MQGET",
    "MQINQ", "MQINQMP", "MQMHBUF", "MQOPEN", "MQPUT", "MQPUT1", "MQSET", "MQSETMP", "MQSTAT", "MQSUB", "MQSUBRQ", "SQLADR",
    "SQLGLM", "SQLGLS", "SQLNUL", "SQLPR2", "SQLPRC", "SQLROWIDGET", "TPACALL", "TPADVERTISE", "TPCALL", "TPCANCEL", "TPCONNECT",
    "TPDISCON", "TPGETRPLY", "TPRECV", "TPRETURN", "TPSEND", "TPSVCSTART", "TPUNADVERTISE", "TXBEGIN", "TXCLOSE", "TXCOMMIT",
    "TXINFORM", "TXOPEN", "TXROLLBACK", "TXSETCOMMITRET", "TXSETTIMEOUT", "TXSETTRANCTL",
];

/// Whether the library has the routine even if a program of the user has its name: `cobc` 3.2 calls its own one
/// (measured, docs/evidence/README.md). For the others the program of the user is called; no page tells which one is.
pub fn is_before_programs(library: Option<Library>, name: &str) -> bool {
    library == Some(Library::GnuCobol) && routine(library, name).is_some()
}

/// The name in these bytes of a CALL, CANCEL or SET ... TO ENTRY, as `decode` reads them in the encoding of the source,
/// but `X"91"` for the number of a routine: one byte from X"80" on which is on the list, whatever character it is
/// (X"A7" is a katakana of Shift_JIS), or which is no character. `X"41"` is the name A.
pub fn called_name<E>(bytes: &[u8], library: Option<Library>, decode: impl FnOnce(&[u8]) -> Result<String, E>) -> Result<String, E> {
    let is_around = |b: &&u8| **b == b' ' || **b == 0;
    let mut inside = bytes.iter().skip_while(is_around);
    let number = match (inside.next(), inside.all(|b| *b == b' ' || *b == 0)) {
        (Some(n), true) if *n >= 0x80 && library.is_some_and(Library::has_numbers) => Some(format!("X\"{n:02X}\"")),
        _ => None,
    };
    match number {
        Some(name) if routine(library, &name).is_some() || executed(library, &name).is_some() => Ok(name),
        Some(name) => Ok(decode(bytes).unwrap_or(name)),
        None => decode(bytes),
    }
}

/// The number of a routine which the EBCDIC bytes of a name in an item can be: one byte from X"80" on, with the spaces
/// and NULs of EBCDIC around it.
fn number_in_ebcdic(bytes: &[u8], library: Option<Library>) -> Option<String> {
    let is_around = |b: &&u8| **b == 0x40 || **b == 0;
    let mut inside = bytes.iter().skip_while(is_around);
    let number = inside.next().filter(|n| **n >= 0x80)?;
    let is_alone = inside.all(|b| *b == 0x40 || *b == 0);
    (is_alone && library.is_some_and(Library::has_numbers)).then(|| format!("X\"{number:02X}\""))
}

/// As [`called_name`], for the name in an item of a program whose data are EBCDIC: `bytes` are those of the item, and
/// `decode` reads them as characters. X"91" is the letter j there, so it is the name j (prnals 8.11 of Server Express
/// 2.0), and only a byte which is no character is the number at once; see [`listed_in_ebcdic`] for the others.
pub fn called_name_in_ebcdic<E>(bytes: &[u8], library: Option<Library>, decode: impl FnOnce() -> Result<String, E>) -> Result<String, E> {
    decode().or_else(|e| number_in_ebcdic(bytes, library).ok_or(e))
}

/// The number on the list which the name in an item of EBCDIC data can be as well as the letter: `X"91"` for the byte of
/// the letter j. It is asked when nothing has the name of the letter.
pub fn listed_in_ebcdic(bytes: &[u8], library: Option<Library>) -> Option<String> {
    number_in_ebcdic(bytes, library).filter(|n| routine(library, n).is_some() || executed(library, n).is_some())
}

/// Why the run ends at a `statement` of the name in an item of EBCDIC data, whose byte is the `number` of a routine and the
/// `letter`, if nothing answers either of them. For CHAIN it is [`chain_refused`] and the sentence of the byte.
pub fn refused_in_ebcdic(library: Option<Library>, number: &str, letter: &str, statement: &str) -> Option<String> {
    if statement == "CHAIN" {
        let text = chain_refused(library, number, false)?;
        return Some(format!("{text} In an item with EBCDIC data the byte is also the letter {letter}."));
    }
    let text = refused(library, number, statement, false, Way::Run)?;
    Some(format!("{text}. In an item with EBCDIC data the byte is also the letter {letter}: a given program of that name takes its place, or [[calls]] with program = '{letter}'"))
}

/// Why the run ends at a CHAIN of this name, which nothing answered: no program, no entry point, no answer of `[[calls]]`.
/// `None` for a missing program. `is_given`: a program of the user has the name, which the text tells only where the library
/// is before it ([`is_before_programs`]). Only a program which is not found is the ON EXCEPTION phrase; a routine of the
/// library is not such a program.
pub fn chain_refused(library: Option<Library>, name: &str, is_given: bool) -> Option<String> {
    let what = what(library, name)?;
    let is_executed = executed(library, name).is_some();
    let mut text = format!(
        "not supported: CHAIN {name:?}, {what}, which Cobaltite {}. ",
        if is_executed { ONLY_CALLED } else { "does not have" }
    );
    if is_given && is_before_programs(library, name) {
        text += "cobc 3.2 takes its own routine, not the given program of that name. ";
    }
    text += match is_executed {
        true => "ON EXCEPTION is not taken. ",
        false => "It is not known whether the system of the program has it, so ON EXCEPTION is not taken. ",
    };
    text += "A given program of that name takes its place.";
    Some(text)
}

/// Whether Cobaltite has some functions of the routine, for a CALL of the literal: X"AF" (HRCLRHCALL6W). The statement
/// itself refuses the others, so that it is no CALL of a routine which is not there.
pub fn has_functions(name: &str) -> bool {
    name == "X\"AF\""
}

/// Whether [`called_name`] made it of a number.
pub fn is_number(name: &str) -> bool {
    name.len() == 5 && name.starts_with("X\"") && name.ends_with('"')
}

/// The name as a CALL has it: `"PC_PRINT_FILE"`, `X"91"`.
pub fn shown(name: &str) -> String {
    if is_number(name) { name.to_string() } else { format!("{name:?}") }
}

/// What it is, for messages: `a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0)`. `None` for
/// a name which can be a program that is missing.
pub fn what(library: Option<Library>, name: &str) -> Option<String> {
    match routine(library, name).or_else(|| executed(library, name).map(|e| &e.routine)) {
        Some(r) => {
            let systems = r.systems.map_or(String::new(), |s| format!(", there for {s} only"));
            Some(format!("a routine of {} ({}, {}{systems})", r.library.title(), r.page, r.book))
        }
        None if library == Some(Library::MicroFocus) && is_number(name) => Some("a routine called by number which no page of Micro Focus lists".into()),
        None => None,
    }
}

/// Why the run ends at a `statement` (`CALL`, `SET ... TO ENTRY`) of this name, which nothing answered: no program, no
/// entry point, no answer of `[[calls]]`. `None` for a missing program. `is_given`: a program of the user has the name,
/// which the text tells only where the library is before it ([`is_before_programs`]); for the others it is one which the
/// statement does not see, as a program in another one. A routine which Cobaltite executes has no address either.
pub fn refused(library: Option<Library>, name: &str, statement: &str, is_given: bool, way: Way) -> Option<String> {
    let what = what(library, name)?;
    // SET ... TO ENTRY has no ON EXCEPTION.
    let is_call = statement == "CALL";
    let is_executed = executed(library, name).is_some();
    if is_executed && is_call {
        return None;
    }
    let mut text = format!("not supported: {statement} {}, {what}, which Cobaltite {}. ", shown(name), if is_executed { ONLY_CALLED } else { "does not have" });
    if is_given && is_before_programs(library, name) {
        text += "cobc 3.2 takes its own routine, not the given program of that name. ";
    }
    text += match (is_executed, is_call) {
        (true, _) => "So there is no address to give. ",
        (_, true) => "It is not known whether the system of the program has it, so ON EXCEPTION is not taken. ",
        (_, false) => "It is not known whether the system of the program has it, so there is no address to give. ",
    };
    let takes_program = !is_number(name) && library != Some(Library::GnuCobol);
    let answer = format!("[[calls]] with program = '{name}' in the description of the input (--input) answers it");
    let answer = if is_call { answer + ", with missing = true so that ON EXCEPTION is taken" } else { answer };
    text += &match (way, takes_program) {
        (Way::Run, true) => format!("A given program of that name takes its place, or {answer}"),
        (Way::Run, false) => answer,
        (Way::Java, true) => "A given program of that name takes its place; the answers of [[calls]] are not for Java".into(),
        (Way::Java, false) => "Nothing takes its place in Java; cobaltite run and compiled programs take an answer of [[calls]]".into(),
    };
    Some(text)
}

/// What Cobaltite does with a routine of [`executed`], for SET ... TO ENTRY.
const ONLY_CALLED: &str = "executes only for a CALL of its name";

/// The warning before the first statement for each such CALL. `None` for a missing program.
pub fn warned(library: Option<Library>, name: &str, statement: &str, is_given: bool) -> Option<String> {
    let what = what(library, name)?;
    let is_executed = executed(library, name).is_some();
    if is_executed && statement == "CALL" {
        return None;
    }
    let lacks = if is_executed { ONLY_CALLED } else { "does not have" };
    let own = if is_given && is_before_programs(library, name) { "; cobc 3.2 takes it and not the given program of that name" } else { "" };
    let also = if statement == "CALL" { ", also with ON EXCEPTION" } else { "" };
    Some(format!("{statement} {}: {what}, which Cobaltite {lacks}{own}. The run ends there if it is reached{also}", shown(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MF: Option<Library> = Some(Library::MicroFocus);
    const GC: Option<Library> = Some(Library::GnuCobol);

    #[test]
    fn list_is_well_formed() {
        let mut seen = std::collections::HashSet::new();
        for r in routines() {
            assert!(seen.insert((r.library.kind(), r.name.to_uppercase())), "{} is there twice", r.name);
            assert!(!r.name.is_empty() && !r.page.is_empty() && !r.book.is_empty(), "{r:?}");
            assert!(r.name.starts_with("X\"") == is_number(r.name), "{r:?}");
        }
        assert!([MF, GC, Some(Library::Ibm), Some(Library::Rm), Some(Library::Acu)].iter().all(|l| routines().iter().any(|r| Some(r.library) == *l)));
    }

    /// The routines which Cobaltite executes, or answers itself, are missing on the list: a CALL of one is not told.
    #[test]
    fn what_is_executed_is_not_on_the_list() {
        for name in ["MFU_ASSERT_FAIL", "MFU_ASSERT_FAIL_Z", "SQLADR", "SQLROWIDGET", "CBLTDLI", "MQCONN", "CBLDCMCF"] {
            for library in [MF, GC, Some(Library::Ibm)] {
                assert!(routine(library, name).is_none(), "{name}");
            }
        }
        for e in &EXECUTED {
            let name = e.routine.name;
            assert!(routine(MF, name).is_none(), "{name}");
            assert_eq!(executed(MF, &format!("{} ", name.to_lowercase())), Some(e));
            // Only for Micro Focus: GnuCOBOL has most of them too, and Cobaltite not its.
            let is_of_both = !matches!(name, "CBL_READ_DIR" | "CBL_SPLIT_FILENAME" | "CBL_JOIN_FILENAME" | "CBL_LOCATE_FILE" | "CBL_ALLOC_MEM" | "CBL_FREE_MEM");
            assert!(executed(GC, name).is_none() && routine(GC, name).is_some() == is_of_both, "{name}");
            assert!(refused(MF, name, "CALL", false, Way::Run).is_none() && warned(MF, name, "CALL", false).is_none(), "{name}");
            let set = refused(MF, name, "SET ... TO ENTRY", false, Way::Run).unwrap();
            assert!(set.contains("executes only for a CALL of its name. So there is no address to give"), "{set}");
        }
        // On no list of Micro Focus (HRCLRHCALL0E).
        for name in ["CBL_NOR", "CBL_NIMP"] {
            assert!(executed(MF, name).is_none() && routine(MF, name).is_none(), "{name}");
        }
    }

    /// What is known of an argument without a run (design/mf-library-memory.md): HRCLRHCALL53, HRCLRHCALL57, HRCLRHCALL4D,
    /// HRCLRHCALL1B, HRCLRHCALL27; Pro*COBOL Programmer's Guide 10.2, 11-10, 8-9. A routine of neither list is not known.
    #[test]
    fn numbers_and_addresses_of_arguments() {
        let behind = |name, argument| reaches_behind(MF, name, argument).map(|c| c.map(|c| (c.argument, c.size)));
        for (name, number) in [("CBL_TOUPPER", 1), ("CBL_TOLOWER", 1), ("CBL_NOT", 1), ("CBL_AND", 2), ("CBL_OR", 2), ("CBL_XOR", 2), ("CBL_EQ", 2), ("CBL_IMP", 2)] {
            for argument in 0..number {
                assert_eq!(behind(name, argument), Some(Some((number, None))), "{name}");
            }
            assert_eq!(behind(name, number), Some(None), "{name}");
        }
        assert_eq!((behind("CBL_WRITE_FILE", 4), behind("X\"F4\"", 1), behind("MFUFMSG", 0), behind("sqlglm ", 0)), (Some(None), Some(None), Some(None), Some(None)));
        assert_eq!((behind("MYPROG", 0), behind("CBL_AND", 3), behind("MQPUT", 5), reaches_behind(GC, "CBL_AND", 0)), (None, None, None, None));
        let gives = |name, argument| gives_address(MF, name, argument);
        assert_eq!((gives("SQLADR", 0), gives("SQLADR", 1), gives("CBL_ALLOC_MEM", 0), gives("CBL_FREE_MEM", 0)), (Some(true), Some(false), Some(false), Some(false)));
        assert_eq!((gives("MYPROG", 0), gives("CBLTDLI", 1)), (None, None));
        let address = |name: &str| parameters(MF, name).unwrap()[0].address;
        assert_eq!((address("SQLADR"), address("CBL_ALLOC_MEM"), address("CBL_FREE_MEM"), address("CBL_NOT")), (AddressUse::GivenOut, AddressUse::Given, AddressUse::Ended, AddressUse::No));
        // The number of each is in an argument which is there, and one BY VALUE is a whole item.
        for (name, all) in EXECUTED.iter().map(|e| (e.routine.name, e.parameters)).chain(ANSWERED) {
            for c in all.iter().filter_map(|p| p.count) {
                let of = &all[c.argument];
                assert!(of.usage != Usage::Written && (of.usage != Usage::Length || c.size.is_none()), "{name}");
                assert!(of.bytes.zip(c.size).is_none_or(|(bytes, size)| c.from + size <= bytes as usize), "{name}");
            }
        }
    }

    /// "ア" X"8341" and "表" X"955C" of Shift_JIS; in UTF-8 and Latin-1 no letter of ASCII is part of another character.
    #[test]
    fn first_bytes_of_characters_of_two() {
        let sjis = leads(Some("Shift_JIS")).unwrap();
        assert!(sjis.contains(&0x83) && sjis.contains(&0x95) && !sjis.contains(&0xB1), "{sjis:02X?}");
        assert!(leads(Some("GBK")).unwrap().contains(&0x81) && leads(None).is_none() && leads(Some("ISO-8859-1")) == Some(Vec::new()));
    }

    /// HRCLRHCALL1E, HRCLRHCALL53 and HRCLRHCALL74: number, passing and length of the parameters.
    #[test]
    fn faults_of_a_call() {
        let by = |passed, size, is_length| Given { passed, size, is_length, is_short: false, is_pointer: None };
        let (item, length) = (by(Passed::Reference, Some(3), None), by(Passed::Value, Some(4), Some(true)));
        let fault = |name: &str, given: &[Given]| executed(MF, name).unwrap().fault(given).map(|(f, _)| f);
        assert_eq!(fault("CBL_AND", &[item, item, length]), None);
        assert_eq!(fault("CBL_TOUPPER", &[item]), Some(Fault::TooFew));
        assert_eq!(fault("CBL_AND", &[item, item, length, item]), Some(Fault::TooMany));
        assert_eq!(fault("CBL_AND", &[item, by(Passed::Omitted, None, None), length]), Some(Fault::Omitted));
        assert_eq!(fault("CBL_NOT", &[item, item]), Some(Fault::Passing));
        assert_eq!(fault("CBL_NOT", &[length, length]), Some(Fault::Passing));
        assert_eq!(fault("CBL_NOT", &[item, by(Passed::Value, Some(2), Some(false))]), Some(Fault::Length));
        assert_eq!(fault("X\"F4\"", &[item, item]), Some(Fault::Size));
        assert_eq!(fault("X\"F4\"", &[item, by(Passed::Reference, None, None)]), None);
        // HRCLRHCALL3G, HRCLRHCALL3K and HRCLRHCALL1K: the name and the buffer have any size, the numbers have theirs.
        let of = |size| by(Passed::Reference, Some(size), None);
        assert_eq!(fault("CBL_OPEN_FILE", &[of(1), of(1), of(1), of(1), of(4)]), None);
        assert_eq!(fault("CBL_CREATE_FILE", &[of(1), of(1), of(1), of(1), of(2)]), Some(Fault::Size));
        assert_eq!(fault("CBL_READ_FILE", &[of(4), of(4), of(4), of(1), of(9)]), Some(Fault::Size));
        assert_eq!(fault("CBL_WRITE_FILE", &[of(4), of(8), of(2), of(1), of(9)]), Some(Fault::Size));
        assert_eq!(fault("CBL_CLOSE_FILE", &[length]), Some(Fault::Passing));
        assert_eq!(fault("CBL_FLUSH_FILE", &[]), Some(Fault::TooFew));
        assert!(is_length(4, None) && is_length(8, Some(8)) && !is_length(8, Some(4)) && !is_length(2, Some(8)));
    }

    /// HRCLRHCALL5R (PC_PRINT_FILE); prcblr of Server Express 2.0 on capitals; cobc finds only capitals (measured).
    #[test]
    fn case_of_the_name() {
        assert_eq!(routine(MF, "pc_print_file").map(|r| r.page), Some("HRCLRHCALL5R"));
        assert!(routine(GC, "CBL_GC_FORK").is_some() && routine(GC, "cbl_gc_fork").is_none());
        assert!(routine(Some(Library::Ibm), "ceedays").is_some());
        assert!(routine(None, "PC_PRINT_FILE").is_none() && routine(GC, "PC_PRINT_FILE").is_none());
    }

    /// X"91": prcblr of Object COBOL 4.1. X"A7" (HRCLRHCALL6Q) is a character of Shift_JIS, and still the number.
    #[test]
    fn numbers() {
        let sjis = |b: &[u8]| cobaltite_core::util::decode_strict_with(b, Some("Shift_JIS"));
        let utf8 = |b: &[u8]| cobaltite_core::util::decode_strict_with(b, None);
        for n in [0x91, 0xA7, 0xE5] {
            let name = format!("X\"{n:02X}\"");
            assert_eq!(called_name(&[n], MF, sjis), Ok(name.clone()));
            assert_eq!(called_name(&[n, b' '], MF, utf8), Ok(name));
        }
        assert_eq!(called_name(b"A", MF, utf8), Ok("A".to_string()));
        // X"F4" (HRCLRHCALL74), which is executed, is a character of Latin-1.
        assert_eq!(called_name(&[0xF4], MF, |b| cobaltite_core::util::decode_strict_with(b, Some("ISO-8859-1"))), Ok("X\"F4\"".to_string()));
        // On no list: a character is a name, and no character is a number.
        assert_eq!(called_name(&[0xB1], MF, sjis), Ok("\u{FF71}".to_string()));
        assert_eq!(called_name(&[0x99], MF, utf8), Ok("X\"99\"".to_string()));
        assert!(called_name(&[0x99, 0x41], MF, utf8).is_err());
        assert!(called_name(&[0x91], Some(Library::Ibm), utf8).is_err());
    }

    /// CHARSET"EBCDIC": the letters j, x and V are X"91", X"A7" and X"E5" (prnals 8.11 of Server Express 2.0), numbers of
    /// prcblr of Object COBOL 4.1, HRCLRHCALL6Q and HRCLRHCALL73.
    #[test]
    fn numbers_in_ebcdic() {
        let read = |text: &str| -> Result<String, ()> { Ok(text.to_string()) };
        assert_eq!(called_name_in_ebcdic(&[0x91], MF, || read("j")), Ok("j".to_string()));
        assert_eq!(called_name_in_ebcdic(&[0xAF, 0x40], MF, || Err(())), Ok("X\"AF\"".to_string()));
        assert_eq!(called_name_in_ebcdic(&[0xAF, 0xAF], MF, || Err(())), Err(()));
        assert_eq!(called_name_in_ebcdic(&[0xAF], Some(Library::Ibm), || Err(())), Err(()));
        for (bytes, number) in [(&[0x91][..], Some("X\"91\"")), (&[0xE5, 0x40, 0x40], Some("X\"E5\"")), (&[0, 0xA7], Some("X\"A7\"")), (&[0x91, 0x91], None), (&[0x99], None), (&[0x31], None), (&[0x40], None)] {
            assert_eq!(listed_in_ebcdic(bytes, MF).as_deref(), number, "{bytes:?}");
        }
        assert_eq!(listed_in_ebcdic(&[0x91], Some(Library::Ibm)), None);
        let text = refused_in_ebcdic(MF, "X\"91\"", "j", "CALL").unwrap();
        assert!(text.starts_with("not supported: CALL X\"91\", a routine of the Micro Focus library (prcblr, Object COBOL 4.1)") && text.ends_with("[[calls]] with program = 'j'"), "{text}");
        let chain = refused_in_ebcdic(MF, "X\"91\"", "j", "CHAIN").unwrap();
        assert_eq!(
            chain,
            "not supported: CHAIN \"X\\\"91\\\"\", a routine of the Micro Focus library (prcblr, Object COBOL 4.1), which Cobaltite does not have. It is not known whether the system of the program has it, so ON EXCEPTION is not taken. A given program of that name takes its place. In an item with EBCDIC data the byte is also the letter j."
        );
    }

    /// PC_FIND_DRIVES: "only available in the DOS, Windows and OS/2 environments", fhdire of Object COBOL 4.1.20.
    #[test]
    fn texts_name_what_helps_there() {
        let run = refused(MF, "PC_PRINT_FILE", "CALL", false, Way::Run).unwrap();
        assert!(run.contains("(HRCLRHCALL5R, Enterprise Developer 11.0)") && run.contains("given program of that name") && run.contains("missing = true"), "{run}");
        let number = refused(MF, "X\"91\"", "CALL", false, Way::Run).unwrap();
        assert!(number.contains("CALL X\"91\",") && number.contains("program = 'X\"91\"'") && !number.contains("given program"), "{number}");
        let java = refused(MF, "X\"91\"", "CALL", false, Way::Java).unwrap();
        assert!(java.contains("Nothing takes its place in Java"), "{java}");
        let drives = refused(MF, "PC_FIND_DRIVES", "CALL", false, Way::Run).unwrap();
        assert!(drives.contains("there for DOS, Windows and OS/2 only") && drives.contains("not known whether the system"), "{drives}");
        let own = refused(GC, "CBL_GC_FORK", "CALL", true, Way::Run).unwrap();
        assert!(own.contains("its own routine, not the given program"), "{own}");
        // A given program of the name which the CALL does not see (HRLHLHPDF804): cobc is not named to others.
        for (library, name) in [(MF, "PC_PRINT_FILE"), (Some(Library::Ibm), "CEEDAYS")] {
            for way in [Way::Run, Way::Java] {
                assert_eq!(refused(library, name, "CALL", true, way), refused(library, name, "CALL", false, way));
            }
            assert_eq!(warned(library, name, "CALL", true), warned(library, name, "CALL", false));
        }
        assert!(warned(GC, "CBL_GC_FORK", "CALL", true).unwrap().contains("takes it and not the given program"));
        // SET ... TO ENTRY has no ON EXCEPTION (HRLHLHPDF902).
        for way in [Way::Run, Way::Java] {
            let set = refused(MF, "PC_PRINT_FILE", "SET ... TO ENTRY", false, way).unwrap();
            assert!(!set.contains("EXCEPTION") && set.contains("so there is no address to give"), "{set}");
        }
        assert!(!warned(MF, "PC_PRINT_FILE", "SET ... TO ENTRY", false).unwrap().contains("EXCEPTION"));
        assert_eq!(refused(MF, "X\"99\"", "CALL", false, Way::Run).map(|t| t.contains("no page of Micro Focus lists")), Some(true));
        assert_eq!(refused(GC, "X\"99\"", "CALL", false, Way::Run), None);
        assert_eq!(refused(MF, "MYPROG", "CALL", false, Way::Run), None);
    }
    #[test]
    fn chain_refused_tells_the_routine_and_the_phrase() {
        let text = chain_refused(MF, "PC_PRINT_FILE", false).unwrap();
        assert_eq!(text, "not supported: CHAIN \"PC_PRINT_FILE\", a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. It is not known whether the system of the program has it, so ON EXCEPTION is not taken. A given program of that name takes its place.");
        assert!(chain_refused(MF, "NO SUCH PROGRAM", false).is_none());
    }

}

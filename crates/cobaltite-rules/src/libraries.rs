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
}

/// A parameter as its page has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: &'static str,
    pub usage: Usage,
    /// How many bytes of it are used, if it is not the length which tells that.
    pub bytes: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    Read,
    /// What it had counts for what it gets.
    Changed,
    Written,
    /// The number of bytes, BY VALUE.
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
}

const fn of_micro_focus(name: &'static str, page: &'static str) -> Routine {
    Routine { library: Library::MicroFocus, name, page, book: "Enterprise Developer 11.0", systems: None }
}

const fn parameter(name: &'static str, usage: Usage) -> Parameter {
    Parameter { name, usage, bytes: None }
}

const fn of_bytes(name: &'static str, usage: Usage, bytes: u64) -> Parameter {
    Parameter { name, usage, bytes: Some(bytes) }
}

const LENGTH: Parameter = parameter("length", Usage::Length);
const OF_TEXT: &[Parameter] = &[parameter("string", Usage::Changed), LENGTH];
const OF_LOGIC: &[Parameter] = &[parameter("source", Usage::Read), parameter("target", Usage::Changed), LENGTH];
const OF_NOT: &[Parameter] = &[parameter("target", Usage::Changed), LENGTH];
const OF_PACK: &[Parameter] = &[of_bytes("byte", Usage::Written, 1), of_bytes("array", Usage::Read, 8)];
const OF_UNPACK: &[Parameter] = &[of_bytes("byte", Usage::Read, 1), of_bytes("array", Usage::Written, 8)];

const fn text(name: &'static str, page: &'static str, does: Does) -> Executed {
    Executed { routine: of_micro_focus(name, page), does, parameters: OF_TEXT, sets_return_code: true }
}

const fn logic(name: &'static str, page: &'static str, does: Does) -> Executed {
    Executed { routine: of_micro_focus(name, page), does, parameters: OF_LOGIC, sets_return_code: false }
}

static EXECUTED: [Executed; 10] = [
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
];

impl Does {
    /// CBL_TOUPPER and CBL_TOLOWER, which "are not supported when CHARSET"EBCDIC" is in effect" (HRCLRHCALL13).
    pub fn is_text(self) -> bool {
        matches!(self, Does::Upper | Does::Lower)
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
            // Only for Micro Focus: GnuCOBOL has them too, and Cobaltite not its.
            assert!(executed(GC, name).is_none() && routine(GC, name).is_some(), "{name}");
            assert!(refused(MF, name, "CALL", false, Way::Run).is_none() && warned(MF, name, "CALL", false).is_none(), "{name}");
            let set = refused(MF, name, "SET ... TO ENTRY", false, Way::Run).unwrap();
            assert!(set.contains("executes only for a CALL of its name. So there is no address to give"), "{set}");
        }
        // On no list of Micro Focus (HRCLRHCALL0E).
        for name in ["CBL_NOR", "CBL_NIMP"] {
            assert!(executed(MF, name).is_none() && routine(MF, name).is_none(), "{name}");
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
        let by = |passed, size, is_length| Given { passed, size, is_length };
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
}

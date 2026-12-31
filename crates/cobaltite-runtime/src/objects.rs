//! [MF] The class library of native OO COBOL of Micro Focus: its classes which are not written in
//! COBOL, and what their methods do with their data, for the interpreter and compiled code alike.

use std::ops::Range;

mod asking;
mod deep;
mod hashing;
mod iterating;
mod sorter;
pub use asking::{Ask, Takes, ASKING};
pub use deep::{whole, with_all, WHOLES};
pub use hashing::Table;
pub use sorter::{characters_come_first, value_comes_first, Sorter, Step as SortStep};
pub use iterating::{iteration, quit_elsewhere_refused, quits_iteration, Answer, Answered, Call as IteratorCall, How, Iteration, Passed, ITERATORS};

use cobaltite_rules::unspecified::{registry, Decision, Policy};

use crate::{is_little, Kind, Repr};

/// [MF] The file of CharacterArray in the class library: "CharacterArray is class "chararry""
/// (clchar00 of the class library reference of Server Express 2.0).
pub const CHARACTER_ARRAY: &str = "chararry";
/// [MF] The file of ByteArray: "ByteArray is class "bytearry"" (clbyar00).
pub const BYTE_ARRAY: &str = "bytearry";

/// The method which the class initialization code of a class is, its PROCEDURE DIVISION, which no message starts: no
/// METHOD-ID can give it this name.
pub const CLASS_INITIALIZATION: &str = "\0class initialization";

/// [MF] Which of the two classes of strings of the class library an object is: CharacterArray,
/// or ByteArray, which "stores strings as objects" (clbyar00). Both are subclasses of Array and
/// have pages which say the same of most methods; where they do not, see the method.
#[derive(Clone, Copy, PartialEq)]
pub enum Text {
    CharacterArray,
    ByteArray,
}

impl Text {
    pub fn name(self) -> &'static str {
        match self {
            Text::CharacterArray => "CharacterArray",
            Text::ByteArray => "ByteArray",
        }
    }

    pub fn file(self) -> &'static str {
        match self {
            Text::CharacterArray => CHARACTER_ARRAY,
            Text::ByteArray => BYTE_ARRAY,
        }
    }

    /// The name with "a": "a CharacterArray", "a ByteArray".
    pub fn a(self) -> String {
        format!("a {}", self.name())
    }
}

/// [MF] Characters folded to lower or upper case (clchar06, clchar0a, clbyar06, clbyar0a):
/// those of ASCII; what folding does to others, the pages do not tell.
pub fn folded(policy: &Policy, text: &[u8], upper: bool, method: &str, which: &str) -> Result<Vec<u8>, String> {
    if let Some(b) = text.iter().find(|b| !b.is_ascii()) {
        return Err(decide("UOO037", policy, format!("not supported: {method:?} of {which} with the byte x\"{b:02X}\", which is not of ASCII, as the class library reference does not tell how it is folded")));
    }
    Ok(if upper { text.to_ascii_uppercase() } else { text.to_ascii_lowercase() })
}

/// [MF] "converting this instance from an external filename to an internal one. This means
/// stripping any enclosing quotes from the value" (clchar05, clbyar05): a quote or an apostrophe
/// at both ends. One at a single end, the page does not tell what becomes of.
pub fn internal_filename(policy: &Policy, text: &[u8], which: &str) -> Result<Vec<u8>, String> {
    let is_quote = |b: Option<&u8>| matches!(b, Some(b'"' | b'\''));
    match (text.first(), text.last()) {
        (Some(f), Some(l)) if text.len() >= 2 && is_quote(Some(f)) && f == l => Ok(text[1..text.len() - 1].to_vec()),
        (f, l) if is_quote(f) || is_quote(l) => Err(decide("UOO038", policy, format!(
            "not supported: \"asInternalFilename\" of {which} which has a quote at one end only, or different ones at its ends, as the class library reference does not tell what it does then"
        ))),
        _ => Ok(text.to_vec()),
    }
}

/// [MF] "this instance divided into substrings by white space", which is "any character with
/// ASCII value <= 32" (clchar1b, clbyar1a).
pub fn sub_strings(text: &[u8]) -> Vec<Vec<u8>> {
    text.split(|&b| b <= b' ').filter(|s| !s.is_empty()).map(<[u8]>::to_vec).collect()
}

/// [MF] "Each new instance represents a separate line of this instance. Lines are assumed to be
/// delimeted by the linefeed character" (clchar09, clbyar09). Whether there is a line after a
/// linefeed at the end, or one in an empty string, the pages do not tell: chararry.cbl of Personal
/// COBOL for Windows 1.1 (1996) makes none of no length, and picx.cbl does the same.
pub fn lines(text: &[u8]) -> Vec<Vec<u8>> {
    text.split(|&b| b == b'\n').filter(|l| !l.is_empty()).map(<[u8]>::to_vec).collect()
}

/// [MF] "Assumes contents of this instance are numbers and returns as a PIC S9(9) COMP-5"
/// (clchar02, clbyar02): of digits only, as what it does with others, the pages do not tell.
pub fn digits_value(policy: &Policy, text: &[u8], which: &str) -> Result<i32, String> {
    let refused = || decide("UOO039", policy, format!("not supported: \"asCOMP5\" of {which} which is not only digits of a number up to 999999999, as the class library reference does not tell what it does then"));
    if text.is_empty() || text.len() > 9 || !text.iter().all(u8::is_ascii_digit) {
        return Err(refused());
    }
    std::str::from_utf8(text).ok().and_then(|s| s.parse().ok()).ok_or_else(refused)
}

/// [MF] Where "the first occurrence of the contents of lnkSearch..." is, from a position on, as
/// an index from 1, or 0 (clchar13, clbyar12).
pub fn index_of(text: &[u8], search: &[u8], start: usize) -> usize {
    text[start - 1..].windows(search.len()).position(|w| w == search).map_or(0, |i| i + start)
}

/// [MF] The file of Dictionary: "dictionary is class "dictinry"" (cldict00).
pub const DICTIONARY: &str = "dictinry";
/// [MF] The file of Association: "Association is class "associtn"" (classn00).
pub const ASSOCIATION: &str = "associtn";
/// [MF] The file of Bag: "Bag is class "bag"" (clbagg00).
pub const BAG: &str = "bag";
/// [MF] The file of IdentityDictionary: "identitydictionary is class "idictnry"" (clidic00).
pub const IDENTITY_DICTIONARY: &str = "idictnry";
/// [MF] The file of SystemDictionary: "systemDictionary is class "systemd"" (clsyst00).
pub const SYSTEM_DICTIONARY: &str = "systemd";
/// [MF] The file of SymbolTable: "SymbolTable is class "symbtab"" (clsymb00).
pub const SYMBOL_TABLE: &str = "symbtab";
/// [MF] The file of CobolComp5Association, "a specialization of the association class which maps
/// pic x(4) comp-5 items to object references": "CobolComp5Association is class "compasoc""
/// (clcmpa00).
pub const COMP5_ASSOCIATION: &str = "compasoc";
/// [MF] The file of ValueSet: "ValueSet is class "valueset"" (clvalu00).
pub const VALUE_SET: &str = "valueset";
/// [MF] The file of IdentitySet: "IdentitySet is class "iset"" (cliset00).
pub const IDENTITY_SET: &str = "iset";

/// [MF] The file of COBOLComp5: "COBOLComp5 is class "comp5"" (clcmp500).
pub const COMP5: &str = "comp5";
/// [MF] The file of cobolcompx: "cobolcompx is class "compx"" (clcmpx00).
pub const COMPX: &str = "compx";
/// [MF] The file of SignedCobolComp5, which "stores a signed COBOL pic x(n) comp-5", a subclass
/// of COBOLComp5: "SignedCobolComp5 is class "scomp5"" (clscm500).
pub const SCOMP5: &str = "scomp5";
/// [MF] The file of dbcspicx: "dbcspicx is class "dbcspicx"" (cldbpi00).
pub const DBCS_PICX: &str = "dbcspicx";
/// [MF] The file of cobolpicx: "cobolpicx is class "picx"" (clpicx00).
pub const PICX: &str = "picx";
/// [MF] The file of CobolPicX32, "the CobolPicX class initialized for storage of 32 character
/// strings": "CobolPicX32 is class "picx32"" (clpi3200).
pub const PICX32: &str = "picx32";
/// [MF] The file of PicXToObject, "the Association class initialized as a template for storing 32
/// character strings as keys, and object references as data": "PicXToObject is class "picxtoob""
/// (clpixt00).
pub const PICX_TO_OBJECT: &str = "picxtoob";
/// [MF] The file of Callback: "Callback is class "callback"" (clcalb00).
pub const CALLBACK: &str = "callback";
/// [MF] The file of entryCallback: "entryCallback is class "entrycll"" (clentr00).
pub const ENTRY_CALLBACK: &str = "entrycll";

/// [MF] Why a method of a Callback or entryCallback (`which`) is not executed. "description" of
/// entryCallback: "Return a description for this instance", in PIC X(81) (clentr03), and the
/// pages of Server Express 5.0 and 5.1 say no more; Personal COBOL for Windows 1.1 (1996) has no
/// entryCallback. "prepareToBeSaved" of Callback: "Reset the cache. Not valid on a second run"
/// (clcalb07, the same in Server Express 5.0 and 5.1), and no page tells which cache, nor what a
/// second run is; callback.cbl of Personal COBOL for Windows 1.1 has no such method.
pub fn callback_refused(which: &str, name: &str) -> String {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    if which == "entryCallback" && is("description") {
        "not supported: \"description\" of entryCallback, as its page tells only that it gives back \"a description for this instance\" in PIC X(81) (clentr03), not what the description is, and Personal COBOL for Windows 1.1 has no entryCallback".into()
    } else if which == "Callback" && is("prepareToBeSaved") {
        "not supported: \"prepareToBeSaved\" of Callback, as its page tells only \"Reset the cache. Not valid on a second run\" (clcalb07), not which cache, nor what a second run is, and callback.cbl of Personal COBOL for Windows 1.1 does not have it".into()
    } else {
        format!("not supported: the method {name:?} of {which} of the class library")
    }
}
/// [MF] The file of ThreadedCallback: "ThreadedCallback is class "mcallbck"" (clmclb00).
pub const THREADED_CALLBACK: &str = "mcallbck";
/// [MF] The file of RecursiveSet: "RecursiveSet is class "recurset"" (clrcrs00).
pub const RECURSIVE_SET: &str = "recurset";

/// [MF] Why a class of the class library is not executed, if a page tells it: "The
/// ThreadedCallback instance starts a new thread for each "invoke" message you send it"
/// (clmclb02), and threads are not executed.
pub fn refused_class(file: &str) -> Option<String> {
    let why = match file {
        THREADED_CALLBACK => r#"not supported: ThreadedCallback, which "starts a new thread for each "invoke" message" (clmclb02), as threads are not executed"#,
        // dbcspicx counts "the length in characters" (cldbpi0c) and indexes characters
        // (cldbpi02), which depend on which bytes are double-byte characters: picx.cbl of Personal
        // COBOL for Windows 1.1 turns data with them into dbcspicx only in a DBCS environment.
        // "RecursiveSet is a private class which is used by the class library to prevent
        // recursive display of collections" (clrcrs00); collectn.cbl of Personal COBOL 1.1 sends
        // it "includes", "add" and "remove" in "display" (clrcrs02, clrcrs07, clrcrs09).
        RECURSIVE_SET => r#"not supported: RecursiveSet, "a private class which is used by the class library to prevent recursive display of collections" (clrcrs00), as here "display" of a collection displays only CharacterArrays, ByteArrays and cobolpicx data, which hold no collection, and "getSet" gives back a set of a class which no page tells (clrcrs05)"#,
        DBCS_PICX => r#"not supported: dbcspicx, whose "size" is "the length in characters" (cldbpi0c), as which bytes are double-byte characters depends on a double-byte environment, and no page tells what makes a run one (clbase14, lhdbcs01, lhedbc01)"#,
        _ => return None,
    };
    Some(why.to_string())
}
/// [MF] The file of Dependent: "Dependent is class "dependnt"" (cldepn00), "an abstract class",
/// whose superclass is Base: "To use the dependency mechanism, subclass Dependent". A class
/// written in COBOL which inherits from it has the methods of Base, as it adds only its own.
pub const DEPENDENT: &str = "dependnt";

/// [MF] The methods of Dependent (cldepn00), by the name which the pages give them, if this is one.
pub fn dependent_method(name: &str) -> Option<&'static str> {
    ["addDependent", "changed", "deleted", "getDependents", "removeDependencies", "removeDependent"].into_iter().find(|m| m.eq_ignore_ascii_case(name))
}

/// [MF] `getDependents` returns "a list of dependents of this object" (cldepn05) of a class which
/// no page names, and the source of Dependent of Personal COBOL for Windows 1.1 (dependnt.cbl,
/// 1996), which the pages of the later Server Express 2.0 and 4.0 SP2 otherwise agree with, has
/// no such method.
pub fn get_dependents_refused(name: &str) -> String {
    format!("not supported: {name:?} of Dependent, which returns \"a list of dependents\" (cldepn05), as no page tells of which class the list is and dependnt.cbl of Personal COBOL 1.1 has no such method")
}

/// [MF] The source of the class library of Personal COBOL for Windows 1.1 which copies an object
/// of it for a message, if it does: "copy" and "basicCopy" of Base (base.cbl); the methods which
/// send "copy" or "basicCopy" to SELF, as "do" iterates over a copy, and those which send them by
/// one of these, by the class of the object (collectn.cbl, sequence.cbl, dynarray.cbl,
/// valueset.cbl, dictinry.cbl, bag.cbl); the conversions, which send the new collection's class
/// "withAll" with SELF, which sends it "do" (collectn.cbl, arrayed.cbl, srtdclln.cbl); "addAll" of
/// a ValueSet or Dictionary, which adds each element by "add", which "grow" makes room for by a
/// copy (valueset.cbl, dictinry.cbl); and "resetValue" of a CharacterArray, which becomes a copy
/// of its argument and sends "finalize" to what it was (chararry.cbl).
pub fn copied_by(library: &Library, name: &str) -> Option<&'static str> {
    let is = |all: &[&str]| all.iter().any(|m| m.eq_ignore_ascii_case(name));
    if is(&["copy", "basicCopy"]) {
        return Some("base.cbl");
    }
    let collection = ["deepCopy", "do", "select", "reject", "collect", "detect", "asSeparatedString", "as0aSeparatedString", "deepFinalize", "deepFinalizeWithDepth"];
    let conversions = ["asArray", "asBag", "asValueSet", "asIdentitySet", "asOrderedCollection", "asSortedCollection", "asDefaultSortedCollection", "asSortedCollectionWithSort"];
    if is(&conversions) {
        return Some("collectn.cbl");
    }
    let sequenced = ["withDo", "keysAndDataDo", "reverseDo", "displayKeysAndData"];
    let set = ["minus", "grow", "reverseDo", "concat", "add", "addAll"];
    let dictionary = ["keysDo", "data", "associationsDo", "atPut", "associations", "occurrencesOf", "includes", "keyAtData", "displayKeysAndData", "keys", "keysAndDataDo"];
    use Library::*;
    match library {
        Characters(_, Text::CharacterArray) | Undefined(_, Text::CharacterArray) if is(&["resetValue"]) => Some("chararry.cbl"),
        Characters(..) | Undefined(..) if is(&collection) || is(&sequenced) => Some("sequence.cbl"),
        Array { .. } if is(&collection) || is(&sequenced) || is(&["display"]) => Some("sequence.cbl"),
        Ordered { .. } if is(&collection) || is(&sequenced) || is(&["display", "copyWith"]) => Some("dynarray.cbl"),
        Bag { .. } if is(&collection) || is(&["display"]) => Some("bag.cbl"),
        Set { .. } if is(&collection) || is(&set) || is(&["display"]) => Some("valueset.cbl"),
        Dictionary { .. } | Associations { .. } | Names { .. } if is(&collection) || is(&set) || is(&dictionary) || is(&["display"]) => Some("dictinry.cbl"),
        _ => None,
    }
}

/// [MF] Why a message to an object of the class library which has dependents or is one, or
/// with one as an argument which the method copies, is not executed: a shallow copy (clbase03)
/// has the same lists of dependents and associates, which dependnt.cbl of Personal COBOL for
/// Windows 1.1 keeps in object references, and the "finalize" which the source sends it after
/// removes the dependents of the lists and destroys them, so that those of the object refer to
/// destroyed objects, which no page tells of.
pub fn copied_with_dependents(name: &str, what: &str, how: &str) -> String {
    format!(
        "not supported: {name:?} of {what}, which has dependents or is one, as {how}, and a shallow copy (clbase03) has the same lists of dependents and associates, which the \"finalize\" of the copy empties and destroys (dependnt.cbl of Personal COBOL 1.1), which no page tells of"
    )
}

/// [MF] Why a message to an object of the class library which has dependents or is one is not
/// executed, if [`copied_by`] tells that the source copies it, or an argument which has them is
/// one which the method copies: one which it sends "do", "reverseDo" or "associationsDo", which
/// copy it ("addAll", "removeAll", "withAll" and "withAllandSortMethod" of collectn.cbl,
/// arrayed.cbl, dynarray.cbl and srtdclln.cbl, "addAllFirst" of ordrdcll.cbl,
/// "removeAllAssociations" of dictinry.cbl), or "copy" ("resetValue" of chararry.cbl).
pub fn dependents_copied<H: Host + ?Sized>(h: &H, object: Option<usize>, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    if let Some(o) = object.filter(|&o| h.has_dependents(o)) {
        if let Some(source) = h.library(o).and_then(|l| copied_by(l, name)) {
            return wrong(copied_with_dependents(name, &deep::described(h, o), &format!("{source} of Personal COBOL 1.1 copies it")));
        }
    }
    let copying = ["addAll", "removeAll", "addAllFirst", "removeAllAssociations", "withAll", "withAllandSortMethod", "resetValue"];
    if !copying.iter().any(|m| m.eq_ignore_ascii_case(name)) {
        return Ok(());
    }
    for a in arguments.iter().filter(|a| h.is_object(a)) {
        if let Some(o) = h.object_in(a)?.filter(|&o| !h.is_gone(o) && h.has_dependents(o)) {
            let how = match name.eq_ignore_ascii_case("resetValue") {
                true => "\"resetValue\" sends it \"copy\" (chararry.cbl of Personal COBOL 1.1)".to_string(),
                false => format!("{name:?} sends it \"do\", which copies it (collectn.cbl of Personal COBOL 1.1)"),
            };
            return wrong(copied_with_dependents(name, &format!("{}, {}", h.name_of(a), deep::described(h, o)), &how));
        }
    }
    Ok(())
}

/// [MF] The dependents of objects which inherit from Dependent, and the objects which each is a
/// dependent of, its "associates", as dependnt.cbl of Personal COBOL for Windows 1.1 (1996)
/// keeps them in two IdentitySets: "addDependent" adds the dependent to the one of the object
/// and sends it "addAssociate" with the object; "removeDependent" removes it if it is there;
/// "removeDependencies" removes all; and "finalize" removes all of both before Base destroys
/// the object.
#[derive(Default, Clone)]
pub struct Dependents {
    of: std::collections::HashMap<usize, Vec<usize>>,
    associates: std::collections::HashMap<usize, Vec<usize>>,
}

impl Dependents {
    pub fn add(&mut self, object: usize, dependent: usize) {
        let all = self.of.entry(object).or_default();
        if !all.contains(&dependent) {
            all.push(dependent);
        }
        let all = self.associates.entry(dependent).or_default();
        if !all.contains(&object) {
            all.push(object);
        }
    }

    pub fn remove(&mut self, object: usize, dependent: usize) {
        let Some(all) = self.of.get_mut(&object) else { return };
        let Some(at) = all.iter().position(|&d| d == dependent) else { return };
        all.remove(at);
        if let Some(back) = self.associates.get_mut(&dependent) {
            back.retain(|&a| a != object);
        }
    }

    pub fn remove_all(&mut self, object: usize) {
        for d in self.of.remove(&object).unwrap_or_default() {
            if let Some(back) = self.associates.get_mut(&d) {
                back.retain(|&a| a != object);
            }
        }
    }

    /// "finalize": "Cleans up the dependency links before finalizing this object".
    pub fn forget(&mut self, object: usize) {
        self.remove_all(object);
        for a in self.associates.remove(&object).unwrap_or_default() {
            if let Some(all) = self.of.get_mut(&a) {
                all.retain(|&d| d != object);
            }
        }
    }

    pub fn of(&self, object: usize) -> &[usize] {
        self.of.get(&object).map_or(&[], Vec::as_slice)
    }

    /// It has dependents or is one.
    pub fn has_any(&self, object: usize) -> bool {
        !self.of(object).is_empty() || self.associates.get(&object).is_some_and(|a| !a.is_empty())
    }

    /// "changed" and "deleted": "invoke anObject "changed" using aFourByteParameter" for each
    /// dependent, the object's own parameter, of "asOrderedCollection" of the IdentitySet
    /// (dependnt.cbl). The dependent to send it to, if there is one; `notifying` are the objects
    /// which sent it on and wait for it to come back.
    pub fn notified(&self, object: usize, name: &str, arguments: usize, notifying: &[usize]) -> Result<Option<usize>, String> {
        if arguments == 0 {
            return Err(format!("not supported: {name:?} without its parameter, which the dependents then get as a null object reference (dependnt.cbl of Personal COBOL 1.1), as no item here holds it"));
        }
        if arguments > 1 {
            return Err(format!("the method {name:?} has one parameter"));
        }
        match self.of(object) {
            [] => Ok(None),
            [d] if notifying.contains(d) || *d == object => {
                Err(format!("not supported: {name:?}, which comes back to an object which sent it on to its dependents and would go round forever"))
            }
            [d] => Ok(Some(*d)),
            all => Err(format!(
                "not supported: {name:?} of an object with {} dependents, as it goes to them in the order of an IdentitySet (dependnt.cbl of Personal COBOL 1.1), which no page tells",
                all.len()
            )),
        }
    }
}

/// [MF] "addDependent" sends "addAssociate" to the dependent (dependnt.cbl of Personal COBOL 1.1),
/// which only an object which inherits from Dependent understands.
pub fn not_associate(what: &str, class_name: &str) -> String {
    format!("{what} {class_name} does not understand \"addAssociate\", which \"addDependent\" sends to the dependent (dependnt.cbl of Personal COBOL 1.1), so Base stops the run")
}

/// [MF] The file of the ExceptionManager: "Exceptionmanager is class "exptnmgr"" (clexpt00).
pub const EXCEPTION_MANAGER: &str = "exptnmgr";

/// [MF] An intrinsic class of the library: "The three COBOL data types supported by the Class
/// Library are: PIC X(n), PIC X(n) COMP-X, PIC X(n) COMP-5" (18.1); and SignedCobolComp5, for
/// "a signed COBOL pic x(n) comp-5" (clscm500).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Intrinsic {
    PicX,
    Comp5,
    CompX,
    SComp5,
}

impl Intrinsic {
    pub fn name(self) -> &'static str {
        match self {
            Intrinsic::PicX => "cobolpicx",
            Intrinsic::Comp5 => "COBOLComp5",
            Intrinsic::CompX => "cobolcompx",
            Intrinsic::SComp5 => "SignedCobolComp5",
        }
    }

    pub fn file(self) -> &'static str {
        match self {
            Intrinsic::PicX => PICX,
            Intrinsic::Comp5 => COMP5,
            Intrinsic::CompX => COMPX,
            Intrinsic::SComp5 => SCOMP5,
        }
    }

    /// Whether its data are COMP-5, in the order of the bytes of the machine: COBOLComp5 and
    /// its subclass SignedCobolComp5.
    pub fn is_comp5(self) -> bool {
        matches!(self, Intrinsic::Comp5 | Intrinsic::SComp5)
    }
}

/// [MF] An intrinsic class for data of a length, which "the Array knows how much space to
/// allocate for each element" by (7.2): one of the library, which "can store data one byte in
/// length" (COBOLPICX) or "four bytes in length" (the others), or a clone which "newClass"
/// made for another length (18.2.1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Template {
    pub intrinsic: Intrinsic,
    pub size: usize,
}

/// [MF] An object of the class library which is not written in COBOL.
#[derive(Clone)]
pub enum Library {
    /// A CharacterArray or ByteArray, with its characters.
    Characters(Vec<u8>, Text),
    /// The class object of a class of the library, by its file.
    Class(&'static str),
    /// The class object of an intrinsic class or of a clone of one, a template.
    Intrinsic(Template),
    /// A clone of Association, "with templates for the key and data part" or "an object
    /// reference set to null" for a part which is an object (7.3).
    Association { key: Option<Template>, data: Option<Template> },
    /// An instance of Association or of a clone of it, which "stores key/data pairs" (classn00):
    /// the templates of the parts, none for an object, and the key and the data, an object or
    /// null, or the data of a template.
    Pair { templates: (Option<Template>, Option<Template>), key: Option<usize>, data: Option<usize> },
    /// The data of an element of a collection "ofValues", which "stores intrinsic data
    /// instead of object handles" (7.2), as long as its template.
    Value(Template, Vec<u8>),
    /// A Dictionary or IdentityDictionary "ofValues", whose template is Association, with keys
    /// and data which are objects, or a clone of it: each key, and its data or null; an
    /// IdentityDictionary compares keys by object reference; and its table (see `hashing`).
    Dictionary { entries: Vec<(usize, Option<usize>)>, identity: bool, keys: Option<Template>, data: Option<Template>, table: Table },
    /// [MF] A Dictionary or IdentityDictionary "ofAssociations", which "only stores the object
    /// handles to the associations" (opfwcl): instances of Association (`Library::Pair`) of the
    /// templates of the parts, whose keys it finds them by; and its table (see `hashing`).
    Associations { pairs: Vec<usize>, identity: bool, keys: Option<Template>, data: Option<Template>, table: Table },
    /// [MF] The SystemDictionary, whose class object "Enables you to store objects associated with
    /// 32 character keys" (clsyst00), or a SymbolTable, which stores an object reference "at
    /// position lnkKey", "a null-terminated string which can be up to 32 characters long"
    /// (clsymb02): each key, as 32 characters or as those before the null, and its object or null.
    Names { entries: Vec<(Vec<u8>, Option<usize>)>, system: bool },
    /// A Bag, with its elements, once each, the number of times that each was added in `counts`
    /// (bag.cbl keeps it as a Dictionary of the elements and their counts), "ofValues" of a
    /// template or "ofReferences"; and the table of that Dictionary (see `hashing`).
    Bag { elements: Vec<usize>, counts: Vec<i32>, values: Option<Template>, table: Table },
    /// An Array, with an element at each index, or none where "atPut" did not store one.
    Array { elements: Vec<Option<usize>>, values: Option<Template> },
    /// An OrderedCollection, with its elements in order and the capacity it was made with; or a
    /// SortedCollection, with how it sorts them.
    Ordered { elements: Vec<usize>, capacity: usize, values: Option<Template>, sorted: Option<Sorted> },
    /// A ValueSet or IdentitySet, with its elements, the table of its places as valueset.cbl
    /// keeps it (see `hashing`; an IdentitySet compares elements by object reference and keeps no
    /// places), and whether it compares elements by object reference, as an IdentitySet does.
    Set { elements: Vec<usize>, identity: bool, values: Option<Template>, table: Table },
    /// A Callback: the object which gets the message, its name, the bytes which the program gave
    /// for it, which "getMessage" gives back (clentr06), and where the parameters which
    /// "new" got are, whose "addresses ... are stored" (clcalb06).
    Callback { receiver: usize, message: String, bytes: Vec<u8>, parameters: Vec<Range<usize>> },
    /// An entryCallback: the name of the entry-point, its bytes, and where the parameters which "new" got
    /// are (clentr09).
    EntryCallback { entry: String, bytes: Vec<u8>, parameters: Vec<Range<usize>> },
    /// A CharacterArray or ByteArray of a size which "new" or "withLength" made, whose
    /// "contents are undefined" (clchar14, clchar1e, clbyar13, clbyar1d) until "setValue",
    /// "moveValue" or "resetValue" gives it characters.
    Undefined(usize, Text),
    /// A Filename, with its name: "A Filename instance represents an operating system
    /// filename" (clflnm00 of the copy of Server Express 4.0 SP2).
    Filename(Vec<u8>),
    /// An event: "An instance of Event contains information about an event raised by an object"
    /// (clevnt00): the object, or null, and the id which "withObjectEventId" gave it (clevnt05).
    Event { object: Option<usize>, id: u32 },
}

/// [MF] The classes of the class library which are executed, as messages tell them.
pub const LIBRARY_CLASSES: &str = "CharacterArray, ByteArray, Dictionary, IdentityDictionary, SystemDictionary, SymbolTable, Association, CobolComp5Association, Bag, Array, OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, SignedCobolComp5, cobolcompx, cobolpicx, CobolPicX32, PicXToObject, Callback, entryCallback, ExceptionManager, Filename and event";

/// [MF] The class object of a class of the class library, by its file, which is not written in
/// COBOL: "COBOLPICX can store data one byte in length; COBOLCOMP5 and COBOLCOMPX can store data
/// four bytes in length" (18.2.1).
pub fn library_class(file: &str) -> Option<Library> {
    let intrinsic = |intrinsic, size| Some(Library::Intrinsic(Template { intrinsic, size }));
    match file {
        PICX => intrinsic(Intrinsic::PicX, 1),
        COMP5 => intrinsic(Intrinsic::Comp5, 4),
        COMPX => intrinsic(Intrinsic::CompX, 4),
        // "See class COBOLComp5" (clscm500), whose data are four bytes long (18.2.1).
        SCOMP5 => intrinsic(Intrinsic::SComp5, 4),
        // "equivalent to sending the "newClass" message to CobolPicX and specifying a 32 character
        // length" (clpi3200), and to the class which "newClass" of Association gives "with
        // CobolPicX32 as key and a null object reference as data" (clpixt00).
        PICX32 => intrinsic(Intrinsic::PicX, 32),
        PICX_TO_OBJECT => Some(Library::Association { key: Some(Template { intrinsic: Intrinsic::PicX, size: 32 }), data: None }),
        // "maps pic x(4) comp-5 items to object references" (clcmpa00): compasoc.cbl of Personal
        // COBOL 1.1 sets its key template to COBOLComp5 and its data template to null.
        COMP5_ASSOCIATION => Some(Library::Association { key: Some(Template { intrinsic: Intrinsic::Comp5, size: 4 }), data: None }),
        // "only one SystemDictionary exists" (clsyst00): its class object holds the names.
        SYSTEM_DICTIONARY => Some(Library::Names { entries: Vec::new(), system: true }),
        _ => [CHARACTER_ARRAY, BYTE_ARRAY, DICTIONARY, IDENTITY_DICTIONARY, SYMBOL_TABLE, ASSOCIATION, BAG, ARRAY, ORDERED, SORTED, VALUE_SET, IDENTITY_SET, CALLBACK, ENTRY_CALLBACK, EXCEPTION_MANAGER, FILENAME, EVENT].into_iter().find(|f| *f == file).map(Library::Class),
    }
}

impl Library {
    /// [MF] Whether it is an instance of a class which inherits from Dependent: the collections,
    /// CharacterArray and ByteArray among them, Callback and entryCallback (clcoll00, clarry00,
    /// clchar00, clbyar00, clentr00, clcalb00); "The notification scheme only works for instances
    /// and not classes" (cldepn00).
    pub fn is_dependent(&self) -> bool {
        use Library::*;
        matches!(self, Characters(..) | Undefined(..) | Dictionary { .. } | Associations { .. } | Names { system: false, .. } | Set { .. } | Bag { .. } | Array { .. } | Ordered { .. } | Callback { .. } | EntryCallback { .. })
    }

    /// The file of its class.
    pub fn class(&self) -> &'static str {
        match self {
            Library::Characters(_, t) => t.file(),
            Library::Class(c) => c,
            Library::Intrinsic(t) | Library::Value(t, _) => t.intrinsic.file(),
            Library::Association { .. } | Library::Pair { .. } => ASSOCIATION,
            Library::Dictionary { identity: false, .. } | Library::Associations { identity: false, .. } => DICTIONARY,
            Library::Dictionary { identity: true, .. } | Library::Associations { identity: true, .. } => IDENTITY_DICTIONARY,
            Library::Names { system: true, .. } => SYSTEM_DICTIONARY,
            Library::Names { system: false, .. } => SYMBOL_TABLE,
            Library::Set { identity: false, .. } => VALUE_SET,
            Library::Set { identity: true, .. } => IDENTITY_SET,
            Library::Bag { .. } => BAG,
            Library::Array { .. } => ARRAY,
            Library::Ordered { sorted: None, .. } => ORDERED,
            Library::Ordered { sorted: Some(_), .. } => SORTED,
            Library::Callback { .. } => CALLBACK,
            Library::EntryCallback { .. } => ENTRY_CALLBACK,
            Library::Undefined(_, t) => t.file(),
            Library::Filename(_) => FILENAME,
            Library::Event { .. } => EVENT,
        }
    }
}

/// [MF] The file of Behavior, the metaclass: "Instances of Behavior are Object COBOL classes" (clbeha00).
pub const BEHAVIOR: &str = "behavior";

/// [MF] The class which a class of the class library inherits from, both by their files: what the page of each has under
/// "Superclass" (cl...00 of the class library reference of Server Express 4.0 SP2). `None` for Base, for one whose page has
/// "None" there (clpi3200, cldbpi00), and for what is no class of the library.
pub fn library_superclass(file: &str) -> Option<&'static str> {
    Some(match file {
        // clbeha00, cldepn00, clintr00, clsyst00, clflnm00, clevnt00, clnill00, clmsgf00, cldelg00, clrcrs00.
        BEHAVIOR | DEPENDENT | "intrnsic" | SYSTEM_DICTIONARY | FILENAME | EVENT | "nil" | MESSAGE_FILE_HANDLER | "delegate" | RECURSIVE_SET => "base",
        // clcoll00, clentr00, clexpt00, cldbar00.
        "collectn" | ENTRY_CALLBACK | EXCEPTION_MANAGER | DBCS_ARRAY => DEPENDENT,
        // clseqn00, clbagg00, clvalu00.
        "sequence" | BAG | VALUE_SET => "collectn",
        // clarrd00, cldyar00.
        "arrayed" | "dynarray" => "sequence",
        // clarry00.
        ARRAY => "arrayed",
        // clchar00, clbyar00.
        CHARACTER_ARRAY | BYTE_ARRAY => ARRAY,
        // clordc00, clsrtd00.
        ORDERED | SORTED => "dynarray",
        // cldict00, cliset00.
        DICTIONARY | IDENTITY_SET => VALUE_SET,
        // clidic00, clsymb00.
        IDENTITY_DICTIONARY | SYMBOL_TABLE => DICTIONARY,
        // classn00, clpicx00, clcmp500, clcmpx00.
        ASSOCIATION | PICX | COMP5 | COMPX => "intrnsic",
        // clscm500.
        SCOMP5 => COMP5,
        // clcmpa00, clpixt00.
        COMP5_ASSOCIATION | PICX_TO_OBJECT => ASSOCIATION,
        // clcalb00.
        CALLBACK => ENTRY_CALLBACK,
        // clmclb00.
        THREADED_CALLBACK => CALLBACK,
        _ => return None,
    })
}

/// [MF] Whether a class of the class library is `class`, or inherits from it.
pub fn library_inherits(file: &str, class: &str) -> bool {
    file == class || library_superclass(file).is_some_and(|s| library_inherits(s, class))
}

impl Library {
    /// [MF] Whether an object reference for objects of `class` can refer to this object: it is of that class, or of one which
    /// inherits from it (OBJECT REFERENCE without FACTORY, HRLHLHPDF40Q). A class object is an instance of Behavior (clbeha00). Three
    /// classes are clones, whose instances are those with their template: CobolPicX32 "is equivalent to sending the
    /// "newClass" message to CobolPicX and specifying a 32 character length" (clpi3200), and PicXToObject and
    /// CobolComp5Association are Association for keys of 32 characters and of pic x(4) comp-5, with objects as data
    /// (clpixt00, clcmpa00).
    pub fn conforms(&self, is_class: bool, class: &str) -> bool {
        if is_class {
            return class_object_conforms(class);
        }
        let template = |intrinsic, size| Some(Template { intrinsic, size });
        match (class, self) {
            (PICX32, Library::Value(t, _)) => Some(*t) == template(Intrinsic::PicX, 32),
            (PICX_TO_OBJECT, Library::Pair { templates: (key, data), .. }) => *key == template(Intrinsic::PicX, 32) && data.is_none(),
            (COMP5_ASSOCIATION, Library::Pair { templates: (key, data), .. }) => *key == template(Intrinsic::Comp5, 4) && data.is_none(),
            _ => library_inherits(self.class(), class),
        }
    }
}

impl Library {
    /// [MF] Whether this class object is that of `class`, of a class which inherits from it, or of a clone with its template:
    /// CobolPicX32, PicXToObject and CobolComp5Association are clones themselves (`library_class`), which `class` does not tell.
    pub fn class_inherits(&self, class: &str) -> bool {
        let has_template = match (self, library_class(class)) {
            (Library::Intrinsic(own), Some(Library::Intrinsic(t))) => *own == t,
            (Library::Association { key, data }, Some(Library::Association { key: k, data: d })) => (*key, *data) == (k, d),
            _ => false,
        };
        has_template || library_inherits(self.class(), class)
    }
}

/// [MF] Whether a reference for objects of `class` can refer to a class object, "Instances of Behavior are Object COBOL
/// classes" (clbeha00), whatever its class is. Only one with FACTORY can refer to the class object of its own class
/// (HRLHLHPDF40Q; SET of a class-name, HRLHLHPDFC03).
pub fn class_object_conforms(class: &str) -> bool {
    library_inherits(BEHAVIOR, class)
}

/// Why the reference `to`, for objects of `class`, cannot refer to an object of `own`; or, [MF] if `is_class_object`, to the
/// class object of `own`.
pub fn does_not_conform(to: &str, own: &str, is_class_object: bool, class: &str) -> String {
    match is_class_object {
        true => format!("{to} cannot refer to the class object of {own}, which is an object of Behavior (clbeha00), not of {class} or of a class which inherits from it"),
        false => format!("{to} cannot refer to an object of {own}, which is not {class} and does not inherit from it"),
    }
}

/// [MF] The file of Array of the class library (clarry00).
pub const ARRAY: &str = "array";
/// [MF] The file of OrderedCollection of the class library (clordc00).
pub const ORDERED: &str = "ordrdcll";

/// [MF] How a collection compares two elements: by "equal" (7.1), or by object reference, as an
/// IdentitySet and the keys of an IdentityDictionary do (cliset00, clidic00).
pub type Equality<'e> = dyn Fn(Option<usize>, Option<usize>) -> Result<bool, String> + 'e;

/// [MF] Where the first element equal to this one is.
pub fn first_of(all: &[usize], element: Option<usize>, equal: &Equality) -> Result<Option<usize>, String> {
    for (i, &k) in all.iter().enumerate() {
        if equal(Some(k), element)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// [MF] "add" of an element to a ValueSet or IdentitySet, in which "Duplicates are not allowed"
/// (clvalu00, cliset00): "If you attempt to add a duplicate element, it is ignored" (clvalu01
/// of Server Express 1.0, which the copy of 2.0 lacks). The class page settles what the
/// tutorial tells in two ways, an exception and "it will not be added a second time" (opcolu).
pub fn added_to_set(elements: &mut Vec<usize>, element: usize, equal: &Equality) -> Result<(), String> {
    if first_of(elements, Some(element), equal)?.is_none() {
        elements.push(element);
    }
    Ok(())
}

/// [MF] The elements which are in a set but not in another collection.
pub fn set_minus(elements: &[usize], other: &[usize], equal: &Equality) -> Result<Vec<usize>, String> {
    let mut kept = Vec::new();
    for &e in elements {
        if first_of(other, Some(e), equal)?.is_none() {
            kept.push(e);
        }
    }
    Ok(kept)
}

/// [MF] The file of SortedCollection of the class library (clsrtd00).
pub const SORTED: &str = "srtdclln";

/// [MF] How a SortedCollection sorts its elements.
#[derive(Clone, Default)]
pub struct Sorted {
    /// The method of "setSortMethod": the object which gets it, and its name.
    pub method: Option<(usize, String)>,
    /// "addNoSort" added elements, which "reSort" did not sort yet.
    pub is_unsorted: bool,
}

impl Text {
    /// The name of the class, for many of its objects.
    pub fn name_plural(self) -> &'static str {
        match self {
            Text::CharacterArray => "CharacterArrays",
            Text::ByteArray => "ByteArrays",
        }
    }
}

/// What fails in a method of the class library: a text, or what the interpreter or the compiled
/// program fails with of its own, as an error of output.
pub fn wrong<T, E: From<String>>(text: String) -> Result<T, E> {
    Err(E::from(text))
}

/// [MF] A place of the class library which no manual settles (docs/unspecified-behaviour.md): the
/// text of the place, `place`, with what the registry decides at its point `code` under `policy`,
/// the policy of the run unit ([`Objects::unspecified`]). None of these points records a value which
/// a level could take (`unspecified/objects.toml`; [`copies_open_file`] has the one which does), so each is refused at every level;
/// a value recorded later is refused here too, with the code, until the class library executes it.
pub fn decide(code: &str, policy: &Policy, place: String) -> String {
    match registry().decide(code, policy) {
        Decision::Refuse(r) => r.with(&place),
        Decision::Accept { value, notice } => format!("{place} ({}: {} takes {value}, which the class library of Cobaltite does not execute)", notice.code, notice.level),
    }
}

/// [MF] A shallow copy of an object of a class written in COBOL ("copy" and "basicCopy" of Base, "deepCopy" of a collection) whose
/// file `name` is open: no page tells whether the copy has it open too, UOO134 (clbase03, clbase0d of Server Express 4.0 SP2). Its
/// value is that the copy has it closed, as an object at first (HRLHLHCPRO01U962).
pub fn copies_open_file(name: &str, policy: &Policy) -> Result<(), String> {
    registry().decide("UOO134", policy).noted().map(drop).map_err(|r| r.with(&copy_with_open_file(name)))
}

/// What is refused at UOO134, see [`copies_open_file`].
pub fn copy_with_open_file(name: &str) -> String {
    format!("not supported: a copy of an object whose file {name} is open, as no page tells whether the copy has it open too: close {name} before the object is copied")
}

/// [MF] What a collection raises, which ends the run, as no exception handler is registered
/// (20.2.6). If the program set a system exception handler of its own, the exception goes to it,
/// with a number of the class library which no page gives.
pub fn raised<T, E: From<String>>(text: String) -> Result<T, E> {
    if OWN_SYSTEM_HANDLER.with(|c| c.get()) {
        return wrong(format!("not supported: {text}, so it raises an exception, which goes to the system exception handler which the program set, with a number of the class library which no page gives"));
    }
    wrong(format!("{text}, so it raises an exception, which ends the run as no exception handler is registered"))
}

/// [MF] What the methods of the class library need to know of a data item besides its size and
/// name: bits of these, which [`shape_of`] gives for its description, so that the interpreter and
/// compiled programs check items alike.
pub const SHAPE_OBJECT: u32 = 1;
pub const SHAPE_POINTER: u32 = 2;
/// Binary without decimals, as COMP-5, COMP-X and BINARY are: that in which methods give back
/// true and false, and integers.
pub const SHAPE_BINARY: u32 = 4;
/// A number without decimals with a sign.
pub const SHAPE_SIGNED: u32 = 8;
/// Without decimals, in binary of either byte order, as PIC 9(9) COMP-5 is.
pub const SHAPE_WHOLE: u32 = 16;
/// Without decimals, in binary whose first byte is the last, as PIC S9(9) COMP-5 is.
pub const SHAPE_LITTLE: u32 = 32;
/// Alphanumeric, as the name of a Callback is.
pub const SHAPE_TEXT: u32 = 64;

/// [MF] The bits of `SHAPE_*` of a data item of this description.
pub fn shape_of(kind: &Kind) -> u32 {
    match kind {
        Kind::Object => SHAPE_OBJECT,
        Kind::Pointer(_) => SHAPE_POINTER,
        Kind::Text => SHAPE_TEXT,
        Kind::Number(n) if n.scale == 0 => {
            let mut shape = if n.signed { SHAPE_SIGNED } else { 0 };
            if matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. }) {
                shape |= SHAPE_BINARY;
            }
            match is_little(n) {
                Some(true) => shape | SHAPE_WHOLE | SHAPE_LITTLE,
                Some(false) => shape | SHAPE_WHOLE,
                None => shape,
            }
        }
        _ => 0,
    }
}

/// What is after RETURNING of INVOKE.
pub struct Given {
    /// The name of the data item, for messages.
    pub name: String,
    pub size: usize,
    /// Bits of `SHAPE_*`.
    pub shape: u32,
}

/// What the methods of the class library read of the objects and of the arguments of INVOKE,
/// which the interpreter and compiled programs keep each in their own way.
pub trait Objects {
    /// An argument of INVOKE.
    type Arg;
    type Error: From<String>;
    /// The name of the data item of an argument, for messages.
    fn name_of(&self, argument: &Self::Arg) -> String;
    /// The characters of a name which a program gives in these bytes, as the name of a method: they are in the
    /// encoding of its source, which the interpreter knows. Bytes which are no character of it are an error, never
    /// U+FFFD, as the name would be another one. Without that encoding they are read as UTF-8, strictly.
    fn name_in(&self, bytes: &[u8], what: &str) -> Result<String, Self::Error> {
        String::from_utf8(bytes.to_vec()).map_err(|e| {
            let bad = &bytes[e.utf8_error().valid_up_to()..];
            let bad = &bad[..e.utf8_error().error_len().unwrap_or(bad.len())];
            let hex: String = bad.iter().map(|b| format!("{b:02X}")).collect();
            format!("not supported: {what}: bytes X'{hex}' at offset {} are no character of UTF-8", e.utf8_error().valid_up_to()).into()
        })
    }
    /// The bits of `SHAPE_*` of the data item of an argument.
    fn shape(&self, argument: &Self::Arg) -> u32;
    /// The bytes of the data item of an argument.
    fn bytes_of(&self, argument: &Self::Arg) -> Result<Vec<u8>, Self::Error>;
    /// The object which an argument which is an object reference refers to, or null.
    fn object_in(&self, argument: &Self::Arg) -> Result<Option<usize>, Self::Error>;
    /// What an object of the class library which is not written in COBOL holds.
    fn library(&self, object: usize) -> Option<&Library>;
    /// "finalize" destroyed it.
    fn is_gone(&self, object: usize) -> bool;
    /// Whether it is a class object.
    fn is_class(&self, object: usize) -> bool;
    /// How many objects there are, which are numbered from 0.
    fn count(&self) -> usize;
    /// The name of the class of an object written in COBOL if it or a class it inherits from
    /// has a method of this name of its own.
    fn own_method(&self, object: usize, name: &str) -> Result<Option<String>, Self::Error>;
    /// [MF] "an object of" or "the class object of" its class, for messages.
    fn object_for_people(&self, object: usize) -> String;
    /// The text of an error, for a comparison which ends a method of the class library.
    fn error_text(error: Self::Error) -> String;
    /// The policy of the user for behaviour no manual settles, of the run unit: that of its first
    /// program, as the characters of the run are, in the interpreter and compiled programs alike.
    /// [`decide`] asks the registry with it.
    fn unspecified(&self) -> &Policy;
    /// [MF] Whether it is an OrderedCollection or SortedCollection which sends "finalize" to the
    /// elements which "removeFirstandFinalize" or "removeLastandFinalize" removed, see
    /// [`Left::Finalize`].
    fn is_finalizing(&self, _object: usize) -> bool {
        false
    }

    fn is_object(&self, argument: &Self::Arg) -> bool {
        self.shape(argument) & SHAPE_OBJECT != 0
    }

    /// [MF] A size of the class library, PIC S9(9) COMP-5, as the argument has it.
    fn size_in(&self, method: &str, argument: &Self::Arg) -> Result<usize, Self::Error> {
        let Some(size) = self.word_in(argument)? else {
            return wrong(format!("the method {method:?} takes a size in PIC S9(9) COMP-5, but {} is not described so", self.name_of(argument)));
        };
        usize::try_from(size).or_else(|_| wrong(format!("the method {method:?} takes a size, but {} is {size}", self.name_of(argument))))
    }

    /// [MF] An index of the class library, PIC S9(9) COMP-5, as the argument has it.
    fn index_in(&self, method: &str, argument: &Self::Arg) -> Result<i128, Self::Error> {
        match self.word_in(argument)? {
            Some(index) => Ok(index),
            None => wrong(format!("the method {method:?} takes an index in PIC S9(9) COMP-5, but {} is not described so", self.name_of(argument))),
        }
    }

    /// The number in an argument in PIC S9(9) COMP-5, or PIC 9(9) COMP-5, or `None` if it is
    /// described otherwise.
    fn word_in(&self, argument: &Self::Arg) -> Result<Option<i128>, Self::Error> {
        let shape = self.shape(argument);
        if shape & SHAPE_LITTLE == 0 {
            return Ok(None);
        }
        let Ok(bytes) = <[u8; 4]>::try_from(self.bytes_of(argument)?) else { return Ok(None) };
        Ok(Some(match shape & SHAPE_SIGNED != 0 {
            true => i32::from_le_bytes(bytes) as i128,
            false => u32::from_le_bytes(bytes) as i128,
        }))
    }
}

/// What the methods of the class library make and change of the objects.
pub trait Make: Objects {
    fn set_library(&mut self, object: usize, library: Library);
    /// "finalize" of Base destroys it.
    fn finalize(&mut self, object: usize);
    /// An object which is not written in COBOL, which is a class or an instance.
    fn new_library(&mut self, library: Library, is_class: bool) -> usize;
    /// An element which a method made to look for in a collection, and which is the last object
    /// made, is no longer needed.
    fn forget(&mut self, object: usize);
}

/// What a method of the class library does besides reading and changing objects: it gives back
/// what is after RETURNING, and writes.
pub trait Host: Make {
    /// What is after RETURNING, if INVOKE has RETURNING.
    fn returning(&self) -> Option<Given>;
    /// Puts bytes at the start of the data item after RETURNING, which has room for them.
    fn put_returning(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;
    /// Puts an address, 0 for null, into the POINTER after RETURNING.
    fn put_address(&mut self, address: u64) -> Result<(), Self::Error>;
    /// [MF] Puts bytes at the start of an argument passed by reference, as long as it is.
    fn put_argument(&mut self, argument: &Self::Arg, bytes: &[u8]) -> Result<(), Self::Error>;
    /// What "display" writes: on the console, where DISPLAY writes, without ending the line.
    fn write_out(&mut self, characters: &[u8]) -> Result<(), Self::Error>;
    /// [MF] Whether COMP-5 has the bytes of a number in little-endian order, as the rules of the
    /// program have it.
    fn is_little_endian(&self) -> bool;
    /// [MF] Whether the run is in a double-byte environment, as the rule run.dbcs-environment
    /// has it, or `None` if it is not set.
    fn dbcs_environment(&self) -> Option<bool>;
    /// [MF] Whether the object has dependents or is one (cldepn01), see [`Dependents`].
    fn has_dependents(&self, object: usize) -> bool;
    /// [MF] Whether an object written in COBOL has a delegate (clbase1x).
    fn has_delegate(&self, object: usize) -> bool;
    /// [MF] "copy" of Base of an object written in COBOL: "Return a shallow copy of the receiver"
    /// (clbase0d), whose object references refer to the same objects.
    fn shallow_copy(&mut self, object: usize) -> Result<usize, Self::Error>;

    /// [MF] What the method written in COBOL gives back to a message which the class library
    /// sends (see `asking`): Java calls it, the interpreter and compiled programs give the answer
    /// it gave when the method of the class library asked this before, or stop the method of the
    /// class library with an error and call it.
    fn ask(&self, ask: Ask) -> Result<Answered, Self::Error>;

    /// [MF] The answer of a method asked for true or false: 1 or 0 in PIC X COMP-5, as dictinry.cbl
    /// takes "equal" into "bool pic x comp-5" with "88 istrue value 1" and "88 isfalse value 0".
    fn ask_flag(&self, ask: Ask) -> Result<bool, Self::Error> {
        let (message, by) = (ask.message.clone(), ask.by.clone());
        match self.ask(ask)? {
            Answered::Bytes(b) if b[..] == [1] => Ok(true),
            Answered::Bytes(b) if b[..] == [0] => Ok(false),
            Answered::Bytes(b) => wrong(format!("not supported: {message:?} gave back {} to {by}, which takes 1 or 0 in PIC X COMP-5, as no page tells what it does with another value", b.first().copied().unwrap_or(0))),
            _ => unreachable!("PIC X COMP-5 is data"),
        }
    }

    /// [MF] The answer of a method asked for a number: PIC S9(9) COMP-5, as "hashvalue" of
    /// dictinry.cbl, whose bytes it is.
    fn ask_integer(&self, ask: Ask) -> Result<i32, Self::Error> {
        match self.ask(ask)? {
            Answered::Bytes(b) => {
                let bytes: [u8; 4] = b[..4].try_into().expect("four bytes");
                Ok(if self.is_little_endian() { i32::from_le_bytes(bytes) } else { i32::from_be_bytes(bytes) })
            }
            _ => unreachable!("PIC S9(9) COMP-5 is data"),
        }
    }

    /// [MF] The answer of a method asked for an object reference: the object, or null.
    fn ask_object(&self, ask: Ask) -> Result<Option<usize>, Self::Error> {
        match self.ask(ask)? {
            Answered::Object(o) => Ok(o),
            _ => unreachable!("an object reference"),
        }
    }

    /// [MF] What a method of the class library gives back for true or false: 1 or 0 in PIC X
    /// COMP-5 (17.2.1, 17.6 of "OO Programming with Object COBOL"), in an unsigned binary item of
    /// one byte.
    fn give_boolean(&mut self, method: &str, value: bool, picture: &str) -> Result<(), Self::Error> {
        match self.returning() {
            Some(to) if to.size == 1 && to.shape & (SHAPE_BINARY | SHAPE_SIGNED) == SHAPE_BINARY => self.put_returning(&[value as u8]),
            Some(to) => wrong(format!("the method {method:?} gives back {picture}, but {} is not described so", to.name)),
            None => wrong(format!("the method {method:?} gives back {picture}, but INVOKE has no RETURNING")),
        }
    }

    /// [MF] What a method of the class library gives back in PIC S9(9) COMP-5. The item after
    /// RETURNING is where the method puts it, as for a program which is called (HRLHLHOOXT07), so a
    /// binary item of four bytes without a sign, as `pic x(4) comp-5` of dependnt.cbl of Personal
    /// COBOL 1.1 for "size", has the same number when it is not below zero. Below zero its bytes
    /// would be another number there, which no page tells the method gives, so that is refused.
    fn give_integer(&mut self, method: &str, value: i32) -> Result<(), Self::Error> {
        let signed = |shape: u32| shape & (SHAPE_BINARY | SHAPE_SIGNED) == SHAPE_BINARY | SHAPE_SIGNED;
        match self.returning() {
            Some(to) if to.size == 4 && (signed(to.shape) || to.shape & SHAPE_BINARY != 0 && value >= 0) => {
                self.put_returning(&if to.shape & SHAPE_LITTLE != 0 { value.to_le_bytes() } else { value.to_be_bytes() })
            }
            Some(to) if to.size == 4 && to.shape & SHAPE_BINARY != 0 => wrong(format!(
                "not supported: the method {method:?} gives back {value} in PIC S9(9) COMP-5, which {}, a binary item without a sign, would hold as another number",
                to.name
            )),
            Some(to) => wrong(format!("the method {method:?} gives back PIC S9(9) COMP-5, but {} is not described so", to.name)),
            None => wrong(format!("the method {method:?} gives back PIC S9(9) COMP-5, but INVOKE has no RETURNING")),
        }
    }

    /// [MF] Characters which a method of the class library puts at the start of the data item
    /// after RETURNING, which has to be long enough for them.
    /// A number which a method gives back in PIC 9(9) COMP-5.
    fn give_word(&mut self, method: &str, value: u32) -> Result<(), Self::Error> {
        match self.returning() {
            Some(to) if to.size == 4 && to.shape & (SHAPE_BINARY | SHAPE_SIGNED) == SHAPE_BINARY => {
                self.put_returning(&if to.shape & SHAPE_LITTLE != 0 { value.to_le_bytes() } else { value.to_be_bytes() })
            }
            Some(to) => wrong(format!("the method {method:?} gives back PIC 9(9) COMP-5, but {} is not described so", to.name)),
            None => wrong(format!("the method {method:?} gives back PIC 9(9) COMP-5, but INVOKE has no RETURNING")),
        }
    }

    fn give_bytes(&mut self, method: &str, bytes: &[u8]) -> Result<(), Self::Error> {
        let Some(to) = self.returning() else { return wrong(format!("the method {method:?} gives back the characters, but INVOKE has no RETURNING")) };
        if to.size < bytes.len() {
            return wrong(format!("{method:?} puts {} characters into {}, which has {}, so it would write over what is after it", bytes.len(), to.name, to.size));
        }
        self.put_returning(bytes)
    }

    /// [MF] An object reference: the number of the object from 1, in big-endian, and 0 for
    /// null, in compiled programs as in the interpreter.
    fn give_object(&mut self, method: &str, object: Option<usize>) -> Result<(), Self::Error> {
        match self.returning() {
            Some(to) if to.shape & SHAPE_OBJECT != 0 => {
                let n = object.map_or(0, |o| o as u64 + 1).to_be_bytes();
                self.put_returning(&n[8 - to.size..])
            }
            Some(to) => wrong(format!("the method {method:?} gives back an object reference, but {} is not one", to.name)),
            None => wrong(format!("the method {method:?} gives back an object reference, but INVOKE has no RETURNING")),
        }
    }

    /// [MF] Zero, which is null, in the PIC 9(9) COMP-5 after RETURNING.
    fn give_null_parameter(&mut self, method: &str) -> Result<(), Self::Error> {
        match self.returning() {
            Some(to) if to.size == 4 && to.shape & SHAPE_WHOLE != 0 => self.put_returning(&[0; 4]),
            Some(to) => wrong(format!("the method {method:?} gives back PIC 9(9) COMP-5, but {} is not described so", to.name)),
            None => wrong(format!("the method {method:?} gives back PIC 9(9) COMP-5, but INVOKE has no RETURNING")),
        }
    }

    /// [MF] The null address in the POINTER after RETURNING.
    fn give_null_address(&mut self, method: &str) -> Result<(), Self::Error> {
        self.give_address(method, 0)
    }

    /// [MF] An address, 0 for null, in the POINTER after RETURNING.
    fn give_address(&mut self, method: &str, address: u64) -> Result<(), Self::Error> {
        match self.returning() {
            Some(to) if to.shape & SHAPE_POINTER != 0 => self.put_address(address),
            Some(to) => wrong(format!("the method {method:?} gives back a POINTER, but {} is not one", to.name)),
            None => wrong(format!("the method {method:?} gives back a POINTER, but INVOKE has no RETURNING")),
        }
    }
}

/// [MF] The instance methods of Base in its class library reference (clbase00 of Server Express
/// 2.0), and those of Behavior, of which class objects are instances (clbeha00).
pub const OF_BASE: &[&str] = &[
    "addSpy", "addSpyCallback", "basicCopy", "becomes", "class", "className", "CompatibilityError", "connect", "connectTo",
    "containsCharacters", "containsDBCSCharacters", "copy", "copyContents", "dealloc", "deepCopy", "deepfinalize",
    "deepfinalizeWithDepth", "defineInSocket", "description", "disconnectSignal", "dispatchEvent", "display", "displayRecursion",
    "doEvent", "doIdleProcessing", "duplicatesNotOK", "duplicatesOK", "equal", "finalize", "getSignalHandlers", "getTraceLevel",
    "hash", "isBitmap", "isClass", "isColor", "isComp5", "isCompX", "isDBCSCharacterArray", "isDBCSEnvironment", "isDesktop",
    "isIcon", "isInputSignal", "isMenu", "isMenubar", "isMenuParent", "isMetaClass", "isOutputSignal", "isPopUp", "isPrinter",
    "isProcessItem", "isSequenced", "isSubMenu", "isTypeOf", "isWindow", "makeComponent", "malloc", "prepareToBeSaved",
    "raiseExceptionWithTextCollection", "readyForApplicationStart", "reallydeepfinalize", "registerBaseMessageFile",
    "removeDelegate", "removeSignalDependant", "removeSpy", "removeSpyCallback", "setDelegate", "setEvent", "setTraceLevel", "size",
    "sizeInBytes", "species", "translateEvent", "translateEventToSignal", "whatdidntIUnderstand",
];
/// [MF] Methods of Base which say whether the receiver is an object of a class of the library or of
/// a COBOL type, which an object of a class written in COBOL, and its class object, are not: "Answer
/// true if the receiver is a bitmap, else answer false" (clbase0z), and so of colors, the desktop,
/// icons, menus, menu bars, parents of menus, popups, printers, process items, sequenced collections,
/// submenus, windows and DBCSCharacterArrays (clbase11, clbase15, clbase16, clbase18, clbase19,
/// clbase1a, clbase1e, clbase1f, clbase1g, clbase1h, clbase1i, clbase1k, clbase1w), and "Return 0
/// inidcating this is not a COBOL Comp-5 object", and so of Comp-X (clbase12, clbase13), all in
/// PIC 99 COMP-5; and "Return true if this type of collection contains characters", and so of DBCS
/// characters (clbase0c, clbase08), which the class library source of Personal COBOL for Windows
/// 1.1 ("Copyright (c) Micro Focus Ltd 1991, 1996") answers false in Base, which the
/// collections override.
pub const ANSWERING_FALSE: &[&str] = &[
    "isBitmap", "isColor", "isComp5", "isCompX", "isDBCSCharacterArray", "isDesktop", "isIcon", "isMenu", "isMenubar", "isMenuParent",
    "isPopUp", "isPrinter", "isProcessItem", "isSequenced", "isSubMenu", "isWindow", "containsCharacters", "containsDBCSCharacters",
];

/// [MF] What "size" and "sizeInBytes" of Base give in PIC X(4) COMP-5: "the length of the object
/// handle for any instance" (clbase20, clbase21), which the source of Base in Personal COBOL for
/// Windows 1.1 has as `78 objectReferenceSize value 4`, and which "sizeInBytes" gets from "size";
/// an object reference of Micro Focus has 4 bytes, also with addresses of 8 (HRLHLHPDF40Q).
pub const OBJECT_HANDLE_SIZE: u32 = 4;

/// [MF] The exception which "CompatibilityError" of Base raises, "indicating two collections are
/// incompatible" (clbase09): the source of Base in Personal COBOL for Windows 1.1 moves 10 to a
/// PIC X(4) COMP-5 item and sends it "raiseException", giving back what that gives back.
pub const INCOMPATIBLE: u32 = 10;

/// [MF] The exception which "malloc" of Base raises when CBL_ALLOC_MEM gives no memory: 89, in the
/// source of Base in Personal COBOL for Windows 1.1, which gives back what "raiseException" gives
/// back in the POINTER.
pub const NO_MEMORY: u32 = 89;

/// [MF] How many bytes "malloc" of Base asks CBL_ALLOC_MEM for: "a newly allocated piece of memory
/// which is lnkSize bytes large" (clbase1m), and one byte for zero, as the source of Base in
/// Personal COBOL for Windows 1.1 has it. CBL_ALLOC_MEM does not initialize it (prcblr); here the
/// memory has zeros, which a program cannot count on.
pub fn malloc_size(asked: u32) -> u32 {
    asked.max(1)
}

/// [MF] "implements" of Behavior for a class which a registered class extension extends: the
/// source of Behavior in Personal COBOL for Windows 1.1 looks only in the method dictionary of the
/// class, and no page tells whether that has the methods of its class extensions.
pub fn implements_refused(name: &str) -> String {
    format!("not supported: \"implements\" of {name}, which a class extension extends, as the source of Behavior in Personal COBOL for Windows 1.1 looks in the method dictionary of the class and no page tells whether that has the methods of its class extensions")
}

/// [MF] "dealloc" of Base with an address which is not that of memory which "malloc" gave: "This
/// memory must have been allocated using malloc method" (clbase0f).
pub fn dealloc_refused(name: &str) -> String {
    format!("\"dealloc\" with {name}, which does not have the address of memory which \"malloc\" gave: \"This memory must have been allocated using malloc method\" (clbase0f)")
}

/// [MF] The bytes of a text which the class library gives the program with a name in it: the name
/// of a class ("Name" of Behavior, clbeha0i; "className" of Base, clbase06), a description with it
/// ("description", clbase0j; "display", clbase0m, 17.4.1; the system exception handler) or the name of a
/// message ("whatdidntIUnderstand", clbase25). The name is that of the literal in CLASS-CONTROL
/// (11.2) or of INVOKE, which the program has in the encoding of its source, as all its names
/// (T0261), so the text is given in that encoding, not as UTF-8. A character which the encoding
/// does not have, or has more than one code for (U+7E8A is X'ED40' and X'FA5C' of Shift_JIS), is
/// refused, as which bytes the program gets is not known: a name in lower case can have one, as
/// å for the file "Å". `encoded` is what `encode_with` of cobaltite-core makes of the text, and `method` the method
/// of the class library which gives it. The refusal names the encoding as it was given (`sjis`), trimmed, or UTF-8
/// for none, as the Java runtime does (`label` of cobaltite-java's encoded.rs).
pub fn text_in_encoding(method: &str, encoded: Result<Vec<u8>, char>, encoding: Option<&str>) -> Result<Vec<u8>, String> {
    encoded.map_err(|c| {
        format!(
            "not supported: {method:?} of the class library gives a name with the character {c} (U+{:04X}), for which {}, the encoding in which the source is read, has no single sequence of bytes",
            u32::from(c),
            encoding.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("UTF-8")
        )
    })
}

/// [MF] The description of an object (clbase0j): "an instance of the class checkaccount" for an
/// object of CheckAccount (17.4.1), and for a class object "Description" of Behavior, which overrides
/// "description" of Base, as names of methods have no case: "the class " and the name of the class
/// (the source of Behavior in Personal COBOL for Windows 1.1), which is also what the description of
/// an object has after "an instance of".
pub fn description_of(name: &str, is_class: bool) -> String {
    match is_class {
        true => format!("the class {name}"),
        false => format!("an instance of the class {name}"),
    }
}

/// [MF] What "displayRecursion" of Base displays, without ending the line, for "the recursive
/// message for a recursive message" (clbase0n): "...recursive reference to ", the description of
/// the object and "...", each with NO ADVANCING (the source of Base in Personal COBOL for Windows
/// 1.1).
pub fn recursion_of(description: &str) -> String {
    format!("...recursive reference to {description}...")
}

/// [MF] What "isDBCSEnvironment" of Base answers, by the rule run.dbcs-environment: "Answer true if
/// we are in a DBCS environment otherwise return false" (clbase14), which base.cbl of Personal
/// COBOL for Windows 1.1 asks CBL_GET_OS_INFO, as the system knows it. Without the rule, why it is
/// refused; `of` is "Base" or "Behavior".
pub fn dbcs_environment(environment: Option<bool>, of: &str) -> Result<bool, String> {
    environment.ok_or_else(|| {
        format!(
            "not supported: the method \"isDBCSEnvironment\" of {of} of the class library, as whether the run is in a DBCS environment is the system's, which Base asks CBL_GET_OS_INFO (clbase14, base.cbl of Personal COBOL for Windows 1.1): set run.dbcs-environment to true or false in the rules"
        )
    })
}

/// [MF] Why a message to DBCSCharacterArray is refused, by the rule run.dbcs-environment.
pub fn dbcs_array_refused(name: &str, environment: Option<bool>) -> String {
    const ILLEGAL: &str = "\"It is illegal to create instances of DBCSCharacterArray in a single-byte environment\" (cldbar00)";
    match environment {
        None => format!(
            "not supported: {name:?} of DBCSCharacterArray: {ILLEGAL}, and whether the run is in a double-byte environment is the system's (clbase14): set run.dbcs-environment to true or false in the rules"
        ),
        Some(false) => format!("not supported: {name:?} of DBCSCharacterArray in a single-byte environment, as run.dbcs-environment is false: {ILLEGAL}, and no page tells what it does then"),
        // A character has one byte or two (cldbar0l, cldbar0i), and which first bytes begin one
        // of two is that of the code set of the locale.
        Some(true) => format!(
            "not supported: {name:?} of DBCSCharacterArray, as which bytes make a double-byte character (cldbar0l, cldbar0i) depends on the code set of the locale, the codepage of LANG (cyaenv), such as Shift-JIS or EUC in Japanese (cyswit, lhedbc01), which no page of the class library names, and the class library of Personal COBOL for Windows 1.1 has no source of DBCSCharacterArray"
        ),
    }
}

/// [MF] Whether bytes are single-byte characters in every code set of a double-byte environment:
/// none of x"80" or more. The first bytes of double-byte characters, such as those of Shift-JIS or
/// EUC in Japanese (cyswit, lhedbc01) and of the code sets of Chinese and Korean (gsfeat), are all
/// x"80" or more, so such bytes are what they are in a single-byte environment.
pub fn single_byte_in_any_code_set(bytes: &[u8]) -> bool {
    bytes.iter().all(|&b| b < 0x80)
}

/// [MF] Whether a method of the class library which does one thing in a single-byte environment
/// and another in a double-byte one, as the class library of Personal COBOL for Windows 1.1 does
/// by its EXTERNAL item dbcsEnvironmentStatus (chararry.cbl, picx.cbl), is executed by the rule
/// run.dbcs-environment, or why not. `what` names the method ("\"atPut\" of cobolpicx"), `asks`
/// what the source does in a double-byte environment ("picx.cbl of Personal COBOL for Windows 1.1
/// asks \"charLengthInBytes\" of DBCSCharacterArray"), `read` the bytes which that reads, and
/// `whole` whether the method gives the whole work to DBCSCharacterArray there. With false, the
/// single-byte way is executed; with true, it is refused, as DBCSCharacterArray is (see
/// `dbcs_array_refused`); without the rule, it is executed only where the two give the same: the
/// bytes read are single-byte in every code set (`single_byte_in_any_code_set`), and the method
/// does not give the whole work to DBCSCharacterArray.
pub fn dbcs_branch(environment: Option<bool>, what: &str, asks: &str, read: &[&[u8]], whole: bool) -> Result<(), String> {
    match environment {
        Some(false) => Ok(()),
        Some(true) => Err(format!(
            "not supported: {what} in a double-byte environment, as run.dbcs-environment is true: there {asks}, as which bytes make a double-byte character (cldbar0l, cldbar0i) depends on the code set of the locale (cyaenv), which no page of the class library names"
        )),
        None if whole => Err(format!(
            "not supported: {what}, as in a double-byte environment {asks}, which no page tells the result of, and whether the run is in one is the system's (clbase14): set run.dbcs-environment to true or false in the rules"
        )),
        None if read.iter().all(|r| single_byte_in_any_code_set(r)) => Ok(()),
        None => Err(format!(
            "not supported: {what} with a byte of x\"80\" or more, as in a double-byte environment {asks}, by which such a byte may begin a double-byte character, and whether the run is in one is the system's (clbase14): set run.dbcs-environment to true or false in the rules"
        )),
    }
}

/// [MF] `dbcs_branch` of the rule of the run for `what`, where in a double-byte environment
/// `source` of the class library of Personal COBOL for Windows 1.1 asks DBCSCharacterArray `asks`
/// of the bytes `read`.
pub fn library_branch<O: Host + ?Sized>(h: &O, what: &str, source: &str, asks: &str, read: &[&[u8]]) -> Result<(), O::Error> {
    dbcs_branch(h.dbcs_environment(), what, &format!("{source} of Personal COBOL for Windows 1.1 asks {asks:?} of DBCSCharacterArray"), read, false).or_else(wrong)
}

/// [MF] `dbcs_branch` of a method `name` of CharacterArray which makes or changes one of the
/// characters `read`, where chararry.cbl of Personal COBOL for Windows 1.1 does otherwise "if not
/// isSBCSEnv": "withValue", "withSpaceTerminator" and "withSpaceOrNullTerminator" give the whole
/// work to DBCSCharacterArray (lines 130, 157 and 185); "withByteLengthValue" asks it
/// "isDBCSStringByteLengthValue" (line 85); "atPut" asks it "charLengthInBytes" (line 773); and
/// "setValue" asks it "isDBCSStringLengthValue" (line 487), which "withLengthValue" sends (line
/// 64), and which "concat", "asLowercase", "asUppercase", "asSeparateLines", "trimBlanks",
/// "description" and "equalsIgnoreCasebyLengthValue" reach by it (lines 574, 658, 746, 694 and
/// 714, 849, 1077, 438). "concat" and "moveValue" ask the argument "containsDBCSCharacters" too
/// (lines 548, 1014), which of a CharacterArray or cobolpicx is that of Base, false (base.cbl,
/// line 1049), as in a single-byte environment. Other methods, and those of ByteArray, of which
/// there is no source, do not branch.
pub fn chararry_branch<O: Host + ?Sized>(h: &O, text: Text, name: &str, read: &[u8]) -> Result<(), O::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    if text != Text::CharacterArray {
        return Ok(());
    }
    let what = format!("{name:?} of CharacterArray");
    let whole = [("withValue", 130), ("withSpaceTerminator", 157), ("withSpaceOrNullTerminator", 185)];
    if let Some((m, line)) = whole.iter().find(|(m, _)| is(m)) {
        let asks = format!("chararry.cbl of Personal COBOL for Windows 1.1 gives the whole work to DBCSCharacterArray by {m:?} (line {line})");
        return dbcs_branch(h.dbcs_environment(), &what, &asks, &[read], true).or_else(wrong);
    }
    let by_set_value = ["withLengthValue", "setValue", "concat", "asLowercase", "asUppercase", "asSeparateLines", "trimBlanks", "description", "equalsIgnoreCasebyLengthValue"];
    if is("withByteLengthValue") {
        library_branch(h, &what, "\"withByteLengthValue\" of chararry.cbl", "isDBCSStringByteLengthValue", &[read])
    } else if is("atPut") {
        library_branch(h, &what, "\"atPut\" of chararry.cbl", "charLengthInBytes", &[read])
    } else if by_set_value.iter().any(|m| is(m)) {
        library_branch(h, &what, "\"setValue\" of chararry.cbl", "isDBCSStringLengthValue", &[read])
    } else {
        Ok(())
    }
}

/// [MF] Why a method of Base or Behavior (`of`) is not executed, with the page which falls short;
/// where the page is silent, with the decision of the registry under `policy`.
pub fn not_executed(policy: &Policy, method: &str, of: &str) -> String {
    let place = |why: &str| format!("not supported: the method {method:?} of {of} of the class library{why}");
    match method {
        "className" => decide("UOO131", policy, place(", for a class object, as Base gives the name of the class of the receiver (the source of Base in Personal COBOL for Windows 1.1), which for a class object no page tells")),
        "addSpy" | "addSpyCallback" | "removeSpy" | "removeSpyCallback" => decide("UOO040", policy, place(", as the page does not tell what a spy gets when the component sends a signal (clbase01, clbase02, clbase1s, clbase1t)")),
        "getSignalHandlers" => decide("UOO041", policy, place(", as the page does not tell which objects the handlers are which it gives back (clbase0v)")),
        "disconnectSignal" => decide("UOO042", policy, place(", as the page does not tell whether it disconnects every socket of the component which recognizes the signal (clbase0k)")),
        "removeSignalDependant" => decide("UOO043", policy, place(", as the page does not tell what the signal dependency list is (clbase1v)")),
        "duplicatesNotOK" => decide("UOO044", policy, place(", as the page does not tell which exception it raises (clbase0r)")),
        "dispatchEvent" | "doEvent" | "setEvent" | "translateEvent" | "translateEventToSignal" => place(", as the events are those of the classes of the GUI class library (P2CEVENT.CPY, clbase0l, clbase0o, clbase1y, clbase23, clbase24), which are not executed"),
        "copyContents" => decide("UOO045", policy, place(", as the page does not tell when it fails, only that it \"May return false if the objects are of different sizes\" (clbase0e)")),
        "deepCopy" | "deepfinalize" | "deepfinalizeWithDepth" | "reallydeepfinalize" => decide("UOO132", policy, place(", as the page tells of \"the elements in it\" and not what it does with an object of a class written in COBOL and the objects which it refers to (clbase0g, clbase0h, clbase0q, clbase1q)")),
        "getTraceLevel" | "setTraceLevel" => decide("UOO046", policy, place(", as the page does not tell what the trace of the run-time system writes, nor where (clbase0w, clbase1z)")),
        "registerBaseMessageFile" => place(", as the message file handler which it gives back is of a class which is not executed (clbase1u)"),
        "allClasses" | "allInstances" | "allmethods" | "immediatesubclasses" => decide("UOO047", policy, place(", as the page does not tell in which order the collection has them (clbeha01, clbeha02, clbeha03, clbeha0g)")),
        "getFileName" => decide("UOO048", policy, place(", as the page does not tell of which class the object is which it gives back (clbeha08)")),
        "GetNumberOfObjects" => decide("UOO049", policy, place(", as the page does not tell which objects count, such as those which the class library makes for itself and the class objects (clbeha09)")),
        "handlefromfilename" | "handlefromfilenameAndClassName" => decide("UOO050", policy, place(", as the page does not tell what it gives for a file which no class of the run has, nor whether it loads one (clbeha0a, clbeha0h)")),
        "newIndexedInstance" => decide("UOO051", policy, place(", as the page does not tell how a class written in COBOL reaches the indexed part of its instances (clbeha0k)")),
        _ => place(""),
    }
}

/// [MF] "whatdidntIUnderstand" of Base: "Return the message this object did not understand. This
/// should only be called for a user defined exception handler for the doesnotunderstand message
/// otherwise, you may get unpredictable results" (clbase25 of Server Express 2.0 and 4.0 SP2), as
/// a CharacterArray. `running` is the message for which Base sent "doesNotUnderstand" to a method
/// which still runs, the innermost one, if that was sent to the same object. +F, the default and
/// the only one here, folds "method names invoked by the program being compiled to lower case"
/// (optrbl of Server Express 4.0 SP2), which is what a literal gives; whether it folds the name
/// in an item, no page tells, which matters only for one with upper case letters.
pub fn not_understood(policy: &Policy, running: Option<&str>) -> Result<String, String> {
    let Some(message) = running else {
        return Err(decide("UOO052", policy, "\"whatdidntIUnderstand\" of Base is for the method \"doesNotUnderstand\" which Base sent a message to, while it runs, as otherwise \"you may get unpredictable results\" (clbase25)".into()));
    };
    if message.chars().any(|c| c.is_uppercase()) {
        return Err(decide("UOO133", policy, format!("not supported: \"whatdidntIUnderstand\" for {message:?}, which has upper case letters: OOCTRL(+F) folds the name of a method in a literal to lower case, but no page tells whether it folds that in an item")));
    }
    Ok(message.to_string())
}

/// [MF] Where a message goes which an object of `class_name` does not understand and which none of
/// the classes it inherits from has: to its `delegate`, an object which "acts as the delegate for
/// this object if the message is not understood" (clbase1x of Server Express 2.0 and 4.0 SP2), as
/// DelegateManager, "used internally by the class library", determines "whether a message should be
/// forwarded on (delegated to) another object, when the original receiver has not understood the
/// message" (cldelg00). Refused, as no page tells: a delegate beside a "doesNotUnderstand" of the
/// class's own, a message to SUPER, and delegates which lead back to one of `delegators`.
pub fn delegated<E: From<String>>(delegate: usize, has_own: bool, super_sent: bool, delegators: &[usize], name: &str, what: &str, class_name: &str) -> Result<usize, E> {
    if has_own {
        return wrong(format!(
            "not supported: {name:?} to {what} {class_name}, which has a delegate and a method \"doesNotUnderstand\" of its own, as no page tells which of them gets the message"
        ));
    }
    if super_sent {
        return wrong(format!("not supported: {name:?} to SUPER of {what} {class_name}, which has a delegate, as no page tells whether the delegate gets it"));
    }
    if delegators.contains(&delegate) {
        return wrong(format!("not supported: {name:?}, which the delegate of {what} {class_name} does not understand, comes back to an object which delegated it, as no page tells what it does then"));
    }
    Ok(delegate)
}

/// [MF] What "becomes" needs to know of the object which gets it and of its parameter.
#[derive(Clone, Copy, Default)]
pub struct Becoming {
    pub is_class: bool,
    pub is_gone: bool,
    /// "setDelegate" gave it a delegate.
    pub has_delegate: bool,
    /// The ExceptionManager registered a handler for it.
    pub has_handler: bool,
    /// It has dependents or is one (cldepn01).
    pub has_dependents: bool,
    /// A method of it is executing.
    pub is_executing: bool,
}

/// [MF] "becomes" of Base: "Change references to this object to point to lnkObject and vice
/// versa. Care should be taken when invoking this method. It is not advised to send this message
/// to a class or to send a class as a parameter" (clbase04, the same in Server Express 2.0 and
/// 4.0 SP2). The two objects swap places, so that each reference to one refers to the other;
/// what an object has besides its data and class, a delegate or exception handlers, and a
/// method of it which is executing, whose SELF and data would change under it, the page does
/// not tell of. Why it is not executed, if it is not; `other` is `None` for null.
pub fn becomes_refused(policy: &Policy, receiver: Becoming, other: Option<Becoming>, name: &str) -> Option<String> {
    let Some(other) = other else {
        return Some(decide("UOO053", policy, format!("not supported: \"becomes\" with {name}, which is null, as the page does not tell whether references to the object become null (clbase04)")));
    };
    let either = |f: fn(&Becoming) -> bool| f(&receiver) || f(&other);
    if either(|b| b.is_class) {
        return Some(decide("UOO054", policy, r#"not supported: "becomes" of a class object or with one, as "It is not advised to send this message to a class or to send a class as a parameter" (clbase04) and the page does not tell what it does then"#.to_string()));
    }
    if other.is_gone {
        return Some(format!("\"becomes\" with {name}, which refers to an object which \"finalize\" destroyed"));
    }
    if either(|b| b.has_delegate) {
        return Some(decide("UOO055", policy, "not supported: \"becomes\" of an object which has a delegate or with one, as the page does not tell whether the delegate goes with the object (clbase04)".to_string()));
    }
    if either(|b| b.has_dependents) {
        return Some(decide("UOO056", policy, "not supported: \"becomes\" of an object which has dependents or is one, or with one, as the page does not tell whether they go with the object (clbase04)".to_string()));
    }
    if either(|b| b.has_handler) {
        return Some(decide("UOO057", policy, "not supported: \"becomes\" of an object for which the ExceptionManager registered a handler or with one, as the page does not tell whether the handler goes with the object (clbase04)".to_string()));
    }
    if either(|b| b.is_executing) {
        return Some(decide("UOO058", policy, "not supported: \"becomes\" while a method of one of the objects is executing, as the page does not tell what its SELF and its data are then (clbase04)".to_string()));
    }
    None
}

/// [MF] "raiseException", which "is implemented in the Base class and is inherited by all
/// subclasses" (20.2.2 of "OO Programming with Object COBOL"), though the page of Base in the
/// class library reference does not list it (clbase00).
pub const RAISING: &[&str] = &["raiseException"];
pub const OF_BEHAVIOR: &[&str] = &[
    "allClasses", "allInstances", "allmethods", "baseClass", "basicnew", "description", "getFileName", "GetNumberOfObjects",
    "handlefromfilename", "handlefromfilenameAndClassName", "immediatesubclasses", "implements", "initializeClass",
    "initializeClassExtension", "isClass", "isimmediatesubclass", "isMetaClass", "isSubclass", "Name", "new", "newIndexedInstance",
    "respondsTo", "superclass",
];

/// [MF] The methods of the NilObject (clnill02 of the class library reference of Server Express
/// 2.0 and 4.0 SP2), whose pages are in the copy of 4.0 SP2 of Rocket Software
/// (amc.rocketsoftware.co.jp/manuals/SE40SP2).
pub const OF_NIL: &[&str] = &["asParameter", "copy", "deepCopy", "display", "equal", "finalize", "getAddress", "new", "shallowCopy", "storingObjects"];

/// [MF] A message to a null object reference, which "is always taken to refer to the
/// NilObject" (10.6.1 of "OO Programming with Object COBOL").
pub fn to_nil<H: Host>(h: &mut H, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let method = OF_NIL.iter().find(|m| m.eq_ignore_ascii_case(name)).copied();
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    match method {
        // "Return true if anObject is equal to NULL" (clnill06).
        Some("equal") => {
            let [other] = arguments else { return wrong("the method \"equal\" has one parameter".into()) };
            if !h.is_object(other) {
                return wrong(format!("the method \"equal\" compares with an object, but {} is not an object reference", h.name_of(other)));
            }
            let is_null = h.object_in(other)?.is_none();
            h.give_boolean("equal", is_null, "PIC 99 COMP-5")?;
        }
        // "Return NULL" (clnill03, clnill04, clnill0a); "Cannot finalize this class. Return
        // Null" (clnill07).
        Some(m @ ("shallowCopy" | "copy" | "deepCopy" | "finalize")) => {
            no_arguments(m)?;
            h.give_object(m, None)?;
        }
        // "Return NULL" in PIC 9(9) COMP-5 (clnill01).
        Some("asParameter") => {
            no_arguments("asParameter")?;
            h.give_null_parameter("asParameter")?;
        }
        // "Return NULL" in a POINTER (clnill08).
        Some("getAddress") => {
            no_arguments("getAddress")?;
            h.give_null_address("getAddress")?;
        }
        // "Display "nil" on the screen" (clnill05), without ending the line, as "display" of
        // Base does.
        Some("display") => {
            no_arguments("display")?;
            if let Some(Given { name: to, .. }) = h.returning() {
                return wrong(format!("the method \"display\" gives nothing back, but INVOKE has {to} after RETURNING"));
            }
            h.write_out(b"nil")?;
        }
        // "Raise an exception as there can be no instances of NULL" (clnill09).
        Some("new") => return raised("\"new\" of the NilObject, as \"there can be no instances of NULL\" (clnill09)".into()),
        Some("storingObjects") => {
            return wrong(decide("UOO059", h.unspecified(), "not supported: \"storingObjects\" of the NilObject, as its page (clnill0b) does not tell what it gives back".into()));
        }
        Some(_) => unreachable!("all methods of the NilObject are above"),
        // What the NilObject has of Behavior and Base, the reference does not tell.
        None if OF_BASE.iter().chain(OF_BEHAVIOR).any(|m| m.eq_ignore_ascii_case(name)) => {
            return wrong(decide("UOO060", h.unspecified(), format!("not supported: {name:?} to the NilObject, which a null object reference refers to, as the class library reference does not tell what it does with methods of Base and Behavior")));
        }
        // "Should you accidentally send a message to the NilObject it will raise a
        // "doesNotUnderstand" exception" (10.6.1).
        None => return wrong(format!("the NilObject, which a null object reference refers to, does not understand {name:?}, so Base stops the run")),
    }
    Ok(())
}

/// [MF] What a message to the class library leaves to the interpreter or the compiled program:
/// the classes and objects whose methods execute methods written in COBOL, or keep addresses.
pub enum Left {
    /// "new" of Callback, or of entryCallback.
    Callbacks { is_callback: bool },
    ExceptionManager,
    /// A message to a SortedCollection, which can sort with a method written in COBOL.
    Sorted,
    /// A message to a Callback or entryCallback.
    Callback,
    /// These objects get "finalize" in this order, as a class written in COBOL can have a method
    /// of it: those which "removeFirstandFinalize" or "removeLastandFinalize" removed, or
    /// (`removed` false) the elements and the collection of "deepFinalizeWithDepth", which still
    /// holds them while they get it, as collectn.cbl of Personal COBOL 1.1 has it.
    Finalize { elements: Vec<usize>, removed: bool },
    /// "asSortedCollection" and the like made this SortedCollection, which gets these elements
    /// by its sort method, as "addAll" would add them.
    Sort { collection: usize, elements: Vec<usize> },
    /// An iterator method, which passes the elements to the method of a Callback.
    Iterate(Iteration),
    /// "quitIteration" of this collection (clcoll0v).
    QuitIteration,
    /// A method of Dependent, which the interpreter or compiled program executes as for an
    /// object written in COBOL, as dependnt.cbl of Personal COBOL 1.1 has it (see [`Dependents`]).
    Dependent(&'static str),
}

/// [MF] What fails when [`Left::Finalize`] sends "finalize" to an object which "finalize"
/// destroyed (`what` names it): of "removeFirstandFinalize" and the like if `removed`, else of
/// "deepFinalizeWithDepth".
pub fn finalize_gone(what: &str, removed: bool) -> String {
    match removed {
        true => format!("a collection sends \"finalize\" to {what}, an element which it removed, which \"finalize\" destroyed (dynarray.cbl of Personal COBOL 1.1)"),
        false => format!("\"deepFinalizeWithDepth\" sends \"finalize\" to {what}, which \"finalize\" destroyed before (collectn.cbl of Personal COBOL 1.1)"),
    }
}

/// [MF] What fails when [`Left::Finalize`] sends "finalize" to an object whose method of it has
/// parameters, see [`finalize_gone`].
pub fn finalize_parameters(what: &str, removed: bool) -> String {
    match removed {
        true => format!("the method \"finalize\" of {what} has parameters, but a collection sends it without arguments to an element which it removed (dynarray.cbl of Personal COBOL 1.1)"),
        false => format!("the method \"finalize\" of {what} has parameters, but \"deepFinalizeWithDepth\" sends it without arguments (collectn.cbl of Personal COBOL 1.1)"),
    }
}

/// [MF] Why "finalize" is not sent to a class object which "removeFirstandFinalize" or
/// "removeLastandFinalize" removed (`what` names it).
pub fn finalize_class_refused(what: &str) -> String {
    format!("not supported: a collection which sends \"finalize\" to {what}, a class object which it removed (dynarray.cbl of Personal COBOL 1.1), as no page tells what \"finalize\" does to a class object")
}

/// [MF] "Remove and destroy the first aNumber of elements. Raise an exception if there are fewer
/// than aNumber of elements" (cldyar0r), "the last" (cldyar0s), the same in Server Express 2.0
/// and 4.0 SP2, of an OrderedCollection or a SortedCollection, whose superclass is
/// dynamicArrayedCollection (clordc00, clsrtd00). How they destroy them the pages do not tell;
/// dynarray.cbl of Personal COBOL for Windows 1.1 (1996) sends "finalize" to each element of a
/// collection of objects, from the first or from the last, before it removes it, and none to
/// those of a collection "ofValues". Here the elements are removed at first, and the collection
/// gets no messages until all of them have had "finalize".
fn remove_and_finalize<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<Option<Left>, H::Error> {
    let Some(Library::Ordered { mut elements, capacity, values, sorted }) = h.library(object).cloned() else { unreachable!("it is an OrderedCollection") };
    let which = if sorted.is_some() { "a SortedCollection" } else { "an OrderedCollection" };
    // (clsrtd03)
    if sorted.as_ref().is_some_and(|s| s.is_unsorted) {
        return wrong(decide("UOO001", h.unspecified(), format!("{name:?} of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)")));
    }
    let [n] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
    if let Some(Given { name: to, .. }) = h.returning() {
        return wrong(format!("the method {name:?} gives nothing back, but INVOKE has {to} after RETURNING"));
    }
    let n = h.size_in(name, n)?;
    let len = elements.len();
    if n > len {
        return raised(format!("{name:?} of {n} elements of {which} which has {len}"));
    }
    let removed: Vec<usize> = match name.eq_ignore_ascii_case("removeFirstandFinalize") {
        true => elements.drain(..n).collect(),
        false => elements.drain(len - n..).rev().collect(),
    };
    h.set_library(object, Library::Ordered { elements, capacity, values, sorted });
    Ok(match values {
        Some(_) => None,
        None => Some(Left::Finalize { elements: removed, removed: true }),
    })
}

/// [MF] The class object of a class of the class library: CharacterArray, ByteArray, Dictionary,
/// IdentityDictionary, Association, Bag, Array, OrderedCollection, ValueSet, IdentitySet and the
/// others of [`library_class`], made when it is first needed.
pub fn class_object<H: Make>(h: &mut H, class: &str) -> Result<usize, H::Error> {
    let Some(library) = library_class(class) else {
        if let Some(why) = refused_class(class) {
            return wrong(why);
        }
        return wrong(format!("not supported: the class object of {class:?}, which is not a class of this run: of the class library only {LIBRARY_CLASSES} are"));
    };
    let is_it = |o: usize| match (h.library(o), &library) {
        (Some(Library::Class(c)), Library::Class(d)) => c == d,
        (Some(Library::Intrinsic(s)), Library::Intrinsic(t)) => s == t && h.is_class(o),
        (Some(Library::Names { system: true, .. }), Library::Names { system: true, .. }) => true,
        _ => false,
    };
    match (0..h.count()).find(|&o| is_it(o)) {
        Some(o) => Ok(o),
        None => Ok(h.new_library(library, true)),
    }
}

/// [MF] A message to a class of the class library, by its name or its class object.
pub fn to_library_class<H: Host>(h: &mut H, class: &str, arguments: &[H::Arg], name: &str) -> Result<Option<Left>, H::Error> {
    dependents_copied(h, None, arguments, name)?;
    if let Some(left) = with_all(h, class, arguments, name)? {
        return Ok(left);
    }
    match class {
        CHARACTER_ARRAY => to_texts(h, Text::CharacterArray, arguments, name)?,
        BYTE_ARRAY => to_texts(h, Text::ByteArray, arguments, name)?,
        FILENAME => to_filenames(h, arguments, name)?,
        EVENT => to_events(h, arguments, name)?,
        MESSAGE_FILE_HANDLER => {
            return wrong(format!(
                "not supported: {name:?} of MessageFileHandler, which \"will register National Language files, allowing messages to be retrieved from them\" (clmsgf00): \"getMessage\" reads them in the format .lng, which no page describes (clmsgf04; opfwex tells only that mfmsg makes one of a file .err), and without it a MessageFileHandler only holds names, which \"getLanguageLibrary\" and \"getLanguageFilename\" give back in objects of a class which no page tells (clmsgf03, clmsgf05)"
            ));
        }
        DBCS_ARRAY => return wrong(dbcs_array_refused(name, h.dbcs_environment())),
        DICTIONARY | IDENTITY_DICTIONARY => to_dictionaries(h, class == IDENTITY_DICTIONARY, arguments, name)?,
        SYSTEM_DICTIONARY => {
            let system = class_object(h, SYSTEM_DICTIONARY)?;
            to_names(h, system, arguments, name)?
        }
        SYMBOL_TABLE => to_symbol_tables(h, arguments, name)?,
        VALUE_SET | IDENTITY_SET => to_sets(h, class == IDENTITY_SET, arguments, name)?,
        BAG => to_bags(h, arguments, name)?,
        ARRAY => to_sequences(h, ARRAY, arguments, name)?,
        ORDERED => to_sequences(h, ORDERED, arguments, name)?,
        SORTED => to_sequences(h, SORTED, arguments, name)?,
        ASSOCIATION => to_associations(h, None, arguments, name)?,
        CALLBACK | ENTRY_CALLBACK => return Ok(Some(Left::Callbacks { is_callback: class == CALLBACK })),
        EXCEPTION_MANAGER => return Ok(Some(Left::ExceptionManager)),
        _ => match library_class(class) {
            Some(Library::Intrinsic(t)) => to_intrinsic_class(h, t, arguments, name)?,
            Some(Library::Association { key, data }) => to_associations(h, Some((key, data)), arguments, name)?,
            _ => {
                let other = || format!("there is no class {class:?} in this run: of the class library only Base, Behavior, {LIBRARY_CLASSES} are executed");
                return wrong(refused_class(class).unwrap_or_else(other));
            }
        },
    }
    Ok(None)
}

/// [MF] A message to an object of the class library.
pub fn to_library<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<Option<Left>, H::Error> {
    let library = h.library(object).expect("it is one of the class library");
    // The collections, CharacterArray, ByteArray, Callback and entryCallback inherit from
    // Dependent (clcoll00, clarry00, clentr00), whose methods none of them has of its own.
    if let Some(method) = dependent_method(name).filter(|_| library.is_dependent()) {
        return Ok(Some(Left::Dependent(method)));
    }
    dependents_copied(h, Some(object), arguments, name)?;
    if h.is_finalizing(object) {
        return wrong(format!("not supported: {name:?} of a collection while it sends \"finalize\" to the elements which \"removeFirstandFinalize\" or \"removeLastandFinalize\" removes, as here it removed them all at first, but dynarray.cbl of Personal COBOL 1.1 removes each after its \"finalize\""));
    }
    if let Some(it) = iteration(h, object, arguments, name)? {
        return Ok(Some(Left::Iterate(it)));
    }
    if quits_iteration(h, object, arguments, name)? {
        return Ok(Some(Left::QuitIteration));
    }
    if let Some(left) = whole(h, object, arguments, name)? {
        return Ok(left);
    }
    let is_finalize = ["removeFirstandFinalize", "removeLastandFinalize"].iter().any(|m| m.eq_ignore_ascii_case(name));
    match h.library(object).expect("it is one of the class library") {
        Library::Ordered { .. } if is_finalize => return remove_and_finalize(h, object, arguments, name),
        Library::Characters(..) => to_character_array(h, object, arguments, name)?,
        Library::Undefined(..) => to_undefined(h, object, arguments, name)?,
        Library::Filename(_) => to_filename(h, object, arguments, name)?,
        Library::Event { .. } => to_event(h, object, arguments, name)?,
        Library::Class(c) => {
            let c = *c;
            return to_library_class(h, c, arguments, name);
        }
        Library::Intrinsic(t) => {
            let t = *t;
            to_intrinsic_class(h, t, arguments, name)?
        }
        Library::Association { key, data } => {
            let templates = (*key, *data);
            to_associations(h, Some(templates), arguments, name)?
        }
        Library::Pair { .. } => to_association(h, object, arguments, name)?,
        // An instance of an intrinsic class: the elements of collections of values are given back
        // as data, and so are not sent messages.
        Library::Value(t, bytes) => {
            let (t, bytes) = (*t, bytes.clone());
            to_intrinsic_data(h, t, &bytes, Holder::Object(object), arguments, name)?
        }
        Library::Dictionary { .. } => to_dictionary(h, object, arguments, name)?,
        Library::Associations { .. } => to_association_dictionary(h, object, arguments, name)?,
        Library::Names { .. } => to_names(h, object, arguments, name)?,
        Library::Set { .. } => to_set(h, object, arguments, name)?,
        Library::Bag { .. } => to_bag(h, object, arguments, name)?,
        Library::Array { .. } => to_array(h, object, arguments, name)?,
        Library::Ordered { sorted: Some(_), .. } => return Ok(Some(Left::Sorted)),
        Library::Ordered { sorted: None, .. } => to_ordered(h, object, arguments, name)?,
        Library::Callback { .. } | Library::EntryCallback { .. } => return Ok(Some(Left::Callback)),
    }
    Ok(None)
}

/// [MF] A message to the class CharacterArray or ByteArray: those which make one with
/// characters which the program gives, and "new" and "withLength", which make one whose
/// "contents are undefined" (clchar14, clchar1e, clbyar1d, and clbyar13 of the copy of
/// Server Express 4.0 SP2, which has the pages of ByteArray which those of 2.0 and 1.0 lack).
pub fn to_texts<H: Host>(h: &mut H, text: Text, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let characters = if is("withValue") {
        // "Returns an instance of CharacterArray with the value of null-terminated string
        // lnkString" (clchar1g; clbyar1f of Server Express 4.0 SP2 says the same of ByteArray).
        let [value] = arguments else { return wrong("the method \"withValue\" has one parameter".into()) };
        let bytes = h.bytes_of(value)?;
        let Some(end) = bytes.iter().position(|&b| b == 0) else {
            return wrong(format!("the method \"withValue\" takes a string which ends with a null, but {} has none", h.name_of(value)));
        };
        bytes[..end].to_vec()
    } else if is("withSpaceOrNullTerminator") {
        // "with the value of null or space-terminated string lnkString" (clchar1i; clbyar1h of
        // Server Express 4.0 SP2).
        let [value] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        let bytes = h.bytes_of(value)?;
        let Some(end) = bytes.iter().position(|&b| b == 0 || b == b' ') else {
            return wrong(format!("the method {name:?} takes a string which ends with a null or a space, but {} has none", h.name_of(value)));
        };
        bytes[..end].to_vec()
    } else if is("withLengthValue") || is("withByteLengthValue") {
        // "Returns a new CharacterArray instance of length lnkSize and value lnkValue.
        // Although lnkValue here is specified as PIC X, you can pass in a string of any
        // length. Specify lnkSize in bytes" (clchar1f), which the pages of
        // "withByteLengthValue" say too (clchar1h, clbyar1e, clbyar1g).
        let [size, value] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
        let size = h.size_in(name, size)?;
        let bytes = h.bytes_of(value)?;
        if size > bytes.len() {
            return wrong(format!("not supported: {name:?} with {size} bytes of {}, which has {}: what is after it is not read", h.name_of(value), bytes.len()));
        }
        bytes[..size].to_vec()
    } else if is("fromBuffer") {
        // "The length of the data is calculated by searching backwards from the end of the
        // buffer and finding the last non-space and non-null character. Specify the buffer
        // size in bytes in lnkSize" (clchar0n; clbyar0m of Server Express 4.0 SP2).
        let [size, value] = arguments else { return wrong("the method \"fromBuffer\" has two parameters".into()) };
        let size = h.size_in("fromBuffer", size)?;
        let bytes = h.bytes_of(value)?;
        if size > bytes.len() {
            return wrong(format!("not supported: \"fromBuffer\" with {size} bytes of {}, which has {}: what is after it is not read", h.name_of(value), bytes.len()));
        }
        let end = bytes[..size].iter().rposition(|&b| b != b' ' && b != 0).map_or(0, |i| i + 1);
        bytes[..end].to_vec()
    } else if is("withAll") {
        // "Returns a new instance with the same size and value as CharacterArray instance
        // lnkObject" (clchar1d; clbyar1c of Server Express 1.0).
        let [other] = arguments else { return wrong("the method \"withAll\" has one parameter".into()) };
        string_of(h, "withAll", text, other)?
    } else if is("ofReferences") {
        // "Raises an exception as "ofReferences" is not a valid message for CharacterArray"
        // (clchar15, clbyar14).
        return raised(format!("\"ofReferences\" is not a valid message for {}", text.name()));
    } else if is("new") || is("withLength") {
        // "Returns a new CharacterArray instance of length lnkSize. The contents are
        // undefined. Specify lnkSize in bytes" (clchar14, clchar1e; clbyar13, clbyar1d of
        // Server Express 4.0 SP2 say the same of ByteArray).
        let [size] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        let size = h.size_in(name, size)?;
        let made = h.new_library(Library::Undefined(size, text), false);
        return h.give_object(name, Some(made));
    } else if is("withSpaceTerminator") && text == Text::CharacterArray {
        // Its page tells of a "null-terminated string" (clchar1j), its name of a space:
        // chararry.cbl of Personal COBOL for Windows 1.1 (1996) takes the characters before the
        // first space.
        let [value] = arguments else { return wrong("the method \"withSpaceTerminator\" has one parameter".into()) };
        let bytes = h.bytes_of(value)?;
        let Some(end) = bytes.iter().position(|&b| b == b' ') else {
            return wrong(format!("the method \"withSpaceTerminator\" takes a string which ends with a space, but {} has none", h.name_of(value)));
        };
        bytes[..end].to_vec()
    } else if is("withSpaceTerminator") {
        return wrong(
            "not supported: \"withSpaceTerminator\" of ByteArray, whose name tells of a space at the end, but whose page tells of a null-terminated string (clbyar1i), and no source of ByteArray tells which"
                .into(),
        );
    } else if is("ofValues") && text == Text::CharacterArray {
        // "Overrides the superclass method ofValues to enforce that the template is CobolPICX. In
        // fact the parameter lnkTemplate is not used" (clchar16): chararry.cbl gives what "new"
        // gives for the size.
        let [template, size] = arguments else { return wrong("the method \"ofValues\" has two parameters".into()) };
        if !h.is_object(template) {
            return wrong(format!("the method \"ofValues\" takes a template, an object reference, first, but {} is not one", h.name_of(template)));
        }
        let size = h.size_in(name, size)?;
        let made = h.new_library(Library::Undefined(size, text), false);
        return h.give_object(name, Some(made));
    } else if is("ofValues") {
        return wrong(
            "not supported: \"ofValues\" of ByteArray, as its page tells only that the template is not used (clbyar15), not what it makes, and no source of ByteArray tells it".into(),
        );
    } else if let Some(why) = refused_text_method(text, name) {
        return wrong(why);
    } else {
        return wrong(format!("not supported: the method {name:?} of the class {} of the class library", text.name()));
    };
    chararry_branch(h, text, name, &characters)?;
    let made = h.new_library(Library::Characters(characters, text), false);
    h.give_object(name, Some(made))
}

/// [MF] Why a method of CharacterArray which only the copy of Server Express 4.0 SP2 has, of the
/// class or of an instance (clchar0d, clcharzz), is not executed, if it is one: those of
/// double-byte environments, as dbcspicx and DBCSCharacterArray are not; Unicode, the OEM
/// character set and resources, which its pages do not define; and "initializeClassExtension",
/// whose page holds the texts of other methods (clchar1v). Of ByteArray the pages have none of them.
pub fn refused_text_method(text: Text, name: &str) -> Option<String> {
    if text != Text::CharacterArray {
        return None;
    }
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let dbcs = [("getDBCSClass", "clchar1k, clchar1l"), ("getSBCSClass", "clchar1m, clchar1n"), ("asDBKatakana", "clchar1o"), ("asDoubleByte", "clchar1p"), ("asHiragana", "clchar1q"), ("asSBKatakana", "clchar1r"), ("asSingleByte", "clchar1s")];
    if let Some((m, pages)) = dbcs.iter().find(|(m, _)| is(m)) {
        return Some(format!(
            "not supported: {m:?} of CharacterArray, a method of double-byte environments ({pages}), as no page tells what makes a run one (cldbar00, clbase14, lhdbcs01, lhedbc01)"
        ));
    }
    if is("charLengthInBytes") {
        // "Return 2 if lnkChar is a Double-Byte character, 1 if lnkChar is a Single-Byte
        // character" (clchar0c): which characters are double-byte depends on the code page.
        return Some("not supported: \"charLengthInBytes\" of CharacterArray, as which characters are double-byte depends on a code page, which no page names (clchar0c)".into());
    }
    let why = if is("AsUnicode") {
        "\"AsUnicode\" of CharacterArray, which \"Returns a unicode string\" (clchar1t), as no page tells its encoding nor its class"
    } else if is("ToOEM") || is("ToOEMInLine") {
        "the methods \"ToOEM\" and \"ToOEMInLine\" of CharacterArray, which translate into \"the OEM-defined character set\" (clchar1w, clchar1x), as no page tells which one that is"
    } else if is("fromResource") {
        "\"fromResource\" of CharacterArray, which loads a string \"from a resource\" of a module (clchar1u), as no page tells what a resource is on this system"
    } else if is("initializeClassExtension") {
        "\"initializeClassExtension\" of CharacterArray, whose page holds the texts of other methods (clchar1v)"
    } else {
        return None;
    };
    Some(format!("not supported: {why}"))
}

/// [MF] The characters which a comparison of a CharacterArray or ByteArray compares with: those of
/// the object an argument refers to, which chararry.cbl of Personal COBOL for Windows 1.1 (1996)
/// gets by "sizeInBytes" and "getValue", which a CharacterArray, a ByteArray and an instance of
/// cobolpicx have (picx.cbl, intrnsic.cbl).
pub fn compared_with<O: Objects + ?Sized>(h: &O, method: &str, argument: &O::Arg) -> Result<Vec<u8>, O::Error> {
    if !h.is_object(argument) {
        return wrong(format!("the method {method:?} takes a CharacterArray or a ByteArray, but {} is not an object reference", h.name_of(argument)));
    }
    match h.object_in(argument)?.filter(|&o| !h.is_gone(o)).and_then(|o| h.library(o)) {
        Some(Library::Characters(c, _)) => Ok(c.clone()),
        Some(Library::Value(t, bytes)) if t.intrinsic == Intrinsic::PicX => Ok(bytes.clone()),
        Some(Library::Undefined(_, t)) => wrong(decide("UOO036", h.unspecified(), format!("not supported: {method:?} with {}, {} whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)", h.name_of(argument), t.a()))),
        _ => wrong(format!("not supported: {method:?} with {}, which does not refer to a CharacterArray, a ByteArray or an instance of cobolpicx", h.name_of(argument))),
    }
}

/// [MF] The characters of the CharacterArray or ByteArray which an argument refers to, of the
/// same class as the one which gets the message: what a method does with one of the other,
/// the pages do not tell, but of COBOLPicX for "concat" (clchar0f, clbyar0e), which is not
/// executed.
pub fn string_of<O: Objects + ?Sized>(h: &O, method: &str, text: Text, argument: &O::Arg) -> Result<Vec<u8>, O::Error> {
    if !h.is_object(argument) {
        return wrong(format!("the method {method:?} takes {}, but {} is not an object reference", text.a(), h.name_of(argument)));
    }
    match h.object_in(argument)?.filter(|&o| !h.is_gone(o)).and_then(|o| h.library(o)) {
        Some(Library::Characters(c, t)) if *t == text => Ok(c.clone()),
        Some(Library::Undefined(_, t)) if *t == text => wrong(decide("UOO036", h.unspecified(), format!("not supported: {method:?} with {}, {} whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)", h.name_of(argument), text.a()))),
        _ => wrong(format!("not supported: {method:?} with {}, which does not refer to {}", h.name_of(argument), text.a())),
    }
}

/// [MF] A comparison by order of a CharacterArray or ByteArray, if `name` is one: None for
/// "compareTo", which gives -1, 0 or 1, else the orders for which it gives true.
fn compared(name: &str) -> Option<Option<&'static [std::cmp::Ordering]>> {
    use std::cmp::Ordering::{Equal, Greater, Less};
    let all: [(&str, Option<&'static [std::cmp::Ordering]>); 7] = [
        ("compareTo", None),
        ("greaterThan", Some(&[Greater])),
        ("lessThan", Some(&[Less])),
        ("greaterThanOrEqual", Some(&[Greater, Equal])),
        ("lessThanOrEqual", Some(&[Less, Equal])),
        ("GreaterThanbyLengthValue", Some(&[Greater])),
        ("lessThanbyLengthValue", Some(&[Less])),
    ];
    all.iter().find(|(m, _)| m.eq_ignore_ascii_case(name)).map(|(_, w)| *w)
}

/// [MF] The data of "compareLength" and "compareValue" of the methods "...byLengthValue" of
/// CharacterArray and ByteArray: the first compareLength bytes, at least one ("occurs 1 to
/// maxnumberbytes" in chararry.cbl).
fn by_length_value<H: Host>(h: &H, method: &str, arguments: &[H::Arg]) -> Result<Vec<u8>, H::Error> {
    let [length, value] = arguments else { return wrong(format!("the method {method:?} has two parameters")) };
    let n = h.size_in(method, length)?;
    let given = h.bytes_of(value)?;
    if given.len() < n {
        return wrong(format!("{method:?} reads {n} bytes of {}, which has {}, so it would read past its end", h.name_of(value), given.len()));
    }
    if n == 0 {
        return wrong(format!("not supported: {method:?} with the length 0, as the data it compares with has at least one byte"));
    }
    Ok(given[..n].to_vec())
}

/// [MF] "equalsIgnoreCase" of CharacterArray and ByteArray (clchar0m, clbyar0l): chararry.cbl
/// compares both in upper case as alphanumeric items, the shorter with spaces after it. Of
/// ByteArray, of which there is no source, picx.cbl of cobolpicx, which "provides the same
/// functionality as ByteArray" (clbyar00), gives false for strings of other lengths: where the two
/// differ, it is not executed.
fn equal_ignoring_case(policy: &Policy, text: Text, method: &str, x: &[u8], y: &[u8]) -> Result<bool, String> {
    let which = text.a();
    let (x, y) = (folded(policy, x, true, method, &which)?, folded(policy, y, true, method, &which)?);
    let is_equal = compare_characters(&x, &y) == std::cmp::Ordering::Equal;
    if is_equal && x.len() != y.len() && text == Text::ByteArray {
        return wrong(format!(
            "not supported: {method:?} of ByteArrays of {} and {} bytes which differ only by spaces at the end, as chararry.cbl gives true then and picx.cbl, of cobolpicx, which \"provides the same functionality as ByteArray\" (clbyar00), false",
            x.len(),
            y.len()
        ));
    }
    Ok(is_equal)
}

/// [MF] A message to a CharacterArray or ByteArray. Of its methods and those it inherits
/// (clchar00, clbyar00), only these are executed, as their pages tell them and, where they are
/// silent, chararry.cbl of Personal COBOL for Windows 1.1 (1996), the source of CharacterArray.
/// Of ByteArray there is no source: what chararry.cbl tells is executed for it too where picx.cbl,
/// of cobolpicx, which "provides the same functionality as ByteArray" (clbyar00), does the same.
pub fn to_character_array<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let Some(Library::Characters(characters, text)) = h.library(object).cloned() else { unreachable!("it is a CharacterArray or ByteArray") };
    let which = text.a();
    let returning = h.returning();
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let nothing_back = |m: &str| -> Result<(), H::Error> { match &returning {
        Some(Given { name: to, .. }) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    } };
    let one = |m: &str| -> Result<&H::Arg, H::Error> { match arguments {
        [a] => Ok(a),
        _ => wrong(format!("the method {m:?} has one parameter")),
    } };
    // An index from 1 to the size, or else the exception of "atPut" (clchar0b, clbyar0b) or
    // of "at" (clarry01).
    let at = |h: &H, m: &str, a: &H::Arg| -> Result<usize, H::Error> {
        let i = h.index_in(m, a)?;
        match usize::try_from(i) {
            Ok(i) if (1..=characters.len()).contains(&i) => Ok(i - 1),
            _ => raised(format!("{} is {i}, which is outside the bounds of {which}, 1 to {}, for {m:?}", h.name_of(a), characters.len())),
        }
    };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    // A new one of the same class with these characters.
    let mut made: Option<Vec<u8>> = None;
    if is("display") {
        // "Display the value of this instance" (clchar0k, clbyar0j).
        no_arguments("display")?;
        nothing_back("display")?;
        h.write_out(&characters)?;
    } else if is("equal") || is("equalsIgnoreCase") {
        // "Returns true (1) if anotherstring is equal to this instance else returns false
        // (0)" (clchar0l, clbyar0k); "ignoring case of characters" (clchar0m, clbyar0l). Strings
        // of other lengths chararry.cbl compares as alphanumeric items, the shorter with spaces
        // after it, as picx.cbl does for "equal"; for "equalsIgnoreCase" see
        // `equal_ignoring_case`.
        let other = one(name)?;
        let others = string_of(h, name, text, other)?;
        let is_equal = match is("equal") {
            true => compare_characters(&characters, &others) == std::cmp::Ordering::Equal,
            false => equal_ignoring_case(h.unspecified(), text, name, &characters, &others)?,
        };
        h.give_boolean(name, is_equal, "PIC 99 COMP-5")?;
    } else if is("equalsIgnoreCasebyLengthValue") {
        // "Return true (1) if the value indicated by compareValue and compareLength is equal to
        // the value of this instance, ignoring case" (clchar17, clbyar16): chararry.cbl makes a
        // CharacterArray of them and sends "equalsIgnoreCase".
        let others = by_length_value(h, name, arguments)?;
        chararry_branch(h, text, name, &others)?;
        let is_equal = equal_ignoring_case(h.unspecified(), text, name, &characters, &others)?;
        h.give_boolean(name, is_equal, "PIC 99 COMP-5")?;
    } else if let Some(wanted) = compared(name) {
        // "Return 1 if this instance is greater than anArray. Return -1 if this instance is less
        // than anArray. Return 0 if this instance is equal to anArray" (clchar0e, clbyar0d); true
        // (1) or false (0) of "greaterThan", "lessThan" (clchar0s, clchar0z, clbyar0r, clbyar0y),
        // "greaterThanOrEqual", "lessThanOrEqual" (clchar0t, clchar10, clbyar0s, clbyar0z) and of
        // "the first compareLength bytes of compareValue" (clchar0v, clchar11, clbyar0u,
        // clbyar10). The pages do not tell the order: chararry.cbl compares the characters as
        // alphanumeric items, the shorter with spaces after it, and picx.cbl, of cobolpicx,
        // which "provides the same functionality as ByteArray" (clbyar00), does the same.
        let by_length = name.to_ascii_lowercase().ends_with("bylengthvalue");
        let others = match by_length {
            true => by_length_value(h, name, arguments)?,
            false => compared_with(h, name, one(name)?)?,
        };
        let order = compare_characters(&characters, &others);
        match wanted {
            None => h.give_integer(name, order as i32)?,
            Some(wanted) => h.give_boolean(name, wanted.contains(&order), "PIC 99 COMP-5")?,
        }
    } else if is("hash") {
        // "Returns the hash value of this instance, calculated from its contents" (clchar0x,
        // clbyar0w): by chararry.cbl, and picx.cbl alike, from its last character which is not a
        // space back to the first, 47 times what it has so far and the character, without its
        // sign (see `hash_of`).
        no_arguments(name)?;
        match hash_of(Template { intrinsic: Intrinsic::PicX, size: characters.len() }, &characters, h.is_little_endian()) {
            Some(value) => h.give_integer(name, value)?,
            None => return wrong(decide("UOO064", h.unspecified(), format!("not supported: \"hash\" of {which} whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then"))),
        }
    } else if is("description") && text == Text::CharacterArray {
        // "Returns a string containing a description of this string" (clchar0j): chararry.cbl
        // gives a new one of its characters between quotation marks.
        no_arguments(name)?;
        made = Some([&b"\""[..], &characters, b"\""].concat());
    } else if is("description") {
        return wrong(decide("UOO065", h.unspecified(), "not supported: \"description\" of a ByteArray, as its page does not tell it (clbyar0i), and no source of ByteArray does: chararry.cbl gives a string of the class of the receiver, picx.cbl a CharacterArray".into()));
    } else if is("asHEX") {
        // "Assumes contents of this instance are hexadecimal numbers and returns as a PIC 9(9)
        // COMP-5" (clchar04, clbyar04; cldbar06 of DBCSCharacterArray: "the comp5 equivalent"),
        // the same in Server Express 2.0 and 4.0 SP2: of other contents, and of more digits
        // than PIC 9(9) COMP-5 holds, the pages do not tell.
        no_arguments("asHEX")?;
        let digits = std::str::from_utf8(&characters).ok().filter(|d| (1..=8).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_hexdigit()));
        let Some(digits) = digits else {
            return wrong(decide("UOO066", h.unspecified(), format!(
                "not supported: \"asHEX\" of {which} which does not hold one to eight hexadecimal digits, as its page does not tell what it gives back then"
            )));
        };
        let value = u32::from_str_radix(digits, 16).expect("hexadecimal digits");
        h.give_word("asHEX", value)?;
    } else if is("isCompatible") {
        // "Returns true (1) if this collection and aCollection are compatible ... An exception
        // will be raised if the collections are incompatible" (clchar0y, clbyar0x): chararry.cbl
        // gives what "containsCharacters" gives, true, whatever aCollection is. Of ByteArray,
        // which has no source, one of the same class is; which others are, the pages do not tell.
        let other = one("isCompatible")?;
        let object = object_of(h, "isCompatible", other)?;
        let same = matches!(object.and_then(|o| h.library(o)), Some(Library::Characters(_, t)) if *t == text);
        if text == Text::ByteArray && !same {
            return wrong(decide("UOO067", h.unspecified(), format!("not supported: \"isCompatible\" of {which} with {}, which is not {which}, as the pages do not tell which collections are compatible", h.name_of(other))));
        }
        h.give_boolean("isCompatible", true, "PIC 99 COMP-5")?;
    } else if is("getAddress") {
        return wrong(format!(
            "not supported: \"getAddress\" of {which}, which gives \"the address of the value in this instance\" ({}), as the characters of objects of the class library are not in storage of the run which a pointer addresses",
            if text == Text::CharacterArray { "clchar0o" } else { "clbyar0n" }
        ));
    } else if is("getValueWithSizeAtPosition") {
        return wrong(decide("UOO068", h.unspecified(), format!(
            "not supported: \"getValueWithSizeAtPosition\" of {which}, as its page does not tell whether the position lnkOffset counts from 0 or from 1 ({}), the same in Server Express 2.0, and chararry.cbl of Personal COBOL for Windows 1.1 has no such method",
            if text == Text::CharacterArray { "clchar0w" } else { "clbyar0v" }
        )));
    } else if is("getValue") {
        // "Returns the value of this instance into buffer lnkString", which has to be "long
        // enough to hold the value of this instance" (clchar0p, clbyar0o).
        no_arguments("getValue")?;
        h.give_bytes("getValue", &characters)?;
    } else if is("getValueZ") || is("asParameter") {
        // "Returns the value of this string as a null-terminated string", with "one extra
        // byte for the null byte" (clchar0r, clchar07, clbyar0q, clbyar07).
        no_arguments(name)?;
        let mut z = characters.clone();
        z.push(0);
        h.give_bytes(name, &z)?;
    } else if is("getValueWithSize") {
        // "Returns the first lnksize bytes of this instance into buffer lnkString"
        // (clchar0q, clbyar0p).
        let size = one(name)?;
        let size = h.size_in(name, size)?;
        if size > characters.len() {
            return wrong(decide("UOO069", h.unspecified(), format!("not supported: \"getValueWithSize\" of {size} bytes of {which} of {}, as the class library reference does not tell what it gives after them", characters.len())));
        }
        h.give_bytes(name, &characters[..size])?;
    } else if is("setValue") {
        // "Set the value of this instance to lnkString. This method reads the same number
        // of bytes from lnkstring as the current size of this CharacterArray instance"
        // (clchar19, clbyar18).
        let value = one("setValue")?;
        let bytes = h.bytes_of(value)?;
        if bytes.len() < characters.len() {
            return wrong(format!("not supported: \"setValue\" reads {} characters from {}, which has {}: what is after it is not read", characters.len(), h.name_of(value), bytes.len()));
        }
        chararry_branch(h, text, name, &bytes[..characters.len()])?;
        h.set_library(object, Library::Characters(bytes[..characters.len()].to_vec(), text));
    } else if is("moveValue") || is("resetValue") {
        // "Move the contents of lnkString to this instance. If lnkString is longer than this
        // string, the contents are truncated. If it is shorter, then the remaining space in
        // this instance is space filled" (clchar12, clbyar11); "Reset the contents of this
        // instance so it has the same contents as lnkString. This method also resets the
        // size of this instance" (clchar18, clbyar17).
        let other = one(name)?;
        nothing_back(name)?;
        let mut others = string_of(h, name, text, other)?;
        if is("moveValue") {
            others.resize(characters.len(), b' ');
        }
        h.set_library(object, Library::Characters(others, text));
    } else if is("atPut") {
        // "Stores character aValue at position anIndex. Raises an exception if anindex is
        // outside the bounds of this instance" (clchar0b, clbyar0b).
        let [index, value] = arguments else { return wrong("the method \"atPut\" has two parameters".into()) };
        nothing_back("atPut")?;
        let i = at(h, "atPut", index)?;
        let bytes = h.bytes_of(value)?;
        let [b] = bytes[..] else { return wrong(format!("the method \"atPut\" takes a character in PIC X, but {} has {} bytes", h.name_of(value), bytes.len())) };
        chararry_branch(h, text, name, &[b])?;
        let mut changed = characters.clone();
        changed[i] = b;
        h.set_library(object, Library::Characters(changed, text));
    } else if is("at") {
        // "Return the element at index position anIndex. Raise an exception if anIndex is
        // outside the bounds of the array" (clarry01): a character.
        let index = one("at")?;
        let i = at(h, "at", index)?;
        if let Some(Given { name: to, size, .. }) = &returning {
            if *size != 1 {
                return wrong(decide("UOO070", h.unspecified(), format!("not supported: \"at\" of {which} into {to}, which has {size} bytes, as the class library reference does not tell what it puts after the character")));
            }
        }
        h.give_bytes("at", &characters[i..=i])?;
    } else if is("sizeInBytes") || is("size") {
        // "Returns the number of bytes required for this instance" (clchar1a, clbyar19);
        // "Return the number of elements stored within this collection" (clseqn11).
        no_arguments(name)?;
        let size = i32::try_from(characters.len()).map_err(|_| format!("{which} is too long for {name:?}"))?;
        h.give_integer(name, size)?;
    } else if is("containsCharacters") {
        // "Returns true if this type of collection contains characters" (clchar0h,
        // clbyar0g).
        no_arguments(name)?;
        h.give_boolean(name, true, "PIC 99 COMP-5")?;
    } else if is("asCOMP5") {
        no_arguments(name)?;
        let value = digits_value(h.unspecified(), &characters, &which)?;
        h.give_integer(name, value)?;
    } else if is("indexOfSubCollection") {
        // "Search through this instance starting at position lnkStartCharIndexPosition,
        // looking for the first occurrence of the contents of lnkSearch...", giving its
        // index, or "If unsuccessful, zero" (clchar13, clbyar12).
        let [search, start] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
        let search = string_of(h, name, text, search)?;
        let from = h.index_in(name, start)?;
        let from = match usize::try_from(from) {
            Ok(f) if (1..=characters.len()).contains(&f) && !search.is_empty() => f,
            _ => return wrong(decide("UOO071", h.unspecified(), format!("not supported: {name:?} of {which} of {} characters from {from}, or of an empty string, as the class library reference does not tell what it does then", characters.len()))),
        };
        let found = i32::try_from(index_of(&characters, &search, from)).map_err(|_| format!("{which} is too long for {name:?}"))?;
        h.give_integer(name, found)?;
    } else if is("asCharacterArray") && text == Text::CharacterArray || is("asByteArray") && text == Text::ByteArray {
        // "Return a copy of this object as it is already a character array" (clchar01,
        // clbyar01).
        no_arguments(name)?;
        made = Some(characters.clone());
    } else if is("asLowercase") || is("asUppercase") {
        no_arguments(name)?;
        made = Some(folded(h.unspecified(), &characters, is("asUppercase"), name, &which)?);
    } else if is("asInternalFilename") {
        no_arguments(name)?;
        made = Some(internal_filename(h.unspecified(), &characters, &which)?);
    } else if is("trimBlanks") {
        // "Returns a new instance stripped of all leading and trailing spaces" (clchar1c,
        // clbyar1b).
        no_arguments(name)?;
        let start = characters.iter().position(|&b| b != b' ').unwrap_or(characters.len());
        let end = characters.iter().rposition(|&b| b != b' ').map_or(start, |i| i + 1);
        made = Some(characters[start..end].to_vec());
    } else if is("reverse") {
        // "Return a new collection which is of the same species as this sequenced
        // collection, and with the same contents, but in reverse order" (clseqn0x).
        no_arguments(name)?;
        made = Some(characters.iter().rev().copied().collect());
    } else if is("concat") {
        // "Returns a new CharacterArray instance, with the value of CharacterArray or
        // COBOLPicX instance lnkString concatenated to the value of this instance"
        // (clchar0f, clbyar0e).
        let other = one(name)?;
        let picx = match h.is_object(other) {
            true => h.object_in(other)?.filter(|&o| !h.is_gone(o)).and_then(|o| match h.library(o) {
                Some(Library::Value(t, bytes)) if t.intrinsic == Intrinsic::PicX => Some(bytes.clone()),
                _ => None,
            }),
            false => None,
        };
        let others = match picx {
            Some(bytes) => bytes,
            None => string_of(h, name, text, other)?,
        };
        made = Some([&characters[..], &others[..]].concat());
    } else if is("asPicX") {
        // "Returns an instance of COBOLPicx which has the same value as this instance" (clchar08,
        // clbyar08): of a clone for its length, as chararry.cbl makes it by "newClass" and
        // "withValue".
        no_arguments(name)?;
        if characters.is_empty() {
            return wrong(format!("not supported: \"asPicX\" of {which} of no characters, as \"newClass\" of cobolpicx, which it sends, makes a clone for 1 byte or more"));
        }
        // "withValue" of cobolpicx sends "setValue" (intrnsic.cbl), which asks DBCSCharacterArray
        // in a double-byte environment (picx.cbl, line 859).
        library_branch(h, &format!("\"asPicX\" of {which}"), "\"setValue\" of picx.cbl", "isDBCSStringLengthValue", &[&characters])?;
        let t = Template { intrinsic: Intrinsic::PicX, size: characters.len() };
        let new = h.new_library(Library::Value(t, characters.clone()), false);
        h.give_object(name, Some(new))?;
    } else if is("asCOMP5Object") {
        // "Assumes contents of this instance are numbers and returns the value as a PIC S9(9)
        // COMP-5, in an instance of COBOLComp5" (clchar03, clbyar03): what "asCOMP5" gives
        // (clchar02), in an instance of COBOLComp5, four bytes.
        no_arguments(name)?;
        let value = digits_value(h.unspecified(), &characters, &which).map_err(|e| e.replacen("\"asCOMP5\"", "\"asCOMP5Object\"", 1))?;
        let bytes = number_bytes(Intrinsic::Comp5, value as u128, 4, h.is_little_endian());
        let new = h.new_library(Library::Value(Template { intrinsic: Intrinsic::Comp5, size: 4 }, bytes), false);
        h.give_object(name, Some(new))?;
    } else if is("concatZ") {
        // "with the null-terminated string in lnkString concatenated to the value of this
        // instance" (clchar0g, clbyar0f).
        let value = one(name)?;
        let bytes = h.bytes_of(value)?;
        let Some(end) = bytes.iter().position(|&b| b == 0) else {
            return wrong(format!("the method \"concatZ\" takes a string which ends with a null, but {} has none", h.name_of(value)));
        };
        made = Some([&characters[..], &bytes[..end]].concat());
    } else if is("copyFromTo") {
        // "Return a new CharacterArray instance containing the same characters as this
        // instance between indices lnkStartIndex and lnkEndIndex" (clchar0i, clbyar0h).
        let [from, to] = arguments else { return wrong("the method \"copyFromTo\" has two parameters".into()) };
        let (f, t) = (h.index_in(name, from)?, h.index_in(name, to)?);
        let len = i128::try_from(characters.len()).unwrap_or(i128::MAX);
        if !(1 <= f && f <= t && t <= len) {
            return wrong(decide("UOO072", h.unspecified(), format!("not supported: \"copyFromTo\" of {which} of {len} characters from {f} to {t}, as the class library reference does not tell what it does then")));
        }
        made = Some(characters[f as usize - 1..t as usize].to_vec());
    } else if is("asArrayOfSubStrings") || is("asSeparateLines") {
        // "Returns an Array instance of CharacterArray instances" (clchar1b, clbyar1a);
        // "Returns an OrderedCollection instance of CharacterArray instances" (clchar09,
        // clbyar09), made by "ofReferences" of 5 in chararry.cbl, as in picx.cbl.
        no_arguments(name)?;
        chararry_branch(h, text, name, &characters)?;
        let parts = if is("asArrayOfSubStrings") { sub_strings(&characters) } else { lines(&characters) };
        let elements: Vec<usize> = parts.into_iter().map(|p| h.new_library(Library::Characters(p, text), false)).collect();
        let library = match is("asArrayOfSubStrings") {
            true => Library::Array { elements: elements.into_iter().map(Some).collect(), values: None },
            false => Library::Ordered { capacity: 5, elements, values: None, sorted: None },
        };
        let collection = h.new_library(library, false);
        h.give_object(name, Some(collection))?;
    } else if is("growTo") {
        // "Causes this instance to become larger or smaller according to the requiredSize
        // parameter" (clchar0u, clbyar0t). chararry.cbl has no "growTo" of its own: CharacterArray,
        // whose superclass is Array (clchar00, as of ByteArray clbyar00), inherits that of
        // SequencedCollection (class "sequence" of Personal COBOL for Windows 1.1), which fills
        // what it adds with low-values and gives back the receiver.
        let size = one(name)?;
        let size = h.size_in(name, size)?;
        let mut changed = characters.clone();
        changed.resize(size, 0);
        h.set_library(object, Library::Characters(changed, text));
        if returning.is_some() {
            h.give_object(name, Some(object))?;
        }
    } else if (is("copy") || is("basicCopy")) && text == Text::CharacterArray {
        // "Return a copy of this character array": "Copy" of chararry.cbl of Personal COBOL for
        // Windows 1.1 invokes "basicCopy" of Base, as "copy" of Base would (clbase0d), "a shallow
        // copy of the receiver" (clbase03), which has its characters. ByteArray, of which there
        // is no source, may have a "copy" of its own.
        no_arguments(name)?;
        made = Some(characters.clone());
    } else if is("finalize") {
        // Of Base: "Destroys the object to which this message is sent. The result is always
        // set to null" (clbase0u).
        no_arguments("finalize")?;
        h.finalize(object);
        h.give_object("finalize", None)?;
    } else if is("isClass") {
        // Of Base (clbase10).
        no_arguments("isClass")?;
        h.give_boolean("isClass", false, "PIC 99 COMP-5")?;
    } else if let Some(why) = refused_text_method(text, name) {
        return wrong(why);
    } else {
        return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
    }
    if let Some(characters) = made {
        chararry_branch(h, text, name, &characters)?;
        let new = h.new_library(Library::Characters(characters, text), false);
        h.give_object(name, Some(new))?;
    }
    Ok(())
}

/// [MF] "equal" and "equalsIgnoreCase" of Filename: "Return 1 if this filename is equal"
/// (clflnm0a, clflnm0b). Names of other lengths are equal only if the longer one has spaces
/// after the shorter one; whether they are then, the pages do not tell, and of Filename there is
/// no source.
pub fn same_characters(policy: &Policy, method: &str, x: &[u8], y: &[u8]) -> Result<bool, String> {
    let (short, long) = if x.len() <= y.len() { (x, y) } else { (y, x) };
    if short.len() == long.len() || !long.starts_with(short) || long[short.len()..].iter().any(|&b| b != b' ') {
        return Ok(x == y);
    }
    wrong(decide("UOO073", policy, format!("not supported: {method:?} of Filenames of {} and {} characters which differ only by spaces at the end, as the class library reference does not tell whether they are equal", x.len(), y.len())))
}

/// [MF] A Dictionary: "Send the message "ofValues" to create a dictionary which stores
/// key/data pairs" (cldict00), with a template which "is either the Association class, or a
/// clone of the Association class"; "If both the key and data entries in the dictionary are
/// to be objects you can use the Association class itself as a template" (7.3), and a clone
/// tells the templates of the parts which are intrinsic data. "ofAssociations" makes one which
/// "will actually store instances of assocTemplate" (cldict0r): "A dictionary "ofAssociations"
/// stores each element as an instance of the Association template you used to create the
/// dictionary" (opfwcl). An IdentityDictionary "compares object references instead of values"
/// (clidic00).
pub fn to_dictionaries<H: Host>(h: &mut H, identity: bool, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let which = if identity { "IdentityDictionary" } else { "Dictionary" };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    if is("ofReferences") || is("withAll") {
        // "Raise an exception as the message ofReferences is not appropriate for Dictionaries"
        // (cldict0t); "withAll" "reports an error as it is not always the case that there is
        // enough information stored in aCollection to create a Dictionary" (cldict13): both send
        // "shouldNotImplement" (dictinry.cbl of Personal COBOL 1.1), exception 16, "Class should
        // not implement this method" (oocobol.err).
        let [_] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        return raised(format!("{which} should not implement {:?}", if is("withAll") { "withAll" } else { "ofReferences" }));
    }
    let auto = is("ofValuesAuto") || is("ofAssociationsAuto");
    let of_associations = is("ofAssociations") || is("ofAssociationsAuto");
    if !auto && !of_associations && !is("ofValues") {
        return wrong(format!("not supported: the method {name:?} of the class {which} of the class library"));
    }
    let name = match (of_associations, auto) {
        (true, false) => "ofAssociations",
        (false, false) => "ofValues",
        (true, true) => "ofAssociationsAuto",
        (false, true) => "ofValuesAuto",
    };
    // "Returns a new instance of Dictionary capable of holding a number of associations
    // indicated by lnkSize", which "grows automatically if more elements than this are
    // added" (cldict0u, cldict0r, 7.3). "ofValuesAuto" and "ofAssociationsAuto" differ "as it
    // creates the association template for you", of "keyTemplate and collectiontemplate"
    // (cldict0v, cldict0s), as "newClass" of Association does with them (classn0p).
    let ((keys, data), size) = match arguments {
        [key, data, size] if auto => ((template_or_null(h, name, key)?, template_or_null(h, name, data)?), size),
        [template, size] if !auto => {
            let association = match h.is_object(template) {
                true => h.object_in(template)?.and_then(|o| h.library(o).cloned()),
                false => None,
            };
            match association {
                Some(Library::Class(ASSOCIATION)) => ((None, None), size),
                Some(Library::Association { key, data }) => ((key, data), size),
                _ => return wrong(format!("not supported: {name:?} of {which} with {} as the template: only the class Association and its clones are executed", h.name_of(template))),
            }
        }
        _ => return wrong(format!("the method {name:?} has {} parameters", if auto { "three" } else { "two" })),
    };
    // An IdentityDictionary compares keys which are intrinsic data by their bytes: "if key1 =
    // key2" (idictnry.cbl of Personal COBOL 1.1), as a Dictionary compares data of one template.
    // Of as many places as lnkSize (initialize of valueset.cbl).
    let table = Table::new(h.size_in(name, size)?);
    let library = match of_associations {
        true => Library::Associations { pairs: Vec::new(), identity, keys, data, table },
        false => Library::Dictionary { entries: Vec::new(), identity, keys, data, table },
    };
    let made = h.new_library(library, false);
    h.give_object(name, Some(made))?;
    Ok(())
}
/// [MF] The object which an argument of a method of a Dictionary refers to, which has to be
/// an object reference.
pub fn object_of<O: Objects + ?Sized>(h: &O, method: &str, argument: &O::Arg) -> Result<Option<usize>, O::Error> {
    if !h.is_object(argument) {
        return wrong(format!("the method {method:?} of a collection of objects takes an object reference, but {} is not one", h.name_of(argument)));
    }
    h.object_in(argument)
}

/// [MF] Whether two objects are equal for a collection, which "sends one object the "equal"
/// message, passing it the other as a parameter" (7.1): with "equal" of Base, which
/// "simply compares the object references" (17.2.1), of the NilObject (clnill06) and of
/// CharacterArray (clchar0l). `a` is the one which is sent "equal", with `b`: the element which
/// the collection holds, with the one which it is given, as "invoke anelement2 as object "equal"
/// using anelement" of "isat" (collectn.cbl, dynarray.cbl and valueset.cbl of Personal COBOL for
/// Windows 1.1); an "equal" which its class has of its own is executed.
pub fn are_equal<O: Host + ?Sized>(h: &O, method: &str, a: Option<usize>, b: Option<usize>) -> Result<bool, O::Error> {
    are_equal_in(h, method, a, b, None)
}

/// [MF] Whether two elements of a collection which "stores non-ordered elements" are equal, as
/// `are_equal_in`, where it compares one with more than one of its elements: a Bag, a ValueSet,
/// the data of a Dictionary (clbagg00, clvalu00, cldict00). Which of them it sends "equal" to,
/// and in which order, depends on the order of its elements, which no page tells (see
/// `UNSEEN_ORDER`); a Bag and a ValueSet also send "hash" first (bag.cbl, valueset.cbl). So an
/// object with an "equal" or a "hash" of its own is not executed here.
pub fn are_equal_unordered_in<O: Host + ?Sized>(h: &O, method: &str, a: Option<usize>, b: Option<usize>, values: Option<Template>) -> Result<bool, O::Error> {
    for o in [a, b].into_iter().flatten() {
        if h.library(o).is_some() {
            continue;
        }
        for own in ["equal", "hash"] {
            if let Some(class) = h.own_method(o, own)? {
                return wrong(format!(
                    "not supported: {method:?} of a collection which stores non-ordered elements, with an object of {class}, which has a method {own:?} of its own: which elements it is sent to, and in which order, depends on the order of the elements, {UNSEEN_ORDER}"
                ));
            }
        }
    }
    are_equal_in(h, method, a, b, values)
}

/// [MF] Whether two elements of a collection are equal, as `are_equal`; `values`, the template
/// of a collection "ofValues" other than a Dictionary, whose data collectn.cbl, valueset.cbl and
/// dynarray.cbl of Personal COBOL for Windows 1.1 compare as they are, "if collectiontemplate
/// equal to null" sending "equal" and else not. Intrinsic data are otherwise compared by the
/// methods of their class: dictinry.cbl sends the template "equalbyLengthValue", and "equal" of
/// an instance, of intrnsic.cbl, does too, which for cobolpicx asks DBCSCharacterArray in a
/// double-byte environment (picx.cbl, line 123; see `dbcs_branch`), of the data of either.
pub fn are_equal_in<O: Host + ?Sized>(h: &O, method: &str, a: Option<usize>, b: Option<usize>, values: Option<Template>) -> Result<bool, O::Error> {
    // "invoke anelement2 as object "equal" using anelement" (isat of collectn.cbl, dynarray.cbl
    // and valueset.cbl): of the class of `a`, if it has one of its own, whatever `b` is; else of
    // the class library, as below.
    if let Some(r) = a.filter(|&r| h.library(r).is_none()) {
        if h.own_method(r, "equal")?.is_some() {
            return h.ask_flag(Ask::new(r, "equal", vec![Passed::Object(b)], Takes::Flag, &format!("{method:?} of a collection")));
        }
    }
    // Intrinsic data of one template, of the same length and type: their bytes, which for
    // binary data of one length are equal exactly when the numbers are.
    let value = |o: Option<usize>| match o.map(|o| h.library(o)) {
        Some(Some(Library::Value(t, bytes))) => Some((*t, bytes)),
        _ => None,
    };
    match (value(a), value(b)) {
        (Some((s, x)), Some((t, y))) if s == t => {
            if s.intrinsic == Intrinsic::PicX && values.is_none() {
                let what = format!("{method:?} of a collection, which compares cobolpicx data by \"equalbyLengthValue\",");
                dbcs_branch(h.dbcs_environment(), &what, "picx.cbl of Personal COBOL for Windows 1.1 asks \"StringLengthInBytes\" of DBCSCharacterArray", &[x, y], false).or_else(wrong)?;
            }
            return Ok(x == y);
        }
        (None, None) => {}
        _ => return wrong(format!("not supported: {method:?} of a collection, which compares intrinsic data with an object or with data of another template")),
    }
    for o in [a, b] {
        match o.and_then(|o| h.library(o)) {
            Some(Library::Undefined(_, t)) => {
                return wrong(decide("UOO036", h.unspecified(), format!("not supported: {method:?} of a collection with {} whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)", t.a())));
            }
            Some(Library::Filename(_)) => {
                return wrong(format!("not supported: {method:?} of a collection with a Filename, whose \"equal\" is not executed from a collection"));
            }
            _ => {}
        }
    }
    let characters = |o: Option<usize>| match o.map(|o| h.library(o)) {
        Some(Some(Library::Characters(c, t))) => Some((c, *t)),
        _ => None,
    };
    match (characters(a), characters(b)) {
        // As "equal" of CharacterArray and ByteArray compares them (chararry.cbl, picx.cbl).
        (Some((x, s)), Some((y, t))) if s == t => return Ok(compare_characters(x, y) == std::cmp::Ordering::Equal),
        (Some((_, t)), _) | (_, Some((_, t))) => {
            return wrong(decide("UOO075", h.unspecified(), format!(
                "not supported: {method:?} of a collection, which compares {} with an object of another class, as the class library reference does not tell what \"equal\" of {} does then",
                t.a(),
                t.name()
            )));
        }
        (None, None) => {}
    }
    // "equal" of a collection compares its elements (clseqn0d), and is not executed from
    // another collection.
    let is_collection = |o: Option<usize>| matches!(o.map(|o| h.library(o)), Some(Some(Library::Dictionary { .. } | Library::Associations { .. } | Library::Names { system: false, .. } | Library::Bag { .. } | Library::Array { .. } | Library::Ordered { .. } | Library::Set { .. })));
    if is_collection(a) || is_collection(b) {
        return wrong(format!("not supported: {method:?} of a collection with an element which is a collection, whose \"equal\" is not executed from another collection"));
    }
    Ok(a == b)
}

/// [MF] Whether an object is a collection of the class library, whose elements "deepFinalize"
/// goes down to (clcoll0m).
fn is_collection_object<O: Objects + ?Sized>(h: &O, o: usize) -> bool {
    matches!(h.library(o), Some(Library::Dictionary { .. } | Library::Associations { .. } | Library::Names { system: false, .. } | Library::Bag { .. } | Library::Array { .. } | Library::Ordered { .. } | Library::Set { .. }))
}

/// [MF] A Dictionary or IdentityDictionary of either kind as the methods see it which do not find
/// an entry by its key: each key and its data, and of one "ofAssociations" the associations
/// which hold them.
struct Held {
    rows: Vec<(Option<usize>, Option<usize>)>,
    pairs: Option<Vec<usize>>,
    identity: bool,
    keys: Option<Template>,
    data: Option<Template>,
    table: Table,
}

fn held_by<O: Objects + ?Sized>(h: &O, object: usize) -> Held {
    match h.library(object) {
        Some(Library::Dictionary { entries, identity, keys, data, table }) => {
            Held { rows: entries.iter().map(|(k, d)| (Some(*k), *d)).collect(), pairs: None, identity: *identity, keys: *keys, data: *data, table: table.clone() }
        }
        Some(Library::Associations { pairs, identity, keys, data, table }) => Held {
            rows: pairs
                .iter()
                .map(|&p| match h.library(p) {
                    Some(Library::Pair { key, data, .. }) => (*key, *data),
                    _ => unreachable!("a Dictionary \"ofAssociations\" holds instances of Association"),
                })
                .collect(),
            pairs: Some(pairs.clone()),
            identity: *identity,
            keys: *keys,
            data: *data,
            table: table.clone(),
        },
        _ => unreachable!("it is a Dictionary"),
    }
}

/// [MF] Why the order of the entries of a Dictionary or IdentityDictionary is not known: what
/// depends on it is executed only where it cannot be seen. Checked: the pages of the class in
/// Server Express 2.0, 4.0 SP2, 5.0 and 5.1 (cldict00, cldict03, cldict0c, cldict0e, cldict0k,
/// cldict0m, cldict0n, cldict11, clcoll0i, clvalu00, word for word the same), and "Collection
/// Frameworks" and the tutorial of the Object-Oriented Programming guide (opfwcl, opcolu), which
/// pass "every element" to the iterators and tell that "In non-indexed collections, elements are
/// not stored in a defined order"; dictinry.cbl of Personal COBOL 1.1 has the order of a table of
/// the hashes of the keys, but the pages call them non-ordered, which tells that they have none to
/// rely on.
pub const UNSEEN_ORDER: &str = "which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)";

/// [MF] Whether parts of entries of a Dictionary are all the same: the same object, null, or
/// data of a template with the same bytes, so that no order of them can be seen.
pub fn all_the_same<O: Objects + ?Sized>(h: &O, parts: impl Iterator<Item = Option<usize>>) -> bool {
    let seen = |p: Option<usize>| match p.and_then(|p| h.library(p)) {
        Some(Library::Value(_, bytes)) => (None, Some(bytes.clone())),
        _ => (p, None),
    };
    let mut parts = parts.map(seen);
    match parts.next() {
        Some(first) => parts.all(|p| p == first),
        None => true,
    }
}

/// [MF] What "display" of a key or the data of an entry of a Dictionary shows (dictinry.cbl and
/// collectn.cbl send it "display"): the characters of a CharacterArray or ByteArray (clchar0k,
/// clbyar0j), the bytes of cobolpicx data (clpicx0f), and "nil" for null, the NilObject
/// (clnill05).
fn shown_part<O: Objects + ?Sized>(h: &O, method: &str, which: &str, part: Option<usize>) -> Result<Vec<u8>, O::Error> {
    match part.map(|p| h.library(p)) {
        None => Ok(b"nil".to_vec()),
        Some(Some(Library::Characters(bytes, _))) => Ok(bytes.clone()),
        Some(Some(Library::Value(t, bytes))) if t.intrinsic == Intrinsic::PicX => Ok(bytes.clone()),
        _ => wrong(format!("not supported: {method:?} of {which} with a key or data which is not a CharacterArray, a ByteArray, cobolpicx data or null, which display themselves (clchar0k, clbyar0j, clpicx0f, clnill05)")),
    }
}

/// [MF] The messages to a Dictionary or IdentityDictionary which both kinds, "ofValues" and
/// "ofAssociations", understand alike, as dictinry.cbl of Personal COBOL 1.1 has them where the
/// pages do not tell: whether it handled the message. What depends on the order of the entries,
/// which is that of a table of their hashes, is not executed.
fn to_any_dictionary<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<bool, H::Error> {
    let Held { rows, pairs, identity, keys, data, table } = held_by(h, object);
    let returning = h.returning();
    let the = if identity { "IdentityDictionary" } else { "Dictionary" };
    let which = format!("{} {the}{}", if identity { "an" } else { "a" }, if pairs.is_some() { " \"ofAssociations\"" } else { "" });
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let nothing_back = |m: &str| -> Result<(), H::Error> { match &returning {
        Some(Given { name: to, .. }) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    } };
    let one = |m: &str| -> Result<&H::Arg, H::Error> { match arguments {
        [a] => Ok(a),
        _ => wrong(format!("the method {m:?} has one parameter")),
    } };
    let size_of = |n: usize| i32::try_from(n).map_err(|_| format!("the {the} is too large for {name:?}"));
    // A dictionary of the same kind and templates.
    let like = |rows: &[(Option<usize>, Option<usize>)], pairs: Option<Vec<usize>>, table: Table| match pairs {
        Some(pairs) => Library::Associations { pairs, identity, keys, data, table },
        None => Library::Dictionary { entries: rows.iter().map(|(k, d)| (k.expect("a Dictionary \"ofValues\" has no null key"), *d)).collect(), identity, keys, data, table },
    };
    // Whether it finds its keys by their places in its table (see `hashing`).
    let hashes = !identity;
    let row_keys: Vec<usize> = rows.iter().map(|(k, _)| k.expect("a Dictionary holds no null key")).collect();
    if is("includes") || is("occurrencesOf") {
        // "Returns true (1) if this Dictionary contains anElement" (cldict0i); "Return the number
        // of times lnkData occurs within this dictionary" (cldict0q): of the data, which
        // dictinry.cbl compares by "equal", or of intrinsic data by "equalbyLengthValue", for
        // either kind; idictnry.cbl does not change them, so an IdentityDictionary compares its
        // data by value too, and only its keys by object reference (clidic00).
        let value = one(name)?;
        let d = part_in(h, name, value, data)?;
        let mut count = 0;
        for (_, e) in &rows {
            if are_equal_unordered_in(h, name, *e, d, None)? {
                count += 1;
            }
        }
        d.map(|d| h.forget(d));
        match is("includes") {
            true => h.give_boolean("includes", count > 0, "PIC 99 COMP-5")?,
            false => h.give_integer("occurrencesOf", count)?,
        }
    } else if is("keyAtData") || is("keyAtDataByIdentity") {
        // "Return the key at the first occurrence of lnkData. Raise an exception if the dictionary
        // does not contain lnkData" (cldict0k), "Comparison of data values is done by identity"
        // (cldict0o). Which is first, of more than one, depends on the order of the entries.
        let value = one(name)?;
        let by_identity = is("keyAtDataByIdentity");
        if by_identity && data.is_some() {
            return wrong(decide("UOO029", h.unspecified(), format!("not supported: \"keyAtDataByIdentity\" of {which} whose data are intrinsic data, which have no object references to compare, as its page does not tell how it compares them")));
        }
        let d = part_in(h, name, value, data)?;
        let mut found = Vec::new();
        for (k, e) in &rows {
            if if by_identity { *e == d } else { are_equal_unordered_in(h, name, *e, d, None)? } {
                found.push(*k);
            }
        }
        d.map(|d| h.forget(d));
        match found[..] {
            [k] => give_element(h, name, k, keys)?,
            [] => return raised(format!("the {the} does not contain {} for {name:?}", h.name_of(value))),
            _ => {
                return wrong(format!(
                    "not supported: {name:?} of {which} which holds {} more than once, as which is the first occurrence depends on the order of its entries, {UNSEEN_ORDER}, and their keys are never the same",
                    h.name_of(value)
                ))
            }
        }
    } else if is("remove") {
        // "Raises an exception as it is not valid to remove anObject from a Dictionary"
        // (cldict0x): "shouldNotImplement" (dictinry.cbl), exception 16.
        one("remove")?;
        return raised(format!("{the} should not implement \"remove\""));
    } else if is("grow") {
        // "Cause this ValueSet collection to become larger in order to store more members"
        // (cldict14): what it holds does not change, but its table does, of whose keys it sends
        // "hash" and "equal" to those which have them (see `hashing`).
        no_arguments("grow")?;
        nothing_back("grow")?;
        let table = match hashes {
            true => hashing::grown(h, "grow", &table, &row_keys, pairs.is_some(), &which)?,
            false => Table::new((table.capacity + 5) * 2),
        };
        let made = like(&rows, pairs, table);
        h.set_library(object, made);
    } else if is("copy") || is("basicCopy") || is("deepCopy") {
        // "Returns a shallow copy of the receiver" (cldict0a, cldict08). "deepCopy": "This will
        // only provide a deep copy if the dictionary is storing associations. Therefore if the
        // dictionary is storing key, data pairs then a shallow copy of the dictionary will be
        // returned" (cldict0d); one "ofAssociations" holds "copies of all the elements", which
        // collectn.cbl makes by "copy" of each, the same key and data, which "add" adds to
        // "copyEmpty" of it, in the order of the places of its table (dictinry.cbl).
        no_arguments(name)?;
        let (pairs, table) = match pairs {
            Some(pairs) if is("deepCopy") => {
                let (table, order) = match hashes {
                    true => hashing::added_again(h, "deepCopy", &table, &row_keys, true, &which)?,
                    false => (hashing::copied(pairs.len(), pairs.len()), (0..pairs.len()).collect()),
                };
                let copies = order
                    .iter()
                    .map(|&r| {
                        let pair = h.library(pairs[r]).cloned().expect("an association");
                        h.new_library(pair, false)
                    })
                    .collect();
                (Some(copies), table)
            }
            pairs => (pairs, table),
        };
        let made = h.new_library(like(&rows, pairs, table), false);
        h.give_object(name, Some(made))?;
    } else if is("copyEmptyWithSize") {
        // "Returns a new Dictionary which is capable of storing the same types of key and data but
        // has the capability of storing lnkSize of them" (cldict0b).
        let n = one(name)?;
        let n = h.size_in(name, n)?;
        let made = h.new_library(like(&[], pairs.map(|_| Vec::new()), Table::new(n)), false);
        h.give_object(name, Some(made))?;
    } else if is("keys") {
        // "Return a ValueSet of the keys which this dictionary contains" (cldict0l), to which
        // dictinry.cbl adds each, of the size of the dictionary: keys of an IdentityDictionary
        // which are equal but not the same object are there once.
        no_arguments("keys")?;
        let mut elements = Vec::new();
        let order: Vec<usize> = match &table.slots {
            Some(slots) => slots.values().copied().collect(),
            None => (0..rows.len()).collect(),
        };
        let mut set_table = Table::new(rows.len());
        for r in order {
            let Some(k) = rows[r].0 else { unreachable!("a Dictionary holds no null key") };
            set_insert(h, "keys", &mut set_table, &mut elements, k, false, "a ValueSet")?;
        }
        let set = Library::Set { elements, identity: false, values: keys, table: set_table };
        let made = h.new_library(set, false);
        h.give_object("keys", Some(made))?;
    } else if is("data") || is("associations") {
        // "Return an OrderedCollection of the data values which are stored within this
        // collection" (cldict0c); "Return anOrderedCollection of Associations which make up this
        // dictionary" (cldict03): in the order of the entries, which no page tells (see
        // `unseen_order`), and so only where it cannot be seen: of one entry or none, or "data"
        // of entries whose data are all the same. The associations of entries are never the same.
        no_arguments(name)?;
        if rows.len() > 1 && (is("associations") || !all_the_same(h, rows.iter().map(|&(_, d)| d))) {
            let what = if is("data") { " whose data are not all the same" } else { "" };
            return wrong(format!("not supported: {name:?} of {which} of more than one entry{what}, as the order of the elements of the OrderedCollection would be that of the entries, {UNSEEN_ORDER}"));
        }
        let (elements, values) = if is("data") {
            if rows.iter().any(|(_, d)| d.is_none()) {
                return wrong(format!("not supported: \"data\" of {which} whose data is null, as an OrderedCollection holds no null element"));
            }
            (rows.iter().filter_map(|(_, d)| *d).collect(), data)
        } else {
            let Some(pairs) = pairs else {
                return wrong(format!(
                    "not supported: \"associations\" of {which} \"ofValues\", which holds no instances of Association: dictinry.cbl makes an OrderedCollection of values of the template of the associations, whose elements no page tells how to read"
                ));
            };
            (pairs, None)
        };
        let made = h.new_library(Library::Ordered { elements, capacity: rows.len(), values, sorted: None }, false);
        h.give_object(name, Some(made))?;
    } else if is("deepFinalizeWithDepth") {
        // "Destroy all the elements and the collection, to a depth of lsDepth" (cldict0g):
        // "with lnkDepth set to 1, the collection is finalized, and all the elements in it are
        // finalized. With lnkDepth set to 2, any elements in the collection which were themselves
        // collections, also deepFinalize those elements" (clcoll0m). The elements are the
        // associations of one "ofAssociations", and the keys and the data which are objects of
        // one "ofValues" (deepfinalize of dictinry.cbl).
        let depth = one(name)?;
        let Some(depth) = h.word_in(depth)? else {
            return wrong(format!("the method \"deepFinalizeWithDepth\" takes a depth in PIC 9(9) COMP-5, but {} is not described so", h.name_of(depth)));
        };
        if depth < 1 {
            return wrong(format!("not supported: \"deepFinalizeWithDepth\" of a depth of {depth}, as the page tells what depths 1 and 2 do (clcoll0m)"));
        }
        let elements: Vec<usize> = match &pairs {
            Some(pairs) => pairs.clone(),
            None => rows.iter().flat_map(|(k, d)| [k.filter(|_| keys.is_none()), d.filter(|_| data.is_none())]).flatten().collect(),
        };
        for (i, &e) in elements.iter().enumerate() {
            if elements[..i].contains(&e) || e == object {
                return wrong(format!("not supported: \"deepFinalizeWithDepth\" of {which} which holds an object more than once, or itself, as it would be finalized twice"));
            }
            if depth > 1 && is_collection_object(h, e) {
                return wrong(format!("not supported: \"deepFinalizeWithDepth\" of a depth of {depth} of {which} which holds a collection, whose elements it would deepFinalize too (clcoll0m)"));
            }
            if let Some(class) = h.own_method(e, "finalize")? {
                return wrong(format!("not supported: \"deepFinalizeWithDepth\" of {which} which holds an object of {class}, which has a method \"finalize\" of its own: methods written in COBOL are not executed from the class library"));
            }
        }
        for e in elements {
            h.finalize(e);
        }
        h.finalize(object);
        h.give_object(name, None)?;
    } else if is("display") || is("displayKeysAndData") {
        // "Display the contents of this collection on the screen" (clcoll0i), "the keys and the
        // values" (clcoll0j): collectn.cbl displays "(", sends "do" or "keysAndDatado" with a
        // Callback whose method collectn.cbl or dictinry.cbl has, which sends "display" to the
        // data, or to the key, then displays "->" and sends it to the data, and displays a
        // space, and then displays ")", without ending the line. The entries come in their order
        // (see `UNSEEN_ORDER`), so only where it cannot be seen: of one entry or none, or of
        // entries which all show the same.
        no_arguments(name)?;
        nothing_back(name)?;
        let mut pieces: Vec<Vec<u8>> = Vec::new();
        for &(k, d) in &rows {
            let mut piece = Vec::new();
            if is("displayKeysAndData") {
                piece.extend(shown_part(h, name, &which, k)?);
                piece.extend(b"->");
            }
            piece.extend(shown_part(h, name, &which, d)?);
            piece.push(b' ');
            pieces.push(piece);
        }
        if pieces.iter().any(|p| *p != pieces[0]) {
            return wrong(format!("not supported: {name:?} of {which} of entries which do not all show the same, as it shows them in the order of the entries, {UNSEEN_ORDER}"));
        }
        let mut shown = b"(".to_vec();
        shown.extend(pieces.concat());
        shown.push(b')');
        h.write_out(&shown)?;
    } else if is("removeAllAssociations") {
        return remove_all_associations(h, object, arguments).map(|()| true);
    } else if is("size") || is("isEmpty") {
        // "Return the number of elements stored" (clbagg0d of Bag, which Dictionary inherits
        // through ValueSet); "Return true (1) if this collection has nothing stored in it"
        // (clcoll0s).
        no_arguments(name)?;
        match is("size") {
            true => h.give_integer("size", size_of(rows.len())?)?,
            false => h.give_boolean("isEmpty", rows.is_empty(), "PIC 99 COMP-5")?,
        }
    } else if is("finalize") {
        // "Destroy this dictionary. If this dictionary was created via ofAssocaitions then all the
        // associations are destroyed first" (cldict0h); "but not the objects stored within the
        // collection" (clcoll0n): the keys and data of the associations stay. It gives back NULL
        // as "finalize" of Base.
        no_arguments("finalize")?;
        for &p in pairs.iter().flatten() {
            if !h.is_gone(p) {
                h.finalize(p);
            }
        }
        h.finalize(object);
        h.give_object("finalize", None)?;
    } else {
        return Ok(false);
    }
    Ok(true)
}

/// [MF] "If aCollection is compatible with this collection then remove all the Associations in
/// aCollection from this collection, otherwise raise an appropriate exception. ACollection must
/// respond to associationsDo" (cldict10): a Dictionary. dictinry.cbl of Personal COBOL 1.1 sends
/// "removeAssociation" for each association of it, and its collections are compatible when their
/// templates are the same object (collectn.cbl), which for one "ofAssociations" is null and for
/// one "ofValues" the Association class or the clone it was made with; else it raises exception
/// 10, "Collections are incompatible" (base.cbl, oocobol.err).
fn remove_all_associations<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg]) -> Result<(), H::Error> {
    let name = "removeAllAssociations";
    let [other] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
    if let Some(Given { name: to, .. }) = h.returning() {
        return wrong(format!("the method {name:?} gives nothing back, but INVOKE has {to} after RETURNING"));
    }
    let Some(o) = object_of(h, name, other)?.filter(|&o| matches!(h.library(o), Some(Library::Dictionary { .. } | Library::Associations { .. }))) else {
        return wrong(format!("not supported: {name:?} with {}, which is not a Dictionary or IdentityDictionary, which \"must respond to associationsDo\" (cldict10)", h.name_of(other)));
    };
    if o == object {
        return wrong(format!("not supported: {name:?} of a dictionary with itself, as dictinry.cbl goes through the dictionary while it removes its associations, by an order of its entries which no page tells"));
    }
    let mine = held_by(h, object);
    let theirs = held_by(h, o);
    match (&mine.pairs, &theirs.pairs) {
        (Some(_), Some(_)) => {}
        (None, None) if (mine.keys, mine.data) == (theirs.keys, theirs.data) => {
            return wrong(format!(
                "not supported: {name:?} of a dictionary \"ofValues\" with another one \"ofValues\", as whether they are compatible depends on whether they were made with the same class of Association, which is not kept"
            ));
        }
        _ => return raised(format!("the collections of {name:?} are incompatible")),
    }
    // Each association is removed as "removeAssociation" removes it: the one of an equal key.
    let Some(mut pairs) = mine.pairs else { unreachable!("it holds associations") };
    let equal = equality(h, name, mine.identity);
    let mut missing = None;
    for (key, _) in &theirs.rows {
        let mut at = None;
        for (i, &p) in pairs.iter().enumerate() {
            let Some(Library::Pair { key: k, .. }) = h.library(p) else { unreachable!("an association") };
            if equal(*k, *key)? {
                at = Some(i);
                break;
            }
        }
        match at {
            Some(i) => {
                pairs.remove(i);
            }
            None => {
                missing = Some(*key);
                break;
            }
        }
    }
    drop(equal);
    if missing.is_some() {
        return raised(format!("the dictionary does not hold an association of {} for {name:?}", h.name_of(other)));
    }
    // Keys with methods written in COBOL are not compared here (`are_equal_in`), and so the places
    // of the others are not known, but of none.
    let table = match pairs.is_empty() {
        true => Table::new(mine.table.capacity),
        false => Table { capacity: mine.table.capacity, slots: None },
    };
    if let Some(Library::Associations { identity, keys, data, .. }) = h.library(object).cloned() {
        h.set_library(object, Library::Associations { pairs, identity, keys, data, table });
    }
    Ok(())
}

/// [MF] What "atOrNil" gives back for a key which a dictionary does not contain: "NULL"
/// (cldict06), and for intrinsic data low-values, which atOrNil of dictinry.cbl of Personal COBOL
/// 1.1 moves to them.
fn give_nil<H: Host>(h: &mut H, name: &str, data: Option<Template>) -> Result<(), H::Error> {
    let Some(t) = data else { return h.give_object(name, None) };
    let low = h.new_library(Library::Value(t, vec![0; t.size]), false);
    let given = give_element(h, name, Some(low), data);
    h.forget(low);
    given
}

/// [MF] A message to a Dictionary of objects (cldict00). What depends on the order of its
/// entries, which the reference does not tell, is not executed. An IdentityDictionary
/// "would only find it if the dictionary contained the same object reference as myKey"
/// (clidic00).
pub fn to_dictionary<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    if to_any_dictionary(h, object, arguments, name)? {
        return Ok(());
    }
    let returning = h.returning();
    let Some(Library::Dictionary { entries, identity, keys, data, table }) = h.library(object).cloned() else { unreachable!("it is a Dictionary") };
    let which = if identity { "IdentityDictionary" } else { "Dictionary" };
    let by = format!("a{} {which}", if identity { "n" } else { "" });
    let hashes = !identity;
    let all: Vec<usize> = entries.iter().map(|(k, _)| *k).collect();
    let mut table = table;
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let one = |m: &str| -> Result<&H::Arg, H::Error> { match arguments {
        [a] => Ok(a),
        _ => wrong(format!("the method {m:?} has one parameter")),
    } };
    let find = |this: &H, m: &str, table: &Table, key: Option<usize>| key_place(this, m, hashes, identity, table, &all, key, &by);
    // "Raise an exception if the dictionary does not contain aKey" (cldict05): without a
    // handler, "The default behavior is to display the exception number with an exception
    // message, then end the program" (20.2.6).
    let missing = |this: &H, m: &str, key: &H::Arg| raised(format!("the {which} has no key {} for {m:?}", this.name_of(key)));
    let mut entries = entries.clone();
    if is("atPut") {
        // "Store lnkData at aKey. If this dictionary does not contain aKey then it creates a
        // new entry" (cldict07).
        let [key, value] = arguments else { return wrong("the method \"atPut\" has two parameters".into()) };
        if let Some(Given { name: to, .. }) = &returning {
            return wrong(format!("the method \"atPut\" gives nothing back, but INVOKE has {} after RETURNING", to));
        }
        let Some(k) = part_in(h, "atPut", key, keys)? else { return wrong(format!("not supported: \"atPut\" with {}, which is null, as the key", h.name_of(key))) };
        // It grows first, before it looks for the key (dictinry.cbl).
        if table.is_full(entries.len()) {
            table = grown_for(h, "atPut", hashes, &table, &all, false, &by)?;
        }
        let found = find(h, "atPut", &table, Some(k))?;
        if found.row.is_some() {
            h.forget(k);
        } else if hashes {
            hashing::storable(h, "atPut", &table, &all, k, &by)?;
            table = hashing::stored(&table, found, entries.len());
        }
        let d = part_in(h, "atPut", value, data)?;
        match found.row {
            Some(i) => entries[i].1 = d,
            None => entries.push((k, d)),
        }
    } else if is("at") || is("atOrNil") {
        // "Returns the data at aKey" (cldict05); "If this dictionary does not contain aKey
        // then NULL is returned" (cldict06).
        let key = one(name)?;
        let k = part_in(h, name, key, keys)?;
        let found = find(h, name, &table, k)?.row;
        k.map(|k| h.forget(k));
        match found {
            Some(i) => give_element(h, name, entries[i].1, data)?,
            None if is("at") => return missing(h, "at", key),
            None => give_nil(h, name, data)?,
        }
    } else if is("includesKey") {
        // "Return true if this dictionary includes aKey otherwise return false" (cldict0j).
        let key = one(name)?;
        let k = part_in(h, name, key, keys)?;
        let found = find(h, name, &table, k)?.row.is_some();
        k.map(|k| h.forget(k));
        h.give_boolean("includesKey", found, "PIC 99 COMP-5")?;
    } else if is("removeKey") {
        // "Remove aKey from this dictionary. Raise an exception if this dictionary does not
        // include aKey" (cldict0z).
        let key = one(name)?;
        let k = part_in(h, name, key, keys)?;
        let found = find(h, name, &table, k)?;
        k.map(|k| h.forget(k));
        match found.row {
            Some(i) => {
                table = hashing::removed(h, "removeKey", &table, &all, found, false, &by)?;
                entries.remove(i);
            }
            None => return missing(h, "removeKey", key),
        }
    } else {
        return wrong(format!("not supported: the method {name:?} of a{} {which} of the class library", if identity { "n" } else { "" }));
    }
    if !h.is_gone(object) {
        h.set_library(object, Library::Dictionary { entries, identity, keys, data, table });
    }
    Ok(())
}

/// [MF] Where a dictionary finds a key: by the places of its table (see `hashing`) if it finds its
/// keys so, else as `equality` compares them.
#[allow(clippy::too_many_arguments)]
fn key_place<H: Host>(h: &H, method: &str, hashes: bool, identity: bool, table: &Table, keys: &[usize], key: Option<usize>, by: &str) -> Result<hashing::Found, H::Error> {
    match (hashes, key) {
        (true, Some(k)) => hashing::find_key(h, method, table, keys, k, by),
        _ => Ok(hashing::Found { row: first_of(keys, key, &equality(h, method, identity))?, slot: None }),
    }
}

/// [MF] The table of a dictionary after "grow": of its places, if it finds its keys by them.
fn grown_for<H: Host>(h: &H, method: &str, hashes: bool, table: &Table, keys: &[usize], of_associations: bool, by: &str) -> Result<Table, H::Error> {
    match hashes {
        true => hashing::grown(h, method, table, keys, of_associations, by),
        false => Ok(Table { capacity: (table.capacity + 5) * 2, slots: table.slots.clone() }),
    }
}

/// [MF] A message to a Dictionary or IdentityDictionary "ofAssociations" (cldict0r), which "only
/// stores the object handles to the associations, and you don't have to extract the key and value
/// from the association before putting it in the dictionary" (opfwcl): it finds them by their
/// keys, as `to_dictionary` finds its entries, and an association by the key of it, as
/// dictinry.cbl of Personal COBOL 1.1 does where the pages do not tell.
pub fn to_association_dictionary<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    if to_any_dictionary(h, object, arguments, name)? {
        return Ok(());
    }
    let returning = h.returning();
    let Some(Library::Associations { mut pairs, identity, keys, data, mut table }) = h.library(object).cloned() else { unreachable!("it is a Dictionary \"ofAssociations\"") };
    let hashes = !identity;
    let which = if identity { "an IdentityDictionary \"ofAssociations\"" } else { "a Dictionary \"ofAssociations\"" };
    let the = if identity { "IdentityDictionary" } else { "Dictionary" };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let one = |m: &str| -> Result<&H::Arg, H::Error> { match arguments {
        [a] => Ok(a),
        _ => wrong(format!("the method {m:?} has one parameter")),
    } };
    let nothing_back = |m: &str| -> Result<(), H::Error> { match &returning {
        Some(Given { name: to, .. }) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    } };
    // The key and the data of an association which it holds.
    let parts = |this: &H, p: usize| match this.library(p) {
        Some(Library::Pair { key, data, .. }) => (*key, *data),
        _ => unreachable!("a Dictionary \"ofAssociations\" holds instances of Association"),
    };
    // The keys of the associations which it holds, which are not null ("add" and "atPut").
    let all: Vec<usize> = pairs.iter().map(|&p| parts(h, p).0.expect("a Dictionary holds no null key")).collect();
    // Where the association of a key is.
    let find = |this: &H, m: &str, table: &Table, key: Option<usize>| key_place(this, m, hashes, identity, table, &all, key, which);
    // "This new dictionary will actually store instances of assocTemplate" (cldict0r).
    let pair_in = |this: &H, m: &str, a: &H::Arg| -> Result<usize, H::Error> {
        match object_of(this, m, a)? {
            Some(p) if matches!(this.library(p), Some(Library::Pair { templates, .. }) if *templates == (keys, data)) => Ok(p),
            _ => wrong(decide("UOO077", this.unspecified(), format!(
                "not supported: {m:?} of {which} with {}, which is not an instance of the Association template of the {the}, as the pages do not tell what it does then",
                this.name_of(a)
            ))),
        }
    };
    // "Raise an exception if the dictionary does not contain aKey" (cldict02, cldict05, cldict0z).
    let missing = |this: &H, m: &str, key: &H::Arg| raised(format!("the {the} has no key {} for {m:?}", this.name_of(key)));
    if is("add") {
        // "Add the association (anElement) to this dictionary. If the dictionary already
        // contains this association then it is not added" (cldict01): add of dictinry.cbl of
        // Personal COBOL 1.1 looks for it by "equal", which an association has of Intrinsic
        // (intrnsic.cbl) and which compares the keys, by "equalbyLengthValue" of Association
        // (associtn.cbl); idictnry.cbl compares their keys by object reference. So another
        // association with the key of one which it holds is not added either.
        let e = one("add")?;
        nothing_back("add")?;
        let p = pair_in(h, "add", e)?;
        let key = parts(h, p).0;
        if key.is_none() && !pairs.contains(&p) {
            return wrong(format!("not supported: \"add\" of {which} with {}, whose key is null", h.name_of(e)));
        }
        // It grows first, before it looks for the association (dictinry.cbl), which "findElement"
        // finds as "findKey" finds its key: "hash" of Association sends "hash" to the key, and
        // "equal" of the association in a place sends "equal" to its key (associtn.cbl).
        if table.is_full(pairs.len()) {
            table = grown_for(h, "add", hashes, &table, &all, true, which)?;
        }
        let found = match pairs.iter().position(|&q| q == p) {
            Some(i) if !hashes => hashing::Found { row: Some(i), slot: None },
            _ => find(h, "add", &table, key)?,
        };
        if found.row.is_none() {
            if let (true, Some(k)) = (hashes, key) {
                hashing::storable(h, "add", &table, &all, k, which)?;
                table = hashing::stored(&table, found, pairs.len());
            }
            pairs.push(p);
        }
    } else if is("atPut") {
        // "Store lnkData at aKey. If this dictionary does not contain aKey then it creates a new
        // entry" (cldict07): an instance of its Association template.
        let [key, value] = arguments else { return wrong("the method \"atPut\" has two parameters".into()) };
        nothing_back("atPut")?;
        let Some(k) = part_in(h, "atPut", key, keys)? else { return wrong(format!("not supported: \"atPut\" with {}, which is null, as the key", h.name_of(key))) };
        if table.is_full(pairs.len()) {
            table = grown_for(h, "atPut", hashes, &table, &all, true, which)?;
        }
        let found = find(h, "atPut", &table, Some(k))?;
        if found.row.is_some() {
            h.forget(k);
        } else if hashes {
            hashing::storable(h, "atPut", &table, &all, k, which)?;
            table = hashing::stored(&table, found, pairs.len());
        }
        let d = part_in(h, "atPut", value, data)?;
        match found.row {
            Some(i) => {
                let key = parts(h, pairs[i]).0;
                h.set_library(pairs[i], Library::Pair { templates: (keys, data), key, data: d });
            }
            None => pairs.push(h.new_library(Library::Pair { templates: (keys, data), key: Some(k), data: d }, false)),
        }
    } else if is("at") || is("atOrNil") || is("associationAt") || is("includesKey") || is("removeKey") {
        // "Returns the data at aKey" (cldict05); "If this dictionary does not contain aKey then
        // NULL is returned" (cldict06); "Returns the association at aKey" (cldict02); "Return true
        // if this dictionary includes aKey" (cldict0j); "Remove aKey from this dictionary"
        // (cldict0z).
        let key = one(name)?;
        let k = part_in(h, name, key, keys)?;
        let place = find(h, name, &table, k)?;
        let found = place.row;
        k.map(|k| h.forget(k));
        if is("includesKey") {
            h.give_boolean("includesKey", found.is_some(), "PIC 99 COMP-5")?;
        } else if is("removeKey") {
            nothing_back("removeKey")?;
            let Some(i) = found else { return missing(h, "removeKey", key) };
            table = hashing::removed(h, "removeKey", &table, &all, place, true, which)?;
            pairs.remove(i);
        } else if is("associationAt") {
            let Some(i) = found else { return missing(h, "associationAt", key) };
            h.give_object("associationAt", Some(pairs[i]))?;
        } else {
            match found {
                Some(i) => {
                    let value = parts(h, pairs[i]).1;
                    give_element(h, name, value, data)?
                }
                None if is("at") => return missing(h, "at", key),
                None => give_nil(h, name, data)?,
            }
        }
    } else if is("includesAssociation") || is("removeAssociation") {
        // "Return true if this dictionary includes the association anElement" (cldict0p);
        // "Removes the association anElement from this dictionary" (cldict0y): "includes" and
        // "remove" of ValueSet (dictinry.cbl, valueset.cbl of Personal COBOL 1.1), which look for
        // it by "equal", as "add" does, and so for the association of its key; "remove" of one
        // which is not there raises exception 12, "The element searched for does not exist"
        // (oocobol.err).
        let e = one(name)?;
        let p = pair_in(h, name, e)?;
        let place = find(h, name, &table, parts(h, p).0)?;
        if is("removeAssociation") {
            nothing_back("removeAssociation")?;
            let Some(i) = place.row else { return raised(format!("the {the} does not hold an association of the key of {} for \"removeAssociation\"", h.name_of(e))) };
            table = hashing::removed(h, "removeAssociation", &table, &all, place, true, which)?;
            pairs.remove(i);
        } else {
            h.give_boolean("includesAssociation", place.row.is_some(), "PIC 99 COMP-5")?;
        }
    } else {
        return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
    }
    if !h.is_gone(object) {
        h.set_library(object, Library::Associations { pairs, identity, keys, data, table });
    }
    Ok(())
}

/// [MF] A message to the class SymbolTable: "Return a new instance of a symbol table" (clsymb04).
/// Of the methods it inherits from Dictionary which make one (clsymb03), its pages do not tell
/// what they make of its keys.
pub fn to_symbol_tables<H: Host>(h: &mut H, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    if !name.eq_ignore_ascii_case("new") {
        return wrong(format!("not supported: the method {name:?} of the class SymbolTable, as its pages tell only of \"new\" (clsymb04), and not what keys and data a SymbolTable which {name:?} makes holds, in Server Express 2.0, 4.0 SP2 and 5.1 alike, of whose file symbtab.cbl Personal COBOL 1.1 has no source"));
    }
    if !arguments.is_empty() {
        return wrong("the method \"new\" has no parameters, but INVOKE has USING".into());
    }
    let made = h.new_library(Library::Names { entries: Vec::new(), system: false }, false);
    h.give_object("new", Some(made))
}

/// [MF] A message to the SystemDictionary, which "Enables you to store objects associated with 32
/// character keys", of which "only one SystemDictionary exists" (clsyst00), or to a SymbolTable,
/// which stores object references "at position lnkKey", "a null-terminated string which can be up
/// to 32 characters long" (clsymb01, clsymb02).
///
/// systemd.cbl of Personal COBOL 1.1 keeps the names in an IdentityDictionary of keys of
/// CobolPicX32, which compares them by their 32 bytes; "atz", "atzPut" and "removeKeyz" move the
/// characters before the null to a key of 32 characters filled with spaces. The keys "prefixed by
/// the letters "MFCL"" are those of the class library (clsyst00), which keeps here none of its
/// own, and so they are not executed. Of a SymbolTable, the pages do not tell whether the key of
/// characters before the null is the same as that of the characters with spaces after them, so
/// a key which ends with a space is not executed.
pub fn to_names<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let Some(Library::Names { mut entries, system }) = h.library(object).cloned() else { unreachable!("it is the SystemDictionary or a SymbolTable") };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let class = if system { "SystemDictionary" } else { "SymbolTable" };
    let nothing_back = |this: &H, m: &str| -> Result<(), H::Error> { match this.returning() {
        Some(Given { name: to, .. }) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    } };
    // The key of an argument: of 32 characters, or of those before the null.
    let key_of = |this: &H, m: &str, argument: &H::Arg| -> Result<Vec<u8>, H::Error> {
        if this.is_object(argument) {
            return wrong(format!("the method {m:?} of {class} takes a key of characters, but {} is an object reference", this.name_of(argument)));
        }
        let bytes = this.bytes_of(argument)?;
        let ended = !system || ["atz", "atzPut", "removeKeyz"].iter().any(|z| z.eq_ignore_ascii_case(m));
        let key = if !ended {
            // "the 32 byte key lnkKey" (clsyst01, clsyst02, clsyst07).
            if bytes.len() < 32 {
                return wrong(format!("the method {m:?} of the SystemDictionary takes a key of 32 characters, but {} has {}, so it would read what is after it", this.name_of(argument), bytes.len()));
            }
            bytes[..32].to_vec()
        } else {
            // "the null terminated string lnkKey. LnkKey can be a maximum of 32 bytes excluding the
            // null character" (clsyst03, clsyst04, clsyst08); "a null-terminated string which can
            // be up to 32 characters long" of a SymbolTable, in PIC X(32) (clsymb01, clsymb02).
            let most = if system { 33 } else { 32 };
            let null = bytes.iter().take(most).position(|&b| b == 0);
            let length = match null {
                Some(n) => n,
                None if bytes.len() < most => {
                    return wrong(format!("the method {m:?} of {class} takes a null-terminated key, but {} has no null in its {} characters, so it would read what is after it", this.name_of(argument), bytes.len()));
                }
                None if system => return wrong(format!("not supported: {m:?} of the SystemDictionary with {}, which has no null in its first 33 characters, as a key \"can be a maximum of 32 bytes excluding the null character\" (clsyst03)", this.name_of(argument))),
                None => 32,
            };
            if system && length == 0 {
                return wrong(decide("UOO078", this.unspecified(), format!("not supported: {m:?} of the SystemDictionary with {}, whose key is empty, as systemd.cbl of Personal COBOL 1.1 then moves a reference modification of length zero, which is undefined", this.name_of(argument))));
            }
            if !system && bytes[..length].ends_with(b" ") {
                return wrong(decide("UOO079", this.unspecified(), format!("not supported: {m:?} of a SymbolTable with {}, whose key ends with a space, as the pages do not tell whether it is the same key as that without the spaces (clsymb01, clsymb02)", this.name_of(argument))));
            }
            let mut key = bytes[..length].to_vec();
            if system {
                key.resize(32, b' ');
            }
            key
        };
        if system && key.starts_with(b"MFCL") {
            return wrong(format!("not supported: {m:?} of the SystemDictionary with a key which begins with \"MFCL\", as \"all class library keys are prefixed by the letters \"MFCL\"\" (clsyst00), and the class library keeps none of its own here"));
        }
        Ok(key)
    };
    let at = |entries: &[(Vec<u8>, Option<usize>)], key: &[u8]| entries.iter().position(|(k, _)| k == key);
    if system && is("new") {
        // "Should not create instances of this class so override new to prevent it" (clsyst06):
        // "shouldNotImplement" (systemd.cbl), exception 16.
        return raised("the SystemDictionary should not implement \"new\"".into());
    } else if (system && (is("at") || is("atz"))) || (!system && is("atOrNil")) {
        // "Retrieve the object associated with the 32 byte key lnkKey. If the key is not present
        // then return null" (clsyst01, clsyst03); "If the symbol table does not contain the key
        // lnkKey, then null is returned in lnkParameter" (clsymb01).
        let [key] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        let key = key_of(h, name, key)?;
        let value = at(&entries, &key).and_then(|i| entries[i].1);
        return h.give_object(name, value);
    } else if (system && (is("atPut") || is("atzPut"))) || (!system && is("atPut")) {
        // "Store the object lnkValue against the 32 byte key lnkKey" (clsyst02, clsyst04); "Store
        // the object reference in lnkParameter in the symbol table at position lnkKey" (clsymb02).
        let [key, value] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
        nothing_back(h, name)?;
        let key = key_of(h, name, key)?;
        let value = object_of(h, name, value)?;
        match at(&entries, &key) {
            Some(i) => entries[i].1 = value,
            None => entries.push((key, value)),
        }
    } else if system && (is("removeKey") || is("removeKeyz")) {
        // "If the 32 byte key lnkKey is stored in the dictionary, then remove it and its associated
        // value" (clsyst07, clsyst08).
        let [key] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        nothing_back(h, name)?;
        let key = key_of(h, name, key)?;
        if let Some(i) = at(&entries, &key) {
            entries.remove(i);
        }
    } else if !system && (is("size") || is("isEmpty") || is("finalize")) {
        // (clbagg0d, clcoll0s, clcoll0n)
        if !arguments.is_empty() {
            return wrong(format!("the method {name:?} has no parameters, but INVOKE has USING"));
        }
        if is("finalize") {
            h.finalize(object);
            return h.give_object("finalize", None);
        }
        return match is("size") {
            true => h.give_integer("size", i32::try_from(entries.len()).map_err(|_| "the SymbolTable is too large for \"size\"".to_string())?),
            false => h.give_boolean("isEmpty", entries.is_empty(), "PIC 99 COMP-5"),
        };
    } else if system {
        return wrong(format!("not supported: the method {name:?} of the SystemDictionary of the class library"));
    } else {
        return wrong(format!(
            "not supported: the method {name:?} of a SymbolTable, as its pages tell only of \"atPut\" and \"atOrNil\" of its keys, null-terminated strings (clsymb01, clsymb02), and not what its other methods do with them, in Server Express 2.0, 4.0 SP2 and 5.1 alike, of whose file symbtab.cbl Personal COBOL 1.1 has no source"
        ));
    }
    h.set_library(object, Library::Names { entries, system });
    Ok(())
}

/// [MF] What a collection is made for: "ofReferences", for objects, or "ofValues", "to store
/// values rather than objects. The type and length of data to be stored is specified by
/// lnkTemplate", "a subclass of Intrinsic for the data type, and cloned to the length of
/// data which you want to store" (clbagg0b, clseqn0t, clvalu0d); and its size.
pub fn made_for<O: Objects + ?Sized>(h: &O, which: &str, arguments: &[O::Arg], name: &str) -> Result<(Option<Template>, usize), O::Error> {
    if name.eq_ignore_ascii_case("ofReferences") {
        let [size] = arguments else { return wrong("the method \"ofReferences\" has one parameter".into()) };
        Ok((None, h.size_in("ofReferences", size)?))
    } else if name.eq_ignore_ascii_case("ofValues") {
        let [template, size] = arguments else { return wrong("the method \"ofValues\" has two parameters".into()) };
        let t = template_of(h, "ofValues", which, template)?;
        Ok((Some(t), h.size_in("ofValues", size)?))
    } else {
        wrong(format!("not supported: the method {name:?} of the class {which} of the class library"))
    }
}

/// [MF] Bag: "Use the "ofReferences" method to create an instance for storing objects"
/// (clbagg00, clbagg0a), or "ofValues" (clbagg0b). bag.cbl keeps the elements in a Dictionary
/// "ofAssociations" of the size which it is made with, where an element is a key and its count
/// the data.
pub fn to_bags<H: Host>(h: &mut H, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let (values, size) = made_for(h, "Bag", arguments, name)?;
    let made = h.new_library(Library::Bag { elements: Vec::new(), counts: Vec::new(), values, table: Table::new(size) }, false);
    h.give_object(name, Some(made))?;
    Ok(())
}

/// [MF] "add" of a Bag by `times` occurrences, as bag.cbl: it asks the Dictionary which it holds
/// "includesKey" (see `hashing::find_key`), and if the element is there "associationAt", which
/// looks for it again, and adds to its count; else "add" of a new Association, which looks for it
/// again (in `hashing::inserted`, which also grows the Dictionary).
fn bag_add<H: Host>(h: &H, method: &str, table: &mut Table, elements: &mut Vec<usize>, counts: &mut Vec<i32>, element: usize, times: i32, by: &str) -> Result<(), H::Error> {
    if let Some(r) = hashing::find_key(h, method, table, elements, element, by)?.row {
        let again = hashing::find_key(h, method, table, elements, element, by)?.row.unwrap_or(r);
        counts[again] += times;
        return Ok(());
    }
    match hashing::inserted(h, method, table, elements, element, true, by)? {
        Some(_) => counts.push(times),
        None => {
            let r = hashing::find_key(h, method, table, elements, element, by)?.row.expect("it finds the element which it holds");
            counts[r] += times;
        }
    }
    Ok(())
}

/// [MF] "remove" of a Bag by one occurrence, as bag.cbl: "includesKey", "associationAt" (which
/// looks for it again), then "setData" of the count less one, or "removeAssociation" when the
/// count is 1, which dictinry.cbl leaves to "remove" of ValueSet: "findElement" again, and
/// "fixCollisionsFrom" (see `hashing::removed`). `false` if the Bag does not have it.
fn bag_remove<H: Host>(h: &H, method: &str, table: &mut Table, elements: &mut Vec<usize>, counts: &mut Vec<i32>, element: usize, by: &str) -> Result<bool, H::Error> {
    let Some(r0) = hashing::find_key(h, method, table, elements, element, by)?.row else { return Ok(false) };
    let r = hashing::find_key(h, method, table, elements, element, by)?.row.unwrap_or(r0);
    if counts[r] == 1 {
        let found = hashing::find_key(h, method, table, elements, element, by)?;
        *table = hashing::removed(h, method, table, elements, found, true, by)?;
        elements.remove(r);
        counts.remove(r);
    } else {
        counts[r] -= 1;
    }
    Ok(true)
}

/// [MF] A message to a Bag of objects, "a collection which stores non-ordered elements"
/// (clbagg00), which compares them by "equal" as a collection does (7.1). What depends on
/// the order of its elements is not executed.
pub fn to_bag<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let returning = h.returning();
    if converts(h, object, arguments, name)? {
        return Ok(());
    }
    let Some(Library::Bag { mut elements, mut counts, values, mut table }) = h.library(object).cloned() else { unreachable!("it is a Bag") };
    let which = "a Bag";
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let total = || -> Result<i32, H::Error> {
        match counts.iter().try_fold(0i32, |sum, &c| sum.checked_add(c)) {
            Some(sum) => Ok(sum),
            None => wrong(format!("the Bag is too large for {name:?}")),
        }
    };
    if is("add") || is("addwithOccurrences") {
        // "Add anElement to this bag" (clbagg01); "Add anElement lnkOccurs times to this
        // bag" (clbagg02).
        let (e, times) = match arguments {
            [e] if is("add") => (e, 1),
            [e, times] if is("addwithOccurrences") => match h.size_in("addwithOccurrences", times)? {
                n if n <= i32::MAX as usize => (e, n as i32),
                _ => return wrong("the method \"addwithOccurrences\" takes a number of occurrences which is too large for the Bag".into()),
            },
            _ => return wrong(format!("the method {name:?} has {} parameters", if is("add") { "one" } else { "two" })),
        };
        if let Some(Given { name: to, .. }) = &returning {
            return wrong(format!("the method {name:?} gives nothing back, but INVOKE has {} after RETURNING", to));
        }
        let o = element_in(h, name, which, e, values)?;
        let before = elements.len();
        bag_add(h, name, &mut table, &mut elements, &mut counts, o, times, which)?;
        if elements.len() == before {
            h.forget(o);
        }
    } else if is("includes") || is("occurrencesOf") {
        // "Return true if this bag contains anElement" (clbagg07); "Return the number of
        // occurrences of anElement" (clbagg09): "includesKey" of the Dictionary which it holds,
        // and for the number "at" of it, which looks for the element again (bag.cbl).
        let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        let o = element_in(h, name, which, e, values)?;
        let found = hashing::find_key(h, name, &table, &elements, o, which)?.row;
        let n = match (is("includes"), found) {
            (true, Some(_)) => 1,
            (true, None) => 0,
            (false, None) => 0,
            (false, Some(r)) => counts[hashing::find_key(h, name, &table, &elements, o, which)?.row.unwrap_or(r)],
        };
        h.forget(o);
        if is("includes") {
            h.give_boolean("includes", n > 0, "PIC 99 COMP-5")?;
        } else {
            h.give_integer("occurrencesOf", n)?;
        }
    } else if is("remove") {
        // "Remove a single occurrence of anElement from this bag" (clbagg0c). What it does
        // without one, the page does not tell.
        let [e] = arguments else { return wrong("the method \"remove\" has one parameter".into()) };
        let o = element_in(h, "remove", which, e, values)?;
        let there = bag_remove(h, "remove", &mut table, &mut elements, &mut counts, o, which)?;
        h.forget(o);
        if !there {
            return wrong(decide("UOO080", h.unspecified(), format!("not supported: \"remove\" of a Bag which does not have {}, as the class library reference does not tell what it does then", h.name_of(e))));
        }
    } else if is("size") {
        // "Return the number of elements stored within this bag" (clbagg0d): all the occurrences.
        no_arguments("size")?;
        let size = total()?;
        h.give_integer("size", size)?;
    } else if is("isEmpty") {
        // "Return true (1) if this collection has nothing stored in it" (clcoll0s).
        no_arguments("isEmpty")?;
        h.give_boolean("isEmpty", counts.iter().all(|&c| c == 0), "PIC 99 COMP-5")?;
    } else if is("capacity") {
        // "Return the total number of elements capable of being stored within this
        // collection" (clcoll09): its size (collectn.cbl of Personal COBOL 1.1).
        no_arguments("capacity")?;
        let size = total()?;
        h.give_integer("capacity", size)?;
    } else if is("copy") {
        // "Return a copy of this bag" (clbagg04), whose elements "are not copied" (clcoll0d).
        no_arguments("copy")?;
        let made = h.new_library(Library::Bag { elements: elements.clone(), counts: counts.clone(), values, table: table.clone() }, false);
        h.give_object("copy", Some(made))?;
    } else if is("isIndexed") {
        // "Return true is this object is an indexed instance" (clbagg08), in PIC 9 COMP-5:
        // "non-ordered elements" (clbagg00).
        no_arguments("isIndexed")?;
        h.give_boolean("isIndexed", false, "PIC 9 COMP-5")?;
    } else if is("finalize") {
        // "Delete this bag" (clbagg06), "but not the objects stored within the collection"
        // (clcoll0e).
        no_arguments("finalize")?;
        h.finalize(object);
        h.give_object("finalize", None)?;
    } else {
        return wrong(format!("not supported: the method {name:?} of a Bag of the class library"));
    }
    if !h.is_gone(object) {
        h.set_library(object, Library::Bag { elements, counts, values, table });
    }
    Ok(())
}


/// [MF] Array, OrderedCollection and SortedCollection: "Returns a new instance of SequencedCollection capable
/// of holding lnkSize objects" (clseqn0s), or "lnkSize intrinsics of type defined by the
/// class lnkTemplate" (clseqn0t).
pub fn to_sequences<H: Host>(h: &mut H, class: &'static str, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let which = match class {
        ARRAY => "Array",
        ORDERED => "OrderedCollection",
        _ => "SortedCollection",
    };
    let (values, size) = made_for(h, which, arguments, name)?;
    // "An instance of Array with space for ten elements", which "you can't exceed ... unless
    // you send it the "grow" message"; the others "grow in size if you add more elements
    // than initially specified" (7.1).
    let library = match class {
        ARRAY => Library::Array { elements: vec![None; size], values },
        ORDERED => Library::Ordered { elements: Vec::new(), capacity: size, values, sorted: None },
        // "A SortedCollection expands to accommodate new elements if you add more than the
        // initially specified size" (clsrtd00).
        _ => Library::Ordered { elements: Vec::new(), capacity: size, values, sorted: Some(Sorted::default()) },
    };
    let made = h.new_library(library, false);
    h.give_object("ofReferences", Some(made))?;
    Ok(())
}


/// [MF] The element which an argument has for a collection of objects: not null, as what a
/// collection does with null, the class library reference does not tell.
pub fn element_of<O: Objects + ?Sized>(h: &O, method: &str, which: &str, argument: &O::Arg) -> Result<usize, O::Error> {
    match object_of(h, method, argument)? {
        Some(o) => Ok(o),
        None => wrong(format!("not supported: {method:?} of {which} with {}, which is null", h.name_of(argument))),
    }
}

/// [MF] Where the first element equal to this one is, by "equal" (7.1); `values` as of
/// `are_equal_in`.
pub fn position_of<O: Host + ?Sized>(h: &O, method: &str, all: &[usize], element: usize, values: Option<Template>) -> Result<Option<usize>, O::Error> {
    for (i, &k) in all.iter().enumerate() {
        if are_equal_in(h, method, Some(k), Some(element), values)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// [MF] How many elements are equal to this one; `values` as of `are_equal_in`.
pub fn count_of<O: Host + ?Sized>(h: &O, method: &str, all: &[usize], element: usize, values: Option<Template>) -> Result<i32, O::Error> {
    let mut n = 0;
    for &k in all {
        if are_equal_in(h, method, Some(k), Some(element), values)? {
            n += 1;
        }
    }
    Ok(n)
}

/// [MF] The elements of a SequencedCollection which is an argument, in their order: an Array, all of
/// whose elements are stored, an OrderedCollection or a SortedCollection, of the same kind of
/// elements as `values`; `None` if it is not one.
pub fn sequence_in<O: Objects + ?Sized>(h: &O, method: &str, which: &str, argument: &O::Arg, values: Option<Template>) -> Result<Option<Vec<usize>>, O::Error> {
    let Some(o) = object_of(h, method, argument)? else { return Ok(None) };
    let name = h.name_of(argument);
    let (all, of) = match h.library(o) {
        Some(Library::Ordered { sorted: Some(s), .. }) if s.is_unsorted => {
            return wrong(decide("UOO001", h.unspecified(), format!(
                "{method:?} of {which} with {name}, a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)"
            )))
        }
        Some(Library::Ordered { elements, values, .. }) => (elements.clone(), *values),
        Some(Library::Array { elements, values }) => match elements.iter().copied().collect::<Option<Vec<_>>>() {
            Some(all) => (all, *values),
            None => return wrong(decide("UOO026", h.unspecified(), format!("not supported: {method:?} of {which} with an Array which has an element which \"atPut\" did not store, as the class library reference does not tell what it holds"))),
        },
        _ => return Ok(None),
    };
    match (of, values) {
        _ if of == values => Ok(Some(all)),
        (Some(_), None) | (None, Some(_)) => wrong(format!("{method:?} of {which} with {name}: \"You can't mix objects and intrinsics inside a single collection\" (7.2)")),
        _ => wrong(decide("UOO083", h.unspecified(), format!("not supported: {method:?} of {which} with {name}, whose elements are intrinsic data of another class or size, as the class library reference does not tell what it does then"))),
    }
}

/// [MF] The positions from `from` to `to` of a SequencedCollection of `len` elements; those
/// which are not in it, or come in the other order, no page tells of.
fn range_in<O: Objects + ?Sized>(h: &O, method: &str, the: &str, from: &O::Arg, to: &O::Arg, len: usize) -> Result<Range<usize>, O::Error> {
    let (f, t) = (h.index_in(method, from)?, h.index_in(method, to)?);
    match 1 <= f && f <= t && t <= len as i128 {
        true => Ok(f as usize - 1..t as usize),
        false => wrong(decide("UOO084", h.unspecified(), format!("not supported: {method:?} from {f} to {t} of {the}, which has {len} elements, as its page does not tell what it does then"))),
    }
}

/// [MF] The methods of SequencedCollection and DynamicArrayedCollection which look for an
/// element or a subcollection, and the names of SortedCollection which leave the order of its
/// elements as it is, of those of OrderedCollection.
pub const ORDER_KEPT: &[&str] = &[
    "after", "at", "before", "capacity", "clear", "first", "last", "remove", "removeAtIndex", "removeFirst", "removeLast", "size", "includes", "occurrencesOf", "isEmpty",
    "finalize", "firstIndexOf", "lastIndexOf", "firstIndexOfIdentity", "isat", "isatIdentity", "indexOfSubCollection", "copyEmpty", "copyEmptyWithSize",
    "copyFromTo", "copyReplace", "copyReplaceAll", "copyWithOut", "reverse", "concat", "replaceSubCollection", "asArray", "asBag",
    "asValueSet", "asIdentitySet", "asOrderedCollection", "isCompatible", "removeAll", "indexOf", "containsCharacters", "isIndexed", "display",
    "AsSeparatedString", "As0ASeparatedString", "atNoGC", "atAllPut", "replaceAll",
];

/// [MF] The methods of a SequencedCollection which look for an element or a subcollection in
/// `all`; `false` if it is another one. `isat` is of a DynamicArrayedCollection only.
fn look_up<H: Host>(h: &mut H, name: &str, arguments: &[H::Arg], which: &str, the: &str, all: &[usize], values: Option<Template>) -> Result<bool, H::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let identity = is("firstIndexOfIdentity") || is("isatIdentity");
    if identity && values.is_some() {
        return wrong(decide("UOO029", h.unspecified(), format!("not supported: {name:?} of {which} \"ofValues\", whose elements have no object references to compare, as the class library reference does not tell how it compares them")));
    }
    let same = |h: &H, a: usize, b: usize| -> Result<bool, H::Error> { if identity { Ok(a == b) } else { are_equal_in(h, name, Some(a), Some(b), values) } };
    if is("firstIndexOf") || is("lastIndexOf") || is("firstIndexOfIdentity") {
        // "Return the index of the first occurrence of anElement between the index positions
        // fromIndex and toIndex. If anElement does not occur between these indices, then return
        // zero" (clseqn0h, clseqn0i); "of the last occurrence ... This method works backwards
        // through the the collection" (clseqn0p).
        let [e, from, to] = arguments else { return wrong(format!("the method {name:?} has three parameters")) };
        let range = range_in(h, name, the, from, to, all.len())?;
        let o = element_in(h, name, which, e, values)?;
        // "perform varying i from thissize by -1 until i < fromindex" (lastIndexOf of
        // sequence.cbl), stopping at the first which is equal, as "firstIndexOf" does going on.
        let order: Vec<usize> = if is("lastIndexOf") { range.rev().collect() } else { range.collect() };
        let mut found = None;
        for k in order {
            if same(h, all[k], o)? {
                found = Some(k);
                break;
            }
        }
        h.forget(o);
        h.give_integer(name, found.map_or(0, |k| k as i32 + 1))?;
    } else if is("isat") || is("isatIdentity") {
        // "Return true if anElement is at index position anIndex. Test is by value" (cldyar0i),
        // "by identity" (clseqn0m, cldyar0j). Of an index out of the bounds, the pages do not
        // tell.
        let [e, index] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
        let i = h.index_in(name, index)?;
        let Some(k) = usize::try_from(i).ok().filter(|k| (1..=all.len()).contains(k)) else {
            return wrong(decide("UOO086", h.unspecified(), format!("not supported: {name:?} with {}, which is {i}, out of the bounds of {the}, as its page does not tell what it does then", h.name_of(index))));
        };
        let o = element_in(h, name, which, e, values)?;
        let is_there = same(h, all[k - 1], o)?;
        h.forget(o);
        h.give_boolean(name, is_there, "PIC 99 COMP-5")?;
    } else if is("indexOfSubCollection") {
        // "Return the index position of the first occurrence of aCollection within this
        // SequencedCollection, starting the search at anIndex. If the subcollection is not
        // contained within this SequencedCollection, then return zero" (clseqn0q).
        let [c, index] = arguments else { return wrong("the method \"indexOfSubCollection\" has two parameters".into()) };
        let Some(sub) = sequence_in(h, name, which, c, values)? else {
            return wrong(decide("UOO087", h.unspecified(), format!("not supported: \"indexOfSubCollection\" of {which} with {}, which is not an Array, OrderedCollection or SortedCollection, as its page does not tell what it does then", h.name_of(c))));
        };
        if sub.is_empty() {
            return wrong(decide("UOO088", h.unspecified(), format!("not supported: \"indexOfSubCollection\" of {which} with {}, which is empty, as its page does not tell what it gives back then", h.name_of(c))));
        }
        let i = h.index_in(name, index)?;
        let Some(start) = usize::try_from(i).ok().filter(|k| (1..=all.len()).contains(k)) else {
            return wrong(decide("UOO086", h.unspecified(), format!("not supported: \"indexOfSubCollection\" from {}, which is {i}, out of the bounds of {the}, as its page does not tell what it does then", h.name_of(index))));
        };
        let mut found = 0;
        'at: for k in start - 1..(all.len() + 1).saturating_sub(sub.len()) {
            for (n, &s) in sub.iter().enumerate() {
                if !are_equal_in(h, name, Some(all[k + n]), Some(s), values)? {
                    continue 'at;
                }
            }
            found = k as i32 + 1;
            break;
        }
        h.give_integer(name, found)?;
    } else {
        return Ok(false);
    }
    Ok(true)
}

/// [MF] What a SequencedCollection is, for the methods which make a new one of its species: an
/// Array, or an OrderedCollection of that capacity, which is also the species of a
/// SortedCollection: "Return OrderedCollection as the species of SortedCollections" (clsrtd0d).
#[derive(Clone, Copy)]
enum Species {
    Array,
    Ordered { capacity: usize, is_sorted: bool },
}

/// [MF] The names of the methods of a SequencedCollection which make a new collection of its
/// species, and "replaceSubCollection", which `copies` executes.
pub const COPYING: &[&str] = &[
    "copyEmpty", "copyEmptyWithSize", "copyFromTo", "copyReplace", "copyReplaceAll", "copyWith", "copyWithOut", "reverse", "concat", "insertAllAfter",
    "replaceSubCollection",
];

/// [MF] Makes a collection of this species with these elements, and gives it back.
fn give_copy<H: Host>(h: &mut H, name: &str, species: Species, elements: Vec<Option<usize>>, capacity: usize, values: Option<Template>) -> Result<(), H::Error> {
    let library = match species {
        Species::Array => Library::Array { elements, values },
        Species::Ordered { .. } => Library::Ordered { elements: elements.into_iter().map(|e| e.expect("an element of an OrderedCollection")).collect(), capacity, values, sorted: None },
    };
    let made = h.new_library(library, false);
    h.give_object(name, Some(made))
}

/// [MF] The methods of Array, OrderedCollection and SortedCollection which make a new collection
/// of the species of this one (clcoll0e, clcoll0f, clseqn04 to clseqn09, clseqn0l, clseqn0x,
/// cldyar0c to cldyar0g, cldyar0q, clordc0c), and "replaceSubCollection" (clseqn0z), which
/// changes this one: `elements` are those of this one, `None` where "atPut" did not store one
/// of an Array. Where the pages are silent, they do what the class library of Personal COBOL
/// for Windows 1.1 does: sequence.cbl for an Array, dynarray.cbl and ordrdcll.cbl for the
/// others, and collectn.cbl. Gives back the new elements of this one, of "replaceSubCollection".
fn copies<H: Host>(h: &mut H, name: &str, arguments: &[H::Arg], which: &str, the: &str, elements: &[Option<usize>], species: Species, values: Option<Template>) -> Result<Option<Vec<Option<usize>>>, H::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let len = elements.len();
    // The closures below are used while `h` is changed: they keep a copy of the policy.
    let policy = h.unspecified().clone();
    let stored = || -> Result<Vec<usize>, H::Error> {
        Ok(elements.iter().copied().collect::<Option<Vec<_>>>().ok_or_else(|| {
            decide("UOO026", &policy, format!("not supported: {name:?} of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds"))
        })?)
    };
    let sequence = |h: &H, c: &H::Arg| -> Result<Vec<usize>, H::Error> {
        match sequence_in(h, name, which, c, values)? {
            Some(all) => Ok(all),
            None => wrong(decide("UOO087", h.unspecified(), format!(
                "not supported: {name:?} of {which} with {}, which is not an Array, OrderedCollection or SortedCollection, as its page does not tell in which order the elements of another collection come",
                h.name_of(c)
            ))),
        }
    };
    let is_ordered = matches!(species, Species::Ordered { .. });
    if let Species::Ordered { is_sorted: true, .. } = species {
        if is("replaceSubCollection") {
            // That of SequencedCollection stores the elements with "atPut" (sequence.cbl of
            // Personal COBOL 1.1): "Raise an exception as SortedCollections should not implement
            // this method" (clsrtd05).
            return raised("SortedCollections should not implement \"atPut\", which \"replaceSubCollection\" sends".into());
        }
    }
    // What "copyEmptyWithSize" makes: an Array of that size, or an OrderedCollection of that
    // capacity (collectn.cbl of Personal COBOL 1.1 sends "ofValues" to the species).
    let empty = |n: usize| if is_ordered { Vec::new() } else { vec![None; n] };
    if is("copyEmpty") || is("copyEmptyWithSize") {
        // "Returns a new collection of the same species and size, and ready to store the same
        // kind of elements as this collection" (clcoll0e); "However create it with a
        // different size" (clcoll0f).
        let n = match arguments {
            [] if is("copyEmpty") => len,
            [n] if is("copyEmptyWithSize") => h.size_in(name, n)?,
            _ => return wrong(format!("the method {name:?} has {} parameters", if is("copyEmpty") { "no" } else { "one" })),
        };
        give_copy(h, name, species, empty(n), n, values)?;
    } else if is("copyFromTo") {
        // "Returns a new Sequenced collection which is a subset of this SequencedCollection
        // determined by the indices fromIndex and toIndex" (clseqn05); "of the same species"
        // (cldyar0c).
        let [from, to] = arguments else { return wrong("the method \"copyFromTo\" has two parameters".into()) };
        let range = range_in(h, name, the, from, to, len)?;
        let all = stored()?;
        let n = range.len();
        give_copy(h, name, species, all[range].iter().map(|&e| Some(e)).collect(), n, values)?;
    } else if is("copyReplace") {
        // "Return a copy of the receiver with the elements between fromIndex and toIndex
        // replaced by the contents of a collection" (clseqn06, cldyar0d).
        let [from, to, c] = arguments else { return wrong("the method \"copyReplace\" has three parameters".into()) };
        let range = range_in(h, name, the, from, to, len)?;
        let all = stored()?;
        let other = sequence(h, c)?;
        let mut made: Vec<usize> = all[..range.start].to_vec();
        made.extend(other);
        made.extend(&all[range.end..]);
        let n = made.len();
        give_copy(h, name, species, made.into_iter().map(Some).collect(), n, values)?;
    } else if is("copyReplaceAll") {
        // "Replaces all the occurrences of aCollection within this SequencedCollection with
        // aCollection2 returning aNewCollection" (clseqn07, cldyar0e). That of
        // SequencedCollection looks for the next occurrence after the last one; that of
        // DynamicArrayedCollection from the position after where the last one begins, and
        // then adds what is between them (sequence.cbl and dynarray.cbl of Personal COBOL 1.1).
        let [c, c2] = arguments else { return wrong("the method \"copyReplaceAll\" has two parameters".into()) };
        let all = stored()?;
        let sub = sequence(h, c)?;
        let by = sequence(h, c2)?;
        if sub.is_empty() {
            return wrong(decide("UOO088", h.unspecified(), format!("not supported: \"copyReplaceAll\" of {which} with {}, which is empty, as its page does not tell what it replaces then", h.name_of(c))));
        }
        let mut found = Vec::new();
        let mut k = 0;
        'at: while k + sub.len() <= all.len() {
            for (n, &s) in sub.iter().enumerate() {
                if !are_equal_in(h, name, Some(all[k + n]), Some(s), values)? {
                    k += 1;
                    continue 'at;
                }
            }
            found.push(k);
            k += if is_ordered { 1 } else { sub.len() };
        }
        if found.windows(2).any(|w| w[1] < w[0] + sub.len()) {
            return wrong(decide("UOO093", h.unspecified(), format!(
                "not supported: \"copyReplaceAll\" of {which} in which occurrences of {} overlap, as its page does not tell which it replaces (cldyar0e)",
                h.name_of(c)
            )));
        }
        let mut made = Vec::new();
        let mut at = 0;
        for &f in &found {
            made.extend(&all[at..f]);
            made.extend(&by);
            at = f + sub.len();
        }
        made.extend(&all[at..]);
        // dynarray.cbl makes it with twice the size of this one.
        let n = if is_ordered { 2 * len } else { made.len() };
        give_copy(h, name, species, made.into_iter().map(Some).collect(), n, values)?;
    } else if is("copyWith") {
        // "Return a new collection which is a copy of this sequenced collection with the
        // additional element anElement" (clseqn08, cldyar0f): of an OrderedCollection, a copy,
        // of its capacity, to which it is added (dynarray.cbl of Personal COBOL 1.1).
        let [e] = arguments else { return wrong("the method \"copyWith\" has one parameter".into()) };
        let mut made = stored()?;
        made.push(element_in(h, name, which, e, values)?);
        let n = match species {
            Species::Ordered { capacity, .. } => capacity,
            Species::Array => made.len(),
        };
        give_copy(h, name, species, made.into_iter().map(Some).collect(), n, values)?;
    } else if is("copyWithOut") {
        // "Return a new collection which is a copy of this sequenced collection without the
        // elements that are equal to anElement" (clseqn09, cldyar0g); an OrderedCollection of
        // the size of this one, by "copyEmpty" (dynarray.cbl of Personal COBOL 1.1).
        let [e] = arguments else { return wrong("the method \"copyWithOut\" has one parameter".into()) };
        let all = stored()?;
        let o = element_in(h, name, which, e, values)?;
        let mut made = Vec::new();
        for &k in &all {
            if !are_equal_in(h, name, Some(k), Some(o), values)? {
                made.push(Some(k));
            }
        }
        h.forget(o);
        let n = if is_ordered { len } else { made.len() };
        give_copy(h, name, species, made, n, values)?;
    } else if is("reverse") {
        // "Return a new collection which is of the same species as this sequenced collection,
        // and with the same contents, but in reverse order" (clseqn0x, cldyar0q).
        if !arguments.is_empty() {
            return wrong("the method \"reverse\" has no parameters, but INVOKE has USING".into());
        }
        let mut made = stored()?;
        made.reverse();
        give_copy(h, name, species, made.into_iter().map(Some).collect(), len, values)?;
    } else if is("insertAllAfter") {
        // "Return a new collection with the elements of aCollection inserted after the index
        // position anIndex. If anIndex = zero then the elements are inserted at the beginning
        // of the collection" (clseqn0l, clordc0c).
        let [index, c] = arguments else { return wrong("the method \"insertAllAfter\" has two parameters".into()) };
        let i = h.index_in(name, index)?;
        let Some(at) = usize::try_from(i).ok().filter(|&k| k <= len) else {
            return wrong(decide("UOO086", h.unspecified(), format!("not supported: \"insertAllAfter\" after {}, which is {i}, out of the bounds of {the}, as its page does not tell what it does then", h.name_of(index))));
        };
        let all = stored()?;
        let other = sequence(h, c)?;
        let mut made: Vec<usize> = all[..at].to_vec();
        made.extend(other);
        made.extend(&all[at..]);
        let n = made.len();
        give_copy(h, name, species, made.into_iter().map(Some).collect(), n, values)?;
    } else if is("concat") {
        // "Return a new collection containing the elements of this collection concatenated
        // with the elements of aCollection" (clseqn04): of the species of aCollection, to
        // which it sends "insertAllAfter" with zero and this one (sequence.cbl of Personal
        // COBOL 1.1), which a SortedCollection "should not implement" (clsrtd08).
        let [c] = arguments else { return wrong("the method \"concat\" has one parameter".into()) };
        let all = stored()?;
        let kind = match object_of(h, name, c)?.and_then(|o| h.library(o)) {
            Some(Library::Array { .. }) => Some(Species::Array),
            Some(Library::Ordered { sorted: None, capacity, .. }) => Some(Species::Ordered { capacity: *capacity, is_sorted: false }),
            Some(Library::Ordered { sorted: Some(_), .. }) => None,
            _ => return wrong(decide("UOO087", h.unspecified(), format!("not supported: \"concat\" of {which} with {}, which is not an Array, OrderedCollection or SortedCollection, as its page does not tell in which order the elements of another collection come", h.name_of(c)))),
        };
        let Some(kind) = kind else {
            return raised("SortedCollections should not implement \"insertAllAfter\", which \"concat\" sends to the collection which it is given".into());
        };
        let mut made = all;
        made.extend(sequence(h, c)?);
        let n = made.len();
        give_copy(h, name, kind, made.into_iter().map(Some).collect(), n, values)?;
    } else if is("replaceSubCollection") {
        // "Replace the contents of this collection between the indices toIndex and fromIndex
        // with the contents of aCollection starting at fromSource" (clseqn0z). With fewer
        // elements from fromSource than between the indices, sequence.cbl of Personal COBOL
        // 1.1 raises exception 4, "Size of the replacement collection does not match size
        // indicated by indices" (oocobol.err).
        let [from, to, c, source] = arguments else { return wrong("the method \"replaceSubCollection\" has four parameters".into()) };
        if let Some(Given { name: to, .. }) = &h.returning() {
            return wrong(format!("the method \"replaceSubCollection\" gives nothing back, but INVOKE has {to} after RETURNING"));
        }
        let range = range_in(h, name, the, from, to, len)?;
        let other = sequence(h, c)?;
        let s = h.index_in(name, source)?;
        let Some(start) = usize::try_from(s).ok().filter(|&k| k >= 1) else {
            return wrong(decide("UOO086", h.unspecified(), format!("not supported: \"replaceSubCollection\" from {}, which is {s}, as its page does not tell what it does then", h.name_of(source))));
        };
        if other.len() + 1 < start + range.len() {
            return raised(format!("Size of the replacement collection does not match size indicated by indices, for \"replaceSubCollection\" of {} elements from {} of {}, which has {}", range.len(), start, h.name_of(c), other.len()));
        }
        let mut made = elements.to_vec();
        for (n, k) in range.enumerate() {
            made[k] = Some(other[start - 1 + n]);
        }
        return Ok(Some(made));
    } else {
        unreachable!("one of COPYING")
    }
    Ok(None)
}

/// [MF] The methods of Collection which Bag, ValueSet, IdentitySet, Array, OrderedCollection and
/// SortedCollection inherit, as `converts` executes them.
pub const CONVERTING: &[&str] = &[
    "asArray", "asBag", "asValueSet", "asIdentitySet", "asOrderedCollection", "isCompatible", "addAll", "removeAll", "indexOf", "containsCharacters", "isIndexed",
    "display", "AsSeparatedString", "As0ASeparatedString",
];

/// [MF] The methods of Collection which Bag, ValueSet, IdentitySet, Array, OrderedCollection and
/// SortedCollection inherit (clcoll03 to clcoll06, clcoll08, clcoll0c, clcoll0i, clcoll0q, clcoll0r,
/// clcoll0t, clcoll0y, clcoll0z, clcoll12, cldyar02), as collectn.cbl of Personal COBOL for
/// Windows 1.1 has them where the pages are silent: "asArray" and the others make a new
/// collection with "withAll", that is "ofValues" with the template and the size of this one, and
/// "addAll" (clcoll14), which sends "add" with each element; "removeAll" sends "remove". What
/// depends on the order of the elements of a Bag, a ValueSet or an IdentitySet is not executed,
/// as no page tells it. `false` if it is another method. A SortedCollection gets "addAll" of its
/// own, which sorts.
pub fn converts<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<bool, H::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let library = h.library(object).cloned().expect("it is one of the class library");
    // A Bag is not indexed (clbagg08).
    if !CONVERTING.iter().any(|m| is(m)) || (is("isIndexed") && matches!(library, Library::Bag { .. })) {
        return Ok(false);
    }
    let (elements, values, which, the, is_ordered): (Vec<Option<usize>>, Option<Template>, &str, &str, bool) = match &library {
        Library::Bag { elements, counts, values, .. } => {
            // Its elements as many times as it holds each, as "do" of a Bag passes them.
            let mut all = Vec::new();
            for (&e, &c) in elements.iter().zip(counts.iter()) {
                all.extend(std::iter::repeat(Some(e)).take(c.max(0) as usize));
            }
            (all, *values, "a Bag", "the Bag", false)
        }
        Library::Set { elements, identity, values, .. } => {
            let (which, the) = if *identity { ("an IdentitySet", "the IdentitySet") } else { ("a ValueSet", "the ValueSet") };
            (elements.iter().map(|&e| Some(e)).collect(), *values, which, the, false)
        }
        Library::Array { elements, values } => (elements.clone(), *values, "an Array", "the Array", true),
        Library::Ordered { elements, values, sorted, .. } => {
            let (which, the) = if sorted.is_some() { ("a SortedCollection", "the SortedCollection") } else { ("an OrderedCollection", "the OrderedCollection") };
            (elements.iter().map(|&e| Some(e)).collect(), *values, which, the, true)
        }
        _ => unreachable!("a collection"),
    };
    let returning = h.returning();
    let no_arguments = || -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {name:?} has no parameters, but INVOKE has USING")),
    } };
    let nothing_back = || -> Result<(), H::Error> { match &returning {
        Some(Given { name: to, .. }) => wrong(format!("the method {name:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    } };
    // The closures below are used while `h` is changed: they keep a copy of the policy.
    let policy = h.unspecified().clone();
    let stored = || -> Result<Vec<usize>, H::Error> {
        Ok(elements.iter().copied().collect::<Option<Vec<_>>>().ok_or_else(|| {
            decide("UOO026", &policy, format!("not supported: {name:?} of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds"))
        })?)
    };
    let unordered = || wrong::<bool, H::Error>(format!("not supported: {name:?} of {which}, which \"stores non-ordered elements\" (clbagg00, clvalu00), as no page tells in which order it gives them"));
    if is("asBag") || is("asValueSet") || is("asIdentitySet") {
        // "Returns an instance of Bag", "of ValueSet", "of IdentitySet with the same elements as
        // this collection" (clcoll04, clcoll08, clcoll05).
        no_arguments()?;
        let all = stored()?;
        let made = if is("asBag") {
            // "withAll" of collectn.cbl: a Bag of the size of this collection, to which "addAll"
            // sends "add" with each element.
            let mut elements = Vec::new();
            let mut counts = Vec::new();
            let mut table = Table::new(all.len());
            for &e in &all {
                bag_add(h, name, &mut table, &mut elements, &mut counts, e, 1, "a Bag")?;
            }
            Library::Bag { elements, counts, values, table }
        } else {
            let identity = is("asIdentitySet");
            if identity && values.is_some() {
                return wrong(decide("UOO029", h.unspecified(), format!("not supported: \"asIdentitySet\" of {which} \"ofValues\", as an IdentitySet of intrinsic data has no object references to compare, and the class library reference does not tell how it compares them")));
            }
            let which = if identity { "an IdentitySet" } else { "a ValueSet" };
            let mut members = Vec::new();
            let mut table = Table::new(all.len());
            for &e in &all {
                set_insert(h, name, &mut table, &mut members, e, identity, which)?;
            }
            Library::Set { elements: members, identity, values, table }
        };
        let made = h.new_library(made, false);
        h.give_object(name, Some(made))?;
    } else if is("asArray") || is("asOrderedCollection") {
        // "Returns a copy of this collection stored as anArray" (clcoll03); "Returns an instance
        // of OrderedCollection with the same elements as this collection" (clcoll12). Of an
        // Array, "asArray" is "basicCopy" (array.cbl of Personal COBOL 1.1).
        no_arguments()?;
        // With one element or none there is no order to choose.
        if !is_ordered && elements.len() > 1 {
            return unordered();
        }
        let made = match is("asArray") {
            true => Library::Array { elements: elements.clone(), values },
            false => Library::Ordered { elements: stored()?, capacity: elements.len(), values, sorted: None },
        };
        let made = h.new_library(made, false);
        h.give_object(name, Some(made))?;
    } else if is("isCompatible") {
        // "Return true if this collection and aCollection are compatible" (clcoll0r): of the
        // same template (collectn.cbl of Personal COBOL 1.1).
        let [c] = arguments else { return wrong("the method \"isCompatible\" has one parameter".into()) };
        let other = match object_of(h, name, c)?.and_then(|o| h.library(o)) {
            Some(Library::Bag { values, .. } | Library::Set { values, .. } | Library::Array { values, .. } | Library::Ordered { values, .. }) => *values,
            _ => return wrong(decide("UOO099", h.unspecified(), format!("not supported: \"isCompatible\" of {which} with {}, which is not a Bag, ValueSet, IdentitySet, Array, OrderedCollection or SortedCollection, as the class library reference does not tell what the template of another object is", h.name_of(c)))),
        };
        h.give_boolean(name, other == values, "PIC 99 COMP-5")?;
    } else if is("addAll") || is("removeAll") {
        // "If aCollection is compatible with this collection then add all the elements in
        // aCollection to this collection" (clcoll02), "remove all the elements" (clcoll0y);
        // "Append the contents of aCollection to this Collection" (cldyar02). They send "add"
        // or "remove" with each element (collectn.cbl of Personal COBOL 1.1), which an Array
        // does not take (clarrd01, clseqn0v).
        let [c] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        nothing_back()?;
        let members = if is_ordered && !matches!(library, Library::Array { .. }) {
            match sequence_in(h, name, which, c, values)? {
                Some(all) => all,
                None => return wrong(format!("not supported: {name:?} of {which} with {}, which is not an Array, OrderedCollection or SortedCollection, as no page tells in which order it gives its elements", h.name_of(c))),
            }
        } else {
            members_for_set(h, name, which, c, values)?.0
        };
        let mut library = library;
        match &mut library {
            Library::Array { .. } if !members.is_empty() && is("addAll") => return raised("elements cannot be added to an Array with \"add\", which \"addAll\" sends".into()),
            Library::Array { .. } if !members.is_empty() => return raised("elements cannot be removed from Sequenced collections, with \"remove\", which \"removeAll\" sends".into()),
            Library::Array { .. } => {}
            Library::Ordered { elements, .. } if is("addAll") => elements.extend(members),
            Library::Bag { elements, counts, table, .. } if is("addAll") => {
                for m in members {
                    bag_add(h, name, table, elements, counts, m, 1, "a Bag")?;
                }
            }
            Library::Set { elements, identity, table, .. } if is("addAll") => {
                for m in members {
                    set_insert(h, name, table, elements, m, *identity, which)?;
                }
            }
            Library::Ordered { elements, .. } => {
                for m in members {
                    match position_of(h, name, elements, m, values)? {
                        Some(i) => drop(elements.remove(i)),
                        None => return raised(format!("{the} does not have an element of {} for \"remove\", which \"removeAll\" sends", h.name_of(c))),
                    }
                }
            }
            Library::Bag { elements, counts, table, .. } => {
                for m in members {
                    if !bag_remove(h, name, table, elements, counts, m, "a Bag")? {
                        return wrong(decide("UOO080", h.unspecified(), format!("not supported: \"removeAll\" of a Bag which does not have an element of {}, as the class library reference does not tell what \"remove\" does then", h.name_of(c))));
                    }
                }
            }
            Library::Set { elements, identity, table, .. } => {
                for m in members {
                    let found = set_find(h, name, table, elements, m, *identity, which)?;
                    match found.row {
                        Some(i) => {
                            if !*identity {
                                *table = hashing::removed(h, name, table, elements, found, true, which)?;
                            }
                            elements.remove(i);
                        }
                        None => return raised(format!("{the} does not have an element of {} for \"remove\", which \"removeAll\" sends", h.name_of(c))),
                    }
                }
            }
            _ => unreachable!("a collection"),
        }
        h.set_library(object, library);
    } else if is("indexOf") {
        // "Returns the first Index of lnkElement within this collection" (clcoll0q), in PIC
        // 9(9) COMP-5: "firstIndexOf" from 1 to the size, which gives back zero if it is not
        // there (collectn.cbl of Personal COBOL 1.1, clseqn0h).
        let [e] = arguments else { return wrong("the method \"indexOf\" has one parameter".into()) };
        if !is_ordered {
            return wrong(format!("not supported: \"indexOf\" of {which}, which has no index positions, and does not understand \"firstIndexOf\", which collectn.cbl of Personal COBOL 1.1 sends"));
        }
        let all = stored()?;
        let o = element_in(h, name, which, e, values)?;
        let found = position_of(h, name, &all, o, values)?;
        h.forget(o);
        h.give_word(name, found.map_or(0, |k| k as u32 + 1))?;
    } else if is("containsCharacters") {
        // "Returns true (1) if this type of collection contains characters" (clcoll0c), which
        // collectn.cbl of Personal COBOL 1.1 asks the template.
        no_arguments()?;
        match values {
            Some(t) if t.intrinsic == Intrinsic::PicX => h.give_boolean(name, true, "PIC 99 COMP-5")?,
            Some(t) => return wrong(format!("not supported: \"containsCharacters\" of {which} \"ofValues\" of {}, which collectn.cbl of Personal COBOL 1.1 asks the template, and no page tells what {} gives back", t.intrinsic.name(), t.intrinsic.name())),
            None => return wrong(format!("not supported: \"containsCharacters\" of {which} \"ofReferences\", which has no template, which collectn.cbl of Personal COBOL 1.1 asks")),
        }
    } else if is("isIndexed") {
        // "Return true (1) if this object is an indexed instance" (clcoll0t), in PIC 9 COMP-5:
        // true for all but a Bag (collectn.cbl and bag.cbl of Personal COBOL 1.1, clbagg08).
        no_arguments()?;
        h.give_boolean(name, true, "PIC 9 COMP-5")?;
    } else if is("display") {
        // "Display the contents of this collection on the screen" (clcoll0i): "(", then each
        // element, which displays itself, and a space, then ")", without ending the line
        // (collectn.cbl of Personal COBOL 1.1).
        no_arguments()?;
        nothing_back()?;
        if !is_ordered {
            return unordered();
        }
        let all = stored()?;
        let mut shown = b"(".to_vec();
        for &e in &all {
            match h.library(e) {
                Some(Library::Characters(bytes, _)) => shown.extend(bytes),
                Some(Library::Value(t, bytes)) if t.intrinsic == Intrinsic::PicX => shown.extend(bytes),
                _ => return wrong(format!("not supported: \"display\" of {which} with an element which is not a CharacterArray, a ByteArray or cobolpicx data, which display themselves (clchar0k, clbyar0j, clpicx0f)")),
            }
            shown.push(b' ');
        }
        shown.push(b')');
        h.write_out(&shown)?;
    } else {
        // "Convert this collection of CharacterArrays to a single CharacterArray separated by
        // lnkString" (clcoll06); "separated by the linefeed character. Each element must be an
        // instance of CharacterArray" (clcoll0z): each followed by it but the last
        // (collectn.cbl of Personal COBOL 1.1).
        let separator = if is("As0ASeparatedString") {
            no_arguments()?;
            vec![0x0A]
        } else {
            let [s] = arguments else { return wrong("the method \"AsSeparatedString\" has one parameter".into()) };
            match object_of(h, name, s)?.and_then(|o| h.library(o)) {
                Some(Library::Characters(bytes, Text::CharacterArray)) => bytes.clone(),
                _ => return wrong(format!("not supported: \"AsSeparatedString\" with {}, which is not a CharacterArray, as clcoll06 tells of no other", h.name_of(s))),
            }
        };
        if !is_ordered {
            return unordered();
        }
        let all = stored()?;
        if all.is_empty() {
            return wrong(decide("UOO101", h.unspecified(), format!("not supported: {name:?} of {which} which is empty, as its page does not tell what it gives back then")));
        }
        let mut made = Vec::new();
        for (k, &e) in all.iter().enumerate() {
            match h.library(e) {
                Some(Library::Characters(bytes, Text::CharacterArray)) => made.extend(bytes),
                _ => return wrong(format!("not supported: {name:?} of {which} with an element which is not a CharacterArray: \"Each element must be an instance of CharacterArray\" (clcoll0z)")),
            }
            if k + 1 < all.len() {
                made.extend(&separator);
            }
        }
        let made = h.new_library(Library::Characters(made, Text::CharacterArray), false);
        h.give_object(name, Some(made))?;
    }
    Ok(true)
}

/// [MF] "Replace all the occurrences of anElement between the indices fromIndex and toIndex with
/// anElement2" (clseqn0w), by "equal".
fn replace_all<H: Host>(h: &mut H, arguments: &[H::Arg], which: &str, the: &str, all: &mut [usize], values: Option<Template>) -> Result<(), H::Error> {
    let [e, e2, from, to] = arguments else { return wrong("the method \"replaceAll\" has four parameters".into()) };
    let range = range_in(h, "replaceAll", the, from, to, all.len())?;
    // What replaces them is checked first, as the element looked for is made last.
    let replacing = match values {
        None => Some(element_of(h, "replaceAll", which, e2)?),
        Some(t) => {
            value_bytes(h, "replaceAll", which, e2, t)?;
            None
        }
    };
    let o = element_in(h, "replaceAll", which, e, values)?;
    let mut found = Vec::new();
    for k in range {
        if are_equal_in(h, "replaceAll", Some(all[k]), Some(o), values)? {
            found.push(k);
        }
    }
    h.forget(o);
    if !found.is_empty() {
        let o2 = match replacing {
            Some(o2) => o2,
            None => element_in(h, "replaceAll", which, e2, values)?,
        };
        found.into_iter().for_each(|k| all[k] = o2);
    }
    Ok(())
}

/// [MF] A message to an Array of objects, "an indexed collection of objects" whose "indices
/// ... range in value between 1 and the size of the array" (clarry00). An element which
/// "atPut" did not store holds what the reference does not tell, so it is not used.
pub fn to_array<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let returning = h.returning();
    if converts(h, object, arguments, name)? {
        return Ok(());
    }
    let Some(Library::Array { mut elements, values }) = h.library(object).cloned() else { unreachable!("it is an Array") };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let at = |this: &H, m: &str, a: &H::Arg, elements: &[Option<usize>]| -> Result<usize, H::Error> {
        let i = this.index_in(m, a)?;
        match usize::try_from(i) {
            Ok(i) if (1..=elements.len()).contains(&i) => Ok(i - 1),
            _ => raised(format!("{} is {i}, which is outside the bounds of the Array, 1 to {}, for {m:?}", h.name_of(a), elements.len())),
        }
    };
    // The closures below are used while `h` is changed: they keep a copy of the policy.
    let policy = h.unspecified().clone();
    let stored = |m: &str, elements: &[Option<usize>]| -> Result<Vec<usize>, H::Error> {
        Ok(elements.iter().copied().collect::<Option<Vec<_>>>().ok_or_else(|| {
            decide("UOO026", &policy, format!("not supported: {m:?} of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds"))
        })?)
    };
    let unstored = |m: &str| wrong::<(), H::Error>(decide("UOO026", &policy, format!("not supported: {m:?} of an element of an Array which \"atPut\" did not store, as the class library reference does not tell what it holds")));
    if is("atPut") {
        // "Store aValue at position anIndex. Raise an exception if anIndex is outside the
        // bounds of the array" (clarry02).
        let [index, value] = arguments else { return wrong("the method \"atPut\" has two parameters".into()) };
        let i = at(h, "atPut", index, &elements)?;
        elements[i] = Some(element_in(h, "atPut", "an Array", value, values)?);
    } else if is("at") || is("first") || is("last") {
        // "Return the element at index position anIndex. Raise an exception if anIndex is
        // outside the bounds of the array" (clarry01); "the first element" (clseqn0g) and
        // "the last element" (clseqn0o), of an Array which has one.
        let i = match arguments {
            [index] if is("at") => at(h, "at", index, &elements)?,
            [] if !is("at") && !elements.is_empty() => if is("first") { 0 } else { elements.len() - 1 },
            [] if !is("at") => return wrong(decide("UOO101", h.unspecified(), format!("not supported: {name:?} of an Array of size 0, as the class library reference does not tell what it does then"))),
            _ => return wrong(format!("the method {name:?} has {} parameters", if is("at") { "one" } else { "no" })),
        };
        let Some(e) = elements[i] else { return unstored(name) };
        give_element(h, name, Some(e), values)?;
    } else if is("size") {
        // "Return the number of elements stored within this collection" (clseqn11): the size
        // of the array, once all of them are stored.
        no_arguments("size")?;
        let all = stored("size", &elements)?;
        let size = i32::try_from(all.len()).map_err(|_| String::from("the Array is too large for \"size\""))?;
        h.give_integer("size", size)?;
    } else if is("includes") || is("occurrencesOf") {
        // "Return the number of elements anElement is equal to" (clseqn0r); "You can use
        // "occurrencesOf" and "includes" on indexed collections as well" (7.1). Those of
        // Collection: "Returns true (1) if this collection includes anElement", "the number of
        // times anElement occurs within this collection" (clcoll0p, clcoll0u).
        let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        let all = stored(name, &elements)?;
        let o = element_in(h, name, "an Array", e, values)?;
        // "includes" of collectn.cbl sends "isAt" from the first until one is true; "occurrencesOf"
        // of sequence.cbl, "firstIndexOf" after each one found, so to each element once.
        let n = match is("includes") {
            true => i32::from(position_of(h, name, &all, o, values)?.is_some()),
            false => count_of(h, name, &all, o, values)?,
        };
        h.forget(o);
        if is("includes") {
            h.give_boolean("includes", n > 0, "PIC 99 COMP-5")?;
        } else {
            h.give_integer("occurrencesOf", n)?;
        }
    } else if is("growTo") {
        // "Cause this Sequenced collection to become larger or smaller according to the
        // requiredSize parameter" (clseqn0k). What it gives back, the page does not tell.
        let [size] = arguments else { return wrong("the method \"growTo\" has one parameter".into()) };
        if let Some(Given { name: to, .. }) = &returning {
            return wrong(decide("UOO105", h.unspecified(), format!("not supported: \"growTo\" with {} after RETURNING, as the class library reference does not tell what it gives back", to)));
        }
        let size = h.size_in("growTo", size)?;
        elements.resize(size, None);
    } else if is("atAllPut") || is("replaceAll") {
        if let Some(Given { name: to, .. }) = &returning {
            return wrong(format!("the method {name:?} gives nothing back, but INVOKE has {to} after RETURNING"));
        }
        if is("atAllPut") {
            // "Place anElement at every indexable position of this SequencedCollection" (clseqn01).
            let [e] = arguments else { return wrong("the method \"atAllPut\" has one parameter".into()) };
            let o = element_in(h, "atAllPut", "an Array", e, values)?;
            if elements.is_empty() {
                h.forget(o);
            }
            elements.iter_mut().for_each(|x| *x = Some(o));
        } else {
            let mut all = stored("replaceAll", &elements)?;
            replace_all(h, arguments, "an Array", "the Array", &mut all, values)?;
            elements = all.into_iter().map(Some).collect();
        }
    } else if ["firstIndexOf", "lastIndexOf", "firstIndexOfIdentity", "isatIdentity", "indexOfSubCollection"].iter().any(|m| is(m)) {
        let all = stored(name, &elements)?;
        look_up(h, name, arguments, "an Array", "the Array", &all, values)?;
    } else if COPYING.iter().any(|m| is(m)) {
        if let Some(made) = copies(h, name, arguments, "an Array", "the Array", &elements, Species::Array, values)? {
            elements = made;
        }
    } else if is("add") {
        // "Raise an exception as elements cannot be added to instances of
        // ArrayedCollection" (clarrd01).
        return raised("elements cannot be added to an Array with \"add\"".into());
    } else if is("remove") {
        // "Raise an exception as elements cannot be removed from Sequenced collections"
        // (clseqn0v).
        return raised("elements cannot be removed from Sequenced collections, with \"remove\"".into());
    } else if is("grow") {
        // "Cause this Sequenced collection to become larger" (clseqn0j): to twice ten more
        // than its capacity, which is its size, with low-values in the new positions
        // (sequence.cbl and collectn.cbl of Personal COBOL 1.1), which "atPut" did not store.
        no_arguments("grow")?;
        if let Some(Given { name: to, .. }) = &returning {
            return wrong(format!("the method \"grow\" gives nothing back, but INVOKE has {to} after RETURNING"));
        }
        elements.resize(2 * (elements.len() + 10), None);
    } else if is("capacity") {
        // "Return the total number of elements capable of being stored within this
        // collection" (clcoll09): its size (collectn.cbl of Personal COBOL 1.1).
        no_arguments("capacity")?;
        let size = i32::try_from(elements.len()).map_err(|_| String::from("the Array is too large for \"capacity\""))?;
        h.give_integer("capacity", size)?;
    } else if is("finalize") {
        // "but not the objects stored within the collection" (clcoll0n).
        no_arguments("finalize")?;
        h.finalize(object);
        h.give_object("finalize", None)?;
    } else {
        return wrong(format!("not supported: the method {name:?} of an Array of the class library"));
    }
    if !h.is_gone(object) {
        h.set_library(object, Library::Array { elements, values });
    }
    Ok(())
}

/// [MF] A message to an OrderedCollection of objects, which "manages the storage of
/// elements in the order in which they were added" and can "grow dynamically" (clordc00):
/// "you can't use "atPut" until you have added elements" (7.1).
pub fn to_ordered<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let returning = h.returning();
    if converts(h, object, arguments, name)? {
        return Ok(());
    }
    let Some(Library::Ordered { mut elements, capacity, values, sorted }) = h.library(object).cloned() else { unreachable!("it is an OrderedCollection") };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let (which, the) = if sorted.is_some() { ("a SortedCollection", "the SortedCollection") } else { ("an OrderedCollection", "the OrderedCollection") };
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let nothing_back = |m: &str| -> Result<(), H::Error> { match &returning {
        Some(Given { name: to, .. }) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    } };
    let at = |this: &H, m: &str, a: &H::Arg, len: usize| -> Result<usize, H::Error> {
        let i = this.index_in(m, a)?;
        match usize::try_from(i) {
            Ok(i) if (1..=len).contains(&i) => Ok(i - 1),
            _ => raised(format!("{} is {i}, which is out of the bounds of {the}, 1 to {len}, for {m:?}", h.name_of(a))),
        }
    };
    let number = |this: &H, m: &str, a: &H::Arg, len: usize| -> Result<usize, H::Error> {
        let n = this.size_in(m, a)?;
        if n > len {
            return raised(format!("{m:?} of {n} elements of {which} which has {len}"));
        }
        Ok(n)
    };
    if is("add") || is("addLast") || is("addFirst") {
        // "Add anElement to this Collection" (cldyar01); "Store anElement at the end"
        // (clordc08) or "at the beginning of this OrderedCollection" (clordc07).
        let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        nothing_back(name)?;
        let o = element_in(h, name, which, e, values)?;
        if is("addFirst") {
            elements.insert(0, o);
        } else {
            elements.push(o);
        }
    } else if is("addAfterIndex") || is("addBeforeIndex") {
        // "Stores anElement within this OrderedCollection immediately after" or "before the
        // index position anIndex. Raise an exception if the anIndex is out of bounds"
        // (clordc02, clordc06).
        let [e, index] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
        nothing_back(name)?;
        let i = at(h, name, index, elements.len())?;
        let o = element_in(h, name, which, e, values)?;
        elements.insert(if is("addAfterIndex") { i + 1 } else { i }, o);
    } else if is("addAfter") || is("addBefore") {
        // "Store anElement within this OrderedCollection immediately after" or "before the
        // first occurrence of anElement2. Raise an exception if this collection does not
        // contain" it (clordc01, clordc05).
        let [e, e2] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
        nothing_back(name)?;
        let o = element_in(h, name, which, e, values)?;
        let o2 = element_in(h, name, which, e2, values)?;
        let Some(i) = position_of(h, name, &elements, o2, values)? else {
            return raised(format!("{the} does not contain {} for {name:?}", h.name_of(e2)));
        };
        h.forget(o2);
        elements.insert(if is("addAfter") { i + 1 } else { i }, o);
    } else if is("after") || is("before") {
        // "Return the element which appears after" or "before anElement. Raise an exception
        // if this collection does not contain anElement or if no element occurs" there
        // (cldyar03, cldyar07).
        let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        let o = element_in(h, name, which, e, values)?;
        let Some(i) = position_of(h, name, &elements, o, values)? else {
            return raised(format!("{the} does not contain {} for {name:?}", h.name_of(e)));
        };
        h.forget(o);
        let found = if is("after") { elements.get(i + 1) } else { i.checked_sub(1).and_then(|k| elements.get(k)) };
        let Some(&found) = found else {
            return raised(format!("no element of {the} occurs {name} {}", h.name_of(e)));
        };
        give_element(h, name, Some(found), values)?;
    } else if is("at") || is("atPut") || is("atNoGC") {
        // "Return the element at the index position anIndex"; "Store anElement at position
        // anIndex. Raise an an exception if anIndex is out of bounds" (cldyar04, cldyar06);
        // "atNoGC" says what "at" does (cldyar05).
        match arguments {
            [index] if !is("atPut") => {
                let i = at(h, name, index, elements.len())?;
                give_element(h, name, Some(elements[i]), values)?;
            }
            [index, e] if is("atPut") => {
                nothing_back("atPut")?;
                let i = at(h, "atPut", index, elements.len())?;
                elements[i] = element_in(h, "atPut", which, e, values)?;
            }
            _ => return wrong(format!("the method {name:?} has {} parameters", if is("atPut") { "two" } else { "one" })),
        }
    } else if is("first") || is("last") {
        // "Return the first element" (clseqn0g), "the last element" (clseqn0o).
        no_arguments(name)?;
        let found = if is("first") { elements.first() } else { elements.last() };
        let Some(&found) = found else {
            return wrong(decide("UOO101", h.unspecified(), format!("not supported: {name:?} of {which} which is empty, as the class library reference does not tell what it does then")));
        };
        give_element(h, name, Some(found), values)?;
    } else if is("remove") {
        // "Remove the first occurrrence of anElement within this OrderedCollection. Raise an
        // exception if this collection does not contain anElement" (cldyar0l).
        let [e] = arguments else { return wrong("the method \"remove\" has one parameter".into()) };
        nothing_back("remove")?;
        let o = element_in(h, "remove", which, e, values)?;
        let Some(i) = position_of(h, "remove", &elements, o, values)? else {
            return raised(format!("{the} does not contain {} for \"remove\"", h.name_of(e)));
        };
        h.forget(o);
        elements.remove(i);
    } else if is("removeAtIndex") {
        // "Remove the element at index position anIndex. The element that has just been
        // removed is returned in anElement" (cldyar0n), which does not tell what it does
        // with an index out of bounds.
        let [index] = arguments else { return wrong("the method \"removeAtIndex\" has one parameter".into()) };
        let i = h.index_in("removeAtIndex", index)?;
        let Some(k) = usize::try_from(i).ok().filter(|k| (1..=elements.len()).contains(k)) else {
            return wrong(decide("UOO086", h.unspecified(), format!("not supported: \"removeAtIndex\" of {}, which is {i}, out of the bounds of {the}, as the class library reference does not tell what it does then", h.name_of(index))));
        };
        let removed = elements.remove(k - 1);
        give_element(h, "removeAtIndex", Some(removed), values)?;
    } else if is("removeFirst") || is("removeLast") {
        // "Remove the first" or "last aNumber of elements. Raise an exception if there are
        // fewer than aNumber of elements" (cldyar0o, cldyar0p).
        let [n] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        nothing_back(name)?;
        let n = number(h, name, n, elements.len())?;
        if is("removeFirst") {
            elements.drain(..n);
        } else {
            elements.truncate(elements.len() - n);
        }
    } else if is("size") {
        // "Return the number of elements within this Collection" (cldyar0u).
        no_arguments("size")?;
        let size = i32::try_from(elements.len()).map_err(|_| format!("{the} is too large for \"size\""))?;
        h.give_integer("size", size)?;
    } else if is("capacity") {
        // "Return the number of elements this collection is capable of holding" (cldyar08):
        // by how much it grows, no page tells.
        no_arguments("capacity")?;
        if elements.len() > capacity {
            return wrong(decide("UOO108", h.unspecified(), format!("not supported: \"capacity\" of {which} which has grown, as the class library reference does not tell by how much it grows")));
        }
        let size = i32::try_from(capacity).map_err(|_| format!("{the} is too large for \"capacity\""))?;
        h.give_integer("capacity", size)?;
    } else if is("clear") {
        // "Clears out the contents of the collection, leaving the collection of the same
        // capacity, but containing no elements" (cldyar09).
        no_arguments("clear")?;
        nothing_back("clear")?;
        if elements.len() > capacity {
            return wrong(decide("UOO108", h.unspecified(), format!("not supported: \"clear\" of {which} which has grown, as the class library reference does not tell by how much it grows")));
        }
        elements.clear();
    } else if is("includes") || is("occurrencesOf") {
        // "Return the number of elements anElement is equal to" (clseqn0r); "Returns true (1) if
        // this collection includes anElement" (clcoll0p, clcoll0u).
        let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        let o = element_in(h, name, which, e, values)?;
        // As of an Array: "includes" stops at the first which is equal (collectn.cbl).
        let n = match is("includes") {
            true => i32::from(position_of(h, name, &elements, o, values)?.is_some()),
            false => count_of(h, name, &elements, o, values)?,
        };
        h.forget(o);
        if is("includes") {
            h.give_boolean("includes", n > 0, "PIC 99 COMP-5")?;
        } else {
            h.give_integer("occurrencesOf", n)?;
        }
    } else if is("isEmpty") {
        // "Return true (1) if this collection has nothing stored in it" (clcoll0s).
        no_arguments("isEmpty")?;
        h.give_boolean("isEmpty", elements.is_empty(), "PIC 99 COMP-5")?;
    } else if is("finalize") {
        // "but not the objects stored within the collection" (clcoll0n).
        no_arguments("finalize")?;
        h.finalize(object);
        h.give_object("finalize", None)?;
    } else if is("atAllPut") {
        // "Place anElement at every indexable position of this SequencedCollection" (clseqn01,
        // and clsrtd04 of a SortedCollection, whose elements are then all equal, so in order):
        // those of its elements, as "at" has no others.
        let [e] = arguments else { return wrong("the method \"atAllPut\" has one parameter".into()) };
        nothing_back("atAllPut")?;
        let o = element_in(h, "atAllPut", which, e, values)?;
        if elements.is_empty() {
            h.forget(o);
        }
        elements.iter_mut().for_each(|x| *x = o);
    } else if is("replaceAll") && sorted.is_some() {
        return wrong(decide("UOO110", h.unspecified(), "not supported: \"replaceAll\" of a SortedCollection, \"Replace all the occurrences of anElement between the indices fromIndex and toIndex with anElement2\" (clsrtd09), as the page does not tell whether it puts anElement2 where the sort method puts it".into()));
    } else if is("replaceAll") {
        nothing_back("replaceAll")?;
        replace_all(h, arguments, which, the, &mut elements, values)?;
    } else if is("addAllFirst") || is("addAllLast") {
        // "Prefix the contents of this OrderedCollection with the contents of aCollection"
        // (clordc03); "Append the contents of aCollection" (clordc04): of a collection which
        // has no order, in which order, the pages do not tell.
        let [c] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        nothing_back(name)?;
        let Some(all) = sequence_in(h, name, which, c, values)? else {
            return wrong(decide("UOO087", h.unspecified(), format!("not supported: {name:?} of {which} with {}, which is not an Array, OrderedCollection or SortedCollection, as its page does not tell in which order the elements of another collection come", h.name_of(c))));
        };
        match is("addAllFirst") {
            true => drop(elements.splice(0..0, all)),
            false => elements.extend(all),
        }
    } else if is("addSubCollectionFirst") || is("addSubCollectionLast") {
        // "Prefix the contents of this ordered collection with the subcollection indicated by
        // the collection aCollection and the indices fromIndex and toIndex. ACollection must be
        // a kind of sequenced collection otherwise an exception will be raised" (clordc0a);
        // "Append" it (clordc0b).
        let [c, from, to] = arguments else { return wrong(format!("the method {name:?} has three parameters")) };
        nothing_back(name)?;
        let Some(all) = sequence_in(h, name, which, c, values)? else {
            return raised(format!("{} is not a kind of SequencedCollection, for {name:?}", h.name_of(c)));
        };
        let range = range_in(h, name, &h.name_of(c), from, to, all.len())?;
        let part = all[range].to_vec();
        match is("addSubCollectionFirst") {
            true => drop(elements.splice(0..0, part)),
            false => elements.extend(part),
        }
    } else if COPYING.iter().any(|m| is(m)) {
        let all: Vec<Option<usize>> = elements.iter().map(|&e| Some(e)).collect();
        let species = Species::Ordered { capacity, is_sorted: sorted.is_some() };
        if let Some(made) = copies(h, name, arguments, which, the, &all, species, values)? {
            elements = made.into_iter().map(|e| e.expect("an element of an OrderedCollection")).collect();
        }
    } else if look_up(h, name, arguments, which, the, &elements, values)? {
        // Looked for an element or a subcollection.
    } else {
        return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
    }
    if !h.is_gone(object) {
        h.set_library(object, Library::Ordered { elements, capacity, values, sorted });
    }
    Ok(())
}

/// [MF] How a collection compares elements: by "equal", or by object reference.
pub fn equality<'s, O: Host + ?Sized>(h: &'s O, method: &'s str, identity: bool) -> Box<Equality<'s>> {
    equality_in(h, method, identity, None)
}

/// [MF] How a collection compares elements, as `equality`; `values` as of `are_equal_in`.
pub fn equality_in<'s, O: Host + ?Sized>(h: &'s O, method: &'s str, identity: bool, values: Option<Template>) -> Box<Equality<'s>> {
    // Intrinsic data, which have no object references, by their bytes: "if key1 = key2"
    // (idictnry.cbl of Personal COBOL 1.1).
    let bytes = move |o: Option<usize>| match o.map(|o| h.library(o)) {
        Some(Some(Library::Value(t, bytes))) => Some((*t, bytes)),
        _ => None,
    };
    Box::new(move |a, b| match identity {
        true => match (bytes(a), bytes(b)) {
            (Some(x), Some(y)) => Ok(x == y),
            _ => Ok(a == b),
        },
        false => are_equal_unordered_in(h, method, a, b, values).map_err(O::error_text),
    })
}

/// [MF] ValueSet and IdentitySet: "ofReferences" makes one for objects, as of the other
/// collections (clvalu03), and "ofValues" one of "intrinsics of type defined by the class
/// aTemplate" (clvalu0d). An IdentitySet of intrinsic data, which have no object references
/// to compare, is not executed, as no page tells how it compares them.
pub fn to_sets<H: Host>(h: &mut H, identity: bool, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let which = if identity { "IdentitySet" } else { "ValueSet" };
    let (values, capacity) = match name.eq_ignore_ascii_case("privatenew") {
        true => private_new(h, which, arguments)?,
        false => made_for(h, which, arguments, name)?,
    };
    if identity && values.is_some() {
        return wrong(decide("UOO029", h.unspecified(), "not supported: an IdentitySet \"ofValues\", whose elements have no object references to compare, as the class library reference does not tell how it compares them".into()));
    }
    let library = Library::Set { elements: Vec::new(), identity, values, table: Table::new(capacity) };
    let made = h.new_library(library, false);
    h.give_object(name, Some(made))?;
    Ok(())
}

/// [MF] "findElement" of valueset.cbl: the place of an element of a ValueSet, by "hash" of it
/// and then "equal" to the elements in the places which it probes (see `hashing`); or, of an
/// IdentitySet, the row of the same object reference.
fn set_find<H: Host>(h: &H, method: &str, table: &Table, elements: &[usize], element: usize, identity: bool, by: &str) -> Result<hashing::Found, H::Error> {
    match identity {
        true => Ok(hashing::Found { row: elements.iter().position(|&k| k == element), slot: None }),
        false => hashing::find_key(h, method, table, elements, element, by),
    }
}

/// [MF] "add" of valueset.cbl to a ValueSet: a duplicate, by "equal" in the places which
/// "findElement" probes, is not added; else it is stored in the empty place which it stopped at
/// (see `hashing::inserted`). An IdentitySet adds an element which is not there by reference.
fn set_insert<H: Host>(h: &H, method: &str, table: &mut Table, elements: &mut Vec<usize>, element: usize, identity: bool, by: &str) -> Result<(), H::Error> {
    match identity {
        true => {
            if !elements.contains(&element) {
                elements.push(element);
            }
            Ok(())
        }
        false => hashing::inserted(h, method, table, elements, element, true, by).map(|_| ()),
    }
}

/// [MF] "privatenew" of ValueSet and IdentitySet, "PRIVATE. Method to create a ValueSet of any
/// type" (clvalu0e, whose page has the texts of two other methods before that), which "ofValues"
/// and "ofReferences" send with lnksize, the template or null, and lnkstride, the "sizeInBytes"
/// of the template or `objectReferenceSize` (valueset.cbl of Personal COBOL for Windows 1.1): it
/// makes what they make. With another lnkstride, the length of an element in its storage,
/// neither the page nor the source tells what it holds.
fn private_new<O: Objects + ?Sized>(h: &O, which: &str, arguments: &[O::Arg]) -> Result<(Option<Template>, usize), O::Error> {
    let [size, template, stride] = arguments else { return wrong("the method \"privatenew\" has three parameters".into()) };
    let size = h.size_in("privatenew", size)?;
    let values = template_or_null(h, "privatenew", template)?;
    let stride = h.size_in("privatenew", stride)?;
    let (wanted, what) = match values {
        Some(t) => (t.size, "the data of the template"),
        None => (OBJECT_HANDLE_SIZE as usize, "an object reference"),
    };
    if stride != wanted {
        return wrong(format!("not supported: \"privatenew\" of {which} with lnkstride {stride}, not {wanted}, the length of {what}, as no page and no source tells what it holds then (clvalu0e, valueset.cbl)"));
    }
    Ok((values, size))
}

/// [MF] The elements of a collection which is an argument of a method of a set, of objects
/// or of values of the same template, and whether they are compared by object reference.
pub fn members_for_set<O: Objects + ?Sized>(h: &O, method: &str, which: &str, argument: &O::Arg, values: Option<Template>) -> Result<(Vec<usize>, bool), O::Error> {
    let not_one = || {
        wrong(format!(
            "not supported: {method:?} of {which} with {}, which is not a Bag, Array, OrderedCollection, ValueSet or IdentitySet of the same kind of elements",
            h.name_of(argument)
        ))
    };
    let Some(o) = object_of(h, method, argument)? else { return not_one() };
    let (members, by_reference, of) = match h.library(o) {
        Some(Library::Bag { elements, counts, values, .. }) => {
            // As "do" of a Bag passes each element as many times as it holds it.
            let mut all = Vec::new();
            for (&e, &c) in elements.iter().zip(counts.iter()) {
                all.extend(std::iter::repeat(e).take(c.max(0) as usize));
            }
            (all, false, *values)
        }
        Some(Library::Ordered { elements, values, .. }) => (elements.clone(), false, *values),
        Some(Library::Set { elements, identity, values, .. }) => (elements.clone(), *identity, *values),
        Some(Library::Array { elements, values }) => match elements.iter().copied().collect::<Option<Vec<_>>>() {
            Some(all) => (all, false, *values),
            None => return wrong(decide("UOO026", h.unspecified(), format!("not supported: {method:?} of {which} with an Array which has an element which \"atPut\" did not store, as the class library reference does not tell what it holds"))),
        },
        _ => return not_one(),
    };
    if of != values {
        return not_one();
    }
    Ok((members, by_reference))
}

/// [MF] A message to a ValueSet, "a collection of non-ordered objects" which "tests for
/// duplicates by sending elements the "equal" message", or to an IdentitySet, which
/// "compares object references instead of values" (clvalu00, cliset00). "equal" is sent
/// only to elements of the same hash, which for those compared here is that of Base, "based
/// on object handles" (clvalu00), or that of CharacterArray, "calculated from its contents"
/// (clchar0x): equal elements have the same hash. What depends on the order of the
/// elements is not executed.
pub fn to_set<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let returning = h.returning();
    if converts(h, object, arguments, name)? {
        return Ok(());
    }
    let Some(Library::Set { mut elements, identity, values, mut table }) = h.library(object).cloned() else { unreachable!("it is a set") };
    let which = if identity { "an IdentitySet" } else { "a ValueSet" };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let nothing_back = |m: &str| -> Result<(), H::Error> { match &returning {
        Some(Given { name: to, .. }) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    } };
    let size_of = |all: &[usize]| i32::try_from(all.len()).map_err(|_| format!("{which} is too large for {name:?}"));
    if is("add") {
        // "add Using anelement" (clvalu00), with nothing after RETURNING.
        let [e] = arguments else { return wrong("the method \"add\" has one parameter".into()) };
        nothing_back("add")?;
        let o = element_in(h, "add", which, e, values)?;
        let before = elements.len();
        set_insert(h, "add", &mut table, &mut elements, o, identity, which)?;
        if elements.len() == before {
            h.forget(o);
        }
    } else if is("includes") || is("occurrencesOf") {
        // "Return true if this set contains anElement" (clvalu09 of 1.0); "The result of this
        // is either one or zero because two equal elements cannot be stored in a set"
        // (clvalu0b): "findElement" in valueset.cbl, sending "hash" to the element and "equal"
        // to those in the places which it probes.
        let [e] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        let o = element_in(h, name, which, e, values)?;
        let found = set_find(h, name, &table, &elements, o, identity, which)?.row.is_some();
        h.forget(o);
        if is("includes") {
            h.give_boolean("includes", found, "PIC 99 COMP-5")?;
        } else {
            h.give_integer("occurrencesOf", i32::from(found))?;
        }
    } else if is("remove") {
        // "Remove anElement from this ValueSet's members. If anElement does not exist then
        // raise an exception. Return the element that has been removed" (clvalu0f), which
        // lists no returning parameter: so a RETURNING is not executed.
        let [e] = arguments else { return wrong("the method \"remove\" has one parameter".into()) };
        if let Some(Given { name: to, .. }) = &returning {
            return wrong(format!("not supported: \"remove\" of {which} with {} after RETURNING, as the class library reference says that it gives back the element but lists no returning parameter", to));
        }
        let o = element_in(h, "remove", which, e, values)?;
        let found = set_find(h, "remove", &table, &elements, o, identity, which)?;
        h.forget(o);
        match found.row {
            Some(i) => {
                if !identity {
                    table = hashing::removed(h, "remove", &table, &elements, found, true, which)?;
                }
                elements.remove(i);
            }
            None => return raised(format!("{which} does not have {} for \"remove\"", h.name_of(e))),
        }
    } else if is("size") || is("hash") {
        // "Return the number of elements stored" (clvalu0h); "Returns the size of a
        // collection as the hash value" (clcoll0o).
        no_arguments(name)?;
        let size = size_of(&elements)?;
        h.give_integer(name, size)?;
    } else if is("isEmpty") {
        // "Return true (1) if this collection has nothing stored in it" (clcoll0s).
        no_arguments("isEmpty")?;
        h.give_boolean("isEmpty", elements.is_empty(), "PIC 99 COMP-5")?;
    } else if is("capacity") {
        // "Return the number of elements this collection is capable of holding" (clvalu02): the
        // size it was made with, until it holds more, as it grows "automatically" (opcolu) or
        // "grow" makes it larger (clvalu08) to (capacity + 5) * 2 (valueset.cbl).
        no_arguments("capacity")?;
        let c = i32::try_from(table.capacity).map_err(|_| format!("{which} is too large for \"capacity\""))?;
        h.give_integer("capacity", c)?;
    } else if is("grow") {
        // "Cause this ValueSet collection to become larger in order to store more members"
        // (clvalu08), to (capacity + 5) * 2 places, adding its elements again in the order of
        // those places (valueset.cbl; see `hashing::grown`).
        no_arguments("grow")?;
        nothing_back("grow")?;
        table = hashing::grown(h, "grow", &table, &elements, true, which)?;
    } else if is("copy") || is("concat") || is("minus") {
        // "Return a shallow copy of the receiver" (clvalu05), in which "if the elements are
        // objects they are not copied" (clcoll0d); "Return a new set containing the members
        // of this set concatenated with the members of aCollection" (clvalu04); "Return a
        // new ValueSet which containing those elements which are in this ValueSet but not in
        // aCollection" (clvalu0a). "copy" copies the places too ("basicCopy" of valueset.cbl);
        // "concat" copies it and adds each member with "add", in the order in which the other
        // collection goes through them ("addAll" of collectn.cbl); "minus" makes a set of the
        // size of this one ("copyEmpty") and adds those which the other does not include, in the
        // order in which this one goes through them (valueset.cbl); a set goes through its
        // elements in the order of their places.
        let made = match arguments {
            [] if is("copy") => (elements.clone(), table.clone()),
            [other] if !is("copy") => {
                let (members, by_reference) = members_for_set(h, name, which, other, values)?;
                let other_lib = h.library(object_of(h, name, other)?.expect("a collection is not null")).cloned();
                let in_order = |other: &Option<Library>, members: Vec<usize>| -> Vec<usize> {
                    match other {
                        Some(Library::Set { elements: oe, identity: false, table: ot, .. }) if ot.slots.as_ref().is_some_and(|s| s.len() == oe.len() && !oe.is_empty()) => {
                            ot.slots.as_ref().expect("it is kept").values().map(|&r| oe[r]).collect()
                        }
                        _ => members,
                    }
                };
                if is("concat") {
                    let mut made_elements = elements.clone();
                    let mut made_table = table.clone();
                    for m in in_order(&other_lib, members) {
                        set_insert(h, name, &mut made_table, &mut made_elements, m, identity, which)?;
                    }
                    (made_elements, made_table)
                } else if by_reference == identity {
                    let equal = equality_in(h, name, identity, values);
                    let mut made_elements = Vec::new();
                    let mut made_table = Table::new(elements.len());
                    let rows: Vec<usize> = match (identity, &table.slots) {
                        (false, Some(slots)) => slots.values().copied().collect(),
                        _ => (0..elements.len()).collect(),
                    };
                    for r in rows {
                        let e = elements[r];
                        let there = match &other_lib {
                            Some(Library::Set { elements: oe, identity: oi, table: ot, .. }) => set_find(h, name, ot, oe, e, *oi, "a collection")?.row.is_some(),
                            _ => first_of(&members, Some(e), &equal)?.is_some(),
                        };
                        if !there {
                            set_insert(h, name, &mut made_table, &mut made_elements, e, identity, which)?;
                        }
                    }
                    (made_elements, made_table)
                } else {
                    return wrong(decide("UOO114", h.unspecified(), format!("not supported: \"minus\" of {which} with {}, which compares its elements otherwise, as the class library reference does not tell which comparison is used", h.name_of(other))));
                }
            }
            _ => return wrong(format!("the method {name:?} has {} parameters", if is("copy") { "no" } else { "one" })),
        };
        let library = Library::Set { elements: made.0, identity, values, table: made.1 };
        let made = h.new_library(library, false);
        h.give_object(name, Some(made))?;
    } else if is("finalize") {
        // "Destroys the collection but not the objects stored within the collection"
        // (clcoll0n).
        no_arguments("finalize")?;
        h.finalize(object);
        h.give_object("finalize", None)?;
    } else {
        return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
    }
    if !h.is_gone(object) {
        h.set_library(object, Library::Set { elements, identity, values, table });
    }
    Ok(())
}

/// [MF] A message to an intrinsic class or a clone of one. "newClass" "returns a class
/// capable of storing data of the length given" (18.2.1): "Length of template must be
/// specified. Hence only data of the same length can be stored in collections" (clintr0j).
/// Those of the lists of class methods (clintr01, clcmp507, clcmpx06, clpicx09) which tell what
/// they give back, there or in intrnsic.cbl, comp5.cbl, compx.cbl and picx.cbl of Personal COBOL
/// for Windows 1.1 (1996): "size" and "sizeInBytes", the length of the template; "maximumSize"
/// of COBOLComp5 and cobolcompx, 8, and of cobolpicx, h"0FFFFFFF" (base.cbl); "storingObjects", false, as a template "stores intrinsic data
/// instead of object handles" (7.2); "isComp5" of COBOLComp5 and "containsCharacters" of
/// cobolpicx, true; and "baseClass", the class which the clone comes from.
pub fn to_intrinsic_class<H: Host>(h: &mut H, template: Template, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let class = template.intrinsic.name();
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let no_arguments = |m: &str| match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    };
    let is_number = template.intrinsic != Intrinsic::PicX;
    if is("size") || is("sizeInBytes") {
        // "Return the length of this Intrinsic" (clintr0m, clintr0o).
        no_arguments(name)?;
        return h.give_integer(name, template.size as i32);
    } else if is("maximumSize") && is_number {
        // "Return the maximum size that this class can be" (clcmp50c, clcmpx0b): "a COMP-X data
        // item can't be more than eight bytes long, so the "maximumSize" method in the COBOLCOMPX
        // class returns eight" (18.3.1), and maxsize is 8 in comp5.cbl too. PIC 9(9) COMP-5.
        no_arguments(name)?;
        return h.give_word(name, 8);
    } else if is("maximumSize") {
        // That of cobolpicx is that of intrinsic, "the maximum possible size of instances", in
        // PIC S9(9) COMP-5 (clintr0h): maxnumberbytes (intrnsic.cbl), h"0FFFFFFF", "The maximum
        // size in bytes of an OBJECT. Limit is 256Meg" (base.cbl of Personal COBOL for Windows 1.1,
        // line 34), as picx.cbl does not override it.
        no_arguments(name)?;
        return h.give_integer(name, 0x0FFF_FFFF);
    } else if is("storingObjects") {
        // "Return a boolean indicating whether this static structure contains objects or not" (clintr0p).
        no_arguments(name)?;
        return h.give_boolean(name, false, "PIC 99 COMP-5");
    } else if (is("isComp5") && template.intrinsic.is_comp5()) || (is("containsCharacters") && !is_number) {
        // clcmp50a, clpicx0c.
        no_arguments(name)?;
        return h.give_boolean(name, true, "PIC 99 COMP-5");
    } else if is("baseClass") {
        // "Return CobolCOMP5 as the baseclass for all clones of the class CobolCOMP5" (clcmp506,
        // clcmpx05, clpicx08).
        no_arguments(name)?;
        let base = class_object(h, template.intrinsic.file())?;
        return h.give_object(name, Some(base));
    } else if is("new") {
        // "Return an instance of an Intrinsic with an undefined value" (clintr0i): of low-values,
        // as "withLength", which sends "new" to the clone, sets it "to low-values" (clpicx0p,
        // picx.cbl).
        no_arguments("new")?;
        let made = h.new_library(Library::Value(template, vec![0; template.size]), false);
        return h.give_object("new", Some(made));
    } else if is("withValue") || ((is("withLength") || is("withLengthValue")) && !is_number) {
        // "Return an instance of an Intrinsic with a value of aValue" (clintr0q), of which
        // "setValue" reads the size of the class (intrnsic.cbl); "an instance of a picx with the
        // length lnkLength. The value is set to low-values", "and value lnkValue" (clpicx0p,
        // clpicx0q), by "newClass" with the length (picx.cbl).
        let m = ["withValue", "withLength", "withLengthValue"].into_iter().find(|m| is(m)).expect("it is one");
        let (size, value) = match (m, arguments) {
            ("withValue", [value]) => (template.size, Some(value)),
            ("withLength", [length]) => (h.size_in(m, length)?, None),
            ("withLengthValue", [length, value]) => (h.size_in(m, length)?, Some(value)),
            _ => return wrong(format!("the method {m:?} has {} parameter{}", if m == "withLengthValue" { "two" } else { "one" }, if m == "withLengthValue" { "s" } else { "" })),
        };
        if size == 0 {
            return wrong(format!("not supported: {m:?} of {class} for data of 0 bytes, as \"newClass\", which it sends, makes a clone for 1 byte or more"));
        }
        let bytes = match value {
            None => vec![0; size],
            Some(value) => {
                let from = h.bytes_of(value)?;
                if from.len() < size {
                    return wrong(format!("{m:?} reads {size} bytes, but {} has {}, so it would read past its end", h.name_of(value), from.len()));
                }
                from[..size].to_vec()
            }
        };
        // "withValue" sends "setValue" to the new instance (intrnsic.cbl), and "withLengthValue"
        // of cobolpicx "withValue" (picx.cbl, line 67), whose "setValue" asks DBCSCharacterArray
        // in a double-byte environment (picx.cbl, line 859).
        if template.intrinsic == Intrinsic::PicX && value.is_some() {
            library_branch(h, &format!("{m:?} of cobolpicx"), "\"setValue\" of picx.cbl", "isDBCSStringLengthValue", &[&bytes])?;
        }
        let made = h.new_library(Library::Value(Template { intrinsic: template.intrinsic, size }, bytes), false);
        return h.give_object(m, Some(made));
    } else if !is("newClass") {
        return wrong(format!("not supported: the method {name:?} of the intrinsic class {class} of the class library"));
    }
    let [size] = arguments else { return wrong("the method \"newClass\" has one parameter".into()) };
    let size = h.size_in("newClass", size)?;
    // "a COMP-X data item can't be more than eight bytes long, so the "maximumSize" method
    // in the COBOLCOMPX class returns eight" (18.3.1); maxsize of comp5.cbl is 8 as well, and
    // "newClass" raises an exception for more (intrnsic.cbl).
    if size == 0 || (is_number && size > 8) {
        return wrong(decide("UOO115", h.unspecified(), format!("not supported: \"newClass\" of {class} for data of {size} bytes, as it stores data of 1 to 8 bytes, or of a size which the class library reference does not tell")));
    }
    let clone = Library::Intrinsic(Template { intrinsic: template.intrinsic, size });
    let made = h.new_library(clone, true);
    h.give_object("newClass", Some(made))?;
    Ok(())
}

/// [MF] "newClass" of Association: "Send it the "newClass" message, with templates for the
/// key and data part of your association as parameters. If either of these is an object
/// rather than intrinsic data, use an object reference set to null as the template" (7.3).
pub fn to_associations<H: Host>(h: &mut H, clone: Option<(Option<Template>, Option<Template>)>, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let templates = clone.unwrap_or((None, None));
    if is("key") || is("keyData") {
        // "Return a new instance of Association with the key set to aKeyObject and the data set
        // to low values or NULL depending on whether it is storing an intrinsic or an object"
        // (classn0k); "with the key set to aKey and the data set to aDatum" (classn0l).
        let (key, data) = match arguments {
            [key] if is("key") => (pair_part(h, name, key, templates.0)?, None),
            [key, data] if is("keyData") => (pair_part(h, name, key, templates.0)?, pair_part(h, name, data, templates.1)?),
            _ => return wrong(format!("the method {name:?} of Association has {} parameters", if is("key") { "one" } else { "two" })),
        };
        let data = match (data, templates.1) {
            (None, Some(t)) if is("key") => Some(h.new_library(Library::Value(t, vec![0; t.size]), false)),
            (data, _) => data,
        };
        let made = h.new_library(Library::Pair { templates, key, data }, false);
        return h.give_object(name, Some(made));
    }
    if is("getkeySize") || is("getDataSize") || is("getkeyTemplate") || is("getDataTemplate") || is("baseClass") || is("storingObjects") {
        if !arguments.is_empty() {
            return wrong(format!("the method {name:?} has no parameters, but INVOKE has USING"));
        }
        return association_types(h, templates, name);
    }
    if clone.is_some() {
        return wrong(format!("not supported: the method {name:?} of a clone of Association of the class library"));
    }
    if !is("newClass") {
        return wrong(format!("not supported: the method {name:?} of the class Association of the class library"));
    }
    let [key, data] = arguments else { return wrong("the method \"newClass\" of Association has two parameters".into()) };
    let key = template_or_null(h, "newClass", key)?;
    let data = template_or_null(h, "newClass", data)?;
    let made = h.new_library(Library::Association { key, data }, true);
    h.give_object("newClass", Some(made))?;
    Ok(())
}

/// [MF] What Association, a clone or an instance tells of its parts (`templates`): "the number of
/// bytes required to store the data" or "the key for this association type" (classn0c,
/// classn0f, classn04, classn0m), "the type of data" or "of key being stored" (classn0d,
/// classn0g, classn05, classn0n), "Association as the base class for all clones" (classn02), and
/// "whether this static structure contains objects or not" (classn0t). Of a part which is an
/// object, the pages tell neither its size nor its type.
fn association_types<H: Host>(h: &mut H, templates: (Option<Template>, Option<Template>), name: &str) -> Result<(), H::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    if is("baseClass") {
        let base = class_object(h, ASSOCIATION)?;
        return h.give_object(name, Some(base));
    }
    if is("storingObjects") {
        return h.give_boolean(name, templates.0.is_none() || templates.1.is_none(), "PIC 99 COMP-5");
    }
    let of_data = ["getDataSize", "getDataTemplate", "dataSize", "dataType"].iter().any(|m| is(m));
    let (part, template) = if of_data { ("data", templates.1) } else { ("key", templates.0) };
    let Some(t) = template else {
        return wrong(decide("UOO116", h.unspecified(), format!("not supported: {name:?} of an Association whose {part} is an object, as its page does not tell what it gives back then")));
    };
    if ["getDataSize", "getkeySize", "dataSize", "keySize"].iter().any(|m| is(m)) {
        return h.give_word(name, t.size as u32);
    }
    let made = template_object(h, t)?;
    h.give_object(name, Some(made))
}

/// [MF] A key or data which an argument gives to an Association: an object or null, or for a part
/// which has a template, the data.
fn pair_part<H: Host>(h: &mut H, method: &str, argument: &H::Arg, template: Option<Template>) -> Result<Option<usize>, H::Error> {
    match template {
        None => object_of(h, method, argument),
        Some(_) => Ok(Some(element_in(h, method, "an Association", argument, template)?)),
    }
}

/// [MF] The class object of a template: an intrinsic class, or the clone which "newClass" made.
fn template_object<H: Host>(h: &mut H, t: Template) -> Result<usize, H::Error> {
    if library_class(t.intrinsic.file()).is_some_and(|l| matches!(l, Library::Intrinsic(s) if s == t)) {
        return class_object(h, t.intrinsic.file());
    }
    let found = (0..h.count()).find(|&o| h.is_class(o) && matches!(h.library(o), Some(Library::Intrinsic(s)) if *s == t));
    Ok(found.expect("a clone which a template comes from is there"))
}

/// [MF] Whether each Dictionary "ofAssociations" which holds an association is an
/// IdentityDictionary, and its table.
fn holders_of<O: Objects + ?Sized>(h: &O, association: usize) -> Vec<(bool, Table)> {
    (0..h.count())
        .filter_map(|o| match h.library(o) {
            Some(Library::Associations { pairs, identity, table, .. }) if pairs.contains(&association) && !h.is_gone(o) => Some((*identity, table.clone())),
            _ => None,
        })
        .collect()
}

/// [MF] A message to an instance of Association or of a clone of it: "Return the key" or "the
/// data for this association" (classn0e, classn0b), "Set the key" or "the data" (classn0r,
/// classn0q), an object or intrinsic data "depending on the template used to clone the class",
/// and what it tells of its parts (see `association_types`).
pub fn to_association<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let Some(Library::Pair { templates, mut key, mut data }) = h.library(object).cloned() else { unreachable!("it is an instance of Association") };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    if is("getkey") || is("getData") {
        if !arguments.is_empty() {
            return wrong(format!("the method {name:?} has no parameters, but INVOKE has USING"));
        }
        let (part, template) = if is("getkey") { (key, templates.0) } else { (data, templates.1) };
        return give_element(h, name, part, template);
    }
    if is("setkey") || is("setData") {
        let [a] = arguments else { return wrong(format!("the method {name:?} has one parameter")) };
        if let Some(Given { name: to, .. }) = h.returning() {
            return wrong(format!("the method {name:?} gives nothing back, but INVOKE has {to} after RETURNING"));
        }
        if is("setkey") {
            // A Dictionary "ofAssociations" finds the associations by their keys (cldict0r), in
            // the places of its table (see `hashing`).
            key = pair_part(h, name, a, templates.0)?;
            hashing::key_settable(h, "setkey", &holders_of(h, object), key)?;
        } else {
            data = pair_part(h, name, a, templates.1)?;
        }
        h.set_library(object, Library::Pair { templates, key, data });
        return Ok(());
    }
    if ["keySize", "dataSize", "keyType", "dataType"].iter().any(|m| is(m)) {
        if !arguments.is_empty() {
            return wrong(format!("the method {name:?} has no parameters, but INVOKE has USING"));
        }
        return association_types(h, templates, name);
    }
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let nothing_back = |this: &H, m: &str| -> Result<(), H::Error> { match this.returning() {
        Some(Given { name: to, .. }) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    } };
    let value_of = |this: &H, part: Option<usize>| match part.and_then(|p| this.library(p)) {
        Some(Library::Value(t, bytes)) => Some((*t, bytes.clone())),
        _ => None,
    };
    if is("hash") {
        // "Return the hash value for this association" (classn0j): that of its key (associtn.cbl
        // of Personal COBOL 1.1), by the hash of intrinsic data (see `hash_of`).
        no_arguments("hash")?;
        let Some((t, bytes)) = value_of(h, key) else {
            return wrong("not supported: \"hash\" of an Association whose key is an object, which is the hash of the key: that of Base is \"based on object handles\" (clvalu00), and that of a CharacterArray no page tells".into());
        };
        return match hash_of(t, &bytes, h.is_little_endian()) {
            Some(value) => h.give_integer("hash", value),
            None => wrong(decide("UOO064", h.unspecified(), format!("not supported: \"hash\" of an Association whose key is {} data whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then", t.intrinsic.name()))),
        };
    }
    if is("equalbyLengthValue") || is("lessThanbyLengthValue") || is("GreaterThanbyLengthValue") {
        // "Return true if the receiver's key is equal to", "less than" or "greater than" "the
        // intrinsic key defined by aLength and akeyObject" (classn0a, classn0o, classn0i):
        // associtn.cbl sends the method of the template of the key with the size of the key,
        // or to a key which is an object "equal", "lessThan" or "greaterThan".
        let [length, other] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
        return match (templates.0, key) {
            (Some(t), Some(k)) => {
                let n = h.size_in(name, length)?;
                if n != t.size {
                    return wrong(format!("not supported: {name:?} of an Association whose key has {} bytes with the length {n}, as associtn.cbl compares the size of the key, and the page tells of aLength", t.size));
                }
                let (_, bytes) = value_of(h, Some(k)).expect("a key of intrinsic data");
                to_intrinsic_data(h, t, &bytes, Holder::Object(k), arguments, name)
            }
            (Some(_), None) => unreachable!("a key of intrinsic data is there"),
            (None, k) => {
                let o = object_of(h, name, other)?;
                if is("equalbyLengthValue") {
                    let same = are_equal(h, name, k, o)?;
                    h.give_boolean(name, same, "PIC 99 COMP-5")
                } else {
                    wrong(format!("not supported: {name:?} of an Association whose key is an object, which compares it by \"lessThan\" or \"greaterThan\" of the key (associtn.cbl), which is not executed from the class library"))
                }
            }
        };
    }
    if is("getValue") || is("setValue") {
        // "Return the value of this Intrinsic", "Set the Value of this Intrinsic. Note that the
        // number of bytes read from avalue is equal to the current size of the Intrinsic"
        // (classn0h, classn0s), as Association inherits them from Intrinsic (intrnsic.cbl): the
        // bytes of the key and then those of the data. Of a part which is an object, those bytes
        // are its object handle, which no page tells.
        let (Some((s, k)), Some((t, d))) = (value_of(h, key), value_of(h, data)) else {
            return wrong(format!("not supported: {name:?} of an Association whose key or data is an object, whose bytes are an object handle, which no page tells"));
        };
        if is("getValue") {
            no_arguments("getValue")?;
            return h.give_bytes("getValue", &[k, d].concat());
        }
        let [value] = arguments else { return wrong("the method \"setValue\" has one parameter".into()) };
        nothing_back(h, "setValue")?;
        let from = h.bytes_of(value)?;
        if from.len() < s.size + t.size {
            return wrong(format!("\"setValue\" reads {} bytes, the size of the Association, but {} has {}, so it would read past its end", s.size + t.size, h.name_of(value), from.len()));
        }
        let key = Some(h.new_library(Library::Value(s, from[..s.size].to_vec()), false));
        hashing::key_settable(h, "setValue", &holders_of(h, object), key)?;
        let data = Some(h.new_library(Library::Value(t, from[s.size..s.size + t.size].to_vec()), false));
        h.set_library(object, Library::Pair { templates, key, data });
        return Ok(());
    }
    if is("displayKey") || is("displayData") {
        // "Display the key for this Association", "the data" (classn08, classn07): "display" of
        // the key or the data (associtn.cbl), an object, null, which is the NilObject, or an
        // instance of the template.
        no_arguments(name)?;
        nothing_back(h, name)?;
        let part = if is("displayKey") { key } else { data };
        return match part {
            None => to_nil(h, &[], "display"),
            Some(p) => match h.library(p).cloned() {
                Some(Library::Value(t, bytes)) => to_intrinsic_data(h, t, &bytes, Holder::Object(p), &[], "display"),
                Some(_) => match to_library(h, p, &[], "display")? {
                    None => Ok(()),
                    Some(_) => wrong(format!("not supported: {name:?} of an Association whose part is an object whose \"display\" is not executed from the class library")),
                },
                None => wrong(format!("not supported: {name:?} of an Association whose part is an object written in COBOL, whose \"display\" is not executed from the class library")),
            },
        };
    }
    if is("asCharacterArray") {
        // "Return a string containing a description of the key->data pair" (classn01):
        // associtn.cbl makes "(", the "description" of the key, "->", that of the data and ")",
        // where the "description" of a number is its digits (clintr02, see `to_intrinsic_data`).
        // It takes that of the data as data of the template of the key, so only a key and data
        // of one template and numbers are executed.
        no_arguments("asCharacterArray")?;
        let (Some((s, k)), Some((t, d))) = (value_of(h, key), value_of(h, data)) else {
            return wrong("not supported: \"asCharacterArray\" of an Association whose key or data is an object, as no page tells the \"description\" of every object".into());
        };
        if s != t || s.intrinsic == Intrinsic::PicX {
            return wrong(format!(
                "not supported: \"asCharacterArray\" of an Association of a key of {} and data of {}, as associtn.cbl of Personal COBOL 1.1 describes the data as data of the template of the key, and the \"description\" of cobolpicx no page tells (clpicx0e)",
                s.intrinsic.name(),
                t.intrinsic.name()
            ));
        }
        let is_little = h.is_little_endian();
        let mut text = b"(".to_vec();
        for (i, part) in [k, d].iter().enumerate() {
            if s.intrinsic == Intrinsic::SComp5 && signed_in(part, is_little) < 0 {
                return wrong("not supported: \"asCharacterArray\" of an Association of negative SignedCobolComp5 data, as the pages tell \"no leading zeroes\" (clscm501, clscm502) but not how the sign shows".into());
            }
            text.extend(digits_of(number_in(s.intrinsic, part, is_little)));
            text.extend_from_slice(if i == 0 { b"->" } else { b")" });
        }
        let made = h.new_library(Library::Characters(text, Text::CharacterArray), false);
        return h.give_object("asCharacterArray", Some(made));
    }
    if is("deepFinalizeWithDepth") {
        // "Destroy this Association the key and the value" (classn09): "finalize" of each which
        // is an object (deepFinalize of associtn.cbl), and then of the association; "with
        // lnkDepth set to 2, any elements in the collection which were themselves collections,
        // also deepFinalize those elements" (clcoll0m).
        let [depth] = arguments else { return wrong("the method \"deepFinalizeWithDepth\" has one parameter".into()) };
        let Some(depth) = h.word_in(depth)? else {
            return wrong(format!("the method \"deepFinalizeWithDepth\" takes a depth in PIC 9(9) COMP-5, but {} is not described so", h.name_of(depth)));
        };
        if depth < 1 {
            return wrong(format!("not supported: \"deepFinalizeWithDepth\" of a depth of {depth}, as the pages tell what depths 1 and 2 do (clcoll0m)"));
        }
        let parts: Vec<usize> = [key.filter(|_| templates.0.is_none()), data.filter(|_| templates.1.is_none())].into_iter().flatten().collect();
        if parts.len() == 2 && parts[0] == parts[1] {
            return wrong("not supported: \"deepFinalizeWithDepth\" of an Association whose key and data are the same object, which it would finalize twice".into());
        }
        for &p in &parts {
            if depth > 1 && is_collection_object(h, p) {
                return wrong(format!("not supported: \"deepFinalizeWithDepth\" of a depth of {depth} of an Association which holds a collection, as its page tells only that it destroys the key and the value (classn09)"));
            }
            if let Some(class) = h.own_method(p, "finalize")? {
                return wrong(format!("not supported: \"deepFinalizeWithDepth\" of an Association which holds an object of {class}, which has a method \"finalize\" of its own: methods written in COBOL are not executed from the class library"));
            }
        }
        for p in parts {
            h.finalize(p);
        }
        h.finalize(object);
        return h.give_object("deepFinalizeWithDepth", None);
    }
    if is("deepCopy") {
        return wrong("not supported: \"deepCopy\" of an Association, whose page tells \"Return the type of data being stored in this association\" (classn06), the text of another method, in Server Express 2.0, 4.0 SP2, 5.0 and 5.1 alike, and of which Personal COBOL 1.1 has no method in associtn.cbl, intrnsic.cbl or base.cbl".into());
    }
    wrong(format!("not supported: the method {name:?} of an instance of Association of the class library"))
}

/// [MF] `INVOKE item AS class`: "You can send a message to COBOL intrinsic data by using
/// INVOKE...AS"; it "uses the data item as an instance of the cloned class" (opfwin, Chapter 16 of
/// "OO Programming with Object COBOL" of Server Express 4.0 SP2). `arguments` are the item, the
/// class and those of the message. The item has the size of the template: of another size, the
/// manual does not tell which bytes the instance has. See [`to_intrinsic_data`].
pub fn to_data<H: Host>(h: &mut H, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let [item, class, arguments @ ..] = arguments else { unreachable!("INVOKE ... AS has the item and the class") };
    let not_class = || wrong(format!("INVOKE ... AS takes an intrinsic class or a clone of one, but {} is not one", h.name_of(class)));
    let t = match h.object_in(class)?.map(|o| h.library(o)) {
        Some(Some(Library::Intrinsic(t))) => *t,
        _ => return not_class(),
    };
    let bytes = h.bytes_of(item)?;
    if bytes.len() != t.size {
        return wrong(decide("UOO118", h.unspecified(), format!(
            "not supported: INVOKE {} AS a class of data of {} bytes, as {} has {} and the manual does not tell which bytes the instance has then",
            h.name_of(item),
            t.size,
            h.name_of(item),
            bytes.len()
        )));
    }
    to_intrinsic_data(h, t, &bytes, Holder::Item(item), arguments, name)
}

/// [MF] The number which data of COBOLComp5 or cobolcompx hold, "a COBOL pic x(n) comp-5" or
/// "comp-x" (clcmp500, clcmpx00), and so without a sign: in the order of the bytes of the machine,
/// or big-endian.
pub fn number_in(intrinsic: Intrinsic, bytes: &[u8], is_little: bool) -> u128 {
    let mut ordered = bytes.to_vec();
    if intrinsic.is_comp5() && is_little {
        ordered.reverse();
    }
    ordered.iter().fold(0u128, |n, &b| n << 8 | b as u128)
}

/// [MF] The number which data of SignedCobolComp5 of 1 to 8 bytes hold, "a signed COBOL pic x(n)
/// comp-5" (clscm500): in the order of the bytes of the machine, its first bit the sign of two's
/// complement, as of COMP-5 with a sign.
pub fn signed_in(bytes: &[u8], is_little: bool) -> i128 {
    let n = number_in(Intrinsic::SComp5, bytes, is_little) as i128;
    let bits = 8 * bytes.len() as u32;
    match bits > 0 && n >> (bits - 1) & 1 == 1 {
        true => n - (1i128 << bits),
        false => n,
    }
}

/// [MF] The number by which "lessThanOrEqualByLengthValue" orders data of COBOLComp5 or
/// cobolcompx, without a sign, or of SignedCobolComp5, with one (clscm506), for a SortedCollection
/// of values, whose data have 1 to 8 bytes.
pub fn value_order(intrinsic: Intrinsic, bytes: &[u8], is_little: bool) -> i128 {
    match intrinsic {
        Intrinsic::SComp5 => signed_in(bytes, is_little),
        _ => number_in(intrinsic, bytes, is_little) as i128,
    }
}

/// [MF] How cobolpicx compares its data with other characters: as COBOL compares them, the
/// shorter one with spaces after it, in the order of the bytes ("if instancedata(1: sReq) <
/// comparevalue", picx.cbl of Personal COBOL for Windows 1.1, 1996, where the pages tell only
/// "less than").
pub fn compare_characters(a: &[u8], b: &[u8]) -> std::cmp::Ordering {
    let at = |s: &[u8], i: usize| s.get(i).copied().unwrap_or(b' ');
    (0..a.len().max(b.len())).map(|i| (at(a, i), at(b, i))).find(|(x, y)| x != y).map_or(std::cmp::Ordering::Equal, |(x, y)| x.cmp(&y))
}

/// [MF] The digits of a number of COBOLComp5 or cobolcompx "with no leading zeroes" (clcmp501,
/// clcmpx01): moved to a PIC 9(18), which keeps the last 18 digits, and from the first digit which
/// is not zero, or the last (comp5.cbl and compx.cbl of Personal COBOL for Windows 1.1).
pub fn digits_of(number: u128) -> Vec<u8> {
    let digits = format!("{:018}", number % 1_000_000_000_000_000_000);
    let first = digits.bytes().position(|d| d != b'0').unwrap_or(17);
    digits.as_bytes()[first..].to_vec()
}

/// [MF] The hash of data of an intrinsic class (clcmp509, clcmpx08, clpicx0i, which do not tell
/// it): by comp5.cbl, compx.cbl and picx.cbl of Personal COBOL for Windows 1.1, the number of
/// COBOLComp5 or cobolcompx moved to a PIC S9(9) COMP-5, and so of SignedCobolComp5, which has the
/// "hash" of COBOLComp5 (clscm5zz); for cobolpicx, from its last character
/// which is not a space back to the first, 47 times what it has so far and the character; either
/// way without its sign. `None` where a number has more than nine digits, which that item does not
/// hold: the move keeps what the directives the library was compiled with say, and the COMPUTE
/// has a size error, after which the standard leaves the value undefined.
pub fn hash_of(t: Template, bytes: &[u8], is_little: bool) -> Option<i32> {
    const MOST: u128 = 999_999_999;
    let value = match t.intrinsic {
        Intrinsic::Comp5 | Intrinsic::CompX | Intrinsic::SComp5 => Some(number_in(t.intrinsic, bytes, is_little)).filter(|&n| n <= MOST)?,
        Intrinsic::PicX => {
            let end = bytes.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1);
            bytes[..end].iter().rev().try_fold(0u128, |n, &b| Some(n * 47 + b as u128).filter(|&n| n <= MOST))?
        }
    };
    Some(value as i32)
}

/// [MF] Where the data of an instance of an intrinsic class are: in an item, which INVOKE ... AS
/// "uses ... as an instance of the cloned class" (opfwin), or in an object of the class library,
/// which "new", "withValue" or a method which gives back an instance made.
#[derive(Clone, Copy)]
pub enum Holder<'a, A> {
    Item(&'a A),
    Object(usize),
}

/// [MF] Sets the data of an instance of an intrinsic class.
fn put_held<H: Host>(h: &mut H, holder: Holder<'_, H::Arg>, t: Template, bytes: &[u8]) -> Result<(), H::Error> {
    match holder {
        Holder::Item(item) => h.put_argument(item, bytes),
        Holder::Object(o) => {
            h.set_library(o, Library::Value(t, bytes.to_vec()));
            Ok(())
        }
    }
}

/// [MF] The bytes of a number of COBOLComp5 or cobolcompx of `size` bytes: in the order of the
/// bytes of the machine, or big-endian.
pub fn number_bytes(intrinsic: Intrinsic, number: u128, size: usize, is_little: bool) -> Vec<u8> {
    let mut bytes = number.to_be_bytes()[16 - size..].to_vec();
    if intrinsic.is_comp5() && is_little {
        bytes.reverse();
    }
    bytes
}

/// [MF] The template and the data of the instance of an intrinsic class which an argument refers
/// to, whose size and value a method of the class library reads by "sizeInBytes" and "getValue"
/// (intrnsic.cbl and picx.cbl of Personal COBOL for Windows 1.1).
pub fn instance_in<O: Objects + ?Sized>(h: &O, method: &str, argument: &O::Arg) -> Result<(Template, Vec<u8>), O::Error> {
    if h.is_object(argument) {
        if let Some(Library::Value(t, bytes)) = h.object_in(argument)?.filter(|&o| !h.is_gone(o)).and_then(|o| h.library(o)) {
            return Ok((*t, bytes.clone()));
        }
    }
    wrong(format!(
        "not supported: {method:?} with {}, which does not refer to an instance of an intrinsic class, as only the size and the value of one are known to it",
        h.name_of(argument)
    ))
}

/// [MF] A message to intrinsic data as an instance of an intrinsic class of template `t`, whose
/// bytes `bytes` are those of `holder` (see [`to_data`]). The methods of the intrinsic classes and of
/// Base which the pages of Server Express 4.0 SP2 list for instances (clintrzz, clcmp5zz,
/// clcmpxzz, clpicxzz), as they and the source of the class library of Personal COBOL for Windows
/// 1.1 (1996), intrnsic.cbl, comp5.cbl, compx.cbl and picx.cbl, tell them where the pages are
/// silent. That source runs them with "self" null, "if this method was invoked with an INVOKE
/// AS", and then gives back data where it would give back an object (clpicx02). Where picx.cbl
/// does otherwise in a double-byte environment, the rule run.dbcs-environment tells whether the
/// method is executed (see `dbcs_branch`).
pub fn to_intrinsic_data<H: Host>(h: &mut H, t: Template, bytes: &[u8], holder: Holder<'_, H::Arg>, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let class = t.intrinsic.name();
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let no_arguments = |m: &str| match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    };
    let nothing_back = |h: &H, m: &str| match h.returning() {
        Some(Given { name: to, .. }) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        None => Ok(()),
    };
    let is_little = h.is_little_endian();
    let is_picx = t.intrinsic == Intrinsic::PicX;
    // Where picx.cbl of Personal COBOL for Windows 1.1 asks DBCSCharacterArray `asks` "if not
    // isSBCSEnv", of the bytes `read`: the lengths of the "...byLengthValue" methods in
    // characters, "StringLengthInBytes" (picx.cbl, lines 123, 192, 268 and 304, which "or equal"
    // and "equal", "lessThan" and the others of intrnsic.cbl send), the character of "atPut",
    // "charLengthInBytes" (line 451), and the value of "setValue", "isDBCSStringLengthValue" (line
    // 859), which "withValue" and "withLengthValue" send (intrnsic.cbl, picx.cbl), by which the
    // methods which make new cobolpicx data make it.
    let picx_branch = |h: &H, m: &str, asks: &str, read: &[&[u8]]| -> Result<(), H::Error> {
        match is_picx {
            true => library_branch(h, &format!("{m:?} of cobolpicx"), if asks == "isDBCSStringLengthValue" { "\"setValue\" of picx.cbl" } else { "picx.cbl" }, asks, read),
            false => Ok(()),
        }
    };
    // A CharacterArray made of the bytes `read`, by "withLengthValue" of chararry.cbl, which sends
    // "setValue", which asks DBCSCharacterArray "isDBCSStringLengthValue" (chararry.cbl, lines 64
    // and 487).
    let characters_branch = |h: &H, m: &str, read: &[u8]| library_branch(h, &format!("{m:?} of {class}"), "\"setValue\" of chararry.cbl", "isDBCSStringLengthValue", &[read]);
    // The data which the "...byLengthValue" methods compare with: "comparelength" bytes of
    // "comparevalue", of 1 to 8 bytes for numbers ("occurs 0 to maxsize", maxsize 8, of comp5.cbl
    // and compx.cbl, whose moves need at least one), and at least 1 for characters ("occurs 1 to
    // maxnumberbytes").
    let fits = |m: &str, n: usize| -> Result<(), H::Error> {
        match n == 0 || (!is_picx && n > 8) {
            true => wrong(format!("not supported: {m:?} of {class} with the length {n}, as the data it compares with has 1 to {} bytes", if is_picx { "any number of" } else { "8" })),
            false => Ok(()),
        }
    };
    let other = |h: &H, m: &str| -> Result<Vec<u8>, H::Error> {
        let [length, value] = arguments else { return wrong(format!("the method {m:?} has two parameters")) };
        let n = h.size_in(m, length)?;
        let given = h.bytes_of(value)?;
        if given.len() < n {
            return wrong(format!("{m:?} reads {n} bytes of {}, which has {}, so it would read past its end", h.name_of(value), given.len()));
        }
        fits(m, n)?;
        Ok(given[..n].to_vec())
    };
    let is_signed = t.intrinsic == Intrinsic::SComp5;
    let order = |o: &[u8]| match (is_picx, is_signed) {
        (true, _) => compare_characters(bytes, o),
        (false, true) => signed_in(bytes, is_little).cmp(&signed_in(o, is_little)),
        (false, false) => number_in(t.intrinsic, bytes, is_little).cmp(&number_in(t.intrinsic, o, is_little)),
    };
    use std::cmp::Ordering::{Equal, Greater, Less};
    // Whether the data compare as `wanted` asks. SignedCobolComp5 has "lessThanbyLengthValue" and
    // "GreaterThanbyLengthValue" of its own, which compare with a sign (clscm506, clscm505), but
    // the "equalbyLengthValue" of COBOLComp5 (clscm5zz), which compares without one (comp5.cbl),
    // and which "or equal" asks after "less than" (intrnsic.cbl): the two agree but for data of
    // other lengths where one is negative.
    let holds = |m: &str, o: &[u8], wanted: &[std::cmp::Ordering]| -> Result<bool, H::Error> {
        let r = order(o);
        let asks_equal = wanted.contains(&Equal) && !(r != Equal && wanted.contains(&r));
        if is_signed && asks_equal && o.len() != bytes.len() && (signed_in(bytes, is_little) < 0 || signed_in(o, is_little) < 0) {
            return wrong(format!(
                "not supported: {m:?} of SignedCobolComp5 data of {} bytes with {} bytes where one is negative, as the class compares for \"less than\" with a sign (clscm506) and for \"equal\" by the method of COBOLComp5, without one (clscm5zz, comp5.cbl)",
                bytes.len(),
                o.len()
            ));
        }
        Ok(wanted.contains(&r))
    };
    // The digits of a number "with no leading zeroes" (clcmp501, clcmpx01, clscm501, clscm502),
    // which do not tell how the sign of SignedCobolComp5 shows.
    let digits = |m: &str| -> Result<Vec<u8>, H::Error> {
        if is_signed && signed_in(bytes, is_little) < 0 {
            return wrong(format!("not supported: {m:?} of negative SignedCobolComp5 data, as the pages tell \"no leading zeroes\" (clscm501, clscm502) but not how the sign shows"));
        }
        Ok(digits_of(number_in(t.intrinsic, bytes, is_little)))
    };
    // The truth values of COBOLComp5 and SignedCobolComp5 are PIC 99 COMP-5, those of cobolcompx and cobolpicx PIC 99
    // COMP-X (clcmp508, clscm505, clcmpx07, clpicx0h), each one byte, as its source has PIC X COMP-5 or COMP-X.
    let truth = if t.intrinsic.is_comp5() { "PIC 99 COMP-5" } else { "PIC 99 COMP-X" };
    let compared = [
        ("lessThanbyLengthValue", &[Less][..]),
        ("greaterThanbyLengthValue", &[Greater]),
        ("equalbyLengthValue", &[Equal]),
        ("lessThanOrEqualByLengthValue", &[Less, Equal]),
        ("greaterThanOrEqualByLengthValue", &[Greater, Equal]),
    ];
    let by_object = [
        ("lessThan", &[Less][..]),
        ("greaterThan", &[Greater]),
        ("equal", &[Equal]),
        ("lessThanOrEqual", &[Less, Equal]),
        ("greaterThanOrEqual", &[Greater, Equal]),
    ];
    let one = |m: &str| match arguments {
        [o] => Ok(o),
        _ => wrong(format!("the method {m:?} has one parameter")),
    };
    // What a method which gives back characters or an instance gives back: with INVOKE ... AS "a
    // static will be returned, otherwise an object reference" (clpicx0b), an instance of `t` of
    // these bytes.
    let give_held = |h: &mut H, m: &str, bytes: Vec<u8>, t: Template| match holder {
        Holder::Item(_) => h.give_bytes(m, &bytes),
        Holder::Object(_) => {
            let made = h.new_library(Library::Value(t, bytes), false);
            h.give_object(m, Some(made))
        }
    };
    if is("size") || is("sizeInBytes") {
        // "Return the length of this intrinsic" (clintr0l, clintr0n).
        no_arguments(name)?;
        h.give_integer(name, t.size as i32)
    } else if let Some((m, wanted)) = compared.iter().find(|(m, _)| is(m)) {
        // clintr04, clintr0e, clintr09, clintr0g, clintr0f, clcmp508, clcmp50b, clcmpx07, clcmpx0a,
        // clpicx0h, clpicx0k, clpicx0l; "or equal" by "lessThan..." and then "Equal..."
        // (intrnsic.cbl).
        let o = other(h, m)?;
        picx_branch(h, m, "StringLengthInBytes", &[&o])?;
        let holds = holds(m, &o, wanted)?;
        h.give_boolean(m, holds, truth)
    } else if let Some((m, wanted)) = by_object.iter().find(|(m, _)| is(m)) {
        // "Return True if this intrinsic is less than the instance anobject" (clintr0c, clintr07,
        // clintr03, clintr0d, clintr08), in PIC 99 COMP-5: intrnsic.cbl sends the
        // "...byLengthValue" method with the size and the value of the other instance.
        let (_, o) = instance_in(h, m, one(m)?)?;
        fits(m, o.len())?;
        picx_branch(h, m, "StringLengthInBytes", &[&o])?;
        let holds = holds(m, &o, wanted)?;
        h.give_boolean(m, holds, "PIC 99 COMP-5")
    } else if is("equalsIgnoreCase") && is_picx {
        // "The comparison is not case sensitive" (clpicx0g), in PIC 99 COMP-X: false if the sizes
        // differ, else the two in upper case (picx.cbl).
        let (_, o) = instance_in(h, "equalsIgnoreCase", one("equalsIgnoreCase")?)?;
        let up = |s: &[u8]| folded(h.unspecified(), s, true, "equalsIgnoreCase", class);
        let same = o.len() == bytes.len() && up(bytes)? == up(&o)?;
        h.give_boolean("equalsIgnoreCase", same, "PIC 99 COMP-X")
    } else if is("compareTo") && is_picx {
        // "Return 1 if this cobolpicx is greater than anArray", -1 if less, 0 if equal (clpicx0a),
        // as COBOL compares them (picx.cbl).
        let (_, o) = instance_in(h, "compareTo", one("compareTo")?)?;
        let n = match compare_characters(bytes, &o) {
            Less => -1,
            Equal => 0,
            Greater => 1,
        };
        h.give_integer("compareTo", n)
    } else if is("indexOfString") && is_picx {
        // "the index position of the first occurrence of anObject (starting the search at anIndex)
        // in the receiver. If no such element is found, answer zero" (clpicx0j); an index outside
        // the data raises exception 3 (picx.cbl).
        let [o, index] = arguments else { return wrong("the method \"indexOfString\" has two parameters".into()) };
        let i = h.index_in("indexOfString", index)?;
        let start = match usize::try_from(i) {
            Ok(i) if (1..=bytes.len()).contains(&i) => i,
            _ => return raised(format!("{} is {i}, which is outside the bounds of the {class} data, 1 to {}, for \"indexOfString\"", h.name_of(index), bytes.len())),
        };
        let (_, o) = instance_in(h, "indexOfString", o)?;
        let found = (start..).take_while(|&i| bytes.len() + 1 >= i + o.len()).find(|&i| bytes[i - 1..i - 1 + o.len()] == o[..]).unwrap_or(0);
        h.give_word("indexOfString", found as u32)
    } else if is("concat") && is_picx {
        // "concatenating this picx with anObject. If this method was invoked with an INVOKE AS a
        // static will be returned, otherwise an object reference" (clpicx0b): the two, as long as
        // they are (picx.cbl).
        let (_, o) = instance_in(h, "concat", one("concat")?)?;
        let made = [bytes, &o[..]].concat();
        let size = made.len();
        // Of an object, by "withLengthValue" (picx.cbl, line 712).
        if let Holder::Object(_) = holder {
            picx_branch(h, "concat", "isDBCSStringLengthValue", &[&made])?;
        }
        give_held(h, "concat", made, Template { intrinsic: Intrinsic::PicX, size })
    } else if is("asSeparateLines") && is_picx {
        // "an ordered collection of cobolpicx's which represents each separate line" (clpicx04):
        // by picx.cbl, "ofReferences" of 5, with an instance for each part between line feeds which
        // is not empty, with INVOKE ... AS too.
        no_arguments("asSeparateLines")?;
        // Each by "withLengthValue" (picx.cbl, lines 811 and 829).
        picx_branch(h, "asSeparateLines", "isDBCSStringLengthValue", &[bytes])?;
        let elements = bytes
            .split(|&b| b == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| h.new_library(Library::Value(Template { intrinsic: Intrinsic::PicX, size: line.len() }, line.to_vec()), false))
            .collect();
        let made = h.new_library(Library::Ordered { elements, capacity: 5, values: None, sorted: None }, false);
        h.give_object("asSeparateLines", Some(made))
    } else if (is("asCOMP5") || is("asCompX")) && !is_picx {
        // "Return self or a new object if this was an intrinsic invoke" (clcmp502, clcmpx03);
        // "Return an instance of a COMPX with the same value as this COMP5" and the other way
        // (clcmp503, clcmpx02), of the same size. SignedCobolComp5 has them of COBOLComp5
        // (clscm5zz), whose "asCOMP5" gives an instance of its own class ("selfclass", comp5.cbl),
        // and whose "asCompX" has no number without a sign for a negative one.
        no_arguments(name)?;
        let to = match (is("asCOMP5"), is_signed) {
            (true, true) => Intrinsic::SComp5,
            (true, false) => Intrinsic::Comp5,
            (false, _) => Intrinsic::CompX,
        };
        if is_signed && to == Intrinsic::CompX && signed_in(bytes, is_little) < 0 {
            return wrong("not supported: \"asCompX\" of negative SignedCobolComp5 data, as cobolcompx holds numbers without a sign, and no page tells what \"the same value\" (clcmp503) is then".into());
        }
        let made = match holder {
            Holder::Object(o) if to == t.intrinsic => o,
            _ => {
                let value = number_bytes(to, number_in(t.intrinsic, bytes, is_little), t.size, is_little);
                h.new_library(Library::Value(Template { intrinsic: to, size: t.size }, value), false)
            }
        };
        h.give_object(name, Some(made))
    } else if is("asPicX") && !is_picx {
        // "Convert this comp-5 to a picx representation with no leading zeroes" (clcmp505,
        // clcmpx04): an instance with INVOKE ... AS too (comp5.cbl, compx.cbl).
        no_arguments("asPicX")?;
        let digits = digits("asPicX")?;
        // By "withLengthValue" of cobolpicx (comp5.cbl, line 326; compx.cbl, line 279).
        library_branch(h, &format!("\"asPicX\" of {class}"), "\"setValue\" of picx.cbl", "isDBCSStringLengthValue", &[&digits])?;
        let size = digits.len();
        let made = h.new_library(Library::Value(Template { intrinsic: Intrinsic::PicX, size }, digits), false);
        h.give_object("asPicX", Some(made))
    } else if is("equalsIgnoreCasebyLengthValue") && is_picx {
        // "the comparison ignores the case of the characters" (clpicx0m): picx.cbl makes data of
        // the length from the value and gives false if the lengths differ; else it compares them in
        // upper case.
        let o = other(h, "equalsIgnoreCasebyLengthValue")?;
        // picx.cbl makes it with "withValue" (line 165).
        picx_branch(h, "equalsIgnoreCasebyLengthValue", "isDBCSStringLengthValue", &[&o])?;
        let up = |s: &[u8]| folded(h.unspecified(), s, true, "equalsIgnoreCasebyLengthValue", class);
        let same = o.len() == bytes.len() && up(bytes)? == up(&o)?;
        h.give_boolean("equalsIgnoreCasebyLengthValue", same, truth)
    } else if (is("isComp5") && t.intrinsic.is_comp5()) || (is("isCompX") && t.intrinsic == Intrinsic::CompX) {
        // "Return 1 indicating this is a COBOLComp-5 object" (clcmp50a, clcmpx09).
        no_arguments(name)?;
        h.give_boolean(name, true, "PIC 99 COMP-5")
    } else if is("isComp5") || is("isCompX") {
        // Those of Base: "Return 0 inidcating this is not a COBOL Comp-5 object" (clbase12, clbase13).
        no_arguments(name)?;
        h.give_boolean(name, false, "PIC 99 COMP-5")
    } else if is("isIndexed") || is("isComponent") {
        // "Return true is this object is an indexed instance", "a component" (clintr0b, clintr0a):
        // 1 and 0 in intrnsic.cbl.
        no_arguments(name)?;
        h.give_boolean(name, is("isIndexed"), "PIC 99 COMP-5")
    } else if is("containsCharacters") && is_picx {
        // "Return true if this type of collection contains characters" (clpicx0c): true in picx.cbl.
        no_arguments(name)?;
        h.give_boolean(name, true, "PIC 99 COMP-5")
    } else if is("getValue") {
        // "Return the value of this Intrinsic" in a PIC 9(9) COMP-5 (clintr06); intrnsic.cbl gives
        // back the bytes of the data, as many as it has: the two agree for four.
        no_arguments("getValue")?;
        if t.size != 4 {
            return wrong(format!("not supported: \"getValue\" of data of {} bytes, as its page gives back PIC 9(9) COMP-5, four bytes, and the source of 1996 the bytes of the data", t.size));
        }
        h.give_bytes("getValue", bytes)
    } else if is("setValue") {
        // "the number of bytes read from avalue is equal to the current size of the Intrinsic" (clintr0k).
        let [value] = arguments else { return wrong("the method \"setValue\" has one parameter".into()) };
        nothing_back(h, "setValue")?;
        let from = h.bytes_of(value)?;
        if from.len() < t.size {
            return wrong(format!("\"setValue\" reads {} bytes, the size of the intrinsic, but {} has {}, so it would read past its end", t.size, h.name_of(value), from.len()));
        }
        picx_branch(h, "setValue", "isDBCSStringLengthValue", &[&from[..t.size]])?;
        put_held(h, holder, t, &from[..t.size])
    } else if is("hash") {
        no_arguments("hash")?;
        match hash_of(t, bytes, is_little) {
            Some(value) => h.give_integer("hash", value),
            None => wrong(decide("UOO064", h.unspecified(), format!("not supported: \"hash\" of {class} data whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then"))),
        }
    } else if is("display") && is_picx {
        // "Display the value of this CobolPICX" (clpicx0f), without ending the line, as "display"
        // of the class library does.
        no_arguments("display")?;
        nothing_back(h, "display")?;
        h.write_out(bytes)
    } else if (is("at") || is("atPut")) && is_picx {
        // "the contents of the receiver at the index position anIndex", "Replace" them (clpicx06,
        // clpicx07): one character, of an index from 1 to the size, else exception 3 (picx.cbl).
        let m = if is("at") { "at" } else { "atPut" };
        let (index, value) = match (m, arguments) {
            ("at", [index]) => (index, None),
            ("atPut", [index, value]) => (index, Some(value)),
            _ => return wrong(format!("the method {m:?} has {} parameter{}", if m == "at" { "one" } else { "two" }, if m == "at" { "" } else { "s" })),
        };
        let i = h.index_in(m, index)?;
        let i = match usize::try_from(i) {
            Ok(i) if (1..=bytes.len()).contains(&i) => i - 1,
            _ => return raised(format!("{} is {i}, which is outside the bounds of the {class} data, 1 to {}, for {m:?}", h.name_of(index), bytes.len())),
        };
        match value {
            None => {
                if let Some(Given { name: to, size, .. }) = h.returning().filter(|g| g.size != 1) {
                    return wrong(format!("not supported: \"at\" into {to}, which has {size} bytes, as the method gives back PIC X"));
                }
                h.give_bytes("at", &bytes[i..=i])
            }
            Some(value) => {
                nothing_back(h, "atPut")?;
                let character = h.bytes_of(value)?;
                let [c] = character[..] else { return wrong(format!("the method \"atPut\" takes a character in PIC X, but {} has {} bytes", h.name_of(value), character.len())) };
                picx_branch(h, "atPut", "charLengthInBytes", &[&[c]])?;
                let mut changed = bytes.to_vec();
                changed[i] = c;
                put_held(h, holder, t, &changed)
            }
        }
    } else if (is("asUppercase") || is("asLowercase") || is("asPicX") || is("trimBlanks")) && is_picx {
        // With INVOKE ... AS "a static will be returned" (clpicx02, clpicx05, clpicx0o, clpicx03):
        // in picx.cbl as many bytes as the data has, folded by CBL_TOUPPER or CBL_TOLOWER, as they
        // are, or for "trimBlanks" those "stripped of all leading and trailing spaces" moved there,
        // with spaces after them. Data of spaces only, it would take a part of no length of. Of an
        // object, a new instance: of the class for the cases, a copy ("basicCopy"), and of the
        // length of the characters which are left for "trimBlanks" (picx.cbl).
        no_arguments(name)?;
        let (made, t) = if is("asPicX") {
            (bytes.to_vec(), t)
        } else if is("trimBlanks") {
            let Some(first) = bytes.iter().position(|&b| b != b' ') else {
                return wrong(format!("not supported: \"trimBlanks\" of {class} data of spaces only, of which the source of the class library would take a part of no length"));
            };
            let last = bytes.iter().rposition(|&b| b != b' ').expect("there is one");
            let mut made = bytes[first..=last].to_vec();
            let size = made.len();
            if let Holder::Item(_) = holder {
                made.resize(bytes.len(), b' ');
            }
            (made, Template { intrinsic: Intrinsic::PicX, size })
        } else {
            (folded(h.unspecified(), bytes, is("asUppercase"), name, class)?, t)
        };
        // Of an object, a new one by "withValue" or "withLengthValue" (picx.cbl, lines 544, 755
        // and 353); "asPicX" by "basicCopy" (line 378).
        if matches!(holder, Holder::Object(_)) && !is("asPicX") {
            picx_branch(h, name, "isDBCSStringLengthValue", &[&made])?;
        }
        give_held(h, name, made, t)
    } else if is("asCharacterArray") || (is("description") && !is_picx) {
        // "Return an instance of a character array which has the same value as this cobolpicx"
        // (clpicx01); the digits of a number "with no leading zeroes" (clcmp501, clcmpx01); and of
        // a number "the value as the description", which intrnsic.cbl gives by "asCharacterArray"
        // (clintr02).
        no_arguments(name)?;
        let characters = if is_picx { bytes.to_vec() } else { digits(name)? };
        // By "withLengthValue" of CharacterArray (picx.cbl, line 774; comp5.cbl, line 368).
        characters_branch(h, name, &characters)?;
        let made = h.new_library(Library::Characters(characters, Text::CharacterArray), false);
        h.give_object(name, Some(made))
    } else if is("description") {
        // That of cobolpicx is the "description" of a CharacterArray of its characters (clpicx0e,
        // picx.cbl): its characters between quotation marks (chararry.cbl).
        no_arguments(name)?;
        // By "asCharacterArray" (picx.cbl, line 909).
        characters_branch(h, name, bytes)?;
        let made = h.new_library(Library::Characters([&b"\""[..], bytes, b"\""].concat(), Text::CharacterArray), false);
        h.give_object(name, Some(made))
    } else if is("getAddress") {
        wrong(decide("UOO120", h.unspecified(), format!(
            "not supported: \"getAddress\" of {class} (clintr05), as the page does not tell how long the address stays good, nor whether with INVOKE ... AS it is that of the item, and the source of 1996 does not have the method"
        )))
    } else if let Holder::Object(o) = holder {
        if is("finalize") {
            // Of Base: "Destroys the object to which this message is sent. The result is always
            // set to null" (clbase0u).
            no_arguments("finalize")?;
            h.finalize(o);
            h.give_object("finalize", None)
        } else if is("isClass") {
            // Of Base (clbase10).
            no_arguments("isClass")?;
            h.give_boolean("isClass", false, "PIC 99 COMP-5")
        } else {
            wrong(format!("not supported: the method {name:?} of an instance of {class} of the class library"))
        }
    } else {
        wrong(format!("not supported: the method {name:?} of intrinsic data, which INVOKE ... AS sends a message to, of {class}"))
    }
}

/// [MF] The template which an argument refers to, an intrinsic class or a clone of one, or
/// none for null.
pub fn template_or_null<O: Objects + ?Sized>(h: &O, method: &str, argument: &O::Arg) -> Result<Option<Template>, O::Error> {
    let not_one = || wrong(format!("the method {method:?} takes an intrinsic class, a clone of one or null, but {} is not one", h.name_of(argument)));
    if !h.is_object(argument) {
        return not_one();
    }
    match h.object_in(argument)?.map(|o| h.library(o)) {
        None => Ok(None),
        Some(Some(Library::Intrinsic(t))) => Ok(Some(*t)),
        _ => not_one(),
    }
}

/// [MF] The template of "ofValues" of a collection, which has to be an intrinsic class or a
/// clone of one.
pub fn template_of<O: Objects + ?Sized>(h: &O, method: &str, which: &str, argument: &O::Arg) -> Result<Template, O::Error> {
    match template_or_null(h, method, argument) {
        Ok(Some(t)) => Ok(t),
        _ => wrong(format!(
            "not supported: {method:?} of {which} with {} as the template: only an intrinsic class or a clone of one which \"newClass\" made is executed",
            h.name_of(argument)
        )),
    }
}

/// [MF] The element which an argument gives to a collection: an object, or for one
/// "ofValues" the data of the argument, which has to be as long as the template, as "only
/// data of the same length can be stored in collections" (clintr0j).
pub fn element_in<H: Host>(h: &mut H, method: &str, which: &str, argument: &H::Arg, values: Option<Template>) -> Result<usize, H::Error> {
    let Some(t) = values else { return element_of(h, method, which, argument) };
    let bytes = value_bytes(h, method, which, argument, t)?;
    Ok(h.new_library(Library::Value(t, bytes), false))
}

/// [MF] The data which an argument gives to a collection "ofValues" of this template.
pub fn value_bytes<O: Objects + ?Sized>(h: &O, method: &str, which: &str, argument: &O::Arg, t: Template) -> Result<Vec<u8>, O::Error> {
    if h.is_object(argument) {
        return wrong(format!("{method:?} of {which} of values of {} takes data, but {} is an object reference: \"You can't mix objects and intrinsics inside a single collection\" (7.2)", t.intrinsic.name(), h.name_of(argument)));
    }
    let bytes = h.bytes_of(argument)?;
    if bytes.len() != t.size {
        return wrong(format!("{method:?} of {which} of values of {} bytes with {}, which has {}: \"only data of the same length can be stored in collections\" (clintr0j)", t.size, h.name_of(argument), bytes.len()));
    }
    Ok(bytes)
}

/// [MF] What a method of a collection gives back of an element: an object, or of one
/// "ofValues" its data, into an item as long as the template: "Because a data item is
/// returned, we can show it using the display verb" (7.2).
pub fn give_element<H: Host>(h: &mut H, method: &str, element: Option<usize>, values: Option<Template>) -> Result<(), H::Error> {
    let returning = h.returning();
    let Some(t) = values else { return h.give_object(method, element) };
    // Every part of a collection of values is there: `element_in` makes one for each, and an
    // iteration refuses an element of an Array which "atPut" did not store (UOO026), so the
    // code UOO121 which was here is retired (unspecified/objects.toml).
    let Some(e) = element else { unreachable!("{method:?}: a collection of values has each element") };
    let Some(Library::Value(_, bytes)) = h.library(e).cloned() else { unreachable!("an element of a collection of values is one") };
    if let Some(Given { name: to, size, shape }) = &returning {
        if *size != t.size || shape & SHAPE_OBJECT != 0 {
            return wrong(format!("{method:?} gives back data of {} bytes, but {to} is not data of that length", t.size));
        }
    }
    h.give_bytes(method, &bytes)
}

/// [MF] The key or the data which an argument gives to a Dictionary: an object or null, or
/// for a part of which a clone of Association has the template, the data (7.3).
pub fn part_in<H: Host>(h: &mut H, method: &str, argument: &H::Arg, template: Option<Template>) -> Result<Option<usize>, H::Error> {
    match template {
        None => object_of(h, method, argument),
        Some(_) => Ok(Some(element_in(h, method, "a Dictionary", argument, template)?)),
    }
}

/// [MF] A message to a CharacterArray or ByteArray which "new" or "withLength" made, whose
/// "contents are undefined" (clchar14, clchar1e, clbyar13, clbyar1d): what does not read them is
/// executed, its size, and "setValue", "moveValue" and "resetValue", which give it characters;
/// the others are not, as no page tells what the contents are.
pub fn to_undefined<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let Some(Library::Undefined(size, text)) = h.library(object).cloned() else { unreachable!("it is a CharacterArray or ByteArray of undefined contents") };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let writes = is("setValue") || is("moveValue") || is("resetValue");
    if !(writes || is("size") || is("sizeInBytes") || is("finalize") || is("isClass") || is("containsCharacters")) {
        return wrong(decide("UOO036", h.unspecified(), format!(
            "not supported: the method {name:?} of {} whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e): \"setValue\", \"moveValue\" or \"resetValue\" gives it characters",
            text.a()
        )));
    }
    // These do not read the characters, and those which write give all of them.
    h.set_library(object, Library::Characters(vec![b' '; size], text));
    let done = to_character_array(h, object, arguments, name);
    if !writes && !is("finalize") {
        h.set_library(object, Library::Undefined(size, text));
    }
    done
}

/// [MF] The file of MessageFileHandler: "MessageFileHandler is class "msgfh"" (clmsgf00 of the
/// copy of Server Express 4.0 SP2). It is not in the class library of Personal COBOL for Windows 1.1.
pub const MESSAGE_FILE_HANDLER: &str = "msgfh";

/// [MF] The file of DBCSCharacterArray: "DBCScharacterarray is class "dbcsarry"" (cldbar00 of
/// the copy of Server Express 4.0 SP2).
pub const DBCS_ARRAY: &str = "dbcsarry";

/// [MF] The file of Filename: "Filename is class "filename"" (clflnm00 of the copy of Server
/// Express 4.0 SP2).
pub const FILENAME: &str = "filename";

/// [MF] The name of the Filename which an argument refers to.
fn filename_of<O: Objects + ?Sized>(h: &O, method: &str, argument: &O::Arg) -> Result<Vec<u8>, O::Error> {
    if !h.is_object(argument) {
        return wrong(format!("the method {method:?} takes a Filename, but {} is not an object reference", h.name_of(argument)));
    }
    match h.object_in(argument)?.filter(|&o| !h.is_gone(o)).and_then(|o| h.library(o)) {
        Some(Library::Filename(n)) => Ok(n.clone()),
        _ => wrong(format!("not supported: {method:?} with {}, which does not refer to a Filename", h.name_of(argument))),
    }
}

/// [MF] The characters of a parameter in PIC X up to a null, as the methods with Z take them.
fn up_to_null<H: Host>(h: &H, method: &str, argument: &H::Arg) -> Result<Vec<u8>, H::Error> {
    let bytes = h.bytes_of(argument)?;
    match bytes.iter().position(|&b| b == 0) {
        Some(end) => Ok(bytes[..end].to_vec()),
        None => wrong(format!("the method {method:?} takes a string which ends with a null, but {} has none", h.name_of(argument))),
    }
}

/// [MF] A message to the class Filename (clflnm06): the four methods which make one from a name.
/// "expandWildcards" and "findFirst" are not executed, as the pages do not tell which wildcards
/// there are nor in which order they give the files (clflnm0d, clflnm0h).
pub fn to_filenames<H: Host>(h: &mut H, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let made = if is("withValue") {
        // "Takes a null terminated pic x as the parameter to create a filename" (clflnm13).
        let [value] = arguments else { return wrong("the method \"withValue\" has one parameter".into()) };
        up_to_null(h, name, value)?
    } else if is("withName") {
        // "Takes a characterarray as the parameter to create a filename" (clflnm12).
        let [value] = arguments else { return wrong("the method \"withName\" has one parameter".into()) };
        string_of(h, name, Text::CharacterArray, value)?
    } else if is("withLengthValue") || is("withBufferLengthValue") {
        // "Takes a length and a pic x as the parameters to create a filename" (clflnm11); "Here
        // the filename is calculated by searching the the buffer backwards trimming extra
        // spaces" (clflnm14).
        let [size, value] = arguments else { return wrong(format!("the method {name:?} has two parameters")) };
        let size = h.size_in(name, size)?;
        let bytes = h.bytes_of(value)?;
        if size > bytes.len() {
            return wrong(format!("not supported: {name:?} with {size} bytes of {}, which has {}: what is after it is not read", h.name_of(value), bytes.len()));
        }
        let mut made = bytes[..size].to_vec();
        if is("withBufferLengthValue") {
            made.truncate(made.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1));
        }
        made
    } else if is("expandWildcards") || is("findFirst") {
        return wrong(decide("UOO124", h.unspecified(), format!("not supported: {name:?} of Filename, as the class library reference does not tell which wildcards there are, nor in which order it gives the files (clflnm0d, clflnm0h)")));
    } else {
        return wrong(format!("not supported: the method {name:?} of the class Filename of the class library"));
    };
    let made = h.new_library(Library::Filename(made), false);
    h.give_object(name, Some(made))
}

/// [MF] The name of a Filename as a path of the system, which the methods which look at the file
/// take as it is: "A Filename instance represents an operating system filename" (clflnm00).
fn system_path(name: &[u8], method: &str) -> Result<std::path::PathBuf, String> {
    match std::str::from_utf8(name) {
        Ok(n) => Ok(std::path::PathBuf::from(n)),
        Err(_) => Err(format!("not supported: {method:?} of a Filename whose name is not of UTF-8, which the system does not take here")),
    }
}

/// [MF] What the system tells of the file which a Filename names, or None if there is none, as
/// for an empty name.
fn file_there(policy: &Policy, name: &[u8], method: &str) -> Result<Option<std::fs::Metadata>, String> {
    if name.is_empty() {
        return Ok(None);
    }
    match std::fs::metadata(crate::current_folder::at(&system_path(name, method)?)) {
        Ok(m) => Ok(Some(m)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(decide("UOO125", policy, format!("not supported: {method:?} of a Filename whose file the system does not tell of, as the class library reference does not tell what it gives back then"))),
    }
}

/// [MF] A name of Filename divided as its pages show it, with "c:\dos\fred.txt" (clflnm0r,
/// clflnm0f): its path up to the last "\", with it, and the rest. The pages show only names with
/// a directory and "\"; how they take a name without one, or with "/", they do not tell.
fn split_directory<'n>(name: &'n [u8], method: &str) -> Result<(&'n [u8], &'n [u8]), String> {
    match name.iter().rposition(|&b| b == b'\\') {
        Some(i) if !name.contains(&b'/') => Ok((&name[..=i], &name[i + 1..])),
        _ => Err(format!(
            "not supported: {method:?} of a Filename without \"\\\" or with \"/\", as the class library reference shows only names such as c:\\dos\\fred.txt"
        )),
    }
}

/// [MF] The name without its path divided as the pages show it, "fred.txt" into the basename
/// "fred" and the extension "txt" (clflnm05, clflnm0e): of a name with no point, or more than
/// one, or one at an end, they do not tell the parts.
fn split_extension<'n>(file: &'n [u8], method: &str) -> Result<(&'n [u8], &'n [u8]), String> {
    match file.iter().position(|&b| b == b'.') {
        Some(i) if i > 0 && i + 1 < file.len() && !file[i + 1..].contains(&b'.') => Ok((&file[..i], &file[i + 1..])),
        _ => Err(format!(
            "not supported: {method:?} of a Filename whose name after its path has no point, more than one, or one at an end, as the class library reference shows only names such as fred.txt"
        )),
    }
}

/// [MF] A part which "setPathZ", "setBasenameZ" or "setExtensionZ" puts into a name, as their
/// examples have it: a path which ends with "\", and a basename or an extension without "\", "/"
/// or a point, which is not empty.
fn new_part(policy: &Policy, part: &[u8], method: &str, is_path: bool) -> Result<(), String> {
    let fits = match is_path {
        true => part.ends_with(b"\\") && !part.contains(&b'/'),
        false => !part.is_empty() && !part.iter().any(|b| matches!(b, b'\\' | b'/' | b'.')),
    };
    match fits {
        true => Ok(()),
        false if is_path => Err(format!("not supported: {method:?} with a path which does not end with \"\\\", or has \"/\", as the class library reference shows only paths such as c:\\windows\\")),
        false => Err(decide("UOO126", policy, format!("not supported: {method:?} with a part which is empty or has \"\\\", \"/\" or a point, as the class library reference does not tell what the name becomes then"))),
    }
}

/// [MF] A message to a Filename. Of its methods (clflnmzz), these are executed: those which give
/// the name, its size, a copy, "equal", "equalsIgnoreCase", "asExternalFilename" and
/// "containsCharacters"; those which ask the system about the file, "exists", "IsDirectory" and
/// "sizeOfFile"; and the methods which set the path, basename or extension. The others are not:
/// "basename", "extension", "path", "filenameWithOutDir" and "fullfilename" give back an object
/// whose class the pages do not tell; and see each in the code.
pub fn to_filename<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let Some(Library::Filename(filename)) = h.library(object).cloned() else { unreachable!("it is a Filename") };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let one = |m: &str| -> Result<&H::Arg, H::Error> { match arguments {
        [a] => Ok(a),
        _ => wrong(format!("the method {m:?} has one parameter")),
    } };
    if is("getValue") {
        // "Returns the full filename into a buffer" (clflnm0l).
        no_arguments(name)?;
        h.give_bytes(name, &filename)?;
    } else if is("getValueZ") || is("asParameter") {
        // "Returns the full filename into a buffer and null terminates the buffer" (clflnm0m,
        // clflnm04).
        no_arguments(name)?;
        h.give_bytes(name, &[&filename[..], &[0]].concat())?;
    } else if is("size") || is("sizeInBytes") {
        // "Return size of filename" (clflnm0y, clflnm0z), in PIC 9(9) COMP-5: of the name, as
        // "sizeOfFile" gives that of the file.
        no_arguments(name)?;
        let size = u32::try_from(filename.len()).map_err(|_| format!("the name of the Filename is too long for {name:?}"))?;
        h.give_word(name, size)?;
    } else if is("copy") {
        // "Returns a copy of this filename" (clflnm09).
        no_arguments(name)?;
        let made = h.new_library(Library::Filename(filename), false);
        h.give_object(name, Some(made))?;
    } else if is("equal") || is("equalsIgnoreCase") {
        // "Return 1 if this filename is equal" (clflnm0a), "regardless of case" (clflnm0b): to
        // another Filename, as "equal" of CharacterArray compares (see `same_characters`).
        let other = filename_of(h, name, one(name)?)?;
        let is_equal = match is("equal") {
            true => same_characters(h.unspecified(), name, &filename, &other)?,
            false => same_characters(h.unspecified(), name, &folded(h.unspecified(), &filename, false, name, "a Filename")?, &folded(h.unspecified(), &other, false, name, "a Filename")?)?,
        };
        h.give_boolean(name, is_equal, "PIC 99 COMP-5")?;
    } else if is("asExternalFilename") {
        // "This will return a characterArray with the filename wrapped in quotes" (clflnm02):
        // quotation marks, which the reference tells from apostrophes (the directives QUOTE and
        // APOST).
        no_arguments(name)?;
        let made = h.new_library(Library::Characters([&b"\""[..], &filename, b"\""].concat(), Text::CharacterArray), false);
        h.give_object(name, Some(made))?;
    } else if is("containsCharacters") {
        // "Return true if this type of collection contains characters" (clflnm08), as of
        // CharacterArray (clchar0h).
        no_arguments(name)?;
        h.give_boolean(name, true, "PIC 99 COMP-5")?;
    } else if is("exists") {
        // "Returns 1 if this file exists otherwise returns zero" (clflnm0c).
        no_arguments(name)?;
        let there = file_there(h.unspecified(), &filename, name)?.is_some();
        h.give_boolean(name, there, "PIC 99 COMP-5")?;
    } else if is("IsDirectory") {
        // "returns 1 is this file is a directory otherwise returns zero. If this file does not
        // exist then zero is returned" (clflnm0n).
        no_arguments(name)?;
        let is_directory = file_there(h.unspecified(), &filename, name)?.is_some_and(|m| m.is_dir());
        h.give_boolean(name, is_directory, "PIC 99 COMP-5")?;
    } else if is("sizeOfFile") {
        // "Returns this size of this file in bytes if it exists. If it does not exist then zero
        // is returned" (clflnm10), in PIC 9(9) COMP-5: of a directory, or of more bytes than
        // nine digits hold, the page does not tell.
        no_arguments(name)?;
        let size = match file_there(h.unspecified(), &filename, name)? {
            None => 0,
            Some(m) if m.is_file() && m.len() <= 999_999_999 => m.len() as u32,
            Some(_) => return wrong(decide("UOO127", h.unspecified(), format!("not supported: \"sizeOfFile\" of a Filename which names a directory, or a file of more than 999999999 bytes, as the class library reference does not tell what it gives back then (clflnm10)"))),
        };
        h.give_word(name, size)?;
    } else if is("setPathZ") || is("setBasenameZ") || is("setExtensionZ") || is("setPath") || is("setBasename") || is("setExtension") {
        // "if this filename contained the filename c:\dos\fred.txt and the new path was
        // c:\windows\ then this filename would contain c:\windows\fred.txt" (clflnm0x, clflnm0w);
        // "the new basename was alfred then this filename would contain c:\windows\alfred.txt"
        // (clflnm0t, clflnm0s); "the new extension was bak then this filename would contain
        // c:\windows\fred.bak" (clflnm0v, clflnm0u). Those with Z take a null-terminated PIC X,
        // the others an OBJECT: a CharacterArray, the only class whose objects the pages of
        // Filename tell it takes as a name ("withName", clflnm12).
        let with_z = name.ends_with(['Z', 'z']);
        let part = match with_z {
            true => up_to_null(h, name, one(name)?)?,
            false => string_of(h, name, Text::CharacterArray, one(name)?)?,
        };
        if let Some(Given { name: to, .. }) = h.returning() {
            return wrong(format!("the method {name:?} gives nothing back, but INVOKE has {to} after RETURNING"));
        }
        let is_path = is("setPathZ") || is("setPath");
        let (path, file) = split_directory(&filename, name)?;
        new_part(h.unspecified(), &part, name, is_path)?;
        let changed = if is_path {
            [&part[..], file].concat()
        } else {
            let (base, extension) = split_extension(file, name)?;
            match is("setBasenameZ") || is("setBasename") {
                true => [path, &part, b".", extension].concat(),
                false => [path, base, b".", &part].concat(),
            }
        };
        h.set_library(object, Library::Filename(changed));
    } else if is("finalize") {
        // "finalize" (clflnm0g), as of Base: "Destroys the object to which this message is
        // sent. The result is always set to null" (clbase0u).
        no_arguments(name)?;
        h.finalize(object);
        h.give_object(name, None)?;
    } else if is("isClass") {
        // Of Base (clbase10).
        no_arguments(name)?;
        h.give_boolean(name, false, "PIC 99 COMP-5")?;
    } else if is("basename") || is("extension") || is("path") || is("filenameWithOutDir") {
        return wrong(decide("UOO128", h.unspecified(), format!(
            "not supported: {name:?} of Filename, as the class library reference does not tell the class of the object which it gives back (clflnm05, clflnm0e, clflnm0r, clflnm0f), a CharacterArray or a Filename, of which a path is one too, and there is no source of Filename: \"getValue\" is executed"
        )));
    } else if is("fullfilename") {
        return wrong("not supported: \"fullfilename\" of Filename, whose page tells what \"basename\" gives back (clflnm0j)".into());
    } else if is("AppendDir") {
        return wrong("not supported: \"AppendDir\" of Filename, whose example puts c:\\windows\\tmp where c:\\dos was (clflnm01)".into());
    } else if is("findNext") {
        return wrong("not supported: \"findNext\" of Filename, as \"findFirst\" is not executed (clflnm0i)".into());
    } else if is("containsDBCSCharacters") {
        return wrong("not supported: \"containsDBCSCharacters\" of Filename, whose page tells what \"containsCharacters\" does (clflnm07)".into());
    } else if is("IsHidden") || is("IsReadOnly") || is("IsSystemFile") {
        return wrong(decide("UOO129", h.unspecified(), format!("not supported: {name:?} of Filename, as the class library reference does not tell which files of the system are hidden, read-only or system files (clflnm0o, clflnm0p, clflnm0q)")));
    } else if is("getAddress") {
        return wrong("not supported: \"getAddress\" of Filename, whose page gives back the address in an OBJECT (clflnm0k)".into());
    } else if is("asInternalFilename") {
        return wrong("not supported: \"asInternalFilename\" of Filename, whose page tells only \"Return the internal filename\" (clflnm03)".into());
    } else {
        return wrong(format!("not supported: the method {name:?} of a Filename of the class library"));
    }
    Ok(())
}

/// [MF] The file of event: "event is class "event"" (clevnt00).
pub const EVENT: &str = "event";

/// [MF] The id of an event in an argument, PIC 9(9) COMP-5 (clevnt04, clevnt05).
fn event_id_in<O: Objects + ?Sized>(h: &O, method: &str, argument: &O::Arg) -> Result<u32, O::Error> {
    match h.word_in(argument)? {
        Some(id) if h.shape(argument) & SHAPE_SIGNED == 0 => Ok(u32::try_from(id).expect("PIC 9(9) COMP-5 has four bytes")),
        _ => wrong(format!("the method {method:?} takes the id of an event in PIC 9(9) COMP-5, but {} is not described so", h.name_of(argument))),
    }
}

/// [MF] A message to the class event: "withObjectEventId", which will "Create a new event object
/// for lnkObject and lnkEventId" (clevnt05), the only method of its own (clevnt01). An event made
/// by "new" of Base is refused, as no page tells which object and id it has.
pub fn to_events<H: Host>(h: &mut H, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    if name.eq_ignore_ascii_case("withObjectEventId") {
        let [object, id] = arguments else { return wrong("the method \"withObjectEventId\" has two parameters".into()) };
        if !h.is_object(object) {
            return wrong(format!("the method \"withObjectEventId\" takes an object reference first, but {} is not one", h.name_of(object)));
        }
        let object = h.object_in(object)?;
        let id = event_id_in(h, name, id)?;
        let made = h.new_library(Library::Event { object, id }, false);
        return h.give_object(name, Some(made));
    }
    if name.eq_ignore_ascii_case("new") {
        return wrong("not supported: \"new\" of event, as the class library reference tells which object and id an event has only when \"withObjectEventId\" makes it (clevnt05)".into());
    }
    wrong(format!("not supported: the method {name:?} of the class event of the class library"))
}

/// [MF] A message to an event (clevntzz): "getId", "setId" and "getObject", and "finalize" and
/// "isClass" of Base.
pub fn to_event<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let Some(Library::Event { object: of, id }) = h.library(object).cloned() else { unreachable!("it is an event") };
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    if is("getId") {
        // "Return the id of the event" (clevnt02), in PIC 9(9) COMP-5.
        no_arguments(name)?;
        h.give_word(name, id)?;
    } else if is("setId") {
        // "Set the id of this event ti lnkEventId" (clevnt04).
        let [new] = arguments else { return wrong("the method \"setId\" has one parameter".into()) };
        let new = event_id_in(h, name, new)?;
        if let Some(Given { name: to, .. }) = h.returning() {
            return wrong(format!("the method \"setId\" gives nothing back, but INVOKE has {to} after RETURNING"));
        }
        h.set_library(object, Library::Event { object: of, id: new });
    } else if is("getObject") {
        // "Returns the object that received the event" (clevnt03): the one "withObjectEventId"
        // made it for (clevnt05).
        no_arguments(name)?;
        h.give_object(name, of)?;
    } else if is("finalize") {
        // Of Base: "Destroys the object to which this message is sent. The result is always set
        // to null" (clbase0u).
        no_arguments(name)?;
        h.finalize(object);
        h.give_object(name, None)?;
    } else if is("isClass") {
        // Of Base (clbase10).
        no_arguments(name)?;
        h.give_boolean(name, false, "PIC 99 COMP-5")?;
    } else {
        return wrong(format!("not supported: the method {name:?} of an event of the class library"));
    }
    Ok(())
}

/// [MF] The messages of the exceptions of the class library, by number from 1, word for word: the
/// "approximately ninety exception conditions" (opexcu 8.1 of Server Express 4.0 SP2) of set 1 of
/// oocobol.err of Personal COBOL for Windows 1.1 (1996, "Last modified on 94/10/14"), whose class
/// library is older than that of Server Express 4.0 SP2, which looks in OOCOBOL.LNG (clexpt03).
pub const OOCOBOL_MESSAGES: [&str; 92] = [
    "Elements cannot be added to an ArrayedCollection",
    "Size requested for Collection is too large",
    "Subscript out of range",
    "Size of the replacement collection does not match size indicated by indices",
    "Cannot remove elements from a SequenceableCollection",
    "Collections are of differing sizes",
    "This message should be implemented by my subclass",
    "Expecting a Callback as parameter to \"register\" in ExceptionHandler",
    "Received the message \"new\" with an unexpected parameter",
    "Collections are incompatible",
    "Cannot search for an empty collection",
    "The element searched for does not exist",
    "There is no element after the element searched for",
    "There is no element before the element searched for",
    "Required an instance of the class SequencedCollection as a parameter",
    "Class should not implement this method",
    "Parameters index out of range",
    "Cannot create instances of NIL",
    "Too many externals  Current limit is 100",
    "Too many additional parameters specified for a Callback (max = 6)",
    "Too many actual parameters specified for a Callback Invocation (max = 3)",
    "Receiver is not indexed",
    "Did not create instance",
    "Object does not understand message",
    "Instances should not be created for this class",
    "Method not yet implemented",
    "Cannot invoke this method using the CALL-STATIC syntax",
    "No description for this exception (Incorrect exception number)",
    "No description for this exception (Message at exception number blank)",
    "Size specified for new class is too large",
    "Persistence store error (filename, file status code) :",
    "Collection cannot grow any larger, already at maximum size",
    "Invalid parameter",
    "Error occurred while trying to load PANELS2",
    "PANELS2 ERROR: WINDOW DOES NOT EXIST",
    "PANELS2 ERROR: BAD HANDLE",
    "PANELS2 ERROR: BAD PARAMETER",
    "PANELS2 ERROR: BAD FUNCTION",
    "PANELS2 ERROR: CANNOT INITIALIZE",
    "PANELS2 ERROR: NO MORE MEMORY",
    "PANELS2 ERROR: BAD ANCESTOR",
    "PANELS2 ERROR: BAD DESCENDANT",
    "PANELS2 ERROR: CANNOT START MANAGER",
    "PANELS2 ERROR: BROKEN PIPE TO MANAGER",
    "PANELS2 ERROR: NOT YET INITIALIZED",
    "PANELS2 ERROR: PROCESS LIMIT REACHED",
    "PANELS2 ERROR: DUPLICATE INITIALIZATION",
    "PANELS2 ERROR: SESSION LOCKED",
    "PANELS2 ERROR: INVALID OP ON OBJECT",
    "PANELS2 ERROR: RESOURCE LOAD FAILURE",
    "PANELS2 ERROR: NO MORE WINDOWS",
    "PANELS2 ERROR: PANEL TOO LARGE",
    "PANELS2 ERROR: ILLEGAL OPERATION",
    "PANELS2 ERROR: BAD SCROLL DIRECTION",
    "PANELS2 ERROR: BAD SCROLL COUNT",
    "PANELS2 ERROR: WINDOW UNAVAILABLE",
    "PANELS2 ERROR: NO MENU EXISTS",
    "PANELS2 ERROR: BAD MENU ITEM ID",
    "PANELS2 ERROR: BAD TYPE",
    "PANELS2 ERROR: BAD STATE",
    "PANELS2 ERROR: BAD RANGE",
    "PANELS2 ERROR: BAD SLIDER POSITION",
    "PANELS2 ERROR: NO VALPROC NAME",
    "PANELS2 ERROR: INVALID LIST INDEX",
    "PANELS2 ERROR: CB LOCKED",
    "PANELS2 ERROR: CB REQUESTED FMT UNAVAIL",
    "PANELS2 ERROR: CB BAD FORMAT",
    "PANELS2 ERROR: CB EMPTY",
    "PANELS2 ERROR: NO CURSOR DEFINED",
    "PANELS2 ERROR: NO TABLE DEFINED",
    "PANELS2 ERROR: HOTKEY NOT DEFINED",
    "PANELS2 ERROR: INVALID HOTKEY",
    "PANELS2 ERROR: BAD FONT",
    "PANELS2 ERROR: INVALID BAND FLAGS",
    "PANELS2 ERROR: NAMED COLOR NOT FOUND",
    "PANELS2 ERROR: NO EXACT MATCH",
    "PANELS2 ERROR: NO VIRTUAL COLORMAPS",
    "PANELS2 ERROR: VIRTUAL COLORMAP FAILED",
    "PANELS2 ERROR: COLORMAP INDEX RANGE",
    "PANELS2 ERROR: TUTORIAL UNAVAILABLE",
    "Error can not complete this operation as the Event Manager is not initialized",
    "This message should have been sent before initializing the Event Manager",
    "Cannot process request after object has been created",
    "Cannot finalize Nil",
    "Cannot change the size of a virtual window after it is created",
    "Method did not compile and class was not extended",
    "Cannot call extension file",
    "Cannot use becomes on classes",
    "There are no fonts matching search criteria",
    "Could not backup the persistence file",
    "Invalid double byte character string",
    "PANELS2 ERROR: INVALID ATTRIBUTE INDEX",
];

/// [MF] "errorMessage" of the ExceptionManager: "Returns the description of the error for
/// anExceptionNumber. If the number is less than 10,000 then this is a Micro Focus predefined
/// exception, so it looks in the file OOCOBOL.LNG", in a CharacterArray (clexpt03). For a number
/// which the file does not have, the ExceptionManager of Personal COBOL for Windows 1.1 gives
/// back a CharacterArray of no characters (exptnmgr.cbl). Those from 10,000 on are in
/// USERDF.LBR\USER.LNG or in files which "registermessagefile" registered, or were registered by
/// "registermessagestring", which are not executed; a number below zero the pages do not tell.
pub fn error_message<H: Host>(h: &mut H, arguments: &[H::Arg]) -> Result<(), H::Error> {
    let [number] = arguments else { return wrong("the method \"errorMessage\" has one parameter".into()) };
    let Some(n) = h.word_in(number)? else {
        return wrong(format!("the method \"errorMessage\" takes the exception number in PIC S9(9) COMP-5, but {} is not described so", h.name_of(number)));
    };
    let text = match n {
        0..=9999 => usize::try_from(n - 1).ok().and_then(|i| OOCOBOL_MESSAGES.get(i)).map_or(&b""[..], |m| m.as_bytes()),
        _ => {
            return wrong(decide("UOO130", h.unspecified(), format!(
                "not supported: \"errorMessage\" of the exception {n}, whose message is not one of the class library: those from 10,000 on are in USERDF.LBR\\USER.LNG or in files which \"registermessagefile\" registers, or come from \"registermessagestring\", which are not executed, and the pages do not tell of numbers below zero (clexpt03)"
            )));
        }
    };
    let made = h.new_library(Library::Characters(text.to_vec(), Text::CharacterArray), false);
    h.give_object("errorMessage", Some(made))
}

/// [MF] "querymessagefile" of the ExceptionManager: "Returns the offset to which error numbers
/// from a file which has previously been registered by invoking "registermessagefile" should be
/// added ... If the file has not been registered, zero is returned", in PIC S9(9) COMP-5, of a
/// library name in PIC X(6) and a file name in PIC X(8) (clexpt05). "registermessagefile" is not
/// executed, so no file has been registered.
pub fn query_message_file<H: Host>(h: &mut H, arguments: &[H::Arg]) -> Result<(), H::Error> {
    let [library, file] = arguments else { return wrong("the method \"querymessagefile\" has two parameters".into()) };
    for (argument, size) in [(library, 6), (file, 8)] {
        if h.is_object(argument) || h.bytes_of(argument)?.len() != size {
            return wrong(format!("the method \"querymessagefile\" takes a library name in PIC X(6) and a file name in PIC X(8), but {} is not described so", h.name_of(argument)));
        }
    }
    h.give_integer("querymessagefile", 0)
}

/// [MF] The error for a method of the ExceptionManager which is not executed.
pub fn exception_manager_refusal(name: &str) -> String {
    let why = match name.to_ascii_lowercase().as_str() {
        "registermessagefile" => ", as no page tells how a message file is read, nor which offset it gives back (clexpt07), and the class library of Personal COBOL for Windows 1.1 does not have it",
        "registermessagestring" => ", as no page tells which exception number it gives back (clexpt08), and the class library of Personal COBOL for Windows 1.1 does not have it",
        _ => "",
    };
    format!("not supported: the method {name:?} of the ExceptionManager of the class library{why}")
}

/// [MF] The message of the Callback which is the system exception handler until a program sets
/// another one: the ExceptionManager does `invoke callback "new" using self messageselector
/// returning systemhandler` with "DefaultHandler" in messageselector, and the same for
/// backupsystemhandler, which it calls when the system handler is null or "active" (exptnmgr.cbl
/// of the class library of Personal COBOL for Windows 1.1, 1996, older than Server Express 4.0
/// SP2, whose pages tell only "Return the system handler" (clexpt04) and "Overrides the system
/// handler and returns the previous system handler" (clexpt09)).
pub const DEFAULT_HANDLER: &str = "DefaultHandler";

/// [MF] A new Callback for the system exception handler of the class library: [`DEFAULT_HANDLER`]
/// of the class object of the ExceptionManager.
pub fn default_handler<H: Make>(h: &mut H) -> Result<usize, H::Error> {
    let receiver = class_object(h, EXCEPTION_MANAGER)?;
    Ok(h.new_library(Library::Callback { receiver, message: DEFAULT_HANDLER.to_string(), bytes: DEFAULT_HANDLER.as_bytes().to_vec(), parameters: Vec::new() }, false))
}

/// [MF] Whether an object is a Callback for the system exception handler of the class library.
pub fn is_default_handler<H: Objects>(h: &H, object: usize) -> bool {
    match h.library(object) {
        Some(Library::Callback { receiver, message, .. }) => message.eq_ignore_ascii_case(DEFAULT_HANDLER) && matches!(h.library(*receiver), Some(Library::Class(EXCEPTION_MANAGER))),
        _ => false,
    }
}

thread_local! {
    /// Whether the program set a system exception handler of its own, see [`raised`].
    static OWN_SYSTEM_HANDLER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// [MF] "setSystemHandler" set a system exception handler of the program's own (`true`), or one
/// of the class library or null (`false`, as also at the start of a run), see [`raised`].
pub fn set_own_system_handler(is_own: bool) {
    OWN_SYSTEM_HANDLER.with(|c| c.set(is_own));
}

/// [MF] What the system exception handler of the class library displays for an exception, before
/// it reads a line and ends the run as STOP RUN does, as "defaultHandler" of Base does it (base.cbl
/// of the class library of Personal COBOL for Windows 1.1, 1996, older than Server Express 4.0
/// SP2, whose pages tell only that it "displays the error number and message, then terminates
/// the application" (20.2.2 of "OO Programming with Object COBOL")): `display spaces`, then
/// "Exception: ", the number, " not trapped by ", the "description" of the object and ".", then
/// `Description: "` with the message which "errorMessage" gives, without blanks at its ends, and
/// `"` if there is one, then `display space` and "Hit enter to terminate program.". Of the
/// exception 23 it displays "23 not trapped instance not created" in place of the number and
/// what follows. `description` is the "description" of the object, or why it is not known.
pub fn default_handler_text(id: i128, description: Result<String, String>) -> Result<String, String> {
    let mut text = String::from(" \nException: ");
    match id {
        23 => text += "23 not trapped instance not created",
        // `display adisplaymessage` and `display anerrormessage`, which are not in base.cbl.
        24 => {
            return Err("not supported: the exception 24 for the system exception handler of the class library, which displays then the items \"adisplaymessage\" and \"anerrormessage\", which base.cbl of Personal COBOL for Windows 1.1 does not describe".into());
        }
        0..=9999 => {
            text += &format!("{id} not trapped by {}.\n", description?);
            let message = usize::try_from(id - 1).ok().and_then(|i| OOCOBOL_MESSAGES.get(i)).map_or("", |m| m.trim_matches(' '));
            if !message.is_empty() {
                text += &format!("Description: \"{message}\"");
            }
        }
        _ => {
            return Err(format!(
                "not supported: the exception {id} for the system exception handler of the class library, which displays the message which \"errorMessage\" gives for it, which is not executed for it (clexpt03)"
            ));
        }
    }
    text += " \nHit enter to terminate program.\n";
    Ok(text)
}

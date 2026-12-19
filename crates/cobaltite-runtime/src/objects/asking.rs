//! [MF] Messages which the class library sends to objects whose methods are written in COBOL,
//! and whose answers it goes on with: "equal" and "hash" of the keys of a Dictionary
//! (dictinry.cbl of Personal COBOL for Windows 1.1), "copy" of the elements of a collection
//! which "deepCopy" copies (collectn.cbl), and the like.
//!
//! A method of the class library asks by [`Host::ask`](super::Host::ask), or one of
//! [`Host::ask_flag`](super::Host::ask_flag), [`Host::ask_integer`](super::Host::ask_integer) and
//! [`Host::ask_object`](super::Host::ask_object), which check and read the answer. Java calls the
//! method then and there. The interpreter and compiled programs, which do not call a method from
//! within the class library, call it after the method of the class library stopped at the
//! question, and then execute the INVOKE again: the method of the class library starts again,
//! and gets the answers which it got before, in the same order, until it asks a new question or
//! is done. So a method of the class library which asks asks all its questions before it changes
//! anything, and asks the same questions each time it starts again.

use super::Passed;

/// [MF] What the class library takes from the method which it asks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Takes {
    /// Nothing: a method without RETURNING.
    Nothing,
    /// True or false: 1 or 0 in "pic x comp-5", as "bool" of dictinry.cbl, for "equal".
    Flag,
    /// A number in "pic s9(9) comp-5", as "hashvalue" of dictinry.cbl, for "hash".
    Integer,
    /// An object reference, as for "copy".
    Object,
}

/// [MF] A message which the class library sends to an object whose method is written in COBOL.
#[derive(Clone, PartialEq, Debug)]
pub struct Ask {
    pub receiver: usize,
    pub message: String,
    /// The parameters of the method, by reference: object references or data.
    pub passed: Vec<Passed>,
    pub takes: Takes,
    /// What sends it, for messages: "a Dictionary", say.
    pub by: String,
}

impl Ask {
    pub fn new(receiver: usize, message: &str, passed: Vec<Passed>, takes: Takes, by: &str) -> Ask {
        Ask { receiver, message: message.to_string(), passed, takes, by: by.to_string() }
    }

    /// [MF] Why the method of `what`, with `parameters` parameters and what it gives back
    /// (`given`: the name, the size, whether it is an object reference and whether it is a
    /// number), does not fit this message, if it does not.
    pub fn misfit(&self, what: &str, parameters: usize, given: Option<(&str, usize, bool, bool)>) -> Option<String> {
        let (message, by) = (&self.message, &self.by);
        if parameters != self.passed.len() {
            return Some(format!("{by} sends {message:?} to {what} with {} parameter{}, but its method has {parameters}", self.passed.len(), if self.passed.len() == 1 { "" } else { "s" }));
        }
        let wants = match self.takes {
            Takes::Nothing => return None,
            Takes::Flag => "1 or 0 in PIC X COMP-5",
            Takes::Integer => "a number in PIC S9(9) COMP-5",
            Takes::Object => "an object reference",
        };
        let fits = match (self.takes, given) {
            (_, None) => return Some(format!("{message:?} of {what} gives nothing back, but {by} takes {wants}")),
            (Takes::Flag, Some((_, 1, false, true))) | (Takes::Integer, Some((_, 4, false, true))) | (Takes::Object, Some((_, _, true, _))) => true,
            _ => false,
        };
        match (fits, given) {
            (false, Some((name, ..))) => Some(format!("{message:?} of {what} gives back {name}, but {by} takes {wants}")),
            _ => None,
        }
    }
}

/// [MF] The methods of the class library which may ask, by name: what compiled programs check an
/// INVOKE of a method named in a literal for, to call what the method asks.
pub const ASKING: &[&str] = &[
    // Of a Dictionary, whose keys may have "equal" and "hash" of their own (dictinry.cbl).
    "add",
    "associationAt",
    "at",
    "atOrNil",
    "atPut",
    "grow",
    "includesAssociation",
    "includesKey",
    "removeAssociation",
    "removeKey",
    // Of a collection, which sends "copy" to its elements (collectn.cbl).
    "deepCopy",
    // Of an Array, an OrderedCollection and a SortedCollection, which send "equal" to the
    // elements which they hold (collectn.cbl, sequence.cbl, dynarray.cbl), and of an Association
    // whose key is an object (associtn.cbl).
    "addAfter",
    "addBefore",
    "after",
    "before",
    "copyReplaceAll",
    "copyWithOut",
    "equalbyLengthValue",
    "firstIndexOf",
    "includes",
    "indexOf",
    "indexOfSubCollection",
    "isat",
    "lastIndexOf",
    "occurrencesOf",
    "remove",
    "removeAll",
    "replaceAll",
    // Of a ValueSet and a Bag, which send "hash" and "equal" to find the places of their
    // elements (valueset.cbl, bag.cbl), and of what makes one: "keys" of a Dictionary
    // (dictinry.cbl), "asBag", "asValueSet" and "withAll" (collectn.cbl).
    "addwithOccurrences",
    "asBag",
    "asValueSet",
    "concat",
    "keys",
    "minus",
    "withAll",
];

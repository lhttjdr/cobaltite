//! What JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE do, as a program has them: the
//! interpreter with the places and expressions of its programs, and a compiled program with
//! what its code finds for them. `cobaltite_description::markup` executes them for both.
//!
//! An item of a group or a table is found by the numbers of its occurrences: those of the
//! statement, and then one for each table around it in the group, each counted from 0.

use serde::{Deserialize, Serialize};

use crate::Figurative;

/// The kinds of what the statements have: those of a program, or what the code of a compiled
/// one gives for them.
pub trait Parts {
    /// An item which is used or set, which is found with the numbers of its occurrences.
    type Item: Clone + std::fmt::Debug;
    /// A literal or an item which gives characters.
    type Text: Clone + std::fmt::Debug;
    /// A table in a group: how many occurrences it has now, and at most.
    type Table: Clone + std::fmt::Debug;
}

/// The points of behaviour no manual settles (docs/unspecified-behaviour.md, area `UXJ`) which a
/// statement can reach while it runs, each with the text of its refusal. They are decided when the
/// statement is lowered, with the policy of the program, so that the interpreter and compiled
/// programs refuse them with the same text. Only UXJ029 and UXJ030 have a value which a statement could take
/// ([`ParseJson::encoding`], [`ParseJson::detail`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsettled(pub Vec<(String, String)>);

impl Unsettled {
    /// The refusal of the point `code`, reached at `place`.
    pub fn refusal(&self, code: &str, place: impl std::fmt::Display) -> String {
        match self.0.iter().find(|(c, _)| c == code) {
            Some((_, text)) => format!("not supported: {place} ({text})"),
            // The lowering decides every point of the area (`cobaltite_ir::markup`); its tests check it.
            None => format!("not supported: {place} ({code} was not decided when the statement was lowered, which is a defect of Cobaltite)"),
        }
    }
}

/// JSON GENERATE and XML GENERATE.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Item: Serialize, P::Text: Serialize, P::Table: Serialize", deserialize = "P::Item: Deserialize<'de>, P::Text: Deserialize<'de>, P::Table: Deserialize<'de>"))]
pub struct Generate<P: Parts> {
    /// `None` for JSON.
    pub xml: Option<XmlForm<P>>,
    pub into: P::Item,
    pub count: Option<P::Item>,
    /// JSON-CODE or XML-CODE.
    pub code: P::Item,
    pub from: Shape<P>,
    /// The decimal point of the numbers which are written.
    pub point: char,
    /// As the manuals of Micro Focus have it: what they do not tell is refused.
    pub micro_focus: bool,
    /// The points of behaviour no manual settles which it can reach while it runs.
    pub unsettled: Unsettled,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Text: Serialize", deserialize = "P::Text: Deserialize<'de>"))]
pub struct XmlForm<P: Parts> {
    pub has_declaration: bool,
    pub namespace: Option<P::Text>,
    pub prefix: Option<P::Text>,
    /// There is a SUPPRESS, so that groups without anything in them are left out.
    pub suppresses: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Item: Serialize, P::Table: Serialize", deserialize = "P::Item: Deserialize<'de>, P::Table: Deserialize<'de>"))]
pub struct ParseJson<P: Parts> {
    pub text: P::Item,
    pub into: Shape<P>,
    /// JSON-CODE
    pub code: P::Item,
    /// JSON-STATUS
    pub status: P::Item,
    /// As the manuals of Micro Focus have it: other codes, and more is refused.
    pub micro_focus: bool,
    /// The encoding of characters other than ASCII in an alphanumeric item, if the policy accepts the
    /// point UXJ029.
    pub encoding: Option<String>,
    /// WITH DETAIL of Micro Focus.
    pub detail: Option<Detail>,
    /// The points of behaviour no manual settles which it can reach while it runs.
    pub unsettled: Unsettled,
}

/// [MF] WITH DETAIL: the statement writes a message for each reason of JSON-CODE and JSON-STATUS.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Detail {
    /// The line of the statement, which the messages have.
    pub line: usize,
    /// The policy accepts the point UXJ030: the messages are written. Else a statement which has one to write is refused.
    pub is_written: bool,
}

/// The items of XML PARSE, and of its special registers.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Item: Serialize", deserialize = "P::Item: Deserialize<'de>"))]
pub struct ParseXml<P: Parts> {
    pub from: P::Item,
    /// With ENCODING 1208.
    pub is_unicode: bool,
    pub code: P::Item,
    pub event: P::Item,
    pub information: P::Item,
    /// XML-TEXT, XML-NAMESPACE and XML-NAMESPACE-PREFIX, with all they have room for, and
    /// the lengths of what they have. Or those for national characters.
    pub texts: [(P::Item, P::Item); 3],
    /// The lengths of the others, which are empty.
    pub empty: [P::Item; 3],
    /// As the manuals of Micro Focus have it: what they do not tell is refused.
    pub micro_focus: bool,
    /// The points of behaviour no manual settles which it can reach while it runs.
    pub unsettled: Unsettled,
}

/// A group or item, and what its text looks like.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Item: Serialize, P::Table: Serialize", deserialize = "P::Item: Deserialize<'de>, P::Table: Deserialize<'de>"))]
pub struct Shape<P: Parts> {
    /// An occurrence, or the first one of the whole table.
    pub place: P::Item,
    pub element: Element<P>,
    /// JSON: there is only the value, without the name.
    pub is_omitted: bool,
}

/// An item of a [`Shape`].
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Item: Serialize, P::Table: Serialize", deserialize = "P::Item: Deserialize<'de>, P::Table: Deserialize<'de>"))]
pub struct Element<P: Parts> {
    /// As it is in the text.
    pub name: String,
    /// The same for reading: if not it can be in upper or lower case.
    pub is_exact: bool,
    /// One occurrence, found with the numbers of the statement and then one for each table
    /// in the shape.
    pub place: P::Item,
    pub is_alphabetic: bool,
    pub occurs: Option<P::Table>,
    /// `None` for an elementary item.
    pub items: Option<Vec<Element<P>>>,
    pub role: Role,
    /// SUPPRESS without WHEN.
    pub is_suppressed: bool,
    /// SUPPRESS with WHEN: if it is equal to one of them.
    pub unless: Vec<Figurative>,
    /// CONVERTING with BOOLEAN. All other values are false, if there is none for that.
    pub boolean: Option<Flag>,
    /// CONVERTING with NULL.
    pub null: Option<Figurative>,
    /// INDICATING: the item which tells whether it is null.
    pub indicator: Option<Indicator<P>>,
    /// IGNORING
    pub ignores_null: bool,
}

/// In what way XML has an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Element,
    Attribute,
    Content,
}

/// The values of an item with one character.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Flag {
    pub yes: Vec<(u8, u8)>,
    pub no: Option<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Item: Serialize", deserialize = "P::Item: Deserialize<'de>"))]
pub struct Indicator<P: Parts> {
    /// Found with as many numbers as the item which it is for.
    pub place: P::Item,
    pub flag: Flag,
}

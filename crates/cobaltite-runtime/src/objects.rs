//! [MF] The class library of native OO COBOL of Micro Focus: its classes which are not written in
//! COBOL, and what their methods do with their data, for the interpreter and compiled code alike.

use std::ops::Range;

/// [MF] The file of CharacterArray in the class library: "CharacterArray is class "chararry""
/// (clchar00 of the class library reference of Server Express 2.0).
pub const CHARACTER_ARRAY: &str = "chararry";
/// [MF] The file of ByteArray: "ByteArray is class "bytearry"" (clbyar00).
pub const BYTE_ARRAY: &str = "bytearry";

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
pub fn folded(text: &[u8], upper: bool, method: &str, which: &str) -> Result<Vec<u8>, String> {
    if let Some(b) = text.iter().find(|b| !b.is_ascii()) {
        return Err(format!("not supported: {method:?} of {which} with the byte x\"{b:02X}\", which is not of ASCII, as the class library reference does not tell how it is folded"));
    }
    Ok(if upper { text.to_ascii_uppercase() } else { text.to_ascii_lowercase() })
}

/// [MF] "converting this instance from an external filename to an internal one. This means
/// stripping any enclosing quotes from the value" (clchar05, clbyar05): a quote or an apostrophe
/// at both ends. One at a single end, the page does not tell what becomes of.
pub fn internal_filename(text: &[u8], which: &str) -> Result<Vec<u8>, String> {
    let is_quote = |b: Option<&u8>| matches!(b, Some(b'"' | b'\''));
    match (text.first(), text.last()) {
        (Some(f), Some(l)) if text.len() >= 2 && is_quote(Some(f)) && f == l => Ok(text[1..text.len() - 1].to_vec()),
        (f, l) if is_quote(f) || is_quote(l) => Err(format!(
            "not supported: \"asInternalFilename\" of {which} which has a quote at one end only, or different ones at its ends, as the class library reference does not tell what it does then"
        )),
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
/// linefeed at the end, or one in an empty string, the pages do not tell.
pub fn lines(text: &[u8], which: &str) -> Result<Vec<Vec<u8>>, String> {
    if text.is_empty() || text.ends_with(b"\n") {
        return Err(format!("not supported: \"asSeparateLines\" of {which} which is empty or ends with a linefeed, as the class library reference does not tell whether a line comes after it"));
    }
    Ok(text.split(|&b| b == b'\n').map(<[u8]>::to_vec).collect())
}

/// [MF] "Assumes contents of this instance are numbers and returns as a PIC S9(9) COMP-5"
/// (clchar02, clbyar02): of digits only, as what it does with others, the pages do not tell.
pub fn digits_value(text: &[u8], which: &str) -> Result<i32, String> {
    let refused = || format!("not supported: \"asCOMP5\" of {which} which is not only digits of a number up to 999999999, as the class library reference does not tell what it does then");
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
/// [MF] The file of ValueSet: "ValueSet is class "valueset"" (clvalu00).
pub const VALUE_SET: &str = "valueset";
/// [MF] The file of IdentitySet: "IdentitySet is class "iset"" (cliset00).
pub const IDENTITY_SET: &str = "iset";

/// [MF] The file of COBOLComp5: "COBOLComp5 is class "comp5"" (clcmp500).
pub const COMP5: &str = "comp5";
/// [MF] The file of cobolcompx: "cobolcompx is class "compx"" (clcmpx00).
pub const COMPX: &str = "compx";
/// [MF] The file of cobolpicx: "cobolpicx is class "picx"" (clpicx00).
pub const PICX: &str = "picx";
/// [MF] The file of Callback: "Callback is class "callback"" (clcalb00).
pub const CALLBACK: &str = "callback";
/// [MF] The file of entryCallback: "entryCallback is class "entrycll"" (clentr00).
pub const ENTRY_CALLBACK: &str = "entrycll";
/// [MF] The file of the ExceptionManager: "Exceptionmanager is class "exptnmgr"" (clexpt00).
pub const EXCEPTION_MANAGER: &str = "exptnmgr";

/// [MF] An intrinsic class of the library: "The three COBOL data types supported by the Class
/// Library are: PIC X(n), PIC X(n) COMP-X, PIC X(n) COMP-5" (18.1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Intrinsic {
    PicX,
    Comp5,
    CompX,
}

impl Intrinsic {
    pub fn name(self) -> &'static str {
        match self {
            Intrinsic::PicX => "cobolpicx",
            Intrinsic::Comp5 => "COBOLComp5",
            Intrinsic::CompX => "cobolcompx",
        }
    }

    pub fn file(self) -> &'static str {
        match self {
            Intrinsic::PicX => PICX,
            Intrinsic::Comp5 => COMP5,
            Intrinsic::CompX => COMPX,
        }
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
    /// The data of an element of a collection "ofValues", which "stores intrinsic data
    /// instead of object handles" (7.2), as long as its template.
    Value(Template, Vec<u8>),
    /// A Dictionary or IdentityDictionary "ofValues", whose template is Association, with keys
    /// and data which are objects, or a clone of it: each key, and its data or null; an
    /// IdentityDictionary compares keys by object reference.
    Dictionary { entries: Vec<(usize, Option<usize>)>, identity: bool, keys: Option<Template>, data: Option<Template> },
    /// A Bag, with its elements, as often as each was added, "ofValues" of a template or
    /// "ofReferences".
    Bag { elements: Vec<usize>, values: Option<Template> },
    /// An Array, with an element at each index, or none where "atPut" did not store one.
    Array { elements: Vec<Option<usize>>, values: Option<Template> },
    /// An OrderedCollection, with its elements in order and the capacity it was made with; or a
    /// SortedCollection, with how it sorts them.
    Ordered { elements: Vec<usize>, capacity: usize, values: Option<Template>, sorted: Option<Sorted> },
    /// A ValueSet or IdentitySet, with its elements, the capacity it was made with until
    /// "grow" makes it larger by what the reference does not tell, and whether it compares
    /// elements by object reference, as an IdentitySet does.
    Set { elements: Vec<usize>, capacity: Option<usize>, identity: bool, values: Option<Template> },
    /// A Callback: the object which gets the message, its name, and where the parameters which
    /// "new" got are, whose "addresses ... are stored" (clcalb06).
    Callback { receiver: usize, message: String, parameters: Vec<Range<usize>> },
    /// An entryCallback: the name of the entry-point, and where the parameters which "new" got
    /// are (clentr09).
    EntryCallback { entry: String, parameters: Vec<Range<usize>> },
}

/// [MF] The classes of the class library which are executed, as messages tell them.
pub const LIBRARY_CLASSES: &str = "CharacterArray, ByteArray, Dictionary, IdentityDictionary, Association, Bag, Array, OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, cobolcompx, cobolpicx, Callback, entryCallback and ExceptionManager";

/// [MF] The class object of a class of the class library, by its file, which is not written in
/// COBOL: "COBOLPICX can store data one byte in length; COBOLCOMP5 and COBOLCOMPX can store data
/// four bytes in length" (18.2.1).
pub fn library_class(file: &str) -> Option<Library> {
    let intrinsic = |intrinsic, size| Some(Library::Intrinsic(Template { intrinsic, size }));
    match file {
        PICX => intrinsic(Intrinsic::PicX, 1),
        COMP5 => intrinsic(Intrinsic::Comp5, 4),
        COMPX => intrinsic(Intrinsic::CompX, 4),
        _ => [CHARACTER_ARRAY, BYTE_ARRAY, DICTIONARY, IDENTITY_DICTIONARY, ASSOCIATION, BAG, ARRAY, ORDERED, SORTED, VALUE_SET, IDENTITY_SET, CALLBACK, ENTRY_CALLBACK, EXCEPTION_MANAGER].into_iter().find(|f| *f == file).map(Library::Class),
    }
}

impl Library {
    /// The file of its class.
    pub fn class(&self) -> &'static str {
        match self {
            Library::Characters(_, t) => t.file(),
            Library::Class(c) => c,
            Library::Intrinsic(t) | Library::Value(t, _) => t.intrinsic.file(),
            Library::Association { .. } => ASSOCIATION,
            Library::Dictionary { identity: false, .. } => DICTIONARY,
            Library::Dictionary { identity: true, .. } => IDENTITY_DICTIONARY,
            Library::Set { identity: false, .. } => VALUE_SET,
            Library::Set { identity: true, .. } => IDENTITY_SET,
            Library::Bag { .. } => BAG,
            Library::Array { .. } => ARRAY,
            Library::Ordered { sorted: None, .. } => ORDERED,
            Library::Ordered { sorted: Some(_), .. } => SORTED,
            Library::Callback { .. } => CALLBACK,
            Library::EntryCallback { .. } => ENTRY_CALLBACK,
        }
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

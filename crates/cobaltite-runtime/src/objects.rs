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

/// What fails in a method of the class library: a text, or what the interpreter or the compiled
/// program fails with of its own, as an error of output.
pub fn wrong<T, E: From<String>>(text: String) -> Result<T, E> {
    Err(E::from(text))
}

/// [MF] What a collection raises, which ends the run, as no exception handler is registered
/// (20.2.6).
pub fn raised<T, E: From<String>>(text: String) -> Result<T, E> {
    wrong(format!("{text}, so it raises an exception, which ends the run as no exception handler is registered"))
}

/// What the methods of the class library read of the objects and of the arguments of INVOKE,
/// which the interpreter and compiled programs keep each in their own way.
pub trait Objects {
    /// An argument of INVOKE.
    type Arg;
    type Error: From<String>;
    /// The name of the data item of an argument, for messages.
    fn name_of(&self, argument: &Self::Arg) -> String;
    fn is_object(&self, argument: &Self::Arg) -> bool;
    /// The bytes of the data item of an argument.
    fn bytes_of(&self, argument: &Self::Arg) -> Result<Vec<u8>, Self::Error>;
    /// The object which an argument which is an object reference refers to, or null.
    fn object_in(&self, argument: &Self::Arg) -> Result<Option<usize>, Self::Error>;
    /// A size of the class library, PIC S9(9) COMP-5, as the argument has it.
    fn size_in(&self, method: &str, argument: &Self::Arg) -> Result<usize, Self::Error>;
    /// An index of the class library, PIC S9(9) COMP-5, as the argument has it.
    fn index_in(&self, method: &str, argument: &Self::Arg) -> Result<i128, Self::Error>;
    /// What an object of the class library which is not written in COBOL holds.
    fn library(&self, object: usize) -> Option<&Library>;
    /// "finalize" destroyed it.
    fn is_gone(&self, object: usize) -> bool;
}

/// What a method of the class library does besides reading: it gives back what is after
/// RETURNING, makes objects and changes them, and writes.
pub trait Host: Objects {
    /// The name of the data item after RETURNING and its size, if INVOKE has RETURNING.
    fn returning(&self) -> Option<(String, usize)>;
    fn give_boolean(&mut self, method: &str, value: bool, picture: &str) -> Result<(), Self::Error>;
    fn give_integer(&mut self, method: &str, value: i32) -> Result<(), Self::Error>;
    /// Characters at the start of the data item after RETURNING.
    fn give_bytes(&mut self, method: &str, bytes: &[u8]) -> Result<(), Self::Error>;
    fn give_object(&mut self, method: &str, object: Option<usize>) -> Result<(), Self::Error>;
    fn set_library(&mut self, object: usize, library: Library);
    /// "finalize" of Base destroys it.
    fn finalize(&mut self, object: usize);
    fn new_library(&mut self, library: Library) -> usize;
    /// What "display" writes: on the console, where DISPLAY writes, without ending the line.
    fn write_out(&mut self, characters: &[u8]) -> Result<(), Self::Error>;
}

/// [MF] A message to the class CharacterArray or ByteArray: only those which make one with
/// characters which the program gives are executed; "new" and "withLength" make one whose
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
    } else if is("withSpaceTerminator") {
        return wrong(format!(
            "not supported: \"withSpaceTerminator\" of {}, whose name tells of a space at the end, but whose page tells of a null-terminated string (clchar1j, clbyar1i)",
            text.name()
        ));
    } else {
        return wrong(format!("not supported: the method {name:?} of the class {} of the class library", text.name()));
    };
    let made = h.new_library(Library::Characters(characters, text));
    h.give_object(name, Some(made))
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
        _ => wrong(format!("not supported: {method:?} with {}, which does not refer to {}", h.name_of(argument), text.a())),
    }
}

/// [MF] A message to a CharacterArray or ByteArray. Of its methods and those it inherits
/// (clchar00, clbyar00), only these are executed. Comparing by order ("compareTo",
/// "greaterThan", "lessThan" and the others) is not, as no page tells how it orders
/// characters, nor are "hash" and "description", whose values no page tells.
pub fn to_character_array<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<(), H::Error> {
    let Some(Library::Characters(characters, text)) = h.library(object).cloned() else { unreachable!("it is a CharacterArray or ByteArray") };
    let which = text.a();
    let returning = h.returning();
    let no_arguments = |m: &str| -> Result<(), H::Error> { match arguments.is_empty() {
        true => Ok(()),
        false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
    } };
    let nothing_back = |m: &str| -> Result<(), H::Error> { match &returning {
        Some((to, _)) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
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
        // (0)" (clchar0l, clbyar0k); "ignoring case of characters" (clchar0m, clbyar0l). For
        // strings of other lengths see `same_characters`.
        let other = one(name)?;
        let others = string_of(h, name, text, other)?;
        let is_equal = if is("equal") {
            same_characters(name, &characters, &others)?
        } else {
            let x = folded(&characters, false, name, &which)?;
            let y = folded(&others, false, name, &which)?;
            same_characters(name, &x, &y)?
        };
        h.give_boolean(name, is_equal, "PIC 99 COMP-5")?;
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
            return wrong(format!("not supported: \"getValueWithSize\" of {size} bytes of {which} of {}, as the class library reference does not tell what it gives after them", characters.len()));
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
        let mut changed = characters.clone();
        changed[i] = b;
        h.set_library(object, Library::Characters(changed, text));
    } else if is("at") {
        // "Return the element at index position anIndex. Raise an exception if anIndex is
        // outside the bounds of the array" (clarry01): a character.
        let index = one("at")?;
        let i = at(h, "at", index)?;
        if let Some((to, size)) = &returning {
            if *size != 1 {
                return wrong(format!("not supported: \"at\" of {which} into {to}, which has {size} bytes, as the class library reference does not tell what it puts after the character"));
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
        let value = digits_value(&characters, &which)?;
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
            _ => return wrong(format!("not supported: {name:?} of {which} of {} characters from {from}, or of an empty string, as the class library reference does not tell what it does then", characters.len())),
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
        made = Some(folded(&characters, is("asUppercase"), name, &which)?);
    } else if is("asInternalFilename") {
        no_arguments(name)?;
        made = Some(internal_filename(&characters, &which)?);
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
        let others = string_of(h, name, text, other)?;
        made = Some([&characters[..], &others[..]].concat());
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
            return wrong(format!("not supported: \"copyFromTo\" of {which} of {len} characters from {f} to {t}, as the class library reference does not tell what it does then"));
        }
        made = Some(characters[f as usize - 1..t as usize].to_vec());
    } else if is("asArrayOfSubStrings") || is("asSeparateLines") {
        // "Returns an Array instance of CharacterArray instances" (clchar1b, clbyar1a);
        // "Returns an OrderedCollection instance of CharacterArray instances" (clchar09,
        // clbyar09).
        no_arguments(name)?;
        let parts = if is("asArrayOfSubStrings") { sub_strings(&characters) } else { lines(&characters, &which)? };
        let elements: Vec<usize> = parts.into_iter().map(|p| h.new_library(Library::Characters(p, text))).collect();
        let library = match is("asArrayOfSubStrings") {
            true => Library::Array { elements: elements.into_iter().map(Some).collect(), values: None },
            false => Library::Ordered { capacity: elements.len(), elements, values: None, sorted: None },
        };
        let collection = h.new_library(library);
        h.give_object(name, Some(collection))?;
    } else if is("growTo") {
        // "Causes this instance to become larger or smaller according to the requiredSize
        // parameter" (clchar0u, clbyar0t): what a larger one holds after its characters, the
        // page does not tell, nor what it gives back.
        let size = one(name)?;
        if let Some((to, _)) = &returning {
            return wrong(format!("not supported: \"growTo\" with {to} after RETURNING, as the class library reference does not tell what it gives back"));
        }
        let size = h.size_in(name, size)?;
        if size > characters.len() {
            return wrong(format!("not supported: \"growTo\" of {which} of {} characters to {size}, as the class library reference does not tell what it holds after them", characters.len()));
        }
        h.set_library(object, Library::Characters(characters[..size].to_vec(), text));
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
    } else {
        return wrong(format!("not supported: the method {name:?} of {which} of the class library"));
    }
    if let Some(characters) = made {
        let new = h.new_library(Library::Characters(characters, text));
        h.give_object(name, Some(new))?;
    }
    Ok(())
}

/// [MF] "equal" of CharacterArray: "Returns true (1) if anotherstring is equal to this
/// instance" (clchar0l). Strings of other lengths are equal only if the longer one has
/// spaces after the shorter one; whether they are then, the page does not tell.
pub fn same_characters(method: &str, x: &[u8], y: &[u8]) -> Result<bool, String> {
    let (short, long) = if x.len() <= y.len() { (x, y) } else { (y, x) };
    if short.len() == long.len() || !long.starts_with(short) || long[short.len()..].iter().any(|&b| b != b' ') {
        return Ok(x == y);
    }
    wrong(format!("not supported: {method:?} of CharacterArrays of {} and {} characters which differ only by spaces at the end, as the class library reference does not tell whether they are equal", x.len(), y.len()))
}

//! [MF] The component framework of Base, "an alternative mechanism for objects to communicate"
//! (chapter 21 of "OO Programming with Object COBOL" of Server Express 2.0, opfwcm): an object
//! which "makeComponent" made a component defines the signals which it sends with
//! "defineOutSignal", and input sockets with "defineInSocket" ("declareSocket" in the chapter),
//! whose signals "defineInSignal" maps to methods; "connect" connects "the outputs of
//! outputComponent to socket lnksocketID of inputComponent" (clbase0a, clbase0b of Server Express
//! 4.0 SP2), and "signal" sends a signal, with or without "one object handle as a parameter":
//! "all input sockets which recognize that signal invoke methods. Methods are invoked in the order
//! that the components were connected together", and "Each component that receives a signal can
//! either ignore or respond to the signal".
//!
//! The names of signals, sockets and methods are null-terminated strings, "up to 32 characters
//! long", read in the encoding of the source of the program, strictly; one name is the same bytes.
//! What the pages do not tell is refused: a name defined twice without "duplicatesOK", as
//! no page tells which is the default nor which exception "duplicatesNotOK" raises (clbase0r,
//! clbase0s); a signal which the component did not define; a component connected twice to one
//! socket; a method without a parameter for a signal with one, or the other way round; and a name
//! in other bytes of the characters of one before, as a character of Shift_JIS with two codes.
//! "getSignalHandlers", "disconnectSignal", "removeSignalDependant", the spies and
//! "translateEventToSignal" are not executed, see `not_executed` of the class library.

use std::collections::HashMap;

use crate::objects::{wrong, Objects};

/// The methods of the component framework which are executed. "defineOutSignal",
/// "defineInSignal", "declareSocket" and "signal" are not on the page of Base (clbase00), but the
/// chapter and the pages of "connect" send them to components.
pub const SIGNALLING: &[&str] = &[
    "makeComponent", "defineOutSignal", "defineInSocket", "declareSocket", "defineInSignal", "connect", "connectTo", "signal",
    "isOutputSignal", "isInputSignal", "duplicatesOK",
];

/// Of those, the ones which are not on the page of Base.
pub const NOT_ON_THE_PAGE: &[&str] = &["defineOutSignal", "defineInSignal", "declareSocket", "signal"];

/// What the components are, by the number of the object.
#[derive(Clone, Debug, Default)]
pub struct Components {
    made: HashMap<usize, Component>,
}

#[derive(Clone, Debug, Default)]
struct Component {
    /// The signals which it sends.
    signals: Vec<Name>,
    /// Its input sockets, with the signals which they recognize and their methods.
    sockets: Vec<(Name, Vec<(Name, String)>)>,
    /// The components and sockets which its outputs are connected to, in the order of "connect".
    connected: Vec<(usize, Name)>,
    /// "duplicatesOK": "Duplicate signal definition is ignored" (clbase0s).
    duplicates_ok: bool,
}

/// A method which a signal invokes: of this object, with the object of the signal if it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub receiver: usize,
    pub method: String,
    pub with_data: bool,
}

/// What a message of the component framework does besides what it changes in [`Components`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    Nothing,
    Boolean(bool),
    /// The methods to invoke, in this order.
    Deliver(Vec<Delivery>),
}

impl Components {
    pub fn is_component(&self, object: usize) -> bool {
        self.made.contains_key(&object)
    }
}

/// A name of a signal or socket: the bytes which the program gave, and their characters in the
/// encoding of its source.
#[derive(Clone, Debug)]
struct Name {
    bytes: Vec<u8>,
    text: String,
}

/// Whether two names are one: when they have the same bytes. The same characters in other bytes,
/// as a character of Shift_JIS has two codes (X'ED40' and X'FA5C' are both U+7E8A), are refused:
/// the pages tell only that the names are null-terminated (21.2), and none whether such two are one.
fn same<E: From<String>>(a: &Name, b: &Name, what: &str) -> Result<bool, E> {
    if a.bytes == b.bytes {
        return Ok(true);
    }
    if a.text != b.text {
        return Ok(false);
    }
    let hex = |n: &Name| n.bytes.iter().map(|b| format!("{b:02X}")).collect::<String>();
    wrong(format!(
        "not supported: the {what} {} in X'{}', which was given in X'{}' before: the same characters in other bytes, as the pages tell only that the names are null-terminated (21.2), not whether such two are one",
        b.text,
        hex(b),
        hex(a)
    ))
}

/// Where the name `name` is among `names`, see [`same`].
fn position<'n, E: From<String>>(names: impl Iterator<Item = &'n Name>, name: &Name, what: &str) -> Result<Option<usize>, E> {
    for (i, n) in names.enumerate() {
        if same(n, name, what)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// A null-terminated name "up to 32 characters long" (21.2.1, 21.2.2), from an alphanumeric item
/// or literal, read in the encoding of the source of the program (`Objects::name_in`): bytes
/// which are no character of it are refused, as the name would be another one.
fn name_in<O: Objects + ?Sized>(h: &O, method: &str, what: &str, argument: &O::Arg) -> Result<Name, O::Error> {
    if h.is_object(argument) {
        return wrong(format!("the method {method:?} takes the name of {what}, but {} is an object reference", h.name_of(argument)));
    }
    let bytes = h.bytes_of(argument)?;
    let Some(end) = bytes.iter().position(|&b| b == 0) else {
        return wrong(format!("the method {method:?} takes the name of {what} \"null-terminated (ends in x\"00\")\" (21.2), but {} has no x\"00\"", h.name_of(argument)));
    };
    if end > 32 {
        return wrong(format!("the name of {what} for {method:?} in {} has {end} characters, but it is \"up to 32 characters long\" (21.2)", h.name_of(argument)));
    }
    if end == 0 {
        return wrong(format!("the name of {what} for {method:?} in {} is empty", h.name_of(argument)));
    }
    let bytes = bytes[..end].to_vec();
    let text = h.name_in(&bytes, &format!("the name of {what} for {method:?} in {}", h.name_of(argument)))?;
    Ok(Name { bytes, text })
}

/// A message of [`SIGNALLING`] to `object`, an object of a class written in COBOL or its class
/// object. `has_returning` is whether the INVOKE has RETURNING, which only "isOutputSignal" and
/// "isInputSignal" take.
pub fn to_component<O: Objects + ?Sized>(c: &mut Components, h: &O, object: usize, name: &str, arguments: &[O::Arg], has_returning: bool) -> Result<Done, O::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let gives = is("isOutputSignal") || is("isInputSignal");
    if has_returning && !gives {
        return wrong(format!("the method {name:?} gives nothing back, but INVOKE has RETURNING"));
    }
    let count = |n: usize| -> Result<(), O::Error> {
        match arguments.len() == n {
            true => Ok(()),
            false => wrong(format!("the method {name:?} has {n} parameters, but INVOKE has {}", arguments.len())),
        }
    };
    let must_be = |c: &Components, o: usize, before: &str| -> Result<(), O::Error> {
        match c.is_component(o) {
            true => Ok(()),
            false => wrong(format!("{before}, but it is not a component: \"makeComponent\" makes an object into one first (21.2.1, clbase0i, clbase0a)")),
        }
    };
    let component = |o: usize, h: &O| -> Result<usize, O::Error> {
        match h.object_in(&arguments[o])? {
            Some(x) if !h.is_gone(x) && h.library(x).is_none() => Ok(x),
            Some(x) if !h.is_gone(x) => wrong(format!("not supported: {name:?} with {}, an object of the class library, which is not made a component here", h.name_of(&arguments[o]))),
            _ => wrong(format!("the method {name:?} takes a component, but {} refers to none", h.name_of(&arguments[o]))),
        }
    };
    if is("makeComponent") {
        // "Turns this object into a component" (clbase1l).
        count(0)?;
        c.made.entry(object).or_default();
        return Ok(Done::Nothing);
    }
    if is("duplicatesOK") {
        // "Duplicate signal definition is ignored" (clbase0s).
        count(0)?;
        must_be(c, object, "\"duplicatesOK\" is sent to an object")?;
        c.made.get_mut(&object).expect("it is one").duplicates_ok = true;
        return Ok(Done::Nothing);
    }
    if is("defineOutSignal") {
        // "Before you can define output signals for an object, you must make it into a
        // component"; "Each output signal defined for a particular component must have a unique
        // name" (21.2.1).
        count(1)?;
        let signal = name_in(h, name, "a signal", &arguments[0])?;
        must_be(c, object, &format!("\"defineOutSignal\" defines the signal {} of an object", signal.text))?;
        let me = c.made.get_mut(&object).expect("it is one");
        if position(me.signals.iter(), &signal, "signal")?.is_some() {
            if me.duplicates_ok {
                return Ok(Done::Nothing);
            }
            return wrong(format!(
                "not supported: the signal {} defined again without \"duplicatesOK\", as no page tells whether that is ignored or raises an exception, nor which (clbase0r, clbase0s)",
                signal.text
            ));
        }
        me.signals.push(signal);
        return Ok(Done::Nothing);
    }
    if is("defineInSocket") || is("declareSocket") {
        // "You must invoke the method "makeComponent" to make an object into a component before
        // you can define an input socket for it" (clbase0i); "You can define as many input
        // sockets for a component as you want, as long as each one has a different name" (21.2.2).
        count(1)?;
        let socket = name_in(h, name, "a socket", &arguments[0])?;
        must_be(c, object, &format!("{name:?} defines the socket {} of an object", socket.text))?;
        let me = c.made.get_mut(&object).expect("it is one");
        if position(me.sockets.iter().map(|(s, _)| s), &socket, "socket")?.is_some() {
            return wrong(format!("not supported: the socket {} defined again, as each one has \"a different name\" (21.2.2) and no page tells what happens otherwise", socket.text));
        }
        me.sockets.push((socket, Vec::new()));
        return Ok(Done::Nothing);
    }
    if is("defineInSignal") {
        // "invoke self "defineInSignal" using signalId socketId methodName", to "map all the
        // signals you expect to receive on that input socket to methods in the component" (21.2.2).
        count(3)?;
        let signal = name_in(h, name, "a signal", &arguments[0])?;
        let socket = name_in(h, name, "a socket", &arguments[1])?;
        let method = name_in(h, name, "a method", &arguments[2])?;
        must_be(c, object, &format!("\"defineInSignal\" maps the signal {} of an object", signal.text))?;
        let me = c.made.get_mut(&object).expect("it is one");
        let at = position(me.sockets.iter().map(|(s, _)| s), &socket, "socket")?;
        let Some((_, mapped)) = at.map(|i| &mut me.sockets[i]) else {
            return wrong(format!("\"defineInSignal\" maps the signal {} on the socket {}, which the component has not defined: \"Having defined an input socket, you need to map all the signals\" (21.2.2)", signal.text, socket.text));
        };
        if position(mapped.iter().map(|(s, _)| s), &signal, "signal")?.is_some() {
            return wrong(format!("not supported: the signal {} mapped again on the socket {}, as no page tells which method it invokes then", signal.text, socket.text));
        }
        mapped.push((signal, method.text));
        return Ok(Done::Nothing);
    }
    if is("connect") || is("connectTo") {
        // "invoke outputcomponent "connect" using inputComponent socketId" (21.2.3), and
        // "connect" with lnkOutputComponent, lnkInputComponent and lnkSocketId (clbase0a);
        // "connectTo" with lnkInputComponent and lnkSocketId (clbase0b).
        let (output, input, socket) = match (is("connect"), arguments.len()) {
            (true, 3) => (component(0, h)?, component(1, h)?, name_in(h, name, "a socket", &arguments[2])?),
            (_, 2) => (object, component(0, h)?, name_in(h, name, "a socket", &arguments[1])?),
            (true, n) => return wrong(format!("the method \"connect\" takes the input component and the socket (21.2.3), or the output component too (clbase0a), but INVOKE has {n} parameters")),
            (false, n) => return wrong(format!("the method \"connectTo\" has 2 parameters, but INVOKE has {n}")),
        };
        // "Before you attempt to connect two components together you must first invoke the
        // methods "makeComponent" on both components" and "defineInSocket" on the input one
        // (clbase0a, clbase0b).
        must_be(c, output, &format!("{name:?} connects the outputs of an object"))?;
        must_be(c, input, &format!("{name:?} connects to the socket {} of an object", socket.text))?;
        if position(c.made[&input].sockets.iter().map(|(s, _)| s), &socket, "socket")?.is_none() {
            return wrong(format!("{name:?} connects to the socket {}, which the input component has not defined (clbase0a, clbase0b)", socket.text));
        }
        let me = c.made.get_mut(&output).expect("it is one");
        if position(me.connected.iter().filter(|(o, _)| *o == input).map(|(_, s)| s), &socket, "socket")?.is_some() {
            return wrong(format!("not supported: a component connected again to the socket {} of the same component, as no page tells whether its methods are then invoked twice", socket.text));
        }
        me.connected.push((input, socket));
        return Ok(Done::Nothing);
    }
    if is("signal") {
        // "invoke self "signal" using signalId dataBlock" (21.2.4), with "one object handle as
        // a parameter", which is optional.
        if arguments.is_empty() || arguments.len() > 2 {
            return wrong(format!("the method \"signal\" takes the name of the signal and, if it has one, an object (21.2.4), but INVOKE has {} parameters", arguments.len()));
        }
        let signal = name_in(h, name, "a signal", &arguments[0])?;
        let with_data = arguments.len() == 2;
        if with_data && !h.is_object(&arguments[1]) {
            return wrong(format!("the method \"signal\" sends \"one object handle as a parameter\" (21.2.4), but {} is not an object reference", h.name_of(&arguments[1])));
        }
        must_be(c, object, &format!("\"signal\" sends the signal {} from an object", signal.text))?;
        let me = &c.made[&object];
        if position(me.signals.iter(), &signal, "signal")?.is_none() {
            return wrong(format!("not supported: the signal {}, which the component did not define with \"defineOutSignal\", as \"A component must define a name for all the signals it will generate\" (21.2.1) and no page tells what happens otherwise", signal.text));
        }
        let mut deliveries = Vec::new();
        for (input, socket) in &me.connected {
            if h.is_gone(*input) {
                return wrong(format!("not supported: the signal {} to a component which \"finalize\" destroyed, as no page tells whether it is still connected", signal.text));
            }
            let (_, mapped) = c.made[input].sockets.iter().find(|(s, _)| s.bytes == socket.bytes).expect("connect checks it");
            // "The input socket of a component does not have to define behavior for every signal".
            if let Some(at) = position(mapped.iter().map(|(s, _)| s), &signal, "signal")? {
                let method = &mapped[at].1;
                deliveries.push(Delivery { receiver: *input, method: method.clone(), with_data });
            }
        }
        return Ok(Done::Deliver(deliveries));
    }
    if is("isOutputSignal") {
        // "Respond true if output signal lnkSignalId is defined for this component" (clbase1d).
        count(1)?;
        let signal = name_in(h, name, "a signal", &arguments[0])?;
        let Some(me) = c.made.get(&object) else { return Ok(Done::Boolean(false)) };
        return Ok(Done::Boolean(position(me.signals.iter(), &signal, "signal")?.is_some()));
    }
    if is("isInputSignal") {
        // "Respond true if input signal lnkSignalId has been defined on socket lnkSocketId"
        // (clbase17).
        count(2)?;
        let socket = name_in(h, name, "a socket", &arguments[0])?;
        let signal = name_in(h, name, "a signal", &arguments[1])?;
        let Some(me) = c.made.get(&object) else { return Ok(Done::Boolean(false)) };
        let Some(at) = position(me.sockets.iter().map(|(s, _)| s), &socket, "socket")? else { return Ok(Done::Boolean(false)) };
        let is_there = position(me.sockets[at].1.iter().map(|(s, _)| s), &signal, "signal")?.is_some();
        return Ok(Done::Boolean(is_there));
    }
    unreachable!("{name} is not one of SIGNALLING")
}

/// Whether a method with `parameters` parameters can get a signal: one with the object which the
/// signal has, or none without one. With others no page tells what it gets.
pub fn check_delivery(d: &Delivery, parameters: usize, method_name: &str) -> Result<(), String> {
    let wanted = usize::from(d.with_data);
    if parameters == wanted {
        return Ok(());
    }
    let has = if d.with_data { "with an object" } else { "without an object" };
    Err(format!("not supported: the signal {has} to the method {method_name:?}, which has {parameters} parameters, as no page tells what it gets then (21.2.4)"))
}

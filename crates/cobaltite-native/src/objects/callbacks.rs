//! [MF] Callback, entryCallback and the ExceptionManager of the class library in a compiled
//! program, as the interpreter's `to_callbacks`, `to_callback` and `to_exception_manager`, with
//! the same messages. The method of a Callback, the program of an entryCallback and an
//! exception handler are written in COBOL: the runtime gives the program which calls them, as
//! [`LEFT_CALL`] tells, and the addresses they get, which [`cbl_left_arguments`] gives.

use std::ops::Range;

use cobaltite_runtime::objects::{callback_refused, decide, default_handler, default_handler_text, is_default_handler, raised, set_own_system_handler, text_in_encoding, wrong, Host as _, Library, Objects, Text, SHAPE_LITTLE, SHAPE_OBJECT, SHAPE_SIGNED, SHAPE_TEXT, SHAPE_WHOLE};

use super::{Arg, Call, Given, BY_CONTENT, BY_VALUE, TO_CLASS};
use crate::meta::UnitMeta;
use crate::{bytes, Ctx};

/// The program calls program `id - LEFT_CALL * N`, of N programs, with the addresses which
/// [`cbl_left_arguments`] gives, and puts what it gives back after RETURNING of the INVOKE.
pub const LEFT_CALL: usize = 3;

type Done = Result<i32, String>;

impl Ctx {
    /// The program calls program `id` with `parameters`, as [`LEFT_CALL`] tells.
    fn left_call(&mut self, id: usize, parameters: Vec<Range<usize>>) -> Done {
        self.objects.left = parameters;
        Ok((LEFT_CALL * self.meta.programs.len() + id) as i32)
    }

    /// "new" of Callback, which stores "the receiver aReceiver, the message selector
    /// aMessageName and up to six parameters" (clcalb06), and of entryCallback, which stores "the
    /// entry-point aMessageName and up to six parameters" (clentr09); "The addresses of any
    /// parameters you pass into the "new" method are stored", and "If you pass in more than six
    /// parameters with the "new" method then Callback raises an exception". Of the other methods
    /// of the classes (clcalb01, clentr02) none is executed.
    pub(super) fn to_callbacks(&mut self, program: usize, is_callback: bool, arguments: &[Arg], name: &str, given: &Given) -> Done {
        let which = if is_callback { "Callback" } else { "entryCallback" };
        if !name.eq_ignore_ascii_case("new") {
            return wrong(format!("not supported: the method {name:?} of the class {which} of the class library"));
        }
        let (receiver, rest) = match (is_callback, arguments) {
            (true, [receiver, rest @ ..]) => (Some(receiver), rest),
            (false, rest) => (None, rest),
            (true, []) => return wrong("the method \"new\" of Callback takes the receiver and the name of the message".into()),
        };
        let [message, parameters @ ..] = rest else { return wrong(format!("the method \"new\" of {which} takes the name of the {}", if is_callback { "message" } else { "entry-point" })) };
        if parameters.len() > 6 {
            return raised(format!("\"new\" of {which} gets {} parameters after the name, more than six", parameters.len()));
        }
        let receiver = match receiver {
            Some(r) => Some(self.receiver_of("the method \"new\" of Callback", r)?),
            None => None,
        };
        let (message, bytes) = self.named_by(which, &format!("the method \"new\" of {which}"), message)?;
        let parameters = parameters.iter().map(|p| self.address_of(which, "new", p)).collect::<Result<Vec<_>, String>>()?;
        let library = match receiver {
            Some(receiver) => Library::Callback { receiver, message, bytes, parameters },
            None => Library::EntryCallback { entry: message, bytes, parameters },
        };
        let made = cobaltite_runtime::objects::Make::new_library(self, library, false);
        Call { ctx: self, program, given }.give_object("new", Some(made))?;
        Ok(super::DONE)
    }

    /// The receiver of a Callback: an object or class object of a class written in COBOL.
    pub(super) fn receiver_of(&self, of: &str, argument: &Arg) -> Result<usize, String> {
        let name = self.text(argument.name);
        if argument.shape & SHAPE_OBJECT == 0 {
            return wrong(format!("{of} takes the receiver in an object reference, but {name} is not one"));
        }
        // SAFETY: the program gives where the item is and its size.
        match unsafe { self.object_at(argument.ptr, argument.len, argument.name) }? {
            Some(o) if self.objects.all[o].is_gone => wrong(format!("{name} refers to an object which \"finalize\" destroyed")),
            Some(o) if self.objects.all[o].library.is_none() => Ok(o),
            Some(_) => wrong(format!("not supported: a Callback whose receiver {name} is an object of the class library, whose methods are not written in COBOL")),
            None => wrong(format!("not supported: a Callback whose receiver {name} is null, the NilObject, whose methods are not written in COBOL")),
        }
    }

    /// The name in the PIC X(80) "amessagename", which ends at a space, as "getMessage"
    /// gives it back with "the space terminator" (clentr06); "The maximum message length is 30
    /// characters" (clcalb00, clentr00), and what happens to a longer one the pages do not tell.
    pub(super) fn message_of(&self, which: &str, of: &str, argument: &Arg) -> Result<String, String> {
        Ok(self.named_by(which, of, argument)?.0)
    }

    /// [`Self::message_of`] with the bytes which the program gave for the name, which "getMessage" gives back.
    fn named_by(&self, which: &str, of: &str, argument: &Arg) -> Result<(String, Vec<u8>), String> {
        let name = self.text(argument.name);
        if argument.shape & SHAPE_TEXT == 0 {
            return wrong(format!("{of} takes the name in PIC X(80), but {name} is not alphanumeric"));
        }
        // SAFETY: as above.
        let all = unsafe { bytes(argument.ptr, argument.len) };
        let message = &all[..all.iter().position(|&b| b == b' ').unwrap_or(all.len())];
        if message.is_empty() {
            return wrong(format!("{of} takes a name, but {name} starts with a space"));
        }
        if message.contains(&0) {
            return wrong(format!("not supported: a name with x\"00\" in it for {which}, as its pages tell only of a space after it"));
        }
        if message.len() > 30 {
            return wrong(decide("UOO007", Objects::unspecified(self), format!("not supported: a name of {} characters for {which}, as \"the maximum message length is 30 characters\" and the pages do not tell what happens to a longer one", message.len())));
        }
        Ok((self.name_in_source(message, &format!("the name which {name} gives to {which}"))?, message.to_vec()))
    }

    /// Where an object reference is which a Callback or entryCallback passes on: BY
    /// REFERENCE, as the pages tell of addresses, or BY CONTENT for "invoke".
    pub(super) fn address_of(&self, which: &str, method: &str, argument: &Arg) -> Result<Range<usize>, String> {
        let name = self.text(argument.name);
        if argument.shape & SHAPE_OBJECT == 0 {
            return wrong(format!("the method {method:?} of {which} takes object references, but {name} is not one"));
        }
        let is_stored = method == "new";
        match argument.passing {
            BY_CONTENT if !is_stored => Ok(range_of(argument)),
            p if p < BY_CONTENT => Ok(range_of(argument)),
            _ if is_stored => wrong(format!("not supported: {name} BY CONTENT or BY VALUE for \"new\" of {which}, which stores the addresses of the parameters")),
            _ => wrong(format!("not supported: {name} BY VALUE for \"invoke\" of {which}, which passes addresses")),
        }
    }

    /// A message to a Callback or entryCallback (clcalb00, clentr00). "description", whose
    /// value the pages do not tell, the methods for dependents, and "prepareToBeSaved", which
    /// is "Not valid on a second run", are not executed.
    pub(super) fn to_callback(&mut self, program: usize, object: usize, arguments: &[Arg], name: &str, given: &Given) -> Done {
        let (receiver, message, named, parameters) = match self.objects.all[object].library.clone() {
            Some(Library::Callback { receiver, message, bytes, parameters }) => (Some(receiver), message, bytes, parameters),
            Some(Library::EntryCallback { entry, bytes, parameters }) => (None, entry, bytes, parameters),
            _ => unreachable!("it is a Callback or entryCallback"),
        };
        let which = if receiver.is_some() { "Callback" } else { "entryCallback" };
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        let no_arguments = |m: &str| -> Result<(), String> {
            match arguments.is_empty() {
                true => Ok(()),
                false => wrong(format!("the method {m:?} has no parameters, but INVOKE has USING")),
            }
        };
        if is("invoke") {
            return self.invoke_callback(program, receiver, &message, parameters, arguments, given);
        } else if is("getMessage") {
            // "Return the entry-point name of this Callback. Returns 81 characters as it
            // includes the space terminator" (clentr06).
            no_arguments("getMessage")?;
            // The bytes which the program gave, not the UTF-8 of their characters.
            let mut bytes = named;
            bytes.resize(81, b' ');
            Call { ctx: self, program, given }.give_bytes("getMessage", &bytes)?;
        } else if let (true, Some(r)) = (is("getReceiver"), receiver) {
            // "Return the receiver" (clcalb04).
            no_arguments("getReceiver")?;
            Call { ctx: self, program, given }.give_object("getReceiver", Some(r))?;
        } else if is("getParameter") {
            // "Return the value of the nth parameter" (clentr07): of those which "new" got.
            let [n] = arguments else { return wrong("the method \"getParameter\" has one parameter".into()) };
            if !(n.len == 4 && n.shape & SHAPE_LITTLE != 0) {
                return wrong(format!("the method \"getParameter\" takes PIC 9(9) COMP-5, but {} is not described so", self.text(n.name)));
            }
            let i = integer_of(n);
            let Some(range) = usize::try_from(i).ok().filter(|&i| i >= 1).and_then(|i| parameters.get(i - 1)) else {
                return wrong(decide("UOO008", Objects::unspecified(&*self), format!("not supported: \"getParameter\" {i} of {which} with {} parameters, as the page does not tell what it gives back then (clentr07)", parameters.len())));
            };
            // SAFETY: "new" stored where the object reference is.
            let all = unsafe { bytes(range.start as *const u8, range.len() as u64) };
            let o = all.iter().fold(0u64, |n, b| n << 8 | *b as u64);
            let o = match usize::try_from(o) {
                Ok(0) => None,
                Ok(o) if o <= self.objects.all.len() => Some(o - 1),
                _ => return wrong(format!("the parameter {i} of {which} does not refer to an object")),
            };
            Call { ctx: self, program, given }.give_object("getParameter", o)?;
        } else if is("equal") {
            // Of Callback: "Returns true if lnkCallback is a callback pointing to the same
            // message and object as this callback" (clcalb02); of entryCallback: "Returns true
            // if lnkCallback is an instance of EntryCallback for the same entry-point as the
            // receiver" (clentr04). Messages have no case, as methods do not.
            let [other] = arguments else { return wrong("the method \"equal\" has one parameter".into()) };
            if other.shape & SHAPE_OBJECT == 0 {
                return wrong(format!("the method \"equal\" takes an object reference, but {} is not one", self.text(other.name)));
            }
            // SAFETY: as above.
            let other = unsafe { self.object_at(other.ptr, other.len, other.name) }?.and_then(|o| self.objects.all[o].library.clone());
            let is_same = match (receiver, other) {
                (Some(r), Some(Library::Callback { receiver, message: m, .. })) => r == receiver && m.eq_ignore_ascii_case(&message),
                (None, Some(Library::EntryCallback { entry, .. })) if entry != message && entry.eq_ignore_ascii_case(&message) => {
                    return wrong(decide("UOO009", Objects::unspecified(&*self), format!("not supported: \"equal\" of entryCallbacks for {message:?} and {entry:?}, as the page does not tell whether names of entry-points have case")));
                }
                (None, Some(Library::EntryCallback { entry, .. })) => entry == message,
                (None, Some(Library::Callback { .. })) => {
                    return wrong(decide("UOO010", Objects::unspecified(&*self), "not supported: \"equal\" of an entryCallback with a Callback, as the page does not tell whether a Callback is \"an instance of EntryCallback\" for it".into()));
                }
                _ => false,
            };
            Call { ctx: self, program, given }.give_boolean("equal", is_same, "PIC 99 COMP-5")?;
        } else if is("active") {
            // "Return true if this bound method is executing in the current call chain"
            // (clentr01).
            no_arguments("active")?;
            let is_active = self.is_callback_active(program, receiver, "active", &message)?;
            Call { ctx: self, program, given }.give_boolean("active", is_active, "PIC 99 COMP-5")?;
        } else if is("finalize") {
            // Of Callback: "Destroys the object to which this message is sent. The result is
            // always set to null" (clcalb03); of entryCallback: "Destroy this callback if it is
            // not on the stack" (clentr05), and what it does if it is, the page does not tell.
            no_arguments("finalize")?;
            if receiver.is_none() && self.is_callback_active(program, None, "finalize", &message)? {
                return wrong(format!("not supported: \"finalize\" of an entryCallback for {message:?}, which is executing, as the page tells only that it destroys one \"if it is not on the stack\" (clentr05)"));
            }
            self.objects.all[object].is_gone = true;
            Call { ctx: self, program, given }.give_object("finalize", None)?;
        } else {
            return wrong(callback_refused(which, name));
        }
        Ok(super::DONE)
    }

    /// Whether the method of a Callback for its receiver, or the program of an entryCallback,
    /// is executing.
    fn is_callback_active(&mut self, program: usize, receiver: Option<usize>, method: &str, message: &str) -> Result<bool, String> {
        match receiver {
            // The system exception handler of the class library ends the run.
            Some(r) if self.objects.all[r].library.is_some() => Ok(false),
            Some(r) => {
                let class = self.objects.all[r].class.expect("objects of Micro Focus have a class");
                let Some(method) = self.method_named(&self.hierarchy_of(class)?, self.objects.all[r].is_class, message)? else { return Ok(false) };
                Ok(self.objects.methods.iter().zip(&self.objects.current).any(|(&m, &o)| m == method && o == r))
            }
            None => Ok(self.is_name_executing(program as u32, method, message)),
        }
    }

    /// "invoke" of a Callback: "You can pass up to nine parameters to the "invoke" method,
    /// and they are passed to the encapsulated method in the same order, following any
    /// parameters you specified with the "new" method. Any return value from the encapsulated
    /// method is passed back in lnkReturnParam. The Callback instance raises an exception if you
    /// pass through more than nine parameters" (clcalb05). Of entryCallback the page says "The
    /// maximum number of parameters that can be passed with the invoke call is three, if any
    /// more are passed then an exception will be raised", but lists nine (clentr08), so four to
    /// nine are not executed. Only a method which the class of the receiver has of its own,
    /// written in COBOL, and a program of the run are executed.
    fn invoke_callback(&mut self, program: usize, receiver: Option<usize>, message: &str, stored: Vec<Range<usize>>, arguments: &[Arg], given: &Given) -> Done {
        let which = if receiver.is_some() { "Callback" } else { "entryCallback" };
        if arguments.len() > 9 {
            return raised(format!("\"invoke\" of {which} gets {} parameters, more than nine", arguments.len()));
        }
        if receiver.is_none() && arguments.len() > 3 {
            return wrong(format!("not supported: \"invoke\" of an entryCallback with {} parameters, as its page says that more than three raise an exception, but lists nine (clentr08)", arguments.len()));
        }
        if receiver.is_some_and(|r| self.objects.all[r].library.is_some()) {
            // The Callback of the system exception handler of the class library, as the
            // interpreter's `invoke_callback`.
            let [anobject, number] = arguments else {
                return wrong("\"invoke\" of the Callback of the system exception handler of the class library takes the object and the exception number".into());
            };
            if anobject.shape & SHAPE_OBJECT == 0 {
                return wrong(format!("the system exception handler of the class library takes the object in an object reference, but {} is not one", self.text(anobject.name)));
            }
            if !(number.len == 4 && number.shape & SHAPE_WHOLE != 0) {
                return wrong(format!("the system exception handler of the class library takes the exception number in PIC X(4) COMP-5, but {} is not described so", self.text(number.name)));
            }
            // SAFETY: the program gives where the item is and its size.
            let object = unsafe { self.object_at(anobject.ptr, anobject.len, anobject.name) }?;
            return self.default_handler(program, object, integer_of(number) as i128);
        }
        let mut parameters = stored;
        for a in arguments {
            parameters.push(self.address_of(which, "invoke", a)?);
        }
        self.enter_callback(program, receiver, message, parameters, given)
    }

    /// Calls the method of a Callback, or the program of an entryCallback, with these
    /// parameters, for this INVOKE.
    fn enter_callback(&mut self, program: usize, receiver: Option<usize>, message: &str, parameters: Vec<Range<usize>>, given: &Given) -> Done {
        let which = if receiver.is_some() { "Callback" } else { "entryCallback" };
        let Some(r) = receiver else {
            // As a CALL without a phrase.
            let by = cobaltite_runtime::programs::By::Call;
            self.settles(program as u32, &cobaltite_runtime::letters::Wanted { name: message, in_capitals: None, by, is_dynamic: true }, false);
            use cobaltite_runtime::programs::ByName;
            let (found, name) = match self.find_program(program as u32, by, message, true) {
                Some(id) => (Some(id), ByName::Own),
                None => (self.found_by_file(program as u32, message, true)?, ByName::File),
            };
            let Some(id) = found else {
                return wrong(format!("not supported: \"invoke\" of an entryCallback for {message:?}, which is not a program of this run"));
            };
            if name == ByName::Own {
                self.has_no_other(id, "CALL");
            }
            self.has_one_name(program as u32, id, "CALL", name);
            self.there_by[id] = Some(name);
            self.check_addresses(id, parameters.len(), which)?;
            return self.left_call(id, parameters);
        };
        if self.objects.all[r].is_gone {
            return wrong("\"invoke\" of a Callback whose receiver \"finalize\" destroyed".into());
        }
        let class = self.objects.all[r].class.expect("objects of Micro Focus have a class");
        let classes = self.hierarchy_of(class)?;
        // As INVOKE does, the class is initialized first, and then the INVOKE executed again.
        let uninitialized = classes.iter().rev().find(|&&k| !self.objects.initialized.contains(&k) && matches!(self.unit(k), UnitMeta::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            return Ok(self.initialize(k));
        }
        let is_class = self.objects.all[r].is_class;
        let Some(method) = self.method_named(&classes, is_class, message)? else {
            let what = if is_class { "the class object of" } else { "an object of" };
            return wrong(format!("not supported: \"invoke\" of a Callback with {message:?}, which {what} {} has no method of its own for: only methods written in COBOL are executed from a Callback", self.class_name(class)));
        };
        self.check_addresses(method, parameters.len(), which)?;
        let id = self.enter_method(method, r, given);
        self.left_call(id, parameters)
    }

    /// A Callback or entryCallback passes addresses, which a parameter BY VALUE does not get.
    pub(super) fn check_addresses(&self, id: usize, count: usize, which: &str) -> Result<(), String> {
        let program = &self.meta.programs[id];
        match (0..count).find(|&i| program.by_value.get(i) == Some(&true)) {
            Some(i) => wrong(format!("{which} passes the addresses of its parameters, but {} has the parameter {} BY VALUE", program.name, program.parameters[i])),
            None => Ok(()),
        }
    }

    /// A message to the ExceptionManager, which "stores and manages exception handlers"
    /// (clexpt00), as the interpreter's `to_exception_manager`: "register", "cancel",
    /// "errorMessage", "querymessagefile", "getSystemHandler" and "setSystemHandler" are executed.
    pub(super) fn to_exception_manager(&mut self, program: usize, arguments: &[Arg], name: &str, given: &Given) -> Done {
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        if is("register") {
            // "Register aHandler with anObject so that when an exception is raised aHandler is
            // invoked. aHandler should be a CallBack pointing to a method which expects three
            // parameters and returns an object reference" (clexpt06).
            let [anobject, handler] = arguments else { return wrong("the method \"register\" has two parameters".into()) };
            if !given.ptr.is_null() {
                return wrong(format!("the method \"register\" gives nothing back, but INVOKE has {} after RETURNING", self.text(given.name)));
            }
            let object = self.registered_object(anobject)?;
            let handler_name = self.text(handler.name).to_string();
            if handler.shape & SHAPE_OBJECT == 0 {
                return wrong(format!("the method \"register\" takes a Callback, but {handler_name} is not an object reference"));
            }
            // SAFETY: the program gives where the item is and its size.
            let callback = match unsafe { self.object_at(handler.ptr, handler.len, handler.name) }? {
                Some(c) if self.objects.all[c].is_gone => return wrong(format!("{handler_name} refers to a Callback which \"finalize\" destroyed")),
                Some(c) if matches!(self.objects.all[c].library, Some(Library::Callback { .. })) => c,
                Some(c) if matches!(self.objects.all[c].library, Some(Library::EntryCallback { .. })) => {
                    return wrong("not supported: an entryCallback as an exception handler, as \"aHandler should be a CallBack pointing to a method\" (clexpt06)".into());
                }
                _ => return wrong(format!("the method \"register\" takes a Callback as the handler, but {handler_name} does not refer to one")),
            };
            if self.objects.handlers.iter().any(|&(o, _)| o == object) {
                return wrong(decide("UOO011", Objects::unspecified(&*self), format!("not supported: \"register\" of {} again, which has an exception handler, as the pages do not tell whether the new one replaces it", self.object_for_people(object))));
            }
            self.objects.handlers.push((object, callback));
        } else if is("cancel") {
            // "Remove the ExceptionManager that is registered with anObject. Returns true if an
            // exception handler was cancelled, false otherwise", in PIC 99 COMP-5 (clexpt01 of the
            // copy of Server Express 4.0 SP2; 20.2.4 of "OO Programming with Object COBOL").
            let [anobject] = arguments else { return wrong("the method \"cancel\" has one parameter".into()) };
            let object = self.registered_object(anobject)?;
            let found = self.objects.handlers.iter().position(|&(o, _)| o == object);
            if let Some(i) = found {
                self.objects.handlers.remove(i);
            }
            Call { ctx: self, program, given }.give_boolean("cancel", found.is_some(), "PIC 99 COMP-5")?;
        } else if is("errorMessage") {
            cobaltite_runtime::objects::error_message(&mut Call { ctx: self, program, given }, arguments)?;
        } else if is("querymessagefile") {
            cobaltite_runtime::objects::query_message_file(&mut Call { ctx: self, program, given }, arguments)?;
        } else if is("getSystemHandler") {
            // "Return the system handler" (clexpt04).
            if !arguments.is_empty() {
                return wrong("the method \"getSystemHandler\" has no parameters, but INVOKE has USING".into());
            }
            let handler = self.system_handler_now()?;
            Call { ctx: self, program, given }.give_object("getSystemHandler", handler)?;
        } else if is("setSystemHandler") {
            // "Overrides the system handler and returns the previous system handler" (clexpt09),
            // as the interpreter's `to_exception_manager`.
            let [new] = arguments else { return wrong("the method \"setSystemHandler\" has one parameter".into()) };
            let name = self.text(new.name).to_string();
            if new.shape & SHAPE_OBJECT == 0 {
                return wrong(format!("the method \"setSystemHandler\" takes an object reference, but {name} is not one"));
            }
            // SAFETY: the program gives where the item is and its size.
            let handler = match unsafe { self.object_at(new.ptr, new.len, new.name) }? {
                Some(o) if self.objects.all[o].is_gone => return wrong(format!("{name} refers to an object which \"finalize\" destroyed")),
                o => o,
            };
            let old = self.system_handler_now()?;
            self.objects.system_handler = Some(handler);
            set_own_system_handler(handler.is_some_and(|h| !is_default_handler(self, h)));
            Call { ctx: self, program, given }.give_object("setSystemHandler", old)?;
        } else {
            return wrong(cobaltite_runtime::objects::exception_manager_refusal(name));
        }
        Ok(super::DONE)
    }

    /// The system exception handler, as the interpreter's `system_handler_now`.
    fn system_handler_now(&mut self) -> Result<Option<usize>, String> {
        if let Some(handler) = self.objects.system_handler {
            return Ok(handler);
        }
        let handler = default_handler(self)?;
        self.objects.system_handler = Some(Some(handler));
        Ok(Some(handler))
    }

    /// The system exception handler of the class library, as the interpreter's
    /// `default_handler`: it ends the run as STOP RUN does, with the RETURN-CODE of the program.
    fn default_handler(&mut self, program: usize, object: Option<usize>, id: i128) -> Done {
        let description = self.handler_description(object, id)?;
        let text = default_handler_text(id, description)?;
        let encoding = self.meta.source_encoding.as_deref();
        let bytes = text_in_encoding("description", cobaltite_core::util::encode_with(&text, encoding), encoding)?;
        let Some((of, at, size, kind)) = self.meta.programs[program].return_code else {
            return wrong(format!("not supported: the system exception handler of the class library in {}, whose RETURN-CODE is not at a fixed place, which it ends the run with", self.meta.programs[program].name));
        };
        self.write_out(program, &bytes);
        if let Err(e) = self.out.flush() {
            return wrong(cobaltite_runtime::end_of_run::io_text(&e));
        }
        match self.input.read_until(b'\n', &mut Vec::new()) {
            Ok(0) => return wrong("there is nothing more to ACCEPT, which the system exception handler of the class library does after \"Hit enter to terminate program.\"".into()),
            Ok(_) => {}
            Err(e) => return wrong(cobaltite_runtime::end_of_run::io_text(&e)),
        }
        // SAFETY: the RETURN-CODE, in the memory of a program.
        unsafe { crate::cbl_stop(self, kind, self.memories[of as usize].add(at as usize), size) }
    }

    /// The "description" of the object which the system exception handler of the class library
    /// displays, or why it is not known, as the interpreter's `handler_description`.
    fn handler_description(&mut self, object: Option<usize>, id: i128) -> Result<Result<String, String>, String> {
        let refused = |what: String, why: &str| Ok(Err(format!("not supported: the exception {id} of {what} for the system exception handler of the class library, which displays the \"description\" of it (base.cbl of Personal COBOL for Windows 1.1), {why}")));
        let Some(o) = object else { return refused("null".into(), "which is the NilObject") };
        if self.objects.all[o].library.is_some() {
            return refused("an object of the class library".into(), "whose \"description\" no page tells");
        }
        let class = self.objects.all[o].class.expect("objects of Micro Focus have a class");
        if self.objects.all[o].is_class {
            return refused(self.object_for_people(o), "whose \"description\" no page tells");
        }
        if self.method_named(&self.hierarchy_of(class)?, false, "description")?.is_some() {
            return refused(self.object_for_people(o), "which has a method of its own for it, which is not executed from there");
        }
        Ok(Ok(format!("an instance of the class {}", self.name_for_people("description", class))))
    }

    /// An object which an exception handler is registered for: one of a class written in
    /// COBOL, or its class object (20.2.3).
    fn registered_object(&self, argument: &Arg) -> Result<usize, String> {
        let name = self.text(argument.name);
        if argument.shape & SHAPE_OBJECT == 0 {
            return wrong(format!("the ExceptionManager takes the object in an object reference, but {name} is not one"));
        }
        // SAFETY: as above.
        match unsafe { self.object_at(argument.ptr, argument.len, argument.name) }? {
            Some(o) if self.objects.all[o].is_gone => wrong(format!("{name} refers to an object which \"finalize\" destroyed")),
            Some(o) if self.objects.all[o].library.is_none() => Ok(o),
            Some(_) => wrong(format!("not supported: an exception handler for {name}, an object of the class library, whose exceptions have numbers in its message file, which no page gives")),
            None => wrong(format!("not supported: an exception handler for {name}, which is null, the NilObject of the class library")),
        }
    }

    /// "an object of" or "the class object of" its class, for messages.
    pub(super) fn object_for_people(&self, object: usize) -> String {
        let what = if self.objects.all[object].is_class { "the class object of" } else { "an object of" };
        format!("{what} {}", self.name_of_object(object))
    }

    /// The exception handler for an object (20.2.2), as the interpreter's `handler_for`.
    fn handler_for(&self, object: usize) -> Result<Option<usize>, String> {
        let of = |o: usize| self.objects.handlers.iter().find(|&&(r, _)| r == o).map(|&(_, c)| c);
        if let Some(c) = of(object) {
            return Ok(Some(c));
        }
        let class = self.objects.all[object].class.expect("objects of Micro Focus have a class");
        let own = self.objects.class_objects.get(&class).copied().filter(|_| !self.objects.all[object].is_class);
        if let Some(c) = own.and_then(of) {
            return Ok(Some(c));
        }
        for &k in &self.hierarchy_of(class)?[1..] {
            if self.objects.class_objects.get(&k).is_some_and(|&o| of(o).is_some()) {
                return wrong(format!(
                    "not supported: an exception of {} with an exception handler registered for the class object of {}, which it inherits from, as the manual tells only of the class of the object",
                    self.object_for_people(object),
                    self.class_name(k)
                ));
            }
        }
        Ok(None)
    }

    /// "raiseException" and "raiseExceptionWithTextCollection" of Base, as the interpreter's
    /// `raise_exception`: the exception handler gets the stored parameters of its Callback, the
    /// object reference of the object (clexpt06), the exception number and the collection, and
    /// what it gives back is what the INVOKE gets (20.2.2, 8.3). `target` is that of the INVOKE,
    /// which for SUPER is SELF.
    pub(super) fn raise_exception(&mut self, program: usize, method: &str, object: usize, target: (u32, *const u8, u64, u32), arguments: &[Arg], given: &Given) -> Done {
        let with_text = method == "raiseExceptionWithTextCollection";
        let (number, text) = match (with_text, arguments) {
            (false, [n]) => (n, None),
            (true, [n, t]) => (n, Some(t)),
            (false, _) => return wrong("the method \"raiseException\" takes the exception number".into()),
            (true, _) => return wrong("the method \"raiseExceptionWithTextCollection\" takes the exception number and a collection".into()),
        };
        if !(number.len == 4 && number.shape & SHAPE_WHOLE != 0) {
            return wrong(format!("the method {method:?} takes the exception number in PIC X(4) COMP-5, but {} is not described so", self.text(number.name)));
        }
        let mut addresses = vec![self.passed_address(method, number)?];
        if let Some(t) = text {
            let name = self.text(t.name).to_string();
            if t.shape & SHAPE_OBJECT == 0 {
                return wrong(format!("the method {method:?} takes a collection in an object reference, but {name} is not one"));
            }
            // SAFETY: as above.
            if let Some(o) = unsafe { self.object_at(t.ptr, t.len, t.name) }? {
                let is_texts = match &self.objects.all[o].library {
                    Some(Library::Ordered { elements, values: None, .. }) => elements.iter().all(|&e| matches!(self.objects.all[e].library, Some(Library::Characters(_, Text::CharacterArray)))),
                    _ => false,
                };
                if !is_texts {
                    return wrong(format!("not supported: {method:?} with {name}, which refers neither to null nor to an OrderedCollection of CharacterArrays (clexpt06)"));
                }
            }
            addresses.push(self.passed_address(method, t)?);
        }
        let id = integer_of(number);
        self.to_handler(program, method, object, target, id, addresses, given)
    }

    /// An exception which a method of Base raises itself, as the interpreter's `raise_number`:
    /// the number is in storage of its own, which stays.
    pub(super) fn raise_number(&mut self, program: usize, method: &str, object: usize, target: (u32, *const u8, u64, u32), id: u32, given: &Given) -> Done {
        let Some((ptr, len, _)) = self.allocate(cobaltite_runtime::Decimal::new(4, 0)) else {
            return wrong(format!("there is no room for the exception number of {method:?}"));
        };
        let is_little = self.meta.programs[program].rules.is_little_endian;
        let four = if is_little { id.to_le_bytes() } else { id.to_be_bytes() };
        // SAFETY: the new storage has four bytes.
        unsafe { std::ptr::copy_nonoverlapping(four.as_ptr(), ptr, 4) };
        self.to_handler(program, method, object, target, id as i64, vec![ptr as usize..ptr as usize + len], given)
    }

    /// The exception handler of the object gets the exception `id`, whose number and collection
    /// are at `addresses`, see `raise_exception`.
    fn to_handler(&mut self, program: usize, method: &str, object: usize, target: (u32, *const u8, u64, u32), id: i64, addresses: Vec<Range<usize>>, given: &Given) -> Done {
        // As the interpreter's `raise_exception`.
        let handler = match self.handler_for(object)? {
            Some(c) => Some(c),
            None => self.objects.system_handler.flatten(),
        };
        if handler.is_some_and(|h| self.objects.all[h].is_gone) {
            return wrong(format!("the exception handler of {} is a Callback which \"finalize\" destroyed", self.object_for_people(object)));
        }
        let handler = match handler.map(|h| (h, self.objects.all[h].library.clone())) {
            Some((h, _)) if is_default_handler(self, h) => None,
            Some((_, Some(Library::Callback { receiver, message, .. }))) if self.is_callback_active(program, Some(receiver), "active", &message)? => None,
            Some((h, Some(Library::Callback { .. }))) => Some(h),
            Some((_, Some(Library::EntryCallback { .. }))) => {
                return wrong("not supported: an entryCallback as the system exception handler, as an exception handler is \"a CallBack pointing to a method\" (clexpt06)".into());
            }
            Some(_) => return wrong(format!("not supported: the exception {id} of {}, whose system exception handler is no Callback, to which the ExceptionManager sends \"invoke\"", self.object_for_people(object))),
            None => None,
        };
        let Some(handler) = handler else { return self.default_handler(program, Some(object), id as i128) };
        let Some(Library::Callback { receiver, message, parameters, .. }) = self.objects.all[handler].library.clone() else { unreachable!("it is a Callback") };
        let raising = match target {
            (TO_CLASS, _, _, c) => {
                return wrong(format!("not supported: {method:?} to the class {} by its name, as its exception handler gets the object in an object reference, which there is none of", self.text(c)));
            }
            (_, ptr, len, _) => ptr as usize..ptr as usize + len as usize,
        };
        let mut all = parameters;
        all.push(raising);
        all.extend(addresses);
        self.enter_callback(program, Some(receiver), &message, all, given)
    }

    /// Where an argument is which the exception handler gets: BY REFERENCE or BY CONTENT.
    fn passed_address(&self, method: &str, argument: &Arg) -> Result<Range<usize>, String> {
        match argument.passing {
            BY_VALUE => wrong(format!("not supported: {} BY VALUE for {method:?}, whose exception handler gets the addresses of its parameters", self.text(argument.name))),
            _ => Ok(range_of(argument)),
        }
    }
}

/// Where the item of an argument is.
fn range_of(argument: &Arg) -> Range<usize> {
    argument.ptr as usize..argument.ptr as usize + argument.len as usize
}

/// The integer in an argument of four bytes of binary without decimals, in its byte order.
pub(super) fn integer_of(argument: &Arg) -> i64 {
    // SAFETY: the program gives where the item is, of four bytes, which was checked.
    let four: [u8; 4] = unsafe { bytes(argument.ptr, 4) }.try_into().expect("four bytes");
    match (argument.shape & SHAPE_LITTLE != 0, argument.shape & SHAPE_SIGNED != 0) {
        (true, true) => i32::from_le_bytes(four) as i64,
        (true, false) => u32::from_le_bytes(four) as i64,
        (false, true) => i32::from_be_bytes(four) as i64,
        (false, false) => u32::from_be_bytes(four) as i64,
    }
}

/// The addresses of the arguments for the call which [`LEFT_CALL`] told of, at most sixteen,
/// into `ptrs` and `lens`. Gives how many there are.
#[no_mangle]
pub unsafe extern "C" fn cbl_left_arguments(ctx: &mut Ctx, ptrs: *mut *mut u8, lens: *mut u64) -> i64 {
    let left = std::mem::take(&mut ctx.objects.left);
    assert!(left.len() <= LEFT_ARGUMENTS, "at most six stored and nine passed, or six and three");
    for (i, r) in left.iter().enumerate() {
        *ptrs.add(i) = r.start as *mut u8;
        *lens.add(i) = r.len() as u64;
    }
    left.len() as i64
}

/// The most arguments [`cbl_left_arguments`] gives: six which "new" stored and nine of "invoke".
pub const LEFT_ARGUMENTS: usize = 16;

//! A description of the input, which a compiled program reads from the file that
//! `COBALTITE_INPUT` names, as `cobaltite run --input` does: the date and time, the switches,
//! USE FOR DEBUGGING, the values for ACCEPT, the arguments, the environment, the files and the
//! messages of the communication module. What it does with them is in `cobaltite-description`,
//! which the interpreter uses too.

use std::path::PathBuf;

use cobaltite_description::{Description, Time};
use cobaltite_mcs::Local;
use cobaltite_runtime::functions::{now, Now};

use crate::Ctx;

/// A description, and how much of it was used.
pub(crate) struct Described {
    pub(crate) description: Description,
    pub(crate) time: Time,
    accepted: usize,
    /// The message control system which has the messages of the description.
    pub(crate) mcs: Option<Local>,
}

/// What a description can have which compiled programs do not do yet, by its key.
fn not_compiled(d: &Description) -> Option<&'static str> {
    let all = [
        (d.keys.is_some(), "keys"),
        (d.cics.is_some(), "cics"),
        (d.ims.is_some(), "ims"),
        (d.parm.is_some(), "parm"),
        (!d.parameters.is_empty(), "parameters"),
        (!d.calls.is_empty(), "calls"),
        (!d.sql.is_empty() || d.other_sql.is_some(), "sql"),
    ];
    all.into_iter().find(|a| a.0).map(|a| a.1)
}

fn wrong(text: &str) -> ! {
    eprintln!("{text}");
    std::process::exit(2)
}

/// The description which `COBALTITE_INPUT` names, if it names one. As `cobaltite run`, a
/// description does not go with arguments or `COBALTITE_DEBUGGING`, which it has itself.
pub(crate) fn read(has_arguments: bool) -> Option<Described> {
    // As `cobaltite run`: a description which cannot be used ends the run before it starts.
    let path = std::env::var_os("COBALTITE_INPUT")?;
    let description = Description::read(&PathBuf::from(path)).unwrap_or_else(|e| wrong(&e.to_string()));
    if let Some(key) = not_compiled(&description) {
        wrong(&format!("{}: compiled programs do not have `{key}` of a description of the input yet", description.name));
    }
    if has_arguments {
        wrong("With COBALTITE_INPUT the arguments are in that file, so the program cannot be given any.");
    }
    if std::env::var_os("COBALTITE_DEBUGGING").is_some() {
        wrong("With COBALTITE_INPUT this is in that file, as debugging = true, so COBALTITE_DEBUGGING cannot be used.");
    }
    let mcs = description.communication(&now).unwrap_or_else(|e| wrong(&e));
    Some(Described { description, time: Time::default(), accepted: 0, mcs })
}

impl Ctx {
    fn description(&self) -> Option<&Description> {
        self.described.as_ref().map(|d| &d.description)
    }

    /// The time, which the program asks for: each time a `tick` of the description passes.
    pub(crate) fn time(&self) -> Result<Now, String> {
        match &self.described {
            None => Ok(now()),
            Some(d) => d.time.ask(Some(&d.description), now),
        }
    }

    /// The same, without any time passing by it.
    pub(crate) fn time_now(&self) -> Result<Now, String> {
        match &self.described {
            None => Ok(now()),
            Some(d) => d.time.now(Some(&d.description), now),
        }
    }

    /// What ACCEPT gets from the description. `None` if it reads the standard input.
    pub(crate) fn described_line(&mut self) -> Option<Vec<u8>> {
        let d = self.described.as_mut()?;
        match d.description.accepted_line(&mut d.accepted) {
            Ok(line) => line,
            Err(text) => self.fail(&text),
        }
    }

    /// Whether the standard input is for the program.
    pub(crate) fn has_operator(&self) -> bool {
        self.description().is_none_or(Description::has_operator)
    }

    /// The arguments are needed: with a description it must have them.
    pub(crate) fn check_arguments(&mut self) {
        if self.description().is_some_and(|d| d.arguments.is_none()) {
            self.fail("the program needs its arguments, but there is no `arguments` in the description of the input");
        }
    }

    /// The value of an environment variable which no program has set: that of the
    /// description, if there is one.
    pub(crate) fn variable_outside(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        match self.description() {
            None => Ok(cobaltite_runtime::outside::variable(name).map(|v| v.to_string_lossy().into_owned().into_bytes())),
            Some(d) => match d.environment.iter().find(|(n, _)| cobaltite_runtime::outside::is_same_variable(n, name)) {
                Some((_, value)) => Ok(value.clone().map(String::into_bytes)),
                None => Err(format!("the description of the input does not tell what the environment variable {name} is")),
            },
        }
    }

    /// Where the file assigned to `name` is, if the description tells it.
    pub(crate) fn described_file(&mut self, name: &str) -> Option<PathBuf> {
        let file = self.description()?.file(name);
        file.unwrap_or_else(|text| self.fail(&text))
    }

    /// The switches at first: those of the description, if there is one, and else those which
    /// the program was compiled with.
    pub(crate) fn first_switches(&self) -> Vec<Option<bool>> {
        let count = self.meta.switches.len();
        match self.description().map(|d| d.switches.clone()) {
            None => self.meta.switches.iter().map(|&on| Some(on)).collect(),
            Some(None) => vec![None; count],
            Some(Some(all)) => all.into_iter().chain(std::iter::repeat(false)).take(count).map(Some).collect(),
        }
    }

    /// The switch for USE FOR DEBUGGING: that of the description, if there is one.
    pub(crate) fn first_debugging(&self, given: bool) -> Option<bool> {
        match self.description() {
            None => Some(given),
            Some(d) => d.debugging,
        }
    }

    /// Ends the run with `code`, after telling what of the description was not used, as
    /// `cobaltite run` does after the program.
    pub(crate) fn exit(&mut self, code: i32) -> ! {
        if let Some(d) = &self.described {
            if let Some(what) = d.description.unused_lines(d.accepted) {
                eprintln!("{}: not used: {what}", d.description.name);
            }
            d.mcs.iter().flat_map(|s| s.left()).for_each(|what| eprintln!("not used: {what}"));
        }
        std::process::exit(code)
    }
}

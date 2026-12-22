//! The command line and the environment of a program, as the interpreter and compiled programs
//! both see them.

use std::collections::BTreeMap;
use std::ffi::OsString;

use cobaltite_rules::Surroundings;

/// What programs have done to it.
pub struct Changed {
    /// Which argument is the next one.
    next: usize,
    line: Option<Vec<u8>>,
    /// What DISPLAY UPON ENVIRONMENT-NAME had.
    name: Option<String>,
    variables: BTreeMap<String, Vec<u8>>,
}

impl Default for Changed {
    fn default() -> Changed {
        Changed { next: 1, line: None, name: None, variables: BTreeMap::new() }
    }
}

/// The names of variables are the same in any case on Windows.
fn key(name: &str) -> String {
    if cfg!(windows) { name.to_uppercase() } else { name.to_string() }
}

/// Whether two names are those of the same variable.
pub fn is_same_variable(a: &str, b: &str) -> bool {
    key(a) == key(b)
}

/// Why a variable which the description of the input does not have cannot be asked for, with how to
/// write one which is not set (docs/input.md, `environment`).
pub fn not_described(name: &str) -> String {
    format!(
        "the description of the input does not tell what the environment variable {name} is: give its text in \
         `environment`, or `false` for one which is not set, as `environment = {{ \"{name}\" = false }}`"
    )
}

/// A variable of this computer. `name` can have any characters.
pub fn variable(name: &str) -> Option<OsString> {
    let is_name = !name.is_empty() && !name.contains(['=', '\0']);
    is_name.then(|| std::env::var_os(name)).flatten()
}

/// The name of a variable which a program gives: without spaces or NUL at the end.
pub fn name_of_variable(name: &[u8]) -> String {
    String::from_utf8_lossy(trimmed_name(name)).into_owned()
}

/// The bytes of the name of a variable which a program gives, without spaces or NUL at the end: the interpreter
/// reads them in the encoding of the source.
pub fn trimmed_name(name: &[u8]) -> &[u8] {
    &name[..name.iter().rposition(|b| !matches!(b, b' ' | 0)).map_or(0, |i| i + 1)]
}

impl Changed {
    /// For finding files: one which the program has set, or of this computer.
    pub fn variable(&self, name: &str) -> Option<OsString> {
        match self.variables.get(&key(name)) {
            Some(value) => Some(String::from_utf8_lossy(value).into_owned().into()),
            None => variable(name),
        }
    }

    /// For finding files: one which the program has set, whose bytes `decode` reads, in the encoding of the
    /// source, or of this computer, which `here` takes. Bytes which are no character of that encoding are an error,
    /// never U+FFFD, as the path would be another one.
    pub fn variable_with(
        &self,
        name: &str,
        decode: impl FnOnce(&[u8]) -> Result<String, String>,
        here: impl FnOnce(OsString) -> OsString,
    ) -> Result<Option<OsString>, String> {
        match self.variables.get(&key(name)) {
            Some(value) => decode(value).map(|v| Some(v.into())),
            None => Ok(variable(name).map(here)),
        }
    }

    /// Which argument is the next one, of `all` there are: `n`, if there is one with that
    /// number. Gives whether there is.
    pub fn choose_argument(&mut self, n: Option<i128>, all: usize, surroundings: Surroundings) -> Result<bool, String> {
        let n = n.and_then(|n| usize::try_from(n).ok()).filter(|n| *n <= all);
        // The manual of Micro Focus has it as undefined.
        if n.is_none() && surroundings == Surroundings::MicroFocus {
            return Err(format!("there is no argument with this number, but only {all}"));
        }
        self.next = n.unwrap_or(self.next);
        Ok(n.is_some())
    }

    /// The next of the arguments `all`, if there is one.
    pub fn next_argument<'a>(&mut self, all: &'a [String]) -> Result<Option<&'a str>, String> {
        let Some(i) = self.next.checked_sub(1) else {
            return Err("not supported: the argument 0, which is the name by which the program was called".into());
        };
        let found = all.get(i).map(String::as_str);
        if found.is_some() {
            self.next += 1;
        }
        Ok(found)
    }

    /// The command line: the arguments `all` with a space between them, or what a program has
    /// put there.
    pub fn line(&self, all: &[String]) -> Vec<u8> {
        match &self.line {
            Some(line) => line.clone(),
            None => all.join(" ").into_bytes(),
        }
    }

    pub fn set_line(&mut self, line: Vec<u8>) {
        self.line = Some(line);
    }

    /// DISPLAY UPON ENVIRONMENT-NAME.
    pub fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }

    /// The name which [`set_name`](Self::set_name) has chosen, or an empty one.
    pub fn name(&self) -> String {
        self.name.clone().unwrap_or_default()
    }

    /// The name chosen for SET of the value, if there is one.
    pub fn name_to_set(&self) -> Option<String> {
        self.name.clone().filter(|n| !n.is_empty())
    }

    /// The value of the variable `name`: one which a program has set, or else what `outside`
    /// gives.
    pub fn value(&self, name: &str, outside: impl FnOnce(&str) -> Result<Option<Vec<u8>>, String>) -> Result<Option<Vec<u8>>, String> {
        match self.variables.get(&key(name)) {
            _ if name.is_empty() => Ok(None),
            Some(value) => Ok(Some(value.clone())),
            None => outside(name),
        }
    }

    /// The value of the variable `name` as this computer has it, if no program has set it.
    pub fn value_here(&self, name: &str) -> Option<Vec<u8>> {
        self.value(name, |name| Ok(variable(name).map(|v| v.to_string_lossy().into_owned().into_bytes()))).expect("does not fail")
    }

    /// Sets the variable `name` to `value`.
    pub fn set_variable(&mut self, name: &str, mut value: Vec<u8>, surroundings: Surroundings) -> Result<(), String> {
        if name.is_empty() || name.contains(['=', '\0']) {
            return Err(format!("{name:?} cannot be the name of an environment variable"));
        }
        value.truncate(value.iter().position(|b| *b == 0).unwrap_or(value.len()));
        // The manual of Micro Focus tells that they are part of it.
        if surroundings == Surroundings::GnuCobol {
            value.truncate(value.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1));
        }
        self.variables.insert(key(name), value);
        Ok(())
    }
}

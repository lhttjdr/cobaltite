//! The command line and the environment of a program, as the interpreter and compiled programs
//! both see them.
//!
//! The names and values of environment variables are bytes, as the system has them: on UNIX those of the program,
//! unchanged (a name in Shift_JIS is those bytes), on Windows the UTF-8 of their characters.

use std::collections::BTreeMap;
use std::ffi::OsString;

use cobaltite_rules::Surroundings;

/// What programs have done to it.
pub struct Changed {
    /// Which argument is the next one.
    next: usize,
    line: Option<Vec<u8>>,
    /// What DISPLAY UPON ENVIRONMENT-NAME had.
    name: Option<Vec<u8>>,
    variables: BTreeMap<Vec<u8>, Vec<u8>>,
}

impl Default for Changed {
    fn default() -> Changed {
        Changed { next: 1, line: None, name: None, variables: BTreeMap::new() }
    }
}

/// The names of variables are the same in any case on Windows.
fn key(name: &[u8]) -> Vec<u8> {
    match std::str::from_utf8(name) {
        Ok(text) if cfg!(windows) => text.to_uppercase().into_bytes(),
        _ => name.to_vec(),
    }
}

/// Whether two names are those of the same variable.
pub fn is_same_variable(a: &str, b: &str) -> bool {
    key(a.as_bytes()) == key(b.as_bytes())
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

/// The value of the variable of this computer with the name of these bytes, as bytes: on UNIX those which the system
/// has; on Windows the UTF-8 of the name and of the value, which has to be Unicode.
pub fn os_variable(name: &[u8]) -> Result<Option<Vec<u8>>, String> {
    if name.is_empty() || name.contains(&b'=') || name.contains(&0) {
        return Ok(None);
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        Ok(std::env::var_os(std::ffi::OsStr::from_bytes(name)).map(OsStringExt::into_vec))
    }
    #[cfg(not(unix))]
    {
        let Ok(text) = std::str::from_utf8(name) else { return Ok(None) };
        match std::env::var_os(text).map(OsString::into_string) {
            None => Ok(None),
            Some(Ok(value)) => Ok(Some(value.into_bytes())),
            Some(Err(value)) => Err(format!("not supported: the value of the environment variable {text}, {value:?}, which is not Unicode")),
        }
    }
}

/// The bytes of the name of a variable which a program gives, without spaces or NUL at the end: the interpreter
/// reads them in the encoding of the source.
pub fn trimmed_name(name: &[u8]) -> &[u8] {
    &name[..name.iter().rposition(|b| !matches!(b, b' ' | 0)).map_or(0, |i| i + 1)]
}

/// The bytes which the system gets for a name of a file or a variable which a program gives in `bytes`, whose
/// characters are `characters` (it has been read strictly in the encoding of the source): on UNIX the bytes of the
/// program, unchanged, so that a name in Shift_JIS is the file or variable whose name has those bytes; on Windows,
/// whose names are characters, their UTF-8.
pub fn os_name(bytes: &[u8], characters: &str) -> Vec<u8> {
    if cfg!(unix) { bytes.to_vec() } else { characters.as_bytes().to_vec() }
}

/// The characters of the bytes of a name of the system, for a message: on UNIX as `decode` reads them, the encoding
/// of the source, on Windows as UTF-8; where they are no characters, the bytes in hexadecimal.
pub fn shown_os_name(bytes: &[u8], decode: impl FnOnce(&[u8]) -> Result<String, String>) -> String {
    let characters = if cfg!(unix) { decode(bytes).ok() } else { String::from_utf8(bytes.to_vec()).ok() };
    characters.unwrap_or_else(|| format!("X'{}'", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>()))
}

impl Changed {
    /// The value of the variable of these bytes which a program has set, if one has.
    pub fn set_by_program(&self, name: &[u8]) -> Option<&[u8]> {
        self.variables.get(&key(name)).map(Vec::as_slice)
    }

    /// The value of the variable of the bytes `name` for finding files, as the bytes of the system (see [`os_name`]):
    /// one which a program has set, whose bytes `decode` reads strictly in the encoding of the source, or one of
    /// this computer. Bytes which are no character of that encoding are an error, never U+FFFD, as the path would be
    /// another one.
    pub fn os_value(&self, name: &[u8], decode: impl FnOnce(&[u8]) -> Result<String, String>) -> Result<Option<Vec<u8>>, String> {
        match self.set_by_program(name) {
            Some(value) => decode(value).map(|characters| Some(os_name(value, &characters))),
            None => os_variable(name),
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

    /// DISPLAY UPON ENVIRONMENT-NAME, with the name as text (compiled programs).
    pub fn set_name(&mut self, name: String) {
        self.set_name_bytes(name.into_bytes());
    }

    /// DISPLAY UPON ENVIRONMENT-NAME, with the bytes of the name.
    pub fn set_name_bytes(&mut self, name: Vec<u8>) {
        self.name = Some(name);
    }

    /// The name which [`set_name`](Self::set_name) has chosen, or an empty one, as text: compiled programs give
    /// UTF-8.
    pub fn name(&self) -> String {
        String::from_utf8_lossy(&self.name_bytes()).into_owned()
    }

    /// The bytes of the name which [`set_name_bytes`](Self::set_name_bytes) has chosen, or none.
    pub fn name_bytes(&self) -> Vec<u8> {
        self.name.clone().unwrap_or_default()
    }

    /// The name chosen for SET of the value, if there is one.
    pub fn name_to_set(&self) -> Option<String> {
        self.name_bytes_to_set().map(|n| String::from_utf8_lossy(&n).into_owned())
    }

    /// The bytes of the name chosen for SET of the value, if there is one.
    pub fn name_bytes_to_set(&self) -> Option<Vec<u8>> {
        self.name.clone().filter(|n| !n.is_empty())
    }

    /// The value of the variable `name`: one which a program has set, or else what `outside`
    /// gives.
    pub fn value(&self, name: &str, outside: impl FnOnce(&str) -> Result<Option<Vec<u8>>, String>) -> Result<Option<Vec<u8>>, String> {
        self.value_of(name.as_bytes(), |_| outside(name))
    }

    /// The value of the variable of the bytes `name`: one which a program has set, or else what `outside` gives.
    pub fn value_of(&self, name: &[u8], outside: impl FnOnce(&[u8]) -> Result<Option<Vec<u8>>, String>) -> Result<Option<Vec<u8>>, String> {
        match self.variables.get(&key(name)) {
            _ if name.is_empty() => Ok(None),
            Some(value) => Ok(Some(value.clone())),
            None => outside(name),
        }
    }

    /// Sets the variable `name` to `value`.
    pub fn set_variable(&mut self, name: &str, value: Vec<u8>, surroundings: Surroundings) -> Result<(), String> {
        self.set_variable_of(name.as_bytes(), name, value, surroundings)
    }

    /// Sets the variable of the bytes `name`, whose characters are `shown`, to `value`.
    pub fn set_variable_of(&mut self, name: &[u8], shown: &str, mut value: Vec<u8>, surroundings: Surroundings) -> Result<(), String> {
        if name.is_empty() || name.contains(&b'=') || name.contains(&0) {
            return Err(format!("{shown:?} cannot be the name of an environment variable"));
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

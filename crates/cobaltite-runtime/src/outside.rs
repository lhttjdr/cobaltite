//! The command line and the environment of a program, as the interpreter and compiled programs
//! both see them.
//!
//! The names and values of environment variables are bytes, as the system has them: on UNIX those of the program,
//! unchanged (a name in Shift_JIS is those bytes), on Windows the UTF-8 of their characters.

use std::collections::BTreeMap;

use cobaltite_rules::Surroundings;

/// What programs have done to it.
pub struct Changed {
    /// Which argument is the next one.
    next: usize,
    line: Option<Vec<u8>>,
    /// What DISPLAY UPON ENVIRONMENT-NAME had.
    name: Option<Vec<u8>>,
    variables: BTreeMap<Vec<u8>, Vec<u8>>,
    /// [MF] The first program of the run which was compiled with COBFSTATCONV: see [`refuse_status_converter`].
    converts_file_status: Option<String>,
}

impl Default for Changed {
    fn default() -> Changed {
        Changed { next: 1, line: None, name: None, variables: BTreeMap::new(), converts_file_status: None }
    }
}

/// [MF] The environment variable which names the module that converts the file statuses of the programs compiled with the
/// directive of the same name (HRCDRHCDIR1W).
const STATUS_CONVERTER: &str = "COBFSTATCONV";

/// Why a run with `program`, compiled with COBFSTATCONV, cannot have `module` in the variable.
fn status_converter(program: &str, module: &[u8]) -> String {
    format!(
        "not supported: the environment variable COBFSTATCONV is {}, and {program} was compiled with the directive COBFSTATCONV: the \
         module which the variable names converts the file statuses (HRCDRHCDIR1W, BKFHFHFSTAS007), and it is not called here; \
         unset the variable, or compile with NOCOBFSTATCONV",
        String::from_utf8_lossy(module)
    )
}

/// [MF] Refuses a run, before its first statement, whose first program compiled with COBFSTATCONV is `converts`, where the
/// environment variable COBFSTATCONV is set: the module which it names converts the file statuses (HRCDRHCDIR1W;
/// BKFHFHFSTAS007 of Enterprise Developer 11.0), and is not called here. Without the variable no module is called (fhstat 4.6.1
/// of Object COBOL 4.1). It counts too where `described`, the `environment` of a description of the input, has it. To be asked
/// after the run-time configuration file is read, whose `setenv` can set it.
pub fn refuse_status_converter(converts: Option<&str>, described: Option<&BTreeMap<String, Option<String>>>) -> Result<(), String> {
    let Some(program) = converts else { return Ok(()) };
    let given = described.into_iter().flatten().find(|(name, _)| is_same_variable(name, STATUS_CONVERTER)).and_then(|(_, value)| value.as_ref());
    let is_set = |module: &Vec<u8>| !module.is_empty();
    match os_variable(STATUS_CONVERTER.as_bytes())?.filter(is_set).or_else(|| given.map(|value| value.clone().into_bytes()).filter(is_set)) {
        Some(module) => Err(status_converter(program, &module)),
        None => Ok(()),
    }
}

/// The text of the system with these bytes.
#[cfg(unix)]
fn system_text(bytes: &[u8]) -> std::ffi::OsString {
    std::os::unix::ffi::OsStringExt::from_vec(bytes.to_vec())
}

#[cfg(not(unix))]
fn system_text(bytes: &[u8]) -> std::ffi::OsString {
    String::from_utf8_lossy(bytes).into_owned().into()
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
/// write one which is not set (docs/using/input/README.md, `environment`).
pub fn not_described(name: &str) -> String {
    format!(
        "the description of the input does not tell what the environment variable {name} is: give its text in \
         `environment`, or `false` for one which is not set, as `environment = {{ \"{name}\" = false }}`"
    )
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
        match std::env::var_os(text).map(std::ffi::OsString::into_string) {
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

/// [MF] The name of a file assigned to DISK FROM an item with `name`: while that is all spaces, `if_blank`, the name after
/// SELECT (HRLHLHPDF209 of Enterprise Developer 2.1). Both in ASCII.
pub fn named_or<'a>(name: &'a [u8], if_blank: Option<&'a [u8]>) -> &'a [u8] {
    if_blank.filter(|_| name.iter().all(|&b| b == b' ')).unwrap_or(name)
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
    /// For a run whose first program compiled with COBFSTATCONV is `converts`: a program which sets the variable of that name
    /// is refused, as [`refuse_status_converter`] does for one which is set when the run starts.
    pub fn of_run(converts: Option<String>) -> Changed {
        Changed { converts_file_status: converts, ..Changed::default() }
    }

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

    /// The variables which programs have set, for a process which the run starts ([`crate::pipes`]).
    pub fn variables(&self) -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
        self.variables.iter().map(|(n, v)| (system_text(n), system_text(v))).collect()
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
    pub fn next_argument<'a, T: AsRef<[u8]>>(&mut self, all: &'a [T]) -> Result<Option<&'a [u8]>, String> {
        let Some(i) = self.next.checked_sub(1) else {
            return Err("not supported: the argument 0, which is the name by which the program was called".into());
        };
        let found = all.get(i).map(AsRef::as_ref);
        if found.is_some() {
            self.next += 1;
        }
        Ok(found)
    }

    /// The command line: the arguments `all` with a space between them, or what a program has
    /// put there.
    pub fn line<T: AsRef<[u8]>>(&self, all: &[T]) -> Vec<u8> {
        match &self.line {
            Some(line) => line.clone(),
            None => all.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(&b' '),
        }
    }

    pub fn set_line(&mut self, line: Vec<u8>) {
        self.line = Some(line);
    }

    /// DISPLAY UPON ENVIRONMENT-NAME, with the bytes of the name.
    pub fn set_name_bytes(&mut self, name: Vec<u8>) {
        self.name = Some(name);
    }

    /// The bytes of the name which [`set_name_bytes`](Self::set_name_bytes) has chosen, or none.
    pub fn name_bytes(&self) -> Vec<u8> {
        self.name.clone().unwrap_or_default()
    }

    /// The bytes of the name chosen for SET of the value, if there is one.
    pub fn name_bytes_to_set(&self) -> Option<Vec<u8>> {
        self.name.clone().filter(|n| !n.is_empty())
    }

    /// The value of the variable of the bytes `name`: one which a program has set, or else what `outside` gives.
    pub fn value_of(&self, name: &[u8], outside: impl FnOnce(&[u8]) -> Result<Option<Vec<u8>>, String>) -> Result<Option<Vec<u8>>, String> {
        match self.variables.get(&key(name)) {
            _ if name.is_empty() => Ok(None),
            Some(value) => Ok(Some(value.clone())),
            None => outside(name),
        }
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
        if let Some(program) = self.converts_file_status.as_deref().filter(|_| !value.is_empty() && key(name) == key(STATUS_CONVERTER.as_bytes())) {
            return Err(status_converter(program, &value));
        }
        self.variables.insert(key(name), value);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only an item which is all spaces leaves the name to that after SELECT (HRLHLHPDF209).
    #[test]
    fn name_of_a_file_or_that_after_select_hrlhlhpdf209() {
        assert_eq!(named_or(b"   ", Some(b"DATA-1")), b"DATA-1");
        assert_eq!(named_or(b" a ", Some(b"DATA-1")), b" a ");
        assert_eq!(named_or(b"   ", None), b"   ");
    }

    /// fhstat 4.6.1 of Object COBOL 4.1: the variable COBFSTATCONV can be set while the program runs. A run with a program
    /// compiled with COBFSTATCONV (HRCDRHCDIR1W) is refused there, any other one can set it, and any run another variable.
    #[test]
    fn a_status_converter_set_by_a_program_hrcdrhcdir1w() {
        let set = |converts: Option<&str>, name: &str, value: &str| {
            let mut changed = Changed::of_run(converts.map(str::to_string));
            changed.set_variable_of(name.as_bytes(), name, value.as_bytes().to_vec(), Surroundings::MicroFocus)?;
            Ok::<_, String>(changed.set_by_program(name.as_bytes()).map(<[u8]>::to_vec))
        };
        let why = set(Some("PAY"), "COBFSTATCONV", "hoststat").unwrap_err();
        assert!(why.starts_with("not supported: the environment variable COBFSTATCONV is hoststat, and PAY was compiled with the directive COBFSTATCONV: "), "{why}");
        assert_eq!(set(Some("PAY"), "cobfstatconv", "hoststat").is_err(), cfg!(windows));
        assert_eq!(set(Some("PAY"), "COBFSTATCONV", ""), Ok(Some(Vec::new())));
        assert_eq!(set(Some("PAY"), "OTHER", "x"), Ok(Some(b"x".to_vec())));
        assert_eq!(set(None, "COBFSTATCONV", "hoststat"), Ok(Some(b"hoststat".to_vec())));
        assert_eq!(refuse_status_converter(None, None), Ok(()));
    }

    /// The variable COBFSTATCONV (HRCDRHCDIR1W) in the `environment` of a description of the input names a module as that of the
    /// computer does: refused with a program compiled with COBFSTATCONV, and nothing where it is empty or not set.
    #[test]
    fn a_status_converter_of_the_description_hrcdrhcdir1w() {
        let asked = |converts: Option<&str>, name: &str, value: Option<&str>| {
            refuse_status_converter(converts, Some(&BTreeMap::from([(name.to_string(), value.map(str::to_string))])))
        };
        let why = asked(Some("PAY"), "COBFSTATCONV", Some("hoststat")).unwrap_err();
        assert!(why.starts_with("not supported: the environment variable COBFSTATCONV is hoststat, and PAY was compiled with the directive COBFSTATCONV: "), "{why}");
        assert_eq!(asked(Some("PAY"), "cobfstatconv", Some("hoststat")).is_err(), cfg!(windows));
        for (converts, name, value) in [
            (Some("PAY"), "COBFSTATCONV", Some("")),
            (Some("PAY"), "COBFSTATCONV", None),
            (Some("PAY"), "OTHER", Some("hoststat")),
            (None, "COBFSTATCONV", Some("hoststat")),
        ] {
            assert_eq!(asked(converts, name, value), Ok(()), "{converts:?} {name} {value:?}");
        }
    }
}

//! The command line and the environment of a program.

use std::collections::BTreeMap;
use std::ffi::OsString;

use cobaltite_ir::{Operand, Outside, Place, Surroundings};
use cobaltite_runtime::{move_to, Decimal, Source};

use crate::exceptions::Exception;
use crate::{Machine, Outcome, Problem, Result1};

/// What programs have done to it.
pub(crate) struct Changed {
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

/// A variable of this computer. `name` can have any characters.
fn variable(name: &str) -> Option<OsString> {
    let is_name = !name.is_empty() && !name.contains(['=', '\0']);
    is_name.then(|| std::env::var_os(name)).flatten()
}

impl Changed {
    /// For finding files: one which the program has set, or of this computer.
    pub(crate) fn variable(&self, name: &str) -> Option<OsString> {
        match self.variables.get(&key(name)) {
            Some(value) => Some(String::from_utf8_lossy(value).into_owned().into()),
            None => variable(name),
        }
    }
}

impl Machine<'_> {
    pub(crate) fn outside(&mut self, what: &Outside) -> Result1<()> {
        let is_there = match what {
            Outside::CountArguments(to) => {
                let count = self.all_arguments()?.len();
                let range = self.range(to)?;
                move_to(&to.kind, &mut self.memory[range], Source::Literal(Decimal::new(count as i128, 0), 1))?;
                true
            }
            Outside::ChooseArgument(n) => {
                let all = self.all_arguments()?.len();
                let n = self.evaluate(n)?.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|n| *n <= all);
                // The manual of Micro Focus has it as undefined.
                if n.is_none() && self.rules().surroundings == Surroundings::MicroFocus {
                    return Err(Problem::Text(format!("there is no argument with this number, but only {all}")));
                }
                self.changed.next = n.unwrap_or(self.changed.next);
                n.is_some()
            }
            Outside::NextArgument(to) => {
                let all = self.all_arguments()?;
                let Some(i) = self.changed.next.checked_sub(1) else {
                    return Err(Problem::Text("not supported: the argument 0, which is the name by which the program was called".into()));
                };
                match all.get(i).cloned() {
                    Some(text) => {
                        self.changed.next += 1;
                        self.put_outside(to, text.as_bytes())?;
                        true
                    }
                    None => false,
                }
            }
            Outside::Line(to) => {
                let line = match &self.changed.line {
                    Some(line) => line.clone(),
                    None => self.all_arguments()?.join(" ").into_bytes(),
                };
                self.put_outside(to, &line)?;
                true
            }
            Outside::SetLine(text) => {
                self.changed.line = Some(self.characters(text, 1)?);
                true
            }
            Outside::Name(name) => {
                self.changed.name = Some(self.name_of_variable(name)?);
                true
            }
            Outside::Value(to) => {
                let name = self.changed.name.clone().unwrap_or_default();
                self.variable_into(&name, to)?
            }
            Outside::Variable { name, to } => {
                let name = self.name_of_variable(name)?;
                self.variable_into(&name, to)?
            }
            Outside::SetValue(value) => match self.changed.name.clone().filter(|n| !n.is_empty()) {
                Some(name) => self.set_variable(&name, value)?,
                None => false,
            },
            Outside::SetVariable { name, value } => {
                let name = self.name_of_variable(name)?;
                self.set_variable(&name, value)?
            }
        };
        if !is_there {
            self.raise(match what {
                Outside::SetValue(_) | Outside::SetVariable { .. } => Exception::Unknown("setting a variable of the environment"),
                _ => Exception::Accept,
            });
        }
        self.outcome = if is_there { Outcome::Succeeded } else { Outcome::Failed };
        Ok(())
    }

    fn all_arguments(&self) -> Result1<&[String]> {
        match &self.described {
            None => Ok(&self.arguments),
            Some(d) => d.description().arguments.as_deref().ok_or_else(|| {
                Problem::Text("the program needs its arguments, but there is no `arguments` in the description of the input".into())
            }),
        }
    }

    fn name_of_variable(&self, name: &Operand) -> Result1<String> {
        let name = self.characters(name, 1)?;
        Ok(String::from_utf8_lossy(&name).trim_end_matches([' ', '\0']).to_string())
    }

    /// Whether there is one.
    fn variable_into(&mut self, name: &str, to: &Place) -> Result1<bool> {
        let value = match self.changed.variables.get(&key(name)) {
            _ if name.is_empty() => None,
            Some(value) => Some(value.clone()),
            None => match &self.described {
                None => variable(name).map(|v| v.to_string_lossy().into_owned().into_bytes()),
                Some(d) => match d.description().environment.iter().find(|(n, _)| key(n) == key(name)) {
                    Some((_, value)) => value.clone().map(String::into_bytes),
                    None => {
                        let text = format!("the description of the input does not tell what the environment variable {name} is");
                        return Err(Problem::Text(text));
                    }
                },
            },
        };
        self.put_outside(to, value.as_deref().unwrap_or_default())?;
        Ok(value.is_some())
    }

    fn set_variable(&mut self, name: &str, value: &Operand) -> Result1<bool> {
        if name.is_empty() || name.contains(['=', '\0']) {
            return Err(Problem::Text(format!("{name:?} cannot be the name of an environment variable")));
        }
        let mut value = self.characters(value, 1)?;
        value.truncate(value.iter().position(|b| *b == 0).unwrap_or(value.len()));
        // The manual of Micro Focus tells that they are part of it.
        if self.rules().surroundings == Surroundings::GnuCobol {
            value.truncate(value.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1));
        }
        self.changed.variables.insert(key(name), value);
        Ok(true)
    }

    fn put_outside(&mut self, to: &Place, text: &[u8]) -> Result1<()> {
        let range = self.range(to)?;
        self.put_converted(to, range, text)
    }
}

//! The command line and the environment of a program. What they are is in
//! `cobaltite_runtime::outside`, which compiled programs share.

use cobaltite_ir::{Operand, Outside, Place};
use cobaltite_rules::Surroundings;
use cobaltite_runtime::outside::{os_name, os_variable, shown_os_name, trimmed_name};
use cobaltite_runtime::{move_to, Decimal, Source};

use crate::exceptions::Exception;
use crate::{Machine, Outcome, Problem, Result1};

pub(crate) use cobaltite_runtime::outside::Changed;

impl Machine<'_> {
    pub(crate) fn outside(&mut self, what: &Outside) -> Result1<()> {
        let surroundings = self.rules().surroundings;
        let is_there = match what {
            Outside::CountArguments(to) => {
                let count = self.all_arguments()?.len();
                let range = self.range(to)?;
                let source = Source::Literal(Decimal::new(count as i128, 0), 1);
                // [MF] COMP without a value (HRCDRHCDIR1Z).
                self.comp_fits(to, &range, source)?;
                self.defines(&range);
                cobaltite_runtime::external_float::with_names("", &to.name, || move_to(&to.kind, &mut self.memory[range], source))?;
                true
            }
            Outside::ChooseArgument(n) => {
                let all = self.all_arguments()?.len();
                let n = self.evaluate(n)?.to_integer();
                self.changed.choose_argument(n, all, surroundings).map_err(Problem::Text)?
            }
            Outside::NextArgument(to) => {
                let all = self.all_arguments()?;
                match self.changed.next_argument(&all).map_err(Problem::Text)? {
                    Some(text) => {
                        self.put_outside(to, text)?;
                        true
                    }
                    None => false,
                }
            }
            Outside::Line(to) => {
                let line = self.changed.line(&self.all_arguments()?);
                self.put_outside(to, &line)?;
                true
            }
            Outside::SetLine(text) => {
                let line = self.characters(text, 1)?;
                self.changed.set_line(line);
                true
            }
            Outside::Name(name) => {
                let name = self.name_of_variable(name)?;
                self.changed.set_name_bytes(name);
                true
            }
            Outside::Value(to) => {
                let name = self.changed.name_bytes();
                self.variable_into(&name, to, false)?
            }
            Outside::Variable { name, to } => {
                let name = self.name_of_variable(name)?;
                // Format 6 of ACCEPT of Micro Focus leaves the item undefined (HRLHLHPDF801), so it is
                // not changed; cobc puts spaces.
                let keeps = self.rules().surroundings == Surroundings::MicroFocus;
                self.variable_into(&name, to, keeps)?
            }
            Outside::SetValue(value) => match self.changed.name_bytes_to_set() {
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

    /// The arguments as bytes: those of a description in the encoding of the source of the current program, as its
    /// literals (see `Description::arguments_in`).
    pub(crate) fn all_arguments(&self) -> Result1<Vec<Vec<u8>>> {
        match &self.described {
            None => Ok(self.arguments.iter().map(|a| a.as_bytes().to_vec()).collect()),
            Some(d) => {
                let encoding = self.programs[self.current.program].source_encoding.as_deref();
                d.description().arguments_in(encoding).map_err(Problem::Text)?.ok_or_else(|| {
                    Problem::Text("the program needs its arguments, but there is no `arguments` in the description of the input".into())
                })
            }
        }
    }

    /// The bytes of the name of a variable for the system (see `os_name`), which have to be characters of the
    /// encoding of the source.
    fn name_of_variable(&self, name: &Operand) -> Result1<Vec<u8>> {
        let bytes = self.characters(name, 1)?;
        let what = match name {
            Operand::Item(p) => format!("the name of the environment variable in {}", p.name),
            _ => "the name of the environment variable".to_string(),
        };
        let bytes = trimmed_name(&bytes);
        Ok(os_name(bytes, &self.name_in_source(bytes, &what)?))
    }

    /// The characters of the bytes of a name of a variable, for the description of the input and for messages.
    fn shown_variable(&self, name: &[u8]) -> String {
        let program = &self.programs[self.current.program];
        shown_os_name(name, |b| program.name_of_bytes(b))
    }

    /// The value of a variable: that which a program has set, or that of the description of the input or of this computer.
    pub(crate) fn value_of_variable(&self, name: &[u8]) -> Result<Option<Vec<u8>>, String> {
        let shown = self.shown_variable(name);
        let described = self.described.as_ref().map(|d| d.description());
        // A value of the description is in the encoding of the source, as a literal (see `Description::variable_in`).
        let encoding = self.programs[self.current.program].source_encoding.as_deref();
        self.changed.value_of(name, |name| match described {
            None => os_variable(name),
            Some(d) => d.variable_in(&shown, encoding),
        })
    }

    /// Whether there is one.
    /// Puts the value of a variable into an item; spaces if it is not there, but with `keeps`.
    fn variable_into(&mut self, name: &[u8], to: &Place, keeps: bool) -> Result1<bool> {
        let value = self.value_of_variable(name).map_err(Problem::Text)?;
        if value.is_some() || !keeps {
            self.put_outside(to, value.as_deref().unwrap_or_default())?;
        } else {
            // It is undefined: a use of it ends the program, see cobaltite_ir::undefined.
            let range = self.range(to)?;
            self.undefined.mark_accepted(range);
        }
        Ok(value.is_some())
    }

    fn set_variable(&mut self, name: &[u8], value: &Operand) -> Result1<bool> {
        let value = self.characters(value, 1)?;
        let surroundings = self.rules().surroundings;
        let shown = self.shown_variable(name);
        self.changed.set_variable_of(name, &shown, value, surroundings).map_err(Problem::Text)?;
        Ok(true)
    }

    fn put_outside(&mut self, to: &Place, text: &[u8]) -> Result1<()> {
        let range = self.range(to)?;
        self.defines(&range);
        self.put_converted(to, range, text)
    }
}

//! The command line and the environment of a program. What they are is in
//! `cobaltite_runtime::outside`, which compiled programs share.

use cobaltite_ir::{Operand, Outside, Place};
use cobaltite_rules::Surroundings;
use cobaltite_runtime::outside::{is_same_variable, trimmed_name, variable};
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
                move_to(&to.kind, &mut self.memory[range], source)?;
                true
            }
            Outside::ChooseArgument(n) => {
                let all = self.all_arguments()?.len();
                let n = self.evaluate(n)?.to_integer();
                self.changed.choose_argument(n, all, surroundings).map_err(Problem::Text)?
            }
            Outside::NextArgument(to) => {
                let all = self.all_arguments()?.to_vec();
                match self.changed.next_argument(&all).map_err(Problem::Text)? {
                    Some(text) => {
                        self.put_outside(to, text.as_bytes())?;
                        true
                    }
                    None => false,
                }
            }
            Outside::Line(to) => {
                let line = self.changed.line(self.all_arguments()?);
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
                self.changed.set_name(name);
                true
            }
            Outside::Value(to) => {
                let name = self.changed.name();
                self.variable_into(&name, to, false)?
            }
            Outside::Variable { name, to } => {
                let name = self.name_of_variable(name)?;
                // Format 6 of ACCEPT of Micro Focus leaves the item undefined (HRLHLHPDF801), so it is
                // not changed; cobc puts spaces.
                let keeps = self.rules().surroundings == Surroundings::MicroFocus;
                self.variable_into(&name, to, keeps)?
            }
            Outside::SetValue(value) => match self.changed.name_to_set() {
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

    pub(crate) fn all_arguments(&self) -> Result1<&[String]> {
        match &self.described {
            None => Ok(&self.arguments),
            Some(d) => d.description().arguments.as_deref().ok_or_else(|| {
                Problem::Text("the program needs its arguments, but there is no `arguments` in the description of the input".into())
            }),
        }
    }

    fn name_of_variable(&self, name: &Operand) -> Result1<String> {
        let bytes = self.characters(name, 1)?;
        let what = match name {
            Operand::Item(p) => format!("the name of the environment variable in {}", p.name),
            _ => "the name of the environment variable".to_string(),
        };
        Ok(self.name_in_source(trimmed_name(&bytes), &what)?)
    }

    /// Whether there is one.
    /// Puts the value of a variable into an item; spaces if it is not there, but with `keeps`.
    fn variable_into(&mut self, name: &str, to: &Place, keeps: bool) -> Result1<bool> {
        let described = self.described.as_ref().map(|d| d.description());
        let value = self
            .changed
            .value(name, |name| match described {
                None => Ok(variable(name).map(|v| v.to_string_lossy().into_owned().into_bytes())),
                Some(d) => match d.environment.iter().find(|(n, _)| is_same_variable(n, name)) {
                    Some((_, value)) => Ok(value.clone().map(String::into_bytes)),
                    None => Err(cobaltite_runtime::outside::not_described(name)),
                },
            })
            .map_err(Problem::Text)?;
        if value.is_some() || !keeps {
            self.put_outside(to, value.as_deref().unwrap_or_default())?;
        } else {
            // It is undefined: a use of it ends the program, see cobaltite_ir::undefined.
            let range = self.range(to)?;
            self.undefined.mark_accepted(range);
        }
        Ok(value.is_some())
    }

    fn set_variable(&mut self, name: &str, value: &Operand) -> Result1<bool> {
        let value = self.characters(value, 1)?;
        let surroundings = self.rules().surroundings;
        self.changed.set_variable(name, value, surroundings).map_err(Problem::Text)?;
        Ok(true)
    }

    fn put_outside(&mut self, to: &Place, text: &[u8]) -> Result1<()> {
        let range = self.range(to)?;
        self.put_converted(to, range, text)
    }
}

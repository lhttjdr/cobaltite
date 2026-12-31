//! Intrinsic functions, and ACCEPT. What the functions do, once their arguments were found, is
//! in `cobaltite_runtime::calls`, which compiled programs share.

use std::cell::Cell;

use cobaltite_ir::{Every, Expression, Found, Given, Input, NumberCall, NumberFunction, Operand, Place, TextCall, TextFunction};
use cobaltite_runtime::calls::{self, NumberArguments, Surroundings, TextArguments};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::{display_as, display_computed, move_to, Arithmetic, Collation, Decimal, Exact, Source};

use crate::exceptions::Exception;
use crate::description::screens::Screens;
use crate::{Machine, Problem, Result1};

fn wrong(p: Problem) -> Wrong {
    match p {
        Problem::Text(t) => Wrong::Text(t),
        Problem::Fault(f) => Wrong::Fault(f),
        Problem::Output(e) => Wrong::Text(cobaltite_runtime::end_of_run::io_text(&e)),
    }
}

impl Surroundings for Machine<'_> {
    fn rules(&self) -> &cobaltite_ir::Rules {
        Machine::rules(self)
    }

    fn collation(&self) -> Option<&Collation> {
        Machine::collation(self)
    }

    fn time(&self) -> Result<Now, Wrong> {
        Machine::time(self).map_err(wrong)
    }

    fn started(&self) -> Result<Now, Wrong> {
        self.started.map_or_else(|| Machine::time(self), Ok).map_err(wrong)
    }

    fn random(&self) -> &Cell<u64> {
        &self.random
    }

    fn module(&self, caller: bool) -> Vec<u8> {
        match caller {
            false => self.programs[self.current.program].name.clone().into_bytes(),
            true => self.callers.last().map_or(Vec::new(), |f| self.programs[f.program].name.clone().into_bytes()),
        }
    }

    fn exception(&self, file: bool) -> Result<Vec<u8>, Wrong> {
        match file {
            false => self.exception_status(),
            true => self.exception_file(),
        }
        .map_err(wrong)
    }
}

impl Machine<'_> {
    /// An operand without functions.
    pub(crate) fn settled(&self, operand: &Operand) -> Result1<Option<Operand>> {
        match operand {
            Operand::Function(f) if f.is_national => Ok(Some(Operand::National(self.text_function(f)?))),
            Operand::Function(f) => Ok(Some(Operand::Text(self.text_function(f)?))),
            _ => Ok(None),
        }
    }

    /// Goes through all that the subscript ALL stands for.
    fn each(&self, every: &Every, mut f: impl FnMut(&Place) -> Result1<()>) -> Result1<()> {
        let mut offsets = vec![0];
        for t in &every.tables {
            let n = statements::all_occurrences(self.memory.counting(|| self.evaluate(&t.count))?.to_integer(), t.least, t.max, t.is_point, &every.place.name).map_err(Problem::Text)?;
            offsets = statements::every_offset(&offsets, n, t.stride);
        }
        let mut place = every.place.clone();
        offsets.into_iter().try_for_each(|offset| {
            place.address = every.place.address + offset;
            f(&place)
        })
    }

    /// All arguments which are characters.
    fn texts(&self, arguments: &[Given<Operand>], of: impl Fn(&Operand) -> Result1<Vec<u8>>) -> Result1<Vec<Vec<u8>>> {
        let mut texts = Vec::new();
        for a in arguments {
            match a {
                Given::One(a) => texts.push(of(a)?),
                Given::Every(e) => self.each(e, |p| {
                    texts.push(of(&Operand::Item(p.clone()))?);
                    Ok(())
                })?,
            }
        }
        Ok(texts)
    }

    /// How DISPLAY shows the argument which a function of numbers stands for, for GnuCOBOL.
    fn shown_argument(&self, call: &TextCall) -> Result1<Vec<u8>> {
        let style = cobaltite_ir::style(self.rules());
        let number = call.numbers.first();
        // The arguments are computed twice, which has to give the same.
        let random = self.random.get();
        let place = match number {
            Some(Expression::Function(f)) if f.function == NumberFunction::Median => {
                let median = self.number_function::<Exact>(f)?;
                self.random.set(random);
                let numbers = self.numbers::<Exact>(&f.numbers)?;
                let is_it = |n: &Exact| n.order(&median).is_eq();
                let Some(place) = numbers.iter().position(is_it).filter(|_| numbers.len() % 2 == 1) else {
                    return Ok(display_computed(style, &median, None));
                };
                Some(place)
            }
            Some(n) => Some(self.evaluate(n)?.to_integer().expect("is an integer") as usize - 1),
            None => None,
        };
        self.random.set(random);
        let mut texts = self.texts(&call.arguments, |a| self.displayed(a))?;
        Ok(match place {
            Some(place) => texts.swap_remove(place),
            None => {
                let mut text = texts.swap_remove(0);
                if let Some(at) = text.iter().position(|b| *b == b'-') {
                    let is_floating = matches!(&call.arguments[0], Given::One(Operand::Item(p)) if p.is_float());
                    if is_floating {
                        text.remove(at);
                    } else {
                        text[at] = b'+';
                    }
                }
                text
            }
        })
    }

    pub(crate) fn text_function(&self, call: &TextCall) -> Result1<Vec<u8>> {
        let text = match call.function {
            TextFunction::ShownArgument | TextFunction::ShownAbsolute => return self.shown_argument(call),
            TextFunction::ShownNumber => {
                let number = &call.numbers[0];
                let value = self.value_of::<Exact>(number, None)?;
                let inner = match number {
                    Expression::Function(f) => Some(f.function),
                    _ => None,
                };
                return Ok(calls::shown_number(cobaltite_ir::style(self.rules()), &value, inner)?);
            }
            TextFunction::AsStored => {
                let [Given::One(Operand::Item(p))] = call.arguments.as_slice() else { unreachable!("is for an item") };
                let bytes = &self.memory[self.range(p)?];
                return Ok(display_as(cobaltite_runtime::Style::AsStored, &p.kind, bytes)?);
            }
            _ => {
                let mut a = TextArguments { texts: self.texts(&call.arguments, |a| self.characters(a, 1))?, ..TextArguments::default() };
                match (call.function, &call.numbers[..]) {
                    (TextFunction::Character, [n]) => a.integers = vec![self.evaluate(n)?.to_integer().unwrap_or_default()],
                    (TextFunction::BooleanOfInteger { .. }, [value, positions]) => {
                        let integer = |e| Ok::<_, Problem>(self.evaluate(e)?.to_integer().unwrap_or_default());
                        a.integers = vec![integer(value)?, integer(positions)?];
                    }
                    (TextFunction::Formatted(_), [day, seconds, offset]) => {
                        let seconds = self.value_of::<Exact>(seconds, None)?;
                        let integer = |e| Ok::<_, Problem>(self.evaluate(e)?.to_integer().unwrap_or_default());
                        a.integers = vec![integer(day)?, integer(offset)?];
                        a.seconds = Some(seconds.decimal());
                    }
                    _ => {}
                }
                calls::text_function(self, call.function, call.is_national, a)?
            }
        };
        match &call.part {
            Some(part) => {
                let range = self.part(part, text.len(), "the result of the function", &[])?;
                Ok(text[range].to_vec())
            }
            None => Ok(text),
        }
    }

    /// All arguments which are numbers.
    fn numbers<N: Arithmetic>(&self, arguments: &[Given<Expression>]) -> Result1<Vec<N>> {
        let mut numbers = Vec::new();
        for n in arguments {
            match n {
                Given::One(e) => numbers.push(self.value_of::<N>(e, None)?),
                Given::Every(e) => self.each(e, |p| {
                    numbers.push(self.value_of(&Expression::Item(p.clone()), None)?);
                    Ok(())
                })?,
            }
        }
        Ok(numbers)
    }

    pub(crate) fn number_function<N: Arithmetic>(&self, call: &NumberCall) -> Result1<N> {
        let mut a = NumberArguments { texts_are_national: call.texts_are_national(), ..NumberArguments::default() };
        for found in call.steps() {
            match found {
                Found::Texts => a.texts = self.texts(&call.texts, |t| self.characters(t, 1))?,
                Found::Numbers => a.numbers = self.numbers::<N>(&call.numbers)?,
                Found::Text => a.text = Some(self.characters(call.text.as_ref().expect("has a text"), 1)?),
                Found::Currency => {
                    let sign = self.texts(&call.texts, |t| self.characters(t, 1))?.pop();
                    a.currency = calls::currency_sign(self.rules(), sign)?;
                }
            }
        }
        Ok(calls::number_function(self, call.function, call.form, a)?)
    }

    /// What GnuCOBOL makes of a line for an item which is not just text.
    /// Without cutting it off first.
    pub(crate) fn put_converted(&mut self, to: &Place, range: std::ops::Range<usize>, line: &[u8]) -> Result1<()> {
        self.comp_fits_typed(to, &range, line)?;
        self.unknown.knows(range.clone());
        statements::put_converted(&to.kind, &mut self.memory[range], line, &to.name).map_err(not_accepted)
    }

    /// Adds records to the first one until there are so many characters, or
    /// there are no more.
    fn more_records(&mut self, text: &mut Vec<u8>, wanted: usize) -> Result1<()> {
        Ok(statements::more_records(&mut *self.input, text, wanted, Input::RECORD)?)
    }

    /// STOP with a literal. A line, also an empty one, makes the program go on,
    /// and so does the end of the input.
    pub(crate) fn pause(&mut self, text: &Operand) -> Result1<()> {
        let text = self.displayed(text)?;
        let mut text = statements::written(&text);
        text.push(b'\n');
        if self.uses_screen() && self.has_screens_of_gnucobol() {
            return Err(Problem::Text("not supported: STOP with a literal while the screen is used, as it was not measured".into()));
        }
        if self.uses_screen() {
            self.print_on_screen(&text)?;
            return if self.types_on_screen() && self.has_operator() { self.line_on_screen().map(|_| ()) } else { Ok(()) };
        }
        self.out.write_all(&text)?;
        self.out.flush()?;
        if self.has_operator() {
            self.input.read_until(b'\n', &mut Vec::new())?;
        }
        Ok(())
    }

    /// [MF] ACCEPT with INDD (HRCDRHCDIR3O). The first one opens the file.
    fn accept_from_file(&mut self, to: &Place, id: cobaltite_ir::FileId) -> Result1<()> {
        let range = self.range(to)?;
        if !self.file(id).is_open() {
            self.open(id, cobaltite_runtime::files::OpenMode::Input, false, None)?;
        }
        let programs = self.programs;
        let file = &programs[self.current.program].files[id];
        let mut target = self.memory[range.clone()].to_vec();
        let given = statements::accept_from_file(&mut target, file.record.size, |record| self.next_record(id, record))?;
        self.unknown.knows(range.start..range.start + given);
        self.memory[range].copy_from_slice(&target);
        if given == target.len() {
            return Ok(());
        }
        statements::accept_at_end(&to.name, &file.name, &programs[self.current.program].unspecified).map_err(Problem::Text)
    }

    pub(crate) fn accept(&mut self, to: &Place, from: Input) -> Result1<()> {
        if let Input::File(id) = from {
            return self.accept_from_file(to, id);
        }
        if matches!(from, Input::Line | Input::Records) && self.uses_screen() && self.has_screens_of_gnucobol() {
            return self.accept_plain(to);
        }
        let range = self.range(to)?;
        if matches!(from, Input::Line | Input::Records) && cobaltite_runtime::configuration::FirstInput::is_on() {
            let program = cobaltite_runtime::configuration::Taker::Accept { program: self.current.program };
            if self.first_input.takes_command_line(true, program, false).map_err(Problem::Text)? {
                if !matches!(&*to.kind, cobaltite_runtime::Kind::Text | cobaltite_runtime::Kind::RightText) {
                    return Err(Problem::Text(cobaltite_runtime::configuration::not_alphanumeric(&to.name)));
                }
                let line = self.changed.line(&self.all_arguments()?);
                return self.put_converted(to, range, &line);
            }
        }
        if matches!(from, Input::Line | Input::Records) {
            // What was displayed before can be a question.
            self.out.flush()?;
            let converts = self.rules().accepts_numbers;
            let line = match self.described_line()? {
                Some(line) => line,
                None if self.types_on_screen() => self.line_on_screen()?,
                None => {
                    let mut line = Vec::new();
                    if self.input.read_until(b'\n', &mut line)? == 0 {
                        if !converts {
                            return Err(Problem::Text("there is nothing more to ACCEPT".into()));
                        }
                        self.raise(Exception::Accept);
                    }
                    if from == Input::Records {
                        self.more_records(&mut line, range.len())?;
                    }
                    line
                }
            };
            self.unknown.knows(range.clone());
            return statements::accept_line(&to.kind, &mut self.memory[range], &line, converts, &to.name).map_err(not_accepted);
        }
        let now = self.time()?;
        let (number, digits) = match from {
            Input::EscapeKey => (self.escape_key(), 4),
            _ => from.clock().expect("is the date or the time").of(&now),
        };
        let source = Source::Literal(Decimal::new(number, 0), digits);
        // [MF] COMP without a value: ACCEPT FROM DATE into a binary item too small for it (HRCDRHCDIR1Z).
        self.comp_fits(to, &range, source)?;
        self.unknown.knows(range.clone());
        cobaltite_runtime::external_float::with_names("", &to.name, || move_to(&to.kind, &mut self.memory[range], source))?;
        Ok(())
    }
}

fn not_accepted(n: statements::NotAccepted) -> Problem {
    match n {
        statements::NotAccepted::Fault(f) => Problem::Fault(f),
        statements::NotAccepted::Text(t) => Problem::Text(t),
    }
}

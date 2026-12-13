//! Intrinsic functions, and ACCEPT.

use cobaltite_ir::{Input, NumberCall, NumberFunction, Operand, Place, TextCall, TextFunction};
use cobaltite_runtime::functions::{self, Now};
use cobaltite_runtime::{move_to, Decimal, Form, Kind, Repr, Source, MAX_DIGITS};

use crate::{Machine, Problem, Result1};

impl Machine<'_> {
    /// An operand without functions.
    pub(crate) fn settled(&self, operand: &Operand) -> Result1<Option<Operand>> {
        match operand {
            Operand::Function(f) => Ok(Some(Operand::Text(self.text_function(f)?))),
            _ => Ok(None),
        }
    }

    fn text_function(&self, call: &TextCall) -> Result1<Vec<u8>> {
        let mut text = match &call.argument {
            Some(a) => self.characters(a, 1)?,
            None => Vec::new(),
        };
        match call.function {
            TextFunction::CurrentDate => text = (self.now)().text().into_bytes(),
            TextFunction::UpperCase => text.make_ascii_uppercase(),
            TextFunction::LowerCase => text.make_ascii_lowercase(),
            TextFunction::Reverse => text.reverse(),
            TextFunction::Trim { start, end } => {
                let is_text = |b: &u8| *b != b' ';
                let first = if start { text.iter().position(is_text).unwrap_or(text.len()) } else { 0 };
                let last = if end { text.iter().rposition(is_text).map_or(0, |i| i + 1) } else { text.len() };
                text = text.get(first..last).unwrap_or_default().to_vec();
            }
        }
        match &call.part {
            Some(part) => {
                let range = self.part(part, text.len(), "the result of the function")?;
                Ok(text[range].to_vec())
            }
            None => Ok(text),
        }
    }

    pub(crate) fn number_function(&self, call: &NumberCall) -> Result1<Decimal> {
        let numbers = call.numbers.iter().map(|e| self.evaluate(e)).collect::<Result1<Vec<_>>>()?;
        let of = |n: i128| Decimal::new(n, 0);
        let first = || numbers[0];
        let integer = || numbers[0].to_integer().unwrap_or_default();
        let wide = |decimals: i32| {
            let decimals = decimals.clamp(0, MAX_DIGITS as i32) as u32;
            Form { integer: MAX_DIGITS - decimals, decimals }
        };
        let sum = |a: Decimal, b: Decimal| a.plus(b, wide(a.scale.max(b.scale)));
        // The first one of those which are the same.
        let place = |order: std::cmp::Ordering| {
            (1..numbers.len()).fold(0, |best, i| if numbers[i].compare(numbers[best]) == order { i } else { best })
        };
        let (maximum, minimum) = (|| place(std::cmp::Ordering::Greater), || place(std::cmp::Ordering::Less));
        let valid = |n: Option<i128>| {
            n.map(of).ok_or_else(|| Problem::Text(format!("{} is not a valid argument of the function", integer())))
        };
        // It is not a size error for GnuCOBOL.
        let remainder = |down: bool| match functions::remainder(numbers[0], numbers[1], down) {
            Err(f) if self.rules().is_exact => Err(Problem::Text(f.to_string())),
            other => other.map_err(Problem::from),
        };
        Ok(match call.function {
            NumberFunction::Length => of(match call.text.as_ref().expect("has a text") {
                Operand::Item(p) => self.range(p)?.len(),
                other => self.characters(other, 1)?.len(),
            } as i128),
            NumberFunction::Ord => {
                let text = self.characters(call.text.as_ref().expect("has a text"), 1)?;
                let [one] = text[..] else {
                    return Err(Problem::Text(format!("ORD needs one character, not {}", text.len())));
                };
                of(one as i128 + 1)
            }
            NumberFunction::Numval { with_currency } => {
                let text = self.characters(call.text.as_ref().expect("has a text"), 1)?;
                functions::numval(&text, with_currency).ok_or_else(|| {
                    Problem::Text(format!("NUMVAL cannot get a number from {:?}", String::from_utf8_lossy(&text)))
                })?
            }
            NumberFunction::Absolute if first().is_negative() => first().negated(),
            NumberFunction::Absolute => first(),
            NumberFunction::Integer => functions::integer_part(first(), true)?,
            NumberFunction::IntegerPart => functions::integer_part(first(), false)?,
            NumberFunction::Modulo => remainder(true)?,
            NumberFunction::Remainder => remainder(false)?,
            NumberFunction::Maximum => numbers[maximum()],
            NumberFunction::Minimum => numbers[minimum()],
            NumberFunction::PlaceOfMaximum => of(maximum() as i128 + 1),
            NumberFunction::PlaceOfMinimum => of(minimum() as i128 + 1),
            NumberFunction::Sum => numbers[1..].iter().try_fold(first(), |a, b| sum(a, *b))?,
            NumberFunction::Range => sum(numbers[maximum()], numbers[minimum()].negated())?,
            NumberFunction::Factorial => valid(functions::factorial(integer()))?,
            NumberFunction::IntegerOfDate => valid(functions::integer_of_date(integer()))?,
            NumberFunction::DateOfInteger => valid(functions::date_of_integer(integer()))?,
            NumberFunction::IntegerOfDay => valid(functions::integer_of_day(integer()))?,
            NumberFunction::DayOfInteger => valid(functions::day_of_integer(integer()))?,
        })
    }

    /// What GnuCOBOL makes of a line for an item which is not just text.
    fn accept_converted(&mut self, to: &Place, range: std::ops::Range<usize>, line: &[u8]) -> Result1<()> {
        let is_zoned = matches!(&*to.kind, Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)));
        let is_number = matches!(&*to.kind, Kind::Number(_)) || matches!(&*to.kind, Kind::Edited(e) if e.is_numeric);
        let line = if is_zoned { &line[..line.len().min(range.len())] } else { line };
        let target = &mut self.memory[range];
        if is_number {
            let Some(number) = functions::typed_number(line) else {
                let text = format!("{} cannot get {:?}, which is not a number", to.name, String::from_utf8_lossy(line));
                return Err(Problem::Text(text));
            };
            move_to(&to.kind, target, Source::Literal(number, 1))?;
        } else {
            move_to(&to.kind, target, Source::Text(line))?;
        }
        Ok(())
    }

    pub(crate) fn accept(&mut self, to: &Place, from: Input) -> Result1<()> {
        let range = self.range(to)?;
        if from == Input::Line {
            // What was displayed before can be a question.
            self.out.flush()?;
            let mut line = Vec::new();
            let converts = self.rules().accepts_numbers;
            if self.input.read_until(b'\n', &mut line)? == 0 && !converts {
                return Err(Problem::Text("there is nothing more to ACCEPT".into()));
            }
            let end = line.iter().rposition(|b| !matches!(b, b'\n' | b'\r')).map_or(0, |i| i + 1);
            let n = end.min(range.len());
            if converts && !matches!(&*to.kind, Kind::Text) {
                return self.accept_converted(to, range, &line[..end]);
            }
            let target = &mut self.memory[range];
            target.fill(b' ');
            target[..n].copy_from_slice(&line[..n]);
            return Ok(());
        }
        let now: Now = (self.now)();
        let (number, digits) = match from {
            Input::Line => unreachable!("is done already"),
            Input::Date => (now.date() % 1_000_000, 6),
            Input::LongDate => (now.date(), 8),
            Input::Day => (now.day() % 100_000, 5),
            Input::LongDay => (now.day(), 7),
            Input::DayOfWeek => (now.day_of_week(), 1),
            Input::Time => (now.time(), 8),
        };
        move_to(&to.kind, &mut self.memory[range], Source::Literal(Decimal::new(number, 0), digits))?;
        Ok(())
    }
}

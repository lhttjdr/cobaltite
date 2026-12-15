//! Intrinsic functions, and ACCEPT.

use std::cmp::Ordering;

use cobaltite_ir::{Every, Expression, Given, Input, NumberCall, NumberFunction, Operand, Place, TextCall, TextFunction};
use cobaltite_runtime::functions;
use cobaltite_runtime::{change_case, characters_of_national, national, reverse};
use cobaltite_runtime::{
    compare, display_as, display_computed, move_to, Arithmetic, Decimal, Exact, Floating, Form, Kind, Repr, Source, MAX_DIGITS,
};

use crate::exceptions::Exception;
use crate::{Machine, Problem, Result1};

/// `-0.5`
pub(crate) fn written(n: Decimal) -> String {
    let scale = n.scale.max(0) as usize;
    let digits = format!("{:0>width$}", n.rescaled(scale as i32, false).magnitude(), width = scale + 1);
    let (before, after) = digits.split_at(digits.len() - scale);
    let (sign, point) = (if n.is_negative() { "-" } else { "" }, if scale > 0 { "." } else { "" });
    format!("{sign}{before}{point}{after}")
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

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
            let n = self.evaluate(&t.count)?.to_integer().unwrap_or(0);
            if !(1..=t.max as i128).contains(&n) {
                let name = &every.place.name;
                return Err(Problem::Text(format!("{name} has {n} occurrences for ALL, and has to have 1 to {}", t.max)));
            }
            offsets = offsets.iter().flat_map(|o| (0..n as usize).map(move |i| o + i * t.stride)).collect();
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

    /// Which one is the first of the largest, or of the smallest.
    fn place_of_text(&self, texts: &[Vec<u8>], is_national: bool, order: Ordering) -> Result1<usize> {
        let source = |i: usize| if is_national { Source::National(&texts[i]) } else { Source::Text(&texts[i]) };
        let mut best = 0;
        for i in 1..texts.len() {
            if compare(source(i), source(best), self.collation())? == order {
                best = i;
            }
        }
        Ok(best)
    }

    /// How DISPLAY shows what a function of numbers gives.
    fn shown_number(&self, call: &TextCall) -> Result1<Vec<u8>> {
        let style = cobaltite_ir::style(self.rules());
        let number = call.numbers.first();
        if call.function == TextFunction::ShownNumber {
            let number = number.expect("has a number");
            let value = self.value_of::<Exact>(number, None)?;
            if matches!(number, Expression::Function(f) if f.function == NumberFunction::Random) {
                let mut bytes = [0; 8];
                Floating::Long.put(&mut bytes, &value)?;
                return Ok(display_as(style, &Kind::Floating(Floating::Long), &bytes)?);
            }
            let digits = match number {
                Expression::Function(f) => match f.function {
                    NumberFunction::DateOfInteger => Some(8),
                    NumberFunction::DayOfInteger => Some(7),
                    _ => None,
                },
                _ => None,
            };
            return Ok(display_computed(style, &value, digits));
        }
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
        use TextFunction::{ShownAbsolute, ShownArgument, ShownNumber};
        if matches!(call.function, ShownNumber | ShownArgument | ShownAbsolute) {
            return self.shown_number(call);
        }
        if call.function == TextFunction::AsStored {
            let [Given::One(Operand::Item(p))] = call.arguments.as_slice() else { unreachable!("is for an item") };
            let bytes = &self.memory[self.range(p)?];
            return Ok(display_as(cobaltite_runtime::Style::AsStored, &p.kind, bytes)?);
        }
        let mut all = self.texts(&call.arguments, |a| self.characters(a, 1))?;
        if matches!(call.function, TextFunction::Maximum | TextFunction::Minimum) {
            let order = if call.function == TextFunction::Maximum { Ordering::Greater } else { Ordering::Less };
            let best = self.place_of_text(&all, call.is_national, order)?;
            all = vec![all.swap_remove(best)];
        }
        let mut texts = all.into_iter();
        let mut text = texts.next().unwrap_or_default();
        match call.function {
            TextFunction::CurrentDate => text = self.time()?.text().into_bytes(),
            // It was just before it started.
            TextFunction::WhenCompiled => text = self.started.map_or_else(|| self.time(), Ok)?.text().into_bytes(),
            TextFunction::ExceptionStatus => text = self.exception_status()?,
            TextFunction::ExceptionFile => text = self.exception_file()?,
            TextFunction::ModuleId => text = self.programs[self.current.program].name.clone().into_bytes(),
            // The first program has none.
            TextFunction::ModuleCaller => {
                text = self.callers.last().map_or(Vec::new(), |f| self.programs[f.program].name.clone().into_bytes());
            }
            TextFunction::ModuleDate | TextFunction::ModuleTime | TextFunction::ModuleFormatted => {
                let now = self.started.map_or_else(|| self.time(), Ok)?;
                let day = || format!("{} {:02} {:04}", MONTHS[now.month as usize - 1], now.day, now.year);
                text = match call.function {
                    TextFunction::ModuleDate => format!("{:08}", now.date()),
                    TextFunction::ModuleTime => format!("{:02}{:02}{:02}", now.hour, now.minute, now.second),
                    _ => format!("{} {:02}:{:02}:{:02}", day(), now.hour, now.minute, now.second),
                }
                .into_bytes();
            }
            TextFunction::Character => {
                let n = self.evaluate(&call.numbers[0])?.to_integer().unwrap_or_default();
                let place = u8::try_from(n - 1).ok();
                let byte = match self.collation().filter(|_| self.rules().numbers_by_collation) {
                    Some(order) => place.and_then(|p| order.character(p as usize)),
                    None => place,
                };
                match byte {
                    Some(byte) => text.push(byte),
                    None => return Err(Problem::Text(format!("{n} is not a valid argument of the function"))),
                }
            }
            TextFunction::NationalOf => text = national(&text)?,
            TextFunction::DisplayOf => text = characters_of_national(&text)?,
            TextFunction::UpperCase | TextFunction::LowerCase if call.is_national => {
                text = change_case(&text, call.function == TextFunction::UpperCase);
            }
            TextFunction::Reverse if call.is_national => text = reverse(&text)?,
            TextFunction::Trim { start, end } if call.is_national => {
                let is_text = |c: &[u8]| c != [0, b' '];
                let all = text.len() / 2;
                let first = if start { text.chunks(2).position(is_text).unwrap_or(all) } else { 0 };
                let last = if end { text.chunks(2).rposition(is_text).map_or(0, |i| i + 1) } else { all };
                text = text.get(2 * first..2 * last).unwrap_or_default().to_vec();
            }
            TextFunction::Concatenate => texts.for_each(|t| text.extend(t)),
            TextFunction::Substitute { any_case } => {
                let mut pairs = Vec::new();
                while let (Some(old), Some(new)) = (texts.next(), texts.next()) {
                    pairs.push((old, new));
                }
                text = functions::substitute(&text, &pairs, any_case);
            }
            // It is the only one which is left.
            TextFunction::Maximum | TextFunction::Minimum => {}
            ShownNumber | ShownArgument | ShownAbsolute | TextFunction::AsStored => unreachable!("is done already"),
            TextFunction::UpperCase => text.make_ascii_uppercase(),
            TextFunction::LowerCase => text.make_ascii_lowercase(),
            TextFunction::Reverse => text.reverse(),
            TextFunction::Hexadecimal => text = functions::hexadecimal(&text),
            TextFunction::Bits => text = functions::bits(&text),
            TextFunction::OfHexadecimal | TextFunction::OfBits => {
                let digits = if call.function == TextFunction::OfBits { 8 } else { 2 };
                text = functions::bytes_of_digits(&text, digits).ok_or_else(|| {
                    Problem::Text(format!("there are no bytes in {:?}", String::from_utf8_lossy(&text)))
                })?;
            }
            TextFunction::Formatted(format) => {
                let (day, seconds, offset) = match &call.numbers[..] {
                    [day, seconds, offset] => {
                        let seconds = self.value_of::<Exact>(seconds, None)?;
                        let integer = |e| Ok::<_, Problem>(self.evaluate(e)?.to_integer().unwrap_or_default());
                        (integer(day)?, seconds.decimal(), integer(offset)?)
                    }
                    _ => {
                        let now = self.time()?;
                        let day = functions::integer_of_date(now.date()).unwrap_or_default();
                        (day, Some(now.seconds()), now.offset_minutes as i128)
                    }
                };
                let written = seconds.and_then(|s| format.write(day, s, offset));
                text = written.ok_or_else(|| Problem::Text("there is no such date or time".into()))?.into_bytes();
            }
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
        let is_place = matches!(call.function, NumberFunction::PlaceOfMaximum | NumberFunction::PlaceOfMinimum);
        if is_place && !call.texts.is_empty() {
            let order = if call.function == NumberFunction::PlaceOfMaximum { Ordering::Greater } else { Ordering::Less };
            let is_national = match &call.texts[0] {
                Given::One(a) => a.is_national(),
                Given::Every(e) => e.place.kind.is_national(),
            };
            let texts = self.texts(&call.texts, |a| self.characters(a, 1))?;
            return Ok(N::from(Decimal::new(self.place_of_text(&texts, is_national, order)? as i128 + 1, 0)));
        }
        let numbers = self.numbers::<N>(&call.numbers)?;
        let of = |n: i128| N::from(Decimal::new(n, 0));
        let first = || &numbers[0];
        let wrong = |n: &N| Problem::Text(match n.decimal() {
            Some(n) => format!("{} is not a valid argument of the function", written(n)),
            None => "an argument of the function is not valid".into(),
        });
        let integer = |i: usize| numbers[i].decimal().and_then(Decimal::to_integer).ok_or_else(|| wrong(&numbers[i]));
        // With the decimals which the arguments can have.
        let most = self.rules().most_digits().unwrap_or(MAX_DIGITS);
        let decimals = call.form.decimals.min(most);
        let wide = Form { integer: most - decimals, decimals };
        // The first one of those which are the same.
        let place = |order: std::cmp::Ordering| {
            (1..numbers.len()).fold(0, |best, i| if numbers[i].order(&numbers[best]) == order { i } else { best })
        };
        let (maximum, minimum) = (|| place(std::cmp::Ordering::Greater), || place(std::cmp::Ordering::Less));
        let valid = |n: Option<i128>| n.map(of).ok_or_else(|| wrong(first()));
        // It is not a size error for GnuCOBOL.
        let remainder = |down: bool| match numbers[0].remainder(&numbers[1], down) {
            Err(f) if !self.rules().is_limited() => Err(Problem::Text(f.to_string())),
            other => other.map_err(Problem::from),
        };
        let text = || self.characters(call.text.as_ref().expect("has a text"), 1);
        Ok(match call.function {
            NumberFunction::Length => of(match call.text.as_ref().expect("has a text") {
                Operand::Item(p) => self.range(p)?.len(),
                other => self.characters(other, 1)?.len(),
            } as i128),
            NumberFunction::NationalLength => of(match call.text.as_ref().expect("has a text") {
                Operand::Item(p) => self.range(p)?.len(),
                other => self.characters(other, 1)?.len(),
            } as i128 / 2),
            NumberFunction::Ord => {
                let text = text()?;
                let [one] = text[..] else {
                    return Err(Problem::Text(format!("ORD needs one character, not {}", text.len())));
                };
                let order = self.collation().filter(|_| self.rules().numbers_by_collation);
                of(order.map_or(one, |o| o.position(one)) as i128 + 1)
            }
            NumberFunction::Numval => {
                let text = text()?;
                let number = functions::numval(&text, self.currency_sign(call)?.as_deref()).ok_or_else(|| {
                    Problem::Text(format!("NUMVAL cannot get a number from {:?}", String::from_utf8_lossy(&text)))
                })?;
                number.into()
            }
            NumberFunction::NumvalError => {
                let currency = self.currency_sign(call)?;
                of(functions::numval_error(&text()?, currency.as_deref(), self.rules().is_exact()) as i128)
            }
            NumberFunction::NumvalFloat => {
                let text = text()?;
                let cannot = || Problem::Text(format!("NUMVAL-F cannot get a number from {:?}", String::from_utf8_lossy(&text)));
                let number = functions::numval_float(&text, self.digits_of_numval()).ok_or_else(cannot)?;
                let size = number.value.to_string().trim_start_matches('-').len() as i32 - number.scale;
                // Where floating point on the mainframe ends.
                if self.rules().is_limited() && !number.is_zero() && !(-77..=75).contains(&size) {
                    return Err(cannot());
                }
                number.into()
            }
            NumberFunction::NumvalFloatError => {
                of(functions::numval_float_error(&text()?, self.digits_of_numval(), !self.rules().is_limited()) as i128)
            }
            NumberFunction::StoredLength => of(text()?.iter().rposition(|b| *b != b' ').map_or(0, |i| i as i128 + 1)),
            NumberFunction::FormattedError(format) => of(format.read(&text()?).err().unwrap_or(0) as i128),
            NumberFunction::IntegerOfFormatted(format) | NumberFunction::SecondsOfFormatted(format) => {
                let text = text()?;
                let moment = format.read(&text).map_err(|at| {
                    let text = String::from_utf8_lossy(&text);
                    Problem::Text(format!("{text:?} does not have the format of the function: character {at} is wrong"))
                })?;
                match call.function {
                    NumberFunction::IntegerOfFormatted(_) => of(moment.day.expect("has a date")),
                    _ => moment.seconds.expect("has a time").into(),
                }
            }
            NumberFunction::Seconds => {
                let now = self.time()?.seconds();
                if !self.rules().is_limited() { of(now.value / 100) } else { now.into() }
            }
            NumberFunction::CombinedDateTime => {
                let seconds = numbers[1].decimal().filter(|s| {
                    let to_midnight = s.compare(Decimal::new(86400, 0));
                    !s.is_negative() && (to_midnight.is_lt() || to_midnight.is_eq() && !self.rules().is_limited())
                });
                let seconds = seconds.ok_or_else(|| wrong(&numbers[1]))?;
                let day = integer(0)?;
                functions::date_of_integer(day).ok_or_else(|| wrong(first()))?;
                first().sum(&N::from(Decimal::new(seconds.value, seconds.scale + 5)), wide)?
            }
            NumberFunction::Absolute if first().order(&of(0)).is_lt() => first().opposite(),
            NumberFunction::Absolute => first().clone(),
            NumberFunction::Sign => of(first().order(&of(0)) as i128),
            NumberFunction::Integer => first().integer_part(true)?,
            NumberFunction::IntegerPart => first().integer_part(false)?,
            NumberFunction::FractionPart => first().sum(&first().integer_part(false)?.opposite(), wide)?,
            NumberFunction::Modulo => remainder(true)?,
            NumberFunction::Remainder => remainder(false)?,
            NumberFunction::Maximum => numbers[maximum()].clone(),
            NumberFunction::Minimum => numbers[minimum()].clone(),
            NumberFunction::PlaceOfMaximum => of(maximum() as i128 + 1),
            NumberFunction::PlaceOfMinimum => of(minimum() as i128 + 1),
            NumberFunction::Sum => numbers[1..].iter().try_fold(first().clone(), |a, b| a.sum(b, wide))?,
            NumberFunction::Range => numbers[maximum()].sum(&numbers[minimum()].opposite(), wide)?,
            NumberFunction::Factorial => valid(functions::factorial(integer(0)?, most))?,
            NumberFunction::IntegerOfDate => valid(functions::integer_of_date(integer(0)?))?,
            NumberFunction::DateOfInteger => valid(functions::date_of_integer(integer(0)?))?,
            NumberFunction::IntegerOfDay => valid(functions::integer_of_day(integer(0)?))?,
            NumberFunction::DayOfInteger => valid(functions::day_of_integer(integer(0)?))?,
            NumberFunction::DateError => of(functions::date_error(integer(0)?)),
            NumberFunction::DayError => of(functions::day_error(integer(0)?)),
            NumberFunction::FullYear { rest } => {
                let (number, rest) = (integer(0)?, rest as i128);
                let later = if numbers.len() > 1 { integer(1)? } else { 50 };
                let now = if numbers.len() > 2 { integer(2)? } else { self.time()?.year as i128 };
                let year = functions::full_year(number.div_euclid(rest), later, now);
                valid(year.map(|y| y * rest + number.rem_euclid(rest)))?
            }
            NumberFunction::Elementary(e) => first().apply(e)?.ok_or_else(|| wrong(first()))?,
            NumberFunction::Pi => N::pi(),
            NumberFunction::Mean => functions::mean(&numbers)?,
            NumberFunction::Median => functions::median(&numbers)?,
            NumberFunction::Midrange => functions::midrange(&numbers)?,
            NumberFunction::Variance => functions::variance(&numbers)?,
            NumberFunction::StandardDeviation => functions::standard_deviation(&numbers)?,
            NumberFunction::Annuity => {
                let culprit = if first().order(&of(0)).is_lt() { 0 } else { 1 };
                functions::annuity(first(), integer(1)?)?.ok_or_else(|| wrong(&numbers[culprit]))?
            }
            NumberFunction::PresentValue => {
                functions::present_value(first(), &numbers[1..])?.ok_or_else(|| wrong(first()))?
            }
            NumberFunction::Random => {
                let mut state = self.random.get();
                if !numbers.is_empty() {
                    state = integer(0)?.try_into().map_err(|_| wrong(first()))?;
                }
                let number = functions::random(&mut state);
                self.random.set(state);
                number.into()
            }
        })
    }

    /// That of NUMVAL-C and TEST-NUMVAL-C. Nothing stands for none at all.
    fn currency_sign(&self, call: &NumberCall) -> Result1<Option<Vec<u8>>> {
        let Some(sign) = self.texts(&call.texts, |a| self.characters(a, 1))?.pop() else { return Ok(None) };
        // GnuCOBOL does not care for spaces around it.
        let start = if !self.rules().is_limited() { sign.iter().position(|b| *b != b' ').unwrap_or(sign.len()) } else { 0 };
        let end = if !self.rules().is_limited() { sign.iter().rposition(|b| *b != b' ').map_or(start, |i| i + 1) } else { sign.len() };
        let sign = &sign[start..end];
        let is_wrong = |b: &u8| b.is_ascii_digit() || b"+-.,".contains(b);
        if sign.first() == Some(&b' ') || sign.last() == Some(&b' ') || sign.iter().any(is_wrong) {
            return Err(Problem::Text(format!("{:?} cannot be a currency sign", String::from_utf8_lossy(sign))));
        }
        Ok(Some(sign.to_vec()))
    }

    /// How many digits NUMVAL-F can take.
    fn digits_of_numval(&self) -> usize {
        if !self.rules().is_limited() { 38 } else { self.rules().max_digits as usize }
    }

    /// What GnuCOBOL makes of a line for an item which is not just text.
    fn accept_converted(&mut self, to: &Place, range: std::ops::Range<usize>, line: &[u8]) -> Result1<()> {
        let is_zoned = matches!(&*to.kind, Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)));
        let line = if is_zoned { &line[..line.len().min(range.len())] } else { line };
        self.put_converted(to, range, line)
    }

    /// Without cutting it off first.
    pub(crate) fn put_converted(&mut self, to: &Place, range: std::ops::Range<usize>, line: &[u8]) -> Result1<()> {
        let is_number = matches!(&*to.kind, Kind::Number(_)) || matches!(&*to.kind, Kind::Edited(e) if e.is_numeric);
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

    /// Adds records to the first one until there are so many characters, or
    /// there are no more.
    fn more_records(&mut self, text: &mut Vec<u8>, wanted: usize) -> Result1<()> {
        let mut start = 0;
        loop {
            let line = &text[start..];
            let end = start + line.iter().rposition(|b| !matches!(b, b'\n' | b'\r')).map_or(0, |i| i + 1);
            text.truncate(end);
            text.resize(start + (end - start).max(Input::RECORD), b' ');
            start = text.len();
            if start >= wanted || self.input.read_until(b'\n', text)? == 0 {
                return Ok(());
            }
        }
    }

    /// STOP with a literal. A line, also an empty one, makes the program go on,
    /// and so does the end of the input.
    pub(crate) fn pause(&mut self, text: &Operand) -> Result1<()> {
        let mut text = self.displayed(text)?;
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

    pub(crate) fn accept(&mut self, to: &Place, from: Input) -> Result1<()> {
        if matches!(from, Input::Line | Input::Records) && self.uses_screen() && self.has_screens_of_gnucobol() {
            return self.accept_plain_for_gnucobol(to);
        }
        let range = self.range(to)?;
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
        let now = self.time()?;
        let (number, digits) = match from {
            Input::Line | Input::Records => unreachable!("is done already"),
            Input::Date => (now.date() % 1_000_000, 6),
            Input::LongDate => (now.date(), 8),
            Input::Day => (now.day() % 100_000, 5),
            Input::LongDay => (now.day(), 7),
            Input::DayOfWeek => (now.day_of_week(), 1),
            Input::Time => (now.time(), 8),
            Input::EscapeKey => (self.escape_key(), 4),
        };
        move_to(&to.kind, &mut self.memory[range], Source::Literal(Decimal::new(number, 0), digits))?;
        Ok(())
    }
}

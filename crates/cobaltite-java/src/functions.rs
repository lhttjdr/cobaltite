//! Intrinsic functions.

use cobaltite_ir::{BitOperator, Every, Expression, Given, NumberCall, NumberFunction, Operand, Operator, PositionRule, TextCall, TextFunction};
use cobaltite_ir::style;
use cobaltite_rules::{NumvalComma, NumvalFSign};
use cobaltite_runtime::{Decimal, Elementary, Kind, Style, MAX_DIGITS};

use crate::numbers::{carried, limited, of_floating, power, without, Num, Type, ADDITIVE, MULTIPLICATIVE, PRIMARY, RANDOM_DECIMALS};
use crate::places::{floating_of, literal, number_of};
use crate::statements::is_not_zero;
use crate::syntax::Result;
use crate::texts::Text;
use crate::Translator;

/// What CURRENT-DATE gives, as a pattern of Java. Up to the offset it has as
/// many characters as the result.
const NOW: &str = "yyyyMMddHHmmssSSxx";
const SIZE_OF_NOW: usize = 21;
/// Where its parts end.
const ENDS: [i128; 8] = [0, 4, 6, 8, 10, 12, 14, 16];

/// Longer than anything which DISPLAY shows of a function which gives a number.
const SIZE_OF_SHOWN: usize = 128;

/// How many NUMVAL-F takes for GnuCOBOL and Micro Focus.
const DIGITS_OF_NUMVAL_F: usize = 38;

/// The operator of Java.
fn sign_of(operator: BitOperator) -> char {
    match operator {
        BitOperator::And => '&',
        BitOperator::Or => '|',
        BitOperator::ExclusiveOr => '^',
    }
}

impl Translator<'_> {
    /// A function which gives characters.
    pub fn text_function(&mut self, call: &TextCall) -> Result<Text> {
        if call.function == TextFunction::CurrentDate {
            return self.current_date(call, "now");
        }
        let argument = match (call.function, &call.arguments[..]) {
            // When the run started, as in the interpreter.
            (TextFunction::WhenCompiled, _) => return self.current_date(call, "started"),
            (TextFunction::DateRegister { day_first }, _) => {
                return Ok(Text::known(format!("Cobol.now(\"{}/yy\")", if day_first { "dd/MM" } else { "MM/dd" }), 8));
            }
            (TextFunction::CompiledAt, _) => return self.no("the special register WHEN-COMPILED of RM/COBOL"),
            (TextFunction::NationalOf, _) => return self.no("FUNCTION NATIONAL-OF"),
            (TextFunction::DisplayOf, _) => return self.no("FUNCTION DISPLAY-OF"),
            (TextFunction::ExceptionStatus | TextFunction::ExceptionFile, _) => return self.no("a function for exceptions"),
            (TextFunction::ModuleId | TextFunction::ModuleCaller, _) => return self.no("a function for the program itself"),
            (TextFunction::ModuleDate | TextFunction::ModuleTime | TextFunction::ModuleFormatted, _) => {
                return self.no("a function for when the program was compiled");
            }
            (TextFunction::Character, _) => {
                let n = self.number(&call.numbers[0])?;
                let full = match self.collation().filter(|_| self.ir.rules.numbers_by_collation) {
                    Some((order, _)) => format!("Cobol.character({order}, {})", n.big()),
                    None => format!("Cobol.character({})", n.big()),
                };
                return self.with_part(call, Text { code: format!("Cobol.strip({full})"), full, size: 1, is_constant: false, varies: false });
            }
            (TextFunction::Concatenate | TextFunction::Substitute { .. }, _) if call.is_national => {
                return self.no("FUNCTION CONCATENATE or SUBSTITUTE of national characters");
            }
            (TextFunction::Concatenate, all) => {
                let texts = self.all_texts(all)?;
                let full = format!("String.join(\"\", {})", texts.iter().map(|t| t.full.as_str()).collect::<Vec<_>>().join(", "));
                let (size, varies) = (texts.iter().map(|t| t.size).sum(), texts.iter().any(|t| t.varies));
                return self.with_part(call, Text { code: format!("Cobol.strip({full})"), full, size, is_constant: false, varies });
            }
            (TextFunction::Substitute { any_case }, all) => {
                let texts = self.all_texts(all)?;
                // Each character becomes at most the longest of the new ones.
                let longest = texts.iter().skip(2).step_by(2).map(|t| t.size).max().unwrap_or(0).max(1);
                let size = texts[0].size.saturating_mul(longest);
                let fulls: Vec<&str> = texts.iter().map(|t| t.full.as_str()).collect();
                let full = format!("Cobol.substitute({any_case}, {})", fulls.join(", "));
                return self.with_part(call, Text { code: format!("Cobol.strip({full})"), full, size, is_constant: false, varies: true });
            }
            (TextFunction::Hexadecimal | TextFunction::Bits | TextFunction::OfHexadecimal | TextFunction::OfBits, _) if call.is_national => {
                return self.no("a function for hexadecimal digits or bits of national characters");
            }
            (TextFunction::Hexadecimal | TextFunction::Bits | TextFunction::OfHexadecimal | TextFunction::OfBits, all) => {
                let text = self.all_texts(all)?.remove(0);
                let (full, size) = match call.function {
                    TextFunction::Hexadecimal => (format!("Cobol.hexadecimal({})", text.full), text.size * 2),
                    TextFunction::Bits => (format!("Cobol.bits({})", text.full), text.size * 8),
                    TextFunction::OfHexadecimal => (format!("Cobol.ofDigits({}, 2)", text.full), text.size / 2),
                    _ => (format!("Cobol.ofDigits({}, 8)", text.full), text.size / 8),
                };
                return self.with_part(call, Text { code: format!("Cobol.strip({full})"), full, size, is_constant: false, varies: text.varies });
            }
            // [MF] Characters 0 and 1, which have no spaces at the end.
            (TextFunction::Boolean(operator), all) => {
                let texts = self.all_texts(all)?;
                let size = texts.iter().map(|t| t.size).max().unwrap_or(0);
                let full = format!("Cobol.booleans('{}', {}, {})", sign_of(operator), texts[0].full, texts[1].full);
                return self.with_part(call, Text { code: full.clone(), full, size, is_constant: false, varies: texts.iter().any(|t| t.varies) });
            }
            (TextFunction::BooleanOfInteger { zero }, _) => {
                let (value, length) = (self.number(&call.numbers[0])?, self.number(&call.numbers[1])?);
                let known = if let Expression::Number(n) = &call.numbers[1] { n.to_integer() } else { None };
                let refused = match zero {
                    true => "null".into(),
                    false => crate::encoded::quoted_text(&cobaltite_runtime::calls::boolean_of_zero_text(&self.ir.unspecified)),
                };
                let full = format!("Cobol.booleanOfInteger({}, {}, {refused})", value.big(), length.big());
                let size = known.unwrap_or(cobaltite_runtime::calls::MOST_POSITIONS) as usize;
                return self.with_part(call, Text { code: full.clone(), full, size, is_constant: false, varies: known.is_none() });
            }
            (TextFunction::Formatted(_), _) => return self.no("a function which formats a date or a time"),
            (TextFunction::Maximum | TextFunction::Minimum, _) if call.is_national => return self.no("FUNCTION MAX or MIN of national characters"),
            (TextFunction::Maximum | TextFunction::Minimum, all) => {
                let texts = self.all_texts(all)?;
                let size = texts.iter().map(|t| t.size).max().unwrap_or(0);
                let varies = texts.iter().any(|t| t.varies || t.size != size);
                let fulls: Vec<&str> = texts.iter().map(|t| t.full.as_str()).collect();
                let order = self.collation().map_or(String::new(), |(o, _)| format!("{o}, "));
                let full = format!("Cobol.extremeText({order}{}, {})", call.function == TextFunction::Maximum, fulls.join(", "));
                return self.with_part(call, Text { code: format!("Cobol.strip({full})"), full, size, is_constant: false, varies });
            }
            (TextFunction::NativeDigits { digits, truncate, is_little }, all) => {
                let text = self.all_texts(all)?.remove(0);
                let full = format!("Cobol.nativeDigits({}, {digits}, {truncate}, {is_little})", text.full);
                return self.with_part(call, Text { code: format!("Cobol.strip({full})"), full, size: digits as usize, is_constant: false, varies: text.varies });
            }
            (TextFunction::TrimCharacter, all) => {
                let texts = self.all_texts(all)?;
                let full = format!("Cobol.trimCharacter({}, {})", texts[0].full, texts[1].full);
                return self.with_part(call, Text { code: format!("Cobol.strip({full})"), full, size: texts[0].size, is_constant: false, varies: true });
            }
            (TextFunction::ShownNumber | TextFunction::ShownArgument | TextFunction::ShownAbsolute, _) => return self.shown_number(call),
            (TextFunction::AsStored, _) => return self.no("comparing a signed number with characters with NOZWB"),
            (_, [Given::One(argument)]) => argument,
            _ => unreachable!("all others have one argument"),
        };
        let text = self.characters(argument, 1)?;
        let of = |method: &str, text: &str| format!("Cobol.{method}({text})");
        // TRIM has to know its first or last character which is not a space, as
        // `unknown_of_function` of the interpreter checks.
        let trim_name = match argument {
            Operand::Item(p) if self.tracks_unknown() && !call.is_national && call.part.is_none() && matches!(*p.kind, Kind::Text) => Some(crate::encoded::quoted_text(&p.name)),
            _ => None,
        };
        let (code, full, varies) = match call.function {
            TextFunction::CurrentDate
            | TextFunction::WhenCompiled
            | TextFunction::CompiledAt
            | TextFunction::DateRegister { .. }
            | TextFunction::NationalOf
            | TextFunction::DisplayOf
            | TextFunction::ExceptionStatus
            | TextFunction::ExceptionFile
            | TextFunction::ModuleId
            | TextFunction::ModuleCaller
            | TextFunction::ModuleDate
            | TextFunction::ModuleTime
            | TextFunction::ModuleFormatted
            | TextFunction::Character
            | TextFunction::Concatenate
            | TextFunction::Substitute { .. }
            | TextFunction::Hexadecimal
            | TextFunction::Bits
            | TextFunction::OfHexadecimal
            | TextFunction::OfBits
            | TextFunction::Boolean(_)
            | TextFunction::BooleanOfInteger { .. }
            | TextFunction::Formatted(_)
            | TextFunction::Maximum
            | TextFunction::Minimum
            | TextFunction::ShownNumber
            | TextFunction::ShownArgument
            | TextFunction::ShownAbsolute
            | TextFunction::AsStored
            | TextFunction::TrimCharacter
            | TextFunction::NativeDigits { .. } => unreachable!("is done already"),
            TextFunction::UpperCase => (of("upperCase", &text.code), of("upperCase", &text.full), text.varies),
            TextFunction::LowerCase => (of("lowerCase", &text.code), of("lowerCase", &text.full), text.varies),
            TextFunction::Reverse => {
                let full = of("reverse", &text.full);
                (of("strip", &full), full, text.varies)
            }
            // In Java there are no spaces at the end anyway.
            TextFunction::Trim { start: false, .. } => match &trim_name {
                Some(name) => {
                    let code = format!("Cobol.trimEnd({}, {name})", text.code);
                    (code.clone(), code, true)
                }
                None => (text.code.clone(), text.code, true),
            },
            TextFunction::Trim { end: true, .. } => match &trim_name {
                Some(name) => {
                    let code = format!("Cobol.trimBoth({}, {name})", text.code);
                    (code.clone(), code, true)
                }
                None => (of("trimStart", &text.code), of("trimStart", &text.code), true),
            },
            TextFunction::Trim { .. } => match &trim_name {
                Some(name) => (format!("Cobol.trimStart({}, {name})", text.code), format!("Cobol.trimStart({}, {name})", text.full), true),
                None => (of("trimStart", &text.code), of("trimStart", &text.full), true),
            },
        };
        let text = Text { code, full, size: text.size, is_constant: false, varies };
        self.with_part(call, text)
    }

    /// With its reference modification, if it has one.
    fn with_part(&mut self, call: &TextCall, text: Text) -> Result<Text> {
        match &call.part {
            None => Ok(text),
            Some(_) if text.varies => self.no("a part of what a function gives, if its length is not known"),
            Some(part) => self.part_of(part, &text.code, text.size),
        }
    }

    /// The characters of each argument.
    fn all_texts(&mut self, arguments: &[Given<Operand>]) -> Result<Vec<Text>> {
        let mut texts = Vec::new();
        for a in arguments {
            let Given::One(a) = a else { return self.no("the subscript ALL in a function of characters") };
            texts.push(self.characters(a, 1)?);
        }
        Ok(texts)
    }

    /// How DISPLAY shows what a function of numbers gives, by the rules of GnuCOBOL, as the interpreter does.
    fn shown_number(&mut self, call: &TextCall) -> Result<Text> {
        let shown = |code: String| Text { code: code.clone(), full: code, size: SIZE_OF_SHOWN, is_constant: false, varies: true };
        if call.part.is_some() {
            return self.no("a part of what a function gives, if its length is not known");
        }
        let readable = style(&self.ir.rules) == Style::Readable;
        let number = call.numbers.first();
        if call.function == TextFunction::ShownNumber {
            let number = number.expect("has a number");
            if is_random(number) && matches!(number, Expression::Function(_)) {
                if style(&self.ir.rules).follows_micro_focus() {
                    return self.no("DISPLAY of FUNCTION RANDOM by the rules of Micro Focus");
                }
                return Ok(shown(format!("Cobol.show(Cobol.toDouble({}))", self.exact(number)?)));
            }
            let digits = match number {
                Expression::Function(f) if f.function == NumberFunction::DateOfInteger => Some(8),
                Expression::Function(f) if f.function == NumberFunction::DayOfInteger => Some(7),
                _ => None,
            };
            let value = self.exact(number)?;
            return Ok(shown(match digits {
                Some(digits) => format!("Cobol.shownDigits({value}, {digits})"),
                None => format!("Cobol.shownComputed({value}, {readable})"),
            }));
        }
        Ok(shown(match number {
            // It is one of them if there is not an even number, the first which is the same.
            Some(Expression::Function(f)) if f.function == NumberFunction::Median => {
                // The interpreter computes them twice, with the same random numbers.
                if f.numbers.iter().any(|n| matches!(n, Given::One(e) if is_random(e))) {
                    return self.no("DISPLAY of FUNCTION MEDIAN of FUNCTION RANDOM");
                }
                let texts = self.shown_arguments(&call.arguments)?;
                let numbers = match self.every_argument(&f.numbers)? {
                    Some((array, _, _)) => array,
                    None => {
                        let mut all = Vec::new();
                        for n in &f.numbers {
                            let Given::One(e) = n else { unreachable!("has no subscript ALL") };
                            all.push(self.exact(e)?);
                        }
                        format!("new BigDecimal[] {{{}}}", all.join(", "))
                    }
                };
                format!("Functions.shownMedian({numbers}, {texts}, {readable})")
            }
            // The interpreter finds which one first, and then computes them again from the same random numbers.
            Some(place) if is_random(place) => {
                let (index, texts) = (self.index_once(place)?, self.shown_arguments(&call.arguments)?);
                format!("Functions.pickedAgain(() -> {index}, () -> {texts})")
            }
            Some(place) => format!("{}[{}]", self.shown_arguments(&call.arguments)?, self.index(place)?),
            None => {
                let [Given::One(a)] = &call.arguments[..] else { unreachable!("ABS has one argument") };
                let is_floating = matches!(a, Operand::Item(p) if p.is_float());
                format!("Cobol.shownAbsolute({}, {is_floating})", self.displayed(a)?)
            }
        }))
    }

    fn current_date(&mut self, call: &TextCall, method: &str) -> Result<Text> {
        let now = |pattern: &str, size: usize| Text::known(format!("Cobol.{method}(\"{pattern}\")"), size);
        let Some(part) = &call.part else { return Ok(now(NOW, SIZE_OF_NOW)) };
        // Mostly it is only the date or the time.
        if let (Some(start), Some(length)) = (literal(&part.start), part.length.as_ref().and_then(literal)) {
            let (start, end) = (start - 1, start - 1 + length);
            if ENDS.contains(&start) && ENDS.contains(&end) && start < end {
                return Ok(now(&NOW[start as usize..end as usize], length as usize));
            }
        }
        self.part_of(part, &now(NOW, SIZE_OF_NOW).code, SIZE_OF_NOW)
    }

    /// A function which gives a number.
    pub fn number_function(&mut self, call: &NumberCall) -> Result<Num> {
        // Only the sum around it may wrap around.
        let wraps = std::mem::take(&mut self.wraps);
        let number = match &call.text {
            Some(text) => self.number_of_text(call, text),
            None => self.number_of_numbers(call),
        };
        self.wraps = wraps;
        number
    }

    fn number_of_text(&mut self, call: &NumberCall, text: &Operand) -> Result<Num> {
        let text = self.characters(text, 1)?;
        Ok(match call.function {
            NumberFunction::NationalLength => return self.no("the length of national characters"),
            NumberFunction::Length if text.varies => {
                Num::new(format!("{}.length()", text.full), PRIMARY, Type::Int, text.size as u128, 0, false)
            }
            NumberFunction::Length => Num::literal(Decimal::new(text.size as i128, 0)),
            NumberFunction::Ord
                if text.varies
                    || text.size != 1
                        && self.ir.unused_half != cobaltite_runtime::UnusedHalf::LeftOut =>
            {
                return self.no("FUNCTION ORD of something which is not always one character");
            }
            NumberFunction::Ord => match self.collation().filter(|_| self.ir.rules.numbers_by_collation) {
                // [MF] NATIVE"EBCDIC": UDI084 for one without a place.
                Some((order, _)) if self.has_native_order() => Num::new(format!("{order}.ord({}.charAt(0))", text.full), PRIMARY, Type::Int, 256, 0, false),
                Some((order, _)) => Num::new(format!("{order}.position({}.charAt(0)) + 1", text.full), ADDITIVE, Type::Int, 256, 0, false),
                None => Num::new(format!("{}.charAt(0) + 1", text.full), ADDITIVE, Type::Int, 256, 0, false),
            },
            NumberFunction::Numval { comma } => {
                let comma = self.numval_suffix(comma);
                let code = match &call.texts[..] {
                    [Given::One(sign)] => {
                        let sign = self.characters(sign, 1)?;
                        // By the rules of IBM spaces around it are an error; others leave them out.
                        let sign = if !self.ir.rules.is_limited() { format!("{}.trim()", sign.code) } else { sign.full };
                        format!("Cobol.numvalC{comma}({}, {sign})", text.code)
                    }
                    _ => format!("Cobol.numval{comma}({})", text.code),
                };
                // It has at most 18 digits, and all of them can be decimals.
                let max = power(text.size.min(18) as u32 + 18);
                Num::new(code, PRIMARY, Type::Big, max, 18, true)
            }
            NumberFunction::NumvalError { .. } => return self.no("FUNCTION TEST-NUMVAL"),
            NumberFunction::NumvalFloat { comma } if self.keeps_digits() => {
                let comma = self.numval_suffix(comma);
                of_floating(format!("Functions.numvalF{comma}({}, {DIGITS_OF_NUMVAL_F}, {})", text.code, signs_of_numval_f(&self.ir.rules)))
            }
            NumberFunction::NumvalFloat { .. } => return self.no("FUNCTION NUMVAL-F"),
            NumberFunction::NumvalFloatError { .. } => return self.no("FUNCTION TEST-NUMVAL-F"),
            // [MF] More than 63 positions are no long.
            NumberFunction::OfBoolean => {
                let max = 1u128.checked_shl(text.size as u32).map_or(u128::MAX, |n| n - 1);
                let (method, kind) = if text.size < 64 { ("integerOfBoolean", Type::Long) } else { ("bigOfBoolean", Type::Big) };
                Num::new(format!("Cobol.{method}({})", text.full), PRIMARY, kind, max, 0, false)
            }
            NumberFunction::StoredLength => return self.no("FUNCTION STORED-CHAR-LENGTH"),
            NumberFunction::IntegerOfFormatted(_) | NumberFunction::SecondsOfFormatted(_) | NumberFunction::FormattedError(_) => {
                return self.no("a function which reads a formatted date or time");
            }
            _ => unreachable!("has no text"),
        })
    }

    fn number_of_numbers(&mut self, call: &NumberCall) -> Result<Num> {
        if self.keeps_digits() {
            if let Some(number) = self.approximated(call)? {
                return Ok(number);
            }
        }
        if let Some(number) = self.of_integers(call)? {
            return Ok(number);
        }
        if let Some(name) = not_translated(call.function) {
            return self.no(&format!("FUNCTION {name}"));
        }
        if !call.texts.is_empty() && call.texts_are_national() {
            return self.no("FUNCTION ORD-MAX or ORD-MIN of national characters");
        }
        if !call.texts.is_empty() {
            let texts = self.all_texts(&call.texts)?;
            let fulls: Vec<&str> = texts.iter().map(|t| t.full.as_str()).collect();
            let order = self.collation().map_or(String::new(), |(o, _)| format!("{o}, "));
            let code = format!("Cobol.placeOfText({order}{}, {})", call.function == NumberFunction::PlaceOfMaximum, fulls.join(", "));
            return Ok(Num::new(code, PRIMARY, Type::Int, texts.len() as u128, 0, false));
        }
        if let Some(every) = self.every_argument(&call.numbers)? {
            return self.of_every(call, every);
        }
        let mut all = Vec::new();
        for n in &call.numbers {
            match n {
                Given::One(e) => all.push(self.number(e)?),
                Given::Every(_) => return self.no("the subscript ALL"),
            }
        }
        let steps = self.limited_steps(call);
        let cuts = self.ir.rules.cuts_digits();
        // [MF] A size error ends the program, except with ON SIZE ERROR.
        if let Some((before, _)) = steps.filter(|_| !cuts && self.ir.rules.ignores_division_by_zero() && !self.is_checked) {
            let name = function_name(call.function);
            return self.no(format!("{name} of a binary item whose bytes hold more than its PICTURE, which can have more than {before} digits before the point, without ON SIZE ERROR"));
        }
        let first = all[0].clone();
        let decimals = all.iter().map(|n| n.scale).max().unwrap_or(0);
        // The result of a function in floating point can be of any size.
        let has_any_size = call.numbers.iter().any(|n| matches!(n, Given::One(e) if self.has_hexadecimal_parts(e)));
        if has_any_size && matches!(call.function, NumberFunction::Modulo | NumberFunction::Remainder) {
            return self.no("FUNCTION MOD or REM of a function in floating point");
        }
        let within = |n: Num| match steps {
            Some((before, most)) if cuts => carried(n, before, most),
            Some((before, _)) => limited(Num::new(n.big(), PRIMARY, Type::Big, n.max, n.scale, n.can_be_negative), before),
            None if has_any_size && !cuts => limited(n, MAX_DIGITS - call.form.decimals.min(MAX_DIGITS)),
            None => n,
        };
        let bigs = || all.iter().map(Num::big).collect::<Vec<_>>().join(", ");
        let integer = |code: String, max: u128| Num::new(code, PRIMARY, Type::Int, max, 0, false);
        // A date can be in a number with more digits.
        let date = |method: &str| {
            let n = if first.kind == Type::Big { format!("{}.longValueExact()", first.big()) } else { first.code.clone() };
            integer(format!("Cobol.{method}({n})"), power(call.form.integer) - 1)
        };
        Ok(match call.function {
            NumberFunction::Absolute => {
                let n = first.clone().widened();
                match n.kind {
                    Type::Big => Num::new(format!("{}.abs()", n.big()), PRIMARY, Type::Big, n.max, n.scale, false),
                    _ => Num::new(format!("Math.abs({})", n.code), PRIMARY, n.kind, n.max, 0, false),
                }
            }
            NumberFunction::Integer if first.scale > 0 => {
                let code = format!("{}.setScale(0, RoundingMode.FLOOR)", first.big());
                Num::new(code, PRIMARY, Type::Big, without(first.max, first.scale).saturating_add(1), 0, first.can_be_negative)
            }
            NumberFunction::Integer | NumberFunction::IntegerPart => first.with_scale(0, false),
            NumberFunction::Modulo if decimals > 0 => return self.no("FUNCTION MOD of a number with decimals"),
            NumberFunction::Modulo => {
                let second = &all[1];
                let negative = first.can_be_negative || second.can_be_negative;
                let (kind, code) = match first.kind.max(second.kind) {
                    Type::Big => (Type::Big, format!("Cobol.modulo({}, {})", first.big(), second.big())),
                    _ => (second.kind, format!("Math.floorMod({}, {})", first.code, second.code)),
                };
                Num::new(code, PRIMARY, kind, second.max, 0, negative)
            }
            NumberFunction::Remainder => {
                let second = &all[1];
                let max = first.max_at(decimals).min(second.max_at(decimals));
                let (precedence, code) = match first.kind.max(second.kind) {
                    Type::Big => (PRIMARY, format!("{}.remainder({})", first.big(), second.big())),
                    _ => {
                        let code = format!("{} % {}", first.at(MULTIPLICATIVE), second.at(MULTIPLICATIVE + 1));
                        (MULTIPLICATIVE, code)
                    }
                };
                Num::new(code, precedence, first.kind.max(second.kind), max, decimals, first.can_be_negative)
            }
            // [MF] B-AND and the like (HRLHLPDF603S002). A method where an operand can be below zero, or has no type of Java.
            NumberFunction::Bits(operator) => {
                let second = &all[1];
                let room = all.get(2).map(|room| room.whole);
                let max = operator.largest(first.whole, second.whole).min(room.unwrap_or(u128::MAX));
                let sign = sign_of(operator);
                let is_plain = |n: &Num| n.kind < Type::Big && n.scale == 0 && !n.can_be_negative;
                if room.is_none() && is_plain(&first) && is_plain(second) {
                    let code = format!("({} {sign} {})", first.at(ADDITIVE), second.at(ADDITIVE));
                    return Ok(Num::new(code, PRIMARY, first.kind.max(second.kind), max, 0, false));
                }
                let negative = crate::encoded::quoted_text(&cobaltite_runtime::calls::negative_bits_text(&self.ir.unspecified));
                let size = room.map_or(String::new(), |room| {
                    let beyond = crate::encoded::quoted_text(&cobaltite_runtime::calls::bits_beyond_text(&self.ir.unspecified));
                    format!(", {}, {beyond}", 128 - room.leading_zeros())
                });
                Num::new(format!("Cobol.bits('{sign}', {}, {}, {negative}{size})", first.big(), second.big()), PRIMARY, Type::Big, max, 0, false)
            }
            // It is in fixed point here; in floating point see `hexadecimal_function`.
            NumberFunction::Position(rule) => {
                let text = self.position_text(rule);
                let max = without(first.max, first.scale).saturating_add(1);
                // The error shows it with the digits which it has.
                let value = match call.numbers.first() {
                    Some(Given::One(e)) if self.keeps_digits() => self.exact(e)?,
                    _ => first.big(),
                };
                Num::new(format!("Cobol.position({value}, {}, {text})", rule == PositionRule::Nearest), PRIMARY, Type::Big, max, 0, first.can_be_negative)
            }
            NumberFunction::Maximum => extreme("max", &all),
            NumberFunction::Minimum => extreme("min", &all),
            NumberFunction::Sum => {
                let add = |a: Num, b: Num| within(self.computed(Operator::Add, a, b, decimals));
                all.into_iter().reduce(add).expect("at least one")
            }
            NumberFunction::Range => {
                within(self.computed(Operator::Subtract, extreme("max", &all), extreme("min", &all), decimals))
            }
            NumberFunction::PlaceOfMaximum => integer(format!("Cobol.placeOfMaximum({})", bigs()), all.len() as u128),
            NumberFunction::PlaceOfMinimum => integer(format!("Cobol.placeOfMinimum({})", bigs()), all.len() as u128),
            NumberFunction::Factorial => Num { kind: Type::Big, ..date("factorial") },
            NumberFunction::IntegerOfDate => date("integerOfDate"),
            NumberFunction::DateOfInteger => date("dateOfInteger"),
            NumberFunction::IntegerOfDay => date("integerOfDay"),
            NumberFunction::DayOfInteger => date("dayOfInteger"),
            _ => unreachable!("these have a text, or are not translated"),
        })
    }
}

impl Translator<'_> {
    /// The end of the name of the methods which read a text for NUMVAL, NUMVAL-C and NUMVAL-F (`run.numval-comma`).
    pub(crate) fn numval_suffix(&self, comma: bool) -> &'static str {
        match (comma, self.ir.rules.numval_comma) {
            (false, _) => "",
            (true, NumvalComma::ExchangedAndPassedOver) => "CommaOnly",
            (true, _) => "Comma",
        }
    }

    /// The text of the error for a position which is no integer, as a literal of Java.
    pub(crate) fn position_text(&self, rule: PositionRule) -> String {
        crate::encoded::quoted_text(&cobaltite_runtime::calls::position_text(rule, &self.ir.unspecified))
    }

    /// For SUM and RANGE of a binary item whose bytes hold more than its PICTURE, or of a function in floating point: the
    /// digits before the point which each step has room for, and all of its digits, if one can have more. The PICTUREs
    /// keep below that.
    fn limited_steps(&self, call: &NumberCall) -> Option<(u32, u32)> {
        if !matches!(call.function, NumberFunction::Sum | NumberFunction::Range) {
            return None;
        }
        let most = self.ir.rules.most_digits()?;
        let before = most - call.form.decimals.min(most);
        // [MF] There the sum of a function in floating point has a limit of its own, see `within`.
        let is_filled = || call.numbers.iter().any(|n| matches!(n, Given::One(e) if self.has_filled(e)));
        let can_have_more = (self.ir.rules.cuts_digits() || is_filled()) && self.function_bound(call, self.value_bound()).is_none_or(|b| b > power(before));
        can_have_more.then_some((before, most))
    }

    /// [MF] Whether there is such a function in it, which finds a size error while it computes.
    pub(crate) fn has_limited_steps(&self, e: &Expression) -> bool {
        !self.ir.rules.cuts_digits() && has_function(e, &|f: &NumberCall| self.limited_steps(f).is_some())
    }

    /// SIGN, FRACTION-PART, SECONDS-PAST-MIDNIGHT and those of dates which take integers, as
    /// `cobaltite_runtime::calls::number_function` computes them. Nothing for others.
    fn of_integers(&mut self, call: &NumberCall) -> Result<Option<Num>> {
        let function = call.function;
        if !matches!(
            function,
            NumberFunction::Sign | NumberFunction::FractionPart | NumberFunction::Seconds | NumberFunction::DateError | NumberFunction::DayError | NumberFunction::FullYear { .. }
        ) {
            return Ok(None);
        }
        let mut all = Vec::new();
        for n in &call.numbers {
            let Given::One(e) = n else { return self.no("the subscript ALL") };
            all.push(self.number(e)?);
        }
        let int = |code: String, max: u128, negative: bool| Some(Num::new(code, PRIMARY, Type::Int, max, 0, negative));
        let bigs = || all.iter().map(Num::big).collect::<Vec<_>>().join(", ");
        Ok(match function {
            // GnuCOBOL gives whole seconds.
            NumberFunction::Seconds if self.ir.rules.is_limited() => {
                Some(Num::new("Cobol.secondsPastMidnight()".into(), PRIMARY, Type::Big, 86_399_99, 2, false))
            }
            NumberFunction::Seconds => int("Cobol.secondsPastMidnight().intValue()".into(), 86_399, false),
            NumberFunction::Sign => {
                let code = match all[0].kind {
                    Type::Big => format!("{}.signum()", all[0].big()),
                    Type::Long => format!("Long.signum({})", all[0].code),
                    Type::Int => format!("Integer.signum({})", all[0].code),
                };
                int(code, 1, true)
            }
            NumberFunction::FractionPart => {
                let first = &all[0];
                let max = first.max.min(power(first.scale) - 1);
                Some(Num::new(format!("Cobol.fractionPart({})", first.big()), PRIMARY, Type::Big, max, first.scale, first.can_be_negative))
            }
            NumberFunction::DateError => int(format!("Cobol.dateError({})", bigs()), 3, false),
            NumberFunction::DayError => int(format!("Cobol.dayError({})", bigs()), 2, false),
            NumberFunction::FullYear { rest } => int(format!("Cobol.fullYear({rest}, {})", bigs()), 9999 * rest as u128 + rest as u128 - 1, false),
            _ => unreachable!("is one of those above"),
        })
    }

    /// All occurrences of an item with the subscript ALL, as a `Stream<BigDecimal>` of the values
    /// which COBOL computes with, in the order of COBOL: the last table goes on first. With the number
    /// of one of them, and how many there can be.
    fn every(&mut self, every: &Every) -> Result<(String, Num, u128)> {
        let p = &every.place;
        let at: Vec<String> = every.tables.iter().map(|_| self.method.names.add("i")).collect();
        let path = self.every_path(every, &at)?;
        let (one, value) = match floating_of(p) {
            Some(_) => {
                let code = format!("Cobol.exact({path})");
                (of_floating(code.clone()), code)
            }
            None => {
                let (n, kind, max) = self.type_of(p)?;
                let one = Num::new(path, PRIMARY, kind, max, n.scale as u32, n.signed);
                let value = if kind < Type::Big && n.scale == 0 { one.big() } else { format!("{}.setScale({})", one.big(), n.scale) };
                (one, value)
            }
        };
        let (code, count) = self.each(every, &at, value)?;
        Ok((code, one, count))
    }

    /// The same as a `Stream<HexFloat>`, for a function which IBM computes in floating point. With
    /// how many there can be.
    pub(crate) fn every_hexadecimal(&mut self, every: &Every) -> Result<(String, u128)> {
        let p = &every.place;
        let at: Vec<String> = every.tables.iter().map(|_| self.method.names.add("i")).collect();
        let path = self.every_path(every, &at)?;
        let value = match floating_of(p) {
            Some(_) => path,
            None => format!("HexFloat.of({path})"),
        };
        self.each(every, &at, value)
    }

    /// A `Stream` of what `code` gives for each occurrence, where `at` has the index of each table
    /// with ALL. With how many there can be.
    fn each(&mut self, every: &Every, at: &[String], mut code: String) -> Result<(String, u128)> {
        let mut count = 1u128;
        for (k, t) in every.tables.iter().enumerate().rev() {
            let n = self.number(&t.count)?;
            let range = format!("java.util.stream.IntStream.range(0, Functions.occurrences({}, {}, {}, {}, \"{}\"))", n.code, t.least, t.max, crate::texts::point_of_count(t.is_point, t.least), every.place.name);
            code = match k + 1 == every.tables.len() {
                true => format!("{range}.mapToObj({} -> {code})", at[k]),
                false => format!("{range}.boxed().flatMap({} -> {code})", at[k]),
            };
            count = count.saturating_mul(t.max as u128);
        }
        Ok((code, count))
    }

    /// What DISPLAY shows of each argument, as a `String[]`, also of each one which the subscript
    /// ALL stands for.
    fn shown_arguments(&mut self, arguments: &[Given<Operand>]) -> Result<String> {
        let mut texts = Vec::new();
        for a in arguments {
            match a {
                Given::One(a) => texts.push(self.displayed(a)?),
                Given::Every(_) => texts.push(String::new()),
            }
        }
        if arguments.iter().all(|a| matches!(a, Given::One(_))) {
            return Ok(format!("new String[] {{{}}}", texts.join(", ")));
        }
        let mut parts = Vec::new();
        for (a, text) in arguments.iter().zip(texts) {
            let Given::Every(every) = a else {
                parts.push(format!("java.util.stream.Stream.of({text})"));
                continue;
            };
            let p = &every.place;
            let Some(item) = p.item.filter(|_| number_of(p).is_some() || p.is_float()) else {
                return self.no(format!("DISPLAY of a function with {}(ALL), which is not a number", p.name));
            };
            let at: Vec<String> = every.tables.iter().map(|_| self.method.names.add("i")).collect();
            let path = self.every_path(every, &at)?;
            // It is shown as the item is, at that occurrence.
            let before = self.occurrence.replace((item, path));
            let shown = self.displayed(&Operand::Item(p.clone()));
            self.occurrence = before;
            parts.push(self.each(every, &at, shown?)?.0);
        }
        let joined = parts.into_iter().reduce(|a, b| format!("java.util.stream.Stream.concat({a}, {b})")).expect("at least one");
        Ok(format!("{joined}.toArray(String[]::new)"))
    }

    /// The arguments of a function as a `BigDecimal[]` with the values which COBOL computes with, if
    /// one has the subscript ALL. With the number for each, and how many values there can be.
    pub fn every_argument(&mut self, numbers: &[Given<Expression>]) -> Result<Option<(String, Vec<Num>, u128)>> {
        if !numbers.iter().any(|n| matches!(n, Given::Every(_))) {
            return Ok(None);
        }
        let (is_exact, is_limited) = (self.ir.rules.is_exact(), self.ir.rules.is_limited());
        let (mut parts, mut all, mut count) = (Vec::new(), Vec::new(), 0u128);
        for n in numbers {
            match n {
                // Others compute it with the digits of each step, which is not translated.
                Given::One(e) if !is_exact && !is_limited && !is_given(e) => {
                    return self.no("the subscript ALL with an argument which is computed, except by the rules of GnuCOBOL and IBM");
                }
                // For IBM a function with one in floating point is computed in floating point.
                Given::Every(every) if !is_exact && floating_of(&every.place).is_some() => {
                    return self.no(format!("the subscript ALL for {}, which is in floating point, except by the rules of GnuCOBOL", every.place.name));
                }
                Given::One(e) => {
                    let number = self.number(e)?;
                    // By the rules of IBM each argument is computed as it would be anywhere else, as the
                    // interpreter does, with the digits of each step.
                    let value = if is_exact { self.exact(e)? } else { number.big() };
                    parts.push(format!("java.util.stream.Stream.of({value})"));
                    all.push(number);
                    count = count.saturating_add(1);
                }
                Given::Every(every) => {
                    let (code, one, n) = self.every(every)?;
                    parts.push(code);
                    all.push(one);
                    count = count.saturating_add(n);
                }
            }
        }
        let joined = parts.into_iter().reduce(|a, b| format!("java.util.stream.Stream.concat({a}, {b})")).expect("at least one");
        Ok(Some((format!("{joined}.toArray(BigDecimal[]::new)"), all, count)))
    }

    /// A function of several numbers, of which some are those of a table.
    fn of_every(&mut self, call: &NumberCall, (array, all, count): (String, Vec<Num>, u128)) -> Result<Num> {
        let decimals = all.iter().map(|n| n.scale).max().unwrap_or(0);
        let largest = all.iter().map(|n| n.max_at(decimals)).max().unwrap_or(0);
        let negative = all.iter().any(|n| n.can_be_negative);
        let big = |method: &str, max: u128, negative: bool| Num::new(format!("Functions.{method}({array})"), PRIMARY, Type::Big, max, decimals, negative);
        let integer = |method: &str| Num::new(format!("Cobol.{method}({array})"), PRIMARY, Type::Int, count, 0, false);
        // Except for GnuCOBOL each step of a sum has no more digits than the compiler computes with,
        // before the point those which the decimals leave, as in the interpreter.
        let most = self.ir.rules.most_digits().unwrap_or(MAX_DIGITS);
        let before = most - call.form.decimals.min(most);
        let limit = 10u128.checked_pow(before + decimals).unwrap_or(u128::MAX);
        let can_be_too_large = |max: u128| !self.keeps_digits() && max >= limit;
        // Micro Focus cuts off what has more than 40 digits, in each step of a sum.
        let sums = matches!(call.function, NumberFunction::Sum | NumberFunction::Range);
        if self.is_forty() && sums && largest.saturating_mul(count.max(2)) >= 10u128.pow(38) {
            return self.no(format!("{} with the subscript ALL, which can have more than 40 digits", function_name(call.function)));
        }
        let limits = match call.function {
            NumberFunction::Sum => can_be_too_large(largest.saturating_mul(count)),
            NumberFunction::Range => can_be_too_large(largest.saturating_mul(2)),
            _ => false,
        };
        // [MF] That is a size error, which ends the program, except with ON SIZE ERROR.
        let cuts = self.ir.rules.cuts_digits();
        if limits && !cuts && self.ir.rules.ignores_division_by_zero() && !self.is_checked {
            return self.no(format!("{} with the subscript ALL, which can have more than {most} digits, without ON SIZE ERROR", function_name(call.function)));
        }
        let largest_of = |max: u128| if limits { max.min(limit - 1) } else { max };
        Ok(match call.function {
            NumberFunction::Sum if limits => {
                let code = if cuts { format!("HexFloat.carriedSum({before}, {most}, {array})") } else { format!("HexFloat.limitedSum({before}, {array})") };
                Num::new(code, PRIMARY, Type::Big, largest_of(largest.saturating_mul(count)), decimals, negative)
            }
            NumberFunction::Sum => big("sum", largest.saturating_mul(count), negative),
            NumberFunction::Maximum => big("maximum", largest, negative),
            NumberFunction::Minimum => big("minimum", largest, negative),
            NumberFunction::Range if limits => {
                let code = if cuts { format!("HexFloat.carried(Functions.range({array}), {before}, {most})") } else { format!("HexFloat.limited(Functions.range({array}), {before})") };
                Num::new(code, PRIMARY, Type::Big, largest_of(largest.saturating_mul(2)), decimals, false)
            }
            NumberFunction::Range => big("range", largest.saturating_mul(2), false),
            NumberFunction::PlaceOfMaximum => integer("placeOfMaximum"),
            NumberFunction::PlaceOfMinimum => integer("placeOfMinimum"),
            other => return self.no(format!("the subscript ALL in {}", function_name(other))),
        })
    }
}

/// How a function is written, for messages.
fn function_name(function: NumberFunction) -> String {
    match function {
        NumberFunction::Annuity => "FUNCTION ANNUITY".into(),
        NumberFunction::PresentValue => "FUNCTION PRESENT-VALUE".into(),
        other => not_translated(other).map_or_else(|| format!("FUNCTION {other:?}").to_uppercase(), |n| format!("FUNCTION {n}")),
    }
}

impl Translator<'_> {
    /// One which has no exact result, or RANDOM, by the rules of GnuCOBOL, and with the register of 40 digits and
    /// a result of 39 digits for Micro Focus (HRLHLHCLANU038, pzm1742953020927). Nothing for others.
    fn approximated(&mut self, call: &NumberCall) -> Result<Option<Num>> {
        let is_forty = self.is_forty();
        let (mut method, needs_decimals) = match call.function {
            NumberFunction::Elementary(e) => (elementary(e), false),
            NumberFunction::Pi => ("pi", false),
            NumberFunction::Random => ("random", false),
            NumberFunction::Mean => (if is_forty { "mfMean" } else { "mean" }, true),
            NumberFunction::Median => (if is_forty { "mfMedian" } else { "median" }, true),
            NumberFunction::Midrange => (if is_forty { "mfMidrange" } else { "midrange" }, true),
            NumberFunction::Variance => (if is_forty { "mfVariance" } else { "variance" }, true),
            NumberFunction::StandardDeviation => (if is_forty { "mfStandardDeviation" } else { "standardDeviation" }, true),
            NumberFunction::Annuity => (if is_forty { "mfAnnuity" } else { "annuity" }, true),
            NumberFunction::PresentValue => (if is_forty { "mfPresentValue" } else { "presentValue" }, true),
            _ => return Ok(None),
        };
        let (mut all, mut codes) = (Vec::new(), Vec::new());
        if let Some((array, numbers, _)) = self.every_argument(&call.numbers)? {
            if !needs_decimals || call.function == NumberFunction::Annuity {
                return self.no(format!("the subscript ALL in {}", function_name(call.function)));
            }
            (all, codes) = (numbers, vec![array]);
            // The first one is the rate.
            if call.function == NumberFunction::PresentValue {
                method = if is_forty { "mfPresentValueOfAll" } else { "presentValueOfAll" };
            }
        }
        let given = if codes.is_empty() { &call.numbers[..] } else { &[] };
        for n in given {
            let Given::One(e) = n else { return self.no("the subscript ALL") };
            let n = self.number(e)?;
            codes.push(if needs_decimals { self.exact(e)? } else { n.argument() });
            all.push(n);
        }
        let code = format!("Functions.{method}({})", codes.join(", "));
        // The elementary functions are computed exactly and cut to the register of 40 digits.
        let code = if is_forty && matches!(call.function, NumberFunction::Elementary(_) | NumberFunction::Pi) {
            format!("Cobol.forty({code})")
        } else {
            code
        };
        // A numeric function result of ARITHMETIC"MF" is cut to 39 digits (HRLHLHCLANU038, pzm1742953020927),
        // RANDOM too (its 15 decimals do not change).
        let code = if is_forty && call.function.is_approximate_decimal() { format!("Cobol.thirtyNine({code})") } else { code };
        if call.function == NumberFunction::Random {
            return Ok(Some(Num::new(code, PRIMARY, Type::Big, power(RANDOM_DECIMALS) - 1, RANDOM_DECIMALS, false)));
        }
        let largest = all.iter().map(|n| n.whole).max().unwrap_or(0);
        // No result is larger than this.
        let whole = match call.function {
            NumberFunction::Elementary(e) => match e {
                Elementary::SquareRoot => largest.isqrt().saturating_add(1),
                Elementary::Sine | Elementary::Cosine => 1,
                Elementary::ArcSine | Elementary::ArcCosine | Elementary::ArcTangent => 4,
                // That of the longest number which there is room for.
                Elementary::Logarithm | Elementary::DecimalLogarithm => power(10),
                Elementary::Exponential | Elementary::PowerOfTen | Elementary::Tangent => u128::MAX,
            },
            NumberFunction::Pi => 4,
            NumberFunction::Mean | NumberFunction::Median | NumberFunction::Midrange => largest,
            NumberFunction::StandardDeviation => largest.saturating_mul(2).saturating_add(1),
            NumberFunction::Variance => largest.saturating_mul(2).saturating_add(1).saturating_pow(2),
            NumberFunction::Annuity => all[0].whole.saturating_add(2),
            _ => u128::MAX,
        };
        let mut number = of_floating(code).within(whole);
        number.can_be_negative = match call.function {
            NumberFunction::Elementary(e) => {
                !matches!(e, Elementary::SquareRoot | Elementary::Exponential | Elementary::PowerOfTen | Elementary::ArcCosine)
            }
            NumberFunction::Mean | NumberFunction::Median | NumberFunction::Midrange => all.iter().any(|n| n.can_be_negative),
            NumberFunction::PresentValue => true,
            _ => false,
        };
        Ok(Some(number))
    }
}

/// The method for it in Java.
pub(crate) fn elementary(function: Elementary) -> &'static str {
    match function {
        Elementary::SquareRoot => "sqrt",
        Elementary::Exponential => "exp",
        Elementary::PowerOfTen => "exp10",
        Elementary::Logarithm => "log",
        Elementary::DecimalLogarithm => "log10",
        Elementary::Sine => "sin",
        Elementary::Cosine => "cos",
        Elementary::Tangent => "tan",
        Elementary::ArcSine => "asin",
        Elementary::ArcCosine => "acos",
        Elementary::ArcTangent => "atan",
    }
}

/// Whether it is to be evaluated only once, at its place: as it can end the program with
/// an error, takes long, or gives another result each time.
pub(crate) fn has_function_to_call_once(e: &Expression) -> bool {
    let is_it = |f: &NumberCall| match f.function {
        NumberFunction::Modulo | NumberFunction::Remainder => !matches!(&f.numbers[1], Given::One(e) if is_not_zero(e)),
        // What is computed can be below zero.
        NumberFunction::Bits(_) => f.numbers.iter().any(|n| matches!(n, Given::One(Expression::Binary { .. }))),
        NumberFunction::Numval { .. }
        | NumberFunction::Factorial
        | NumberFunction::IntegerOfDate
        | NumberFunction::DateOfInteger
        | NumberFunction::IntegerOfDay
        | NumberFunction::DayOfInteger
        | NumberFunction::FullYear { .. }
        | NumberFunction::DateError
        | NumberFunction::DayError => true,
        NumberFunction::Random | NumberFunction::Seconds => true,
        other => is_approximated(other),
    };
    has_function(e, &is_it)
}

/// The last arguments of `numvalF`: whether the sign can come after the number, and whether an exponent has to have one.
pub(crate) fn signs_of_numval_f(rules: &cobaltite_ir::Rules) -> &'static str {
    match rules.numval_f_sign {
        NumvalFSign::Before => "false, false",
        NumvalFSign::BeforeAndInExponent => "false, true",
        NumvalFSign::BeforeOrAfter => "true, false",
    }
}

/// Whether it has no exact result, so that it can have any number of decimals.
pub(crate) fn is_approximated(function: NumberFunction) -> bool {
    use NumberFunction::*;
    matches!(
        function,
        Elementary(_) | Pi | Mean | Median | Midrange | Variance | StandardDeviation | Annuity | PresentValue | NumvalFloat { .. }
    )
}

/// Whether RANDOM is in it.
pub(crate) fn is_random(e: &Expression) -> bool {
    has_function(e, &|f| f.function == NumberFunction::Random)
}

fn has_function(e: &Expression, is_it: &impl Fn(&NumberCall) -> bool) -> bool {
    match e {
        Expression::Function(f) => is_it(f) || f.numbers.iter().any(|n| matches!(n, Given::One(e) if has_function(e, is_it))),
        Expression::Negate(e) => has_function(e, is_it),
        Expression::Binary { left, right, .. } => has_function(left, is_it) || has_function(right, is_it),
        _ => false,
    }
}

/// The name of a function of numbers for which there is no Java yet.
fn not_translated(function: NumberFunction) -> Option<&'static str> {
    Some(match function {
        NumberFunction::DateError => "TEST-DATE-YYYYMMDD",
        NumberFunction::DayError => "TEST-DAY-YYYYDDD",
        NumberFunction::FullYear { rest: 1 } => "YEAR-TO-YYYY",
        NumberFunction::FullYear { rest: 1000 } => "DAY-TO-YYYYDDD",
        NumberFunction::FullYear { .. } => "DATE-TO-YYYYMMDD",
        NumberFunction::Sign => "SIGN",
        NumberFunction::FractionPart => "FRACTION-PART",
        NumberFunction::Elementary(e) => match e {
            Elementary::SquareRoot => "SQRT",
            Elementary::Exponential => "EXP",
            Elementary::PowerOfTen => "EXP10",
            Elementary::Logarithm => "LOG",
            Elementary::DecimalLogarithm => "LOG10",
            Elementary::Sine => "SIN",
            Elementary::Cosine => "COS",
            Elementary::Tangent => "TAN",
            Elementary::ArcSine => "ASIN",
            Elementary::ArcCosine => "ACOS",
            Elementary::ArcTangent => "ATAN",
        },
        NumberFunction::Pi => "PI",
        NumberFunction::Mean => "MEAN",
        NumberFunction::Median => "MEDIAN",
        NumberFunction::Midrange => "MIDRANGE",
        NumberFunction::Variance => "VARIANCE",
        NumberFunction::StandardDeviation => "STANDARD-DEVIATION",
        NumberFunction::Annuity => "ANNUITY",
        NumberFunction::PresentValue => "PRESENT-VALUE",
        NumberFunction::Random => "RANDOM",
        NumberFunction::Seconds => "SECONDS-PAST-MIDNIGHT",
        NumberFunction::CombinedDateTime => "COMBINED-DATETIME",
        _ => return None,
    })
}

/// `Math.max(a, b)`, or the same for more of them.
fn extreme(method: &str, all: &[Num]) -> Num {
    let kind = all.iter().map(|n| n.kind).max().expect("at least one");
    let scale = all.iter().map(|n| n.scale).max().unwrap_or(0);
    let one = |a: Num, b: Num| {
        let (max, negative) = (a.max_at(scale).max(b.max_at(scale)), a.can_be_negative || b.can_be_negative);
        let code = match kind {
            Type::Big => format!("{}.{method}({})", a.big(), b.big()),
            _ => format!("Math.{method}({}, {})", a.code, b.code),
        };
        Num::new(code, PRIMARY, kind, max, scale, negative)
    };
    all.iter().cloned().reduce(one).expect("at least one")
}

/// Whether it is an item in fixed point or a literal, maybe negated, which every compiler computes
/// with as it is.
fn is_given(e: &Expression) -> bool {
    match e {
        Expression::Item(p) => floating_of(p).is_none(),
        Expression::Number(_) => true,
        Expression::Negate(e) => is_given(e),
        _ => false,
    }
}

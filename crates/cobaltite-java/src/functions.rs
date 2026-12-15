//! Intrinsic functions.

use cobaltite_ir::{Expression, Given, NumberCall, NumberFunction, Operand, Operator, TextCall, TextFunction};
use cobaltite_runtime::{Decimal, Elementary, MAX_DIGITS};

use crate::numbers::{limited, of_floating, power, without, Num, Type, ADDITIVE, MULTIPLICATIVE, PRIMARY, RANDOM_DECIMALS};
use crate::places::literal;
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

/// How many NUMVAL-F takes for GnuCOBOL.
const DIGITS_OF_NUMVAL_F: usize = 38;

impl Translator<'_> {
    /// A function which gives characters.
    pub fn text_function(&mut self, call: &TextCall) -> Result<Text> {
        if call.function == TextFunction::CurrentDate {
            return self.current_date(call);
        }
        let argument = match (call.function, &call.arguments[..]) {
            (TextFunction::WhenCompiled, _) => return self.no("FUNCTION WHEN-COMPILED"),
            (TextFunction::NationalOf, _) => return self.no("FUNCTION NATIONAL-OF"),
            (TextFunction::DisplayOf, _) => return self.no("FUNCTION DISPLAY-OF"),
            (TextFunction::ExceptionStatus | TextFunction::ExceptionFile, _) => return self.no("a function for exceptions"),
            (TextFunction::ModuleId | TextFunction::ModuleCaller, _) => return self.no("a function for the program itself"),
            (TextFunction::ModuleDate | TextFunction::ModuleTime | TextFunction::ModuleFormatted, _) => {
                return self.no("a function for when the program was compiled");
            }
            (TextFunction::Character, _) => return self.no("FUNCTION CHAR"),
            (TextFunction::Concatenate, _) => return self.no("FUNCTION CONCATENATE"),
            (TextFunction::Substitute { .. }, _) => return self.no("FUNCTION SUBSTITUTE"),
            (TextFunction::Hexadecimal, _) => return self.no("FUNCTION HEX-OF"),
            (TextFunction::Bits, _) => return self.no("FUNCTION BIT-OF"),
            (TextFunction::OfHexadecimal, _) => return self.no("FUNCTION HEX-TO-CHAR"),
            (TextFunction::OfBits, _) => return self.no("FUNCTION BIT-TO-CHAR"),
            (TextFunction::Formatted(_), _) => return self.no("a function which formats a date or a time"),
            (TextFunction::Maximum, _) => return self.no("FUNCTION MAX of characters"),
            (TextFunction::Minimum, _) => return self.no("FUNCTION MIN of characters"),
            (TextFunction::ShownNumber | TextFunction::ShownArgument | TextFunction::ShownAbsolute, _) => {
                return self.no("DISPLAY of a function which gives a number");
            }
            (TextFunction::AsStored, _) => return self.no("comparing a signed number with characters with NOZWB"),
            (_, [Given::One(argument)]) => argument,
            _ => unreachable!("all others have one argument"),
        };
        let text = self.characters(argument, 1)?;
        let of = |method: &str, text: &str| format!("Cobol.{method}({text})");
        let (code, full, varies) = match call.function {
            TextFunction::CurrentDate
            | TextFunction::WhenCompiled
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
            | TextFunction::Formatted(_)
            | TextFunction::Maximum
            | TextFunction::Minimum
            | TextFunction::ShownNumber
            | TextFunction::ShownArgument
            | TextFunction::ShownAbsolute
            | TextFunction::AsStored => unreachable!("is done already"),
            TextFunction::UpperCase => (of("upperCase", &text.code), of("upperCase", &text.full), text.varies),
            TextFunction::LowerCase => (of("lowerCase", &text.code), of("lowerCase", &text.full), text.varies),
            TextFunction::Reverse => {
                let full = of("reverse", &text.full);
                (of("strip", &full), full, text.varies)
            }
            // In Java there are no spaces at the end anyway.
            TextFunction::Trim { start: false, .. } => (text.code.clone(), text.code, true),
            TextFunction::Trim { end: true, .. } => (of("trimStart", &text.code), of("trimStart", &text.code), true),
            TextFunction::Trim { .. } => (of("trimStart", &text.code), of("trimStart", &text.full), true),
        };
        let text = Text { code, full, size: text.size, is_constant: false, varies };
        match &call.part {
            None => Ok(text),
            Some(_) if text.varies => self.no("a part of what a function gives, if its length is not known"),
            Some(part) => self.part_of(part, &text.code, text.size),
        }
    }

    fn current_date(&mut self, call: &TextCall) -> Result<Text> {
        let now = |pattern: &str, size: usize| Text::known(format!("Cobol.now(\"{pattern}\")"), size);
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
            NumberFunction::Ord if text.varies || text.size != 1 => {
                return self.no("FUNCTION ORD of something which is not always one character");
            }
            NumberFunction::Ord => Num::new(format!("{}.charAt(0) + 1", text.full), ADDITIVE, Type::Int, 256, 0, false),
            NumberFunction::Numval => {
                let code = match &call.texts[..] {
                    [Given::One(sign)] => {
                        let sign = self.characters(sign, 1)?;
                        // By the rules of IBM spaces around it are an error.
                        let sign = if self.ir.rules.is_exact() { format!("{}.trim()", sign.code) } else { sign.full };
                        format!("Cobol.numvalC({}, {sign})", text.code)
                    }
                    _ => format!("Cobol.numval({})", text.code),
                };
                // It has at most 18 digits, and all of them can be decimals.
                let max = power(text.size.min(18) as u32 + 18);
                Num::new(code, PRIMARY, Type::Big, max, 18, true)
            }
            NumberFunction::NumvalError => return self.no("FUNCTION TEST-NUMVAL"),
            NumberFunction::NumvalFloat if self.ir.rules.is_exact() => {
                of_floating(format!("Functions.numvalF({}, {DIGITS_OF_NUMVAL_F})", text.code))
            }
            NumberFunction::NumvalFloat => return self.no("FUNCTION NUMVAL-F"),
            NumberFunction::NumvalFloatError => return self.no("FUNCTION TEST-NUMVAL-F"),
            NumberFunction::StoredLength => return self.no("FUNCTION STORED-CHAR-LENGTH"),
            NumberFunction::IntegerOfFormatted(_) | NumberFunction::SecondsOfFormatted(_) | NumberFunction::FormattedError(_) => {
                return self.no("a function which reads a formatted date or time");
            }
            _ => unreachable!("has no text"),
        })
    }

    fn number_of_numbers(&mut self, call: &NumberCall) -> Result<Num> {
        if self.ir.rules.is_exact() {
            if let Some(number) = self.approximated(call)? {
                return Ok(number);
            }
        }
        if let Some(name) = not_translated(call.function) {
            return self.no(&format!("FUNCTION {name}"));
        }
        if !call.texts.is_empty() {
            return self.no("FUNCTION ORD-MAX or ORD-MIN of characters");
        }
        let mut all = Vec::new();
        for n in &call.numbers {
            match n {
                Given::One(e) => all.push(self.number(e)?),
                Given::Every(_) => return self.no("the subscript ALL"),
            }
        }
        let first = all[0].clone();
        let decimals = all.iter().map(|n| n.scale).max().unwrap_or(0);
        // The result of a function in floating point can be of any size.
        let has_any_size = call.numbers.iter().any(|n| matches!(n, Given::One(e) if self.has_hexadecimal_parts(e)));
        if has_any_size && matches!(call.function, NumberFunction::Modulo | NumberFunction::Remainder) {
            return self.no("FUNCTION MOD or REM of a function in floating point");
        }
        let within = |n: Num| if has_any_size { limited(n, MAX_DIGITS - call.form.decimals.min(MAX_DIGITS)) } else { n };
        let bigs = || all.iter().map(Num::big).collect::<Vec<_>>().join(", ");
        let integer = |code: String, max: u128| Num::new(code, PRIMARY, Type::Int, max, 0, false);
        // A date can be in a number with more digits.
        let date = |method: &str| {
            let n = if first.kind == Type::Big { format!("{}.longValueExact()", first.big()) } else { first.code.clone() };
            integer(format!("Cobol.{method}({n})"), power(call.form.integer) - 1)
        };
        Ok(match call.function {
            NumberFunction::Absolute if first.kind == Type::Big => {
                Num::new(format!("{}.abs()", first.big()), PRIMARY, Type::Big, first.max, first.scale, false)
            }
            NumberFunction::Absolute => {
                Num::new(format!("Math.abs({})", first.code), PRIMARY, first.kind, first.max, 0, false)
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
    /// One which has no exact result, or RANDOM, by the rules of GnuCOBOL. Nothing for
    /// others.
    fn approximated(&mut self, call: &NumberCall) -> Result<Option<Num>> {
        let (method, needs_decimals) = match call.function {
            NumberFunction::Elementary(e) => (elementary(e), false),
            NumberFunction::Pi => ("pi", false),
            NumberFunction::Random => ("random", false),
            NumberFunction::Mean => ("mean", true),
            NumberFunction::Median => ("median", true),
            NumberFunction::Midrange => ("midrange", true),
            NumberFunction::Variance => ("variance", true),
            NumberFunction::StandardDeviation => ("standardDeviation", true),
            NumberFunction::Annuity => ("annuity", true),
            NumberFunction::PresentValue => ("presentValue", true),
            _ => return Ok(None),
        };
        let (mut all, mut codes) = (Vec::new(), Vec::new());
        for n in &call.numbers {
            let Given::One(e) = n else { return self.no("the subscript ALL") };
            let n = self.number(e)?;
            codes.push(if needs_decimals { self.exact(e)? } else { n.argument() });
            all.push(n);
        }
        let code = format!("Functions.{method}({})", codes.join(", "));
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
        NumberFunction::Numval
        | NumberFunction::Factorial
        | NumberFunction::IntegerOfDate
        | NumberFunction::DateOfInteger
        | NumberFunction::IntegerOfDay
        | NumberFunction::DayOfInteger => true,
        NumberFunction::Random => true,
        other => is_approximated(other),
    };
    has_function(e, &is_it)
}

/// Whether it has no exact result, so that it can have any number of decimals.
pub(crate) fn is_approximated(function: NumberFunction) -> bool {
    use NumberFunction::*;
    matches!(
        function,
        Elementary(_) | Pi | Mean | Median | Midrange | Variance | StandardDeviation | Annuity | PresentValue | NumvalFloat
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

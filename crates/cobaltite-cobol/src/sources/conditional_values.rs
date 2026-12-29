//! The conditions of conditional compilation of Micro Focus, with values which have a class: `$IF` (HRLHLHCOMP0N of Visual
//! COBOL 11.0) and `>>IF`, `>>EVALUATE` and `>>DEFINE` (GUID-EA3F430A, GUID-55BBB7F9, GUID-0A232387, GUID-1B6133F8,
//! GUID-6AF0F900). What the pages do not settle is an error with its reason, never a guess: the program is refused then.

use std::cmp::Ordering;

use super::conditional_compilation::words;

/// What a constant or compilation variable stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// An integer: operands of calculations are integers (GUID-1B6133F8), and so are literals of `$IF` (HRLHLHCOMP0N).
    Number(i128),
    Text(String),
    Bool(bool),
    /// From outside the source by `--define`, as text whose class is not told: that of what it is compared with.
    Given(String),
    /// Defined without a value.
    Plain,
    /// Defined, with a value which is not known here, for this reason.
    Unknown(String),
}

/// What a name stands for: `Err` where it is not known whether it is defined.
pub type Lookup<'a> = &'a dyn Fn(&str) -> Result<Option<Value>, String>;

/// What becomes of a quotient which is no integer. "After each arithmetic operation, the result is truncated to the integer part of
/// the value" (lrcomp of Net Express 3.0 to 4.0 and Server Express 1.0 to 4.0, lhcomp06 of Server Express 4.0 SP1); the pages from
/// Visual COBOL 5.0 on do not tell it (GUID-1B6133F8).
#[derive(Clone, Copy)]
pub enum Quotients<'a> {
    Cut,
    /// Refused, for this reason.
    Refused(&'a str),
}

/// Whether a boolean value may be a condition alone.
#[derive(Clone, Copy)]
pub enum LoneBooleans<'a> {
    Taken,
    /// Refused, for this reason.
    Refused(&'a str),
}

/// What becomes of alphanumeric operands of different lengths.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lengths {
    /// They are not equal, whatever they are: `>>EVALUATE` (GUID-6AF0F900).
    Count,
    /// The shorter one gets spaces, as in relation conditions (HRLHLHPDF60C), whose rules `>>IF` follows (GUID-EA3F430A).
    Padded,
    /// No page tells: `$IF` (HRLHLHCOMP0N).
    NotTold,
}

/// A condition or expression which cannot be read, or whose value is not known, with the reason.
type Known<T> = Result<T, String>;
/// Read, with its value if that is known. So `A IS DEFINED AND A = 1` is false without an `A`.
type Read<T> = Result<Known<T>, String>;

struct Reader<'a> {
    words: Vec<String>,
    at: usize,
    lookup: Lookup<'a>,
    quotients: Quotients<'a>,
    lone_booleans: LoneBooleans<'a>,
}

/// `>>IF condition`, or `>>WHEN condition` after `>>EVALUATE TRUE` or `FALSE`.
pub fn condition(text: &str, lookup: Lookup, quotients: Quotients, lone_booleans: LoneBooleans) -> Known<bool> {
    let mut r = Reader { words: words(text), at: 0, lookup, quotients, lone_booleans };
    let holds = r.disjunction()?;
    r.at_end()?;
    holds
}

/// The value of `>>DEFINE name AS value`, or of the operand of `>>EVALUATE`.
pub fn value(text: &str, lookup: Lookup, quotients: Quotients) -> Known<Value> {
    let mut r = Reader { words: words(text), at: 0, lookup, quotients, lone_booleans: LoneBooleans::Taken };
    let value = r.sum()?;
    r.at_end()?;
    value
}

/// Whether `>>WHEN` with this text is taken for the operand of its `>>EVALUATE`.
pub fn when(subject: &Value, text: &str, lookup: Lookup, quotients: Quotients) -> Known<bool> {
    let mut r = Reader { words: words(text), at: 0, lookup, quotients, lone_booleans: LoneBooleans::Taken };
    let from = r.sum()?;
    if r.take("THROUGH") || r.take("THRU") {
        let to = r.sum()?;
        r.at_end()?;
        let (from, to) = (from?, to?);
        // "All of the selection items have to be numeric."
        if [subject, &from, &to].iter().any(|v| matches!(v, Value::Text(_) | Value::Bool(_))) {
            return Err("the operands of THROUGH have to be numeric (GUID-6AF0F900)".into());
        }
        return Ok(compare(subject, &from, Lengths::Count)?.is_ge() && compare(subject, &to, Lengths::Count)?.is_le());
    }
    r.at_end()?;
    equal(subject, &from?, Lengths::Count)
}

/// `$IF constant [NOT] = literal`, with `<` and `>`, and `$IF constant [NOT] DEFINED` (HRLHLHCOMP0N).
pub fn of_constant(text: &str, lookup: Lookup) -> Known<bool> {
    let all = words(text);
    let mut r = Reader { words: all, at: 0, lookup, quotients: Quotients::Cut, lone_booleans: LoneBooleans::Taken };
    let name = r.next()?;
    if !is_name(&name) {
        return Err(format!("{name} is no name of a constant"));
    }
    let negated = r.take("NOT");
    let operator = r.next()?;
    if operator == "DEFINED" {
        r.at_end()?;
        return Ok((lookup)(&name)?.is_some() != negated);
    }
    let holds: fn(Ordering) -> bool = match operator.as_str() {
        "=" => Ordering::is_eq,
        "<" => Ordering::is_lt,
        ">" => Ordering::is_gt,
        _ => return Err(NO_FORMAT.into()),
    };
    let literal = r.next()?;
    let literal = literal_of(&literal).ok_or(NO_FORMAT)??;
    r.at_end()?;
    let constant = (lookup)(&name)?.ok_or_else(|| undefined(&name, "$IF compares a constant of level 78 or of the directive CONSTANT, HRLHLHCOMP0N"))?;
    let is = if operator == "=" { equal(&constant, &literal, Lengths::NotTold)? } else { holds(compare(&constant, &literal, Lengths::NotTold)?) };
    Ok(is != negated)
}

const NO_FORMAT: &str = "it has none of the formats of $IF: constant [NOT] = literal, with < and > too, constant [NOT] DEFINED, and directive SET (HRLHLHCOMP0N)";

fn undefined(name: &str, why: &str) -> String {
    format!("{name} is not defined, so it has no value to compare ({why})")
}

/// The words of a name have a letter; a name can begin with a digit, as 64BIT of the first example of GUID-73FD3C1D.
pub fn is_name(word: &str) -> bool {
    word.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_')) && word.chars().any(|c| c.is_alphabetic() || c == '_')
}

/// The value of a literal without a sign; `None` for what is no literal.
fn literal_of(word: &str) -> Option<Known<Value>> {
    if let Some(quote) = word.chars().next().filter(|c| matches!(c, '"' | '\'')) {
        let inner = word[1..].strip_suffix(quote);
        return Some(inner.map(|t| Value::Text(t.into())).ok_or_else(|| format!("{word} does not end")));
    }
    if word.starts_with(|c: char| c.is_ascii_digit()) && !is_name(word) {
        let number = word.parse().map(Value::Number);
        return Some(number.map_err(|_| format!("{word} is no integer, and only those are told of in conditions of directives (GUID-1B6133F8, HRLHLHCOMP0N)")));
    }
    let (kind, rest) = word.split_at_checked(1)?;
    let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let Some(inner) = rest[1..].strip_suffix(quote) else { return Some(Err(format!("{word} does not end"))) };
    Some(match (kind, inner) {
        ("B", "1") => Ok(Value::Bool(true)),
        ("B", "0") => Ok(Value::Bool(false)),
        ("X", digits) => hexadecimal(digits).ok_or_else(|| format!("{word} has bytes which are not ASCII, or is no hexadecimal literal")),
        _ => Err(format!("{word} is neither an alphanumeric, an integer nor a boolean literal (GUID-1A4F8633)")),
    })
}

/// The text of a hexadecimal literal, which is an alphanumeric one (GUID-1A4F8633), if it is ASCII.
fn hexadecimal(digits: &str) -> Option<Value> {
    if digits.is_empty() || digits.len() % 2 == 1 || !digits.is_ascii() {
        return None;
    }
    let bytes = (0..digits.len()).step_by(2).map(|i| u8::from_str_radix(&digits[i..i + 2], 16).ok().filter(u8::is_ascii).map(char::from));
    bytes.collect::<Option<String>>().map(Value::Text)
}

fn equal(left: &Value, right: &Value, lengths: Lengths) -> Known<bool> {
    match (left, right) {
        (Value::Bool(l), Value::Bool(r)) => Ok(l == r),
        (Value::Given(g), Value::Bool(b)) | (Value::Bool(b), Value::Given(g)) => bool_given(g).map(|g| g == *b).ok_or_else(|| classes(left, right)),
        _ => compare(left, right, lengths).map(Ordering::is_eq),
    }
}

fn compare(left: &Value, right: &Value, lengths: Lengths) -> Known<Ordering> {
    use Value::*;
    let given = |g: &str| g.trim().parse::<i128>().ok();
    let texts = |l: &str, r: &str| {
        let (l, r) = if lengths == Lengths::Padded { (l.trim_end_matches(' '), r.trim_end_matches(' ')) } else { (l, r) };
        if l != r && lengths == Lengths::NotTold && l.trim_end_matches(' ') == r.trim_end_matches(' ') {
            return Err(format!("no page tells whether \"{l}\" and \"{r}\", which differ in spaces at the end, are equal here"));
        }
        Ok(l.cmp(r))
    };
    match (left, right) {
        (Unknown(why), _) | (_, Unknown(why)) => Err(why.clone()),
        (Plain, _) | (_, Plain) => Err("it is defined without a value, so there is nothing to compare".into()),
        (Number(l), Number(r)) => Ok(l.cmp(r)),
        (Text(l), Text(r)) => texts(l, r),
        (Given(g), Number(n)) => given(g).map(|g| g.cmp(n)).ok_or_else(|| classes(left, right)),
        (Number(n), Given(g)) => given(g).map(|g| n.cmp(&g)).ok_or_else(|| classes(left, right)),
        (Given(l), Given(r)) => given(l).zip(given(r)).map_or_else(|| texts(l, r), |(l, r)| Ok(l.cmp(&r))),
        (Given(l) | Text(l), Text(r) | Given(r)) => texts(l, r),
        _ => Err(classes(left, right)),
    }
}

fn bool_given(text: &str) -> Option<bool> {
    match text.trim().to_uppercase().replace('"', "'").as_str() {
        "B'1'" | "B'1" => Some(true),
        "B'0'" | "B'0" => Some(false),
        _ => None,
    }
}

fn classes(left: &Value, right: &Value) -> String {
    let what = |v: &Value| match v {
        Value::Number(n) => format!("the number {n}"),
        Value::Text(t) => format!("the text \"{t}\""),
        Value::Bool(b) => format!("B'{}'", u8::from(*b)),
        Value::Given(g) => format!("{g}, which --define gives"),
        Value::Plain | Value::Unknown(_) => "what is not known".into(),
    };
    format!("{} and {} are not of one class, which operands have to be (GUID-EA3F430A)", what(left), what(right))
}

impl Reader<'_> {
    fn next(&mut self) -> Result<String, String> {
        let word = self.words.get(self.at).cloned().ok_or("it ends too early")?;
        self.at += 1;
        Ok(word)
    }

    fn take(&mut self, word: &str) -> bool {
        let is = self.words.get(self.at).is_some_and(|w| w == word);
        self.at += usize::from(is);
        is
    }

    fn at_end(&self) -> Result<(), String> {
        self.words.get(self.at).map_or(Ok(()), |w| Err(format!("{w} is not understood there")))
    }

    fn disjunction(&mut self) -> Read<bool> {
        let mut holds = self.conjunction()?;
        while self.take("OR") {
            holds = match (holds, self.conjunction()?) {
                (Ok(true), _) | (_, Ok(true)) => Ok(true),
                (Err(why), _) | (_, Err(why)) => Err(why),
                _ => Ok(false),
            };
        }
        Ok(holds)
    }

    fn conjunction(&mut self) -> Read<bool> {
        let mut holds = self.negation()?;
        while self.take("AND") {
            holds = match (holds, self.negation()?) {
                (Ok(false), _) | (_, Ok(false)) => Ok(false),
                (Err(why), _) | (_, Err(why)) => Err(why),
                _ => Ok(true),
            };
        }
        Ok(holds)
    }

    fn negation(&mut self) -> Read<bool> {
        if self.take("NOT") {
            return Ok(self.simple()?.map(|h| !h));
        }
        self.simple()
    }

    fn simple(&mut self) -> Read<bool> {
        // A parenthesis starts a condition or a calculation: `(A = 1)`, `(A + 1) = 2`.
        let start = self.at;
        if self.take("(") {
            if let Ok(holds) = self.disjunction() {
                let ends = self.words.get(self.at + 1).is_none_or(|w| matches!(w.as_str(), "AND" | "OR" | ")"));
                if ends && self.take(")") {
                    return Ok(holds);
                }
            }
            self.at = start;
        }
        if let Some(name) = self.words.get(self.at).filter(|w| is_name(w)).cloned() {
            self.at += 1;
            self.take("IS");
            let negated = self.take("NOT");
            if self.take("DEFINED") {
                return Ok((self.lookup)(&name).map(|v| v.is_some() != negated));
            }
            self.at = start;
        }
        let left = self.sum()?;
        if self.words.get(self.at).is_none_or(|w| matches!(w.as_str(), "AND" | "OR" | ")")) {
            // Neither are abbreviated conditions there, as `A = 1 OR 2` (GUID-EA3F430A).
            if let Ok(Value::Number(_) | Value::Text(_)) = left {
                return Err("only a boolean value is a condition alone (GUID-0A232387)".into());
            }
            // "A boolean literal is true if its value is B'1'" (GUID-0A232387).
            let holds = left.and_then(|v| match &v {
                Value::Bool(b) => Ok(*b),
                Value::Given(g) => bool_given(g).ok_or_else(|| "only a boolean value is a condition alone (GUID-0A232387)".to_string()),
                Value::Unknown(why) => Err(why.clone()),
                _ => Err("only a boolean value is a condition alone (GUID-0A232387)".into()),
            });
            return Ok(match self.lone_booleans {
                LoneBooleans::Refused(why) => holds.and(Err(why.to_string())),
                LoneBooleans::Taken => holds,
            });
        }
        self.take("IS");
        let negated = self.take("NOT");
        let (is_equality, holds) = self.relation()?;
        let right = self.sum()?;
        let is = left.and_then(|l| right.map(|r| (l, r))).and_then(|(l, r)| {
            let is_text = |v: &Value| matches!(v, Value::Text(_) | Value::Bool(_));
            if !is_equality && (is_text(&l) || is_text(&r)) {
                return Err("literals which are not numeric are only compared with =, EQUAL TO and <> (GUID-EA3F430A)".to_string());
            }
            match is_equality {
                true => equal(&l, &r, Lengths::Padded).map(|e| holds(if e { Ordering::Equal } else { Ordering::Less })),
                false => compare(&l, &r, Lengths::Padded).map(holds),
            }
        });
        Ok(is.map(|is| is != negated))
    }

    /// A relational operator, and whether it only asks for equality.
    fn relation(&mut self) -> Result<(bool, fn(Ordering) -> bool), String> {
        let word = self.next()?;
        let or_equal = |this: &mut Self| {
            this.take("THAN");
            let found = this.take("OR");
            if found && !this.take("EQUAL") {
                return Err("OR EQUAL is not complete".to_string());
            }
            if found {
                this.take("TO");
            }
            Ok(found)
        };
        Ok(match word.as_str() {
            "=" => (true, Ordering::is_eq),
            "<>" => (true, Ordering::is_ne),
            "<" => (false, Ordering::is_lt),
            ">" => (false, Ordering::is_gt),
            "<=" => (false, Ordering::is_le),
            ">=" => (false, Ordering::is_ge),
            "EQUAL" | "EQUALS" => {
                self.take("TO");
                (true, Ordering::is_eq)
            }
            "GREATER" => (false, if or_equal(self)? { Ordering::is_ge } else { Ordering::is_gt }),
            "LESS" => (false, if or_equal(self)? { Ordering::is_le } else { Ordering::is_lt }),
            _ => return Err(format!("{word} is not understood there")),
        })
    }

    fn sum(&mut self) -> Read<Value> {
        let mut value = self.product()?;
        loop {
            let by: fn(i128, i128) -> Option<i128> = match () {
                () if self.take("+") => i128::checked_add,
                () if self.take("-") => i128::checked_sub,
                () => return Ok(value),
            };
            let right = self.product()?;
            value = calculated(value, right, by);
        }
    }

    fn product(&mut self) -> Read<Value> {
        let mut value = self.operand()?;
        loop {
            let is_quotient = self.take("/");
            if !is_quotient && !self.take("*") {
                return Ok(value);
            }
            let right = self.operand()?;
            let has_rest = |l: &Value, r: &Value| matches!((number(l), number(r)), (Ok(l), Ok(r)) if l.checked_rem(r).is_some_and(|rest| rest != 0));
            value = match (&value, &right, self.quotients) {
                (Ok(l), Ok(r), Quotients::Refused(why)) if is_quotient && has_rest(l, r) => Err(why.to_string()),
                _ => calculated(value, right, if is_quotient { i128::checked_div } else { i128::checked_mul }),
            };
        }
    }

    fn operand(&mut self) -> Read<Value> {
        let word = self.next()?;
        match word.as_str() {
            "(" => {
                let value = self.sum()?;
                return if self.take(")") { Ok(value) } else { Err("a parenthesis is not closed".into()) };
            }
            "+" => return Ok(self.operand()?.and_then(|v| number(&v)).map(Value::Number)),
            "-" => return Ok(self.operand()?.and_then(|v| number(&v)).map(|n| Value::Number(-n))),
            _ => {}
        }
        if let Some(literal) = literal_of(&word) {
            return Ok(literal);
        }
        const RESERVED: [&str; 12] = ["AND", "OR", "NOT", "IS", "DEFINED", "SET", "THAN", "TO", "EQUAL", "GREATER", "LESS", "THROUGH"];
        if !is_name(&word) || RESERVED.contains(&word.as_str()) {
            return Err(format!("{word} is not understood there"));
        }
        Ok((self.lookup)(&word).and_then(|v| v.ok_or_else(|| undefined(&word, "GUID-1A4F8633"))))
    }
}

fn number(value: &Value) -> Known<i128> {
    match value {
        Value::Number(n) => Ok(*n),
        Value::Given(g) => g.trim().parse().map_err(|_| "a calculation has only integers (GUID-1B6133F8)".to_string()),
        Value::Unknown(why) => Err(why.clone()),
        _ => Err("a calculation has only integers (GUID-1B6133F8)".into()),
    }
}

fn calculated(left: Known<Value>, right: Known<Value>, by: fn(i128, i128) -> Option<i128>) -> Known<Value> {
    let (left, right) = (number(&left?)?, number(&right?)?);
    by(left, right).map(Value::Number).ok_or_else(|| {
        "it divides by zero, which must not be, or its value is too large (GUID-1B6133F8)".into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(name: &str) -> Result<Option<Value>, String> {
        Ok(match name {
            "N" => Some(Value::Number(3)),
            "T" => Some(Value::Text("01".into())),
            "YES" => Some(Value::Bool(true)),
            "OS" => Some(Value::Given("UNIX".into())),
            "LEVEL" => Some(Value::Given("5".into())),
            "FLAG" => Some(Value::Plain),
            "64BIT" => Some(Value::Bool(true)),
            "ODD" => return Err("odd".into()),
            _ => None,
        })
    }

    /// GUID-EA3F430A, GUID-55BBB7F9, GUID-0A232387, GUID-1B6133F8, GUID-73FD3C1D; a quotient is cut to an integer (lhcomp06 of Server
    /// Express 4.0 SP1).
    #[test]
    fn conditions_of_iso_2002() {
        for text in [
            "N = 3", "N + 1 = 2 * (N - 1)", "(N + 1) = 4", "(N = 3)", "(N = 3) AND NOT (N = 4)", "N IS GREATER THAN OR EQUAL TO 3", "N < 10", "N <> 4", "-N = -3",
            "T = \"01\"", "T = \"01  \"", "T <> \"1\"", "T NOT = '1'", "X'41' = \"A\"", "YES", "YES = B'1'", "NOT B'0'", "64BIT IS DEFINED", "64BIT", "U IS NOT DEFINED",
            "OS = \"UNIX\"", "LEVEL > 4", "LEVEL + 1 = 6", "FLAG DEFINED", "6 / 3 = 2", "N / 2 * 2 = 2", "-N / 2 = -1", "2 + 3 * 4 = 14",
            // What is not known does not count where the rest settles it.
            "NOT (U IS DEFINED AND U = 1)", "N = 3 OR U = 1",
        ] {
            assert_eq!(condition(text, &lookup, Quotients::Cut, LoneBooleans::Taken), Ok(true), "{text}");
        }
        for text in ["N = 4", "T = \"1\"", "U DEFINED", "B'0'", "N NOT = 3", "OS = 'WIN'"] {
            assert_eq!(condition(text, &lookup, Quotients::Cut, LoneBooleans::Taken), Ok(false), "{text}");
        }
        for text in [
            "", "N", "N =", "U = 1", "N = \"3\"", "T = 1", "T > \"00\"", "FLAG = 1", "N = 1.5", "N / 0 = 1", "N ** 2 = 9", "N = 3 4",
            "N = 3 OR 4", "N SET", "(N = 3", "OS = 3", "ODD = 1", "ODD DEFINED", "X'E9' = \"A\"", "N\"A\" = \"A\"", "OS LIKE 'U'",
        ] {
            assert!(condition(text, &lookup, Quotients::Cut, LoneBooleans::Taken).is_err(), "{text}: {:?}", condition(text, &lookup, Quotients::Cut, LoneBooleans::Taken));
        }
    }

    /// A quotient which is no integer is refused where no page tells of one; one which is an integer is taken (GUID-1B6133F8).
    #[test]
    fn quotients_guid_1b6133f8() {
        let of = |text: &str| condition(text, &lookup, Quotients::Refused("untold"), LoneBooleans::Taken);
        assert_eq!(of("6 / 3 * 2 = 4"), Ok(true));
        for text in ["N / 2 * 2 = 2", "5 / 2 = 2", "-N / 2 = -1", "1 + (5 / 2) = 3"] {
            assert_eq!(of(text), Err("untold".into()), "{text}");
        }
        assert!(of("5 / 0 = 1").is_err_and(|why| why.contains("divides by zero")));
    }

    /// GUID-6AF0F900: "literals of different lengths are not equal"; THROUGH takes numbers.
    #[test]
    fn whens_guid_6af0f900() {
        let when = |s: &Value, text: &str| when(s, text, &lookup, Quotients::Cut);
        assert_eq!(when(&Value::Number(3), "N"), Ok(true));
        assert_eq!(when(&Value::Number(4), "N + 1"), Ok(true));
        assert_eq!(when(&Value::Number(4), "1 THRU N + 1"), Ok(true));
        assert_eq!(when(&Value::Number(5), "1 THROUGH 4"), Ok(false));
        assert_eq!(when(&Value::Text("A".into()), "\"A \""), Ok(false));
        assert!(when(&Value::Text("A".into()), "\"A\" THRU \"B\"").is_err());
        assert!(when(&Value::Text("1".into()), "1").is_err());
    }

    /// The formats of `$IF` (HRLHLHCOMP0N).
    #[test]
    fn constants_hrlhlhcomp0n() {
        for text in ["N = 3", "N NOT = 4", "N > 2", "N < 10", "N DEFINED", "U NOT DEFINED", "T = \"01\"", "OS = \"UNIX\"", "LEVEL = 5"] {
            assert_eq!(of_constant(text, &lookup), Ok(true), "{text}");
        }
        for text in ["N = 4", "N NOT DEFINED", "U DEFINED", "T = \"02\""] {
            assert_eq!(of_constant(text, &lookup), Ok(false), "{text}");
        }
        for text in ["U = 3", "N <> 3", "N = N", "N = 3 AND N = 3", "N >= 3", "N = 1 + 2", "N", "", "3 = N", "N = \"3\"", "ODD DEFINED", "T = \"01  \""] {
            assert!(of_constant(text, &lookup).is_err(), "{text}: {:?}", of_constant(text, &lookup));
        }
    }
}

//! The patterns of the LIKE condition of RM/COBOL: regular expressions as those of XML Schema,
//! whose characters are bytes, the Unicode code points 00h to FFh (Language Reference Manual of
//! RM/COBOL 12, pp. 209-217: "this implementation only supports 8-bit characters", and
//! IsLatin-1Supplement is 80h to FFh).
//!
//! What the manual leaves open is not guessed. The Unicode categories of five of these characters
//! changed between versions of Unicode, and the manual does not tell which one RM/COBOL has: U+00AD
//! is Pd before 4.0 and Cf after it; U+00A7 and U+00B6 are So before 6.1 and Po after it, U+00AA and
//! U+00BA Ll before 6.1 and Lo after it. Nor does it tell whether CASE-INSENSITIVE makes the
//! letters of 80h to FFh match those of the other case, as it does for A to Z. So a pattern is
//! matched in each of these worlds, and if they do not agree, that is an error which says so.

/// The versions of Unicode in which the categories differ: before 4.0, from 4.0 to 6.0, and from
/// 6.1 on.
const VERSIONS: usize = 3;

/// Why a pattern is not compiled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// It is not a pattern: the LIKE condition is false (LRM p. 210), and a literal is an error.
    Invalid(String),
    /// What it means is not told.
    Unknown(String),
}

/// Which characters are in a class, for each version of Unicode.
#[derive(Clone)]
struct Set([[bool; 256]; VERSIONS]);

impl Set {
    fn none() -> Set {
        Set([[false; 256]; VERSIONS])
    }

    fn by(f: impl Fn(u8, usize) -> bool) -> Set {
        let mut out = Set::none();
        for (v, all) in out.0.iter_mut().enumerate() {
            for (c, b) in all.iter_mut().enumerate() {
                *b = f(c as u8, v);
            }
        }
        out
    }

    fn one(c: u8) -> Set {
        Set::by(|x, _| x == c)
    }

    fn range(a: u8, b: u8) -> Set {
        Set::by(|x, _| (a..=b).contains(&x))
    }

    fn has(&self, c: u8, version: usize) -> bool {
        self.0[version][c as usize]
    }

    fn or(&self, other: &Set) -> Set {
        Set::by(|c, v| self.has(c, v) || other.has(c, v))
    }

    fn not(&self) -> Set {
        Set::by(|c, v| !self.has(c, v))
    }

    fn minus(&self, other: &Set) -> Set {
        Set::by(|c, v| self.has(c, v) && !other.has(c, v))
    }
}

/// The general category of a character in each version of Unicode.
fn category(c: u8, version: usize) -> &'static str {
    match c {
        0x00..=0x1F | 0x7F..=0x9F => "Cc",
        b' ' | 0xA0 => "Zs",
        b'!' | b'"' | b'#' | b'%' | b'&' | b'\'' | b'*' | b',' | b'.' | b'/' | b':' | b';' | b'?' | b'@' | b'\\' => "Po",
        0xA1 | 0xB7 | 0xBF => "Po",
        b'$' | 0xA2..=0xA5 => "Sc",
        b'(' | b'[' | b'{' => "Ps",
        b')' | b']' | b'}' => "Pe",
        b'+' | b'<' | b'=' | b'>' | b'|' | b'~' | 0xAC | 0xB1 | 0xD7 | 0xF7 => "Sm",
        b'-' => "Pd",
        b'0'..=b'9' => "Nd",
        b'A'..=b'Z' | 0xC0..=0xD6 | 0xD8..=0xDE => "Lu",
        b'a'..=b'z' | 0xB5 | 0xDF..=0xF6 | 0xF8..=0xFF => "Ll",
        b'^' | b'`' | 0xA8 | 0xAF | 0xB4 | 0xB8 => "Sk",
        b'_' => "Pc",
        0xA6 | 0xA9 | 0xAE | 0xB0 => "So",
        0xB2 | 0xB3 | 0xB9 | 0xBC..=0xBE => "No",
        0xAB => "Pi",
        0xBB => "Pf",
        0xAD if version == 0 => "Pd",
        0xAD => "Cf",
        0xA7 | 0xB6 if version < 2 => "So",
        0xA7 | 0xB6 => "Po",
        0xAA | 0xBA if version < 2 => "Ll",
        0xAA | 0xBA => "Lo",
    }
}

/// The class of `\p{name}`, if the name is one.
fn property(name: &[u8]) -> Result<Set, Wrong> {
    let name = String::from_utf8_lossy(name).into_owned();
    match name.as_str() {
        "IsBasicLatin" => return Ok(Set::range(0x00, 0x7F)),
        "IsLatin-1Supplement" => return Ok(Set::range(0x80, 0xFF)),
        _ => {}
    }
    if name.starts_with("Is") {
        // Other blocks are empty, but which names are blocks the manual does not list.
        return Err(Wrong::Unknown(format!("not supported: the block {name}, as the manual does not tell whether it is one")));
    }
    let valid = match name.as_bytes() {
        [b'L'] | [b'L', b'u' | b'l' | b't' | b'm' | b'o'] => true,
        [b'M'] | [b'M', b'n' | b'c' | b'e'] => true,
        [b'N'] | [b'N', b'd' | b'l' | b'o'] => true,
        [b'P'] | [b'P', b'c' | b'd' | b's' | b'e' | b'i' | b'f' | b'o'] => true,
        [b'Z'] | [b'Z', b's' | b'l' | b'p'] => true,
        [b'S'] | [b'S', b'm' | b'c' | b'k' | b'o'] => true,
        [b'C'] | [b'C', b'c' | b'f' | b'o' | b'n'] => true,
        _ => false,
    };
    if !valid {
        return Err(Wrong::Invalid(format!("{name} is not a property")));
    }
    Ok(Set::by(|c, v| category(c, v).starts_with(name.as_str())))
}

/// The multi-character escapes of Table 25 (LRM p. 213).
fn multi(c: u8) -> Option<Set> {
    let spaces = || Set::by(|x, _| matches!(x, b' ' | b'\t' | b'\n' | b'\r'));
    let initial = || property(b"L").expect("is a property").or(&Set::one(b'_')).or(&Set::one(b':'));
    let digits = || property(b"Nd").expect("is a property");
    let name = || initial().or(&digits()).or(&Set::one(b'.')).or(&Set::one(0xB7)).or(&Set::one(b'-'));
    // As RM/COBOL has it: all but punctuation, separators, symbols and others.
    let word = || ["P", "Z", "S", "C"].iter().fold(Set::range(0, 0xFF), |s, p| s.minus(&property(p.as_bytes()).expect("is a property")));
    Some(match c {
        b's' => spaces(),
        b'S' => spaces().not(),
        b'i' => initial(),
        b'I' => initial().not(),
        b'c' => name(),
        b'C' => name().not(),
        b'd' => digits(),
        b'D' => digits().not(),
        b'w' => word(),
        b'W' => word().not(),
        _ => return None,
    })
}

/// The character of a single-character escape (Table 24, LRM p. 212).
fn single(c: u8) -> Option<u8> {
    match c {
        b'n' => Some(b'\n'),
        b'r' => Some(b'\r'),
        b't' => Some(b'\t'),
        b'\\' | b'|' | b'.' | b'-' | b'^' | b'?' | b'*' | b'+' | b'{' | b'}' | b'(' | b')' | b'[' | b']' => Some(c),
        _ => None,
    }
}

enum Node {
    Class(Set),
    All(Vec<Node>),
    Either(Vec<Node>),
    Repeated(Box<Node>, u32, Option<u32>),
}

/// The XML references, &#d; &#xh; and the entities of Table 23, as the characters which they
/// stand for, before anything else (LRM p. 211). A sequence without its semicolon is itself.
fn referenced(text: &[u8]) -> Result<Vec<u8>, Wrong> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if text[i] == b'&' {
            let end = text[i..].iter().position(|&c| c == b';').map(|e| i + e);
            let found = end.and_then(|end| {
                let inner = &text[i + 1..end];
                let entity = match inner {
                    b"amp" => Some(b'&' as u32),
                    b"apos" => Some(b'\'' as u32),
                    b"lt" => Some(b'<' as u32),
                    b"gt" => Some(b'>' as u32),
                    b"quot" => Some(b'"' as u32),
                    _ => None,
                };
                let number = |digits: &[u8], radix: u32| {
                    let valid = !digits.is_empty() && digits.iter().all(|c| (*c as char).is_digit(radix));
                    valid.then(|| u32::from_str_radix(std::str::from_utf8(digits).ok()?, radix).ok()).flatten()
                };
                let code = entity.or_else(|| match inner {
                    [b'#', b'x', hex @ ..] => number(hex, 16),
                    [b'#', decimal @ ..] => number(decimal, 10),
                    _ => None,
                });
                code.map(|c| (c, end))
            });
            if let Some((code, end)) = found {
                let Ok(c) = u8::try_from(code) else {
                    return Err(Wrong::Unknown(format!("not supported: the character {code:X}h, beyond the 8 bits which the manual tells of")));
                };
                out.push(c);
                i = end + 1;
                continue;
            }
        }
        out.push(text[i]);
        i += 1;
    }
    Ok(out)
}

struct Parser {
    text: Vec<u8>,
    at: usize,
}

fn invalid<T>(text: impl Into<String>) -> Result<T, Wrong> {
    Err(Wrong::Invalid(text.into()))
}

impl Parser {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn peek_at(&self, n: usize) -> Option<u8> {
        self.text.get(self.at + n).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let c = self.peek();
        self.at += c.is_some() as usize;
        c
    }

    /// [1] regExp ::= branch ( '|' branch )*
    fn expression(&mut self) -> Result<Node, Wrong> {
        let mut branches = vec![self.branch()?];
        while self.peek() == Some(b'|') {
            self.at += 1;
            branches.push(self.branch()?);
        }
        Ok(if branches.len() == 1 { branches.pop().expect("has one") } else { Node::Either(branches) })
    }

    /// [2] branch ::= piece*, [3] piece ::= atom quantifier?
    fn branch(&mut self) -> Result<Node, Wrong> {
        let mut pieces = Vec::new();
        while let Some(c) = self.peek() {
            if c == b'|' || c == b')' {
                break;
            }
            let atom = self.atom()?;
            pieces.push(self.quantified(atom)?);
        }
        Ok(Node::All(pieces))
    }

    /// [9] atom ::= Char | charClass | ( '(' regExp ')' )
    fn atom(&mut self) -> Result<Node, Wrong> {
        let at = self.at;
        match self.next().expect("there is one") {
            b'(' => {
                let inner = self.expression()?;
                if self.next() != Some(b')' ) {
                    return invalid(format!("the parenthesis at {} is not closed", at + 1));
                }
                Ok(inner)
            }
            b'[' => Ok(Node::Class(self.class()?)),
            b'\\' => match self.escape()? {
                Escaped::Char(c) => Ok(Node::Class(Set::one(c))),
                Escaped::Class(s) => Ok(Node::Class(s)),
            },
            b'.' => Ok(Node::Class(Set::by(|c, _| c != b'\n' && c != b'\r'))),
            c @ (b'?' | b'*' | b'+') => invalid(format!("{} at {} has nothing to repeat", c as char, at + 1)),
            b']' => invalid(format!("] at {} has no [", at + 1)),
            // [10] takes braces for characters, item 2 for operators (p. 211).
            b'{' | b'}' => Err(Wrong::Unknown(format!("not supported: a brace at {} which is not that of a quantifier, as the manual has it for a character and for an operator", at + 1))),
            c => Ok(Node::Class(Set::one(c))),
        }
    }

    /// [4] quantifier ::= [?*+] | ( '{' quantity '}' )
    fn quantified(&mut self, atom: Node) -> Result<Node, Wrong> {
        let (min, max) = match self.peek() {
            Some(b'?') => (0, Some(1)),
            Some(b'*') => (0, None),
            Some(b'+') => (1, None),
            Some(b'{') => {
                let start = self.at;
                self.at += 1;
                let n = self.count()?;
                let max = match self.next() {
                    Some(b'}') => Some(n),
                    Some(b',') if self.peek() == Some(b'}') => {
                        self.at += 1;
                        None
                    }
                    Some(b',') => {
                        let m = self.count()?;
                        if self.next() != Some(b'}') {
                            return invalid(format!("the quantifier at {} is not closed", start + 1));
                        }
                        if m < n {
                            return invalid(format!("the quantifier at {} has its maximum below its minimum", start + 1));
                        }
                        Some(m)
                    }
                    _ => return invalid(format!("the quantifier at {} is not closed", start + 1)),
                };
                // After the closing brace.
                self.at -= 1;
                (n, max)
            }
            _ => return Ok(atom),
        };
        self.at += 1;
        Ok(Node::Repeated(Box::new(atom), min, max))
    }

    /// [8] QuantExact ::= [0-9]+, from 0 to 65535 (p. 216).
    fn count(&mut self) -> Result<u32, Wrong> {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at += 1;
        }
        let digits = std::str::from_utf8(&self.text[start..self.at]).expect("digits");
        match digits.parse::<u32>() {
            Ok(n) if n <= 65535 => Ok(n),
            _ => invalid(format!("the quantifier at {} needs a number from 0 to 65535", start + 1)),
        }
    }

    /// After a backslash: [25] charClassEsc.
    fn escape(&mut self) -> Result<Escaped, Wrong> {
        let at = self.at;
        let Some(c) = self.next() else { return invalid("the pattern ends with a backslash") };
        if let Some(c) = single(c) {
            return Ok(Escaped::Char(c));
        }
        if let Some(s) = multi(c) {
            return Ok(Escaped::Class(s));
        }
        if matches!(c, b'p' | b'P') {
            if self.next() != Some(b'{') {
                return invalid(format!("\\{} at {at} needs a property in braces", c as char));
            }
            let start = self.at;
            while self.peek().is_some_and(|x| x != b'}') {
                self.at += 1;
            }
            if self.next() != Some(b'}') {
                return invalid(format!("the property at {} is not closed", start + 1));
            }
            let s = property(&self.text[start..self.at - 1])?;
            return Ok(Escaped::Class(if c == b'P' { s.not() } else { s }));
        }
        invalid(format!("\\{} at {at} is not an escape", c as char))
    }

    /// After `[`: [12] charClassExpr ::= '[' charGroup ']'. Negation comes before subtraction
    /// (p. 215).
    fn class(&mut self) -> Result<Set, Wrong> {
        let start = self.at;
        let negated = self.peek() == Some(b'^');
        if negated {
            self.at += 1;
        }
        let first = self.at;
        let mut set = Set::none();
        loop {
            let Some(c) = self.peek() else { return invalid(format!("the class at {start} is not closed")) };
            match c {
                b']' if self.at == first => return invalid(format!("the class at {start} is empty")),
                b']' => {
                    self.at += 1;
                    return Ok(if negated { set.not() } else { set });
                }
                b'-' if self.peek_at(1) == Some(b'[') && self.at > first => {
                    self.at += 2;
                    let subtracted = self.class()?;
                    if self.next() != Some(b']') {
                        return invalid(format!("the subtraction in the class at {start} is not the last part of it"));
                    }
                    let set = if negated { set.not() } else { set };
                    return Ok(set.minus(&subtracted));
                }
                b'[' => return invalid(format!("[ at {} in a class needs a backslash", self.at + 1)),
                _ => {}
            }
            let at = self.at;
            let one = match self.next().expect("there is one") {
                b'\\' => self.escape()?,
                // A hyphen only first or last, or escaped (item 5, p. 215).
                b'-' if at != first && self.peek() != Some(b']') => {
                    return Err(Wrong::Unknown(format!("not supported: the hyphen at {} in a class, which is neither first nor last", at + 1)));
                }
                c => Escaped::Char(c),
            };
            match one {
                Escaped::Char(a) if self.peek() == Some(b'-') && !matches!(self.peek_at(1), Some(b']' | b'[') | None) => {
                    self.at += 1;
                    let b = match self.next().expect("there is one") {
                        b'\\' => match self.escape()? {
                            Escaped::Char(b) => b,
                            Escaped::Class(_) => return invalid(format!("the range at {} ends with a class", at + 1)),
                        },
                        b'-' => return invalid(format!("the range at {} ends with a hyphen", at + 1)),
                        b => b,
                    };
                    if b < a {
                        return invalid(format!("the range at {} goes down", at + 1));
                    }
                    set = set.or(&Set::range(a, b));
                }
                Escaped::Char(a) => set = set.or(&Set::one(a)),
                Escaped::Class(s) => set = set.or(&s),
            }
        }
    }
}

enum Escaped {
    Char(u8),
    Class(Set),
}

/// A compiled pattern.
pub struct Pattern(Node);

impl Pattern {
    pub fn compile(text: &[u8]) -> Result<Pattern, Wrong> {
        let mut p = Parser { text: referenced(text)?, at: 0 };
        let node = p.expression()?;
        if p.at < p.text.len() {
            return invalid(format!(") at {} has no (", p.at + 1));
        }
        Ok(Pattern(node))
    }

    /// Whether all of `subject` matches. `Err` says why that is not known.
    pub fn matches(&self, subject: &[u8], any_case: bool) -> Result<bool, String> {
        let folds: &[bool] = if any_case { &[false, true] } else { &[false] };
        let mut results = Vec::new();
        for version in 0..VERSIONS {
            for &fold in folds {
                let world = World { subject, version, any_case, fold };
                let mut starts = vec![false; subject.len() + 1];
                starts[0] = true;
                results.push(world.ends(&self.0, &starts)[subject.len()]);
            }
        }
        match results.iter().all(|r| *r == results[0]) {
            true => Ok(results[0]),
            false if any_case && (0..VERSIONS).all(|v| results[2 * v] != results[2 * v + 1]) => {
                Err("the LIKE condition depends on whether CASE-INSENSITIVE takes the letters from 80h to FFh as those of the other case, which the manual does not tell".into())
            }
            false => Err("the LIKE condition depends on the version of Unicode which gives the categories of the characters A7h, AAh, ADh, B6h or BAh, which the manual does not tell".into()),
        }
    }
}

struct World<'a> {
    subject: &'a [u8],
    version: usize,
    any_case: bool,
    /// Whether the letters of 80h to FFh have another case.
    fold: bool,
}

impl World<'_> {
    fn has(&self, set: &Set, c: u8) -> bool {
        if set.has(c, self.version) {
            return true;
        }
        if !self.any_case {
            return false;
        }
        let other = match c {
            b'A'..=b'Z' | b'a'..=b'z' => Some(c ^ 0x20),
            0xC0..=0xDE | 0xE0..=0xFE if self.fold && c != 0xD7 && c != 0xF7 => Some(c ^ 0x20),
            _ => None,
        };
        other.is_some_and(|o| set.has(o, self.version))
    }

    /// Where `node` can end when it starts at any of `starts`.
    fn ends(&self, node: &Node, starts: &[bool]) -> Vec<bool> {
        match node {
            Node::Class(set) => {
                let mut out = vec![false; starts.len()];
                for (p, _) in starts.iter().enumerate().filter(|(p, s)| **s && *p < self.subject.len()) {
                    out[p + 1] = self.has(set, self.subject[p]);
                }
                out
            }
            Node::All(nodes) => nodes.iter().fold(starts.to_vec(), |at, n| self.ends(n, &at)),
            Node::Either(nodes) => {
                let mut out = vec![false; starts.len()];
                for n in nodes {
                    for (o, e) in out.iter_mut().zip(self.ends(n, starts)) {
                        *o |= e;
                    }
                }
                out
            }
            Node::Repeated(inner, min, max) => {
                let mut at = starts.to_vec();
                for _ in 0..*min {
                    if !at.contains(&true) {
                        return at;
                    }
                    at = self.ends(inner, &at);
                }
                let mut all = at.clone();
                let mut frontier = at;
                let mut done = *min;
                while max.map_or(true, |m| done < m) {
                    let next: Vec<bool> = self.ends(inner, &frontier).iter().zip(&all).map(|(n, a)| *n && !*a).collect();
                    if !next.contains(&true) {
                        break;
                    }
                    for (a, n) in all.iter_mut().zip(&next) {
                        *a |= *n;
                    }
                    frontier = next;
                    done += 1;
                }
                all
            }
        }
    }
}

/// How a LIKE condition is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Like {
    /// TRIMMED LEFT, or TRIMMED without LEFT or RIGHT: leading spaces are not matched.
    pub left: bool,
    /// TRIMMED RIGHT, or TRIMMED alone: trailing spaces are not matched.
    pub right: bool,
    pub any_case: bool,
    /// The pattern is an item: its trailing spaces are not part of it (STRIP-LIKE-PATTERN-
    /// TRAILING-SPACES=YES, the default; p. 355 of the User's Guide).
    pub strip: bool,
}

/// The LIKE condition. A pattern which is not one makes it false (LRM p. 210). `Err` says why
/// what it gives is not known.
pub fn like(subject: &[u8], pattern: &[u8], how: Like) -> Result<bool, String> {
    let mut subject = subject;
    while how.left && subject.first() == Some(&b' ') {
        subject = &subject[1..];
    }
    while how.right && subject.last() == Some(&b' ') {
        subject = &subject[..subject.len() - 1];
    }
    let mut pattern = pattern;
    while how.strip && pattern.last() == Some(&b' ') {
        pattern = &pattern[..pattern.len() - 1];
    }
    match Pattern::compile(pattern) {
        Ok(p) => p.matches(subject, how.any_case),
        Err(Wrong::Invalid(_)) => Ok(false),
        Err(Wrong::Unknown(why)) => Err(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(subject: &str, pattern: &str) -> bool {
        Pattern::compile(pattern.as_bytes()).unwrap().matches(subject.as_bytes(), false).unwrap()
    }

    /// The examples of LRM pp. 211-216.
    #[test]
    fn examples_of_the_manual() {
        assert!(is("A", "A") && is("3", "3"));
        assert!(is("A", ".") && is("9", ".") && !is("\n", "."));
        assert!(is("ABC", "AB.") && is("AB3", "AB.") && !is("AXC", "AB."));
        assert!(is("ABD", "A[BC]D") && is("ACD", "A[BC]D") && !is("AED", "A[BC]D"));
        assert!(is("PRE", "PRE|PER") && is("PER", "PRE|PER") && !is("PEE", "PRE|PER"));
        assert!(is("AC", "AB*C") && is("ABC", "AB*C") && is("ABBBBC", "AB*C"));
        assert!(is("$0.00", "$[0-9]+\\.00") && is("$392.00", "$[0-9]+\\.00") && !is("$.00", "$[0-9]+\\.00"));
        assert!(is("-$123", "-$?123") && is("-123", "-$?123"));
        assert!(is("", "(A{2})*") && is("AAAA", "(A{2})*") && !is("AAA", "(A{2})*"));
        assert!(is("AAAA", "A{3,}") && !is("AA", "A{3,}"));
        assert!(is("AAAAA", "A{3,5}") && !is("AAAAAA", "A{3,5}"));
        assert!(is("AB", "AB|CD") && is("CD", "AB|CD") && !is("ABD", "AB|CD"));
        assert!(is("ABD", "A(B|C)D") && is("ACD", "A(B|C)D"));
        assert!(is("ABCCCC", "ABC*") && !is("ABCABC", "ABC*") && is("ABCABC", "(ABC)*"));
        assert!(is("5", "[0-9]") && !is("5", "[^0-9]") && is("X", "[^0-9]"));
        assert!(is(".", "[\\p{P}-[;:]]") && !is(";", "[\\p{P}-[;:]]"));
        assert!(!is("B", "[^A-F-[U-Z]]") && !is("V", "[^A-F-[U-Z]]") && is("Q", "[^A-F-[U-Z]]"));
        assert!(is("7", "\\p{Nd}") && !is("7", "\\P{Nd}") && is("~", "\\p{IsBasicLatin}"));
        assert!(is(".", "\\&#x2E;") && !is("X", "\\&#x2E;") && is("&amp", "&amp") && is("&", "&amp;") && is("&amp;", "&amp;amp;"));
        assert!(is("Hello ", "Hello {1}") && !is("Hello", "Hello {1}"));
    }

    #[test]
    fn errors_and_unknowns() {
        let wrong = |p: &str| matches!(Pattern::compile(p.as_bytes()), Err(Wrong::Invalid(_)));
        assert!(wrong("(A") && wrong("A)") && wrong("*A") && wrong("A**") && wrong("[]") && wrong("[A") && wrong("[Z-A]"));
        assert!(wrong("A{3,2}") && wrong("A{70000}") && wrong("\\q") && wrong("\\p{Xx}") && wrong("\\"));
        let unknown = |p: &str| matches!(Pattern::compile(p.as_bytes()), Err(Wrong::Unknown(_)));
        assert!(unknown("{A") && unknown("&#x100;") && unknown("\\p{IsGreek}") && unknown("[A-C-E]"));
        let how = Like { left: false, right: false, any_case: false, strip: true };
        assert_eq!(like(b"A", b"(A", how), Ok(false));
        // Ll before Unicode 6.1, Lo after it.
        assert!(Pattern::compile(b"\\p{Ll}").unwrap().matches(&[0xAA], false).is_err());
        assert_eq!(Pattern::compile(b"\\p{L}").unwrap().matches(&[0xAA], false), Ok(true));
        assert_eq!(Pattern::compile(b"\\w").unwrap().matches(&[0xAD], false), Ok(false));
    }

    #[test]
    fn trimmed_and_cases() {
        let how = |left, right, any_case| Like { left, right, any_case, strip: false };
        assert_eq!(like(b"  AB  ", b"AB", how(true, true, false)), Ok(true));
        assert_eq!(like(b"  AB  ", b"AB  ", how(true, false, false)), Ok(true));
        assert_eq!(like(b"  AB  ", b"AB", how(false, false, false)), Ok(false));
        assert_eq!(like(b"ab", b"A[B-C]", how(false, false, true)), Ok(true));
        assert_eq!(like(b"ab", b"A[B-C]", how(false, false, false)), Ok(false));
        assert!(like(&[0xE9], &[0xC9], how(false, false, true)).is_err());
        assert_eq!(like(&[0xC9], &[0xC9], how(false, false, true)), Ok(true));
    }
}

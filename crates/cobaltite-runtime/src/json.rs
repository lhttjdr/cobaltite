//! JSON text: reading it by RFC 8259, and writing strings as JSON GENERATE does.

/// A value. Numbers are as they are written.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Boolean(bool),
    Number(String),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonError {
    /// There is nothing but white space.
    Empty,
    Invalid,
    /// Something is after the value.
    Rest,
    /// More arrays and objects in each other than this can read.
    TooDeep,
}

const MAX_DEPTH: usize = 500;

impl Json {
    /// With `\x` in strings for the character U+0085, which JSON GENERATE of IBM writes.
    pub fn parse(text: &[u8]) -> Result<Json, JsonError> {
        let mut r = Reader { text, at: 0 };
        r.spaces();
        if r.at == text.len() {
            return Err(JsonError::Empty);
        }
        let value = r.value(0)?;
        r.spaces();
        if r.at < text.len() { Err(JsonError::Rest) } else { Ok(value) }
    }

    /// Where reading `text` stops, which [`Json::parse`] finds not valid.
    pub fn invalid_at(text: &[u8]) -> usize {
        let mut r = Reader { text, at: 0 };
        let _ = r.value(0);
        r.at.min(text.len())
    }

    /// Where the value starts to which `path` leads in `text`, which [`Json::parse`] has read: for each object and array the
    /// number of the pair or element, from 0.
    pub fn place(text: &[u8], path: &[usize]) -> usize {
        let mut r = Reader { text, at: 0 };
        r.spaces();
        for n in path {
            if r.go_to(*n).is_err() {
                break;
            }
            r.spaces();
        }
        r.at
    }
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

type Read<T> = Result<T, JsonError>;

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn spaces(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn takes(&mut self, what: &[u8]) -> bool {
        let is_it = self.text[self.at..].starts_with(what);
        self.at += if is_it { what.len() } else { 0 };
        is_it
    }

    /// From the start of an object or array to the value number `n` in it.
    fn go_to(&mut self, n: usize) -> Read<()> {
        let is_object = self.peek() == Some(b'{');
        self.at += 1;
        for i in 0..=n {
            self.spaces();
            if is_object {
                self.string()?;
                self.spaces();
                self.needs(b':')?;
            }
            if i < n {
                self.value(0)?;
                self.spaces();
                self.needs(b',')?;
            }
        }
        Ok(())
    }

    fn needs(&mut self, what: u8) -> Read<()> {
        if self.takes(&[what]) { Ok(()) } else { Err(JsonError::Invalid) }
    }

    fn value(&mut self, depth: usize) -> Read<Json> {
        if depth > MAX_DEPTH {
            return Err(JsonError::TooDeep);
        }
        self.spaces();
        match self.peek() {
            Some(b'"') => self.string().map(Json::Text),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b'[') => {
                self.at += 1;
                let mut all = Vec::new();
                self.spaces();
                if self.takes(b"]") {
                    return Ok(Json::Array(all));
                }
                loop {
                    all.push(self.value(depth + 1)?);
                    self.spaces();
                    if self.takes(b"]") {
                        return Ok(Json::Array(all));
                    }
                    self.needs(b',')?;
                }
            }
            Some(b'{') => {
                self.at += 1;
                let mut all = Vec::new();
                self.spaces();
                if self.takes(b"}") {
                    return Ok(Json::Object(all));
                }
                loop {
                    self.spaces();
                    let name = self.string()?;
                    self.spaces();
                    self.needs(b':')?;
                    all.push((name, self.value(depth + 1)?));
                    self.spaces();
                    if self.takes(b"}") {
                        return Ok(Json::Object(all));
                    }
                    self.needs(b',')?;
                }
            }
            _ if self.takes(b"null") => Ok(Json::Null),
            _ if self.takes(b"true") => Ok(Json::Boolean(true)),
            _ if self.takes(b"false") => Ok(Json::Boolean(false)),
            _ => Err(JsonError::Invalid),
        }
    }

    fn digits(&mut self) -> Read<()> {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        if self.at > start { Ok(()) } else { Err(JsonError::Invalid) }
    }

    fn number(&mut self) -> Read<Json> {
        let start = self.at;
        self.takes(b"-");
        if !self.takes(b"0") {
            self.digits()?;
        }
        if self.takes(b".") {
            self.digits()?;
        }
        if self.takes(b"e") || self.takes(b"E") {
            let _ = self.takes(b"+") || self.takes(b"-");
            self.digits()?;
        }
        // `01`, and `1x`
        if self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == b'.') {
            return Err(JsonError::Invalid);
        }
        Ok(Json::Number(String::from_utf8_lossy(&self.text[start..self.at]).into_owned()))
    }

    fn string(&mut self) -> Read<String> {
        self.needs(b'"')?;
        let mut out = Vec::new();
        loop {
            let c = self.peek().ok_or(JsonError::Invalid)?;
            self.at += 1;
            match c {
                b'"' => return String::from_utf8(out).map_err(|_| JsonError::Invalid),
                b'\\' => {
                    let c = self.escaped()?;
                    out.extend(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
                0..=0x1F => return Err(JsonError::Invalid),
                _ => out.push(c),
            }
        }
    }

    fn escaped(&mut self) -> Read<char> {
        let c = self.peek().ok_or(JsonError::Invalid)?;
        self.at += 1;
        Ok(match c {
            b'"' | b'\\' | b'/' => c as char,
            b'b' => '\u{8}',
            b'f' => '\u{C}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'x' => '\u{85}',
            b'u' => {
                let first = self.unit()?;
                let code = match first {
                    // The second one of the pair has to follow.
                    0xD800..=0xDBFF if self.takes(b"\\u") => match self.unit()? {
                        second @ 0xDC00..=0xDFFF => 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00),
                        _ => return Err(JsonError::Invalid),
                    },
                    _ => first,
                };
                char::from_u32(code).ok_or(JsonError::Invalid)?
            }
            _ => return Err(JsonError::Invalid),
        })
    }

    /// Four hexadecimal digits.
    fn unit(&mut self) -> Read<u32> {
        let mut out = 0;
        for _ in 0..4 {
            let digit = self.peek().and_then(|c| (c as char).to_digit(16)).ok_or(JsonError::Invalid)?;
            self.at += 1;
            out = out * 16 + digit;
        }
        Ok(out)
    }
}

/// How characters are written in a string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    Ibm,
    /// What cobc 3.2 does with json-c and libxml2.
    GnuCobol,
}

/// With the quotes.
pub fn quoted(text: &[u8], dialect: Dialect) -> Vec<u8> {
    let mut out = vec![b'"'];
    // It is a string of C there.
    let text = match dialect {
        Dialect::GnuCobol => text.split(|c| *c == 0).next().unwrap_or_default(),
        Dialect::Ibm => text,
    };
    for (i, &c) in text.iter().enumerate() {
        match c {
            b'"' => out.extend(b"\\\""),
            b'\\' => out.extend(b"\\\\"),
            b'/' if dialect == Dialect::GnuCobol => out.extend(b"\\/"),
            0x08 => out.extend(b"\\b"),
            0x09 => out.extend(b"\\t"),
            0x0A => out.extend(b"\\n"),
            0x0C => out.extend(b"\\f"),
            0x0D => out.extend(b"\\r"),
            0..=0x1F if dialect == Dialect::GnuCobol => out.extend(format!("\\u{c:04x}").bytes()),
            0..=0x1F => out.extend(format!("\\u{c:04X}").bytes()),
            // U+0085
            0xC2 if dialect == Dialect::Ibm && text.get(i + 1) == Some(&0x85) => out.extend(b"\\x"),
            0x85 if dialect == Dialect::Ibm && i > 0 && text[i - 1] == 0xC2 => {}
            _ => out.push(c),
        }
    }
    out.push(b'"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Json {
        Json::Text(s.into())
    }

    #[test]
    fn reads_values() {
        let ok = |s: &str, v: Json| assert_eq!(Json::parse(s.as_bytes()), Ok(v), "{s}");
        ok(" null ", Json::Null);
        ok("[true,\tfalse\r\n]", Json::Array(vec![Json::Boolean(true), Json::Boolean(false)]));
        ok("[]", Json::Array(vec![]));
        ok("{ }", Json::Object(vec![]));
        ok("{\"a\" : -1.50e+3, \"a\":0}", Json::Object(vec![("a".into(), Json::Number("-1.50e+3".into())), ("a".into(), Json::Number("0".into()))]));
        ok(r#""a\"\\\/\b\f\n\r\t\u00e9\uD834\udd1e\x""#, text("a\"\\/\u{8}\u{C}\n\r\té\u{1D11E}\u{85}"));
    }

    #[test]
    fn refuses_others() {
        let no = |s: &str, e| assert_eq!(Json::parse(s.as_bytes()), Err(e), "{s}");
        for s in ["{", "[1,]", "[1 2]", "{\"a\"}", "{\"a\":1,}", "{a:1}", "'a'", "01", "-", "1.", ".5", "1e", "+1", "1x", "nul", "\"a", "\"\\q\"", "\"\\u12\"", "\"\\uD834\"", "\"\\uDD1E\"", "\"\\uD834\\u0041\"", "\"a\tb\""] {
            no(s, JsonError::Invalid);
        }
        no("", JsonError::Empty);
        no(" \t\r\n", JsonError::Empty);
        no("{} {}", JsonError::Rest);
        no("{} \0", JsonError::Rest);
        no(&"[".repeat(5000), JsonError::TooDeep);
        assert_eq!(Json::parse(b"\"\xFF\""), Err(JsonError::Invalid));
    }

    #[test]
    fn writes_strings() {
        let both = |s: &[u8], ibm: &str, gnucobol: &str| {
            assert_eq!(quoted(s, Dialect::Ibm), ibm.as_bytes());
            assert_eq!(quoted(s, Dialect::GnuCobol), gnucobol.as_bytes());
        };
        both(b"a\"b\\c/d", r#""a\"b\\c/d""#, r#""a\"b\\c\/d""#);
        both(b"\x08\t\n\x0C\r\x1F", r#""\b\t\n\f\r\u001F""#, r#""\b\t\n\f\r\u001f""#);
        both(b"a\0b", r#""a\u0000b""#, r#""a""#);
        both("\u{85}é".as_bytes(), "\"\\xé\"", "\"\u{85}é\"");
    }
}

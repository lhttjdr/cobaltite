//! BMS mapsets: the macros DFHMSD, DFHMDI and DFHMDF, from which BMS makes the physical map
//! and the symbolic map, and the screen of a 3270 which SEND MAP writes.
//!
//! Enterprise Developer 11.0 has no page with the operands of the macros, only the messages
//! of its loader (CASXB) and compiler (BMSCH, BMSCM), so what they mean is from the CICS TS
//! pages of IBM: DFHMSD (dfhp47j), DFHMDI (dfhp47g), DFHMDF (dfhp473), "Writing BMS macros"
//! (dfhp3cf) and "Building the output screen" (dfhp3c3). See docs/cics.md.

/// A mapset: what one file of macros has, from DFHMSD to DFHMSD TYPE=FINAL.
#[derive(Clone, Debug)]
pub struct Mapset {
    /// The label of DFHMSD.
    pub name: String,
    pub ctrl: Ctrl,
    /// The types of extended attributes in the symbolic map, by DSATTS (or EXTATT=YES).
    /// CURSLOC=YES: RECEIVE MAP flags the field which has the cursor.
    pub cursloc: bool,
    pub dsatts: Vec<Extended>,
    pub maps: Vec<Map>,
}

/// CTRL of DFHMSD or DFHMDI: the write control character.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ctrl {
    pub freekb: bool,
    pub alarm: bool,
    pub frset: bool,
}

/// The types of extended attributes, in the order in which Micro Focus puts them into the
/// symbolic map, that of CICS/ESA 3.3 (GUID-F62B3657).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Extended {
    Color,
    Ps,
    Hilight,
    Validn,
    Outline,
    Sosi,
    Transp,
}

const EXTENDED: [(&str, Extended); 7] = [
    ("COLOR", Extended::Color),
    ("PS", Extended::Ps),
    ("HILIGHT", Extended::Hilight),
    ("VALIDN", Extended::Validn),
    ("OUTLINE", Extended::Outline),
    ("SOSI", Extended::Sosi),
    ("TRANSP", Extended::Transp),
];

/// A map: DFHMDI and the fields after it.
#[derive(Clone, Debug)]
pub struct Map {
    pub name: String,
    /// SIZE: lines and columns.
    pub size: Option<(usize, usize)>,
    /// LINE and COLUMN, from 1 on.
    pub line: usize,
    pub column: usize,
    /// JUSTIFY=RIGHT: COLUMN counts from the right edge.
    pub is_right: bool,
    /// JUSTIFY=BOTTOM.
    pub is_bottom: bool,
    pub ctrl: Option<Ctrl>,
    pub cursloc: bool,
    pub dsatts: Vec<Extended>,
    pub fields: Vec<Field>,
}

/// A field: DFHMDF.
#[derive(Clone, Debug)]
pub struct Field {
    /// Its label; a field without one is a constant.
    pub name: Option<String>,
    /// POS, from 0: the place of its attribute byte in the map, by line and column.
    pub at: (usize, usize),
    /// LENGTH, without the attribute byte.
    pub length: usize,
    /// ATTRB, as the low six bits of the attribute byte of a 3270.
    pub attribute: u8,
    /// ATTRB=IC.
    pub is_cursor: bool,
    /// INITIAL or XINIT.
    pub initial: Vec<u8>,
    pub occurs: usize,
    /// JUSTIFY of input: to the right, and filled with zeros rather than blanks.
    pub is_right: bool,
    pub is_zero: bool,
}

/// The bits of an attribute byte (3270 Data Stream Programmer's Reference, as "ATTRB" of
/// DFHMDF names them).
pub mod bits {
    pub const PROTECTED: u8 = 0x20;
    pub const NUMERIC: u8 = 0x10;
    pub const INTENSITY: u8 = 0x0C;
    pub const DETECTABLE: u8 = 0x04;
    pub const BRIGHT: u8 = 0x08;
    pub const DARK: u8 = 0x0C;
    pub const MODIFIED: u8 = 0x01;
}

/// The characters of the 64 attribute bytes, by their six bits, as a 3270 has them in EBCDIC;
/// a program has them in ASCII, as the other characters (docs/cics.md). `\0` for those which
/// are not in ASCII (cent sign, not sign, broken bar).
const ATTRIBUTES: &[u8; 64] = b" ABCDEFGHI\0.<(+|&JKLMNOPQR!$*);\0-/STUVWXYZ\0,%_>?0123456789:#@'=\"";

/// The six bits of an attribute byte of the program; `None` if no attribute byte has it.
pub fn attribute_bits(byte: u8) -> Option<u8> {
    ATTRIBUTES.iter().position(|&c| c == byte && c != 0).map(|i| i as u8)
}

/// The byte of the program for six bits.
pub fn attribute_byte(bits: u8) -> u8 {
    ATTRIBUTES[(bits & 0x3F) as usize]
}

/// A problem in a file of macros, with the line from 1 on.
pub type Problem = (String, usize);

/// One macro: its label, what it is, its operands, and its first line.
struct Statement {
    label: Option<String>,
    verb: String,
    operands: Vec<(String, Operand)>,
    line: usize,
}

#[derive(Clone, Debug, PartialEq)]
enum Operand {
    /// A word or number, in upper case.
    Word(String),
    /// A text in quotes, with doubled quotes and ampersands as one.
    Quoted(Vec<u8>),
    /// A list in parentheses.
    List(Vec<Operand>),
    /// A keyword without a value.
    Bare,
}

/// The statements of a file of macros. The rules are those of the assembler: the label in
/// column 1, the operation after blanks, then the operands up to column 71, which end at a
/// blank outside quotes; a mark in column 72 continues them on the next line (dfhp3cf).
/// Micro Focus also takes lower case outside quotes, as upper case (CASXB0032), a
/// continuation which begins in columns 2 to 16 (CASXB0027), blank lines (CASXB0033), and
/// TITLE, EJECT, SPACE and PRINT, which it ignores (CASXB0003).
fn statements(text: &str) -> Result<Vec<Statement>, Problem> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches('\r')).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let first = i;
        let line = lines[i];
        i += 1;
        let column = |l: &str, n: usize| l.as_bytes().get(n).copied().unwrap_or(b' ');
        if line.starts_with('*') {
            // A comment which is continued goes on on the next line (CASXB0056).
            while column(lines[i - 1], 71) != b' ' && i < lines.len() {
                i += 1;
            }
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        let code = |l: &str| String::from_utf8_lossy(&l.as_bytes()[..l.len().min(71)]).into_owned();
        let mut all = code(line);
        let mut continued = column(line, 71) != b' ';
        while continued {
            let Some(next) = lines.get(i) else { return Err(("the last line is continued, but there is no line after it".into(), i)) };
            i += 1;
            let rest = code(next);
            let in_quotes = all.bytes().filter(|&b| b == b'\'').count() % 2 == 1;
            if in_quotes {
                // A text in quotes goes on in column 16 (dfhp3cf, CASXB0027).
                if !rest.starts_with(&" ".repeat(15)) {
                    return Err(("a text in quotes which is continued goes on in column 16".into(), i));
                }
                all.push_str(&rest[15..]);
            } else {
                let kept = all.trim_end().len();
                all.truncate(kept);
                let begins = rest.len() - rest.trim_start().len();
                if !(1..=15).contains(&begins) {
                    return Err(("a continued line goes on in one of columns 2 to 16".into(), i));
                }
                all.push_str(rest.trim());
            }
            continued = column(next, 71) != b' ';
        }
        let label = (!line.starts_with(' ')).then(|| all.split(' ').next().unwrap_or_default().to_ascii_uppercase());
        let after_label = if label.is_some() { all.split_once(' ').map_or("", |x| x.1) } else { &all };
        let after_label = after_label.trim_start();
        let (verb, operands) = after_label.split_once(' ').unwrap_or((after_label, ""));
        let verb = verb.to_ascii_uppercase();
        if verb.is_empty() {
            return Err(("a statement needs an operation after its label".into(), first + 1));
        }
        if matches!(verb.as_str(), "TITLE" | "EJECT" | "SPACE" | "PRINT") {
            continue;
        }
        let operands = operands_of(operands.trim_start()).map_err(|e| (e, first + 1))?;
        out.push(Statement { label, verb, operands, line: first + 1 });
    }
    Ok(out)
}

/// `KEY=value,KEY=(a,b),KEY='text'`, up to the first blank outside quotes.
fn operands_of(text: &str) -> Result<Vec<(String, Operand)>, String> {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut out = Vec::new();
    while at < bytes.len() && bytes[at] != b' ' {
        let start = at;
        while at < bytes.len() && !matches!(bytes[at], b'=' | b',' | b' ') {
            at += 1;
        }
        let key = text[start..at].to_ascii_uppercase();
        if key.is_empty() {
            return Err(format!("an operand has no name: {text}"));
        }
        let value = if bytes.get(at) == Some(&b'=') {
            at += 1;
            value(bytes, &mut at)?
        } else {
            Operand::Bare
        };
        out.push((key, value));
        match bytes.get(at) {
            Some(b',') => at += 1,
            None | Some(b' ') => break,
            Some(_) => return Err(format!("a comma or a blank was expected after an operand: {text}")),
        }
    }
    Ok(out)
}

fn value(bytes: &[u8], at: &mut usize) -> Result<Operand, String> {
    match bytes.get(*at) {
        Some(b'\'') => {
            *at += 1;
            let mut text = Vec::new();
            loop {
                match (bytes.get(*at), bytes.get(*at + 1)) {
                    (Some(b'\''), Some(b'\'')) | (Some(b'&'), Some(b'&')) => {
                        text.push(bytes[*at]);
                        *at += 2;
                    }
                    (Some(b'\''), _) => {
                        *at += 1;
                        return Ok(Operand::Quoted(text));
                    }
                    (Some(&b), _) => {
                        text.push(b);
                        *at += 1;
                    }
                    (None, _) => return Err("a text in quotes has no closing quote".into()),
                }
            }
        }
        Some(b'(') => {
            *at += 1;
            let mut all = Vec::new();
            loop {
                all.push(value(bytes, at)?);
                match bytes.get(*at) {
                    Some(b',') => *at += 1,
                    Some(b')') => {
                        *at += 1;
                        return Ok(Operand::List(all));
                    }
                    _ => return Err("a list in parentheses has no closing parenthesis".into()),
                }
            }
        }
        _ => {
            let start = *at;
            while *at < bytes.len() && !matches!(bytes[*at], b',' | b' ' | b')' | b'(') {
                *at += 1;
            }
            let word = String::from_utf8_lossy(&bytes[start..*at]).to_ascii_uppercase();
            // A word followed by a text in quotes, as X'C1C2'.
            if bytes.get(*at) == Some(&b'(') {
                return Err(format!("a value cannot have a parenthesis after {word}"));
            }
            Ok(Operand::Word(word))
        }
    }
}

impl Operand {
    fn words(&self) -> Vec<&str> {
        match self {
            Operand::Word(w) => vec![w.as_str()],
            Operand::List(all) => all.iter().flat_map(|o| o.words()).collect(),
            _ => Vec::new(),
        }
    }

    fn word(&self) -> Option<&str> {
        match self {
            Operand::Word(w) => Some(w),
            _ => None,
        }
    }

    fn number(&self) -> Option<usize> {
        self.word().and_then(|w| w.parse().ok())
    }
}

/// Reads a file of macros. Only what SEND MAP needs is taken; operands for other devices,
/// for the language of the symbolic map, and the like, are not looked at.
pub fn mapset(text: &str) -> Result<Mapset, Problem> {
    let mut mapset: Option<Mapset> = None;
    let mut ended = false;
    for s in statements(text)? {
        let line = s.line;
        let wrong = |what: String| Err((what, line));
        if ended {
            if s.verb == "END" {
                continue;
            }
            return wrong("there is only one mapset in a file, which ends at DFHMSD TYPE=FINAL (CASXB0002)".into());
        }
        let is_final = s.operands.iter().any(|(k, v)| k == "TYPE" && v.word() == Some("FINAL"));
        match s.verb.as_str() {
            "DFHMSD" if is_final => {
                // Another label is only a warning of Micro Focus (BMSCH1040W).
                if mapset.is_none() {
                    return wrong("DFHMSD TYPE=FINAL comes before DFHMSD".into());
                }
                ended = true;
            }
            "DFHMSD" => {
                if mapset.is_some() {
                    return wrong("there is only one mapset in a file (BMSCH1013E)".into());
                }
                let Some(name) = s.label.clone() else { return wrong("DFHMSD needs a label, the name of the mapset (BMSCH1021E)".into()) };
                let mut m = Mapset { name, ctrl: Ctrl::default(), cursloc: false, dsatts: Vec::new(), maps: Vec::new() };
                for (key, v) in &s.operands {
                    match key.as_str() {
                        "CTRL" => m.ctrl = ctrl(v).map_err(|e| (e, line))?,
                        "DSATTS" => m.dsatts = extended(v).map_err(|e| (e, line))?,
                        "CURSLOC" => m.cursloc = v.word() == Some("YES"),
                        "EXTATT" => {
                            if v.word() == Some("YES") {
                                m.dsatts = vec![Extended::Color, Extended::Ps, Extended::Hilight, Extended::Validn];
                            }
                        }
                        "DATA" if v.word() == Some("BLOCK") => {
                            return wrong("not supported: DATA=BLOCK, a symbolic map laid out as the screen".into());
                        }
                        "TERM" | "SUFFIX" => return wrong(format!("not supported: {key}, as maps for other devices are not read")),
                        _ => {}
                    }
                }
                mapset = Some(m);
            }
            "DFHMDI" => {
                let Some(m) = mapset.as_mut() else { return wrong("DFHMDI comes before DFHMSD (BMSCH1073S)".into()) };
                let Some(name) = s.label.clone() else { return wrong("DFHMDI needs a label, the name of the map (BMSCH1037S)".into()) };
                if m.maps.iter().any(|x| x.name == name) {
                    return wrong(format!("the mapset has two maps {name} (BMSCH1043E)"));
                }
                let mut map = Map {
                    name,
                    size: None,
                    line: 1,
                    column: 1,
                    is_right: false,
                    is_bottom: false,
                    ctrl: None,
                    dsatts: m.dsatts.clone(),
                    cursloc: m.cursloc,
                    fields: Vec::new(),
                };
                for (key, v) in &s.operands {
                    match key.as_str() {
                        "SIZE" => match v {
                            Operand::List(l) if l.len() == 2 => match (l[0].number(), l[1].number()) {
                                (Some(a @ 1..=240), Some(b @ 1..=240)) => map.size = Some((a, b)),
                                _ => return wrong("SIZE has lines and columns, each from 1 to 240".into()),
                            },
                            _ => return wrong("SIZE has lines and columns, as SIZE=(24,80)".into()),
                        },
                        "LINE" | "COLUMN" => match v.number() {
                            Some(n @ 1..=240) => *(if key == "LINE" { &mut map.line } else { &mut map.column }) = n,
                            _ if matches!(v.word(), Some("NEXT" | "SAME")) => {
                                return wrong(format!("not supported: {key}={}, which places a map after others on a page (SEND MAP ACCUM)", v.word().unwrap_or_default()));
                            }
                            _ => return wrong(format!("{key} is a number from 1 to 240")),
                        },
                        "JUSTIFY" => {
                            for w in v.words() {
                                match w {
                                    "LEFT" => map.is_right = false,
                                    "RIGHT" => map.is_right = true,
                                    "BOTTOM" => map.is_bottom = true,
                                    "FIRST" | "LAST" => {}
                                    _ => return wrong(format!("JUSTIFY of DFHMDI is LEFT, RIGHT, FIRST, LAST or BOTTOM, not {w}")),
                                }
                            }
                        }
                        "CTRL" => {
                            // Micro Focus keeps that of DFHMSD if both have one (CASXB0049).
                            if m.ctrl == Ctrl::default() {
                                map.ctrl = Some(ctrl(v).map_err(|e| (e, line))?);
                            }
                        }
                        "DSATTS" => map.dsatts = extended(v).map_err(|e| (e, line))?,
                        "CURSLOC" => map.cursloc = v.word() == Some("YES"),
                        "DATA" if v.word() == Some("BLOCK") => {
                            return wrong("not supported: DATA=BLOCK, a symbolic map laid out as the screen".into());
                        }
                        "FIELDS" if v.word() == Some("NO") => return wrong("not supported: FIELDS=NO, a map which is only a hole".into()),
                        "TYPE" if v.word() == Some("FINAL") => {}
                        _ => {}
                    }
                }
                if is_final {
                    // Micro Focus ends the mapset at DFHMDI TYPE=FINAL (CASXB0058).
                    m.maps.push(map);
                    ended = true;
                    continue;
                }
                m.maps.push(map);
            }
            "DFHMDF" => {
                let Some(map) = mapset.as_mut().and_then(|m| m.maps.last_mut()) else {
                    return wrong("DFHMDF comes before DFHMDI (BMSCH1072S)".into());
                };
                let field = field(&s, map).map_err(|e| (e, line))?;
                if let Some(name) = &field.name {
                    if map.fields.iter().any(|f| f.name.as_ref() == Some(name)) {
                        return wrong(format!("the map {} has two fields {name} (BMSCH1047E)", map.name));
                    }
                }
                map.fields.push(field);
            }
            "END" => return wrong("END comes before DFHMSD TYPE=FINAL (CASXB0002)".into()),
            verb => return wrong(format!("{verb} is not one of DFHMSD, DFHMDI, DFHMDF and END (CASXB0003)")),
        }
    }
    match mapset {
        None => Err(("there is no DFHMSD (BMSCH1012S)".into(), 1)),
        Some(_) if !ended => Err(("the mapset does not end with DFHMSD TYPE=FINAL (CASXB0002)".into(), text.lines().count())),
        Some(m) if m.maps.is_empty() => Err(("the mapset has no map (BMSCH1096S)".into(), 1)),
        Some(m) => Ok(m),
    }
}

fn ctrl(v: &Operand) -> Result<Ctrl, String> {
    let mut c = Ctrl::default();
    for w in v.words() {
        match w {
            "FREEKB" => c.freekb = true,
            "ALARM" => c.alarm = true,
            "FRSET" => c.frset = true,
            "PRINT" | "L40" | "L64" | "L80" | "HONEOM" => return Err(format!("not supported: CTRL={w}, which is for printers")),
            _ => return Err(format!("CTRL is FREEKB, ALARM, FRSET, PRINT, L40, L64, L80 or HONEOM, not {w}")),
        }
    }
    Ok(c)
}

fn extended(v: &Operand) -> Result<Vec<Extended>, String> {
    let mut all = Vec::new();
    for w in v.words() {
        let Some(&(_, e)) = EXTENDED.iter().find(|x| x.0 == w) else {
            return Err(format!("DSATTS is some of COLOR, HILIGHT, OUTLINE, PS, SOSI, TRANSP and VALIDN, not {w}"));
        };
        all.push(e);
    }
    all.sort();
    all.dedup();
    Ok(all)
}

/// The length of the storage of a picture of display usage: what is not S, V or P.
fn picture_length(picture: &str) -> Option<usize> {
    let b = picture.as_bytes();
    let (mut at, mut n) = (0, 0);
    while at < b.len() {
        let c = b[at].to_ascii_uppercase();
        at += 1;
        let mut times = 1;
        if b.get(at) == Some(&b'(') {
            let end = at + picture[at..].find(')')?;
            times = picture[at + 1..end].parse().ok()?;
            at = end + 1;
        }
        if !matches!(c, b'S' | b'V' | b'P') {
            n += times;
        }
    }
    Some(n)
}

fn field(s: &Statement, map: &Map) -> Result<Field, String> {
    let name = s.label.clone();
    let (mut pos, mut length, mut attrb, mut initial, mut occurs) = (None, None, None, None::<Vec<u8>>, 1);
    let (mut right, mut zero) = (None, None);
    let mut pictures = Vec::new();
    for (key, v) in &s.operands {
        match key.as_str() {
            "POS" => {
                pos = Some(match v {
                    Operand::List(l) if l.len() == 2 => match (l[0].number(), l[1].number()) {
                        (Some(a @ 1..), Some(b @ 1..)) => (a - 1, b - 1),
                        _ => return Err("POS=(line,column) counts from 1 (CASXB0006)".into()),
                    },
                    _ => match v.number() {
                        Some(n) => {
                            let Some((_, columns)) = map.size else { return Err(format!("the map {} needs SIZE for POS", map.name)) };
                            (n / columns, n % columns)
                        }
                        None => return Err("POS is a number or (line,column) (CASXB0063)".into()),
                    },
                })
            }
            "LENGTH" => match v.number() {
                Some(n @ 0..=256) => length = Some(n),
                _ => return Err("LENGTH is from 0 to 256 (BMSCH1081S)".into()),
            },
            "ATTRB" => attrb = Some(v.words()),
            "INITIAL" => match v {
                Operand::Quoted(t) => initial = Some(t.clone()),
                _ => return Err("INITIAL is a text in quotes".into()),
            },
            "XINIT" => {
                let hex = match v {
                    Operand::Quoted(t) => String::from_utf8_lossy(t).into_owned(),
                    _ => v.word().unwrap_or_default().to_string(),
                };
                let bytes: Option<Vec<u8>> =
                    (hex.len() % 2 == 0).then(|| (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok()).collect()).flatten();
                match bytes {
                    Some(b) => initial = Some(b),
                    None => return Err("XINIT has an even number of hexadecimal digits (CASXB0009, CASXB0010)".into()),
                }
            }
            "GINIT" => return Err("not supported: GINIT, data of the double-byte character set".into()),
            "OCCURS" => match v.number() {
                Some(n @ 1..) => occurs = n,
                _ => return Err("OCCURS is a number from 1 on".into()),
            },
            "GRPNAME" => {
                return Err("not supported: GRPNAME, as no page found shows the symbolic map of a group (searched dfhp473, dfhp4b00178, dfhp3bn)".into())
            }
            "PICIN" | "PICOUT" => match v {
                Operand::Quoted(t) => pictures.push(String::from_utf8_lossy(t).into_owned()),
                _ => return Err(format!("{key} is a picture in quotes")),
            },
            "JUSTIFY" => {
                for w in v.words() {
                    match w {
                        "LEFT" | "RIGHT" => right = Some(w == "RIGHT"),
                        "BLANK" | "ZERO" => zero = Some(w == "ZERO"),
                        _ => return Err(format!("JUSTIFY of DFHMDF is LEFT, RIGHT, BLANK or ZERO, not {w}")),
                    }
                }
            }
            "COLOR" | "HILIGHT" | "PS" | "VALIDN" | "OUTLINE" | "SOSI" | "TRANSP" | "CASE" => {}
            _ => {}
        }
    }
    let Some(at) = pos else { return Err("DFHMDF needs POS (CASXB0063)".into()) };
    if let Some((lines, columns)) = map.size {
        if at.0 >= lines || at.1 >= columns {
            return Err(format!("POS is outside the map {}, which has {lines} lines and {columns} columns (CASXB0006)", map.name));
        }
    } else {
        return Err(format!("the map {} needs SIZE, as its fields have POS (dfhp47g)", map.name));
    }
    let lengths: Vec<usize> = pictures.iter().map(|p| picture_length(p).ok_or_else(|| format!("the picture {p} is not right"))).collect::<Result<_, _>>()?;
    let length = match (length, lengths.iter().min()) {
        (Some(n), Some(&p)) if n != p => return Err(format!("the picture has {p} characters, but LENGTH is {n} (BMSCH1075E)")),
        (Some(n), _) => n,
        (None, Some(&p)) => p,
        (None, None) if name.is_some() => return Err("a field with a label needs LENGTH, or a picture (BMSCH1081S)".into()),
        (None, None) => 0,
    };
    if length == 0 && name.is_some() {
        return Err("only a field without a label has LENGTH=0 (dfhp473)".into());
    }
    // Without ATTRB (ASKIP,NORM); with it, UNPROT and NORM unless it says otherwise (dfhp473).
    let (mut attribute, mut is_cursor) = (bits::PROTECTED | bits::NUMERIC, false);
    if let Some(words) = attrb {
        attribute = 0;
        for w in words {
            match w {
                "ASKIP" => attribute |= bits::PROTECTED | bits::NUMERIC,
                "PROT" => attribute |= bits::PROTECTED,
                "UNPROT" => {}
                "NUM" => attribute |= bits::NUMERIC,
                "BRT" => attribute = (attribute & !bits::INTENSITY) | bits::BRIGHT,
                "NORM" => attribute &= !bits::INTENSITY,
                "DRK" => attribute = (attribute & !bits::INTENSITY) | bits::DARK,
                "DET" if attribute & bits::INTENSITY == bits::DARK => return Err("ATTRB cannot have both DET and DRK (dfhp473)".into()),
                "DET" if attribute & bits::INTENSITY == 0 => attribute |= bits::DETECTABLE,
                "DET" => {}
                "IC" => is_cursor = true,
                "FSET" => attribute |= bits::MODIFIED,
                _ => return Err(format!("ATTRB is ASKIP, PROT, UNPROT, NUM, BRT, NORM, DRK, DET, IC or FSET, not {w}")),
            }
        }
    }
    let mut initial = initial.unwrap_or_default();
    // Micro Focus cuts it to LENGTH (BMSCH1083W).
    initial.truncate(length);
    // LEFT goes with BLANK and RIGHT with ZERO; without JUSTIFY, RIGHT,ZERO with NUM and
    // LEFT,BLANK without it (dfhp473).
    let is_right = right.or(zero).unwrap_or(attribute & bits::NUMERIC != 0 && attribute & bits::PROTECTED == 0);
    let is_zero = zero.unwrap_or(is_right);
    Ok(Field { name, at, length, attribute, is_cursor, initial, occurs, is_right, is_zero })
}

/// Where a field of a map is in its symbolic map: from the start of the record, the length
/// (2 bytes), the attribute or flag byte, the extended attributes, then the data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Symbolic {
    pub field: usize,
    /// From 0, of OCCURS.
    pub occurrence: usize,
    pub length_at: usize,
    pub attribute_at: usize,
    pub data_at: usize,
}

impl Map {
    /// The named fields in the symbolic map, after the prefix of 12 bytes, which Micro Focus
    /// always has (CASXB0035).
    pub fn symbolic(&self) -> (Vec<Symbolic>, usize) {
        let mut at = 12;
        let mut all = Vec::new();
        for (i, f) in self.fields.iter().enumerate().filter(|(_, f)| f.name.is_some()) {
            for occurrence in 0..f.occurs {
                let attribute_at = at + 2;
                let data_at = attribute_at + 1 + self.dsatts.len();
                all.push(Symbolic { field: i, occurrence, length_at: at, attribute_at, data_at });
                at = data_at + f.length;
            }
        }
        (all, at)
    }
}

/// The buffer of a 3270: a character or an attribute in each place.
#[derive(Clone, Debug)]
pub struct Screen {
    pub lines: usize,
    pub columns: usize,
    /// The characters; 0 is null.
    pub data: Vec<u8>,
    /// Where the fields begin: the six bits of the attribute byte.
    pub attributes: Vec<Option<u8>>,
    pub cursor: usize,
}

impl Screen {
    /// Erased: no fields, all null.
    pub fn new(lines: usize, columns: usize) -> Screen {
        Screen { lines, columns, data: vec![0; lines * columns], attributes: vec![None; lines * columns], cursor: 0 }
    }

    /// The attribute of the field which a place is in, if there are fields.
    pub fn attribute_of(&self, at: usize) -> Option<u8> {
        let n = self.data.len();
        (0..n).map(|back| (at + n - back) % n).find_map(|i| self.attributes[i])
    }

    /// ERASEAUP: the unprotected fields become null.
    pub fn erase_unprotected(&mut self) {
        for i in 0..self.data.len() {
            if self.attributes[i].is_none() && self.attribute_of(i).is_some_and(|a| a & bits::PROTECTED == 0) {
                self.data[i] = 0;
            }
        }
    }

    /// FRSET: the modified data tags are off.
    pub fn reset_modified(&mut self) {
        for a in self.attributes.iter_mut().flatten() {
            *a &= !bits::MODIFIED;
        }
    }

    /// The lines which have something to show, as the operator sees them: with numbers from
    /// 1 on, attribute bytes, nulls and fields with DRK as blanks.
    pub fn shown(&self) -> Vec<String> {
        let mut out = Vec::new();
        for line in 0..self.lines {
            let text: String = (line * self.columns..(line + 1) * self.columns)
                .map(|i| {
                    let hidden = self.attributes[i].is_some() || self.attribute_of(i).is_some_and(|a| a & bits::INTENSITY == bits::DARK);
                    match self.data[i] {
                        _ if hidden => ' ',
                        0 => ' ',
                        b if b.is_ascii_graphic() => b as char,
                        _ => ' ',
                    }
                })
                .collect();
            let text = text.trim_end();
            if !text.is_empty() {
                out.push(format!("{:02}|{text}", line + 1));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines which end in `~` are continued: the mark goes into column 72.
    pub fn columns(text: &str) -> String {
        text.lines().map(|l| match l.strip_suffix('~') { Some(l) => format!("{l:<71}X\n"), None => format!("{l}\n") }).collect()
    }

    fn set() -> String {
        columns(
            "\
* A comment, as dfhp3cf has them
S        DFHMSD TYPE=&&SYSPARM,MODE=INOUT,LANG=COBOL,TIOAPFX=YES,~
               CTRL=(FREEKB,FRSET)
M1       DFHMDI SIZE=(24,80),LINE=1,COLUMN=1
         DFHMDF POS=(1,1),LENGTH=5,INITIAL='Name:',ATTRB=(ASKIP,BRT)
NAME     DFHMDF POS=(1,7),LENGTH=5,ATTRB=(UNPROT,IC)
         DFHMDF POS=(1,13),LENGTH=0
TOWN     dfhmdf pos=(2,7),length=5,initial='it''s'
         DFHMDF POS=(3,1),LENGTH=30,INITIAL='a text which goes on in th~
               e next line'
* Another label at the end is only a warning (BMSCH1040W)
X        DFHMSD TYPE=FINAL
         END",
        )
    }

    #[test]
    fn macros() {
        let m = mapset(&set()).unwrap();
        assert_eq!(m.name, "S");
        assert_eq!(m.ctrl, Ctrl { freekb: true, alarm: false, frset: true });
        let map = &m.maps[0];
        assert_eq!((map.name.as_str(), map.size, map.fields.len()), ("M1", Some((24, 80)), 5));
        let f = &map.fields;
        assert_eq!((f[0].name.as_deref(), f[0].at, f[0].attribute, f[0].initial.as_slice()), (None, (0, 0), 0x38, &b"Name:"[..]));
        assert_eq!((f[1].name.as_deref(), f[1].attribute, f[1].is_cursor), (Some("NAME"), 0, true));
        // Lower case outside quotes is upper case (CASXB0032); doubled quotes are one (dfhp3cf).
        assert_eq!((f[3].name.as_deref(), f[3].attribute, f[3].initial.as_slice()), (Some("TOWN"), 0x30, &b"it's"[..]));
        assert_eq!(f[4].initial, b"a text which goes on in the next line"[..30].to_vec());
        // The prefix of 12 bytes, then length, attribute and data of each named field.
        let (symbolic, size) = map.symbolic();
        assert_eq!(symbolic[1], Symbolic { field: 3, occurrence: 0, length_at: 20, attribute_at: 22, data_at: 23 });
        assert_eq!(size, 28);
    }

    #[test]
    fn what_is_wrong() {
        let wrong = |text: &str, expected: &str| {
            let e = mapset(text).unwrap_err();
            assert!(e.0.contains(expected), "{e:?}");
        };
        wrong("M1       DFHMDI SIZE=(24,80)\n", "DFHMDI comes before DFHMSD");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(24,80)\n", "does not end with DFHMSD TYPE=FINAL");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI\nA        DFHMDF POS=(1,1),LENGTH=2\nS        DFHMSD TYPE=FINAL\n", "needs SIZE");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,8)\nA        DFHMDF POS=(1,1)\nS        DFHMSD TYPE=FINAL\n", "needs LENGTH");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,8)\nA        DFHMDF POS=(3,1),LENGTH=1\nS        DFHMSD TYPE=FINAL\n", "outside the map");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,8)\nA        DFHMDF POS=(1,1),LENGTH=1,GRPNAME=G\nS        DFHMSD TYPE=FINAL\n", "GRPNAME");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,8),LINE=NEXT\nS        DFHMSD TYPE=FINAL\n", "LINE=NEXT");
        wrong("S        DFHMSD TYPE=MAP\n         COPY X\nS        DFHMSD TYPE=FINAL\n", "COPY is not one of");
    }

    #[test]
    fn what_micro_focus_also_takes() {
        // Blank lines (CASXB0033), PRINT and TITLE (CASXB0003), a continuation in column 7
        // (CASXB0027), CTRL on both macros, of which that of DFHMDI is ignored (CASXB0049),
        // INITIAL cut to LENGTH (BMSCH1083W), and TYPE=FINAL on DFHMDI (CASXB0058).
        let text = "S        DFHMSD TYPE=MAP,CTRL=ALARM\n\n         PRINT NOGEN\n         TITLE 'maps'\n\
            M1       DFHMDI SIZE=(2,8),CTRL=FREEKB,JUSTIFY=(RIGHT,BOTTOM),COLUMN=2\n\
            A        DFHMDF POS=(1,1),LENGTH=3,INITIAL='abcdef',~\n      ATTRB=PROT\n\
            B        DFHMDF POS=(2,1),LENGTH=1,XINIT=41,OCCURS=2\n\
            M2       DFHMDI SIZE=(1,4),TYPE=FINAL\n";
        let m = mapset(&columns(text)).unwrap();
        assert_eq!((m.ctrl.alarm, m.maps.len()), (true, 2));
        let map = &m.maps[0];
        assert_eq!((map.ctrl, map.is_right, map.is_bottom, map.column), (None, true, true, 2));
        assert_eq!((map.fields[0].initial.as_slice(), map.fields[0].attribute), (&b"abc"[..], bits::PROTECTED));
        assert_eq!((map.fields[1].initial.as_slice(), map.fields[1].occurs), (&b"A"[..], 2));
        // Each of OCCURS has its own length, attribute byte and data (dfhp3bo).
        let (symbolic, size) = map.symbolic();
        assert_eq!(symbolic.iter().map(|s| (s.field, s.occurrence, s.data_at)).collect::<Vec<_>>(), [(0, 0, 15), (1, 0, 21), (1, 1, 25)]);
        assert_eq!(size, 26);
        // The extended attributes of DSATTS after the attribute byte, in the order C, P, H
        // (GUID-F62B3657), whichever order DSATTS has them in.
        let text = "S        DFHMSD TYPE=DSECT,DSATTS=(HILIGHT,COLOR,PS)\nM1       DFHMDI SIZE=(1,8)\nA        DFHMDF POS=(1,1),LENGTH=2\nS        DFHMSD TYPE=FINAL\n";
        let m = mapset(text).unwrap();
        assert_eq!(m.dsatts, [Extended::Color, Extended::Ps, Extended::Hilight]);
        assert_eq!((m.maps[0].symbolic().0[0].data_at, m.maps[0].symbolic().1), (18, 20));
    }

    #[test]
    fn attribute_bytes() {
        // ASKIP is the character 0 and UNPROT the blank, as the constants of DFHBMSCA.
        assert_eq!((attribute_byte(0x30), attribute_byte(0), attribute_byte(0x20)), (b'0', b' ', b'-'));
        assert_eq!(attribute_bits(b'Y'), Some(0x28));
        assert_eq!(attribute_bits(0), None);
    }
}

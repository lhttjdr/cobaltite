//! Text, and conditions.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{style, Condition, Cut, Expression, Operand, Part, Place, Relation};
use cobaltite_runtime::{figurative_bytes, Class, Decimal, Figurative, Floating, Kind, Number, Repr, SignPlace, Style};
use cobaltite_semantics::text_of;

use crate::areas::{assigned, characters_setter, text_of_number};
use crate::data::description_of;
use crate::encoded::quoted_text;
use crate::numbers::{floating_constant, is_scaled, power, shown, storage, Num, Type, PRIMARY, UNARY};
use crate::places::{floating_of, literal, number_of};
use crate::rules::{by_rule, has_hexadecimal_floats};
use crate::stored::{ext_float_constructor, Format};
use crate::syntax::Result;
use crate::Translator;

/// Characters in Java, in both forms.
#[derive(Clone, Debug)]
pub(crate) struct Text {
    /// Without spaces at the end.
    pub code: String,
    /// With them.
    pub full: String,
    /// How many there are at most, with spaces.
    pub size: usize,
    pub is_constant: bool,
    /// `full` can be shorter than `size`.
    pub varies: bool,
}

/// [MF] What the guard of HOST-NUMMOVE tells of an item (`check_moved` of cobaltite-ir).
pub(crate) fn no_valid_number(name: &str) -> String {
    format!("not supported: moving {name} with HOST-NUMMOVE, as its characters are not a valid number")
}

impl Text {
    pub fn of(code: String, size: usize) -> Text {
        Text { full: format!("Cobol.pad({code}, {size})"), code, size, is_constant: false, varies: false }
    }

    /// What has all of its characters, and is not only spaces at its end.
    pub fn known(code: String, size: usize) -> Text {
        Text { full: code.clone(), code, size, is_constant: false, varies: false }
    }

    fn constant(bytes: &[u8]) -> Text {
        let end = bytes.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
        Text { code: quoted(&bytes[..end]), full: quoted(bytes), size: bytes.len(), is_constant: true, varies: false }
    }
}

/// The digits and the scale of a numeric-edited item, which `Cobol.edit` needs with the codes of
/// `Editing::symbol_codes`: those of its PICTURE, or for one without an item (such as one of a report)
/// its digit positions counted in the codes, which are all but the first of a floating string, and the
/// scale which makes the digits before the point.
fn edited_size(e: &cobaltite_runtime::Editing, picture: Option<&cobaltite_semantics::Picture>) -> (u32, i32) {
    if let Some(p) = picture {
        return (p.digits, p.scale);
    }
    let (mut digits, mut floating, mut codes) = (0u32, 0u32, e.symbol_codes().into_bytes().into_iter());
    while let Some(code) = codes.next() {
        match code {
            b'9' | b'Z' => digits += 1,
            b'L' => floating += 1,
            _ => {}
        }
        if b"ZFLI.".contains(&code) {
            codes.next();
        }
    }
    let digits = digits + floating.saturating_sub(1);
    (digits, digits as i32 - e.digits_before_point())
}

const LONGEST_CONSTANT: usize = crate::encoded::Literals::MOST;

/// A string literal for characters which are a single byte each.
pub(crate) fn quoted(bytes: &[u8]) -> String {
    // "----------"
    if bytes.len() > 12 && bytes.iter().all(|b| *b == bytes[0]) {
        return format!("{}.repeat({})", quoted(&bytes[..1]), bytes.len());
    }
    // A constant has at most 65535 bytes in a class file, where a character has up to two of them (JVMS 4.4.7), and javac makes
    // one constant of constants with + between them.
    if bytes.len() > LONGEST_CONSTANT {
        let period = (1..=500).find(|n| bytes[*n..].iter().zip(bytes).all(|(a, b)| a == b));
        match period {
            Some(n) if bytes.len() % n == 0 => return format!("{}.repeat({})", quoted(&bytes[..n]), bytes.len() / n),
            Some(n) => return format!("{}.repeat({}).concat({})", quoted(&bytes[..n]), bytes.len() / n, quoted(&bytes[bytes.len() / n * n..])),
            // `Literals` makes several of it.
            None => {}
        }
    }
    let mut out = crate::encoded::Literals::default();
    for b in bytes {
        match b {
            b'"' => out.push("\\\"", 1),
            b'\\' => out.push("\\\\", 1),
            b' '..=b'~' => out.push((*b as char).encode_utf8(&mut [0; 4]), 1),
            _ => out.push(&format!("\\{b:03o}"), 2),
        }
    }
    out.code()
}

/// A condition in Java, and how tightly its operator binds.
#[derive(Clone, Debug)]
pub(crate) struct Test {
    pub code: String,
    precedence: u8,
}

const OR: u8 = 0;
const AND: u8 = 1;
const RELATION: u8 = 2;
const NOT: u8 = 3;
const SIMPLE: u8 = 4;

impl Test {
    fn at(&self, precedence: u8) -> String {
        if self.precedence >= precedence { self.code.clone() } else { format!("({})", self.code) }
    }

    fn simple(code: String, negated: bool) -> Test {
        if negated { Test { code: format!("!{code}"), precedence: NOT } } else { Test { code, precedence: SIMPLE } }
    }

    fn relation(a: String, r: Relation, b: &str) -> Test {
        let sign = match r {
            Relation::Less => "<",
            Relation::LessOrEqual => "<=",
            Relation::Equal => "==",
            Relation::NotEqual => "!=",
            Relation::GreaterOrEqual => ">=",
            Relation::Greater => ">",
        };
        Test { code: format!("{a} {sign} {b}"), precedence: RELATION }
    }
}

/// [MF] The constant with what is decided for a binary item which has more digits than its picture (UAR013).
pub(crate) const POINT_BEYOND_PICTURE: &str = "POINT_OF_DIGITS_BEYOND_PICTURE";

/// The constant with what is decided for a number of occurrences below the first of OCCURS (URR060).
pub(crate) const POINT_BELOW_FIRST_COUNT: &str = "POINT_OF_COUNT_BELOW_FIRST";

/// What a check of a number of occurrences gets for one below `least`: the constant, or null where it is no point.
pub(crate) fn point_of_count(is_point: bool, least: u64) -> &'static str {
    match is_point && least > 0 {
        true => POINT_BELOW_FIRST_COUNT,
        false => "null",
    }
}

/// [MF] The size of a text which is a part that can go beyond its item, of which only the run knows how long it is
/// (`cobaltite_ir::Part::can_leave_item`): more than any item has.
pub(crate) const UNBOUNDED: usize = 1 << 30;

impl Translator<'_> {
    /// A `Cobol.Order` for an order of characters: the position of each of the 256, and the first one at each position, in pieces of 32;
    /// for that of NATIVE"EBCDIC" also the lowest and the highest place of each, and what is decided at UDI084.
    pub(crate) fn order_of(&self, order: &cobaltite_runtime::Collation) -> String {
        let bytes = 0..=255u8;
        let positions: Vec<u8> = bytes.clone().map(|c| order.position(c)).collect();
        let characters: Vec<u8> = (0..256).map_while(|p| order.character(p)).collect();
        let pieces = |bytes: &[u8]| bytes.chunks(32).map(quoted).collect::<Vec<_>>().join(" + ");
        let (positions, characters) = (pieces(&positions), pieces(&characters));
        if !order.is_native() {
            return format!("new Cobol.Order({positions}, {characters})");
        }
        let (lowest, highest): (Vec<u8>, Vec<u8>) = bytes.map(|c| order.range(c)).unzip();
        let point = self.decided_point("UDI084");
        format!("new Cobol.Order({positions}, {characters}, {}, {}, new String[] {{{point}}})", pieces(&lowest), pieces(&highest))
    }

    /// [MF] Whether the program has the order of NATIVE"EBCDIC".
    pub(crate) fn has_native_order(&self) -> bool {
        self.ir.collation.as_ref().is_some_and(|c| c.is_native())
    }

    /// Characters; `size` is for figurative constants.
    pub fn text(&mut self, o: &Operand, size: usize) -> Result<Text> {
        if let Some(text) = self.sent_text(o, size)? {
            return Ok(text);
        }
        Ok(match o {
            Operand::National(t) | Operand::Figurative(Figurative::AllNational(t)) => Text::constant(t),
            Operand::Text(t) => Text::constant(t),
            Operand::Number(n, digits) => {
                Text::constant(format!("{:0width$}", n.value.unsigned_abs(), width = *digits as usize).as_bytes())
            }
            Operand::Figurative(f) => Text::constant(&figurative_bytes(f, size)),
            Operand::Item(p) => self.text_of(p)?,
            Operand::Function(f) => self.text_function(f)?,
        })
    }

    /// A literal without spaces at its end.
    pub fn constant_text(&mut self, o: &Operand) -> Result<String> {
        Ok(self.text(o, 0)?.code)
    }

    /// The size of an item of which a place may be a part.
    pub(crate) fn whole_size(&self, p: &Place) -> usize {
        let layout = p.item.and_then(|i| self.program.items[i].layout).filter(|_| p.part.is_some());
        layout.map_or(p.size, |l| l.size as usize)
    }

    pub fn is_group(&self, p: &Place) -> bool {
        p.item.is_some_and(|i| self.program.items[i].is_group())
    }

    /// How many occurrences a group with an OCCURS DEPENDING ON has. Another number than one of the table ends the run,
    /// as `statements::occurrences` of the runtime does.
    pub fn count_in(&mut self, p: &Place, cut: &Cut) -> Result<Num> {
        let count = self.number(&cut.count)?;
        if self.is_count(&count, cut) {
            return self.integer(&cut.count);
        }
        let code = format!("Cobol.occurrences({}, {}, {}, {}, {})", count.code, cut.least, cut.max, point_of_count(cut.is_point, cut.least), quoted_text(&p.name));
        Ok(Num::new(code, PRIMARY, Type::Int, cut.max as u128, 0, false))
    }

    /// Whether a number of occurrences cannot be another one than the table can have.
    fn is_count(&self, count: &Num, cut: &Cut) -> bool {
        cut.least == 0 && !count.can_be_negative && count.max <= cut.max as u128 && !self.has_filled(&cut.count)
    }

    /// The same where only the check is needed: a statement for each number which can be wrong.
    pub fn check_counts(&mut self, name: &str, cut: &Cut) -> Result<()> {
        let count = self.number(&cut.count)?;
        if !self.is_count(&count, cut) {
            self.method.line(format!("Cobol.occurrences({}, {}, {}, {}, {});", count.code, cut.least, cut.max, point_of_count(cut.is_point, cut.least), quoted_text(name)));
        }
        cut.within.iter().try_for_each(|c| self.check_counts(name, c))
    }

    /// The length of a group with an OCCURS DEPENDING ON at its end, without
    /// the first characters.
    pub fn length_after(&mut self, first: usize, p: &Place, cut: &Cut) -> Result<String> {
        let count = self.count_in(p, cut)?;
        let fixed = self.whole_size(p) - cut.max as usize * cut.stride;
        let rest = if cut.stride == 1 { count.code } else { format!("{} * {}", cut.stride, count.at(UNARY)) };
        Ok(match fixed.cmp(&first) {
            std::cmp::Ordering::Equal => rest,
            std::cmp::Ordering::Greater => format!("{} + {rest}", fixed - first),
            std::cmp::Ordering::Less => format!("{rest} - {}", first - fixed),
        })
    }

    /// The same for the start and length of a part of such a group.
    pub(crate) fn part_with_cut(&mut self, p: &Place, part: &Part, cut: &Cut) -> Result<(String, String, usize)> {
        let (start, length, size) = self.part(part, self.whole_size(p))?;
        Ok(match (&part.length, literal(&part.start).and_then(|n| usize::try_from((n - 1) * part.width as i128).ok())) {
            (Some(_), _) => (start, length, size),
            (None, Some(first)) => (start, self.length_after(first, p, cut)?, size),
            (None, None) => {
                let length = format!("{} - ({start}) + 1", self.length_after(0, p, cut)?);
                (start, length, size)
            }
        })
    }

    /// How many bytes a place has now: the one place which tells it for a group with an OCCURS DEPENDING ON, for a part, and for both.
    /// Which occurrences count for a statement is told by the place itself (`Length` of cobaltite-ir).
    pub(crate) fn length_now(&mut self, p: &Place) -> Result<String> {
        Ok(match (&p.part, &p.cut) {
            (Some(part), Some(cut)) => self.part_with_cut(p, part, cut)?.1,
            (Some(part), None) => {
                let whole = self.whole_size(p);
                self.bounds(part, whole)?.1
            }
            (None, Some(cut)) => self.length_after(0, p, cut)?,
            (None, None) => p.size.to_string(),
        })
    }

    /// The area of a place which is no part, as long as it is now.
    pub(crate) fn area_now(&mut self, item: cobaltite_semantics::ItemId, p: &Place) -> Result<String> {
        if p.cut.is_none() || p.part.as_ref().is_some_and(|part| part.can_leave_item) {
            return self.area_of(item, p);
        }
        let length = self.length_now(p)?;
        let whole = self.area_of(item, &Place { cut: None, ..p.clone() })?;
        Ok(format!("{whole}.part(1, {length})"))
    }

    /// The whole area of a group whose length depends on a count, if its record is the storage of an argument or of a pointer,
    /// which can have room for less than the most occurrences: only what is in use may be read or written there.
    fn area_in_use(&mut self, p: &Place) -> Result<Option<String>> {
        let Some(item) = p.item.filter(|_| p.cut.is_some() && p.slides.is_none()) else { return Ok(None) };
        let record = self.record_of(item);
        if !self.program.is_unbounded_group(record) && !self.based_records().contains(&record) {
            return Ok(None);
        }
        self.area_of(item, &Place { cut: None, part: None, size: self.whole_size(p), ..p.clone() }).map(Some)
    }

    /// A figurative constant of a length which is not known before. It can be
    /// longer.
    fn repeated(&mut self, f: &Figurative, length: &str, size: usize) -> Result<Text> {
        let one = match f {
            Figurative::All(t) => t.clone(),
            _ => figurative_bytes(f, 1),
        };
        let code = match one.len() {
            1 => format!("{}.repeat({length})", quoted(&one)),
            n => format!("{}.repeat(({length}) / {n} + 1)", quoted(&one)),
        };
        Ok(Text { full: code.clone(), code, size, is_constant: false, varies: true })
    }

    /// The number which a place is, if its bytes are used as they are: in a MOVE
    /// where the other one is a group.
    fn number_as_bytes(&self, p: &Place) -> Option<Format> {
        let is_text = matches!(&*p.kind, Kind::Text) && p.part.is_none() && p.cut.is_none() && !self.is_group(p);
        // RETURN-CODE is no item of the program, and a MOVE from or to a group sees its bytes too.
        if is_text && crate::calls::is_return_code(p) {
            return Format::of(&self.ir.return_code);
        }
        self.format(p.item.filter(|_| is_text)?)
    }

    pub fn text_of(&mut self, p: &Place) -> Result<Text> {
        if matches!(&*p.kind, Kind::Pointer(_)) {
            return self.pointer_bytes(p);
        }
        // An index moved to a group has the kind of text there, but its characters are the bytes of its number (as its item has them).
        if p.item.is_none() && matches!(&*p.kind, Kind::Text | Kind::RightText) && self.is_index_name(p) {
            let place = Place { kind: Rc::new(Kind::Number(crate::data::index_number(self.program))), ..p.clone() };
            return self.bytes_of(&place);
        }
        if let Some(n) = self.number_as_bytes(p) {
            return self.bytes_of(&Place { kind: std::rc::Rc::new(n.kind()), ..p.clone() });
        }
        if matches!(p.item.and_then(|i| self.format(i)), Some(Format::Floating(_))) {
            return self.no(format!("the characters of the number {}", p.name));
        }
        // [MF] A part which can go beyond its item is in the storage there, whatever occurrences the item has.
        let beyond = if p.part.as_ref().is_some_and(|part| part.can_leave_item) { self.based_part(p)? } else { None };
        if let (Some(cut), None) = (&p.cut, &beyond) {
            let length = self.length_after(0, p, cut)?;
            let size = self.whole_size(p);
            if let Some(area) = self.area_in_use(p)? {
                let (full, size, varies) = match &p.part {
                    Some(part) => {
                        let (start, count, size) = self.part_with_cut(p, part, cut)?;
                        (format!("Cobol.partInUse({area}, {length}, {start}, {count}).text()"), size, part.length.as_ref().and_then(literal).is_none())
                    }
                    None => (format!("Cobol.inUse({area}, {length}).text()"), p.size, true),
                };
                return Ok(Text { code: format!("Cobol.strip({full})"), full, size, is_constant: false, varies });
            }
            let all = self.text_of(&Place { cut: None, part: None, size, ..p.clone() })?;
            let mut full = format!("{}.substring(0, {length})", all.full);
            if let Some(part) = &p.part {
                let (start, length, size) = self.part(part, size)?;
                let length = if part.length.is_some() { format!(", {length}") } else { String::new() };
                full = format!("Cobol.from({full}, {start}{length})");
                let varies = part.length.as_ref().and_then(literal).is_none();
                return Ok(Text { code: format!("Cobol.strip({full})"), full, size, is_constant: false, varies });
            }
            return Ok(Text { code: format!("Cobol.strip({full})"), full, size: p.size, is_constant: false, varies: true });
        }
        let based = if beyond.is_some() { beyond } else { self.based_part(p)? };
        if let (Some(area), Some(part)) = (based, &p.part) {
            // Only these bytes, which need not all be in the storage where it is.
            let full = format!("{area}.text()");
            let length = literal(part.length.as_ref().unwrap_or(&part.start));
            // One which can go beyond the item can be longer than that.
            let size = if part.can_leave_item { length.and_then(|n| usize::try_from(n).ok()).unwrap_or(UNBOUNDED).min(UNBOUNDED) } else { p.size };
            return Ok(Text { code: format!("Cobol.strip({full})"), full, size, is_constant: false, varies: length.is_none() });
        }
        let whole = self.whole_size(p);
        let path = self.path(p)?;
        // [GC] PIC X(n) COMP-5 seen as the characters of its bytes (a part, or bytes_of_native): the raw bytes of its field.
        let is_native_text = matches!(&*p.kind, Kind::Text)
            && self.program.settings.rules.comp_5_characters == Some(cobaltite_rules::Comp5Characters::NumberWithoutLevel88)
            && p.item.and_then(|i| crate::data::number_of_item(self.program, i)).is_some_and(|n| matches!(n.repr, Repr::Native { .. }));
        if is_native_text {
            let raw = match crate::areas::text_of_number(&path) {
                Some(raw) => raw,
                None => format!("Cobol.nativeRaw({path}, {}, {})", p.size, self.ir.rules.is_little_endian),
            };
            let text = Text { code: format!("Cobol.strip({raw})"), full: raw, size: whole, is_constant: false, varies: false };
            let Some(part) = &p.part else { return Ok(text) };
            return self.part_of(part, &text.code, whole);
        }
        let number = number_of(p).or_else(|| crate::data::number_of_item(self.program, p.item?));
        let text = if self.is_group(p) {
            self.fields.read_as_text.insert(p.item.expect("a group"));
            let full = format!("{path}.text()");
            Text { code: format!("Cobol.strip({full})"), full, size: whole, is_constant: false, varies: false }
        } else if let Some(n) = number {
            // Only integers can be used like this. Those with P after their digits have
            // zeros there, as in the interpreter.
            let zeros = (-n.scale).max(0) as usize;
            if n.scale > 0 || (p.part.is_some() && (n.signed || zeros > 0)) {
                return self.no(format!("the characters of the number {}", p.name));
            }
            let is_plain = matches!(n.repr, Repr::Zoned(_)) && !n.signed;
            let all = Place { part: None, size: whole, ..p.clone() };
            // With a sign too its characters are as they are, without the sign (`Number::characters`).
            let signed = match matches!(n.repr, Repr::Zoned(_)) && !is_plain {
                true => self.tested_text(&all, &path).zip(crate::stored::picture(&storage(n))),
                false => None,
            };
            let digits = match self.tested_text(&all, &path).filter(|_| is_plain) {
                Some(text) => text,
                None if signed.is_some() => {
                    let (text, picture) = signed.expect("is there");
                    let full = format!("Cobol.fieldDigits({}, {picture})", text.full);
                    Text { code: format!("Cobol.strip({full})"), full, size: n.digits as usize, is_constant: false, varies: false }
                }
                None => {
                    // [MF] PIC X(2) COMP-X as an integer item of 4 digits (HRLHLHPDF40Q), as `Number::characters`.
                    let digits = n.digits_shown(whole);
                    let is_mf = self.ir.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus;
                    let code = match is_mf && n.is_beyond_a_point(whole) {
                        true => format!("Cobol.digitsOfPicture({path}, {digits}, {POINT_BEYOND_PICTURE})"),
                        false => format!("Cobol.digits({path}, {digits})"),
                    };
                    Text::known(code, digits as usize)
                }
            };
            match zeros {
                0 => digits,
                _ => Text::known(format!("({} + \"{}\")", digits.full, "0".repeat(zeros)), digits.size + zeros),
            }
        } else {
            Text::of(path, whole)
        };
        let Some(part) = &p.part else { return Ok(text) };
        self.part_of(part, if self.is_group(p) { &text.full } else { &text.code }, whole)
    }

    /// A part of a text with this size.
    pub fn part_of(&mut self, part: &Part, source: &str, whole: usize) -> Result<Text> {
        if whole == UNBOUNDED {
            return self.no("internal error: a part of a part of an item of LINKAGE whose length is not known");
        }
        let (start, length, size) = self.bounds(part, whole)?;
        // With SSRANGE(ZLEN) of IBM ("SSRANGE" in the Programming Guide of 6.4, SC27-8714-03) the part can
        // have no characters, as `statements::reference_part` of cobaltite-runtime allows with `may_be_empty`.
        let method = if part.may_be_empty { "partOrNone" } else { "part" };
        let code = format!("Cobol.{method}({source}, {whole}, {start}, {length})");
        let varies = literal(part.length.as_ref().unwrap_or(&part.start)).is_none();
        Ok(Text { full: format!("Cobol.pad({code}, {length})"), code, size, is_constant: false, varies })
    }

    /// The start and length of a part of a text, and the most it can be.
    pub fn part(&mut self, part: &Part, whole: usize) -> Result<(String, String, usize)> {
        if part.may_be_empty {
            return self.no("reference modification whose length can be 0 at run time (SSRANGE(ZLEN) of IBM, SSRANGE\"3\" of Micro Focus)");
        }
        self.bounds(part, whole)
    }

    /// The same where the length can be 0 at run time, for the uses which then take no
    /// characters: `part_of` and `replaced`.
    ///
    /// Positions of national characters have two bytes each, and all sizes here are those of bytes.
    pub(crate) fn bounds(&mut self, part: &Part, whole: usize) -> Result<(String, String, usize)> {
        if part.width > 1 {
            let of = |e: &Expression| literal(e).and_then(|n| usize::try_from(n).ok());
            let width = part.width;
            // What is not known before the run is checked there, in characters as the interpreter says it.
            let first = self.integer_of_part(&part.start)?.code;
            let characters = match &part.length {
                Some(e) => self.integer_of_part(e)?.code,
                None => format!("{} - ({first})", whole / width + 1),
            };
            let checked = format!("{first}, {characters}, {}, {}, {width}", usize::from(!part.may_be_empty), whole / width);
            let start = match of(&part.start) {
                Some(n) => (n * width + 1).saturating_sub(width).to_string(),
                None => format!("Cobol.firstByte({checked})"),
            };
            let (length, size) = match (&part.length, of(&part.start)) {
                (Some(e), _) => match of(e) {
                    Some(n) => ((n * width).to_string(), n * width),
                    None => (format!("Cobol.bytesOf({checked})"), whole),
                },
                (None, Some(n)) => {
                    let rest = whole.saturating_sub((n.max(1) - 1) * width);
                    (rest.to_string(), rest)
                }
                (None, None) => (format!("{} - {start}", whole + 1), whole),
            };
            return Ok((start, length, size));
        }
        let start = self.integer_of_part(&part.start)?.code;
        let known = |e: &Expression| literal(e).and_then(|n| usize::try_from(n).ok());
        Ok(match (&part.length, known(&part.start)) {
            (Some(e), _) => (start, self.integer_of_part(e)?.code, known(e).unwrap_or(whole)),
            (None, Some(n)) => {
                let rest = (whole + 1).saturating_sub(n);
                (start, rest.to_string(), rest)
            }
            (None, None) => {
                let rest = format!("{} - ({start})", whole + 1);
                (start, rest, whole)
            }
        })
    }

    /// MOVE of a numeric-edited item to a number, or to another such item: the number
    /// which it shows, as the interpreter finds it from the symbols of its picture.
    fn de_edited(&mut self, sent: &Operand, from: &Place, to: &Place) -> Result<String> {
        let Kind::Edited(e) = &*from.kind else { unreachable!("an edited item") };
        let picture = from.item.and_then(|i| self.program.items[description_of(self.program, i)].picture.as_ref());
        let Some((digits, scale)) = picture.map(|p| (p.digits, p.scale)) else { return self.no(format!("the PICTURE of {}", from.name)) };
        if floating_of(to).is_some() {
            return self.no(format!("MOVE of the edited {} to a number in floating point", from.name));
        }
        let text = self.text(sent, 1)?.full;
        // [MF] DE-EDIT"1": its digits as they stand, as `Editing::with_digits_as_they_stand` has them.
        if e.ignores_picture() {
            let refused = cobaltite_ir::not_all_digits(&from.name, &self.program.settings.rules.unspecified);
            let code = format!("Cobol.digitsAsTheyStand({text}, {})", quoted_text(&refused));
            let value = Num::new(code, PRIMARY, Type::Big, power(from.size as u32) - 1, 0, false);
            let target = self.path(to)?;
            let code = if number_of(to).is_none() { self.edited(value, to) } else { self.stored(value, to, false)? };
            return Ok(assigned(&target, &code));
        }
        let code = format!("Cobol.{}({text}, {}, {scale})", if e.others_are_zero() { "deEditOrZero" } else { "deEdit" }, quoted(&e.codes()));
        // With P at its end the number which it shows is its digits times 10^-scale, which
        // `Cobol.deEdit` gives as a `BigDecimal` with that (negative) scale, as `Editing::number_by_symbols` of
        // the interpreter; as an integer it has the zeros which P stands for.
        let value = match scale < 0 {
            true => Num::new(format!("{code}.setScale(0)"), PRIMARY, Type::Big, (power(digits) - 1).saturating_mul(power(scale.unsigned_abs())), 0, true),
            false => Num::new(code, PRIMARY, Type::Big, power(digits) - 1, scale as u32, true),
        };
        let target = self.path(to)?;
        if number_of(to).is_none() {
            return Ok(assigned(&target, &self.edited(value, to)));
        }
        let code = self.stored(value, to, false)?;
        Ok(assigned(&target, &code))
    }

    /// [GC] `run.zoned-moves = "by-characters"`: the statement which refuses a MOVE of a zoned number whose characters
    /// are not all digits to `to`, before the statement of [`moved`](Self::moved), which moves its value. Only a number
    /// in an area can have other characters. To a target to which the interpreter does not move it, with the same text
    /// (`zoned_move_refused` of cobaltite-runtime); where the interpreter moves the characters or makes the sign of the
    /// source valid, which Java does not, with a text of Java. Binary items get the value, and items of characters the
    /// characters, as in the interpreter.
    ///
    /// `is_copy`: a copy of its characters is sent, which shares nothing with the target.
    pub fn zoned_move_guard(&mut self, from: &Operand, to: &Place, is_copy: bool) -> Result<Option<String>> {
        let Operand::Item(p) = from else { return Ok(None) };
        let Some(n) = number_of(p).filter(|n| matches!(n.repr, Repr::Zoned(_))) else { return Ok(None) };
        // As the run moves them: by the rule of the program it starts with (`run_unit.rs`).
        if self.world.run[self.id].zoned_moves != cobaltite_runtime::ZonedMoves::ByCharacters {
            return Ok(None);
        }
        let java = |what: &str| {
            format!(
                "not supported in Java: a MOVE of {}, a numeric item of USAGE DISPLAY {what}, to {}: GnuCOBOL moves its characters \
                 then (run.zoned-moves), which the interpreter and compiled programs do",
                p.name, to.name
            )
        };
        let throw = |text: &str| format!("throw new IllegalStateException({});", quoted(text.as_bytes()));
        let by_value = !moves_by_characters(&p.kind, &to.kind);
        // cobc 3.2 gives zeros or bytes of the source where the target shares bytes with it (ZONED_OVERLAP), also with
        // digits: where both places are known, and where they can be the same storage, which Java does not tell apart.
        let known = |q: &Place| q.subscripts.is_empty() && q.slides.is_none() && q.cut.is_none() && q.part.is_none();
        if !by_value && p.kind != to.kind && !is_copy {
            let text = if known(p) && known(to) && p.area == to.area {
                (p.address < to.address + to.size && to.address < p.address + p.size).then(|| cobaltite_runtime::ZONED_OVERLAP.to_string())
            } else {
                self.can_overlap(p, to).then(|| java("which can share bytes with the target"))
            };
            if let Some(text) = text {
                return Ok(Some(format!("if (true) {}", throw(&text))));
            }
        }
        // Only a number whose characters Java has (`tested_text`) can have characters which are not digits.
        let path = self.path(p)?;
        let Some(field) = self.tested_text(p, &path).map(|t| t.full) else { return Ok(None) };
        let Repr::Zoned(place) = n.repr else { unreachable!("is zoned") };
        let first = matches!(place, SignPlace::First | SignPlace::Leading);
        let separate = matches!(place, SignPlace::Leading | SignPlace::Trailing);
        // To items of characters the interpreter moves the characters, keeps a space where the sign is, and makes a sign
        // which is not valid valid in the source; Java's characters of a number have digits for them.
        if matches!(&*to.kind, Kind::Text | Kind::RightText) || matches!(&*to.kind, Kind::Edited(e) if !e.is_numeric) {
            if by_value {
                return Ok(None);
            }
            let Some(valid) = self.is_valid(&n, p)? else { return Ok(None) };
            return Ok(Some(format!("if (!{valid}) {}", throw(&java("whose characters are not all digits")))));
        }
        let text = match &*to.kind {
            Kind::Number(t) if !by_value => {
                let Some(valid) = self.is_valid(&n, p)? else { return Ok(None) };
                let mut code = format!("if (!{valid}) {}", throw(&java("whose characters are not all digits")));
                // A negative zero stays negative, as with cobc 3.2 (-000 to S999 gives 00p); Java's value has no sign then.
                if n.signed && t.signed {
                    code += &format!(" if (Cobol.zonedNegativeZero({field}, {first}, {separate})) {}", throw(&java("which is a negative zero")));
                }
                return Ok(Some(code));
            }
            kind => match cobaltite_runtime::zoned_move_refused(kind) {
                Some(what) => cobaltite_runtime::zoned_move_text(what),
                None => return Ok(None),
            },
        };
        let Some(valid) = self.is_valid(&n, p)? else { return Ok(None) };
        Ok(Some(format!("if (!{valid}) {}", throw(&text))))
    }

    /// [MF] HOST-NUMMOVE (HRCDRHCDIR8U): a `MOVE` of a numeric item of `USAGE DISPLAY` whose characters are not a
    /// valid number stops the program there, as the interpreter does; a valid number is moved as without the
    /// directive. The guard is the branch which `check_moved` of the IR puts before the MOVE, written with the MOVE
    /// here because a statement is translated from its syntax tree.
    pub fn host_num_move_guard(&mut self, from: &Operand, s: &Rc<Tree>) -> Result<Option<String>> {
        if !self.program.settings_at(s).host_num_move {
            return Ok(None);
        }
        let Operand::Item(p) = from else { return Ok(None) };
        // The IR asks nothing of a group move, as of READ INTO and WRITE FROM with NOIOCONV.
        let text = no_valid_number(&p.name);
        if !self.operations(s).iter().any(|o| matches!(o, cobaltite_ir::Operation::Fail(t) if *t == text)) {
            return Ok(None);
        }
        // A reference modification has characters of its own, which the guard of the IR does not check.
        if p.part.is_some() {
            return Ok(None);
        }
        // A MOVE to a group moves the characters of the source (`raw` of `move_to` of the IR), and keeps
        // the item of the number there: its number is taken from the item.
        let number = number_of(p).or_else(|| p.item.and_then(|i| crate::data::number_of_item(self.program, i)));
        let Some(n) = number.filter(|n| matches!(n.repr, Repr::Zoned(_))) else { return Ok(None) };
        // An item without characters in Java (a plain field, kept as a number) can only be a valid number.
        let Some(valid) = self.is_valid(&n, p)? else { return Ok(None) };
        Ok(Some(format!("if (!{valid}) Cobol.fail({});", crate::encoded::quoted_text(&text))))
    }

    /// The statement for `MOVE from TO to`.
    pub fn moved(&mut self, from: &Operand, to: &Place) -> Result<String> {
        // [MF] An external floating-point item as the sender or the receiver (HRLHLHPDF40G, HRLHLHPDFA02).
        if let Operand::Item(p) = from {
            if matches!(&*p.kind, Kind::ExternalFloat(_)) {
                return self.moved_from_external_float(from, p, to);
            }
        }
        if matches!(&*to.kind, Kind::ExternalFloat(_)) {
            return self.moved_to_external_float(from, to);
        }
        if let Some(held) = self.sent_float(from, to)? {
            return self.moved(&held, to);
        }
        // [GC] Characters which RETURN-CODE takes as digits, see `characters_as_cobc` in cobaltite-ir.
        if let Operand::Item(p) = from {
            let is_number = self.world.run[self.id].zoned_moves == cobaltite_runtime::ZonedMoves::ByCharacters
                && matches!(&*p.kind, Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)) && !n.signed);
            if is_number && !self.is_group(p) && p.item.is_some_and(|i| crate::data::number_of_item(self.program, i).is_none()) && number_of(to).is_some() {
                let characters = Operand::Item(Place { kind: std::rc::Rc::new(Kind::Text), ..p.clone() });
                let text = self.text(&characters, 1)?;
                let value = self.number_of_digits(&text);
                let target = self.path(to)?;
                return Ok(assigned(&target, &self.stored(value, to, false)?));
            }
        }
        if let Some(code) = self.moved_with_half(from, to)? {
            return Ok(code);
        }
        let is_edited = |p: &Place| matches!(&*p.kind, Kind::Edited(e) if e.is_numeric);
        if let Operand::Item(p) = from {
            if is_edited(p) && (is_edited(to) || matches!(&*to.kind, Kind::Number(_))) {
                return self.de_edited(from, p, to);
            }
        }
        if to.cut.is_some() {
            if let Some(code) = self.moved_beyond(from, to)? {
                return Ok(code);
            }
            let known = to.part.as_ref().and_then(|p| literal(p.length.as_ref()?)).map(|n| n as usize);
            let text = match (from, known) {
                (Operand::Figurative(f), None) if *f != Figurative::Space => {
                    let length = self.length_now(to)?;
                    self.repeated(f, &length, self.whole_size(to))?
                }
                _ => self.text(from, known.unwrap_or(1))?,
            };
            return self.moved_text(text, to);
        }
        if matches!(&*to.kind, Kind::NationalEdited(_)) && to.part.is_none() {
            return self.no(format!("MOVE to the national-edited item {}", to.name));
        }
        if to.cut.is_none() && matches!(&*to.kind, Kind::National | Kind::RightNational) {
            return if to.part.is_some() { self.moved_national_part(from, to) } else { self.moved_national(from, to) };
        }
        // Characters to a number with RM of Micro Focus, as to an item justified right, see `move_to`
        // in cobaltite-ir.
        let is_right = matches!(&*to.kind, Kind::RightText) && to.part.is_none() && to.cut.is_none() && !self.is_group(to);
        if let Some(n) = to.item.filter(|_| is_right).and_then(|i| self.format(i)) {
            let text = self.text(from, to.size)?;
            let number = Place { kind: std::rc::Rc::new(n.kind()), ..to.clone() };
            return self.put_bytes(&number, &format!("Cobol.right({}, {})", text.full, to.size));
        }
        if self.number_as_bytes(to).is_some() {
            let text = self.text(from, to.size)?;
            return self.moved_text(text, to);
        }
        let target = self.path(to)?;
        if floating_of(to).is_some() {
            let value = match from {
                Operand::Item(p) if Format::of(p).is_some() => match self.sent_number(from)? {
                    Some(n) => {
                        let form = cobaltite_runtime::Form { integer: 0, decimals: n.scale };
                        self.value = Some(n);
                        Expression::Value(form)
                    }
                    None => Expression::Item(p.clone()),
                },
                Operand::Number(n, _) => Expression::Number(*n),
                Operand::Figurative(Figurative::Zero) => Expression::Number(Decimal::ZERO),
                _ => return self.no(format!("this MOVE to {}", to.name)),
            };
            let code = match has_hexadecimal_floats(&self.ir.rules) {
                true => self.moved_hexadecimal(&value, to)?,
                // [MF] The nearest number, as `move_to` of cobaltite-runtime.
                false => self.floating(&value, to, self.ir.rules.rounds_moved_floats)?,
            };
            return Ok(assigned(&target, &code));
        }
        if let Operand::Item(p) = from {
            if p.is_float() && has_hexadecimal_floats(&self.ir.rules) {
                let value = self.moved_from_hexadecimal(p)?;
                return self.store_rounded(value, to);
            }
        }
        if number_of(to).is_some() {
            let value = self.moved_number(from, to)?;
            return Ok(assigned(&target, &self.stored(value, to, false)?));
        }
        if let Some(code) = self.moved_beyond(from, to)? {
            return Ok(code);
        }
        if let Some(part) = &to.part {
            // [GC] A part of a COMP-5 number without a sign and decimals is its bytes.
            let is_native_bytes = self.program.settings.rules.comp_5_characters == Some(cobaltite_rules::Comp5Characters::NumberWithoutLevel88)
                && to.item.and_then(|i| crate::data::number_of_item(self.program, i)).is_some_and(|n| matches!(n.repr, Repr::Native { .. }));
            if to.item.and_then(|i| crate::data::number_of_item(self.program, i)).is_some() && !is_native_bytes {
                return self.no(format!("setting some of the digits of {}", to.name));
            }
            let whole = self.whole_size(to);
            // `replaced` puts nothing into a part of no characters. In a record where a pointer says only the part has to be there.
            let (_, length, size) = self.bounds(part, whole)?;
            let text = match from {
                Operand::Figurative(f) if *f != Figurative::Space && size == whole => self.repeated(f, &length, whole)?,
                _ => self.text(from, size)?,
            };
            return self.moved_text(text, to);
        }
        if let Operand::Text(t) = from {
            if matches!(&*to.kind, Kind::Text) && t.len() > to.size {
                self.note(format!("{} has room for {} of these {} characters", to.name, to.size, t.len()));
                let code = Text::constant(&t[..to.size]).code;
                return Ok(self.set_text(to, &target, &code));
            }
        }
        if let Kind::Edited(e) = &*to.kind {
            if e.is_numeric {
                let mut n = self.moved_number(from, to)?;
                // [MF] The point UAR022, where the item shows signs; for the others it is zero there.
                if n.can_be_negative_zero && self.ir.rules.sign_of_zero != cobaltite_rules::SignOfZero::Kept {
                    n = n.without_sign_of_zero();
                }
                if n.can_be_negative_zero && e.has_sign() {
                    n = Num { code: format!("Cobol.movedToEdited({})", n.argument()), precedence: PRIMARY, can_be_negative_zero: false, ..n };
                }
                return Ok(assigned(&target, &self.edited(n, to)));
            }
        }
        let text = self.text(from, to.size)?;
        self.moved_text(text, to)
    }

    /// [MF] The BigDecimal of a numeric-edited item, as `de_edited` reads it.
    fn edited_big_decimal(&mut self, from: &Operand, p: &Place) -> Result<String> {
        let Kind::Edited(e) = &*p.kind else { unreachable!("an edited item") };
        let text = self.text(from, 1)?.full;
        if e.ignores_picture() {
            let refused = cobaltite_ir::not_all_digits(&p.name, &self.program.settings.rules.unspecified);
            return Ok(format!("Cobol.digitsAsTheyStand({text}, {})", quoted_text(&refused)));
        }
        let Some(picture) = p.item.and_then(|i| self.program.items[description_of(self.program, i)].picture.as_ref()) else {
            return self.no(format!("the PICTURE of {}", p.name));
        };
        let scale = picture.scale;
        let code = format!("Cobol.{}({text}, {}, {scale})", if e.others_are_zero() { "deEditOrZero" } else { "deEdit" }, quoted(&e.codes()));
        Ok(if scale < 0 { format!("{code}.setScale(0)") } else { code })
    }

    /// [MF] `MOVE from TO to` where `to` is an external floating-point item (HRLHLHPDFA02).
    fn moved_to_external_float(&mut self, from: &Operand, to: &Place) -> Result<String> {
        let Kind::ExternalFloat(ef) = &*to.kind else { unreachable!("an external floating-point item") };
        let target = self.path(to)?;
        let ext = ext_float_constructor(ef);
        let to_name = quoted_text(&to.name);
        let code = match from {
            Operand::Item(p) => match &*p.kind {
                Kind::Number(_) => {
                    let n = self.number(&Expression::Item(p.clone()))?;
                    format!("Cobol.externalFromNumber({}, {ext}, {to_name})", n.big())
                }
                Kind::Edited(e) if e.is_numeric => {
                    let value = self.edited_big_decimal(from, p)?;
                    format!("Cobol.externalFromNumber({value}, {ext}, {to_name})")
                }
                Kind::Floating(f) => {
                    let path = self.path(p)?;
                    match f {
                        Floating::Short => format!("Cobol.externalFromFloat32({path}, {ext}, {to_name})"),
                        Floating::Long => format!("Cobol.externalFromFloat64({path}, {ext}, {to_name})"),
                        _ => return self.no(format!("this MOVE to {}, from a hexadecimal floating-point item", to.name)),
                    }
                }
                Kind::ExternalFloat(src) => {
                    let path = self.path(p)?;
                    let src_ext = ext_float_constructor(src);
                    let from_name = quoted_text(&p.name);
                    format!("Cobol.externalFromExternal(Cobol.pad({path}, {}), {src_ext}, {ext}, {from_name}, {to_name})", p.size)
                }
                _ => return self.no(format!("this MOVE to {}", to.name)),
            },
            Operand::Number(n, _) => {
                let value = Num::literal(*n).big();
                format!("Cobol.externalFromNumber({value}, {ext}, {to_name})")
            }
            Operand::Figurative(Figurative::Zero) => format!("Cobol.externalFromNumber(BigDecimal.ZERO, {ext}, {to_name})"),
            _ => return self.no(format!("this MOVE to {}", to.name)),
        };
        Ok(assigned(&target, &code))
    }

    /// [MF] `MOVE from TO to` where `from` is an external floating-point item (HRLHLHPDFA02).
    fn moved_from_external_float(&mut self, from: &Operand, p: &Place, to: &Place) -> Result<String> {
        let Kind::ExternalFloat(src) = &*p.kind else { unreachable!("an external floating-point item") };
        let bytes = match self.sent_text(from, p.size)? {
            Some(t) => t.full,
            None => {
                let path = self.path(p)?;
                format!("Cobol.pad({path}, {})", p.size)
            }
        };
        let src_ext = ext_float_constructor(src);
        let from_name = quoted_text(&p.name);
        let to_name = quoted_text(&to.name);
        let target = self.path(to)?;
        let code = match &*to.kind {
            Kind::Number(_) => {
                let code = format!("Cobol.externalToNumber({bytes}, {src_ext}, {from_name}, {to_name})");
                let value = Num::new(code, PRIMARY, Type::Big, u128::MAX, 200, true);
                self.stored(value, to, false)?
            }
            Kind::Edited(e) if e.is_numeric => {
                let code = format!("Cobol.externalToNumber({bytes}, {src_ext}, {from_name}, {to_name})");
                let value = Num::new(code, PRIMARY, Type::Big, u128::MAX, 0, true);
                self.edited(value, to)
            }
            Kind::Floating(f) => {
                let method = match f {
                    Floating::Short => "externalToComp1",
                    Floating::Long => "externalToComp2",
                    _ => return self.no(format!("this MOVE from {}", p.name)),
                };
                format!("Cobol.{method}({bytes}, {src_ext}, {from_name}, {to_name})")
            }
            Kind::ExternalFloat(dst) => {
                let dst_ext = ext_float_constructor(dst);
                format!("Cobol.externalFromExternal({bytes}, {src_ext}, {dst_ext}, {from_name}, {to_name})")
            }
            _ => return self.no(format!("this MOVE from {}", p.name)),
        };
        Ok(assigned(&target, &code))
    }

    /// Whether an operand is national characters (`Kind::is_national`, `Operand::National`).
    fn is_national_operand(&self, o: &Operand) -> bool {
        match o {
            Operand::National(_) | Operand::Figurative(Figurative::AllNational(_)) => true,
            Operand::Item(p) => p.kind.is_national(),
            _ => false,
        }
    }

    /// `MOVE from TO to` where `to` holds national characters in UTF-16 with the first byte first
    /// (cobaltite-runtime `moves::move_to`, `Kind::National` and `Kind::RightNational`).
    fn moved_national(&mut self, from: &Operand, to: &Place) -> Result<String> {
        let target = self.path(to)?;
        let (size, right) = (to.size, matches!(&*to.kind, Kind::RightNational));
        let code = match from {
            Operand::National(t) => format!("Cobol.nationalPad({}, {size}, {right})", quoted(t)),
            Operand::Figurative(Figurative::AllNational(t)) => format!("Cobol.nationalAll({}, {size})", quoted(t)),
            Operand::Figurative(f) => match f {
                Figurative::Space => format!("Cobol.nationalOf(\" \".repeat({}), {size}, {right})", size / 2),
                Figurative::Zero => format!("Cobol.nationalOf(\"0\".repeat({}), {size}, {right})", size / 2),
                Figurative::Quote => format!("Cobol.nationalOf(\"\\\"\".repeat({}), {size}, {right})", size / 2),
                Figurative::HighValue => format!("Cobol.nationalPad({}.repeat({}), {size}, {right})", quoted(&[0xFF, 0xFF]), size / 2),
                Figurative::LowValue => format!("Cobol.nationalPad({}.repeat({}), {size}, {right})", quoted(&[0, 0]), size / 2),
                _ => return self.no(format!("MOVE of this figurative constant to the national item {}", to.name)),
            },
            Operand::Item(p) if p.kind.is_national() => format!("Cobol.nationalPad({}, {size}, {right})", self.text(from, size)?.full),
            _ => {
                let text = self.text(from, size)?;
                format!("Cobol.nationalOf({}, {size}, {right})", text.full)
            }
        };
        // A group with GROUP-USAGE NATIONAL gets them as an elementary item does.
        Ok(if self.is_group(to) { self.set_text(to, &target, &code) } else { assigned(&target, &code) })
    }

    /// The same for the characters which reference modification names.
    fn moved_national_part(&mut self, from: &Operand, to: &Place) -> Result<String> {
        let (length, right) = (self.bounds(to.part.as_ref().expect("a part"), self.whole_size(to))?.1, matches!(&*to.kind, Kind::RightNational));
        let code = match from {
            Operand::Figurative(f) => format!("Cobol.nationalAll({}, {length})", self.national_unit(f)?),
            Operand::National(t) => format!("Cobol.nationalPad({}, {length}, {right})", quoted(t)),
            Operand::Item(p) if p.kind.is_national() => format!("Cobol.nationalPad({}, {length}, {right})", self.text(from, to.size)?.full),
            _ => format!("Cobol.nationalOf({}, {length}, {right})", self.text(from, to.size)?.full),
        };
        self.moved_text(Text { varies: true, ..Text::known(code, to.size) }, to)
    }

    /// The statement which puts national characters, `code` with their bytes, into an item as MOVE does.
    pub(crate) fn moved_national_bytes(&mut self, code: &str, to: &Place) -> Result<String> {
        if !matches!(&*to.kind, Kind::National | Kind::RightNational) || to.cut.is_some() {
            return self.no(format!("STRING, UNSTRING or INSPECT into {}, which is not an item of national characters of one length", to.name));
        }
        let right = matches!(&*to.kind, Kind::RightNational);
        if let Some(part) = &to.part {
            let length = self.bounds(part, self.whole_size(to))?.1;
            return self.moved_text(Text { varies: true, ..Text::known(format!("Cobol.nationalPad({code}, {length}, {right})"), to.size) }, to);
        }
        let target = self.path(to)?;
        let code = format!("Cobol.nationalPad({code}, {}, {right})", to.size);
        Ok(if self.is_group(to) { self.set_text(to, &target, &code) } else { assigned(&target, &code) })
    }

    /// The national characters which a figurative constant repeats, as a Java string of their bytes.
    fn national_unit(&self, f: &Figurative) -> Result<String> {
        let size = match f {
            Figurative::All(t) => cobaltite_runtime::national(t).map_or(0, |t| t.len()),
            Figurative::AllNational(t) => t.len(),
            _ => 2,
        };
        match cobaltite_runtime::national_figurative(f, size) {
            Ok(bytes) if !bytes.is_empty() => Ok(quoted(&bytes)),
            _ => self.no("this figurative constant with national characters"),
        }
    }

    /// The order of two operands of which one has national characters, below, above or equal to 0. A figurative constant
    /// is as long as the other one (`compare_national` of cobaltite-runtime).
    fn national_order(&mut self, a: &Operand, b: &Operand) -> Result<String> {
        match (a, b) {
            (_, Operand::Figurative(f)) => {
                let (unit, (code, national)) = (self.national_unit(f)?, self.national_side(a)?);
                Ok(format!("Cobol.compareNationalAll({code}, {national}, {unit})"))
            }
            (Operand::Figurative(f), _) => {
                let (unit, (code, national)) = (self.national_unit(f)?, self.national_side(b)?);
                Ok(format!("-Cobol.compareNationalAll({code}, {national}, {unit})"))
            }
            _ => {
                let ((a, a_national), (b, b_national)) = (self.national_side(a)?, self.national_side(b)?);
                Ok(format!("Cobol.compareNational({a}, {a_national}, {b}, {b_national})"))
            }
        }
    }

    /// An operand of a comparison with national characters: its bytes as a Java string, and whether
    /// they are national ones already.
    fn national_side(&mut self, o: &Operand) -> Result<(String, bool)> {
        match o {
            Operand::National(t) => Ok((quoted(t), true)),
            Operand::Item(p) if p.kind.is_national() => Ok((self.text_of(p)?.full, true)),
            _ => {
                let text = self.text(o, 1)?;
                Ok((text.full, false))
            }
        }
    }

    /// A text in the part of an item.
    fn replaced(&mut self, text: Text, to: &Place) -> Result<String> {
        let target = self.path(to)?;
        let part = to.part.as_ref().expect("a part");
        let whole = self.whole_size(to);
        let (start, length, _) = self.bounds(part, whole)?;
        let old = self.text_of(&Place { part: None, size: whole, ..to.clone() })?;
        let source = if self.is_group(to) { old.full } else { old.code };
        let method = if part.may_be_empty { "replaceOrNone" } else { "replace" };
        if to.item.is_some_and(|i| crate::data::number_of_item(self.program, i).is_some()) {
            // Only one whose characters Java has can get others than digits.
            let own = to.item.filter(|i| self.fields.areas.tested.contains(i)).and_then(|_| text_of_number(&target).zip(characters_setter(&target)));
            let Some((old, setter)) = own else { return self.no(format!("setting some of the digits of {}", to.name)) };
            return Ok(format!("{setter}Cobol.{method}({old}, {whole}, {start}, {length}, {}))", text.code));
        }
        let new = format!("Cobol.{method}({source}, {whole}, {start}, {length}, {})", text.code);
        Ok(self.set_text(to, &target, &new))
    }

    /// [MF] A MOVE to a part which can go beyond its item of LINKAGE: into the storage there.
    fn moved_beyond(&mut self, from: &Operand, to: &Place) -> Result<Option<String>> {
        let Some(part) = to.part.as_ref().filter(|part| part.can_leave_item) else { return Ok(None) };
        let Some(area) = self.based_part(to)? else { return Ok(None) };
        let known = part.length.as_ref().and_then(literal).and_then(|n| usize::try_from(n).ok());
        Ok(Some(match (from, known) {
            // A long one is made when the program runs, and is no literal in the class.
            (Operand::Figurative(f), known) if *f != Figurative::Space && known.is_none_or(|n| n > 1000) => {
                let unit = if let Figurative::All(t) = f { t.clone() } else { figurative_bytes(f, 1) };
                format!("Cobol.fill({area}, {})", quoted(&unit))
            }
            _ => format!("{area}.set({})", self.text(from, known.unwrap_or(1).min(UNBOUNDED))?.code),
        }))
    }

    /// The statement for a MOVE of characters.
    pub fn moved_text(&mut self, text: Text, to: &Place) -> Result<String> {
        if to.part.is_some() || to.cut.is_some() {
            // Only these characters are put there, and the others can stay undefined.
            if let Some(area) = self.watched_area(to)? {
                return Ok(format!("{area}.set({})", text.code));
            }
            if let Some(area) = self.based_part(to)? {
                return Ok(format!("{area}.set({})", text.code));
            }
        }
        if to.part.is_some() && to.cut.is_none() {
            return self.replaced(text, to);
        }
        if let Some(cut) = &to.cut {
            // What is after its end stays as it is.
            let length = self.length_after(0, to, cut)?;
            let all = Place { cut: None, part: None, size: self.whole_size(to), ..to.clone() };
            if let Some(area) = self.area_in_use(to)? {
                self.note_numbers(&all);
                if let Some(part) = &to.part {
                    let (start, size, _) = self.part_with_cut(to, part, cut)?;
                    return Ok(format!("Cobol.partInUse({area}, {length}, {start}, {size}).set({})", text.code));
                }
                return Ok(format!("Cobol.setInUse({area}, {length}, {})", text.code));
            }
            let (target, old) = (self.path(&all)?, self.text_of(&all)?.full);
            self.note_numbers(&all);
            if let Some(part) = &to.part {
                let (start, size, _) = self.part_with_cut(to, part, cut)?;
                let code = format!("Cobol.replaceUsed({old}, {length}, {start}, {size}, {})", text.code);
                return Ok(self.set_text(&all, &target, &code));
            }
            return Ok(self.set_text(&all, &target, &format!("Cobol.replaceStart({old}, {length}, {})", text.code)));
        }
        if let Some(n) = self.number_as_bytes(to) {
            let is_digits = matches!(n, Format::Fixed(n, _) if n.scale == 0 && !n.signed && matches!(n.repr, Repr::Zoned(_)));
            // A number which can have any characters gets them as they are, as from a group ("Group
            // moves", p. 405 of the Language Reference of 6.4), not their value.
            let is_tested = to.item.is_some_and(|i| self.fields.areas.tested.contains(&i));
            let is_plain = is_digits && text.size == to.size && !is_tested;
            let number = Place { kind: std::rc::Rc::new(n.kind()), ..to.clone() };
            if is_plain {
                return self.moved_text(text, &number);
            }
            let size = to.size;
            let code = match text.size.cmp(&size) {
                std::cmp::Ordering::Equal if !text.varies => text.full,
                std::cmp::Ordering::Greater => format!("Cobol.pad(Cobol.left({}, {size}), {size})", text.full),
                _ => format!("Cobol.pad({}, {size})", text.code),
            };
            return self.put_bytes(&number, &code);
        }
        let target = self.path(to)?;
        if number_of(to).is_some() {
            let value = self.number_in(&text, to);
            return Ok(assigned(&target, &self.stored(value, to, false)?));
        }
        Ok(match &*to.kind {
            Kind::Edited(e) if e.is_numeric => {
                let value = self.number_in(&text, to);
                assigned(&target, &self.edited(value, to))
            }
            Kind::Edited(_) => assigned(&target, &format!("Cobol.editText({}, \"{}\")", text.full, self.picture(to))),
            Kind::RightText => assigned(&target, &format!("Cobol.right({}, {})", text.full, to.size)),
            _ => {
                if !text.is_constant || text.code == "\"\"" {
                    self.note_numbers(to);
                }
                let code = if text.size > to.size {
                    if text.size != UNBOUNDED {
                        self.note(format!("{} has room for {} of {} characters", to.name, to.size, text.size));
                    }
                    format!("Cobol.left({}, {})", text.code, to.size)
                } else if self.is_group(to) && !text.is_constant {
                    text.full
                } else {
                    text.code
                };
                self.set_text(to, &target, &code)
            }
        })
    }

    /// The number which an operand is when it is moved to the number `to`.
    fn moved_number(&mut self, from: &Operand, to: &Place) -> Result<Num> {
        let is_text = match from {
            Operand::Item(p) => matches!(&*p.kind, Kind::Text | Kind::RightText) || matches!(&*p.kind, Kind::Edited(e) if !e.is_numeric),
            Operand::Text(t) => !t.iter().all(u8::is_ascii_digit),
            Operand::Function(f) => !f.is_national,
            _ => false,
        };
        if !is_text {
            return self.numeric(from);
        }
        let text = self.text(from, 1)?;
        Ok(self.number_in(&text, to))
    }

    /// The number which some characters are when they are moved to the number `to`: [GC] as `characters_moved` of
    /// cobaltite-runtime makes it.
    fn number_in(&self, text: &Text, to: &Place) -> Num {
        let (scale, is_zoned_integer) = match &*to.kind {
            Kind::Number(n) => (n.scale, matches!(n.repr, Repr::Zoned(_) | Repr::National(_)) && n.scale <= 0),
            Kind::Edited(e) | Kind::NationalEdited(e) => (e.scale(), false),
            _ => return self.number_of_digits(text),
        };
        if self.world.run[self.id].zoned_moves != cobaltite_runtime::ZonedMoves::ByCharacters {
            return self.number_of_digits(text);
        }
        let scale = scale.clamp(0, 38) as u32;
        let max = power((text.size as u32).min(38 - scale) + scale) - 1;
        Num::new(format!("Cobol.movedCharacters({}, {scale}, {is_zoned_integer}, {})", text.full, self.ir.comma_is_point), PRIMARY, Type::Big, max, scale, true)
    }

    /// Some characters as an unsigned integer of their last 31, [MF] 38.
    fn number_of_digits(&self, text: &Text) -> Num {
        // [MF] A number has up to 38 digits (HRLHLHPDF40G).
        let is_mf = self.ir.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus;
        let most = if is_mf { 38 } else { 31 };
        let max = power(text.size.min(most) as u32) - 1;
        let code = if is_mf && text.size > 31 { format!("Cobol.number({}, 38)", text.full) } else { format!("Cobol.number({})", text.full) };
        Num::new(code, PRIMARY, Type::Big, max, 0, false)
    }

    pub fn set_text(&mut self, to: &Place, target: &str, code: &str) -> String {
        if self.is_report_line(to) {
            return format!("{target}.set({code})");
        }
        if self.is_group(to) {
            self.fields.set_as_text.insert(to.item.expect("a group"));
            format!("{target}.set({code})")
        } else {
            assigned(target, code)
        }
    }

    /// The picture of an edited item, as it is written.
    fn picture(&self, p: &Place) -> String {
        let picture = match p.item {
            Some(i) => self.program.items[description_of(self.program, i)].picture.as_ref().map(|p| p.text.clone()),
            // Such as an item of a report.
            None => match &*p.kind {
                Kind::Edited(e) | Kind::NationalEdited(e) => Some(e.picture().to_string()),
                _ => None,
            },
        };
        picture.map(|p| p.replace('\\', "\\\\")).unwrap_or_default()
    }

    /// A number in a numeric-edited item.
    pub fn edited(&mut self, n: Num, p: &Place) -> String {
        let blank_when_zero = match (p.item, &*p.kind) {
            (Some(i), _) => self.program.items[description_of(self.program, i)].blank_when_zero,
            (None, Kind::Edited(e)) => e.blank_when_zero(),
            (None, _) => false,
        };
        // The symbols of its picture, as the interpreter edits by them (`Editing::edit_by_symbols`).
        let (Kind::Edited(e) | Kind::NationalEdited(e)) = &*p.kind else { unreachable!("a numeric-edited item") };
        let (digits, scale) = edited_size(e, p.item.and_then(|i| self.program.items[description_of(self.program, i)].picture.as_ref()));
        let more = format!(", {}, {digits}, {scale}, {blank_when_zero}", quoted(&e.codes()));
        // In an arithmetic statement without ON SIZE ERROR a size error leaves its value undefined
        // (Micro Focus: yaGIFm~isanvDJYFRzN45g), which ends the run, as `statements::check_result` of
        // cobaltite-runtime does.
        let undefined = match (self.unchecked.undefined_for(&p.kind), &*p.kind) {
            (Some(why), Kind::Edited(e) | Kind::NationalEdited(e)) => Some((why, e.digits_before_point())),
            _ => None,
        };
        if let (Some((why, _)), Some(literal)) = (undefined, n.literal) {
            let fault = cobaltite_runtime::statements::check_result(&p.kind, p.size, &literal, false, false, self.unchecked);
            if fault.is_err() {
                let text = quoted(cobaltite_runtime::Fault::Undefined(why).to_string().as_bytes());
                return format!("Cobol.edit(Cobol.undefinedBig({text}){more})");
            }
        }
        let value = if n.kind == Type::Big || n.literal.is_some() { n.big() } else { n.code };
        let value = match undefined {
            Some((why, digits)) if n.literal.is_none() => {
                let text = quoted(cobaltite_runtime::Fault::Undefined(why).to_string().as_bytes());
                format!("Cobol.undefined({value}, {digits}, {text})")
            }
            _ => value,
        };
        format!("Cobol.edit({value}{more})")
    }

    /// What is moved to a number.
    pub(crate) fn numeric(&mut self, from: &Operand) -> Result<Num> {
        let is_number = matches!(from, Operand::Item(p) if Format::of(p).is_some());
        if let Some(n) = if is_number { self.sent_number(from)? } else { None } {
            return Ok(n);
        }
        match from {
            Operand::Number(n, _) => Ok(Num::literal(*n)),
            Operand::Figurative(Figurative::Zero) => Ok(Num::literal(Decimal::ZERO)),
            Operand::Item(p) if Format::of(p).is_some() => self.number(&Expression::Item(p.clone())),
            Operand::Text(t) if t.len() <= 18 && t.iter().all(u8::is_ascii_digit) => {
                let text = std::str::from_utf8(t).expect("digits");
                Ok(Num::literal(Decimal::parse(text).expect("digits")))
            }
            _ => {
                let mut text = self.text(from, 1)?;
                // National characters are those of the same ones in ASCII, as `narrow` of national.rs.
                if self.is_national_operand(from) {
                    let narrow = format!("Cobol.narrow({})", text.full);
                    text = Text { code: format!("Cobol.strip({narrow})"), full: narrow, size: text.size / 2, ..text };
                }
                Ok(self.number_of_digits(&text))
            }
        }
    }

    /// What DISPLAY shows.
    /// The number as it is described, if it has decimals: GnuCOBOL shows it
    /// as the integer it is kept as.
    fn with_decimals(&self, p: &Place) -> Option<Number> {
        p.item.and_then(|i| crate::data::number_of_item(self.program, i)).filter(|n| n.scale != 0)
    }

    /// What DISPLAY shows of a number without making it readable.
    fn shown_as_stored(&mut self, n: &Number, p: &Place) -> Result<String> {
        let unsupported = match style(&self.ir.rules) {
            Style::DigitsAndSign => Some("digits-and-sign"),
            s if s.follows_micro_focus() && matches!(n.repr, Repr::National(_)) => Some("micro-focus"),
            // [MF] It is converted to USAGE DISPLAY, of the size after the conversion (HRLHLHPDF80D),
            // and P is no character of it (HRLHLHPDF40G): of a number with P only the digits which its
            // field holds, without the zeros which P stands for and without a point, as `display_as`
            // in moves.rs of cobaltite-runtime shows them.
            // DISPSIGN"COMPAT" (GUID-D16C5A95): a zoned number is shown as for IBM.
            Style::MicroFocusCompat if n.signed && matches!(n.repr, Repr::Zoned(_)) => None,
            // At 3.0 a dialect of the mainframe has an included sign "shown exactly as stored" (release notes of Visual COBOL 3.0, 2879364).
            Style::MicroFocusAsStored if n.signed && matches!(n.repr, Repr::Zoned(SignPlace::First | SignPlace::Last)) => return Ok(self.bytes_of(p)?.full),
            // COMP-3 with a sign as DISPSIGN"COMPAT" has it (UDT078) never comes here in a program which is translated: UDI076 refuses it with
            // SIGN"ASCII", and rules.rs the program with SIGN"EBCDIC".
            s if s.follows_micro_focus() => return self.shown_by_micro_focus(&storage(*n), p),
            _ => None,
        };
        if let Some(value) = unsupported {
            return self.no(by_rule(&format!("DISPLAY of {}", p.name), "display-numbers", value));
        }
        // Of a number with P its field has only the digits: that is what DISPLAY shows.
        let stored = storage(*n);
        // [IBM] DISPSIGN(SEP), [HI] URR070: the digits are those of a number as it is stored, the sign is a character of its own.
        let has_own_sign = n.signed && style(&self.ir.rules) == Style::SignInFront;
        let [zoned, field_method, binary] = match has_own_sign {
            true => ["displaySignFirst", "displaySignFirstField", "displayBinarySignFirst"],
            false => ["display", "displayField", "displayBinary"],
        };
        if let Some(field) = self.shown_field(&stored, p)? {
            return Ok(field.replacen("showField", field_method, 1));
        }
        if self.field_type_of(&stored, p).is_none() {
            return self.no(format!("the PICTURE of {}", p.name));
        }
        let path = self.path(p)?;
        Ok(match stored.repr {
            Repr::Zoned(_) => format!("Cobol.{zoned}({path}, {})", crate::stored::picture(&stored).expect("has a type")),
            _ => format!("Cobol.{binary}({path}, \"{}\")", shown(&stored, p.size)),
        })
    }

    /// What DISPLAY shows of a number with P in its picture, which can be read
    /// (run.display-numbers = "readable"): its digits, with the zeros which P
    /// stands for or the point before them, as the interpreter shows it
    /// (`display` in moves.rs of cobaltite-runtime). A zoned field which is no
    /// number is shown as it is.
    fn shown_scaled(&mut self, n: &Number, p: &Place) -> Result<String> {
        let stored = storage(*n);
        if self.field_type_of(&stored, p).is_none() {
            return self.no(format!("the PICTURE of {}", p.name));
        }
        let mut picture = crate::numbers::shown_scaled(n, p.size);
        if n.signed && n.repr == Repr::Zoned(SignPlace::Trailing) {
            picture = picture.replace('S', "") + "+";
        }
        let path = self.path(p)?;
        if let Some(text) = self.tested_text(p, &path).filter(|_| matches!(n.repr, Repr::Zoned(_))) {
            let Some(digits) = crate::stored::picture(&stored) else { return self.no(format!("the PICTURE of {}", p.name)) };
            return Ok(format!("Cobol.showScaledField({}, {digits}, \"{picture}\", {})", text.full, n.scale));
        }
        Ok(format!("Cobol.showScaled({path}, \"{picture}\", {})", n.scale))
    }

    /// What DISPLAY shows of a number for Micro Focus (run.display-numbers = "micro-focus"):
    /// its digits, and a sign after them, or before them if it is leading or not zoned. Binary numbers
    /// which are not cut to their picture have one digit more. With DISPSIGN"SEP" (GUID-D16C5A95, "micro-focus-sep")
    /// the digits are the same and the sign is always in front.
    fn shown_by_micro_focus(&mut self, n: &Number, p: &Place) -> Result<String> {
        let method = match n.signed && style(&self.ir.rules) == Style::MicroFocusSep {
            true => "displaySignFirst",
            false => "displayDigits",
        };
        if let Some(field) = self.shown_field(n, p)? {
            return Ok(field.replacen("showField", &format!("{method}Field"), 1));
        }
        if self.field_type_of(n, p).is_none() {
            return self.no(format!("the PICTURE of {}", p.name));
        }
        let picture = match n.repr {
            Repr::Zoned(_) => crate::stored::picture(n).expect("has a type"),
            _ => {
                let width = match n.repr {
                    Repr::Binary | Repr::Integer { .. } => n.digits,
                    Repr::Native { .. } | Repr::Wrapped { .. } | Repr::WholeBinary => n.digits_shown(p.size) + 1,
                    _ => n.digits,
                };
                let scale = n.scale as u32;
                let nines = |count: u32| if count == 0 { String::new() } else { format!("9({count})") };
                let point = if scale > 0 { "V" } else { "" };
                format!("\"{}{}{point}{}\"", if n.signed { "+" } else { "" }, nines(width.saturating_sub(scale)), nines(scale))
            }
        };
        Ok(format!("Cobol.{method}({}, {picture})", self.path(p)?))
    }

    pub fn displayed(&mut self, o: &Operand) -> Result<String> {
        match o {
            Operand::Text(t) | Operand::Figurative(Figurative::All(t)) => Ok(quoted(t)),
            Operand::National(t) | Operand::Figurative(Figurative::AllNational(t)) => Ok(quoted(t)),
            Operand::Figurative(f) => Ok(quoted(&figurative_bytes(f, 1))),
            Operand::Item(p) if matches!(&*p.kind, Kind::Pointer(_)) => self.shown_pointer(p),
            Operand::Item(p) if p.is_float() && style(&self.ir.rules).follows_micro_focus() && floating_of(p).is_some_and(|k| !k.is_hexadecimal()) => Ok(format!("Cobol.showWithExponent({})", self.path(p)?)),
            Operand::Item(p) if p.is_float() && style(&self.ir.rules).follows_micro_focus() => {
                self.no(by_rule(&format!("DISPLAY of {}", p.name), "display-numbers", "micro-focus"))
            }
            Operand::Item(p) if p.is_float() => {
                let (path, kind) = (self.path(p)?, floating_of(p).expect("is in floating point"));
                Ok(if kind.is_hexadecimal() {
                    format!("{path}.show({})", crate::hexadecimal::digits(kind).1)
                } else {
                    format!("Cobol.show({path})")
                })
            }
            Operand::Item(p) if self.ir.comma_is_point && style(&self.ir.rules) == Style::Readable && (number_of(p).is_some_and(|n| n.scale != 0) || self.with_decimals(p).is_some()) => {
                self.no(format!("DISPLAY of {}, which has decimals, with DECIMAL-POINT IS COMMA", p.name))
            }
            Operand::Item(p) => match number_of(p) {
                Some(n) if is_scaled(&n) && style(&self.ir.rules) == Style::Readable => self.shown_scaled(&n, p),
                Some(n) if matches!(n.repr, Repr::Integer { .. }) && self.with_decimals(p).is_some() => {
                    let described = self.with_decimals(p).expect("has them");
                    if self.field_type_of(&described, p).is_none() {
                        return self.no(format!("the PICTURE of {}", p.name));
                    }
                    if style(&self.ir.rules) != Style::Readable {
                        return self.no(by_rule(&format!("DISPLAY of {}, which has decimals,", p.name), "display-comp-5", "as-integer"));
                    }
                    Ok(format!("Cobol.show({}.movePointRight({}), \"{}\")", self.path(p)?, described.scale, shown(&n, p.size)))
                }
                Some(n) if style(&self.ir.rules) != Style::Readable && (n.signed || n.scale != 0 || (style(&self.ir.rules) == Style::DigitsAndSign || style(&self.ir.rules).follows_micro_focus())) => {
                    self.shown_as_stored(&n, p)
                }
                Some(n) if self.shown_field(&n, p)?.is_some() => Ok(self.shown_field(&n, p)?.expect("is there")),
                Some(n) if self.field_type_of(&n, p).is_some() => {
                    let mut picture = shown(&n, p.size);
                    if n.signed && n.repr == Repr::Zoned(SignPlace::Trailing) {
                        picture = picture.replace('S', "") + "+";
                    }
                    // [GC] A binary item cut to its picture shows only the digits of the picture, even when its bytes
                    // hold more (as `display` in moves.rs of cobaltite-runtime).
                    if n.repr == Repr::Binary && self.ir.unused_half == cobaltite_runtime::UnusedHalf::LeftOut && n.digits <= 18 && style(&self.ir.rules) == Style::Readable {
                        let limit = power(n.digits);
                        if limit <= i64::MAX as u128 {
                            return Ok(format!("Cobol.showCut({}, {limit}L, \"{picture}\")", self.path(p)?));
                        }
                    }
                    Ok(format!("Cobol.show({}, \"{picture}\")", self.path(p)?))
                }
                Some(_) => self.no(format!("the PICTURE of {}", p.name)),
                None => Ok(self.text_of(p)?.full),
            },
            Operand::Function(f) => Ok(self.text_function(f)?.full),
            Operand::Number(..) => unreachable!("is displayed as it is written"),
        }
    }

    // -- conditions ----------------------------------------------------------

    pub fn test(&mut self, c: &Condition, negated: bool) -> Result<Test> {
        let checks = self.looks_of_comparison(c)?;
        let test = self.test_itself(c, negated)?;
        let checks = (!checks.is_empty()).then(|| checks.join(" && "));
        Ok(match checks {
            Some(checks) => Test { code: format!("{checks} && {}", test.at(AND)), precedence: AND },
            None => test,
        })
    }

    fn test_itself(&mut self, c: &Condition, negated: bool) -> Result<Test> {
        if let Some(named) = self.named(c, negated)? {
            // Of several comparisons with one item; `test` has the looks of a single one.
            let prefix = if matches!(c, Condition::And(..) | Condition::Or(..)) { self.looks_of_named(c)? } else { Vec::new() };
            return Ok(match prefix.is_empty() {
                true => named,
                false => Test { code: format!("{} && {}", prefix.join(" && "), named.at(AND)), precedence: AND },
            });
        }
        let relation = |r: &Relation| if negated { r.inverse() } else { *r };
        Ok(match c {
            Condition::Always(b) => Test { code: (*b != negated).to_string(), precedence: SIMPLE },
            Condition::Observed { inner, .. } => self.test(inner, negated)?,
            Condition::Not(c) => self.test(c, !negated)?,
            Condition::And(a, b) | Condition::Or(a, b) => {
                let is_and = matches!(c, Condition::And(..));
                // What does not matter, as from WHEN ANY.
                let other = match (&**a, &**b) {
                    (Condition::Always(x), o) | (o, Condition::Always(x)) if *x == is_and => Some(o),
                    _ => None,
                };
                if let Some(other) = other {
                    return self.test(other, negated);
                }
                let (a, b) = (self.test(a, false)?, self.test(b, false)?);
                let (sign, precedence) = if is_and { ("&&", AND) } else { ("||", OR) };
                let code = format!("{} {sign} {}", a.at(precedence), b.at(precedence));
                if negated { Test::simple(format!("({code})"), true) } else { Test { code, precedence } }
            }
            Condition::Numbers(a, r, b) if has_hexadecimal_floats(&self.ir.rules) && (a.is_float() || b.is_float()) => {
                self.compare_hexadecimal(a, relation(r), b)?
            }
            Condition::Numbers(a, r, b) => {
                let halves = self.compared_halves(a, b)?;
                let test = if is_about_the_same(&self.ir.rules, a, b) {
                    self.compare_floating(a, relation(r), b)?
                } else {
                    let (a, b) = (self.number(a)?, self.number(b)?);
                    compare_numbers(a, relation(r), b)
                };
                match halves {
                    Some(halves) => Test::simple(format!("Cobol.compared({}, {halves})", test.code), false),
                    None => test,
                }
            }
            Condition::Texts(a, r, b) => {
                if self.is_national_operand(a) || self.is_national_operand(b) {
                    let order = self.national_order(a, b)?;
                    return Ok(Test::relation(order, relation(r), "0"));
                }
                let (a, b) = self.compared_texts(a, b)?;
                compare_texts(a, relation(r), b, self.collation(), self.has_native_order())
            }
            // [MF] A THRU in the order of NATIVE"EBCDIC", by `Cobol.Order.mayBeBetween`.
            Condition::MayBeBetween { low, high } => {
                let mut all = Vec::new();
                for (subject, bound, mixed) in std::iter::once(low).chain(high) {
                    let (sides, space) = match mixed {
                        Some(mixed) => (self.mixed_sides(subject, bound)?, quoted(&mixed.space)),
                        None => {
                            let (a, b) = self.compared_texts(subject, bound)?;
                            ([a.code, b.code], "null".to_string())
                        }
                    };
                    all.extend(sides);
                    all.push(space);
                }
                let order = self.collation().map(|(order, _)| order.to_string()).expect("only the native order has it");
                Test::simple(format!("{order}.mayBeBetween({})", all.join(", ")), negated)
            }
            // [MF] DBSPACE"MIXED" (HRCDRHCDIR2J), by `Cobol.compareMixed`, its own implementation of `compare_mixed` of
            // cobaltite-runtime: SPACE is null, the others with all their characters. Lowering lets only SPACE, alphanumeric
            // items, literals and functions be here, and Java refuses items of class DBCS.
            Condition::MixedTexts(a, r, b, mixed) => {
                let sides = self.mixed_sides(a, b)?;
                let order = self.collation().map_or_else(|| "null".to_string(), |(order, _)| order.to_string());
                let undefined = if mixed.defined { "null".to_string() } else { quoted(cobaltite_runtime::MIXED_SPACES.as_bytes()) };
                // The relation, by the codes of `relation_holds` of cobaltite-runtime.
                let r = relation(r);
                let code = [Relation::Less, Relation::LessOrEqual, Relation::Equal, Relation::NotEqual, Relation::GreaterOrEqual, Relation::Greater]
                    .iter()
                    .position(|x| *x == r)
                    .expect("is one");
                let code = format!("Cobol.compareMixed({}, {}, {order}, {}, {undefined}, {code})", sides[0], sides[1], quoted(&mixed.space));
                Test::relation(code, r, "0")
            }
            Condition::Class(p, class) => {
                if let Some(n) = number_of(p) {
                    return Ok(match self.is_valid(&n, p)? {
                        Some(valid) => Test::simple(valid, negated),
                        // A number which Java keeps as a number, without its characters, is only digits.
                        None => Test { code: (!negated).to_string(), precedence: SIMPLE },
                    });
                }
                let name = match class {
                    Class::Numeric => "isNumeric",
                    Class::Alphabetic => "isAlphabetic",
                    Class::AlphabeticLower => "isLowerCase",
                    Class::AlphabeticUpper => "isUpperCase",
                };
                let text = self.text_of(p)?.full;
                // The classes of national characters are those of the same ones in ASCII.
                let text = if p.kind.is_national() { format!("Cobol.narrow({text})") } else { text };
                Test::simple(format!("Cobol.{name}({text})"), negated)
            }
            // All bytes of it, also of a number, as in the interpreter.
            Condition::Characters(p, all) => Test::simple(format!("Cobol.inClass({}, {})", self.bytes_of(p)?.full, quoted(all)), negated),
            Condition::Switch(number, on) => {
                self.switches.insert(*number);
                Test::simple(format!("CobolSwitches.on[{number}]"), negated == *on)
            }
            Condition::Debugging => return self.no("USE FOR DEBUGGING"),
            // Only of EXIT PROGRAM, which `give_back` writes.
            Condition::Called => return self.no("this condition"),
            Condition::Addresses(a, r, b) => Test { code: self.addresses_test(a, relation(r), b)?, precedence: RELATION },
            Condition::Same(a, b) => {
                let other = match b {
                    Some(b) => self.path(b)?,
                    None => "0L".into(),
                };
                Test::relation(self.path(a)?, if negated { Relation::NotEqual } else { Relation::Equal }, &other)
            }
            Condition::Sql(outcome) => Test::simple(self.sql_ended(*outcome), negated),
            // [MF] HOST-NUMCOMPARE (HRCDRHCDIR8T) and the other checks of the IR which stop the program where the
            // characters of a numeric item of USAGE DISPLAY are not a valid number.
            Condition::Fail(text) => Test::simple(format!("Cobol.fail({})", crate::encoded::quoted_text(text)), negated),
            Condition::Failed | Condition::Succeeded | Condition::AreaKept => return self.no("this condition"),
            Condition::Like(..) => return self.no("the LIKE condition of RM/COBOL"),
            Condition::Omitted(_) => return self.no("the omitted-argument condition (HRLHLHPDF60L)"),
            Condition::InstanceOf { .. } => return self.no("the instance-of condition (HRLHLHPDF60M)"),
        })
    }

    /// In floating point of IBM, where only the same numbers are equal.
    /// The field with the order of PROGRAM COLLATING SEQUENCE, and whether several characters
    /// have the same position in it.
    pub(crate) fn collation(&self) -> Option<(&str, bool)> {
        let order = self.ir.collation.as_ref()?;
        Some((self.fields.collation.as_deref()?, order.character(255).is_none()))
    }

    /// The operands of a comparison of characters, a figurative constant as long as the other one.
    fn compared_texts(&mut self, a: &Operand, b: &Operand) -> Result<(Text, Text)> {
        let sizes = (self.known_size(a)?, self.known_size(b)?);
        let depends = |o: &Operand| matches!(o, Operand::Figurative(f) if *f != Figurative::Space);
        if (depends(a) && sizes.1.is_none()) || (depends(b) && sizes.0.is_none()) {
            return self.no("comparing a constant with a text of unknown length");
        }
        Ok((self.text(a, sizes.1.unwrap_or(1))?, self.text(b, sizes.0.unwrap_or(1))?))
    }

    /// Those of a comparison with DBSPACE"MIXED": SPACE is null.
    fn mixed_sides(&mut self, a: &Operand, b: &Operand) -> Result<[String; 2]> {
        let mut side = |o: &Operand| {
            Ok(match o {
                Operand::Figurative(Figurative::Space) => "null".to_string(),
                Operand::Figurative(_) | Operand::National(_) | Operand::Number(..) => return self.no("this comparison with DBSPACE\"MIXED\""),
                o => self.text(o, 1)?.full,
            })
        };
        Ok([side(a)?, side(b)?])
    }

    fn compare_hexadecimal(&mut self, a: &Expression, r: Relation, b: &Expression) -> Result<Test> {
        let constant = |e: &Expression| match e {
            Expression::Number(n) | Expression::Float(n) => Some(*n),
            _ => None,
        };
        if constant(a).is_some() && constant(b).is_none() {
            return self.compare_hexadecimal(b, turned(r), a);
        }
        let first = self.hexadecimal(a)?;
        if constant(b).is_some_and(Decimal::is_zero) {
            return Ok(Test::relation(format!("{first}.signum()"), r, "0"));
        }
        Ok(Test::relation(format!("{first}.compareTo({})", self.hexadecimal(b)?), r, "0"))
    }

    /// See [`is_about_the_same`].
    fn compare_floating(&mut self, a: &Expression, r: Relation, b: &Expression) -> Result<Test> {
        // As in COBOL the first one tells how much they can differ, and that is
        // never a literal.
        if matches!(a, Expression::Number(_)) {
            return self.compare_floating(b, turned(r), a);
        }
        let mut codes = Vec::new();
        for e in [a, b] {
            codes.push(match e {
                Expression::Number(n) => floating_constant(*n, Floating::Long, false).expect("has few digits"),
                Expression::Item(p) if floating_of(p).is_some() => self.path(p)?,
                _ => format!("Cobol.toDouble({})", self.number(e)?.code),
            });
        }
        Ok(Test::relation(format!("Cobol.compareFloating({})", codes.join(", ")), r, "0"))
    }

    fn known_size(&mut self, o: &Operand) -> Result<Option<usize>> {
        Ok(match o {
            Operand::Figurative(_) => None,
            Operand::Item(_) | Operand::Function(_) => {
                let text = self.text(o, 0)?;
                (!text.varies).then_some(text.size)
            }
            Operand::Text(_) | Operand::National(_) | Operand::Number(..) => Some(self.text(o, 0)?.size),
        })
    }

    /// For the name of a condition: the method with it.
    fn named(&mut self, c: &Condition, negated: bool) -> Result<Option<Test>> {
        let mut places = Vec::new();
        if self.relative || !leaves(c, &mut places) {
            return Ok(None);
        }
        let first = places[0];
        // These places have the name of the condition.
        let is_it = |k: &cobaltite_semantics::Condition| Some(k.item) == first.item && k.name == first.name;
        let Some(id) = self.program.conditions.iter().position(is_it) else { return Ok(None) };
        let condition = &self.program.conditions[id];
        let values = condition.node.child_named("valueClause").map_or(0, |v| values_of(&v));
        let is_whole = places.len() == values && places.iter().all(|p| p.name == first.name && if first.item.is_some() { p.is_same_item(first) } else { p.item.is_none() });
        if !is_whole || self.program.items[condition.item].occurs.is_some() {
            return Ok(None);
        }
        let path = self.path(first)?;
        let owner = path.rfind('.').map_or("", |i| &path[..=i]);
        let code = format!("{owner}{}()", self.fields.condition_names[&id]);
        // Its method compares the characters of a group, which are found before the method is written.
        if self.program.items[condition.item].is_group() {
            self.fields.read_as_text.insert(condition.item);
        }
        self.conditions.insert(id, c.clone());
        Ok(Some(Test::simple(code, negated)))
    }
}

/// How many values the VALUE clause of a level 88 has, without that of FALSE: literals, constants and DFHRESP or DFHVALUE.
fn values_of(clause: &Tree) -> usize {
    let is_false = |c: &Rc<Tree>| !c.is_node() && text_of(c).eq_ignore_ascii_case("FALSE");
    let is_value = |c: &&Rc<Tree>| matches!(c.name(), Some("literal" | "constant" | "cicsValue"));
    clause.children().iter().take_while(|c| !is_false(c)).filter(is_value).count()
}

/// The items which are compared with constants; false if there is something
/// else in the condition. The name of a condition only tells that an item is equal
/// to a value, or from one value to another: SEARCH ALL also tells whether its key,
/// which can have the name, is less.
fn leaves<'c>(c: &'c Condition, out: &mut Vec<&'c Place>) -> bool {
    let is_of_values = |r: &Relation| matches!(r, Relation::Equal | Relation::GreaterOrEqual | Relation::LessOrEqual);
    match c {
        Condition::And(a, b) | Condition::Or(a, b) => leaves(a, out) && leaves(b, out),
        Condition::Numbers(Expression::Item(p), r, Expression::Number(_) | Expression::Float(_)) if is_of_values(r) => {
            out.push(p);
            true
        }
        Condition::Texts(Operand::Item(p), r, o) if !matches!(o, Operand::Item(_)) && is_of_values(r) => {
            out.push(p);
            true
        }
        _ => false,
    }
}

/// Whether two numbers are also equal if they differ a little: one of them is
/// in floating point, and the other one is too, or has decimals. Neither is
/// computed.
fn is_about_the_same(rules: &cobaltite_ir::Rules, a: &Expression, b: &Expression) -> bool {
    cobaltite_ir::arithmetic::ordered_with(rules, a, b) == cobaltite_ir::arithmetic::Ordered::Floating
}

/// For the operands the other way round.
fn turned(r: Relation) -> Relation {
    match r {
        Relation::Less => Relation::Greater,
        Relation::LessOrEqual => Relation::GreaterOrEqual,
        Relation::GreaterOrEqual => Relation::LessOrEqual,
        Relation::Greater => Relation::Less,
        same => same,
    }
}

fn compare_numbers(a: Num, r: Relation, b: Num) -> Test {
    if a.kind < Type::Big && b.kind < Type::Big {
        return Test::relation(a.code, r, &b.code);
    }
    if a.literal.is_some() && b.literal.is_none() {
        return compare_numbers(b, turned(r), a);
    }
    if b.literal.is_some_and(Decimal::is_zero) {
        return Test::relation(format!("{}.signum()", a.big()), r, "0");
    }
    Test::relation(format!("{}.compareTo({})", a.big(), b.big()), r, "0")
}

/// `order` is the field with the order of PROGRAM COLLATING SEQUENCE, and whether
/// several characters have the same position in it, so that they are equal. `is_native`: it is that of NATIVE"EBCDIC".
fn compare_texts(a: Text, r: Relation, b: Text, order: Option<(&str, bool)>, is_native: bool) -> Test {
    if a.is_constant && !b.is_constant {
        return compare_texts(b, turned(r), a, order, is_native);
    }
    let is_equality = matches!(r, Relation::Equal | Relation::NotEqual);
    match order {
        Some((order, shares)) if shares || !is_equality => {
            let method = if is_native { "inOrder" } else { "compare" };
            return Test::relation(format!("{order}.{method}({}, {})", a.code, b.code), r, "0");
        }
        _ if !is_equality => return Test::relation(format!("Cobol.compare({}, {})", a.code, b.code), r, "0"),
        _ => {}
    }
    let code = if b.code == "\"\"" { format!("{}.isEmpty()", a.code) } else { format!("{}.equals({})", a.code, b.code) };
    Test::simple(code, r == Relation::NotEqual)
}

/// [GC] Whether the interpreter moves the characters of a zoned number to or from it (`Number::moves_characters` of
/// cobaltite-runtime; the run units of GnuCOBOL are ASCII).
fn by_characters(n: &Number) -> bool {
    matches!(n.repr, Repr::Zoned(_)) && n.signs == cobaltite_runtime::Signs::Ascii && (0..=n.digits as i32).contains(&n.scale)
}

/// [GC] Whether a MOVE goes by the characters where the rule of the run unit is `by-characters` (`zoned_moves_by_characters` of
/// cobaltite-runtime, which asks the rule of the unit that runs: none does in the translator).
pub(crate) fn moves_by_characters(from: &Kind, to: &Kind) -> bool {
    matches!(from, Kind::Number(n) if by_characters(n))
        && match to {
            Kind::Number(t) => by_characters(t),
            Kind::Text | Kind::RightText => true,
            Kind::Edited(e) => !e.is_numeric,
            _ => false,
        }
}

#[cfg(test)]
mod tests {
    use super::{quoted, LONGEST_CONSTANT};

    /// javac takes no constant of more than 65535 bytes (JVMS 4.4.7): a long text without a period is joined of parts.
    #[test]
    fn long_texts_without_a_period() {
        let digits: Vec<u8> = (0..20_000).flat_map(|n| format!("{n:05}").into_bytes()).collect();
        let code = quoted(&digits);
        let parts: Vec<&str> = code.strip_prefix("String.join(\"\", \"").unwrap().strip_suffix("\")").unwrap().split("\", \"").collect();
        assert!(parts.len() > 1 && parts.iter().all(|p| p.len() <= LONGEST_CONSTANT));
        assert_eq!(parts.concat().into_bytes(), digits);
        assert_eq!(quoted(&digits[..LONGEST_CONSTANT]).len(), LONGEST_CONSTANT + 2);
    }
}

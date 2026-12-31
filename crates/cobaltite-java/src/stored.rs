//! Data as the characters which they are in COBOL: for files, for CALL, and
//! for groups which are used as a whole.

use cobaltite_ir::{Place, Rules};
use cobaltite_runtime::{Decimal, ExternalFloat, Floating, Kind, Number, PointChar, Repr, SignChar, SignPlace};
use cobaltite_semantics::{ItemId, Usage};

use crate::areas::{assigned, characters_setter, text_of_number};
use crate::data::{is_text, number_of_item, size_of};
use crate::encoded::quoted_text;
use crate::nest::Program;
use crate::numbers::{constant, field_type, shown, storage, Type};
use crate::places::{floating_of, number_of};
use crate::hexadecimal;
use crate::rules::{has_floats, has_hexadecimal_floats};
use crate::syntax::{error, Result};
use crate::texts::Text;
use crate::Translator;

/// The method of `Cobol` for such numbers, and what it gets: their picture, and
/// for some compilers the number of bytes.
fn form(n: &Number, size: usize) -> Option<(&'static str, String)> {
    if n.scale < 0 || n.scale > n.digits as i32 {
        return None;
    }
    let usual = if n.digits <= 4 { 2 } else if n.digits <= 9 { 4 } else { 8 };
    // COMP-5 and COMP-X of Micro Focus have the bytes which their digits need.
    let is_other = matches!(n.repr, Repr::Binary | Repr::Native { .. } | Repr::Integer { .. }) && size != usual || matches!(n.repr, Repr::Wrapped { .. });
    // The picture has the digits of the PICTURE clause, not those which fit.
    let picture = shown(&Number { repr: Repr::Packed, ..*n }, 0);
    let (kind, picture) = match n.repr {
        Repr::Zoned(_) if !n.signed => ("Zoned", picture),
        Repr::Zoned(SignPlace::Last) => ("Zoned", picture),
        Repr::Zoned(SignPlace::Leading) => ("Zoned", picture.replace('S', "+")),
        Repr::Zoned(SignPlace::Trailing) => ("Zoned", picture.replace('S', "") + "+"),
        Repr::Zoned(SignPlace::First) => ("Zoned", picture + " LEADING"),
        Repr::Packed => ("Packed", picture),
        Repr::UnsignedPacked => ("UnsignedPacked", picture),
        Repr::Decimal => ("Unpacked", picture),
        Repr::Binary => ("Binary", picture),
        // An integer which takes all its bytes, such as an index: they are the same.
        Repr::Native { is_little: true } | Repr::Integer { is_little: true } => ("NativeBinary", picture),
        Repr::Native { is_little: false } | Repr::Integer { is_little: false } => ("BigNativeBinary", picture),
        // Their bytes are those of COMP-5, as what is stored is wrapped before.
        Repr::Wrapped { is_little: true } => ("NativeBinary", picture),
        Repr::Wrapped { is_little: false } => ("BigNativeBinary", picture),
        _ => return None,
    };
    let more = if is_other { format!(", {size}") } else { String::new() };
    Some((kind, format!("\"{picture}\"{more}")))
}

/// The picture of a zoned number, as `Cobol` gets it.
pub(crate) fn picture(n: &Number) -> Option<String> {
    Some(form(n, 0)?.1)
}

/// The characters of a number with this value.
pub(crate) fn encoded(n: &Number, size: usize, value: &str) -> Option<String> {
    if n.scale == 0 && !n.signed && matches!(n.repr, Repr::Zoned(_)) {
        return Some(format!("Cobol.digits({value}, {})", n.digits));
    }
    let (kind, picture) = form(n, size)?;
    let method = kind[..1].to_lowercase() + &kind[1..];
    Some(format!("Cobol.{method}({value}, {picture})"))
}

/// The value of such a number, from its characters, with the type of its field ([`field_type`]). `name` is that of the item.
pub(crate) fn decoded(n: &Number, size: usize, is_filled: bool, text: &str, name: &str) -> Option<String> {
    let more = match field_type(n, size, is_filled)?.0 {
        Type::Int => ".intValue()",
        Type::Long => ".longValue()",
        Type::Big => "",
    };
    Some(decimal(n, size, text, name)? + more)
}

/// The value as a `BigDecimal`. The message for bytes which are no packed number names the item, as that of the interpreter.
pub(crate) fn decimal(n: &Number, size: usize, text: &str, name: &str) -> Option<String> {
    form(n, size).map(|(kind, picture)| {
        let name = if matches!(n.repr, Repr::Packed | Repr::UnsignedPacked) { format!(", {}", quoted_text(name)) } else { String::new() };
        format!("Cobol.from{kind}({text}, {picture}{name})")
    })
}

/// How an item is stored, if it is a number. Of one with `P` in its PICTURE only the
/// digits, see [`storage`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Format {
    /// `true`: a binary item whose bytes can hold more than its PICTURE, see [`Program::filled`].
    Fixed(Number, bool),
    Floating(Floating),
    /// [MF] An external floating-point item (HRLHLHPDF40G): its bytes are a Java String, as those of PIC X.
    ExternalFloat(ExternalFloat),
}

/// [MF] An external floating-point description from its analysed picture.
pub(crate) fn external_float_of_picture(picture: &cobaltite_semantics::Picture) -> Option<ExternalFloat> {
    if picture.category != cobaltite_semantics::Category::ExternalFloat {
        return None;
    }
    let sign = if picture.text.starts_with('-') { SignChar::Minus } else { SignChar::Plus };
    let after_e = picture.text.split_once('E').map_or("", |(_, after)| after);
    let exponent_sign = if after_e.starts_with('-') { SignChar::Minus } else { SignChar::Plus };
    let digits = u8::try_from(picture.digits).ok()?;
    let before = u8::try_from(picture.digits as i32 - picture.scale).ok()?;
    let point = if picture.text.contains('.') || picture.text.contains(',') { PointChar::Actual } else { PointChar::Assumed };
    Some(ExternalFloat::new(digits, before, point, sign, exponent_sign))
}

/// The Java expression which makes the description of an external floating-point item.
pub(crate) fn ext_float_constructor(e: &ExternalFloat) -> String {
    format!(
        "new Cobol.ExtFloat({}, {}, {}, {}, {})",
        e.digits,
        e.before,
        e.point == PointChar::Actual,
        e.sign == SignChar::Plus,
        e.exponent_sign == SignChar::Plus
    )
}

/// The external floating-point kind of a place, if it is one.
pub(crate) fn external_float_of(p: &Place) -> Option<ExternalFloat> {
    match &*p.kind {
        Kind::ExternalFloat(e) => Some(*e),
        _ => None,
    }
}

impl Format {
    /// How the bytes of a place are read and written. Its field can have a larger type than this tells: see
    /// [`Translator::format_of`].
    pub fn of(p: &Place) -> Option<Format> {
        number_of(p)
            .map(|n| Format::Fixed(storage(n), false))
            .or_else(|| floating_of(p).map(Format::Floating))
            .or_else(|| external_float_of(p).map(Format::ExternalFloat))
    }

    pub fn of_item(rules: &Rules, p: &Program, item: ItemId) -> Option<Format> {
        let i = &p.items[item];
        if let Some((first, _)) = i.renames.filter(|(a, b)| a == b) {
            return Format::of_item(rules, p, first);
        }
        if let Some(e) = i.picture.as_ref().and_then(external_float_of_picture).filter(|_| rules.surroundings == cobaltite_rules::Surroundings::MicroFocus) {
            return Some(Format::ExternalFloat(e));
        }
        match i.usage {
            Usage::Float if has_floats(rules) => Some(Format::Floating(Floating::Short)),
            Usage::Double if has_floats(rules) => Some(Format::Floating(Floating::Long)),
            Usage::Float if has_hexadecimal_floats(rules) => Some(Format::Floating(Floating::HexadecimalShort)),
            Usage::Double if has_hexadecimal_floats(rules) => Some(Format::Floating(Floating::HexadecimalLong)),
            _ => number_of_item(p, item).map(|n| Format::Fixed(storage(n), p.is_filled(item))),
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Format::Fixed(n, _) => Kind::Number(n),
            Format::Floating(f) => Kind::Floating(f),
            Format::ExternalFloat(e) => Kind::ExternalFloat(e),
        }
    }

    /// The type of its field, if there is one. An external floating-point item has none here: its field is a String, as
    /// that of an item of characters (see [`crate::data::is_text`]).
    pub fn java(self, size: usize) -> Option<&'static str> {
        match self {
            Format::Fixed(n, is_filled) => Some(field_type(&n, size, is_filled)?.0.name()),
            Format::Floating(Floating::Short) => Some("float"),
            Format::Floating(Floating::Long) => Some("double"),
            Format::Floating(_) => Some("HexFloat"),
            Format::ExternalFloat(_) => None,
        }
    }

    /// The characters of a number with this value.
    pub fn encoded(self, size: usize, value: &str) -> Option<String> {
        match self {
            Format::Fixed(n, _) => encoded(&n, size, value),
            Format::Floating(Floating::Short) => Some(format!("Cobol.comp1({value})")),
            Format::Floating(Floating::Long) => Some(format!("Cobol.comp2({value})")),
            Format::Floating(Floating::HexadecimalShort) => Some(format!("{value}.comp1()")),
            Format::Floating(Floating::HexadecimalLong) => Some(format!("{value}.comp2()")),
            Format::ExternalFloat(_) => Some(value.to_string()),
        }
    }

    /// The value of such a number, from its characters. `name` is that of the item.
    pub fn decoded(self, size: usize, text: &str, name: &str) -> Option<String> {
        match self {
            Format::Fixed(n, is_filled) => decoded(&n, size, is_filled, text, name),
            Format::Floating(Floating::Short) => Some(format!("Cobol.fromComp1({text})")),
            Format::Floating(Floating::Long) => Some(format!("Cobol.fromComp2({text})")),
            Format::Floating(Floating::HexadecimalShort) => Some(format!("HexFloat.fromComp1({text})")),
            Format::Floating(Floating::HexadecimalLong) => Some(format!("HexFloat.fromComp2({text})")),
            // The bytes of an external floating-point item are a String, as those of PIC X: a parameter keeps them.
            Format::ExternalFloat(_) => Some(text.to_string()),
        }
    }

    /// The constant for a number which has these bytes. `None` if they are none.
    pub fn constant(self, bytes: &[u8]) -> Option<String> {
        match self {
            Format::Fixed(n, is_filled) => Some(constant(n.get(bytes).ok()?, field_type(&n, bytes.len(), is_filled)?.0)),
            Format::Floating(f) if f.is_hexadecimal() => hexadecimal::constant(f, bytes),
            Format::Floating(f) => {
                f.get(bytes).ok()?;
                Some(match f {
                    _ if bytes.iter().all(|b| *b == 0) => "0".into(),
                    // These have all digits which tell it from others.
                    Floating::Short => format!("{:?}f", f32::from_le_bytes(bytes.try_into().expect("4 bytes"))),
                    _ => format!("{:?}", f64::from_le_bytes(bytes.try_into().expect("8 bytes"))),
                })
            }
            // The stored characters of an external floating-point item.
            Format::ExternalFloat(_) => Some(crate::texts::quoted(bytes)),
        }
    }

    pub fn zero(self, size: usize) -> Option<String> {
        match self {
            Format::Fixed(n, is_filled) => Some(constant(Decimal::ZERO, field_type(&n, size, is_filled)?.0)),
            Format::Floating(f) => Some(if f.is_hexadecimal() { hexadecimal::ZERO } else { "0" }.into()),
            // A String field without a value is "", which is read padded with spaces.
            Format::ExternalFloat(_) => None,
        }
    }

    /// Puts zero there.
    pub fn clear(self, bytes: &mut [u8]) {
        match self {
            Format::Fixed(n, _) => _ = n.put(bytes, Decimal::ZERO, false, false),
            Format::Floating(_) => bytes.fill(0),
            // What the storage without a VALUE has: spaces.
            Format::ExternalFloat(_) => bytes.fill(b' '),
        }
    }
}

impl Translator<'_> {
    pub fn format(&self, item: ItemId) -> Option<Format> {
        Format::of_item(&self.ir.rules, self.program, item)
    }

    /// How the field of a place is stored, with its type.
    pub fn format_of(&self, p: &Place) -> Option<Format> {
        Some(match Format::of(p)? {
            Format::Fixed(n, _) => Format::Fixed(n, self.is_filled(p)),
            floating => floating,
        })
    }

    /// All characters of a place.
    pub fn bytes_of(&mut self, p: &Place) -> Result<Text> {
        if let Some(n) = Format::of(p).filter(|_| p.part.is_none()) {
            let path = self.path(p)?;
            if let Some(text) = self.tested_text(p, &path) {
                return Ok(text);
            }
            if matches!(n, Format::ExternalFloat(_)) {
                let full = format!("Cobol.pad({path}, {})", p.size);
                return Ok(Text { code: format!("Cobol.strip({full})"), full, size: p.size, is_constant: false, varies: false });
            }
            let Some(code) = n.encoded(p.size, &path) else { return self.no(format!("{} as characters", p.name)) };
            return Ok(match n {
                Format::Fixed(..) => Text::known(code, p.size),
                // The last of them can be a space.
                Format::Floating(_) => {
                    Text { code: format!("Cobol.strip({code})"), full: code, size: p.size, is_constant: false, varies: false }
                }
                Format::ExternalFloat(_) => unreachable!("handled above"),
            });
        }
        self.text_of(p)
    }

    /// The statement which puts characters into an item, whatever it is.
    pub fn put_bytes(&mut self, to: &Place, text: &str) -> Result<String> {
        let target = self.path(to)?;
        if to.part.is_some() {
            return self.no(format!("setting a part of {} here", to.name));
        }
        if let Some(n) = self.format_of(to) {
            // They stay as they are, as in the interpreter.
            if let Some(setter) = to.item.filter(|i| self.fields.areas.tested.contains(i)).and_then(|_| characters_setter(&target)) {
                return Ok(format!("{setter}{text})"));
            }
            let Some(code) = n.decoded(to.size, text, &to.name) else { return self.no(format!("{} as characters", to.name)) };
            return Ok(assigned(&target, &code));
        }
        if matches!(&*to.kind, Kind::Pointer(_)) {
            return Ok(assigned(&target, &format!("Cobol.pointerOf({text}, {})", self.ir.rules.has_little_pointers())));
        }
        if matches!(&*to.kind, Kind::Text) {
            if let Some(setter) = to.item.filter(|i| self.fields.areas.tested.contains(i)).and_then(|_| characters_setter(&target)) {
                return Ok(format!("{setter}{text})"));
            }
        }
        Ok(self.set_text(to, &target, text))
    }

    /// The characters of a number with IS NUMERIC, which may be none.
    pub fn tested_text(&self, p: &Place, path: &str) -> Option<Text> {
        let full = p.item.filter(|i| self.fields.areas.tested.contains(i)).and_then(|_| text_of_number(path))?;
        Some(Text { code: format!("Cobol.strip({full})"), full, size: p.size, is_constant: false, varies: false })
    }

    /// Whether IS NUMERIC is true for such a number, which is not binary. `None` if Java has no
    /// characters of it (a plain field, which can only hold digits), or a field of another kind.
    pub fn is_valid(&mut self, n: &Number, p: &Place) -> Result<Option<String>> {
        let path = self.path(p)?;
        if self.tested_text(p, &path).is_none() {
            return Ok(None);
        }
        // With P in its PICTURE only its digits are stored.
        let Some((text, (kind, picture))) = text_of_number(&path).zip(form(&crate::numbers::storage(*n), p.size)) else {
            return self.no(format!("whether {} is NUMERIC", p.name));
        };
        Ok(Some(if n.signed || !matches!(n.repr, Repr::Zoned(_)) {
            format!("Cobol.is{kind}({text}, {picture})")
        } else {
            format!("Cobol.isNumeric({text})")
        }))
    }

    /// What DISPLAY shows of a zoned number which may be none.
    pub fn shown_field(&mut self, n: &Number, p: &Place) -> Result<Option<String>> {
        let path = self.path(p)?;
        let text = self.tested_text(p, &path).filter(|_| matches!(n.repr, Repr::Zoned(_)));
        Ok(text.zip(form(n, p.size)).map(|(text, (_, picture))| format!("Cobol.showField({}, {picture})", text.full)))
    }

    /// Whether an item is a number, or there are some in it. Those in an area
    /// do not count, which can have any characters.
    pub fn has_numbers(&self, item: ItemId) -> bool {
        let i = &self.program.items[item];
        !self.fields.areas.is_member(item)
            && (number_of_item(self.program, item).is_some() || i.children.iter().any(|&c| self.has_numbers(c)))
    }

    /// The items in a group which is also used as a whole, in their order. Of
    /// those in an area only the first one.
    fn parts_of(&self, group: ItemId) -> Result<Vec<ItemId>> {
        let items = &self.program.items;
        let name = items[group].name.as_deref().unwrap_or("FILLER");
        let offset = |i: ItemId| items[i].layout.map_or(0, |l| l.offset);
        let is_first = |i: ItemId| self.fields.areas.with(i).is_none_or(|a| a.members[0] == i);
        let is_part = |i: &ItemId| !self.fields.hidden.contains(i) && is_first(*i);
        let mut children: Vec<ItemId> = items[group].children.iter().copied().filter(is_part).collect();
        children.sort_by_key(|&c| offset(c));
        let wrong = |item: ItemId| {
            let text = format!(
                "not supported in Java: {name} is used as a whole, and a part of it only by the item which REDEFINES it, or not at all"
            );
            error(&items[item].node, text)
        };
        let mut next = offset(group);
        for &c in &children {
            let Some(l) = items[c].layout.filter(|l| l.offset == next) else { return wrong(c) };
            next += self.fields.areas.with(c).map_or(l.size * l.occurrences, |a| a.size as u64);
        }
        if items[group].layout.is_none_or(|l| l.offset + l.size != next) {
            return wrong(group);
        }
        Ok(children)
    }

    pub fn text_method(&mut self, group: ItemId) -> Result<Vec<String>> {
        let mut parts = Vec::new();
        for c in self.parts_of(group)? {
            if let Some(area) = self.fields.areas.with(c) {
                parts.push(format!("{}.text()", area.name));
                continue;
            }
            let i = &self.program.items[c];
            let name = &self.fields.names[&c];
            let little = self.ir.rules.has_little_pointers();
            let quoted = crate::encoded::quoted_text(i.name.as_deref().unwrap_or_default());
            let one = |name: &str| match self.format(c) {
                _ if i.usage.is_pointer() => Some(format!("Cobol.pointerBytes({name}, {}, {little}, {quoted})", size_of(i))),
                _ if i.is_group() => Some(format!("{name}.text()")),
                None if is_text(i) => Some(format!("Cobol.pad({name}, {})", size_of(i))),
                Some(n) => n.encoded(size_of(i), name),
                None => None,
            };
            let code = match i.occurs {
                None => one(name),
                Some(_) => one("x").map(|o| format!("Cobol.join({name}, x -> {o})")),
            };
            let Some(code) = code else { return no_characters(self.program, c) };
            parts.push(code);
        }
        let mut lines = vec!["/** All of it as characters. */".to_string(), "String text() {".into()];
        let last = parts.len().saturating_sub(1);
        for (n, part) in parts.iter().enumerate() {
            let (before, after) = (if n == 0 { "    return " } else { "        + " }, if n == last { ";" } else { "" });
            lines.push(format!("{before}{part}{after}"));
        }
        lines.push("}".into());
        Ok(lines)
    }

    pub fn set_method(&mut self, group: ItemId) -> Result<Vec<String>> {
        let whole = size_of(&self.program.items[group]);
        let mut lines = vec!["/** Sets all of it from characters. */".to_string(), "void set(String text) {".into()];
        let mut start = 1;
        for c in self.parts_of(group)? {
            if let Some(area) = self.fields.areas.with(c) {
                lines.push(format!("    {}.set(Cobol.part(text, {whole}, {start}, {}));", area.name, area.size));
                start += area.size;
                continue;
            }
            let i = &self.program.items[c];
            // The method has these names itself.
            let name = match &*self.fields.names[&c] {
                name @ ("text" | "i") => &format!("this.{name}"),
                name => name,
            };
            let size = size_of(i);
            let little = self.ir.rules.has_little_pointers();
            let one = |name: &str, start: &str| {
                let part = format!("Cobol.part(text, {whole}, {start}, {size})");
                match self.format(c) {
                    _ if i.usage.is_pointer() => Some(format!("{name} = Cobol.pointerOf({part}, {little});")),
                    _ if i.is_group() => Some(format!("{name}.set({part});")),
                    None if is_text(i) => Some(format!("{name} = {part};")),
                    Some(Format::ExternalFloat(_)) => Some(format!("{name} = {part};")),
                    Some(n) => n.decoded(size, &part, i.name.as_deref().unwrap_or("FILLER")).map(|code| format!("{name} = {code};")),
                    None => None,
                }
            };
            let code = match i.occurs {
                None => one(name, &start.to_string()),
                Some(_) => one(&format!("{name}[i]"), &format!("{start} + {size} * i")),
            };
            let Some(code) = code else { return no_characters(self.program, c) };
            if i.occurs.is_some() {
                lines.push(format!("    for (int i = 0; i < {name}.length; i++) {{"));
                lines.push(format!("        {code}"));
                lines.push("    }".into());
            } else {
                lines.push(format!("    {code}"));
            }
            start += size * i.layout.map_or(1, |l| l.occurrences as usize);
        }
        lines.push("}".into());
        Ok(lines)
    }
}

fn no_characters<T>(p: &Program, item: ItemId) -> Result<T> {
    error(&p.items[item].node, "not supported in Java: a group with this item is used as a whole")
}

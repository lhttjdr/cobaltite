//! Data as the characters which they are in COBOL: for files, for CALL, and
//! for groups which are used as a whole.

use cobaltite_ir::Place;
use cobaltite_runtime::{Decimal, Number, Repr, SignPlace};
use cobaltite_semantics::{ItemId, Program};

use crate::data::{is_text, number_of_item, size_of};
use crate::numbers::{constant, field_type, shown, Type};
use crate::places::number_of;
use crate::syntax::{error, Result};
use crate::texts::Text;
use crate::Translator;

/// The method of `Cobol` for such numbers, and their picture.
fn form(n: &Number) -> Option<(&'static str, String)> {
    if n.scale < 0 || n.scale > n.digits as i32 {
        return None;
    }
    // The picture has the digits of the PICTURE clause, not those which fit.
    let picture = shown(&Number { repr: Repr::Packed, ..*n }, 0);
    Some(match n.repr {
        Repr::Zoned(_) if !n.signed => ("Zoned", picture),
        Repr::Zoned(SignPlace::Last) => ("Zoned", picture),
        Repr::Zoned(SignPlace::Leading) => ("Zoned", picture.replace('S', "+")),
        Repr::Zoned(SignPlace::Trailing) => ("Zoned", picture.replace('S', "") + "+"),
        Repr::Packed => ("Packed", picture),
        Repr::Binary => ("Binary", picture),
        Repr::Native => ("NativeBinary", picture),
        _ => return None,
    })
}

/// The characters of a number with this value.
pub(crate) fn encoded(n: &Number, value: &str) -> Option<String> {
    if n.scale == 0 && !n.signed && matches!(n.repr, Repr::Zoned(_)) {
        return Some(format!("Cobol.digits({value}, {})", n.digits));
    }
    let (kind, picture) = form(n)?;
    let method = kind[..1].to_lowercase() + &kind[1..];
    Some(format!("Cobol.{method}({value}, \"{picture}\")"))
}

/// The value of such a number, from its characters.
pub(crate) fn decoded(n: &Number, size: usize, text: &str) -> Option<String> {
    let (kind, picture) = form(n)?;
    let more = match field_type(n, size)?.0 {
        Type::Int => ".intValue()",
        Type::Long => ".longValue()",
        Type::Big => "",
    };
    Some(format!("Cobol.from{kind}({text}, \"{picture}\"){more}"))
}

/// The value of an item which does not get one.
pub(crate) fn nothing(number: Option<(Number, Type)>) -> String {
    number.map_or("\"\"".to_string(), |(_, kind)| constant(Decimal::ZERO, kind))
}

impl Translator<'_> {
    /// All characters of a place.
    pub fn bytes_of(&mut self, p: &Place) -> Result<Text> {
        if let Some(n) = number_of(p).filter(|_| p.part.is_none()) {
            let path = self.path(p)?;
            let Some(code) = encoded(&n, &path) else { return self.no(format!("{} as characters", p.name)) };
            return Ok(Text { full: code.clone(), code, size: p.size, is_constant: false });
        }
        self.text_of(p)
    }

    /// The statement which puts characters into an item, whatever it is.
    pub fn put_bytes(&mut self, to: &Place, text: &str) -> Result<String> {
        let target = self.path(to)?;
        if to.part.is_some() {
            return self.no(format!("setting a part of {} here", to.name));
        }
        if let Some(n) = number_of(to) {
            let Some(code) = decoded(&n, to.size, text) else { return self.no(format!("{} as characters", to.name)) };
            return Ok(format!("{target} = {code}"));
        }
        Ok(self.set_text(to, &target, text))
    }

    /// Whether an item is a number, or there are some in it.
    pub fn has_numbers(&self, item: ItemId) -> bool {
        let i = &self.program.items[item];
        number_of_item(self.program, item).is_some() || i.children.iter().any(|&c| self.has_numbers(c))
    }

    /// The items in a group which is also used as a whole, in their order.
    fn parts_of(&self, group: ItemId) -> Result<Vec<ItemId>> {
        let items = &self.program.items;
        let name = items[group].name.as_deref().unwrap_or("FILLER");
        let offset = |i: ItemId| items[i].layout.map_or(0, |l| l.offset);
        let mut children: Vec<ItemId> =
            items[group].children.iter().copied().filter(|c| !self.fields.hidden.contains(c)).collect();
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
            next += l.size * l.occurrences;
        }
        if items[group].layout.is_none_or(|l| l.offset + l.size != next) {
            return wrong(group);
        }
        Ok(children)
    }

    pub fn text_method(&mut self, group: ItemId) -> Result<Vec<String>> {
        let mut parts = Vec::new();
        for c in self.parts_of(group)? {
            let i = &self.program.items[c];
            let name = &self.fields.names[&c];
            let one = |name: &str| match number_of_item(self.program, c) {
                _ if i.is_group() => Some(format!("{name}.text()")),
                None if is_text(i) => Some(format!("Cobol.pad({name}, {})", size_of(i))),
                Some(n) => encoded(&n, name),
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
            let i = &self.program.items[c];
            let name = &self.fields.names[&c];
            let size = size_of(i);
            let one = |name: &str, start: &str| {
                let part = format!("Cobol.part(text, {whole}, {start}, {size})");
                match number_of_item(self.program, c) {
                    _ if i.is_group() => Some(format!("{name}.set({part});")),
                    None if is_text(i) => Some(format!("{name} = {part};")),
                    Some(n) => decoded(&n, size, &part).map(|code| format!("{name} = {code};")),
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

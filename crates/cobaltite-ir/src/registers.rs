//! The special registers of RM/COBOL which the others do not have (Language Reference Manual of
//! RM/COBOL 12, pp. 13-22): COUNT, COUNT-MAX, COUNT-MIN, HIGHEST-VALUE, LOWEST-VALUE, MAX-VALUE,
//! MIN-VALUE, INITIAL-VALUE, PROCEDURE-NAME, PROGRAM-ID and WHEN-COMPILED. All but COUNT of a table whose
//! number of occurrences varies are known when the program is compiled.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Decimal, Kind, Repr};
use cobaltite_semantics::{Definition, ItemId, Target};

use crate::lower::Lowerer;
use crate::operands::Value;
use crate::syntax::{below, error, text_of, unsupported, upper, Result};
use crate::*;

/// A numeric literal of this value.
fn number(n: Decimal) -> Operand {
    let digits = (n.value.unsigned_abs().to_string().len() as u32).max(n.scale.max(0) as u32);
    Operand::Number(n, digits)
}

/// Whether `node` is `tree` or inside of it.
fn holds(tree: &Tree, node: &Tree) -> bool {
    std::ptr::eq(tree, node) || tree.children().iter().any(|c| holds(c, node))
}

impl Lowerer<'_> {
    /// WHEN-COMPILED of RM/COBOL (LRM p. 22): when the program was compiled, which is when the run started here.
    /// It is parsed as the name it is for the other dialects, and taken for this where the dialect is RM.
    pub(crate) fn when_compiled_register(&self, node: &Tree) -> Option<Operand> {
        let is_rm = self.program.settings.rules.syntax.as_deref().is_some_and(|s| s == "RM" || s.starts_with("RM:"));
        if !is_rm || upper(node) != "WHEN-COMPILED" {
            return None;
        }
        let call = TextCall { function: TextFunction::CompiledAt, arguments: Vec::new(), numbers: Vec::new(), part: None, is_national: false };
        Some(Operand::Function(Box::new(call)))
    }

    /// The value of the register `node`, an `rmSpecialRegister`.
    pub(crate) fn rm_register(&self, node: &Rc<Tree>) -> Result<Value> {
        let text = upper(node);
        let word = text.split_whitespace().next().unwrap_or_default().to_string();
        match word.as_str() {
            "PROGRAM-ID" => return Ok(Value::Operand(Operand::Text(self.program_id_register().into_bytes()))),
            "PROCEDURE-NAME" => return self.procedure_name_register(node, &text).map(|t| Value::Operand(Operand::Text(t.into_bytes()))),
            _ => {}
        }
        let Some(identifier) = node.child_named("identifier") else { return unsupported(node) };
        let name = self.name(&identifier)?;
        let Some(Target { program, definition: Definition::Item(id) }) = self.resolved(&name.node)? else {
            return error(&identifier, format!("{} after {word} is not a data item", upper(&identifier)));
        };
        let Some((up, owner)) = self.around(program) else { return unsupported(node) };
        match word.as_str() {
            "COUNT" | "COUNT-MAX" | "COUNT-MIN" => {
                let Some(occurs) = owner.program.items[id].occurs else {
                    return error(&identifier, format!("{} after {word} has no OCCURS", upper(&identifier)));
                };
                let known = |n: Option<u64>| match n {
                    Some(n) => Ok(Value::Operand(number(Decimal::new(n as i128, 0)))),
                    None => error(node, format!("not supported: {text}, as the number of occurrences is not known")),
                };
                match word.as_str() {
                    // LRM p. 14: for a fixed table all three are the same.
                    "COUNT-MIN" if occurs.variable => known(occurs.min),
                    // The item after DEPENDING ON.
                    "COUNT" if occurs.variable => Ok(Value::Operand(Operand::Item(self.seen(owner.depending_on(id, &name.node)?, up)))),
                    _ => known(occurs.max),
                }
            }
            "INITIAL-VALUE" => {
                if name.modifier.is_some() {
                    return error(&identifier, format!("{} after INITIAL-VALUE cannot have reference modification", upper(&identifier)));
                }
                owner.initial_value_register(id, node)
            }
            "HIGHEST-VALUE" | "LOWEST-VALUE" | "MAX-VALUE" | "MIN-VALUE" => owner.limit(&word, id, node, &name.node),
            _ => unsupported(node),
        }
    }

    /// LRM p. 21: the name of the program, as the literal after PROGRAM-ID has it, or else in
    /// upper case.
    fn program_id_register(&self) -> String {
        let heading = below(&self.program.node, "programIdParagraph");
        let written = heading.and_then(|h| below(&h, "programName").or_else(|| below(&h, "name"))).map(|n| text_of(&n));
        match written {
            Some(t) if t.starts_with(['"', '\'']) => t.trim_matches(['"', '\'']).to_string(),
            _ => self.program.name.to_uppercase(),
        }
    }

    /// LRM p. 21: the name of the paragraph or section which has `node`, in upper case, or both as
    /// "paragraph IN section" for PROCEDURE.
    fn procedure_name_register(&self, node: &Rc<Tree>, text: &str) -> Result<String> {
        let all = &self.program.procedures;
        let paragraph = all.iter().rev().find(|p| !p.is_section && holds(&p.node, node));
        let section = paragraph.and_then(|p| p.section).map(|s| &all[s]).or_else(|| all.iter().rev().find(|p| p.is_section && holds(&p.node, node)));
        let (paragraph, section) = (paragraph.map(|p| p.name.to_uppercase()), section.map(|s| s.name.to_uppercase()));
        let none = |what: &str| format!("<{what}?>");
        Ok(match text.split_whitespace().last().unwrap_or_default() {
            "PARAGRAPH" => paragraph.unwrap_or_else(|| none("paragraph")),
            "SECTION" => section.unwrap_or_else(|| none("section")),
            "PROCEDURE" => match (paragraph, section) {
                (Some(p), Some(s)) => format!("{p} IN {s}"),
                (Some(p), None) => p,
                (None, _) => none("paragraph"),
            },
            _ => return unsupported(node),
        })
    }

    /// LRM p. 16: what INITIALIZE with VALUE and DEFAULT puts into the item: the literal of its
    /// VALUE, or else ZERO, SPACES or NULL.
    fn initial_value_register(&self, id: ItemId, node: &Rc<Tree>) -> Result<Value> {
        let item = &self.program.items[id];
        let kind = self.kind_of(id)?;
        if let Some(value) = &item.value {
            if matches!(kind, Kind::Pointer(_)) && matches!(value.trim().to_uppercase().as_str(), "NULL" | "NULLS") {
                return Ok(Value::Address(Address::Null));
            }
            let origin = item.value_clause.as_ref().unwrap_or(node);
            return self.with_codes_of(origin, || self.literal_text(value, node)).map(Value::Operand);
        }
        let name = item.name.as_deref().unwrap_or("FILLER");
        let figurative = |f| Ok(Value::Operand(Operand::Figurative(f)));
        match kind {
            _ if item.is_group() => error(node, format!("not supported: INITIAL-VALUE of {name}, a group without VALUE, to whose items INITIALIZE gives each its own")),
            Kind::Number(_) => figurative(cobaltite_runtime::Figurative::Zero),
            Kind::Pointer(_) => Ok(Value::Address(Address::Null)),
            Kind::Text | Kind::RightText => figurative(cobaltite_runtime::Figurative::Space),
            Kind::Edited(e) if !e.is_numeric => figurative(cobaltite_runtime::Figurative::Space),
            // The register is numeric only for numeric items, and nonnumeric ones get SPACES, but
            // INITIALIZE gives such an item ZERO.
            Kind::Edited(_) => error(node, format!("not supported: INITIAL-VALUE of {name}, which is numeric edited and has no VALUE, as the manual does not tell whether it is ZERO or SPACES")),
            _ => error(node, format!("not supported: INITIAL-VALUE of {name}, which is not alphanumeric, numeric or a pointer")),
        }
    }

    /// HIGHEST-VALUE, LOWEST-VALUE, MAX-VALUE and MIN-VALUE (LRM pp. 15-20): HIGH-VALUES or
    /// LOW-VALUES, NULL, or for a number the largest or smallest one which its picture allows,
    /// for HIGHEST and LOWEST, or which its bytes hold, for MAX and MIN.
    fn limit(&self, word: &str, id: ItemId, node: &Rc<Tree>, name: &Tree) -> Result<Value> {
        let item = &self.program.items[id];
        let kind = self.kind_of(id)?;
        let high = matches!(word, "HIGHEST-VALUE" | "MAX-VALUE");
        let of_storage = matches!(word, "MAX-VALUE" | "MIN-VALUE");
        let figurative = |text: &str| self.literal_text(text, node).map(Value::Operand);
        match &kind {
            Kind::Pointer(_) => return Ok(Value::Address(Address::Null)),
            _ if item.is_group() => return figurative(if high { "HIGH-VALUES" } else { "LOW-VALUES" }),
            Kind::Text | Kind::RightText => return figurative(if high { "HIGH-VALUES" } else { "LOW-VALUES" }),
            Kind::Edited(e) if !e.is_numeric => return figurative(if high { "HIGH-VALUES" } else { "LOW-VALUES" }),
            Kind::Number(_) | Kind::Edited(_) => {}
            _ => {
                let name = item.name.as_deref().unwrap_or("FILLER");
                return error(node, format!("not supported: {word} of {name}, which is not alphanumeric, numeric or a pointer"));
            }
        }
        let Some(picture) = &item.picture else { return unsupported(node) };
        if !high && !picture.signed {
            return Ok(Value::Operand(Operand::Figurative(cobaltite_runtime::Figurative::Zero)));
        }
        let too_large = || error(node, format!("not supported: {word} of {}, which has so many digits", upper(name)));
        let nines = |digits: u32| 10i128.checked_pow(digits).map(|p| p - 1);
        let Some(by_picture) = nines(picture.digits) else { return too_large() };
        let size = self.layout(id, name)?.size as u32;
        // The largest number which the bytes hold, and the smallest.
        let storage = match &kind {
            Kind::Number(n) => match n.repr {
                Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => {
                    let bits = 8 * size;
                    if bits >= 127 {
                        return too_large();
                    }
                    match picture.signed {
                        true => Some(((1i128 << (bits - 1)) - 1, -(1i128 << (bits - 1)))),
                        false => Some(((1i128 << bits) - 1, 0)),
                    }
                }
                // A half byte for the sign.
                Repr::Packed => {
                    let Some(n) = nines(2 * size - 1) else { return too_large() };
                    Some((n, if picture.signed { -n } else { 0 }))
                }
                Repr::UnsignedPacked => {
                    let Some(n) = nines(2 * size) else { return too_large() };
                    Some((n, 0))
                }
                _ => None,
            },
            _ => None,
        };
        let (most, least) = storage.unwrap_or((by_picture, -by_picture));
        let value = match (high, of_storage) {
            (true, true) => most,
            (false, true) => least,
            // The picture, unless the bytes hold less.
            (true, false) => by_picture.min(most),
            (false, false) => (-by_picture).max(least),
        };
        let scaled = match picture.scale {
            s if s >= 0 => Decimal::new(value, s),
            s => match 10i128.checked_pow(s.unsigned_abs()).and_then(|p| value.checked_mul(p)) {
                Some(v) => Decimal::new(v, 0),
                None => return too_large(),
            },
        };
        Ok(Value::Operand(number(scaled)))
    }
}

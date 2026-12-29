//! Pictures whose currency symbol stands for a currency string (HRLHLHPDF205 of Micro Focus; the CURRENCY SIGN clause, p. 129-130 of
//! the Language Reference of Enterprise COBOL 6.4), and the places which need the length of an item with a string whose characters
//! have several bytes: the page gives it as "the number of characters" (HRLHLHPDF40G), and not whether these are bytes. Its value is
//! known all the same (abk1742952287635, cpb1742952288102). See design/mf-statements.md.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::Editing;
use cobaltite_semantics as sem;
use sem::{Definition, ItemId, Outcome, Section};

use crate::lower::Lowerer;
use crate::syntax::{error, upper, Result};

/// The editing of a numeric-edited picture, with the currency string of its symbol. What a program cannot have is refused by
/// `numeric_editing`, when it is lowered.
pub fn editing_of(pictures: &sem::PictureSettings, picture: &sem::Picture, blank_when_zero: bool) -> std::result::Result<Editing, String> {
    let comma = pictures.decimal_point_is_comma;
    let plain = || Editing::numeric(&picture.text, picture.digits, picture.scale, comma, blank_when_zero);
    let Some(currency) = pictures.currency_string(&picture.text) else { return plain() };
    // A picture with the symbol whose bytes are not known has been refused (`Picture` of the semantics).
    let Some(bytes) = &currency.bytes else { return plain() };
    Editing::with_currency_string(&picture.text, picture.digits, picture.scale, comma, blank_when_zero, currency.symbol, bytes)
}

/// The editing of a numeric-edited picture of `program`, or why that is not supported.
pub(crate) fn numeric_editing(program: &sem::Program, picture: &sem::Picture, blank_when_zero: bool) -> std::result::Result<Editing, String> {
    let settings = &program.settings;
    let editing = editing_of(&program.pictures, picture, blank_when_zero)?;
    let editing = if settings.rules.texts_as_integers == Some(true) { editing.with_zero_for_others() } else { editing };
    let Some(currency) = program.pictures.currency_string(&picture.text) else { return Ok(editing) };
    if editing.currency_string().is_none() || currency.string.is_ascii() {
        return Ok(editing);
    }
    if settings.rules.storage.ebcdic == Some(true) || settings.converts_text() {
        return Err(format!("not supported: the currency string {:?} with CHARSET\"EBCDIC\" or RUNTIME-ENCODING, as its bytes at run time are not known here", currency.string));
    }
    Ok(editing)
}

impl Lowerer<'_> {
    /// Refuses, before anything runs, each place of the program which needs the length of an item with a currency string of
    /// characters of several bytes: the point UDT066. At `unguaranteed` the string counts by its bytes, as the layout has it.
    pub(crate) fn check_wide_currency(&mut self) {
        let mut found = Vec::new();
        for item in 0..self.program.items.len() {
            if self.is_wide_currency(self.program, item) {
                found.extend(self.places_after(item));
            }
        }
        for r in &self.program.references {
            let Outcome::Resolved(target) = &r.outcome else { continue };
            let Some((_, l)) = self.around(target.program) else { continue };
            let item = match target.definition {
                Definition::Item(i) => i,
                Definition::Condition(c) => l.program.conditions[c].item,
                _ => continue,
            };
            if !self.has_wide_currency(l.program, item) {
                continue;
            }
            if !takes_value(&r.node, l.program.items[item].is_group()) {
                found.push((r.node.clone(), format!("{} is used here", upper(&r.node))));
            }
        }
        for (node, what) in found {
            if let Err(e) = self.length_of_wide_currency(&node, &what) {
                self.fail(e);
            }
        }
    }

    fn length_of_wide_currency(&self, node: &Rc<Tree>, what: &str) -> Result<()> {
        let place = format!(
            "not supported: {what}, which needs the length of an item whose currency string has a character of several bytes, as no page tells whether \
             \"the number of characters\" of the string are bytes (HRLHLHPDF40G)"
        );
        self.decide("UDT066", &place).map(|_| ()).or_else(|text| error(node, text))
    }

    fn is_wide_currency(&self, program: &sem::Program, item: ItemId) -> bool {
        let Some(picture) = program.items[item].picture.as_ref() else { return false };
        program.pictures.currency_string(&picture.text).is_some_and(sem::CurrencyString::is_wide)
            && numeric_editing(program, picture, false).is_ok_and(|e| e.currency_string().is_some())
    }

    fn has_wide_currency(&self, program: &sem::Program, item: ItemId) -> bool {
        self.is_wide_currency(program, item) || program.items[item].children.iter().any(|&c| self.has_wide_currency(program, c))
    }

    /// The declarations whose place or length depends on that of `item`.
    fn places_after(&self, item: ItemId) -> Vec<(Rc<Tree>, String)> {
        let items = &self.program.items;
        let name = |i: ItemId| items[i].name.clone().unwrap_or_else(|| "FILLER".into());
        let mut out = Vec::new();
        let around: Vec<ItemId> = std::iter::successors(Some(item), |&i| items[i].parent).collect();
        for &i in &around {
            let node = || items[i].node.clone();
            if items[i].occurs.is_some() {
                out.push((node(), format!("{} in a table", name(item))));
            }
            if items[i].redefines.is_some() {
                out.push((node(), format!("the REDEFINES of {}", name(i))));
            }
            if let Some(other) = items.iter().find(|x| x.redefines == Some(i)) {
                out.push((other.node.clone(), format!("a REDEFINES of {}", name(i))));
            }
            let Some(parent) = items[i].parent else { continue };
            let after = items[parent].children.iter().skip_while(|&&c| c != i).skip(1).find(|&&c| items[c].redefines.is_none());
            if let Some(&next) = after {
                out.push((items[next].node.clone(), format!("{}, which is behind {} in its group", name(next), name(item))));
            }
        }
        let renamed = |i: ItemId| items[i].renames.is_some_and(|(a, b)| around.iter().any(|&x| (a..=b).contains(&x)));
        if let Some(i) = (0..items.len()).find(|&i| renamed(i)) {
            out.push((items[i].node.clone(), format!("the RENAMES of {}", name(i))));
        }
        let section = items[*around.last().expect("the item itself")].section;
        if !matches!(section, Section::WorkingStorage | Section::LocalStorage) {
            let what = if section == Section::File { "the record of a file" } else { "a record which is not of WORKING-STORAGE or LOCAL-STORAGE" };
            out.push((items[item].node.clone(), format!("{} in {what}", name(item))));
        }
        out
    }
}

/// Whether the name at `node`, of an item with such a string or of a group with one, is in a place which takes only its value.
fn takes_value(node: &Rc<Tree>, is_group: bool) -> bool {
    let mut at = node.parent();
    while let Some(n) = at {
        let name = n.name().unwrap_or_default();
        if name.ends_with("Statement") {
            let of_groups = matches!(name, "jsonGenerateStatement" | "xmlGenerateStatement" | "initializeStatement");
            // CHANGED shows as many spaces as the item has columns.
            let shows = name == "exhibitStatement" && !n.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("CHANGED"));
            return of_groups
                || !is_group && shows
                || !is_group
                    && matches!(
                        name,
                        "moveStatement" | "displayStatement" | "ifStatement" | "evaluateStatement" | "performStatement"
                            | "computeStatement" | "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement"
                    );
        }
        let is_length = match name {
            "lengthOf" | "byteLengthOf" | "subscript" | "referenceModifier" => true,
            "numericLiteral" | "literalValue" => ["LENGTH ", "BYTE-LENGTH "].iter().any(|w| upper(&n).starts_with(w)),
            "function" | "functionWithoutKeyword" => !n.child_named("functionName").is_some_and(|f| upper(&f) == "NUMVAL-C"),
            _ => n.has_child("referenceModifier"),
        };
        if is_length {
            return false;
        }
        at = n.parent();
    }
    false
}

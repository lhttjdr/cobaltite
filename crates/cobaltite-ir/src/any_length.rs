//! [MF] A parameter `PIC X ANY LENGTH` of a program: its length is that of the argument of each CALL
//! (HRLHLHPDF403 of Visual COBOL and Enterprise Developer 5.0 and later; lrpdf4 of Net Express 4.0).
//!
//! The item has no layout. It has a place in the storage of the program, whose length is a hidden count of 8 bytes in
//! that program's own memory, put there at each CALL. `run` and compiled programs execute it; Java refuses it.

use std::rc::Rc;

use cobaltite_rules::of_dialect::AnyLength;
use cobaltite_runtime::{Kind, Number, Repr};
use cobaltite_semantics as sem;
use sem::ItemId;

use crate::lower::Lowerer;
use crate::syntax::{error, only, Result};
use crate::*;

/// A parameter `ANY LENGTH` of a program, see [`Program::any_lengths`].
#[derive(Clone, Debug)]
pub struct AnyLengthParameter {
    /// Of the items of the semantic model's program.
    pub item: ItemId,
    /// The number of its parameter in [`Program::parameters`].
    pub number: usize,
    /// Where the item is described in the source.
    pub position: Position,
    /// The address of its hidden count of 8 bytes in the program's own memory.
    pub count: usize,
}

/// How long the argument of a CALL is, where its place does not tell it.
#[derive(Clone, Debug, Default)]
pub enum ArgumentLength {
    /// That of the place of the argument.
    #[default]
    OfPlace,
    /// [MF] BY CONTENT of an item with reference modification: the copy is as long as the whole item, so the length is
    /// that of this place, the sender of the copy.
    Of(Place),
    /// Its length is not settled; the text says why and what to do.
    NotTold(String),
}

impl Program {
    /// The entry of [`Program::any_lengths`] for the parameter `number`.
    pub fn any_length_parameter(&self, number: usize) -> Option<&AnyLengthParameter> {
        self.any_lengths.iter().find(|p| p.number == number)
    }

    /// Whether the parameter `number` has ANY LENGTH.
    pub fn has_any_length(&self, number: usize) -> bool {
        self.any_length_parameter(number).is_some()
    }
}

/// Why the bytes of `place` are not told: an address whose bytes are not told, or RETURN-CODE with RTNCODE-SIZE.
/// The same conditions as the start of [`Lowerer::length`].
impl Lowerer<'_> {
    /// Whether `place` is a parameter with ANY LENGTH, or a part of it.
    pub(crate) fn is_any_length(&self, place: &Place) -> bool {
        place.item.is_some_and(|i| self.owner(place).any_length_places.contains_key(&i))
    }

    pub(crate) fn untold_length(&self, place: &Place) -> Option<String> {
        let is_untold_pointer = place.item.is_some_and(|id| self.owner(place).program.has_untold_address(id));
        if is_untold_pointer || self.program.settings.return_code_untold && self.is_return_code(place) {
            return Some(crate::operands::address_untold(&format!("the length of {}", place.name)));
        }
        None
    }

    /// How long an argument is, from its place as it is written: [`ArgumentLength`]. `by_content`: the CALL makes a
    /// copy, which for an item with reference modification has the size of the whole item, not of the part.
    pub(crate) fn argument_length(&self, place: &Place, by_content: bool) -> ArgumentLength {
        let varies = place.cut.is_some() || place.slides.as_ref().is_some_and(|s| !s.size.is_empty());
        if varies && place.part.as_ref().is_none_or(|p| p.length.is_none()) {
            let name = place.name.to_uppercase();
            let remedy = "its length depends on an OCCURS DEPENDING ON, and it is not settled which of its lengths counts";
            return ArgumentLength::NotTold(format!("{remedy}; pass a part with a length, as {name} (1:n)"));
        }
        match &*place.kind {
            Kind::Dbcs(..) => {
                return ArgumentLength::NotTold(
                    "it has DBCS characters, and it is not settled whether its characters or its bytes are the length; MOVE it to an alphanumeric item and pass that".into(),
                );
            }
            Kind::National | Kind::RightNational | Kind::NationalEdited(_) => {
                return ArgumentLength::NotTold(
                    "it has national characters, and it is not settled whether its characters or its bytes are the length; MOVE it to an alphanumeric item and pass that".into(),
                );
            }
            _ => {}
        }
        if let Some(what) = self.untold_length(place) {
            return ArgumentLength::NotTold(format!("{what}; MOVE it to an item of your own and pass that"));
        }
        match by_content && place.part.is_some() {
            true => ArgumentLength::Of(place.clone()),
            false => ArgumentLength::OfPlace,
        }
    }

    /// The clause word of a clause node which cannot stand beside ANY LENGTH.
    fn clause_word(name: &str) -> String {
        match name {
            "justifiedClause" => "JUSTIFIED".into(),
            "globalClause" => "GLOBAL".into(),
            "synchronizedClause" => "SYNC".into(),
            "redefinesClause" => "REDEFINES".into(),
            "valueClause" => "VALUE".into(),
            "blankWhenZeroClause" => "BLANK WHEN ZERO".into(),
            "signClause" => "SIGN".into(),
            "occursClause" => "OCCURS".into(),
            "externalClause" => "EXTERNAL".into(),
            "threadLocalClause" => "THREAD-LOCAL".into(),
            "typedefClause" => "TYPEDEF".into(),
            "basedClause" => "BASED".into(),
            "dynamicLengthClause" => "DYNAMIC LENGTH".into(),
            "groupUsageClause" => "GROUP-USAGE".into(),
            _ => name.strip_suffix("Clause").unwrap_or(name).to_uppercase(),
        }
    }

    /// Why an item of LINKAGE with `ANY LENGTH` cannot be such a parameter, or `None` if it can. `in_header`: whether
    /// the header or an ENTRY names it, so that `None` with `in_header` is no refusal.
    pub(crate) fn any_length_clause_refusal(&self, id: ItemId, name: &str, in_header: bool) -> Option<String> {
        let name = name.to_uppercase();
        let item = &self.program.items[id];
        let page = "HRLHLHPDF403";
        match self.dialect().any_length {
            AnyLength::NotTaken => {
                return Some(format!("not supported: {name}, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet"));
            }
            _ => {}
        }
        if self.is_method() || self.is_function {
            return Some(format!("not supported: {name}, ANY LENGTH, in a function or a method, which Cobaltite does not take yet"));
        }
        if item.level != 1 {
            return Some(format!("{name} cannot have ANY LENGTH: its level is {} and has to be 01 ({page})", item.level));
        }
        let allowed = ["levelNumber", "dataName", "entryName", "cobolWord", "pictureClause", "usageClause", "anyLengthClause"];
        if let Some(c) = item.node.children().iter().find(|c| {
            let name = c.name().unwrap_or_default();
            c.is_node() && !allowed.contains(&name) && !(name == "unknown" && crate::syntax::text_of(c).trim().is_empty())
        }) {
            let word = Self::clause_word(c.name().unwrap_or_default());
            return Some(format!("{name} cannot have ANY LENGTH: beside it only PICTURE and USAGE can stand, and not {word} (HRLHLHPDF402)"));
        }
        match item.picture.as_ref() {
            Some(p) if p.text == "X" || p.text == "N" => {
                if p.text == "N" {
                    return Some(format!("not supported: {name}, ANY LENGTH, with PICTURE N, which Cobaltite does not take yet"));
                }
            }
            Some(p) => return Some(format!("{name} cannot have ANY LENGTH: its PICTURE {} has to be one X or one N ({page})", p.text)),
            None => return Some(format!("{name} cannot have ANY LENGTH: its PICTURE has to be one X or one N ({page})")),
        }
        if self.dialect().any_length == AnyLength::Contained && self.program.parent.is_none() {
            return Some(format!(
                "{name} cannot have ANY LENGTH: {} is not in another program, where Micro Focus has it from Visual COBOL and Enterprise Developer 5.0 on ({page}); describe {name} with its length, as PIC X(n)",
                self.program.name
            ));
        }
        if self.names.iter().any(|&(i, by_value)| i == id && by_value) {
            return Some(format!("{name} cannot have ANY LENGTH: it is BY VALUE in the header, and has to be a parameter BY REFERENCE ({page})"));
        }
        if self.returning == Some(id)
            || (self.returning_is_first && self.has_giving && self.parameters.first() == Some(&id))
            || self.entry_parameters.contains(&id)
            || self.entry_names.values().flatten().any(|n| n.items.iter().any(|&(i, _)| i == id))
        {
            if self.returning == Some(id) || (self.returning_is_first && self.has_giving && self.parameters.first() == Some(&id)) {
                return Some(format!("not supported: {name}, ANY LENGTH, after RETURNING in the header, which Cobaltite does not take yet"));
            }
            return Some(format!("not supported: {name}, ANY LENGTH, after USING of ENTRY, which Cobaltite does not take yet"));
        }
        if self.cics_area.is_some() {
            return Some(format!("not supported: {name}, ANY LENGTH, in a program for CICS, which Cobaltite does not take yet"));
        }
        if self.is_addressed(id) || self.is_moved_with_others(id) {
            return Some(format!("not supported: {name}, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not take yet"));
        }
        if self.program.settings.keeps_all_links || self.keeps_links_at_entries() {
            return Some(format!("not supported: {name}, ANY LENGTH, with STICKY-LINKAGE, which Cobaltite does not take yet"));
        }
        if !in_header {
            return Some(format!("{name} cannot have ANY LENGTH: it is not in the PROCEDURE DIVISION header of {} ({page})", self.program.name));
        }
        None
    }

    /// Makes the place of an item `ANY LENGTH` of a parameter in the storage of the program, with its hidden count.
    pub(crate) fn any_length_parameter(&mut self, id: ItemId, name: &str, number: Option<usize>) -> Result<()> {
        let upper_name = name.to_uppercase();
        if let Some(text) = self.any_length_clause_refusal(id, &upper_name, true) {
            return error(&self.program.items[id].node, text);
        }
        let Some(n) = number else { return Ok(()) };
        let digits = 18;
        let repr = Repr::Native { is_little: self.rules.is_little_endian };
        let count = Place {
            kind: Rc::new(Kind::Number(Number { repr, signed: true, ..Number::counter(digits) })),
            ..self.counter(&format!("(length of {upper_name})"), digits)
        };
        self.any_length_values.push((count.address, vec![0xFF; count.size]));
        let kind = Rc::new(self.kind_of(id)?);
        let place = Place {
            name: upper_name,
            area: Area::Parameter(n),
            address: 0,
            size: sem::MOST_UNBOUNDED as usize,
            kind,
            subscripts: Vec::new(),
            cut: Some(Box::new(Cut {
                count: Expression::Item(count.clone()),
                max: sem::MOST_UNBOUNDED,
                min: 0,
                least: 0,
                is_point: false,
                stride: 1,
                is_inside: false,
                within: Vec::new(),
            })),
            slides: None,
            part: None,
            item: Some(id),
        };
        let range = count.address..count.address + count.size;
        self.local.push(range);
        self.any_length_places.insert(id, place);
        self.records.insert(id, (Area::Parameter(n), 0));
        self.any_lengths.push(AnyLengthParameter { item: id, number: n, position: crate::syntax::position(&self.program.items[id].node), count: count.address });
        Ok(())
    }

    /// The gate of a statement: where a parameter with ANY LENGTH can stand, and where not. `name_text` is its name in
    /// upper case; `name_node` is the tree of the name.
    pub(crate) fn any_length_gate(&self, name_text: &str, name_node: &cobaltite_core::trees::Tree) -> Result<()> {
        let statement = std::iter::successors(name_node.parent(), |n| n.parent()).find(|n| n.is_node_named("statement"));
        let Some(stmt) = statement else {
            return error(name_node, format!("not supported: {name_text}, ANY LENGTH, outside of a statement, which Cobaltite does not take yet"));
        };
        let Ok(verb_node) = only(&stmt) else { return Ok(()) };
        let node_name = verb_node.name().unwrap_or_default();
        let allowed = matches!(
            node_name,
            "moveStatement"
                | "displayStatement"
                | "exhibitStatement"
                | "acceptStatement"
                | "addStatement"
                | "subtractStatement"
                | "multiplyStatement"
                | "divideStatement"
                | "computeStatement"
                | "ifStatement"
                | "evaluateStatement"
                | "performStatement"
                | "searchStatement"
                | "setStatement"
                | "initializeStatement"
                | "stringStatement"
                | "unstringStatement"
                | "inspectStatement"
                | "readStatement"
                | "writeStatement"
                | "rewriteStatement"
                | "releaseStatement"
                | "returnStatement"
        );
        if allowed {
            return Ok(());
        }
        if node_name == "callStatement" {
            let above = |wanted: &str| {
                if name_node.is_node_named(wanted) {
                    return true;
                }
                let mut at = name_node.parent();
                while let Some(n) = at {
                    if n.is_node_named("statement") {
                        return false;
                    }
                    if n.is_node_named(wanted) {
                        return true;
                    }
                    at = n.parent();
                }
                false
            };
            if above("arg") {
                if above("lengthOf") {
                    return error(
                        name_node,
                        format!("not supported: LENGTH OF {name_text}, ANY LENGTH, as an argument, which Cobaltite does not take yet: MOVE it to a number and pass that"),
                    );
                }
                return error(name_node, format!("{name_text}, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that"));
            }
            if above("giving") || above("returning") {
                return error(name_node, format!("{name_text}, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that"));
            }
            return error(name_node, format!("not supported: {name_text}, ANY LENGTH, in CALL, which Cobaltite does not take yet"));
        }
        let verb = match node_name {
            "execCICSStatement" => "EXEC CICS".to_string(),
            "execSQLStatement" => "EXEC SQL".to_string(),
            "execDLIStatement" => "EXEC DLI".to_string(),
            "xmlGenerateStatement" => "XML GENERATE".to_string(),
            "jsonGenerateStatement" => "JSON GENERATE".to_string(),
            "xmlParseStatement" => "XML PARSE".to_string(),
            "jsonParseStatement" => "JSON PARSE".to_string(),
            other => other.strip_suffix("Statement").unwrap_or(other).to_uppercase(),
        };
        error(name_node, format!("not supported: {name_text}, ANY LENGTH, in {verb}, which Cobaltite does not take yet"))
    }
}

/// [MF] Why the argument `a` for parameter `i` of `called` has no length which is told, if its parameter has ANY
/// LENGTH and the argument is not OMITTED. `None` if the argument has a length, or the parameter is not ANY LENGTH.
pub fn not_told_for(called: &Program, i: usize, a: &Argument) -> Option<String> {
    called.any_length_parameter(i)?;
    if matches!(a.passing, Passing::Omitted) {
        return None;
    }
    let ArgumentLength::NotTold(text) = &a.length else { return None };
    let name = called.parameter_name(i);
    let why = text.strip_prefix("not supported: ").unwrap_or(text);
    Some(format!(
        "not supported: {} as the argument for {name} of {}, which has ANY LENGTH: {why}",
        a.place.name.to_uppercase(),
        called.name
    ))
}

#[cfg(test)]
mod tests {
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
    use cobaltite_semantics::{analyze, Dialect, Options as Semantics, Rules};

    fn probe(id: &str) -> String {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../design/probes/mf-any-length/programs.txt")).unwrap().replace("\r\n", "\n");
        let start = text.find(&format!("=== {id} ")).unwrap_or_else(|| panic!("no {id}"));
        let rest = &text[start..];
        let after_facts = rest.splitn(2, '\n').nth(1).unwrap();
        let lines: Vec<&str> = after_facts.lines().collect();
        let mut i = 0;
        while i < lines.len() && lines[i].starts_with("--- ") {
            i += 1;
        }
        let source: Vec<&str> = lines[i..].iter().take_while(|l| !l.starts_with("--- ")).copied().collect();
        source.join("\n")
    }

    /// ANL-135: the programs of ANL-031, 033, 038 and 043 take less than 200 MB, as with PIC X(3): nothing takes the
    /// greatest length (999,999,998) for the size of a copy.
    #[test]
    fn copies_do_not_take_the_greatest_length() {
        for id in ["ANL-031", "ANL-033", "ANL-038", "ANL-043"] {
            let source = probe(id);
            let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
            assert!(results.valid, "{id}: {:?}\n{source}", results.errors);
            let model = analyze(&results.tree.unwrap(), Semantics { rules: Rules::of(Dialect::MicroFocus), ..Default::default() });
            let programs = crate::lower::lower(&model, crate::Options { utf8: true, coverage: false }).unwrap_or_else(|e| panic!("{id}: {e:?}\n{source}"));
            for p in &programs {
                assert!(p.memory.len() < 200_000_000, "{id}: {} takes {} bytes", p.name, p.memory.len());
            }
        }
    }
}

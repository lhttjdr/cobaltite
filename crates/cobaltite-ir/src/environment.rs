//! What the ENVIRONMENT DIVISION says about all of the program: the order of
//! characters, and which files have their records at the same place.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_core::Tag;
use cobaltite_runtime::{figurative_bytes, Collation, Figurative};
use cobaltite_semantics::Definition;

use crate::lower::Lowerer;
use crate::syntax::{below, error, only, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// An order of characters; `None` if it is that of their bytes.
pub(crate) type Order = Option<Rc<Collation>>;

/// All nodes with this name in a program, without those of programs in it.
pub(crate) fn all_below(unit: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
    for c in unit.children() {
        match c.name() {
            Some(n) if n == name => out.push(c),
            // There is none further in.
            None | Some("sourceUnit" | "dataDivision" | "procedureDivision") => {}
            _ => all_below(&c, name, out),
        }
    }
}

fn says(clause: &Rc<Tree>, words: &[&str]) -> bool {
    parts(clause).iter().any(|p| matches!(p, Part::Word(w) if words.contains(&w.as_str())))
}

/// Whether there is something on a debugging line. To the parser these are
/// comments.
fn has_debugging_lines(unit: &Rc<Tree>) -> bool {
    unit.tokens_after_preprocessing().windows(2).any(|w| {
        w[0].has_tag(Tag::INDICATOR_AREA)
            && w[0].text().ends_with(['D', 'd'])
            && w[1].has_tag(Tag::COMMENT)
            && !w[1].text().trim().is_empty()
    })
}

impl Lowerer<'_> {
    /// With WITH DEBUGGING MODE debugging lines are executed.
    pub fn check_debugging_lines(&self) -> Result<()> {
        let clause = self.outwards().find_map(|l| below(&l.program.node, "withDebuggingMode"));
        match clause.filter(|_| has_debugging_lines(&self.program.node)) {
            Some(clause) => error(&clause, "not supported: debugging lines in a program WITH DEBUGGING MODE"),
            None => Ok(()),
        }
    }

    /// PROGRAM COLLATING SEQUENCE
    pub fn program_order(&self) -> Result<Order> {
        let Some(clause) = below(&self.program.node, "programCollatingSequenceClause") else {
            let outer = self.outer.as_ref().filter(|_| self.rules.inherits_collation);
            return Ok(outer.and_then(|o| o.order.clone()));
        };
        match &clause.children_named("alphabetName")[..] {
            [name] if !says(&clause, &["FOR", "ALPHANUMERIC", "NATIONAL"]) => self.alphabet(name),
            _ => unsupported(&clause),
        }
    }

    /// The COLLATING SEQUENCE phrase of SORT or MERGE, or else this order.
    pub fn order_for_sort(&self, statement: &Rc<Tree>, otherwise: Order) -> Result<Order> {
        match statement.child_named("sequence") {
            None => Ok(otherwise),
            Some(phrase) => match &phrase.children_named("alphabetName")[..] {
                [name] => self.alphabet(name),
                _ => unsupported(&phrase),
            },
        }
    }

    /// The order which an alphabet stands for.
    fn alphabet(&self, name: &Rc<Tree>) -> Result<Order> {
        let wanted = upper(name);
        let depth = if self.rules.inherits_collation { usize::MAX } else { 1 };
        for l in self.outwards().take(depth) {
            let mut all = Vec::new();
            all_below(&l.program.node, "alphabetIs", &mut all);
            let Some(clause) = all.iter().find(|a| a.child_named("identifier").is_some_and(|n| upper(&n) == wanted)) else { continue };
            let Some(kind) = clause.child_named("alphabetType") else { return unsupported(clause) };
            let kind = only(&kind)?;
            return match kind.name().unwrap_or_default() {
                "explicitAlphabetType" => Ok(Some(Rc::new(l.explicit(&kind)?))),
                // Characters are in ASCII here.
                "nativeAlphabetType" | "asciiAlphabetType" | "standard1AlphabetType" | "standard2AlphabetType" => Ok(None),
                _ => error(name, format!("not supported: the order of characters of {wanted}, which is {}", text_of(&kind))),
            };
        }
        error(name, format!("{wanted} is not an ALPHABET"))
    }

    fn explicit(&self, alphabet: &Rc<Tree>) -> Result<Collation> {
        let mut places: Vec<Vec<u8>> = Vec::new();
        // Whether ALSO is right before, and whether it can follow.
        let (mut also, mut is_one) = (false, false);
        for p in parts(alphabet) {
            match p {
                Part::Word(w) if w == "ALSO" && is_one => also = true,
                Part::Node(n) if n.is_node_named("literal") => {
                    let characters = self.characters_of_alphabet(&n)?;
                    is_one = characters.len() == 1;
                    match places.last_mut().filter(|_| std::mem::take(&mut also)) {
                        Some(last) if is_one => last.extend(characters),
                        Some(_) => return error(&n, "there can only be one character after ALSO"),
                        None => places.extend(characters.into_iter().map(|c| vec![c])),
                    }
                }
                Part::Node(n) if n.is_node_named("literalRange") && !also => {
                    let ends = n.children_named("literal").iter().map(|l| self.characters_of_alphabet(l)).collect::<Result<Vec<_>>>()?;
                    let [[first], [last]] = [&ends[0][..], &ends[1][..]] else {
                        return error(&n, "there can only be one character before and after THROUGH");
                    };
                    let range = (*first.min(last)..=*first.max(last)).map(|c| vec![c]);
                    if first <= last { places.extend(range) } else { places.extend(range.rev()) }
                    is_one = false;
                }
                _ => return unsupported(alphabet),
            }
        }
        Collation::new(&places).or_else(|c| {
            let c = if c.is_ascii_graphic() { (c as char).to_string() } else { format!("X\"{c:02X}\"") };
            error(alphabet, format!("the character {c} is there twice"))
        })
    }

    /// A number is that of a character, from 1 on.
    fn characters_of_alphabet(&self, literal: &Rc<Tree>) -> Result<Vec<u8>> {
        let text = upper(literal);
        match text.as_str() {
            // These do not depend on the order which is made here, or on that of the program.
            "HIGH-VALUE" | "HIGH-VALUES" => return Ok(figurative_bytes(&Figurative::HighValue, 1)),
            "LOW-VALUE" | "LOW-VALUES" => return Ok(figurative_bytes(&Figurative::LowValue, 1)),
            _ if !text.is_ascii() => return error(literal, "not supported: characters other than ASCII in an ALPHABET"),
            _ => {}
        }
        match self.literal(literal)? {
            Operand::Text(t) => Ok(t),
            Operand::Figurative(f) if !matches!(f, Figurative::All(_)) => Ok(figurative_bytes(&f, 1)),
            Operand::Number(n, _) => match n.to_integer().and_then(|n| u8::try_from(n - 1).ok()).filter(|_| n.scale <= 0) {
                Some(c) => Ok(vec![c]),
                None => error(literal, format!("there is no character with the number {text}")),
            },
            _ => unsupported(literal),
        }
    }

    /// For each file the first one which has its records at the same place.
    pub fn record_areas(&self) -> Result<Vec<FileId>> {
        let files = &self.program.files;
        let is_keyed = |f: FileId| {
            let select = files[f].select.as_ref();
            let organization = select.and_then(|s| s.child_named("organizationClause")).map(|o| upper(&o));
            organization.is_some_and(|o| o.ends_with("INDEXED") || o.ends_with("RELATIVE"))
        };
        let mut areas: Vec<FileId> = (0..files.len()).collect();
        let mut named = vec![false; files.len()];
        let mut clauses = Vec::new();
        all_below(&self.program.node, "sameAreaClause", &mut clauses);
        for clause in clauses {
            let for_records = says(&clause, &["RECORD"]);
            // Work files are in no area which a program could see.
            if says(&clause, &["SORT", "SORT-MERGE"]) || !for_records && !self.rules.keyed_files_share_area {
                continue;
            }
            let mut shared = Vec::new();
            for n in clause.children_named("fileName").iter() {
                let Some(Definition::File(f)) = self.definition(n)? else {
                    return error(n, format!("{} is not a file", upper(n)));
                };
                if for_records && std::mem::replace(&mut named[f], true) {
                    return error(n, format!("{} is in SAME RECORD AREA twice", files[f].name));
                }
                if for_records || is_keyed(f) {
                    if self.external_name(f).is_some() {
                        return error(n, format!("{} is EXTERNAL, so it cannot be in SAME AREA", files[f].name));
                    }
                    shared.push(areas[f]);
                }
            }
            let Some(&first) = shared.iter().min() else { continue };
            areas.iter_mut().filter(|a| shared.contains(a)).for_each(|a| *a = first);
        }
        Ok(areas)
    }
}

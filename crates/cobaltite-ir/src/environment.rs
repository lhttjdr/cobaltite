//! What the ENVIRONMENT DIVISION says about all of the program: the order of
//! characters, and which files have their records at the same place.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{figurative_bytes, Collation, Decimal, Figurative, Kind, Repr, SignPlace};
use cobaltite_rules::{AdvancingNames, SameArea};
use cobaltite_semantics::{Definition, OtherName, Target};

use crate::lower::Lowerer;
use crate::syntax::{below, error, nodes, only, parts, position, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// An order of characters; `None` if it is that of their bytes.
pub(crate) type Order = Option<Rc<Collation>>;

/// What ADVANCING with a name from SPECIAL-NAMES does.
pub enum Channel {
    /// A fixed advance: to the next page, or so many lines.
    Advance(Advance),
    /// AFTER ADVANCING 1 LINE, also where the statement says BEFORE (Micro Focus on DOS,
    /// Windows and OS/2, for C01 to C12, S01 to S05 and CSP).
    AfterOne,
}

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

/// What a name after IS stands for, such as SYSOUT or UPSI-0.
fn system_name(name: &OtherName) -> Option<String> {
    let statement = std::iter::successors(name.name_node.parent(), |n| n.parent()).find(|n| n.is_node_named("specialNameStatement"))?;
    statement.children().iter().find(|c| matches!(c.name(), Some("cobolDevice" | "cobolSwitch"))).map(|n| upper(n))
}

/// The number of a switch: IBM has UPSI-0 to UPSI-7, and GnuCOBOL SWITCH-0 to
/// SWITCH-36. With the configuration for IBM it has UPSI-0 as SWITCH-0.
fn switch_number(system_name: &str) -> Option<u8> {
    let (number, last) = match system_name.split_once('-')? {
        ("UPSI", n) => (n, 7),
        ("SWITCH", n) => (n, LAST_SWITCH),
        _ => return None,
    };
    number.parse().ok().filter(|n: &u8| *n <= last && n.to_string() == number)
}

/// What an alphabet is used for: with NATIVE"EBCDIC" the way out of what is not done yet depends on it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    /// PROGRAM COLLATING SEQUENCE, or that of SORT and MERGE. `is_native`: without the phrase the order is that of NATIVE"EBCDIC".
    Collating { is_native: bool },
    /// IN of SYMBOLIC CHARACTERS.
    Symbols,
    CodeSet,
}

fn says(clause: &Rc<Tree>, words: &[&str]) -> bool {
    parts(clause).iter().any(|p| matches!(p, Part::Word(w) if words.contains(&w.as_str())))
}

fn is_native(order: &Order) -> bool {
    order.as_ref().is_some_and(|o| o.is_native())
}

impl Lowerer<'_> {
    /// PROGRAM COLLATING SEQUENCE
    pub fn program_order(&self) -> Result<Order> {
        let outer = self.outer.as_ref().filter(|_| self.rules.inherits_collation);
        let otherwise = || outer.map_or_else(|| self.native_order(), |o| o.order.clone());
        let Some(clause) = below(&self.program.node, "programCollatingSequenceClause") else { return Ok(otherwise()) };
        match &clause.children_named("alphabetName")[..] {
            [name] if !says(&clause, &["FOR", "ALPHANUMERIC", "NATIONAL"]) => self.alphabet(name, Use::Collating { is_native: is_native(&otherwise()) }),
            _ => unsupported(&clause),
        }
    }

    /// [MF] Whether NATIVE"EBCDIC" orders ASCII data (HRCDRHCDIR4I). With CHARSET"EBCDIC" the bytes are EBCDIC, in their own order.
    fn orders_as_ebcdic(&self) -> bool {
        self.program.settings.native_ebcdic && !self.is_ebcdic()
    }

    /// The order where no clause gives one: that of NATIVE"EBCDIC", or of the bytes.
    pub(crate) fn native_order(&self) -> Order {
        self.orders_as_ebcdic().then(|| Rc::new(Collation::native_ebcdic()))
    }

    /// The COLLATING SEQUENCE phrase of SORT or MERGE, or else this order.
    pub fn order_for_sort(&self, statement: &Rc<Tree>, otherwise: Order) -> Result<Order> {
        match statement.child_named("sequence") {
            None => Ok(otherwise),
            Some(phrase) => match &phrase.children_named("alphabetName")[..] {
                [name] => match self.ebcdic_order(name) {
                    Some(order) => Ok(order),
                    None => self.alphabet(name, Use::Collating { is_native: is_native(&otherwise) }),
                },
                _ => unsupported(&phrase),
            },
        }
    }

    /// [MF] The order of an alphabet which IS EBCDIC (HRLHLHPDF205; the table of HRLHLHACHA01), or `None` for another one: that of the
    /// EBCDIC codes of the bytes, with the code pages 437 and 37 as for CHARSET"EBCDIC" (`cobaltite_runtime::charset`). Only SORT and
    /// MERGE have it: elsewhere HIGH-VALUE and LOW-VALUE would depend on it too, which is not done yet.
    fn ebcdic_order(&self, name: &Rc<Tree>) -> Option<Order> {
        // `alphabet` refuses it then, not yet, as its order is that of NATIVE"EBCDIC" and not of code page 37.
        if self.orders_as_ebcdic() {
            return None;
        }
        let wanted = upper(name);
        let depth = if self.rules.inherits_collation { usize::MAX } else { 1 };
        let clause = self.outwards().take(depth).filter(|_| self.program.settings.rules.sort_by_ebcdic_alphabet == Some(true)).find_map(|l| {
            let mut all = Vec::new();
            all_below(&l.program.node, "alphabetIs", &mut all);
            all.into_iter().find(|a| a.child_named("identifier").is_some_and(|n| upper(&n) == wanted))
        })?;
        clause.child_named("alphabetType").and_then(|k| only(&k).ok()).filter(|k| k.is_node_named("ebcdicAlphabetType"))?;
        // The bytes are EBCDIC then, in their own order.
        if self.is_ebcdic() {
            return Some(None);
        }
        let places: Vec<Vec<u8>> = (0..=255).map(|code| vec![cobaltite_runtime::charset::to_ascii(code)]).collect();
        Collation::new(&places).ok().map(|order| Some(Rc::new(order)))
    }

    /// [MF] With NATIVE"EBCDIC" and ASCII data only the alphabets of ASCII are done, not yet the others: why this one is refused, with
    /// what to write instead. For CODE-SET only NATIVE is refused here, as the others are whatever NATIVE is.
    fn refused_with_native(&self, name: &str, kind: &Rc<Tree>, used: Use) -> Option<String> {
        let kind_name = kind.name().unwrap_or_default();
        if !self.orders_as_ebcdic() || matches!(kind_name, "asciiAlphabetType" | "standard1AlphabetType" | "standard2AlphabetType") {
            return None;
        }
        let is_explicit = kind_name == "explicitAlphabetType";
        let way_out = match used {
            Use::CodeSet if kind_name != "nativeAlphabetType" => return None,
            Use::CodeSet => "leave out CODE-SET, as it translates nothing".to_string(),
            Use::Symbols => "take IN an alphabet which is STANDARD-1, with the number there, as 66 for \"A\"".to_string(),
            Use::Collating { .. } if is_explicit => {
                format!("leave out NATIVE\"EBCDIC\" if the characters which {name} does not name may follow in the order of ASCII")
            }
            Use::Collating { is_native: true } => "leave out COLLATING SEQUENCE, as NATIVE\"EBCDIC\" gives this order without it".to_string(),
            Use::Collating { is_native: false } => {
                "do this in a separate program without PROGRAM COLLATING SEQUENCE, where NATIVE\"EBCDIC\" gives this order".to_string()
            }
        };
        Some(format!(
            "not supported: the order of characters of {name}, which is {}, with NATIVE\"EBCDIC\": only STANDARD-1, STANDARD-2 and ASCII \
             are done with it so far; {way_out}",
            text_of(kind)
        ))
    }

    /// The order which an alphabet stands for.
    fn alphabet(&self, name: &Rc<Tree>, used: Use) -> Result<Order> {
        let wanted = upper(name);
        let depth = if self.rules.inherits_collation { usize::MAX } else { 1 };
        for l in self.outwards().take(depth) {
            let mut all = Vec::new();
            all_below(&l.program.node, "alphabetIs", &mut all);
            let Some(clause) = all.iter().find(|a| a.child_named("identifier").is_some_and(|n| upper(&n) == wanted)) else { continue };
            let Some(kind) = clause.child_named("alphabetType") else { return unsupported(clause) };
            let kind = only(&kind)?;
            if let Some(text) = self.refused_with_native(&wanted, &kind, used) {
                return error(name, text);
            }
            return match kind.name().unwrap_or_default() {
                "explicitAlphabetType" => Ok(Some(Rc::new(l.explicit(&kind)?))),
                // The order of the bytes: with CHARSET"EBCDIC" NATIVE is EBCDIC (HRCDRHCDIR1T, 4I).
                "nativeAlphabetType" => Ok(None),
                "asciiAlphabetType" | "standard1AlphabetType" | "standard2AlphabetType" if self.is_ebcdic() => {
                    error(name, crate::ebcdic::not_yet(&format!("the order of ASCII for {wanted}")))
                }
                // Characters are in ASCII here.
                "asciiAlphabetType" | "standard1AlphabetType" | "standard2AlphabetType" => Ok(None),
                _ => error(name, format!("not supported: the order of characters of {wanted}, which is {}", text_of(&kind))),
            };
        }
        error(name, format!("{wanted} is not an ALPHABET"))
    }

    /// Characters are in ASCII here, so the characters of a file can only be these.
    pub fn check_code_set(&self, name: &Rc<Tree>) -> Result<()> {
        match self.alphabet(name, Use::CodeSet)? {
            None => Ok(()),
            Some(_) => error(name, format!("not supported: {} for CODE-SET", upper(name))),
        }
    }

    fn explicit(&self, alphabet: &Rc<Tree>) -> Result<Collation> {
        let mut places: Vec<Vec<u8>> = Vec::new();
        // Whether ALSO is right before, and whether it can follow.
        let (mut also, mut is_one) = (false, false);
        for p in parts(alphabet) {
            match p {
                Part::Word(w) if w == "ALSO" && is_one => also = true,
                Part::Node(n) if n.is_node_named("literal") => {
                    let characters = self.characters_of_alphabet(&n, self.program.settings.alphabet_start)?;
                    is_one = characters.len() == 1;
                    match places.last_mut().filter(|_| std::mem::take(&mut also)) {
                        Some(last) if is_one => last.extend(characters),
                        Some(_) => return error(&n, "there can only be one character after ALSO"),
                        None => places.extend(characters.into_iter().map(|c| vec![c])),
                    }
                }
                Part::Node(n) if n.is_node_named("literalRange") && !also => {
                    places.extend(self.range_of_characters(&n, self.program.settings.alphabet_start)?.into_iter().map(|c| vec![c]));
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

    /// A number is that of a character, counted from `first`.
    fn characters_of_alphabet(&self, literal: &Rc<Tree>, first: u8) -> Result<Vec<u8>> {
        let text = upper(literal);
        match text.as_str() {
            // These do not depend on the order which is made here, or on that of the program.
            "HIGH-VALUE" | "HIGH-VALUES" => return Ok(figurative_bytes(&Figurative::HighValue, 1)),
            "LOW-VALUE" | "LOW-VALUES" => return Ok(figurative_bytes(&Figurative::LowValue, 1)),
            // [MF] Not a DBCS literal (HRLHLHDBCS0P).
            _ if ["G\"", "G'", "N\"", "N'"].iter().any(|p| text.starts_with(p)) && self.dialect().dbcs_items => {
                return error(literal, format!("{} cannot be in an ALPHABET or CLASS clause, as a DBCS literal cannot be there (HRLHLHDBCS0P)", text_of(literal)));
            }
            _ if !text.is_ascii() => return error(literal, "not supported: characters other than ASCII in an ALPHABET"),
            _ => {}
        }
        match self.literal(literal)? {
            Operand::Text(t) => Ok(t),
            Operand::Figurative(f) if !matches!(f, Figurative::All(_)) => Ok(figurative_bytes(&f, 1)),
            // The first character is number `first`: 1, or in an ALPHABET clause of Micro Focus that of ALPHASTART
            // (HRCDRHCDIR15). A number below it, or above the last character, is none.
            Operand::Number(n, _) => match n.to_integer().and_then(|n| u8::try_from(n - i128::from(first)).ok()).filter(|_| n.scale <= 0) {
                Some(c) => Ok(vec![c]),
                None => error(literal, format!("there is no character with the number {text}")),
            },
            _ => unsupported(literal),
        }
    }

    // -- names for devices and switches --------------------------------------

    /// What is written for a device, or what that name stands for. A name of
    /// the program goes before those which are always there.
    pub fn device(&self, node: &Rc<Tree>) -> Result<String> {
        let name = upper(node);
        for l in self.outwards() {
            let is_it = |o: &&OtherName| o.kind == "mnemonic name" && o.name == name;
            let mut found = l.program.others.iter().filter(is_it);
            match (found.next(), found.next()) {
                (None, _) => {}
                (Some(o), None) => return system_name(o).map_or_else(|| unsupported(node), Ok),
                (Some(_), Some(_)) => return error(node, format!("{name} is ambiguous")),
            }
        }
        Ok(name)
    }

    /// The character which a symbolic character of SPECIAL-NAMES stands for, if `name` is one.
    pub fn symbolic_character(&self, name: &Tree) -> Option<Result<u8>> {
        let Ok(Some(Target { program, definition: Definition::Other(i) })) = self.resolved(name) else { return None };
        let (_, there) = self.around(program)?;
        let other = &there.program.others[i];
        (other.kind == "symbolic character").then(|| there.character_of_symbol(other))
    }

    /// SYMBOLIC CHARACTERS: in each group the names and the numbers go together by their places; a
    /// number is the place of the character in the order of the bytes, from 1 on, or in the
    /// alphabet after IN.
    fn character_of_symbol(&self, symbol: &OtherName) -> Result<u8> {
        let mut clauses = Vec::new();
        all_below(&self.program.node, "symbolicChars", &mut clauses);
        for clause in &clauses {
            let (mut pairs, mut names, mut numbers, mut alphabet) = (Vec::new(), Vec::new(), Vec::new(), None);
            for n in nodes(clause) {
                match n.name().unwrap_or_default() {
                    "symbolicCharacter" if !numbers.is_empty() => {
                        if names.len() != numbers.len() {
                            return error(clause, "SYMBOLIC CHARACTERS needs as many numbers as names");
                        }
                        pairs.extend(std::mem::take(&mut names).into_iter().zip(std::mem::take(&mut numbers)));
                        names.push(n);
                    }
                    "symbolicCharacter" => names.push(n),
                    "integerLiteral" => numbers.push(n),
                    "identifier" => alphabet = Some(n),
                    _ => return unsupported(clause),
                }
            }
            if names.len() != numbers.len() {
                return error(clause, "SYMBOLIC CHARACTERS needs as many numbers as names");
            }
            pairs.extend(names.into_iter().zip(numbers));
            let is_it = |n: &Rc<Tree>| below(n, "cobolWord").is_some_and(|w| Rc::ptr_eq(&w, &symbol.name_node));
            let Some((_, number)) = pairs.iter().find(|(n, _)| is_it(n)) else { continue };
            if self.is_ebcdic() {
                return error(number, crate::ebcdic::not_yet(&format!("the symbolic character {}", symbol.name)));
            }
            // [MF] The first is the number of SYMBSTART, 1 by default, 0 for older products, or any other up to 255
            // (HRCDRHCDIR6W); a number below it is no character.
            let start = usize::from(self.program.settings.symbol_start);
            let place = upper(number).parse::<usize>().ok().and_then(|p| p.checked_sub(start));
            let order = match &alphabet {
                Some(a) => self.alphabet(a, Use::Symbols)?,
                None if self.orders_as_ebcdic() => {
                    let text = format!(
                        "not supported: the symbolic character {} with NATIVE\"EBCDIC\", as its number goes by the native order (HRLHLHPDF205), \
                         which is not done here yet; give it IN an alphabet which is STANDARD-1, with its number there, as 66 for \"A\"",
                        symbol.name
                    );
                    return error(number, text);
                }
                None => None,
            };
            let character = place.and_then(|p| match &order {
                Some(o) => o.character(p),
                None => u8::try_from(p).ok(),
            });
            return match character {
                Some(c) => Ok(c),
                None => error(number, format!("there is no character with the number {}", upper(number))),
            };
        }
        error(&symbol.name_node, format!("not supported: the symbolic character {}, whose clause was not found", symbol.name))
    }

    /// What a name from SPECIAL-NAMES is, if it is one.
    pub(crate) fn special(&self, node: &Rc<Tree>) -> Option<(&Self, &OtherName)> {
        match self.resolved(&self.name(node).ok()?.node) {
            Ok(Some(Target { program, definition: Definition::Other(i) })) => {
                let (_, there) = self.around(program)?;
                Some((there, &there.program.others[i]))
            }
            _ => None,
        }
    }

    /// Where WRITE goes for a name after ADVANCING, if it is one for that.
    pub fn channel(&self, node: &Rc<Tree>) -> Result<Option<Channel>> {
        let Some((_, o)) = self.special(node).filter(|s| s.1.kind == "mnemonic name") else { return Ok(None) };
        let name = system_name(o).unwrap_or_default();
        let is_one = |letter: char, last: u8| {
            name.strip_prefix(letter).filter(|n| n.len() == 2).and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=last).contains(&n))
        };
        let is_channel = is_one('C', 12) || is_one('S', 5) || name == "CSP";
        if is_channel {
            self.needs("run.files.advancing-names", node)?;
        }
        match name.as_str() {
            "FORMFEED" => Ok(Some(Channel::Advance(Advance::Page))),
            _ if !is_channel => error(node, format!("not supported: ADVANCING with a name for {name}")),
            _ => match self.rules.advancing_names {
                AdvancingNames::Page => Ok(Some(Channel::Advance(Advance::Page))),
                AdvancingNames::AsAfterOne => Ok(Some(Channel::AfterOne)),
                AdvancingNames::ByName => match name.as_str() {
                    "C01" => Ok(Some(Channel::Advance(Advance::Page))),
                    "CSP" => Ok(Some(Channel::Advance(Advance::Lines(Expression::Number(Decimal::ZERO))))),
                    // What is there depends on how the printer is set up.
                    _ => error(node, format!("not supported: ADVANCING with a name for {name}: only C01 and CSP")),
                },
            },
        }
    }

    /// The number of the switch which SET has the name of, if it is one.
    pub fn switch(&self, node: &Rc<Tree>) -> Result<Option<u8>> {
        let Some((_, o)) = self.special(node).filter(|s| s.1.kind == "mnemonic name") else { return Ok(None) };
        let name = system_name(o).unwrap_or_default();
        match switch_number(&name) {
            Some(n) => Ok(Some(n)),
            None => error(node, format!("not supported: {name} as a switch")),
        }
    }

    /// Whether the name is the condition of a switch, without asking which kind of switches the program has.
    pub(crate) fn is_switch_condition(&self, node: &Rc<Tree>) -> bool {
        self.special(node).is_some_and(|(_, o)| o.kind == "switch condition")
    }

    /// `ON STATUS IS name`
    pub fn switch_condition(&self, node: &Rc<Tree>) -> Result<Option<Condition>> {
        let Some((_, o)) = self.special(node).filter(|s| s.1.kind == "switch condition") else { return Ok(None) };
        let name = self.name(node)?;
        if !name.subscripts.is_empty() || name.modifier.is_some() {
            return unsupported(node);
        }
        let system_name = system_name(o).unwrap_or_default();
        let Some(number) = switch_number(&system_name) else {
            return error(node, format!("not supported: {system_name} as a switch"));
        };
        // The last word before it which is one of these.
        let mut on = None;
        for c in o.name_node.parent().iter().flat_map(|s| s.children()) {
            if Rc::ptr_eq(&c, &o.name_node) {
                break;
            }
            match c.token().map(|t| t.text().to_uppercase()).as_deref() {
                Some("ON") => on = Some(true),
                Some("OFF") => on = Some(false),
                _ => {}
            }
        }
        let Some(on) = on else { return unsupported(node) };
        self.switch_kind(node)?;
        Ok(Some(Condition::Switch(number, on)))
    }

    /// [MF] Which kind of switches the use of one at `node` has, by the last SWITCH-TYPE before it ("$SET: 任意", HRCDRHCDIR6V; HHBUCHCOMP08).
    /// A program has one kind here, `Program::own_switches` and `iso_switches`, that of its first use; another use of another kind is
    /// refused.
    pub(crate) fn switch_kind(&self, node: &Rc<Tree>) -> Result<()> {
        let settings = self.program.settings_at(node);
        let kind = (settings.own_switches, settings.iso_switches);
        let mut first = self.switches.borrow_mut();
        let (first_kind, first_node) = first.get_or_insert_with(|| (kind, node.clone()));
        if *first_kind == kind {
            return Ok(());
        }
        let value = |(_, is_iso): (bool, bool)| if is_iso { '2' } else { '1' };
        let text = format!(
            "not supported: {} with SWITCH-TYPE\"{}\", as {} in line {} is used with SWITCH-TYPE\"{}\": a program has one kind of switches here \
             (HRCDRHCDIR6V, HHBUCHCOMP08); write the $SET before the first statement which uses a switch, or behind the last",
            upper(node),
            value(kind),
            upper(first_node),
            position(first_node).line,
            value(*first_kind),
        );
        error(node, text)
    }

    /// Whether an item only has characters of a CLASS.
    pub fn class_of_program(&self, place: Place, node: &Rc<Tree>) -> Result<Condition> {
        let Some((there, o)) = self.special(node).filter(|s| s.1.kind == "class name") else { return unsupported(node) };
        match &*place.kind {
            Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_)) => {
                return error(node, format!("{} has to have USAGE DISPLAY here", place.name));
            }
            // Which character a digit with a sign is depends on the machine.
            Kind::Number(n) if n.signed && !matches!(n.repr, Repr::Zoned(p) if matches!(p, SignPlace::Leading | SignPlace::Trailing)) && !self.rules.is_exact() => {
                return error(node, format!("not supported: the class {} for {}, which has a sign", o.name, place.name));
            }
            Kind::Floating(_) => return error(node, format!("{} has to have USAGE DISPLAY here", place.name)),
            Kind::ExternalFloat(_) => {
                return error(node, format!("{} cannot be used in a class condition, as class conditions cannot be used for external floating-point items", place.name));
            }
            _ => {}
        }
        let Some(clause) = o.name_node.parent().filter(|n| n.is_node_named("classIs")) else { return unsupported(node) };
        // The numbers count from 1 (HRLHLHPDF205: "within the range of one (1) through the maximum number of characters
        // in the native character set"), whatever ALPHASTART is, which counts in an ALPHABET clause only (HRCDRHCDIR15).
        let mut all = Vec::new();
        for p in parts(&clause) {
            let needs_order = |n: &Rc<Tree>| n.is_node_named("literalRange") || n.is_node_named("literal") && matches!(there.literal(n), Ok(Operand::Number(..)));
            match p {
                Part::Word(w) if matches!(w.as_str(), "CLASS" | "IS") => {}
                Part::Node(n) if Rc::ptr_eq(&n, &o.name_node) => {}
                Part::Node(n) if there.orders_as_ebcdic() && needs_order(&n) => {
                    let text = format!(
                        "not supported: the class {} with NATIVE\"EBCDIC\", as its THROUGH or number goes by the native order (HRLHLHPDF205), \
                         which is not done here yet; write its characters in a literal, as \"0123456789\" for \"0\" THROUGH \"9\"",
                        o.name
                    );
                    return error(node, text);
                }
                Part::Node(n) if n.is_node_named("literal") => all.extend(there.characters_of_alphabet(&n, 1)?),
                Part::Node(n) if n.is_node_named("literalRange") => all.extend(there.range_of_characters(&n, 1)?),
                _ => return unsupported(&clause),
            }
        }
        all.sort_unstable();
        all.dedup();
        Ok(Condition::Characters(place, all.into()))
    }

    /// `"A" THROUGH "Z"`, or the other way round.
    fn range_of_characters(&self, range: &Rc<Tree>, first: u8) -> Result<Vec<u8>> {
        let ends = range.children_named("literal").iter().map(|l| self.characters_of_alphabet(l, first)).collect::<Result<Vec<_>>>()?;
        let [[first], [last]] = [&ends[0][..], &ends[1][..]] else {
            return error(range, "there can only be one character before and after THROUGH");
        };
        let all = *first.min(last)..=*first.max(last);
        Ok(if first <= last { all.collect() } else { all.rev().collect() })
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
        // [ACU] APPLY PRINT-CONTROL makes print files, and LOCK-HOLDING changes the locks (p. 4-34).
        all_below(&self.program.node, "acuApply", &mut clauses);
        if let Some(clause) = clauses.pop() {
            return unsupported(&clause);
        }
        all_below(&self.program.node, "sameAreaClause", &mut clauses);
        for clause in clauses {
            let for_records = says(&clause, &["RECORD"]);
            if !says(&clause, &["SORT", "SORT-MERGE"]) && !for_records {
                self.needs("run.files.same-area", &clause)?;
            }
            // Work files are in no area which a program could see.
            if says(&clause, &["SORT", "SORT-MERGE"]) || !for_records && self.rules.same_area == SameArea::NoEffect {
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
                if for_records || self.rules.same_area == SameArea::Storage || is_keyed(f) {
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

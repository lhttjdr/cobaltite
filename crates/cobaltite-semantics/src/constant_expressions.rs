//! The value of a level 78 constant which is an expression, such as
//! `78 K VALUE 2 * 3 + 1`.
//!
//! The numbers are integers; all operators are taken alike, from left to right,
//! and what is in parentheses first (Micro Focus, HRLHLHPDF40R; GnuCOBOL does
//! the same). What the logical operators do is a rule: [`ConstantLogic`]. With LEVEL78-PREC of Micro Focus the operators
//! have the order of arithmetic expressions: [`Operators`].

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::ConstantLogic;

use crate::syntax::*;
use crate::Program;

/// A piece of the expression.
#[derive(Debug)]
enum Piece {
    /// A literal, or a name.
    Operand { text: String, figurative: bool, is_name: bool },
    /// An operator, a parenthesis or a keyword, in upper case.
    Word(String),
}

/// How the operators of an expression are worked out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Operators {
    /// Without it no operator is worked out.
    logic: Option<ConstantLogic>,
    /// [MF] LEVEL78-PREC: "normal arithmetic rules (BODMAS)" (chq1747658133654 of Visual COBOL 11.0) in place of left to right.
    in_normal_order: bool,
    /// `**`, `B-AND`, `B-OR` and `B-XOR` are operators: the rule `types.constant-powers-and-bits`.
    has_powers_and_bits: bool,
    /// What `LENGTH OF X"0"` counts.
    odd: OddDigits,
    /// [MF] A literal without a character is one space, see [`EMPTY_LITERAL`].
    empty_is_space: bool,
}

impl Operators {
    pub fn of(settings: &cobaltite_rules::options::Settings, in_normal_order: bool) -> Operators {
        let rules = &settings.rules;
        let has_powers_and_bits = rules.constant_powers_and_bits == Some(true) && !settings.acu;
        Operators { logic: rules.constant_logic, in_normal_order, has_powers_and_bits, odd: OddDigits::of(settings), empty_is_space: rules.empty_literal_is_space == Some(true) }
    }

    fn has(&self, word: &str) -> bool {
        matches!(word, "+" | "-" | "*" | "/" | "AND" | "OR" | "EXCLUSIVE") || self.has_powers_and_bits && matches!(word, "**" | "B-AND" | "B-OR" | "B-XOR")
    }
}

/// The place of an operator in the order of arithmetic expressions, the greatest first; those alike from left to right
/// (3vJulV6IiNNG6rwOOvyK~w of Visual COBOL 11.0, HRLHLPDF603U007). AND, OR and EXCLUSIVE OR are not in that list: 0, see
/// [`Evaluation::is_untold`].
fn rank(operator: &str) -> u8 {
    match operator {
        "**" => 6,
        "*" | "/" => 5,
        "+" | "-" => 4,
        "B-AND" => 3,
        "B-XOR" => 2,
        "B-OR" => 1,
        _ => 0,
    }
}

/// The value of the expression in the clause, if it is not just a literal and
/// all of it can be worked out. `constant` gives the value of an earlier
/// constant, `length` the bytes of an item, once they are known, and `offset` the
/// value of `START OF` an item, or with `None` that of `NEXT`; `compiled` is what `DATE-COMPILED` gives, see
/// [`date_compiled`].
pub(crate) fn value(
    clause: &Rc<Tree>,
    operators: Operators,
    compiled: Option<i64>,
    constant: &dyn Fn(&str) -> Option<String>,
    length: &dyn Fn(&str) -> Option<i64>,
    offset: &dyn Fn(Option<&str>) -> Option<i64>,
) -> Option<i64> {
    let constant = |name: &str| constant(name).as_deref().and_then(integer).map(Number::plain);
    let offset = |name: Option<&str>| offset(name).map(Number::plain);
    evaluate(clause, operators, compiled, &constant, length, &offset).ok().flatten().and_then(Number::known)
}

/// A number, or an offset in a record whose own place is not known (`START OF` and `NEXT` outside
/// the LINKAGE SECTION and EXTERNAL records, see [`known_offset`]). Two offsets in the same record
/// differ by a number all the same, as `NEXT - START OF R` in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Number {
    /// The level 01 or 77 item from whose start `n` counts, if the count does not start there.
    record: Option<crate::ItemId>,
    n: i64,
}

impl Number {
    fn plain(n: i64) -> Number {
        Number { record: None, n }
    }

    fn known(self) -> Option<i64> {
        self.record.is_none().then_some(self.n)
    }
}

/// The order of the operators is not told: the point UDT059.
struct UntoldOrder;

/// As [`value`], with offsets in records.
fn evaluate(
    clause: &Rc<Tree>,
    operators: Operators,
    compiled: Option<i64>,
    constant: &dyn Fn(&str) -> Option<Number>,
    length: &dyn Fn(&str) -> Option<i64>,
    offset: &dyn Fn(Option<&str>) -> Option<Number>,
) -> Result<Option<Number>, UntoldOrder> {
    let mut pieces = pieces_of(clause);
    // `**` is two tokens.
    let is_star = |p: Option<&Piece>| matches!(p, Some(Piece::Word(w)) if w == "*");
    for i in (1..pieces.len()).rev() {
        if is_star(pieces.get(i)) && is_star(pieces.get(i - 1)) {
            pieces.remove(i);
            pieces[i - 1] = Piece::Word("**".into());
        }
    }
    // The keywords of the clause.
    while matches!(pieces.first(), Some(Piece::Word(w)) if matches!(w.as_str(), "VALUE" | "VALUES" | "IS" | "ARE")) {
        pieces.remove(0);
    }
    let has_operator = pieces.iter().any(|p| matches!(p, Piece::Word(w) if operators.has(w)));
    let is_literal = matches!(pieces.first(), Some(Piece::Operand { .. }));
    if !has_operator && is_literal {
        return Ok(None);
    }
    let mut e = Evaluation { pieces: &pieces, at: 0, operators, compiled, constant, length, offset, met_untold: false };
    let v = e.expression();
    match e.met_untold {
        true => Err(UntoldOrder),
        false => Ok(v.filter(|_| e.at == pieces.len())),
    }
}

fn flatten(node: &Rc<Tree>, out: &mut Vec<Piece>) {
    let operand = ["literal", "numericLiteral", "integer", "alphanumericLiteral", "identifier", "constant", "dataName"];
    if let Some(name) = node.name().filter(|n| operand.contains(n)) {
        let is_name = matches!(name, "identifier" | "constant" | "dataName") || first_below(node, "integerConstant").is_some();
        // With its spaces, which part the names of a qualified one: see [`named_item`].
        let text = if name == "identifier" { node.program_text().trim().to_string() } else { text_of(node) };
        out.push(Piece::Operand { text, figurative: first_below(node, "figurativeConstant").is_some(), is_name });
    } else if node.is_token() {
        let text = text_of(node);
        if !text.is_empty() {
            out.push(Piece::Word(text.to_uppercase()));
        }
    } else {
        for c in node.children() {
            flatten(&c, out);
        }
    }
}

/// What LENGTH, SIZE and START in the value of a level 78 are of: the word, and the name with its qualifiers and subscripts, both in
/// capitals.
pub(crate) fn items_measured(clause: &Rc<Tree>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut word = None;
    for piece in pieces_of(clause) {
        match piece {
            Piece::Word(w) if w == "OF" => {}
            Piece::Word(w) => word = matches!(w.as_str(), "LENGTH" | "SIZE" | "START").then_some(w),
            Piece::Operand { text, is_name, .. } => out.extend(word.take().filter(|_| is_name).map(|w| (w, text.to_uppercase()))),
        }
    }
    out
}

/// The names in the value of a level 78, in capitals, those of qualifiers and subscripts included.
pub(crate) fn names_in(clause: &Rc<Tree>) -> Vec<String> {
    let mut out = Vec::new();
    for piece in pieces_of(clause) {
        let Piece::Operand { text, is_name: true, .. } = piece else { continue };
        let text = without_literals(&text).to_uppercase();
        let words = text.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | ':')).filter(|w| !w.is_empty() && !matches!(*w, "OF" | "IN"));
        out.extend(words.map(String::from));
    }
    out
}

fn pieces_of(clause: &Rc<Tree>) -> Vec<Piece> {
    let mut pieces = Vec::new();
    clause.children().iter().for_each(|c| flatten(c, &mut pieces));
    pieces
}

struct Evaluation<'a> {
    pieces: &'a [Piece],
    at: usize,
    operators: Operators,
    /// What `DATE-COMPILED` gives, if it is known: see [`date_compiled`].
    compiled: Option<i64>,
    constant: &'a dyn Fn(&str) -> Option<Number>,
    length: &'a dyn Fn(&str) -> Option<i64>,
    offset: &'a dyn Fn(Option<&str>) -> Option<Number>,
    /// See [`Evaluation::is_untold`].
    met_untold: bool,
}

impl Evaluation<'_> {
    fn word(&self) -> Option<&str> {
        match self.pieces.get(self.at) {
            Some(Piece::Word(w)) => Some(w),
            _ => None,
        }
    }

    fn take(&mut self, word: &str) -> bool {
        let found = self.word() == Some(word);
        self.at += usize::from(found);
        found
    }

    /// Operands and operators up to the end or the parenthesis which closes them.
    fn expression(&mut self) -> Option<Number> {
        if self.is_untold() {
            self.met_untold = true;
            return None;
        }
        self.from_rank(0)
    }

    /// [MF] Whether AND, OR, EXCLUSIVE OR or NOT is beside another operator with LEVEL78-PREC, outside the parentheses in
    /// the expression: no page tells which of them comes first, the point UDT059. Not where all operators are the same and `NOT`
    /// is before the last operand alone; with an operator after its operand, as in `6 AND NOT 3 AND 5`, it can be that of `3` or of
    /// `3 AND 5`.
    fn is_untold(&self) -> bool {
        if !self.operators.in_normal_order {
            return false;
        }
        let word = |i: usize| match self.pieces.get(i) {
            Some(Piece::Word(w)) => Some(w.as_str()),
            _ => None,
        };
        let (mut depth, mut has_logical, mut has_not, mut met) = (0, false, false, Vec::new());
        for i in self.at..self.pieces.len() {
            match word(i) {
                Some("(") => depth += 1,
                Some(")") if depth == 0 => break,
                Some(")") => depth -= 1,
                _ if depth > 0 => {}
                Some("NOT") => (has_logical, has_not) = (true, true),
                Some("OR") if i > 0 && word(i - 1) == Some("EXCLUSIVE") => {}
                Some(op) if self.operators.has(op) => {
                    if has_not {
                        return true;
                    }
                    has_logical |= rank(op) == 0;
                    met.push(op);
                }
                _ => {}
            }
        }
        has_logical && met.iter().any(|op| *op != met[0])
    }

    /// Operands and the operators between them from this rank on: from left to right, and with LEVEL78-PREC those of a higher
    /// rank first.
    fn from_rank(&mut self, least: u8) -> Option<Number> {
        let mut value = self.operand()?;
        while let Some(op) = self.word().filter(|w| self.operators.has(w)).map(str::to_string) {
            let in_order = self.operators.in_normal_order;
            if in_order && rank(&op) < least {
                break;
            }
            self.at += 1;
            // OR after EXCLUSIVE is not underlined, so it can be left out (GUID-B76959B4).
            if op == "EXCLUSIVE" {
                self.take("OR");
            }
            let not = self.take("NOT");
            let mut right = if in_order { self.from_rank(rank(&op) + 1)? } else { self.operand()? };
            if not {
                right = match self.operators.logic? {
                    ConstantLogic::Bits => Number::plain(!right.known()?),
                    ConstantLogic::Truth => return None,
                };
            }
            value = self.apply(&op, value, right)?;
        }
        Some(value)
    }

    fn apply(&self, op: &str, a: Number, b: Number) -> Option<Number> {
        let logic = self.operators.logic?;
        // An offset in a record plus or minus a number is one in the same record; two offsets in the
        // same record differ by a number.
        let record = match (op, a.record, b.record) {
            (_, None, None) => None,
            ("+" | "-", Some(r), None) | ("+", None, Some(r)) => Some(r),
            ("-", Some(r), Some(s)) if r == s => None,
            _ => return None,
        };
        let (a, b) = (a.n, b.n);
        let v = match (op, logic) {
            ("+", _) => a.checked_add(b)?,
            ("-", _) => a.checked_sub(b)?,
            ("*", _) => a.checked_mul(b)?,
            ("/", _) => a.checked_div(b)?,
            // 0 ** 0 has no value, as in COMPUTE.
            ("**", _) => a.checked_pow(u32::try_from(b).ok().filter(|b| a != 0 || *b != 0)?)?,
            ("AND" | "B-AND", ConstantLogic::Bits) => a & b,
            ("OR" | "B-OR", ConstantLogic::Bits) => a | b,
            ("EXCLUSIVE" | "B-XOR", ConstantLogic::Bits) => a ^ b,
            ("AND", ConstantLogic::Truth) => i64::from(a != 0 && b != 0),
            ("OR", ConstantLogic::Truth) => i64::from(a != 0 || b != 0),
            _ => return None,
        };
        // Micro Focus: a result below zero is not defined.
        (logic == ConstantLogic::Truth || v >= 0).then_some(Number { record, n: v })
    }

    fn operand(&mut self) -> Option<Number> {
        if self.take("(") {
            let v = self.expression()?;
            return self.take(")").then_some(v);
        }
        if self.take("DATE-COMPILED") {
            // The value depends on the day (or on SOURCE_DATE_EPOCH): the inputs of the analysis say so, and the key
            // of the index cache takes the date (cobaltite-cli index_cache.rs).
            if let Some(date) = self.compiled {
                cobaltite_core::inputs::variable("SOURCE_DATE_EPOCH");
                // The date used, so that an analysis which crosses midnight is keyed by it (no variable has `=`).
                cobaltite_core::inputs::variable(&format!("DATE-COMPILED={date}"));
            }
            return self.compiled.map(Number::plain);
        }
        if self.take("NEXT") {
            return (self.offset)(None);
        }
        if self.take("START") {
            self.take("OF");
            let Some(Piece::Operand { text, is_name: true, .. }) = self.pieces.get(self.at) else { return None };
            self.at += 1;
            return (self.offset)(Some(&text.to_uppercase()));
        }
        if self.take("LENGTH") || self.take("SIZE") {
            self.take("OF");
            let Some(Piece::Operand { text, figurative, is_name }) = self.pieces.get(self.at) else { return None };
            self.at += 1;
            return match (is_name, figurative) {
                (true, _) => (self.length)(&text.to_uppercase()),
                (false, true) => Some(1),
                (false, false) if self.operators.empty_is_space && matches!(text.as_str(), "\"\"" | "''") => Some(EMPTY_LITERAL.len() as i64),
                (false, false) => length(text, self.operators.odd),
            }
            .map(Number::plain);
        }
        let Some(Piece::Operand { text, is_name, .. }) = self.pieces.get(self.at) else { return None };
        self.at += 1;
        if *is_name {
            return (self.constant)(&text.to_uppercase());
        }
        integer(text).map(Number::plain)
    }
}

pub(crate) fn integer(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('+').unwrap_or(text);
    let unsigned = digits.strip_prefix('-').unwrap_or(digits);
    (!unsigned.is_empty() && unsigned.bytes().all(|b| b.is_ascii_digit())).then(|| digits.parse().ok())?
}

/// LENGTH OF a literal: the bytes of characters, or the digits of a number
/// without its sign and point; one of floating point counts these too.
fn length(text: &str, odd: OddDigits) -> Option<i64> {
    let quote = text.chars().next()?;
    if matches!(quote, '"' | '\'') {
        let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
        return inner.is_ascii().then(|| (inner.len() - inner.matches(quote).count() / 2) as i64);
    }
    // [MF] Z"abc" has a null at the end (lhclan of Server Express 5.1).
    if let Some(quoted) = text.strip_prefix(['Z', 'z']).filter(|q| q.starts_with(['"', '\''])) {
        return length(quoted, odd).map(|n| n + 1);
    }
    // [MF] C"a\tb" has one character for each escape sequence (8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0).
    if let Some(quoted) = text.strip_prefix(['C', 'c']).filter(|q| q.starts_with(['"', '\''])) {
        return control_literal(quoted).ok().filter(|t| t.is_ascii()).map(|t| t.len() as i64);
    }
    if let Some(hex) = text.strip_prefix(['X', 'x']) {
        let quote = hex.chars().next().filter(|q| matches!(q, '"' | '\''))?;
        let digits = hex.strip_prefix(quote)?.strip_suffix(quote)?;
        return hexadecimal_bytes(digits, odd).map(|b| b.len() as i64);
    }
    let number = text.trim_start_matches(['+', '-']);
    let digits = number.bytes().filter(u8::is_ascii_digit).count();
    // One of floating point: "a sign character (whether specified or not), the digits of the mantissa and exponent (excluding
    // leading zeroes), the decimal point, the E or e character, and the exponent sign (whether specified or not)"
    // (HRLHLHPDF40R of 7.0). No page tells whether a mantissa or an exponent of zeros alone has a digit left.
    if let Some((mantissa, exponent)) = number.split_once(['E', 'e']) {
        let digits_of = |part: &str| {
            let digits: String = part.chars().filter(char::is_ascii_digit).collect();
            Some(digits.trim_start_matches('0').len()).filter(|&n| n > 0)
        };
        let has_point = mantissa.contains(['.', ',']);
        let is_number = |part: &str| part.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b','));
        let exponent = exponent.trim_start_matches(['+', '-']);
        if !has_point || !is_number(mantissa) || !is_number(exponent) {
            return None;
        }
        return Some((4 + digits_of(mantissa)? + digits_of(exponent)?) as i64);
    }
    (digits > 0 && number.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b','))).then_some(digits as i64)
}

/// Once the items are laid out: the constants with LENGTH OF or SIZE OF an item,
/// and those after them which use them. That of an item with OCCURS (but with ACU),
/// or of one whose size varies, is not worked out.
/// `around` gives the value of a constant of a program around, for a name which no earlier entry has.
pub(crate) fn after_layout(p: &mut Program, around: &dyn Fn(&str) -> Option<String>) {
    let compiled = date_compiled(&p.settings);
    let has_lengths = p.settings.rules.dialect().level_78_lengths_and_dates && !p.settings.acu;
    // Those which are offsets in a record whose place is not known: they have no value, but those
    // after them may, as `NEXT - START OF R`.
    let mut relative: Vec<Option<Number>> = vec![None; p.constants.len()];
    let mut untold = Vec::new();
    for i in 0..p.constants.len() {
        let Some(clause) = p.constants[i].node.child_named("constantValueClause") else { continue };
        if integer(&p.constants[i].value).is_some() {
            continue;
        }
        // What made it have no value, for the point of the registry: an offset in a record whose place is not known
        // (UDT047), LENGTH OF an item with OCCURS (UDT048), or operators whose order is not told (UDT059), here or in a
        // constant it names.
        let (met_offset, met_table, met_order) = (std::cell::Cell::new(false), std::cell::Cell::new(false), std::cell::Cell::new(false));
        // [MF] LENGTH OF or START OF an item with an address in it or before it, whose size is not told (HRCDRHCDIR92).
        let met_address = std::cell::Cell::new(false);
        let is_untold = |id: crate::ItemId, of_length: bool| {
            let (offset, size) = p.untold_layout(id);
            met_address.set(met_address.get() || if of_length { size } else { offset });
        };
        let earlier = |n: &str| {
            let Some(j) = p.constants[..i].iter().rposition(|c| c.name == n) else {
                return around(n).as_deref().and_then(integer).map(Number::plain);
            };
            met_offset.set(met_offset.get() || p.constants[j].unknown == Some("UDT047") || relative[j].is_some_and(|r| r.record.is_some()));
            met_table.set(met_table.get() || p.constants[j].unknown == Some("UDT048"));
            met_order.set(met_order.get() || p.constants[j].unknown == Some("UDT059"));
            relative[j].or_else(|| integer(&p.constants[j].value).map(Number::plain))
        };
        let length = |n: &str| {
            let named = named_item(p, n);
            let is_whole_table = named.as_ref().is_some_and(|f| p.items[f.item].occurs.is_some() && f.subscripts.is_empty());
            met_table.set(met_table.get() || is_whole_table);
            if let Some(f) = named {
                is_untold(f.item, true);
            }
            item_length(p, n, &[])
        };
        let offset = |name: Option<&str>| {
            let found = match name {
                Some(n) => {
                    let found = named_item(p, n)?;
                    is_untold(found.item, false);
                    let (layout, record) = known_offset(p, found.item)?;
                    Some(Number { record, n: i64::try_from(layout.offset.checked_add(found.after_first(p)?)?).ok()? })
                }
                None => {
                    met_address.set(met_address.get() || is_next_untold(p, &p.constants[i].node));
                    next(p, &p.constants[i].node)
                }
            };
            met_offset.set(met_offset.get() || found.is_some_and(|f| f.record.is_some()));
            found
        };
        let operators = Operators::of(&p.settings, p.constants[i].in_normal_order);
        let value = evaluate(&clause, operators, compiled, &earlier, &length, &offset).unwrap_or_else(|UntoldOrder| {
            met_order.set(true);
            None
        });
        let unknown = match () {
            _ if met_order.get() => Some("UDT059"),
            _ if met_table.get() => Some("UDT048"),
            _ if met_offset.get() => Some("UDT047"),
            _ => None,
        };
        if met_address.get() {
            untold.push(i);
        }
        match value {
            Some(Number { record: None, n }) => p.constants[i].value = n.to_string(),
            v => {
                relative[i] = v;
                p.constants[i].unknown = unknown.filter(|_| has_lengths);
            }
        }
    }
    for i in untold {
        let why = cobaltite_rules::options::Settings::address_untold_why();
        p.refused.push((p.constants[i].node.clone(), format!("not supported: the value of the constant {}, {why}", p.constants[i].name)));
    }
}

/// [MF] Why a constant of the point `code` (`UDT047`, `UDT048` or `UDT059`, see [`after_layout`]) has no value, for the refusal
/// where it is used: in the data division here, in the procedure division in cobaltite-ir.
pub fn why_constant_has_no_value(code: &str) -> &'static str {
    match code {
        "UDT047" => {
            "NEXT or START OF an item outside the LINKAGE SECTION and EXTERNAL records, which count from the start of the \
             DATA DIVISION or of the LOCAL-STORAGE SECTION, and no page tells where the records are placed there"
        }
        "UDT059" => {
            "AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC, and no page tells which of them comes first \
             (chq1747658133654): put parentheses around the part which comes first, and around NOT with the operator before it, \
             as in (a AND NOT b) AND c"
        }
        _ => "LENGTH OF an item with OCCURS, and no page tells whether that is one occurrence or all of them",
    }
}

/// [MF] The constants of the points UDT047, UDT048 and UDT059 (see [`after_layout`]) where the data division uses them: in a
/// PICTURE (`X(L)`), in OCCURS (`OCCURS L TIMES`) and in VALUE (HRLHLHPDF40R). They have no value, so the registry is
/// asked there, as where the procedure division uses them, and its refusal takes the place of the problems of the
/// clause, which would only say that the picture or the number is wrong.
pub(crate) fn refuse_in_data(p: &mut Program) {
    use cobaltite_rules::unspecified::registry;
    if p.constants.iter().all(|c| c.unknown.is_none()) {
        return;
    }
    let mut found = Vec::new();
    for item in &p.items {
        for clause in ["pictureClause", "occursClause", "valueClause"] {
            let Some(node) = item.node.child_named(clause) else { continue };
            // The words of the names in it: not those inside a literal, as VALUE "W1" (nor X"..", N"..", Z"..").
            let text = without_literals(&node.program_text()).to_uppercase();
            let words = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).filter(|w| !w.is_empty());
            let unknown = words.filter_map(|w| p.constants.iter().rfind(|c| c.name == w)).find(|c| c.unknown.is_some());
            if let Some(c) = unknown {
                let clause = clause.trim_end_matches("Clause").to_uppercase();
                let item = item.name.as_deref().unwrap_or("FILLER");
                found.push((node, c.name.clone(), c.unknown.unwrap_or_default(), clause, item.to_string()));
            }
        }
    }
    for (node, name, code, clause, item) in found {
        let place = format!("not supported: {name}, a level 78 constant with {} (HRLHLHPDF40R), in the {clause} clause of {item}", why_constant_has_no_value(code));
        let decided = match code {
            "UDT047" => registry().decide("UDT047", &p.settings.rules.unspecified).noted(),
            "UDT059" => registry().decide("UDT059", &p.settings.rules.unspecified).noted(),
            _ => registry().decide("UDT048", &p.settings.rules.unspecified).noted(),
        };
        match decided {
            Err(refusal) => p.refused.push((node.clone(), refusal.with(&place))),
            Ok(value) => unreachable!("{code} has no value, so the registry accepts none: {value}"),
        }
        let inside = |n: &Rc<Tree>| std::iter::successors(Some(n.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, &node));
        p.issues.retain(|issue| !inside(&issue.node));
    }
}

/// `text` without its string literals, with the letters before them (`"W1"`, `'L1'`, `X"5731"`, `N"..."`): spaces
/// instead, so that a literal which looks like a name is not taken for it. In a control literal, `C"\"W1\""`, a backslash
/// and the character after it do not end it, as where the line is split (`starts_control_literal` of
/// cobaltite-core/src/sources/separation.rs; 8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0).
fn without_literals(text: &str) -> String {
    let is_of_word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let mut out = String::new();
    let mut quote = None;
    let mut is_control = false;
    let mut characters = text.chars();
    while let Some(c) = characters.next() {
        match quote {
            Some(_) if is_control && c == '\\' => {
                characters.next();
            }
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => {
                let word = out.trim_end_matches(is_of_word).len();
                is_control = out[word..].eq_ignore_ascii_case("C");
                while out.ends_with(|l: char| l.is_ascii_alphabetic()) {
                    out.pop();
                }
                out.push(' ');
                quote = Some(c);
            }
            None => out.push(c),
        }
    }
    out
}

/// The layout of an item, if its offset is what `START OF` and `NEXT` give: from the start of the
/// level 01 record of the LINKAGE SECTION or the EXTERNAL record which it is in (HRLHLHPDF40R of
/// Visual COBOL 11.0, lrpdf4 of Net Express 4.0, Server Express 2.0 and Object COBOL 4.1). Others
/// count from the start of the DATA DIVISION or of the LOCAL-STORAGE SECTION, and no page tells
/// where the records are placed there: only that one level 01 item starts a multiple of `ALIGN`
/// bytes after the one before (the directive ALIGN of Server Express 2.0, cyadir). With those the
/// level 01 or 77 item from whose start the offset of the layout counts, as the record is laid out
/// all the same.
fn known_offset(p: &Program, id: crate::ItemId) -> Option<(crate::Layout, Option<crate::ItemId>)> {
    let mut record = id;
    // A record which redefines another starts where that one does.
    while let Some(before) = p.items[record].parent.or(p.items[record].redefines) {
        record = before;
    }
    let item = &p.items[id];
    let is_counted = p.items[record].section == crate::Section::Linkage || p.items[record].external;
    if p.untold_layout(id).0 {
        return None;
    }
    let layout = item.layout.filter(|l| !l.moves && item.renames.is_none())?;
    Some((layout, (!is_counted).then_some(record)))
}

/// What `NEXT` in the constant gives: the offset of the next byte after the data description before
/// it, or after the first element of a table (HRLHLHPDF40R, and the example HRLHLHEXAM0B: after a group
/// that is where its first item starts). `None` if that is not an item whose offset is known, see
/// [`known_offset`], or if a constant or a condition is between them.
fn next(p: &Program, constant: &Rc<Tree>) -> Option<Number> {
    let mut entries = Vec::new();
    entries_in(&p.node, &mut entries);
    let at = entries.iter().position(|e| Rc::ptr_eq(e, constant))?;
    let before = entries.get(at.checked_sub(1)?)?;
    let id = p.items.iter().position(|item| Rc::ptr_eq(&item.node, before))?;
    let (layout, record) = known_offset(p, id)?;
    if !p.items[id].is_group() && p.untold_layout(id).1 {
        return None;
    }
    let after = if p.items[id].is_group() { layout.offset } else { layout.offset + layout.size };
    Some(Number { record, n: i64::try_from(after).ok()? })
}

/// [MF] Whether what `NEXT` gives depends on the size of an address, which is not told (see `Settings::address_untold`).
fn is_next_untold(p: &Program, constant: &Rc<Tree>) -> bool {
    let mut entries = Vec::new();
    entries_in(&p.node, &mut entries);
    let before = entries.iter().position(|e| Rc::ptr_eq(e, constant)).and_then(|at| entries.get(at.checked_sub(1)?));
    let id = before.and_then(|before| p.items.iter().position(|item| Rc::ptr_eq(&item.node, before)));
    id.is_some_and(|id| {
        let (offset, size) = p.untold_layout(id);
        offset || size && !p.items[id].is_group()
    })
}

/// The entries of the data division in their order. Those of programs inside come after them.
pub(crate) fn entries_in(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children().into_iter().filter(|c| c.is_node()) {
        match c.name() {
            Some("dataDescriptionEntry" | "constantEntry") => out.push(c),
            Some("procedureDivision") => {}
            _ => entries_in(&c, out),
        }
    }
}

/// What `DATE-COMPILED` in a constant gives for Micro Focus: "an integer value representing the date the
/// compilation started, in the format YYYYMMDD" (HRLHLHPDF40R of Visual COBOL and Enterprise Developer 5.0 to 11.0;
/// 3.0, 4.0 and 2.3 Update 2 do not have it). The compilation is the analysis here, which `run`, `java` and the
/// compiler do first: so the date of this computer when it is done, or, when the environment variable
/// `SOURCE_DATE_EPOCH` holds a number of seconds since 1970 (the convention of reproducible builds), the date in UTC
/// of that time, so that a build or a test can fix it. `None` for ACU and the other dialects, RM/COBOL among them,
/// whose manuals were not read for it: the constant is then not worked out.
pub(crate) fn date_compiled(settings: &cobaltite_rules::options::Settings) -> Option<i64> {
    if !settings.rules.dialect().level_78_lengths_and_dates || settings.acu {
        return None;
    }
    compile_date().ok()
}

/// The date of the compilation as YYYYMMDD: that of `SOURCE_DATE_EPOCH` in UTC when it is set to a number of seconds,
/// else today on this computer (see [`date_compiled`]). A `SOURCE_DATE_EPOCH` which is not such a number is an error,
/// not a reason to take today.
pub fn compile_date() -> Result<i64, String> {
    use chrono::Datelike;
    let today = match std::env::var_os("SOURCE_DATE_EPOCH") {
        None => chrono::Local::now().date_naive(),
        Some(text) => {
            let text = text.to_string_lossy();
            let time = text.trim().parse::<i64>().ok().and_then(|s| chrono::DateTime::from_timestamp(s, 0));
            let wrong = || format!("SOURCE_DATE_EPOCH is \"{text}\", not a number of seconds since 1970-01-01 00:00 UTC, so DATE-COMPILED has no date");
            time.ok_or_else(wrong)?.date_naive()
        }
    };
    Ok(i64::from(today.year()) * 10000 + i64::from(today.month()) * 100 + i64::from(today.day()))
}

/// [MF] A refusal where a level 78 constant has DATE-COMPILED (HRLHLHPDF40R) and SOURCE_DATE_EPOCH is not a number, see
/// [`compile_date`]: the constant has no value then.
pub(crate) fn refuse_wrong_date(p: &mut Program) {
    if date_compiled(&p.settings).is_some() || !p.settings.rules.dialect().level_78_lengths_and_dates || p.settings.acu {
        return;
    }
    let Err(why) = compile_date() else { return };
    for c in &p.constants {
        let Some(clause) = c.node.child_named("constantValueClause") else { continue };
        let text = without_literals(&clause.program_text()).to_uppercase();
        if text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).any(|w| w == "DATE-COMPILED") {
            p.refused.push((c.node.clone(), format!("{why} for the constant {} (HRLHLHPDF40R)", c.name)));
        }
    }
}

/// What a name after `LENGTH OF`, `SIZE OF` or `START OF` stands for, see [`named_item`].
pub(crate) struct Named {
    pub(crate) item: crate::ItemId,
    /// The outermost table first. Empty without subscripts.
    subscripts: Vec<u64>,
}

impl Named {
    /// The bytes from the first occurrence of the item to the one of the subscripts. `None` if one is out of its table.
    fn after_first(&self, p: &Program) -> Option<u64> {
        let tables = tables_of(p, self.item);
        self.subscripts.iter().zip(tables).try_fold(0u64, |sum, (&n, table)| {
            let layout = p.items[table].layout?;
            let before = n.checked_sub(1).filter(|_| n <= layout.occurrences)?;
            sum.checked_add(before.checked_mul(layout.size)?)
        })
    }
}

/// The items with OCCURS which `id` is in, itself too, the outermost first.
fn tables_of(p: &Program, id: crate::ItemId) -> Vec<crate::ItemId> {
    let mut tables: Vec<_> = std::iter::successors(Some(id), |&i| p.items[i].parent).filter(|&i| p.items[i].occurs.is_some()).collect();
    tables.reverse();
    tables
}

/// The item of [`named_item`], for who asks where it is written.
pub(crate) fn item_named(p: &Program, reference: &str) -> Option<crate::ItemId> {
    named_item(p, reference).map(|n| n.item)
}

/// The one item which `reference` names, in upper case: a name, its qualifiers (`X OF G IN H`; those between can be left
/// out) and its subscripts, integers or constants with one. `None` if there is none or more than one, or if the subscripts
/// are of another kind or not as many as the tables which it is in.
pub(crate) fn named_item(p: &Program, reference: &str) -> Option<Named> {
    let (names, subscripts) = match reference.split_once('(') {
        Some((names, rest)) => (names, Some(rest.trim_end().strip_suffix(')')?)),
        None => (reference, None),
    };
    let mut words = names.split_whitespace();
    let name = words.next()?;
    let mut qualifiers = Vec::new();
    while let Some(word) = words.next() {
        if !matches!(word, "OF" | "IN") {
            return None;
        }
        qualifiers.push(words.next()?.to_string());
    }
    let is_qualified = |id: crate::ItemId| crate::resolve::qualifies(&p.containers(id), &qualifiers);
    let mut named = (0..p.items.len()).filter(|&i| p.items[i].name.as_deref() == Some(name) && is_qualified(i));
    let item = named.next().filter(|_| named.next().is_none())?;
    let number = |word: &str| {
        let constant = || p.constants.iter().rfind(|c| c.name == word).and_then(|c| integer(&c.value));
        integer(word).or_else(constant).and_then(|n| u64::try_from(n).ok())
    };
    let subscripts = match subscripts {
        None => Vec::new(),
        Some(text) => {
            let numbers: Option<Vec<u64>> = text.split([' ', ',', '\n', '\t']).filter(|w| !w.is_empty()).map(number).collect();
            numbers.filter(|n| n.len() == tables_of(p, item).len())?
        }
    };
    Some(Named { item, subscripts })
}

/// [MF] A refusal where a level 78 constant has a sign with its digits after an operand, as `10 -1`: the arithmetic operators
/// "must be preceded by a space and followed by a space" (HRLHLPDF603S001), so these are two numbers and no expression.
/// GnuCOBOL takes the sign for the operator (measured with cobc 3.2).
pub(crate) fn refuse_signs_as_operators(p: &mut Program) {
    if p.settings.rules.constant_signs_are_numbers != Some(true) {
        return;
    }
    let mut refused = Vec::new();
    for c in &p.constants {
        let Some(clause) = c.node.child_named("constantValueClause") else { continue };
        if let Some((before, number)) = sign_as_operator(&clause) {
            let (sign, digits) = number.split_at(1);
            refused.push((
                c.node.clone(),
                format!("{before} {number} in the VALUE of {} is two numbers: an operator has a space after it (HRLHLPDF603S001), as in {before} {sign} {digits}", c.name),
            ));
        }
    }
    p.refused.extend(refused);
}

/// The first sign with its digits right after it which follows an operand, and the last word of that.
fn sign_as_operator(clause: &Rc<Tree>) -> Option<(String, String)> {
    let tokens = clause.tokens_after_preprocessing();
    let mut before: Option<String> = None;
    for (i, t) in tokens.iter().enumerate() {
        if !counts(t) {
            continue;
        }
        let word = t.text().to_uppercase();
        if let (Some(operand), "+" | "-") = (&before, word.as_str()) {
            let number: String = tokens[i + 1..].iter().take_while(|t| counts(t) && (matches!(t.text(), "." | ",") || t.text().bytes().all(|b| b.is_ascii_digit()))).map(|t| t.text()).collect();
            if !counts(&tokens[i - 1]) && number.bytes().any(|b| b.is_ascii_digit()) {
                return Some((operand.clone(), word + number.trim_end_matches(['.', ','])));
            }
        }
        // The words after which a sign belongs to the number.
        let is_operator = matches!(
            word.as_str(),
            "VALUE" | "VALUES" | "IS" | "ARE" | "OF" | "(" | "+" | "-" | "*" | "/" | "AND" | "OR" | "EXCLUSIVE" | "NOT" | "B-AND" | "B-OR" | "B-XOR" | "B-NOT"
        );
        before = (!is_operator).then_some(word);
    }
    None
}

/// What `LENGTH OF` or `SIZE OF` the item `n` gives, once it is laid out: the bytes of the one item of that name, but
/// not of one of the groups `open`, which are not complete (what is below them and not open is). That of an item
/// with OCCURS (but with ACU), or of one whose size varies, is not worked out.
pub(crate) fn item_length(p: &Program, n: &str, open: &[crate::ItemId]) -> Option<i64> {
    let found = named_item(p, n)?;
    let (id, item) = (found.item, &p.items[found.item]);
    if open.contains(&id) || p.untold_layout(id).1 {
        return None;
    }
    // Subscripts out of the table name no storage.
    found.after_first(p)?;
    let layout = item.layout.filter(|l| !l.moves)?;
    // With ACU that of a table is the whole table (GUID-E09B1605, "LENGTH OF 式").
    let times = match item.occurs {
        None => 1,
        // "The size of the storage allocated for identifier-1", which is one occurrence with subscripts.
        Some(_) if !found.subscripts.is_empty() => 1,
        Some(o) if p.settings.acu && !o.variable => o.max?,
        Some(_) => return None,
    };
    i64::try_from(layout.size.checked_mul(times)?).ok()
}

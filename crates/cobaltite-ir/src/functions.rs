//! Intrinsic functions, and ACCEPT.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::of_dialect::{PictureSymbol, Trim};
use cobaltite_semantics::{Definition, Target};
use cobaltite_runtime::{Decimal, Elementary, Number, Repr, Zone, MAX_DIGITS};

use crate::environment::all_below;
use crate::length::Length;
use crate::lower::Lowerer;
use crate::national::display_of;
use crate::operands::{address_untold, binary, computes, has_floating, shape, Value};
use crate::rules::most_digits;
use crate::statements::{check_move, part, Context};
use crate::syntax::{error, nodes, only, parts, text_of, unsupported, upper, Result};
use crate::*;

type Word = crate::syntax::Part;

/// The function which an identifier is, if it is one.
pub(crate) fn function_in(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut node = node.clone();
    while matches!(node.name(), Some("identifier" | "conditionName")) {
        node = only(&node).ok()?;
    }
    Some(node).filter(|n| n.is_node_named("identifier_format1"))
}

/// The functions of numbers, besides those in [`elementary`].
const OF_NUMBERS: &[&str] = &[
    "ABS", "ANNUITY", "COMBINED-DATETIME", "DATE-OF-INTEGER", "DATE-TO-YYYYMMDD", "DAY-OF-INTEGER", "DAY-TO-YYYYDDD", "E", "FACTORIAL",
    "FRACTION-PART", "INTEGER", "INTEGER-OF-DATE", "INTEGER-OF-DAY", "INTEGER-PART", "MAX", "MEAN", "MEDIAN",
    "MIDRANGE", "MIN", "MOD", "ORD-MAX", "ORD-MIN", "PI", "PRESENT-VALUE", "RANDOM", "RANGE", "REM", "SECONDS-PAST-MIDNIGHT", "SIGN",
    "STANDARD-DEVIATION", "SUM", "TEST-DATE-YYYYMMDD", "TEST-DAY-YYYYDDD", "VARIANCE", "YEAR-TO-YYYY",
];

/// Whether a function can have any number of arguments from this one on, so that
/// the subscript ALL can be used there.
fn repeats(name: &str, argument: usize) -> bool {
    match name {
        "CONCATENATE" | "CONCAT" | "MAX" | "MEAN" | "MEDIAN" | "MIDRANGE" | "MIN" | "ORD-MAX" | "ORD-MIN" | "RANGE"
        | "STANDARD-DEVIATION" | "SUM" | "VARIANCE" => true,
        "PRESENT-VALUE" => argument > 0,
        _ => false,
    }
}

/// The form of the sum of as many numbers as a table has.
fn form_of_all(one: Form, every: &Every, most: u32) -> Form {
    let count = every.tables.iter().fold(1u64, |n, t| n.saturating_mul(t.max));
    match count {
        0 | 1 => one,
        _ => {
            let more = (count - 1).ilog10();
            let form = Form { integer: one.integer + more, ..one };
            Form::of_sum(form, form, one.decimals, most)
        }
    }
}

fn elementary(name: &str) -> Option<Elementary> {
    Some(match name {
        "SQRT" => Elementary::SquareRoot,
        "EXP" => Elementary::Exponential,
        "EXP10" => Elementary::PowerOfTen,
        "LOG" => Elementary::Logarithm,
        "LOG10" => Elementary::DecimalLogarithm,
        "SIN" => Elementary::Sine,
        "COS" => Elementary::Cosine,
        "TAN" => Elementary::Tangent,
        "ASIN" => Elementary::ArcSine,
        "ACOS" => Elementary::ArcCosine,
        "ATAN" => Elementary::ArcTangent,
        _ => return None,
    })
}

impl Lowerer<'_> {
    /// [MF] Whether the version set has this intrinsic function; `None` where that is not known, as for the two of boolean items at
    /// level 13. The names of the other dialects, as SUBSTITUTE of GnuCOBOL, are no functions of Micro Focus.
    pub(crate) fn micro_focus_has_function(&self, name: &str) -> Option<bool> {
        let rules = &self.program.settings.rules;
        if rules.intrinsic_not_told(name) {
            return None;
        }
        rules.intrinsic(name)?.has
    }

    /// The arguments of the function which a node is.
    pub fn arguments_in(&self, node: &Rc<Tree>) -> Result<Vec<Rc<Tree>>> {
        let mut node = node.clone();
        let function = loop {
            match function_in(&node).or_else(|| self.function_without_word(&node)) {
                Some(f) => break f,
                None => node = only(&node)?,
            }
        };
        Ok(self.call_of_function(&function)?.1)
    }

    /// [MF] The intrinsic function which an identifier is without the word FUNCTION, as the REPOSITORY paragraph names it with
    /// INTRINSIC, or has FUNCTION ALL INTRINSIC (HRLHLHPDF206). Only the name tells it from an item with subscripts.
    fn function_without_word(&self, node: &Rc<Tree>) -> Option<Rc<Tree>> {
        if self.program.settings.rules.functions_by_repository != Some(true) {
            return None;
        }
        let mut node = node.clone();
        while matches!(node.name(), Some("identifier" | "conditionName")) {
            node = only(&node).ok()?;
        }
        let name = match node.name()? {
            "functionWithoutKeyword" => node.child_named("functionName")?,
            "identifier_format2" => {
                let named = node.child_named("qualifiedDataName").filter(|q| !q.has_child("qualifier"))?;
                named.child_named("dataName")?
            }
            _ => return None,
        };
        let is_named = self.outwards().any(|l| l.program.takes_without_function(&upper(&name)));
        // What the program declares by that name is no function: `names_of_functions` refuses it where it is declared, if Micro
        // Focus has the function. One which nothing declares and which Micro Focus does not have is told as such by `function`.
        // Mnemonic names, symbolic characters and the like are declared too; the REPOSITORY paragraph only names a function.
        let is_of_repository = |t: Target| match t.definition {
            Definition::Other(i) => self.outwards().any(|l| l.id == t.program && matches!(l.program.others[i].kind, "intrinsic function" | "function")),
            _ => false,
        };
        let is_declared = || matches!(self.resolved(&name), Ok(Some(t)) if !is_of_repository(t));
        (is_named && !is_declared()).then_some(node)
    }

    /// The name of a function, its arguments, and LEADING or TRAILING after them.
    fn call_of_function(&self, node: &Rc<Tree>) -> Result<(String, Vec<Rc<Tree>>, Option<String>)> {
        // What looks like an item with subscripts: they are the arguments.
        if node.is_node_named("identifier_format2") {
            let named = part(node, "qualifiedDataName")?;
            let subscripts = named.children_named("subscript");
            let arguments = subscripts.iter().map(|s| {
                let direct = only(s)?;
                if direct.is_node_named("directSubscript") { only(&direct) } else { unsupported(node) }
            });
            return Ok((upper(&*part(&named, "dataName")?), arguments.collect::<Result<_>>()?, None));
        }
        let function = if node.is_node_named("functionWithoutKeyword") { node.clone() } else { part(node, "function")? };
        let (mut name, mut arguments, mut side) = (String::new(), Vec::new(), None);
        for p in parts(&function) {
            match p {
                Word::Node(n) if n.is_node_named("functionName") => name = upper(&n),
                Word::Node(n) if n.is_node_named("argument") => arguments.push(only(&n)?),
                Word::Node(n) if n.is_node_named("referenceModifier") && function.is_node_named("functionWithoutKeyword") => {}
                Word::Word(w) if matches!(w.as_str(), "FUNCTION" | "(" | ")") => {}
                Word::Word(w) if matches!(w.as_str(), "LEADING" | "TRAILING") => side = Some(w),
                _ => return unsupported(node),
            }
        }
        Ok((name, arguments, side))
    }

    /// [GC] The digits of the picture of a COMP-5 number without a sign and decimals, those DISPLAY shows, and its byte order.
    fn native_item_digits(&self, p: &Place) -> Option<(u32, u32, bool)> {
        if p.part.is_some() || !self.item_is_native_number(p) {
            return None;
        }
        let id = p.item?;
        let item = &self.owner(p).program.items[id];
        let picture = item.picture.as_ref()?;
        let digits = if picture.category == cobaltite_semantics::Category::Alphanumeric {
            Number::digits_of_alphanumeric(picture.positions as usize)?
        } else {
            picture.digits
        };
        let display = Number::digits_of_bytes(p.size) - u32::from(picture.signed && p.size >= 8);
        Some((digits, display, self.rules.is_little_endian))
    }

    /// [GC] The place of an argument of MAX, MIN, ORD-MAX or ORD-MIN which is a COMP-5 number without a sign and decimals
    /// which stays a number.
    fn native_argument_place(&self, argument: &Rc<Tree>) -> Option<Place> {
        let every = self.every(argument).and_then(Result::ok).map(|e| Value::Operand(Operand::Item(e.place)));
        match every.map_or_else(|| self.value(argument), Ok) {
            Ok(Value::Operand(Operand::Item(p))) if p.part.is_none() && self.is_native_number(&p) => Some(p),
            _ => None,
        }
    }

    /// [GC] Whether an argument of MAX, MIN, ORD-MAX or ORD-MIN is a COMP-5 number without a sign and decimals which stays a number.
    fn is_native_number_argument(&self, argument: &Rc<Tree>) -> bool {
        self.native_argument_place(argument).is_some()
    }

    /// [GC] For MAX and MIN with characters: a native item counts as its m digits (design/gc-comp5-characters.md).
    fn max_min_argument(&self, argument: &Rc<Tree>) -> Result<Operand> {
        if let Some(p) = self.native_argument_place(argument) {
            let (digits, _, is_little) = self.native_item_digits(&p).expect("is a native number");
            return Ok(Operand::Function(Box::new(TextCall {
                function: TextFunction::NativeDigits { digits, truncate: true, is_little },
                arguments: vec![Given::One(Operand::Item(self.bytes_of_native(&p)))],
                numbers: Vec::new(),
                part: None,
                is_national: false,
            })));
        }
        self.characters_with_national(argument)
    }

    /// [GC] For a function UPPER-CASE, LOWER-CASE, REVERSE or TRIM of a COMP-5 number without a sign and decimals: the digits of
    /// its picture, those DISPLAY shows, and the byte order. `Reading` beside the text of the function (design/gc-comp5-characters.md).
    pub(crate) fn native_function_item(&self, call: &TextCall) -> Option<(u32, u32, bool)> {
        if !matches!(call.function, TextFunction::UpperCase | TextFunction::LowerCase | TextFunction::Reverse | TextFunction::Trim { .. }) {
            return None;
        }
        let [Given::One(Operand::Item(p))] = call.arguments.as_slice() else { return None };
        self.native_item_digits(p)
    }

    /// [GC] The function wrapped so that its bytes are read as these digits (as characters or as a number by a MOVE).
    pub(crate) fn wrapped_native_function(&self, call: &TextCall, width: u32, truncate: bool) -> Option<Operand> {
        let (_, _, is_little) = self.native_function_item(call)?;
        Some(Operand::Function(Box::new(TextCall {
            function: TextFunction::NativeDigits { digits: width, truncate, is_little },
            arguments: vec![Given::One(Operand::Function(Box::new(call.clone())))],
            numbers: Vec::new(),
            part: None,
            is_national: false,
        })))
    }

    pub fn function_value(&self, node: &Rc<Tree>) -> Option<Result<Value>> {
        function_in(node).or_else(|| self.function_without_word(node)).map(|f| self.function(&f))
    }

    fn function(&self, node: &Rc<Tree>) -> Result<Value> {
        // [MF] Where the statement can have a DBCS literal, an argument cannot, but of LENGTH and
        // BYTE-LENGTH, see below.
        let before = self.dbcs_literals.replace(None);
        let value = self.function_with_arguments(node);
        self.dbcs_literals.set(before);
        value
    }

    fn function_with_arguments(&self, node: &Rc<Tree>) -> Result<Value> {
        let (name, arguments, side) = self.call_of_function(node)?;
        // The rules which these functions depend on, which may not be known (RM/COBOL has no functions).
        match name.as_str() {
            "ORD" | "CHAR" => self.needs("run.ord-and-char", node)?,
            "NUMVAL-F" | "TEST-NUMVAL-F" => self.needs("run.numval-f-sign", node)?,
            _ => {}
        }
        // Another name, such as FRACTION-PART, is that of a function of the user for IBM:
        // "function-name-1 must be one of the intrinsic function names or a user-defined
        // function name" (Language Reference of Enterprise COBOL 6.4, "Function definitions").
        // These are not executed. Which names are intrinsic depends on the version.
        let rules = self.program.settings.rules.clone();
        if rules.intrinsic_not_told(&name) {
            return error(
                node,
                format!(
                    "not supported: FUNCTION {name}, as whether Micro Focus level 13 has it is not known: level 12 has no page of it, \
                     level 14 has one (lhpdf910, lhpdf911), and no book of level 13 is here"
                ),
            );
        }
        if let Some(cobaltite_rules::intrinsics::Intrinsic { has, of, knows_version, functions_of_user, basis }) = rules.intrinsic(&name) {
            match has {
                Some(true) => {}
                Some(false) if functions_of_user => {
                    return error(node, format!("not supported: FUNCTION {name}, which {of} does not have, as a function of the user{basis}"))
                }
                Some(false) => return error(node, format!("FUNCTION {name}, which {of} does not have{basis}")),
                None if !knows_version => return error(node, format!("not supported: FUNCTION {name}, as the functions of {of} are not known")),
                None => return error(node, format!("not supported: FUNCTION {name}, which is not among the functions known of {of}")),
            }
        }
        // The U functions count characters of UTF-8 text, which the runtime does not do yet (T0336); the version has
        // them: Micro Focus from level 18 (GUID-B1074B5A), IBM from 5.1.
        if matches!(name.as_str(), "ULENGTH" | "UPOS" | "USUBSTR" | "USUPPLEMENTARY" | "UVALID" | "UWIDTH") {
            let page = if rules.dialect_for_texts().0 == "MF" { " (Micro Focus from level 18, GUID-B1074B5A)" } else { "" };
            return error(node, format!("not supported: FUNCTION {name}, a function of UTF-8 text{page}, which is not executed yet"));
        }
        // "except as an argument to the LENGTH intrinsic function" (HRLHLHPDF40F); IBM has them for BYTE-LENGTH too (p. 547 of the
        // Language Reference of Enterprise COBOL 6.5).
        if name != "LENGTH" && !(name == "BYTE-LENGTH" && self.program.settings.rules.byte_length_takes_unbounded == Some(true)) {
            if let Some(a) = arguments.iter().find(|a| self.any_place(a, Length::Sent).is_ok_and(|p| self.is_unbounded_group(&p))) {
                return error(a, format!("{} cannot be an argument of FUNCTION {name}, as it has OCCURS UNBOUNDED (HRLHLHPDF40F; Enterprise COBOL 6.5 Language Reference, p. 209)", upper(a)));
            }
        }
        // [MF] An intrinsic function with an external floating-point item as an argument: slice 2.
        if let Some(item) = arguments.iter().find_map(|a| match self.any_place(a, Length::Sent) {
            Ok(p) if crate::external_float::place_external_float(&p) => Some(p.name),
            _ => self.external_float_mentioned(a),
        }) {
            return error(node, format!("not yet: FUNCTION {name} with the external floating-point item {item}"));
        }
        // [MF] The functions of boolean items, see `booleans.rs`.
        match name.as_str() {
            "BOOLEAN-OF-INTEGER" if self.program.settings.rules.has_micro_focus_bits() => return self.boolean_of_integer(node, &arguments),
            "INTEGER-OF-BOOLEAN" if self.program.settings.rules.has_micro_focus_bits() => return self.integer_of_boolean(node, &arguments),
            _ => {}
        }
        let count = |n: usize| {
            if arguments.len() == n { Ok(()) } else { error(node, format!("{name} needs {n} arguments")) }
        };
        let text = |function: TextFunction| -> Result<Value> {
            let (mut texts, mut numbers) = (Vec::new(), Vec::new());
            let takes_national = matches!(
                function,
                TextFunction::UpperCase
                    | TextFunction::LowerCase
                    | TextFunction::Reverse
                    | TextFunction::Trim { .. }
                    | TextFunction::Maximum
                    | TextFunction::Minimum
            );
            if function == TextFunction::Character {
                count(1)?;
                numbers.push(self.integer(&arguments[0], &name)?);
            } else {
                for (i, a) in arguments.iter().enumerate() {
                    texts.push(match self.every(a).filter(|_| repeats(&name, i)) {
                        Some(every) => {
                            let every = every?;
                            // For the same checks as for one of them.
                            if !(takes_national && every.place.kind.is_national()) {
                                self.characters_of(Operand::Item(every.place.clone()), a)?;
                            }
                            Given::Every(every)
                        }
                        None if takes_national => {
                            if matches!(function, TextFunction::Maximum | TextFunction::Minimum) {
                                Given::One(self.max_min_argument(a)?)
                            } else {
                                Given::One(self.characters_with_national(a)?)
                            }
                        }
                        None => {
                            let operand = self.characters(a)?;
                            if function == TextFunction::OfHexadecimal {
                                self.refuse_native_characters(a, &operand)?;
                            }
                            Given::One(operand)
                        }
                    });
                }
            }
            let mut usages = texts.iter().map(|t| match t {
                Given::One(o) => o.is_national(),
                Given::Every(e) => e.place.kind.is_national(),
            });
            let is_national = usages.next().unwrap_or(false);
            if usages.any(|u| u != is_national) {
                return error(node, format!("the arguments of {name} have to be all national, or none"));
            }
            if matches!(function, TextFunction::ExceptionStatus | TextFunction::ExceptionFile) {
                self.asks_exceptions.set(true);
            }
            match function {
                TextFunction::CurrentDate | TextFunction::WhenCompiled => count(0)?,
                TextFunction::ExceptionStatus | TextFunction::ExceptionFile | TextFunction::ModuleId | TextFunction::ModuleCaller => count(0)?,
                TextFunction::ModuleDate | TextFunction::ModuleTime | TextFunction::ModuleFormatted => count(0)?,
                TextFunction::Concatenate if !texts.is_empty() => {}
                TextFunction::Substitute { .. } if texts.len() >= 3 && texts.len() % 2 == 1 => {}
                TextFunction::Substitute { .. } => return error(node, format!("{name} needs a text and then pairs of them")),
                TextFunction::Maximum | TextFunction::Minimum => {}
                TextFunction::TrimCharacter => count(2)?,
                _ => count(1)?,
            }
            // As cobc 3.2 has it.
            let is_whole = matches!(
                function,
                TextFunction::ExceptionStatus
                    | TextFunction::ExceptionFile
                    | TextFunction::ModuleId
                    | TextFunction::ModuleCaller
                    | TextFunction::ModuleDate
                    | TextFunction::ModuleTime
                    | TextFunction::ModuleFormatted
            );
            if is_whole && node.child_named("referenceModifier").is_some() {
                return error(node, format!("{name} cannot have reference modification"));
            }
            let part = self.part_of_result(node, is_national)?;
            Ok(Value::Operand(Operand::Function(Box::new(TextCall { function, arguments: texts, numbers, part, is_national }))))
        };
        match (name.as_str(), side.as_deref()) {
            ("CURRENT-DATE", None) => return text(TextFunction::CurrentDate),
            ("WHEN-COMPILED", None) => return text(TextFunction::WhenCompiled),
            // Only known for GnuCOBOL.
            ("EXCEPTION-STATUS", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ExceptionStatus),
            ("EXCEPTION-FILE", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ExceptionFile),
            ("EXCEPTION-STATEMENT" | "EXCEPTION-LOCATION", None) => {
                return error(node, format!("not supported: {name}, as what it gives depends on the options of the compiler"));
            }
            ("MODULE-ID", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleId),
            ("MODULE-CALLER-ID", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleCaller),
            ("MODULE-DATE", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleDate),
            ("MODULE-TIME", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleTime),
            ("MODULE-FORMATTED-DATE", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleFormatted),
            ("MODULE-PATH" | "MODULE-SOURCE", None) => {
                return error(node, format!("not supported: {name}, as what it gives depends on the computer"));
            }
            ("LOCALE-COMPARE" | "LOCALE-DATE" | "LOCALE-TIME" | "LOCALE-TIME-FROM-SECONDS", None) => {
                return error(node, format!("not supported: {name}, as what it gives depends on the locale of the computer"));
            }
            ("CHAR", None) => return text(TextFunction::Character),
            ("CONCATENATE" | "CONCAT", None) => return text(TextFunction::Concatenate),
            ("SUBSTITUTE", None) => return text(TextFunction::Substitute { any_case: false }),
            ("SUBSTITUTE-CASE", None) => return text(TextFunction::Substitute { any_case: true }),
            ("HEX-TO-CHAR", None) => return text(TextFunction::OfHexadecimal),
            ("BIT-TO-CHAR", None) => return text(TextFunction::OfBits),
            ("HEX-OF" | "BIT-OF", None) => {
                count(1)?;
                let function = if name == "HEX-OF" { TextFunction::Hexadecimal } else { TextFunction::Bits };
                let bytes = self.stored_bytes(&arguments[0])?;
                return self.text_call(node, function, vec![Given::One(bytes)], Vec::new());
            }
            ("FORMATTED-DATE" | "FORMATTED-TIME" | "FORMATTED-DATETIME" | "FORMATTED-CURRENT-DATE", None) => {
                return self.formatted(node, &name, &arguments);
            }
            ("NATIONAL-OF" | "DISPLAY-OF", None) => {
                if self.is_ebcdic() {
                    return error(node, crate::ebcdic::not_yet("national items"));
                }
                let call = self.converted(node, &name, &arguments)?;
                let part = self.part_of_result(node, call.is_national)?;
                return Ok(Value::Operand(Operand::Function(Box::new(TextCall { part, ..call }))));
            }
            ("UPPER-CASE", None) => return text(TextFunction::UpperCase),
            ("LOWER-CASE", None) => return text(TextFunction::LowerCase),
            ("REVERSE", None) => return text(TextFunction::Reverse),
            // TRIM of ACUCOBOL-GT trims both ends, and has no LEADING or TRAILING (Appendix F of extend 11.0).
            ("TRIM", Some(_)) if rules.dialect().trim == Trim::Characters => return error(node, "FUNCTION TRIM of ACUCOBOL-GT has no LEADING or TRAILING"),
            // ACUCOBOL-GT: "FUNCTION TRIM (argument-1, [argument-2])", argument-2 "the character to be
            // trimmed from the start and end" (the TRIM Function, Appendix F of extend 11.0).
            ("TRIM", None) if rules.dialect().trim == Trim::Characters && arguments.len() == 2 => return text(TextFunction::TrimCharacter),
            ("TRIM", side) => return text(TextFunction::Trim { start: side != Some("TRAILING"), end: side != Some("LEADING") }),
            _ => {}
        }
        if side.is_some() || node.has_child("referenceModifier") {
            return unsupported(node);
        }
        if let "INTEGER-OF-FORMATTED-DATE" | "SECONDS-FROM-FORMATTED-TIME" | "TEST-FORMATTED-DATETIME" = name.as_str() {
            count(2)?;
            let format = self.format(&arguments[0])?;
            let (function, is_possible, digits) = match name.as_str() {
                "INTEGER-OF-FORMATTED-DATE" => (NumberFunction::IntegerOfFormatted(format), format.date.is_some(), (7, 0)),
                "SECONDS-FROM-FORMATTED-TIME" => (NumberFunction::SecondsOfFormatted(format), format.time.is_some(), (5, 9)),
                _ => (NumberFunction::FormattedError(format), true, (2, 0)),
            };
            if !is_possible {
                return error(&arguments[0], format!("this is not a format for {name}"));
            }
            let text = Some(self.characters(&arguments[1])?);
            let form = Form { integer: digits.0, decimals: digits.1 };
            let call = NumberCall { function, text, numbers: Vec::new(), texts: Vec::new(), form, copies: Vec::new() };
            let call = Expression::Function(Box::new(call));
            let is_day = matches!(function, NumberFunction::IntegerOfFormatted(_));
            return Ok(Value::Expression(if is_day { self.day(call, Operator::Add, node) } else { call }));
        }
        if let "HIGHEST-ALGEBRAIC" | "LOWEST-ALGEBRAIC" = name.as_str() {
            count(1)?;
            return self.extreme_value(&arguments[0], name == "LOWEST-ALGEBRAIC").map(|n| Value::Expression(Expression::Number(n)));
        }
        // Those with characters.
        if matches!(name.as_str(), "LENGTH" | "BYTE-LENGTH" | "ORD" | "NUMVAL" | "NUMVAL-C" | "TEST-NUMVAL" | "TEST-NUMVAL-C")
            || matches!(name.as_str(), "NUMVAL-F" | "TEST-NUMVAL-F" | "STORED-CHAR-LENGTH")
        {
            let with_currency = name.ends_with("-C");
            if !(with_currency && arguments.len() == 2) {
                count(1)?;
            }
            let mut texts = Vec::new();
            if with_currency {
                texts.push(Given::One(match arguments.get(1) {
                    Some(sign) => self.narrow_characters(sign)?,
                    None => self.currency_sign(node)?,
                }));
            }
            if let ("LENGTH" | "BYTE-LENGTH", Some(n)) = (name.as_str(), self.register_length(&arguments[0], &name)?) {
                return Ok(self.known_length(n));
            }
            let mut dbcs_literal = false;
            let operand = match name.as_str() {
                // [MF] Also a DBCS literal (HRLHLHDBCS01S014) or NCHAR literal (lhedbc01.htm "Category of NCHAR
                // Literals"): BYTE-LENGTH gives its bytes, LENGTH is `micro_focus_dbcs_length`.
                "LENGTH" | "BYTE-LENGTH" => {
                    let before = self.dbcs_literals.replace(Some(false));
                    let measured = self.measured(&arguments[0]);
                    dbcs_literal = self.dbcs_literals.replace(before) == Some(true);
                    measured?
                }
                _ if name.contains("NUMVAL") => self.narrow_characters(&arguments[0])?,
                _ => self.characters(&arguments[0])?,
            };
            let form = |integer, decimals| Form { integer, decimals };
            let (function, form) = match name.as_str() {
                "LENGTH" | "BYTE-LENGTH" => {
                    // For IBM "an elementary data item of any class except DBCS" (p. 583 of the Language
                    // Reference of Enterprise COBOL 6.4); for Micro Focus one of any class (HRLHLHPDF70O).
                    if name == "LENGTH" && operand.is_dbcs() && operand.dbcs_space().is_none() {
                        return error(node, "LENGTH cannot have DBCS characters as its argument");
                    }
                    if name == "LENGTH" {
                        if let Some(length) = self.micro_focus_dbcs_length(&operand, dbcs_literal, node)? {
                            return Ok(match length {
                                Expression::Number(n) if self.rules.length_digits.is_none() => self.known_length(n),
                                e => Value::Expression(e),
                            });
                        }
                    }
                    let length = if name == "LENGTH" && operand.is_national() {
                        self.national_length(operand, node)
                    } else {
                        self.length(operand, node)
                    };
                    return Ok(match length? {
                        Expression::Number(n) if self.rules.length_digits.is_none() => self.known_length(n),
                        e => Value::Expression(e),
                    });
                }
                "ORD" => (NumberFunction::Ord, form(3, 0)),
                "STORED-CHAR-LENGTH" => (NumberFunction::StoredLength, form(9, 0)),
                // What it can have at most.
                _ => {
                    // The comma and the point change places: `run.numval-comma`.
                    let comma = self.program.pictures.decimal_point_is_comma;
                    if comma && self.rules.numval_comma == cobaltite_rules::NumvalComma::NotSupported {
                        return unsupported(node);
                    }
                    if name == "NUMVAL-F" {
                        (NumberFunction::NumvalFloat { comma }, form(18, 12))
                    } else if name == "TEST-NUMVAL-F" {
                        (NumberFunction::NumvalFloatError { comma }, form(9, 0))
                    } else if name.starts_with("TEST") {
                        (NumberFunction::NumvalError { comma }, form(9, 0))
                    } else {
                        (NumberFunction::Numval { comma }, form(18, 12))
                    }
                }
            };
            let call = NumberCall { function, text: Some(operand), numbers: Vec::new(), texts, form, copies: Vec::new() };
            return Ok(Value::Expression(Expression::Function(Box::new(call))));
        }
        let of_texts = match name.as_str() {
            "MAX" => Some((TextFunction::Maximum, None)),
            "MIN" => Some((TextFunction::Minimum, None)),
            "ORD-MAX" => Some((TextFunction::Maximum, Some(NumberFunction::PlaceOfMaximum))),
            "ORD-MIN" => Some((TextFunction::Minimum, Some(NumberFunction::PlaceOfMinimum))),
            _ => None,
        };
        if let Some((function, place)) = of_texts.filter(|_| arguments.iter().any(|a| self.is_text(a))) {
            if let Some(a) = arguments.iter().find(|a| !self.is_text(a) && !self.is_native_number_argument(a)) {
                return error(a, format!("the arguments of {name} have to be all numbers or all characters"));
            }
            let Value::Operand(Operand::Function(call)) = text(function)? else { unreachable!("gives characters") };
            return Ok(match place {
                None => Value::Operand(Operand::Function(call)),
                Some(function) => {
                    let form = Form { integer: 9, decimals: 0 };
                    let call = NumberCall { function, text: None, numbers: Vec::new(), texts: call.arguments, form, copies: Vec::new() };
                    Value::Expression(Expression::Function(Box::new(call)))
                }
            });
        }
        // Before the arguments are found to be no numbers.
        if !OF_NUMBERS.contains(&name.as_str()) && elementary(&name).is_none() {
            return unsupported(node);
        }
        let mut numbers = Vec::new();
        let mut forms = Vec::new();
        let mut summands = Vec::new();
        let mut values = Vec::new();
        for (i, a) in arguments.iter().enumerate() {
            let every = self.every(a).filter(|_| repeats(&name, i)).transpose()?;
            let value = match &every {
                Some(every) => Value::Operand(Operand::Item(every.place.clone())),
                None => self.number_value(a)?,
            };
            let e = self.computed_of(value, a)?;
            self.computed_argument(&e, a)?;
            // [MF] Reached only where the policy accepts UAR001: a function with a COMP-2 argument is itself COMP-2
            // (HRLHLHCLANU038), a format which the register of 40 digits of UAR001 does not give it.
            if self.rules.precision == Precision::Forty && crate::operands::has_floating_item(&e) {
                return error(a, format!("not supported: a function of {} with a COMP-1 or COMP-2 argument: such a function is COMP-2 if an argument is COMP-2 and it is not defined to return an integer (HRLHLHCLANU038), a format which point UAR001 does not choose, and the other functions with such an argument are not taken with that point yet", name));
            }
            if computes(&e, &[Operator::Power]) {
                return error(a, "not supported: an exponent which is not an integer literal from 1 to 100, in an argument of a function");
            }
            values.push((e, every));
        }
        // IBM takes the most decimals of all arguments for each of them, the
        // inner-dmax of its Programming Guide: 3 / 2 is 1.50 in REM(3 / 2, .75).
        let wanted = values.iter().map(|(e, _)| crate::operands::decimals(e)).max().unwrap_or(0);
        let most = most_digits(&self.rules);
        for (mut e, every) in values {
            let form = shape(&mut e, wanted, most);
            self.host_arithmetic(&e, node)?;
            // It does not matter, but it is not an integer.
            let form = if has_floating(&e) { Form { integer: 18, decimals: 12 } } else { form };
            forms.push(form);
            summands.push(every.as_ref().map_or(form, |every| form_of_all(form, every, most)));
            numbers.push(every.map_or(Given::One(e), Given::Every));
        }
        let is_integer = forms.iter().all(|f| f.decimals == 0);
        let integers = |n: usize| {
            count(n)?;
            if is_integer { Ok(()) } else { error(node, format!("{name} needs integers")) }
        };
        let widest = Form {
            integer: forms.iter().map(|f| f.integer).max().unwrap_or(0),
            decimals: forms.iter().map(|f| f.decimals).max().unwrap_or(0),
        };
        let sum = summands.iter().copied().reduce(|a, b| Form::of_sum(a, b, widest.decimals, most)).unwrap_or(widest);
        let digits = |integer| Form { integer, decimals: 0 };
        // There can be more. It matters only for what IBM has in fixed point.
        let float = Form { integer: 18, decimals: 12 };
        let has_float = numbers.iter().any(|n| match n {
            Given::One(e) => e.is_float(),
            Given::Every(e) => e.place.is_float(),
        });
        let some = || if numbers.is_empty() { count(1) } else { Ok(()) };
        let (function, form) = match name.as_str() {
            "ABS" => (NumberFunction::Absolute, count(1).map(|_| widest)?),
            "INTEGER" => (NumberFunction::Integer, count(1).map(|_| digits(if has_float { MAX_DIGITS } else { widest.integer + 1 }))?),
            "INTEGER-PART" => (NumberFunction::IntegerPart, count(1).map(|_| digits(if has_float { MAX_DIGITS } else { widest.integer }))?),
            "MOD" => (NumberFunction::Modulo, integers(2).map(|_| widest)?),
            "REM" => (NumberFunction::Remainder, count(2).map(|_| widest)?),
            "MAX" => (NumberFunction::Maximum, some().map(|_| widest)?),
            "MIN" => (NumberFunction::Minimum, some().map(|_| widest)?),
            "SUM" => (NumberFunction::Sum, some().map(|_| sum)?),
            "RANGE" => (NumberFunction::Range, some().map(|_| Form { integer: widest.integer + 1, ..widest })?),
            "ORD-MAX" => (NumberFunction::PlaceOfMaximum, some().map(|_| digits(9))?),
            "ORD-MIN" => (NumberFunction::PlaceOfMinimum, some().map(|_| digits(9))?),
            "FACTORIAL" => (NumberFunction::Factorial, integers(1).map(|_| digits(most))?),
            "INTEGER-OF-DATE" => (NumberFunction::IntegerOfDate, integers(1).map(|_| digits(7))?),
            "DATE-OF-INTEGER" => (NumberFunction::DateOfInteger, integers(1).map(|_| digits(8))?),
            "INTEGER-OF-DAY" => (NumberFunction::IntegerOfDay, integers(1).map(|_| digits(7))?),
            "DAY-OF-INTEGER" => (NumberFunction::DayOfInteger, integers(1).map(|_| digits(7))?),
            "TEST-DATE-YYYYMMDD" => (NumberFunction::DateError, integers(1).map(|_| digits(1))?),
            "TEST-DAY-YYYYDDD" => (NumberFunction::DayError, integers(1).map(|_| digits(1))?),
            "YEAR-TO-YYYY" | "DATE-TO-YYYYMMDD" | "DAY-TO-YYYYDDD" => {
                if !(1..=3).contains(&numbers.len()) {
                    return error(node, format!("{name} needs 1 to 3 arguments"));
                }
                integers(numbers.len())?;
                let (rest, n) = match name.as_str() {
                    "YEAR-TO-YYYY" => (1, 4),
                    "DATE-TO-YYYYMMDD" => (10000, 8),
                    _ => (1000, 7),
                };
                (NumberFunction::FullYear { rest }, digits(n))
            }
            "SIGN" => (NumberFunction::Sign, count(1).map(|_| digits(1))?),
            "FRACTION-PART" => (NumberFunction::FractionPart, count(1).map(|_| Form { integer: 0, ..widest })?),
            "SECONDS-PAST-MIDNIGHT" => (NumberFunction::Seconds, count(0).map(|_| Form { integer: 5, decimals: 2 })?),
            "COMBINED-DATETIME" if forms.first().is_some_and(|f| f.decimals > 0) => {
                return error(node, "COMBINED-DATETIME needs an integer for the date");
            }
            "COMBINED-DATETIME" if self.has_lilian_dates(node) => {
                return error(node, "not supported: COMBINED-DATETIME with INTDATE(LILIAN)");
            }
            "COMBINED-DATETIME" => {
                (NumberFunction::CombinedDateTime, count(2).map(|_| Form { integer: 7, decimals: forms[1].decimals + 5 })?)
            }
            // [MF] The pages give the numbers themselves (HRLHLHPDF715, HRLHLHPDF70F).
            "PI" | "E" if self.rules.precision == Precision::Forty => {
                count(0)?;
                let digits = if name == "PI" { 3_141_592_653_589_793_238 } else { 2_718_281_828_459_045_235 };
                return Ok(Value::Expression(Expression::Number(Decimal::new(digits, 18))));
            }
            "PI" => (NumberFunction::Pi, count(0).map(|_| float)?),
            "E" => {
                count(0)?;
                numbers.push(Given::One(Expression::Number(Decimal::new(1, 0))));
                (NumberFunction::Elementary(Elementary::Exponential), float)
            }
            "MEAN" => (NumberFunction::Mean, some().map(|_| float)?),
            "MEDIAN" => (NumberFunction::Median, some().map(|_| float)?),
            "MIDRANGE" => (NumberFunction::Midrange, some().map(|_| float)?),
            "VARIANCE" => (NumberFunction::Variance, some().map(|_| float)?),
            "STANDARD-DEVIATION" => (NumberFunction::StandardDeviation, some().map(|_| float)?),
            "ANNUITY" if forms.get(1).is_some_and(|f| f.decimals > 0) => {
                return error(node, "ANNUITY needs an integer for the periods");
            }
            "ANNUITY" => (NumberFunction::Annuity, count(2).map(|_| float)?),
            "PRESENT-VALUE" if numbers.len() < 2 => return error(node, "PRESENT-VALUE needs a rate and amounts"),
            "PRESENT-VALUE" => (NumberFunction::PresentValue, float),
            "RANDOM" if numbers.is_empty() => (NumberFunction::Random, float),
            "RANDOM" => (NumberFunction::Random, integers(1).map(|_| float)?),
            _ => match elementary(&name) {
                Some(e) => (NumberFunction::Elementary(e), count(1).map(|_| float)?),
                None => return unsupported(node),
            },
        };
        if self.rules.precision == Precision::Forty {
            if function.is_trigonometric() {
                return error(
                    node,
                    format!("not supported: {name}, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet"),
                );
            }
            if function.is_untold_approximation() {
                let place = if function == NumberFunction::Random {
                    "not supported: RANDOM, as no page tells which numbers it gives for Micro Focus".to_string()
                } else {
                    format!("not supported: {name}, as no page tells how many of its 39 digits are right for Micro Focus")
                };
                if let Err(text) = self.decide("UAR012", &place) {
                    return error(node, text);
                }
            }
        }
        let takes_day = matches!(function, NumberFunction::DateOfInteger | NumberFunction::DayOfInteger);
        if let (true, true, [Given::One(day)]) = (self.has_lilian_dates(node), takes_day, &mut numbers[..]) {
            *day = self.day(std::mem::replace(day, Expression::Number(Decimal::ZERO)), Operator::Subtract, node);
        }
        let call = Expression::Function(Box::new(NumberCall { function, text: None, numbers, texts: Vec::new(), form, copies: Vec::new() }));
        Ok(Value::Expression(match function {
            NumberFunction::IntegerOfDate | NumberFunction::IntegerOfDay => self.day(call, Operator::Add, node),
            _ => call,
        }))
    }

    /// INTDATE(LILIAN) for the statement of this function: "$SET: 任意" of Micro Focus (HRCDRHCDIR3S).
    fn has_lilian_dates(&self, node: &Tree) -> bool {
        self.program.settings_at(node).rules.run.has_lilian_dates.unwrap_or(self.rules.has_lilian_dates)
    }

    /// The other number for the same day: day 1 of INTDATE(LILIAN) is 15 October 1582, that of
    /// INTDATE(ANSI) 1 January 1601.
    fn day(&self, day: Expression, operator: Operator, node: &Tree) -> Expression {
        if !self.has_lilian_dates(node) {
            return day;
        }
        let mut day = binary(operator, day, Expression::Number(Decimal::new(6653, 0)));
        shape(&mut day, 0, most_digits(&self.rules));
        day
    }

    /// The characters of the literal of the part `which` (`sign` or `symbol`) of a CURRENCY SIGN clause.
    fn sign_literal(&self, clause: &Rc<Tree>, which: &str, node: &Rc<Tree>) -> Result<Vec<u8>> {
        match part(&part(clause, which)?, "literal").and_then(|l| self.literal(&l))? {
            Operand::Text(t) => Ok(t),
            _ => unsupported(node),
        }
    }

    /// What NUMVAL-C takes for the currency sign if it is not told.
    fn currency_sign(&self, node: &Rc<Tree>) -> Result<Operand> {
        let mut clauses = Vec::new();
        for l in self.outwards() {
            if clauses.is_empty() {
                all_below(&l.program.node, "currencySignIs", &mut clauses);
            }
        }
        let in_numval = self.dialect().picture_symbol_in_numval;
        let sign = match clauses.as_slice() {
            // In the characters of the program, as a literal is.
            [] => self.alphanumeric_bytes_of(&self.program.settings.currency.unwrap_or('$').to_string(), node)?,
            // With PICTURE SYMBOL: for Micro Focus the currency string of the program (HRLHLHPDF711), for IBM
            // "the currency symbol specified for the program" (NUMVAL-C in the Language Reference of
            // Enterprise COBOL 6.4, p. 607). Others do not tell.
            [clause] if clause.has_child("symbol") && in_numval == PictureSymbol::String => self.sign_literal(clause, "sign", node)?,
            [clause] if clause.has_child("symbol") && in_numval == PictureSymbol::Symbol => self.sign_literal(clause, "symbol", node)?,
            [clause] if clause.has_child("symbol") => {
                return error(node, "not supported: the currency sign of a program with PICTURE SYMBOL, if the function has no argument for it, as the manual does not tell whether it is the currency string or the symbol");
            }
            [clause] => self.sign_literal(clause, "sign", node)?,
            _ => return error(node, "the function needs a currency sign, as the program has more than one"),
        };
        Ok(Operand::Text(sign))
    }

    fn text_call(&self, node: &Rc<Tree>, function: TextFunction, arguments: Vec<Given<Operand>>, numbers: Vec<Expression>) -> Result<Value> {
        let part = self.part_of_result(node, false)?;
        Ok(Value::Operand(Operand::Function(Box::new(TextCall { function, arguments, numbers, part, is_national: false }))))
    }

    fn part_of_result(&self, node: &Rc<Tree>, is_national: bool) -> Result<Option<crate::Part>> {
        let Some(m) = node.child_named("referenceModifier") else { return Ok(None) };
        Ok(Some(crate::Part { width: if is_national { 2 } else { 1 }, ..self.modifier(&m)? }))
    }

    /// An argument of which the characters have to be a number.
    fn narrow_characters(&self, node: &Rc<Tree>) -> Result<Operand> {
        let operand = self.characters_with_national(node)?;
        Ok(if operand.is_national() { display_of(operand) } else { operand })
    }

    /// In national characters, where one beyond U+FFFF is two.
    fn national_length(&self, of: Operand, node: &Tree) -> Result<Expression> {
        Ok(match self.length(of, node)? {
            Expression::Number(n) => Expression::Number(Decimal::new(n.value / 2, 0)),
            Expression::Function(call) => {
                Expression::Function(Box::new(NumberCall { function: NumberFunction::NationalLength, ..*call }))
            }
            other => other,
        })
    }

    /// [MF] FUNCTION LENGTH of an item of class DBCS or NCHAR, or of a DBCS or NCHAR literal (`literal`, as
    /// `dbcs_literals` told), or none for any other argument. See docs/evidence/README.md#length-nchar-t0443.
    ///
    /// - An item counts its characters: "except where otherwise stated, the length of the data item for all purposes is
    ///   the number of" its N, B, / and 0, each "one 2-byte character position" (Net Express 5.1 WP1 lhedbc01.htm;
    ///   HRLHLHEDBC01; COBOL 3.2 additional-topics-45), and of its G and B under DBCS (lhdbcs01.htm, HRLHLHDBCS01S010);
    ///   AMC white paper 074 (MFWPV3-2402-00MFB) counts "２バイト文字項目" in characters too.
    /// - A literal is the point UNC020: the Returned Values of LENGTH name only an alphanumeric and a national literal
    ///   (HRLHLHPDF70O, lhpdf70o.htm), and the chapters of DBCS and NCHAR tell only where these literals can be used.
    /// - COBOL 3.2: "For MF only: It must not be DBCS" (Language Reference, Issue 14, "LENGTH",
    ///   language-reference-48.htm), so an item or literal of class DBCS is an error; NCHAR items count characters.
    fn micro_focus_dbcs_length(&self, operand: &Operand, literal: bool, node: &Tree) -> Result<Option<Expression>> {
        let is_item = operand.dbcs_space().is_some();
        if !literal && !is_item {
            return Ok(None);
        }
        let is_nchar_item = matches!(operand, Operand::Item(p) if matches!(*p.kind, Kind::Dbcs(_, _, Some(_))));
        let is_nchar_literal = literal && self.program.settings.nchar;
        if !self.dialect().length_of_dbcs && ((is_item && !is_nchar_item) || (literal && !is_nchar_literal)) {
            return error(
                node,
                "LENGTH cannot have an item or literal of class DBCS as its argument in Micro Focus COBOL 3.2: \"For MF only: It must not \
                 be DBCS\" (COBOL 3.2 Language Reference, Issue 14, \"LENGTH\", language-reference-48.htm)",
            );
        }
        if literal {
            let place = "not supported: FUNCTION LENGTH of a DBCS or NCHAR literal, as no page tells whether it counts characters or bytes: the \
                         Returned Values of LENGTH name only an \"alphanumeric literal\" and a \"national literal\" (HRLHLHPDF70O; lhpdf70o.htm of \
                         Net Express 5.1 WP1), and the chapters of DBCS and NCHAR tell only where these literals can be used \
                         (HRLHLHDBCS01S014; lhedbc01.htm \"Category of NCHAR Literals\")";
            let Operand::Text(t) = operand else { return unsupported(node) };
            return match self.decide("UNC020", place) {
                Ok("characters") => Ok(Some(Expression::Number(Decimal::new((t.len() / 2) as i128, 0)))),
                Ok(_) => Ok(Some(Expression::Number(Decimal::new(t.len() as i128, 0)))),
                Err(text) => error(node, text),
            };
        }
        self.national_length(operand.clone(), node).map(Some)
    }

    /// The argument of HEX-OF and BIT-OF, whatever it is.
    fn stored_bytes(&self, node: &Rc<Tree>) -> Result<Operand> {
        match self.operand(node)? {
            Operand::Number(n, digits) if n.scale == 0 && !n.is_negative() => {
                Ok(Operand::Text(format!("{:0width$}", n.value, width = digits as usize).into_bytes()))
            }
            Operand::Number(..) | Operand::Figurative(_) => unsupported(node),
            Operand::Item(p) if self.is_native_number(&p) => Ok(Operand::Item(self.bytes_of_native(&p))),
            operand => Ok(operand),
        }
    }

    /// The literal with the format of a date or time.
    fn format(&self, node: &Rc<Tree>) -> Result<DateTimeFormat> {
        let Operand::Text(text) = self.operand(node)? else {
            return error(node, "the format has to be a literal");
        };
        let format = std::str::from_utf8(&text).ok().and_then(DateTimeFormat::new);
        format.map_or_else(|| error(node, "this is not a format of dates and times"), Ok)
    }

    fn formatted(&self, node: &Rc<Tree>, name: &str, arguments: &[Rc<Tree>]) -> Result<Value> {
        let needs = |what: &str| error(node, format!("{name} needs {what}"));
        let Some((first, arguments)) = arguments.split_first() else { return needs("a format") };
        let format = self.format(first)?;
        let (has_date, has_time) = (name != "FORMATTED-TIME", name != "FORMATTED-DATE");
        if format.date.is_some() != has_date || format.time.is_some() != has_time {
            return error(first, format!("this is not a format for {name}"));
        }
        if name == "FORMATTED-CURRENT-DATE" {
            return if arguments.is_empty() {
                self.text_call(node, TextFunction::Formatted(format), Vec::new(), Vec::new())
            } else {
                needs("only a format")
            };
        }
        let least = usize::from(has_date) + usize::from(has_time);
        if arguments.len() < least || arguments.len() > least + usize::from(has_time) {
            return needs("a format, then the date, the seconds or both, and then at most an offset");
        }
        // IBM does not allow it, for GnuCOBOL it does not matter.
        if arguments.len() > least && format.time.is_some_and(|t| t.zone == Zone::Local) && self.rules.is_limited() {
            return error(&arguments[least], "the format has no offset");
        }
        let zero = || Expression::Number(Decimal::ZERO);
        let mut arguments = arguments.iter();
        let mut next = || arguments.next().expect("is there");
        let day = if has_date { self.day(self.integer(next(), name)?, Operator::Subtract, node) } else { zero() };
        let seconds = if has_time { self.number_of(self.number_value(next())?, first)? } else { zero() };
        let offset = arguments.next().map_or_else(|| Ok(zero()), |a| self.integer(a, name))?;
        self.text_call(node, TextFunction::Formatted(format), Vec::new(), vec![day, seconds, offset])
    }

    /// The largest or smallest number which an item can have.
    fn extreme_value(&self, node: &Rc<Tree>, smallest: bool) -> Result<Decimal> {
        let Operand::Item(p) = self.operand(node)? else { return unsupported(node) };
        let Kind::Number(n) = &*p.kind else { return unsupported(node) };
        let largest =
            if n.holds_bytes() { (1i128 << (p.size * 8 - usize::from(n.signed))) - 1 } else { 10i128.pow(n.digits) - 1 };
        let value = match smallest {
            false => largest,
            true if !n.signed => 0,
            true if n.holds_bytes() => -largest - 1,
            true => -largest,
        };
        Ok(Decimal::new(value, n.scale))
    }

    /// Whether an argument is characters. What is wrong with it is found later.
    fn is_text(&self, argument: &Rc<Tree>) -> bool {
        let every = self.every(argument).and_then(Result::ok).map(|e| Value::Operand(Operand::Item(e.place)));
        match every.map_or_else(|| self.value(argument), Ok) {
            Ok(Value::Operand(Operand::Item(p))) => {
                !matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_)) && !matches!(&*p.kind, Kind::Edited(e) if e.is_numeric)
            }
            Ok(Value::Operand(Operand::Text(_) | Operand::National(_) | Operand::Function(_))) => true,
            Ok(Value::Operand(Operand::Figurative(f))) => f != Figurative::Zero,
            _ => false,
        }
    }

    /// An argument which has to be an integer.
    pub(crate) fn integer(&self, node: &Rc<Tree>, function: &str) -> Result<Expression> {
        let mut e = self.integer_of(self.number_value(node)?, node)?;
        self.computed_argument(&e, node)?;
        if has_floating(&e) {
            return error(node, format!("not supported: a function of {}, which is in floating point", upper(node)));
        }
        if computes(&e, &[Operator::Power]) {
            return error(node, "not supported: an exponent which is not an integer literal from 1 to 100, in an argument of a function");
        }
        let wanted = crate::operands::decimals(&e);
        if shape(&mut e, wanted, most_digits(&self.rules)).decimals > 0 { error(node, format!("{function} needs integers")) } else { Ok(e) }
    }

    /// The bytes of something, known now if it always has as many.
    pub fn length(&self, of: Operand, node: &Tree) -> Result<Expression> {
        if let Operand::Item(p) = &of {
            if let Some(text) = self.untold_length(p) {
                return error(node, text);
            }
        }
        let known = match &of {
            Operand::Item(p) if p.part.is_none() && !p.varies() => p.size,
            Operand::Text(t) | Operand::National(t) => t.len(),
            Operand::Item(_) | Operand::Function(_) => {
                let form = Form { integer: 9, decimals: 0 };
                let call = NumberCall { function: NumberFunction::Length, text: Some(of), numbers: Vec::new(), texts: Vec::new(), form, copies: Vec::new() };
                return Ok(Expression::Function(Box::new(call)));
            }
            Operand::Number(..) | Operand::Figurative(_) => return unsupported(node),
        };
        Ok(Expression::Number(Decimal::new(known as i128, 0)))
    }

    /// LENGTH OF or ADDRESS OF as the argument of LENGTH or BYTE-LENGTH: as many
    /// bytes as an address, 4 with LP(32) and 8 with LP(64), says the Language
    /// Reference of Enterprise COBOL ("LENGTH OF"). cobc 3.2 refuses both. None
    /// if the argument is something else.
    fn register_length(&self, node: &Rc<Tree>, function: &str) -> Result<Option<Decimal>> {
        let is_length = self.length_of(node).is_some();
        if !is_length && !matches!(self.value(node), Ok(Value::Address(Address::Of(_)))) {
            return Ok(None);
        }
        self.needs("run.pointers", node)?;
        if self.rules.has_gnucobol_pointers() {
            return error(node, format!("{} cannot be the argument of {function}", upper(node)));
        }
        let Some(size) = self.address_size() else { return error(node, "the length of addresses is not known") };
        if self.program.settings.address_untold {
            return error(node, address_untold(&format!("the length of {}", upper(node))));
        }
        Ok(Some(Decimal::new(size as i128, 0)))
    }

    fn known_length(&self, n: Decimal) -> Value {
        let digits = self.rules.length_digits.unwrap_or(n.value.to_string().len() as u32);
        Value::Operand(Operand::Number(n, digits))
    }

    /// `LENGTH OF X`, which the grammar takes for a literal or an integer.
    pub fn length_of(&self, literal: &Rc<Tree>) -> Option<Result<Value>> {
        let itself = || Some(literal.clone()).filter(|n| n.is_node_named("lengthOf"));
        let of = itself().or_else(|| literal.descendant(&["literalValue", "numericLiteral"])).or_else(|| literal.child_named("numericLiteral"))?;
        // [MF] Of a b"" literal which is a number.
        if let Some(measured) = of.child_named("literal").filter(|_| upper(&of).starts_with("LENGTH ")) {
            if let Ok(Some(_)) = self.binary_digits(&measured) {
                return Some(self.binary_size_untold(&measured, "LENGTH OF is its size, and no page tells how many digits the number has"));
            }
        }
        let item = of.child_named("identifier")?;
        if !upper(&of).starts_with("LENGTH OF ") && !upper(&of).starts_with("LENGTH IN ") {
            return Some(unsupported(literal));
        }
        let measured = match self.acu_length(&item) {
            Ok(Some(o)) => Ok(o),
            Ok(None) => self.measured(&item),
            Err(e) => Err(e),
        };
        let length = measured.and_then(|o| self.length(o, literal));
        Some(length.map(|e| match e {
            Expression::Number(n) => self.known_length(n),
            e => Value::Expression(e),
        }))
    }

    /// With ACU, LENGTH OF an item of a table needs no subscripts, and that of a
    /// table without its own subscript is the whole table: of "03 my-table occurs 20
    /// times" with "05 my-element-1 pic x(10)" and "05 my-element-2 pic 99", "MOVE
    /// LENGTH OF my-element-1" is MOVE 10, "MOVE LENGTH OF my-table" MOVE 240, and
    /// "MOVE LENGTH OF my-table(1)" MOVE 12, says the chapter on the extensions of
    /// ACUCOBOL-GT (GUID-E09B1605, "LENGTH OF 式"). The subscripts left out are
    /// taken as 1, as the size does not depend on them. None if it is not that.
    ///
    /// For IBM the length is that of one occurrence, also of the table: "When referring to a table element, the element
    /// name need not be subscripted" (LENGTH OF special register, Enterprise COBOL 6.5 Language Reference).
    fn acu_length(&self, item: &Rc<Tree>) -> Result<Option<Operand>> {
        let is_element_alone = self.program.settings.rules.length_of_element_alone == Some(true);
        if !self.program.settings.acu && !is_element_alone {
            return Ok(None);
        }
        let name = self.name(item)?;
        if name.modifier.is_some() {
            return Ok(None);
        }
        let Some(Target { program, definition: Definition::Item(id) }) = self.resolved(&name.node)? else { return Ok(None) };
        let Some((up, owner)) = self.around(program) else { return Ok(None) };
        let tables = owner.tables(id)?.len();
        if name.subscripts.len() >= tables || is_element_alone && !name.subscripts.is_empty() {
            return Ok(None);
        }
        let mut subscripts = self.subscripts(&name.subscripts)?;
        let is_table = owner.program.items[id].occurs.is_some() && !is_element_alone;
        let needs = if is_table { tables - 1 } else { tables };
        while subscripts.len() < needs {
            subscripts.push(Expression::Number(Decimal::new(1, 0)));
        }
        let place = match is_table {
            true => owner.whole_table(id, &name.node, subscripts)?.0,
            false => owner.place_of(Some(Definition::Item(id)), &name.node, subscripts, Length::Sent)?,
        };
        Ok(Some(Operand::Item(self.with_unset(self.seen(place, up)))))
    }

    /// DISPLAY of LENGTH OF an item of which the length varies, such as XML-TEXT. It
    /// is shown as that of one which does not, with the digits of `length-digits`.
    /// None if it is not such an item, or if there are no such digits.
    pub fn shown_varying_length(&mut self, node: &Rc<Tree>, s: &Tree) -> Result<Option<Operand>> {
        let Some(length) = self.length_of(node) else { return Ok(None) };
        self.can_show_number(&text_of(node), node)?;
        let (Value::Expression(e), Some(digits)) = (length?, self.rules.length_digits) else { return Ok(None) };
        let number = Number { repr: Repr::Binary, signed: false, ..Number::counter(digits) };
        let place = Place { kind: Rc::new(Kind::Number(number)), ..self.counter("LENGTH OF", digits, crate::lower::Lifetime::Statement) };
        self.assign(place.clone(), e, s);
        Ok(Some(self.shown(Operand::Item(place))))
    }

    // -- ACCEPT --------------------------------------------------------------

    /// [MF] INDD: an ACCEPT of format 1 without FROM or from SYSIN reads a file (HRCDRHCDIR3O).
    fn records_or_file(&mut self, s: &Rc<Tree>) -> Result<Input> {
        match self.program.settings.indd.clone() {
            Some(directive) => Ok(Input::File(self.file_of_directive("INDD", &directive, "ACCEPT", s)?)),
            None => Ok(Input::Records),
        }
    }

    /// [MF] OUTDD: the file to which `what`, a DISPLAY without UPON or upon SYSOUT, writes (HRCDRHCDIR4Z), and how many characters go into a
    /// record. No page tells the layout of a record of R (UDI030); with 121 characters, one is not of the text (article 11694 of
    /// community.rocketsoftware.com).
    pub(crate) fn output_file(&mut self, what: &str, s: &Rc<Tree>) -> Result<Option<(FileId, usize)>> {
        let Some(directive) = self.program.settings.outdd.clone() else { return Ok(None) };
        let told = cobaltite_rules::options::StatementFile::of(&directive, "SYSOUT", &self.program.settings.rules);
        if !told.is_lines {
            let dialect = match self.program.settings.mf_dialect {
                "" => String::new(),
                dialect => format!(" after DIALECT\"{dialect}\""),
            };
            let place = format!(
                "not supported: {what} with {directive}, with which it writes to a file (HRCDRHCDIR4Z) whose records of R no manual lays out; with OUTDD\"{} 132 L\"{dialect} it \
                 writes lines, and with NOOUTDD{dialect} it uses the terminal",
                told.name
            );
            if let Err(text) = self.decide("UDI030", &place) {
                return error(s, text);
            }
        }
        let size = told.size.unwrap_or(crate::OUTPUT_LINE);
        let width = if !told.is_lines && size == crate::CONTROLLED { size - 1 } else { size };
        Ok(Some((self.file_of_directive("OUTDD", &directive, "DISPLAY", s)?, width)))
    }

    pub fn accept(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let phrase = match nodes(s).as_slice() {
            [p] => p.clone(),
            [p, end] if end.is_node_named("end") => p.clone(),
            _ => return unsupported(s),
        };
        if self.accept_on_screen(&phrase, s, context)? || self.accept_from_outside(&phrase, s, context)? {
            return Ok(());
        }
        let inner = nodes(&phrase);
        let Some(target) = inner.first() else { return unsupported(s) };
        if phrase.is_node_named("acceptMessageCount") {
            return self.message_count(target, s);
        }
        let from = match (phrase.name().unwrap_or_default(), inner.get(1)) {
            ("acceptScreenFormat", None) if upper(&phrase) == upper(target) => self.records_or_file(s)?,
            ("acceptFromMnemonic", Some(name)) if inner.len() == 2 => match self.device(name)?.as_str() {
                "SYSIN" => self.records_or_file(s)?,
                // The page of INDD does not name it.
                "SYSIPT" => Input::Records,
                "STDIN" | "CONSOLE" | "ALTERNATE-CONSOLE" => Input::Line,
                _ => return unsupported(s),
            },
            ("acceptFromOther", None) if self.rules.screens == crate::Screens::GnuCobol && upper(&phrase).ends_with("FROM ESCAPE KEY") => Input::EscapeKey,
            ("acceptFromDate", None) => {
                let words = parts(&phrase).into_iter().filter_map(|p| if let Word::Word(w) = p { Some(w) } else { None });
                match words.collect::<Vec<_>>().join(" ").as_str() {
                    "FROM DATE" => Input::Date,
                    "FROM DATE YYYYMMDD" => Input::LongDate,
                    "FROM DAY" => Input::Day,
                    "FROM DAY YYYYDDD" => Input::LongDay,
                    "FROM DAY-OF-WEEK" => Input::DayOfWeek,
                    "FROM TIME" => Input::Time,
                    _ => return unsupported(s),
                }
            }
            _ => return unsupported(s),
        };
        if matches!(from, Input::Line | Input::Records) {
            self.needs("run.accept", s)?;
        }
        let to = self.changed(target)?;
        // [MF] ACCEPT of an external floating-point item: the page allows it (HRLHLHPDF801); slice 2.
        if crate::external_float::place_external_float(&to) {
            return error(s, format!("not yet: ACCEPT with the external floating-point item {}: the page allows it (HRLHLHPDF801)", to.name));
        }
        // Of Micro Focus: "DBCS data can be entered only if identifier is of class DBCS" (HRLHLHDBCS11), but no
        // page tells what a shorter line is padded with.
        match *to.kind {
            // NCHAR: in format 1 "SBCS data is not converted to DBCS data", and for NCHAR-EDITED there is "no validation,
            // conversion or justification" (HRLHLHEDBC0V), but no page tells what a shorter line is padded with.
            Kind::Dbcs(Some(_), _, Some(_)) => {
                return error(
                    s,
                    format!(
                        "not supported: ACCEPT for {}, which is of class NCHAR: the page says only that characters of one byte typed are not \
                         converted (HRLHLHEDBC0V), not what a shorter line is padded with",
                        to.name
                    ),
                );
            }
            Kind::Dbcs(Some(_), ..) => {
                return error(s, format!("not supported: ACCEPT for {}, which has DBCS characters, as no page tells what a shorter line is padded with (HRLHLHDBCS11)", to.name));
            }
            Kind::Dbcs(None, ..) => return error(s, format!("not supported: ACCEPT for {}, which has DBCS characters", to.name)),
            _ => {}
        }
        if to.kind.is_national() && matches!(from, Input::Line | Input::Records | Input::File(_)) {
            return self.accept_national(to, from, s);
        }
        let is_long = to.size > Input::RECORD && !self.rules.accepts_numbers;
        let from = if from == Input::Records && !is_long { Input::Line } else { from };
        match &*to.kind {
            // Numbers do not have that many characters.
            _ if from == Input::Records => {}
            // A line is put into it as it is.
            Kind::Number(_) if from == Input::Line && self.rules.accepts_numbers => {}
            Kind::Number(n) if matches!(from, Input::Line | Input::File(_)) && !matches!(n.repr, Repr::Zoned(_)) => {
                return error(s, format!("{} has to have USAGE DISPLAY here", to.name));
            }
            Kind::Floating(_) if matches!(from, Input::Line | Input::File(_)) => {
                return error(s, format!("not supported: ACCEPT for {}, which is in floating point", to.name));
            }
            // Its characters are put into it as they are: `changed` has refused pointers, references to objects and bit items.
            _ if matches!(from, Input::File(_)) => {}
            kind => check_move(&Operand::Number(Decimal::ZERO, 1), &to.name, kind, target)?,
        }
        self.add(Operation::Accept { to, from }, s);
        Ok(())
    }

    /// Only what comes from the console is converted. Anything else would have
    /// to be in UTF-16, which does not have lines as other files do.
    fn accept_national(&mut self, to: Place, from: Input, s: &Rc<Tree>) -> Result<()> {
        // The longest message of the console.
        const LONGEST: usize = 114;
        let is_text = matches!(&*to.kind, Kind::National | Kind::RightNational);
        if from != Input::Line || !is_text || to.size > 2 * LONGEST {
            let only = format!("only FROM CONSOLE, and for items of category national with up to {LONGEST} characters");
            return error(s, format!("not supported: ACCEPT for {}, which has national characters: {only}", to.name));
        }
        let message = self.temporary("(message)", LONGEST, crate::lower::Lifetime::Statement);
        self.add(Operation::Accept { to: message.clone(), from: Input::Line }, s);
        // To the left, whatever its description is.
        let to = Place { kind: Rc::new(Kind::National), ..to };
        self.add(Operation::Move { from: Operand::Item(message), to: vec![to] }, s);
        Ok(())
    }

    /// What DISPLAY shows of a literal.
    pub fn shown_literal(&self, node: &Rc<Tree>) -> Result<Operand> {
        if self.floating_literal(node).is_some() {
            return error(node, "not supported: DISPLAY of a floating-point literal");
        }
        // [MF] A DBCS literal can be where an alphanumeric one can (HRLHLHDBCS01S014): its bytes are shown.
        Ok(match self.value_or_dbcs_literal(node)?.0 {
            Value::Operand(Operand::Number(n, digits)) if self.length_of(node).is_some() => {
                self.can_show_number(&text_of(node), node)?;
                Operand::Text(format!("{:0width$}", n.value, width = digits as usize).bytes().map(cobaltite_runtime::charset::local).collect())
            }
            // As it is written.
            Value::Operand(Operand::Number(n, _)) => {
                if self.unknown.has_point("run.display-numbers") && (n.scale > 0 || text_of(node).starts_with(['+', '-'])) {
                    let text = "not supported: DISPLAY of a numeric literal with a sign or decimals, as no page tells what is shown: write it in quotation marks";
                    return error(node, text);
                }
                self.can_show_number(&text_of(node), node)?;
                if self.rules.shown.follows_micro_focus() && (n.scale > 0 || text_of(node).starts_with(['+', '-'])) {
                    let place = "not supported: DISPLAY of a literal which is not only digits, as it is not known what is shown";
                    return error(node, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UAR002", &self.program.settings.rules.unspecified), place));
                }
                // [MF] HRLHLHCLANU014F002 does not tell what DISPLAY shows of H"nn".
                if !self.program.settings.acu && text_of(node).to_uppercase().starts_with("H") {
                    return error(node, "not supported: DISPLAY of a hexadecimal numeric literal, as HRLHLHCLANU014F002 does not tell what is shown");
                }
                // An octal literal shows its number in decimal digits, measured with cobc 3.2.
                // So do those of ACU in binary, octal or hexadecimal, as they become a number.
                let is_other = text_of(node).starts_with('%') || (self.program.settings.acu && text_of(node).contains('#'));
                let mut text = if is_other { n.value.to_string() } else { text_of(node) };
                if crate::style(&self.rules) == cobaltite_runtime::Style::DigitsAndSign && n.scale > 0 {
                    text.retain(|c| !matches!(c, '.' | ','));
                }
                Operand::Text(text.bytes().map(cobaltite_runtime::charset::local).collect())
            }
            Value::Operand(o) => o,
            Value::Expression(_) | Value::Address(_) => return unsupported(node),
        })
    }
}

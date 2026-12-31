//! What a description puts into the items of programs: the parameters of the first program,
//! and what programs which are not there set. The interpreter and compiled programs both do it
//! with these functions, each with its own memory.

use std::ops::Range;

use cobaltite_runtime::calls::written;
use cobaltite_runtime::charset;
use cobaltite_runtime::statements::Wrong;
use cobaltite_runtime::{move_to, national, Figurative, Kind, Repr, Source};

use crate::{Call, Description, Does, ItemName, Parameter, Rest, Value};

/// An item which a description can name, as `cobaltite_ir::Datum` has it.
#[derive(Clone, Copy, Debug)]
pub struct Item<'a> {
    /// Upper case, as are `groups`, the innermost first.
    pub name: &'a str,
    pub groups: &'a [String],
    /// Where it is in its area, of the first occurrence.
    pub address: usize,
    pub size: usize,
    pub kind: &'a Kind,
    /// The tables it is in, from the outermost: the bytes of an occurrence, and how many there
    /// are.
    pub tables: &'a [(usize, u64)],
    pub is_group: bool,
    /// It redefines something, or a group around it does.
    pub redefines: bool,
    /// The parameter which it is in, if it is in one.
    pub parameter: Option<usize>,
}

fn wrong<T>(text: impl std::fmt::Display) -> Result<T, Wrong> {
    Err(Wrong::Text(format!("in the description of the input, {text}")))
}

/// Which item `name` stands for: one of the items of a program, or else of those around it.
/// `programs` has the items of each, from the program outwards. `area` gives where the area of
/// an item starts, for an item of the program so many further out. Gives how many further out
/// it is, which of its items it is, and where it is.
pub fn find(
    programs: &[Vec<Item>],
    program: &str,
    name: &ItemName,
    area: &mut dyn FnMut(usize, usize) -> Result<usize, Wrong>,
) -> Result<(usize, usize, Range<usize>), Wrong> {
    for (inside, items) in programs.iter().enumerate() {
        let is_it = |d: &Item| {
            let mut around = d.groups.iter();
            d.name == name.name && name.groups.iter().all(|g| around.any(|x| x == g))
        };
        let mut found = items.iter().enumerate().filter(|(_, d)| is_it(d));
        let Some((i, d)) = found.next() else { continue };
        if found.next().is_some() {
            return wrong(format_args!("{} can be several items: name a group with OF", name.text));
        }
        if d.tables.len() != name.subscripts.len() {
            return wrong(format_args!("{} needs {} subscripts, not {}", name.text, d.tables.len(), name.subscripts.len()));
        }
        let mut start = area(inside, i)? + d.address;
        for (&(stride, max), &n) in d.tables.iter().zip(&name.subscripts) {
            if n < 1 || n > max {
                return wrong(format_args!("a subscript of {} has to be from 1 to {max}", name.text));
            }
            start += (n as usize - 1) * stride;
        }
        return Ok((inside, i, start..start + d.size));
    }
    wrong(format_args!("{} is not an item of {program}, or one which is not supported", name.text))
}

/// Puts a value into an item, which is `target`. It has to fit as it is. A text goes in as its bytes in UTF-8.
pub fn give(name: &str, kind: &Kind, target: &mut [u8], value: &Value) -> Result<(), Wrong> {
    give_in(name, kind, target, value, None)
}

/// As [`give`], with a text which is not national as the bytes of its characters in `encoding`, the encoding in
/// which the source of the program is read (`None`: UTF-8), as a literal of the program has them. A character
/// which the encoding has no code for, or more than one, is refused.
pub fn give_in(name: &str, kind: &Kind, target: &mut [u8], value: &Value, encoding: Option<&str>) -> Result<(), Wrong> {
    if let (Value::Text(t), false, false) = (value, kind.is_national(), charset::ebcdic()) {
        if !cobaltite_core::util::is_utf8(encoding) && !t.is_ascii() && !matches!(kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_) | Kind::Object) {
            let bytes = cobaltite_core::util::encode_with(t, encoding).map_err(|c| {
                let encoding = encoding.unwrap_or("UTF-8");
                Wrong::Text(format!(
                    "in the description of the input, not supported: {t:?} for {name} has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one"
                ))
            })?;
            return give_text_bytes(name, kind, target, &bytes, t).map_err(|_| {
                Wrong::Text(format!("in the description of the input, {t:?} is too long for {name}, which has {} bytes, and it has {} in {}", target.len(), bytes.len(), encoding.unwrap_or("UTF-8")))
            });
        }
    }
    let size = target.len();
    if matches!(kind, Kind::ExternalFloat(_)) {
        return wrong(format_args!("not yet: a value in the description for {name}: external floating-point items are not done yet"));
    }
    match (value, kind) {
        (Value::Bytes(b), _) if b.len() == size => target.copy_from_slice(b),
        (Value::Bytes(b), _) => return wrong(format_args!("{name} has {size} bytes, not {}", b.len())),
        (_, Kind::Pointer(_)) => return wrong(format_args!("{name} is a pointer, and cannot get a value")),
        (_, Kind::Object) => return wrong(format_args!("{name} is an object reference, and cannot get a value")),
        // With CHARSET"EBCDIC" the data is EBCDIC: a text of a database which is ASCII is converted
        // to it, as one of the description is (below); any other is refused, as is such a text.
        (Value::Chars(c), _) if charset::ebcdic() => match c.ascii() {
            Some(t) => return give(name, kind, target, &Value::Text(t.to_string())),
            None => {
                return wrong(format_args!(
                    "not supported: the text X'{}' of the database for {name} with CHARSET\"EBCDIC\", as a text is converted to EBCDIC here only when it is ASCII",
                    c.0.iter().map(|b| format!("{b:02X}")).collect::<String>()
                ))
            }
        },
        // The bytes of a text of a database go into a character item as they are (see
        // `Value::Chars`); the SQL of Pro*COBOL makes characters of them for the others.
        (Value::Chars(c), k) if !k.is_national() && !matches!(k, Kind::Number(_) | Kind::Floating(_)) => {
            return give_text_bytes(name, kind, target, &c.0, &String::from_utf8_lossy(&c.0));
        }
        (Value::Chars(_), _) => return wrong(format_args!("{name} does not take the bytes of a text of the database as they are")),
        (Value::Text(_), Kind::Number(_) | Kind::Floating(_)) => return wrong(format_args!("{name} needs a number, not a text")),
        (Value::Text(t), k) if t.len() > size && !k.is_national() => {
            return wrong(format_args!("{t:?} is too long for {name}, which has {size} bytes"));
        }
        // With CHARSET"EBCDIC" the data is EBCDIC, and a text of the description, which is ASCII, is put in it
        // converted, as ACCEPT does (prnals 8.11 of Server Express 2.0; HRCDRHCDIR1T). The compiler refuses national
        // items then; texts with others than ASCII are refused before the run, see `texts_in_ebcdic`.
        (Value::Text(t), k) if charset::ebcdic() => {
            if k.is_national() || !t.is_ascii() {
                return wrong(format_args!(
                    "not supported: {t:?} for {name} with CHARSET\"EBCDIC\", as a text is converted to EBCDIC here only when it is ASCII and the item not national"
                ));
            }
            let kind = if *k == Kind::RightText { k } else { &Kind::Text };
            move_to(kind, target, Source::Text(&charset::from_ascii_bytes(t.as_bytes())))?;
        }
        (Value::Text(t), k) if k.is_national() => {
            let t = national(t.as_bytes())?;
            if t.len() > size {
                return wrong(format_args!("{value:?} is too long for {name}, which has {} characters", size / 2));
            }
            let kind = if *k == Kind::RightNational { k } else { &Kind::National };
            move_to(kind, target, Source::National(&t))?;
        }
        (Value::Text(t), Kind::RightText) => move_to(kind, target, Source::Text(t.as_bytes()))?,
        // That of an edited item is given as it is.
        (Value::Text(t), _) => move_to(&Kind::Text, target, Source::Text(t.as_bytes()))?,
        // COMP-5 and COMP-X of Micro Focus take whatever their bytes hold (HRLHLHCLANU943, gor1gbCfj_mv7KpGDb7mTQ):
        // the 9s only tell a size error, which this is not.
        (Value::Number(n), Kind::Number(k)) => {
            let by_bytes = matches!(k.repr, Repr::Wrapped { .. });
            if (by_bytes && k.cuts(size, *n, false)) || !k.put(target, *n, false, !by_bytes) || k.get(target)?.compare(*n).is_ne() {
                return wrong(format_args!("{} does not fit into {name}", written(*n)));
            }
        }
        (Value::Number(n), Kind::Floating(_)) => move_to(kind, target, Source::Literal(*n, 1))?,
        (Value::Number(_), _) => return wrong(format_args!("{name} needs a text, not a number")),
        // The SQL of Pro*COBOL has made another value of it (`Executing::number_for`).
        (Value::Long(n), _) => return wrong(format_args!("{} for {name}: {}", n.text, crate::TOO_MANY_DIGITS)),
    }
    Ok(())
}

/// As [`give`] does with a text, with its bytes in another character set than UTF-8, such as that of
/// the client of a database: `text` is for messages.
pub fn give_text_bytes(name: &str, kind: &Kind, target: &mut [u8], bytes: &[u8], text: &str) -> Result<(), Wrong> {
    let size = target.len();
    if bytes.len() > size {
        return wrong(format_args!("{text:?} is too long for {name}, which has {size} bytes"));
    }
    let kind = if *kind == Kind::RightText { kind } else { &Kind::Text };
    move_to(kind, target, Source::Text(bytes))?;
    Ok(())
}

/// The bytes of a text of the description which goes into the data of a program as it is, such as a value for
/// ACCEPT, `parm` or that of an environment variable: those of its characters in `encoding`, the encoding in which
/// the source of the program is read (`None`: UTF-8), as a literal of the program has them, and as [`give_in`] puts
/// a text. `what` names it: a character which the encoding has no code for, or more than one (U+7E8A in Shift_JIS,
/// X'ED40' and X'FA5C'), is refused, naming it.
pub fn text_bytes(what: &str, text: &str, encoding: Option<&str>) -> Result<Vec<u8>, String> {
    if text.is_ascii() || cobaltite_core::util::is_utf8(encoding) {
        return Ok(text.as_bytes().to_vec());
    }
    cobaltite_core::util::encode_with(text, encoding).map_err(|c| {
        let encoding = encoding.unwrap_or("UTF-8");
        format!(
            "in the description of the input, not supported: {text:?} for {what} has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one"
        )
    })
}

// -- the first program ---------------------------------------------------------

/// With CHARSET"EBCDIC" (HRCDRHCDIR1T), checks before the first program starts that every text which the
/// description gives programs, by `parm`, `parameters` and `calls`, can be converted to EBCDIC. Only ASCII is: which
/// characters of the code page 437 of the manual (prnals 8.11 of Server Express 2.0) those of the UTF-8 of the
/// description are is not known here, as for literals.
pub fn texts_in_ebcdic(d: &Description) -> Result<(), String> {
    if !charset::ebcdic() {
        return Ok(());
    }
    let mut values: Vec<(String, &Value)> = Vec::new();
    for p in &d.parameters {
        values.extend(p.value.iter().map(|v| (format!("the parameter {}", p.name), v)));
        values.extend(p.values.iter().map(|(n, v)| (n.text.clone(), v)));
    }
    for c in &d.calls {
        if let Does::Returns { sets, returns, .. } = &c.does {
            values.extend(sets.iter().map(|(n, v)| (format!("{} in the call of {}", n.text, c.program), v)));
            values.extend(returns.iter().map(|v| (format!("what {} returns", c.program), v)));
        }
    }
    let parm = d.parm.iter().map(|t| ("`parm`".to_string(), t.as_str()));
    let texts = values.into_iter().filter_map(|(what, v)| if let Value::Text(t) = v { Some((what, t.as_str())) } else { None });
    match parm.chain(texts).find(|(_, t)| !t.is_ascii()) {
        Some((what, t)) => Err(format!(
            "not supported: the text {t:?} for {what} in the description of the input with CHARSET\"EBCDIC\", as only ASCII is converted to EBCDIC here"
        )),
        None => Ok(()),
    }
}

/// Checks that what a description gives the first program, `program` with the parameters
/// `names`, goes with it. With `parm` gives the one parameter: the length of the text in two
/// bytes, and then the text. `by_value` tells whether a parameter is BY VALUE. The text is in `encoding`, that of the
/// source of the program, and its length counts those bytes (see [`text_bytes`]).
pub fn given(d: &Description, program: &str, names: &[String], by_value: &dyn Fn(usize) -> bool, encoding: Option<&str>) -> Result<Option<Vec<u8>>, String> {
    if let Some(parm) = &d.parm {
        if names.len() != 1 {
            return Err(format!("there is a `parm` in the description of the input, but {program} has {} parameters, not one", names.len()));
        }
        if by_value(0) {
            return Err(format!("there is a `parm` in the description of the input, but {program} has {} BY VALUE", names[0]));
        }
        let text = text_bytes("`parm`", parm, encoding)?;
        // Its length has to fit into a halfword, in the bytes of the encoding.
        if text.len() > i16::MAX as usize {
            return Err(format!("parm is too long: it has {} bytes in {}, and its length has to fit into a halfword", text.len(), encoding.unwrap_or("UTF-8")));
        }
        let mut bytes = (text.len() as u16).to_be_bytes().to_vec();
        // The length is binary; the text is EBCDIC with CHARSET"EBCDIC", as all data (prnals 8.11).
        bytes.extend(charset::from_ascii_bytes(&text));
        return Ok(Some(bytes));
    }
    let given = d.parameters.iter().map(|p| &p.name);
    if !given.clone().zip(names).all(|(a, b)| a.eq_ignore_ascii_case(b)) || given.len() > names.len() {
        let all = if names.is_empty() { "none".to_string() } else { names.join(", ") };
        return Err(format!("the parameters in the description of the input are not those of {program} in their order: {all}"));
    }
    Ok(None)
}

/// COMMAND-LINE-LINKAGE of Micro Focus (GUID-5C6BEF2F, HRRTRHRTCF05): the first program, `program` with the
/// parameters `names`, gets the command line as with `parm`, see [`command_line_parameter`]. Tells whether it has a
/// parameter for it: without, it gets nothing. `elsewhere` tells that it is run by CICS or IMS, which give their own.
/// `policy` is that of the program, for the point UDI001 of the registry of behaviour no manual settles.
pub fn gets_command_line(d: Option<&Description>, elsewhere: bool, program: &str, names: &[String], by_value: &dyn Fn(usize) -> bool, policy: &cobaltite_rules::unspecified::Policy) -> Result<bool, String> {
    if elsewhere {
        return Err(format!("{program} gets the command line with COMMAND-LINE-LINKAGE, so it cannot be run by CICS or IMS"));
    }
    if d.is_some_and(|d| d.parm.is_some() || !d.parameters.is_empty()) {
        return Err(format!("{program} gets the command line with COMMAND-LINE-LINKAGE, so the description of the input has no `parm` or `parameters`"));
    }
    match names.len() {
        0 => Ok(false),
        1 if by_value(0) => Err(format!("{program} gets the command line with COMMAND-LINE-LINKAGE, so its parameter {} is not BY VALUE", names[0])),
        // Neither COMMAND-LINE-LINKAGE (GUID-5C6BEF2F, HRRTRHRTCF05) nor CHARSET (HRCDRHCDIR1T, prnals 8.11) tells
        // whether the command line is converted to EBCDIC; ACCEPT FROM COMMAND-LINE is refused then as well. The point
        // UDI001 of the registry, which has no value to take, so every level of the policy refuses it (ledger T0361).
        1 if charset::ebcdic() => {
            let place = format!(
                "not supported: {program} gets the command line with COMMAND-LINE-LINKAGE and CHARSET\"EBCDIC\", as no manual tells whether it is converted to EBCDIC (searched: COMMAND-LINE-LINKAGE, the tunable command_line_linkage, CHARSET)"
            );
            match cobaltite_rules::unspecified::registry().decide("UDI001", policy) {
                cobaltite_rules::unspecified::Decision::Refuse(r) => Err(r.with(&place)),
                cobaltite_rules::unspecified::Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
            }
        }
        1 => Ok(true),
        n => Err(format!("{program} gets the command line with COMMAND-LINE-LINKAGE, so it has one parameter, not {n}")),
    }
}

/// The parameter with the command line `line` for `program`: the length in two bytes, and then the text.
pub fn command_line_parameter(program: &str, line: &[u8]) -> Result<Vec<u8>, String> {
    let length = u16::try_from(line.len()).map_err(|_| format!("the command line has more than 65535 bytes, so COMMAND-LINE-LINKAGE cannot give it to {program} with its length in two bytes"))?;
    let mut bytes = length.to_be_bytes().to_vec();
    bytes.extend(line);
    Ok(bytes)
}

/// Which of the items is the record of parameter `number`, which the description gives.
pub fn parameter_record(items: &[Item], number: usize, p: &Parameter) -> Result<usize, String> {
    let is_it = |d: &Item| d.parameter == Some(number) && d.groups.is_empty() && !d.redefines;
    items.iter().position(is_it).ok_or_else(|| format!("not supported: a value for the parameter {}", p.name))
}

/// Fills parameter `number` of the first program, `bytes`, which were low values, as the
/// description tells in `p`. `items` are those of the program, `record` the one of the
/// parameter; `area` gives where the area of an item which is named starts, as for [`find`],
/// with the parameter at 0. Gives the ranges of bytes which are not known, by `rest = "unknown"`.
/// Texts go in in `encoding`, see [`give_in`].
#[allow(clippy::too_many_arguments)]
pub fn fill_parameter(
    number: usize,
    p: &Parameter,
    record: usize,
    items: &[Item],
    program: &str,
    bytes: &mut [u8],
    area: &mut dyn FnMut(usize, usize) -> Result<usize, Wrong>,
    encoding: Option<&str>,
) -> Result<Vec<Range<usize>>, Wrong> {
    let record = &items[record];
    if let Some(value) = &p.value {
        return give_in(&p.name, record.kind, bytes, value, encoding).map(|()| Vec::new());
    }
    if matches!(p.rest, Some(Rest::Spaces | Rest::Initialized)) {
        bytes.fill(charset::local(b' '));
        let is_number = |k: &Kind| matches!(k, Kind::Number(_) | Kind::Floating(_)) || k.numeric_editing().is_some();
        // A pointer or an object reference holds no characters (HRLHLHPDF40Q): with either it is NULL.
        let is_reference = |k: &Kind| matches!(k, Kind::Pointer(_) | Kind::Object);
        for d in items.iter().filter(|d| d.parameter == Some(number) && !d.is_group && !d.redefines) {
            if !is_reference(d.kind) && !(p.rest == Some(Rest::Initialized) && is_number(d.kind)) {
                continue;
            }
            let mut places = vec![d.address];
            for &(stride, max) in d.tables {
                places = places.iter().flat_map(|a| (0..max as usize).map(move |n| a + n * stride)).collect();
            }
            for a in places {
                let place = &mut bytes[a..a + d.size];
                match is_reference(d.kind) {
                    true => place.fill(0),
                    false => move_to(d.kind, place, Source::Figurative(&Figurative::Zero))?,
                }
            }
        }
    }
    let mut is_told = vec![matches!(p.rest, Some(r) if r != Rest::Unknown); record.size];
    let programs = [items.to_vec()];
    for (name, value) in &p.values {
        let (_, i, range) = find(&programs, program, name, area)?;
        let d = &items[i];
        if d.parameter != Some(number) || range.end > bytes.len() {
            return Err(Wrong::Text(format!("in the description of the input, {} is not in the parameter {}", name.text, p.name)));
        }
        is_told[range.clone()].fill(true);
        give_in(&name.text, d.kind, &mut bytes[range], value, encoding)?;
    }
    if p.rest == Some(Rest::Unknown) {
        let mut out: Vec<Range<usize>> = Vec::new();
        for i in (0..is_told.len()).filter(|&i| !is_told[i]) {
            match out.last_mut() {
                Some(r) if r.end == i => r.end = i + 1,
                _ => out.push(i..i + 1),
            }
        }
        return Ok(out);
    }
    if let Some(i) = is_told.iter().position(|t| !t) {
        let text = format!("the description of the input does not tell what is in {} from byte {} on: it needs more values, or `rest`", p.name, i + 1);
        return Err(Wrong::Text(text));
    }
    Ok(Vec::new())
}

// -- programs which are not there ------------------------------------------------

/// How a CALL takes what the program gives back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Returning<'a> {
    /// It has no RETURNING, and RETURN-CODE is set.
    None,
    /// RETURNING without an item.
    Nothing,
    /// RETURNING with this item.
    Item(&'a str),
}

/// Whether the description tells of calls of program `name`. `has_case`: whether the names of
/// programs have upper and lower case.
pub fn tells_of(d: &Description, name: &str, has_case: bool) -> bool {
    d.calls.iter().any(|c| if has_case { c.program == name } else { c.program.eq_ignore_ascii_case(name) })
}

/// What a run has beside its programs which can answer a CALL.
#[derive(Clone, Copy)]
pub struct Answering<'a> {
    pub library: Option<cobaltite_rules::libraries::Library>,
    pub description: Option<&'a Description>,
    /// Whether the names of programs have upper and lower case.
    pub has_case: bool,
    /// The program with the CALL is one of Pro*COBOL.
    pub is_oracle: bool,
    pub is_unit_test: bool,
    pub has_mq: bool,
}

impl Answering<'_> {
    /// [MF] Whether something else than a program, an entry point or a class extension answers a CALL of this name: the description of the
    /// input, or a routine which is executed. One which is known but not executed does not, as the run ends there too.
    pub fn answers(&self, name: &str) -> bool {
        let described = self.description;
        let is_sqllib = || matches!(&*name.to_ascii_uppercase(), "SQLADR" | "SQLROWIDGET" | "SQLPRC" | "SQLPR2" | "SQLNUL" | "SQLGLM" | "SQLGLS");
        described.is_some_and(|d| tells_of(d, name, self.has_case))
            || cobaltite_rules::libraries::executed(self.library, name).is_some()
            || self.is_unit_test && cobaltite_runtime::unit_test::routine(name).is_some_and(|r| r.with_length.is_some())
            || self.is_oracle && is_sqllib()
            || described.is_some_and(|d| d.ims.is_some()) && crate::dli::exec::is_dli_call(name).is_some()
            || described.is_some_and(|d| d.opentp1.is_some()) && crate::opentp1::program(name).is_some() && crate::opentp1::refused_program(name).is_none()
            || self.has_mq && crate::mq::call(name).is_some()
    }
}

/// [MF] Whether something else than a program, an entry point or a class extension can answer a CALL of this name in some run of the program
/// with the CALL: what is known before one, but for `[[calls]]` of a description, which can have any name.
pub fn can_answer(library: Option<cobaltite_rules::libraries::Library>, is_oracle: bool, name: &str) -> bool {
    let with_all = Answering { library, description: None, has_case: true, is_oracle, is_unit_test: true, has_mq: true };
    with_all.answers(name) || crate::dli::exec::is_dli_call(name).is_some() || crate::opentp1::program(name).is_some() && crate::opentp1::refused_program(name).is_none()
}

/// The calls which a description tells, and how often each happened.
#[derive(Clone, Debug, Default)]
pub struct Calls {
    made: Vec<usize>,
}

impl Calls {
    pub fn new(d: &Description) -> Calls {
        Calls { made: vec![0; d.calls.len()] }
    }

    /// What the description tells about this call of program `name`. `has_case`: whether the
    /// names of programs have upper and lower case.
    pub fn next<'a>(&mut self, d: &'a Description, name: &str, has_case: bool) -> Result<&'a Call, String> {
        let is_it = |p: &str| if has_case { p == name } else { p.eq_ignore_ascii_case(name) };
        let all = || d.calls.iter().enumerate().filter(|(_, c)| is_it(&c.program));
        let Some((i, call)) = all().find(|(i, c)| c.repeats || self.made[*i] == 0) else {
            return Err(match all().count() {
                0 => format!("there is no program {name:?}, and nothing about it in the description of the input"),
                n => format!("the description of the input tells what {name:?} does {n} times, but this is another call"),
            });
        };
        self.made[i] += 1;
        Ok(call)
    }

    /// The calls which did not happen, as they are reported.
    pub fn unused<'a>(&'a self, d: &'a Description) -> impl Iterator<Item = String> + 'a {
        d.calls.iter().zip(&self.made).filter(|(_, n)| **n == 0).map(|(c, _)| format!("the call of {} in line {}", c.program, c.line))
    }
}

/// Checks that what a call of program `name` does, as the description tells it, goes with the
/// CALL, which takes what it gives back as `returning` tells.
pub fn check_returning(name: &str, does: &Does, returning: Returning) -> Result<(), String> {
    let Does::Returns { return_code, returns, .. } = does else { return Ok(()) };
    match (returning, returns, return_code) {
        (Returning::Item(to), None, _) => Err(format!("the description of the input does not tell what {name} returns into {to}: it needs `returning`")),
        (Returning::None | Returning::Nothing, Some(_), _) => {
            Err(format!("the description of the input tells what {name} returns, but the CALL does not take that"))
        }
        (Returning::Nothing | Returning::Item(_), _, Some(_)) => {
            Err(format!("the description of the input has a `return-code` for {name}, but with RETURNING the CALL does not set RETURN-CODE"))
        }
        _ => Ok(()),
    }
}

/// Why program `name` cannot set an item which the description names.
pub fn cannot_set(name: &str, item: &ItemName) -> String {
    format!("{name} cannot set {}, as it is not called with that BY REFERENCE", item.text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sql::database::Chars;
    use cobaltite_runtime::{Decimal, Number, Signs};
    /// [MF] What else than a program answers a name, each only under its condition (UCA082, HRCDRHCDIR1R of Visual COBOL 11.0): the description for its
    /// own letters, a routine which is executed, those of the unit tests while one runs, those of SQLLIB for Pro*COBOL, DL/I, OpenTP1 and MQ where the
    /// description has them.
    #[test]
    fn what_answers_a_name_hrcdrhcdir1r() {
        use cobaltite_rules::libraries::Library;
        let read = |text: &str| crate::Description::parse(&format!("format = 1\n{text}"), "given.toml", std::path::Path::new("")).unwrap_or_else(|e| panic!("{e:?}"));
        let told = read("[[calls]]\nprogram = \"SUB\"\n");
        let none = Answering { library: Some(Library::MicroFocus), description: None, has_case: true, is_oracle: false, is_unit_test: false, has_mq: false };
        let with = Answering { description: Some(&told), ..none };
        assert_eq!([none.answers("SUB"), with.answers("SUB"), with.answers("sub")], [false, true, false]);
        assert!(Answering { has_case: false, ..with }.answers("sub"));
        assert_eq!([none.answers("cbl_or"), Answering { library: None, ..none }.answers("cbl_or")], [true, false]);
        // A routine which is known but not executed ends the run, and so does one of the unit tests which is not run.
        let unit = Answering { is_unit_test: true, ..none };
        assert_eq!([none.answers("mfu_assert_fail"), unit.answers("mfu_assert_fail"), unit.answers("mfu_get_file")], [false, true, false]);
        assert_eq!([none.answers("sqlglm"), Answering { is_oracle: true, ..none }.answers("sqlglm")], [false, true]);
        assert_eq!([none.answers("mqopen"), Answering { has_mq: true, ..none }.answers("mqopen")], [false, true]);
        assert_eq!([none.answers("cbltdli"), with.answers("cbltdli"), none.answers("cbldcrpc"), with.answers("cbldcrpc")], [false; 4]);
        // Before a run each of them can be.
        let can = |is_oracle, name| can_answer(Some(Library::MicroFocus), is_oracle, name);
        assert_eq!(["cbl_or", "mfu_assert_fail", "mqopen", "cbltdli", "cbldcrpc", "sub"].map(|n| can(false, n)), [true, true, true, true, true, false]);
        assert_eq!([can(false, "sqlglm"), can(true, "sqlglm")], [false, true]);
    }

    /// A number which SQL, CICS or a CALL gives to COMP-5 or COMP-X of Micro Focus is stored where the bytes hold it, "to
    /// the largest binary number for which the allocated storage has space" (HRLHLHCLANU943; gor1gbCfj_mv7KpGDb7mTQ), and
    /// refused beyond them; COMP cut to its picture keeps the limit of the 9s.
    #[test]
    fn numbers_for_comp_5_of_micro_focus_go_by_the_bytes_hrlhlhclanu943() {
        let gives = |repr: Repr, digits: u32, signed: bool, size: usize, n: i128| {
            let kind = Kind::Number(Number { repr, digits, scale: 0, signed, signs: Signs::Ascii });
            let mut target = vec![0u8; size];
            give("X", &kind, &mut target, &Value::Number(Decimal::new(n, 0))).is_ok().then_some(target)
        };
        let little = Repr::Wrapped { is_little: true };
        for (digits, signed, size, low, high) in [
            (4, true, 2, i128::from(i16::MIN), i128::from(i16::MAX)),
            (4, false, 2, 0, i128::from(u16::MAX)),
            (9, true, 4, i128::from(i32::MIN), i128::from(i32::MAX)),
            (9, false, 4, 0, i128::from(u32::MAX)),
            (18, true, 8, i128::from(i64::MIN), i128::from(i64::MAX)),
            (18, false, 8, 0, i128::from(u64::MAX)),
        ] {
            for n in [low, high] {
                assert_eq!(gives(little, digits, signed, size, n).as_deref(), Some(&n.to_le_bytes()[..size]), "{n}");
                assert_eq!(gives(Repr::Wrapped { is_little: false }, digits, signed, size, n).as_deref(), Some(&n.to_be_bytes()[16 - size..]), "{n}");
            }
            assert_eq!((gives(little, digits, signed, size, low - 1), gives(little, digits, signed, size, high + 1)), (None, None), "{digits} {signed}");
        }
        assert!(gives(Repr::Binary, 4, true, 2, 9999).is_some() && gives(Repr::Binary, 4, true, 2, 10000).is_none());
        assert!(gives(Repr::WholeBinary, 4, true, 2, 32767).is_some() && gives(Repr::WholeBinary, 4, true, 2, 32768).is_none());
    }

    /// With CHARSET"EBCDIC" (HRCDRHCDIR1T) a text which a database gave as its bytes is converted
    /// to EBCDIC where it is ASCII, as a text of the description is (prnals 8.11 of Server Express
    /// 2.0), and refused where it is not, as such a text is.
    #[test]
    fn texts_of_a_database_with_charset_ebcdic_hrcdrhcdir1t() {
        charset::set(charset::Charset::Ebcdic);
        let mut target = [0u8; 4];
        let given = give("X", &Kind::Text, &mut target, &Value::Chars(Chars(b"AB".to_vec())));
        let refused = give("X", &Kind::Text, &mut [0u8; 4], &Value::Chars(Chars(vec![0xE3, 0x81, 0x82])));
        charset::set(charset::Charset::Ascii);
        given.unwrap();
        assert_eq!(target, [0xC1, 0xC2, 0x40, 0x40]);
        let why = format!("{refused:?}");
        assert!(why.contains("not supported: the text X'E38182' of the database for X with CHARSET\\\"EBCDIC\\\""), "{why}");
        // Without it the bytes go as they are.
        let mut target = [0u8; 4];
        give("X", &Kind::Text, &mut target, &Value::Chars(Chars(vec![0xE3, 0x81, 0x82]))).unwrap();
        assert_eq!(target, [0xE3, 0x81, 0x82, 0x20]);
    }
}

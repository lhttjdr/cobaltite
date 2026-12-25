//! The fields of the EIB, which a task has from its start.

use chrono::{Datelike, NaiveDate};
use cobaltite_runtime::cics::{EibKind, EIB_FIELDS};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::{Decimal, Number, Signs, Repr};

use super::{decide, unsettled, wrong};
use crate::cics::Cics;
use crate::executing::Problem;

/// The fields of the EIB which nothing tells, those for APPC and the like.
pub const NOT_KNOWN: [&str; 14] = [
    "EIBATT", "EIBCOMPL", "EIBCONF", "EIBEOC", "EIBERR", "EIBERRCD", "EIBFMH", "EIBFREE", "EIBNODAT", "EIBRECV", "EIBRLDBK", "EIBSIG",
    "EIBSYNC", "EIBSYNRB",
];

/// A field of the EIB.
pub fn field<'e>(eib: &'e mut [u8], name: &str) -> &'e mut [u8] {
    let &(_, address, size, _) = EIB_FIELDS.iter().find(|f| f.0 == name).expect("is in the EIB");
    &mut eib[address..address + size]
}

/// Puts a text, which is ASCII, into a field of the EIB in the characters of the program: EBCDIC with
/// CHARSET"EBCDIC", as on CICS TS (EIB fields, CICS TS 5.3 Application Programming Reference SC34-7402-00,
/// Appendix A) and in an Enterprise Server region in EBCDIC (HCOMCMJCLOS027 of Enterprise Developer 11.0).
/// A text longer than the field is refused, not cut: its bytes are those of the encoding of the source, in which a
/// character can have up to four (GB18030).
pub fn put_text(eib: &mut [u8], name: &str, text: &[u8]) -> Result<(), Problem> {
    let text = cobaltite_runtime::charset::from_ascii_bytes(text);
    let field = field(eib, name);
    if text.len() > field.len() {
        return wrong(format!("not supported: {name} has {} bytes, but the text for it has {} in the encoding in which the source is read", field.len(), text.len()));
    }
    field.fill(cobaltite_runtime::charset::local(b' '));
    field[..text.len()].copy_from_slice(&text);
    Ok(())
}

pub fn put_number(eib: &mut [u8], name: &str, n: i128) {
    let kind = EIB_FIELDS.iter().find(|f| f.0 == name).expect("is in the EIB").3;
    let field = field(eib, name);
    let (repr, digits) = if kind == EibKind::Packed { (Repr::Packed, 7) } else { (Repr::WholeBinary, if field.len() == 2 { 4 } else { 8 }) };
    Number { repr, digits, scale: 0, signed: true, signs: Signs::Ascii }.put(field, Decimal::new(n, 0), false, false);
}

/// EIBDATE and EIBTIME
pub fn put_time(eib: &mut [u8], now: &Now) {
    let day = NaiveDate::from_ymd_opt(now.year, now.month, now.day).map_or(0, |d| d.ordinal());
    put_number(eib, "EIBDATE", (now.year as i128 - 1900) * 1000 + day as i128);
    put_number(eib, "EIBTIME", now.hour as i128 * 10000 + now.minute as i128 * 100 + now.second as i128);
}

/// Puts into the EIB what the description of the input tells for the first task, with the time
/// if it is known. Gives the fields which are not known. The transaction and the terminal are the bytes of their
/// characters in `encoding`, that in which the source of the program is read; a character which it has no code
/// for, or more than one, is refused.
pub fn first(eib: &mut [u8], cics: &Cics, now: Option<&Now>, encoding: Option<&str>) -> Result<Vec<&'static str>, Problem> {
    let input = cics.inputs.as_ref().and_then(|all| all.first());
    let key = cics.key.or(input.map(|i| i.key));
    let cursor = cics.cursor.or(input.and_then(|i| i.cursor));
    let mut unknown = NOT_KNOWN.to_vec();
    for (field, text) in [("EIBTRNID", &cics.transaction), ("EIBTRMID", &cics.terminal)] {
        match text {
            Some(t) => {
                let key = if field == "EIBTRNID" { "transaction" } else { "terminal" };
                let bytes = cobaltite_core::util::encode_with(t, encoding).map_err(|c| Problem::Text(crate::cics::no_character(&format!("`cics.{key}`"), c, encoding)))?;
                put_text(eib, field, &bytes)?;
            }
            None => unknown.push(field),
        }
    }
    for (field, number) in [("EIBTASKN", cics.task), ("EIBCPOSN", cursor)] {
        match number {
            Some(n) => put_number(eib, field, n as i128),
            None => unknown.push(field),
        }
    }
    match key {
        Some((_, byte)) => put_text(eib, "EIBAID", &[byte])?,
        None => unknown.push("EIBAID"),
    }
    match now {
        Some(now) => put_time(eib, now),
        None => unknown.extend(["EIBDATE", "EIBTIME"]),
    }
    Ok(unknown)
}

/// Fails with CHARSET"EBCDIC" where the description of the input gives what the first task starts with
/// in characters which are not converted here: `cics.commarea` (its value and its items are given as for
/// ASCII), and a transaction or terminal which is not ASCII. The names of the EIB are converted by
/// [`put_text`].
pub fn in_ebcdic(cics: &Cics) -> Result<(), Problem> {
    if !cobaltite_runtime::charset::ebcdic() {
        return Ok(());
    }
    if cics.commarea.is_some() {
        return wrong("not supported: `cics.commarea` with CHARSET\"EBCDIC\", as what the description of the input gives for DFHCOMMAREA is not converted to EBCDIC here");
    }
    for (key, text) in [("cics.transaction", &cics.transaction), ("cics.terminal", &cics.terminal)] {
        if text.as_ref().is_some_and(|t| !t.is_ascii()) {
            return wrong(format!("not supported: `{key}` with characters other than ASCII with CHARSET\"EBCDIC\", as only ASCII is converted to EBCDIC here"));
        }
    }
    Ok(())
}

/// Fails if program `name` uses a field of the EIB which is not known. `is_started`: in a task
/// which START started.
pub fn known(name: &str, uses: &[&str], unknown: &[&str], is_started: bool) -> Result<(), Problem> {
    let Some(field) = uses.iter().find(|f| unknown.contains(f)) else { return Ok(()) };
    if is_started && !matches!(*field, "EIBDATE" | "EIBTIME") {
        return unsettled(decide("UCI020"), format!("not supported: {name} uses {field}, which is not known in a task which START started"));
    }
    let key = match *field {
        "EIBTRNID" => "`cics.transaction`",
        "EIBTRMID" => "`cics.terminal`",
        "EIBTASKN" => "`cics.task`",
        "EIBCPOSN" => "`cics.cursor`",
        "EIBAID" => "`cics.aid` or an input",
        "EIBDATE" | "EIBTIME" => "`now`",
        _ => return unsettled(decide("UCI021"), format!("not supported: {field}, as it is not known what it has here")),
    };
    wrong(format!("{name} uses {field}, so the description of the input needs {key}"))
}

/// Fails if CICS enters program `name` (as the program of a transaction, or by LINK or XCTL) and it has parameters
/// after the translator with NOLINKAGE or LINKAGE=NO (`linkage` false): CICS passes the EIB and the COMMAREA as its
/// first two then (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 89, 91; HRCORHCPRE04 of Enterprise
/// Developer 11.0), which is not done here. Called by CALL it gets the arguments as without CICS.
pub fn entered(name: &str, linkage: bool, has_parameters: bool) -> Result<(), Problem> {
    if linkage || !has_parameters {
        return Ok(());
    }
    wrong(format!(
        "not supported: {name} has parameters, and CICS enters it after the translator with NOLINKAGE or LINKAGE=NO: CICS passes the EIB and the COMMAREA as its first two parameters then (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 89, 91; HRCORHCPRE04), which is not done here; it reaches them with ADDRESS EIB and ADDRESS COMMAREA"
    ))
}

/// Fails when the EIB, or a part of it, is passed BY REFERENCE where what is read of it cannot be told: by CALL to
/// a routine which is not a program of this run (`name`, a routine of DL/I, of the SQLLIB or of unit tests), or by
/// INVOKE to a method (`invoked`). All the fields of the EIB have to be known then, as for a program which takes the
/// address of its parameter; some never are (see [`NOT_KNOWN`]). A routine which the description of the input tells
/// of is not one of these: it only sets items, reads none of its arguments, and so needs no field. CICS TS 5.3
/// Application Programming Reference SC34-7402-00, pp. 38-39 (ADDRESS EIB and the fields).
pub fn outside(name: &str, invoked: bool, unknown: &[&str]) -> Result<(), Problem> {
    let Some(field) = EIB_FIELDS.iter().map(|f| f.0).find(|f| unknown.contains(f)) else { return Ok(()) };
    let statement = match invoked {
        true => format!("INVOKE of the method \"{name}\""),
        false => format!("CALL of {name}, which is not a program of this run,"),
    };
    wrong(format!(
        "not supported: {statement} passes the EIB, or a part of it, BY REFERENCE: what is read of it there cannot be told here, so all the fields of the EIB have to be known, and {field} is not known here (ADDRESS EIB, CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39)"
    ))
}

/// Fails if program `name` reads through a parameter, as `bytes` from its start (`Program::eib_parameters` in
/// cobaltite-ir), a field of the EIB which is not known, when CALL passes there what starts `offset` bytes into the
/// EIB: the whole EIB (`DFHEIBLK`, 0) or one of its fields (`EIBTRNID`, `DFHEIBLK(9:4)`). Fails too if that does not
/// start at a field (`DFHEIBLK(10:3)`): which fields it reads is told only from the start of one. Without `bytes`,
/// where what it reads cannot be told, all fields of the EIB, wherever the argument starts: with the address of
/// the parameter it can reach those before it too. CICS TS 5.3 Application Programming Reference SC34-7402-00,
/// pp. 38-39 (ADDRESS EIB and the fields).
pub fn through_argument(name: &str, offset: usize, bytes: Option<&[(u64, u64)]>, unknown: &[&str], is_started: bool) -> Result<(), Problem> {
    let Some(bytes) = bytes else {
        let all: Vec<&str> = EIB_FIELDS.iter().map(|f| f.0).collect();
        return known(name, &all, unknown, is_started);
    };
    if !EIB_FIELDS.iter().any(|f| f.1 == offset) {
        return wrong(format!(
            "not supported: {name} gets as an argument a part of the EIB which does not start at one of its fields, as which fields of the EIB it reads is told here only from the start of the EIB or of a field (ADDRESS EIB, CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39)"
        ));
    }
    let at = offset as u64;
    let read = |f: &&(&str, usize, usize, EibKind)| {
        let (start, end) = (f.1 as u64, (f.1 + f.2) as u64);
        bytes.iter().any(|&(s, e)| at.saturating_add(s) < end && start < at.saturating_add(e))
    };
    let fields: Vec<&str> = EIB_FIELDS.iter().filter(read).map(|f| f.0).collect();
    known(name, &fields, unknown, is_started)
}

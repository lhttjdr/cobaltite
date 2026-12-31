//! MOVE, comparison and DISPLAY.

use std::borrow::Cow;
use std::cmp::Ordering;

use num_traits::{Signed, ToPrimitive};

use crate::charset;
use crate::national::{narrow, national, national_figurative, widen};
use crate::{Arithmetic, Collation, DbcsForm, Decimal, Exact, Fault, Kind, NcharCode, Number, Signs, Repr, SignPlace};

/// As many of them as are needed.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Figurative {
    Zero,
    Space,
    HighValue,
    LowValue,
    Quote,
    /// What HIGH-VALUE or LOW-VALUE stands for if the program has an order of
    /// characters of its own.
    Character(u8),
    /// `ALL "AB"`
    All(Vec<u8>),
    /// `ALL N"AB"`
    AllNational(Vec<u8>),
}

/// Where a value comes from.
#[derive(Clone, Copy, Debug)]
pub enum Source<'a> {
    Item(&'a Kind, &'a [u8]),
    Text(&'a [u8]),
    /// National characters.
    National(&'a [u8]),
    /// A numeric literal, with the digits it is written with.
    Literal(Decimal, u32),
    Figurative(&'a Figurative),
}

/// The constant, repeated to this length.
pub fn figurative_bytes(f: &Figurative, length: usize) -> Vec<u8> {
    let one: &[u8] = match f {
        Figurative::Zero => &[charset::local(b'0')],
        Figurative::Space => &[charset::local(b' ')],
        Figurative::HighValue => &[0xFF],
        Figurative::LowValue => &[0],
        Figurative::Quote => &[charset::local(b'"')],
        Figurative::Character(c) => std::slice::from_ref(c),
        Figurative::All(text) | Figurative::AllNational(text) => text,
    };
    one.iter().copied().cycle().take(length).collect()
}

impl<'a> Source<'a> {
    fn number(self) -> Result<Decimal, Fault> {
        match self {
            Source::Item(Kind::Number(n), bytes) => n.get(bytes),
            Source::Item(Kind::Edited(e), bytes) if e.is_numeric => e.number(bytes),
            Source::Item(Kind::NationalEdited(e), bytes) if e.is_numeric => e.number(&narrow(bytes)),
            Source::Literal(n, _) => Ok(n),
            Source::Figurative(Figurative::Zero) => Ok(Decimal::ZERO),
            Source::Item(Kind::Bits(_), _) => Err(Fault::NotNumeric),
            Source::Item(kind, text) if kind.is_national() => Source::National(text).number(),
            Source::National(text) => match narrow(text) {
                digits if digits.iter().all(u8::is_ascii_digit) => Source::Text(&digits).number(),
                _ => Err(Fault::NotNumeric),
            },
            // As an unsigned integer. There cannot be more digits.
            // [MF] Not a numeric item of USAGE DISPLAY, so its spaces are no zeros with SPZERO (HRCDRHCDIR64).
            Source::Item(_, text) | Source::Text(text) => {
                let digits = &text[text.len().saturating_sub(crate::number::most_digits_of_text())..];
                let repr = Repr::Zoned(SignPlace::Last);
                crate::number::without_spaces_zero(|| Number { repr, digits: digits.len() as u32, scale: 0, signed: false, signs: Signs::Ascii }.get(digits))
            }
            Source::Figurative(_) => Err(Fault::NotNumeric),
        }
    }

    fn is_national(&self) -> bool {
        match self {
            Source::Item(kind, _) => kind.is_national(),
            Source::National(_) | Source::Figurative(Figurative::AllNational(_)) => true,
            _ => false,
        }
    }

    /// As national characters. `length` is for figurative constants, in bytes.
    fn national(self, length: usize) -> Result<Cow<'a, [u8]>, Fault> {
        match self {
            Source::National(text) => Ok(text.into()),
            Source::Item(Kind::National | Kind::RightNational | Kind::NationalEdited(_), text) => Ok(text.into()),
            Source::Figurative(f) => national_figurative(f, length).map(Cow::from),
            other => national(&other.characters(0)?).map(Cow::from),
        }
    }

    /// As characters. Those of a number are its digits, without the sign;
    /// it has to be an integer. `length` is for figurative constants.
    pub fn characters(self, length: usize) -> Result<Cow<'a, [u8]>, Fault> {
        Ok(match self {
            Source::Item(Kind::Number(n), bytes) => {
                let mut digits = n.characters(bytes)?;
                digits.extend(std::iter::repeat_n(charset::local(b'0'), (-n.scale).max(0) as usize));
                digits.into()
            }
            Source::Literal(n, digits) => {
                let text = format!("{:0width$}", n.value.unsigned_abs(), width = digits as usize);
                text.bytes().map(charset::local).collect::<Vec<u8>>().into()
            }
            Source::Item(Kind::Bits(bits), bytes) => bits.characters(bytes).into(),
            Source::Item(_, text) | Source::Text(text) | Source::National(text) => text.into(),
            Source::Figurative(f) => figurative_bytes(f, length).into(),
        })
    }
}

/// [MF] Whether a number does not fit a binary item of USAGE COMP (big-endian: COMP, COMP-4, BINARY), which the
/// COMP directive without a value leaves undefined (HRCDRHCDIR1Z). `false` for other items.
pub fn comp_overflows(kind: &Kind, target: &[u8], number: impl Arithmetic, rounded: bool) -> bool {
    match kind {
        Kind::Number(n) if matches!(n.repr, Repr::Binary | Repr::WholeBinary) => !n.put(&mut target.to_vec(), number, rounded, true),
        _ => false,
    }
}

/// The same for a MOVE of `source`: digits after the point which the item does not have are cut, as MOVE does.
pub fn comp_overflows_by_move(kind: &Kind, target: &[u8], source: Source) -> Result<bool, Fault> {
    let Kind::Number(n) = kind else { return Ok(false) };
    if !matches!(n.repr, Repr::Binary | Repr::WholeBinary) {
        return Ok(false);
    }
    Ok(match source {
        Source::Item(Kind::Floating(f), bytes) => {
            let (value, rounded) = f.fixed(bytes)?;
            comp_overflows(kind, target, value, rounded)
        }
        Source::Item(Kind::ExternalFloat(ef), bytes) => {
            let value = ef.parse(bytes, &crate::external_float::source_name())?;
            comp_overflows(kind, target, Exact::from(value), false)
        }
        _ => comp_overflows(kind, target, source.number()?, false),
    })
}

/// [MF] Why a store to a binary item is refused with the COMP directive without a value (HRCDRHCDIR1Z).
pub fn comp_overflow_text(name: &str) -> String {
    format!(
        "not supported: a number which does not fit {name}, a binary item, with the directive COMP without a value of Micro Focus: \
         its code for COMP items is then not that of ANSI in the case of numeric overflow, and its page does not tell what it is (HRCDRHCDIR1Z)"
    )
}

/// `MOVE source TO target`
pub fn move_to(kind: &Kind, target: &mut [u8], source: Source) -> Result<(), Fault> {
    if matches!(kind, Kind::ExternalFloat(_)) || matches!(source, Source::Item(Kind::ExternalFloat(_), _)) {
        return crate::external_float::move_external_float(kind, target, source);
    }
    if let Source::Item(Kind::Floating(f), bytes) = source {
        let (value, rounded) = f.fixed(bytes)?;
        match kind {
            Kind::Number(n) => _ = n.put_result(target, value, rounded, false),
            Kind::Floating(to) => to.put(target, &f.get(bytes)?)?,
            Kind::Edited(e) if e.is_numeric => _ = e.put(target, value, rounded, false),
            Kind::NationalEdited(e) if e.is_numeric => _ = e.put_national(target, value, rounded, false),
            _ => unreachable!("is only moved to numbers"),
        }
        return Ok(());
    }
    // [GC] run.zoned-moves = "by-characters": from a zoned number to another the characters, as cobc 3.2 moves them.
    if let Source::Item(Kind::Number(from), bytes) = source {
        if crate::number::moves_by_characters() && matches!(from.repr, Repr::Zoned(_)) {
            if let Kind::Number(to) = kind {
                if from.moves_characters() && to.moves_characters() {
                    from.moved_by_characters(bytes, to, target);
                    return Ok(());
                }
            }
            // To alphanumeric and alphanumeric edited items the digits as `digits_by_characters` reads them (measured
            // 2026-12-23: '12:' in S999 gives 120 to PIC X(5) and 1 20 to PIC XBXXX, and a space where the sign is stays).
            if from.moves_characters() && takes_characters(kind) {
                let digits = from.digits_by_characters(bytes).0;
                return move_to(kind, target, Source::Text(&digits));
            }
            if let Some(what) = zoned_move_refused(kind).filter(|_| !from.is_valid(bytes)) {
                return Err(Fault::ZonedMove(what));
            }
        }
    }
    // [GC] The half byte which no digit of a packed item uses goes along to another one.
    if let (Source::Item(Kind::Number(from), bytes), Kind::Number(to)) = (source, kind) {
        if from.moved_with_half(bytes, to, target)? {
            return Ok(());
        }
    }
    // [MF] Zero with the sign of a negative number: "the sign of the sending item is placed in the receiving item"
    // (HRLHLHPDFA02), but no page tells whether it counts as negative in an edited item (UAR022).
    if let Source::Item(Kind::Number(from), bytes) = source {
        match kind {
            Kind::Number(to) if from.is_negative_zero(bytes) => {
                to.put_signed(target, from.get(bytes)?, false, false, true);
                return Ok(());
            }
            _ if kind.zero_sign() == crate::ZeroSign::Shown && from.is_negative_zero(bytes) => crate::number::negative_zero_edited()?,
            _ => {}
        }
    }
    // [MF] SPZERO: a MOVE to a numeric item takes spaces as zeros (old KB 3871), one to any other no page tells.
    let is_numeric = match kind {
        Kind::Number(_) | Kind::Floating(_) => true,
        Kind::Edited(e) | Kind::NationalEdited(e) => e.is_numeric,
        _ => false,
    };
    if let (false, Source::Item(Kind::Number(n), bytes)) = (is_numeric, source) {
        n.refuses_spaces(bytes, "moved to an item which is not numeric")?;
    }
    // [GC] Characters to a number, as cobc 3.2 makes one of them.
    let source = match crate::characters_moved::number_for(kind, source) {
        Some(n) => Source::Literal(n?, 1),
        None => source,
    };
    match kind {
        Kind::Text => {
            let text = source.characters(target.len())?;
            let n = text.len().min(target.len());
            target[..n].copy_from_slice(&text[..n]);
            target[n..].fill(charset::local(b' '));
        }
        Kind::RightText => {
            let text = source.characters(target.len())?;
            let n = text.len().min(target.len());
            let spaces = target.len() - n;
            target[..spaces].fill(charset::local(b' '));
            target[spaces..].copy_from_slice(&text[text.len() - n..]);
        }
        Kind::Number(n) => {
            n.put_result(target, source.number()?, false, false);
        }
        Kind::Floating(f) => f.put_moved(target, &source.number()?.into())?,
        Kind::Edited(e) if e.is_numeric => target.copy_from_slice(&e.edit_number(source.number()?)),
        Kind::Edited(e) => {
            let text = e.edit_text(&source.characters(target.len())?);
            target.copy_from_slice(&text);
        }
        Kind::National => {
            let text = source.national(target.len())?;
            let n = text.len().min(target.len());
            target[..n].copy_from_slice(&text[..n]);
            fill_national(&mut target[n..]);
        }
        Kind::RightNational => {
            let text = source.national(target.len())?;
            let n = text.len().min(target.len());
            let spaces = target.len() - n;
            fill_national(&mut target[..spaces]);
            target[spaces..].copy_from_slice(&text[text.len() - n..]);
        }
        Kind::NationalEdited(e) if e.is_numeric => target.copy_from_slice(&widen(&e.edit_number(source.number()?))),
        Kind::NationalEdited(e) => {
            let text = e.edit_national(&source.national(target.len())?);
            target.copy_from_slice(&text);
        }
        // The bytes are moved as they are, and padded with DBCS spaces (HRLHLHDBCS16). SPACE is the
        // only figurative constant which is a DBCS literal (HRLHLHDBCS01U777). To an item of class NCHAR
        // an alphanumeric or alphabetic item has its characters of one byte converted (HRLHLHEDBC0Y G1, G4).
        Kind::Dbcs(space, form, code) => {
            // The positions of characters: all of them, or the G and N of an edited item.
            let length = match form {
                DbcsForm::Edited(b) => 2 * b.iter().filter(|b| b.is_none()).count(),
                _ => target.len(),
            };
            let mut data = vec![0; length];
            match (source, space) {
                (Source::Figurative(Figurative::Space), Some(space)) => fill_dbcs(&mut data, *space)?,
                // ALL with a DBCS literal (HRLHLHDBCS01S012), repeated in whole characters.
                (Source::Figurative(f @ Figurative::All(t)), Some(_)) if !t.is_empty() && t.len() % 2 == 0 => {
                    if length % 2 != 0 {
                        return Err(Fault::DbcsHalfSpace);
                    }
                    data.copy_from_slice(&figurative_bytes(f, length));
                }
                (Source::Figurative(_), _) => return Err(Fault::DbcsSpace),
                _ => {
                    let text = match (source, code, space) {
                        (Source::Item(Kind::Text | Kind::RightText, bytes), Some(code), Some(space)) => Cow::Owned(nchar_converted(bytes, *space, *code, length)?),
                        _ => source.characters(length)?,
                    };
                    let n = text.len().min(length);
                    let spaces = length - n;
                    // JUSTIFIED: on the right, cut on the left (HRLHLHDBCS0S).
                    let (pad, at, from) = if *form == DbcsForm::Right { (0..spaces, spaces, text.len() - n) } else { (n..length, 0, 0) };
                    match space {
                        Some(space) => fill_dbcs(&mut data[pad], *space)?,
                        None if spaces > 0 => return Err(Fault::DbcsSpace),
                        None => {}
                    }
                    data[at..at + n].copy_from_slice(&text[from..from + n]);
                }
            }
            match (form, space) {
                // A B is a DBCS space (HRLHLHDBCS0T); B, / and 0 of NCHAR-EDITED are their characters (HRLHLHEDBC0N).
                (DbcsForm::Edited(b), Some(_)) => {
                    let mut characters = data.chunks_exact(2);
                    for (c, put) in target.chunks_exact_mut(2).zip(b) {
                        c.copy_from_slice(match put {
                            Some(put) => put,
                            None => characters.next().expect("a character for each G"),
                        });
                    }
                }
                (DbcsForm::Edited(_), None) => return Err(Fault::DbcsSpace),
                _ => target.copy_from_slice(&data),
            }
        }
        Kind::Bits(bits) => bits.put(target, &source.characters(usize::from(bits.length))?)?,
        Kind::Pointer(p) => match source {
            Source::Item(Kind::Pointer(q), bytes) if p.put(target, q.get(bytes)) => {}
            _ => return Err(Fault::NotPointer),
        },
        Kind::Object => match source {
            Source::Item(Kind::Object, bytes) if bytes.len() == target.len() => target.copy_from_slice(bytes),
            _ => return Err(Fault::NotObject),
        },
        // Handled above.
        Kind::ExternalFloat(_) => unreachable!("an external float is moved by move_external_float"),
    }
    Ok(())
}

/// [GC] Alphanumeric and alphanumeric edited items, not groups, to which `run.zoned-moves = "by-characters"` moves the
/// digits of a zoned number as `Number::digits_by_characters` reads them. To a group cobc 3.2 moves the bytes as they are
/// (`move_to` of cobaltite-ir makes the source characters then).
fn takes_characters(kind: &Kind) -> bool {
    matches!(kind, Kind::Text | Kind::RightText) || matches!(kind, Kind::Edited(e) if !e.is_numeric)
}

/// [GC] Whether a MOVE from `from` to `to` goes by the characters with `run.zoned-moves = "by-characters"`: from a zoned
/// number to another one, or to an alphanumeric or alphanumeric edited item.
pub fn zoned_moves_by_characters(from: &Kind, to: &Kind) -> bool {
    let Kind::Number(from) = from else { return false };
    crate::number::moves_by_characters()
        && from.moves_characters()
        && match to {
            Kind::Number(to) => to.moves_characters(),
            other => takes_characters(other),
        }
}

/// [GC] Whether a MOVE from `from` to `to` which share bytes is refused with `run.zoned-moves = "by-characters"`
/// (`crate::ZONED_OVERLAP`): cobc 3.2 gives zeros or bytes of the source then, also with digits (measured 2026-12-23:
/// -123 in S999 to a PIC 999 over it gives 00p, 123 to PIC 9999 0000, to PIC XBXX "1   "). Of the same description the
/// bytes are copied as they are.
pub fn zoned_overlap_refused(from: &Kind, to: &Kind) -> bool {
    from != to && zoned_moves_by_characters(from, to)
}

/// [GC] With `run.zoned-moves = "by-characters"`, the bytes of the source after a MOVE of them to `to`, where they
/// change: cobc 3.2 makes a sign which is not valid valid in the source of a MOVE to another zoned number, not to one
/// of the same description, and to an alphanumeric or alphanumeric edited item, not to a group (`Number::rewritten_sign`;
/// measured 2026-12-23). The run puts them back, where the source was when the MOVE started, before the next target.
pub fn zoned_source_after_move(from: &Kind, bytes: &[u8], to: &Kind) -> Option<Vec<u8>> {
    if !zoned_moves_by_characters(from, to) || from == to {
        return None;
    }
    let Kind::Number(from) = from else { return None };
    let (at, new) = from.rewritten_sign(bytes)?;
    let mut changed = bytes.to_vec();
    changed[at] = new;
    Some(changed)
}

/// [GC] With `run.zoned-moves = "by-characters"`, the kind of a target to which a zoned number whose characters are not
/// all digits is not moved: cobc 3.2 moves the characters to these as well, but by rules which were not found out (to
/// numeric edited items spaces stay and floating insertion goes after them, to packed ones the last digit depends on
/// -std, and USAGE NATIONAL is unfinished in cobc 3.2). Binary and floating-point items get the number which
/// run.invalid-zoned reads, as with cobc.
pub fn zoned_move_refused(kind: &Kind) -> Option<&'static str> {
    match kind {
        Kind::Number(n) => match n.repr {
            Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => None,
            Repr::Packed | Repr::UnsignedPacked => Some("a packed item"),
            Repr::Decimal => Some("an item of COMP-2 with COMP2\"DECIMAL\""),
            Repr::National(_) => Some("a numeric item of USAGE NATIONAL"),
            Repr::Zoned(_) => Some("a numeric item of USAGE DISPLAY, where one of the two has P in its PICTURE or other signs"),
        },
        Kind::Edited(e) | Kind::NationalEdited(e) if e.is_numeric => Some("a numeric edited item"),
        // cobc 3.2 says that its USAGE NATIONAL is unfinished, and moves the characters of one byte there.
        Kind::National | Kind::RightNational | Kind::NationalEdited(_) | Kind::Dbcs(..) => Some("a national or DBCS item"),
        _ => None,
    }
}

/// DBCS spaces in all of it.
fn fill_dbcs(target: &mut [u8], space: [u8; 2]) -> Result<(), Fault> {
    if target.len() % 2 != 0 {
        return Err(Fault::DbcsHalfSpace);
    }
    target.chunks_exact_mut(2).for_each(|c| c.copy_from_slice(&space));
    Ok(())
}

/// [MF] The characters of an alphanumeric or alphabetic item, or literal, as an item of class NCHAR gets
/// them, as far as the first `length` bytes: "DBCS characters in the source are moved unchanged", and "the
/// single-byte characters in the source are converted into the equivalent double-byte characters"
/// (HRLHLHEDBC0Y G1, G4). The only such character with a rule is the space, x"20", which becomes one DBCS
/// space with NCHAR"2" (HRCDRHCDIR4J), the space of the item (HRCDRHCDIR2J). Any other is a fault, as no
/// manual of any edition has the table (docs/evidence/README.md), and so is the first byte of a DBCS character
/// without a byte which ends it. What is cut off is not converted.
pub fn nchar_converted(bytes: &[u8], space: [u8; 2], code: NcharCode, length: usize) -> Result<Vec<u8>, Fault> {
    let mut out = Vec::with_capacity(length);
    let mut i = 0;
    while i < bytes.len() && out.len() < length {
        let b = bytes[i];
        if b == b' ' {
            out.extend_from_slice(&space);
            i += 1;
        } else if code.is_lead(b) {
            match bytes.get(i + 1) {
                Some(&t) if code.is_trail(t) => out.extend_from_slice(&[b, t]),
                _ => return Err(Fault::NcharHalfCharacter),
            }
            i += 2;
        } else if code == NcharCode::Euc && b == 0x8E {
            // A katakana of half width, two bytes in EUC.
            return Err(match bytes.get(i + 1) {
                Some(&t @ 0xA1..=0xDF) => Fault::NcharEucKatakana(t),
                _ => Fault::NcharHalfCharacter,
            });
        } else if code == NcharCode::Euc && b == 0x8F {
            // A character of three bytes in EUC (JIS X 0212).
            return Err(match (bytes.get(i + 1), bytes.get(i + 2)) {
                (Some(&s), Some(&t)) if code.is_trail(s) && code.is_trail(t) => Fault::NcharEucThreeBytes([s, t]),
                _ => Fault::NcharHalfCharacter,
            });
        } else {
            return Err(Fault::NcharSingleByte(b));
        }
    }
    out.truncate(length);
    Ok(out)
}

/// Compares with an item of DBCS characters whose space is known, by the bytes, the shorter
/// padded with DBCS spaces; SPACE is all DBCS spaces (HRLHLHDBCS0ZU902, HRLHLHDBCS01U777).
fn compare_dbcs(a: Source, b: Source, space: [u8; 2]) -> Result<Ordering, Fault> {
    let bytes = |s: Source, other: usize| -> Result<Vec<u8>, Fault> {
        match s {
            Source::Figurative(Figurative::Space) => {
                let mut t = vec![0; other];
                fill_dbcs(&mut t, space)?;
                Ok(t)
            }
            // ALL with a DBCS literal (HRLHLHDBCS01S012): as long as the other, in whole characters.
            Source::Figurative(f @ Figurative::All(t)) if !t.is_empty() && t.len() % 2 == 0 => {
                if other % 2 != 0 {
                    return Err(Fault::DbcsHalfSpace);
                }
                Ok(figurative_bytes(f, other))
            }
            Source::Figurative(_) => Err(Fault::DbcsSpace),
            s => Ok(s.characters(other)?.into_owned()),
        }
    };
    let length = |s: &Source| match s {
        Source::Item(_, t) | Source::Text(t) => t.len(),
        _ => 0,
    };
    let (mut a, mut b) = (bytes(a, length(&b))?, bytes(b, length(&a))?);
    let n = a.len().max(b.len());
    for t in [&mut a, &mut b] {
        let start = t.len();
        t.resize(n, 0);
        fill_dbcs(&mut t[start..], space)?;
    }
    Ok(a.cmp(&b))
}

fn fill_national(target: &mut [u8]) {
    target.chunks_exact_mut(2).for_each(|c| c.copy_from_slice(&[0, b' ']));
}

/// National characters by their bytes, whatever the order of others is.
fn compare_national(a: Source, b: Source) -> Result<Ordering, Fault> {
    let (a, b) = match a {
        Source::Figurative(_) => {
            let b = b.national(2)?;
            (a.national(b.len())?, b)
        }
        _ => {
            let a = a.national(2)?;
            let b = b.national(a.len())?;
            (a, b)
        }
    };
    let n = a.len().max(b.len());
    let padded = |t: &[u8], i: usize| t.get(i).copied().unwrap_or(if i % 2 == 0 { 0 } else { b' ' });
    Ok((0..n).map(|i| padded(&a, i).cmp(&padded(&b, i))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal))
}

/// Compares characters, by the order of their bytes or another one. The shorter
/// text is taken to have spaces after it. It never asks for the place of a byte in the order of NATIVE"EBCDIC": see
/// [`compare_for`], and [`compare_and_tell`] where that comes later.
pub fn compare(a: Source, b: Source, collation: Option<&Collation>) -> Result<Ordering, Fault> {
    Ok(compare_and_tell(a, b, collation)?.0)
}

/// [MF] [`compare`] for a relation which `holds` of an order. With NATIVE"EBCDIC" the order can hang on two bytes whose places the pages
/// leave open: then the point UDI084 is asked, but only if the relation needs to know which is first, so not for equal and not equal.
pub fn compare_for(a: Source, b: Source, collation: Option<&Collation>, holds: impl Fn(Ordering) -> bool) -> Result<Ordering, Fault> {
    let (order, pair) = compare_and_tell(a, b, collation)?;
    ask_for(pair, collation, holds)?;
    Ok(order)
}

/// Asks UDI084 for an undecided pair, if the relation needs a direction.
fn ask_for(pair: Option<(u8, u8)>, collation: Option<&Collation>, holds: impl Fn(Ordering) -> bool) -> Result<(), Fault> {
    match (pair, collation) {
        (Some(pair), Some(order)) if holds(Ordering::Less) != holds(Ordering::Greater) => {
            order.ask(pair).map_err(|(byte, against)| Fault::NoPlace { byte, against })
        }
        _ => Ok(()),
    }
}

/// [`compare`], and the first two bytes with different places, in the order of the operands, if the pages leave open which of the two is
/// first (NATIVE"EBCDIC", [`Collation::undecided`]).
pub fn compare_and_tell(a: Source, b: Source, collation: Option<&Collation>) -> Result<(Ordering, Option<(u8, u8)>), Fault> {
    // [MF] SPZERO: a numeric comparison takes spaces as zeros (DG/UX changes.html, old KB 3871), one with characters
    // or a figurative constant other than ZERO no page tells.
    for s in [a, b] {
        if let Source::Item(Kind::Number(n), bytes) = s {
            n.refuses_spaces(bytes, "compared with characters or a figurative constant")?;
        }
    }
    if a.is_national() || b.is_national() {
        return Ok((compare_national(a, b)?, None));
    }
    if let Some(space) = [a, b].iter().find_map(|s| if let Source::Item(Kind::Dbcs(Some(space), ..), _) = s { Some(*space) } else { None }) {
        return Ok((compare_dbcs(a, b, space)?, None));
    }
    if let (Source::Item(Kind::Dbcs(None, ..), a), Source::Item(Kind::Dbcs(None, ..), b)) = (a, b) {
        return if a.len() == b.len() { Ok((a.cmp(b), None)) } else { Err(Fault::DbcsSpace) };
    }
    // [MF] The point UDT055: a shorter boolean operand has zeros after it.
    let is_bits = |s: &Source| matches!(s, Source::Item(Kind::Bits(_), _));
    let has_bits = is_bits(&a) || is_bits(&b);
    let filler = charset::local(if has_bits { b'0' } else { b' ' });
    // The order of characters is not that of bits.
    let collation = collation.filter(|_| !has_bits);
    let (a, b) = match (a, b) {
        (Source::Figurative(_), _) => {
            let b = b.characters(1)?;
            (a.characters(b.len())?, b)
        }
        _ => {
            let a = a.characters(1)?;
            let b = b.characters(a.len())?;
            (a, b)
        }
    };
    let n = a.len().max(b.len());
    let padded = |t: &[u8], i: usize| t.get(i).copied().unwrap_or(filler);
    let place = |c: u8| collation.map_or(c, |order| order.position(c));
    let first = (0..n).map(|i| (padded(&a, i), padded(&b, i))).find(|(x, y)| place(*x) != place(*y));
    let Some((x, y)) = first else { return Ok((Ordering::Equal, None)) };
    Ok((place(x).cmp(&place(y)), collation.is_some_and(|order| order.undecided(x, y)).then_some((x, y))))
}

/// Half of a THRU, for [`may_be_between`]: the subject and one end. `space`: the DBCS space where the comparison is one of DBSPACE"MIXED"
/// ([`compare_mixed`]).
#[derive(Clone, Copy)]
pub struct Half<'a> {
    pub subject: Source<'a>,
    pub bound: Source<'a>,
    pub space: Option<[u8; 2]>,
}

/// [MF] Whether the subject of a THRU can be in it, by any place which the pages leave open for a byte in the order of NATIVE"EBCDIC"
/// (design/mf-native-ebcdic.md, "A range"). Without `high` only the lower end is looked at. It never asks UDI084: the two comparisons do,
/// which come after a yes. A fault comes with whether the higher end has it.
pub fn may_be_between(low: Half, high: Option<Half>, collation: Option<&Collation>) -> Result<bool, (Fault, bool)> {
    let compared = |half: Half| -> Result<(Ordering, Option<(u8, u8)>), Fault> {
        let told = compare_and_tell(half.subject, half.bound, collation)?;
        match half.space {
            // Neither less nor greater for certain: the comparison has a rule of its own.
            Some(space) if told.0.is_ne() && mixed_equal(half.subject, half.bound, collation, space)? => Ok((Ordering::Equal, None)),
            _ => Ok(told),
        }
    };
    let (from_low, low_pair) = compared(low).map_err(|f| (f, false))?;
    if from_low.is_lt() && low_pair.is_none() {
        return Ok(false);
    }
    let Some(high) = high else { return Ok(true) };
    let (from_high, high_pair) = compared(high).map_err(|f| (f, true))?;
    if from_high.is_gt() && high_pair.is_none() {
        return Ok(false);
    }
    // To be within, b has to be before a and c before d; with d not behind b and a not behind c that cannot be.
    if let (Some(order), Some((a, b)), Some((c, d))) = (collation, low_pair, high_pair) {
        return Ok(!((b == d || order.before(d, b)) && (a == c || order.before(a, c))));
    }
    Ok(true)
}

/// [MF] A comparison of characters with DBSPACE"MIXED" (HRCDRHCDIR2J): `space` is the DBCS space of the
/// system, that of the code page. `defined`: the comparison is one which the page is about, equal or not
/// equal, in IF, EVALUATE or PERFORM UNTIL, of a data item with SPACE or of two data items, each alphanumeric
/// or PIC G or N of USAGE DISPLAY (see `Lowerer::texts` in cobaltite-ir).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mixed {
    pub space: [u8; 2],
    pub defined: bool,
}

/// [MF] [`compare`] with DBSPACE"MIXED" (HRCDRHCDIR2J), for a relation which `holds` of an order. Where
/// [`mixed_equal`] finds them equal and [`compare`] does not, they are equal if the comparison is `defined`.
/// Otherwise no page tells: the order of [`compare`] counts where the relation holds of it as it would of
/// equal ones (`X >= SPACE`), and else it is [`Fault::MixedSpaces`]. An order which NATIVE"EBCDIC" leaves open is asked for as by
/// [`compare_for`], but not where they are equal by the page.
pub fn compare_mixed(a: Source, b: Source, collation: Option<&Collation>, mixed: Mixed, holds: impl Fn(Ordering) -> bool) -> Result<Ordering, Fault> {
    let (order, pair) = compare_and_tell(a, b, collation)?;
    if order.is_eq() || !mixed_equal(a, b, collation, mixed.space)? {
        ask_for(pair, collation, holds)?;
        return Ok(order);
    }
    if mixed.defined {
        return Ok(Ordering::Equal);
    }
    ask_for(pair, collation, &holds)?;
    match () {
        _ if holds(order) == holds(Ordering::Equal) => Ok(order),
        _ => Err(Fault::MixedSpaces),
    }
}

/// [MF] Whether a relation holds of an order, by its code in compiled programs and in Java: 0 less, 1 less or
/// equal, 2 equal, 3 not equal, 4 greater or equal, 5 greater (for [`compare_for`] and [`compare_mixed`]).
pub fn relation_holds(code: u32, order: Ordering) -> bool {
    match code {
        0 => order.is_lt(),
        1 => order.is_le(),
        2 => order.is_eq(),
        3 => order.is_ne(),
        4 => order.is_ge(),
        _ => order.is_gt(),
    }
}

/// [MF] Whether two operands are equal by the rules of DBSPACE"MIXED" (HRCDRHCDIR2J):
/// - an item of PIC G or N (class DBCS) is equal to SPACE if each pair of bytes is a DBCS space or two
///   spaces of one byte;
/// - another item is equal to SPACE if it has only spaces of one byte and DBCS spaces, the DBCS spaces not
///   only at even places but all within the item;
/// - of two of different lengths without a difference within the shorter, the rest of the longer is
///   compared with SPACE by these rules.
///
/// Other figurative constants, numbers and national characters are not of the page: false, so that
/// [`compare`] counts.
pub fn mixed_equal(a: Source, b: Source, collation: Option<&Collation>, space: [u8; 2]) -> Result<bool, Fault> {
    let bytes = |s: &Source<'_>| -> Option<(Vec<u8>, bool)> {
        match *s {
            Source::Item(Kind::Dbcs(..), t) => Some((t.to_vec(), true)),
            Source::Item(k, t) if !k.is_national() && !matches!(k, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_) | Kind::Pointer(_) | Kind::Object) => {
                Some((t.to_vec(), false))
            }
            Source::Text(t) => Some((t.to_vec(), false)),
            _ => None,
        }
    };
    let is_space = |s: &Source<'_>| matches!(s, Source::Figurative(Figurative::Space));
    match (is_space(&a), is_space(&b)) {
        (true, true) => return Ok(true),
        (true, false) | (false, true) => {
            let other = if is_space(&a) { b } else { a };
            return match bytes(&other) {
                Some((t, pairs)) => mixed_spaces(&t, pairs, space),
                None => Ok(false),
            };
        }
        _ => {}
    }
    let (Some((x, x_pairs)), Some((y, y_pairs))) = (bytes(&a), bytes(&b)) else { return Ok(false) };
    let n = x.len().min(y.len());
    // With an item of class DBCS the bytes are compared, whatever the collating sequence (HRLHLHDBCS0ZU902), as in `compare_dbcs`.
    let collation = if x_pairs || y_pairs { None } else { collation };
    let position = |c: u8| collation.map_or(c, |order| order.position(c));
    if x[..n].iter().zip(&y[..n]).any(|(p, q)| position(*p) != position(*q)) {
        return Ok(false);
    }
    let (rest, pairs) = if x.len() > n { (&x[n..], x_pairs) } else { (&y[n..], y_pairs) };
    mixed_spaces(rest, pairs, space)
}

/// [MF] Whether bytes are only spaces by DBSPACE"MIXED" (HRCDRHCDIR2J); `pairs` for PIC G and N, whose bytes
/// are taken two at a time.
fn mixed_spaces(bytes: &[u8], pairs: bool, space: [u8; 2]) -> Result<bool, Fault> {
    if pairs {
        // Half a pair is no DBCS space nor two spaces: not equal by these rules, so that `compare` counts.
        return Ok(bytes.len() % 2 == 0 && bytes.chunks_exact(2).all(|c| c == space || c == b"  "));
    }
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b' ' {
            i += 1;
        } else if bytes[i..].starts_with(&space) {
            i += 2;
        } else {
            return Ok(false);
        }
    }
    Ok(true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Numeric,
    Alphabetic,
    AlphabeticLower,
    AlphabeticUpper,
}

pub fn class_test(kind: &Kind, bytes: &[u8], class: Class) -> bool {
    // With EBCDIC the classes are those of the same ASCII characters.
    if charset::ebcdic() {
        let ascii = viewed(kind, bytes);
        return charset::as_ascii(|| class_test(kind, &ascii, class));
    }
    if kind.is_national() && !matches!(kind, Kind::Number(_)) {
        return class_test(&Kind::Text, &narrow(bytes), class);
    }
    let all = |f: fn(&u8) -> bool| bytes.iter().all(|b| *b == b' ' || f(b));
    match (class, kind) {
        (Class::Numeric, Kind::Number(n)) => n.is_valid(bytes),
        (Class::Numeric, _) => bytes.iter().all(u8::is_ascii_digit),
        (Class::Alphabetic, _) => all(u8::is_ascii_alphabetic),
        (Class::AlphabeticLower, _) => all(u8::is_ascii_lowercase),
        (Class::AlphabeticUpper, _) => all(u8::is_ascii_uppercase),
    }
}

/// How DISPLAY shows numbers: see `run.display-numbers` in `cobaltite-rules`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Readable,
    DigitsAndSign,
    AsStored,
    SignInFront,
    MicroFocus,
    /// Micro Focus with DISPSIGN of the dialects of the IBM mainframe (GUID-D16C5A95).
    MicroFocusCompat,
    MicroFocusSep,
    /// As `MicroFocus`, but COMP-3 with a sign as with `MicroFocusCompat` (KB 2315, the point UDT078).
    MicroFocusComp3Compat,
    /// The same, and an included sign of USAGE DISPLAY as it is stored (release notes of Visual COBOL 3.0, 2879364).
    MicroFocusAsStored,
}

impl Style {
    /// By the rules of Micro Focus, whatever is done with the sign.
    pub fn follows_micro_focus(self) -> bool {
        matches!(self, Style::MicroFocus | Style::MicroFocusCompat | Style::MicroFocusSep | Style::MicroFocusComp3Compat | Style::MicroFocusAsStored)
    }
}

/// How many digits GnuCOBOL shows for a binary number with this many bytes.
pub fn binary_digits(size: usize) -> usize {
    [0, 3, 5, 8, 10, 13, 15, 17, 20][size.min(8)]
}

/// The bytes of an item as ASCII ones, with [`charset::ascii_view`] if they are characters: not
/// those of binary and packed numbers, floating point numbers or pointers.
fn viewed(kind: &Kind, bytes: &[u8]) -> Vec<u8> {
    let is_characters = match kind {
        Kind::Number(n) => matches!(n.repr, Repr::Zoned(_)),
        Kind::Floating(_) | Kind::Bits(_) | Kind::Pointer(_) | Kind::Object => false,
        // An external floating-point item is characters (HRLHLHPDF40G).
        Kind::ExternalFloat(_) => true,
        _ => true,
    };
    if is_characters { charset::ascii_view(bytes) } else { bytes.to_vec() }
}

/// What DISPLAY shows of an item, in the characters of the run unit.
pub fn display_as(style: Style, kind: &Kind, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
    if charset::ebcdic() {
        let ascii = viewed(kind, bytes);
        return charset::as_ascii(|| display_as(style, kind, &ascii)).map(|shown| charset::from_ascii_view(&shown));
    }
    let n = match kind {
        Kind::Number(n) => n,
        Kind::Pointer(p) if p.is_little => return Ok(format!("0x{:016x}", p.get(bytes)).into_bytes()),
        Kind::Pointer(p) => return Ok(format!("{:010}", p.get(bytes)).into_bytes()),
        Kind::Floating(f) if style.follows_micro_focus() => return f.display_with_exponent(bytes).map(String::into_bytes),
        // An external floating-point item shows its stored bytes (HRLHLHPDF40G).
        Kind::ExternalFloat(_) => return Ok(bytes.to_vec()),
        _ => return display(kind, bytes),
    };
    // As it is stored, as all national characters.
    if matches!(n.repr, Repr::National(_)) {
        return Ok(bytes.to_vec());
    }
    if style == Style::Readable || matches!(n.repr, Repr::Integer { .. }) && !style.follows_micro_focus() {
        return display(kind, bytes);
    }
    let zoned = matches!(n.repr, Repr::Zoned(_));
    let mut digits = if zoned {
        let digits = n.characters(bytes)?;
        if !digits.iter().all(u8::is_ascii_digit) {
            return Ok(bytes.to_vec());
        }
        digits
    } else {
        let is_binary = matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. });
        let value = n.get(bytes)?.value.unsigned_abs();
        match style {
            // Those which are not cut to their picture have one digit more, whatever fits.
            _ if is_binary && style.follows_micro_focus() => {
                let is_cut = matches!(n.repr, Repr::Binary | Repr::Integer { .. });
                let width = n.digits_shown(bytes.len()) as usize + !is_cut as usize;
                let digits = format!("{value:0width$}");
                digits[digits.len() - width..].into()
            }
            Style::DigitsAndSign if is_binary => format!("{value:0width$}", width = binary_digits(bytes.len())).into_bytes(),
            _ => format!("{value:0width$}", width = n.all_digits(bytes.len()) as usize).into_bytes(),
        }
    };
    if !n.signed {
        return Ok(digits);
    }
    if style == Style::MicroFocusAsStored && matches!(n.repr, Repr::Zoned(SignPlace::First | SignPlace::Last)) {
        return Ok(bytes.to_vec());
    }
    let is_packed_compat = n.repr == Repr::Packed && matches!(style, Style::MicroFocusComp3Compat | Style::MicroFocusAsStored);
    let as_stored = is_packed_compat || matches!(style, Style::AsStored | Style::MicroFocusCompat);
    if zoned && as_stored {
        // With its own sign it is all characters already.
        let at = match n.repr {
            Repr::Zoned(SignPlace::First) => 0,
            Repr::Zoned(SignPlace::Last) => digits.len() - 1,
            _ => return Ok(bytes.to_vec()),
        };
        let digit = (digits[at] - b'0') as usize;
        digits[at] = if n.without_sign(bytes[at]).1 { b"}JKLMNOPQR"[digit] } else { b"{ABCDEFGHI"[digit] };
        return Ok(digits);
    }
    let negative = n.get(bytes)?.is_negative() || n.is_negative_zero(bytes);
    let sign = if negative { b'-' } else { b'+' };
    match n.repr {
        _ if as_stored => {
            let last = digits.len() - 1;
            if negative {
                digits[last] = b"}JKLMNOPQR"[(digits[last] - b'0') as usize];
            }
        }
        Repr::Zoned(SignPlace::Trailing) => digits.push(sign),
        Repr::Zoned(SignPlace::Last) if !matches!(style, Style::SignInFront | Style::MicroFocusSep) => digits.push(sign),
        _ => digits.insert(0, sign),
    }
    Ok(digits)
}

/// What GnuCOBOL shows of a number which was computed: in 4 bytes, in 8 or in
/// as many digits as it needs, and without zeros at the end.
///
/// `digits`: for a function with a result of as many digits.
/// In the characters of the run unit.
pub fn display_computed(style: Style, number: &Exact, digits: Option<usize>) -> Vec<u8> {
    computed_in_ascii(style, number, digits).into_iter().map(charset::local).collect()
}

fn computed_in_ascii(style: Style, number: &Exact, digits: Option<usize>) -> Vec<u8> {
    if let Some(digits) = digits {
        return format!("{:0>digits$}", number.parts().0.to_string()).into_bytes();
    }
    let number = number.without_zeros();
    let (value, scale) = number.parts();
    let (is_negative, scale) = (value.is_negative(), scale.max(0) as usize);
    // Of the numbers in 4 bytes only 9 digits are shown. More are lost there
    // in cobc 3.2, which is taken for a mistake.
    let short = if style == Style::Readable { 9 } else { 10 };
    let (width, is_binary) = match (value.to_i32(), value.to_i64()) {
        (Some(_), _) if scale < 10 => (short, true),
        (_, Some(_)) if scale < 19 => (20, true),
        // It is not known without computing them, so there can be a zero before.
        _ => (scale.max((value.bits() as f64 * std::f64::consts::LOG10_2) as usize + 1), false),
    };
    let mut text = format!("{:0>width$}", value.magnitude().to_string()).into_bytes();
    if style == Style::Readable && scale > 0 {
        text.insert(text.len() - scale, b'.');
    }
    match is_negative {
        true if style == Style::Readable || is_binary => text.insert(0, b'-'),
        true => text.push(b'-'),
        false => {}
    }
    text
}

/// The same with a decimal point, and a sign if it can have one.
fn display(kind: &Kind, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
    let n = match kind {
        Kind::Number(n) => n,
        Kind::Floating(f) => return f.display(bytes).map(String::into_bytes),
        Kind::Bits(bits) => return Ok(bits.characters(bytes)),
        _ => return Ok(bytes.to_vec()),
    };
    let (digits, negative) = match n.repr {
        Repr::Zoned(_) => {
            let digits = n.characters(bytes)?;
            // What is not a number is shown as it is.
            if !digits.iter().all(u8::is_ascii_digit) {
                return Ok(bytes.to_vec());
            }
            (digits, n.get(bytes)?.is_negative())
        }
        _ => {
            let value = n.get(bytes)?.value;
            // Only those of the picture are shown, even if it has more: [GC] cut binaries (unused half byte left out).
            if n.repr == Repr::WholeBinary || n.repr == Repr::Binary && crate::number::unused_half_rule() == crate::UnusedHalf::LeftOut {
                (n.last_digits(bytes)?, value < 0)
            } else {
                let width = n.all_digits(bytes.len()) as usize;
                (format!("{:0width$}", value.unsigned_abs()).into_bytes(), value < 0)
            }
        }
    };
    let mut out = Vec::new();
    let sign = if negative { b'-' } else { b'+' };
    let at_end = n.repr == Repr::Zoned(SignPlace::Trailing);
    if n.signed && !at_end {
        out.push(sign);
    }
    if n.scale > 0 {
        let after = n.scale as usize;
        let zeros = after.saturating_sub(digits.len());
        out.extend(&digits[..digits.len().saturating_sub(after)]);
        out.push(b'.');
        out.extend(std::iter::repeat_n(b'0', zeros));
        out.extend(&digits[digits.len().saturating_sub(after)..]);
    } else {
        out.extend(&digits);
        out.extend(std::iter::repeat_n(b'0', n.scale.unsigned_abs() as usize));
    }
    if n.signed && at_end {
        out.push(sign);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: Kind = Kind::Number(Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: true, signs: Signs::Ascii });

    fn moved(kind: &Kind, size: usize, source: Source) -> Vec<u8> {
        let mut out = vec![b'?'; size];
        move_to(kind, &mut out, source).unwrap();
        out
    }

    #[test]
    fn moves() {
        assert_eq!(moved(&Kind::Text, 4, Source::Item(&N, b"01r")), b"012 ");
        assert_eq!(moved(&Kind::Text, 2, Source::Literal(Decimal::new(7, 0), 3)), b"00");
        assert_eq!(moved(&Kind::RightText, 5, Source::Text(b"AB")), b"   AB");
        assert_eq!(moved(&Kind::RightText, 5, Source::Text(b"ABCDEFG")), b"CDEFG");
        assert_eq!(moved(&N, 3, Source::Text(b"1234")), b"234");
        assert_eq!(moved(&Kind::Text, 5, Source::Figurative(&Figurative::All(b"AB".to_vec()))), b"ABABA");
    }

    /// [MF] HRLHLHEDBC0Y G1, G4: to an item of class NCHAR an alphanumeric item has its DBCS characters moved
    /// unchanged and its spaces made DBCS spaces (HRCDRHCDIR4J, NCHAR"2"); padded with DBCS spaces, cut on the
    /// right. Any other character of one byte, whose "equivalent double-byte character" no manual gives, and the
    /// first byte of a DBCS character alone are faults. NCHAR-EDITED puts in its B, / and 0 (HRLHLHEDBC0N).
    #[test]
    fn nchar_converting_move_hrlhlhedbc0y() {
        let (sjis, euc) = ([0x81, 0x40], [0xA1, 0xA1]);
        let nchar = |space, form, code| Kind::Dbcs(Some(space), form, Some(code));
        let to = nchar(sjis, DbcsForm::Left, NcharCode::ShiftJis);
        let x = Kind::Text;
        assert_eq!(moved(&to, 8, Source::Item(&x, b"\x93\xFA \x96\x7B")), b"\x93\xFA\x81\x40\x96\x7B\x81\x40");
        assert_eq!(moved(&to, 4, Source::Item(&x, b"\x93\xFA\x96\x7B\x82\xA0")), b"\x93\xFA\x96\x7B");
        // What is cut off is not converted.
        assert_eq!(moved(&to, 2, Source::Item(&x, b"  ab")), b"\x81\x40");
        let euc_to = nchar(euc, DbcsForm::Left, NcharCode::Euc);
        assert_eq!(moved(&euc_to, 6, Source::Item(&x, b"\xC6\xFC ")), b"\xC6\xFC\xA1\xA1\xA1\xA1");
        // NODBSPACE: the DBCS space is x"2020" (HRCDRHCDIR2J).
        assert_eq!(moved(&nchar(*b"  ", DbcsForm::Left, NcharCode::ShiftJis), 4, Source::Item(&x, b" ")), b"    ");
        let fault = |kind: &Kind, size: usize, bytes: &[u8]| move_to(kind, &mut vec![0; size], Source::Item(&Kind::Text, bytes)).unwrap_err();
        assert_eq!(fault(&to, 4, b"a"), Fault::NcharSingleByte(b'a'));
        // Half-width katakana of Shift JIS (one byte) and of EUC (x"8E" and a byte), and a character of three
        // bytes of EUC (x"8F"): none is a DBCS character, and each is told with its size.
        assert_eq!(fault(&to, 4, b"\xB1"), Fault::NcharSingleByte(0xB1));
        assert_eq!(fault(&euc_to, 4, b"\x8E\xB1"), Fault::NcharEucKatakana(0xB1));
        assert_eq!(fault(&euc_to, 4, b"\x8F\xB0\xA1"), Fault::NcharEucThreeBytes([0xB0, 0xA1]));
        assert_eq!(fault(&euc_to, 4, b"\x8E"), Fault::NcharHalfCharacter);
        assert_eq!(fault(&to, 4, b"\x93"), Fault::NcharHalfCharacter);
        assert_eq!(fault(&to, 4, b"\x93\x20"), Fault::NcharHalfCharacter);
        // The bytes of an NCHAR item and of a literal are moved unchanged.
        assert_eq!(moved(&to, 4, Source::Item(&to, b"\x93\xFA")), b"\x93\xFA\x81\x40");
        assert_eq!(moved(&to, 4, Source::Text(b"\x93\xFA")), b"\x93\xFA\x81\x40");
        // NCHAR-EDITED: N/N0 in Shift JIS has no "/" (its x"851E" is no DBCS character), so here NBN0.
        let edited = nchar(sjis, DbcsForm::Edited(vec![None, Some(sjis), None, Some([0x82, 0x4F])]), NcharCode::ShiftJis);
        assert_eq!(moved(&edited, 8, Source::Item(&x, b"\x93\xFA")), b"\x93\xFA\x81\x40\x81\x40\x82\x4F");
    }

    #[test]
    fn comparison() {
        let c = |a, b| compare(a, b, None).unwrap();
        assert_eq!(c(Source::Text(b"AB"), Source::Text(b"AB  ")), Ordering::Equal);
        assert_eq!(c(Source::Text(b"AB"), Source::Text(b"AB\0")), Ordering::Greater);
        assert_eq!(c(Source::Item(&N, b"01r"), Source::Text(b"012")), Ordering::Equal);
        assert_eq!(c(Source::Figurative(&Figurative::Space), Source::Item(&N, b"   ")), Ordering::Equal);
        assert_eq!(c(Source::Figurative(&Figurative::HighValue), Source::Text(b"zz")), Ordering::Greater);
    }

    #[test]
    fn displayed_without_a_point() {
        let show = |style, repr, signed, bytes: &[u8]| {
            let n = Number { repr, digits: 3, scale: 1, signed, signs: Signs::Ascii };
            String::from_utf8(display_as(style, &Kind::Number(n), bytes).unwrap()).unwrap()
        };
        use {Repr::*, SignPlace::*, Style::*};
        let all = |repr, signed, bytes: &[u8]| [show(AsStored, repr, signed, bytes), show(DigitsAndSign, repr, signed, bytes)];
        assert_eq!(all(Zoned(Last), false, b"123"), ["123", "123"]);
        assert_eq!(all(Zoned(Last), true, b"123"), ["12C", "123+"]);
        assert_eq!(all(Zoned(Last), true, b"12s"), ["12L", "123-"]);
        assert_eq!(all(Zoned(First), true, b"023"), ["{23", "+023"]);
        assert_eq!(all(Zoned(First), true, b"q23"), ["J23", "-123"]);
        assert_eq!(all(Zoned(Leading), true, b"-123"), ["-123", "-123"]);
        assert_eq!(all(Zoned(Trailing), true, b"123-"), ["123-", "123-"]);
        assert_eq!(all(Zoned(Last), true, b"AB0"), ["AB0", "AB0"]);
        assert_eq!(all(Packed, true, &[0x12, 0x3C]), ["123", "+123"]);
        assert_eq!(all(Packed, true, &[0x12, 0x0D]), ["12}", "-120"]);
        assert_eq!(all(Binary, true, &[0xFF, 0xFE]), ["00K", "-00002"]);
        assert_eq!(all(Binary, false, &[0, 2]), ["002", "00002"]);
        // From the table for DISPSIGN(SEP).
        let sep = |repr, signed, bytes: &[u8]| show(SignInFront, repr, signed, bytes);
        assert_eq!([sep(Binary, false, &[0, 111]), sep(Binary, true, &[0, 111]), sep(Binary, true, &[0xFF, 0x91])], ["111", "+111", "-111"]);
        assert_eq!([sep(Packed, true, &[0x22, 0x2C]), sep(Packed, true, &[0x22, 0x2D])], ["+222", "-222"]);
        assert_eq!([sep(Zoned(Last), false, b"333"), sep(Zoned(Last), true, b"333"), sep(Zoned(Last), true, b"33s")], ["333", "+333", "-333"]);
        assert_eq!([sep(Zoned(First), true, b"333"), sep(Zoned(First), true, b"s33"), sep(Zoned(Trailing), true, b"123-")], ["+333", "-333", "123-"]);
        // [MF] DISPSIGN of the dialects of the IBM mainframe (GUID-D16C5A95): COMPAT as DISPSIGN(COMPAT), SEP with the sign in
        // front; without a sign, and the digits of binary items, as Micro Focus without it.
        let of_mf = |repr, signed, bytes: &[u8]| [show(MicroFocus, repr, signed, bytes), show(MicroFocusCompat, repr, signed, bytes), show(MicroFocusSep, repr, signed, bytes)];
        assert_eq!(of_mf(Zoned(Last), false, b"123"), ["123", "123", "123"]);
        assert_eq!(of_mf(Zoned(Last), true, b"123"), ["123+", "12C", "+123"]);
        assert_eq!(of_mf(Zoned(Last), true, b"12s"), ["123-", "12L", "-123"]);
        assert_eq!(of_mf(Zoned(First), true, b"q23"), ["-123", "J23", "-123"]);
        assert_eq!(of_mf(Zoned(Leading), true, b"-123"), ["-123", "-123", "-123"]);
        assert_eq!(of_mf(Packed, true, &[0x12, 0x3C]), ["+123", "123", "+123"]);
        assert_eq!(of_mf(Packed, true, &[0x12, 0x3D]), ["-123", "12L", "-123"]);
        assert_eq!(of_mf(Binary, true, &[0xFF, 0xFE]), ["-002", "00K", "-002"]);
        assert_eq!(of_mf(Binary, true, &[0, 2]), ["+002", "002", "+002"]);
        // With directives and dialects of the mainframe without DISPSIGN: COMP-3 as COMPAT (KB 2315, UDT078), and at 3.0 an included sign as it is
        // stored (release notes of Visual COBOL 3.0, 2879364), the rest as MicroFocus.
        let without = |repr, signed, bytes: &[u8]| [show(MicroFocusComp3Compat, repr, signed, bytes), show(MicroFocusAsStored, repr, signed, bytes)];
        assert_eq!(without(Packed, true, &[0x12, 0x3D]), ["12L", "12L"]);
        assert_eq!(without(Packed, true, &[0x12, 0x3C]), ["123", "123"]);
        assert_eq!(without(Packed, false, &[0x12, 0x3F]), ["123", "123"]);
        assert_eq!(without(Zoned(Last), true, b"12s"), ["123-", "12s"]);
        assert_eq!(without(Zoned(First), true, b"q23"), ["-123", "q23"]);
        assert_eq!(without(Zoned(Trailing), true, b"123-"), ["123-", "123-"]);
        assert_eq!(without(Binary, true, &[0xFF, 0xFE]), ["-002", "-002"]);
    }

    /// NATIVE"EBCDIC" (HRCDRHCDIR4I, HRLHLHACHA01): a relation asks for the place of a byte only if it needs a direction, and the pages
    /// leave open which of the first two different bytes is first.
    #[test]
    fn relations_in_the_order_of_native_ebcdic_hrcdrhcdir4i() {
        let native = Collation::native_ebcdic();
        let of = |a: &'static [u8], b: &'static [u8], holds: fn(Ordering) -> bool| compare_for(Source::Text(a), Source::Text(b), Some(&native), holds);
        assert_eq!(of(b"1", b"A", Ordering::is_gt), Ok(Ordering::Greater));
        assert_eq!(of(b"A", b"A.", Ordering::is_lt), Ok(Ordering::Less));
        for holds in [Ordering::is_lt, Ordering::is_le, Ordering::is_ge, Ordering::is_gt] {
            assert_eq!(of(b"[", b"A", holds), Err(Fault::NoPlace { byte: b'[', against: b'A' }));
            assert_eq!(of(b"A", b"[", holds), Err(Fault::NoPlace { byte: b'[', against: b'A' }));
            assert!(of(b"1\x8A", b"A\x8B", holds).is_ok() && of(b"[", b"[", holds).is_ok());
        }
        assert!(of(b"[", b"A", Ordering::is_eq).is_ok_and(Ordering::is_ne) && of(b"[", b"A", Ordering::is_ne).is_ok());
        assert_eq!(compare(Source::Text(b"["), Source::Text(b"A"), Some(&native)), Ok(Ordering::Less));
        // DBSPACE"MIXED": equal by the page is not asked for, and else it is (HRCDRHCDIR2J).
        let spaces = Source::Text(b"\x81\x40");
        let mixed = |defined, holds: fn(Ordering) -> bool| compare_mixed(spaces, Source::Figurative(&Figurative::Space), Some(&native), Mixed { space: [0x81, 0x40], defined }, holds);
        assert_eq!(mixed(true, Ordering::is_eq), Ok(Ordering::Equal));
        assert_eq!(mixed(false, Ordering::is_eq), Err(Fault::MixedSpaces));
        assert_eq!(mixed(false, Ordering::is_ge), Err(Fault::NoPlace { byte: 0x81, against: b' ' }));
    }

    /// The table of "A range" in design/mf-native-ebcdic.md: a THRU is one question (HRLHLHPDF903, HRLHLHACHA01).
    #[test]
    fn a_range_is_one_question_hrlhlhpdf903() {
        let native = Collation::native_ebcdic();
        let half = |subject, bound, space| Half { subject: Source::Text(subject), bound: Source::Text(bound), space };
        let between = |subject: &'static [u8], low: &'static [u8], high: &'static [u8]| {
            may_be_between(half(subject, low, None), Some(half(subject, high, None)), Some(&native)).unwrap()
        };
        let cases: [(&[u8], &[u8], &[u8], bool); 10] = [
            (b"9", b"[", b"5", false),
            (b"a", b"A", b"[", false),
            (b"[", b"9", b"A", false),
            (b"A", b"[", b"[", false),
            (b"AA", b"[A", b"[B", false),
            (b"[", b"A", b"9", true),
            (b"1", b"[", b"5", true),
            (b"[", b"[", b"9", true),
            (b"B", b"A", b"9", true),
            (b"a", b"A", b"9", false),
        ];
        for (subject, low, high, may) in cases {
            assert_eq!(between(subject, low, high), may, "{subject:?} {low:?} {high:?}");
        }
        // The lower end alone.
        let from = |subject, low| may_be_between(half(subject, low, None), None, Some(&native));
        assert_eq!([from(b"a", b"A"), from(b"[", b"A"), from(b"1", b"A")], [Ok(false), Ok(true), Ok(true)]);
        // DBCS spaces against SPACE are neither less nor greater for certain (HRCDRHCDIR2J).
        let space = Some([0x81, 0x40]);
        let spaces = Half { subject: Source::Text(b"\x81\x40"), bound: Source::Figurative(&Figurative::Space), space };
        assert_eq!(may_be_between(spaces, Some(spaces), Some(&native)), Ok(true));
        // Which end has the fault.
        let n = Kind::Number(Number { repr: Repr::Packed, digits: 3, scale: 0, signed: true, signs: Signs::Ascii });
        let wrong = Half { subject: Source::Item(&n, b"AA"), bound: Source::Text(b"1"), space: None };
        assert_eq!(may_be_between(wrong, None, Some(&native)), Err((Fault::NotNumeric, false)));
        assert_eq!(may_be_between(half(b"1", b"1", None), Some(wrong), Some(&native)), Err((Fault::NotNumeric, true)));
    }

    /// DBSPACE"MIXED" (HRCDRHCDIR2J): PIC G or N is equal to SPACE if each pair of bytes is a DBCS space or two spaces
    /// of one byte; an alphanumeric item if it has both kinds of space, the DBCS ones anywhere but within it; of two
    /// of different lengths the rest of the longer is compared with SPACE so. Where these rules make them equal and
    /// the general rule does not, a comparison which the page does not define is a fault.
    #[test]
    fn mixed_spaces_hrcdrhcdir2j() {
        const SJIS: [u8; 2] = [0x81, 0x40];
        let defined = Mixed { space: SJIS, defined: true };
        let undefined = Mixed { space: SJIS, defined: false };
        let space = Figurative::Space;
        let dbcs = Kind::Dbcs(Some(SJIS), DbcsForm::Left, None);
        let text = |t: &'static [u8]| Source::Item(&Kind::Text, t);
        let equal = |a: Source, b: Source| compare_mixed(a, b, None, defined, Ordering::is_eq).map(|o| o.is_eq());
        // PIC G and N: by pairs of bytes.
        assert_eq!(equal(Source::Item(&dbcs, b"\x81\x40  \x81\x40"), Source::Figurative(&space)), Ok(true));
        assert_eq!(equal(Source::Figurative(&space), Source::Item(&dbcs, b"  \x81\x40")), Ok(true));
        assert_eq!(equal(Source::Item(&dbcs, b" \x81\x40 "), Source::Figurative(&space)), Ok(false));
        assert_eq!(equal(Source::Item(&dbcs, b"\x93\xFA\x81\x40"), Source::Figurative(&space)), Ok(false));
        // Alphanumeric: the DBCS spaces anywhere, but within the item.
        assert_eq!(equal(text(b" \x81\x40  \x81\x40"), Source::Figurative(&space)), Ok(true));
        assert_eq!(equal(text(b"   \x81"), Source::Figurative(&space)), Ok(false));
        assert_eq!(equal(text(b"\x40\x81  "), Source::Figurative(&space)), Ok(false));
        assert_eq!(equal(text(b" a "), Source::Figurative(&space)), Ok(false));
        // Different lengths: no difference within the shorter, and the rest of the longer is SPACE by the rules.
        assert_eq!(equal(text(b"ab"), text(b"ab \x81\x40")), Ok(true));
        assert_eq!(equal(text(b"ab\x81\x40 "), text(b"ab")), Ok(true));
        assert_eq!(equal(text(b"ab"), text(b"ac \x81\x40")), Ok(false));
        assert_eq!(equal(Source::Item(&dbcs, b"\x93\xFA"), Source::Item(&dbcs, b"\x93\xFA  \x81\x40")), Ok(true));
        // Where the general rule makes them equal, so do these.
        assert_eq!(equal(text(b"ab  "), text(b"ab")), Ok(true));
        assert_eq!(compare_mixed(text(b"ab"), text(b"ab  "), None, undefined, Ordering::is_eq), Ok(Ordering::Equal));
        // Not equal by both: the general order.
        assert_eq!(compare_mixed(text(b"ab"), text(b"ac"), None, defined, Ordering::is_lt), Ok(Ordering::Less));
        // Of a comparison which the page does not define, a different result is refused, the same is not.
        assert_eq!(compare_mixed(text(b"\x81\x40"), Source::Figurative(&space), None, undefined, Ordering::is_gt), Err(Fault::MixedSpaces));
        assert_eq!(compare_mixed(text(b"a"), Source::Figurative(&space), None, undefined, Ordering::is_gt), Ok(Ordering::Greater));
        assert_eq!(compare_mixed(Source::Text(b"ab"), text(b"ab\x81\x40"), None, undefined, Ordering::is_eq), Err(Fault::MixedSpaces));
        // Where the relation holds of the order as of equal ones, it is not refused: X >= SPACE, X <= SPACE.
        let mixed_x: &[u8] = b" \x81\x40 \x81\x40";
        assert_eq!(compare_mixed(text(b" \x81\x40 \x81\x40"), Source::Figurative(&space), None, undefined, Ordering::is_ge), Ok(Ordering::Greater));
        assert_eq!(compare_mixed(Source::Figurative(&space), Source::Item(&Kind::Text, mixed_x), None, undefined, Ordering::is_le), Ok(Ordering::Less));
        assert_eq!(compare_mixed(Source::Figurative(&space), Source::Item(&Kind::Text, mixed_x), None, undefined, Ordering::is_ge), Err(Fault::MixedSpaces));
        for (code, holds) in [(0, false), (1, false), (2, false), (3, true), (4, true), (5, true)] {
            assert_eq!(relation_holds(code, Ordering::Greater), holds, "{code}");
        }
        // An odd group against PIC G or N: the general rule pads the group with half a DBCS space, which it refuses,
        // with or without MIXED; the rules of MIXED add nothing to that.
        let group = text(b"\x93\xFA ");
        assert_eq!(compare(Source::Item(&dbcs, b"\x93\xFA  "), group, None), Err(Fault::DbcsHalfSpace));
        assert_eq!(compare_mixed(Source::Item(&dbcs, b"\x93\xFA  "), group, None, defined, Ordering::is_eq), Err(Fault::DbcsHalfSpace));
        assert_eq!(mixed_equal(Source::Item(&dbcs, b"\x93\xFA  "), group, None, SJIS), Ok(false));
        // Other figurative constants and numbers are not of the page.
        assert_eq!(mixed_equal(text(b"\x81\x40"), Source::Figurative(&Figurative::Zero), None, SJIS), Ok(false));
        assert_eq!(mixed_equal(Source::Item(&N, b"\x81\x40 "), Source::Figurative(&space), None, SJIS), Ok(false));
        assert!(Fault::MixedSpaces.to_string().contains("HRCDRHCDIR2J"));
    }

    #[test]
    fn displayed() {
        let show = |digits, scale, signed, bytes: &[u8]| {
            let n = Number { repr: Repr::Zoned(SignPlace::Last), digits, scale, signed, signs: Signs::Ascii };
            String::from_utf8(display(&Kind::Number(n), bytes).unwrap()).unwrap()
        };
        assert_eq!(show(5, 2, true, b"0015p"), "-001.50");
        assert_eq!(show(3, -2, false, b"123"), "12300");
        assert_eq!(show(2, 4, false, b"12"), ".0012");
        assert_eq!(show(2, 2, false, b"12"), ".12");
    }
}

/// Of a MOVE of characters to an item which starts within the source, after its start: how far after
/// it, for `Program::byte_moves` of cobaltite-ir. `None` if it does not, or if they are not both
/// alphanumeric items or groups.
pub fn forward_overlap(source_kind: &Kind, source: std::ops::Range<usize>, target_kind: &Kind, target: usize) -> Option<usize> {
    let is_characters = |k: &Kind| matches!(k, Kind::Text | Kind::RightText);
    (is_characters(source_kind) && is_characters(target_kind) && source.start < target && target < source.end).then(|| target - source.start)
}

/// Such a MOVE with BYTE-MODE-MOVE of Micro Focus, which moves one byte after the other
/// (HRCDRHCDIR8G): what was moved is moved again, so each byte is that of the source `distance`
/// bytes before. `Err` with the reason to end the program where it is not known what it does:
/// without BYTE-MODE-MOVE, and to a justified item.
pub fn move_overlapping(by_bytes: bool, source: &[u8], distance: usize, target_kind: &Kind, target: &mut [u8], name: &str) -> Result<(), String> {
    if !by_bytes {
        return Err(format!(
            "not supported: a MOVE from {name} to an item which starts within it, without BYTE-MODE-MOVE, with which several bytes are moved at once, how many depends on the system"
        ));
    }
    if !matches!(target_kind, Kind::Text) {
        return Err(format!("not supported: a MOVE from {name} to a justified item which starts within it, as it is not known in which order BYTE-MODE-MOVE moves its bytes"));
    }
    let n = source.len().min(target.len());
    for (i, byte) in target[..n].iter_mut().enumerate() {
        *byte = source[i % distance];
    }
    target[n..].fill(charset::local(b' '));
    Ok(())
}

/// Why a MOVE ends the program which has more targets after one which started within the source,
/// see [`move_overlapping`].
pub fn moved_over(name: &str) -> String {
    format!("not supported: a MOVE from {name} to more items after one which starts within it, as it is not known whether they get what it was or what it is then")
}

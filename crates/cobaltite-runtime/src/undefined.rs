//! Bytes of record areas which READ left undefined, items which ACCEPT ... FROM ENVIRONMENT of
//! Micro Focus left undefined, and bytes of a record area with HOSTFD which nothing has filled since
//! OPEN (HRCDRHCDIR8S) or which are after a shorter record (HRLHLHPDFB02), as the interpreter and compiled programs keep them;
//! `cobaltite_ir::undefined` has the rules. Kept with them: a RELATIVE KEY of which no page tells what
//! it has, after READ NEXT or PREVIOUS came to a locked record (UFI037).

use std::ops::Range;

use cobaltite_rules::unspecified::{registry, Policy};

use crate::statements::integer_of;
use crate::Kind;

/// What left bytes undefined.
#[derive(Clone, Debug)]
enum Cause {
    /// READ of the file of this name.
    Read(String),
    /// ACCEPT ... FROM ENVIRONMENT, without the variable.
    Accept,
    /// [MF] HOSTFD: nothing has filled them since the file of this name was opened (HRCDRHCDIR8S).
    Opened(String),
    /// [MF] The RELATIVE KEY of the file of this name, whose READ NEXT or PREVIOUS came to a locked record with
    /// another number (9/068): whether it has that number no page tells (HRLHLHPDFB03).
    Locked(String),
    /// JSON PARSE left JSON-STATUS with a value which no page tells, or [MF] RETURN-CODE after a function of the user is not told
    /// ([`Marks::code_of_function`]): the refusal of its use.
    Untold(String),
    /// [MF] HOSTFD: they are after the record which READ of the file of this name gave (HRLHLHPDFB02): UFI041.
    Rest(String),
    /// [MF] A routine of the library left what no page tells: the point of the registry, and the place of its refusal. `is_failure`:
    /// it is a status which is not 0, so that a comparison with 0 is known (HRCLRHCALL7J).
    Point { code: &'static str, place: String, is_failure: bool },
    /// READ or ACCEPT ... FROM ENVIRONMENT left them, and INITIALIZE of the item of this name passed over them: their use goes on, and is told ([`passed_text`]).
    Passed(String),
    /// [MF] LOCAL-STORAGE without a VALUE, since this activation (HRLHLHCPRO01U052).
    Unset,
}

/// The ID of that warning (`cobaltite_semantics::ids::RUN_UNDEFINED_BYTES`).
pub const UNDEFINED_BYTES: &str = "run.data.undefined-bytes";

/// Ranges of addresses, each with what left it undefined.
#[derive(Default)]
pub struct Marks {
    marks: Vec<(Range<usize>, Cause)>,
    /// [MF] LOCAL-STORAGE without a value in its activation, in the order of the addresses, none next to another.
    unset: std::cell::RefCell<Vec<Range<usize>>>,
}

/// Takes these bytes out of ranges in order. Whether one was there.
fn take_from(all: &mut Vec<Range<usize>>, range: &Range<usize>) -> bool {
    let mut i = all.partition_point(|u| u.end <= range.start);
    let mut found = false;
    while let Some(u) = all.get_mut(i).filter(|u| u.start < range.end) {
        found = true;
        match (u.start < range.start, range.end < u.end) {
            (false, false) => {
                all.remove(i);
            }
            (true, false) => {
                u.end = range.start;
                i += 1;
            }
            (false, true) => {
                u.start = range.end;
                break;
            }
            (true, true) => {
                let rest = range.end..std::mem::replace(&mut u.end, range.start);
                all.insert(i + 1, rest);
                break;
            }
        }
    }
    found
}

/// [MF] What is told where `name` is used with bytes of LOCAL-STORAGE which nothing has given a value.
pub fn unset_text(name: &str) -> String {
    format!("{name} is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md)")
}

impl Marks {
    /// [MF] An activation begins, whose storage is at `base`: these bytes of its LOCAL-STORAGE have no value.
    pub fn mark_unset(&mut self, base: usize, ranges: impl Iterator<Item = Range<usize>>) {
        let all = self.unset.get_mut();
        let mut at = usize::MAX;
        for r in ranges {
            let r = base + r.start..base + r.end;
            if all.get(all.partition_point(|u| u.end <= r.start)).is_some_and(|u| u.start < r.end) {
                take_from(all, &r);
                at = usize::MAX;
            }
            if at == usize::MAX {
                at = all.partition_point(|u| u.start < r.start);
            }
            all.insert(at, r);
            at += 1;
        }
    }

    /// [MF] Whether one of these bytes has no value in its activation.
    pub fn is_unset(&self, range: &Range<usize>) -> bool {
        let all = self.unset.borrow();
        let i = all.partition_point(|u| u.end <= range.start);
        all.get(i).is_some_and(|u| u.start < range.end)
    }

    /// [MF] These bytes have a value, or it was told that they have none: it is told once in an activation. Whether one had none.
    fn is_set(&self, range: &Range<usize>) -> bool {
        take_from(&mut self.unset.borrow_mut(), range)
    }

    /// [MF] A CALL passes these bytes BY REFERENCE, which is no use of them.
    pub fn passed_on(&mut self, range: Range<usize>) {
        self.is_set(&range);
    }

    /// Whether there is no mark but those of LOCAL-STORAGE.
    pub fn has_only_unset(&self) -> bool {
        self.marks.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.marks.is_empty() && self.unset.borrow().is_empty()
    }

    /// All are forgotten.
    pub fn clear(&mut self) {
        self.marks.clear();
        self.unset.get_mut().clear();
    }

    pub fn mark(&mut self, range: Range<usize>, file: &str) {
        if !range.is_empty() {
            self.marks.push((range, Cause::Read(file.to_string())));
        }
    }

    /// The item of ACCEPT ... FROM ENVIRONMENT, whose variable is not there.
    pub fn mark_accepted(&mut self, range: Range<usize>) {
        if !range.is_empty() {
            self.defines(range.clone());
            self.marks.push((range, Cause::Accept));
        }
    }

    /// JSON-STATUS after JSON PARSE, whose value no page tells: its use ends the program with `text`.
    pub fn mark_untold(&mut self, range: Range<usize>, text: &str) {
        if !range.is_empty() {
            self.defines(range.clone());
            self.marks.push((range, Cause::Untold(text.to_string())));
        }
    }

    /// [MF] What a routine of the library left there is the point `code`: its use is decided by the policy of the program which uses
    /// it, and with `is_failure` a comparison with 0 is none.
    pub fn mark_point(&mut self, range: Range<usize>, code: &'static str, place: &str, is_failure: bool) {
        if !range.is_empty() {
            self.defines(range.clone());
            self.marks.push((range, Cause::Point { code, place: place.to_string(), is_failure }));
        }
    }

    /// [MF] The number at `from` went to `to` as a whole, as the RETURN-CODE of a program which comes back: what no page tells of
    /// it stays with it.
    pub fn pass(&mut self, from: Range<usize>, to: Range<usize>) {
        if self.marks.is_empty() {
            return;
        }
        let is_there = |r: &Range<usize>| r.start < from.end && from.start < r.end;
        let causes: Vec<Cause> = self.marks.iter().filter(|(r, c)| matches!(c, Cause::Point { .. } | Cause::Untold(_)) && is_there(r)).map(|(_, c)| c.clone()).collect();
        self.defines(to.clone());
        self.marks.extend(causes.into_iter().map(|c| (to.clone(), c)));
    }

    /// [MF] A function of the user came back, whose register RETURN-CODE got a code from what it called: no page tells whether that is then the
    /// RETURN-CODE of the unit which refers to it too (MUF-079). With the same number in both there is no difference; else each look at the
    /// register of that unit, `caller`, ends the run until it gets a value. A status which is not told is another number than any.
    pub fn code_of_function(&mut self, function: &Register, caller: &Register) -> Result<(), String> {
        let number = |r: &Register| -> Result<Option<i128>, String> {
            if self.first(&r.at).is_some() { Ok(None) } else { integer_of(r.kind, r.bytes, "RETURN-CODE").map(Some) }
        };
        let (given, own) = (number(function)?, number(caller)?);
        if given.is_none() || given != own {
            self.mark_untold(caller.at.clone(), &code_text(function.unit, given, caller.unit, own));
        }
        Ok(())
    }

    /// [MF] HOSTFD: the file of `file` was opened: nothing has filled its record area since.
    pub fn opened(&mut self, range: Range<usize>, file: &str) {
        if !range.is_empty() {
            self.defines(range.clone());
            self.marks.push((range, Cause::Opened(file.to_string())));
        }
    }

    /// [MF] READ NEXT or PREVIOUS of the relative file `file` came to a locked record, and its RELATIVE KEY, which is
    /// there, has another number than that record: what it has is not known until something is put there (UFI037).
    pub fn locked(&mut self, range: Range<usize>, file: &str) {
        if !range.is_empty() {
            self.defines(range.clone());
            self.marks.push((range, Cause::Locked(file.to_string())));
        }
    }

    /// [MF] HOSTFD: READ of `file` gave a record which ends before `range`, the rest of its record area.
    pub fn mark_rest(&mut self, range: Range<usize>, file: &str) {
        if !range.is_empty() {
            self.marks.push((range, Cause::Rest(file.to_string())));
        }
    }

    /// INITIALIZE of `item`, which is at `range`, before it fills its pieces: what READ of a shorter record or ACCEPT ... FROM ENVIRONMENT left undefined there
    /// can be used from then on, and that is told. Each piece then takes the marks of its bytes away, so this stays on what INITIALIZE passes over.
    /// The marks of HOSTFD are points which refuse, and stay.
    pub fn pass_over(&mut self, range: Range<usize>, item: &str) {
        if self.marks.is_empty() {
            return;
        }
        let is_it = |(r, c): &(Range<usize>, Cause)| r.start < range.end && range.start < r.end && matches!(c, Cause::Read(_) | Cause::Accept);
        let (of_it, mut rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.marks).into_iter().partition(is_it);
        for (r, cause) in of_it {
            for outside in [r.start..range.start, range.end..r.end] {
                if !outside.is_empty() {
                    rest.push((outside, cause.clone()));
                }
            }
            rest.push((r.start.max(range.start)..r.end.min(range.end), Cause::Passed(item.to_string())));
        }
        self.marks = rest;
    }

    /// [MF] HOSTFD: the file of `file` was closed: the marks of what nothing had filled since it was
    /// opened are gone.
    pub fn forget_opened(&mut self, file: &str) {
        self.marks.retain(|(_, cause)| !matches!(cause, Cause::Opened(name) | Cause::Rest(name) if name.as_str() == file));
    }

    /// What is put there is not undefined any more.
    pub fn defines(&mut self, range: Range<usize>) {
        take_from(self.unset.get_mut(), &range);
        if self.marks.is_empty() {
            return;
        }
        if !self.marks.iter().any(|(r, _)| r.start < range.end && range.start < r.end) {
            return;
        }
        let mut rest = Vec::new();
        for (r, cause) in std::mem::take(&mut self.marks) {
            let (before, after) = (r.start..range.start.min(r.end), range.end.max(r.start)..r.end);
            if !before.is_empty() {
                rest.push((before, cause.clone()));
            }
            if !after.is_empty() {
                rest.push((after, cause));
            }
        }
        self.marks = rest;
    }

    /// A statement read its receiver at `start`, where `was` was, and put `now` there. It stored only what it changed: a byte which is as it was
    /// is still what was left there. So INSPECT, a routine of the library and the MQI do not make bytes defined to which they give nothing: a use
    /// before does not mean that there is no mark, as it can be one which is only told ([`Marks::check`]).
    pub fn put_back(&mut self, start: usize, was: &[u8], now: &[u8]) {
        if self.is_empty() {
            return;
        }
        let mut at = 0;
        for same in was.iter().zip(now).map(|(a, b)| a == b).collect::<Vec<_>>().chunk_by(|a, b| a == b) {
            if !same[0] {
                self.defines(start + at..start + at + same.len());
            }
            at += same.len();
        }
    }

    /// SORT put the occurrences of the table at `start`, each `stride` long, in another order: `from` has where each of them was. The marks go with
    /// their bytes.
    pub fn reorder(&mut self, start: usize, stride: usize, from: &[usize]) {
        let place = |i: usize| start + i * stride..start + (i + 1) * stride;
        if !self.has_any(&(start..place(from.len()).start)) {
            return;
        }
        let kept: Vec<Taken> = from.iter().map(|&i| self.kept(&place(i))).collect();
        self.defines(start..place(from.len()).start);
        for (i, taken) in kept.iter().enumerate() {
            self.carry(taken, place(i), false);
        }
    }

    /// Whether a byte of `range` has a mark, also one which INITIALIZE passed over.
    pub fn has_any(&self, range: &Range<usize>) -> bool {
        self.is_unset(range) || self.marks.iter().any(|(r, _)| r.start < range.end && range.start < r.end)
    }

    /// The marks of the bytes of `range`, the sending item `name`, from its start, which a MOVE of
    /// them [`Marks::carry`]s. Those which ACCEPT ... FROM ENVIRONMENT of Micro Focus left are not
    /// carried: HRLHLHPDF801 tells only that the item is undefined, so its use by the MOVE is the
    /// error, as before.
    pub fn take(&self, range: Range<usize>, name: &str) -> Result<Taken, String> {
        if self.marks.iter().any(|(r, cause)| matches!(cause, Cause::Accept) && r.start < range.end && range.start < r.end) {
            return Err(accepted_text(name));
        }
        // `is_set` tells for the sender and takes its `unset` out BEFORE `kept`, so `kept` has no Cause::Unset here and
        // `carry` does not give the receiver a mark of LOCAL-STORAGE without a VALUE: the MOVE stores into the receiver.
        if self.is_set(&range) {
            cobaltite_rules::unspecified::tell(UNDEFINED_BYTES, unset_text(name));
        }
        let kept = self.kept(&range);
        Ok(kept)
    }

    /// The marks of these bytes, from their start, with those of ACCEPT ... FROM ENVIRONMENT: for what keeps the bytes and gives them back
    /// ([`crate::performs::KeptMarks`]), which is no use of them.
    pub fn kept(&self, range: &Range<usize>) -> Taken {
        let unset = self.unset.borrow();
        let unset = unset.iter().filter(|r| r.start < range.end && range.start < r.end).map(|r| (r.start.max(range.start) - range.start..r.end.min(range.end) - range.start, Cause::Unset));
        let marks = (self.marks.iter())
            .filter(|(r, _)| r.start < range.end && range.start < r.end)
            .map(|(r, cause)| (r.start.max(range.start) - range.start..r.end.min(range.end) - range.start, cause.clone()))
            .chain(unset)
            .collect();
        Taken { len: range.len(), marks }
    }

    /// The bytes [`Marks::take`] took were moved to `to`, which is defined already, as characters:
    /// from the left and truncated or padded on the right, or `justified` from the right and
    /// truncated or padded on the left ("Alignment rules", p. 174, and "JUSTIFIED clause", p. 198
    /// of the Language Reference of 6.4). Each byte which came from a marked one is marked.
    pub fn carry(&mut self, taken: &Taken, to: Range<usize>, justified: bool) {
        let shift = if justified { to.len() as isize - taken.len as isize } else { 0 };
        for (r, cause) in &taken.marks {
            let start = (r.start as isize + shift).max(0) as usize;
            let end = (r.end as isize + shift).clamp(0, to.len() as isize) as usize;
            if start < end && matches!(cause, Cause::Unset) {
                self.is_set(&(to.start + start..to.start + end));
                self.mark_unset(to.start, std::iter::once(start..end));
            } else if start < end {
                self.marks.push((to.start + start..to.start + end, cause.clone()));
            }
        }
    }

    /// Where the first byte of `range` is, from its start, which has a mark, whatever a level says of it; not one which INITIALIZE passed over.
    pub fn first(&self, range: &Range<usize>) -> Option<usize> {
        let there = self.marks.iter().filter(|(r, c)| r.start < range.end && range.start < r.end && !matches!(c, Cause::Passed(_) | Cause::Unset));
        there.map(|(r, _)| r.start.max(range.start) - range.start).min()
    }

    /// The file whose READ left some of these bytes undefined.
    pub fn left_by_read(&self, range: &Range<usize>) -> Option<&str> {
        self.marks.iter().filter(|(r, _)| r.start < range.end && range.start < r.end).find_map(|(_, cause)| match cause {
            Cause::Read(file) => Some(file.as_str()),
            _ => None,
        })
    }

    /// The bytes of `name` are used: the message if some of them are undefined. For a mark of HOSTFD
    /// the point UFI040 (nothing filled since OPEN, HRCDRHCDIR8S) or UFI041 (the rest after a shorter record,
    /// HRLHLHPDFB02) is asked with `policy`, and for one of a RELATIVE KEY after a locked record UFI037 (HRLHLHPDFB03).
    pub fn check(&self, range: Range<usize>, name: &str, policy: &Policy) -> Result<(), String> {
        self.check_as(range, name, policy, false)
    }

    /// The same; `with_zero`: they are only compared with 0, for which a status whose number is not told is enough.
    pub fn check_as(&self, range: Range<usize>, name: &str, policy: &Policy, with_zero: bool) -> Result<(), String> {
        self.check_causes(range, name, policy, with_zero, true)
    }

    /// The same for a place which a statement fills: a mark of LOCAL-STORAGE without a VALUE in it is no use of the place
    /// (STRING INTO writes part of it and leaves the rest; UNSTRING fills its receivers). Other marks are asked as by [`Marks::check`].
    pub fn check_without_unset(&self, range: Range<usize>, name: &str, policy: &Policy) -> Result<(), String> {
        self.check_causes(range, name, policy, false, false)
    }

    fn check_causes(&self, range: Range<usize>, name: &str, policy: &Policy, with_zero: bool, with_unset: bool) -> Result<(), String> {
        let mut passed = None;
        for (r, cause) in &self.marks {
            if r.start >= range.end || range.start >= r.end {
                continue;
            }
            match cause {
                Cause::Read(file) => return Err(text(name, file)),
                Cause::Accept => return Err(accepted_text(name)),
                Cause::Untold(text) => return Err(text.clone()),
                Cause::Passed(item) => passed = Some(item),
                Cause::Unset => {}
                Cause::Point { is_failure: true, .. } if with_zero => {}
                Cause::Point { code, place, .. } => registry().decide(code, policy).noted().map(|_| ()).map_err(|r| r.with(place))?,
                Cause::Opened(file) => {
                    if let Err(r) = registry().decide("UFI040", policy).noted() {
                        return Err(r.with(&opened_text(name, file)));
                    }
                }
                Cause::Locked(file) => {
                    if let Err(r) = registry().decide("UFI037", policy).noted() {
                        return Err(r.with(&locked_text(name, file)));
                    }
                }
                Cause::Rest(file) => {
                    if let Err(r) = registry().decide("UFI041", policy).noted() {
                        return Err(r.with(&rest_text(name, file)));
                    }
                }
            }
        }
        // Once for the look, and only where nothing stops the run.
        if with_unset && self.is_set(&range) {
            cobaltite_rules::unspecified::tell(UNDEFINED_BYTES, unset_text(name));
        }
        if let Some(item) = passed {
            cobaltite_rules::unspecified::tell(UNDEFINED_BYTES, passed_text(name, item));
        }
        Ok(())
    }
}

/// [MF] The register RETURN-CODE of a unit, for [`Marks::code_of_function`].
pub struct Register<'a> {
    /// The name of the unit.
    pub unit: &'a str,
    pub at: Range<usize>,
    pub kind: &'a Kind,
    pub bytes: &'a [u8],
}

/// Why a look at RETURN-CODE behind a reference to a function ends the run. `None` for a status which is not told.
fn code_text(function: &str, given: Option<i128>, caller: &str, own: Option<i128>) -> String {
    let number = |n: Option<i128>| n.map_or_else(|| "one which is not told".to_string(), |n| n.to_string());
    format!(
        "not supported yet: RETURN-CODE is used after the function {function}, which has the RETURN-CODE {} of a program which it called, while {caller} has {}; give the CALL in {function} the phrase GIVING with an item, which takes the number",
        number(given),
        number(own)
    )
}

/// The marks of the bytes which a MOVE takes, see [`Marks::take`].
#[derive(Clone, Debug, Default)]
pub struct Taken {
    len: usize,
    marks: Vec<(Range<usize>, Cause)>,
}

impl Taken {
    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }
}

/// What is told where `name` is used with bytes which INITIALIZE of `item` passed over: a MOVE can have taken them there.
pub fn passed_text(name: &str, item: &str) -> String {
    format!("{name} is used, with bytes which INITIALIZE of {item} left as they were, without a value, as those of FILLER, of an index data item or a pointer, or of an item which REPLACING does not name: READ of a shorter record or ACCEPT ... FROM ENVIRONMENT without the variable left these bytes undefined (docs/using/other-results.md)")
}

/// Why a program ends which uses undefined bytes.
pub fn text(name: &str, file: &str) -> String {
    left_undefined(&format!("{name} is used"), file)
}

/// Why a CALL ends the program whose argument `name` is shorter than the parameter `parameter` of `called`, which reaches undefined bytes after it.
pub fn text_behind(name: &str, called: &str, parameter: &str, file: &str) -> String {
    left_undefined(&format!("what is after {name} in its record is used by {called}, whose parameter {parameter} is longer"), file)
}

/// The same where something else than a program answers the CALL of `called`: how much it uses is not known.
pub fn text_answered(name: &str, called: &str, file: &str) -> String {
    left_undefined(&format!("what is after {name} in its record can be used by {called}, which is no program of the run"), file)
}

fn left_undefined(used: &str, file: &str) -> String {
    format!(
        "{used}, but READ left it undefined, as the record of {file} was shorter (\"READ statement notes\" in the Language Reference of 6.4; no IBM manual from OS/VS COBOL of 1983 to Enterprise COBOL 6.4 tells what these bytes hold, see docs/evidence/README.md#ibm-rest-of-area)"
    )
}

/// Why a program ends which uses the item of ACCEPT ... FROM ENVIRONMENT of Micro Focus when the
/// variable was not there.
pub fn accepted_text(name: &str) -> String {
    format!("{name} is used, but ACCEPT ... FROM ENVIRONMENT left it undefined, as the environment variable was not there (HRLHLHPDF801)")
}

/// The place of UFI040, before the text of the point: bytes of `name` used which nothing has filled
/// since the file `file` was opened with HOSTFD (HRCDRHCDIR8S).
pub fn opened_text(name: &str, file: &str) -> String {
    format!("not supported: {name} is used, but nothing has filled it since the file {file} was opened (HOSTFD, HRCDRHCDIR8S)")
}

/// The place of UFI037, before the text of the point: `name` is used, which is or has the RELATIVE KEY of the file
/// `file` after READ NEXT or PREVIOUS of it came to a locked record with another number (HRLHLHPDFB03).
pub fn locked_text(name: &str, file: &str) -> String {
    format!("not supported: {name} is used, but READ NEXT or PREVIOUS of the file {file} came to a locked record (9/068), and no page tells whether its RELATIVE KEY has the number of that record")
}

/// The place of UFI041, before the text of the point: bytes of `name` used which are after the record which READ of
/// `file`, a file with HOSTFD, gave (HRLHLHPDFB02).
pub fn rest_text(name: &str, file: &str) -> String {
    format!("not supported: {name} is used, but READ left it undefined, as the record of {file} was shorter (HOSTFD, HRLHLHPDFB02)")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// UFI037 (HRLHLHPDFB03): the RELATIVE KEY after a locked record is refused where it is used; a
    /// value put there takes the mark away; with `unguaranteed` its use is accepted.
    #[test]
    fn relative_key_after_a_locked_record_ufi037_hrlhlhpdfb03() {
        let refused = |m: &Marks, r: Range<usize>| m.check(r, "GN", &Policy::default()).err();
        let mut m = Marks::default();
        m.locked(10..14, "G");
        m.locked(10..14, "G");
        assert_eq!(m.marks.len(), 1);
        let text = refused(&m, 13..15).expect("a part of it is used");
        assert!(text.starts_with(&locked_text("GN", "G")) && text.contains("UFI037"), "{text}");
        assert_eq!(refused(&m, 14..18), None);
        let mut policy = Policy::default();
        assert!(policy.set("UFI037", "unguaranteed").is_ok());
        assert_eq!(m.check(10..14, "GN", &policy).err(), None);
        m.defines(10..14);
        assert_eq!(refused(&m, 8..16), None);
    }

    /// Marks go where the bytes go: from the left, truncated or padded on the right ("Alignment
    /// rules", p. 174 of the Language Reference of 6.4), or JUSTIFIED from the right ("JUSTIFIED
    /// clause", p. 198).
    #[test]
    fn carried_marks() {
        let mut m = Marks::default();
        m.mark(13..16, "F");
        let taken = m.take(10..16, "R").unwrap();
        let at = |m: &Marks, i: usize| m.check(i..i + 1, "X", &Policy::default()).is_err();
        let mut left = Marks::default();
        left.carry(&taken, 100..104, false);
        assert_eq!((100..104).map(|i| at(&left, i)).collect::<Vec<_>>(), [false, false, false, true]);
        let mut right = Marks::default();
        right.carry(&taken, 200..204, true);
        assert_eq!((200..204).map(|i| at(&right, i)).collect::<Vec<_>>(), [false, true, true, true]);
        let mut padded = Marks::default();
        padded.carry(&taken, 300..308, true);
        assert_eq!((300..308).map(|i| at(&padded, i)).collect::<Vec<_>>(), [false, false, false, false, false, true, true, true]);
        let mut wide = Marks::default();
        wide.carry(&taken, 400..408, false);
        assert_eq!((400..408).map(|i| at(&wide, i)).collect::<Vec<_>>(), [false, false, false, true, true, true, false, false]);
    }

    /// UCA053 (HRCLRHCALL7J): of a status which is not 0 only a comparison with 0 is known, also where it was passed on; UCA051 is
    /// not known at all. A new value ends both.
    #[test]
    fn status_of_a_routine_uca051_uca053() {
        let mut m = Marks::default();
        m.mark_point(0..4, "UCA053", "failed", true);
        m.pass(0..4, 8..12);
        for start in [0, 8] {
            assert!(m.check(start..start + 4, "RETURN-CODE", &Policy::default()).unwrap_err().contains("UCA053"));
            assert_eq!(m.check_as(start..start + 4, "RETURN-CODE", &Policy::default(), true), Ok(()));
        }
        m.mark_point(0..4, "UCA051", "over", false);
        assert!(m.check_as(0..4, "RETURN-CODE", &Policy::default(), true).unwrap_err().contains("UCA051"));
        assert_eq!(m.check(0..4, "RETURN-CODE", &Policy::all(cobaltite_rules::unspecified::Level::Unguaranteed)), Ok(()));
        m.defines(0..4);
        m.pass(0..4, 8..12);
        assert_eq!(m.check(0..12, "RETURN-CODE", &Policy::default()), Ok(()));
    }

    /// MUF-346, 349, 350, 364 and 365 (mki1742952461633, xuk1742952401634, HRLHLHPDF908): RETURN-CODE behind a function which got a code is not told
    /// where the two registers differ, or one of them is not told; it goes on to a caller, and ends with a value.
    #[test]
    fn code_of_a_function_and_that_of_its_unit() {
        let kind = Kind::Number(crate::Number::counter(4));
        let look = |m: &Marks, at: Range<usize>, level: Level| m.check_as(at, "RETURN-CODE", &Policy::all(level), true).err();
        let after = |mut m: Marks, given: i128, own: i128| {
            let [mut code, mut kept] = [[0; 2]; 2];
            crate::statements::put_integer(&kind, &mut code, given, "RETURN-CODE").unwrap();
            crate::statements::put_integer(&kind, &mut kept, own, "RETURN-CODE").unwrap();
            m.code_of_function(&Register { unit: "F", at: 0..4, kind: &kind, bytes: &code }, &Register { unit: "M", at: 8..12, kind: &kind, bytes: &kept }).unwrap();
            m
        };
        use cobaltite_rules::unspecified::Level;
        assert_eq!(look(&after(Marks::default(), 4, 4), 8..12, Level::Refuse), None);
        let mut m = after(Marks::default(), 4, 0);
        for level in [Level::Refuse, Level::Unguaranteed] {
            assert_eq!(look(&m, 8..12, level), Some(code_text("F", Some(4), "M", Some(0))));
        }
        assert_eq!(look(&m, 0..4, Level::Refuse), None);
        m.pass(8..12, 16..20);
        m.defines(8..12);
        assert_eq!((look(&m, 8..12, Level::Refuse), look(&m, 16..20, Level::Refuse)), (None, Some(code_text("F", Some(4), "M", Some(0)))));
        let not_told = |at: Range<usize>| {
            let mut m = Marks::default();
            m.mark_point(at, "UCA053", "failed", true);
            look(&after(m, 0, 0), 8..12, Level::Unguaranteed).unwrap()
        };
        assert!(not_told(0..4).contains("has the RETURN-CODE one which is not told of a program which it called, while M has 0;"));
        // Not told in both: whether they are the same is not told either.
        let mut m = Marks::default();
        m.mark_point(0..4, "UCA053", "failed", true);
        m.mark_point(8..12, "UCA053", "failed", true);
        assert!(look(&after(m, 0, 0), 8..12, Level::Unguaranteed).unwrap().contains("one which is not told of a program which it called, while M has one which is not told;"));
        assert!(not_told(8..12).contains("has the RETURN-CODE 0 of a program which it called, while M has one which is not told;"));
    }

    /// What a statement puts back unchanged keeps its mark, and SORT of a table moves the marks with the occurrences (CHK-255, 258).
    #[test]
    fn marks_of_what_is_put_back_and_in_order() {
        let of = |m: &Marks| -> Vec<usize> { (0..20).filter(|&i| m.has_any(&(i..i + 1))).collect() };
        let mut m = Marks::default();
        m.mark(2..8, "F");
        m.put_back(1, b"abcdefg", b"aXcdYYg");
        assert_eq!(of(&m), [3, 4, 7]);
        m.reorder(2, 2, &[2, 0, 1]);
        assert_eq!(of(&m), [3, 5, 6]);
    }

    /// What INITIALIZE leaves out can be used, and a MOVE takes that along (CHK-190 to 193): what READ and ACCEPT left. What is
    /// outside of the item stays as it was.
    #[test]
    fn passed_over_by_initialize() {
        let stops = |m: &Marks, r: Range<usize>| m.check(r, "R", &Policy::default()).is_err();
        let mut m = Marks::default();
        m.mark(2..12, "F");
        m.pass_over(0..10, "R");
        m.defines(0..4);
        m.defines(6..8);
        let _ = cobaltite_rules::unspecified::take_told();
        assert!(!stops(&m, 0..10) && m.first(&(0..10)).is_none() && stops(&m, 10..12));
        let told = cobaltite_rules::unspecified::take_told();
        assert!(told.len() == 1 && told[0].0 == UNDEFINED_BYTES && told[0].1 == passed_text("R", "R"), "{told:?}");
        assert!(!stops(&m, 0..4) && cobaltite_rules::unspecified::take_told().is_empty());
        let taken = m.take(0..10, "R").unwrap();
        m.carry(&taken, 20..30, false);
        assert!(m.check(24..26, "W", &Policy::default()).is_ok() && cobaltite_rules::unspecified::take_told()[0].1 == passed_text("W", "R"));
        // Another mark in the same look stops the run, and then nothing is told.
        let _ = cobaltite_rules::unspecified::take_told();
        assert!(stops(&m, 4..12) && cobaltite_rules::unspecified::take_told().is_empty());
        // Those of HOSTFD are points, and stay.
        let mut m = Marks::default();
        m.mark_rest(2..12, "F");
        m.pass_over(0..12, "R");
        assert!(stops(&m, 2..6));
    }

    /// JSON-STATUS whose value no page tells (UXJ032, rO5PKRtYxXpyRfrc_2cbqw): its use gives the text of the refusal,
    /// until something is put there.
    #[test]
    fn untold_until_it_gets_a_value_uxj032() {
        let mut m = Marks::default();
        m.mark(0..8, "F");
        m.mark_untold(4..8, "why");
        m.defines(0..4);
        assert_eq!(m.check(4..8, "JSON-STATUS", &Policy::default()), Err("why".into()));
        assert_eq!(m.check(0..4, "X", &Policy::default()), Ok(()));
        m.defines(4..8);
        assert_eq!(m.check(4..8, "JSON-STATUS", &Policy::default()), Ok(()));
    }
}

//! PERFORM-TYPE"OSVS", "RM" and those like them of Micro Focus (HRCDRHCDIR53 in Visual COBOL
//! 11.0, cyadir of Server Express 2.0), with which "the exit point of any PERFORM statement
//! currently being executed is recognized if reached; the return jump taken is the first
//! reached". Each place where the range of a PERFORM can end has a bucket, which a PERFORM
//! fills with where it goes on, and which the end of the range takes and clears (STICKY-PERFORM,
//! HRCDRHCDIR6T). So a PERFORM comes back at the end of its range even if another one is
//! performed inside of it, and those left by a GO TO still come back when control gets to
//! their ends. The PERFORMs which have not come back are in the order in which they were
//! executed, and the end of a procedure is that of the last of those which end there.
//!
//! Where the manuals do not tell what happens the program stops:
//! - with more PERFORMs which end at the same place than can be nested: two for "OSVS" and
//!   those like it, one for "RM";
//! - when a PERFORM is executed again before it came back, as with a GO TO out of its range
//!   and back to it: whether the bucket then has one or two places is not told.
//!
//! With "OSVS" and those like it "the end of a section is regarded as a separate point from the
//! end of its last paragraph" from Server Express 4.0 SP2 on (rhcdir53, HRCDRHCDIR53), and "as the
//! same point" before (cyadir, and rhcdir53 of Server Express 4.0). As one place both have one
//! bucket: at the end of the paragraph the last of the PERFORMs of either comes back. With "RM"
//! they are separate in all releases.

use std::collections::HashMap;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::undefined::{Marks, Taken};
use crate::unknown::Unknown;
use crate::end_of_run::error;

/// How many PERFORMs of one program can be active, where one which was left by a GO TO stays active: with more the run
/// ends, before the memory does. Micro Focus gives no number for programs compiled to machine code, "The maximum for .gnt
/// code depends on the amount of memory allocated by your operating system environment", and 100 for `.int` code
/// (4.2.6 of prlimi, Server Express 2.0).
pub const MOST_PERFORMS: usize = 10_000_000;

/// The run-time error 154 of Micro Focus, which "usually results if you have used GO TO to jump out of the range of a
/// PERFORM" (emrunt of Server Express 2.0).
pub fn too_deep() -> String {
    error(format!("PERFORM nested too deeply: {MOST_PERFORMS} of them have not come back; a GO TO out of the range of a PERFORM leaves it active (error 154)"))
}

/// The most bytes which the calls of RECURSIVE programs can have which have not come back: with more the run ends, before the
/// memory does. For Micro Focus the nesting of CALLs is "limited by the stack space allocated by the operating system", without a
/// number (4.1.2 of prlimi, Server Express 2.0).
pub const MOST_FOR_CALLS: usize = 1 << 30;

/// Why a RECURSIVE program cannot be called once more before it came back.
pub fn no_room_for_call(name: &str) -> String {
    error(format!("{name} is called again before it came back, and there is no room for one more call: too many of them have not come back"))
}

/// The lowest address which the stack of this thread can have, `None` if the system does not tell it. `here` is an address on it, near
/// its start.
#[cfg(unix)]
pub fn end_of_stack(here: usize) -> Option<usize> {
    let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: it only fills `limit`.
    let is_known = unsafe { libc::getrlimit(libc::RLIMIT_STACK, &mut limit) } == 0;
    // Without a limit, or with a larger one, as many bytes as the calls can have elsewhere.
    is_known.then(|| here.saturating_sub(usize::try_from(limit.rlim_cur).unwrap_or(usize::MAX).min(MOST_FOR_CALLS)))
}

/// The same on Windows.
#[cfg(windows)]
pub fn end_of_stack(_here: usize) -> Option<usize> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThreadStackLimits(low: *mut usize, high: *mut usize);
    }
    let (mut low, mut high) = (0, 0);
    // SAFETY: it only sets the two.
    unsafe { GetCurrentThreadStackLimits(&mut low, &mut high) };
    Some(low)
}

#[cfg(not(any(unix, windows)))]
pub fn end_of_stack(_here: usize) -> Option<usize> {
    None
}

/// What PERFORMs keep of the memory of their program until they come back, each with its frame (`cobaltite_ir::Program::frames`)
/// and how many PERFORMs were active. All in one area, as millions of them can be there.
#[derive(Clone, Debug, Default)]
pub struct KeptFrames {
    /// The frame, how many were active, and where its bytes start.
    all: Vec<(u32, u32, usize)>,
    bytes: Vec<u8>,
    /// The marks of those whose bytes had some, each with its place in `all`, in their order.
    marks: Vec<(usize, KeptMarks)>,
}

/// The marks of the bytes of a frame, one of each for each range of it: which are undefined, and which are not known. They go with the bytes.
#[derive(Clone, Debug)]
pub struct KeptMarks {
    undefined: Vec<Taken>,
    unknown: Vec<Vec<(Range<usize>, String)>>,
}

impl KeptMarks {
    /// Those which these ranges have now, if there are any.
    pub fn of(undefined: &Marks, unknown: &Unknown, ranges: impl Iterator<Item = Range<usize>>) -> Option<KeptMarks> {
        if undefined.is_empty() && unknown.is_empty() {
            return None;
        }
        let (undefined, unknown): (Vec<Taken>, Vec<_>) = ranges.map(|r| (undefined.kept(&r), unknown.taken(&r))).unzip();
        let has_some = undefined.iter().any(|t| !t.is_empty()) || unknown.iter().any(|t| !t.is_empty());
        has_some.then_some(KeptMarks { undefined, unknown })
    }

    /// The ranges have their bytes again: they get the marks which these had, and lose those of what was there in between.
    pub fn give_back(kept: Option<KeptMarks>, undefined: &mut Marks, unknown: &mut Unknown, ranges: impl Iterator<Item = Range<usize>>) {
        for (n, range) in ranges.enumerate() {
            undefined.defines(range.clone());
            match &kept {
                Some(kept) => {
                    undefined.carry(&kept.undefined[n], range.clone(), false);
                    unknown.put(&kept.unknown[n], range);
                }
                None => unknown.knows(range),
            }
        }
    }
}

impl KeptFrames {
    pub fn keep<'a>(&mut self, frame: usize, active: usize, parts: impl Iterator<Item = &'a [u8]>) {
        self.all.push((frame as u32, active as u32, self.bytes.len()));
        parts.for_each(|p| self.bytes.extend_from_slice(p));
    }

    /// The marks of the bytes of the last one.
    pub fn keep_marks(&mut self, marks: Option<KeptMarks>) {
        self.marks.extend(marks.map(|m| (self.all.len() - 1, m)));
    }

    /// More bytes for the last one.
    pub fn add(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    /// Gives `put` the bytes of the last one of `frame`, with `active` PERFORMs active, and their marks. What was kept after it by PERFORMs
    /// which did not come back is left.
    pub fn give_back(&mut self, frame: usize, active: usize, put: impl FnOnce(&[u8], Option<KeptMarks>)) {
        while let Some((f, depth, start)) = self.all.pop() {
            let at = self.all.len();
            let marks = self.marks.pop_if(|(of, _)| *of == at).map(|(_, m)| m);
            if f as usize == frame && depth as usize <= active {
                put(&self.bytes[start..], marks);
                self.bytes.truncate(start);
                return;
            }
            self.bytes.truncate(start);
        }
    }
}

/// Where the active PERFORMs of a call of a program are, by the procedure which their range ends with, for the rule
/// `any-end-comes-back` of `run.performs-left`: at the end of a procedure the last of those which end there comes back, and
/// all which were executed after it are ended (measured with cobc 3.2 -std=ibm and -std=mvs). So the end of a procedure
/// with none need not look at all of them, of which there can be millions.
///
/// It is only told of those which come: what was ended since then is found out by [`Ends::find`].
#[derive(Clone, Debug, Default)]
pub struct Ends(HashMap<usize, Vec<usize>>);

impl Ends {
    /// The one at `at` ends with `last`, and there is none after it.
    pub fn add(&mut self, at: usize, last: usize) {
        let all = self.0.entry(last).or_default();
        // Those have been ended, as there is another one at their place.
        while all.pop_if(|i| *i >= at).is_some() {}
        all.push(at);
    }

    /// Where the last one is which ends with `procedure`; `last_of` tells what the one at a place ends with, `None` if
    /// there are not so many.
    pub fn find(&mut self, procedure: usize, last_of: impl Fn(usize) -> Option<usize>) -> Option<usize> {
        let all = self.0.get_mut(&procedure)?;
        while all.pop_if(|i| last_of(*i) != Some(procedure)).is_some() {}
        all.last().copied()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buckets {
    /// How many PERFORMs which end at the same place can be active at once.
    pub depth: usize,
    /// Each section with its last paragraph, if their ends are the same place; empty if they are not.
    pub sections: Vec<(usize, usize)>,
    /// STICKY-PERFORM: EXIT PROGRAM, and GOBACK, which is EXIT PROGRAM in a called program,
    /// do not clear the buckets, so that what was not come back to is there in the next call.
    /// STOP RUN and CANCEL clear them (HRCDRHCDIR6T).
    pub sticky: bool,
}

impl Buckets {
    /// Why the PERFORM `by` of the procedures which end with `last` is not supported, if it is
    /// not, with those which have not come back, each by the PERFORM and its last procedure.
    pub fn refused(&self, active: impl Iterator<Item = (usize, usize)> + Clone, by: usize, last: usize) -> Option<String> {
        if active.clone().any(|(b, _)| b == by) {
            return Some("not supported: a PERFORM which is executed again before it came back, with PERFORM-TYPE other than \"MF\": the manuals do not tell where it then comes back to".into());
        }
        if active.filter(|&(_, l)| self.is_same_place(l, last)).count() >= self.depth {
            return Some(format!(
                "not supported: more PERFORMs which end at the same place than the {} which PERFORM-TYPE lets come back",
                self.depth
            ));
        }
        None
    }

    /// Which of the PERFORMs which have not come back, each by its last procedure, comes back at the
    /// end of `procedure`: the last of those which end there.
    pub fn returning(&self, active: impl DoubleEndedIterator<Item = usize> + ExactSizeIterator, procedure: usize) -> Option<usize> {
        active.enumerate().rev().find(|&(_, last)| self.is_same_place(last, procedure)).map(|(i, _)| i)
    }

    /// Whether the ends of the procedures `a` and `b` are the same place.
    fn is_same_place(&self, a: usize, b: usize) -> bool {
        a == b || self.sections.iter().any(|&(s, p)| (s, p) == (a, b) || (p, s) == (a, b))
    }
}

#[cfg(test)]
mod tests {
    use super::{Ends, KeptFrames, KeptMarks, Marks, Unknown};

    /// The last PERFORM which ends with a procedure, also after others were ended without a word, and others came to
    /// their places: as a search through all of them finds it.
    #[test]
    fn ends_of_active_performs() {
        let (mut ends, mut active) = (Ends::default(), Vec::<usize>::new());
        let mut n = 7u32;
        let mut next = |below: usize| {
            n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (n >> 16) as usize % below
        };
        for _ in 0..20_000 {
            match next(5) {
                0 => active.truncate(next(active.len() + 1)),
                1 => {
                    let procedure = next(4);
                    let found = ends.find(procedure, |i| active.get(i).copied());
                    assert_eq!(found, active.iter().rposition(|&l| l == procedure), "{procedure} in {active:?}");
                    active.truncate(found.unwrap_or(active.len()));
                }
                _ => {
                    active.push(next(4));
                    ends.add(active.len() - 1, *active.last().unwrap());
                }
            }
        }
    }

    /// What a PERFORM which did not come back kept is left: that of another frame, and that with more PERFORMs active.
    #[test]
    fn kept_frames() {
        let mut kept = KeptFrames::default();
        let back = |kept: &mut KeptFrames, frame, active| {
            let mut out = None;
            kept.give_back(frame, active, |b, _| out = Some(b.to_vec()));
            out
        };
        kept.keep(0, 1, [&b"ab"[..], &b"c"[..]].into_iter());
        kept.keep(1, 2, [&b"xy"[..]].into_iter());
        kept.keep(0, 3, [&b"d"[..]].into_iter());
        kept.keep(0, 4, [&b"left"[..]].into_iter());
        assert_eq!(back(&mut kept, 0, 3).as_deref(), Some(&b"d"[..]));
        assert_eq!(back(&mut kept, 0, 3).as_deref(), Some(&b"abc"[..]));
        assert_eq!(back(&mut kept, 0, 3), None);
        assert!(kept.bytes.is_empty());
    }

    /// The marks go with the bytes: those of ACCEPT ... FROM ENVIRONMENT too, which a MOVE refuses. What was marked in between is
    /// defined, and what a PERFORM which did not come back kept is left with its marks.
    #[test]
    fn kept_frames_have_their_marks() {
        let (mut kept, mut undefined, mut unknown) = (KeptFrames::default(), Marks::default(), Unknown::default());
        let ranges = || [10..14usize, 20..22].into_iter();
        let keep = |kept: &mut KeptFrames, active, undefined: &Marks, unknown: &Unknown| {
            kept.keep(0, active, [&b"abcd"[..], &b"ef"[..]].into_iter());
            kept.keep_marks(KeptMarks::of(undefined, unknown, ranges()));
        };
        keep(&mut kept, 1, &undefined, &unknown);
        assert!(kept.marks.is_empty(), "without marks nothing is kept of them");
        undefined.mark_accepted(12..14);
        undefined.mark_accepted(40..44);
        unknown.mark(20..21, "a NULL");
        keep(&mut kept, 2, &undefined, &unknown);
        undefined.defines(10..14);
        unknown.knows(20..22);
        undefined.mark_accepted(10..11);
        keep(&mut kept, 3, &undefined, &unknown);
        let mut back = |active, undefined: &mut Marks, unknown: &mut Unknown| kept.give_back(0, active, |_, m| KeptMarks::give_back(m, undefined, unknown, ranges()));
        // That with 3 active did not come back.
        back(2, &mut undefined, &mut unknown);
        assert_eq!((undefined.first(&(10..14)), unknown.first(&(20..22))), (Some(2), Some(0)));
        back(1, &mut undefined, &mut unknown);
        assert_eq!((undefined.first(&(10..14)), unknown.first(&(20..22))), (None, None));
        assert_eq!(undefined.first(&(40..44)), Some(0), "what is not in the frame stays");
    }
}

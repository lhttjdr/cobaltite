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
//!   and back to it: whether the bucket then has one or two places is not told;
//! - for "OSVS" and those like it, with PERFORMs of a section and of its last paragraph at
//!   once: the end of the section "is regarded as the same point as the end of its last
//!   paragraph" in Server Express 2.0, and "different" in Visual COBOL 11.0.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buckets {
    /// How many PERFORMs which end at the same place can be active at once.
    pub depth: usize,
    /// Each section with its last paragraph, for those whose ends can be the same place.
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
        let same = |l: usize| l == last || self.sections.iter().any(|&(s, p)| (s, p) == (l, last) || (p, s) == (l, last));
        if active.clone().filter(|&(_, l)| same(l)).count() >= self.depth {
            return Some(format!(
                "not supported: more PERFORMs which end at the same place than the {} which PERFORM-TYPE lets come back",
                self.depth
            ));
        }
        if active.clone().any(|(_, l)| l != last && same(l)) {
            return Some("not supported: PERFORMs of a section and of its last paragraph at once, with PERFORM-TYPE \"OSVS\" or one like it: the manuals tell their ends as the same place and as different places".into());
        }
        None
    }
}

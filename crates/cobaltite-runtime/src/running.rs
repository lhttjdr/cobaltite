//! The policy of behaviour no manual settles, for what is decided while a program runs: that of the source file of the
//! statement (docs/unspecified-behaviour.md, "Configuration").
//!
//! The interpreter and compiled programs give the policies of all programs of the run before it starts, and name the
//! program whose statement is executed. A file keeps the policy of the program which describes it; an EXTERNAL one is used
//! by the statements of several, so that of the running program counts. DECIMAL-POINT IS COMMA is kept here too, for what a
//! statement reads in characters.

use cobaltite_rules::unspecified::{registry, Decision, Policy};
use cobaltite_rules::SignOfZero;

thread_local! {
    static POLICIES: std::cell::RefCell<Vec<Policy>> = const { std::cell::RefCell::new(Vec::new()) };
    static COMMAS: std::cell::RefCell<Vec<bool>> = const { std::cell::RefCell::new(Vec::new()) };
    static SIGNS_OF_ZERO: std::cell::RefCell<Vec<SignOfZero>> = const { std::cell::RefCell::new(Vec::new()) };
    static FIRST_VALUE_UNTOLD: std::cell::RefCell<Vec<bool>> = const { std::cell::RefCell::new(Vec::new()) };
    static RUNNING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The policies of the programs of the run, before it starts.
pub fn set_unspecified(policies: Vec<Policy>) {
    POLICIES.with(|p| *p.borrow_mut() = policies);
    set_running(0);
}

/// For each program of the run whether it has DECIMAL-POINT IS COMMA, before the run starts.
pub fn set_commas(commas: Vec<bool>) {
    COMMAS.with(|c| *c.borrow_mut() = commas);
}

/// Whether the running program has DECIMAL-POINT IS COMMA, for what a statement reads in characters.
pub(crate) fn comma_is_point() -> bool {
    COMMAS.with(|c| c.borrow().get(RUNNING.with(|r| r.get())).copied().unwrap_or(false))
}

/// For each program of the run what becomes of the sign of a number which is cut to zero, before the run starts.
pub fn set_signs_of_zero(signs: Vec<SignOfZero>) {
    SIGNS_OF_ZERO.with(|s| *s.borrow_mut() = signs);
}

/// That for the running program.
pub(crate) fn sign_of_zero() -> SignOfZero {
    SIGNS_OF_ZERO.with(|s| s.borrow().get(RUNNING.with(|r| r.get())).copied().unwrap_or(SignOfZero::Dropped))
}

/// For each program of the run whether an item without a VALUE has its X'00' told when its bytes are read as a number,
/// because `run.data-without-value` is only assumed, before the run starts.
pub fn set_first_value_untold(flags: Vec<bool>) {
    FIRST_VALUE_UNTOLD.with(|f| *f.borrow_mut() = flags);
}

/// That for the running program.
pub(crate) fn first_value_untold() -> bool {
    FIRST_VALUE_UNTOLD.with(|f| f.borrow().get(RUNNING.with(|r| r.get())).copied().unwrap_or(false))
}

/// The program, by its index in the run, whose statement is executed from now on.
pub fn set_running(program: usize) {
    RUNNING.with(|r| r.set(program));
}

/// The program whose statement is executed.
pub(crate) fn running() -> usize {
    RUNNING.with(|r| r.get())
}

/// Names the program which runs now once more when it is dropped: for what executes other programs within a statement.
#[must_use]
pub struct RunningAgain(usize);

pub fn running_again() -> RunningAgain {
    RunningAgain(running())
}

impl Drop for RunningAgain {
    fn drop(&mut self) {
        set_running(self.0);
    }
}

/// Gives `f` the policy of the running program, or `kept` where no run gave any.
pub(crate) fn with_policy<T>(kept: &Policy, f: impl FnOnce(&Policy) -> T) -> T {
    POLICIES.with(|p| f(p.borrow().get(RUNNING.with(|r| r.get())).unwrap_or(kept)))
}

/// What the policy of the running program decides for the point `code`.
pub(crate) fn decide(code: &str, kept: &Policy) -> Decision<'static> {
    with_policy(kept, |p| registry().decide(code, p))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// docs/unspecified-behaviour.md, "Configuration": the policy of the running program counts, and what the file keeps
    /// only where no run gave any.
    #[test]
    fn the_running_program_decides() {
        let mut accepts = Policy::default();
        accepts.take("UFI033=unguaranteed").unwrap();
        let is_accepted = |kept: &Policy| matches!(decide("UFI033", kept), Decision::Accept { .. });
        assert!(is_accepted(&accepts) && !is_accepted(&Policy::default()));
        set_unspecified(vec![Policy::default(), accepts.clone()]);
        assert!(!is_accepted(&accepts));
        set_running(1);
        assert!(is_accepted(&Policy::default()));
        let again = running_again();
        set_running(0);
        assert!(!is_accepted(&accepts));
        drop(again);
        assert!(is_accepted(&Policy::default()));
        set_unspecified(Vec::new());
    }

    /// DECIMAL-POINT IS COMMA counts for the statements of the program which has it (cobc 3.2).
    #[test]
    fn the_running_program_has_the_comma() {
        assert!(!comma_is_point());
        set_commas(vec![false, true]);
        assert!(!comma_is_point());
        set_running(1);
        assert!(comma_is_point());
        set_running(0);
        assert!(!comma_is_point());
        set_commas(Vec::new());
    }

    /// The note that X'00' is what an item without a VALUE has goes by the running program.
    #[test]
    fn the_running_program_has_the_first_value_untold() {
        assert!(!first_value_untold());
        set_first_value_untold(vec![false, true]);
        assert!(!first_value_untold());
        set_running(1);
        assert!(first_value_untold());
        set_running(0);
        set_first_value_untold(Vec::new());
    }

    /// The sign of a zero goes by the program with the statement, and not by the first one of the run (HRLHLHDPF60RS005; 3021-3-602-50,
    /// p. 837).
    #[test]
    fn the_running_program_has_the_sign_of_zero() {
        assert_eq!(sign_of_zero(), SignOfZero::Dropped);
        set_signs_of_zero(vec![SignOfZero::Dropped, SignOfZero::Kept]);
        assert_eq!(sign_of_zero(), SignOfZero::Dropped);
        set_running(1);
        assert_eq!(sign_of_zero(), SignOfZero::Kept);
        set_running(0);
        set_signs_of_zero(Vec::new());
    }
}

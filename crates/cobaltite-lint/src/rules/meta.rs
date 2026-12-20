//! Rules about the linter itself (group `lint.meta`): the suppression comments, which `suppress.rs` finds.

/// A suppression comment which turns off nothing.
pub const UNUSED_ALLOW: &str = "lint.meta.unused-allow";
/// A suppression comment which names no rule, or is not one of the forms.
pub const BAD_ALLOW: &str = "lint.meta.bad-allow";

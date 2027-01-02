//! The zone and the session the tests run as (DESIGN.md, 12.1).
//!
//! Included by `core/tests/support/mod.rs` and, with `#[path]`, by the test crates of the CLI.

use std::process::Command;
use std::sync::Once;

pub const TZ: &str = "Asia/Tokyo";
pub const SESSION: &str = "commands-test-session";

#[cfg(unix)]
unsafe extern "C" {
    fn tzset();
}

/// Pins the zone of this test process, once. glibc caches a zone until `tzset`.
pub fn pin_zone() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: called once before the tests of this process open a store, which is
        // where SQLite reads the zone; no other thread reads it yet.
        unsafe {
            std::env::set_var("TZ", TZ);
            #[cfg(unix)]
            tzset();
        }
    });
}

/// Gives a program the test starts the pinned zone and the fixed session: `pm hello` records the
/// same `agent_id` where Claude Code sets a session and where the variable is absent (DESIGN.md, 12.1).
pub fn fix_env(command: &mut Command) {
    command
        .env("TZ", TZ)
        .env("CLAUDE_CODE_SESSION_ID", SESSION);
}

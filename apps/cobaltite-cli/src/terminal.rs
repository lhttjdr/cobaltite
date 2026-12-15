//! What is different when the output goes to a terminal.

use anstyle::{AnsiColor, Style};

/// Reports what went wrong; in red on a terminal.
pub fn complain(text: &str) {
    const RED: Style = AnsiColor::Red.on_default();
    anstream::eprintln!("{RED}{text}{RED:#}");
}

pub use cobaltite_runtime::output::Characters;

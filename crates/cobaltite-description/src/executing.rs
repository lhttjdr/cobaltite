//! What the interpreter and compiled programs share when they execute commands which a
//! description of the input answers, as EXEC CICS and EXEC DLI.

use std::io;

use cobaltite_runtime::Fault;

/// Why something cannot go on.
#[derive(Debug)]
pub enum Problem {
    Text(String),
    /// Of arithmetic, and can be a size error.
    Fault(Fault),
    Output(io::Error),
}

impl From<Fault> for Problem {
    fn from(f: Fault) -> Problem {
        Problem::Fault(f)
    }
}

impl From<String> for Problem {
    fn from(text: String) -> Problem {
        Problem::Text(text)
    }
}

impl From<io::Error> for Problem {
    fn from(e: io::Error) -> Problem {
        Problem::Output(e)
    }
}

impl From<cobaltite_runtime::statements::Wrong> for Problem {
    fn from(w: cobaltite_runtime::statements::Wrong) -> Problem {
        match w {
            cobaltite_runtime::statements::Wrong::Text(t) => Problem::Text(t),
            cobaltite_runtime::statements::Wrong::Fault(f) => Problem::Fault(f),
        }
    }
}

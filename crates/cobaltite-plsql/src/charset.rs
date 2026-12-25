//! The database character set, in which PL/SQL has the values of CHAR, VARCHAR2, CLOB and LONG
//! (PL/SQL Language Reference 23, 3-1, "Database Character Set"), and so counts the bytes of a
//! CHAR or VARCHAR2: its size in bytes, the 32,767 bytes of any of them "whether you specify the
//! maximum size in characters or bytes", LENGTHB, the order of binary comparisons (4-21 to 4-23,
//! "Declaring Variables for Multibyte Characters", which names JA16SJIS and AL32UTF8 as sets of
//! characters of 1 to n bytes).
//!
//! Without one ([`crate::Options::charset`] `None`) it is AL32UTF8, whose bytes are those of the
//! texts here (UTF-8), as before. Another set comes with its encoder from the caller (the
//! database of `connect`, cobaltite-description), which knows the sets of Oracle; this crate does
//! not. The set is that of the block which runs, kept here for the functions which count bytes
//! deep in the interpreter.

use std::cell::RefCell;
use std::fmt;
use std::sync::Arc;

/// The bytes of a text in a character set, or the first character which it does not have (or
/// which does not come back from its bytes as itself).
pub type Encode = dyn Fn(&str) -> Result<Vec<u8>, char> + Send + Sync;

/// A database character set other than AL32UTF8: its name, as NLS_CHARACTERSET has it, and its
/// encoder.
#[derive(Clone)]
pub struct DatabaseCharset {
    name: String,
    encode: Arc<Encode>,
}

impl DatabaseCharset {
    pub fn new(name: impl Into<String>, encode: Arc<Encode>) -> DatabaseCharset {
        DatabaseCharset { name: name.into(), encode }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Debug for DatabaseCharset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DatabaseCharset({})", self.name)
    }
}

thread_local! {
    static CURRENT: RefCell<Option<DatabaseCharset>> = const { RefCell::new(None) };
}

/// Runs `f` with this database character set (`None`: AL32UTF8); the one before it is back
/// after it, also if it panics.
pub(crate) fn within<R>(set: Option<&DatabaseCharset>, f: impl FnOnce() -> R) -> R {
    struct Again(Option<DatabaseCharset>);
    impl Drop for Again {
        fn drop(&mut self) {
            let before = self.0.take();
            CURRENT.with(|c| *c.borrow_mut() = before);
        }
    }
    let before = CURRENT.with(|c| c.replace(set.cloned()));
    let _again = Again(before);
    f()
}

/// The name of the database character set where it is not AL32UTF8.
pub(crate) fn other() -> Option<String> {
    CURRENT.with(|c| c.borrow().as_ref().map(|s| s.name.clone()))
}

/// The bytes of a text in the database character set.
pub(crate) fn encoded(s: &str) -> Result<Vec<u8>, char> {
    CURRENT.with(|c| match c.borrow().as_ref() {
        None => Ok(s.as_bytes().to_vec()),
        Some(set) => (set.encode)(s),
    })
}

/// The number of bytes of a text in the database character set.
pub(crate) fn bytes(s: &str) -> Result<usize, char> {
    // UTF-8 and the ASCII of a text of ASCII need no encoder: every set here has ASCII as one
    // byte each (the sets of the caller: US7ASCII, AL32UTF8, UTF8, JA16SJIS, JA16EUC and their
    // TILDE forms).
    if s.is_ascii() || other().is_none() {
        return Ok(s.len());
    }
    encoded(s).map(|b| b.len())
}

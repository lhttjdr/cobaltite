//! The last exception, for EXCEPTION-STATUS and EXCEPTION-FILE, as cobc 3.2 has it.
//!
//! It stays until the next one, whatever goes well in between. Where it is not known
//! what cobc does, the functions are an error.

use cobaltite_ir::FileId;
use cobaltite_runtime::files::Status;

use crate::{Machine, Problem, Result1};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Exception {
    DivisionByZero,
    SizeError,
    String,
    Unstring,
    NoProgram,
    Accept,
    AtEnd,
    InvalidKey,
    PermanentError,
    LogicError,
    RecordContent,
    FileSharing,
    /// After something which is not known in cobc.
    Unknown(&'static str),
}

#[derive(Default)]
pub(crate) struct Exceptions {
    last: Option<Exception>,
    /// The last file which something was done with, and how that went.
    file: Option<(Status, String)>,
}

/// EXCEPTION-STATUS always has as many characters.
const LENGTH: usize = 31;

fn name(e: Exception) -> Result1<&'static str> {
    Ok(match e {
        Exception::DivisionByZero => "EC-SIZE-ZERO-DIVIDE",
        Exception::SizeError => "EC-SIZE-OVERFLOW",
        Exception::String => "EC-OVERFLOW-STRING",
        Exception::Unstring => "EC-OVERFLOW-UNSTRING",
        Exception::NoProgram => "EC-PROGRAM-NOT-FOUND",
        Exception::Accept => "EC-IMP-ACCEPT",
        Exception::AtEnd => "EC-I-O-AT-END",
        Exception::InvalidKey => "EC-I-O-INVALID-KEY",
        Exception::PermanentError => "EC-I-O-PERMANENT-ERROR",
        Exception::LogicError => "EC-I-O-LOGIC-ERROR",
        Exception::RecordContent => "EC-I-O-RECORD-CONTENT",
        Exception::FileSharing => "EC-I-O-FILE-SHARING",
        Exception::Unknown(after) => return Err(Problem::Text(format!("not supported: the last exception after {after}"))),
    })
}

impl Machine<'_> {
    pub(crate) fn raise(&mut self, e: Exception) {
        self.exceptions.last = Some(e);
    }

    pub(crate) fn forget_exception(&mut self) {
        self.exceptions.last = None;
    }

    /// Something was done with a file.
    pub(crate) fn note_status(&mut self, id: FileId, status: Status) {
        if !self.asks_exceptions {
            return;
        }
        let file = &self.programs[self.current.program].files[id];
        self.exceptions.file = Some((status, file.written.clone()));
        match &status {
            b"71" => self.raise(Exception::RecordContent),
            b"61" => self.raise(Exception::FileSharing),
            [b'0', _] => {}
            [b'1', _] => self.raise(Exception::AtEnd),
            [b'2', _] => self.raise(Exception::InvalidKey),
            [b'3', _] => self.raise(Exception::PermanentError),
            [b'4', _] => self.raise(Exception::LogicError),
            _ => self.raise(Exception::Unknown("this status of a file")),
        }
    }

    pub(crate) fn exception_status(&self) -> Result1<Vec<u8>> {
        let mut text = self.exceptions.last.map_or(Ok(""), name)?.as_bytes().to_vec();
        text.resize(LENGTH, b' ');
        Ok(text)
    }

    /// The status, and the name of the file. That is the last file and not the one with
    /// the exception.
    pub(crate) fn exception_file(&self) -> Result1<Vec<u8>> {
        use Exception::{AtEnd, FileSharing, InvalidKey, LogicError, PermanentError, RecordContent};
        let last = self.exceptions.last;
        last.map(name).transpose()?;
        let is_of_file = matches!(last, Some(AtEnd | InvalidKey | PermanentError | LogicError | RecordContent | FileSharing));
        Ok(match self.exceptions.file.as_ref().filter(|_| is_of_file) {
            Some((status, name)) => [&status[..], name.as_bytes()].concat(),
            None => b"00".to_vec(),
        })
    }
}

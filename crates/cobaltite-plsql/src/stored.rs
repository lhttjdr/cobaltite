//! What a session keeps of the PROCEDUREs and FUNCTIONs which CREATE stored (LR 23, ch. 15,
//! "CREATE PROCEDURE Statement", "CREATE FUNCTION Statement", "CREATE PACKAGE Statement").
//! Oracle's stored subprograms are compiled when they are created and every session which calls
//! them has them; here they are those of the connection of the block which created them.

use super::*;

/// The stored subprograms of a session, and later its packages.
#[derive(Default, Debug)]
pub(super) struct Stored {
    pub(super) subprograms: Vec<Subprogram>,
    pub(super) packages: Vec<StoredPackage>,
}

/// A PACKAGE of the session: its spec and body as they were created, the declarations of both
/// which a frame is made of, and that frame, with the values of its variables, when the body is
/// there (LR 23, ch. 15, "CREATE PACKAGE Statement", "CREATE PACKAGE BODY Statement").
#[derive(Clone, Debug)]
pub(super) struct StoredPackage {
    pub(super) name: String,
    pub(super) spec: Option<Vec<Declaration>>,
    pub(super) body: Option<Vec<Declaration>>,
    /// The items of the spec and the body, then the subprograms of the spec and of the body.
    pub(super) combined: Vec<Declaration>,
    /// The variables, exceptions, types and subprograms of the package, with their values.
    pub(super) state: Option<Frame>,
}

impl Stored {
    pub(super) fn subprogram(&self, name: &str) -> Option<&Subprogram> {
        self.subprograms.iter().find(|s| s.name.text == name)
    }

    pub(super) fn package_index(&self, name: &str) -> Option<usize> {
        self.packages.iter().position(|p| p.name == name)
    }

    /// CREATE [OR REPLACE]: a definition of the name replaces the one there was.
    pub(super) fn define(&mut self, sub: Subprogram) {
        if let Some(i) = self.subprograms.iter().position(|s| s.name.text == sub.name.text) {
            self.subprograms[i] = sub;
        } else {
            self.subprograms.push(sub);
        }
    }

    /// DROP PROCEDURE or FUNCTION: `false` if there is no such subprogram, or it is of the other
    /// kind.
    pub(super) fn remove(&mut self, name: &str, function: bool) -> bool {
        let Some(i) = self.subprograms.iter().position(|s| s.name.text == name && (s.kind == SubprogramKind::Function) == function) else {
            return false;
        };
        self.subprograms.remove(i);
        true
    }
}

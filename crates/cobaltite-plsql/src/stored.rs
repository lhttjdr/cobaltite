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
    /// The statements of SQL inside the stored subprograms and packages, resolved when they were
    /// created, by the scope of their CREATE and where each begins in its text.
    pub(super) resolved: HashMap<(u32, Pos), Resolved>,
    /// The next scope for the statements of SQL of a CREATE.
    pub(super) next_scope: u32,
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
    pub(super) fn subprograms(&self, name: &str) -> Vec<&Subprogram> {
        self.subprograms.iter().filter(|s| s.name.text == name).collect()
    }

    pub(super) fn scope(&mut self) -> u32 {
        self.next_scope += 1;
        self.next_scope
    }

    pub(super) fn package_index(&self, name: &str) -> Option<usize> {
        self.packages.iter().position(|p| p.name == name)
    }

    /// CREATE [OR REPLACE]: a definition of the name replaces the overload of the same
    /// parameter list, or is new among the overloads of its name.
    pub(super) fn define(&mut self, sub: Subprogram) {
        if let Some(i) = self.subprograms.iter().position(|s| s.name.text == sub.name.text && same_signature(s, &sub)) {
            self.subprograms[i] = sub;
        } else {
            self.subprograms.push(sub);
        }
    }

    /// DROP PROCEDURE or FUNCTION: `false` if there is no such subprogram, or it is of the other
    /// kind.
    pub(super) fn remove(&mut self, name: &str, function: bool) -> bool {
        let before = self.subprograms.len();
        self.subprograms.retain(|s| !(s.name.text == name && (s.kind == SubprogramKind::Function) == function));
        self.subprograms.len() != before
    }
}

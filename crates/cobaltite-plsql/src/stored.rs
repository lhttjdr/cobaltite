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
    /// The units whose CREATE did not compile: they are there, but no block can call them.
    pub(super) invalid: Vec<Unit>,
    /// A unit was created whose text has a word of time zones: the blocks which call it need them (`zones::needs_zones`).
    pub(super) needs_zones: bool,
}

/// What kind of unit CREATE and DROP name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UnitKind {
    Procedure,
    Function,
    Package,
}

impl UnitKind {
    /// Its OBJECT_TYPE in ALL_OBJECTS, of a package that of its specification.
    pub(super) fn object_type(self) -> &'static str {
        match self {
            UnitKind::Procedure => "PROCEDURE",
            UnitKind::Function => "FUNCTION",
            UnitKind::Package => "PACKAGE",
        }
    }
}

/// A unit which CREATE names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Unit {
    pub(super) kind: UnitKind,
    /// The body of a package, not its specification.
    pub(super) body: bool,
    pub(super) name: String,
}

/// The unit which the text of a CREATE names, and whether it has OR REPLACE; `None` where the name is missing or is no name.
pub(super) fn created_unit(text: &str) -> Option<(Unit, bool)> {
    // The words before the name have no literals; a text which is no PL/SQL further on is still one of its unit.
    let mut end = text.len();
    let toks = loop {
        match tokens(&text[..end]) {
            Ok(t) => break t,
            Err(_) => end = text[..end].rfind(char::is_whitespace)?,
        }
    };
    let mut toks = toks.into_iter().map(|t| t.kind).peekable();
    let mut word = |w: &str| toks.next_if(|k| matches!(k, Kind::Word(x) if x == w)).is_some();
    if !word("CREATE") {
        return None;
    }
    let replace = word("OR") && word("REPLACE");
    let _ = word("EDITIONABLE") || word("NONEDITIONABLE");
    let kind = if word("PROCEDURE") {
        UnitKind::Procedure
    } else if word("FUNCTION") {
        UnitKind::Function
    } else if word("PACKAGE") {
        UnitKind::Package
    } else {
        return None;
    };
    let body = kind == UnitKind::Package && word("BODY");
    match toks.next()? {
        Kind::Word(name) if !matches!(name.as_str(), "IS" | "AS" | "RETURN" | "BEGIN") => Some((Unit { kind, body, name }, replace)),
        Kind::Quoted(name) => Some((Unit { kind, body, name }, replace)),
        _ => None,
    }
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

impl StoredPackage {
    /// The specification stays without its body.
    pub(super) fn without_body(&mut self) {
        self.body = None;
        self.combined = Vec::new();
        self.state = None;
    }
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

    /// Whether this package is there with its body, both valid.
    pub(super) fn has_state(&self, name: &str) -> bool {
        self.package_index(name).is_some_and(|i| self.packages[i].state.is_some())
    }

    /// CREATE [OR REPLACE]: a definition replaces the one of its name, whatever its parameters, as only nested and packaged
    /// subprograms can be overloaded (PL/SQL Language Reference 19, "Overloaded Subprograms").
    pub(super) fn define(&mut self, sub: Subprogram) {
        self.subprograms.retain(|s| s.name.text != sub.name.text);
        self.subprograms.push(sub);
    }

    /// The kind of the unit of this name, valid or not: procedures, functions and packages have one namespace (SQL Language
    /// Reference 19, "Database Object Naming Rules").
    pub(super) fn kind_of(&self, name: &str) -> Option<UnitKind> {
        if self.package_index(name).is_some() {
            return Some(UnitKind::Package);
        }
        match self.subprograms.iter().find(|s| s.name.text == name) {
            Some(s) if s.kind == SubprogramKind::Function => Some(UnitKind::Function),
            Some(_) => Some(UnitKind::Procedure),
            None => self.invalid.iter().find(|u| u.name == name && !u.body).map(|u| u.kind),
        }
    }

    /// Whether the body of this package is there, valid or not.
    pub(super) fn has_body(&self, name: &str) -> bool {
        self.package_index(name).is_some_and(|i| self.packages[i].body.is_some()) || self.invalid.iter().any(|u| u.body && u.name == name)
    }

    /// The unit did not compile: what was there under its name goes, and it is there as an invalid one.
    pub(super) fn invalidate(&mut self, unit: Unit) {
        self.valid(&unit);
        match unit.kind {
            UnitKind::Package if unit.body => {
                if let Some(i) = self.package_index(&unit.name) {
                    self.packages[i].without_body();
                }
            }
            UnitKind::Package => self.packages.retain(|p| p.name != unit.name),
            UnitKind::Procedure | UnitKind::Function => self.subprograms.retain(|s| s.name.text != unit.name),
        }
        self.invalid.push(unit);
    }

    /// The unit is no longer an invalid one: a CREATE of it compiled, or a DROP took it away.
    pub(super) fn valid(&mut self, unit: &Unit) -> bool {
        let before = self.invalid.len();
        self.invalid.retain(|u| u != unit);
        self.invalid.len() != before
    }

    /// DROP PROCEDURE or FUNCTION: `false` if there is no such subprogram, or it is of the other
    /// kind.
    pub(super) fn remove(&mut self, name: &str, function: bool) -> bool {
        let kind = if function { UnitKind::Function } else { UnitKind::Procedure };
        if self.valid(&Unit { kind, body: false, name: name.to_string() }) {
            return true;
        }
        let before = self.subprograms.len();
        self.subprograms.retain(|s| !(s.name.text == name && (s.kind == SubprogramKind::Function) == function));
        self.subprograms.len() != before
    }
}

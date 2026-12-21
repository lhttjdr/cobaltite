//! Bytes of record areas which READ left undefined, by the rules of `cobaltite_ir::undefined`,
//! which the interpreter and compiled programs follow too. Only programs with a file which can
//! have them do something for that. Their records are areas, see [`Translator::find_areas`],
//! which `Cobol` keeps the undefined bytes of.
//!
//! Java follows statements, and the interpreter operations. So the marks are forgotten at the
//! start of a statement which forgets them; the places which the operations of a statement use
//! are checked at its start, except those which an operation before puts something into; and
//! those of a condition right before it is evaluated.

use std::borrow::Cow;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::undefined;
use cobaltite_ir::{Condition, FileId, Operation, Place};

use crate::syntax::{position, Result};
use crate::texts::quoted;
use crate::{key, Translator};

impl Translator<'_> {
    /// Whether a file of the program can have undefined bytes.
    pub fn tracks_undefined(&self) -> bool {
        undefined::has_tracked(self.ir)
    }

    /// Whether READ can leave bytes of the record area of this file undefined.
    pub fn tracks_file(&self, file: FileId) -> bool {
        undefined::tracks(&self.ir.rules, &self.ir.files[file])
    }

    /// The `Cobol.Area` with the bytes of a place which can have undefined ones, if it can.
    pub fn watched_area(&mut self, p: &Place) -> Result<Option<String>> {
        if !undefined::is_watched(self.ir, p) {
            return Ok(None);
        }
        let Some(item) = p.item else { return self.no(format!("{}, which a shorter record can leave undefined", p.name)) };
        if p.slides.is_some() || (p.cut.is_some() && p.part.is_some()) {
            return self.no(format!("{}, which a shorter record can leave undefined, with an OCCURS DEPENDING ON", p.name));
        }
        let Some(cut) = &p.cut else { return self.area_of(item, p).map(Some) };
        let length = self.length_after(0, p, cut)?;
        let whole = self.area_of(item, &Place { cut: None, ..p.clone() })?;
        Ok(Some(format!("{whole}.part(1, {length})")))
    }

    /// The statements which check that these places do not have undefined bytes.
    pub fn check_places(&mut self, places: &[&Place]) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for p in places {
            if let Some(area) = self.watched_area(p)? {
                let line = format!("Cobol.used({area}, {});", quoted(p.name.as_bytes()));
                if !out.contains(&line) {
                    out.push(line);
                }
            }
        }
        Ok(out)
    }

    /// The same as a condition which is true, for what is evaluated right after it.
    pub fn condition_checks(&mut self, c: &Condition) -> Result<Option<String>> {
        if !self.tracks_undefined() {
            return Ok(None);
        }
        // The name of a condition with several values is one method, whose first comparison
        // uses the item.
        let mut first = c;
        while let Condition::Or(a, _) | Condition::And(a, _) = first {
            first = a;
        }
        let checks = self.check_places(&undefined::condition_uses(first))?;
        if checks.is_empty() {
            return Ok(None);
        }
        let all: Vec<String> = checks.iter().map(|c| c.replace("Cobol.used(", "Cobol.defined(").trim_end_matches(';').to_string()).collect();
        Ok(Some(all.join(" && ")))
    }

    /// Before a statement: forgets the marks, or checks what its operations use.
    pub fn undefined_before(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !self.tracks_undefined() {
            return Ok(());
        }
        let operations = self.operations(s);
        let ends = self.ends.get(&key(&position(s))).cloned().unwrap_or_default();
        if !operations.iter().all(|o| undefined::is_followed(o)) || !ends.iter().all(|e| undefined::end_is_followed(e)) {
            self.method.line("Cobol.forget();");
            return Ok(());
        }
        // What READ INTO moves is what was read.
        if operations.iter().any(|o| matches!(o, Operation::Read { .. })) {
            return Ok(());
        }
        let mut used: Vec<Cow<Place>> = Vec::new();
        let mut set: Vec<&Place> = Vec::new();
        let same = |a: &Place, b: &Place| format!("{a:?}") == format!("{b:?}");
        for o in &operations {
            // A place which `used` cut is one without a reference modification.
            let whole = |p: &Cow<Place>| match p {
                Cow::Owned(p) => Place { part: None, ..p.clone() },
                Cow::Borrowed(p) => Place::clone(p),
            };
            used.extend(undefined::used(o).into_iter().filter(|p| !set.iter().any(|s| same(s, &whole(p)))));
            set.extend(changed(o));
        }
        for e in &ends {
            used.extend(undefined::end_uses(e).into_iter().map(Cow::Borrowed));
        }
        let used: Vec<&Place> = used.iter().map(|p| &**p).collect();
        for line in self.check_places(&used)? {
            self.method.line(line);
        }
        Ok(())
    }

    /// After a statement: INITIALIZE puts something into all of its items.
    pub fn undefined_after(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !self.tracks_undefined() {
            return Ok(());
        }
        for o in self.operations(s) {
            if let Operation::Fill { to, .. } = o {
                if let Some(area) = self.watched_area(to)? {
                    self.method.line(format!("Cobol.defines({area});"));
                }
            }
        }
        Ok(())
    }

    /// After READ has put a record into the area `area`.
    pub fn read_to(&self, file: FileId, area: &str) -> Option<String> {
        let name = &self.fields.files[file];
        let file_name = quoted(self.ir.files[file].name.as_bytes());
        self.tracks_file(file).then(|| format!("Cobol.readTo({area}, {name}.length(), {file_name});"))
    }

    /// Before WRITE or REWRITE: what checks the part of the record which is written.
    pub fn writing(&mut self, record: &Place) -> Result<String> {
        Ok(match self.watched_area(record)? {
            Some(area) => format!("checking({area}, {}).", quoted(record.name.as_bytes())),
            None => String::new(),
        })
    }
}

/// What an operation puts something into.
fn changed(o: &Operation) -> Vec<&Place> {
    match o {
        Operation::Move { to, .. } => to.iter().collect(),
        Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
        Operation::Divide { quotient, remainder, .. } => vec![&quotient.to, remainder],
        Operation::Fill { to, .. } => vec![to],
        _ => Vec::new(),
    }
}

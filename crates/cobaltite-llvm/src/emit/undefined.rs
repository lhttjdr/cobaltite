//! Bytes of record areas which READ left undefined, by the rules of `cobaltite_ir::undefined`.
//! Only programs with a file which can have them call the runtime for that.

use std::collections::HashSet;

use cobaltite_ir::undefined::{self, At};
use cobaltite_ir::{Condition, End, Operation, Place, Position, Program};

use super::Gen;

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare void @cbl_forget(ptr)
declare void @cbl_used(ptr, ptr, i64, i32)
declare void @cbl_defines(ptr, ptr, i64)
declare void @cbl_writing(ptr, i32)
declare void @cbl_read_marks(ptr)
";

/// The statements before which a program forgets the marks, if a file of it can have them.
pub(super) fn tracked(p: &Program) -> Option<HashSet<At>> {
    undefined::has_tracked(p).then(|| undefined::forgetting(p))
}

impl Gen<'_> {
    fn program_tracks(&self) -> bool {
        undefined::has_tracked(&self.programs[self.program])
    }

    /// Checks the places which are used, of those which can have undefined bytes.
    fn check_used(&mut self, places: &[&Place]) {
        let program = &self.programs[self.program];
        let watched: Vec<&Place> = places.iter().copied().filter(|p| undefined::is_watched(program, p)).collect();
        for p in watched {
            let a = self.place(p);
            let name = self.text(&p.name);
            self.line(format!("call void @cbl_used(ptr %ctx, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
        }
    }

    pub(super) fn before_operation(&mut self, operation: &Operation, position: &Position, forgetting: Option<&HashSet<At>>) {
        let Some(forgetting) = forgetting else { return };
        if forgetting.contains(&undefined::at(position)) {
            self.line("call void @cbl_forget(ptr %ctx)");
            return;
        }
        self.check_used(&undefined::used(operation).iter().map(|p| &**p).collect::<Vec<_>>());
        if let Operation::Write { record, .. } | Operation::Rewrite { record, .. } = operation {
            if undefined::is_watched(&self.programs[self.program], record) {
                let name = self.text(&record.name);
                self.line(format!("call void @cbl_writing(ptr %ctx, i32 {name})"));
            }
        }
    }

    pub(super) fn after_operation(&mut self, operation: &Operation, tracks: bool) {
        if !tracks {
            return;
        }
        match operation {
            Operation::Fill { to, .. } => {
                let a = self.place(to);
                self.line(format!("call void @cbl_defines(ptr %ctx, ptr {}, i64 {})", a.ptr, a.len));
            }
            Operation::Read { file, .. } => {
                let p = &self.programs[self.program];
                if undefined::tracks(&p.rules, &p.files[*file]) {
                    self.line("call void @cbl_read_marks(ptr %ctx)");
                }
            }
            _ => {}
        }
    }

    pub(super) fn before_end(&mut self, end: &End, tracks: bool) {
        if !tracks {
            return;
        }
        if !undefined::end_is_followed(end) {
            self.line("call void @cbl_forget(ptr %ctx)");
        } else {
            self.check_used(&undefined::end_uses(end));
        }
    }

    /// Before a comparison or a class condition is evaluated.
    pub(super) fn before_condition(&mut self, c: &Condition) {
        if self.program_tracks() {
            self.check_used(&undefined::condition_uses(c));
        }
    }
}

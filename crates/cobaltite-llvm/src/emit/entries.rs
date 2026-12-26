//! [MF] CALL of an entry point which an ENTRY statement sets (HRLHLHPDF902 of Visual COBOL 11.0), as
//! the interpreter's `call_entry` does it. The function of the program, `@p<i>`, starts at the
//! entry point `k` when it gets `-2 - k` as `%declarative`, through the block `entering`; the
//! runtime checks that the program was called before (HRPGRHPROG03), with
//! `cobaltite_runtime::programs`, which the interpreter goes by too.

use cobaltite_ir::{BlockId, Convention, Program, Returning};

use super::{CallArguments, Gen};

/// What `%declarative` is for a call of entry point `k`.
pub(super) fn entering_value(k: usize) -> i32 {
    -2 - k as i32
}

impl Gen<'_> {
    /// A CALL of entry point `k` of program `id`; `is_literal`: its name is known when it is compiled. The
    /// arguments are not passed: an ENTRY with USING is refused.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn call_entry(&mut self, id: usize, k: usize, is_literal: bool, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, convention: Convention, then: &str) {
        // [MF] The call convention 1024: an ENTRY with RETURNING is refused.
        let returning = match self.returning_first(id, false, is_literal, convention, arguments, returning) {
            Ok(Some(all)) => all.returning(returning),
            Ok(None) => returning,
            Err(text) => return self.fail(&text),
        };
        self.line(format!("call void @cbl_entered(ptr %ctx, i32 {id}, i32 {k})"));
        self.entry_called = Some(k);
        self.call_found_to(id, true, true, CallArguments::Arguments(&[]), returning, then);
    }

    /// Before what a CALL of a name which no program has does next: the entry point which the name
    /// in `name` stands for, if there is one, which is found when the CALL is executed. Goes on in
    /// a new block if there is none.
    pub(super) fn call_entry_named(&mut self, name: &str, len: &str, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, convention: Convention, then: BlockId) {
        let all: Vec<(usize, usize)> = self.programs.iter().enumerate().filter(|(_, p)| p.parent.is_none()).flat_map(|(i, p)| (0..p.entries.len()).map(move |k| (i, k))).collect();
        if all.is_empty() {
            return;
        }
        let program = self.alloca("i32");
        let k = self.call("i32", "cbl_find_entry", &format!("ptr %ctx, ptr {name}, i64 {len}, i1 true, ptr {program}"));
        let id = self.value();
        self.line(format!("{id} = load i32, ptr {program}"));
        // The program and the entry point in one number.
        let both = self.value();
        let count = self.programs.iter().map(|p| p.entries.len()).max().unwrap_or(0) as i64;
        self.line(format!("{both} = mul i32 {id}, {count}"));
        let which = self.value();
        self.line(format!("{which} = add i32 {both}, {k}"));
        let labels: Vec<String> = all.iter().map(|_| self.label()).collect();
        let cases: String = all.iter().zip(&labels).map(|((i, k), l)| format!(" i32 {}, label %{l}", *i as i64 * count + *k as i64)).collect();
        let (missing, found) = (self.label(), self.label());
        let is_none = self.value();
        self.line(format!("{is_none} = icmp slt i32 {k}, 0"));
        self.line(format!("br i1 {is_none}, label %{missing}, label %{found}"));
        self.start(&found);
        self.line(format!("switch i32 {which}, label %{missing} [{cases} ]"));
        for ((i, k), label) in all.into_iter().zip(labels) {
            self.start(&label);
            self.call_entry(i, k, false, arguments, returning, convention, &format!("b{then}"));
        }
        self.start(&missing);
    }

    /// The block `entering`, which goes to the entry point which the call is for, or else to
    /// `first`; none if the program has no entry points.
    pub(super) fn entering(&mut self, p: &Program, first: &str) -> Option<String> {
        if p.entries.is_empty() {
            return None;
        }
        self.start("entering");
        let cases: String = p.entries.iter().enumerate().map(|(k, e)| format!(" i32 {}, label %b{}", entering_value(k), e.start)).collect();
        self.line(format!("switch i32 %declarative, label %{first} [{cases} ]"));
        Some("entering".to_string())
    }
}

//! Hitachi OpenTP1: a CALL of a program of OpenTP1 in a compiled program, with `[opentp1]` in
//! the description of the input, is made by the runtime (`cobaltite_native::opentp1`) with
//! `cobaltite_description::opentp1`, as `cobaltite run` makes it (opentp1.md, "Compiled
//! programs: the single-process base (S1)").

use cobaltite_ir::programs::can_find;
use cobaltite_ir::{BlockId, End, Operand};
use cobaltite_native::opentp1;
use cobaltite_runtime::programs::By;

use super::described_args::CallArguments;
use super::Gen;

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare i32 @cbl_opentp1_call_kind(ptr, ptr, i64)
declare void @cbl_opentp1_refused_call(ptr, ptr, i64) noreturn
declare void @cbl_opentp1_call(ptr, i32, ptr, i64, ptr, ptr, ptr, ptr, ptr, i64, i64, ptr, i64)
";

impl Gen<'_> {
    /// The CALLs of programs of OpenTP1 by a literal which a description with `[opentp1]` refuses
    /// before the run starts, as the interpreter's `opentp1::refused_call` finds them: for the
    /// runtime, which leaves out those that `calls` of the description answers.
    pub(super) fn opentp1_refused(&mut self) {
        let programs = self.programs;
        for (i, program) in programs.iter().enumerate() {
            for b in &program.blocks {
                let End::Call { program: Operand::Text(name), letters, .. } = &b.end else { continue };
                let Ok(name) = std::str::from_utf8(name) else { continue };
                let Some(text) = opentp1::refused_program(name) else { continue };
                let (name, dynamic) = (name.trim(), !program.calls_statically);
                let is_program = can_find(programs, i, By::Call, (name, cobaltite_ir::second_name(letters)), dynamic);
                if is_program {
                    continue;
                }
                let position = self.t.position(&b.end_position, &self.sources[i]);
                self.t.meta.opentp1_refused.push((position, name.to_string(), text));
            }
        }
        if let Some((i, position, text)) = cobaltite_ir::chains::refused_with_opentp1(programs) {
            self.t.meta.opentp1_chain = Some((self.t.position(&position, &self.sources[i]), text));
        }
    }

    /// A CALL of a program which is not there, which can be one of OpenTP1: `literal` is its name
    /// if it is not in an item. If the runtime makes it, the program goes on to `then`; if it is a
    /// refused program called by an item or a pointer, the runtime ends the run; if not, to what
    /// comes after this.
    pub(super) fn opentp1_call(&mut self, name: &str, length: &str, literal: Option<&str>, arguments: &[cobaltite_ir::Argument], returning: Option<&cobaltite_ir::Returning>, then: BlockId) {
        if literal.is_some_and(|n| opentp1::program(n).is_none()) {
            return;
        }
        let (yes, no, refused) = (self.label(), self.label(), self.label());
        let kind = self.call("i32", "cbl_opentp1_call_kind", &format!("ptr %ctx, ptr {name}, i64 {length}"));
        self.line(format!("switch i32 {kind}, label %{no} [ i32 1, label %{yes} i32 2, label %{refused} ]"));
        self.start(&yes);
        self.returning_from(name, length, returning);
        self.eib_outside(false, name, length, false, arguments);
        let CallArguments { ptrs, lens, sizes, kinds, names, count, omitted } = self.call_arguments(arguments);
        let program = self.program;
        self.line(format!(
            "call void @cbl_opentp1_call(ptr %ctx, i32 {program}, ptr {name}, i64 {length}, ptr {ptrs}, ptr {lens}, ptr {sizes}, ptr {kinds}, ptr {names}, i64 {count}, i64 {}, ptr %args, i64 %count)",
            omitted as i64
        ));
        let then = self.to(then);
        self.line(format!("br label %{then}"));
        self.start(&refused);
        self.line(format!("call void @cbl_opentp1_refused_call(ptr %ctx, ptr {name}, i64 {length})"));
        self.line("unreachable");
        self.start(&no);
    }
}

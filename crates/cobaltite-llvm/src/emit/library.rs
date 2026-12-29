//! [MF] CALL of the routines of the run-time library which are executed (`cobaltite_native::library`;
//! design/mf-library-text-logic.md).

use cobaltite_ir::{undefined, Argument, BlockId, Passing, Place, Returning};
use cobaltite_native::library::{LibraryMeta, RefusedRoutine};
use cobaltite_rules::libraries::{all_executed, executed, Library};

use super::Gen;

/// The functions of the runtime for it, and an argument (`cobaltite_native::library::Argument`).
pub(super) const DECLARATIONS: &str = "\
%library.argument = type { ptr, i64, i64, i32, i32 }
declare zeroext i1 @cbl_library_is(ptr, i32, i32, ptr, i64)
declare void @cbl_library_call(ptr, i32, i32, ptr, i64, ptr, i64, ptr, i64, i32, i1 zeroext)
";

impl Gen<'_> {
    /// The CALLs by a literal which are refused before the run, for the runtime, which knows the description of the input.
    pub(super) fn library_refused(&mut self) {
        for r in cobaltite_ir::library::refused_routines(self.programs) {
            let position = self.t.position(&r.position, &self.sources[r.program]);
            self.t.meta.library_refused.push(RefusedRoutine { program: r.program as u32, position, name: r.name, text: r.text });
        }
    }

    /// A CALL of a program which is not there, which can be one of a routine: `literal` is its name if it is not in an item. If
    /// it is, the routine is executed, and the program goes on to `then`; if not, to what comes after this.
    pub(super) fn library_call(&mut self, name: &str, length: &str, literal: Option<&str>, arguments: &[Argument], returning: Option<&Returning>, then: BlockId) {
        let programs = self.programs;
        let program = &programs[self.program];
        if program.library != Some(Library::MicroFocus) || literal.is_some_and(|n| executed(program.library, n).is_none()) {
            return;
        }
        let is_followed = |p: &Place| program.follows_statuses && undefined::is_watched(program, p);
        let follows_status = match returning {
            Some(Returning::Item(to)) => is_followed(to),
            Some(Returning::Nothing) => false,
            None => is_followed(&program.return_code),
        };
        let follows_arguments = arguments.iter().map(|a| !matches!(a.passing, Passing::Omitted) && !a.is_copy && is_followed(&a.place)).collect();
        let refused = all_executed().iter().filter_map(|e| Some((e.routine.name.to_string(), cobaltite_ir::library::refused_call(program, e, arguments, returning)?)));
        let meta = LibraryMeta { refused: refused.collect(), follows_status, follows_arguments };
        // No routine has such arguments: the run ends at the CALL if it is one, and none is executed.
        let is_never = meta.refused.len() == all_executed().len();
        let index = self.t.meta.library.len();
        self.t.meta.library.push(meta);
        let caller = self.program;
        let (yes, no) = (self.label(), self.label());
        let is = self.call("i1", "cbl_library_is", &format!("ptr %ctx, i32 {caller}, i32 {index}, ptr {name}, i64 {length}"));
        self.line(format!("br i1 {is}, label %{yes}, label %{no}"));
        self.start(&yes);
        if is_never {
            self.line("unreachable");
            self.start(&no);
            return;
        }
        self.eib_outside(false, name, length, false, arguments);
        let count = arguments.len();
        let all = self.alloca(&format!("[{} x %library.argument]", count.max(1)));
        for (i, a) in arguments.iter().enumerate() {
            let (ptr, size, room) = if matches!(a.passing, Passing::Omitted) {
                ("null".to_string(), "0".to_string(), "0".to_string())
            } else {
                let item = self.place(&a.place);
                // Nothing comes after a copy which was made for the call.
                let room = if a.is_copy { item.len.clone() } else { self.argument_range(a).1 };
                (item.ptr, item.len, room)
            };
            let kind = self.t.kind(&a.place.kind);
            let text = self.text(&a.place.name);
            for (field, ty, value) in [(0, "ptr", ptr), (1, "i64", size), (2, "i64", room), (3, "i32", kind.to_string()), (4, "i32", text.to_string())] {
                let at = self.value();
                self.line(format!("{at} = getelementptr %library.argument, ptr {all}, i64 {i}, i32 {field}"));
                self.line(format!("store {ty} {value}, ptr {at}"));
            }
        }
        let (status, size, kind, is_code) = match returning {
            Some(Returning::Item(to)) => {
                let at = self.place(to);
                (at.ptr, at.len, self.t.kind(&to.kind), false)
            }
            Some(Returning::Nothing) => ("null".to_string(), "0".to_string(), 0, false),
            None => {
                let code = &program.return_code;
                let Some((of, at)) = self.fixed(caller, code) else {
                    self.refuse("a RETURN-CODE which is not at a fixed place");
                    return;
                };
                let status = self.value();
                self.line(format!("{status} = getelementptr i8, ptr @m{of}, i64 {at}"));
                (status, code.size.to_string(), self.t.kind(&code.kind), true)
            }
        };
        self.line(format!("call void @cbl_library_call(ptr %ctx, i32 {caller}, i32 {index}, ptr {name}, i64 {length}, ptr {all}, i64 {count}, ptr {status}, i64 {size}, i32 {kind}, i1 zeroext {is_code})"));
        let then = self.to(then);
        self.line(format!("br label %{then}"));
        self.start(&no);
    }
}

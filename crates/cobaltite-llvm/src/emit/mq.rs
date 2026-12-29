//! IBM MQ: a CALL of the MQI in a compiled program, with `[mq]` in the description of the input,
//! is made by the runtime (`cobaltite_native::mq`) with `cobaltite_description::mq`, as
//! `cobaltite run` makes it (communication.md, "IBM MQ: the mode \"ibm-mq\"").

use cobaltite_native::mq;
use cobaltite_ir::programs::{find_entry, find_program};
use cobaltite_runtime::programs::By;
use cobaltite_ir::{BlockId, End, Operand, Passing};

use super::Gen;

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare zeroext i1 @cbl_is_mq_call(ptr, ptr, i64)
declare void @cbl_mq_call(ptr, i32, ptr, i64, ptr, ptr, ptr, ptr, ptr, i64, i64, ptr, i64)
";

impl Gen<'_> {
    /// The CALLs of the MQI by a literal which a description with `[mq]` refuses before the run
    /// starts, as the interpreter's `mq::refused_call` finds them: for the runtime, which leaves
    /// out those that `calls` of the description answers.
    pub(super) fn mq_refused(&mut self) {
        let programs = self.programs;
        for (i, program) in programs.iter().enumerate() {
            for b in &program.blocks {
                let End::Call { program: Operand::Text(name), arguments, .. } = &b.end else { continue };
                let Ok(name) = std::str::from_utf8(name) else { continue };
                let Some(call) = mq::call(name) else { continue };
                let (name, dynamic) = (name.trim(), !program.calls_statically);
                let is_program = !matches!(find_program(programs, i, By::Call, name, dynamic), Ok(None)) || !matches!(find_entry(programs, i, By::Call, name, dynamic), Ok(None));
                if is_program {
                    continue;
                }
                if let Some(text) = mq::refused_before(call, arguments.len()) {
                    let position = self.t.position(&b.end_position, &self.sources[i]);
                    self.t.meta.mq_refused.push((position, name.to_string(), text));
                }
            }
        }
    }

    /// A CALL of a program which is not there, which can be one of the MQI: `literal` is its name
    /// if it is not in an item. If the runtime makes it, the program goes on to `then`; if not, to
    /// what comes after this.
    pub(super) fn mq_call(&mut self, name: &str, length: &str, literal: Option<&str>, arguments: &[cobaltite_ir::Argument], returning: Option<&cobaltite_ir::Returning>, then: BlockId) {
        if literal.is_some_and(|n| mq::call(n).is_none()) {
            return;
        }
        let (yes, no) = (self.label(), self.label());
        let is = self.call("i1", "cbl_is_mq_call", &format!("ptr %ctx, ptr {name}, i64 {length}"));
        self.line(format!("br i1 {is}, label %{yes}, label %{no}"));
        self.start(&yes);
        self.returning_from(name, length, returning);
        self.eib_outside(false, name, length, false, arguments);
        let count = arguments.len();
        let n = count.max(1);
        let omitted: u64 = arguments.iter().take(64).enumerate().filter(|(_, a)| matches!(a.passing, Passing::Omitted)).map(|(i, _)| cobaltite_native::mq::MQ_OMITTED << i).sum();
        let (ptrs, lens, sizes) = (self.alloca(&format!("[{n} x ptr]")), self.alloca(&format!("[{n} x i64]")), self.alloca(&format!("[{n} x i64]")));
        let (kinds, names) = (self.alloca(&format!("[{n} x i32]")), self.alloca(&format!("[{n} x i32]")));
        for (i, a) in arguments.iter().enumerate() {
            // What the called program can reach, from the item on, and the item itself, as the
            // interpreter's `argument_range` and `range`; a null address for one which is OMITTED.
            let (ptr, len, size) = if matches!(a.passing, Passing::Omitted) {
                ("null".to_string(), "0".to_string(), "0".to_string())
            } else {
                let item = self.place(&a.place);
                let (ptr, len) = self.argument_range(a);
                (ptr, len, item.len)
            };
            let kind = self.t.kind(&a.place.kind);
            let text = self.text(&a.place.name);
            for (array, ty, value) in [(&ptrs, "ptr", ptr), (&lens, "i64", len), (&sizes, "i64", size), (&kinds, "i32", kind.to_string()), (&names, "i32", text.to_string())] {
                let at = self.value();
                self.line(format!("{at} = getelementptr [{n} x {ty}], ptr {array}, i64 0, i64 {i}"));
                self.line(format!("store {ty} {value}, ptr {at}"));
            }
        }
        let program = self.program;
        self.line(format!(
            "call void @cbl_mq_call(ptr %ctx, i32 {program}, ptr {name}, i64 {length}, ptr {ptrs}, ptr {lens}, ptr {sizes}, ptr {kinds}, ptr {names}, i64 {count}, i64 {}, ptr %args, i64 %count)",
            omitted as i64
        ));
        let then = self.to(then);
        self.line(format!("br label %{then}"));
        self.start(&no);
    }
}

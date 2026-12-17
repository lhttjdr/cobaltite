//! [MF] A test suite of the Micro Focus Unit Testing Framework, compiled: `@unit_enter`, by which
//! the runtime's `cbl_unit_test` calls the program and its entry points for `cobaltite test
//! --compiled` (GUID-E3D17BF8 of Visual COBOL 9.0 and 11.0), and CALL of the unit test routines
//! (GUID-D6AC86CD), as the interpreter's `call_unit_test` does them.

use cobaltite_ir::{Argument, BlockId, Passing};
use cobaltite_native::unit::{Routine, ROUTINES};

use super::Gen;

impl Gen<'_> {
    /// `@unit_enter(ctx, k)`: with -1, the first program as the main program, with what the
    /// command line gives it, and then `levels`, as `@main` has it; else its entry point `k`, as
    /// a CALL of it, which comes after that of the program.
    pub(super) fn unit_enter(&mut self, levels: String) -> String {
        let count = self.programs[0].entries.len();
        let mut out = String::from("define internal void @unit_enter(ptr %ctx, i32 %k) {\n");
        out.push_str("  %first = icmp slt i32 %k, 0\n  br i1 %first, label %program, label %entry\nprogram:\n");
        out.push_str("  %n = call i64 @cbl_parameters(ptr %ctx)\n  %pa = call ptr @cbl_parameter_addresses(ptr %ctx)\n  %pl = call ptr @cbl_parameter_lengths(ptr %ctx)\n");
        out.push_str("  call void @p0(ptr %ctx, ptr %pa, ptr %pl, i64 %n, i1 true, i32 -1)\n");
        out.push_str(&levels);
        out.push_str("  ret void\nentry:\n");
        if count > 0 {
            out.push_str("  call void @cbl_entered(ptr %ctx, i32 0, i32 %k)\n");
            out.push_str("  %ptrs = alloca [1 x ptr]\n  %lens = alloca [1 x i64]\n  %declarative = sub i32 -2, %k\n");
            out.push_str("  call void @p0(ptr %ctx, ptr %ptrs, ptr %lens, i64 0, i1 false, i32 %declarative)\n");
        }
        out.push_str("  ret void\n}\n\n");
        out
    }

    /// Before what else a CALL of a name which no program has can be: a unit test routine, if
    /// the name in `name` is one, which is found when the CALL is executed. Goes on in a new block
    /// if it is not.
    pub(super) fn unit_call(&mut self, name: &str, length: &str, literal: Option<&str>, arguments: &[Argument], then: BlockId) {
        let all: Vec<(usize, &Routine)> = ROUTINES.iter().enumerate().filter(|(_, r)| literal.is_none_or(|n| n.eq_ignore_ascii_case(r.name))).collect();
        if all.is_empty() {
            return;
        }
        let which = self.call("i32", "cbl_unit_is", &format!("ptr {name}, i64 {length}"));
        let none = self.label();
        let labels: Vec<String> = all.iter().map(|_| self.label()).collect();
        let cases: String = all.iter().zip(&labels).map(|((i, _), l)| format!(" i32 {i}, label %{l}")).collect();
        self.line(format!("switch i32 {which}, label %{none} [{cases} ]"));
        for ((_, routine), label) in all.into_iter().zip(labels) {
            self.start(&label);
            self.unit_routine(routine, arguments, then);
        }
        self.start(&none);
    }

    /// CALL of `routine`, with the checks of the interpreter, in their order.
    fn unit_routine(&mut self, routine: &Routine, arguments: &[Argument], then: BlockId) {
        let name = routine.name;
        let Some(with_length) = routine.with_length else {
            // For data-driven tests, which are not run (GUID-232346CA, GUID-80E9EDC2).
            return self.fail(&format!("not supported: CALL \"{name}\", which loads a file for data-driven tests, which `cobaltite test` does not run"));
        };
        let g = self.bytes_global(name.as_bytes());
        self.line(format!("call void @cbl_unit_routine(ptr %ctx, ptr {g}, i64 {})", name.len()));
        let args: Vec<&Argument> = arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).collect();
        let count = if with_length { 2 } else { 1 };
        if args.len() != count || arguments.len() != count {
            return self.fail(&format!("CALL \"{name}\" needs {count} argument{}, not {}", if count == 1 { "" } else { "s" }, arguments.len()));
        }
        if !matches!(args[0].passing, Passing::Reference) {
            return self.fail(&format!("CALL \"{name}\" takes the message by reference"));
        }
        if with_length && !matches!(args[1].passing, Passing::Value(_)) {
            return self.fail(&format!("CALL \"{name}\" takes the length of the message by value"));
        }
        let (ptr, len) = self.argument_range(args[0]);
        let what = self.bytes_global(args[0].place.name.as_bytes());
        let what_len = args[0].place.name.len();
        if with_length {
            let length = self.place(&args[1].place);
            let kind = self.t.kind(&args[1].place.kind);
            self.line(format!(
                "call void @cbl_unit_fail(ptr %ctx, ptr {g}, i64 {}, ptr {ptr}, i64 {len}, ptr {what}, i64 {what_len}, i32 {kind}, ptr {}, i64 {})",
                name.len(),
                length.ptr,
                length.len
            ));
        } else {
            self.line(format!("call void @cbl_unit_fail_z(ptr %ctx, ptr {g}, i64 {}, ptr {ptr}, i64 {len}, ptr {what}, i64 {what_len})", name.len()));
        }
        let then = self.to(then);
        self.line(format!("br label %{then}"));
    }
}

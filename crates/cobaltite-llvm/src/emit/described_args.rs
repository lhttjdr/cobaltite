//! The argument arrays of a CALL which a description of the input tells about (IBM MQ in `mq.rs`
//! and OpenTP1 in `opentp1.rs`), as the runtime takes them (`crate::args`).

use cobaltite_ir::Passing;

use super::Gen;

/// The places of the arrays of a CALL, its number of arguments and the bits of those which are
/// OMITTED. The runtime's function takes them after the name.
pub(super) struct CallArguments {
    pub ptrs: String,
    pub lens: String,
    pub sizes: String,
    pub kinds: String,
    pub names: String,
    pub count: usize,
    pub omitted: u64,
}

impl Gen<'_> {
    /// Fills the arrays for `arguments`: each at `ptrs` with `lens` bytes which the called program
    /// can reach (as `argument_range`), the item itself `sizes` bytes long, of the kind `kinds` and
    /// the name `names` (in `Meta::texts`); those which are OMITTED have their bit
    /// `cobaltite_native::args::OMITTED` in `omitted` (the `i`th at bit `i`) and a null address.
    pub(super) fn call_arguments(&mut self, arguments: &[cobaltite_ir::Argument]) -> CallArguments {
        let count = arguments.len();
        let n = count.max(1);
        let omitted: u64 = arguments
            .iter()
            .take(64)
            .enumerate()
            .filter(|(_, a)| matches!(a.passing, Passing::Omitted))
            .map(|(i, _)| cobaltite_native::args::OMITTED << i)
            .sum();
        let (ptrs, lens, sizes) = (self.alloca(&format!("[{n} x ptr]")), self.alloca(&format!("[{n} x i64]")), self.alloca(&format!("[{n} x i64]")));
        let (kinds, names) = (self.alloca(&format!("[{n} x i32]")), self.alloca(&format!("[{n} x i32]")));
        for (i, a) in arguments.iter().enumerate() {
            // What the called program can reach, from the item on, and the item itself, as the
            // interpreter's `argument_range` and `range`; a null address for one which is OMITTED.
            let (ptr, len, size) = if matches!(a.passing, Passing::Omitted) {
                ("null".to_string(), "0".to_string(), "0".to_string())
            } else {
                let item = self.place(&a.place);
                let (ptr, len, _) = self.argument_range(a);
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
        CallArguments { ptrs, lens, sizes, kinds, names, count, omitted }
    }
}

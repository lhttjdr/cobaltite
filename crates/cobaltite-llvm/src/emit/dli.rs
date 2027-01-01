//! EXEC DLI: the runtime executes a command with `cobaltite_description::dli::exec`, as the
//! interpreter does. As for EXEC CICS, the code gives with each command a function of its own,
//! `@dli<n>`, which finds where an option of it is when the runtime uses it.

use cobaltite_ir::{Argument, BlockId, Dli, DliValue, Expression, Operand, Place, Returning};
use cobaltite_native::cics::{CicsPlace, Compiled, NameOf, NumberOf};
use cobaltite_native::dli::DliMeta;
use cobaltite_runtime::dli::{Command, Condition, Segment, Value};
use cobaltite_runtime::{Kind, Repr};

use super::cics::Entry;
use super::Gen;

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare void @cbl_dli(ptr, i32, ptr, ptr)
declare zeroext i1 @cbl_is_dli(ptr, ptr, i64)
declare void @cbl_dli_call(ptr, ptr, i64, ptr, ptr, ptr, i64, i32)
";

/// The places which the function of a command finds.
#[derive(Default)]
struct Entries {
    all: Vec<Entry>,
    /// Why the command cannot be compiled.
    refused: Option<String>,
}

impl Entries {
    fn add(&mut self, e: Entry) -> u32 {
        self.all.push(e);
        self.all.len() as u32 - 1
    }

    fn name(&mut self, operand: &Operand) -> NameOf {
        match operand {
            Operand::Item(p) => NameOf::Item(self.add(Entry::Place(p.clone()))),
            Operand::Text(t) => NameOf::Bytes(t.clone()),
            _ => {
                self.refused = Some("a name in EXEC DLI which is not an item or a literal".into());
                NameOf::Bytes(Vec::new())
            }
        }
    }

    fn number(&mut self, e: &Expression) -> NumberOf {
        let item = match e {
            Expression::Item(p) => Some(self.add(Entry::Place(p.clone()))),
            _ => None,
        };
        NumberOf { value: self.add(Entry::Number(e.clone())), item }
    }

    fn area(&mut self, a: &Argument) -> u32 {
        self.add(Entry::Area(a.clone()))
    }

    fn value(&mut self, v: &DliValue) -> Value<Compiled> {
        match v {
            Value::None => Value::None,
            Value::Text(o) => Value::Text(self.name(o)),
            Value::Area(a) => Value::Area(self.area(a)),
            Value::Number(e) => Value::Number(self.number(e)),
        }
    }

    fn place(&mut self, p: &Place) -> u32 {
        self.add(Entry::Place(p.clone()))
    }
}

impl Gen<'_> {
    pub(super) fn dli(&mut self, c: &Dli, then: BlockId) {
        let mut e = Entries::default();
        let pcb = c.pcb.as_ref().map(|n| e.number(n));
        let segments = c
            .segments
            .iter()
            .map(|s| Segment::<Compiled> {
                name: e.value(&s.name),
                is_first: s.is_first,
                is_last: s.is_last,
                is_current: s.is_current,
                lock: s.lock.as_ref().map(|v| e.value(v)),
                sets_parent: s.sets_parent,
                area: s.area.as_ref().map(|a| e.area(a)),
                length: s.length.as_ref().map(|n| e.number(n)),
                conditions: s
                    .conditions
                    .iter()
                    .map(|all| {
                        all.iter()
                            .map(|c| Condition { field: c.field.clone(), operator: c.operator.clone(), value: e.name(&c.value), length: c.length.as_ref().map(|n| e.number(n)) })
                            .collect()
                    })
                    .collect(),
                keys: s.keys.as_ref().map(|(a, n)| (e.area(a), n.as_ref().map(|n| e.number(n)))),
            })
            .collect();
        let options = c.options.iter().map(|(name, v)| (name.clone(), e.value(v))).collect();
        let block = e.place(&c.block);
        if let Some(what) = e.refused {
            return self.unsupported(&what);
        }
        let command = Command::<Compiled> { text: c.text.clone(), command: c.command, pcb, segments, options, block };
        let places = e
            .all
            .iter()
            .map(|e| match e {
                Entry::Place(p) | Entry::Area(Argument { place: p, .. }) => CicsPlace { name: p.name.clone(), kind: self.t.kind(&p.kind), size: p.size as u64 },
                // A number has no kind of its own.
                Entry::Number(_) | Entry::Subscript { .. } => CicsPlace { name: String::new(), kind: u32::MAX, size: 0 },
            })
            .collect();
        let index = self.t.meta.dli.len();
        self.t.meta.dli.push(DliMeta { command, program: self.program as u32, places });
        let env = self.call_env();
        self.dli_locators.push((index, e.all));
        self.line(format!("call void @cbl_dli(ptr %ctx, i32 {index}, ptr @dli{index}, ptr {env})"));
        let then = self.to(then);
        self.line(format!("br label %{then}"));
    }
}

impl Gen<'_> {
    /// A CALL of a program which is not there, whose name is at `name`, `length` bytes: if it is
    /// one of DL/I, as the interpreter's `call_dli` tells, the runtime does it and the program
    /// goes on to `then`; else the code after this is for the other calls.
    pub(super) fn dli_call(&mut self, name: &str, length: &str, arguments: &[Argument], returning: Option<&Returning>, then: BlockId) {
        let (yes, no) = (self.label(), self.label());
        let is = self.call("i1", "cbl_is_dli", &format!("ptr %ctx, ptr {name}, i64 {length}"));
        self.line(format!("br i1 {is}, label %{yes}, label %{no}"));
        self.start(&yes);
        self.returning_from(name, length, returning);
        self.eib_outside(false, name, length, false, arguments);
        // A count of the rest can come first, as a binary fullword: only its item, which the runtime reads.
        let kind = match arguments.first() {
            Some(first) if matches!(&*first.place.kind, Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_) | Repr::Packed | Repr::UnsignedPacked | Repr::Decimal)) => self.t.kind(&first.place.kind),
            _ => u32::MAX,
        };
        let count = arguments.len();
        let n = count.max(1);
        let (ptrs, lens, names) = (self.alloca(&format!("[{n} x ptr]")), self.alloca(&format!("[{n} x i64]")), self.alloca(&format!("[{n} x i32]")));
        for (i, a) in arguments.iter().enumerate() {
            let (ptr, len) = if i == 0 && kind != u32::MAX {
                let item = self.place(&a.place);
                (item.ptr, item.len)
            } else {
                let (p, l, _) = self.argument_range(a);
                (p, l)
            };
            let text = self.text(&a.place.name).to_string();
            for (array, ty, value) in [(&ptrs, "ptr", &ptr), (&lens, "i64", &len), (&names, "i32", &text)] {
                let at = self.value();
                self.line(format!("{at} = getelementptr [{n} x {ty}], ptr {array}, i64 0, i64 {i}"));
                self.line(format!("store {ty} {value}, ptr {at}"));
            }
        }
        self.line(format!("call void @cbl_dli_call(ptr %ctx, ptr {name}, i64 {length}, ptr {ptrs}, ptr {lens}, ptr {names}, i64 {count}, i32 {})", kind as i32));
        let then = self.to(then);
        self.line(format!("br label %{then}"));
        self.start(&no);
    }
}

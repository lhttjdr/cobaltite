# Throwaway trial of the design of T1350, on top of T1350-feas/t1350.patch. Switches in FEAS: I index, T, S, F frames, M merge, O every place of a statement is own, P span, J Java start, W words
import re
def rd(p): return open(p).read()
def wr(p,s): open(p,"w").write(s)
def sub(p,a,b,n=1):
    s=rd(p); assert s.count(a)==n,(p,a[:70],s.count(a)); wr(p,s.replace(a,b))
I="crates/cobaltite-ir/src/"
for f in ("files","markup","exhibit","debugging","reports"):
    s=rd(I+f+".rs"); wr(I+f+".rs",re.sub(r"self\.(counter|temporary)\(",r"self.\1_st(",s))
sub(I+"sql.rs",'self.temporary("SQLCA"','self.temporary_st("SQLCA"')
sub(I+"dli.rs",'self.temporary("DL/I interface block"','self.temporary_st("DL/I interface block"')
sub(I+"statements.rs",'self.temporary(crate::RETURN_CODE_NUMBER','self.temporary_st(crate::RETURN_CODE_NUMBER')
sub(I+"objects.rs",'self.temporary("NIL"','self.temporary_st("NIL"')
sub(I+"pointers.rs",'self.temporary(name, size)','self.temporary_st(name, size)')
sub(I+"sections.rs",'self.temporary("(value)"','self.temporary_st("(value)"')
L=I+"lower.rs"
s=rd(L)
s=s.replace("..self.counter(name,","..self.counter_st(name,").replace('self.temporary("(length of the record, by RDW)"','self.temporary_st("(length of the record, by RDW)"').replace("self.counter(&p.indexes[i].name","self.counter_st(&p.indexes[i].name")
a="    pub fn counter(&mut self, name: &str, digits: u32) -> Place {"
assert a in s
s=s.replace(a,"""    pub fn counter(&mut self, name: &str, digits: u32) -> Place {
        let p = self.counter_st(name, digits);
        self.own_place(&p);
        p
    }
    pub fn temporary(&mut self, name: &str, size: usize) -> Place {
        let p = self.temporary_st(name, size);
        self.own_place(&p);
        p
    }
    fn own_place(&mut self, p: &Place) {
        if feas('O') && self.is_recursive && p.size > 0 {
            self.local.push(p.address..p.address + p.size);
        }
    }
    pub fn counter_st(&mut self, name: &str, digits: u32) -> Place {""")
s=s.replace("    pub fn temporary(&mut self, name: &str, size: usize) -> Place {\n        let place =","    pub fn temporary_st(&mut self, name: &str, size: usize) -> Place {\n        let place =")
s=s.replace("        self.feas_own(&place);\n","")
s=re.sub(r"    /// Trial of T1350\.\n    fn feas_own.*?\n    }\n\n","",s,flags=re.S)
s=s.replace("        FEAS_BODY.with(|b| b.set(true));\n","")
s=s.replace("thread_local! { static FEAS_BODY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }\n","")
a="            if feas('I') && (of == Section::LocalStorage || of == Section::Linkage && self.is_recursive) {"
assert a in s
s=s.replace(a,"            let rec = self.records.get(&p.record_of(p.indexes[i].item)).copied();\n            let is_own = rec.is_some_and(|r| r.0 == Area::Own && self.local.iter().any(|l| l.contains(&r.1)));\n            if feas('I') && (is_own || of == Section::LocalStorage || of == Section::Linkage && self.is_recursive) {\n                self.own_index_at.push(address);")
s=s.replace("    pub(crate) indexes: Vec<(Area, usize)>,","    pub(crate) indexes: Vec<(Area, usize)>,\n    pub(crate) own_index_at: Vec<usize>,")
s=s.replace("        indexes: Vec::new(),","        indexes: Vec::new(),\n        own_index_at: Vec::new(),",1)
a="let one = |((_, stride, max), value)| Subscript { value: if is_cut { last_digits(value, max) } else { value }, max, stride, within, is_asked: settings.checks_bounds };"
assert a in s
s=s.replace(a,"let one = |((_, stride, max), value)| Subscript { index: self.unset_index(&value, max), value: if is_cut { last_digits(value, max) } else { value }, max, stride, within, is_asked: settings.checks_bounds };")
a="    /// [MF] The bytes before the record at `start` which RDW fills"
assert a in s
s=s.replace(a,"""    fn unset_index(&self, e: &Expression, max: u64) -> Option<(String, i128)> {
        let place = match e {
            Expression::Item(p) => p,
            Expression::Binary { left, .. } => match &**left { Expression::Item(p) => p, _ => return None },
            _ => return None,
        };
        let owner = self.owner(place);
        if !feas('W') || place.item.is_some() || !matches!(place.area, Area::Own | Area::Outer(_)) || !owner.own_index_at.contains(&place.address) {
            return None;
        }
        let first = match owner.rules.first_value {
            FirstValue::Initialized => return None,
            v => { let b = v.byte(charset::local).unwrap_or_default(); if place.size == 2 { i16::from_ne_bytes([b; 2]) as i128 } else { i32::from_ne_bytes([b; 4]) as i128 } }
        };
        (first < 1 || first > max as i128).then(|| (place.name.clone(), first))
    }

"""+a,1)
wr(L,s)
for p in (I+"pointers.rs",I+"sql.rs","crates/cobaltite-java/src/statements.rs","crates/cobaltite-java/src/sql.rs","crates/cobaltite-interp/src/sql.rs","crates/cobaltite-java/src/markup.rs"):
    s=rd(p); s=re.sub(r"\bSubscript \{ value","Subscript { index: None, value",s); wr(p,s)
sub(I+"checks.rs","for Subscript { value, max: _, stride: _, within: _, is_asked: _ }","for Subscript { index: _, value, max: _, stride: _, within: _, is_asked: _ }")
sub(I+"lib.rs","    pub is_asked: bool,\n}\n\n#[derive(Clone, Debug)]\npub struct Part","    pub is_asked: bool,\n    pub index: Option<(String, i128)>,\n}\n\n#[derive(Clone, Debug)]\npub struct Part")
sub(I+"lib.rs","    pub fn is_local(&self, address: usize) -> bool {","""    pub fn own_span(&self) -> Range<usize> {
        let (a, b) = (self.local.iter().map(|r| r.start).min().unwrap_or(0), self.local.iter().map(|r| r.end).max().unwrap_or(0));
        if lower::feas('P') { a..b } else { 0..self.memory.len() }
    }
    pub fn is_local(&self, address: usize) -> bool {""")
R="crates/cobaltite-runtime/src/statements.rs"
sub(R,"/// The occurrence which a subscript with the value `n` stands for, from 0.\n","""/// TRIAL
pub fn not_set(n: i128, max: u64, name: &str, index: &str, first: i128) -> Option<String> {
    if first == 0 {
        return (n == 0).then(|| format!("a subscript of {name} is 0, and has to be from 1 to {max}: the index {index} is 0 until it is SET, and each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET {index} before {name} is used, such as SET {index} TO 1 at the start"));
    }
    ((n - first).unsigned_abs() <= max as u128).then(|| format!("the index {index} is used for {name}, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET {index} before {name} is used, such as SET {index} TO 1 at the start"))
}

/// The occurrence which a subscript with the value `n` stands for, from 0.
""")
T="crates/cobaltite-interp/src/lib.rs"
s=rd(T)
a="                None => self.evaluate(&s.value)?.to_integer(),\n            };\n"
assert s.count(a)==1
chk="            if let Some(text) = s.index.as_ref().zip(n).filter(|(_, n)| *n < 1 || *n > s.max as i128).and_then(|((i, first), n)| statements::not_set(n, s.max, %s, i, *first)) {\n                return Err(Problem::Text(cobaltite_runtime::end_of_run::error(text)));\n            }\n"
s=s.replace(a,a+chk%"&place.name")
a="                    let n = self.evaluate(&s.value)?.to_integer();\n"
assert s.count(a)==1
s=s.replace(a,a+chk%"&to.name")
for a,b in (("let own = if p.local.is_empty() { 0 } else { p.memory.len() };","let own = if p.local.is_empty() { 0 } else { p.own_span().len() };"),
("        self.for_calls += p.memory.len();","        let span = p.own_span();\n        self.for_calls += span.len();"),
("            self.memory.resize(start + p.memory.len(), 0);\n            start\n","            self.memory.resize(start + span.len(), 0);\n            start - span.start\n"),
("            self.for_calls -= self.programs[left.program].memory.len();\n            self.loaded","            self.for_calls -= self.programs[left.program].own_span().len();\n            self.loaded")):
    assert s.count(a)==1,a; s=s.replace(a,b)
wr(T,s)
sub("crates/cobaltite-interp/src/cics.rs","self.for_calls -= self.programs[left.program].memory.len();","self.for_calls -= self.programs[left.program].own_span().len();")
N="crates/cobaltite-native/src/"
s=rd(N+"programs.rs")
for a,b in (("        let own = p.local.iter().map(|&(_, end)| end as usize).max().unwrap_or(0);","        let own = crate::own_span(p).len();"),
("""        let size = local.iter().map(|&(_, end)| end).max().unwrap_or(0);
        ctx.activations[id].push(vec![0; size as usize].into_boxed_slice());
        ctx.activations[id].last_mut().expect("is there").as_mut_ptr()""","""        let _ = local;
        let span = crate::own_span(&ctx.meta.programs[id]);
        ctx.activations[id].push(vec![0; span.len()].into_boxed_slice());
        ctx.activations[id].last_mut().expect("is there").as_mut_ptr().wrapping_sub(span.start)"""),
("""    match ctx.activations[id as usize].last_mut() {
        Some(a) => a.as_mut_ptr(),""","""    let start = crate::own_span(&ctx.meta.programs[id as usize]).start;
    match ctx.activations[id as usize].last_mut() {
        Some(a) => a.as_mut_ptr().wrapping_sub(start),""")):
    assert s.count(a)==1,a; s=s.replace(a,b)
wr(N+"programs.rs",s)
sub(N+"args.rs","Some(a) => a.as_ptr() as usize,","Some(a) => (a.as_ptr() as usize).wrapping_sub(crate::own_span(&self.ctx.meta.programs[id]).start),")
sub(N+"described.rs","Some(a) => Ok(a.as_ptr() as usize),","Some(a) => Ok((a.as_ptr() as usize).wrapping_sub(crate::own_span(p).start)),")
sub(N+"pointers.rs","Some(own) => own.as_ptr() as usize,","Some(own) => (own.as_ptr() as usize).wrapping_sub(crate::own_span(&self.meta.programs[id]).start),")
s=rd(N+"lib.rs")
a="        Some(a) => a.as_ptr(),\n        None => memory,\n    }\n}"; assert s.count(a)==1
s=s.replace(a,"""        Some(a) => a.as_ptr().wrapping_sub(own_span(&ctx.meta.programs[id]).start),
        None => memory,
    }
}
pub(crate) fn own_span(p: &crate::meta::ProgramMeta) -> std::ops::Range<usize> {
    let (a, b) = (p.local.iter().map(|r| r.0).min().unwrap_or(0), p.local.iter().map(|r| r.1).max().unwrap_or(0));
    if std::env::var("FEAS").is_ok_and(|m| m.contains('P')) { a as usize..b as usize } else { 0..b as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cbl_index_not_set(ctx: *mut Ctx, lo: u64, hi: u64, max: u64, name: u32, index: u32, first: i64) {
    let ctx = &mut *ctx;
    let n = ((hi as u128) << 64 | lo as u128) as i128;
    if let Some(text) = statements::not_set(n, max, ctx.text(name), ctx.text(index), first as i128) {
        ctx.fail(&cobaltite_runtime::end_of_run::error(text))
    }
}
#[no_mangle]
pub unsafe extern "C" fn cbl_index_number_not_set(ctx: *mut Ctx, h: u32, max: u64, name: u32, index: u32, first: i64) {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return;
    }
    let Some(n) = integer(ctx, h).filter(|&n| n < 1 || n > max as i128) else { return };
    if let Some(text) = statements::not_set(n, max, ctx.text(name), ctx.text(index), first as i128) {
        ctx.not_there(&cobaltite_runtime::end_of_run::error(text))
    }
}""")
wr(N+"lib.rs",s)
E="crates/cobaltite-llvm/src/emit.rs"
sub(E,"declare void @cbl_reached(","declare void @cbl_index_not_set(ptr, i64, i64, i64, i32, i32, i64)\ndeclare void @cbl_index_number_not_set(ptr, i32, i64, i32, i32, i64)\ndeclare void @cbl_reached(")
sub(E,"        let (h, max) = (self.evaluate(&s.value), s.max);\n        if let Some(outside)","        let (h, max) = (self.evaluate(&s.value), s.max);\n        if let Some((index, first)) = &s.index {\n            let index = self.text(index);\n            self.line(format!(\"call void @cbl_index_number_not_set(ptr %ctx, i32 {h}, i64 {max}, i32 {name}, i32 {index}, i64 {first})\"));\n        }\n        if let Some(outside)")
sub("crates/cobaltite-llvm/src/emit/inline.rs","        self.line(format!(\"{hi} = trunc i128 {shifted} to i64\"));\n        if let Some(outside)","        self.line(format!(\"{hi} = trunc i128 {shifted} to i64\"));\n        if let (Some((index, first)), None) = (&s.index, &self.absent) {\n            let index = self.text(index);\n            self.line(format!(\"call void @cbl_index_not_set(ptr %ctx, i64 {lo}, i64 {hi}, i64 {max}, i32 {name}, i32 {index}, i64 {first})\"));\n        }\n        if let Some(outside)")
J="crates/cobaltite-java/src/"
sub(J+"data.rs","self.is_called() && self.fields.records.iter().any(|r| self.is_per_call(r.0) && !self.fields.hidden.contains(&r.0))","self.is_called() && (self.fields.records.iter().any(|r| self.is_per_call(r.0) && !self.fields.hidden.contains(&r.0)) || cobaltite_ir::lower::feas('J') && self.program.own_indexes.clone().any(|i| self.is_own_index(i)))")
sub(J+"data.rs","    /// Whether each call has a record of its own, as at first: LOCAL-STORAGE","    fn is_own_index(&self, i: usize) -> bool {\n        let record = self.record_of(self.program.indexes[i].item);\n        self.is_per_call(record) || self.program.items[record].section == Section::Linkage && self.ir.is_recursive\n    }\n\n    /// Whether each call has a record of its own, as at first: LOCAL-STORAGE")
sub(J+"data.rs","&& (of == Section::LocalStorage || of == Section::Linkage && self.ir.is_recursive) {","&& { let _ = of; self.is_own_index(i) } {")
# second round: the index is asked by the program of the statement; the words in Java
s=rd(L)
s=s.replace("Subscript { index: self.unset_index(&value, max), value:","Subscript { index: None, value:")
s=s.replace("    fn unset_index(&self","    pub(crate) fn with_unset(&self, mut p: Place) -> Place {\n        for s in &mut p.subscripts {\n            s.index = self.unset_index(&s.value, s.max);\n        }\n        p\n    }\n    fn unset_index(&self",1)
wr(L,s)
sub(I+"nested.rs","        self.by_length(place, length, name)\n","        self.by_length(place, length, name).map(|p| self.with_unset(p))\n")
s=rd(T); s=s.replace("return Err(Problem::Text(cobaltite_runtime::end_of_run::error(text)));","return Err(Problem::Text(if s.is_asked { cobaltite_runtime::end_of_run::error(text) } else { cobaltite_runtime::end_of_run::limit(text) }));"); wr(T,s)
sub(J+"places.rs","\n            indexes.push(match self.is_reached(item) && literal","""
            if let Some((index, first)) = &s.index {
                let n = self.number(&s.value)?;
                let code = format!("Cobol.indexed({}, {}, {}, \\"{index}\\", {first}L)", n.code, s.max, crate::encoded::quoted_text(&p.name));
                indexes.push(self.kept_index(code));
                continue;
            }
            indexes.push(match self.is_reached(item) && literal""")
sub(J+"places.rs","                _ => n.code,\n            });\n        }\n        // Where the record starts","""                _ => match &s.index {
                    Some((index, first)) => format!("Cobol.wasSet({}, {}, {name}, \\"{index}\\", {first}L)", n.code, s.max),
                    None => n.code,
                },
            });
        }
        // Where the record starts""")
sub(J+"Cobol.java","    /** A subscript outside its table, which the code of the program or the runtime found. */","""    static int indexed(long n, int max, String name, String index, long first) {
        return occurrence(wasSet(n, max, name, index, first), max, name);
    }

    static long wasSet(long n, int max, String name, String index, long first) {
        if (n < 1 || n > max) {
            String way = "each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET " + index + " before " + name + " is used, such as SET " + index + " TO 1 at the start";
            if (first == 0 && n == 0) {
                throw new OutsideTable("a subscript of " + name + " is 0, and has to be from 1 to " + max + ": the index " + index + " is 0 until it is SET, and " + way, true);
            }
            if (first != 0 && Math.abs(n - first) <= max) {
                throw new OutsideTable("the index " + index + " is used for " + name + ", but was not SET since this call began: " + way, true);
            }
        }
        return n;
    }

    /** A subscript outside its table, which the code of the program or the runtime found. */""")

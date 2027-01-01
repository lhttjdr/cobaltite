# on top of T1350d/trial.py. L: ALTER of each call; X: methods, segments, CICS; R: refused for IBM
def rd(p): return open(p).read()
def sub(p,a,b,n=1):
    s=rd(p); assert s.count(a)==n,(p,a[:80],s.count(a)); open(p,"w").write(s.replace(a,b))
O="crates/cobaltite-interp/src/objects.rs"
s=rd(O); a="(cobaltite_ir::lower::feas('L') && is_called_again).then("; assert s.count(a)==2
s=s.replace(a,"cobaltite_ir::lower::feas('L').then("); open(O,"w").write(s)
sub("crates/cobaltite-interp/src/cics.rs","            // The frame of a GLOBAL declarative only looks at the storage of a call.\n","            if let (Some(a), Some(l)) = (&left.altered, &mut self.loaded[left.program]) {\n                l.altered = a.clone();\n            }\n            // The frame of a GLOBAL declarative only looks at the storage of a call.\n")
E="crates/cobaltite-llvm/src/emit.rs"
sub(E,"            self.line(format!(\"br label %{on}\"));\n            self.start(&on);\n        }\n        // LOCAL-STORAGE and the like, as at first.\n","            self.line(format!(\"br label %{on}\"));\n            self.start(&on);\n        }\n        if cobaltite_ir::lower::feas('L') && matches!(callee.unit, cobaltite_ir::Unit::Method(_)) {\n            for paragraph in self.alters[id].clone() {\n                self.line(format!(\"store i32 -1, ptr @alt{id}.{paragraph}\"));\n            }\n        }\n        // LOCAL-STORAGE and the like, as at first.\n")
N="crates/cobaltite-native/src/"
sub(N+"lib.rs","    feas_altered: Vec<(usize, Vec<i32>)>,","    feas_altered: Vec<Vec<Vec<i32>>>,")
sub(N+"lib.rs","        feas_altered: Vec::new(),","        feas_altered: vec![Vec::new(); count],")
sub(N+"programs.rs","ctx.feas_altered.push((id, kept));","ctx.feas_altered[id].push(kept);")
sub(N+"programs.rs","let (_, kept) = ctx.feas_altered.pop().expect(\"kept at its start\");","let kept = ctx.feas_altered[id].pop().expect(\"kept at its start\");")
L=N+"levels.rs"
sub(L,"    activations: Vec<Vec<Box<[u8]>>>,\n","    activations: Vec<Vec<Box<[u8]>>>,\n    feas_altered: Vec<Vec<Vec<i32>>>,\n")
sub(L,"            has_given_code: std::mem::replace(","            feas_altered: std::mem::replace(&mut self.feas_altered, vec![Vec::new(); n]),\n            has_given_code: std::mem::replace(")
sub(L,"        self.activations = below.activations;","        self.activations = below.activations;\n        self.feas_altered = below.feas_altered;")
sub(L,"        self.activations = (0..n).map(|_| Vec::new()).collect();","        self.activations = (0..n).map(|_| Vec::new()).collect();\n        self.feas_altered = vec![Vec::new(); n];")
S="crates/cobaltite-ir/src/statements.rs"
sub(S,"        // NOALTER of Micro Focus: \"specify","""        if crate::lower::feas('R') && self.is_recursive && self.rules.recursion == cobaltite_rules::Recursion::Recursive {
            let what = if self.is_method() { "in a method".to_string() } else { format!("in {}, which is RECURSIVE", self.program.name.to_uppercase()) };
            return error(s, format!("not supported: ALTER {what}, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF"));
        }
        // NOALTER of Micro Focus: \"specify""")

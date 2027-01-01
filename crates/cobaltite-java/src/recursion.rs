//! Recursive programs: those with `RECURSIVE`, and for Micro Focus those with a LOCAL-STORAGE
//! SECTION. A program has one object, so a call of it while it is running would change what the
//! running call has of its own: its LOCAL-STORAGE, its parameters, the item after RETURNING, the
//! counters of loops and where its LINKAGE records are. `saveFrame()` keeps these before such a
//! call, and `restoreFrame()` gives them back after it, once what the call gives back has been
//! taken (`calls.rs`). WORKING-STORAGE is the same for all calls, as in the interpreter.

use crate::Translator;

impl Translator<'_> {
    /// `saveFrame()` and `restoreFrame()` of a recursive program. `local` are the fields which
    /// `startLocalStorage()` sets anew for each call: the objects which it makes are kept as
    /// they are.
    pub fn frame_methods(&mut self, local: &[String], out: &mut Vec<String>) {
        // [MF] Each invocation of a method is an object of its own.
        if !self.ir.is_recursive || matches!(self.ir.unit, cobaltite_ir::Unit::Method(_)) {
            return;
        }
        // What is kept, and how it is given back from `f`.
        let mut kept: Vec<(String, String)> = local.iter().map(|n| (n.clone(), format!("{n} = Cobol.cast(f[@]);"))).collect();
        let interface = self.interface();
        // One which is not in the LINKAGE SECTION is a single item for all calls.
        let own = interface.parameters.iter().enumerate().filter(|(n, _)| !crate::sharing::is_copied(self.ir, *n)).map(|(_, p)| p);
        for p in own.chain(&interface.returning) {
            let Some(name) = p.name.clone().filter(|n| !local.contains(n)) else { continue };
            if kept.iter().any(|k| k.0 == name || k.0 == format!("{name}.saved()") || k.0 == format!("{name}.text()")) {
                continue;
            }
            let item = &self.program.items[p.item];
            if p.is_area {
                kept.push((format!("{name}.saved()"), format!("{name}.restore(f[@]);")));
            } else if item.is_group() {
                kept.push((format!("{name}.text()"), format!("{name}.set((String) f[@]);")));
            } else {
                kept.push((name.clone(), format!("{name} = Cobol.cast(f[@]);")));
            }
        }
        // Where its records of the LINKAGE SECTION are.
        let mut based: Vec<_> = self.based_records().into_iter().collect();
        based.sort_unstable();
        for r in based {
            if let Some(a) = self.fields.areas.with(r) {
                let name = a.name.clone();
                if !kept.iter().any(|k| k.0 == format!("{name}.saved()")) {
                    kept.push((format!("{name}.saved()"), format!("{name}.restore(f[@]);")));
                }
            }
        }
        kept.extend(self.behind.values().map(|n| (n.clone(), format!("{n} = Cobol.cast(f[@]);"))));
        kept.extend(self.counters.iter().map(|(_, n)| (n.clone(), format!("{n} = Cobol.cast(f[@]);"))));
        kept.extend(self.any_end.iter().map(|n| (format!("{n}.saved()"), format!("{n}.restore(f[@]);"))));
        // [MF] ALTER: each call has its own GO TOs, and its own independent segment (T1351).
        let mut anew = Vec::new();
        let mut altered: Vec<(&usize, &String)> = self.altered.iter().collect();
        altered.sort_unstable();
        for (_, f) in altered {
            kept.push((f.clone(), format!("{f} = Cobol.cast(f[@]);")));
            anew.push(format!("{f} = null;"));
        }
        if let Some(f) = &self.segment_field {
            kept.push((f.clone(), format!("{f} = Cobol.cast(f[@]);")));
            anew.push(format!("{f} = 0;"));
        }
        out.push("\n    /** Before it is called: what this call has of its own, while an activation of it is running; null if none is, so that the call keeps the ALTER and the segment as it left them. */".into());
        out.push("    Object[] saveFrame() {".into());
        out.push(format!("        if (!Cobol.isRunning({})) return null;", crate::encoded::quoted_text(&self.class)));
        let all: Vec<&str> = kept.iter().map(|k| k.0.as_str()).collect();
        out.push(format!("        Object[] kept = new Object[] {{{}}};", all.join(", ")));
        out.extend(anew.iter().map(|l| format!("        {l}")));
        out.push("        return kept;".into());
        out.push("    }".into());
        out.push("\n    /** After that call: gives this call back what it had, when saveFrame kept it. */".into());
        out.push("    void restoreFrame(Object[] f) {".into());
        out.push("        if (f == null) return;".into());
        out.extend(kept.iter().enumerate().map(|(n, k)| format!("        {}", k.1.replace('@', &n.to_string()))));
        out.push("    }".into());
    }
}

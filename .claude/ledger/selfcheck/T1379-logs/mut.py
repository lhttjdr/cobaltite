# one throwaway build with a switch for each new condition
W='./'
M=lambda n:f'std::env::var("MUT").as_deref() != Ok("{n}")'
def r(p,*prs):
    s=open(W+p).read()
    for a,b in prs:
        assert s.count(a)==1,(p,a,s.count(a)); s=s.replace(a,b)
    open(W+p,'w').write(s)
r('crates/cobaltite-interp/src/lib.rs',
 ('        self.check_known(&[&area]).map_err(|p| p.at(id, &ended_at))?;',f'        if {M(1)} {{ self.check_known(&[&area]).map_err(|p| p.at(id, &ended_at))?; }}'),
 ('        self.check_known(&[return_code])?;\n        let (size',f'        if {M(2)} {{ self.check_known(&[return_code])?; }}\n        let (size'),
 ('                self.defines(&range);\n                let operand',f'                if {M(3)} {{ self.defines(&range); }}\n                let operand'),
 ('                self.defines(&to);\n                self.memory[to].copy_from_slice(&given);',f'                if {M(4)} {{ self.defines(&to); }}\n                self.memory[to].copy_from_slice(&given);'))
r('crates/cobaltite-llvm/src/emit.rs',
 ('self.check_known(&[&programs[program].return_code]);\n                                let (tag',f'if {M(5)} {{ self.check_known(&[&programs[program].return_code]); }}\n                                let (tag'),
 ('                        self.knows(&at, &from.size.to_string());\n                        if callee',f'                        if {M(6)} {{ self.knows(&at, &from.size.to_string()); }}\n                        if callee'))
r('crates/cobaltite-llvm/src/emit/cics.rs',('if !with_numbers {',f'if !with_numbers && {M(7)} {{'),
 ('                    self.check_known(&cobaltite_ir::unknown::expression_uses(n));',f'                    if {M(8)} {{ self.check_known(&cobaltite_ir::unknown::expression_uses(n)); }}'))
r('crates/cobaltite-runtime/src/sql.rs',('matches!(self.action, SqlAction::Fetch { .. })\n    }\n\n    /// Whether the host variables which',f'(matches!(self.action, SqlAction::Fetch {{ .. }}) || !({M(9)}))\n    }}\n\n    /// Whether the host variables which'),
 ('        self.open_esql.is_some() && (matches!' ,f'        (self.open_esql.is_some() || !({M(10)})) && (matches!'))
r('crates/cobaltite-ir/src/unknown.rs',('(s.through.is_some() || s.into.iter().any(|h| h.indicator.is_none()))',f'(s.through.is_some() && {M(11)} || if {M(12)} {{ s.into.iter().any(|h| h.indicator.is_none() || !({M(13)})) }} else {{ !s.into.is_empty() && s.into.iter().all(|h| h.indicator.is_none()) }})'),
 ('|| leaves_null\n',f'|| leaves_null && ({M(14)} || has_area && looks)\n'))

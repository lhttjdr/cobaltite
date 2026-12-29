import subprocess,re,sys
I='crates/cobaltite-ir/src/screens.rs'; N='crates/cobaltite-semantics/src/number_clauses.rs'; D='crates/cobaltite-description/src/screens.rs'; R='crates/cobaltite-runtime/src/screen.rs'
P='crates/cobaltite-description/src/screens.rs'
M=[
('not-in-turn',P,'if p.clearing != Clearing::InTurn && look.blank == Some(Blank::Screen) {','if false {'),
('control-of-group',P,'(!has_control_of_group || p.blank == look.blank)','(true || has_control_of_group)'),
('around-only-clears',P,'Clearing::First { is_around: true, .. })','Clearing::First { is_around: true, .. } if false)'),
('last-colours',P,'for p in pieces.iter().rev() {','for p in pieces.iter() {'),
('own-control',I,'&& !own.iter().any(|n| Rc::ptr_eq(n, o))','&& own.len() < 999'),
('first-only-mf',I,'                false => Clearing::InTurn,\n            };\n            out','                false => Clearing::First { has_control_of_group: false, is_around: false },\n            };\n            out'),
('static-in-control',P,'(!has_control_of_group || p.blank == look.blank)','!has_control_of_group'),
('window',P,'                self.can_clear()?;\n                screen.clear_all','                screen.clear_all'),
('sign-text',I,'"signClause" => ("HRLHLHPDF50R", "write SIGN LEADING SEPARATE or SIGN TRAILING SEPARATE at','"signClause" => ("HRLHLHPDF50R", "write it at'),
]
ids=','.join(f'DAT-{i}' for i in [*range(690,730),456,457,474])
for name,p,a,b in M:
    t=open(p).read()
    if t.count(a)!=1: print('MUTANT',name,'NOT APPLIED',t.count(a)); continue
    open(p,'w').write(t.replace(a,b))
    out=''
    for c in ['cargo test --locked --no-fail-fast -p cobaltite-runtime --lib screen','cargo test --locked --no-fail-fast -p cobaltite-semantics --test options','cargo test --locked --no-fail-fast -p cobaltite-interp --test screens --test unspecified_screens --test screens_gnucobol',f'COBALTITE_CASES={ids} cargo test --locked -p cobaltite-cli --test data_cases -- --exact data_cases']:
        if 'data_cases' in c and 'FAILED' in out: continue
        out+=subprocess.run(c,shell=True,capture_output=True,text=True,errors='replace').stdout
    open(p,'w').write(t)
    red=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',out,re.M))|set(re.findall(r'^(DAT-\d+) ',out,re.M)))
    print('MUTANT',name,len(re.findall('test result',out)),'results; red:',' '.join(red) or 'NONE',flush=True)

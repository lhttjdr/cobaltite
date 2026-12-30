import subprocess,re,sys
I='crates/cobaltite-ir/src/screens.rs'; N='crates/cobaltite-semantics/src/number_clauses.rs'; D='crates/cobaltite-description/src/screens.rs'; R='crates/cobaltite-runtime/src/screen.rs'
P='crates/cobaltite-description/src/screens.rs'
M=[
('own-form',P,'} else if clause.as_ref() == Some(&form) {','} else {'),
('light',P,'change(&mut l.colours.is_bright, bright, on)','l.colours.is_bright = on.then_some(bright)'),
('letters',P,'change(&mut l.field.is_upper, upper, on)','l.field.is_upper = on.then_some(upper)'),
('erase',P,'change(&mut l.erase, e, on)','l.erase = on.then_some(e)'),
('gives-form',P,'        *clause = Some(form);','        clause.get_or_insert(form);'),
]
ids=','.join(f'DAT-{i}' for i in [*range(690,730),*range(740,749),456,457,474])
for name,p,a,b in M:
    t=open(p).read()
    if t.count(a)!=1: print('MUTANT',name,'NOT APPLIED',t.count(a)); continue
    open(p,'w').write(t.replace(a,b))
    out=''
    for c in ['cargo test --locked --no-fail-fast -p cobaltite-runtime --lib screen','cargo test --locked --no-fail-fast -p cobaltite-semantics --test options','cargo test --locked --no-fail-fast -p cobaltite-interp --test screens --test unspecified_screens --test screens_gnucobol',f'COBALTITE_CASES={ids} cargo test --locked -p cobaltite-cli --test data_cases -- --exact data_cases bell_of_a_screen_group_on_a_terminal_hrlhlhpdf504']:
        if 'data_cases' in c and 'FAILED' in out: continue
        out+=subprocess.run(c,shell=True,capture_output=True,text=True,errors='replace').stdout
    open(p,'w').write(t)
    red=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',out,re.M))|set(re.findall(r'^(DAT-\d+) ',out,re.M)))
    print('MUTANT',name,len(re.findall('test result',out)),'results; red:',' '.join(red) or 'NONE',flush=True)

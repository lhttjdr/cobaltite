import subprocess,re,sys
I='crates/cobaltite-ir/src/screens.rs'; N='crates/cobaltite-semantics/src/number_clauses.rs'; D='crates/cobaltite-description/src/screens.rs'; R='crates/cobaltite-runtime/src/screen.rs'
M=[

('has_sign',N,'is_number(picture) && !has_sign(picture)','is_number(picture)'),
('nobwzstar',N,' && !is_rejected',' && (is_rejected || true)'),
('counts_below',N,'if !counts_below {','if false && !counts_below {'),
('group-gate',I,'if is_group && is_by_pages {\n                self.only','if is_by_pages {\n                self.only'),
('gc-gate',I,'if is_group && is_by_pages {\n                self.only','if is_group {\n                self.only'),
('blank-line',I,'"blankPhrase" | "blankClause" if text == "BLANK LINE" => ("HR','"blankPhrase" | "blankClause" => ("HR'),
('sign-left-out',I,'"signClause" if is_group && is_by_pages => {}','"signClause" if false => {}'),
('sign-of-items',I,'"signClause" if is_group && is_by_pages => {}','"signClause" if is_by_pages => {}'),
('inner-first',I,'own_blank.or(outer.blank_when_zero)','own_blank'),
('just-inner',I,'is_justified: own_justified || outer.is_justified','is_justified: own_justified'),
('prompt',I,'if is_by_pages && n.is_node_named("promptPhrase") {','if false {'),
('around',I,'if around.contains(&i) {','if !around.is_empty() {'),
('around-level',I,'                level = self.screens[i].level;\n',''),
('only-blank-screen',I,'            _ => Options::default(),\n        })','            _ => all,\n        })'),
('section-only',I,'options.field.shows_zero = self.is_by_pages();','options.field.shows_zero = true;'),
('flag',R,'options.shows_zero && matches!','matches!'),
('source',I,'self.rules.screens == Screens::MicroFocus && self.program.settings.rules.source_is_of_micro_focus()','self.rules.screens == Screens::MicroFocus'),
('source-semantics',N,'} else if !self.settings.rules.source_is_of_micro_focus() {','} else if false {'),
('star-stand-in',N,'clause(e).is_none() && picture(e)','picture(e)'),
('current',D,'if current == Some(i) { f.shown() }','if current == Some(i) { f.left() }'),
('not-current',D,'draw(&typing, None, &mut screen)','draw(&typing, Some(typing.current), &mut screen)'),
('all-spaces',R,'is_blank_when_zero && content.iter().all(|b| *b == b\' \')','is_blank_when_zero'),
('zero-only',R,' if before.iter().chain(after).all(|b| *b == b\'0\'))\n    }\n\n    pub fn size',' if before.len() < 99 && after.len() < 99)\n    }\n\n    pub fn size'),
('changed',R,'self.is_changed.then(|| if self.is_blank()','self.is_changed.then(|| if false && self.is_blank()'),
]
ids=','.join(f'DAT-{i}' for i in [*range(690,710),456,457,474])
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

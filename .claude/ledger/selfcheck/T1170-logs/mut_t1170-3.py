import subprocess,re,sys
I='crates/cobaltite-ir/src/screens.rs'; N='crates/cobaltite-semantics/src/number_clauses.rs'; D='crates/cobaltite-description/src/screens.rs'; R='crates/cobaltite-runtime/src/screen.rs'
P='crates/cobaltite-description/src/screens.rs'
M=[
('not-in-turn',P,'if p.clearing != Clearing::InTurn && look.blank == Some(Blank::Screen) {','if false {'),
('words',P,'if self.controlled_from(p, blank.map(|_| Blank::Screen))?.blank == Some(Blank::Screen) {','if blank.is_some() {'),
('nearest',I,'std::iter::once(i).chain(self.groups_around(record, i)).find_map','std::iter::once(i).find_map'),
('blank-line-form',I,'let blank = nearest(&["blankPhrase", "blankClause"]).filter(|(_, n)| upper(n) == "BLANK SCREEN");','let blank = nearest(&["blankPhrase", "blankClause"]);'),
('elementary',I,'return Clearing::ByItems;','return Clearing::First { blank: Some(i - record.start).filter(|_| self.options_of(&self.screens[i]).is_ok_and(|o| o.blank == Some(Blank::Screen))), control: None };'),
('around-skip',P,'p.clearing != Clearing::Around','true || p.clearing != Clearing::Around'),
('colours-of',P,'last = last.max(blank.or(control));','last = last.or(control).or(blank);'),
('first-only-mf',I,'            return Clearing::InTurn;\n        }\n        if self','        }\n        if self'),
]
ids=','.join(f'DAT-{i}' for i in [*range(690,730),*range(740,747),456,457,474])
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

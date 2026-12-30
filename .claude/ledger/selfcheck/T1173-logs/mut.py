import subprocess,re
J='crates/cobaltite-java/src/reports.rs'
M=[('any-other-file','sums.contains(&crate::key(p))','sums.contains(&crate::key(p)) || p.file != start.file'),
('without-the-chain','sums.contains(&crate::key(p))','{ let at = crate::key(p); sums.iter().any(|s| (&s.0, s.1, s.2) == (&at.0, at.1, at.2)) }'),
('no-additions','sums.contains(&crate::key(p))','sums.is_empty() && p.line < 0'),
('any-entry','filter(|e| e.has_child("sumClause"))','filter(|_| true)'),
('first-block','(!is_first && is_addition(&o.1))','is_addition(&o.1)')]
for n,a,b in M:
    t=open(J).read()
    if t.count(a)!=1: print('MUTANT',n,'NOT APPLIED',t.count(a)); continue
    open(J,'w').write(t.replace(a,b))
    o=subprocess.run('cargo test --locked -p cobaltite-cli --test data_cases -- --exact report_copy_cases; cargo test --locked -p cobaltite-java --test reports',shell=True,capture_output=True,text=True,errors='replace')
    open(J,'w').write(t); out=o.stdout
    red=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',out,re.M))|set(re.findall(r'^(REPORT-\d+) ',out,re.M)))
    print('MUTANT',n,len(re.findall('test result',out)),'results; red:',' '.join(red) or 'NONE','' if len(re.findall('test result',out))==2 else o.stderr[-600:],flush=True)

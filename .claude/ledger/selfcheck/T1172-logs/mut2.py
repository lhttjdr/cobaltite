import sys
W=sys.argv[1]+'/'
def sub(p,a,b):
    s=open(W+p).read(); assert s.count(a)==1,(p,s.count(a),a); open(W+p,'w').write(s.replace(a,b))
M='std::env::var("MUT").as_deref() == Ok("%d")'
R='crates/cobaltite-semantics/src/resolve.rs'; I='crates/cobaltite-ir/src/reports.rs'
sub(R,'wanted.is_empty() && self.in_report(t).is_some()','wanted.is_empty() && self.in_report(t).is_some() && !(%s)'%(M%21))
sub(R,'run.sums_name_own_report() ||','(run.sums_name_own_report() || %s) ||'%(M%22))
sub(R,'run.sources_name_own_report())','(run.sources_name_own_report() || %s))'%(M%23))
sub(R,'matches!(n.name(), Some("subscript" | "referenceModifier" | "sumClause" | "sourceClause" | "statement"))','matches!(n.name(), Some("sumClause" | "sourceClause" | "statement")) || !(%s) && matches!(n.name(), Some("subscript" | "referenceModifier"))'%(M%24))
sub(R,'found.iter().all(|t| self.in_report(t).is_some())','(found.iter().all(|t| self.in_report(t).is_some()) || %s)'%(M%25))
sub(R,'r.report == own && r.is_named','r.report == own && (r.is_named || %s)'%(M%26))
sub(I,'.filter(|_| is_counter)','.filter(|_| is_counter || %s)'%(M%27))
sub(I,'|report: usize| report != self.reports[id].other','|report: usize| report != self.reports[id].other || %s'%(M%28))
sub(I,'        !self.rules.sums_by_sources() && !self.as_cobc()\n','        (!self.rules.sums_by_sources() || %s) && !self.as_cobc()\n'%(M%29))
sub(I,'if self.has_names_of_the_standard() && self.report_of_counter(&n)?.is_some() {','if self.has_names_of_the_standard() && self.report_of_counter(&n)?.is_some() && !(%s) {'%(M%30))
sub(R,'t.program == self.id && self.in_report(t)','(t.program == self.id || %s) && self.in_report(t)'%(M%31))

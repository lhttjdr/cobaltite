#!/usr/bin/env python3
"""mut.py <worktree>: puts switches into the code: MUT=<n> drops one condition. Taken back with git checkout."""
import sys
W=sys.argv[1]+'/'
def sub(p,a,b):
    s=open(W+p).read(); assert s.count(a)==1,(p,s.count(a),a); open(W+p,'w').write(s.replace(a,b))
M='std::env::var("MUT").as_deref() == Ok("%d")'
R='crates/cobaltite-semantics/src/resolve.rs'; G='crates/cobaltite-semantics/src/report_groups.rs'; I='crates/cobaltite-ir/src/reports.rs'
sub(R,'.filter(|at| at.is_named)','.filter(|at| at.is_named || %s)'%(M%1))
sub(R,'run.groups_qualify_sum_counters()','(run.groups_qualify_sum_counters() || %s)'%(M%2))
sub(R,'run.report_names_qualify()','(run.report_names_qualify() || %s)'%(M%3))
sub(G,'c.is_node() && !c.is_node_named("qualifier")','c.is_node() && (!c.is_node_named("qualifier") || %s)'%(M%4))
sub(I,'"UPON" if n.is_node_named("qualifier") => {}','"UPON" if n.is_node_named("qualifier") && !(%s) => {}'%(M%5))
sub(R,'        if let Definition::Other(i) = target.definition {\n            let in_report','        if let (false, Definition::Other(i)) = (%s, target.definition) {\n            let in_report'%(M%6))
sub(G,'open.retain(|(around, _)| *around < level);','open.retain(|(around, _)| *around < level || %s);'%(M%7))
sub(G,'level == 1 || entry.has_child("sumClause")','level == 1 && !(%s) || entry.has_child("sumClause") && !(%s)'%(M%8,M%9))
sub(R,'|| is("valueOfFileId") || is("generateStatement") || is("sumClause") => continue','|| is("valueOfFileId") || !(%s) && (is("generateStatement") || is("sumClause")) => continue'%(M%10))
sub(R,'Definition::Other(i) => p.others[i].name == name,','Definition::Other(i) => p.others[i].name == name && !(%s),'%(M%11))
sub(I,'match after.filter(|n| n.is_node_named("qualifier"))','match after.filter(|n| n.is_node_named("qualifier") && !(%s))'%(M%12))
sub('crates/cobaltite-semantics/src/dataflow.rs','p.others[other].in_report.as_ref().map_or(other, |r| r.report)','p.others[other].in_report.as_ref().filter(|_| !(%s)).map_or(other, |r| r.report)'%(M%13))

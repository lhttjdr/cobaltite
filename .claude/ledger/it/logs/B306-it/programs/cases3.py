from ways import case, ok, bad, CASES
from cases_b306 import *
from cases2 import *
old = {c['id']: c for c in CASES}
def again(id, new, ways, **k):
    c = dict(old[id]); c.update(id=new, ways=ways); c.update(k); CASES.append(c)
for i in ('265a', '265b', '265c', '267-LOG10', '267-EXP', '271-select', '272ab', '276c-MF', '276c-IBM', '293-HITACHI', '278a-MF-USING', '278a-HITACHI-USING', '279-HITACHI', '279-entry', '283-present', '283-missing', '284-names', '284-entry', '290', '295'): again(i, 'g' + i, 'G')
for i in ('279-HITACHI', '279-HITACHI64', '283-present', '284-names', '284-entry'): again(i, 'f' + i, 'F', over={'F': None})
for d in ('HITACHI', 'HITACHI64'): case(f'275x-comp1-{d}', P('M', '01 F USAGE COMP-1.\n', 'MOVE 1 TO F\nDISPLAY "a"'), f'--dialect {d}', exp=bad('run.floating-point'), ways='rcJK', note='COMP-1 which is used')

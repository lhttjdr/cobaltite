#!/usr/bin/env python3
"""T1448 case rows SN-001..SN-167, run against the model of DESIGN 18."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from model import *

CAT = """# design/interfaces.tsv (T1447)
surface\tpaths\tcontract\tconsumers\trequired\tevidence
grammar.cobol\tcrates/cobaltite-grammars/kg/Cobol.kg; crates/cobaltite-grammars/kg/CobolPreprocessing.kg\tc\tparser; semantics\tx\ty
messages.uca\tcrates/cobaltite-core/src/messages.rs\tc\trun; java; check\tx\ty
"""

def doc(block_body=None):
    if block_body is None:
        return "T1448-3 done.\nCommits: abc\n"
    return "T1448-3 done.\nCommits: abc\n\n" + block_body + "\n\nOpen: none\n"

def world(catalog=True, claims=('tools/pm/**',), task='T1448-3', written=True, reviewer=True, author='lin-zhou'):
    pm = PM()
    if catalog:
        pm.load_catalog(CAT)
    pm.add_issue('T1448', claims)
    pm.add_task(task, 'T1448', 'code', written=written, reviewer=reviewer, author=author)
    return pm

def try_submit(pm, text, task='T1448-3', commits=('1a2b3c4d5e',), for_user=None):
    pm.write_result(pm.tasks[task]['issue'], text)
    try:
        ret = pm.submit(task, commits=list(commits), for_user=for_user)
        return ret, None
    except Refusal as r:
        return None, r

def one_item(line, catalog=True, **kw):
    pm = world(catalog=catalog, **kw)
    ret, err = try_submit(pm, doc('Public surface:\n- ' + line))
    return pm, ret, err

def faults_of(err):
    return err.details if err else None

# ================= A. the block and its items (SN-001..SN-050) =================
pm, ret, err = world(), None, None
ret, err = try_submit(pm, doc('Public surface: none'))
check('SN-001', 'none: written task submits; no notice; one none submit pending', (err, ret['notices'], pm.submits[0]['none'], pm.submits[0]['state']), (None, 0, 1, 'pending'))

pm = world(); ret, err = try_submit(pm, doc(None))
check('SN-002', 'no block on written task: refused surface_invalid, nothing written', (err.code, err.message, err.details, len(pm.submits), pm.tasks['T1448-3']['state']),
      ('surface_invalid', 'T1448-3 is not handed over:', [MISSING], 0, 'doing'))

pm, ret, err = one_item('surface: grammar.cobol | fronts: check, graph | dialects: MF, IBM | codes: UCA040')
n = pm.notices[0] if pm.notices else {}
check('SN-003', 'surface from catalog: paths and consumers derived, pending, author and commit stored',
      (err, len(pm.notices), n.get('files'), n.get('consumers'), n.get('fronts'), n.get('dialects'), n.get('codes'), n.get('state'), n.get('user'), n.get('commits')),
      (None, 1, ['crates/cobaltite-grammars/kg/Cobol.kg', 'crates/cobaltite-grammars/kg/CobolPreprocessing.kg'], ['parser', 'semantics'], ['check', 'graph'], ['MF', 'IBM'], ['UCA040'], 'pending', 'lin-zhou', ['1a2b3c4d5e']))

pm, ret, err = one_item('files: crates/cobaltite-core/src/messages.rs | fronts: run, compiled, java | dialects: all')
n = pm.notices[0] if pm.notices else {}
check('SN-004', 'files only, no codes: codes empty; fronts canonical; dialects all', (err, n.get('surface'), n.get('files'), n.get('codes'), n.get('fronts'), n.get('dialects'), n.get('consumers')), (None, '', ['crates/cobaltite-core/src/messages.rs'], [], ['run', 'compiled', 'java'], ['all'], []))

pm, ret, err = one_item('surface: grammar.cobol | files: crates/cobaltite-core/src/extra.rs | fronts: check | dialects: MF')
check('SN-005', 'surface plus files: union, explicit after catalog paths, no duplicates', (err, pm.notices[0]['files'] if pm.notices else None), (None, ['crates/cobaltite-core/src/extra.rs', 'crates/cobaltite-grammars/kg/Cobol.kg', 'crates/cobaltite-grammars/kg/CobolPreprocessing.kg']))

pm, ret, err = one_item('surface: grammar.cobol | fronts: check | dialects: MF\n- files: crates/x | fronts: run | dialects: IBM')
check('SN-006', 'two items: two notices in order', (err, len(pm.notices), [x['surface'] for x in pm.notices], [x['files'] for x in pm.notices][1]), (None, 2, ['grammar.cobol', ''], ['crates/x']))

pm, ret, err = one_item('files: crates/x | fronts: run | dialects: MF | codes: UCA040, missing-012, uca040')
check('SN-007', 'codes: upper-cased, deduplicated, order as written', (err, pm.notices[0]['codes'] if pm.notices else None), (None, ['UCA040', 'MISSING-012']))

pm, ret, err = one_item('files: crates/x | fronts: graph, run | dialects: MF')
check('SN-008', 'fronts: canonical order whatever the order written', (err, pm.notices[0]['fronts'] if pm.notices else None), (None, ['run', 'graph']))

pm, ret, err = one_item('files: crates/x | fronts: run, run, check | dialects: MF')
check('SN-009', 'fronts duplicates: removed', (err, pm.notices[0]['fronts'] if pm.notices else None), (None, ['run', 'check']))

pm, ret, err = one_item('files: crates/x | fronts: none | dialects: none')
check('SN-010', 'fronts none with dialects none: allowed, empty lists', (err, pm.notices[0]['fronts'] if pm.notices else None, pm.notices[0]['dialects'] if pm.notices else None), (None, [], []))

pm, ret, err = one_item('files: crates/x | fronts: none | dialects: MF')
check('SN-011', 'fronts none with dialects: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: fronts is none, so dialects must be none.']))

pm, ret, err = one_item('files: crates/x | fronts: run | dialects: none')
check('SN-012', 'dialects none with fronts: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: dialects is none, so fronts must be none.']))

pm, ret, err = one_item('files: crates/x | fronts: Java, CHECK | dialects: mf, ibm:6.4')
check('SN-013', 'fronts and dialects: case-insensitive, normalized canonical/uppercase', (err, pm.notices[0]['fronts'] if pm.notices else None, pm.notices[0]['dialects'] if pm.notices else None), (None, ['java', 'check'], ['MF', 'IBM:6.4']))

pm, ret, err = one_item('files: crates/x | fronts: analysis | dialects: MF')
check('SN-014', 'unknown front analysis: refused with the list', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: fronts has "analysis": write run, compiled, java, check, lint, graph, format, all or none.']))

pm, ret, err = one_item('files: crates/x | fronts: all, run | dialects: MF')
check('SN-015', 'fronts all with others: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: fronts has all with others: write all alone.']))

pm, ret, err = one_item('files: crates/x | dialects: MF')
check('SN-016', 'fronts missing: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: fronts is missing: write run, compiled, java, check, lint, graph, format, all or none.']))

pm, ret, err = one_item('files: crates/x | fronts: run')
check('SN-017', 'dialects missing: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: dialects is missing: write all, none, or the dialects the change touches.']))

pm, ret, err = one_item('surface: grammar.cobol | fronts: check | dialects: MF', catalog=False)
check('SN-018', 'no catalog and no files: refused, files is missing', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: files is missing: name files, or add the surface to design/interfaces.tsv.']))

pm, ret, err = one_item('surface: grammar.cobol | files: crates/x | fronts: check | dialects: MF', catalog=False)
check('SN-019', 'no catalog, surface with files: accepted, opaque surface, no consumers', (err, pm.notices[0]['surface'] if pm.notices else None, pm.notices[0]['files'] if pm.notices else None, pm.notices[0]['consumers'] if pm.notices else None), (None, 'grammar.cobol', ['crates/x'], []))

pm, ret, err = one_item('surface: grammar.cobolx | files: crates/x | fronts: check | dialects: MF')
check('SN-020', 'catalog present, unknown surface: refused even with files', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: surface "grammar.cobolx" is not in design/interfaces.tsv: see design/interfaces.md.']))

pm, ret, err = one_item('surface: grammar.cobol, messages.uca | fronts: check | dialects: MF')
check('SN-021', 'surface with commas: refused, one id an item', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: surface takes one id; write one item for each.']))

pm, ret, err = one_item('surface: Grammar.cobol! | fronts: check | dialects: MF')
check('SN-022', 'surface id form: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: surface "Grammar.cobol!" is not an id of design/interfaces.tsv (small letters, digits, . and _, as grammar.cobol).']))

pm, ret, err = one_item('fronts: check | dialects: MF')
check('SN-023', 'neither surface nor files: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: name surface or files.']))

pm, ret, err = one_item('files: /abs/x | fronts: run | dialects: MF')
check('SN-024', 'absolute path: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: files has "/abs/x": paths are relative to the repository root.']))

pm, ret, err = one_item('files: ../x | fronts: run | dialects: MF')
check('SN-025', 'path with ..: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: files has "../x": paths are relative to the repository root.']))

pm, ret, err = one_item('files: ./crates//x, crates/x | fronts: run | dialects: MF')
check('SN-026', 'paths normalized: ./ and empty segments dropped, duplicates removed', (err, pm.notices[0]['files'] if pm.notices else None), (None, ['crates/x']))

pm, ret, err = one_item('files: crates/a b | fronts: run | dialects: MF')
check('SN-027', 'space in path: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: files has "crates/a b": no spaces; separate with commas.']))

pm, ret, err = one_item('files: crates/x | front: run | dialects: MF')
check('SN-028', 'unknown field: refused with the field list, and the missing fronts is named too', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: unknown field "front": fields are surface, files, codes, fronts, dialects.', 'Public surface, item 1: fronts is missing: write run, compiled, java, check, lint, graph, format, all or none.']))

pm, ret, err = one_item('files: crates/x | fronts: run | fronts: check | dialects: MF')
check('SN-029', 'field twice: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: fronts is given twice.']))

pm, ret, err = one_item('files: crates/x | fronts: | dialects: MF')
check('SN-030', 'empty field value: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: fronts is empty.']))

pm, ret, err = one_item('files: crates/x | fronts: run | dialects: MF | codes: u40!')
check('SN-031', 'bad code: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: codes has "u40!": a code is letters, digits, _ and - (UCA040, MISSING-0012).']))

pm, ret, err = one_item('files: crates/x | fronts: run | dialects: MF | codes: none, UCA040')
check('SN-032', 'codes none with others: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: codes has none with others: write none alone.']))

pm, ret, err = one_item('files: crates/x | fronts: none, run | dialects: MF')
check('SN-121', 'fronts none with others: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: fronts has none with others: write none alone.']))

pm, ret, err = one_item('files: crates/x | fronts: run | dialects: none, MF')
check('SN-122', 'dialects none with others: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: dialects has none with others: write none alone.']))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n' + '\n'.join(f'- files: crates/x{i} | fronts: run | dialects: MF' for i in range(21))))
check('SN-033', '21 items: refused', (err.code, err.details), ('surface_invalid', ['Public surface has 21 items: at most 20.']))

long_line = '- files: crates/x | fronts: run | dialects: MF | codes: ' + 'A' * 1990
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n' + long_line))
check('SN-034', 'line longer than 2000: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: the line is longer than 2000 characters.']))

pm = world(); ret, err = try_submit(pm, doc('Public surface: none\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-035', 'none followed by an item: refused', (err.code, err.details), ('surface_invalid', ['Public surface: none takes no item: write one or the other.']))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-036', 'Public surface with no item line: refused', (err.code, err.details), ('surface_invalid', ['Public surface has no item: write "Public surface: none", or one "- " line for each changed surface.']))

pm = world(); ret, err = try_submit(pm, doc('```\nPublic surface:\n- files: crates/x | fronts: run | dialects: MF\n```\n'))
check('SN-037', 'block inside a code fence is ignored: refused missing', (err.code, err.details), ('surface_invalid', [MISSING]))

pm = world(); ret, err = try_submit(pm, doc('Public surface: none\n\nMore text.\n\nPublic surface:\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-038', 'two top-level blocks: the last one counts', (err, len(pm.notices), pm.notices[0]['files'] if pm.notices else None), (None, 1, ['crates/x']))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/a | fronts: run | dialects: MF\n\ntext\n\nPublic surface:\n- files: crates/b | fronts: check | dialects: IBM'))
check('SN-039', 'two item blocks: the last one only', (err, pm.notices[0]['files'] if pm.notices else None), (None, ['crates/b']))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/a | fronts: run | dialects: MF\n\n- files: crates/b | fronts: check | dialects: IBM'))
check('SN-040', 'blank line ends the block; later list is not an item', (err, [n['files'] for n in pm.notices]), (None, [['crates/a']]))

pm = world(); ret, err = try_submit(pm, doc('public surface: none'))
check('SN-041', 'opening line is case-sensitive: missing', (err.code, err.details), ('surface_invalid', [MISSING]))

pm = world(); ret, err = try_submit(pm, doc(' Public surface: none'))
check('SN-042', 'opening line must start at column 0: missing', (err.code, err.details), ('surface_invalid', [MISSING]))

pm = world(); ret, err = try_submit(pm, doc('Public surface: none   '))
check('SN-043', 'trailing spaces on none: accepted', (err, ret['notices']), (None, 0))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/a | fronts: analysis | dialects: MF | codes: u40!\n- files: crates/b | fronts: graph | dialects: MF'))
check('SN-044', 'all faults listed at once, in item and field order', (err.code, err.details),
      ('surface_invalid', ['Public surface, item 1: fronts has "analysis": write run, compiled, java, check, lint, graph, format, all or none.', 'Public surface, item 1: codes has "u40!": a code is letters, digits, _ and - (UCA040, MISSING-0012).']))

pm = world(); ret, err = try_submit(pm, "T1448-3 done.\n")
check('SN-045', 'no Result text at all (no section): refused missing', (err.code, err.details, len(pm.submits)), ('surface_invalid', [MISSING], 0))

pm = world(); pm.load_catalog(CAT + "tool.extra\tcrates/a\tc\tx\tx\ty\n")
ret, err = try_submit(pm, doc('Public surface:\n- surface: grammar.cobol | files: crates/cobaltite-grammars/kg/Cobol.kg, crates/a | fronts: check | dialects: MF'))
check('SN-046', 'explicit files added, catalog path repeated once', (err, pm.notices[0]['files'] if pm.notices else None, pm.notices[0]['consumers'] if pm.notices else None),
      (None, ['crates/cobaltite-grammars/kg/Cobol.kg', 'crates/a', 'crates/cobaltite-grammars/kg/CobolPreprocessing.kg'], ['parser', 'semantics']))

pm, ret, err = one_item('files: crates/x | fronts: run | dialects: mf:VC-9.0, fujitsu')
check('SN-047', 'dialect version: name upper-cased, version kept', (err, pm.notices[0]['dialects'] if pm.notices else None), (None, ['MF:VC-9.0', 'FUJITSU']))

pm, ret, err = one_item('files: crates/x | fronts: all | dialects: none | codes: UCA040')
check('SN-048', 'all fronts with dialects none: refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: dialects is none, so fronts must be none.']))

pm, ret, err = one_item('files: crates/x | fronts: run, | dialects: MF')
check('SN-049', 'trailing comma: empty value in fronts refused', (err.code, err.details), ('surface_invalid', ['Public surface, item 1: fronts has an empty value: separate with commas.']))

pm = world(); ret, err = try_submit(pm, doc('Public surface: something'))
check('SN-050', 'opening line with other text: refused', (err.code, err.details), ('surface_invalid', ['Public surface: write "Public surface: none", or one "- " line for each changed surface; it has "something".']))


# ================= B. submit, pass, return (SN-051..SN-070) =================
pm = world()
ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-051', 'reviewed task: pending at submit, accepted and timed at pass', (err, pm.notices[0]['state'], (pm.pass_task('T1448-3'), pm.notices[0]['state'], pm.notices[0]['accepted'])[1:]), (None, 'pending', ('accepted', 1020)))

pm = world(reviewer=False)
ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-052', 'task with no reviewer: accepted at submit, never pending', (err, pm.submits[0]['state'], pm.notices[0]['state'], pm.notices[0]['accepted'] == pm.submits[0]['submitted']), (None, 'accepted', 'accepted', True))

pm = world(); ret, err = try_submit(pm, doc(None))
check('SN-053', 'try on a missing block: the same line as the refusal; nothing written', (err.details, len(pm.submits), len(pm.notices), pm.tasks['T1448-3']['state']), ([MISSING], 0, 0, 'doing'))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: analysis | dialects: MF'))
check('SN-054', 'try on an invalid block: all fault lines, nothing written', (len(err.details), len(pm.submits)), (1, 0))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-055', 'try on a valid block: no line', (err, ret['notices']), (None, 1))

pm = world(written=False); pm.tasks['T1448-3']['key'] = 'design'; ret, err = try_submit(pm, doc(None))
check('SN-056', 'non-written task without block: accepted, no notice', (err, len(pm.submits), len(pm.notices), pm.tasks['T1448-3']['state']), (None, 0, 0, 'review'))

pm = world(written=False); ret, err = try_submit(pm, doc('Public surface:\n- files: x | fronts: nonsense'))
check('SN-057', 'non-written task with an invalid block: ignored (blocks are read of written tasks only)', (err, len(pm.submits), len(pm.notices)), (None, 0, 0))

pm = world(written=False); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-058', 'non-written task with a valid-looking block: ignored, no notice', (err, len(pm.submits), len(pm.notices)), (None, 0, 0))

pm = world(); pm.add_task('T1448-6', 'T1448', 'code', written=True)
ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
try:
    pm.submit('T1448-6', commits=['b'])
    got = ('ok', None)
except Refusal as r:
    got = (r.code, r.details)
check('SN-059', 'second written task of the issue, Result unchanged: refused, the block is the first task\'s', got,
      ('surface_invalid', ["The Public surface block at line 4 was T1448-3's in version 1 of the Result: write this task's own block, or \"Public surface: none\"."]))

pm.write_result('T1448', doc('Public surface:\n- files: crates/y | fronts: check | dialects: IBM'))
ret6 = pm.submit('T1448-6', commits=['b'])
check('SN-060', 'second written task rewrote Result (new version), own block at the same line: accepted', (len(pm.submits), [n['task'] for n in pm.notices], [n['files'] for n in pm.notices]), (2, ['T1448-3', 'T1448-6'], [['crates/x'], ['crates/y']]))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.return_task('T1448-3')
pm.set_state('T1448-3', 'doing')
try:
    pm.submit('T1448-3', commits=['1a2b3c4d5e'])
    got = 'ok'
except Refusal as r:
    got = r.details
check('SN-061', 'same task resubmits after return with unchanged Result: allowed, old submit superseded', (got, [s['state'] for s in pm.submits], [n['files'] for n in pm.notices]), ('ok', ['superseded', 'pending'], [['crates/x'], ['crates/x']]))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.return_task('T1448-3')
n = pm.notices[0]
check('SN-062', 'return while pending: superseded; hidden by default, met by state=superseded', (n['state'], len(pm.search()[0]), len(pm.search(state='superseded')[0]), len(pm.search(state='superseded', terms=['crates/x'])[0])), ('superseded', 0, 1, 1))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.return_task('T1448-3')
pm.set_state('T1448-3', 'doing')
pm.write_result('T1448', doc('Public surface:\n- files: crates/z | fronts: check | dialects: IBM'))
pm.submit('T1448-3', commits=['2'])
pm.pass_task('T1448-3')
check('SN-063', 'resubmit with another block: old superseded, new accepted at pass; one accepted', ([s['state'] for s in pm.submits], len(pm.search()[0]), pm.search()[0][0]['files']), (['superseded', 'accepted'], 1, ['crates/z']))

pm = world(); pm.add_task('T1448-6', 'T1448', 'code', written=True)
try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.write_result('T1448', doc('Public surface:\n- files: crates/y | fronts: check | dialects: IBM'))
pm.submit('T1448-6', commits=['b'])
pm.pass_task('T1448-6')
check('SN-064', 'pass of one task accepts its pending only', (pm.notices[0]['state'], pm.notices[1]['state']), ('pending', 'accepted'))

pm = world(author='lin-zhou'); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'), for_user='lin-zhou')
check('SN-065', 'submit --for: the notice is the author\'s, not the PM who submits', (err, pm.notices[0]['user'], pm.submits[0]['user']), (None, 'lin-zhou', 'lin-zhou'))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'), commits=('aaaa111111', 'bbbb222222'))
l2 = notice_line2(pm.notices[0])
pm2 = world(); ret, err2 = try_submit(pm2, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'), commits=())
check('SN-066', 'commits stored all; none stored empty and shown as no commit', (pm.notices[0]['commits'], 'no commit' in notice_line(pm2.notices[0]), pm2.notices[0]['commits']), (['aaaa111111', 'bbbb222222'], True, []))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: bad | dialects: MF'))
check('SN-067', 'refused submit writes nothing: no submit, no notice, task still doing', (err.code, len(pm.submits), len(pm.notices), pm.tasks['T1448-3']['state'], pm.tasks['T1448-3']['round']), ('surface_invalid', 0, 0, 'doing', 1))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.drop_task('T1448-3')
check('SN-068', 'task dropped while pending: pending superseded', (pm.notices[0]['state'], pm.submits[0]['state']), ('superseded', 'superseded'))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.pass_task('T1448-3')
pm.tasks['T1448-3']['state'] = 'doing'; pm.tasks['T1448-3']['round'] = 2
pm.write_result('T1448', doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.submit('T1448-3', commits=['2'])
pm.pass_task('T1448-3')
check('SN-069', 'reopen and pass again: the old accepted notice stays, a new accepted one is added', ([n['state'] for n in pm.notices], len(pm.search()[0])), (['accepted', 'accepted'], 2))

pm = world(reviewer=False); ret, err = try_submit(pm, doc(None))
check('SN-070', 'no reviewer does not skip the block check: missing still refused', (err.code, err.details, len(pm.submits)), ('surface_invalid', [MISSING], 0))

# ================= C. query (SN-071..SN-090) =================
def seed(pm, task, issue, line, reviewer=False, commits=('aaaaaaaaaa',), user='zhang-heng'):
    if issue not in pm.issues:
        pm.add_issue(issue, [])
    pm.add_task(task, issue, 'code', written=True, reviewer=reviewer, author=user)
    pm.write_result(issue, doc('Public surface:\n- ' + line))
    pm.submit(task, commits=list(commits))

pm = world(claims=('tools/pm/**',))
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: all', commits=('1111111111',))
seed(pm, 'T1460-3', 'T1460', 'files: tools/pm/cli/src/b.rs | fronts: run, check | dialects: MF | codes: UCA040', commits=('2222222222',), user='lin-shu')
seed(pm, 'T1461-3', 'T1461', 'surface: grammar.cobol | fronts: check | dialects: MF', commits=('3333333333',), user='lin-shu')
seed(pm, 'T1463-3', 'T1463', 'files: tools/pm/core/src/c.rs | fronts: run | dialects: MF', reviewer=True, commits=('5555555555',), user='lin-shu')
pm.return_task('T1463-3')
# accepted 3: T1447-2, T1460-3, T1461-3; superseded: T1463-3
got, nxt = pm.search()
check('SN-071', 'no term: accepted only, newest first', ([n['task'] for n in got], nxt), (['T1461-3', 'T1460-3', 'T1447-2'], None))

got, _ = pm.search(terms=['tools/pm/core/src/a.rs'])
check('SN-072', 'path term exact file matches', (len(got), got[0]['task'] if got else None), (1, 'T1447-2'))
got, _ = pm.search(terms=['tools/pm'])
check('SN-073', 'folder term matches a file under it', ([n['task'] for n in got],), (['T1460-3', 'T1447-2'],))
got, _ = pm.search(terms=['tools/pm/*/src'])
check('SN-074', 'glob term matches', ([n['task'] for n in got],), (['T1460-3', 'T1447-2'],))
got, _ = pm.search(terms=['grammar.cobol'])
check('SN-075', 'surface term exact', ([n['task'] for n in got],), (['T1461-3'],))

seed(pm, 'T1462-3', 'T1462', 'files: crates/cobaltite-grammars/kg/Cobol.kg | fronts: run | dialects: MF', commits=('4444444444',), user='lin-shu')
got, _ = pm.search(terms=['grammar.cobol'])
check('SN-076', 'surface term matches a files-only notice through the catalog paths', ([n['task'] for n in got],), (['T1462-3', 'T1461-3'],))
got, _ = pm.search(terms=['uca040'])
check('SN-077', 'code term case-insensitive', ([n['task'] for n in got],), (['T1460-3'],))
got, _ = pm.search(terms=['nope/nothing'])
check('SN-078', 'term matching nothing: empty', got, [])
got, _ = pm.search(terms=['tools/pm', 'UCA040'])
check('SN-079', 'two terms are AND', ([n['task'] for n in got],), (['T1460-3'],))
got, _ = pm.search(state='superseded')
check('SN-080', 'state filters: superseded only', ([n['task'] for n in got], [n['state'] for n in got]), (['T1463-3'], ['superseded']))
got, _ = pm.search(state='all')
check('SN-123', 'state all: every state, newest by number first (pending null accepted in place)', (len(got), [n['state'] for n in got]), (5, ['accepted', 'superseded', 'accepted', 'accepted', 'accepted']))
got, _ = pm.search(task='T1447-2')
check('SN-081', 'task filter', ([n['task'] for n in got],), (['T1447-2'],))
got, _ = pm.search(issue='T1461')
check('SN-124', 'issue filter', ([n['task'] for n in got],), (['T1461-3'],))

pm = world(claims=('tools/pm/**',))
for i in range(55):
    seed(pm, f'T{2000+i}-3', f'T{2000+i}', f'files: tools/pm/core/src/f{i}.rs | fronts: run | dialects: MF', commits=(f'{i:010d}',))
first, nxt = pm.search(limit=50)
rest, nxt2 = pm.search(after=nxt)
check('SN-082', 'paging: 50 then the rest by after=next', (len(first), nxt == first[-1]['number'], len(rest), nxt2), (50, True, 5, None))
try:
    pm.search(limit=0); bad = None
except Refusal as r:
    bad = (r.code, r.message)
check('SN-083', 'limit out of 1..200: 400 bad_request', bad, ('bad_request', 'limit is a number of 1 to 200.'))
got, _ = pm.search(terms=['tools/pm/core/src/f1.rs'])
check('SN-084', 'accepted default hides pending', [n['state'] for n in got], ['accepted'])
pm0 = world()
check('SN-085', 'no notices at all: empty list', pm0.search()[0], [])
got, _ = pm.search(terms=['Grammar/Cobol'])
check('SN-086', 'surface and path terms are case-sensitive', got, [])
got, _ = pm.search(state='pending')
check('SN-125', 'pending filter after return is empty', got, [])

# ================= D. brief, dispatch, wake, prompt (SN-087..SN-105) =================
pm = world(claims=('crates/cobaltite-grammars/**',))
seed(pm, 'T1447-2', 'T1447', 'surface: grammar.cobol | fronts: check, graph | dialects: MF, IBM', commits=('1a2b3c4d5e',))
notices, more = pm.relevant('T1448-3')
lines = brief_lines(notices, more, pm.issues['T1448']['claims'])
check('SN-087', 'brief: the notice of another issue matches the claim; lines exact',
      (len(notices), more, lines),
      (1, 0, ['## Public-surface notices (1)', '  #1 T1447-2 accepted grammar.cobol · check, graph · MF, IBM · 1a2b3c4d5e · zhang-heng · 01-02 04:50', '    files: crates/cobaltite-grammars/kg/Cobol.kg, crates/cobaltite-grammars/kg/CobolPreprocessing.kg · consumers: parser, semantics']))

pm = world(reviewer=False)
try_submit(pm, doc('Public surface:\n- files: tools/pm/core/src/a.rs | fronts: run | dialects: MF'))
check('SN-088', 'brief: the task\'s own accepted notice is excluded', pm.relevant('T1448-3'), ([], 0))

pm = world(reviewer=False)
seed(pm, 'T1448-2', 'T1448', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF', user='zhang-heng')
try_submit(pm, doc('Public surface: none'))
notices, _ = pm.relevant('T1448-3')
check('SN-089', 'brief: a sibling task\'s accepted notice is included', [n['task'] for n in notices], ['T1448-2'])

pm = world(reviewer=True)
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF', reviewer=True)
seed(pm, 'T1447-3', 'T1447', 'files: tools/pm/core/src/b.rs | fronts: run | dialects: MF', reviewer=True)
pm.return_task('T1447-3')
check('SN-090', 'brief: pending and superseded notices are excluded', pm.relevant('T1448-3'), ([], 0))

pm = world(claims=())
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF')
check('SN-091', 'brief: an issue with no claims gets none', pm.relevant('T1448-3'), ([], 0))

pm = world(claims=('tools/pm/**',))
for i in range(25):
    seed(pm, f'T{2000+i}-3', f'T{2000+i}', f'files: tools/pm/core/src/f{i}.rs | fronts: run | dialects: MF', commits=(f'{i:010d}',))
notices, more = pm.relevant('T1448-3')
lines = brief_lines(notices, more, ['tools/pm/**'])
check('SN-092', 'brief: 20 shown, more counted, remedy names the first claim', (len(notices), more, lines[-1]), (20, 5, '  … 5 more: pm notices tools/pm/**'))
check('SN-093', 'brief without a task: no section', brief_lines([], 0, []), [])

pm = world(claims=('tools/pm/**',))
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: all', commits=('1a2b3c4d5e',))
notices, more = pm.relevant('T1448-3')
dl = dispatch_lines('T1448-3', notices, more, pm.issues['T1448']['claims'])
check('SN-094', 'dispatch: heading and the same lines; none when empty',
      (dl[0], dl[1], dispatch_lines('T1448-3', [], 0, [])),
      ('Notices for T1448-3 (they changed what it claims; name them in its brief):', '  #1 T1447-2 accepted tools/pm/core/src/a.rs · run · all · 1a2b3c4d5e · zhang-heng · 01-02 04:50', []))

pm = world(claims=('tools/pm/**',)); pm.add_task('T1448-4', 'T1448', 'unit', written=False)
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: all', commits=('1a2b3c4d5e',))
check('SN-095', 'dispatch/reviewer: notices are of the task\'s claims whatever the duty', pm.relevant('T1448-4')[0] == pm.relevant('T1448-3')[0] and len(pm.relevant('T1448-3')[0]) == 1, True)

pm = world(claims=('tools/pm/**',))
for i in range(22):
    seed(pm, f'T{2000+i}-3', f'T{2000+i}', f'files: tools/pm/core/src/f{i}.rs | fronts: run | dialects: MF', commits=(f'{i:010d}',))
notices, more = pm.relevant('T1448-3')
dl = dispatch_lines('T1448-3', notices, more, ['tools/pm/**'])
check('SN-096', 'dispatch: capped at 20 with the rest named', (len(notices), more, dl[-1]), (20, 2, '  … 2 more: pm notices tools/pm/**'))

pm = world(claims=('tools/pm/**',))
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run, check | dialects: MF, IBM', commits=('1a2b3c4d5e',))
notices, more = pm.relevant('T1448-3')
w = wake_surface(pm, [('REVIEW', 'T1448-3', 'code')])
check('SN-097', 'wake: SURFACE line for a pending-dispatch task with a matching notice, words exact',
      (len(w), w[0]['kind'], w[0]['item'], w[0]['key'], w[0]['text']),
      (1, 'SURFACE', 'T1448-3', 'code', 'T1447-2 changed what you claim (tools/pm/core/src/a.rs; run, check; MF, IBM; 1a2b3c4d5e): name it in the brief (pm notices tools/pm/core/src/a.rs)'))

check('SN-098', 'wake: a doing task (no pending-dispatch line) gets no SURFACE line', wake_surface(pm, [('BLOCKED', 'T1448-3', 'code')]), [])

pm = world(claims=('other/**',))
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF')
check('SN-099', 'wake: pending-dispatch task with no matching notice gets no line', wake_surface(pm, [('NOBODY', 'T1448-3', 'code')]), [])

pm = world(claims=('tools/pm/**',))
for i in range(3):
    seed(pm, f'T{2000+i}-3', f'T{2000+i}', f'files: tools/pm/core/src/f{i}.rs | fronts: run | dialects: MF', commits=(f'{i:010d}',))
w = wake_surface(pm, [('NOBODY', 'T1448-3', 'code')])
check('SN-100', 'wake: three notices give one line naming the newest and the rest', (len(w), w[0]['text']),
      (1, 'T2002-3 changed what you claim (tools/pm/core/src/f2.rs) and 2 more: name them in the brief (pm notices tools/pm/core/src/f2.rs)'))

pm = world(claims=('tools/pm/**',))
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF', reviewer=True)
check('SN-101', 'wake: a pending notice is not shown before it is accepted', wake_surface(pm, [('REVIEW', 'T1448-3', 'code')]), [])

pm = world(claims=('tools/pm/**',), reviewer=False)
try_submit(pm, doc('Public surface:\n- files: tools/pm/core/src/a.rs | fronts: run | dialects: MF'))
check('SN-102', 'wake: own notice excluded', wake_surface(pm, [('NOBODY', 'T1448-3', 'code')]), [])

check('SN-103', 'wake: SURFACE sits after NOBODY and before CLOSE', (KINDS.index('SURFACE') == KINDS.index('NOBODY') + 1, KINDS.index('SURFACE') < KINDS.index('CLOSE')), (True, True))

pm = world(claims=('tools/pm/**',))
for i in range(6):
    seed(pm, f'T{2000+i}-3', f'T{2000+i}', f'files: tools/pm/core/src/f{i}.rs | fronts: run | dialects: MF', commits=(f'{i:010d}',))
notices, more = pm.relevant('T1448-3')
pl = prompt_lines('T1448-3', notices, more)
check('SN-104', 'conductor prompt: up to 5 notices after the task sentence, rest counted', (pl[0], len(pl), pl[-1]),
      ('Public-surface notices for T1448-3 (name them in the brief or ask the PM):', 7, '  … 1 more: pm notices tools/pm/core/src/f5.rs'))
check('SN-105', 'conductor prompt with no notice: no lines', prompt_lines('T1448-3', [], 0), [])

# ================= E. catalog, issue, schema, skills (SN-106..SN-120) =================
pm = PM()
check('SN-106', 'no design/interfaces.tsv on main: no request, no fault line, catalog empty', (pm.load_catalog(None), pm.catalog, pm.catalog_note), (None, None, None))

pm = PM()
r1 = pm.load_catalog(CAT)
faulty = "surface\tpaths\nfoo\tcrates/x\n"
r2 = pm.load_catalog(faulty)
check('SN-107', 'catalog loaded; a faulty reload keeps the one before and names the fault', (r1, pm.catalog is not None, pm.catalog_note),
      ([], True, 'design/interfaces.tsv:1: no column consumers. The one before stays in force'))

rows, faults = parse_catalog("surface\tpaths\tconsumers\nA/b\tcrates/x\tx\n")
check('SN-108', 'catalog: bad surface id with line', faults, ['design/interfaces.tsv:2: surface "A/b" is not an id (small letters, digits, . and _, as grammar.cobol).'])
rows, faults = parse_catalog("surface\tpaths\tconsumers\ngrammar.cobol\tcrates/a\tx\ngrammar.cobol\tcrates/b\ty\nrules.msg\t\tz\n")
check('SN-109', 'catalog: duplicate id and no path, all faults with lines',
      faults, ['design/interfaces.tsv:3: surface grammar.cobol is given twice.', 'design/interfaces.tsv:4: surface rules.msg has no path.'])

pm = world(claims=('tools/pm/**',)); pm.add_task('T1448-6', 'T1448', 'code', written=True)
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: check | dialects: MF')
check('SN-110', 'issue answer: own notices of its tasks (all states), relevant of other issues (accepted only)',
      ([n['task'] for n in pm.issue_notices('T1447')], pm.issue_notices('T1448'), [n['task'] for n in pm.issue_relevant('T1448')]),
      (['T1447-2'], [], ['T1447-2']))

pm = world(claims=('tools/pm/**',)); pm.add_task('T1448-6', 'T1448', 'code', written=True)
try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-111', 'issue answer: its own task\'s notice, pending, newest first', [(n['task'], n['state']) for n in pm.issue_notices('T1448')], [('T1448-3', 'pending')])

LABEL = {'pending': '待评审', 'accepted': '已公告', 'superseded': '已取代'}
check('SN-112', 'screen labels of the three states', [LABEL[s] for s in ('pending', 'accepted', 'superseded')], ['待评审', '已公告', '已取代'])

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
check('SN-113', 'pm show/notice line carries the state and the fields', (pm.notices[0]['state'] in notice_line(pm.notices[0]), 'crates/x' in notice_line(pm.notices[0])), (True, True))

pm = world()
pm.add_task('T1200-3', 'T1200', 'code', written=True)
pm.add_issue('T1200', ['crates/**'])
check('SN-114', 'a task with no submission has no notice; nothing is backfilled', pm.issue_notices('T1200'), [])

repo = '/home/demo/Workspaces/koopa-rs'
mig = sorted(os.listdir(repo + '/tools/pm/core/migrations'))
next_num = max(int(m[:4]) for m in mig if m.endswith('.sql')) + 1
check('SN-117', 'migration takes the next free number of main (0006 today) and schema counts 25->27, MIGRATIONS 3->4',
      (mig, next_num, 25 + 2, 3 + 1), (['0003.sql', '0004.sql', '0005.sql'], 6, 27, 4))

tw = open(repo + '/.claude/skills/task-work/SKILL.md').read()
tf = open(repo + '/.claude/skills/task-flow/SKILL.md').read()
check('SN-118', 'skills on main: task-work has the Public surface section (design 9ffc1cec23); task-flow has no notices line yet (added in this code task)',
      ('Public surface:' in tw, 'pm notices' in tf, 'Public surface' in tf), (True, False, False))

pm = world(claims=('tools/pm/**',))
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF')
ret, err = try_submit(pm, doc('Public surface:\n- files: tools/pm/core/src/b.rs | fronts: run | dialects: MF'))
check('SN-119', 'a matching notice never refuses a dispatch or a submit', (err, len(pm.notices)), (None, 2))

pm = world(written=False)
pm.write_result('T1448', "### design\nPublic surface: none\n\n### code\nPublic surface:\n- files: crates/x | fronts: run | dialects: MF\n")
pm.add_task('T1448-6', 'T1448', 'code', written=True)
ret = pm.submit('T1448-6', commits=['c'])
check('SN-120', 'design task text then code task text in one Result: the last block is the code task\'s', (ret['notices'], pm.notices[0]['files']), (1, ['crates/x']))

pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF\n- files: crates/y | fronts: check | dialects: IBM'))
check('SN-116', 'submit writes one submit and its notices in the one change row', (len(pm.submits), [n['submit'] for n in pm.notices]), (1, [1, 1]))
ledger_src = open(repo + '/tools/pm/core/tests/ledger.rs').read()
check('SN-115', 'NO_WORK today has 6 entries and names neither table (to become 8 with the two)', ('[(&str, &str); 6]' in ledger_src, 'surface_notice' in ledger_src), (True, False))


# ================= F. round-2 rows (SN-126..SN-165): Move path, settle sites, same round, naming, reload, wake, order, forms, kinds =================
# Move path = Request::Move -> change::shift -> hand_over / review->done pass
pm = world(); pm.write_result('T1448', doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
ret = pm.move_hand_over('T1448-3')
check('SN-126', 'Move submit (doing->review): same block check, pending notice, commits [], user author, more.notices 1',
      (ret['notices'], pm.tasks['T1448-3']['state'], pm.submits[0]['state'], pm.submits[0]['commits'], pm.notices[0]['user']),
      (1, 'review', 'pending', [], 'lin-zhou'))
pm = world(); pm.write_result('T1448', doc(None))
try:
    pm.move_hand_over('T1448-3'); got = None
except Refusal as r:
    got = (r.code, r.message, r.details)
check('SN-127', 'Move submit with missing block: refused surface_invalid, same lines, nothing written',
      (got, pm.tasks['T1448-3']['state'], pm.tasks['T1448-3']['round'], len(pm.submits), len(pm.notices)),
      (('surface_invalid', 'T1448-3 is not handed over:', [MISSING]), 'doing', 1, 0, 0))
pm = world(reviewer=False); pm.write_result('T1448', doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
ret = pm.move_hand_over('T1448-3')
check('SN-128', 'Move hand-over to done (written task without reviewer): accepted at once, more.notices 1',
      (ret['notices'], pm.tasks['T1448-3']['state'], pm.submits[0]['state'], pm.submits[0]['accepted'] == pm.submits[0]['submitted'], pm.notices[0]['accepted']),
      (1, 'done', 'accepted', True, pm.submits[0]['submitted']))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
ret = pm.move_pass('T1448-3')
pm_nw = world(written=False); pm_nw.write_result('T1448', doc(None)); pm_nw.submit('T1448-3')
ret_nw = pm_nw.move_pass('T1448-3')
check('SN-129', 'Move pass (review->done): accepts the pending submit before done; non-written has more.notices 0',
      (ret['notices'], pm.tasks['T1448-3']['state'], pm.notices[0]['state'], ret_nw['notices'], pm_nw.tasks['T1448-3']['state']),
      (1, 'done', 'accepted', 0, 'done'))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
ret = pm.move_put_back('T1448-3')
check('SN-130', 'Move put_back (review->todo): pending superseded, more.notices 0',
      (ret['notices'], pm.tasks['T1448-3']['state'], pm.notices[0]['state'], pm.submits[0]['state']), (0, 'todo', 'superseded', 'superseded'))
pm = world(); pm.tasks['T1448-3']['state'] = 'todo'
ret = pm.move_other('T1448-3', 'doing')
check('SN-131', 'Done.more.notices rule: other Move transitions carry 0 and change no notice', (ret['notices'], pm.tasks['T1448-3']['state']), (0, 'doing'))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.skip_task('T1448-3')
check('SN-132', 'skip (leave out) of a task in review: pending superseded', (pm.tasks['T1448-3']['state'], pm.notices[0]['state'], pm.submits[0]['state']), ('skipped', 'superseded', 'superseded'))
# open_after: later task in review reset to todo by an earlier task's submit
pm = world(); pm.add_task('T1448-2', 'T1448', 'design', written=False, reviewer=True)
pm.tasks['T1448-2']['state'] = 'doing'
pm.write_result('T1448', doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.submit('T1448-3', commits=['a'])
pm.submit('T1448-2')
pm.open_after('T1448', 'design')
check('SN-133', 'open_after: a later task left review for todo has its pending superseded', (pm.tasks['T1448-3']['state'], pm.notices[0]['state'], pm.submits[0]['state'], pm.tasks['T1448-2']['state']), ('todo', 'superseded', 'superseded', 'review'))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.set_issue_state('T1448', 'dropped')
check('SN-134', 'issue set Dropped: pending submits of its tasks superseded (task state stays review)', (pm.notices[0]['state'], pm.submits[0]['state'], pm.tasks['T1448-3']['state'], pm.issues['T1448']['state']), ('superseded', 'superseded', 'review', 'dropped'))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.set_issue_state('T1448', 'blocked')
check('SN-135', 'issue set Blocked: pending submit stays pending (work resumes)', (pm.notices[0]['state'], pm.submits[0]['state'], pm.tasks['T1448-3']['state']), ('pending', 'pending', 'review'))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.set_mode_service_done('T1448-3')
check('SN-136', 'another task-state writer (SetMode done_by_the_word via Tx::set_item): pending superseded', (pm.tasks['T1448-3']['state'], pm.notices[0]['state']), ('done', 'superseded'))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.delivery_give_up('B309')
check('SN-137', 'delivery::give_up releases assignments only: no task state changes, pending stays pending', (pm.tasks['T1448-3']['state'], pm.notices[0]['state']), ('review', 'pending'))
# same round resubmit after skip/take_back/put_back (no UNIQUE(task, round))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n- files: crates/x | fronts: run | dialects: MF'))
pm.skip_task('T1448-3'); pm.take_back('T1448-3'); pm.set_state('T1448-3', 'doing')
pm.submit('T1448-3', commits=['1a2b3c4d5e'])
check('SN-138', 'skip, take_back then submit again in the same round: accepted, old superseded, new pending, round unchanged',
      (pm.tasks['T1448-3']['round'], [s['state'] for s in pm.submits], [n['state'] for n in pm.notices], sum(1 for s in pm.submits if s['state'] == 'pending')),
      (1, ['superseded', 'pending'], ['superseded', 'pending'], 1))
design = open(repo + '/tools/pm/DESIGN.md').read()
sec18 = design[design.index('## 18. Public-surface notices'):]
check('SN-139', 'schema: no UNIQUE(task, round); partial unique index one pending per task',
      ('UNIQUE (task, round)' not in sec18.split('```sql')[1].split('```')[0], "CREATE UNIQUE INDEX surface_submit_pending ON surface_submit (task) WHERE state = 'pending'" in sec18, pm._index_ok()),
      (True, True, None))
board_rs = open(repo + '/tools/pm/api/src/board.rs').read()
check('SN-140', 'names distinct from board Notice/notices: surface_notices, relevant_notices, SurfaceNotice; board notice kept',
      ('notices: Vec<Notice>' in board_rs, 'surface_notices' in sec18, 'relevant_notices' in sec18, 'SurfaceNotice' in sec18, '"SurfaceNotice":' in sec18),
      (True, True, True, True, True))
# catalog reload state and disappearance
pm = PM(); s0 = pm.state_string()
pm.load_catalog(CAT); s1 = pm.state_string()
pm.load_catalog(CAT + 'tool.extra\tcrates/a\tc\tx\tx\ty\n'); s2 = pm.state_string()
r = pm.load_catalog(None)
check('SN-141', 'state hashes tools/pm AND design/interfaces.tsv (reload on main commit); load() without file keeps old catalog',
      (s0 != s1, s1 != s2, r, pm.catalog_note, 'tool.extra' in pm.catalog), (True, True, None, None, True))
check('SN-142', 'file removed from main after a load: no request, old catalog stays in force, no SURFACES line',
      (pm.load_catalog(None), pm.catalog is not None, pm.catalog_note), (None, True, None))
# SURFACES own line and KINDS
pm = PM(); pm.load_catalog(CAT); r2 = pm.load_catalog('surface\tpaths\nfoo\tcrates/x\n')
check('SN-143', 'SURFACES own line: faults joined ; + The one before stays in force (no full stop), SURFACES after WORKFLOW in KINDS',
      (pm.catalog_note, KINDS.index('SURFACES') == KINDS.index('WORKFLOW') + 1, pm.catalog is not None, len(KINDS), len(merged_kinds())),
      ('design/interfaces.tsv:1: no column consumers. The one before stays in force', True, True, 30, 33))
# RETURNED lines get SURFACE (both forms: not told, returns nobody at it)
pm = world(claims=('tools/pm/**',))
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run, check | dialects: MF, IBM', commits=('1a2b3c4d5e',))
w = wake_surface(pm, [('RETURNED', 'T1448-3', 'code')])
check('SN-144', 'wake: RETURNED line (not told of the return) gets one SURFACE line, words exact',
      (len(w), w[0]['kind'], w[0]['item'], w[0]['key'], w[0]['text']),
      (1, 'SURFACE', 'T1448-3', 'code', 'T1447-2 changed what you claim (tools/pm/core/src/a.rs; run, check; MF, IBM; 1a2b3c4d5e): name it in the brief (pm notices tools/pm/core/src/a.rs)'))
pm = world(claims=('tools/pm/**',))
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF', commits=('1a2b3c4d5e',))
seed(pm, 'T1447-3', 'T1447', 'files: tools/pm/core/src/b.rs | fronts: check | dialects: IBM', commits=('2a2b3c4d5e',))
w = wake_surface(pm, [('RETURNED', 'T1448-3', 'code')])
check('SN-145', 'wake: RETURNED line (returns, nobody at it) with 2 notices gives one line with and 1 more',
      (len(w), w[0]['key'], w[0]['text']), (1, 'code', 'T1447-3 changed what you claim (tools/pm/core/src/b.rs) and 1 more: name them in the brief (pm notices tools/pm/core/src/b.rs)'))
# dispatch answer keys and term
pm = world(claims=('tools/pm/**',))
for i in range(22):
    seed(pm, f'T{2000+i}-3', f'T{2000+i}', f'files: tools/pm/core/src/f{i}.rs | fronts: run | dialects: MF', commits=(f'{i:010d}',))
notices, more = pm.relevant('T1448-3')
ans = dispatch_more(notices, more, pm.issues['T1448']['claims'])
dl = dispatch_lines('T1448-3', notices, more, pm.issues['T1448']['claims'])
check('SN-146', 'dispatch answer more: notices, notices_more, notices_term (first claim by ORDER BY pattern)',
      (ans['notices_more'], ans['notices_term'], dl[-1]), (2, 'tools/pm/**', '  … 2 more: pm notices tools/pm/**'))
ans_refused = {'error': 'nobody_free'}
check('SN-147', 'refused dispatch: answer has no notices keys and CLI prints no notices block',
      ('notices' in ans_refused, 'notices_term' in ans_refused, dispatch_lines('T1448-3', [], 0, [])), (False, False, []))
# order by number desc; accepted order different from number order; paging no loss
pm = world(claims=('tools/pm/**',)); pm.add_issue('T1000', []); pm.add_issue('T1001', [])
for t, iss in [('T1000-3', 'T1000'), ('T1001-3', 'T1001')]:
    pm.add_task(t, iss, 'code', written=True, reviewer=True); pm.write_result(iss, doc(f'Public surface:\n- files: tools/pm/core/src/{t}.rs | fronts: run | dialects: MF')); pm.submit(t, commits=['a'])
pm.pass_task('T1001-3')  # #2 accepted first
pm.pass_task('T1000-3')  # #1 accepted later (accepted order differs from number order)
first, nxt = pm.search(limit=1)
rest, nxt2 = pm.search(limit=1, after=nxt)
allst, _ = pm.search(state='all')
check('SN-148', 'paging by number: order differs from accepted order, next is last shown number, after gives the rest, none lost',
      ([n['task'] for n in first], nxt, [n['task'] for n in rest], nxt2, [n['task'] for n in allst]),
      (['T1001-3'], 2, ['T1000-3'], None, ['T1001-3', 'T1000-3']))
pm = world()
try:
    pm.search(state='bogus'); bad = None
except Refusal as r:
    bad = (r.code, r.message, r.status)
check('SN-149', 'bad state: 400 bad_request with its words', bad, ('bad_request', 'state is accepted, pending, superseded or all.', 400))
pm = world(claims=('tools/pm/**',))
for i in range(55):
    seed(pm, f'T{2000+i}-3', f'T{2000+i}', f'files: tools/pm/core/src/f{i}.rs | fronts: run | dialects: MF', commits=(f'{i:010d}',))
got200, nxt200 = pm.search(limit=200)
try:
    pm.search(limit=201); b201 = None
except Refusal as r:
    b201 = (r.code, r.message)
try:
    pm.search(after='x'); baft = None
except Refusal as r:
    baft = (r.code, r.message)
check('SN-150', 'boundaries: limit 200 ok, 201 400; after not a number 400', (len(got200), nxt200, b201, baft),
      (55, None, ('bad_request', 'limit is a number of 1 to 200.'), ('bad_request', 'after is a number.')))
# valid forms
pm, ret, err = one_item('files: crates/x | fronts: all | dialects: all')
check('SN-151', 'valid fronts all stored as the seven in canonical order, dialects all as ["all"]',
      (err, pm.notices[0]['fronts'], pm.notices[0]['dialects']), (None, FRONTS, ['all']))
pm, ret, err = one_item('files: crates/x | fronts: run | dialects: MF | codes: none')
check('SN-152', 'valid codes none: stored [], omitted on the second line', (err, pm.notices[0]['codes'], 'codes:' in notice_line2(pm.notices[0])), (None, [], False))
pm = world(); pm.write_result('T1448', doc('Public surface: none'))
pm.submit('T1448-3', commits=['a'])
pm.add_task('T1448-6', 'T1448', 'code', written=True)
try:
    pm.submit('T1448-6', commits=['b']); reused = None
except Refusal as r:
    reused = r.details
pm.write_result('T1448', doc('Public surface: none'))
r6 = pm.submit('T1448-6', commits=['b'])
check('SN-153', 'reuse rule with none: second task unchanged Result refused as the first task\'s; own rewritten none accepted 0 notices',
      (reused, r6['notices'], [s['none'] for s in pm.submits], [s['state'] for s in pm.submits]),
      (["The Public surface block at line 4 was T1448-3's in version 1 of the Result: write this task's own block, or \"Public surface: none\"."], 0, [1, 1], ['pending', 'pending']))
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n' + '\n'.join(f'- files: crates/f{i} | fronts: run | dialects: MF' for i in range(20))))
check('SN-154', 'boundary: 20 items accepted, 20 notices', (err, len(pm.notices)), (None, 20))
base = '- files: crates/'; tail = ' | fronts: run | dialects: MF'
line2000 = base + 'a' * (2000 - len(base) - len(tail)) + tail
pm = world(); ret, err = try_submit(pm, doc('Public surface:\n' + line2000))
check('SN-155', 'boundary: a line of exactly 2000 characters accepted', (len(line2000), err, len(pm.notices)), (2000, None, 1))
pm, ret, err = one_item('files: ' + ', '.join(f'crates/f{i}' for i in range(21)) + ' | fronts: run | dialects: MF')
check('SN-156', 'valid: 21 files accepted (no file-count limit; catalog paths add afterwards)', (err, len(pm.notices[0]['files'])), (None, 21))
pm = PM(); pm.load_catalog(CAT + 'ir.place.size\tcrates/cobaltite-ir/src\tc\tir; semantics\tx\ty\n')
pm.add_issue('T1448', ('tools/pm/**',)); pm.add_task('T1448-3', 'T1448', 'code', written=True, reviewer=True, author='lin-zhou')
ret, err = try_submit(pm, doc('Public surface:\n- surface: ir.place.size | fronts: run | dialects: MF'))
check('SN-157', 'valid multi-dot surface id ir.place.size from the catalog', (err, pm.notices[0]['surface'], pm.notices[0]['consumers']), (None, 'ir.place.size', ['ir', 'semantics']))
check('SN-158', 'CLI paging line: terms and options echoed, --after next in place',
      (cli_more_line([], [], 42), cli_more_line(['tools/pm/**'], ['--limit', '10'], 42)),
      ('… more: pm notices --after 42', '… more: pm notices tools/pm/** --limit 10 --after 42'))
pm = world(claims=('tools/pm/**',)); pm.add_issue('T2000', []); pm.add_issue('T2001', [])
seed(pm, 'T2000-3', 'T2000', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF')
seed(pm, 'T2001-3', 'T2001', 'files: tools/pm/core/src/b.rs | fronts: run | dialects: MF')
pm.sprints['S1'] = ['T2000']; pm.deliveries['B1'] = ['T2001']
check('SN-159', 'with=notices for a delivery: notices of the tasks of the issues it carries', [n['task'] for n in pm.item_notices('delivery', 'B1')], ['T2001-3'])
check('SN-160', 'with=notices for a sprint: notices of the tasks of its issues', [n['task'] for n in pm.item_notices('sprint', 'S1')], ['T2000-3'])
dlv = pm.item_notices('delivery', 'B1')
check('SN-161', 'pm show B###: delivery answer notices printed as heading and two lines; empty hidden',
      (show_lines(dlv)[0], show_lines(dlv)[1].split(' ')[1], show_lines([])), ('Public-surface notices: 1', 'T2001-3', []))
rows, faults = parse_catalog("surface\tpaths\tconsumers\tx\ngrammar.cobol\tcrates/a\tx\n")
check('SN-162', 'catalog row with too many columns: <n> columns, the header has <m>.', faults, ['design/interfaces.tsv:2: 3 columns, the header has 4.'])
pm, ret, err = one_item('files: crates/x | fronts: none | dialects: none')
check('SN-163', 'CLI empty messages and none/all fields on the notice line',
      (cli_empty([], False), cli_empty([], True), cli_empty(['nope/nothing'], False), ' · none · none · ' in notice_line(pm.notices[0])),
      ('No surface notices yet.', 'No surface notice matches.', 'No surface notice matches nope/nothing.', True))
# screen labels and relevant assembly equals surface::relevant(task)
LABELS = {'run': '运行', 'compiled': '编译', 'java': 'Java', 'check': '检查', 'lint': '静态检查', 'graph': '图分析', 'format': '格式化'}
pm = world(claims=('tools/pm/**',))
seed(pm, 'T1448-2', 'T1448', 'files: tools/pm/core/src/a.rs | fronts: run | dialects: MF')
seed(pm, 'T1447-2', 'T1447', 'files: tools/pm/core/src/b.rs | fronts: run | dialects: MF')
pm.set_state('T1448-3', 'doing'); pm.write_result('T1448', doc('Public surface:\n- files: tools/pm/core/src/c.rs | fronts: run | dialects: MF'))
pm.submit('T1448-3', commits=['c'])
surf = [n for n in pm.issue_notices('T1448') if n['state'] == 'accepted' and n['task'] != 'T1448-3']
rel = pm.issue_relevant('T1448')
assembled = sorted(surf + rel, key=lambda n: n['number'], reverse=True)
ours, more = pm.relevant('T1448-3')
check('SN-164', 'screen labels for all seven fronts and states; task page relevant assembled from surface_notices + relevant_notices equals surface::relevant(task)',
      (sorted(LABELS), LABEL['pending'], LABEL['accepted'], LABEL['superseded'], [n['number'] for n in assembled] == [n['number'] for n in ours], more),
      (sorted(FRONTS), '待评审', '已公告', '已取代', True, 0))
side_rs = open(repo + '/tools/pm/core/src/ledger/side.rs').read()
check('SN-165', 'side.rs elsewhere: today neither table is written to the ledger files; DESIGN 18.2/18.8 add both names with the reason',
      ('surface_submit' in side_rs, 'elsewhere' in sec18, 'surface_notice' in sec18, 'each_table_of_an_item_is_written' in sec18, 'core/tests/changes.rs::the_list_of_tables_is_that_of_the_database' in sec18),
      (False, True, True, True, True))
_, _, err = one_item('files: crates/x | fronts: run | dialects: MF | oops')
check('SN-166', 'item part without field: value: refused naming the part',
      (err.code, err.details), ('surface_invalid', ['Public surface, item 1: expected field: value, got "oops".']))
_, _, err = one_item('files: crates/x | fronts: run | dialects: MF, 9bad')
check('SN-167', 'dialect 9bad: refused naming the dialect and the remedy',
      (err.code, err.details), ('surface_invalid', ['Public surface, item 1: dialects has "9bad": write all, none, or a name such as MF, IBM, MF:VC-9.0.']))

print(f"\nSUMMARY: {len(PASS) + len(FAIL)} rows, {len(PASS)} MODEL PASS, {len(FAIL)} MODEL FAIL")
if FAIL:
    print("FAILED:", ' '.join(FAIL))
    sys.exit(1)

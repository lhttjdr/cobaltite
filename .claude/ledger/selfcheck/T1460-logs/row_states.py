import re, pathlib
root = pathlib.Path('/home/demo/Workspaces/koopa-rs')
txt = (root/'apps/cobaltite-cli/tests/strings_cases.txt').read_text().replace('\r\n','\n')
lines_all = txt.split('\n')
# not_yet lines: strip then parse as NotYet::of
stripped = '\n'.join(l for l in lines_all if not l.startswith('--- not yet '))
nys = {}
for case in txt.split('=== ')[1:]:
    ls = case.split('\n')
    cid = ls[0].split(' ')[0]
    facts = next(l for l in ls if l.startswith('--- ') and ' java ' in l).split(' ')
    refuses = lambda way: any(facts[i]==way and facts[i+1] in ('no','refused','stops') for i in range(len(facts)-1))
    for l in ls:
        if l.startswith('--- not yet '):
            line = l[len('--- not yet '):]
            if line.startswith('('):
                way, words = line[1:].split(') ',1)
            else:
                way, words = None, line
            used = any(refuses(w) for w in ('run','compiled','java')) if way is None else refuses(way)
            assert used, (cid, 'not used')
            assert len(words.split()) > 1, (cid, words)
            nys.setdefault(cid, []).append((way, words))

# mimic cases() and row()
tables = {l.split('\t')[0]: l for l in (root/'design/cases/strings-functions.tsv').read_text().split('\n') if l}
WAYS = ['run','compiled','java']
checked = []
for case in stripped.split('=== ')[1:]:
    ls = case.split('\n')
    id_title = ls[0]
    cid, title = id_title.split(' ',1)
    if cid not in {f'STF-{i}' for i in list(range(441,464))+[464,465]}: continue
    assert ls[1].startswith('--- ')
    w = ls[1][4:].split(' ')
    ways = [w[w.index(way)+1] for way in WAYS]
    parts = {}
    part = None
    edition = 'VC 11.0 ja'
    for l in ls[2:]:
        if l.startswith('--- dialect '): continue
        elif l.startswith('--- edition '): edition = l[len('--- edition '):]
        elif l.startswith('--- '):
            part = l[4:]
            assert part in ('out','told','told java','unsettled','seen'), (cid, part)
            parts[part] = []
        elif part is not None:
            parts[part].append(l)
    take = lambda n: ('\n'.join(parts[n]).rstrip('\n')) if n in parts else None
    out, told, seen, unsettled = take('out'), take('told'), take('seen'), take('unsettled')
    assert (seen is not None and seen != '') == any(s=='wrong' for s in ways), (cid, 'seen/wrong')
    # source lines are those before first ---; ensure some
    # row()
    title, pages = title[:-1].rsplit(' (',1)
    ed = edition
    shown = f"shown: {out.replace(chr(10),' / ')}" if out else None
    if told and shown: expected = f'the run stops with "{told}", {shown}'
    elif told: expected = f'refused with "{told}", nothing shown'
    else: expected = shown
    if ways[0] == 'refused': expected = f'not yet: refused before the run; the page has {expected}'
    wrong = [way for way, st in zip(WAYS, ways) if st == 'wrong']
    if wrong:
        expected += f" (wrong in: {', '.join(wrong)}; there: {seen.replace(chr(10),' / ')})"
    if wrong: state='defect'
    elif unsettled is not None: state='unsettled'
    elif ways[0]=='refused': state='refused'
    else: state='ok'
    def col(i, st):
        if st == '?': return 'not looked at'
        if st == 'refused' and (i > 0 or state != 'refused'): return 'no'
        return 'yes'
    cols = [cid, title, expected.strip(), f"{pages.replace(' ', ', ')} ({ed})", col(0,ways[0]), col(1,ways[1]), col(2,ways[2]), 'apps/cobaltite-cli/tests/strings_cases.rs::strings_cases', state]
    gen = '\t'.join(cols)
    assert tables[cid] == gen, (cid, '\nTSV: '+tables[cid], '\nGEN: '+gen)
    checked.append(cid)
print('all', len(checked), 'rows parse and match table (STF-441..465); not_yet entries:', len(nys))
for cid in sorted(nys): print(cid, nys[cid])

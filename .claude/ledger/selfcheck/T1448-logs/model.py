#!/usr/bin/env python3
"""Model of the T1448 design rules (DESIGN.md 18, public-surface notices), run against every case row SN-001..SN-167
and the matrix rows. No product code: a rule model which parses blocks, keeps the tables in memory and checks each
expected value literally as the design words it."""
import json, re, sys

PASS, FAIL = [], []
def check(cid, name, got, want):
    ok = got == want
    (PASS if ok else FAIL).append(cid)
    print(("MODEL PASS  " if ok else "MODEL FAIL  ") + f"{cid} {name}  got={got!r} want={want!r}")

FRONTS = ["run", "compiled", "java", "check", "lint", "graph", "format"]
SURFACE_ID = re.compile(r"^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$")
CODE_RE = re.compile(r"^[A-Za-z][A-Za-z0-9_-]{1,39}$")
DIALECT_RE = re.compile(r"^([A-Za-z][A-Za-z0-9_-]*)(:[A-Za-z0-9._+-]+)?$")

# ---------- claims::overlap, ported from tools/pm/core/src/claims.rs ----------
def _parts(pattern):
    parts = [p for p in pattern.strip().split('/') if p and p != '.']
    if not parts or parts[-1] != '**':
        parts = parts + ['**']
    return parts

def _paths(a, b):
    if not a and not b:
        return True
    if a and a[0] == '**':
        return any(_paths(a[1:], b[n:]) for n in range(len(b) + 1))
    if b and b[0] == '**':
        return any(_paths(a[n:], b[1:]) for n in range(len(a) + 1))
    if not a or not b:
        return False
    return _names(a[0], b[0]) and _paths(a[1:], b[1:])

def _names(x, y):
    def rec(ai, bi):
        if ai == len(x) and bi == len(y):
            return True
        if ai < len(x) and x[ai] == '*':
            return any(rec(ai + 1, k) for k in range(bi, len(y) + 1))
        if bi < len(y) and y[bi] == '*':
            return any(rec(k, bi + 1) for k in range(ai, len(x) + 1))
        if ai < len(x) and bi < len(y) and x[ai] == y[bi]:
            return rec(ai + 1, bi + 1)
        return False
    return rec(0, 0)

def overlap(a, b):
    return _paths(_parts(a), _parts(b))

# ---------- catalog of design/interfaces.tsv ----------
def parse_catalog(text):
    faults, rows, header, idx = [], {}, None, {}
    for n, raw in enumerate(text.splitlines(), 1):
        line = raw.rstrip('\r')
        if not line.strip() or line.lstrip().startswith('#'):
            continue
        cols = [c.strip() for c in line.split('\t')]
        if header is None:
            header = cols
            missing = [c for c in ('surface', 'paths', 'consumers') if c not in cols]
            if missing:
                faults.append(f"design/interfaces.tsv:{n}: no column {', '.join(missing)}.")
                return None, faults
            idx = {c: cols.index(c) for c in ('surface', 'paths', 'consumers')}
            continue
        if len(cols) != len(header):
            faults.append(f"design/interfaces.tsv:{n}: {len(cols)} columns, the header has {len(header)}.")
            continue
        sid = cols[idx['surface']]
        if not SURFACE_ID.fullmatch(sid):
            faults.append(f"design/interfaces.tsv:{n}: surface \"{sid}\" is not an id (small letters, digits, . and _, as grammar.cobol).")
            continue
        if sid in rows:
            faults.append(f"design/interfaces.tsv:{n}: surface {sid} is given twice.")
            continue
        paths = [p.strip() for p in cols[idx['paths']].split(';') if p.strip()]
        if not paths:
            faults.append(f"design/interfaces.tsv:{n}: surface {sid} has no path.")
            continue
        consumers = [c.strip() for c in cols[idx['consumers']].split(';') if c.strip()]
        rows[sid] = {'paths': paths, 'consumers': consumers}
    if header is None:
        faults.append("design/interfaces.tsv:1: the header line is missing.")
    if faults:
        return None, faults
    return rows, []

# ---------- the Public surface block ----------
MISSING = 'The Result has no Public surface block: write "Public surface: none", or one "- " line for each changed surface.'
NONE_WITH_ITEM = 'Public surface: none takes no item: write one or the other.'
NO_ITEM = 'Public surface has no item: write "Public surface: none", or one "- " line for each changed surface.'
TOO_MANY = 'Public surface has {} items: at most 20.'

def scan_blocks(text):
    """Top-level blocks (outside ``` fences): (line 1-based, rest of opening line, item lines). The last one counts."""
    blocks, fence, lines = [], False, text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith('```'):
            fence = not fence
            i += 1
            continue
        if not fence and line.startswith('Public surface:'):
            rest = line[len('Public surface:'):].strip()
            items = []
            j = i + 1
            while j < len(lines) and lines[j].startswith('- '):
                items.append((j + 1, lines[j]))
                j += 1
            blocks.append((i + 1, rest, items))
            i = j
            continue
        i += 1
    return blocks

def fault_rank(fault):
    """The row of the table of DESIGN 18.4 which the fault line belongs to (lower is earlier)."""
    rules = [
        (8, 'expected field: value'),
        (9, 'unknown field'),
        (10, 'is given twice'),
        (11, ' is empty.'),
        (12, 'has an empty value'),
        (13, 'name surface or files'),
        (14, 'surface takes one id'),
        (15, 'is not an id'),
        (16, 'is not in design/interfaces.tsv'),
        (17, 'files is missing'),
        (18, ': no spaces'),
        (19, 'paths are relative to the repository root'),
        (20, 'fronts is missing'),
        (21, 'fronts has "'),
        (22, 'with others'),
        (23, 'dialects is missing'),
        (24, 'dialects has "'),
        (25, 'must be none'),
        (26, ': a code is letters'),
        (27, 'codes has none with others'),
    ]
    for rank, part in rules:
        if part in fault:
            return rank
    return 99


def check_block(text, task, catalog, used_by=None):
    """Returns (parsed or None, faults). used_by: (other_task, version, line) for the reuse rule."""
    blocks = scan_blocks(text)
    if not blocks:
        return None, [MISSING]
    line, rest, items = blocks[-1]
    if used_by is not None:
        other, ver, uline = used_by
        return None, [f'The Public surface block at line {uline} was {other}\'s in version {ver} of the Result: write this task\'s own block, or "Public surface: none".']
    faults = []
    if rest == 'none':
        if items:
            return None, [NONE_WITH_ITEM]
        return {'line': line, 'none': True, 'items': []}, []
    if rest != '':
        return None, [f'Public surface: write "Public surface: none", or one "- " line for each changed surface; it has "{rest}".']
    if not items:
        return None, [NO_ITEM]
    if len(items) > 20:
        return None, [TOO_MANY.format(len(items))]
    drafts = []
    for k, (ln, raw) in enumerate(items, 1):
        text_of = raw.rstrip()
        errs = []
        if len(text_of) > 2000:
            errs.append(f'Public surface, item {k}: the line is longer than 2000 characters.')
            faults.extend(errs)
            continue
        body = text_of[2:]
        fields, given = {}, set()
        for part in body.split(' | '):
            if ':' not in part:
                errs.append(f'Public surface, item {k}: expected field: value, got "{part.strip()}".')
                continue
            key, value = part.split(':', 1)
            key = key.strip()
            value = value.strip()
            if key not in ('surface', 'files', 'codes', 'fronts', 'dialects'):
                errs.append(f'Public surface, item {k}: unknown field "{key}": fields are surface, files, codes, fronts, dialects.')
                continue
            if key in given:
                errs.append(f'Public surface, item {k}: {key} is given twice.')
                continue
            given.add(key)
            if value == '':
                errs.append(f'Public surface, item {k}: {key} is empty.')
                continue
            fields[key] = value
        def split_list(key, value):
            out = []
            for tok in value.split(','):
                tok = tok.strip()
                if tok == '':
                    errs.append(f'Public surface, item {k}: {key} has an empty value: separate with commas.')
                    return None
                out.append(tok)
            return out
        surface = ''
        if 'surface' in fields:
            v = fields['surface'].strip()
            if ',' in v:
                errs.append(f'Public surface, item {k}: surface takes one id; write one item for each.')
            elif not SURFACE_ID.fullmatch(v):
                errs.append(f'Public surface, item {k}: surface "{v}" is not an id of design/interfaces.tsv (small letters, digits, . and _, as grammar.cobol).')
            else:
                surface = v
        files = []
        if 'files' in fields:
            toks = split_list('files', fields['files'])
            for tok in toks or []:
                if any(ch.isspace() for ch in tok):
                    errs.append(f'Public surface, item {k}: files has "{tok}": no spaces; separate with commas.')
                elif tok.startswith('/') or '..' in tok.split('/'):
                    errs.append(f'Public surface, item {k}: files has "{tok}": paths are relative to the repository root.')
                else:
                    norm = '/'.join(p for p in tok.split('/') if p and p != '.')
                    if not norm:
                        errs.append(f'Public surface, item {k}: files has "{tok}": paths are relative to the repository root.')
                    elif norm not in files:
                        files.append(norm)
        if 'surface' not in given and 'files' not in given:
            errs.append(f'Public surface, item {k}: name surface or files.')
        consumers = []
        if surface:
            if catalog is None:
                if not files:
                    errs.append(f'Public surface, item {k}: files is missing: name files, or add the surface to design/interfaces.tsv.')
            elif surface not in catalog:
                errs.append(f'Public surface, item {k}: surface "{surface}" is not in design/interfaces.tsv: see design/interfaces.md.')
            else:
                for p in catalog[surface]['paths']:
                    if p not in files:
                        files.append(p)
                consumers = list(catalog[surface]['consumers'])
        fronts_ok = False
        fronts = []
        fronts_none = False
        fronts_given = 'fronts' in fields
        if 'fronts' not in given:
            errs.append(f'Public surface, item {k}: fronts is missing: write run, compiled, java, check, lint, graph, format, all or none.')
        elif 'fronts' in fields:
            toks = split_list('fronts', fields['fronts'])
            if toks is not None:
                low = [t.lower() for t in toks]
                special = [t for t in low if t in ('all', 'none')]
                if special and len(low) > 1:
                    errs.append(f'Public surface, item {k}: fronts has {special[0]} with others: write {special[0]} alone.')
                elif low == ['all']:
                    fronts, fronts_ok = list(FRONTS), True
                elif low == ['none']:
                    fronts, fronts_none, fronts_ok = [], True, True
                else:
                    bad = [t for t in toks if t.lower() not in FRONTS]
                    if bad:
                        errs.append(f'Public surface, item {k}: fronts has "{bad[0]}": write run, compiled, java, check, lint, graph, format, all or none.')
                    else:
                        fronts, fronts_ok = [f for f in FRONTS if f in low], True
        dialects_ok = False
        dialects = []
        dialects_none = False
        dialects_given = 'dialects' in fields
        if 'dialects' not in given:
            errs.append(f'Public surface, item {k}: dialects is missing: write all, none, or the dialects the change touches.')
        elif 'dialects' in fields:
            toks = split_list('dialects', fields['dialects'])
            if toks is not None:
                low = [t.lower() for t in toks]
                special = [t for t in low if t in ('all', 'none')]
                if special and len(low) > 1:
                    errs.append(f'Public surface, item {k}: dialects has {special[0]} with others: write {special[0]} alone.')
                elif low == ['all']:
                    dialects, dialects_ok = ['all'], True
                elif low == ['none']:
                    dialects, dialects_none, dialects_ok = [], True, True
                else:
                    bad = None
                    for t in toks:
                        m = DIALECT_RE.fullmatch(t)
                        if not m:
                            bad = t
                            break
                        d = m.group(1).upper() + (m.group(2) or '')
                        if d not in dialects:
                            dialects.append(d)
                    if bad is not None:
                        errs.append(f'Public surface, item {k}: dialects has "{bad}": write all, none, or a name such as MF, IBM, MF:VC-9.0.')
                    else:
                        dialects_ok = True
        if fronts_ok and dialects_ok:
            if fronts_none and not dialects_none:
                errs.append(f'Public surface, item {k}: fronts is none, so dialects must be none.')
            if dialects_none and not fronts_none:
                errs.append(f'Public surface, item {k}: dialects is none, so fronts must be none.')
        codes = []
        if 'codes' in fields:
            toks = split_list('codes', fields['codes'])
            low = [t.lower() for t in (toks or [])]
            if 'none' in low and len(low) > 1:
                errs.append(f'Public surface, item {k}: codes has none with others: write none alone.')
            elif low != ['none']:
                for t in toks or []:
                    if not CODE_RE.fullmatch(t):
                        errs.append(f'Public surface, item {k}: codes has "{t}": a code is letters, digits, _ and - (UCA040, MISSING-0012).')
                        break
                    c = t.upper()
                    if c not in codes:
                        codes.append(c)
        if errs:
            errs.sort(key=fault_rank)
            faults.extend(errs)
        else:
            drafts.append({
                'surface': surface, 'files': files, 'codes': codes, 'fronts': fronts,
                'dialects': dialects, 'consumers': consumers, 'text': text_of,
            })
    if faults:
        return None, faults
    return {'line': line, 'none': False, 'items': drafts}, []


# ---------- the service state ----------
class Refusal(Exception):
    def __init__(self, code, message, details=None, status=422):
        self.code, self.message, self.details, self.status = code, message, details or [], status

class PM:
    def __init__(self):
        self.catalog = None
        self.catalog_note = None
        self.submits, self.notices = [], []
        self.issues, self.tasks, self.results = {}, {}, {}
        self.sprints, self.deliveries = {}, {}   # id -> [issues], tasks via parent
        self.clock, self.seq = 1000, 0
        self.pm_commit, self.catalog_blob = 'pm0', 'absent'
    def tick(self):
        self.clock += 10
        return self.clock
    def add_issue(self, id, claims, title='x'):
        self.issues[id] = {'id': id, 'claims': list(claims), 'title': title, 'state': 'doing'}
    def add_task(self, task, issue, key='code', written=True, reviewer=True, author='lin-zhou'):
        self.tasks[task] = {'id': task, 'issue': issue, 'key': key, 'state': 'doing', 'round': 1, 'written': written,
                            'reviewer': reviewer, 'author': author}
    def write_result(self, issue, text):
        r = self.results.setdefault(issue, {'text': '', 'version': 0})
        if text is not None:
            r['text'], r['version'] = text, r['version'] + 1
        return r['version']
    def load_catalog(self, text):
        if text is None:
            return None  # no file on main: no request, the catalog in force stays
        self.catalog_blob = 'blob%d' % (abs(hash(text)) % 100000)
        rows, faults = parse_catalog(text)
        if faults:
            self.catalog_note = '; '.join(faults) + ' The one before stays in force'
            return faults
        self.catalog, self.catalog_note = rows, None
        return []
    def state_string(self):
        return f"{self.pm_commit} {self.catalog_blob}"
    def _index_ok(self):
        pending = [s['task'] for s in self.submits if s['state'] == 'pending']
        assert len(pending) == len(set(pending)), 'two pending submits for one task'
    def settle(self, task):
        """surface::settle: pending submits of the task -> superseded (called after state left review)."""
        for s in self.submits:
            if s['task'] == task and s['state'] == 'pending':
                s['state'] = 'superseded'
                for n in self.notices:
                    if n['submit'] == s['number']:
                        n['state'] = 'superseded'
    def settle_issue(self, issue):
        for t in self.tasks.values():
            if t['issue'] == issue:
                self.settle(t['id'])
    def accept(self, task):
        now = self.tick()
        count = 0
        for s in self.submits:
            if s['task'] == task and s['state'] == 'pending':
                s['state'], s['accepted'] = 'accepted', now
                count += 1
                for n in self.notices:
                    if n['submit'] == s['number']:
                        n['state'], n['accepted'] = 'accepted', now
        return count
    def set_state(self, task, state):
        """Tx::set_item hook: a task whose state changes from review to anything else settles its pending submit."""
        old = self.tasks[task]['state']
        self.tasks[task]['state'] = state
        if old == 'review' and state != 'review':
            self.settle(task)
    def _check(self, task):
        t = self.tasks[task]
        res = self.results.get(t['issue'], {'text': '', 'version': 0})
        if not t['written']:
            return None, res, []
        blocks = scan_blocks(res['text'])
        if not blocks:
            raise Refusal('surface_invalid', f'{task} is not handed over:', [MISSING])
        line, rest, items = blocks[-1]
        for s in self.submits:
            if s['issue'] == t['issue'] and s['task'] != task and s['result_version'] == res['version'] and s['result_line'] == line:
                raise Refusal('surface_invalid', f'{task} is not handed over:',
                              [f"The Public surface block at line {line} was {s['task']}'s in version {res['version']} of the Result: write this task's own block, or \"Public surface: none\"."])
        parsed, faults = check_block(res['text'], task, self.catalog)
        if faults:
            raise Refusal('surface_invalid', f'{task} is not handed over:', faults)
        return parsed, res, items
    def _insert_handover(self, task, parsed, res, user, commits, new_state):
        t = self.tasks[task]
        for s in self.submits:
            if s['task'] == task and s['state'] == 'pending':
                self.settle(task)
        reviewed = new_state == 'review'
        num = len(self.submits) + 1
        s = {'number': num, 'task': task, 'issue': t['issue'], 'round': t['round'], 'result_version': res['version'],
             'result_line': parsed['line'], 'user': user, 'commits': list(commits or []), 'none': 1 if parsed['none'] else 0,
             'state': 'pending' if reviewed else 'accepted', 'submitted': self.tick(),
             'accepted': None if reviewed else self.clock}
        self.submits.append(s)
        for d in parsed['items']:
            self.seq += 1
            self.notices.append(dict(d, number=self.seq, submit=num, task=task, issue=t['issue'], user=user,
                                     commits=list(commits or []), state=s['state'], submitted=s['submitted'],
                                     accepted=s['accepted'], round=t['round']))
        self._index_ok()
        return len(parsed['items'])
    def submit(self, task, commits=None, for_user=None):
        t = self.tasks[task]
        if t['state'] != 'doing':
            raise Refusal('bad_transition', f"{task} is {t['state']}: it is submitted from doing.", status=409)
        parsed, res, _ = self._check(task)
        if not t['written']:
            self.set_state(task, 'review' if t['reviewer'] else 'done')
            return {'notices': 0, 'parse': None}
        who = for_user or t['author']
        new_state = 'review' if t['reviewer'] else 'done'
        made = self._insert_handover(task, parsed, res, who, commits, new_state)
        self.set_state(task, new_state)
        return {'notices': made, 'parse': parsed}
    def move_hand_over(self, task, to_state=None):
        """change::hand_over by Request::Move: doing -> review (reviewer) or done (no reviewer)."""
        t = self.tasks[task]
        if t['state'] != 'doing':
            raise Refusal('bad_transition', f"{task} is {t['state']}: it is handed over from doing.", status=409)
        to_state = to_state or ('review' if t['reviewer'] else 'done')
        parsed, res, _ = self._check(task)
        if not t['written']:
            self.set_state(task, to_state)
            return {'notices': 0, 'transition': 'submit', 'state': to_state}
        user = t['author']
        made = self._insert_handover(task, parsed, res, user, [], to_state)
        self.set_state(task, to_state)
        return {'notices': made, 'transition': 'submit', 'state': to_state}
    def move_other(self, task, to_state):
        """A Move transition which is neither hand-over nor pass: state change with the set_item hook; notices 0."""
        t = self.tasks[task]
        self.set_state(task, to_state)
        return {'notices': 0, 'state': to_state}
    def move_put_back(self, task):
        return self.move_other(task, 'todo')
    def delivery_give_up(self, id):
        """delivery::give_up changes no task state: pending submits stay pending."""
        return None
    def move_pass(self, task):
        """change::shift review -> done: accept before the state is set; more.notices = accepted."""
        t = self.tasks[task]
        if t['state'] != 'review':
            raise Refusal('bad_transition', f"{task} is {t['state']}: not submitted.", status=409)
        count = self.accept(task)
        self.set_state(task, 'done')
        return {'notices': count, 'transition': 'pass', 'state': 'done'}
    def pass_task(self, task, by='reviewer'):
        t = self.tasks[task]
        if t['state'] != 'review':
            raise Refusal('bad_transition', f"{task} is {t['state']}: not submitted.", status=409)
        count = self.accept(task)
        self.set_state(task, 'done')
        return count
    def return_task(self, task):
        """return (work::give_back/finish_return and Move both): round + 1, state returned, pending settled."""
        self.tasks[task]['round'] += 1
        self.set_state(task, 'returned')
    def skip_task(self, task):
        self.set_state(task, 'skipped')
    def take_back(self, task):
        """dropped/skipped -> todo by Move take_back: round unchanged, no pending."""
        self.set_state(task, 'todo')
    def open_after(self, issue, earlier_key):
        """work::open_after: later tasks of the template (by task order) reset to todo (pending settled by the hook)."""
        order = [t for t in self.tasks.values() if t['issue'] == issue]
        order.sort(key=lambda t: (int(t['id'].split('-')[-1])))
        seen = False
        for t in order:
            if t['key'] == earlier_key:
                seen = True
                continue
            if seen and t['state'] not in ('todo', 'skipped'):
                self.set_state(t['id'], 'todo')
    def drop_task(self, task):
        self.set_state(task, 'dropped')
    def set_issue_state(self, issue, state):
        self.issues[issue]['state'] = state
        if state == 'dropped':
            self.settle_issue(issue)
    def set_mode_service_done(self, task):
        """Request::SetMode / switch: set_item to done outside review verdicts; the hook settles."""
        self.set_state(task, 'done')
    def state_of(self, n):
        # state is kept on submit and mirrored on notice
        return n['state']
    def state_of(self, n):
        # state is kept on submit and mirrored on notice
        return n['state']
    def notice_view(self, n):
        return {'number': n['number'], 'task': n['task'], 'issue': n['issue'], 'state': self.state_of(n), 'round': n['round'],
                'user': n['user'], 'commits': n['commits'], 'surface': n['surface'], 'files': n['files'], 'codes': n['codes'],
                'fronts': n['fronts'], 'dialects': n['dialects'], 'consumers': n['consumers'], 'text': n['text'],
                'submitted': n['submitted'], 'accepted': n['accepted']}
    def term_match(self, term, n):
        if n['surface'] == term:
            return True
        if self.catalog and term in self.catalog:
            if any(overlap(p, f) for p in self.catalog[term]['paths'] for f in n['files']):
                return True
        if term.upper() in n['codes']:
            return True
        return any(overlap(term, f) for f in n['files'])
    def search(self, terms=(), state='accepted', task=None, issue=None, after=None, limit=50):
        if limit is None:
            limit = 50
        if state not in ('accepted', 'pending', 'superseded', 'all'):
            raise Refusal('bad_request', 'state is accepted, pending, superseded or all.', status=400)
        if after is not None and not isinstance(after, int):
            raise Refusal('bad_request', 'after is a number.', status=400)
        if not (1 <= limit <= 200):
            raise Refusal('bad_request', 'limit is a number of 1 to 200.', status=400)
        out = []
        for n in self.notices:
            if state != 'all' and n['state'] != state:
                continue
            if task and n['task'] != task:
                continue
            if issue and n['issue'] != issue:
                continue
            if after is not None and n['number'] >= after:
                continue
            if not all(self.term_match(t, n) for t in terms):
                continue
            out.append(n)
        out.sort(key=lambda n: n['number'], reverse=True)
        shown = out[:limit]
        nxt = shown[-1]['number'] if len(out) > len(shown) else None
        return [self.notice_view(n) for n in shown], nxt
    def relevant(self, task):
        t = self.tasks[task]
        claims = self.issues[t['issue']]['claims']
        found = []
        for n in self.notices:
            if n['state'] != 'accepted' or n['task'] == task:
                continue
            if any(overlap(c, f) for c in claims for f in n['files']):
                found.append(n)
        found.sort(key=lambda n: n['number'], reverse=True)
        return [self.notice_view(n) for n in found[:20]], max(0, len(found) - 20)
    def item_notices(self, kind, id):
        if kind == 'task':
            found = [n for n in self.notices if n['task'] == id]
        elif kind == 'issue':
            found = [n for n in self.notices if n['issue'] == id]
        elif kind == 'sprint':
            issues = set(self.sprints.get(id, []))
            own = {t['id'] for t in self.tasks.values() if t.get('parent') == id}
            found = [n for n in self.notices if n['issue'] in issues or n['task'] in own]
        elif kind == 'delivery':
            issues = set(self.deliveries.get(id, []))
            own = {t['id'] for t in self.tasks.values() if t.get('parent') == id}
            found = [n for n in self.notices if n['issue'] in issues or n['task'] in own]
        else:
            raise Refusal('bad_request', f'unknown item kind {kind}', status=400)
        found.sort(key=lambda n: n['number'], reverse=True)
        return [self.notice_view(n) for n in found]
    def issue_notices(self, issue):
        own = [n for n in self.notices if n['issue'] == issue]
        own.sort(key=lambda n: n['number'], reverse=True)
        return [self.notice_view(n) for n in own]
    def issue_relevant(self, issue):
        claims = self.issues[issue]['claims']
        found = []
        for n in self.notices:
            if n['state'] != 'accepted' or n['issue'] == issue:
                continue
            if any(overlap(c, f) for c in claims for f in n['files']):
                found.append(n)
        found.sort(key=lambda n: n['number'], reverse=True)
        return [self.notice_view(n) for n in found[:20]]

# ---------- words of the lines ----------
def short(c):
    return (c[:10] if c else 'no commit')
def label(n):
    return n['surface'] if n['surface'] else (n['files'][0] if n['files'] else n['codes'][0])
def term_of(n):
    return n['surface'] or (n['files'][0] if n['files'] else (n['codes'][0] if n['codes'] else n['task']))
def fronts_text(n):
    return ', '.join(n['fronts']) if n['fronts'] else 'none'
def dialects_text(n):
    return ', '.join(n['dialects']) if n['dialects'] else 'none'
def time_of(at):
    return '01-02 04:%02d' % (at % 60)
def notice_line(n):
    return f"#{n['number']} {n['task']} {n['state']} {label(n)} · {fronts_text(n)} · {dialects_text(n)} · {short(n['commits'][0] if n['commits'] else '')} · {n['user']} · {time_of(n['accepted'] or n['submitted'])}"
def notice_line2(n):
    parts = [f"files: {', '.join(n['files']) if n['files'] else 'none'}"]
    if n['codes']:
        parts.append('codes: ' + ', '.join(n['codes']))
    if n['consumers']:
        parts.append('consumers: ' + ', '.join(n['consumers']))
    return '  ' + ' · '.join(parts)
def brief_lines(notices, more, claims):
    if not notices and not more:
        return []
    total = len(notices) + more
    out = [f'## Public-surface notices ({total})']
    for n in notices:
        out.append('  ' + notice_line(n))
        out.append('    ' + notice_line2(n).strip())
    if more:
        out.append(f'  … {more} more: pm notices {claims[0] if claims else ""}')
    return out
def dispatch_lines(task, notices, more, claims):
    if not notices and not more:
        return []
    total = len(notices) + more
    out = [f'Notices for {task} (they changed what it claims; name them in its brief):']
    for n in notices:
        out.append('  ' + notice_line(n))
        out.append('    ' + notice_line2(n).strip())
    if more:
        out.append(f'  … {more} more: pm notices {claims[0] if claims else ""}')
    return out
def wake_text(task, notices, more):
    n = notices[0]
    if len(notices) == 1 and more == 0:
        return f"{n['task']} changed what you claim ({label(n)}; {fronts_text(n)}; {dialects_text(n)}; {short(n['commits'][0] if n['commits'] else '')}): name it in the brief (pm notices {term_of(n)})"
    k = len(notices) - 1 + more
    return f"{n['task']} changed what you claim ({label(n)}) and {k} more: name them in the brief (pm notices {term_of(n)})"
def dispatch_more(notices, more, claims):
    """Done.more of POST /api/dispatch: notices, notices_more, notices_term (first claim by ORDER BY pattern)."""
    return {'notices': notices, 'notices_more': more, 'notices_term': claims[0] if claims else ''}
def show_lines(notices):
    """pm show block: heading and two lines of each notice; empty list gives no lines."""
    if not notices:
        return []
    out = [f'Public-surface notices: {len(notices)}']
    for n in notices:
        out.append(notice_line(n))
        out.append(notice_line2(n))
    return out
def prompt_lines(task, notices, more):
    if not notices and not more:
        return []
    out = [f'Public-surface notices for {task} (name them in the brief or ask the PM):']
    for n in notices[:5]:
        out.append('  ' + notice_line(n))
    rest = len(notices) - 5 + more
    if rest > 0:
        out.append(f'  … {rest} more: pm notices {term_of(notices[0])}')
    return out


KINDS = ["SWITCH", "FOREIGN", "BACKUP", "COPY", "SEARCH", "TYPES", "WORKFLOW", "SURFACES", "PEOPLE", "AGENT",
         "EPICS", "TAKEOVER", "MACHINE", "BLOCKED", "RESUME", "DEAD-RUN", "LOST", "STALE", "BOX", "RED",
         "CAUSE", "RETURNED", "REVIEW", "NOBODY", "SURFACE", "CLOSE", "JOIN", "GOAL", "REPORT", "PAUSED"]

def merged_kinds():
    """KINDS on the merged tree with 16 (CHAT, CHAT-UNPLACED after RESUME) and 17 (CONDUCTOR after MACHINE)."""
    k = list(KINDS)
    k.insert(k.index("DEAD-RUN"), "CHAT-UNPLACED")
    k.insert(k.index("DEAD-RUN"), "CHAT")
    k.insert(k.index("MACHINE") + 1, "CONDUCTOR")
    return k

def cli_empty(terms, has_filter=False):
    if terms:
        return f"No surface notice matches {' '.join(terms)}."
    if has_filter:
        return "No surface notice matches."
    return "No surface notices yet."

def cli_more_line(terms, options, nxt):
    parts = ["pm notices"] + list(terms) + list(options) + ["--after", str(nxt)]
    return "… more: " + " ".join(parts)

def wake_surface(pm, lines):
    """lines: [(kind, item, key)] as wake.rs Lines. One SURFACE line per pending-dispatch task with a notice."""
    out = []
    for kind, item, key in lines:
        if kind not in ('RETURNED', 'REVIEW', 'NOBODY') or item not in pm.tasks:
            continue
        notices, more = pm.relevant(item)
        if notices or more:
            out.append({'kind': 'SURFACE', 'item': item, 'key': key,
                        'since': notices[0]['accepted'] if notices else None,
                        'text': wake_text(item, notices, more)})
    return out

SURFACE_NOTE = "; ".join

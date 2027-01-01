"""Plants the code faults of row 510 of it/B313.md on the merged tree and runs the paired cases of each.

Run in the root of a worktree of merge-20270102-r3 (tip 0daa0b1718) with this folder copied as it313/:
  python3 -B it313/faults313.py            all seven faults and the sound run before and after
  python3 -B it313/faults313.py 1 3        only faults 1 and 3, then nothing else
  python3 -B it313/faults313.py sound      only the sound run (integration cases and paired suite cases)

Each fault is the code reversal which row 510 names, applied to the source file and written back after its run.
The paired integration cases are run by it313/go.sh, the paired suite cases by cargo test with COBALTITE_CASES.
Prints the raw output of every command; exits 1 if an expectation does not hold."""
import os, subprocess, sys, pathlib

ROOT = pathlib.Path.cwd()
ALL_INTEGRATION = '486 487 488 489 490 491 494 495 496 512 515'

def edit(rel, old, new, count=1):
    p = ROOT / rel
    t = p.read_text()
    c = t.count(old)
    if c != count:
        raise SystemExit(f"{rel}: expected {count} match(es), found {c} for {old[:70]!r}")
    p.write_text(t.replace(old, new, count))

def remove_between(rel, start_marker, end_marker):
    p = ROOT / rel
    t = p.read_text()
    start = t.index(start_marker)
    end = t.index(end_marker, start)
    p.write_text(t[:start] + t[end:])

FAULT_FILES = {
    '1': ['crates/cobaltite-interp/src/objects.rs'],
    '2': ['crates/cobaltite-ir/src/lower.rs'],
    '3': ['crates/cobaltite-interp/src/objects.rs'],
    '4': ['crates/cobaltite-ir/src/one_storage.rs'],
    '5': ['apps/cobaltite-cli/src/refusals.rs'],
    '6': ['crates/cobaltite-ir/src/operands.rs'],
    '7': ['crates/cobaltite-interp/src/cics.rs'],
}

def apply_fault(n):
    if n == '1':
        edit('crates/cobaltite-interp/src/objects.rs',
'''        // Where each value is, for the address of a parameter (`tell_addresses`).
        let parameters = program.by_value.iter().flatten().map(|p| Some(local + p.address..local + p.address + p.size)).collect();
        let frame = Frame {
            program: id,
            base,
            parameters,
''',
'''        let frame = Frame {
            program: id,
            base,
            parameters: Vec::new(),
''')
    elif n == '2':
        edit('crates/cobaltite-ir/src/lower.rs', '    l.keep_values_of_method(&mut by_value);\n', '')
    elif n == '3':
        edit('crates/cobaltite-interp/src/objects.rs',
'''            copies,
            object: Some(object),
            local,
            saved: Default::default(),
            again: None,
            given_null: std::mem::take(&mut self.pending_nulls),
            omitted_values: std::mem::take(&mut self.pending_omitted),
            first_returned: None,
            held: Vec::new(),
            invoke_held: Vec::new(),
            has_given_code: false,
            altered,
''',
'''            copies,
            object: Some(object),
            local,
            saved: Default::default(),
            again: None,
            given_null: std::mem::take(&mut self.pending_nulls),
            omitted_values: std::mem::take(&mut self.pending_omitted),
            first_returned: None,
            held: Vec::new(),
            invoke_held: Vec::new(),
            has_given_code: false,
            altered: None,
''')
    elif n == '4':
        edit('crates/cobaltite-ir/src/one_storage.rs',
             '        self.is_micro_focus_method() || self.rules.has_gnucobol_pointers()',
             '        self.is_method() || self.rules.has_gnucobol_pointers()')
        edit('crates/cobaltite-ir/src/one_storage.rs',
             '        if self.is_micro_focus_method() || !self.is_linkage_record(record) || self.program.items[record].redefines.is_some()',
             '        if self.is_method() || !self.is_linkage_record(record) || self.program.items[record].redefines.is_some()')
    elif n == '5':
        edit('apps/cobaltite-cli/src/refusals.rs',
             '''let without_storage = text.contains(", as it does not have storage of its own, nor is it a parameter");''',
             '''let without_storage = text.ends_with(", as it does not have storage of its own, nor is it a parameter");''')
    elif n == '6':
        remove_between('crates/cobaltite-ir/src/operands.rs',
                       '        if let Some(name) = node.child_named("integerConstant") {',
                       '        if node.has_child("lengthOf") || node.has_child("byteLengthOf") {')
    elif n == '7':
        p = ROOT / 'crates/cobaltite-interp/src/cics.rs'
        t = p.read_text()
        old = '''            if at < leaving {
                if let (Some(altered), Some(loaded)) = (&left.altered, self.loaded.get_mut(left.program).and_then(|l| l.as_mut())) {
                    loaded.altered = altered.clone();
                }
            }
'''
        if t.count(old) != 1:
            raise SystemExit(f"cics.rs: restore block count {t.count(old)}")
        p.write_text(t.replace(old, '', 1))
    else:
        raise SystemExit(f'unknown fault {n}')

def run(cmd, env=None):
    e = dict(os.environ)
    if env:
        e.update(env)
    print(f'\n$ {cmd}' + ''.join(f' {k}={v}' for k, v in (env or {}).items()), flush=True)
    p = subprocess.run(cmd, shell=True, cwd=ROOT, env=e, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    sys.stdout.write(p.stdout)
    sys.stdout.flush()
    print(f'[exit {p.returncode}]', flush=True)
    return p.returncode, p.stdout

def go(ids):
    return run(f'bash it313/go.sh {ids}')

def suite(test, select=None, extra=''):
    env = {'COBALTITE_CASES': select} if select else None
    testname = {'call_cases': 'address_cases', 'control_cases': 'control_cases', 'file_cases': 'file_cases'}.get(test, '')
    if testname:
        cmd = f'cargo test --locked --no-fail-fast -p cobaltite-cli --test {test} {testname} -- --exact --nocapture'
    else:
        cmd = f'cargo test --locked --no-fail-fast -p cobaltite-cli --test {test} -- --nocapture'
    if extra:
        cmd += ' ' + extra
    return run(cmd, env)

# fault -> description, commands, expectations (text, present) and (text, absent)
FAULTS = {
    '1': ('take parameters out of Machine::enter (keep Vec::new())', [
        ('go', ('488b 486',)),
    ], [
        ('DIFF  486 r', True), ('DIFF  488b r', True),
    ]),
    '2': ('drop keep_values_of_method', [
        ('go', ('486',)),
    ], [
        ('DIFF  486 r', True),
    ]),
    '3': ('altered: None in the Frame of Machine::enter_method', [
        ('go', ('488a',)), ('suite', ('control_cases', 'CTL-404')),
    ], [
        ('DIFF  488a r', True), ('test result: FAILED', True), ('CTL-404', True),
    ]),
    '4': ('is_not_looked_at and redefining_parameter use is_method', [
        ('suite', ('call_cases', 'calls-2103,calls-2104,calls-2115')),
        ('suite', ('call_cases', 'calls-1923-mf,calls-1927-mf')),
        ('suite', ('address_beside_parameters', None)),
    ], [
        ('calls-2103', True), ('calls-2104', True), ('calls-2115', True), ('test result: FAILED', True),
        ('test result: ok', True),
    ]),
    '5': ('without_storage in refusals.rs back to ends_with', [
        ('go', ('515',)), ('suite', ('address_beside_parameters', None)),
    ], [
        ('DIFF  515a K', True), ('DIFF  515b K', True), ('test result: ok', True),
        ('test check_for_tells_the_refusals_and_check_and_lint_do_not_p264 ... ok', True),
    ]),
    '6': ('drop the constant branch of integer_in_clause', [
        ('go', ('487 494',)), ('suite', ('file_cases', 'FILES-1090')),
    ], [
        ('DIFF  487 r', True), ('DIFF  494 r', True), ('FILES-1090', True), ('test result: FAILED', True),
    ]),
    '7': ('drop the restore in unwind (cics.rs)', [
        ('suite', ('alter_cics', None)), ('suite', ('control_cases', 'CTL-420')),
    ], [
        ('test result: FAILED', True), ('the_level_which_stays_keeps_its_alter_cics_ts_5_3', True),
        ('test result: ok', True),
    ]),
}

RESTORE_BLOCK = '''            if at < leaving {
                if let (Some(altered), Some(loaded)) = (&left.altered, self.loaded.get_mut(left.program).and_then(|l| l.as_mut())) {
                    loaded.altered = altered.clone();
                }
            }
'''
UNCONDITIONAL_RESTORE = '''            if let Some(altered) = &left.altered {
                self.loaded[left.program].as_mut().expect("it was called").altered = altered.clone();
            }
'''

def do_fault7():
    print('\n===== fault 7: in T1351 drop the restore in unwind (cics.rs) =====', flush=True)
    print('(it/B313.md row 510 words fault 7 "drop the restore in unwind" and pairs it with CTL-420, which on the merged tree is CTL-444 at alter_cics.rs::the_level_which_stays_keeps_its_alter_cics_ts_5_3 after the T1350 join; CTL-420 in control_cases is T1350\'s index case.)', flush=True)
    print('Two reversions are recorded: (a) the literal wording, the restore block removed; (b) the T1351 round-2 guard `at < leaving` dropped, which restores unconditionally as before that round and is what CTL-444 tests (T1351-code.tsv control).', flush=True)
    rel = 'crates/cobaltite-interp/src/cics.rs'
    original = (ROOT / rel).read_text()
    results = []
    wrong = []
    try:
        # (a) remove the restore block literally
        if original.count(RESTORE_BLOCK) != 1:
            raise SystemExit('cics.rs restore block not found')
        (ROOT / rel).write_text(original.replace(RESTORE_BLOCK, '', 1))
        d = subprocess.run(['git', 'diff', '--', rel], cwd=ROOT, capture_output=True, text=True)
        print('\n--- 7a: restore block in unwind removed (literal wording of row 510) ---', flush=True)
        sys.stdout.write(d.stdout)
        code_a, out_a = suite('alter_cics', None)
        results.append(('7a alter_cics (restore block removed)', code_a, out_a))
        if code_a != 0:
            wrong.append('7a: alter_cics did not stay green (expected: no test turns red)')
        (ROOT / rel).write_text(original)
        # (b) drop the guard at < leaving: restore unconditionally
        guarded = original.replace(RESTORE_BLOCK, UNCONDITIONAL_RESTORE, 1)
        if guarded == original:
            raise SystemExit('cics.rs guard block not found')
        (ROOT / rel).write_text(guarded)
        d = subprocess.run(['git', 'diff', '--', rel], cwd=ROOT, capture_output=True, text=True)
        print('\n--- 7b: guard `at < leaving` dropped, restore unconditional (T1351 round 2 reverted) ---', flush=True)
        sys.stdout.write(d.stdout)
        code_b, out_b = suite('alter_cics', None)
        results.append(('7b alter_cics (guard dropped)', code_b, out_b))
        if code_b == 0:
            wrong.append('7b: alter_cics did not fail')
        for text in ['test result: FAILED', 'the_level_which_stays_keeps_its_alter_cics_ts_5_3', '2 P3', 'it was called']:
            if text not in out_b:
                wrong.append(f'7b missing {text!r}')
        code_c, out_c = suite('control_cases', 'CTL-420')
        results.append(('control_cases CTL-420 (T1350 index case)', code_c, out_c))
        if code_c != 0:
            wrong.append('CTL-420 did not stay green')
    finally:
        (ROOT / rel).write_text(original)
    for label, code, out in results:
        print(f'[fault 7] {label}: ' + ('exit 0' if code == 0 else f'exit {code}'), flush=True)
    if wrong:
        print('[fault 7] UNEXPECTED: ' + '; '.join(wrong), flush=True)
        return False
    print('[fault 7] as expected: literal removal turns no test red; dropping the guard of the restore turns CTL-444 (alter_cics) red, CTL-420 stays green', flush=True)
    return True

def do_fault(n):
    if n == '7':
        return do_fault7()
    what, cmds, checks = FAULTS[n]
    print(f'\n===== fault {n}: {what} =====', flush=True)
    originals = {rel: (ROOT / rel).read_text() for rel in FAULT_FILES[n]}
    outs = []
    try:
        apply_fault(n)
        d = subprocess.run(['git', 'diff', '--'] + FAULT_FILES[n], cwd=ROOT, capture_output=True, text=True)
        print('--- code reversal applied ---', flush=True)
        sys.stdout.write(d.stdout)
        sys.stdout.flush()
        for kind, args in cmds:
            if kind == 'go':
                code, out = go(args[0])
            else:
                code, out = suite(*args)
            outs.append((kind, args, code, out))
    finally:
        for rel, text in originals.items():
            (ROOT / rel).write_text(text)
    all_text = '\n'.join(o for _, _, _, o in outs)
    # A green control run is one whose output has 'test result: ok'; the red runs must not.
    wrong = []
    for text, present in checks:
        if present and text not in all_text:
            wrong.append(f'missing {text!r}')
        if not present and text in all_text:
            wrong.append(f'unexpected {text!r}')
    # specific run checks: which run is green/red
    kinds = [(kind, args, code, out) for kind, args, code, out in outs]
    if n in ('1', '2', '3', '5', '6'):
        if kinds[0][2] == 0:
            wrong.append('the integration run did not fail')
    if n == '3':
        if kinds[1][2] == 0:
            wrong.append('CTL-404 did not fail')
    if n == '4':
        if kinds[0][2] == 0:
            wrong.append('CALLS-2103/2104/2115 did not fail')
        if kinds[1][2] != 0:
            wrong.append('CALLS-1923-mf/1927-mf did not stay green')
        if kinds[2][2] != 0:
            wrong.append('existing tests of address_beside_parameters turned red')
    if n == '5':
        if kinds[1][2] != 0:
            wrong.append('address_beside_parameters did not stay green')
    if n == '6':
        if kinds[0][2] == 0 or kinds[1][2] == 0:
            wrong.append('487/494 or FILES-1090 did not fail')
    if n == '7':
        if kinds[0][2] == 0:
            wrong.append('alter_cics (CTL-444) did not fail')
        if kinds[1][2] != 0:
            wrong.append('CTL-420 did not stay green')
    for kind, args, code, out in kinds:
        label = f'{kind} {args[0]}' if kind == 'go' else f'{args[0]} {args[1] or ""}'.strip()
        state = 'exit 0' if code == 0 else f'exit {code}'
        print(f'[fault {n}] {label}: {state}', flush=True)
    if wrong:
        print(f'[fault {n}] UNEXPECTED: ' + '; '.join(wrong), flush=True)
        return False
    print(f'[fault {n}] as expected', flush=True)
    return True

def sound(tag):
    print(f'\n===== sound run ({tag}) =====', flush=True)
    results = []
    results.append(('go ' + ALL_INTEGRATION, *go(ALL_INTEGRATION)))
    results.append(('control_cases CTL-404', *suite('control_cases', 'CTL-404')))
    results.append(('control_cases CTL-420', *suite('control_cases', 'CTL-420')))
    results.append(('call_cases calls-2103,calls-2104,calls-2115,calls-1923-mf,calls-1927-mf', *suite('call_cases', 'calls-2103,calls-2104,calls-2115,calls-1923-mf,calls-1927-mf')))
    results.append(('file_cases FILES-1090', *suite('file_cases', 'FILES-1090')))
    results.append(('alter_cics', *suite('alter_cics', None)))
    results.append(('address_beside_parameters', *suite('address_beside_parameters', None)))
    bad = []
    for name, code, out in results:
        print(f'[sound] {name}: ' + ('exit 0' if code == 0 else f'exit {code}'), flush=True)
        if code != 0:
            bad.append(name)
    if bad:
        print(f'[sound] {tag}: NOT GREEN: ' + ', '.join(bad), flush=True)
    else:
        print(f'[sound] {tag}: green ({len(results)} commands exit 0)', flush=True)
    return not bad

def main():
    args = sys.argv[1:]
    if not args:
        ok = sound('before faults')
        for n in '1234567':
            ok = do_fault(n) and ok
        ok = sound('restored build') and ok
        sys.exit(0 if ok else 1)
    ok = True
    for a in args:
        if a == 'sound':
            ok = sound('restored build') and ok
        else:
            ok = do_fault(a) and ok
    print('\nFAULTS510: ' + ('as expected' if ok else 'NOT as expected'), flush=True)
    sys.exit(0 if ok else 1)

if __name__ == '__main__':
    main()

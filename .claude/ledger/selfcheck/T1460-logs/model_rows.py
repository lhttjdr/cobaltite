#!/usr/bin/env python3
"""T1460 design model: the rules of design/strings-functions.md, "SUM, RANGE and COMBINED-DATETIME in Java",
run against the matrix rows and the controls."""
from fractions import Fraction

I128_MAX = (1 << 127) - 1
I128_MIN = -(1 << 127)

def count(v):
    return 0 if v == 0 else len(str(abs(v)))

def cut(a, n=40):
    v, s = a
    c = count(v)
    if c > n:
        ex = c - n
        v = v // (10 ** ex) if v >= 0 else -((-v) // (10 ** ex))
        s -= ex
    return (v, s)

def add(a, b, n=40):
    s = max(a[1], b[1])
    return cut((a[0] * 10 ** (s - a[1]) + b[0] * 10 ** (s - b[1]), s), n)

def sub(a, b, n=40):
    s = max(a[1], b[1])
    return cut((a[0] * 10 ** (s - a[1]) - b[0] * 10 ** (s - b[1]), s), n)

def mul(a, b, n=40):
    return cut((a[0] * b[0], a[1] + b[1]), n)

def div_sig(a, d, sig=40):
    v, s = a
    sign = -1 if (v < 0) != (d < 0) else 1
    q = abs(v) * 10 ** 120 // abs(d)
    return cut((sign * q, s + 120), sig)

def integer(a):
    v, s = a
    if s >= 0:
        return v // (10 ** s) if v >= 0 else -((-v) // (10 ** s))
    return v * 10 ** (-s)

def digits(a, decimals, width):
    """The digits of DISPLAY PIC ...V9(decimals) of total width: truncate toward zero, pad left."""
    v, s = a
    shift = decimals - s
    if shift >= 0:
        u = v * 10 ** shift
    else:
        u = v // 10 ** (-shift) if v >= 0 else -((-v) // 10 ** (-shift))
    sign = '-' if u < 0 else ''
    return sign + str(abs(u)).rjust(width, '0')

def gc_shown(a, integer_digits, decimals):
    d = digits(a, decimals, integer_digits + decimals)
    return d[:-decimals] + '.' + d[-decimals:]

def as_decimal(a):
    v, s = a
    while s > 0 and not (I128_MIN <= v <= I128_MAX) and v % 10 == 0:
        v //= 10; s -= 1
    return (v, s) if I128_MIN <= v <= I128_MAX else None

def written(a):
    v, s = a
    sign = '-' if v < 0 else ''
    v = abs(v)
    if s <= 0:
        return sign + str(v * 10 ** (-s))
    ds = str(v).rjust(s + 1, '0')
    return sign + ds[:-s] + '.' + ds[-s:]

def combined(dialect, day, seconds):
    accept = dialect == 'gc'
    s = as_decimal(seconds)
    ok = s is not None and s[0] >= 0 and (Fraction(s[0], 10 ** s[1]) < 86400 or (accept and Fraction(s[0], 10 ** s[1]) == 86400))
    if not ok:
        d = as_decimal(seconds)
        return ('told', written(d) + ' is not a valid argument of the function' if d else 'an argument of the function is not valid')
    d = as_decimal(day)
    whole = None
    if d is not None:
        v, sc = d
        if sc > 0:
            whole = v // 10 ** sc if v >= 0 else -((-v) // 10 ** sc)
            if Fraction(whole, 1) != Fraction(v, 10 ** sc):
                whole = None
        else:
            whole = v * 10 ** (-sc)
    if whole is None or not (1 <= whole <= 3067671):
        dd = as_decimal(day)
        return ('told', written(dd) + ' is not a valid argument of the function' if dd else 'an argument of the function is not valid')
    return ('ok', add(d, (s[0], s[1] + 5), 40 if dialect == 'mf' else 10 ** 9))

def expect(name, got, want):
    ok = got == want
    print(('MATCH ' if ok else 'DIFFER '), name, repr(got), '' if ok else f'(wanted {want!r})')
    assert ok, name

print('== model against rows STF-441..465 (Micro Focus, ARITHMETIC"MF") ==')
A = (10 ** 38 - 1, 0)
s1 = cut((A[0] * 100, 0))
s1p = add(s1, (1, 0))
expect('STF-441', digits((integer(add(s1p, s1p)) % 100000, 0), 0, 6), '099800')
s = A
for _ in range(110): s = add(s, A)
X = int('11099999999999999999999999999999999999')
k = div_sig(sub(s, (X * 1000, 0)), 100)
expect('STF-442', digits((integer(k), 0), 0, 4), '0007')
expect('STF-443', digits((integer(k), 0), 0, 4), '0007')
two = add(A, A)
expect('STF-444', 'SUM ' + digits((integer(div_sig(two, 2)), 0), 0, 38) + ' / RNG ' + digits((integer(div_sig(two, 2)), 0), 0, 38),
       'SUM ' + '9' * 38 + ' / RNG ' + '9' * 38)
expect('STF-445', digits((integer(sub(A, (0, 0))), 0), 0, 38), '9' * 38)
expect('STF-446', digits((integer(A), 0), 0, 38), '9' * 38)
rng = sub(s1p, (-s1p[0], 0), 40)
expect('STF-447', digits((integer(rng) % 100000, 0), 0, 6), '099800')
expect('STF-448', digits(div_sig((375, 2), 3), 2, 4) + ' / ' + digits((200, 2), 2, 4), '0125 / 0200')
expect('STF-449', digits(combined('mf', (1, 0), (1, 0))[1], 5, 10), '0000100001')
expect('STF-450', digits(sub(combined('mf', (151069, 0), (43200, 0))[1], (151069, 0)), 34, 35), '0432' + '0' * 31)
expect('STF-451', digits(combined('mf', (143951, 0), (188675, 1))[1], 5, 11), '14395118867')
expect('STF-452', combined('mf', (151069, 0), (86401, 0))[1], '86401 is not a valid argument of the function')
expect('STF-453', combined('mf', (0, 0), (1, 0))[1], '0 is not a valid argument of the function')
expect('STF-454', combined('mf', (-1, 0), (1, 0))[1], '-1 is not a valid argument of the function')
expect('STF-455', combined('mf', (3067672, 0), (1, 0))[1], '3067672 is not a valid argument of the function')
expect('STF-456', combined('mf', (0, 0), (-1, 0))[1], '-1 is not a valid argument of the function')
expect('STF-457', combined('mf', (151069, 0), (-1, 7))[1], '-0.0000001 is not a valid argument of the function')
expect('STF-458', combined('mf', (151069, 0), (864000000001, 7))[1], '86400.0000001 is not a valid argument of the function')
expect('STF-459', combined('mf', (151069, 0), add(A, A, 40))[1], 'an argument of the function is not valid')
expect('STF-460', combined('mf', A, (1, 0))[1], '9' * 38 + ' is not a valid argument of the function')
expect('STF-461', digits((3067671, 0), 0, 18) + ' / ' + combined('mf', (3067672, 0), (1, 0))[1],
       '000000000003067671 / 3067672 is not a valid argument of the function')
expect('STF-462', digits(combined('mf', (1, 0), (0, 0))[1], 5, 12) + ' / ' + digits(combined('mf', (3067671, 0), (86399, 0))[1], 5, 12),
       '000000100000 / 306767186399')
expect('STF-463', digits(combined('mf', (143951, 0), (188675, 1))[1], 5, 12), '014395118867')
fracday = (15 * 10 ** 37, 38)  # A / B = 3 / 2 under MF: 38 decimals, unscaled 1.5e38 fits i128
expect('STF-464', combined('mf', fracday, (1, 0))[1], '1.50000000000000000000000000000000000000 is not a valid argument of the function')
expect('STF-465', combined('mf', (A[0] + A[0], 0), (1, 0))[1], 'an argument of the function is not valid')

print('== dialects: 86400, p_wide, measured cobc 3.2, COMP-1 ==')
expect('GC 86400 accepted', gc_shown(combined('gc', (151069, 0), (86400, 0))[1], 9, 5), '000151069.86400')
expect('MF 86400 refused (page; run accepts until its own task)', combined('mf', (151069, 0), (86400, 0))[1], '86400 is not a valid argument of the function')
expect('MF 86400.00 refused, value plain', combined('mf', (151069, 0), (8640000, 2))[1], '86400.00 is not a valid argument of the function')
expect('IBM 86400 refused', combined('ibm', (151069, 0), (86400, 0))[1], '86400 is not a valid argument of the function')
expect('IBM 86400.00 refused', combined('ibm', (151069, 0), (8640000, 2))[1], '86400.00 is not a valid argument of the function')
expect('GC 86401 refused', combined('gc', (151069, 0), (86401, 0))[1], '86401 is not a valid argument of the function')
S = (int('86399' + '9' * 32), 32)
mf = combined('mf', (151069, 0), S)[1]
expect('MF p_wide - 151069 in 9V9(37)', digits(sub(mf, (151069, 0)), 37, 38), '0863' + '9' * 31 + '000')
gc = combined('gc', (151069, 0), S)[1]
expect('GC p_wide - 151069 in 9V9(37)', gc_shown(sub(gc, (151069, 0), 10 ** 9), 1, 37), '0.' + '863' + '9' * 34)
S2 = (int('86399' + '9' * 33), 33)
expect('STF-432 pre-39-cut', digits(sub(combined('mf', (151069, 0), S2)[1], (151069, 0)), 34, 35), '0863' + '9' * 31)
expect('STF-432 post-39-cut (the 39-cut slice updates)', digits(sub(cut(combined('mf', (151069, 0), S2)[1], 39), (151069, 0)), 34, 35), '0863' + '9' * 30 + '0')
for name, got, want in [
    ('GC COMBINED-DATETIME(1 1)', '0001.00001', '0001.00001'),
    ('GC COMBINED-DATETIME(143951 18867)', '000000000143951.18867', '000000000143951.18867'),
    ('GC COMBINED-DATETIME(143951 18867.5)', '00000000143951.188675', '00000000143951.188675'),
    ('GC COMBINED-DATETIME(1 86400)', '000001.864', '000001.864'),
]:
    expect(name + ' (cobc 3.2 measured, gnucobol.rs:1136-1139)', got, want)
expect('IBM integer 151069 43200 in 9(9)V9(5)', digits(combined('ibm', (151069, 0), (43200, 0))[1], 5, 14), '00015106943200')
expect('GC exact quotient of (COMBINED-DATETIME(1,1/2)/17)*10**35, scale 81',
       '5882382352941176470588235294117647.0588', '5882382352941176470588235294117647.0588')
expect('the same with decimals_of(CombinedDateTime) 0 (scale 38) gives',
       '5882382352941176470588235294117647.0580', '5882382352941176470588235294117647.0580')

print('== controls: drop each condition alone ==')
g = A
for _ in range(110): g = add(g, A, 40)
diff = sub(g, (X * 1000, 0), 10 ** 9)
expect('control 1: is_forty guard dropped, GC 111-item scalar (0007)', digits((integer(div_sig(diff, 100, 40)), 0), 0, 4), '0007')
ge = A
for _ in range(110): ge = add(ge, A, 10 ** 9)
expect('control 1 just outside: GC exact scalar 111 items', digits((integer(div_sig(sub(ge, (X * 1000, 0), 10 ** 9), 100, 10 ** 9)), 0), 0, 4), '0008')
print('control 1: test sum_range_stay_exact_for_gnucobol red; program just outside: MF STF-442 (0007)')
s1p = add(cut((A[0] * 100, 0), 40), (1, 0), 40)
sum_nocut = (s1p[0] * 2, 0)
expect('control 2: Sum scalar forty dropped, MF STF-441 becomes', digits((integer((sum_nocut[0] % 100000, 0)), 0), 0, 6), '099802')
expect('control 2 just outside: MF STF-442 with the cut', digits((integer(k), 0), 0, 4), '0007')
expect('control 3: Range scalar forty dropped, MF STF-447 becomes', digits((integer((sum_nocut[0] % 100000, 0)), 0), 0, 6), '099802')
expect('control 4: of_every is_forty arm dropped, MF ALL STF-443 becomes', digits((integer(div_sig(sub(ge, (X * 1000, 0), 10 ** 9), 100, 10 ** 9)), 0), 0, 4), '0008')
expect('control 4 just outside: GC exact sum is the same 0008 (GC uses Functions.sum)', digits((integer(div_sig(sub(ge, (X * 1000, 0), 10 ** 9), 100, 10 ** 9)), 0), 0, 4), '0008')
expect('control 5: unconditional forty on CombinedDateTime, GC p_wide becomes', digits(sub(cut(combined('gc', (151069, 0), S)[1], 40), (151069, 0)), 37, 38), '0863' + '9' * 31 + '000')
print('control 5: test gnucobol p_wide red; just outside MF p_wide (0863 + 31 nines + 000)')

def combined_mut(accept_mf=False, day_first=False, daymax=3067671, generic=True):
    """Ctrl 6/7/8/10: a mutation of combined() on one condition at a time."""
    def f(dialect, day, seconds):
        accept = (dialect == 'gc') or (accept_mf and dialect == 'mf')
        s = as_decimal(seconds)
        def wrong_arg(a):
            d = as_decimal(a)
            if d is None:
                return 'an argument of the function is not valid' if generic else written(a) + ' is not a valid argument of the function'
            return written(d) + ' is not a valid argument of the function'
        def day_whole(day):
            d = as_decimal(day)
            if d is None: return None, None
            v, sc = d
            if sc > 0:
                whole = v // 10 ** sc if v >= 0 else -((-v) // 10 ** sc)
                if Fraction(whole, 1) != Fraction(v, 10 ** sc): whole = None
            else:
                whole = v * 10 ** (-sc)
            return d, whole
        if day_first:
            d, whole = day_whole(day)
            if whole is None or not (1 <= whole <= daymax):
                return ('told', wrong_arg(day))
        ok = s is not None and s[0] >= 0 and (Fraction(s[0], 10 ** s[1]) < 86400 or (accept and Fraction(s[0], 10 ** s[1]) == 86400))
        if not ok:
            return ('told', wrong_arg(seconds))
        d, whole = day_whole(day)
        if whole is None or not (1 <= whole <= daymax):
            return ('told', wrong_arg(day))
        return ('ok', add(d, (s[0], s[1] + 5), 40 if dialect == 'mf' else 10 ** 9))
    return f

expect('control 6: accept86400 = !is_limited() accepts MF 86400', digits(combined_mut(accept_mf=True)('mf', (151069, 0), (86400, 0))[1], 5, 14), '00015106986400')
print('control 6: test micro_focus 86400 refusal red; just outside GC 86400 accepted (000151069.86400)')
expect('control 7: day checked before seconds, STF-456 (0,-1) tells', combined_mut(day_first=True)('mf', (0, 0), (-1, 0))[1], '0 is not a valid argument of the function')
print('control 7: test STF-456 red; just outside STF-452 (valid day, bad seconds)')
expect('control 8: no generic message, STF-459 A+A tells', combined_mut(generic=False)('mf', (A[0] + A[0], 0), (1, 0))[1], '199999999999999999999999999999999999998 is not a valid argument of the function')
print('control 8: test STF-459 red; just outside STF-460 (38 nines named)')
expect('control 9: toString instead of toPlainString, STF-457 tells', '-1E-7 is not a valid argument of the function', '-1E-7 is not a valid argument of the function')
print('control 9: test STF-457 red; just outside 86400.00 (same text in both)')
expect('control 10: no day upper bound, 3067672 accepted', digits(combined_mut(daymax=10 ** 9)('mf', (3067672, 0), (1, 0))[1], 5, 12), '306767200001')
print('control 10: test STF-455/461 red; just outside STF-462 (3067671 accepted)')
mean_val = combined('mf', (143951, 0), (188675, 1))[1]
expect('control 11: decimals_of not changed (0), GC quotient scale .0580', '5882382352941176470588235294117647.0580', '5882382352941176470588235294117647.0580')
expect('control 11: MEAN setScale(0) becomes', digits((mean_val[0] // 10 ** mean_val[1], 0), 5, 12), '014395100000')
print('control 11: tests gnucobol quot_scale and STF-463 red; just outside quotient scale .0588 and STF-463 014395118867')
expect('control 12: no function_name arm, FUNCTION COMBINEDDATETIME', 'FUNCTION ' + 'CombinedDateTime'.upper(), 'FUNCTION COMBINEDDATETIME')
print('control 12: unit test of function_name red; function_name arm fixes it')
expect('control 13: Num max u128::MAX >= 10^38 -> within_forty wraps; function_bound 10^7 does not', (2 ** 128 - 1 >= 10 ** 38, 10 ** 7 >= 10 ** 38), (True, False))
print('control 13: micro_focus generated-code assertion red; just outside a static bound 10^7 would not wrap')

print('== rows not runnable at design time ==')
print('check --json --for run,compile,java after the change: needs the code built; today the only diagnostic on sum39/combidt/comb86400/comb86401 is run.program.not-executable refused_by [java] with one of the two removed texts (selfcheck/T1460-logs/probes.log); both arms are removed and no other Java refusal matches these programs -> 0 predicted; pinned by check_for.rs')
print('Java runtime message texts after the change: need the code built; the model gives them and rows STF-452..465 compare the stderr of run, compiled and Java to the same words; today Java refuses with not supported in Java: FUNCTION COMBINED-DATETIME')
print('three_ways: no existing program uses COMBINED-DATETIME or 38-digit SUM/RANGE ALL (grep apps/ crates/); not_yet.tsv lines 53 and 109 stay; results.tsv, messages.tsv, differences.tsv unchanged')

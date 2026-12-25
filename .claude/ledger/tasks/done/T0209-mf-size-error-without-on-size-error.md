---
id: T0209
title: Research - MF result of a size error without ON SIZE ERROR (NOHOSTARITHMETIC default, HOSTARITHMETIC uncovered cases)
owner: manual-researcher
priority: high
size: S
estimate_h: 0.5
actual_min: 12
progress: 100
state: merged
worktree: none
branch: none
depends: []
claims: []
evidence: VC 11.0 en yaGIFm~isanvDJYFRzN45g, JjsBShuhK2LpNhRj4yvPVA, e_tGrNvvqQi1SuyfwFUsHw, gor1gbCfj_mv7KpGDb7mTQ; VC 11.0/8.0 ja HRLHLHPDF60TU902, HRLHLHCLANU939, HRLHLHCLANU940, HRLHLHCLANU943, HRCDRHCDIR73, HRCDRHCDIR8C, HRCDRHCDIR1A, HRCDRHCDIR1Z, HRCDRHCDIR1U; SE 4.0 SP2 ja cyadir (TRUNC, HOSTARITHMETIC); NX 3.0-4.0 lrclan (old NOTRUNC row, superseded)
commits: []
updated: 2026-12-22 14:44
---
## Brief
What MF manuals (LR, directive pages TRUNC, ARITHMETIC, HOSTARITHMETIC, CHECK, size error conditions, all versions, en/ja) say the stored result is when a size error occurs without ON SIZE ERROR, per USAGE (DISPLAY, COMP-3, COMP/BINARY with TRUNC values, COMP-5/X, floating) and per default directives; and for the HOSTARITHMETIC uncovered cases. Conclude per case: documented value (keep/execute) or undefined (refuse at run time when the size error actually happens). Propose tests with page IDs. No code, no EC2.
## Time
- 2026-12-22 14:32 → 14:44 manual-researcher (12 min)
## Log
- 2026-12-22 14:32 manual-researcher: started; read number.rs put() (decimal: value % 10**digits; bytes/Wrapped: value % 2**bits when not checked), MF-run.toml binary="picture", comp-5="wraps".
- 2026-12-22 14:35 manual-researcher: LR "ON SIZE ERROR Phrase Not Specified": undefined, in every version from NX 3.0 to VC 11.0 (en yaGIFm~isanvDJYFRzN45g; ja HRLHLHPDF60TU902; ED 2.1 en; NX 5.1 WP1 lhpdf60t_1; NX 3.0 lrpdf6 10.1.5.2.1).
- 2026-12-22 14:38 manual-researcher: TRUNC table (LR "Example of Truncation") and TRUNC/HOSTARITHMETIC/ARITHMETIC/COMP/COMP-5/CHECK/CHECKDIV directive pages read in VC 11 ja, VC 8 ja, SE 4.0 SP2 ja cyadir. NOTRUNC "ADD 250" row was "7" in NX 3.0/3.1/4.0, MFE 2.5 SP1, ED 2.1-2.3 ja HRLHLHCLAN01; "undefined results" from NX 5.0 / MFE 3.0 on and in VC 11 en/ja -> later wins.
- 2026-12-22 14:42 manual-researcher: searched floating-point overflow, "overflow" in OC 4.1 / SE 2.0 em*, lr*, cyadir; nothing states a value. COMP directive (OC 4.1 cyadir, VC 11 HRCDRHCDIR1Z) calls its overflow "defined (but nonstandard)" without stating it.
- 2026-12-22 14:44 manual-researcher: Result written; progress 100 (all cases of the brief concluded).
## Result
**Conclusion.** Without ON SIZE ERROR, Micro Focus leaves the stored value undefined, with three exceptions that are documented. Today's run cuts modulo 10**digits (or 2**bits) in every case, which is a guess outside those three.

Documented value (keep and execute):
1. HOSTARITHMETIC, target DISPLAY, COMP-3 or COMP-6, no floating-point source, no `**` and no intrinsic function, composite and intermediate results of 31 digits or fewer: the high-order decimal digits are cut. Sources: HRCDRHCDIR8C (VC 8.0/11.0 ja), SE 4.0 SP2 cyadir HOSTARITHMETIC. (T0196 already has tests for this.)
2. COMP/BINARY/COMP-4 under plain TRUNC: decimal cut to the PICTURE. "MOVE 13 TO A, ADD 150 TO A" gives 63 and ADD 250 gives 63 (PIC 99 COMP). Sources: e_tGrNvvqQi1SuyfwFUsHw (VC 11 en) = HRLHLHCLANU940 (ja); HRCDRHCDIR73 "TRUNC: COMP、BINARY、および COMP-4 項目に格納されているすべてのデータを、PICTURE 句に指定された桁数まで 10 進単位で切り捨てます。"
3. COMP/BINARY/COMP-4 under NOTRUNC, and COMP-X/COMP-5 (which TRUNC does not affect), when the result fits the bytes: stored whole, beyond the PICTURE digits. ADD 150 gives 163 under NOTRUNC (e_tGrNvvqQi1SuyfwFUsHw). For COMP-X/COMP-5 the value "is limited to the largest binary number for which the allocated storage has space", and the 9s decide the size error only "if the item is a destination field in an arithmetic operation including an ON SIZE ERROR or NOT ON SIZE ERROR clause" (gor1gbCfj_mv7KpGDb7mTQ, HRLHLHCLANU943).

Undefined (refuse at run time when the size error actually happens):
4. DISPLAY, COMP-3, COMP-6 under NOHOSTARITHMETIC (the default): yaGIFm~isanvDJYFRzN45g "When a size error condition occurs, the value of those resultant- identifier(s) affected is undefined. Any subsequent use of the resultant-identifier(s) affected is also unpredictable in effect." (ja HRLHLHPDF60TU902 "その影響を受ける結果の一意名の値は不定となる"). The same in every version back to NX 3.0 (lrpdf6 10.1.5.2.1).
5. HOSTARITHMETIC outside its four conditions (floating-point source, `**`, intrinsic function, more than 31 digits): rule 4 applies again. No page gives a value.
6. COMP/BINARY/COMP-4 under TRUNC"ANSI" (the default): HRCDRHCDIR73 "サイズ エラー状態の原因となる算術文、および ON SIZE ERROR 指定がない算術文の場合、結果は予測できません。" (SE 4.0 SP2 cyadir the same); table: ADD 150 and ADD 250 give "undefined results".
7. NOTRUNC, COMP-X, COMP-5 when the result does not fit the bytes: table row "ADD 250" under NOTRUNC = "undefined results" (VC 11 en e_tGrNvvqQi1SuyfwFUsHw, ja HRLHLHCLANU940, NX 5.0 on). NX 3.0/3.1/4.0 lrclan and MFE 2.5 SP1 showed 7 (binary wrap), and the ED 2.1-2.3 ja HRLHLHCLAN01 too; the later manuals win. For COMP-X/COMP-5 beyond the bytes, the general rule 4 applies (no page gives a value). So `comp-5 = "wraps"` is a guess for this case.
8. Floating-point targets (COMP-1, COMP-2, FLOAT-*) whose exponent overflows: no page found; rule 4 applies.
9. The COMP directive (not default): its overflow behaviour is "defined (but nonstandard)" (OC 4.1 cyadir; VC 11 HRCDRHCDIR1Z "ANSI 規格ではない方法で動作します"), but no page states it: refuse.

Directives that do not change this: ARITHMETIC (HRCDRHCDIR1A) only decides how intermediate results are cut (MF/ISO2002/ANSI not at all; ENTCOBOL, OS390, OSVS, VSC2 by the IBM rules); CHECK (HRCDRHCDIR8E) checks division by zero, null procedure pointers and recursion, not size errors. Division by zero has its own rule (CHECKDIV, HRCDRHCDIR1U, already in MF-run.toml).

The LR also says that the size error itself is always decided by the PICTURE digits, whatever the directive (JjsBShuhK2LpNhRj4yvPVA / HRLHLHCLANU939 "Regardless of the setting of any directive, an arithmetic statement gives the size error condition if the result has more decimal digits than specified in the PICTURE clause"); only the stored value differs as above. Note that this sentence conflicts with the NOTRUNC 163 row and the COMP-X rule; the table and the COMP-X page are the specific rules.

**Proposed tests** (interp, MF dialect; each names the page ID):
- `size_error_display_undefined_yagifm`: PIC 99 DISPLAY, ADD 150 without ON SIZE ERROR, NOHOSTARITHMETIC: refused at run time with the page in the message; the same COMP-3 and COMP-6; no refusal when no size error happens.
- `size_error_display_on_size_error_unchanged_x_izepbz`: with ON SIZE ERROR, unchanged (X~izEPBZ_fizqEGvwTzZCw / HRLHLHPDF60TU903), to pin that the refusal is only for the missing phrase.
- `host_arithmetic_hrcdrhcdir8c_*` (T0196, keep) plus `host_arithmetic_uncovered_hrcdrhcdir8c`: HOSTARITHMETIC with a COMP-2 source, with `**`, with FUNCTION, with 32-digit intermediate: refused when the size error happens.
- `trunc_plain_decimal_cut_e_tgrnvvqqi1suyfwfushw`: PIC 99 COMP, TRUNC: ADD 150 -> 63, ADD 250 -> 63.
- `trunc_ansi_size_error_undefined_hrcdrhcdir73`: default TRUNC"ANSI": ADD 150 and ADD 250 refused.
- `notrunc_binary_e_tgrnvvqqi1suyfwfushw`: NOTRUNC: ADD 150 -> 163; ADD 250 refused.
- `comp_x_comp_5_capacity_gor1gbcfj`: PIC 99 COMP-X/COMP-5 (1 byte), ADD 150 -> 163 without the phrase; with ON SIZE ERROR unchanged; ADD 250 refused (replaces the wrap).
- `float_overflow_size_error_undefined_yagifm`: COMP-2 overflow refused.
- `comp_directive_overflow_hrcdrhcdir1z`: COMP directive + overflow refused.

**Code consequences (for the runtime engineer, not done here):** `Picture::put` with `checked=false` must not cut modulo 10**digits or 2**bits except in cases 1-3; the other cases need a run-time refusal (only when the size error occurs). MF-run.toml `comp-5 = "wraps"` needs splitting into "within the bytes" (documented) and "beyond the bytes" (undefined). Other dialects that rely on the modulo (GnuCOBOL, IBM, ...) are outside this task.

**Evidence draft for docs/evidence.md** (en; zh/ja to be translated by the docs owner), anchor `mf-size-error-without-phrase`:

> ## Micro Focus: stored value after a size error without ON SIZE ERROR
>
> Looked for on 2026-12-22. Conclusion: undefined except HOSTARITHMETIC decimal targets, TRUNC, and NOTRUNC/COMP-X/COMP-5 within their bytes; see semantic-rules.md.
>
> - `reference/micro-focus/`: LR size error pages of NX 3.0, 3.1, 4.0, 5.1 WP1, MFE 2.5 SP1, 3.0, ED 2.1 en, ED 3.0-11.0 ja, VC 8.0, 11.0 ja, VC 11.0 en: all "undefined".
> - Truncation example: NX 3.0-4.0, MFE 2.5 SP1, ED 2.1-2.3 ja (HRLHLHCLAN01) give 7 for NOTRUNC ADD 250; NX 5.0 on, MFE 3.0, ED 2.1 en, ED 3.0-11.0 ja, VC 11.0 en/ja give "undefined results".
> - Floating-point overflow: no page in the LR (any version), the error messages of OC 4.1 and SE 2.0 (`em*`), or cyadir.
> - COMP directive: "defined (but nonstandard) behavior on overflow" (OC 4.1 cyadir, VC 11 HRCDRHCDIR1Z); the behaviour itself is not described anywhere searched.
> - HOSTARITHMETIC outside DISPLAY/COMP-3/COMP-6, floating point, `**`, functions, 31 digits: nothing beyond HRCDRHCDIR8C and SE 4.0 SP2 cyadir.
> - Web not needed: the reference folders already hold VC 11.0 en (docs.rocketsoftware.com map OVpiPhSQG8bK1nXYQiBpzg).
## Notes for others
- PM: the runtime defect (modulo cut in number.rs `put` with checked=false; MF-run.toml comp-5="wraps" beyond capacity) needs an implementation task with claims on crates/cobaltite-runtime/src/number.rs, MF-run.toml, interp MF tests, docs/semantic-rules.md and docs/evidence.md (en/zh/ja). This task had no claims, so docs/evidence.md was not edited; the draft is in Result.
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.

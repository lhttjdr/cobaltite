---
id: T0409
title: "Audit: a typical MF 2.3U2 (UNIX) directive set — what Cobaltite does with each directive and value"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 14
progress: 100
started: 2026-12-25 02:03
finished: 2026-12-25 02:17
updated: 2026-12-25 02:17
state: merged
worktree: none (probe programs in the scratch dir; run main's build on EC2 via box.sh run)
branch: none
depends: none
claims: none (audit: findings into Result only; no repo edits — options.rs is held by T0400)
commits: []
---

## Brief

Goal: for the directive set below, at dialect MF:2.3U2 (Visual COBOL / COBOL Server 2.3 Update 2, UNIX, Linux x86_64), state for each directive and value what Cobaltite does today: executed with which effect, accepted without effect, or refused (with the message), and whether that matches the ED/VC 2.3 ja/en pages (page IDs). Drive each through a small program and through the places a directive can come from (cobol.dir in $COBDIR/etc, a directives file, `-C`/COBFLAGS-style command line, $SET).

Set:
- cobol.dir: CURRENCY-SIGN"92", NCHAR"2" (and the effect of NCHAR"2" on a quoted 2-byte literal VALUE for PIC N)
- command line: COPYLIST HOSTARITHMETIC NOBWZSTAR NODBCHECK NATIVE-FLOATING-POINT NOQUERY STDERR; `-C nolist`; `-P`
- directive tables mfans85.dir / dfans85.dir (MF default directive table containing NODBCS): how Cobaltite reads such a stacked set and what the effective DBCS value is (cf. UDI007)
- extfh.cfg IDXFORMAT=3
- Pro*COBOL options: MAXLITERAL=30, INCLUDE=.., RELEASE_CURSOR=YES, PREFETCH=0, MODE=ORACLE, no DECLARE_SECTION
- environment: LANG=ja_JP.SJIS, NLS_LANG=Japanese_Japan.JA16SJIS, Shift_JIS source and copybooks, DB charset JA16SJIS, CHAR(n) byte semantics

Priority within the audit: HOSTARITHMETIC and NATIVE-FLOATING-POINT (reported as refused, which changes or blocks numeric results): find what the 2.3 pages say each does, and what would be needed to execute it exactly.

Result: a table directive | source place | Cobaltite today | manual (page IDs) | verdict (ok / defect / missing / refusal correct) | proposed fix with size. The EC2 box is up (approved); build main with `box.sh run` in the main checkout or reuse a worktree target, cleaning target/tmp. Final message in the summary format.

## Time
- 2026-12-25 02:03 → 02:17 runtime-engineer (14 min)

## Log

- 2026-12-25 pm: created from a user-provided production directive set (02:05); dispatched.
- 2026-12-25 02:05 runtime-engineer: main 6fc7a3406 uploaded as a git archive to EC2 w/t0409-audit (own target dir, no local worktree: drive C has 4 GB free); cobaltite built (40 s). Probes (Shift_JIS, unix rule file) in C:/Users/lhttjdr/AppData/Local/Temp/claude/s/088245996656/scratchpad/t0409 (b1.sh-b9.sh are the run scripts).
- 2026-12-25 02:12 runtime-engineer: probed via --directives, COBOPT `-C` (with -P), $COBDIR/etc/cobol.dir, USE/DIRECTIVES files, a cobaltite.toml project; Pro*COBOL options with --sql oracle:19 and a description; 2.3U2 pages read (HRCDRHCDIR8C, BD, 1L, 2B, 2H, 2I, 3N, 4J; HRLHLPDF603, HRLHLHDPF60R; SE 2.0 cyadir for BWZSTAR).
- 2026-12-25 02:15 runtime-engineer: w/t0409-audit removed from EC2 (target/tmp included); progress 100 (all 6 groups of the brief's set probed and compared with the pages).

## Result

Probed on main 6fc7a3406, `cobaltite run --dialect MF:2.3U2 --rules unix.toml --encoding Shift_JIS` (unix.toml: `extends = ["MF"]`, `platform = "unix"`). The same results came from every place a directive can come from: `--directives`, `COBOPT` with `-C` (the `-P` there is ignored, as are cob flags that are not `-C`), `$COBDIR/etc/cobol.dir`, `USE`/`DIRECTIVES` files, and `[source] directives` of a project. Page IDs are from VC/ED 2.3 Update 2 ja unless noted.

**What blocks numbers is not the two directives.** HOSTARITHMETIC runs and NATIVE-FLOATING-POINT is accepted. What blocks is the general refusal of computing with or comparing COMP-1/COMP-2 at MF (`cobaltite-ir/src/operands.rs:979`, `can_compute_with`, Precision::Forty). It refuses `COMPUTE F1 = F1 * 3` and also `IF F1 > 1`, with or without NFP and whatever MAINFRAME_FLOATING_POINT says. If the user saw HOSTARITHMETIC "refused", that was the size-error refusal of a run where the directive did not reach Cobaltite (it is read only from the places above, not from a `cob` command line).

| Directive / value | Source place | Cobaltite today | Manual | Verdict | Proposed fix (size) |
| --- | --- | --- | --- | --- | --- |
| HOSTARITHMETIC | --directives, COBOPT -C, project, $SET (unit test) | Executed: 999+2 into 9(3) gives 001; COMP-3 999*3 gives 997; with ON SIZE ERROR the target stays 999 and SIZE is shown. NOHOSTARITHMETIC: the size error without ON SIZE ERROR is refused (yaGIFm~isanvDJYFRzN45g) | HRCDRHCDIR8C (default NOHOSTARITHMETIC, $SET Yes, counts for the whole program) | ok | none |
| NATIVE-FLOATING-POINT | same | Accepted. Its only effect: a run with MAINFRAME_FLOATING_POINT=true is not refused (IEEE is the only format here) | HRCDRHCDIRBD ("すべての浮動小数点データ項目で IEEE"; NONATIVE: by MAINFRAME_FLOATING_POINT; $SET 初期) | ok | none |
| (COMP-1/COMP-2 arithmetic and comparison) | any | Refused: "computing with F1, as it is not known how Micro Focus converts COMP-1 and COMP-2" | HRLHLPDF603 "浮動小数点の結果は、その性質上不定であり、プラットフォームにより多少異なる"; HRLHLHDPF60R "浮動小数点数の演算結果は、つねに四捨五入される" (precision not told) | refusal correct, but it is not in the unspecified registry (arithmetic.toml is empty) | Register it as point UAR001 (class unknown, scope MF), keeping refuse as the default. `unguaranteed` computes in IEEE binary64 rounded to nearest, with COMP-1 rounded to binary32 on store, and warns. Covers compute and compare in interp, native and Java. Exact execution is impossible by the page. M (3-4 h) |
| COPYLIST, NOQUERY, STDERR, NOLIST (`-C nolist`), `-P` | COBOPT, --directives, project | Accepted, no effect (listing, prompts, compiler messages); `-P` is not a directive | HRCDRHCDIR0W list | ok | none |
| NOBWZSTAR | COBOPT, --directives | Accepted. BLANK WHEN ZERO is ignored for PIC `***9`: shows `***0`, with no diagnostic (`check` rc 0). Default BWZSTAR: blank, correct | HRCDRHCDIR1L "NOBWZSTARを指定すると、PIC*フィールドに関連するBLANK WHEN ZERO句は使用できない"; SE 2.0 cyadir "a BLANK WHEN ZERO clause associated with a PIC * field is rejected" | defect: Cobaltite runs a program the compiler rejects | Refuse/error on BLANK WHEN ZERO with `*` under NOBWZSTAR (`cobaltite-ir/src/lower.rs:2148` and a check diagnostic). S (1 h) |
| NODBCHECK | COBOPT | Accepted. Valid DBCS literals run. An invalid one (N"ｱｲ" in single bytes) is refused: "not supported: the DBCS literal … with NODBCHECK, … no page tells what bytes it then has (HRCDRHCDIR2H)". With DBCHECK it is error 1048 | HRCDRHCDIR2H | ok / refusal correct | none |
| CURRENCY-SIGN"92" | cobol.dir, --directives | Executed: PIC `\\\9` with 12 gives ` \12` (0x5C); `$$$9` is refused then | HRCDRHCDIR2B (default "36", $SET 初期) | ok | none |
| (no CURRENCY-SIGN) | — | PIC `\\\9` is accepted as currency anyway: the default `PictureSettings.currency` is `['$', '\\', '¥']` for all dialects (`cobaltite-semantics/src/picture.rs:80`, used by `build.rs:247`) | HRCDRHCDIR2B: default "$" only | defect (too lenient; production is unaffected because cobol.dir gives 92) | MF (and IBM, check) default `['$']`, with the CURRENCY SIGN clause and directive adding to it. S (1 h) |
| NCHAR"2" | cobol.dir, --directives, project | Executed: `PIC N(2) VALUE "全角"` and `N"全角"` have the bytes 全角; `N(3)` is padded with x"8140" | HRCDRHCDIR4J (NCHAR"2" allows quoted literals; DBCS exclusive) | ok | none |
| NODBCS (mfans85.dir / dfans85.dir) with NCHAR"2" | USE/DIRECTIVES files read from the current folder, then COBDIR | Read in place, in order. NODBCS together with NCHAR"2", in either order, leaves NCHAR in effect (NODBCS is not DBCS), and the DBCS level is given, so UDI007 is not reached. NODBCS alone: PIC N refused ("as NODBCS is in effect … HRCDRHCDIR2I"). Neither one: UDI007 refusal (default refuse) | HRCDRHCDIR2I, HRCDRHCDIR4J; HHBUCHCOMP0A for the search order | ok (the files' real contents are the user's; I modelled them as NODBCS [COPYLIST]) | none |
| IDXFORMAT"3" | --directives | Refused: "as indexed files are not written in other formats than the default here (HRCDRHCDIR3N)". IDXFORMAT"0" is accepted, though Cobaltite does not write format 0/8 either (indexed files are kept as sequential ones) | HRCDRHCDIR3N (3 = MF default indexed format; the directive overrides the file handler config) | defect (inconsistent: refuses a program with no indexed file at all) | Either accept the values whose COBOL behaviour is the default's (3, 4, 8: on-disk layout only), or refuse only programs that have an indexed file. Waits for T0400 (holds options.rs). S (1 h) |
| extfh.cfg IDXFORMAT=3 (EXTFH) | environment | Not read at all, without a word. A file that is not Cobaltite's (an MF header) opens with status 39, then READ gives 47: no garbage is read | Only HRCDRHCDIR3N mentions the file handler config; the 2.3 file-handler config pages are not in reference/ | missing (silently ignored config) | Read $EXTFH: accept IDXFORMAT (on-disk only), refuse the keys that change behaviour; first fetch the 2.3 file-handler config pages into reference/. M (3 h incl. search) |
| Pro*COBOL MAXLITERAL=30, INCLUDE=.., RELEASE_CURSOR=YES, PREFETCH=0, MODE=ORACLE, no DECLARE_SECTION | --precompiler-option, --sql oracle:19 | All accepted. INCLUDE=.. finds `EXEC SQL INCLUDE SQCPY` (missing without it). SELECT INTO with the Shift_JIS row 表示ソ gives `[表示ソ    ]`, SQLCODE 0. DECLARE_SECTION=YES refuses host variables outside a declare section (G 10.2, 2-15). PREFETCH=10000 refused with pages | Pro*COBOL Programmer's Guide (oracle.rs page refs) | ok | none |
| LANG=ja_JP.SJIS, NLS_LANG=Japanese_Japan.JA16SJIS | process environment vs description | NLS_LANG of the process is not read: non-ASCII host text needs `environment = { NLS_LANG = … }` in the --input description, otherwise a refusal with that hint. Mixed-case `Japanese_Japan.JA16SJIS` is accepted. Shift_JIS source with 0x5C trail bytes (表, ソ) is kept byte-exact | G 12.2, 4-33/4-34; Globalization Guide 19, 23 | ok (by design) | none; DB CHAR(n) byte semantics against JA16SJIS are covered by oracle_sjis (T0383, T0387), not rerun here |
| Dialect selection | CLI, project | `--dialect MF:2.3U2` alone: "The storage rules of Micro Focus are not known" (needs `--rules`). In cobaltite.toml, `dialect = "MF:2.3U2"` is rejected (`unknown variant`); `dialect = "mf"` + `syntax = "MF:2.3U2"` works | — | usability (no wrong result) | Accept `dialect = "MF:<level>"` in projects, or name `syntax` in the error. S (0.5-1 h) |

Not tested: a real `cob` command line (Cobaltite reads only COBOPT, cobopt, cobol.dir, --directives and project directives); a real Oracle JA16SJIS run (the task slot was not used); a native compile of the set.

## Notes for others
- PM: defects to dispatch, by priority: (1) the MF COMP-1/COMP-2 refusal as unspecified point UAR001 with `unguaranteed` IEEE (M); (2) NOBWZSTAR + BWZ with `*` is executed but should be rejected (S); (3) IDXFORMAT"3" refused while "0" is accepted (S, after T0400 releases options.rs); (4) $EXTFH/extfh.cfg is ignored silently (M, needs the 2.3 file-handler pages); (5) the MF default currency also takes `\` and `¥` (S); (6) the project `dialect = "MF:2.3U2"` error (S).

## Notes for others
- 2026-12-25 02:17 pm: audit done; defects -> T0413 (COMP-1/2 UAR001), T0414 (NOBWZSTAR silently ignored + currency default), T0415 (MF:2.3U2 in cobaltite.toml/CLI without --rules), T0416 (IDXFORMAT"3" + extfh.cfg, after T0401). Closed.

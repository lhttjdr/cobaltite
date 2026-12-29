---
id: T1043
title: Micro Focus classes: STATIC on an item of the OBJECT paragraph is ignored without a word, each object has its own
short: MF 类：OBJECT 段中的 STATIC
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1043-static-object
branch: t1043-static-object
depends: [T1038]
claims: [crates/cobaltite-semantics, crates/cobaltite-interp]
progress: 100
actual_min: 15
batch: 294
---

## Brief

run ignores STATIC on an item in the WORKING-STORAGE of the OBJECT paragraph: each object has its own copy (seen with the old binary). Search the pages of all editions (STATIC clause, class data, samples) for what it means there: shared, or refused; the page read so far does not show STATIC there. Then rows, code for run, compile and Java, graph, guide. A silent wrong result if it means shared.

## Search (done)

Question: what STATIC on a data item in the OBJECT paragraph means. Result: no page and no sample has it. Proposal: refuse it where each object has its own copy.

- Searched: all 72,399 text files of reference/micro-focus (html, txt, cbl, json, md), by script: every data entry with STATIC stands directly below CLASS-ID (HRLHLHCPRO01U992, GUID-AD6B1202, GUID-09EFFEEC, GUID-A1AEE158, GUID-DA75663F, GUID-A682E979, GUID-FFC2F800, WXd0xQRFtPymCclOAFZMfA), none in OBJECT or an Object-Storage Section. Scanned PDFs without a text file were not read.
- HRLHLHCPRO01U992: directly below CLASS-ID data is of the object by default and STATIC makes it static; the older layout has the markers STATIC/END STATIC and OBJECT/END OBJECT for that. HRLHLHPDFX04: FACTORY and STATIC are synonymous.
- HRLHLHPDF305: "Each new instance object is allocated its own unique storage for data items declared in the Object-Storage Section." Its data entries have the rules of the Linkage Section; STATIC is not named. This contradicts one shared copy.
- GUID-718D1097 draws STATIC for an entry of level 01 only, and for a field, not for data of a program or of the local storage of a method.
- OOCTRL(-W): the WORKING-STORAGE of OBJECT is one copy for all objects already (opmfdi of SE 4.0 SP2), so STATIC changes nothing there.
- Web, 2026-12-29, headless Chromium, 6 queries in English, Japanese and Chinese: Google and DuckDuckGo ask for a captcha (not passed); Bing gave no readable titles; Yahoo! JAPAN gave no page about it. Opened: lhcpro of reuze 6.0d (the text of HRLHLHCPRO01U992). Not opened: OO_Programming.pdf of Net Express (ja) and lrooxt of SE40 (ja) at amc.rocketsoftware.co.jp, which did not answer.

Seen with the old binary (N VALUE 1 STATIC, "bump" twice on A, once on B): OBJECT-STORAGE 2 3 2, OOCTRL(+W) 2 3 2, OOCTRL(-W) 2 3 4, the same in Java; CLASS-OBJECT and below CLASS-ID 2 3 4 (run). check says nothing in any of them. compile was not tried.

## Cases

Class C with OBJECT; objects A and B; the method "bump" adds 1 to N and shows it. Refused means: before anything runs, naming the item and HRLHLHPDF305.

| Case | Input | Expected in run, compiled and Java | Now (run) |
| --- | --- | --- | --- |
| S1 | `01 N PIC 9 VALUE 1 STATIC.` in OBJECT-STORAGE of OBJECT | refused | 2 3 2, no word |
| S2 | the same in WORKING-STORAGE of OBJECT, OOCTRL(+W) | refused: it is the object storage (HRLHLHPDF305) | 2 3 2, no word |
| S3 | the same with OOCTRL(-W) | 2 3 4 | right |
| S4 | the same without OOCTRL W | refused for the directive, as now | right |
| S5 | `01 G STATIC. 05 N`, `77 N … STATIC`, `01 N … STATIC. 88 BIG VALUE 3` in OBJECT-STORAGE | refused | 2 3 2 |
| S6 | `01 G. 05 N … STATIC` there | refused | 2 3 2 |
| S7 | N STATIC there, not used by any method | refused all the same | runs |
| S8 | N STATIC there, a class SAVE inherits, B is a SAVE | refused | 2 3 2 |
| S9 | N without STATIC there | 2 3 2 | right |
| S10 | N STATIC in CLASS-OBJECT; in WORKING-STORAGE directly below CLASS-ID | 2 3 4 (HRLHLHCPRO01U992) | right |
| S11 | `C::N`, N as in S1 and S2 | the refusal of S1; the test of T1032 (`BANK::O`) then gets this text | "N here" |
| S12 | N STATIC in LOCAL-STORAGE of a method | refused: each call has its own (HRLHLHOOXT07), no page shows STATIC there | 2 2 2, no word |
| S13 | N STATIC in WORKING-STORAGE of a program or of a method with OOCTRL(-W); in LOCAL-STORAGE of a program | one copy: runs; LOCAL-STORAGE refused as S12 | runs, no word |
| K1 | check of S1, S2, S5 to S8, S12 | says it at the entry, as run | nothing |
| G1 | graph of S1 | the uses of N as without STATIC; the item has an `unknown`: whether objects share it is not known | not looked at |

Other places of the same mistake: STATIC below level 01, and the other words of a field in OBJECT (EVENT, INITIALIZE ONLY, PROPERTY): not looked at.

## Log

- 2026-12-29: search and case table done; no code.
- 2026-12-29, after the PM's decision: point UDT065 `unspecified.data.static-in-copies-mf` (default refused, `unguaranteed` keeps the copies) in run, compiled, Java; graph `unknown: static`; docs in three languages; design/mf-static-items.md, cases MSI-001 to 013; graph case DFL-580. Worktree koopa-rs-t1043-static-object, uncommitted, on the joined tree of join-graph.
- Added to the decision: items of a program with INITIAL, the same question (S13 beside it). K1: `check --for run` tells it, as it lowers; plain `check` does not.
- 2026-12-29 12:48 PM: closed, in main with 229070ae9.

## Time

- 2026-12-29 08:50 to 09:05: search and case table (with the join of other patches in between)
- 2026-12-29 09:05: second session, still running (shared with the test of the joined tree)

## Result

Commit 229070ae9 on 563a19c93; patch `~/.cobaltite/patches/batch294/t1043.patch`. UDT065 `unspecified.data.static-in-copies-mf`; also covers items of programs with INITIAL. precheck of 229070ae9 ok: 472 passed, 0 failed. Before that 54 binaries, 1076 passed, 0 failed, check clean, three_ways STATIC green.

Affected (Micro Focus): programs with STATIC on such an item ran and are now refused, or run with a warning at `unguaranteed` (docs/using/methods.md, "STATIC on an item").

## Notes for others

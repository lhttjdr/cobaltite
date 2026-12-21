---
id: T0059
title: "CICS: TOKEN of READNEXT/READPREV and the rls flag"
owner: runtime-engineer
state: merged
priority: high
size: M
estimate_h: 1.5
actual_min: 26
progress: 100
started: 2026-12-21 23:52
finished: 2026-12-22 00:15
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0059-cics-token
branch: t0059-cics-token
depends: [T0058]
claims:
  - crates/cobaltite-interp/src/cics.rs
  - crates/cobaltite-interp/src/cics/**
  - crates/cobaltite-interp/tests/cics.rs
  - crates/cobaltite-description/src/cics*
  - crates/cobaltite-ir/src/cics.rs (the UPDATE-needs-TOKEN check only; added by PM 00:11)
  - docs/{,zh/,ja/}evidence.md section cics-five-options-of-enterprise-developer (added by PM 00:11)
  - docs/{,zh/,ja/}cics.md
evidence:
  - docs/cics.md#five-options-of-enterprise-developer (T0054, eb4fd618b)
commits: [47c19a4a9, 1445a92cc]
updated: 2026-12-22 01:00
---

## Brief

Implementation part of T0044 (split). T0054 Notes item 3: INVREQ 54 for files without `rls = true` (RLSACCESS defaults to NO, dfha4_attributes 5.5); with `rls = true` the token lifetime of dfhp4_readnext/readprev and REWRITE/DELETE/UNLOCK with it. CONSISTENT/REPEATABLE/NOSUSPEND stay ignored as ED's syntax check does (MF priority), unless the PM decides otherwise.

### PM additions (2026-12-21 23:51)

Worktree is based on t0058-cics-sysid-rba (d97270c8a; SYSID, RBA/XRBA done there, the description now has `[[cics.systems]]` and `new-rbas`). Behaviour and pages: docs/cics.md#five-options-of-enterprise-developer (TOKEN bullet). Add the `rls` flag per file to the description; test both paths (INVREQ 54 without it; token lifetime with it, REWRITE/DELETE/UNLOCK TOKEN). EC2: start approved by the user for this round (2026-12-21); register in ../ec2.md; the box is up. Done = tests naming page IDs (dfhp4_readnext, dfhp4_readprev, dfha4_attributes); cics.md en/zh/ja; compatibility.md CICS cell if support changes; check 0 warnings; committed with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 23:52 → 2026-12-22 00:04 runtime-engineer (12 min)
- 2026-12-22 00:11 → 00:15 runtime-engineer (4 min)
- 2026-12-22 00:05 → 00:11 reviewer (6 min)
- 2026-12-22 00:47 → 00:51 reviewer (4 min)

## Log

- 2026-12-21 23:08 pm: created from T0044 (split after T0054)

- 2026-12-21 23:51 pm: dispatched
- 2026-12-21 23:52 runtime-engineer: started; reading docs/cics.md TOKEN bullet and cics.rs
- 2026-12-21 23:58 runtime-engineer: code: description `rls` flag (cics.rs DataSet.rls); store.rs Held struct with browse REQID, INVREQ 54 / needs-TOKEN / token lifetime in browse() and read_on(), refusal of REWRITE/DELETE/UNLOCK without the live browse token; removed the static refusal in cobaltite-ir/src/cics.rs (outside claims, see Notes); tests tokens_of_browses_without_rls / _with_rls; progress 70 (code+tests written)
- 2026-12-22 00:01 runtime-engineer: EC2 `cargo test -p cobaltite-interp --test cics` 52/52 ok; docs en/zh/ja cics.md, todo.md line removed; progress 90
- 2026-12-22 00:04 runtime-engineer: EC2 `cargo check --locked --workspace --tests` 0 warnings; `-p cobaltite-description -p cobaltite-ir` ok (21 passed); manual_pages 2/2; commit 47c19a4a9; progress 100 (all brief steps)
- 2026-12-22 00:13 runtime-engineer: review round: fixing items 1-4 (static UPDATE-needs-TOKEN, per-token refusal, evidence, inferred marks)
- 2026-12-22 00:15 runtime-engineer: review items 1-4 done in 1445a92cc: static IR check "EXEC CICS READNEXT/READPREV with UPDATE needs TOKEN" (runtime check removed); per-token refusal naming every unnamed browse token (two-REQID tests); cics.md en/zh/ja marks 47 and RESETBR as inferred, cites dfhp4_unlock pp.721-722 and dfhp4_delete p.150; evidence.md en/zh/ja T0054 section Found/Not found bullets. EC2: interp --test cics 52/52, description+ir ok (21), manual_pages 2/2, workspace check 0 warnings. Item 5 (refusal after moving the browse) left as is: the run stops.
- 2026-12-22 00:11 reviewer: verdict: mergeable after one fix (UPDATE without TOKEN of READNEXT/READPREV must be a static IR refusal, not INVREQ 54 / a run-time stop); INVREQ 47/54 texts and token lifetime match API ref 5.3 (pp. 457, 462, READPREV, DELETE/REWRITE/UNLOCK 47); IR removal opens no unchecked path (native uses the same Store, Java refuses EXEC CICS); see Notes for others

- 2026-12-22 00:11 pm: review fixes sent back (UPDATE without TOKEN as a static check; per-token check; citations; inference wording)
- 2026-12-22 00:51 reviewer: re-review of 1445a92cc: findings 1-4 resolved (static IR refusal of UPDATE without TOKEN, run-time check gone, tests via lowering; per-token refusal naming all, two-REQID tests; dfhp4_unlock pp. 721-722 and dfhp4_delete p. 150 cited, evidence.md en/zh/ja with anchor; inferences marked in cics.md en/zh/ja). Verdict: ready to merge. Nit only: message "TOKEN(1) and TOKEN(2) ... is valid" (singular verb)

- 2026-12-22 00:48 pm: review passed; ready-to-merge (batch 188 rerun)

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result
Commit 47c19a4a9 in t0059-cics-token (on top of T0058 d97270c8a).
- Description: `rls = true` per file (default false, RLSACCESS(NO), dfha4_attributes).
- store.rs: READNEXT/READPREV with UPDATE or TOKEN: INVREQ 54 without rls; with rls a token (counts on from READ's), valid until the next READNEXT/READPREV/RESETBR/ENDBR of the REQID or REWRITE/DELETE/UNLOCK with it, INVREQ 47 after. UPDATE without TOKEN stops the run ("If you specify UPDATE you must also specify TOKEN"). Refused (pages silent): REWRITE/DELETE/UNLOCK of the file without the live browse token; browse UPDATE of a record already held. RESETBR also ends a READPREV token (one token per REQID; READPREV 5.3 omits RESETBR). CONSISTENT/REPEATABLE/NOSUSPEND stay ignored.
- cobaltite-ir/src/cics.rs: static "UPDATE or TOKEN ... RLS" refusal removed (3 lines).
- Tests: crates/cobaltite-interp/tests/cics.rs tokens_of_browses_without_rls, tokens_of_browses_with_rls (dfhp4_readnext, dfhp4_readprev, dfha4_attributes, dfhp4_rewrite/delete/unlock, HRRHCAPIAR02/AR03); old refusal line removed from `tokens`. EC2: interp --test cics 52/52; description+ir ok; manual_pages 2/2; workspace check 0 warnings.
- Docs: docs/{,zh/,ja/}cics.md (files row, commands row, five-options summary, TOKEN paragraph, READ TOKEN refused list); docs/todo.md CICS paragraph (TOKEN item removed). compatibility.md unchanged (CICS cell generic).
- Not tested: native compiled run (it uses the same cobaltite_description exec code; no native CICS browse test exists).
- Review round (1445a92cc): UPDATE without TOKEN is now a static refusal in cobaltite-ir/src/cics.rs; the REWRITE/DELETE/UNLOCK refusal is per token (message names each unnamed valid browse token); docs mark INVREQ 47 and RESETBR as inferred; evidence.md (en/zh/ja) records the search. Same EC2 test counts.

## Notes for others
- Review 2026-12-22 00:11 (reviewer), most severe first:
  1. Confirmed: crates/cobaltite-description/src/cics/exec/store.rs read_on checks `update && !f.rls` → INVREQ 54 before `update && !has(c, "TOKEN")`. "If you specify UPDATE, you must also specify TOKEN" (UPDATE option, dfhp4_readnext/dfhp4_readprev, API ref 5.3 p. 462) is a rule of the command's form, independent of RLS, yet it is now only a run-time check. Scenario: `READPREV ... UPDATE RESP(R)` on a file without `rls` gets RESP 16/54 and the program goes on (pinned by tests/cics.rs tokens_of_browses_without_rls, 4th command); with `rls = true` everything before the command executes, then the run stops. It belongs as a static check in crates/cobaltite-ir/src/cics.rs next to "needs INTO or SET" (~706, where the removed refusal was), refused before anything runs; adjust that test line.
  2. Doubt: the refusal of REWRITE/DELETE/UNLOCK without the live browse token takes the first browse-held entry of the file (store.rs ~276, `find`). With two REQIDs each holding a token, `REWRITE TOKEN(T2)` is refused naming TOKEN(T1); also a READ UPDATE TOKEN of another record. Consistent with the stated rule ("whichever is first" is unclear), but the message is misleading and the case is untested.
  3. Doubt: search record. The two refusals cite only dfhp4_readnext. dfhp4_unlock ("If you specify UNLOCK with the TOKEN returned on a READNEXT UPDATE ... invalidates the TOKEN", pp. 721-722) and dfhp4_delete TOKEN ("BROWSE for UPDATE") support them; APG 5.3 p. 578 (READNEXT UPDATE locks) is silent. No page answers the cases, so the refusals stand, but nothing is recorded in docs/evidence.md.
  4. Minor: INVREQ 47 for a stale browse token is inferred (REWRITE/UNLOCK 47 texts speak of READ for UPDATE); docs say "as for READ" without marking it as inference. RESETBR ending a READPREV token is marked only by its reason ("here too, as the token is one for the REQID"); acceptable, "inferred" would be plainer; READNEXT p. 457 "CICS supports only one TOKEN in a browse sequence" could be cited.
  5. Minor: read_on refuses "UPDATE of a record ... read for update already" after writing RIDFLD and moving the browse; harmless, the run stops.
  - Checked fine: tests assert full output and name pages; #[test] attributes intact; docs en/zh/ja consistent, CJK spacing ok; todo item removed; compatibility cell generic; no vendor comparison; no Cargo/Java changes needed.
- PM: two paths outside claims were edited: crates/cobaltite-ir/src/cics.rs (removed the 3-line static RLS refusal; T0006 claims cobaltite-ir/** but for OO lowering only) and docs/todo.md (one CICS line, the paragraph T0058 owned; T0058 is ready-to-merge). Check at merge.

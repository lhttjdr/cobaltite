---
id: T0356
title: "Policy for behaviour no manual settles: refuse (ERR) / accept as measured (WARN) / accept unguaranteed (WARN); design and inventory"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 13
progress: 100
started: 2026-12-24 04:57
finished: 2026-12-24 05:11
updated: 2026-12-24 05:11
state: merged
worktree: ../koopa-rs-t0356-unspecified-policy
branch: t0356-unspecified-policy
depends: none
claims: docs/unspecified-behaviour.md (new, en/zh/ja), docs/todo.md entry, docs/README.md + docs/zh|ja/README.md index line; read-only elsewhere
commits: [9c1e491c9, 2f65b93b1]
---

## Brief

User decision 2026-12-24 05:0x (answers in the PM session):
- Three levels for behaviour that no manual settles after the search: `refuse` (ERR, default), `measured` (accept with the value measured on an allowed source, WARN naming source and version), `unguaranteed` (accept with our own choice, WARN saying it is not guaranteed).
- Granularity: one global default in cobaltite.toml plus per-rule overrides, addressed by code, name or prefix like lint rules.
- Allowed measurement sources: GnuCOBOL (GC dialects only), Oracle Database Free (Pro*COBOL, PL/SQL), IBM MQ developer queue manager (MQ calls only). Never IBM, Micro Focus, Fujitsu or Hitachi compilers.
- `measured` where no allowed source exists (e.g. MF behaviour): still refused.

This task is the design and the inventory, no behaviour change:
1. Inventory every refusal that exists because a manual is silent/unclear (as opposed to not implemented, or invalid per the manual): crate, file:line, current message, rule name if any (run.* rules in cobaltite-rules, IR refusals, interp/java/native, SQL, MQ, CICS). Give each a proposed stable code (3 letters + 3 digits, not clashing with lint codes in docs/ai-loop.md / lint docs) and whether a measured source exists.
2. Design: config keys, how the WARN reaches check/run JSON (docs/ai-loop.md feedback), how a measured value is stored (rule files with source+version) and pinned by tests, how Rust/Java/native stay equal.
3. Write it as docs/unspecified-behaviour.md (en/zh/ja), plus a split list of implementation tasks (S/M each, with files) in this task's Result.

No cargo needed. Commit with the trailer. Do not change .claude/rules (the PM does).

## Time
- 2026-12-24 04:57 → 05:09 runtime-engineer (11 min by the clock readings; the session felt longer, but these are the `date` values)
- 2026-12-24 05:10 → 05:11 runtime-engineer (2 min, index link)

## Log

- 2026-12-24 pm: created from the user's decision; dispatched.
- 2026-12-24 04:57 runtime-engineer: started; reading rules crate (run.rs, *-run.toml), lint codes, refusal sites.
- 2026-12-24 05:02 runtime-engineer: PM added: one central UB module (registry + resolver + one diagnostic path, ISO-like classes). Inventory drafted as docs/unspecified-inventory.tsv: 472 rows (448 refused sites found by refusal phrases and filtered by hand, 7 run-rule refusals, 14 accepted open/assumed rules, 3 MQ); classes 43 undefined / 7 unspecified / 422 unknown; measured source: cobc 16, Oracle Free? 47, MQ 3, none 406. progress 40 (inventory done of 3 brief steps).
- 2026-12-24 05:05 runtime-engineer: PM note (from T0040): SELDOM_NEEDED stand-ins added as URR005-URR024 (20 in main at 96abdf713; T0040 counts 22 on its branch), URR025 = whole-run refusal for other missing rules (lower.rs:243); precision/is_limited reads outside arithmetic listed; design section "Run-time rules without a value". Inventory now 490 rows, 440 unknown.
- 2026-12-24 05:08 runtime-engineer: committed 9c1e491c9 (en/zh/ja doc, TSV, todo entry). No cargo (docs only; doc cites no page IDs, TSV is not scanned by manual_pages). progress 100.

- 2026-12-24 05:11 runtime-engineer: PM asked for the index link: docs/README.md, docs/zh/README.md, docs/ja/README.md one line each, committed 2f65b93b1. Open (b) done; (a) is with the user.

## Result

Commit 9c1e491c9 on t0356-unspecified-policy: docs/unspecified-behaviour.md (+zh, ja), docs/unspecified-inventory.tsv (490 rows, code/class/source/status/site/message), docs/todo.md entry. No code changed, no tests run (docs only).

Design in short: module `cobaltite_rules::unspecified` (not own crate: 13 crates already depend on cobaltite-rules; cobol/parser via grammars; plsql adds it, no cycle; measured values are per dialect+version and the resolver needs Rules). Registry TOML `crates/cobaltite-rules/unspecified/<area>.toml`; `Registry::decide(code, &Rules, &Policy) -> Decision`; classes undefined/unspecified/unknown; codes U + 2 letters + 3 digits (no lint group starts with U); `[unspecified]` default/classes/rules + [[override]] + `--unspecified`; JSON kind `unspecified` (static) and `run.unspecified[]` (dynamic), `failure.id`; Java via generated Unspecified.java + policy table in the translated program; cross-check tests at all three levels.

Split list (order: 1 before all; 2 before URR-dependent areas; then areas in parallel):
1. M, 4 h — module + config + JSON: crates/cobaltite-rules/src/unspecified.rs (new), crates/cobaltite-rules/unspecified/*.toml (new, empty areas), crates/cobaltite-rules/tests/unspecified.rs (new), crates/cobaltite-project/src/config.rs ([unspecified], [[override]]), apps/cobaltite-cli (flag `--unspecified`, notices to diagnostics/run JSON), crates/cobaltite-semantics/src/ids.rs, docs/json.md (+zh/ja), crates/cobaltite-java/src/Unspecified.java (generated) + generator test.
2. M, 3 h — run-time rules: crates/cobaltite-rules/src/run.rs (drop SELDOM_NEEDED, private fields + accessors asking decide), crates/cobaltite-ir/src/lower.rs (needs → decide), split the non-arithmetic uses of is_limited/is_exact (ir environment.rs, lower.rs, operands.rs, national.rs; runtime calls.rs; interp lib.rs) into own rules; registry/run.toml URR001-039; tests in crates/cobaltite-interp/tests/micro_focus_probes.rs. Coordinate with T0040 (touches run.rs).
3. M, 3 h — UAR + UDI (69 rows): crates/cobaltite-rules/src/options.rs, crates/cobaltite-runtime/src/configuration.rs, statements.rs, ir operands.rs/functions.rs/statements.rs; java statements.rs.
4. M, 4 h — USQ (50 rows): crates/cobaltite-description/src/sql*.rs, sql/lob*.rs, crates/cobaltite-ir/src/sql.rs, crates/cobaltite-rules/src/oracle.rs; Java CobolSql.java/CobolDescription.java; classify DB vs SQLLIB per row; Oracle Free measurements only DB side.
5. M, 4 h — UOO (130 rows): crates/cobaltite-runtime/src/objects*.rs, crates/cobaltite-interp/src/objects*.rs, crates/cobaltite-native/src/objects*.rs (merge interp/native duplicates).
6. S, 2 h — UXJ (16): crates/cobaltite-ir/src/markup.rs, crates/cobaltite-description/src/markup.rs.
7. M, 3 h — USC (34): ir screens.rs, runtime screen*.rs, description screens*.rs; GC rows (14) measured with cobc into GC-run rules instead.
8. M, 3 h — UNC + UDT (59): ir national.rs, statements.rs, strings.rs, lower.rs, conditions.rs, registers.rs, functions.rs; runtime lib.rs, moves.rs, pattern.rs, performs.rs, sorting.rs; java.
9. S, 2 h — UFI + UCA + UCB (35): ir files.rs, calls.rs, entries.rs, undefined.rs; runtime files.rs; cobaltite-cobol copybooks.rs; parser preprocessing/copy_include.rs; interp described.rs.
10. M, 4 h — UCI + UDL (55): crates/cobaltite-description/src/cics/**, dli/**, crates/cobaltite-ir/src/cics.rs, llvm emit/cics.rs.
11. S, 1.5 h — UMQ (3): interp/native mq.rs, description mq.rs; measure byte order on the MQ developer QM (tools/mq-qm.sh).
12. S, 1 h — UPL: review the 136 PL/SQL refusals for silent-manual ones (none found by phrase search).

Open: (a) whether the 14 accepted open/assumed rules (URR026-039) join the registry — joining with default refuse would refuse programs that run today; (b) docs/README.md (+zh/ja) index link to the new page — outside my claims.

## Notes for others

- PM: please add `[unspecified-behaviour](unspecified-behaviour.md)` to docs/README.md section 7 and docs/zh|ja/README.md index (outside T0356 claims). Also docs/unspecified-inventory.tsv was added beside the claimed .md (data, language-neutral, like docs/mf-item7.tsv).
- PM: decision needed on the 14 accepted open/assumed rules (Result, Open a).
- T0040: implementation task 2 rewrites SELDOM_NEEDED in run.rs; sequence it after T0040 merges.

## Notes for others
- 2026-12-24 05:10 pm: 9c1e491c9 verified (5 files, 490-row inventory, trailer). User decisions: the 14 open/assumed rules join, refused by default; item 1 high, rest medium. Tasks T0359-T0370 created. README link requested.
- 2026-12-24 05:10 pm: 2f65b93b1 verified; docs only, ready-to-merge (batch 235).
- 2026-12-24 05:41 pm: merged in batch 235 (main 9df04e9c9, pushed).

---
id: T0219
title: Cache rules and cobol.dir per project (indexer cost per file), invalidated on change
owner: runtime-engineer
priority: 1
size: S
estimate_h: 0.6
actual_min: 25
progress: 100
state: merged
worktree: ../koopa-rs-t0219-project-settings-cache
branch: t0219-project-settings-cache
depends: [T0208]
claims: [crates/cobaltite-project/src/lib.rs (settings_for, syntax_of, rules_of, outside_directives), crates/cobaltite-project/src/cache.rs (new), crates/cobaltite-project/tests/settings_cache.rs (new), apps/cobaltite-cli/tests/project.rs (one test added), docs/{,zh/,ja/}graph-export.md (keys section), crates/cobaltite-backend session options]
evidence: [T0208 reviews 2026-12-22]
commits: [d8a470064]
updated: 2026-12-22
---

## Brief
Since T0208, the project loads the rules and reads cobol.dir/COBDIR for every file whose settings it builds (settings_for, backend options()). For the AI indexer that runs over many programs (docs/ai-loop.md, priority 1) this is a per-file cost. Cache per project keyed by the content hashes (or mtime+size) of the rule files, cobol.dir, cobopt and COBOPT env, so the LSP/GUI still see edits; the incremental index key must also include them (check what the indexer key already hashes). Measure before/after on a project of many files. Tests: a change to cobol.dir is seen on the next call; no change → no re-read.

## Time
- 2026-12-22 17:45 → 17:57 runtime-engineer (12 min)
- 2026-12-22 18:00 review fix runtime-engineer (8 min)
- 2026-12-22 19:16 → 19:21 runtime-engineer EC2 run + commit (5 min)

## Log
- 2026-12-22 17:46 read lib.rs, Directives::gather, rules file::add, cobaltite_core::inputs, cli index_cache::key_of, analyze::key_of, backend graph/index recording.
- 2026-12-22 17:48 index key check: key_of hashes settings JSON, COBDIR/COBOPT values, cwd, and bytes of every file in ReadInputs. Rule files (and extends) are recorded by rules file::add, cobol.dir and cobopt by gather, USE/DIRECTIVES files and $VARs by Directives::find. So no gap today; but any in-process cache must re-tell its inputs on a hit or the 2nd..nth file of a run loses them (settings_for runs outside the recording and would fill the cache first).
- 2026-12-22 17:52 new crates/cobaltite-project/src/cache.rs: Cache<T> keyed by settings + COBDIR/COBOPT; records inputs with inputs::recorded on a miss, re-tells them on hit and miss; hit only if every file has the same stamp (len, mtime, created; unix ctime+ino+dev) or is still absent; files changed <2 s before the find also compare bytes; a file changed during the find is not kept; folders listed -> not kept; 256 entries max. rules_of (file rules only), outside_directives, syntax_of use it; with_cobsql now calls outside_directives. without_cache() (doc hidden, thread-local) for measuring.
- 2026-12-22 17:54 tests: 5 unit tests in cache.rs (cobol.dir changed/same-size/aged/removed; rule file + extends changed/removed; kept values re-tell inputs; directives/folder in key; bypass); tests/settings_cache.rs (400 MF files, same results cached vs not, prints times (no timing assertion, per PM 18:0x), change seen); cli tests/project.rs index_key_has_cobol_dir_and_rule_files. Docs graph-export.md en/zh/ja: key list gains settings files + env, paragraph on the cache. Not built (box down), not committed (brief).
- 2026-12-22 17:57 progress 80% (code+tests+docs written; build, test run, timing and commit left). Remaining estimate 0.3-0.5 h with the box (one test round plus fixes).
- 2026-12-22 18:05 reviewer: pre-build review: changes requested (1). cache.rs to_keep: a file written during find can get a coarse fs time (FAT 2 s, kernel tick on ext4/NTFS) < started, lands in the 'shortly before' band, and its bytes are read after find, so a stale value is kept until the next change; fix: changed_at + COARSE > started -> not kept (cobol_dir test: age() before the first no-refind assert). Rest OK: index key complete via re-tell, thread safety, docs en/zh/ja.

- 2026-12-22 18:00 review fix (18:05): to_keep no longer keeps a value when a file it read was written < 2 s before (by mtime; ctime not used for this, as set_modified sets it to now) or has no mtime; bytes field removed. Tests age their files first; new asserts: fresh file not kept, absent file kept. settings_cache.rs writes files aged. rules_key adds cwd when a .toml rule path is relative. Docs bullet en/zh/ja rewritten. Still unbuilt, uncommitted.

- 2026-12-22 19:21 main fast-forwarded into branch (4f26cc3be). EC2: -p cobaltite-project 36+1+0 ok; --release settings_cache ok, 400 files 1.426 s without cache, 29.1 ms with (49x); cli --test project 4/4; backend --test project 20/20, --test backend 15/15; check --workspace --tests 0 warnings. target/tmp and target/release removed. Commit d8a470064.

## Result
Committed d8a470064 on t0219-project-settings-cache (tests green, see log 19:21). Rules, outside directives and syntax cached per settings, invalidated by file stamps; index keys keep their inputs (no gap found, now pinned by tests). Settings of 400 MF files 1.43 s -> 29 ms.

## Notes for others

- 2026-12-22 17:45 pm: dispatched (code only, box down).

- 2026-12-22 17:55 pm: written; index key already complete. Timing assertion to be replaced by a deterministic read count. Then pre-review; blocked: EC2.

- 2026-12-22 17:58 pm: pre-review: stale-cache race (coarse mtime) -> sent back.

- 2026-12-22 18:01 pm: race fixed (no keep within 2 s / later / unreadable mtime); rules_key covers relative paths. blocked: EC2.
- 2026-12-22 19:21 pm: verified d8a470064 (clean tree, trailer). Pre-review passed earlier; ready-to-merge.
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.

---
id: T0253
title: "JA16SJIS Oracle Free container for tests, and byte-preservation tests"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 75
progress: 100
state: merged
worktree: ../koopa-rs-t0253-oracle-ja16sjis
branch: t0253-oracle-ja16sjis
depends: []
claims: [tools/oracle-db.sh, tools/oracle-test.sh, apps/cobaltite-cli/tests/oracle-sjis/, apps/cobaltite-cli/tests/oracle_sjis.rs]
evidence: [oracle/docker-images dockerfiles/23.26.0 Containerfile.free, ORACLE_CHARACTERSET]
commits: [8a88d6216, 189088d7f]
updated: 2026-12-23 07:11

---

## Brief

From the T0251 research: build Oracle Free from oracle/docker-images (Containerfile.free, public RPM) with ORACLE_CHARACTERSET=JA16SJIS as an option of tools/oracle-db.sh (the gvenzl image has no charset option), cached on the box so later rounds reuse it if possible. Add Oracle tests (skipped without the JA16SJIS database) that two-code characters keep their bytes: ≒ X'8790' / X'81E0', X'ED40' / X'FA5C', for insert/select through Pro*COBOL host variables; until T0252 lands they must show T0249's refusal, after T0252 the bytes unchanged. Check the licence of the image sources before copying anything. Box time ~1 h with a 10-15 GB image: under the user's rule (start the box when work is blocked on tests).

## Time
- 2026-12-23 04:15 → 04:21 procobol-engineer (6 min)
- 2026-12-23 06:01 → 07:10 procobol-engineer (69 min)

## Log

- 2026-12-23 pm: created from the T0251 split.
- 2026-12-23 04:15 procobol-engineer: started; worktree created; reading T0249 refusal, oracle-db.sh, oracle tests.

- 2026-12-23 04:17 procobol-engineer: oracle/docker-images checked: licence UPL 1.0 (LICENSE.txt), pinned commit e8be1c6e0738 (2026-11-19); dockerfiles/23.26.0 Containerfile.free builds from public RPM (default 23.26.2; 23.26.4 RPM exists, 1.53 GB, used via --build-arg INSTALL_FILE_1 to match the measured nls tables); RUN --mount needs BuildKit (docker-buildx); createDB.sh puts ORACLE_CHARACTERSET into CHARSET; ready line 'DATABASE IS READY TO USE!'; no APP_USER, so the script makes COBALTITE. Nothing copied into the repo (fetched on the box). Box disk 100 GB, fresh AMI each up: image cached only for the box's lifetime.
- 2026-12-23 04:17 procobol-engineer: expected today (T0249, nls.rs:625-627): bind X'8790'/X'ED40' refused at the statement ('the bytes X'8790' in ...'), bind X'81E0'/X'FA5C' stored, fetched back refused (several codes); SQL-literal X'8790'/X'ED40' fetched refused. progress 25 (research done of 4 steps: research, script, tests, report).
- 2026-12-23 04:21 procobol-engineer: written uncommitted in the worktree: tools/oracle-db.sh (COBALTITE_ORACLE_CHARSET=JA16SJIS: buildx build of Containerfile.free at e8be1c6e with RPM 23.26.4, image cobaltite/oracle-free-ja16sjis:23.26.4, container cobaltite-oracle-ja16sjis on 1522, user COBALTITE made, NLS_CHARACTERSET checked, exports COBALTITE_ORACLE_JA16SJIS), tools/oracle-test.sh (COBALTITE_ORACLE_JA16SJIS=start; runs --test oracle_sjis), apps/cobaltite-cli/tests/oracle_sjis.rs + tests/oracle-sjis/ (6 programs bind-8790/81e0/ed40/fa5c, stored-8790/ed40; .out with today's T0249 refusal after a --- refused line). bash -n ok; not built (box down). Claims note: oracle_sjis.rs is a new file beside the claimed folder (Cargo needs tests/*.rs). progress 75 (script+tests written; box run and commit left).
- 2026-12-23 04:21 procobol-engineer: blocked on the box (down; PM starts it). Steps in Result.
- 2026-12-23 06:04 procobol-engineer: box round; image build started detached on the box (setsid nohup tools/oracle-db.sh, log ~/t0253-db.log, WAIT=40); disk 41 GB free before. Waiting for T0252 tip with the t0264 merge.
- 2026-12-23 06:20 procobol-engineer: T0252 tip 23a8c2924 contains the t0264 merge → merged, commit 8a88d6216 (clean). oracle-sjis/*.out flipped to the bytes kept (7 lines each, no --- refused); docs/input.md en/zh/ja: Tests bullet on the JA16SJIS DB + paragraph after the oracle-test.sh one (uncommitted). Image build at dnf install step; cargo check running. progress 85.
- 2026-12-23 07:10 procobol-engineer: image built and DB made (~55 min, NLS_CHARACTERSET JA16SJIS checked; disk back to 41 GB free). oracle_sjis 1/1 (12 runs, 28.5 s, not skipped); oracle-test.sh (KEEP=1, JA16SJIS exported): description 31/31, cli oracle 5/5, oracle_sjis 1/1; manual_pages 2/2; cargo check --workspace --tests and -p cobaltite-cli --features oracle --tests 0 warnings. evidence.md (en/zh/ja) "not tried yet" → tried. Commit 189088d7f. target/tmp deleted. progress 100.

## Result

Commits in t0253-oracle-ja16sjis: 8a88d6216 (merge of t0252 tip 23a8c2924, includes t0264), 189088d7f (tools/oracle-db.sh JA16SJIS image, tools/oracle-test.sh COBALTITE_ORACLE_JA16SJIS=start, tests/oracle_sjis.rs + tests/oracle-sjis: all 6 programs keep their bytes run and compiled; docs input.md + evidence.md en/zh/ja). Tests on EC2 2026-12-23 07:10: oracle_sjis 1/1 against the JA16SJIS DB; oracle-test.sh description 31/31, cli oracle 5/5; manual_pages 2/2; check 0 warnings. If T0252 adds commits after 23a8c2924 (its uncommitted native message_start_in), the batch merges both branches; no T0253 file overlaps. Container cobaltite-oracle-ja16sjis left on the box (gone at box end; rebuild ~55 min). Earlier notes below kept for history.

- Licence: oracle/docker-images is UPL 1.0; nothing copied into the repo, the script fetches dockerfiles/23.26.0 from codeload.github.com at commit e8be1c6e0738 on the box. RPM 23.26.4 (1.53 GB, download.oracle.com, FUTC) instead of the Containerfile default 23.26.2, to match the release whose mappings nls.rs has.
- Expectations today (T0249): bind X'8790'/X'ED40' refused at INSERT ("the bytes X'8790' in", "stores as X'81E0'"); bind X'81E0'/X'FA5C' stored as is, refused at fetch ("which it has at X'81E0', X'8790'"); stored-by-SQL X'8790'/X'ED40' refused at fetch. For T0252: in each <name>.out drop the --- refused part and add the lines up to FETCHED X'<code>' (bind-8790: STORED 8790 / SQLCODE 0 / FETCHED X'8790' / SQLCODE 0).
- Box steps (worktree t0253-oracle-ja16sjis): ec2.sh t0253-oracle-ja16sjis 'eval "$(COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh)" && cargo test --locked -p cobaltite-cli --features oracle --test oracle_sjis -- --include-ignored --nocapture 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal|Skipped"'; then cargo check --locked -p cobaltite-cli --features oracle --tests (warnings). Expected: image build 15-20 min + DB creation 10-20 min + test build ~5 min = 35-45 min box; disk peak ~25 GB, ~14 GB after (image 10 + datafiles ~4). Image lives only as long as the box (fresh AMI each up).
- Risks to check on the box: buildx present after apt docker-buildx; exact refusal texts (contains-checks only); CREATE USER grants enough for CREATE TABLE; NLS_LANGUAGE JAPANESE session fine.
- Docs: docs/input.md:1228 ("refusal with a JA16SJIS database has no test with a database") and 1786-1792 (oracle-test.sh) need a line on the JA16SJIS database, en/zh/ja; input.md is claimed by T0252, so left to it or the PM.

## Notes for others
- 2026-12-23 04:21 procobol-engineer → PM: needs the box (approval) for one run, see Result. docs/input.md lines 1228/1786 (claimed by T0252) should mention the JA16SJIS test database.
- 2026-12-23 04:20 pm: dispatched.
- 2026-12-23 04:22 pm: written (75%). Box round deferred to the T0252 round: the JA16SJIS image is rebuilt on every new box (35-45 min, ~25 GB peak), so build it once and test T0253 (refusals) and T0252 (bytes unchanged) in the same round. input.md lines go to T0252.
- 2026-12-23 06:01 pm: box round dispatched: build image now, merge T0252 tip when final, flip expectations, test.
- 2026-12-23 07:10 pm: verified; ready-to-merge. Container on the box (port 1522) kept for T0292/T0293; rebuild costs ~55 min.
- 2026-12-23 08:22 pm: merged in batch 215 (main 2871605c0, pushed).

# EC2 build machine: who uses it

One Spot box (`C:/Users/lhttjdr/.cobaltite/ec2/box.sh`). Before using it, add a line under "In use";
when finished, delete your line. Terminate the box (`box.sh down`) only when "In use" is empty after
your line is gone and `box.sh run 'pgrep -x cargo'` prints nothing. Lines older than 3 hours are
stale: check with `pgrep` before trusting them.

## In use

(format: `- T0007 runtime-engineer since 2026-12-21 22:15: cargo test -p cobaltite-interp`)


## Log

(append: `- 2026-12-21 23:02 T0007 up|down|used <minutes>`)
- 2026-12-21 pcw-directives used 10
- 2026-12-21 pcw-guibase used 40
- 2026-12-21 22:20 merge-m86b (batch 186) used 30
- 2026-12-21 22:49 T0006 up
- 2026-12-21 22:49 java-sample up (i-089187139cfac84b2)
- 2026-12-21 22:54 java-sample used 5 (cold release build of cobaltite-cli 42 s; box left up: T0006 in use)
- 2026-12-21 22:56 T0032 used 10
- 2026-12-21 23:29 T0058 used 6
- 2026-12-21 23:44 merge-187 (batch 187) used 5 (green, main 4887141e7 pushed; box left up: T0006/T0037 in use)
- 2026-12-21 23:46 T0058 used 4
- 2026-12-21 23:47 T0037 used 50 (box left up: T0006 in use)
- 2026-12-21 23:50 T0058 used 2
- 2026-12-21 23:54 T0006 used 60
- 2026-12-21 23:55 T0006 down (In use empty, no cargo)
- 2026-12-22 00:00 merge-188 up (i-0901019dfcf7ce0cd)
- 2026-12-22 00:04 T0059 used 10 (box left up: merge-188 in use, cargo running)
- 2026-12-22 00:06 merge-188 (batch 188) used 10 (red: dialects micro_focus_managed_by_level, from T0037; main untouched; box left up: T0006 in use)
- 2026-12-22 00:15 T0059 used 6 (box left up for others)
- 2026-12-22 00:18 T0006 used 14 (box left up: T0037 in use)
- 2026-12-22 00:19 T0037 used 12 (batch 188 fix); down (In use empty, no cargo)
- 2026-12-22 00:25 T0109 up (i-0ae969dda972b4c2e)
- 2026-12-22 00:47 T0109 used 23 (registration line was lost: sed anchor on a removed line); down (In use empty, no cargo)
- 2026-12-22 00:54 merge-188 up (i-0a5d884185765021c)
- 2026-12-22 01:00 merge-188 (batch 188 rerun) used 12 (green, main 947c9d18e pushed); down (In use empty, no cargo)
- 2026-12-22 01:39 T0112 used 4 (box left up: merge-189, T0128, T0110 in use)
- 2026-12-22 01:42 merge-189 up (i-0a35c9376a99122b5); (batch 189) used 14 (first run red: NIST Java GC 49 'Could not find or load main class', 1 not compiled by javac; NIST Java rerun and full rerun green; main pushed); box left up: T0128/T0110/T0123 in use
- 2026-12-22 01:48 T0112 used 2 (box left up: others in use)
- 2026-12-22 01:51 T0110 used 11 (box left up: T0128, T0123, T0060, T0114, T0113 in use)
- 2026-12-22 01:55 T0114 used 15 (box left up: others in use)
- 2026-12-22 01:56 T0132 used 6 (box left up: others in use)
- 2026-12-22 01:58 T0060 used 25 (box left up: others in use)
- 2026-12-22 01:59 T0123 used 45 (box left up: others in use)
- 2026-12-22 02:04 T0132 used 4 (box left up: others in use)
- 2026-12-22 02:06 T0128 used 45 (box left up: merge-189 in use)
- 2026-12-22 02:19 merge-190 (batch 190: T0106, T0110, T0112+T0111, T0114, T0132) used 12 (green first run; NIST Java no flake; overview unchanged; main pushed); box left up: T0113, T0101 in use
- 2026-12-22 02:31 T0101 used 30 (box left up: T0113, T0124, T0027 and others in use)
- 2026-12-22 02:31 T0123 used 25 (review round; box left up: others in use)
- 2026-12-22 02:34 T0027 used 12 (box left up: others in use)
- 2026-12-22 02:34 T0138 used 20 (box left up: others in use)
- 2026-12-22 02:38 T0124 used 20 (box left up: others in use)
- 2026-12-22 02:42 T0061 used 15 (box left up: others in use)
- 2026-12-22 02:45 T0128 used 25 (box left up: others in use)
- 2026-12-22 02:47 T0134 used 30 (box left up: others in use)
- 2026-12-22 02:53 T0101 used 4 (review fixes; box left up for others)
- 2026-12-22 02:56 T0113 used 66 (release builds, measure.py full run incl. 30k corpus, perf; box left up: T0027/T0123/T0142 in use)
- 2026-12-22 02:58 T0142 used 6 (box left up: others in use)
- 2026-12-22 02:59 T0027 used 15 (box left up: others in use)
- 2026-12-22 03:00 T0124 used 8 (review fixes; registration line forgotten, logged here; box left up: others in use)
- 2026-12-22 03:01 T0061 used 5 (box left up: others in use)
- 2026-12-22 03:02 T0128 used 12 (box left up: others in use)
- 2026-12-22 03:06 T0140 used 25 (docker image of IBM MQ pulled, container cobaltite-mq removed; ~/mq on the box holds the C client, jars and password; box left up: others in use)
- 2026-12-22 03:08 T0143 used 8 (box left up: others in use)
- 2026-12-22 03:11 T0142 used 5 (review nits; box left up: others in use)
- 2026-12-22 03:14 T0134 used 20 (review fixes; box left up: others in use)
- 2026-12-22 03:15 T0147 used 12 (box left up: others in use)
- 2026-12-22 03:16 T0140 used 5 (review fixes; container cobaltite-mq removed; box left up: others in use)
- 2026-12-22 03:17 T0143 used 6 (merge test; box left up: others in use)
- 2026-12-22 03:19 T0147 used 4 (box left up: others in use)
- 2026-12-22 03:20 T0113 used 12 (review fixes: rebuild, --redo-copybook rerun, perf; box left up for others)
- 2026-12-22 03:22 merge-191 (batch 191: T0027, T0061+T0060, T0101, T0104, T0124, T0142, T0128, T0129, T0130, T0131, T0138+T0137, T0139, T0141) used 10 (green first run: 201 binaries, 2326 passed, 0 failed; check 0 warnings; golden/NIST Java/NIST compile exit 0; overview only line endings; main pushed); box left up: others in use
- 2026-12-22 03:21 T0123 used 27 (round 3; box left up: T0144, T0145, T0148 in use)
- 2026-12-22 03:28 T0134 used 5 (round 3; box left up: others in use)
- 2026-12-22 03:32 T0145 used 17 (box left up: T0143, T0144, T0148, T0123 in use)
- 2026-12-22 03:31 T0123 used 4 (review fixes; box left up: others in use)
- 2026-12-22 03:32 T0143 used 7 (merge test ed8c6c403; box left up: others in use)
- 2026-12-22 03:39 T0145 used 3 (review round; box left up: others in use)
- 2026-12-22 03:39 T0144 used 34 (installed unixodbc, unixodbc-dev, postgresql 16, odbc-postgresql; role/db cobaltite; box left up: T0148, T0156 in use)
- 2026-12-22 03:42 T0123 used 3 (review fixes 2; box left up: others in use)
- 2026-12-22 03:46 T0134 used 4 (round 4; box left up: others in use)
- 2026-12-22 03:49 T0148 used 36 (release builds, lsp_latency.py full run 3k/10k/30k, perf, program_of experiment; box left up: others in use)
- 2026-12-22 03:49 T0119 used 12 (box left up: others in use)
- 2026-12-22 03:50 T0143 used 6 (merge test 6b133bd3c; box left up: others in use)
- 2026-12-22 03:50 T0156 used 30 (release build, analyze modes on NIST NC/3k/10k; target/release, tmp and corpora removed; box left up: T0144/T0148 in use)
- 2026-12-22 03:52 T0036 used 6 (box left up: others in use)
- 2026-12-22 03:53 merge-192 (batch 192: T0113, T0145, T0140, T0147, T0149) used 15 (green first run: 202 binaries, 2334 passed, 0 failed; check 0 warnings; golden/NIST Java/NIST compile exit 0; no diagram change; main bd91316e7 pushed); box left up: others in use
- 2026-12-22 03:57 T0144 used 9 (review fixes: odbc-test.sh, interp/java sql, workspace check; target removed; box left up if others in use)
- 2026-12-22 03:58 T0144: In use empty, no cargo: box.sh down
- 2026-12-22 PM: user approved a restart of the Spot box for T0164 only; terminate right after T0164.
- 2026-12-22 04:11 T0164 used 7 (check, cli --test graph, release measure 3k/10k before/after; target/release, tmp, corpora removed; box left up for PM to terminate)
- 2026-12-22 PM: box terminated after T0164 (no cargo, In use empty).
- 2026-12-22 04:26 T0134 used 15 (round 5; target/tmp and target/release removed; box left up for others)
- 2026-12-22 04:29 T0036 used 10 (diagrams, manual_pages, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 04:34 T0157 used 15
- 2026-12-22 04:37 T0158 used 13 (backend+lsp tests, workspace check, release builds old/new, lsp_latency.py 3k/10k/30k twice, owners comparison; target/tmp, target/release, corpora removed; box left up)
- 2026-12-22 04:45 T0119 used 20 (fix round: rules, interp cics/cics_options/dli/options, semantics, cli compile, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 04:46 T0165 used 15 (diagrams x3, manual_pages, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 04:47 T0166 used 50 (check, cli --test graph, graph/backend tests, ArcadeDB tests and demo rerun, release measure NIST NC/3k/10k/30k before/after; target/release, tmp, m/ corpora removed; box left up)
- 2026-12-22 05:01 T0165 used 3 (review fixes: diagrams, manual_pages, check; target/tmp and release removed; box left up for others)
- 2026-12-22 05:02 merge-193 (batch 193: T0157+T0123+T0154, T0154 docs, T0068, T0153, T0134, T0143, T0036, T0158+T0148, T0166+T0164) used 25 (green first run: 202 binaries, 2356 passed, 0 failed; check 0 warnings; golden full/NIST Java/NIST compile exit 0; overview only line endings; main 5e2c3fcc1 pushed); box left up for PM
- 2026-12-22 05:08 T0119 used 15 (re-review fixes: interp cics/cics_options/dli/options, rules, semantics, cli compile 206 programs, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 05:12 T0119 used 20 (verification run on 30e318a00: golden full, NIST full, interp+ir; all green; target/tmp removed, target/release kept; box left up: T0167 in use)
- 2026-12-22 05:17 T0167 used 20 (registration line had a wrong time, 05:40; parser dialects/diagrams, rules, check workspace 0 warnings, parser+semantics+interp+backend, golden full + NIST release, overview, manual_pages; target/tmp and release removed; box left up)
- 2026-12-22 05:19 T0119 used 8 (round 4: interp cics/cics_options/dli/options, rules, cli compile, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 05:21 T0168 used 7 (cli format, format_corpus, lsp, manual_pages, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 05:29 T0170 used 14 (graph/backend tests, cli --test graph, workspace check, drill.py py_compile; target/tmp and release removed; box left up)
- 2026-12-22 05:31 T0146 used 35 (cli check, cli tests 13 binaries, release builds before/after, bench 3k/10k/30k x2 rounds; target/release, tmp, /tmp corpora removed; box left up for others)
- 2026-12-22 05:35 T0168 used 9 (fix round: cli format/format_encoding, core, workspace check, lsp/semantics/interp, golden full release; target/tmp and release removed; box left up for others)
- 2026-12-22 05:36 T0146 used 6 (round 2: workspace check, cli tests 15 binaries; target/tmp removed; box left up for others)
- 2026-12-22 05:38 T0169 used 15 (check, cobol, cli input, semantics/interp/parser/backend/grammars, golden full release, cli/lsp/backend, manual_pages; target/tmp and release removed; box left up for others)
- 2026-12-22 05:40 T0170 used 8 (fix round: cli --test graph, graph, backend, workspace check; target/tmp and release removed; box left up)
- 2026-12-22 05:44 T0170 used 4 (spaced literal test: cli --test graph, workspace check; target/tmp and release removed; box left up)
- 2026-12-22 05:52 merge-194 (batch 194: T0165, T0119, T0168, T0146, T0170) used 7 (green first run: 205 binaries, 2385 passed, 0 failed; check 0 warnings; golden full/NIST Java/NIST compile exit 0; overview unchanged; main 321810759 pushed; merge-194 dirs removed); box left up: T0169 in use
- 2026-12-22 05:53 T0167 used 28 (fix round: parser dialects/diagrams, rules, cli copybooks, check workspace 0 warnings, parser+semantics+interp+backend+rules, golden full + NIST release, manual_pages, overview unchanged; target/tmp and release removed; box left up)
- 2026-12-22 06:04 T0171 used 5 (registration line had a wrong time, 06:10; workspace check 0 warnings, interp cics/cics_options/dli, cli compile no Skipped, rules manual_pages; target/tmp removed; box left up for others)
- 2026-12-22 06:16 T0171 used 4 (fix round: check 0 warnings, interp cics/cics_options/dli, cli compile no Skipped, golden full + NIST release; target/tmp and release removed; box left up for others)
- 2026-12-22 06:22 T0169 used 20 (fix round: check, cobol, cli input x3, semantics/interp/parser/backend/grammars, golden full release, manual_pages x2; target/tmp and release removed; box left up for others)
- 2026-12-22 06:30 T0169 used 6 (last fix: check, cobol, cli input, parser, backend; target/tmp and release removed; box left up for others)
- 2026-12-22 06:33 T0102 used 40 (parser diagrams x7, dialects, rules manual_pages, cli copybooks, workspace and parser check 0 warnings, overview regenerated; target/tmp and release removed; box left up for others)
- 2026-12-22 07:12 T0102 fix round used 26 (parser diagrams x4, dialects, rules manual_pages, workspace and forced parser check 0 warnings, overview regenerated; target/tmp removed; box left up for others)
- 2026-12-22 06:41 merge-195 (batch 195: T0167, T0171, T0169) used 9 (green first run: 205 binaries, 2396 passed, 0 failed; check 0 warnings; golden full/NIST Java/NIST compile exit 0; columns_for merge fix in T0167 merge commit; overview only line endings; main c6207c2c0 pushed; merge-195 dirs removed); box left up per brief
- 2026-12-22 07:04 T0174 used 10 (check 0 warnings x2, interp cics/cics_options/dli, cli compile no Skipped x2, manual_pages; target/tmp removed; box left up for others)
- 2026-12-22 07:09 T0122 used 30 (rules/interp/semantics/parser/grammars tests, check 0 warnings, cli input, golden full + nist release, manual_pages; target/tmp and release removed; box left up for others)
- 2026-12-22 07:15 T0174 used 0 (fix round: box was shutting down at 07:13, 'System is going down', ssh refused; nothing ran; not restarted, needs approval)
- 2026-12-22 07:13 box stopped answering SSH (status still 'running'; likely 3 h limit). User decided not to start a new one now (07:25). T0174/T0175/T0103/T0122 wait with uncommitted, untested work.
- 2026-12-22 07:19 T0175 used 25 (check, cobol/grammars, cli input/format/format_encoding, lsp, semantics/interp/parser/backend, golden full + NIST release; box died about 07:13 during the last run)
- 2026-12-22 PM: new box i-01d8cb329526417eb (c7a.32xlarge Spot) up, approved by user for: T0174/T0175/T0122 tests + batch 196, then down.
- 2026-12-22 08:24 T0174 used 12 (fix round: check 0 warnings x2, interp cics 59/cics_options 13/dli 14, cli compile 7 no Skipped, run output of 5 new programs; target/tmp and release removed; box left up for batch 196)
- 2026-12-22 08:25 T0175 used 15 (check 0 warnings, manual_pages 2/2, cli 25 binaries 190/0; target/tmp and release removed; box left up for batch 196)
- 2026-12-22 08:28 T0122 used 10 (fix round: rules/interp cobsql, parser, grammars, semantics, cli input, golden full release, check 0 warnings; target/tmp and release removed; box left up for batch 196)
- 2026-12-22 08:30 T0175 used 3 (rules manual_pages 2/2; target/tmp and release removed)
- 2026-12-22 08:36 merge-196 (batch 196: T0102, T0122, T0174, T0175) used 20 (green first run: 207 binaries, 2419 passed, 0 failed; check 0 warnings; golden full/NIST Java IBM 380/392 GC 383/403 ISO 382/403 0 different/NIST compile 392/403/403; no conflicts; overview only line endings; main a8fa11029 pushed; merge-196 dirs removed)
- 2026-12-22 08:38 merge-196: In use empty, no cargo: box.sh down (i-01d8cb329526417eb terminated)
- 2026-12-22 09:15 PM: user approved a box for one round (T0103 T0162 T0120 T0176 T0173 + batch 197), then down. Deadline: tips committed green by 11:20, batch 197 at 11:30, box down before the 3 h limit.
- 2026-12-22 09:31 T0173 used 10 (rules 9 binaries, parser dialects, cli copybooks, workspace check 0 warnings; target/tmp and release removed; box left up for the round)
- 2026-12-22 09:36 T0176 used 6 (check workspace 0 warnings; rules/cobol/grammars lib, cobol+parser tests 20 binaries, cli input 31/31, interp sql 116/116, golden sampled 3/3, manual_pages 2/2; target/tmp removed; box left up for others)
- 2026-12-22 09:40 T0162 used 9 (workspace check 0 warnings, rules cobsql 12, project 27, interp cobsql 5, cli input 31 + project 2, backend project 15, manual_pages 2; target/tmp removed; box left up for others)
- 2026-12-22 09:41 T0120 used 15 (interp cics_options/cics/dli/ebcdic/options, rules manual_pages, cli compile 7/7 no Skipped, workspace check 0 warnings; target/tmp removed; box left up for others)
- 2026-12-22 09:42 T0173 used 5 (fix round: parser dialects, semantics options, manual_pages, cli copybooks, workspace check 0 warnings; target/tmp and release removed; box left up)
- 2026-12-22 09:43 T0103 used 35 (box left up: batch 197 round)

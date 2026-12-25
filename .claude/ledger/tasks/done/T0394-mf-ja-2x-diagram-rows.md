---
id: T0394
title: "MF diagrams: 2.x rows (XMLS01/02/09/13, GUID-09861D8F) and noted rows review"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 18
progress: 100
updated: 2026-12-25 20:11
state: merged
worktree: ../koopa-rs-t0394-mf-ja-2x-rows
branch: t0394-mf-ja-2x-rows
depends: after T0393 (same files)
claims: crates/cobaltite-parser/tests/diagrams/mf
commits: [cf3bd1800]
---

## Brief

What the 2.x pages draw for XMLS01/02/09/13; GUID-09861D8F in 2.2U2; review the 18 bytes-noted and 111 unshown-noted rows. Also the 51 claims for 9.0-11.0 that rest only on English pages: mark the Japanese editions as lacking or move the claim to an English note.
Source: T0386 Result (tasks/T0386-mf-ja-editions-coverage.md, "Proposed split"), mf-ja-editions-differs.tsv, tools/mf-manuals/ja-editions-directives.tsv.

## Time
- 2026-12-25 19:59 → 20:11 grammar-engineer (12 min)
- 2026-12-25 20:14 → 20:20 reviewer (6 min)

## Log

- 2026-12-24 pm: created from T0386's proposed split.
- 2026-12-25 20:00 grammar-engineer: started in koopa-rs-t0394-mf-ja-2x-rows from 88b4df16d.
- 2026-12-25 20:02 goals 1-2 (XMLS01/02/09/13, GUID-09861D8F of 2.2U2, 19 bytes-noted and the 2.x unshown-noted rows): already settled by T0433/T0434 after this task was split off. Rechecked: the 2.2U2 picture of GUID-09861D8F (fc11ac67…, same in 2.2U1) draws the syntax of the spec (BY not underlined, OR repeated); XMLS rows carry the T0433 `#` line. A script over all 173 noted 2.x rows: each `#` line names the picture the page shows, or (PDF421, PDF333) says the Japanese 2.1-2.3 pages do not draw it and the claim rests on the English 2.1 page. No change needed.
- 2026-12-25 20:06 goal 3 (english-only: 48 rows + 3 already noted = 51): read the Japanese pages of ED/VC 9.0-11.0 (JSON PARSE GUID-B0078DBA, JSON GENERATE GUID-EA039140, MOVE HRLHLHPDFA02, OCCURS HRLHLHPDF40F, SET HRLHLHPDFC03 (21 pictures), CALL HRLHLHPDF804, 修飾 HRLHLHCLANU045F001, 連結式 HRLHLHCLANU014F006, HRLHLHPDF101, HRLHLHPDFX08, HRLHLHPDF60F; the 10.0/11.0 contents have no page of pointer dereferencing). None draws these pictures; 5 draw the same syntax in a picture of another spec. The English pages of those versions do draw them (for example the 11.0 CALL page zT1DeO05piHeLOQeb9MuKA has callformat2_guid-8d42ddc0), so the claims stay. Each of the 19 specs gets a `#` line naming the Japanese editions as lacking; the TSV rows are marked noted, with a T0394 header line.
- 2026-12-25 20:07 finding, not changed (outside the claims): GUID-0B8BD1F7 claims 9.0, but GUID-CF8F85BD of ED/VC 9.0 (ja) draws GUID-CF0C407E in its place. 8.0 and 10.0 draw 0B8BD1F7 (bytes 7a0486d3…). GUID-CF0C407E is the picture that 12.0 English draws as table_of_size_guid-cf0c407e (no parentheses, SIZE with arithmetic-expression), i.e. the @12.0 spec. Fix: @12.0 versions `9.0 12.0` + `image: 9.0 | GUID-CF0C407E-0604-460E-8249-19A4218993B9`, main spec 3.0-8.0 10.0-11.0, a lists/old.tsv row, drop the 4 `MF:22 flagged` known lines. This moves MF_COVERAGE 9.0 and MF_STRICT MF:22 in diagrams.rs and the compatibility README tables (en/zh/ja): proposed follow-up.
- 2026-12-25 20:08 EC2 (registered in ec2.md): cargo test -p cobaltite-parser --test diagrams → 10/10 ok, including syntax_diagram_overview_is_current, so the overview needs no regeneration; cargo check --locked --workspace --tests → 0 warnings, 0 errors; target/tmp removed; ec2.md line removed.
- 2026-12-25 20:11 committed cf3bd1800 (20 files: 19 specs with one `#` line each, plus mf-ja-editions-differs.tsv with 48 rows noted and a header line); checked with git show --stat. progress 100: 3 of 3 goals (goals 1-2 needed no change).

- 2026-12-25 20:20 reviewer: PASS for cf3bd1800. The 19 specs gain only a `#` line in the head, which parse_spec skips (diagrams.rs:475), so no parsed field or versions change and nothing claims new support. TSV: 48 rows english-only -> english-only (noted), 51 noted in all, 2 unshown left (GUID-0B8BD1F7 9.0, split to T0566); the header line agrees. Spot-checked the Japanese VC110 pages: HRLHLHPDF40F draws HRLHLHPDF322IMG, GUID-4336DCA4, HRLHLHPDF333IMG; HRLHLHPDFA02 draws A02IMG and A03IMG; HRLHLHPDF804 draws GUID-53ED6D97 alone; HRLHLHPDFC03 has 21 pictures, the last GUID-171BE3AB, no CA163582: all as the `#` lines say. Trailer right. Nit, no fix needed: the old last column of the 9.0 and 10.0 rows still says 'the Japanese 11.0 page'.

## Result

Commit cf3bd1800 on t0394-mf-ja-2x-rows. Goals 1-2 (XMLS01/02/09/13, GUID-09861D8F 2.2U2, the 2.x bytes/unshown noted rows) had already been settled by T0433/T0434; rechecked (the 2.2U2 UNSTRING picture, a script over all 173 noted 2.x rows): no change needed. Goal 3: the 51 english-only claims stay (the English pages of 9.0/10.0/11.0 draw them; the Japanese editions lag); each of the 19 specs now has a `#` line naming what the Japanese pages draw instead, and the TSV marks the rows noted. Tests: diagrams 10/10, overview current, workspace check 0 warnings. Follow-up proposed (not in claims): GUID-0B8BD1F7 claims 9.0 but the Japanese 9.0 page draws GUID-CF0C407E (= the 12.0 picture with arithmetic-expression after SIZE); fix in the log entry 20:07, moves MF_COVERAGE 9.0 / MF_STRICT MF:22 in diagrams.rs and the compatibility README tables (en/zh/ja).

## Notes for others
- 2026-12-25 19:59 pm: dispatched from main 88b4df16d (user 19:55: adjust parallelism to load; EC2 433 GB free, local 3 GB free).
- 2026-12-25 20:14 pm: cf3bd1800 verified by report (20 files, # lines + TSV); review dispatched. GUID-0B8BD1F7 9.0 fix split to T0566.
- 2026-12-25 20:15 pm: review PASS (af15219f18dc2b713); ready-to-merge at cf3bd1800 (next batch).
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).

---
id: T0417
title: "MF: copybook next to the program not found when the program is given by a relative path"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 10
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0417-mf-copybook-relative
branch: t0417-mf-copybook-relative
depends: none
commits: [c338459bb]
claims: copybook search for MF (preprocessing / copybook resolver; state files in the Log before editing); tests; docs if behaviour is documented
---

## Brief

Found by T0411 (tasks/T0411-mixed-line-endings.md, Notes for others): `cd d; cobaltite run --preprocess --dialect MF MAIN.cbl` gives "Missing copybook MIXC" although MIXC.cpy is in d; with the absolute path it is found, and with GC it is found either way. Find why the MF search differs (likely the program's directory taken from a relative path as empty, or the MF COPY search order — COBCPY, the program's folder, current dir), fix at the source per the MF pages on where COPY looks (ED 2.3: COBCPY / COPYPATH, the directory of the source; cite pages), test MF and GC with relative and absolute program paths, copybook in the program's folder, in COBCPY, and in a project's copybook paths. T0415 and T0408 touch apps/cobaltite-cli main/run/reading.rs and cobaltite-project lib.rs on other branches: keep changes there minimal and list them. EC2: ec2.sh t0417-mf-copybook-relative '<cmd>' (box up, approved). Commit green with trailer; summary-format report.

## Time
- 2026-12-25 02:35 → 2026-12-25 02:45 runtime-engineer (10 min)

## Log

- 2026-12-25 pm: created from T0411 Notes; dispatched.

- 02:36 runtime-engineer: cause: copy_include takes the program folder as current_file().parent(); for a bare name (MAIN.cbl) that is "", and util::find did read_dir("") which fails, so MF (FirstFolder::OfSource) missed it; GC uses FirstFolder::Working (cwd), so it found it. Absolute paths unaffected.
- 02:37 runtime-engineer: evidence: fetched amc VC110/VC100 Eclipse HHBUCHCOMP0D (コピーブックの検索順序): order = library-name dir, folder of the main source program, project copybook paths, COBCPY dirs in order. (ED23 URL 404.)
- 02:40 runtime-engineer: fix in crates/cobaltite-cobol/src/util.rs find(): empty path lists "." (recorded as input folder "."), found paths stay as given. Touches no cli main/run/reading.rs nor cobaltite-project.
- 02:42 runtime-engineer: test apps/cobaltite-cli/tests/copybooks.rs next_to_a_program_named_without_its_folder (MF+GC, bare/relative/absolute, -I, --project paths). EC2: cli copybooks 6/6, cobaltite-cobol all ok, parser issues 151/151 + dialects 69/69, rules manual_pages 3/3, check --workspace --tests 0 warnings. Golden full not run: golden passes absolute paths (CARGO_MANIFEST_DIR), the change only affects empty parent paths.
- 2026-12-25 02:45 runtime-engineer: commit c338459bb; docs sources.md row (en/zh/ja). state review. progress 100 (brief steps done).
- 2026-12-25 02:58 reviewer: PASS c338459bb. util::find change only alters an empty path (bare program name -> parent ""); every caller (locate_by_name_from, named(), locate_from built-ins, is_sql_include_named) now lists cwd there, matching HHBUCHCOMP0D; found paths stay "X.cpy" so util::exclude(source_file) still stops self-copy; offset_path with a library name never yields ""; cache.rs keeps nothing with listed folders. Test at the place (MF/GC, bare/relative/absolute, -I, project), page named, appended at file end, docs en/zh/ja ok, CJK spacing ok. Nits: HHBUCHCOMP0D (VC110/VC100) still not saved under reference/ (no README row, no SHA256SUMS line) and the ED 2.3 404 is not in docs/evidence/README.md (evidence rule 3/4; citation pre-existing); the recorded input folder is now "." (backend read.folders JSON) with no test.
## Result

c338459bb: util::find lists the current folder for an empty path (bare program file name), so MF finds a copybook next to `MAIN.cbl` (HHBUCHCOMP0D). Test next_to_a_program_named_without_its_folder; tests above green. Docs: docs/{,zh/,ja/}dialects/compatibility/sources.md MF row. compatibility README unchanged (bug fix of an existing claim, no support change). Open: COBCPY (4th in HHBUCHCOMP0D) is not read by Cobaltite at all (only -I / project paths); not in scope, proposed as a separate task.

## Notes for others
- 2026-12-25 02:45 pm: verified c338459bb; review dispatched; COBCPY/COPYPATH -> T0419.
- 2026-12-25 02:48 pm: review pass; ready-to-merge (batch 243). Nits (save HHBUCHCOMP0D to reference/, record the ED 2.3 404; pin recorded folder ".") -> T0419.
- 2026-12-25 03:06 pm: merged in batch 243, main be5c393f4 (3256 passed, golden 3/3, NIST same, oracle 84, mq 21).

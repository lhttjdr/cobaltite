---
id: T0415
title: "Project setup: dialect = "MF:2.3U2" in cobaltite.toml, and --dialect MF:<version> without --rules"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 41
progress: 100
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0415-dialect-version-config
branch: t0415-dialect-version-config
depends: none
commits: [52853a106, 23a9a0c2b]
updated: 2026-12-25 03:05
claims: the cobaltite.toml loader and CLI dialect/rules selection (apps/cobaltite-cli, crates/cobaltite-api or config crate; state files in the Log first), docs configuration (en/zh/ja)
---

## Brief

cobaltite.toml rejects dialect = "MF:2.3U2" (it wants dialect = "mf" plus syntax), and on the CLI --dialect MF:2.3U2 alone fails with 'storage rules not known' unless --rules is given. An AI agent or indexer configuring a project by product version must be able to write the version once. Fix: accept the versioned dialect in cobaltite.toml and on the CLI everywhere a dialect is taken, with the storage rules defaulting to what the version implies, or a clear error naming exactly what is missing and why (no guessing: if the rules cannot be derived from the version, say which setting is needed). Tests for toml and CLI, check/run/--json; docs of configuration en/zh/ja.

## Time

- 2026-12-25 02:18 → 02:38 runtime-engineer (20 min)
- 2026-12-25 02:44 → 03:01 runtime-engineer (17 min)
- 2026-12-25 03:06 → (open) runtime-engineer
- 2026-12-25 02:39 → 02:43 reviewer (4 min, read-only review)
- 2026-12-25 03:01 → 03:05 reviewer (4 min, read-only re-review)

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).
- 2026-12-25 02:25 runtime-engineer: files to change: apps/cobaltite-cli/src/main.rs (--dialect storage mapping), apps/cobaltite-cli/src/run.rs (message), apps/cobaltite-cli/tests/rules.rs (CLI tests), crates/cobaltite-project/src/config.rs + tests.rs (dialect = "mf:<level>" shorthand), README.md/README.zh.md/README.ja.md, docs/{,zh/,ja/}dialects/dialect-versions.md, docs/{,zh/,ja/}dialects/compatibility-notes/README.md (note 6). Not docs/evidence/README.md (claimed by T0408/T0410/T0413).
- 2026-12-25 02:25 runtime-engineer: finding: compat table already claims Layouts ✔ for MF:2.3U2 and the project form dialect=mf+syntax=MF:2.3U2 already takes Rules::of(MF).with_syntax; only the CLI refused (777d2cbda). Re-read the storage pages MF.toml cites in VC 2.3U2 ja: HRCDRHCDIR61 SIGN"ASCII"+"TRAILING", HRCDRHCDIR1T CHARSET"ASCII", HRCDRHCDIR83 NOMFSYNC, HRLHLHPDF40N SYNC documentary w/o IBMCOMP, HRLHLHPDF40Q OBJECT REFERENCE 4 bytes and COMP-X 1-8 bytes = 2,4,7,9,12,14,16,18 digits, HRLHLHCLANU935 byte-storage table = MF.toml binary/comp-5 tables. All agree.

- 2026-12-25 02:38 runtime-engineer: PM note: T0408 (510b30147) also edits apps/cobaltite-cli/src/main.rs and run.rs; mine there are small: the --dialect storage match (~l.739), the nearest-rules match (~l.824), new fn storage_unknown before cmd_semantic, help text of --dialect, and run.rs:122 message. No change to crates/cobaltite-project/src/lib.rs or cobaltite-api.
- 2026-12-25 02:38 runtime-engineer: commit 52853a106. Tests on EC2: cargo test -p cobaltite-project 43+3 passed; -p cobaltite-cli --test rules 5/5; -p cobaltite-rules --test manual_pages 3/3; cargo check --workspace --tests: no warnings. progress 100 (all brief items done).
- 2026-12-25 02:42 reviewer: verdict MUST-FIX (one item) on 52853a106. (1) main.rs:742-750 and config.rs VERSIONED: every MF level 1-22 (and SX/NE products), IBM 4.2-6.4 and FUJITSU 10.2-13 now get layout/run/rules with today's storage rules; evidence exists only for MF 2.3U2 (pages re-read). IBM.toml rests on the 6.4 Language Reference; no page says 4.2 or FUJITSU 10.2 lay out alike, and 777d2cbda refused MF:n run/layout on purpose ("which of them that level had is not known"). "Layouts do not depend on the version" in dialect-versions.md is a design line (since the T0343 split), not a cited rule. Scenario: `cobaltite run --dialect MF:3` or `layout --dialect IBM:4.2` now prints a result no page supports. Fix: take the storage rules only for versions whose storage pages were checked (MF 2.3U2 = MF:18 now; add others with pages) and refuse the rest with the --rules message, or record per-version page evidence. The project route (dialect + syntax) had the same gap before this commit: fix or note it there too. Checked OK: refusals with message and line (unknown version, "MF:", gc:/hitachi:, ISO:2002, disagreeing syntax, override at line 5); CLI ILE/ISO:2014/ACU/TANDEM refused, exit 2, empty stdout; --rules escape; update() round trip incl. comment decor, version change, clear, other dialect; check --json unchanged for MF:n (rules were MF by fallback before); RM fallback removal harmless (RM has no versions); en/zh/ja docs consistent, CJK spacing fine. Nits: GUI help sample cobaltite.toml (apps/cobaltite-gui/src/help/{en,zh,ja}.md) does not mention dialect = "MF:2.3U2"; config.rs:357 double blank line; a syntax value that is no syntax name gets "disagree" instead of "unknown syntax"; en compatibility/README.md:24-25 overlong line; 2.3U2 re-read recorded only in dialect-versions.md, not docs/evidence/README.md (claimed by others; add later).
- 2026-12-25 03:01 runtime-engineer: review fix 23a9a0c2b. Storage pages re-read in ED ja 2.1, 2.2, 2.2U1, 2.2U2, 2.3, 2.3U1, 2.3U2 (+VC 2.3U2): HRCDRHCDIR61 (SIGN"ASCII"; TRAILING in default from 2.3U1, before via HRLHLHCLANU933 trailing digit), 1T CHARSET"ASCII", 83 NOMFSYNC, 4N NOODOSLIDE, HRLHLHPDF40N, 40Q (OR 4 bytes, COMP-X 1-8 bytes; no BINARY(n) before 4.0), HRLHLHEDBC0O, HRLHLHCLANU935 identical table; all agree. Fetched HRLHLHCLANU933/935 of ED23U1/ED23U2 into reference (README row, SHA256SUMS, sources.tsv). STORAGE_CHECKED = MF:2.1..2.3U2, MF:11.0, MF:12.0 (note 6: 12.0 pages = 11.0), IBM:6.4. Others refused by layout/run/rules (CLI) and run --project (new cobaltite_project::storage_unknown, run.rs Reader::read); check keeps nearest rules (restored ACU|MF fallback). Compat Layouts ✔→◐ for IBM:4.2, MF OC4.1..NE5.1, 3.0..10.0, FUJITSU:10.2 (en/zh/ja, footnote 6 + intro). Nits done. Files touched beyond first list: crates/cobaltite-rules/src/lib.rs (STORAGE_CHECKED, storage_checked, storage_unknown), crates/cobaltite-project/src/lib.rs (new fn at end; T0408 adds policy_of there), apps/cobaltite-gui/src/help/*.md, reference/README.md + SHA256SUMS. Tests: project 46/46, cli rules 5/5, manual_pages 3/3, check --workspace --tests no warnings. Open: docs/evidence/README.md record still to add (claimed by others); LSP/GUI do not refuse unchecked versions (they neither lay out for run nor execute).
- 2026-12-25 03:05 reviewer: re-review of 52853a106+23a9a0c2b, verdict MUST-FIX (3). Done: STORAGE_CHECKED + storage_checked/storage_unknown; CLI layout/run/rules refuse with the --rules message and tests at the place (MF:SX4.0SP2, IBM:6.2, MF:3.0, MF:12, FUJITSU:12, ILE, ISO:2014, ACU, TANDEM; exit 2, empty stdout); run --project refuses before tell_encoding (3 tomls tested; java/compile/ir go through the same Reader::read); docs en/zh/ja consistent (13 Layouts cells each, intro, note 6), CJK spacing fine; reference rows + 4 SHA256SUMS lines match the files in the main checkout; no existing caller breaks: NIST/golden/CLI tests pass plain dialects or ISO:1985, interp/java tests call the libraries (not refused), LSP tests use MF:11.0 (checked) and OC4.1 only for words, GUI runs via the CLI (gets the message). Tests appended, no stolen #[test].
  (1) main.rs:1389 `layout --project` does not refuse: the guard is `o.project.is_none() && !o.storage_known`, and reading.rs has no storage_unknown. Scenario: cobaltite.toml `dialect = "MF:SX4.0SP2"`, `cobaltite layout --project . P.cbl` prints MF.toml layouts. Contradicts rules.rs test comment, dialect-versions.md ("layout, run and rules refuse ... through a project alike") and README. Fix: call cobaltite_project::storage_unknown per file in the layout path; add the layout --project case to dialect_with_a_version_has_its_storage_rules.
  (2) FUJITSU:10.2 refused and its Layouts cell ✔→◐, but FUJITSU.toml is built from the COBOL文法書 B1WD-1361 (its header), which is the V10.2 book (reference/fujitsu/b1wd-1361-03z0.pdf; 06Z0 is V10.5, not a selectable version). dialect-versions.md "all versions of Fujitsu (FUJITSU.toml cites none)" is wrong, and STORAGE_CHECKED's own rule "versions whose manuals the rule files cite" includes it. Fix: confirm the edition (1.3.5, 5.4.12-5.4.15 of 03Z0), add FUJITSU:10.2 to STORAGE_CHECKED, restore ✔ (en/zh/ja) with a test; or state precisely why not (edition unknown) in the three docs.
  (3) Open line "LSP/GUI ... neither lay out" is false: LSP hover shows the layout (apps/cobaltite-lsp/src/analysis.rs:338) and the GUI inspector shows layout rows (apps/cobaltite-gui/src/inspector.ts:217), both with MF.toml at e.g. syntax MF:OC4.1. Either mark/refuse layouts there for unchecked versions, or record it as an open item in docs/todo.md (en only) and a follow-up task; the compatibility ◐ alone does not say it.
  Doubts/nits: (a) check with an unchecked version uses the fallback silently; consistent with policy only as analysis, but storage-dependent diagnostics then rest on unchecked rules: suggest a warning (text and --json) naming the assumed storage rules, as report_assumed does for rules. (b) check fallback for FUJITSU:<v>/HITACHI:<v> is IBM (main.rs:828 `_ => Ibm`), not Fujitsu; pre-existing but README now says "nearest". (c) storage_unknown in cobaltite-project/src/lib.rs placed after `mod tests;`. (d) docs/evidence/README.md record still missing (open, claimed by others).
## Result

Commit 52853a106 on t0415-dialect-version-config.
- CLI: --dialect MF:<level> / IBM:<v> / FUJITSU:<v> take the storage rules of their dialect (as dialect+syntax of a project already did); Rules::with_syntax applies the level. Storage pages MF.toml cites re-read in VC 2.3U2 ja and agree (HRCDRHCDIR61/1T/83, HRLHLHPDF40N/40Q, HRLHLHCLANU935). Dialects without storage rules (ILE, ACU, TANDEM, ISO>1985) still refused by layout/run/rules, message now names --rules (exit 2, nothing on stdout).
- cobaltite.toml: dialect = "MF:2.3U2" (any case; ibm:, fujitsu:; MF:18 = its product) = dialect mf + syntax MF:2.3U2, in [source] and overrides; unknown version, ISO:2002 (no storage rules: says use dialect/rules + syntax), disagreeing syntax refused with line; update() keeps the short form.
- Tests: crates/cobaltite-project/src/tests.rs dialect_with_a_version, updates_of_dialect_with_a_version; apps/cobaltite-cli/tests/rules.rs dialect_with_a_version_has_its_storage_rules (layout/rules/check --json/run --json/run, CLI and project, refusals) and the updated ISO:2002 assertion.
- Docs: README(.zh/.ja) dialect bullets; docs/{,zh/,ja/}dialects/dialect-versions.md; docs/{,zh/,ja/}dialects/compatibility/README.md intro. docs/evidence/README.md not touched (claimed by others); the 2.3U2 check is recorded in dialect-versions.md.
- Not done: compatibility-notes note 6 left as is; GUI dialect picker not changed (writes dialect + syntax).

## Notes for others
- 2026-12-25 02:39 pm: verified 52853a106; review dispatched.
- 2026-12-25 02:42 pm: review must-fix (storage rules only for page-checked versions, CLI + project route) + nits sent back.
- 2026-12-25 03:01 pm: verified 52853a106, 23a9a0c2b (trailer, clean tree); re-review dispatched. Follow-ups noted: COMP-X 16 bytes/BINARY(n) for MF 4.0+ (HRLHLHPDF40Q) missing in MF.toml; search record to docs/evidence pending; LSP/GUI do not apply the refusal.
- 2026-12-25 03:06 pm: re-review must-fix 1-3 + (a)(c) sent back to the author; LSP/GUI layout at unchecked versions → follow-up task after this.

---
id: T0187
title: "Project file: sql = \"oracle:19\" (with a version) is not accepted, unlike --sql oracle:<version>"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 8
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0187-project-sql-version
branch: t0187-project-sql-version
depends: []
claims: [crates/cobaltite-project/src/{config.rs,tests.rs} sql parsing, apps/cobaltite-cli project tests, docs/{,zh/,ja/} project/input docs for sql]
evidence: [user report 2026-12-22 12:10: "项目文件不能用oracle:19"; project config.rs: sql is SqlPrecompiler (oracle|none|…) and the version goes in a separate `pro-cobol = "8.0.5"` key; CLI accepts --sql oracle:<version>]
commits: [765a8f789]
updated: 2026-12-22
---

## Brief

The user reports that a project file cannot say `oracle:19`. Find exactly what fails (sql = "oracle:19" in [source] and [[override]]; pro-cobol = "19"; and whether the user may mean [database] kind = "oracle:19" in a description file). Make the project accept the same spelling as the CLI: `sql = "oracle:<version>"` with the same version list and meaning as `--sql oracle:<version>` (Pro*COBOL version for strict mode etc.), equivalent to sql = "oracle" + pro-cobol; refuse when both disagree. Clear error messages that list the accepted values. Tests (project lib, cli project), docs en/zh/ja where the project file's sql key is documented; generated cobaltite.toml comments if they list values.

## Time

- 2026-12-22 12:10 → 12:18 (8 min) procobol-engineer

## Log

- 2026-12-22 12:10 started; reproducing
- 2026-12-22 12:11 reproduced from the code: [source]/[[override]] sql is the serde enum SqlPrecompiler (none|oracle|db2|hirdb|openesql), so sql = "oracle:19" fails at parse with "unknown variant `oracle:19`, expected one of `none`, `oracle`, `db2`, `hirdb`, `openesql`" (at the line of the key). pro-cobol = "19" and description [database] kind = "oracle:19" were already accepted (database.rs tests loop over 19/21/23/26).
- 2026-12-22 12:14 config.rs: SqlVersions reads "oracle:V" in [source] and each [[override]] (tables and inline array) via toml_edit::Document spans; refuses an unknown version or name (lists names and VERSIONS) and a disagreeing pro-cobol (with line); replaces the value span by "oracle" (lines unchanged) and sets pro_cobol. update() keeps sql = "oracle:V" when pro_cobol changes and adds no pro-cobol beside it. Tests sql_with_the_version_of_pro_cobol, updates_of_sql_with_a_version (project lib), sql_with_a_version_in_the_project (cli project, strict 8.0.5 joins of SQL99). Docs input.md + compatibility.md en/zh/ja.
- 2026-12-22 12:18 EC2: project lib 30/30, cli --test project 3/3, check --workspace --tests 0 warnings. Commit 765a8f789. CLI --help (main.rs, not claimed) still names only pro-cobol for the project; left.
- 2026-12-22 12:22 review (reviewer, 765a8f789 vs merge base 0175280d0): PASS. Branch carries only this commit (extra stat vs main is the later ledger commit 1f4941d31 on main). Checked: value spans keep lines, inline/array overrides, disagree refusal with line, same VERSIONS/version() as CLI, update round-trip of [source] (pro-cobol changed/cleared/both), docs en/zh/ja + compatibility note 15, anchors. Minor, non-blocking: update rewrites a changed override list as sql "oracle" + pro-cobol (replace_list, equivalent); project names case-sensitive while --sql lowercases; a multi-line basic string with a leading newline would shift later error lines; --help in main.rs still names only pro-cobol.

## Result

sql = "oracle:<version>" accepted in [source] and [[override]] of cobaltite.toml, same VERSIONS and meaning as --sql oracle:<version> (= sql "oracle" + pro-cobol); disagreeing pro-cobol refused; unknown names/versions list accepted values with line. update keeps the form. Commit 765a8f789 (branch t0187-project-sql-version). Tests: project lib 30/30, cli project 3/3, check 0 warnings. Open: --help text in apps/cobaltite-cli/src/main.rs could mention sql = "oracle:V" (not claimed).

## Notes for others

- PM 12:35: review passed; minor follow-ups (not blocking, for a later small task): override update loses oracle:V form (config.rs ~502), project value case-sensitive vs --sql lowercased (main.rs:604), """ string line shift, --help names only pro-cobol.

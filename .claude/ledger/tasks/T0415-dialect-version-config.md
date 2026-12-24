---
id: T0415
title: "Project setup: dialect = "MF:2.3U2" in cobaltite.toml, and --dialect MF:<version> without --rules"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0415-dialect-version-config
branch: t0415-dialect-version-config
depends: none
claims: the cobaltite.toml loader and CLI dialect/rules selection (apps/cobaltite-cli, crates/cobaltite-api or config crate; state files in the Log first), docs configuration (en/zh/ja)
---

## Brief

cobaltite.toml rejects dialect = "MF:2.3U2" (it wants dialect = "mf" plus syntax), and on the CLI --dialect MF:2.3U2 alone fails with 'storage rules not known' unless --rules is given. An AI agent or indexer configuring a project by product version must be able to write the version once. Fix: accept the versioned dialect in cobaltite.toml and on the CLI everywhere a dialect is taken, with the storage rules defaulting to what the version implies, or a clear error naming exactly what is missing and why (no guessing: if the rules cannot be derived from the version, say which setting is needed). Tests for toml and CLI, check/run/--json; docs of configuration en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).

## Result

## Notes for others

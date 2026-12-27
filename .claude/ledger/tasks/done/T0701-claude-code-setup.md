---
id: T0701
title: Improve the repo's Claude Code setup (agents, rules, skills, hooks) by the Claude Code docs
state: merged
priority: high
owner: pm
size: M
estimate_h: 1.0
actual_min: 6
progress: 100
depends: []
claims: [.claude/agents, .claude/rules, .claude/skills, .claude/hooks, .claude/settings.json, AGENTS.md]
---

## Brief

User, 2026-12-26: improve the Claude Code design of this repo by https://github.com/thevibeworks/claude-code-docs (a mirror of the Claude Code docs; commit c126373 read). Less loaded in every session, no duplicated or contradicting text, procedures as skills, rules without exceptions enforced.

## Time

- 2026-12-26 17:30 → 2026-12-26 17:36 pm (6 min)

## Log

- 2026-12-26 17:30 pm: created.

## Result

- Five skills: task-work, ec2, evidence-search (specialists, preloaded), ec2-round, progress (PM). Agent files keep only what is their own.
- Contradictions removed: agents were told both to stop the box and never to; "terminated" vs stopped; reading the deleted docs/todo.md; NIST per grammar task vs only in the batch.
- Hook hooks/guard.mjs with 4 tests (node --test .claude/hooks/guard.test.mjs), live check: local cargo refused. Deny rules for the private folder.
- Not done on purpose: rules by path (paths:) do not load for sibling worktrees (memory.md, "Path-specific rules"), where all our agents work; no CLAUDE.md, because it would switch off AGENTS.md.
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.

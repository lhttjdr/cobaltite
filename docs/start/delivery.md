# R&D and delivery system

This page shows who runs on which machine in Cobaltite's development and delivery system, and compares it with a human team's system.

Related: [architecture](architecture.md) · [README](../../README.md) · [all docs](../README.md)

## The AI agent team

The AI team runs on three places: a shared development machine, an EC2 Spot pool and GitHub; the user's computer only reaches it through the remote session.

![AI agent team: who runs on which machine](delivery-ai.svg)

Who runs on which machine in the AI team; blue text names the counterpart in a human team. [delivery-ai.svg](delivery-ai.svg)

## The machines and services

The team's work runs on one shared development machine (a fixed EC2 instance); Spot machines exist only while a test batch runs.

- **Development machine**: a fixed Amazon EC2 m7i.xlarge instance (host `dev`), 4 cores; the user `demo` has a memory cap of 12.5 GB. It holds the main checkout and one worktree per task.
- **Local work only**: editing, reading, the `docs` and `rules` tests and a `cargo check` of one crate with two jobs run here; one build of the whole program takes 9 minutes on this machine.
- **Memory cap**: a build killed with exit 137 hit the 12.5 GB cap; it is never retried on the development machine and moves to the pool.
- **PM service**: `pm-server` runs as a systemd user unit on `127.0.0.1:8766` only. Its SQLite database `~/.cobaltite/pm/pm.db` is the source of truth for tasks, workflow states and checks, reviews, sprints, deliveries, team, estimates, cost, test machines, chat, knowledge pages and public-surface notices.
- **Ledger files**: `.claude/ledger/` in the main checkout is an export of the PM database; the copy inside a worktree is ignored. Self-check tables and logs live in `.claude/ledger/selfcheck/` in the main checkout, not in each worktree.
- **PM skills**: the two Daily Scrums (13:35 and 20:35, mandatory) and the KPT retrospective are PM skills, not screens of the service; their reports go to files under `.claude/ledger/sprints/` and, when possible, to knowledge pages.
- **Board web**: the page is built by `tools/pm/web/dev/release.sh` and served on `127.0.0.1:8774`; it forwards `/api` to the PM service and shows its data. Both ports are loopback only and are reached from the user's computer through the VS Code remote session and port forwarding.
- **Agents**: agents are subagents of one Claude Code session process on the development machine, dispatched per task from the members on the roster; only a few run at once. The merge-tester is such an agent on the development machine; the full merge test runs on a pool machine.
- **EC2 Spot pool**: in `ap-northeast-1` (Tokyo); machines have 8, 16 or 32 cores, at most 7 run at once, each for up to 3 hours, with a daily limit of 45 USD. A daily stop line sits at 40 USD: at 40 USD or more no new machine starts, the 5 USD below the 45 USD hard stop stays for machines already running, running machines finish and go idle, and the development machine carries only small targeted checks. The PM starts and ends them with `pool.sh`; worktrees go over ssh with `pool-run.sh`; sccache uses S3.
- **Pool work**: full tests, the full golden suite, NIST, `three_ways`, and Oracle and MQ tests.
- **Oracle and MQ**: they run in Docker containers on pool machines (`gvenzl/oracle-free` and `cobaltite-mq`); they never run on the development machine. In the full merge test, Oracle data is loaded from prepared files in memory first and the container is the fallback.
- **GitHub**: the remote repository is the source of truth for `main`. Branches are cut from `main`; batches are merged, fast-forwarded to `main` after the full merge test, and pushed. There is no pull-request step, and a red state is never pushed.

## A human team for comparison

The human team is a typical reference model, not a measurement of a company; only its locations and tools are shown.

![A human team: who runs on which machine (reference model)](delivery-human.svg)

A human team by physical location; blue text names the counterpart in the AI team. [delivery-human.svg](delivery-human.svg)

- **Office**: each person has a PC (typically 8–16 cores with a warm build cache) and a git working copy with a branch; heavy work goes to CI.
- **Company cloud services**: Jira for tasks, boards and sprints; Slack for messages; Confluence for the wiki and design documents.
- **GitHub**: per-person branches, pull-request review, `main` protection, release notes and tags.
- **Machine room**: a company CI server runs the full build, matrix and integration tests, triggered by a pull request or a merge; dedicated hosts or containers run Oracle and MQ.
- **Team**: N people in roles such as developer, designer, reviewer, QA, release manager, PM and coach; colleagues review each other, QA runs regression tests, and the release manager packages and tags a release.

## Side by side

The two systems in the same drawing style: left the human reference model, right the AI team; the footer gives the correspondence of each location.

![Human team and AI agent team side by side](delivery-compare.svg)

Human team and AI team side by side. [delivery-compare.svg](delivery-compare.svg)

## What is the same

- Branches plus `main` as the shared line.
- Reviews and checks before a change reaches `main`.
- Full tests before `main` moves.
- Manuals as the evidence for every claim.
- A red state is never pushed.

## What is different

- **Computing**: N PCs in an office ↔ one shared 4-core development machine plus an on-demand Spot pool.
- **Team members**: people on their own PCs ↔ subagents of one Claude Code session on the development machine.
- **Work copies**: a git working copy on each PC ↔ one worktree per task from one repository on the development machine.
- **Collaboration and knowledge**: Jira, Slack and Confluence ↔ one PM service on `127.0.0.1:8766` and files in the repository and main checkout.
- **CI and databases**: a company CI server and database test hosts ↔ Spot machines with Docker containers for Oracle and MQ.
- **Merge**: pull requests with `main` protection ↔ batch merges with a merge test on a pool machine, fast-forward to `main` and a push.
- **Cost**: mostly people's time ↔ machine cost with a daily limit of 45 USD and a stop line at 40 USD for new machines.

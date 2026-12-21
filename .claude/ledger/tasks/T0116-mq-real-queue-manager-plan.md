---
id: T0116
title: "MQ: licence of IBM MQ Advanced for Developers in a container on EC2, and the setup plan (mode \"ibm-mq\")"
owner: manual-researcher
state: running
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0116-mq-licence-plan
branch: t0116-mq-licence-plan
depends: []
claims: [docs/{,zh/,ja/}evidence.md (new section only), a new plan doc or section in docs/{,zh/,ja/}communication.md]
  - docs/{,zh/,ja/}evidence.md: a section of your own
evidence: []
commits: []
updated: 2026-12-22 01:03
---

## Brief

User-approved (relayed): the MQ interpreter is checked against a real IBM MQ queue manager (mode "ibm-mq"), e.g. IBM MQ Advanced for Developers in a container on EC2, as with Oracle Free. Verify its licence terms first (may it run on our EC2 build box for tests?), and write the setup plan (image, ports, how tests reach it, like tools/oracle-test.sh). A modern broker (RabbitMQ, Kafka, Artemis) is only a possible transport later, never the source of MQ semantics. No EC2. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:03 pm: dispatched; worktree from main 86b95394a. 

## Result

## Notes for others

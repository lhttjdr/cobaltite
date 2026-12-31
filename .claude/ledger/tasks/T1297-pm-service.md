---
id: T1297
title: PM service like Jira: screens and API (tools/pm)
short: 任务管理服务：画面和 API
state: doing
priority: high
size: L
estimate_h: 40
owner: general-purpose (design)
worktree: /home/demo/Workspaces/koopa-rs-t1297
branch: t1297-pm-service
depends: []
claims: []
progress: 0
---

## Brief

User 2026-12-31: a service like Jira for the PM to manage tasks, with screens and an API; it holds more than Jira (gates, agents, estimates, delivery). Decided: tools/pm, its own Cargo workspace outside the main one; server actix-web + SQLite; screens TypeScript with React and existing components; used on this machine by the user and the agents, no login. Design first: tools/pm/DESIGN.md. Estimate is a raw guess until the design has cut it.

## Log

## Time

## Result

## Notes for others

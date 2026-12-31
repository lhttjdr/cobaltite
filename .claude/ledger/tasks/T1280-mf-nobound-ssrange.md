---
id: T1280
title: "NOBOUND before SSRANGE: up to 6.0 NOBOUND stays in effect, from 7.0 error 153"
short: "Micro Focus：NOBOUND 后写 SSRANGE，6.0 及以前应照常运行"
state: doing
priority: high
size: S
estimate_h: 1.5
depends: []
claims: []
progress: 0
updated: 2026-12-30 20:21
---

## Brief

RC 21240 and the release notes of 7.0 (00491644, 69551): studies/points-web/directives.md:75. Ours stops at VC-6.0 too, so a program which runs there stops.

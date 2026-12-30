---
id: T1253
title: "GnuCOBOL: PIC X(n) COMP-5 is a number (cobc adds the pair of CORRESPONDING); we skip it"
short: "GnuCOBOL：PIC X(n) COMP-5 按数字处理"
state: running
priority: medium
size: S
estimate_h: 1.5
depends: [T1143]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 17:00
---

## Brief

From the code review of T1143. Ask every statement that takes a number, not only CORRESPONDING; values from cobc 3.2.

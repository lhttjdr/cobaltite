---
id: T1197
title: "Micro Focus screens: keys of ACCEPT after the Adis key table (Up, Down, BackTab, Home, End, Undo, Right)"
short: "Micro Focus 屏幕：按键后输入落到别处"
state: running
priority: high
size: M
estimate_h: 3
depends: []
claims: []
progress: 25
batch: 302
updated: 2026-12-30 13:48
---

## Brief

Slice 1 of studies/T0900.md (A1 to A7), pages and places there. Two tests of today pin the wrong BackTab. The study is done.

## Log

- 2026-12-30 13:48 Design handed over: 7ad1d95c6 in t1197-screen-keys (design/screens.md, design/cases/screens.tsv, SCR-001 to 169). 138 programs run on the binary of 12:41: 58 right, 71 wrong, 9 open. Study corrected: one Home goes to the first field at once (function 7: picture uiadcf14.gif of SE 4.0 SP2, GUID-405EF5D3 of ED 7.0). New points USC053 (place behind a text with PROMPT) and USC054 (place after Undo). Progress: study and design of four loops. Logs: selfcheck/T1197-logs.

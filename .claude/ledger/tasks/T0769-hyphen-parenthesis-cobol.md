---
id: T0769
title: COBOL - A-(B + 1) without a colon before it is refused with "A- is not defined"
state: running
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0766]
claims: [separation.rs and what splits words after COPY and REPLACE]
commits: []
---

## Brief

Valid in every dialect: `X(A-(B + 1):1)`, `X(1:A-(B))`, COMPUTE with `A-(B)`. A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68); cobc 3.2 takes them. Placeholders of COPY REPLACING and REPLACE, such as `A-(TAG)-X`, must still be matched: once replacing is done (or there is none), no placeholder is left, so the hyphen can be the minus there. Tests in run, Java and semantics, with and without COPY REPLACING, free and fixed format, continuation lines; golden full and NIST samples in the round.

## Time

## Log

- 2026-12-26 21:03 pm: created from the review of T0766.

## Result

## Notes for others

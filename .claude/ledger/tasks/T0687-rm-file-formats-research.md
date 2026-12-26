---
id: T0687
title: Micro Focus - file formats of RM/COBOL (FILETYPE"21", IDXFORMAT"21"), research
state: running
priority: high
owner: manual-researcher
size: M
estimate_h: 0.6
actual_min: 0
progress: 50
depends: []
started: 2026-12-26 17:00
updated: 2026-12-26 17:15
---

## Brief

The user asked on 2026-12-26 for this research: the docs say no manual describes the files that DIALECT"RM" reads and writes (FILETYPE"21"), so T0598 would have to refuse them. Find the byte layout of RM/COBOL sequential, line sequential, relative and indexed files in the RM/COBOL manuals of all versions, the Micro Focus and Rocket pages, knowledge bases, and open tools or descriptions by others. Record the evidence class and the licence of each source.

## Time

- 2026-12-26 17:00 → (open) manual-researcher

## Log

- 2026-12-26 17:00 pm: created on the user's request; dispatched.
- 2026-12-26 17:15 manual-researcher: found: the RM guide describes fixed sequential, line sequential, sizes of variable and relative overhead (pp. 248-254) and the arithmetic of indexed blocks (pp. 258-263); MF pages: File Handler keeps sequential and relative unless INTEROP=RM (GUID-8F9ACEE9, GUID-D5474B13), so only indexed files are RM format by default; wotsit.org RM-COBOL.txt (S. Williamson, 1996) gives the block layout, it agrees with the arithmetic of the manual. rm-decode (Delphi) is GPL-2: only its licence and readme read. Progress 50 (steps of the brief).

## Result

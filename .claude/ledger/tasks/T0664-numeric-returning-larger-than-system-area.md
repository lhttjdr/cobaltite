---
id: T0664
title: Micro Focus - numeric RETURNING items larger than the system area are accepted despite HRLHLHDPF602
state: planned
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.3
depends: [T0661]
---

## Brief

UCA022 (undefined) covers nonnumeric items larger than the system area; numeric ones (for example PIC 9(18) DISPLAY) are still accepted. Extend the point to them, at the same places; check first how large the area is per version (HRLHLHPDF804, HRLHLHDPF602) and that no usual numeric item is hit wrongly.

## Log

- 2026-12-26 11:46 pm: created from the review of T0661.

---
id: T0929
title: Micro Focus - PERFORM-TYPE: the end of a section by release (2.1 to 4.0 against 5.0 and later), and the types without a row
short: MF PERFORM-TYPE 节末尾规则
state: planned
priority: high
owner: runtime-engineer
worktree:
branch:
depends: [T0927]
claims: []
size: S
estimate_h: 3
progress: 0
---

## Brief
"Review 1" of T0899, point 10. For OSVS and those like it the end of a section is "the same point" as the end of its last paragraph in Server Express 4.0 and in ED / VC 2.1 to 4.0, and "a separate point" in Server Express 4.0 SP2 and ED / VC 5.0 to 11.0. We take it as separate everywhere: `perform_type_ends_of_sections_hrcdrhcdir53` (micro_focus_dialects.rs:305) has VC 2.1, 3.0 and 4.0 so, against their Japanese pages. Read the pages of every edition again (a translation may be at fault), then the rule by release; rows for OS390, VSC2 and a third PERFORM with the same end; Java refuses every type but MF.

## Cases

## Time

## Log

## Result

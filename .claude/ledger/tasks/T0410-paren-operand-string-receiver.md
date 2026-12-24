---
id: T0410
title: "Parenthesized non-numeric operand and STRING INTO non-alphanumeric: page-citing refusals, registered points, dialect rule for STRING"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 10
started: 2026-12-25 02:06
state: running
updated: 2026-12-25 02:30
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0410-paren-string
branch: t0410-paren-string
depends: T0407 (condition positions in the same reader), batch 242 (Unspecified.java)
claims: crates/cobaltite-ir/src/strings.rs (~515), the relation-condition operand check, crates/cobaltite-rules/unspecified/*.toml, generated Unspecified.java, docs (evidence README, unspecified-behaviour, semantic rules) en/zh/ja
---

## Brief

From T0406 (tasks/T0406-mf-paren-operand-string-numeric.md, Result with page IDs and test list (1)a–c, (2)a–e):
1. `IF (A OF T1) NOT = (B OF T2)` with alphanumeric operands: MF (ED 2.1–2.3U2 HRLHLHPDF60A / ja HRLHLHDPF608, HRLHLPDF603; VC 12.0) and ISO 1985/2002 make a parenthesized operand an arithmetic expression, which must be numeric; only a parenthesized nonnumeric literal is allowed (OSVS/VSC2). Keep the refusal but make the message say this with the pages, and register "a program that breaks this syntax rule: what the compiler does is not stated" as an unspecified point (default refuse; unguaranteed: compare as if the parentheses were absent, with WARN; measured: GnuCOBOL for GC dialects only).
2. STRING INTO a non-alphanumeric item (PIC 9 display): MF NE 3.0–VC 12.0 (ED 2.3 ja HRLHLHPDFC07 rule 3) require an elementary alphanumeric item → for MF the same treatment as 1 (page-citing message + registered point; unguaranteed: move as alphanumeric to alphanumeric). For ISO 1985/2002, IBM Enterprise COBOL 4.2 and GC dialects the refusal at strings.rs:515-517 is a defect: accept DISPLAY/national receivers that are not edited, JUSTIFIED or reference-modified, characters moved as alphanumeric (GnuCOBOL 3.2 measured: "12" "34" INTO 9(010) VALUE 0 → 1234000000).
Tests per T0406 Result, each naming the page; every refusal reached by a program at default and non-default level. Docs en/zh/ja, compatibility rows, search record into docs/evidence/README.md.

## Time
- 2026-12-25 02:06 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0406 Result; starts after T0407 and batch 242.
- 2026-12-25 02:06 runtime-engineer: started; read brief, T0406 Result.
- 2026-12-25 02:30 runtime-engineer: PM note: MF point registration held until T0412 reports; doing STRING receiver rule (ISO/IBM/GC), T0407-review items, page-citing messages. cobc 3.2 measured (all -std): STRING "12" "34" INTO 9(10) VALUE 0 -> 1234000000; S9(4) VALUE -1 <- "12" -> bytes 120J; cobc also accepts Z(5)9, JUSTIFIED and COMP receivers and writes raw bytes (left-justified, binary 0x3132) -> kept refused (ISO VI-131 rule 4), noted as open.

## Result

## Notes for others
- 2026-12-25 02:06 pm: dispatched from t0407 tip 3b9568633 (T0407 ready-to-merge). Added from T0407 review nit 2: errors in EVALUATE WHEN objects told at the start of the object, unsupported(self.node) at the condition start, and an EVALUATE-abbreviated subject losing its DBCS flag (`subject.map(|s| (s, false))` in conditions.rs) — fix with tests.

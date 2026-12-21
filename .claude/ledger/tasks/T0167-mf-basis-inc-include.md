---
id: T0167
title: "MF: BASIS/DELETE/INSERT under PREPROCESS(BASIS), -INC under LIBRARIAN, ++INCLUDE under PANVALET (the 70 real gaps of T0036)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 5
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0167-mf-basis-inc-include
branch: t0167-mf-basis-inc-include
depends: [T0165]
claims: [crates/cobaltite-grammars (preprocessing of BASIS, -INC, ++INCLUDE), crates/cobaltite-parser/tests/diagrams.rs MF_COVERAGE, docs/{,zh/,ja/}compatibility.md note 7, docs/todo.md]
evidence: [tasks/T0036-mf-syntax-coverage-cells.md Result: 70 known lines refused even with the directive set; 14 sentences in 3.0 and 5.0-12.0]
commits: []
updated: 2026-12-22
---

## Brief

T0036 found that the grammar refuses BASIS/DELETE/INSERT with PREPROCESS(BASIS), -INC with LIBRARIAN and ++INCLUDE with PANVALET, although the MF manuals give them under those directives. Implement them per the MF pages (research first if what they do is unclear: source replacement semantics), update MF_COVERAGE, note 7 (en/zh/ja; Syntax ✔ where gaps reach 0) and todo.md. Golden full + semantics/interp at merge (grammar change).

## Time

- 2026-12-22 04:47 → (open) grammar-engineer

## Log

- 2026-12-22 pm: created from T0036 Open
- 2026-12-22 04:55 grammar-engineer: read pages. BASIS/DELETE/INSERT HRLHLHCOMP0C-0F (ED 2.1 en; VC 12.0 VXx5lDb2L5_aJr7hhpO9UQ names PREPROCESS(BASIS)); -INC HRLHLHCOMP0H (LIBRARIAN), ++INCLUDE HRLHLHCOMP0I (PANVALET); directives LIBRARIAN HRCDRHCDIR8W, PANVALET HRCDRHCDIR93 (level 1 ignore, 2 process), TRUNCINC HRCDRHCDIRCC (default 10), INC-FORMAT GUID-EDF17D22, PANVALET-INCLUDES-IN-COMMENTS GUID-5E14B067 (VC 11.0 ja). Plan: (1) directive terms BASIS/LIBRARIAN/PANVALET in dialects.rs + marks in Directives.kg (syntax taken with directive); (2) -INC/++INCLUDE included like COPY in cobaltite-parser preprocessing/copy_include.rs, rules lift refusal of LIBRARIAN/PANVALET; (3) BASIS edit mechanism: decide after (2). Claims extended to cobaltite-parser/src/preprocessing, cobaltite-rules/src/options.rs (no active task claims them). Size M→L: remaining ~4 h.

## Result

## Notes for others

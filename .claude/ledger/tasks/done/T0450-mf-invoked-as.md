---
id: T0450
title: "MF: INVOKED AS in a call prototype - find a manual page (accepted today because programs have it)"
owner: manual-researcher
priority: medium
size: S
estimate_h: 1.0
actual_min: 21
progress: 100
started: 2026-12-25 08:08
updated: 2026-12-25 08:29
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0450-mf-invoked-as
branch: t0450-mf-invoked-as
depends: []
commits: [d35ae2113]
finished: 2026-12-25 08:29
claims: [docs/evidence/README.md (own section)]
---

## Brief

From docs/todo.md (section Syntax of Micro Focus). Research only; if nothing settles it, the conclusion says whether it stays accepted (with what reason) or becomes refused/unspecified.

## Time

- 2026-12-25 08:08 → 08:29 manual-researcher (21 min)

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).
- 2026-12-25 08:08 manual-researcher: started; reading todo and reference/.
- 2026-12-25 08:17 manual-researcher: reference/: INVOKED AS defined only for method interface definitions in an external class (HRLHLHOOXT08 ED 2.1-12.0; lrooxt OC 4.1; SE 2.0 oprbvo ch.13), <SELF> required; PD header format 2 (HRLHLHPDF604IMG/HRLHLHDPF602) has no INVOKED; nothing for program prototypes. progress 40 (reference done; web next).
- 2026-12-25 08:29 manual-researcher: web: amc manuals.asp + 50 PDFs, typewritten.org, Wayback CDX (offline/none), WebSearch x4, Yahoo! JAPAN x12, Bing; Google/DDG captcha. DSLANG.CPY (kello) needs 'MFOO EARLY-RELEASE'. Evidence section en/zh/ja committed d35ae2113. progress 100 (brief steps done).

## Result

Commit d35ae2113 (branch t0450-mf-invoked-as): docs/{,zh/,ja/}evidence/README.md, section "Micro Focus: INVOKED AS in a call prototype (T0450)". No code; no tests run (research only; docs/evidence is outside manual_pages).

Conclusion: no MF manual, at any level, defines INVOKED in a call prototype (PROGRAM-ID ... IS EXTERNAL).
- HRLHLHOOXT08 (ED 2.1 en, ED 2.1-11.0 ja; diagrams HRLHLHOOXT08IMG/09IMG 2.1-12.0; lrooxt OC 4.1, NE 3.0-4.0, SE 1.0/2.0): "A method interface definition must be nested within an external class."; "<OBJECT>, <SELF> and <THIS> ... One of them must be present once and only once in each verb-signature."
- oprbvo (SE 2.0, SE 4.0 SP2, ch. 13 Requirements-based Vocabulary): "Each vocabulary is defined by an external class"; examples are methods only.
- HRLHLHDPF602 / HRLHLHPDF604IMG (2.1-12.0): the format 2 header "can only be used in ... a call prototype" and has no INVOKED.
- COBOL 3.2 LRM (Issue 14 April 1994, HP reprint language-reference-81/82): INVOKED = "MFER Word reserved as part of Early Release syntax"; changes.1 of 3.2: reserved by MFOO.
- EARLY-RELEASE (cyadir OC 4.1, SE 1.0-2.0.11 SP1): "Enables support for Early User Syntax", default NOEARLY-RELEASE; Cobaltite already refuses it (option-effects.md: no page says which syntax it adds).
- DSLANG.CPY (1994, kello corpus): "This is an Early Release feature"; "Compile your program including the directives 'MFOO EARLY-RELEASE'"; its prototypes have no <SELF>.

Recommendation for the PM: the manuals support a refused unspecified point (a program prototype breaks two HRLHLHOOXT08 rules; the form sits behind EARLY-RELEASE, already refused). If parsing kello (1414 programs) must keep working: accept only under the `unguaranteed` policy with a warning naming HRLHLHOOXT08. No `measured` source exists (GnuCOBOL has no INVOKED).

Tests to pin, whichever is chosen: (1) INVOKED in a PROGRAM-ID IS EXTERNAL prototype gives the refusal or warning at its place, naming HRLHLHOOXT08 and HRLHLHPDF604IMG, at the default and a non-default level; (2) a method interface verb-signature without <SELF>/<OBJECT>/<THIS>, or with two, is reported (HRLHLHOOXT08 syntax rule). The existing `defined_statements` test in crates/cobaltite-parser/tests/issues.rs changes with (1). The todo.md entry (Syntax of Micro Focus) moves out once the PM decides.

## Notes for others
- 2026-12-25 08:30 pm: d35ae2113 verified. Decision by the user policy of 2026-12-24 (no manual settles it): registered unspecified point, default refuse, unguaranteed accepts with a warning naming HRLHLHOOXT08; no measured source. Implementation T0476 builds on this branch; reviewed together.
- 2026-12-25 10:14 pm: 94265f990 checked by PM (only the asked test + option-effects/json.md en/zh/ja lines); ready-to-merge (T0450 merges through t0476-invoked-as-point).
- 2026-12-25 10:24 pm: merged in batch 253 (main 723de19b3).

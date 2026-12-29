---
id: T1110
title: MF: web search for UFI057 and UFI058 (sparse keys) before they stay registered points
short: 稀疏键两点：联网查证
state: merged
priority: high
size: S
estimate_h: 1
owner: manual-researcher
worktree:
branch:
depends: [T0990]
claims: []
progress: 100
batch: 295
---

## Brief

UFI057 and UFI058 were registered without the web search which the evidence rule asks for (docs.rocketsoftware.com, community pages, vendor examples). Question and places searched so far: docs/evidence/micro-focus.md#mf-sparse-keys.

## Log

## Time

## Result

## Notes for others
- 2026-12-29 researcher: **both points stay registered**; the web adds no answer. Two parts are narrower than their texts say, and UFI058 has a page that speaks against its `unguaranteed` value.
  - **UFI057, the value.** One character repeated over the whole key is settled for every release: "If the entire key contains this character ... the key will be suppressed" (system-reference-1-31 of COBOL for UNIX 5.0, offset 6; tfx1742953306603 of Visual COBOL 12.0, the same field in a current release; the data file editor of Server Express 4.0 SP2, utdfed, has one "Sparse character"). fhmntg of Object COBOL 4.1 allows any byte, also by its hex value, x"00" too. BKFHFHORGSS012 (Enterprise Developer 7.0), pwv1742952582109 (Visual COBOL 12.0) and the page of Enterprise Developer 9.0 below write "use SUPPRESS WHEN ALL". Not told, as before: a literal of several characters, a numeric literal, national or DBCS keys. By inference such a value has no place in the key definition.
  - **UFI058, whether such a key is sparse.** The two sentences are of different releases: "Only alternate keys that allow duplicates can be sparse" (fhmisc of Object COBOL 4.1 and Server Express 1.0, 2.0 and 4.0 SP2; the last one in its folder `classic`) and "Only alternate keys can be sparse" (fhorgs of Net Express 3.0 and 3.1 and Server Express 1.0 and 2.0; BKFHFHORGSS012; pwv1742952582109; Enterprise Developer 9.0). Server Express 1.0 and 2.0 have both, so the shorter one is no proof that the condition was dropped. For Object COBOL 4.1 the condition stands alone: SUPPRESS without DUPLICATES can be refused there by the page.
  - **UFI058, whether two suppressed values are duplicates.** The language reference: "If the DUPLICATES phrase is not specified, the value of the associated record key must not be duplicated among any of the records in the file" (rdi1742952335634 of Visual COBOL 12.0; HRLHLHPDF209; lhpdf20c of Server Express 5.1 ja). It speaks of the records, not of the index, and has no exception for SUPPRESS, though the paragraph on SUPPRESS stands next to it. This speaks for status 22 and against "no-entry", which rests on the storage only. Name it in `why`, or take the value out.
  - **Examples:** all of the vendor have DUPLICATES and `all "A"`; those of the rebuild utility (fhrebu, fhmntg) have `d` and `s` together ("an alternate, sparse key allowing duplicates").
  - **Searched, no result** (WebSearch/WebFetch, no browser; English, Japanese): SUPPRESS WHEN, sparse key, without duplicates, status 22, COBCH1751, スパースキー, 副レコードキー. New since the first search: the Rocket pages can be read at docs-be.rocketsoftware.com, https://docs-be.rocketsoftware.com/bundle/entdevelopervs_ug_90/page/vki1743705374290.html (Sparse Keys, Enterprise Developer 9.0; the same text as BKFHFHORGSS012), mpy1743705374222.html (Duplicate Keys) and mpk1743705880163.html (Organization of Indexed Files, nothing on sparse keys). No post in the Rocket community, tek-tips or Stack Overflow. www.microfocus.com answers 403, and the Microsoft COBOL helps have nothing.
  - To correct with this: docs/evidence/micro-focus.md#mf-sparse-keys (the last two bullets) and the `searched` texts of UFI057 and UFI058 in files.toml. The worktree koopa-rs-t0990-sparse-keys was not touched.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.

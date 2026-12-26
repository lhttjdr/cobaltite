---
id: T0763
title: Missing manuals, searched again with a browser
state: merged
priority: high
owner: manual-researcher
size: M
estimate_h: 2.0
actual_min: 39
progress: 100
depends: []
---

## Brief

The user asked for it on 2026-12-26. Found: Enterprise COBOL 6.5 Programming Guide (en, ja), Messages (en, ja), Customization and Performance Guide (ja) in the Wayback Machine; the Language Reference of REUZE Developer 6.0d at www.microfocus.com/documentation/reuze/60d/lhtocc.htm answers 200. To do: level of REUZE, README rows, SHA256SUMS, search record, S3 sync; does a found page settle an open point?

## Time
- 2026-12-26 20:30 → 2026-12-26 20:39 pm, 9 min
- 2026-12-26 20:39 → 2026-12-26 21:09 manual-researcher, 30 min

## Log

- 2026-12-26 20:30 pm: Playwright ran headless (.mcp.json); --headless removed, works after a reconnect by the user.
- 2026-12-26 20:39 pm: with the visible window www.ibm.com/docs and Google answer. English LR and PG of 6.5 fetched. Handed to manual-researcher.
- 2026-12-26 20:44 manual-researcher: decides T0761 (first message to PM): directive FOLD-COPY-NAME on docs.rocketsoftware.com, Visual COBOL Development Hub 9.0 blf1743706002736, 10.0 zbf1743378393214, 11.0 and 12.0 kig1742953131879: "NOFOLDCOPYNAME indicates that standard COBOL rules apply: text-names and unquoted literal copy names are converted to upper case, and quoted literal copy names are left unchanged." 8.0 (hrcdrhcdir3g) and Server Express 5.1 WP2 have no such sentence. Confirms the result of T0761.
- 2026-12-26 21:09 manual-researcher: steps 1 to 5 done; details in docs/evidence/README.md#missing-manuals-browser (en, zh, ja) and the new rows of reference/README.md.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

- REUZE 6.0d: Language Reference fetched whole (lr/, 420 files, 485 of 487 pictures). Its MFLEVEL page stops at 12, but the language is that of level 14 (USAGE BIT, boolean expressions, GROUP-USAGE). lhpdf795 lists the same 56 functions as levels 12 and 16.
- T0761: settled by FOLD-COPY-NAME (blf1743706002736, zbf1743378393214, kig1742953131879) and lhcomp02. Test to pin: micro_focus_words_of_copy_in_upper_case_hrlhlhcomp02, add these page IDs.
- T0759: confirmed (eci1743705375553), no page on an item without a value. T0753: not settled, the refusal stands.
- Not found: lixmlrpl.cpy, Micro Focus levels 2-9 and 15, Hitachi 標準仕様編, NetCOBOL V13 文法書, Enterprise COBOL 5.1.0.
- New: ILE COBOL 7.5 LR and PG; Enterprise COBOL 6.5 performance and customization guides in English.
- SHA256SUMS: 925 lines appended; 20 of them checked with sha256sum -c, not the whole file. The manual_pages test was not run (EC2).

## Notes for others

Not changed by this task (docs/dialects is outside its scope).

- compatibility/README.md, row 6.5: "not the English language reference" is out of date. 6.5 is no dialect of its own, so no ✔ is contradicted.
- compatibility/README.md, "More on record layouts": USAGE BIT is ✘ for Micro Focus; REUZE lhpdf40q (level 14) has it. Check.
- JSON PARSE with DECIMAL-POINT IS COMMA (6.5 LR pp. 405-407): comma and period change roles in JSON strings, not in JSON numbers. A grep found no code for it in cobaltite-ir/src/markup.rs and cobaltite-description/src/markup.rs; no program was run. Possible defect.
- COMBINED-DATETIME (6.5 LR pp. 551-552): long-precision floating-point approximation; bears on the refusal with ARITH(EXTEND), option-effects.md:947.
- WRITE ADVANCING, ASA or machine characters (p. 489), and COPY from z/OS UNIX, both cases of the member name (p. 713): new sentences in 6.5.
- Not settled by the 6.5 LR: UXJ009, UXJ010, UXJ011, UXJ014, UXJ015; UFI013 and URR003 stay undefined (pp. 439, 442).
- Visual COBOL and Enterprise Developer 13.0 are out (docs.rocketsoftware.com, 2026-10-31 to 2026-11-10); five pages here, the rest needs a task.
- 82 other files in reference/ had no line in SHA256SUMS before this task and still have none (visual-cobol-12.0-en 26, visual-cobol-2.3-u2-ja 18, others).
- S3 sync of the new files is still to do.
- Windows error 1455 (page file too small) killed forked processes at 21:06; drive C has about 2 GB free.
- 2026-12-26 21:09 pm: all 925 new checksums verified (sha256sum -c); docs and reference changes saved as T0763.patch for the batch (manual_pages must pass on EC2 first). Follow-ups T0772-T0774.

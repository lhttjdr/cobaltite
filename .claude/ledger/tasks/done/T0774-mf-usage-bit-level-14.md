---
id: T0774
title: Micro Focus - USAGE BIT and boolean data at level 14, part 1: layout, strict mode, check (parts 2 to 4: T0788 to T0790)
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.6
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0781-noapost
branch: t0781-noapost
depends: [T0762, T0763]
claims: []
commits: [b0bfca94a]
---

## Brief

REUZE Developer 6.0d Language Reference: USAGE BIT (lhpdf40q), PICTURE 1 up to 64 bits and B"..." (lhpdf40g), GROUP-USAGE (lhpdf40v), COMPUTE (lhpdf809), EVALUATE (lhpdf903), INITIALIZE (lhpdf90b), INSPECT (lhpdf90c), MOVE (lhpdfa02), BOOLEAN-OF-INTEGER (lhpdf910), INTEGER-OF-BOOLEAN (lhpdf911). compatibility/README.md has USAGE BIT as x for Micro Focus. First find out what check and run do with it at levels 14 to 22 and whether later versions still have it; split if larger. Also there: the 6.5 row still says "not the English language reference".

## Time

- 2026-12-27 03:02 → 2026-12-27 03:10 runtime-engineer (part 1)
- 2026-12-27 03:19 → 2026-12-27 03:31 runtime-engineer (after the review)
- 2026-12-27 03:40 → 2026-12-27 03:47 runtime-engineer (UDT054; times shared with T0786)

- 2026-12-26 21:14 → 2026-12-26 21:21 runtime-engineer (with the comment and the levels 13 and 14 of T0762)

## Log

- 2026-12-26 21:09 pm: created from T0763.
- 2026-12-26 21:14 pm: sent to the author of T0762.

- 2026-12-27 02:55 pm: dispatched, code first (box off).

- 2026-12-27 04:02 pm: review PASS; waits for the EC2 round.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 04:40 runtime-engineer: tested on EC2 and committed as b0bfca94a (all four tasks). rules, semantics, grammars, cobol, ir, interp, parser; java micro_focus, pointers, unspecified; cli compile, guides, unspecified; golden full 3/3; check without warnings.
- 2026-12-27 04:40 changed after the review: a bit item under the SYNCHRONIZED of RM/COBOL has no place (it got one by mistake); its test sets the rule, as DIALECT"RM" itself is refused.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

**Part 1 of the split written, nothing compiled (box off): `patches/T0774.patch`, on top of `T0781.patch`.**

- Strict mode: USAGE BIT and GROUP-USAGE warn before level 14.
- Layout from level 14 on: `storage.bit = "packed"` in MF.toml (None below 14, `Rules::with_syntax`), bit groups (`DataItem::bit_group`), at most 64 positions, wrong bit groups are errors of check.
- run, java and compile refuse a program with a bit item in a record with storage, with its page. It was refused before too ("the length of … is not known").
- Rows: USAGE BIT of Micro Focus is a tick for layout; IBM 6.5 has its English language reference.
- On EC2: options dump to regenerate (new rows storage.bit of mf), then -p cobaltite-rules, -p cobaltite-semantics, parser dialects and diagrams, interp micro_focus_dialects, java micro_focus, cli compile; golden full (grammar changed); diagram overview.
- Left: 2 MOVE, comparison, VALUE, INITIALIZE, DISPLAY in run and compiled; 3 boolean expressions, COMPUTE, EVALUATE, INSPECT, functions (BOOLEAN-OF-INTEGER and INTEGER-OF-BOOLEAN are listed from level 21 in functions.rs, their pages exist from 14), no reference modification (HRLHLHCLANU045F005); 4 Java.
- GROUP-USAGE BIT is still ignored for Hitachi and ISO 2002 (its items count as USAGE DISPLAY).

Facts read before the code:

- Today for MF, by reading: BIT, PIC 1 and GROUP-USAGE BIT parse at every level, strict mode has no bound at 14. USAGE BIT has no `storage.bit` in MF.toml, so its length is not known; GROUP-USAGE on a group is ignored. In the lowering a PIC 1 item used is refused ("has the picture 1(4)", `kind_by_picture` of cobaltite-ir), and B"..." as an operand is unsupported. Not read yet: an item nobody uses inside a group, B"..." in VALUE, and the two functions in run and Java.
- Pages: level 14 has them (REUZE lhpdf40q, 40g, 40v; Studio 6.0 HRLHLHPDF40Q); Net Express and Server Express 5.x do not (only CONDITION-VALUE). USAGE BIT, GROUP-USAGE BIT and 64 positions stay in 2.1 to 12.0.
- Layout: "Aligning Bit Data Items", HHPFCHPERF1K of 4.0 to 11.0 Japanese (missing for 2.1 to 3.0 and REUZE): bits follow each other at the same level, also bit groups; level 1 and 77 start at a byte; fillers to the byte before other items. It does not mention OCCURS.
- Split: 1 strict mode, layout, refusals before the run; 2 MOVE, comparison, VALUE, INITIALIZE, DISPLAY in run and compiled; 3 boolean expressions, COMPUTE, EVALUATE, INSPECT, functions; 4 Java.

**After the review** (`T0774.patch` refreshed, on T0781.patch; nothing compiled):

1. Tables: point UDT052 (refuse; unguaranteed: next-bit). By default an error of check, no place for the table, what follows, the groups around it; also in bit groups and at level 1. Whole bytes from a byte on keep their place. Tests at refuse, measured and unguaranteed.
2. Search finished, recorded in evidence/micro-focus.md#mf-bit-items (en, zh, ja): other versions, known issues of boolean items, HRLHLHPDF402, the web in three languages, ISO rule 2.
3. `e >= n`; the reviewer's example, B as 1(8) BIT, and a shorter one.
4. Row ◐ with note 23 (en, zh, ja).
5. ALIGNED: uncertain, no place, where it could make a difference (at every level; not registered). Test.
6. Tests for all places; `05 A PIC 1(65)` in a bit group now gives the message on 64 positions.
7. Redefinitions of Fujitsu and Hitachi tested. By reading, moves_others changes nothing for them on packed items.
8. Message "which no book before level 14 has (REUZE Developer 6.0d)"; MF:12 and MF:13 tested.

Unspecified.java has the rows of UDT052 written by hand: on EC2 run its test with COBALTITE_WRITE_UNSPECIFIED=1.

**After the second review** (`T0774.patch` refreshed; nothing compiled):

- ALIGNED is the point UDT054 (UDT053 is T0782's): refused by default and at `measured`, an error of check, no place for the item, what follows and the groups around it. `unguaranteed` = first-byte: the item, each occurrence of a table and a bit group whose first item has it start at the next free byte. Inside bit groups too (`bit_places` knows at which bit the group starts).
- No place at any level, with their own messages: ALIGNED which redefines an item not at a byte; ALIGNED in a table whose occurrences do not start at a byte.
- Tests in model.rs at refuse, measured and unguaranteed, at both places; docs in three languages, inventory, Java rows.

### Review

2026-12-27 03:20 cobol-reviewer, by reading only: **RETURNED**.

Confirmed:

1. Tables of bit items (`layout.rs` `place_bits`, `bit_places`; `model.rs` "R 0+5"). No Micro Focus page says where the second occurrence starts, yet the record gets a length and the items after the table an offset. Register it, and by default give neither the table, nor what follows, nor the groups around it a place. Only where the readings differ: an occurrence of a length not divisible by 8, or a first one not at a byte; also inside a bit group. `PIC 1(8) BIT OCCURS 3` from a byte on stays. A value for `unguaranteed`, such as next-bit, is possible. Tests at the default and at `unguaranteed`. Code: UDT (`data.toml`, next free UDT052), as UDT051; UFI is the area of files.
2. The search for it is incomplete and its record wrong (`evidence/micro-focus.md:1405`, zh, ja). The ISO draft of 2009 does speak of it: 13.18.1.3, rule 2, "An ALIGNED clause specified for a multiple-occurrence data item applies to each occurrence of that item", which suggests next-bit without the clause. HRLHLHPDF402 of 2.1 has both OCCURS and GROUP-USAGE BIT. Only 2.1 was searched, no web search is recorded.
3. Wrong layout, `layout.rs:368`: `e > n` has to be `e >= n`. `05 A PIC 1(4) BIT. 05 B REDEFINES A PIC X. 05 C PIC 1(4) BIT.` puts C at bit 4 of byte 0, inside B, and the record has 1 byte. With B as `PIC 1(8) BIT` C is at byte 1. No test.
4. `compatibility/README.md:561` (zh, ja :417): ◐ with a note, not ✔. Legend: ◐ "in part". Tables are open and no program with such an item runs.
5. ALIGNED (`layout.rs:323`): the item is put at the next byte without an issue, though the evidence says that no page describes the clause for Micro Focus (HHPFCHPERF1K only names it). Same treatment as 1, or uncertain. No test.
6. Without a test: the refusal "how many bits an item in it has, or where it is" (`layout.rs:539`; `01 R GROUP-USAGE BIT. 05 A PIC 1(65).` gets it in place of the message on 64 positions); 65 positions without USAGE BIT (`storage.rs:246`); the class of bit groups in `prototypes.rs:1076` and `:1145`, `called_as.rs:70`, `types.rs:1432`.
7. `group()` is shared: `moves_others` after packed items and the new end of redefinitions change Fujitsu and Hitachi too, without a test of theirs.
8. `lower.rs:1779`: at MF:13 the message says "not in the books of level 13", but no book of level 13 is here.

Good: HHPFCHPERF1K, HRLHLHPDF40Q, 40G, 40V and lhpdf40v read against the text: next bit at the same level, level 1 and 77 at a byte, SYNCHRONIZED without effect, 64 positions, the rules of bit groups. Level 14: the pages of Server Express and Net Express 5.x here have neither clause. The grammar change touches only MF below 14. The refusal is before anything runs, tested in run, java and compile. en, zh and ja say the same, no task ids added. The 6.5 row is right (SC27-8713-04).

2026-12-27 03:40 cobol-reviewer, second round, by reading only (changes after the findings): **PASS** for findings 1 to 4 and 6 to 8; 5 (ALIGNED) stays open until it is registered as UDT053.

- 1 UDT052: refuse, measured and unguaranteed (next-bit) are tested, also in bit groups and at level 1; whole bytes from a byte on keep their place. 2 search record complete, same in three languages. 3 `e >= n` with tests. 4 row ◐ with note 23 in three languages. 6, 7 tests are there; the expected values for Fujitsu and Hitachi agree with my trace. 8 message right.
- 5 ALIGNED: no page found settles it, so UDT053 is right. HHPFCHPERF1K only says what holds "when an ALIGNED clause is not specified". The ISO draft of 2009 (13.18.1.3, rule 1: first bit of the first available byte) is no evidence for Micro Focus, but fits as the value for `unguaranteed`.
- For UDT053: an ALIGNED item inside a bit group now gets the general message "how many bits an item in it has, or where it is, is not known" (`bit_places` returns None). That place has to carry the code too. Tests at refuse and unguaranteed, at both places; evidence, note 23 list and unspecified-behaviour in three languages.
- Not run: any test.

2026-12-27 04:01 cobol-reviewer, third round, by reading only (UDT054): **PASS**.

- ALIGNED is refused by default and at `measured`, first-byte at `unguaranteed`, on its own, in tables and in bit groups; tests at all three levels at both places, and for the two cases with no place at any level. My trace of the expected places agrees. Items of whole bytes from a byte on are not concerned. Row, note, evidence, inventory and the three languages follow.
- Not run: any test; the rows in Unspecified.java are by hand.

## Notes for others
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: on hold, to save tokens; resume after batch 283.

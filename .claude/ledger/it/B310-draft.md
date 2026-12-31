# B310: draft of integration cases

Taken out of B309 on 2027-01-01, when that delivery was closed. The groups T1265, T1278, T1334, T1323, T1331, T1228, T1309 and T1369. Their designs and code were still being written when the cases were, so each expected result is read again from the page, and tried on a tree with its task, before it is submitted. The programs lie in `it/logs/B309-it/programs/cases309.py` under these numbers, each group behind its name in `WITH`.

By a suite: `cargo test -p cobaltite-cli --features mq --test mq_mode` with a queue manager, for T1207. `guide_replace`, `guide_directives`, `guide_chains` and `files_of_objects` run the guide. To be read beside each other: `directives.md` (T1331) and `program-names.md` (T1150) on the platform, as `--define __unix` gives the branch and not the default of `CASE`, while a rule file gives both.

Found already: in 412 cobc loses the record which was read, ours keeps it, as `other-results.md` tells (FILES-1503).

### Only with T1265 or T1278

| No. | Tasks | Program or steps | Expected, with its source | Ways | Where; becomes |
| --- | --- | --- | --- | --- | --- |
| 409 | guide, T1265 | `program-names.md`: START, RATES and its copy, in both orders of the files; the copy first; with `CANCEL "RATES-OLD"` | `rates` in both; `old rates` and the message of the page; `old rates`, `rates` (`prcall` 2.1.1.1 of Server Express 2.0); one CALLS, to the program of `RATES.cbl` | r c J, G | P; `guide_program_names.rs` |
| 410 | T1278, T1223 | `P1 IS PROTOTYPE` beside a `CALL` whose program is in another file; with one argument too many | Runs; refused with UCA030 before `M` is shown (article 27962 of the Rocket community; COBCH1058, HRLHLHPDF602) | r c J, K | P; `prototype_cases.txt` |

### Only with T1334, T1291 and T1336

| No. | Tasks | Program or steps | Expected, with its source | Ways | Where; becomes |
| --- | --- | --- | --- | --- | --- |
| 411 | T1336, T1318, T1276 | `"f.dat "` with a cut-off last record, `READ INTO` the longer item | GC `00`, ISO `04`, each `ghCDEF`, then the end (cobc 3.2; X3.23-1985, VII-3, VII-47) | r c J, B | P; `file_cases.txt` |
| 412 | T1334, T1318 | `REWRITE` with a prime key which another record has, in `"k.dat "` | GC 22, both records stay (`other-results.md`; cobc: 22, and loses one); MF, IBM 21 (HRLHLPDF613U906; Language Reference 6.5, p. 310) | r c J, B | P; `file_cases.txt` |
| 413 | T1291, T1276 | A number with a separate sign behind the first description, not set and set; with `DISPSIGN"SEP"` | Not set: error 163, as spaces are no sign (HRLHLHPDF40M); `-012` (GUID-D16C5A95) | r c J | P; `directive_cases.txt` |

### Only with T1323 or T1331

| No. | Tasks | Program or steps | Expected, with its source | Ways | Where; becomes |
| --- | --- | --- | --- | --- | --- |
| 414 | guide, T1323 | `replace.md`: BILLS and its remedy | IBM, MF `net`, `EUR`, `tax`; GC `duty` for `tax` (cobc 3.2); remedy `gross`, `EUR`, `duty` (HRLHLHCOMP03) | r c J, B | P; `guide_replace.rs` |
| 415 | T1323, T1178 | `REPLACE ==VALU== BY ==VALUE==` before the first of two programs, both with `VALU` | MF, IBM: an error in the second alone, `check` ends with 1; GC runs (cobc 3.2) | r c J, k, B | P; `source_units.rs` |
| 416 | T1331, T1178 | A mistake in the branch of Windows; platform UNIX, `--define __unix`, Windows, none | UNIX: runs, nothing is told; Windows: the error; none: refused, `check` uncertain with 0 (`directives.md`; HRLHLHCOMP0N) | r c J, k | P; `source_cases.json` |

### Only with T1228, T1309 or T1369

| No. | Tasks | Program or steps | Expected, with its source | Ways | Where; becomes |
| --- | --- | --- | --- | --- | --- |
| 418 | guide, T1228 | `other-results.md`: AFTERWD of IBM and NOVAR of Micro Focus, and each with its remedy | The stops of the page; `NEW` with spaces; `none` (Language Reference 6.4, pp. 351, 429; HRLHLHPDF801) | r c J | P; `file_cases.rs` |
| 419 | T1228, T1276 | `ACCEPT` leaves the first description undefined, then `CANCEL`; what lies behind is compared, then all is shown | `SPACES`, then the stop; with a `MOVE` in between `none` and 2 spaces (HRLHLHPDF801, HRCDRHCDIR2L) | r c J | P; `checks_cases.txt` |
| 421 | guide, T1310, T1318 | `other-results.md`: Twofiles; and with `EXTERNAL` and `"one.dat "` | The lines of the page and both files; `EXTERNAL`: 41 at the second OPEN, 42 at the second CLOSE, both records in `one.dat` (`opclap` of Server Express 4.0 SP2) | r c J | P; `files_of_objects.rs` |
| 422 | T1309, T1156 | `MOVE` of a pointer to one which redefines it, and to another | Stops as `SET` does; `ABCD` (HRLHLHPDFA02: MOVE does what SET does; HRLHLHDPF60RU031) | r c J, k | P; `shared_storage_cases.txt` |
| 423 | T1369 T1305, T1276 | `CHAIN USING` the longer item to a group; the two examples of `calls.md` | `[AB12   ]`: the bytes; the stop of the page; `[0000000012  ]` (HRLHLHPDFA02, HRLHLHPDF806) | r c J | P; `chain_values_cases.txt` |
| 424 | guide, T1369 | `move.md`: a level 66 of several items | `[123  ]`, `[00123]`; GC `[00123]` twice (cobc 3.2; HRLHLHPDF40L; X3.23-1985) | r c J, B | P; `level_66_cases.txt` |

### Only with two of the groups

| No. | Tasks | Program or steps | Expected, with its source | Ways | Where; becomes |
| --- | --- | --- | --- | --- | --- |
| 417 | T1150, T1331 | `>>IF __unix DEFINED` around the `CALL`s, with one rule file for UNIX and one for Windows | UNIX: its branch, and `SUB` is not found; Windows: the other branch, and it is (F_OHIvRdNqw_07PRG8U6Yw, HRCDRHCDIR1R) | r c J | P; `name_letters_cases.txt` |
| 425 | T1150, T1369 | `CHAIN "next-one" USING A` of `PROGRAM-ID. next-one.` on UNIX | `[abc  ]` (HRCDRHCDIR1R; HRLHLHPDF806) | r c J | P; `chain_values_cases.txt` |
- Delivery 310: t1265-code carries the design of T1278 (mf-program-prototypes.md, CALLS-1974 to 2006): join it only together with T1278.
- Delivery 310: T1305 only with T1369. T1385 with T1268: remove its two "java no end" lines of differences.tsv.
- Delivery 310: VERSION of cobaltite-native: T1279 58, T1265 59: one number at the join, with the test old_meta_version_is_refused. EXS-076: the bit item case is not compiled: say so in the row. Graph format: T1306 30, T1265 29.

## Members on 2027-01-01 02:45

- Passed all loops: T1291, T1334, T1336 (t1334, 9f0bdd860d); T1323 (cd81262216); T1386 (8e376a2594); T1385 (4c985b031a); T1310, T1309 (t1310, f5c47896a0); T1135 (t1135-2, 20a85042d3); T1265 slice 1 (t1265-code, 26229d8782).
- Near the end, expected in: T1279 (unit), T1305 with T1369, T1278 (needs T1265), T1331, T1306.
- Open: T1228 with T1207 and T1273: in only if they are ready when the others are.
- Delivery 310: T1279 (a5010d55d) passed all loops; its 2604 changed results (3 to 255) are told in the commits: the batch renews results.tsv.
- Delivery 310: T1278 (94d9209096) passed all loops; join with T1265 26229d8782: keep CALLS-1979 and its 3 programs in file_name_cases.txt.
- Delivery 310: T1331 (54632e5a7e) passed all loops.

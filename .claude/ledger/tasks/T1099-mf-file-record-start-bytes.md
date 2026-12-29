---
id: T1099
title: Micro Focus - record areas of the FILE SECTION start with the byte of DEFAULTBYTE
short: MF 文件记录区初始值
state: review
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-external-start
branch: t1065-external-start
depends: [T1065]
claims: [crates/cobaltite-ir/src/lower.rs]
progress: 90 (waits for a machine: the joined tree is not compiled and no test has run)
batch: 295
---

## Brief

The record area of a file of the program starts with bytes 0 without a word. HRLHLHCPRO01U052 gives internal data items in the File Section the byte of DEFAULTBYTE (`cleared` in ir/src/lower.rs leaves files out). Check the page and the other versions, whether OPEN or READ AT END says anything of the area, then change it in run, compiled and Java with rows, tests and the guide (as T1065 does).

## Cases

FILES-708 to 711 in design/cases/files.tsv: DEFAULTBYTE"32" with a called program and CANCEL; DEFAULTBYTE"0"; INIT-BY-TYPE (WORKING-STORAGE only, so the byte of DEFAULTBYTE); WRITE of a record set only in part.
Not affected: EXTERNAL files (no page), other dialects (cobc -std=mf has LOW-VALUES there), HOSTFD (UFI039 and UFI040 stay; `unguaranteed` shows the bytes as without HOSTFD, now spaces).

The rows are FILES-730 to 734 now (T0921 has 700 to 712). FILES-734: object reference null, pointer has the byte of DEFAULTBYTE.

## Log

- 2026-12-29 11:20 Object references in the record area of a file are null at first (HRLHLHPDF40R); pointers as own ones. Patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-v2.patch (whole, on 01b71fc74; replaces T1065-T1080.patch and T1099-on-T1065-T1080.patch).

- 2026-12-29 11:09 Page checked: the sentence is in HRLHLHCPRO01U052 of ED 2.1 and 3.0 to 11.0, hii1742953030835 of VC 12.0 and lhcpro of SE 4.0 SP2; cyadir of OC 4.1 and SE 2.0 has DEFAULTBYTE for the whole Data Division. READ which fails leaves the area undefined, OPEN tells nothing. One change in `cleared` (cobaltite-ir/src/lower.rs): run, compiled programs and Java all start from that memory. Not compiled, no test run. Patch ~/.cobaltite/patches/batch295/T1099-on-T1065-T1080.patch.
- 2026-12-29 11:41 the five points of review 1 done in v3 (EXTERNAL files, FILES-733 names three_ways, SD row, status.md, comment in MF-run.toml); joined on batch294. Found at the join: batch294 sets the null byte of COMP-6"1" only outside files; with record areas of spaces it was a space there. Now set in file and EXTERNAL records, FILES-739.

## Time

- 2026-12-29 11:11 → 11:20 grammar-engineer

- 2026-12-29 11:06 → 11:09 grammar-engineer
- 11:26 to 11:41 (with the join)

## Result

cargo check: as T1065. No test run.

Waits for a machine: check, cobaltite-interp, cobaltite-java, file_cases, call_cases, compile, three_ways, rules, precheck. Expect other tests of Micro Focus files to show spaces where they showed X"00": each is to be explained, not only changed.
- FILES-730 to 739. Joined tree: /home/demo/Workspaces/koopa-rs-t1065-joined (branch t1065-t1078-t1075-joined on batch294 569d9b11d, uncommitted; patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-T1078-T1075a-joined.patch)

## Notes for others

## Review 1 (RETURN)

T1078-v2: **PASS**. T1065: **PASS on the code** (one word in a row fails a test). T1080: **PASS**. T1099: **RETURN**, small: the page supports the main rule; the EXTERNAL file is the open point.
By reading, plus 2 small programs with main's binary of 00:53. No test of either patch has run, so all four still need a commit with test counts.

**T1099: the page and the results**
- HRLHLHCPRO01U052 (ED 2.1) says it plainly: "internal data items in the File Section are initialized in accordance with the setting of the DEFAULTBYTE Compiler directive". This holds at the first call and after CANCEL. INIT-BY-TYPE is for Working-Storage only. So spaces by default are right and bytes 0 were wrong.
- OPEN: no page says that it changes the area, and the patch does not change it there.
- READ at end: the area is undefined after it, and it stays as it was. After AT END on an empty file it now shows spaces, not X"00".
- WRITE of a partly set record: the unset rest is written as spaces (FILES-733).

1. **EXTERNAL files keep bytes 0 without a word, and the reason given does not hold.** Program: `FD F EXTERNAL. 01 R PIC X(4).`, then `IF R = LOW-VALUES`. It is true today, and the patch leaves `first: 0` for `of_file: true` in lower.rs.
   - The evidence calls this "not settled". But cyadir of Object COBOL 4.1 and Server Express 2.0, cited in the same section, says "each otherwise undefined byte of the **Data Division**". That includes the File Section, EXTERNAL or not.
   - An older book counts where the current ones are silent. So use the DEFAULTBYTE byte there too, with a row and a test. If you read the pages otherwise, it needs a registered point; a silent 0 is neither.
2. **FILES-733 has `java` = `yes`, but the only test named is compile.rs, which runs run and compiled.** Add the fixture to a Java test, or name three_ways.
3. **No row for an SD record.** Main shows LOW-VALUES there, and by the code it becomes spaces. The page says "File Section", so that is right, but it needs a case.
4. **Guide, docs/using/status.md (en, zh, ja):**
   - The WRITE row says "`REST` is spaces in the file". Its test is ORGANIZATION SEQUENTIAL only. Say what a LINE SEQUENTIAL file gets, where trailing spaces and X"00" are treated differently, and test it.
   - Add the test `IF R = LOW-VALUES` after AT END on an empty file: true before, false now.
5. MF-run.toml, comment at `data-without-value`: it still says "It is for WORKING-STORAGE, with its EXTERNAL records". Add the record areas and HRLHLHCPRO01U052.

**T1065**
1. **design/cases/calls.tsv, CALLS-624: `java` is `refused`.** That word is not allowed there (`WAYS` in design_cases.rs: yes, read, no, n/a, not looked at), so `design_cases` fails. Write `no`; Java refuses EXTINDEX in places.rs:48.
2. The points of review 1 are done:
   - Object references are null in run, compiled and Java, also in tables and at level 01, with a test in each way.
   - Pointers are in the guide with old, new and what to do.
   - java.md and national-dbcs.md are corrected in three languages, and `X"202020"` is back.
   - design/calls.md says that the first program decides.
3. ISO2002"2" would make pointers null (HRCDRHCDIR3V), but the directive is refused, so nothing is missing.

**T1080**: the line taken out of three_ways/differences.tsv stays unproven until three_ways runs with a javac that has the this-escape lint. The IBM half is T1100.

**T1078: `check_occurrence`**
- It now checks the subscripts, then the OCCURS DEPENDING ON count, then the part against the occurrences which are there. That is the order of `within` in run (interp lib.rs), with the same text.
- It also covers an argument which the program reads. My doubt of review 1 is settled, with a compile fixture and Java cases for IBM and MF.
- An OCCURS DEPENDING ON inside another table is not checked by it, but Java refuses such a group at translation (tried with IBM, and with MF and ODOSLIDE). So nothing is silent there.
- BY VALUE, INVOKE and WHENEVER ... DO CALL have tests now, and the guide says what to do in three languages.

**For the join:** T1065 rewrites row CALLS-600, and T1078 adds its rows directly behind the old one. Expect a conflict there; keep T1065's text ("IBM: ...").

Proposed line for cases.md: "A new start value or rule for record areas: FD, SD, EXTERNAL file, SAME RECORD AREA, and what each organization writes of it."

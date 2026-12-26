---
id: T0713
title: Micro Focus - SET of a class library object into a reference typed for a library class or Base: misleading refusal
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 28
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0713-mf-calls-small
commits: [9863ff60d, 2189b8564]
started: 2026-12-26 19:16
updated: 2026-12-26 20:17
depends: [T0684]
---

## Brief

Read, not measured: the interpreter refuses it with "does not inherit from it". Show it with a test, then set it right (HRLHLHPDF620S008), Java and compiled too.

## Time

- 2026-12-26 19:16 → 19:39 runtime-engineer (9 min of about 25 shared by six tasks)
- 2026-12-26 19:39 → 20:03 runtime-engineer (9 min of 24 shared by six tasks, EC2)
- 2026-12-26 20:05 → 20:15 runtime-engineer (second review, EC2)

## Log

- 2026-12-26 18:04 pm: created from the report of T0663/T0684.
- 2026-12-26 19:39 runtime-engineer: was still missing in the code; code, tests and docs written, not compiled. blocked: needs EC2.
- 2026-12-26 20:03 runtime-engineer: review findings fixed, tests green, committed 9863ff60d.
- 2026-12-26 20:17 runtime-engineer: finding 4 and minor 5 fixed, tests green, committed 2189b8564 (also in t0681-prototype-rest).

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Committed as 9863ff60d in t0713-mf-calls-small. Tests on EC2: check of the workspace 0 warnings; the binaries of the changed crates pass (list in T0713). Golden and NIST not run.

- SET into a reference for a class takes library objects by the "Superclass" of the cl…00 pages (`library_superclass` in cobaltite-runtime, the same table in Cobol.java); CobolPicX32, PicXToObject and CobolComp5Association by their templates. Interpreter, compiled and Java.
- A class object is of Behavior (clbeha00), also that of a class written in COBOL. Behaviour change: a reference for class X no longer takes the class object of X by SET, and one for Behavior takes it.
- Tests: micro_focus_set_of_library_objects_… (interp objects.rs), set-library-object-mf (run against compiled), set_of_library_objects_… (Java).
- After the review: HRLHLHPDF40Q and HRLHLHPDFC03 cited in code, test and docs; INSTANCE OF answers for library objects in the interpreter (Java and compiled refuse the condition as before). Refused: ONLY or FACTORY where the class can be of a clone, as no page tells whether a clone is the class itself.

Tests run on EC2, all with --locked --no-fail-fast:

1. `cargo check --locked --workspace --tests` (0 warnings)
2. `-p cobaltite-rules --test unspecified --test manual_pages`
3. `-p cobaltite-runtime`, `-p cobaltite-semantics`, `-p cobaltite-ir`, `-p cobaltite-native`
4. `-p cobaltite-interp --test objects --test micro_focus --test micro_focus_prototypes --test micro_focus_dbcs --test micro_focus_conventions`
5. `-p cobaltite-java --test objects --test micro_focus --test sql --test programs --test unspecified`
6. `-p cobaltite-cli --test compile --test unit_test --test json --test unspecified`

No grammar or preprocessing change, so no golden for the task.

Second review, 2189b8564: finding 4: `class_inherits` (cobaltite-runtime objects.rs) compares CobolPicX32, PicXToObject and CobolComp5Association by their templates, so FACTORY of them is refused as a clone, never false; tested for all three with and without ONLY (micro_focus_instance_of_hrlhlhpdf60m). Minor 5: the row in execution.md, three languages. On EC2: interp objects 97, java objects 82, cli compile 26, runtime lib 156, rules manual_pages 3 and unspecified 21, all passed.

## Notes for others

- An object after RETURNING into a reference for a class which is not among the sources is still not checked.
- docs/unspecified-inventory.tsv: only line numbers moved (116 rows); regenerate them after the merge instead of resolving by hand.

## Review

2026-12-26 19:43 reviewer, for T0713, T0715, T0716, T0736, T0712, T0745. Read only (uncommitted diff on aa6c85f30), nothing compiled or run.
T0713 PASS, T0715 RETURN (finding 1), T0716 PASS, T0736 PASS, T0712 PASS, T0745 PASS.

Confirmed by reading:

1. T0715: what comes back is stored where the subscripts of the item point after the CALL, not where they pointed at the CALL. `prototyped_returning` (crates/cobaltite-ir/src/prototypes.rs:201-204) gives `Move { from: there, to: here }`, and `here` is the item with its subscript expressions, evaluated again when the program has come back.
   - Scenario: prototype and program with `USING N RETURNING L`, L PIC S9(9) COMP-5; `05 T PIC S9(4) COMP-5 OCCURS 3`; `CALL 'NEXT' USING I RETURNING T(I)`; NEXT changes N. The value goes into another occurrence, silently, or the run ends with the error for the subscript if N is out of the table. In run and compiled.
   - Without a prototype of another size, and for objects (T0684), the place is settled at the CALL (`place_returning`, interp lib.rs:1141), as both are the same storage (HRLHLHDPF602).
   - Settle the subscripts before the CALL. Test: the subscript changed to another occurrence and out of the table, in run and compiled.

Minor:

2. T0713: the pages which settle the behaviour change are not cited. HRLHLHPDF40Q (USAGE, marked ISO2002 and MF): without FACTORY the object "must be an object of the specified class or of a subclass", with FACTORY "the factory object". HRLHLHPDFC03 (SET): a class-name can be set only into a reference described with FACTORY. HRLHLHPDF620S008, which the tests and docs cite, only points to the rules of SET, and clbeha00 tells only what a class object is. Cite both in the code, the test and oo-micro-focus.md (en, zh, ja).
3. T0713: "whose hierarchy is not held here" is no longer so: docs/dialects/compatibility/oo-micro-focus.md:169 (and zh, ja), crates/cobaltite-ir/src/lib.rs:548, crates/cobaltite-interp/src/objects.rs:115 and the message at 134 (INSTANCE OF). The follow-up task for INSTANCE OF can take the last two.

Asked, and found right:

- T0713: the refusal of the class object of X for a reference of class X has its page (finding 2), also for classes written in COBOL. It also covers `SET D TO Dog`, SELF in a class method, and "class" RETURNING D. All superclasses of the table were compared with the 37 pages cl...00: right.
- T0716: the page of the old test was read too narrowly. The general rule of HRLHLHPDF804 has "a signed numeric item USAGE COMP-5", which the old test followed. The syntax rule of the same page (read in 11.0 ja) has: a literal is passed as a comp-5 value of at most 4 bytes (8 with 64 bits), a program which describes a signed item can take the sign bit as such, and otherwise a negative literal gives a large positive value. So the bits count, and 3000000000 fits in 4 bytes. What needs more bytes is still refused.
- T0715: HRCDRHCDIR7K names the RETURNING phrase beside BY VALUE. The store comes before NOT ON EXCEPTION and not on ON EXCEPTION; 70000 gives 4464.
- T0736: characters of 2 bytes for start, length and rest; a level 78 name counts only as the whole expression.
- T0712: json.md tells that `unspecified` is null with --compiled and --java, in the three languages; mfunit.md too.
- T0745: high byte first, as `put_object` of the interpreter.
- Docs: conclusions only, no task ids, en, zh and ja alike.

### Second review

2026-12-26 20:05 reviewer. Commits aa6c85f30..77b4e4e0a, only the questions asked. Read only. T0713 RETURN (finding 4); T0715, T0716, T0736, T0712, T0745 PASS.

4. INSTANCE OF FACTORY OF a class which is itself a clone answers false for its own class object (crates/cobaltite-interp/src/objects.rs, `instance_of`, arm `(true, true) if !library_inherits(own, class) => Ok(false)`).
   - `SET C TO CobolPicX32` makes `Library::Intrinsic(pic x, 32)` (`library_class`, runtime objects.rs:508), whose `class()` is "picx". `C IS INSTANCE OF FACTORY OF CobolPicX32`, with or without ONLY, is then false: "picx" does not inherit from "picx32". By rules 2 and 4 of HRLHLHPDF60M it is true.
   - The same for PicXToObject and CobolComp5Association (`Library::Association`, "associtn"; objects.rs:509, 512).
   - `conforms` knows these three by their templates for instances; the class objects need the same, and then true or the refusal for clones, never a silent false. Test all three with FACTORY, with and without ONLY. Also say it in oo-micro-focus.md:169 (en, zh, ja).

Finding 1 (T0715) fixed: subscripts and OCCURS DEPENDING ON counts are put into temporaries before the CALL, also those of a RECURSIVE program; tested in run (another occurrence, 9, 0, `I + 1`, a count before the item) and compiled (subscripts). An item described by a pointer is refused before the run with a true reason, tested, in the docs. Findings 2 and 3 fixed.
T0745: `add_method` reserves `<name>Text` with the name, so an item called so gets another name.

INSTANCE OF in Java and compiled programs: refused before anything is made, with "the instance-of condition (HRLHLHPDF60M)", tested in both (java/tests/objects.rs:1656, cli/tests/compile.rs:1017).
Minor 5: the version table still says "of classes written in COBOL" for INSTANCE OF (docs/dialects/compatibility/execution.md:1466, and the row in zh and ja); the interpreter takes library objects now.
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).

### Review

2026-12-26 20:50 reviewer, 2189b8564 (my open point only, by reading): **PASS**. The class objects of CobolPicX32, PicXToObject and CobolComp5Association are refused as clones, no longer answered false; tested at the place with and without ONLY; docs in three languages follow.
- 2026-12-26 20:51 pm: review PASS (2189b8564).

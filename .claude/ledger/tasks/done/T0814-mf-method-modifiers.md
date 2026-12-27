---
id: T0814
title: Micro Focus - EXTENSION, STATIC, ABSTRACT, OVERRIDE, FINAL, SYNC and access modifiers of METHOD-ID are ignored when the program runs
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.0
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0814-method-modifiers
branch: t0814-method-modifiers
depends: [T0785]
claims: [crates/cobaltite-ir/src/objects.rs, crates/cobaltite-ir/src/lower.rs, crates/cobaltite-java/src/procedures.rs, apps/cobaltite-cli/src/run.rs, crates/cobaltite-rules/unspecified/data.toml (UDT058)]
commits: [c1a461412]
---

## Brief

By reading only: `method_of_micro_focus` drops the modifiers, so the method runs as if they were not written. Confirm each. Carry out what is small and settled by a page; refuse the rest before the run, naming the modifier; accept those that change nothing in a correct program, with the page. run, Java, compiled; a test per modifier; docs and table en/zh/ja.

## Time

- 2026-12-27 09:33 → 09:50 runtime-engineer (EC2)
- 2026-12-27 08:55 → 09:03 runtime-engineer
- 2026-12-27 09:05 → 09:19 runtime-engineer
- 2026-12-27 09:22 → 09:22 runtime-engineer

## Log

- 2026-12-27 08:55 pm: created from the report of T0811 and dispatched, code first.
- 2026-12-27 09:03 runtime-engineer: written, code first; nothing compiled, nothing committed. Patch C:/Users/lhttjdr/.cobaltite/patches/T0814.patch on dcab5fcc4.
- 2026-12-27 09:19 runtime-engineer: second round after the review, code first; nothing compiled, nothing committed. Patch refreshed (whole change, tree f6e3c8aa).
- 2026-12-27 09:22 runtime-engineer: the two additions of the second review: an ABSTRACT method of a class extension is refused (run and Java tests); the guide says that `check` does not report these refusals and that a superclass not among the sources is not checked (both tested). Patch refreshed; nothing compiled. Blocked: needs EC2 (tests to run are under Result).
- 2026-12-27 09:50 runtime-engineer: committed as c1a461412. EC2: no code change needed. Branch moved forward to 6f8f33bc9 (batch283) for hashes.tsv of the options dump, which was stale on dcab5fcc4. Workspace check 0 warnings; interp objects 106/106, java objects 86/86, unspecified 2/2, cli compile 29/29, unspecified 20/20, rules all green.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Confirmed by reading: `modifier` in Cobol.kg is private, so its words are tokens of methodIdParagraph; `method_of_micro_focus` looked at the nodes only. All modifiers were dropped, and GET / SET PROPERTY too (the method then had the name of the property). FOR, USING, AS and the attribute clause have nodes and were refused already.

Now, for run, Java and compiled alike (`method_modifiers` and `check_classes` in crates/cobaltite-ir/src/objects.rs):
- accepted (HRLHLHPDFX06): PUBLIC, PRIVATE, PROTECTED, INTERNAL, FINAL, OVERRIDE, SYNC, STATIC in CLASS-OBJECT. That a program keeps to them is not checked; the docs say so. SYNC: no program can have two threads (START of a thread and ThreadedCallback are refused, there are no CBL_THREAD routines).
- ABSTRACT: carried out, with an empty PROCEDURE DIVISION or none. Refused before the run: a class not ABSTRACT which has or inherits such a method without an override; ABSTRACT in CLASS-OBJECT or in a class extension. A class above which is not among the sources is not known and not refused.
- GET / SET PROPERTY: carried out, name "GET" / "SET" and the property in upper case; a wrong USING / RETURNING and AS literal are refused.
- PRIVATE: a method with the name of a PRIVATE one of a class above is the new point UDT058 (refused by default; unguaranteed: that of the class of the object, as main does). Search: docs/evidence/micro-focus.md#mf-oo-private-same-name.
- refused before the run, with the page: STATIC in OBJECT, EXTENSION, REDEFINE, ASYNC / -VALUE / -VOID; any other word (PARTIAL).

`check_classes` runs over all sources before they are joined: `run.rs lowered_with` (run, compile, test, coverage) and `translate_into` of cobaltite-java. `check` does not call it.

Refusals which stop programs that run on main today: STATIC in OBJECT, EXTENSION, REDEFINE, ASYNC*, PARTIAL (ignored on main); an ABSTRACT method without an override or in a class not ABSTRACT; ABSTRACT in CLASS-OBJECT; UDT058; GET / SET PROPERTY with a wrong header. User guide: docs/using/methods.md (en, zh, ja).

To run on EC2 (all with --locked --no-fail-fast):
- cargo check --locked --workspace --tests
- -p cobaltite-interp --test objects
- -p cobaltite-java --test objects --test unspecified (if Unspecified.java differs: once with COBALTITE_WRITE_UNSPECIFIED=1)
- -p cobaltite-cli --test compile --test unspecified (new fixtures oo-method-modifiers-mf, oo-method-abstract-mf, oo-method-private-mf)
- -p cobaltite-rules --test unspecified --test manual_pages --test docs_contents

### Review

2026-12-27 09:05, cobol-reviewer, by reading only: **RETURNED**, two findings and one small test.

1. Too strict, confirmed by reading: ABSTRACT (crates/cobaltite-ir/src/objects.rs, `method_modifiers`). It is refused "as Cobaltite does not check that", yet FINAL, OVERRIDE and the access modifiers are accepted unchecked. By HRLHLHPDFX06 the class is ABSTRACT too, the PROCEDURE DIVISION is empty and each derived class that is not ABSTRACT overrides the method. So in a correct program the abstract method is never the one found for an object, and the word changes nothing. main runs `CLASS-ID. Account IS ABSTRACT` and refuses to make an instance (`micro_focus_abstract_class`), so a correct abstract class with its subclass runs right today and the patch stops it. Accept it, at least in a class which IS ABSTRACT, with a test of such a pair; or refuse only where the override is missing. The guide, oo-micro-focus.md (en, zh, ja) and three test tables follow.
2. PRIVATE is not shown to be without effect. The superclass has PRIVATE "own" and does `INVOKE SELF "own"`; the subclass has an "own" of its own; the object is of the subclass. Cobaltite looks from the class of the object on and executes that of the subclass. The page lets a PRIVATE method be invoked "only from within the containing class", and forbids a same name without OVERRIDE only for an "inherited" method; it does not tell whether a PRIVATE one is inherited. So the claim in the code and the docs is too wide, and the result can be wrong silently. Search, then settle the case with a page or refuse it (a method with the name of a PRIVATE one of a superclass), with a test.
3. Missing test: methods whose own name is one of these words (`METHOD-ID. "static".`, `METHOD-ID. SYNC.`, `METHOD-ID. GET.`). By reading they are safe: the name is a node of its own, and only the words beside it are looked at.

Doubts, not blocking:

- SYNC: the guide says Cobaltite runs no program with several threads and to take the word away. If so the word has no effect, and it could be accepted. The refusal can stand, as the page also says that it "locks the values of the arguments", which is not only about threads.
- GET / SET PROPERTY: the refusal stops nothing that was right, as on main the method had the name of the property and "GETSIZE" was not found. But general rule 1 of the page settles the name, so carrying it out is small.

Right to refuse: STATIC in OBJECT (main made it an instance method, so an INVOKE of the class did not find it), REDEFINE (the class in the description would tell the method; here the class of the object does), EXTENSION, ASYNC, any other word.

Good: OVERRIDE is without effect, also for a call from a method of the superclass and through SUPER, both tested. The words are taken in any order and in combination. The refusal is in the lowering, which run, Java and compiled share, so nothing runs before it; each has a test at its place. The guide says what to write instead, its messages and examples are tested, and zh and ja agree with en.

Not run: any test.

2026-12-27 09:21, cobol-reviewer, second review, by reading only: **PASS**, with two small additions to make before the commit; they need no third review. The three points above are closed.

To add:

1. `check_classes` (crates/cobaltite-ir/src/objects.rs) leaves a class extension (`if class.is_abstract || class.is_extension { continue; }`) before it looks at the class's own ABSTRACT methods. So `METHOD-ID. "m" ABSTRACT.` in a `CLASS-ID. … EXTEND …` is accepted, and an INVOKE of it does nothing, silently. HRLHLHPDFX06 wants ABSTRACT in the CLASS-ID of the containing class. Let only the check for missing overrides skip extensions, with a test.
2. The docs do not say that `check` does not report the refusals of ABSTRACT and UDT058. `check` lowers no program, so this is so for STATIC and the others of METHOD-ID as well. One sentence in docs/using/methods.md (en, zh, ja).

UDT058 is asked for each pair of the same name, also when the superclass never invokes its PRIVATE method through SELF. The docs say the same ("a method with the name of a PRIVATE one of a superclass is refused"). What it stops needlessly is a PRIVATE method which its own class does not invoke, and a name in a data item could not be decided anyway. Accepted as it is.

Checked by reading:

- ABSTRACT: over several levels, a class between which overrides or is ABSTRACT itself, sources in any order, no PROCEDURE DIVISION in run, Java and compiled. A superclass not among the sources is not known and not refused; the docs do not say this, the Result does. That the PROCEDURE DIVISION is empty is not checked.
- UDT058: default, `measured` and `unguaranteed` in run, Java and compiled, at the METHOD-ID, before anything runs, with the same warning.
- GET / SET PROPERTY: names and headers are those of the page.
- SYNC: no way to a second thread was found. START of a thread is refused in the lowering, ThreadedCallback when a message is sent to it, CBL_THREAD_CREATE is no known program, and the tasks of CICS START come after the first one.
- PARTIAL: it is not on the page of METHOD-ID, and CLASS-ID with PARTIAL is refused on main already, so no correct PARTIAL class is stopped.
- zh and ja: the parts on PRIVATE were read and agree; the rest was not read again.

Not run: any test.

## Notes for others

- By reading: the same for IBM. `method_unit` takes only the nodes of METHOD-ID, so a modifier after the literal (not in the format of Enterprise COBOL) is ignored there; whether `check` reports it was not looked at.

---
id: T0811
title: Graph - ids of overloaded methods lose the type of a parameter written with AS ("?" and "?~2" instead of the types)
state: merged
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.4
progress: 100
actual_min: 27
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: [T0488, T0806]
claims: [crates/cobaltite-graph/src/ids.rs]
commits: [cc315d44c]
---

## Brief

By reading: `signature` looks for `asTypeName` inside `arg`, the grammar puts it beside `arg`. The indexer keys on these ids: with `?~2` the id depends on the order of the methods. Confirm, correct, pin with tests; docs of the ids. Patch T0811.patch on top of T0806.patch.

## Time

- 2026-12-27 08:40 → 2026-12-27 08:45 grammar-engineer (with the return of T0806)
- 2026-12-27 08:47 → 2026-12-27 08:55 grammar-engineer (return)
- 2026-12-27 08:56 → 2026-12-27 08:58 grammar-engineer (indexers and iterators)

## Log

- 2026-12-27 10:22 grammar-engineer: tested and committed as cc315d44c (branch t0487-mf-gaps).
- 2026-12-27 08:40 pm: created from the report of T0488 and dispatched, code first.
- 2026-12-27 08:45 grammar-engineer: code, tests and docs written; review by reading, then needs EC2 (nothing compiled or run).
- 2026-12-27 08:55 grammar-engineer: the return done, patch refreshed (nothing compiled or run).
- 2026-12-27 08:58 grammar-engineer: parameters of indexers and iterators in the ids, patch refreshed; blocked: needs EC2 (nothing compiled or run).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Tests on EC2, 2026-12-27: each commit green with kg, grammars, parser, semantics, interp, graph and cli analyze_sources + graph; at the last of the four also check --workspace --tests without warnings, cli coverage, project, settings, rules manual_pages + docs_contents, golden full (cobol85 510/510, cobol85_pp 459/459). NIST not run (batch). Methods of a class body are under CLASS-OBJECT in the ids; the expectations of the new tests were wrong, not the code. The indexer has to write a new base layer (format 19).

Uncommitted in the worktree. Patch C:/Users/lhttjdr/.cobaltite/patches/T0811.patch, on a82af35a5 + T0800 + T0488 + T0806; applies also with T0791 and T0802 before T0806.

- Confirmed: byReference, byValue, byOutput and params of the USING phrase have `arg` and then `asTypeName` as siblings (Cobol.kg), so the type was always "?". `signature` now takes the AS phrase that follows the parameter.
- Second defect of the same place: parameters in parentheses after the method name (`formalParameter`) were not read at all, so such overloads were show(), show()~2. They are in the signature now; without a phrase BY VALUE (Method Signature of Visual COBOL 12.0, 7q~YZ3dnYR3rTZvKOxVlJA).
- The type is written in upper case with one space between words (BINARY-LONG UNSIGNED), [n] or [ANY] for OCCURS. TYPE stays as written, so `AS TYPE X` and `AS X` differ. RETURNING is not in it, in both headers.
- Other readers: asTypeName is named nowhere else. prototypes.rs and calls.rs of semantics and the ir walk all children or read direct children, which is right.
- Format 18 → 19, as d851b2859 did when ids changed: base layers of 18 are refused, so the indexer must write a new base layer. lib.rs, tests/graph.rs, docs in three languages.
- Outside the claim: crates/cobaltite-graph/src/lib.rs (FORMAT), apps/cobaltite-cli/tests/{analyze_sources,graph}.rs, docs/{,zh/,ja/}ai/graph-export.

Test: overloads_have_the_type_after_as_in_both_headers_guid_c37c8ac1 (both headers, each in two orders, RETURNING).
- After the review:
  - FOR is in the id, only where written: `CHECKALARM(BINARY-LONG) FOR TYPE IALARM1`. Also for indexers and properties, whose pages have the same pair (hpb6irkJFZ4S1uqBlYGNUQ, dLahgtQ6pP8hqfYP2Yzl2g).
  - Type parameters (USING T) are left out: neither the generic page (oYk5~qKmqOPv4yHTvyxJdw) nor Method Overloading (NA_6Z8fFxZ1rJTHmn9~gng: number, type and passing mode of the parameters, return type) tells of two methods which differ only there. Pinned as ~2, in the docs.
  - USING without a phrase in an EXTENSION method is V:.
  - (REFERENCE A .. B ..): not settled by the pages here; a phrase is for its own parameter alone. docs/evidence/README.md has both sentences and what was searched (HTML pages here, not the web).
  - AS TYPE X / AS X and the old coverage files: in the docs, three languages.
  - The default of extension methods elsewhere: semantics (calls.rs headers, prototypes.rs) reads modes of programs and prototypes only, not of methods. The ir refuses parameters with AS.
- Indexers and iterators have their parameters in their ids: `INDEXER(V:BINARY-LONG) FOR TYPE I1`, `EVENS(V:STRING)`; without parameters the name alone (`EVENS`). BY VALUE without a phrase (COBCH1666). `signature` reads the header of an indexer in procedureDivisionHeader, never that of an accessor.

New tests: using_without_a_phrase_is_by_value_in_an_extension_method_7q_yz3dnyr3rtzvkoxvlja, members_for_two_interfaces_have_the_interface_in_their_ids_l_sgazftlui2b4yrxcgbda, type_parameters_are_not_in_the_id_oyk5_qkmqopv4yhtvyxjdw, indexers_and_iterators_have_their_parameters_in_their_ids_hpb6irkjfz4s1uqblygnuq. Changed: indexer_property_and_iterator_have_names_guid_de841ef9.

To run on EC2: `-p cobaltite-graph`; `-p cobaltite-cli --test analyze_sources --test graph --test coverage --test project --test settings`; `-p cobaltite-rules --test manual_pages --test docs_contents`; check --workspace --tests.

### Review

2026-12-27 08:49 reviewer (by reading; nothing built or run): RETURNED. The AS types and the parameters in parentheses are read right; two points to settle before the ids change this once.

1. Valid overloads still share an id: FOR is not in it. The manual's own class (Visual COBOL 12.0, L~sgAzfTLui2B4yRxcgBDA; GUID-09EFFEEC) has "method-id checkAlarm for type IAlarm1." and "method-id checkAlarm for type IAlarm2.", both USING atime AS BINARY-LONG: CHECKALARM(BINARY-LONG) and CHECKALARM(BINARY-LONG)~2, by their order. Put the interface of FOR into the id, with this class as the test in both orders. The type parameters of a generic method (USING T, or [T] after the name) are not in it either: Min and Min USING T with equal parameters collide; no page read here tells whether that is valid. The comment of program_ids ("only for methods with the same signature, which the compilers do not accept") is then to be corrected.
2. The default of USING is wrong for extension methods. The page the patch cites (7q~YZ3dnYR3rTZvKOxVlJA) goes on: REFERENCE by default "except in extension methods where they are passed by value". METHOD-ID m EXTENSION with USING A AS STRING gives m(STRING), must be m(V:STRING). Code, test and the sentence in the docs (three languages).
3. Doubt: (REFERENCE A AS STRING B AS STRING) in parentheses gives B as V:. The page has VALUE for the header by default, and also "by reference by default, except where the previous parameter ... is not a reference parameter". No test and no word in the docs: say which reading is taken.
4. AS TYPE X and AS X: keep them apart, no defect. X alone can be a class-name of the REPOSITORY, which may stand for another type (lhcpro of Net Express 5.1: Class dictionary is "System.Collections.Generic.Dictionary"), TYPE X is the name of the type. The docs do not say that the ids differ: add it. BINARY-LONG and BINARY-LONG SIGNED differ too (same sentence).
5. Minor: a coverage file has no format number, so counts added to a file of before keep the old ids of these methods beside the new ones. One line in the docs, or accept.

Checked and right:
- asTypeName is the sibling after arg in all four groups of USING; formalParameter is a direct child of methodIdParagraph; RETURNING is left out in both headers; OCCURS, PARAMS and BY phrases as the grammar has them.
- Layout, case, commas and the order of the methods do not change an id, apart from point 1.
- The graph has no edge from INVOKE to a method, so there is no second id to agree. Coverage takes program_ids_in, the same function.
- 18 to 19: lib.rs, the key of a unit and the check of the base layer use the constant; graph.rs refuses 18; 15 places in the docs, en, zh and ja. No other place names 18.

2026-12-27 08:56 reviewer, second look at the patch of 08:55 (by reading; nothing built or run): RETURNED, for the parameters of indexers only. The points of the first review are closed.

- Indexers: the parameters go in now. No page read forbids two in one class, and the messages of Enterprise Developer 9.0 tell indexers by their signature: COBCH1602 (an indexer needs at least one parameter), COBCH1603 ("no indexer with a suitable signature" for a name), COBCH1834, 1837, 1838 and 1841 (they name the indexer by "indexer signature"). The page itself (hpb6irkJFZ4S1uqBlYGNUQ): "Indexers resemble properties except that their accessors take parameters".
  - Form: INDEXER(V:BINARY-LONG) FOR TYPE I1. Without a phrase take V: too: COBCH1666 allows no reference parameter in iterators, properties and indexers, so "USING I" (the interfaces of that page) and "USING BY VALUE I" should have one id.
  - In the code: the USING of an indexer is in the node procedureDivisionHeader of propertyDefinition, not in procedureDivision/header; signature() as it stands finds nothing there, or the procedure division of an accessor. Parameters in parentheses are in propertyIdParagraph.
  - Tests: two indexers which differ in the type only, both orders; both ways to write the parameter; members_for_two_interfaces... and indexer_property_and_iterator... get the new ids. Docs in three languages.
- Iterators: same step, as they take a signature too (7q~YZ3dnYR3rTZvKOxVlJA lists them, COBCH0995: parameters BY VALUE). No page shows two of one name; the parameters in the id, only where there are any, cost nothing now and leave EVENS as it is.
- Point 1: FOR is in, for methods, indexers and properties, both orders tested. Type parameters left out: right, NA_6Z8fFxZ1rJTHmn9~gng counts number, type, passing mode and return type only.
- Points 2 to 5: EXTENSION gives V: until a phrase is written; the reading of (REFERENCE A .. B ..) has its sentence of the page, a test and the evidence note; AS TYPE X and the coverage file are in the docs, en, zh and ja alike.

## Notes for others

- For a task (by reading, not run): `method_of_micro_focus` in crates/cobaltite-ir/src/objects.rs looks only at the nodes of METHOD-ID (`nodes`), and EXTENSION, STATIC, ABSTRACT, OVERRIDE, FINAL, SYNC and the access modifiers are words. So `METHOD-ID m EXTENSION` in an OBJECT paragraph seems to be lowered as if the word were not there, with USING by reference. It should refuse them or do what they say.

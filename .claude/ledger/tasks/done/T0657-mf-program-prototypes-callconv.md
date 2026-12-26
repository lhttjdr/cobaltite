---
id: T0657
title: Micro Focus - program prototypes (IS PROTOTYPE), for call conventions
state: merged
priority: high
owner: manual-researcher
size: M
estimate_h: 1
depends: [T0595]
started: 2026-12-26 12:25
finished: 2026-12-26 12:42
actual_min: 17
progress: 100
updated: 2026-12-26 12:42
---

## Brief

A source with a prototype (PROGRAM-ID ... IS PROTOTYPE) is refused whole ("PROTO is not a program", seen in the review of T0595). It is valid Micro Focus code, and it is what allows nonnumeric RETURNING items in headers with call convention 1024 (sjz1742952238557). Research first: the pages of prototypes (syntax, checks of CALL against them, conventions, versions), what of it run needs; then split into tasks.

## Time

- 2026-12-26 12:25 → 2026-12-26 12:42 manual-researcher (17 min)

## Log

- 2026-12-26 11:12 pm: created from T0595.
- 2026-12-26 12:25 pm: research dispatched (no box needed).
- 2026-12-26 12:25 manual-researcher: started; read the ledger rules, grep of prototype in reference/ and crates/.
- 2026-12-26 12:42 manual-researcher: pages of 1.0 to 12.0 read, 2.3 U2 checked page by page, messages, ISO FCD 2001, code read; web searched. progress 100% = every question of the brief answered or listed as open.

## Result

No code, no tracked file changed, no build. Pages by ID; "2.3 U2" is `visual-cobol-2.3-u2-ja` (production is COBOL Server 2.3J U2).

### Conclusion

Micro Focus has two kinds of prototype, and they work differently. Both are refused today with the same message.

| | Call prototype `PROGRAM-ID. X IS EXTERNAL.` | Program prototype `PROGRAM-ID. X [AS "lit"] IS PROTOTYPE.` |
| --- | --- | --- |
| Origin | Micro Focus only | ISO 2002, taken over by Micro Focus |
| Levels | 10 (COBOL 3.2, behind EARLY-RELEASE) and all later; Server Express 1.0 on | 12 on (Net Express 4.0, Server Express 4.0 SP1, Mainframe Express 3.0); not in the books of Net Express 3.0/3.1 and Server Express 1.0, 2.0, 2.2 SP1 |
| Applies to | `CALL literal` whose name matches; nothing else | `CALL [x AS] prototype-name` with `PROGRAM prototype-name` in REPOSITORY |
| Header | format 2: also typedef-names, ANY, DELIMITED, REPEATED | format 1, as an ordinary program |
| ENTRY | yes, format 2, each a prototype of its own | ignored |

So the message of the brief ("IS PROTOTYPE") is the rarer kind. What the manuals teach, h2cpy writes and cblproto.cpy holds is IS EXTERNAL. Do that one first.

### Evidence

1. Syntax and place
   - PROGRAM-ID formats 3 and 4: HRLHLHPDFX02 (ED 2.1 en, 2.3 U2 ja, 11.0 ja), lhpdfx02 (SE 4.0 SP1 to 5.0; diagrams lhpdfx08, lhpdfx20), 12.0 `~fgbAO6znzxBVHgEgoXnOg`. Format 3: "names the call prototype that will be used during syntax checking to determine the validity and nature of CALL literal statements".
   - Place: "call-prototypes and function-prototypes and program-prototypes must precede all other types of source units" (HRLHLHPDF101). Several are allowed (diagram lhpdf111). Usually in a COPY before the program: HRLHLHEXAM02, HHCLCHCALL12, HRLHLHCPRO01U905.
   - END PROGRAM is required for both (diagrams lhpdf112, lhpdf119). Division headers can be left out (HRLHLHEXAM02).
   - Only the LINKAGE SECTION, the header and (EXTERNAL) the ENTRY statements count, the rest is ignored (HRLHLHPDF101, general rules). "In a call prototype the Procedure Division is never executed" (HRLHLHPDF601).
2. Which CALL: "If the CALL statement specifies literal-1 (but not if it specifies identifier-1 or procedure-pointer-1) ... with a name that matches literal-1" the number, the type and the call convention are validated (HRLHLHPDF804, 2.1 en and 2.3 U2). A CALL by item or pointer is not checked and gets nothing from the prototype.
3. Checks and what is derived, header format 2 (HRLHLHDPF602 = lhpdf602; 12.0 `nAvcVc2Zj5NoLBO1rRkdHg`), ENTRY the same (HRLHLHPDF902):
   - Convention: one in the CALL must match; without one the CALL takes that of the prototype.
   - Number: equal, but for REPEATED (0 to infinite if no range).
   - BY REFERENCE or CONTENT needs REFERENCE in the prototype, VALUE needs VALUE. Without a phrase the parameter takes that of the prototype, also after an explicit BY phrase of an earlier parameter ("This rule overrides ...").
   - Numeric, pointer, index: "the same data definition". Alphanumeric: alphanumeric and at least as long; groups count so (x2 of HRLHLHEXAM02). ANY: any class.
   - RETURNING or GIVING on both sides or neither, with the same data definition.
   - DELIMITED: the CALL passes a copy with x"00" after the last non-space, with BY SIZE after the whole item. Only alphanumeric.
   - OMITTED passes NULL for a BY REFERENCE parameter (HRLHLHEXAM02; HRLHLHPDF804: "subject to the type checking of call prototypes as a BY REFERENCE parameter").
   - A numeric literal takes the size of a BY VALUE parameter: `99` for PIC 9(4) COMP-5 is "by value 99 size 2" (HRLHLHEXAM02, example 4).
4. Mismatch
   - An error at compile time: "If there is an explicit mismatch, an error is given" (HRLHLHCPRO01U905). Shown as `*1059-E` (HHCLCHCALL12 of 2.3 U2, prcall 2.8 of SE 2.0).
   - Messages COBCH1056 (convention), 1057 (BY phrase), 1058 (too many), 1059 (type), 1060 (DELIMITED), 1061 (too few), 1062, 1063; 12.0 also 1698, 1956, 1964, 2400.
   - E does not stop code: "コンパイラ側で、ユーザの意図を推測します", and programs with E can be run (emsynt 2.1 of SE 4.0 SP2; HRERRHSERR02). `cob` stops at S by default (BKCYCYFLAGS001F029, evidence of T0412). So production can hold programs which break their prototype. What code they get is not said.
5. Directive PROTOTYPE (HRCDRHCDIR7K)
   - RELAXED (default): BY VALUE and RETURNING items of COMP, BINARY, COMP-4, COMP-5, COMP-X may differ in size (1 to 4 bytes, 1 to 8 on 64 bits), cut if too large. NORMAL: these exactly. Both derive from the prototype.
   - STRICT: exact, nothing derived; no phrase means BY REFERENCE, no convention is an error.
   - OPTIONAL, REQUIRED and the severity are only on the pages of 6.0 to 11.0, not 2.1 to 5.0: production has the level alone. Cobaltite takes them at every level.
6. Typedefs: those of a call prototype can be used in all later source lines (HRLHLHPDF40P, HRLHLHCPRO01U954); a parameter can be a typedef-name. In the CALL there is no special TYPEDEF rule: an item of `USAGE typedef-name` simply has the same data definition (HHCLCHCALL15). Already done in Cobaltite (`types_of_a_call_prototype`, `types_as_parameters_of_a_call_prototype_hrlhlhexam02`).
7. Convention 1024
   - Set by the mnemonic-name of the prototype (SPECIAL-NAMES, HRLHLHEXAM02) or by DEFAULTCALLS (HRCDRHCDIR2M).
   - sjz1742952238557 (ED 12.0): nonnumeric RETURNING in a header is "not permitted unless there is a prototype that specifies the RM call-convention (1024)"; it also names "a prototype for SYSTEM that specifies the 1024 call-convention". The page does not say which kind of prototype.
   - This implies a prototype of the program itself in the source of the program.
8. Program prototype (IS PROTOTYPE)
   - CALL format 2 (HRLHLHPDF804, diagram lhpdf829): the name must be in REPOSITORY. An argument without a phrase is BY REFERENCE, or BY CONTENT if it cannot be a receiver, or BY VALUE as the parameter is. OMITTED needs OPTIONAL. Conformance: HRLHLHPDF620S001 to S008, stricter (same PICTURE, USAGE, SIGN ...).
   - BY CONTENT and BY VALUE convert as COMPUTE, SET or MOVE do (HRLHLHPDF620S005, HRLHLHDPF602).
   - REPOSITORY (HRLHLHPDF206): the prototype or definition earlier in the source counts, else the external repository (.rdf files), which Cobaltite does not have.
   - `USAGE PROGRAM-POINTER program-prototype-name` restricts a pointer (HRLHLHPDF40Q).
   - Differences from ISO (FCD 1989:2001, 10.5.2, pp. 174-175): ISO has no IS EXTERNAL; it demands equal signatures of a program and its prototype, Micro Focus says so only for functions; ISO limits the divisions of a prototype, Micro Focus ignores the rest.

### Points no manual settles

- P1: what runs after a mismatch (E: the compiler assumes something not told).
- P2: a prototype and a definition of the same name in one source: whether the definition is checked, and what a difference does.
- P3: two prototypes for one name, or an ENTRY with the name of another prototype.
- P4: a prototype after a program ("must precede"): the message and the effect.
- P5: parameters of a class the rules do not name (alphabetic, edited, national, object), and a numeric literal for a numeric BY REFERENCE parameter (COBCH1064 "Illegal use of literal" has no text).
- P6: DELIMITED without BY SIZE. The general rule says after the last non-space; HRLHLHEXAM02 example 9 puts x"00" at byte 21 of PIC X(20). They differ when the item ends in spaces. Proposal: follow the general rule, which is the normative text. An item of spaces only stays open.
- P7: CALL "X" without AS while X is only an IS PROTOTYPE. The check of CALL literal names only programs with EXTERNAL, so read as unchecked; no page says so directly.
- P8: whether 1024 for a header needs EXTERNAL or PROTOTYPE, and whether the signature must match too.

### Code today

- Refusal: crates/cobaltite-ir/src/lower.rs:370. Every unit of the source is lowered and one that has no heading fails the whole. `heading` is only found for programDefinition, class, method.
- A run starts with `programs[0]` (crates/cobaltite-interp/src/lib.rs:264), which would be the prototype. The lowered list keeps the order and indexes of the model ("one for each, in the same order", lower.rs:189), so a prototype cannot just be dropped.
- Semantics: summarize() and headers() read only programDefinition (calls.rs:897, 1421), so prototypes are invisible to CALL checks. Typedefs are done (build.rs:232, resolve.rs:828).
- Grammar takes everything: programPrototype, callPrototypeDefinition, header and ENTRY with ANY, DELIMITED, REPEATED, `CALL x AS name`, NESTED, programSpecifier. One gap: IS PROTOTYPE is taken for MF at all levels, the books have it from 12.
- CALL AS and NESTED: not handled by `call()` in crates/cobaltite-ir/src/calls.rs:543, by reading only.
- Tests that pin the refusal and must change: micro_focus.rs `invoked_in_a_call_prototype_...uca017...` (interp), the same in cobaltite-java, apps/cobaltite-cli/tests/unspecified.rs `java_warns_as_run_does_uca017_...`.

### Proposed tasks

Estimates are agent minutes for code, tests and docs without the box, guessed from T0595 (51 min for a larger task); no other basis. New points after UCA022 (used in the T0595 worktree).

1. **A. A source with prototypes runs** (high, S, 30 min; after T0595). Prototypes of both kinds are not run; the run starts with the first real program; run, compile, Java. Until C is done, a CALL literal that matches a call prototype is refused if it would get something from it (no BY phrase where the prototype has VALUE, DELIMITED, another convention, a literal BY VALUE), and so is an IS PROTOTYPE program used by CALL AS. Files: ir/lower.rs, interp/lib.rs, llvm, java, the three tests above. Pages: HRLHLHPDF101, HRLHLHPDF601, HRLHLHEXAM02.
2. **B. CALL checked against call prototypes** (high, M, 50 min; after A). Signatures in semantics (header and each ENTRY), match by CALL literal, errors for convention, phrase, number, type, RETURNING, DELIMITED; RELAXED rules; points P1, P3, P4, P5. `run` refuses at P1. Files: semantics/{calls,ids,lib}.rs and a new prototypes.rs, unspecified/calls.toml. Pages: HRLHLHDPF602, HRLHLHPDF804, HRLHLHPDF902, HRLHLHCPRO01U905, HHCLCHCALL12, HRLHLHEXAM02 examples 1 to 10.
3. **C. What the CALL takes from the prototype, run** (high, M, 50 min; after B). BY phrase, size of literals BY VALUE, convention, DELIMITED copy, OMITTED, REPEATED, ANY; P6. Files: ir/calls.rs, interp. Pages: HRLHLHDPF602, HRLHLHEXAM02, HRLHLHPDF804.
4. **D. The same compiled and in Java** (high for compiled, medium for Java, M, 40 min; after C). Most comes with the IR; Java and cross-check tests are the work. Pages as C.
5. **E. 1024 through a prototype** (high, S, 25 min; after C and T0595). The refusal of nonnumeric RETURNING headers of T0595 is lifted when a prototype of the program specifies 1024; a CALL takes 1024 from its prototype; P2, P8. Files: ir/conventions.rs, calls.toml. Pages: sjz1742952238557, HHMXCHMIXL19, HRCDRHCDIR2M.
6. **F. PROTOTYPE directive** (medium, S, 25 min; after C). NORMAL and STRICT executed; REQUIRED, OPTIONAL and severity from level 21 only. Files: rules/options.rs, mf_directives.rs, semantics. Page: HRCDRHCDIR7K of 2.3 U2, 5.0 and 6.0.
7. **G. IS PROTOTYPE with CALL AS and REPOSITORY** (medium, M, 50 min; after C). Prototype or definition in the same source; the external repository is refused; NESTED; P7; IS PROTOTYPE from level 12 (grammar: golden run). Files: Cobol.kg, semantics, ir/calls.rs. Pages: HRLHLHPDF804, HRLHLHPDF206, HRLHLHPDF620S001 to S008, HRLHLHPDFX02, HRLHLHCLANU059.
8. **H. cblproto.cpy and cbltypes.cpy** (medium, S to M; after C). Programs copy them (HHCLCHCALL17), Cobaltite does not have them. First find which types the pages of the library routines give.

A alone unblocks sources whose CALLs give everything themselves; A to C are needed for typical prototype code.

### Text for docs/evidence/README.md (en; zh and ja in the commit of task A)

```
<a id="mf-prototypes-t0657"></a>
## Micro Focus: call prototypes and program prototypes (T0657, 2026-12-26)

Micro Focus has two kinds. A call prototype (`PROGRAM-ID. X IS EXTERNAL.`) checks and completes each `CALL literal` of its name or of its ENTRY names. A program prototype (`IS PROTOTYPE`, from level 12) is used only by `CALL ... AS` with REPOSITORY.

- Syntax and place: HRLHLHPDFX02, HRLHLHPDF101 (diagrams lhpdf111, lhpdf112, lhpdf119, lhpdfx20 of Server Express 4.0 SP1), HRLHLHCPRO01U905.
- Rules of a CALL: HRLHLHDPF602 format 2, HRLHLHPDF804, HRLHLHPDF902; examples HRLHLHEXAM02 and HHCLCHCALL12 to 15 and 17; the same in 2.1 (English), 2.3 Update 2, 11.0 and 12.0.
- PROTOTYPE: HRCDRHCDIR7K; REQUIRED, OPTIONAL and the severity only on the pages from 6.0 on.
- A mismatch is an error of level E (HHCLCHCALL12), after which code is still made (emsynt 2.1 of Server Express 4.0 SP2). No page says what that code does.
- Not settled: a prototype and a definition of the same name in one source, two prototypes of one name, a prototype after a program, parameters of a class the rules do not name, DELIMITED for an item of spaces only, which kind of prototype sjz1742952238557 means.

Searched without result (2026-12-26):

- Local: lrpdfx, lrpdf2, lrpdf6, lrpdf8 of Server Express 1.0, 2.0, 2.2 SP1 and Net Express 3.1 (no IS PROTOTYPE); all pages of 12.0 with "prototype"; the 12.0 messages (`toc.json`): COBCH1056 to 1064, 1698, 1871, 1956, 1964, 2398, 2400, 2401 were opened, most have no text beyond the title.
- docs.rocketsoftware.com, search API: "program prototype PROGRAM-ID IS PROTOTYPE", "call prototype IS EXTERNAL", "COBCH1059 parameter not consistent prototype", "PROTOTYPE directive REQUIRED": only the pages above. Three more queries on the open points gave nothing readable.
- amc.rocketsoftware.co.jp: VC23U2/Eclipse HHCLCHCALL12 to 15 and 17 answer 200, HHCLCHCALL16 is not there. microfocus.com: sx51 prcall 404, vc50 GUID-B9DF8B87 444.
- Web: Google 429 (Playwright); Bing, with curl and Playwright, results unrelated to the query; DuckDuckGo a challenge; Yahoo! JAPAN in English and Japanese only the known pages; WebSearch only contents pages and release notes; community.rocketsoftware.com no readable result.
```

Pages to put into reference/ with that commit (fetched, in C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0657/): `23-HHCLCHCALL12, 13, 14, 15, 17.html` from https://www.amc.rocketsoftware.co.jp/manuals/VC23U2/Eclipse/, and the COBCH pages in `msg/` from docs-be.rocketsoftware.com/bundle/vcedmessages_rg_120/page/.

Not searched: Chinese queries, and the Wayback Machine.

## Notes for others

- T0595: its refusal of nonnumeric RETURNING headers with 1024 stays right until task E; until then a prototype cannot lift it.
- 2026-12-26 12:42 pm: research accepted (17 min); the code is T0677 to T0683. The evidence text and pages go in with T0677; this file moves to done with it.
- 2026-12-26 17:26 pm: the downloads are kept in C:/Users/lhttjdr/.cobaltite/pending-reference/T0657 until they go into reference/ with the first code task.
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.

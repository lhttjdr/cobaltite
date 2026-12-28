---
id: T0959
title: Graph - paths of XML PARSE procedures and HANDLE CONDITION are missing
short: 图：XML PARSE、HANDLE CONDITION 路径
state: running
priority: high
size: M
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0959-handler-paths
branch: t0959-handler-paths
depends: [T0923]
updated: 2026-12-29
claims: [crates/cobaltite-graph, crates/cobaltite-semantics/src/flow.rs]
progress: 90
batch: 294
---

## Brief

Paths lost without a word in the exported graph (review of T0923; `known.tsv` lines 2 and 3, `handlers`):

- XML PARSE: the processing procedure runs again for the next event; the graph has no way back (`markup-xml-ibm`).
- HANDLE CONDITION: a write between HANDLE and the failing command does not reach the label (DFL-049, `defect`).

Add the edges, take the lines out of known.tsv, so that the comparison with real runs proves them. Correct the sentence "no edges yet" of docs/ai/graph-export/README.md (en, zh, ja).

## Design

- XML PARSE: control returns to the parser after each event (Enterprise COBOL 6.4 LR, pp. 491, 493), and the parser may read identifier-1 again (END-OF-INPUT). In flow.rs the PERFORM of the processing procedure goes on to the XML PARSE statement too, case `loop`; out stays `return`.
- CICS: a new module of cobaltite-graph. The edge leaves the command which fails, no longer the HANDLE. Which settings may be active at a command is a forward analysis over the nodes (facts: condition or key, action, how many PUSH above it), repeated until the new edges bring no further ones. `flow.rs` keeps its simple way for check and lint (what can be reached is the same).
- Which command raises which condition: a table from the `Conditions:` lines of the Application Programming Reference (296 forms). A command which the table lacks (SPI) can raise any.

## Cases

APR = CICS TS 5.3 Application Programming Reference SC34-7402-00, APG = Application Programming Guide SC34-7401-00 (printed pages). Rows DFL-341 on.

| Case | Expected | Page |
| --- | --- | --- |
| HANDLE CONDITION c(L), a write, a command which can raise c | edge from the command, not from HANDLE; the write reaches L | APR 318 |
| Command before the HANDLE | no edge | APR 318 |
| RESP, NOHANDLE on the command | no edge to the labels of conditions | APR 319, APG 361, 365 |
| A second HANDLE for c | only the new label | APR 318 |
| HANDLE c without label, ERROR(L) active | c does not go to ERROR | APR 318 |
| IGNORE CONDITION c, ERROR(L) active | c goes on | APR 320 |
| Condition which the command does not have | no edge | `Conditions:` of the command |
| ERROR(L) | from each command with a condition which nothing names and whose default is an abend | APR 318, APG 365 |
| PUSH, POP, two PUSH and one POP | nothing active after PUSH; as before after POP | APR 418, 424 |
| HANDLE in a branch, in a performed paragraph | may be active: edge and `next` | as above |
| The label's own commands while HANDLE is active | edge to the label again | APG 360 |
| HANDLE AID key(L), ANYKEY(L) | from RECEIVE and RECEIVE MAP only; what they received reaches L | APR 316, APG 819 |
| Key without label; RECEIVE with RESP | no edge | APR 316, APG 366, 819 |
| HANDLE ABEND LABEL(L), ABEND | edge `cics:ABEND`; none for ABEND CANCEL | APR 314 |
| HANDLE ABEND, another command which can fail, with RESP too; LINK (the linked program abends) | edge | APR 314, APG 372 |
| HANDLE ABEND CANCEL, PROGRAM; RESET | none; again | APR 315 |
| In the label the exit is not active until RESET | no edge; edge after RESET | APG 372 |
| Program check at a statement which is no command | no edges (each statement would be a block); told by `unknown` of the HANDLE ABEND | APG 372 |
| CALL of a program which fails | none: its handles are its own (CBLPSHPOP) or it is an error | APG 27 |
| RETURN, XCTL with a condition | edge, no `next` | APR 547 |
| XML PARSE: a value left for the next event, THRU, identifier-1 changed in the procedure, a procedure which never returns | back to XML PARSE; the write reaches; nothing after | LR 491, 493 |
| run, compiled, Java, check, lint | do not apply: they do not read this graph; the comparison with runs loses its lines `handlers` | |

## Log

- 2026-12-29 05:10 runtime-engineer: started; pages read, table above. Found on the way: HANDLE ABEND CANCEL and then RESET. APR 315 says that RESET reactivates a cancelled exit; control.rs of cobaltite-description forgets it at CANCEL (not measured, no claim of this task)
- 2026-12-29 05:14 runtime-engineer: written, uncommitted, not built: `handles.rs` and `cics_conditions.tsv` (228 commands) in cobaltite-graph, `with_handles` in control.rs, XML PARSE in flow.rs, `unknown: ["abend"]`, FORMAT 22, DFL-341 to 366, docs in three languages, `handlers` out of known.tsv. First run on i-0cd464944c086fd77 at 05:45
- 2026-12-29 05:46 runtime-engineer: worktree on batch292 de77d60b7, still uncommitted (stash bcb4dc084 is a copy). The 05:45 run did not start (machine gone); first build on i-02ce7c4a7bf3fb690 after the NIST run of T0888
- 2026-12-29 05:55 runtime-engineer: 6686d7c16 on de77d60b7. Green: cobaltite-semantics, -lint, -graph; rules manual_pages, design_cases, docs_contents; cli graph, graph_cases, flow_trace (without the lines `handlers`), analyze_output, lint, lint_cics, lint_file, with_data, json, semantics. Precheck and the time of big programs run

## Time
- 2026-12-29 05:10 → (open) runtime-engineer

## Result

## Notes for others

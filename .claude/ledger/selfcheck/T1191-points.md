# T1191 review points (corrected by the checker of the study, 2026-12-30)

From studies/T1191.md and selfcheck/T1191-matrix.tsv.

P1 Each kind of CALL of the matrix has a row, for `find` and for `export`, with `run` as the control in the same test (HRLHLHCLANU008, HRLHLHPDF804).
P2 The rule is taken from cobaltite-semantics (`within`), not written a fourth time; `within` gives each name with what it finds, in order, and only a program with a parent counts as contained.
P3 A separate INNER beside a contained one: MAIN gets the separate one, OUTER its own.
P4 Two programs INNER in two files: `find callees INNER` and `find path` do not mix them; the output says which is which.
P5 COMMON, RECURSIVE, INNER calling itself, SIB beside it; GnuCOBOL finds a contained program inside itself always.
P6 A CALL of an item with several values, one contained and one not: `found` and `known` of each row; `unknown` as documented.
P7 LINK and XCTL reach no contained program.
P8 Names in lower case, after AS, with CASE, ENTRY: as T1221 has them.
P9 `external.csv` has no program which the CALL reaches in its own file, and still has those which it cannot name.
P10 The columns: old readers still find the old ones in their places; compatibility page in en, zh, ja.
P11 `called_from`: the desktop runs with the separate program where a file already taken has a contained one of the name.
P12 Language server: go to definition from MAIN does not end in a contained program which it cannot name.
P13 An index kept before the change is made anew.
P14 `export` into the folder of an earlier version is not refused by the new first row (`Made::Shape`).
P15 `call-graph.csv` tells two callers of one name apart; `find` takes OUTER/INNER.

## Design review, round 1 (9ba84f44b, 2026-12-30): RETURN. Programs in ~/.cobaltite/scratch-moved/T1187/review

P16 (cause: refusal) "The old columns, without the end of the line" lets export write over a table of somebody else. Tried: calls.csv with a tenth column `owner` is refused today; by the design it is lost. Ask for one of the two WHOLE first rows, line end included. IDX-023 with that program, for calls.csv and call-graph.csv.
P17 (cause: question) `find path MAIN INNER`, where MAIN calls INNER and only OUTER contains one: the page says both that INNER stands for each program of the name and that a name without file can be the end of a chain. Today MAIN, INNER, status 0. Say which, with a row; and `find path MAIN OUTER/INNER` beside it.
P18 (cause: question; missing dimension: the program AROUND is there twice) OUTER with INNER in two files (iy): both are OUTER/INNER, so call-graph.csv joins their rows, and find callers/callees OUTER/INNER gives both. A row, and the limit named in the page and the guide.
P19 (cause: claim) Rows without a value: IDX-008 "IBM as Linker::find has it" (is_seen_inside: only with RECURSIVE), IDX-012 "as run". Write what is expected.

## Design review, round 2 (216a11914, 2026-12-30): PASS. P16 to P19 answered. Binding for the code: the guide (en, zh, ja) names the limits of IDX-032, 033 and 034.

## Code review, round 1 (staged diff on f17d741d8 with the change for "A/B", 2026-12-30, by reading; nothing run in the pool): RETURN, P20 to the design. Programs in /tmp/claude-1000/s/880630107846/scratchpad/T1191-review (tried with the executable of main)

P20 (cause: reader; missing dimension: what is reached, a program or an ENTRY in a contained program; design silent) An ENTRY in a contained program. index.rs:62-80 writes it as `is_nested: false`, `around: []`; `Linker::find` reaches it as an entry of its unit (check tells CAL002 for the CALL of OUTER, not for that of MAIN). OUTER contains INNER with ENTRY 'E1'; OUTER and MAIN call 'E1':
  (a) MAIN: `found` is OUTER.cbl and the call is not in external.csv, though no scope reaches it: a call told as known which is not (as today, but against the first sentence of the guide);
  (b) OUTER: `contained` has E1 with OUTER, no ProgramEntry has that: `find path OUTER E1` had the chain and now ends with status 1; go to definition in the language server (analysis.rs:292) and the desktop (project.ts:176) had a place and now has none.
  `run` refuses such a source (HRLHLHPDF902 for Micro Focus; "not supported" for IBM and GnuCOBOL), check and the index do not. Design, Data: "`around` ... empty ... for an ENTRY" is wrong there. Proposal: is_nested and around of the ENTRY are those of its program. Rows for MAIN, OUTER, find path, definition.
P21 (cause: valid) A contained program whose literal has a space at its end, `PROGRAM-ID. "Inner ".`, called as "INNER" by OUTER: runs. `called` (index.rs:38) gives "INNER ", the header and the CALL "INNER". calls.csv is right, but `find path OUTER INNER` (a chain today) has none now, and neither definition finds it. Take the name of the program from one place, that of its entry (calls.rs, headers), for ProgramEntry, caller and around. Row.
P22 (cause: claim) "as in the ids of the graph" (project.rs, `within`; design/index.md, Steps 3; IDX-017; project.ts programLabel "as in the graph") is untrue for two: OUTER AS "XX" with INNER is program:OUTER/INNER in the graph (tried) and XX/INNER here, so `find callers OUTER/INNER` prints only the first row, status 0; a method is CLS/OBJECT/m in the graph and CLS/m here, so one of FACTORY and one of OBJECT with the same name are one. Correct the sentences; the guide (en, zh, ja) says that the name after AS counts, and a row has it.
B1 (binding, cause: told) The guide says "OUTER/INNER is the INNER in OUTER". Two levels down only OUTER/MID/INNER finds it; OUTER/INNER and MID/INNER print the first row only, status 0, which a tool reads as "no callers". Say that all programs around it are needed (guide in three languages; help text of main.rs if there is room). IDX-038 has MID/INNER for copybooks; OUTER/INNER beside it.
B2 (binding, cause: claim) selfcheck T1191-code.tsv, first line "tables, find, external and path all ask target()": find path asks the ends by ProgramEntry (project.rs, `asked`), which is where P20 and P21 break. Correct the line; add `reader` lines for each place which joins `contained` with ProgramEntry: path, analysis.rs programs, project.ts definers and callers.
B3 (binding) IDX-030 is measured in the first run and its figure put in the row; the state no-test does not stay without it.

## Design review of the correction (unstaged design/index.md and index.tsv, IDX-045 to 057, 2026-12-30): PASS. Programs in ~/.cobaltite/scratch-moved/T1191/review

P20, P21, P22 and B1 answered. Who asks for the name of an entry (searched `.entries`, `headers(`, `outside_name`, `letters_of_name`, `p.name`): Linker::find and `public` (check, lint, graph), prototypes.rs, return_code.rs:289, given.rs:319, graph lib.rs:541 and calls.rs:234. All of them compare it with the name in a CALL, which has no space at its ends, so each gets better or stays; the letters which count (`outside_letters`) had none before. Messages, ids of the graph and file names take `Program::name` or the id, not the entry, and stay. The run finds such a program in Micro Focus, IBM, ISO 1985 and GnuCOBOL (g1, g2, s1; in GnuCOBOL by the same letters alone, IDX-032). Binding for the code:
C1 graph lib.rs:541 asks `outside_name` or the id: take `entry_name` there too, so that there is one place. No result changes: today "OUTER " and "OUTER" differ, but then the first entry is taken, which is that of the header.
C2 `entries` of a Program in the graph loses the space: one line in the table of corrected results of docs/ai/graph-export/README.md (en, zh, ja), beside contained-calls.md.
C3 Two programs "Sepa " and SEPA in the project are two of one name now, as in the run ("there are several programs SEPA"): `found` has both files. One assertion.
C4 A row is `ok` only when its test has run: 045 to 049 and 053 to 056 say so already, and nothing has run yet. IDX-050 to 052 get their tests in this patch.

## Code review, round 2 (staged tree f1845ec1946f on f17d741d8, 2026-12-30, by reading): PASS
P20: an ENTRY has is_nested and around of its program, so `contained` and ProgramEntry agree in find path, the language server and the desktop; rows 045 to 052. P21 and C1: entry_name is the one name, asked by headers, index.rs and graph lib.rs (`called` there only picks the entry with USING; `own` stays for the ids). P22 and B1: guide in en, zh, ja, help text, comments and design say that the name after AS counts, that a method has its class alone, that the ids of the graph are others, and that all programs around are needed. B2: reader lines for the four places. C2: graph guide, format 28 in three languages. C3: in the test of IDX-053. IDX-057 is an honest limit, told in the guide.
Binding for the first run: B3, the figure of IDX-030 goes into the row; FORMAT 28 is one number for the batch (T1187, T1271), so the merge keeps one sentence in old_base_format_is_refused with all reasons.

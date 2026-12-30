# T1149 slices 1, 2 (69d7bab47), unit review: RETURN, one missing run
U1 `graph_warnings` and `library_routines` are in no log, though tests-for.py names them (units kept with --base; linkage_memory): run both on the tip. Green: passes without another review.
U2 The line in differences.tsv excuses Java: it stops at a CALL by an item with a short argument, run where the bytes are used: name it in the Result; T0048 (what a called program reaches) has that question.

# Code and design review (ad48cccc3ad07a4fe): RETURN. Decisions of the PM in bold
C1 Files of two dialects: MF with CASE has CALL "sub", an IBM file PROGRAM-ID. SUB (and the reverse): run shows `none`, check a false size error, the graph an edge; `letters` = None means any letters. **Correct it: run has the rule.** Rows both ways.
C2 UCA082 at `unguaranteed`: run takes the name as written, check and graph still use both readings; the guide's new line is false at that level. **Ask the level**; rows; guide.
C3 A base written before has no `letters` for an ENTRY: kept for an incomplete source it gives "E", CALL "e" becomes not-found. **Raise FORMAT** (a base of the old shape is refused with a clear message); a row.
C4 Compatibility page (en, zh, ja) does not name SCP003, SCP004 and says lint joins by letters; the diagnostics of the language server do use them, only its search does not. Correct both and the self-check line.
C5 A program beside an ENTRY of its name: run enters the program, `Linker::find` sees two and says nothing; the graph takes the program. **Correct `find` as the graph does it, if it is small; else a `defect` row and the limit in the design.**

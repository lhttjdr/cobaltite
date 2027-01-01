# T1350 review points (feasibility-checker, 2027-01-01)

From studies/T1350.md, "Feasibility". Programs: `~/.cobaltite/scratch-moved/T1350-feas/programs/`.

P1 Can a hidden place be made without saying whose it is? `counter` and `temporary` ask for it; is each static one static for a reason (EXHIBIT, reports, registers, `RETURN_CODE_NUMBER`)?
P2 `SaveFrame` and `RestoreFrame` in run and compiled use the storage of the activation, also `declared_counts` (emit.rs:1190): `frm` 06 in each, `secrec` 2 0 to 2 3.
P3 How long is the storage of an activation? `deepibm` (WORKING-STORAGE of 4 MB, 400 deep, no LOCAL-STORAGE) still shows DONE, in run and compiled.
P4 Rows for `idxls`, `idxlk`, `idxws` (stays shared), `srch`, `times`, `timesp`, `sfun`, `glb`, `lkempty`; MF and IBM; run, compiled, Java; a method (`cls`).
P5 Java: is the index new at each CALL when no item of LOCAL-STORAGE is used (`keep`, `lkempty`)?
P6 The conditions: LINKAGE for IBM only with RECURSIVE, THREAD or a method; LOCAL-STORAGE everywhere; EXTINDEX and WORKING-STORAGE unchanged; REENTRANT of a program which is not recursive told.
P7 GnuCOBOL: `gcls` 1 2 2, measured with cobc 3.2.
P8 The guide tells who loses the index between two CALLs (`keep`), quotes the message, and its remedy was tried; `Changed-results:` names what changed.
P9 Compiled speed: a program without LOCAL-STORAGE gives the same binary; one with it stays within 5 %.
P10 T1340 (marks for LOCAL-STORAGE without VALUE) reads the same list: does a hidden place get a mark by it?
P11 (design review) What does an index hold before SET? Micro Focus: nothing told. "The DEFAULTBYTE compiler directive does not apply to items declared within the Local-Storage Section" (HRLHLHPDF306), LOCAL-STORAGE without VALUE is undefined (HRLHLHCPRO01U052). IBM: "The initial value of an index at run time is undefined" (Enterprise COBOL 6.4 Language Reference, "Subscripting using index-names"). So 0, and the byte of DEFAULTBYTE, are ours, and no row may expect them by a page (CTL-388, 389, 392, 393).
P12 (design review) Each use of such an index which is no subscript outside the table: SEARCH, SET N TO X, a comparison, PERFORM UNTIL X > 5 without VARYING, SET X UP BY. In the second CALL each gives another result than today: is each told? And with OLDINDEX 8224 can be inside of a long table.
P13 (for the coder) The time of `run` for a recursive program was not measured: `is_local` goes through a list which now has many ranges.

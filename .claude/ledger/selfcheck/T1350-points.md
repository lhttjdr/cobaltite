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

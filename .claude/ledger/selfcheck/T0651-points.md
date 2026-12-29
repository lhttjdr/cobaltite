# T0651 review points: a written LOCKING IS EXCLUSIVE keeps out a second INPUT

P1 Both clauses: that of the SELECT and that of the OPEN go to `NoOther`, in Rust AND in Java (`one_path.rs:926`, `ir/files.rs:422-435`, `java/files.rs:781`).
P2 A line sequential file with the clause, and a sequential one without a clause, stay 00, 00 (FBR-131). `ways()` does not know the organization: where is that decided?
P3 The OPEN counts before the SELECT: MANUAL or AUTOMATIC in the OPEN of an EXCLUSIVE file is 00, 00 (FBR-123).
P4 The second file alone has the clause: it gets 9/065, the first goes on reading (FBR-121).
P5 The status is the two bytes 9 and X'41' (065), compared as bytes; the file position and READ of F after the failed OPEN of G still work.
P6 The lock ends with CLOSE, with CANCEL and with the end of the run (FBR-127), and between two runs it is held (FBR-128).
P7 `is_alone` in externals.rs: does an EXTERNAL file in two programs, one with EXCLUSIVE of MS, now stop that ran before? Row FBR-130 with the old result beside the new.
P8 Versions for which UFI024 is asked first: the point still comes, at its default and at `unguaranteed`.
P9 I-O, EXTEND and OUTPUT with the clause give what they gave (`mf_one_path.rs:192-230`); no test there changed its expected value.
P10 The words "with MS a relative or indexed file has LOCKING IS AUTOMATIC or MANUAL unless it is EXCLUSIVE" are still true where they are told.
P11 execution.md:1424 and option-effects.md:217 in en, zh and ja; who is affected and the way back are in docs/using with a tested example.
P12 The evidence and rows of commit ecfaad248 come into the tree with this task, without the rows of the other tasks.

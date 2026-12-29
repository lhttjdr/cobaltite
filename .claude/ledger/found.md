# Findings that are not tasks

One line each: date, place, what is wrong, page, found by. Rules: README, "Convergence". A line goes when it is corrected (with the commit in the message) or becomes a task.

| Date | Place | What | Page | Found by |
| --- | --- | --- | --- | --- |
| 2026-12-29 | crates/cobaltite-interp/src/dli.rs:118, crates/cobaltite-native/src/dli.rs:152 (`area_size`) | EXEC DLI LOG FROM a group with OCCURS DEPENDING ON, without LENGTH, writes the maximum of the group, not today's length (by reading; plan in T1114) | SC33-0512-1 (CICS/MVS 2.1.2) p. 26: the default is the LENGTH special register | T1114 |
| 2026-12-29 | run and compiled, GnuCOBOL | PERFORM TIMES ends too early when a contained program needs a GLOBAL declarative that executes the same PERFORM (CTL-248, wrong result) | measured with cobc 3.2 | T1101 |

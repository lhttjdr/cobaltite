---
id: T0844
title: Micro Focus - locks for records between two runs (processes), for record sequential, relative and indexed files
state: planned
priority: high
owner: runtime-engineer
size: L
estimate_h: 3
actual_min: 3
progress: 5
depends: [T0674]
claims: [record locks in the runtimes, two_runs.rs]
commits: []
---

## Brief

AUTOLOCK, LOCK MODE and others with I-O of a file which two runs have open are refused at OPEN ("not yet"). The manuals define them (Table 10-5 of lrpdf6: shared, a lock on one record; second access 9/068). Valid code is refused, so it blocks use where several jobs share a file.
Inside one run the locks exist (tasks/done/T0672-mf-record-locks.md); between runs only the file as a whole (T0674). T0675 (OpenTP1 processes) builds on this one.
Plan first: where the locks live (byte ranges of a file beside the data, on Windows and Linux), what a killed run leaves, run/compile/Java together in one file, speed.
Also here, from the review of T0674 (point 4): a writer with SHARING WITH READ ONLY beside a run which extends with AUTOLOCK or LOCK MODE is refused, the table gives 9/065. And its doubt: on Linux a reader beside a run which extends might see a half-written record at a page boundary; confirm or rule out.

## Time

- 2026-12-27 15:40 → 15:43 runtime-engineer (plan)

## Log

- 2026-12-27 15:14 pm: created from the review of T0674.
- 2026-12-27 15:43 runtime-engineer: plan written into Result, no code.
- 2026-12-27 15:44 runtime-engineer: plan accepted by the PM; decisions at the end of Result. Waits for T0674 in main.

## Result

**Plan (runtime-engineer, 2026-12-27; no code yet, nothing measured).** Which statement locks, frees or gets 9/068 is settled: done/T0666-mf-shared-record-store-locks.md, sections 1 to 6. It is the same between two runs as inside one.

**Does "written whole at CLOSE" stand with shared I-O? No.** Each run would write its own copy and lose the other's changes. Files a run has for itself stay as they are; only a relative or indexed file which others can have open I-O works as below.

1. **One file beside the data, `<name>.cobaltite-records`, the same bytes for run, compile and Java.** The leases of T0674 (`-lock`, `-shared`, …) stay and still decide 9/065.
   - Content (relative and indexed only): a header (version, organization, keys, record length; length and checksum of the data file), then one entry for each WRITE, REWRITE or DELETE: kind, number, record, checksum. The data file is not touched while anyone has it open.
   - Locks: byte ranges far behind the content (from 2^60), so that the mandatory locks of Windows hinder no reading. One byte is the gate, one byte is each record. Linux: `fcntl`, OFD locks in Rust and those of `FileChannel` in Java, which see each other (run_lock.rs relies on it today). Windows: `LockFileEx`. Java closes that file only when its last opening of the path ends, as POSIX drops all locks of a process at any close.
   - Which byte: relative the number, sequential the offset, indexed the number of the record in the order of the data file and then of the entries. All runs count alike, so no hash and no false 9/068.
   - The doubts UFI034 and UFI035 are bytes in ranges of their own, so the other run asks the point as today. UFI036 is only inside a run. SHARING without LOCK MODE (UFI033) is a mark of its own.
2. **Each I/O:** take the gate (a reader shares it), read the new entries, look at the lock, do it, add the entry, give the gate back. So a reader sees each change whole and never a half-written file. Cost: a few system calls, and the changes of others; not the whole file.
3. **CLOSE:** the last run which has the file alone writes the data file as today and removes the entries. It notes the new checksum before that, so a stop between the two steps is recognized. A reader who may not write leaves them.
4. **A killed run:** the system frees its locks. Its entries stay, so what had status 00 is kept (today all since OPEN is lost); a half entry at the end is cut off. The next OPEN reads them. If the data file fits neither checksum, OPEN is refused. **Every dialect has to look for left entries at OPEN**, else it reads old data.
5. **Waiting (READ WITH WAIT, RETRYLOCK):** give the gate back, pause (1 ms rising to 50 ms), do the READ anew, without limit (HRFLRHEXFH1T: ON repeats "until no lock is found"). No blocking wait on the byte: whoever gets it for a moment would give a third run a false 9/068. Two runs which wait for each other hang, as fhmusr of Object COBOL 4.1 says of RETRYLOCK ("deadlock or deadly embrace, and both programs appear to hang"); the guide tells it. Locked by the same run: refused as today.
6. **Record sequential I-O:** no entries, records stay in place; lock by offset, gate around READ and REWRITE, no reading ahead.
7. **From the review of T0674:** a writer with SHARING READ ONLY beside one which extends gets 9/065 by the mark `-writes`. The half record: not measured; from what I know of Linux it can happen on ext4 (the length grows page by page), and what is below the length is whole. So a reader which meets the end reads the last record again under the gate, and EXTEND writes under it.

**Pieces** (my working time; basis: T0674 and T0837 took 27 and 46 minutes; runs on the box extra)

| # | Piece | Size | min |
| --- | --- | --- | --- |
| A | ranges, gate and format in run_lock.rs and Java, each tested against the other | M | 25 |
| B | record sequential I-O in the three ways, with waiting; point 7 | M | 35 |
| C | relative and indexed: entries, numbers, CLOSE, killed run, in Rust (run, compile) | L | 40 |
| D | the same in Java | L | 35 |
| E | locks and waiting on C and D, refusal lifted; two_runs in mixed pairs, kill, full disk | M | 30 |
| F | docs, guide, version tables, en/zh/ja | S | 15 |

Together about 3 h (estimate was 2.5). A, then B; C and D together after A; then E, F. A+B can be merged alone. T0675 needs A and E only if its processes become real ones.

**Open points**
- Who is next when several wait: not named in the pages of T0666; the order is left open in the docs.
- UFI028 (record deleted by another after the READ; HRLHLHPDFB07, 80B) and UFI037 (RELATIVE KEY after 9/068; HRLHLHPDFB03) become reachable between runs. Same codes, new tests; the text of UFI037 says "of the run unit".
- RETRYLOCK=integer, RETRYTIME and RETRYOPEN of extfh.cfg (HRFLRHEXFH1T to 1V) stay refused; possible after E.
- No lock to be had, or a UNIX without OFD locks: as today, on with a warning. SORT USING of a shared file stays refused.
- NFS: untested; the entries and the locks are in one file so that a lock also refreshes what is read.

**Decided by the PM:**
- OPEN in every dialect looks once whether the file with left entries exists; measure what that costs.
- Programs other than ours which read the data file while it is shared see the state before the last CLOSE. The guide must say it (piece F, en/zh/ja).
- Code starts when T0674 is in main (batch 288): pieces A and B first.

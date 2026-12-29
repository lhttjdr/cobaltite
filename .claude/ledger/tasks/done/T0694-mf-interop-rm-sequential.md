---
id: T0694
title: Micro Focus - INTEROP=RM for fixed and line sequential files (split c)
short: INTEROP=RM
batch: 296
state: merged
commits: [79cb532f3]
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.9
actual_min: 0
progress: 100
depends: [T0693]
---

## Brief

User's Guide 12 p. 248 describes both. Variable sequential and relative files stay refused.

Evidence: tasks/T0687-rm-file-formats-research.md, Result. Tests name the page IDs; docs in three languages.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

## Log

- 2026-12-29 14:04 runtime-engineer: committed with T0598 as 79cb532f3; the time is counted there. FILES-860 is FILES-857 with UFI062=unguaranteed: refused in three ways.
- 2026-12-29 12:38 runtime-engineer: written with T0598, in its tree and patch; blocked: waits for a machine. Result and what to run: T0598, "Result".

- 2026-12-29 12:08 runtime-engineer: done together with T0598 (worktree ../koopa-rs-t0598-rm); cases FILES-856 to 859 and question 3 are in its task file.

- 2026-12-26 17:26 pm: created from the split of T0598.

## Review 1 (RETURN)

Batch 295, t0598-t0694-fbr051. By reading only: nothing compiled or run. I read the patch and the tree of 12:41, which is newer (guide rows, `file_cases.rs`). Paths are under /home/demo/Workspaces/koopa-rs-t0598-rm.

**FBR-051: RETURN**
1. **Confirmed by reading: if writing in place fails halfway, the only complete copy is deleted.**
   - Rust `crates/cobaltite-runtime/src/keyed.rs`, `write_content` (~2507-2525): `write_in_place(..)`, then `remove_file(&new)` whatever the result.
   - Java `crates/cobaltite-java/src/KeyedFile.java`, `writeContent`: the `catch` does `next.toFile().delete()`.
   - Program: OPEN I-O, REWRITE, CLOSE of an indexed file with a second name. An I/O error, quota, or full copy-on-write or sparse disk hits while the old bytes are overwritten. The file then has parts of both contents, and `.new` is gone. The rename used before could not do this.
   - Correction: once old bytes were touched, keep `.new` and name it in the message.
2. **Confirmed by reading: a kill in that moment leaves a mixed file, which the next OPEN can read as 00.**
   - It is found only if the structure is broken (9/041) or the changes file no longer fits.
   - Nothing looks at `<name>.<pid>.new`. Only `design/files-between-runs.md:183` tells it; `docs/using/indexed-files.md:144` and `execution.md:1486-1490` do not (nor zh, ja).
   - Best: OPEN refuses while the `.new` of a dead process is beside a file with several names. At least the guide must say it, and what to do.
3. **No test** of a kill or a full disk for a file with several names. Both are cases of their own now.

Asked, and in order:
- Full disk while the file grows: the extension is written first and cut back.
- Reused inode: a stale mark has no lock, so it does not count.
- Another user: the mark is 0666; an empty one can stay, harmless.
- Run and Java: same order, same names of marks.

Notes:
- If the own mark cannot be made (`/var/tmp` full, a foreign non-empty file), `one_path.rs` `apart_by_names` and Java `isApartByNames` return without looking at the others' marks. Only a writer is warned. They could still look and refuse.
- A mark that cannot be opened counts as free, without a word.
- Not told: containers, `PrivateTmp` and NFS hosts have another `/var/tmp`, so hard links are not found there.
- Doubt: Rust sums the bytes of the name, Java its UTF-8 text. A name Java cannot decode would look like a second name.
- The in-place CLOSE is for every dialect, the marks for Micro Focus only (seen in Java). A GnuCOBOL or IBM run can read a half-written file.

**T0598: PASS by reading, once its tests are green**
- The table matches BKCGCGRMSCS003 (I read the 9.0 page): 9/065 is 93; 9/071 and 9/139 are 98; 9/068 is 99.
- UFI061 is reached in the three ways, at the default and at `unguaranteed`.
- The status change is behind `rm_statuses` (FILETYPE 21), so other dialects keep theirs.
- The guide has both affected groups in en, zh and ja: the end message, and EXTERNAL files with mixed FILETYPE.
- DIALECT"RM" stays refused, so RECORD DELIMITER and CODE-SET change no program that ran.
- Note: UFI061 is driven in a program only with 9/007. 9/041 to 98 and 9/042 to 30 have only the Rust unit test; Java has its own `switch`. Add a case with a corrupt index.

**T0694: RETURN, one test**
- **UFI062 is tested at its place only at the default level**: FILES-857, the guide test, and `handler.rs:602` with `Policy::default()`. Other levels are only in the registry test (`unspecified_files.rs:417`). The policy goes a new way here (`Shape.unspecified` compiled, `Handled` in Java), so a loss would not be seen. Add FILES-857 with `--unspecified UFI062=unguaranteed`: still refused, in three ways.
- The rest is right by GUID-D5474B13 (2.3 U2): capitals only, invalid values ignored, INTEROP before IDXFORMAT. The Java change (INTEROP was ignored) is told with old, new and what to do.
- Note: the page limits INTEROP to the folder of its tag; here any tag refuses the run. The message says so.

**Outside, line for found.md**
| B | 2026-12-29 | run, compiled, Java: CLOSE of a relative or indexed file in a folder closed to the run | written in place with no copy beside it; a kill or I/O error leaves a mixed file, not told in the guide | - | review FBR-051 |

**Proposed for cases.md:** "A replacement in one step becomes a write in place: kill, I/O error and full disk in the middle; is the complete copy kept, and does the next OPEN see it?"

**Join:** `meta.rs` VERSION is 46 here; take the highest of the batch plus 1.

## Review 2 (PASS)

FBR-051, 79cb532f3: PASS. By reading; nothing built or run here (your counts: two_runs 98, file_cases 17, three_ways 11).
1. Broken-off write: answered. A complete, synced `.whole` exists before the first old byte changes, stays once old bytes were touched, and the message names it. OPEN by each name, INPUT and OUTPUT, is refused. FBR-105, with a kill and an I/O error, in run, compiled and Java, for MF indexed and relative and GC indexed. A full disk leaves both names as they were (FBR-107).
2. Closed folder: the same with the copy in /var/tmp (FBR-106). If no copy can be made, a warning says so before the write. Guide in English: old, new, what to do; its message is compared with the program in all three languages.
3. Marks and hard links: the marks of others count without an own mark, and one that cannot be opened is warned about (FBR-108). Containers, PrivateTmp and NFS are told.
Notes, none holds it up:
- N1, one line, worth taking along: a failed own mark is warned about only if the run writes (`one_path.rs:1133`, `CobolFile.java:5388`), but `execution.md:1491` says a warning always tells it. With OPEN INPUT and no mark, a writer by the other name gets 00 instead of 9/065, without a word. Drop the condition in both; FBR-108 also does not check the text of this warning. C4 M0 R2 G0 U6.
- N2: the copy in /var/tmp has a predictable name and is opened with create and truncate (`in_place.rs`, `made`; Java `copied`). A file or link another user put there first is written through, so "only the user can read it" can be false. Delete it first, then create it as new only. C4 M0 R2 G0 U4.
- N3: many systems clear /var/tmp by age (systemd: 30 days by default). For a closed folder, copy and note then go, and the mixed file opens without a word. Add a line to the guide. C4 M0 R2 G0 U4.

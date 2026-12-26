---
id: T0767
title: Java: CHARF over 4000 bytes compared in a statement that builds a longer text
state: planned
priority: high
owner: procobol-engineer
size: M
estimate_h: 2.0
actual_min: 14
progress: 30
depends: [T0765]
claims: [CobolDatabase.java (widened, direct)]
commits: []
---

## Brief

By reading only: such a value becomes NVL(Q1, :e) or a direct bind; NVL of character data is a VARCHAR2, so a comparison with a CHAR may not be blank-padded, unlike run. Measure first at Oracle (statement: doubt 1 of the review in T0765), both character sets; prepare the probe now. Fix only if the measurement shows a difference; else record the conclusion with a test.

## Time

- 2026-12-26 20:57 → 20:59 procobol-engineer (probe)

- 2026-12-27 00:46 → 02:43 procobol-engineer (12 min, share of one session, set by the pm)

## Log

- 2026-12-26 20:52 pm: created and sent to the author of T0757/T0765 (code first, no box).
- 2026-12-26 20:59 procobol-engineer: probe written, not compiled or run; no fix. Blocked: needs EC2 with both Oracle containers.
- 2026-12-27 02:42 procobol-engineer: measured at Oracle Free 23.26.4, both sets: over 4000 bytes, in a statement of SQL in a block which makes a longer text, run compares blank-padded and Java does not (0 for 1, no message; also UPDATE, IN, CASE, USING). Up to 4000 the same, ORA-01489 included. Cause: NVL(Q1, :e) is a VARCHAR2. `CASE WHEN :e IS NULL THEN Q1 END` compares padded, but does not widen a text of 4000 bytes: use it, or the plain variable, in the comparison and NVL only in the longer text. No fix in this round: not small.
- 2026-12-27 02:47 pm: measurement done, the fix is what is left (wrong result, stays high); next round.

## Result

Probe only: `C:/Users/lhttjdr/.cobaltite/patches/T0767-probe/`. First in the next round; it needs the binary with the feature `oracle` from the worktree (T0752 to T0766) and both databases.

1. Copy the folder to the box. The jars `ojdbc11` and `orai18n` are in `target/tmp` after any Oracle test, else from tools/oracle-test.sh.
2. In the folder: `flock /tmp/cobaltite-oracle-task.lock bash run.sh <cobaltite> <ojdbc11.jar> <orai18n.jar> | tee out.txt`

- `long{u,s}{2000,2001,4000,4001,32000}.cbl` (made by gen.js): 18 cases each, through run and through Java, shown side by side where they differ. 03 is the statement of the doubt; 02 is the same without the longer text; 04 and 07 are the opposite, VARCHAR2; 05 to 12 a short value against a column, IN, another host variable, a literal, CASE; 13 and 14 USING (`direct`); 15 UPDATE; 16 the type by DUMP; 17 and 18 half a character.
- `Forms.java`: the same comparison with NVL, COALESCE, CASE and a bind of the client, each alone and beside a longer text. It also tries the way out: the plain variable in the comparison and NVL only in the text which gets longer.

How to read it: a difference between run and Java in 03, 06 or 08 to 13 is the defect; Forms.java then shows which form compares blank-padded. If nothing differs, the conclusion is recorded with an Oracle test of 03 and 06.

## Notes for others
- 2026-12-27 00:45 pm: box up; compile, test, commit.

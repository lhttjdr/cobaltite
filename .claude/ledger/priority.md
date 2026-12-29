# Priority: how it is computed

Every open task and every line of `found.md` gets marks from 0 to 10 on five sides. `score.py` computes the points and the order; nobody orders by feeling. A mark needs its ground (a count, a page, a task id) in one line.

`points = 3.0 C + 2.5 M + 2.0 R + 1.5 G + 1.0 U` (0 to 100)

| Mark | C: consequence (30 %) | M: met again (25 %) | R: reach (20 %) | G: grows if left (15 %) | U: goal (10 %) |
| --- | --- | --- | --- | --- | --- |
| 10 | data lost or overwritten; a wrong result without a word; a secret shown | met by 10 or more tasks or returns, or by every agent (flaky test, tool, rule) | ordinary statements of Micro Focus or Pro*COBOL programs | 5 or more open tasks wait for it or build on the wrong place | the user named it |
| 8 | a crash; the wrong data is told only elsewhere | 6 to 9 | JSON which the indexer and agents read | 3 or 4 | the AI loop |
| 6 | valid code refused or misread | 3 to 5 | a special form of Micro Focus or Pro*COBOL; ordinary statements of Hitachi, OpenTP1, RM | 2 | Micro Focus, Pro*COBOL |
| 4 | a misleading message; a wrong result which is told | 2 | ordinary statements of the other dialects | 1 | other dialects in use (Hitachi, OpenTP1, RM) |
| 2 | a function is missing and told | 1 | a special form of the other dialects | the place is changed by a planned task | the rest |
| 0 | wording, tidying | 0 | hardly any program | stays as it is | - |

M counts tasks and returns by cause in `returns.tsv`, `found.md` and the task files, not by impression. Marks between two rows (9, 7, 5, 3, 1) are allowed.

- A test that fails at times: M counts its failures, not the agents who might meet it.
- Found by reading, not proved by a run: C two lower, and it is tried first (10 minutes).
- An audit: C 4, for what such audits found so far.
- The user says "first" or "now": no figure is computed, it is first.

## Then

1. **Floor:** a single very bad side is not averaged away. C 10 with R 6 or more: 80; M 10: 75; C 10, or C 6 to 9 with U 6 or more and R 4 or more, or U 10: 55. A tenth of the plain points is added to the floor, so that ties have an order.
2. **Inherited:** a task has at least the points of the highest task whose code is not written yet and waits for it (`depends`).
3. **Order:** `points x size factor`: up to 0.5 h 1.3, up to 2 h 1.15, up to 5 h 1.0, up to 10 h 0.9, more 0.8. A common cause (M or G 8 or more) never gets a factor under 1. A long task is cut so that its most valuable part comes first.
4. **Written code** (state `review` or `blocked` with progress 60 or more): x 1.2, because finishing gives the value for few hours.

| Points | What happens |
| --- | --- |
| 75 and more | now, before any new work; what would meet it waits |
| 55 to 74 | next batch |
| 35 to 54 | later, looked at after every batch |
| under 35 | shelf: started only if somebody touches the place |

At each batch close `priority: high/medium/low` in the task files is set from the points: 55 and more, 35 to 54, under 35. The user's word goes before every figure.

## When it is computed

- A finding: in the turn its report arrives.
- Everything open: after every batch; at once when a line is met again.
- After every batch the PM compares: did what was put off come back (M rose)? Then the weights are corrected here.

Marks: `scores.tsv` (task, C, M, R, G, U, ground). `python3 -I score.py [n]` prints the order, `score.py --missing` what has no marks.

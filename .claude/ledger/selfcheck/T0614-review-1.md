# T0614 design (5f460529e), review 1: RETURN; decisions of the PM in bold
Points P20 to P24 in T0614-points.md; programs in scratch-moved/T0614/rev.
1. -0 leaks through a MOVE to a group (a.cbl). **`looked_at` becomes one pass without joins, as the review proposes:** an item is seen if it is in FILE, LINKAGE, EXTERNAL or GLOBAL; or another name over its bytes, or a part, is used other than as a receiver; or it is itself used other than in arithmetic, a numeric comparison, or a MOVE to an unsigned, edited or elementary alphanumeric item. HIT-038 is then refused: say so.
2. Record area after the end or a failed READ (S 504 rule 15: undefined). **As decided by the user for Micro Focus (T1186): goes on with the area as it was and a warning, a registered point; built with T1186, so here a `defect` row that names it, and nothing passes in silence: until T1186 the use is refused by name if that is one place, else told as a limit in the guide.**
3. Statuses not settled: 46 for the READ after a 30 (H 1084; S 155; S 153 item 5: read them together), CLOSE 00 after a 30, 30 for a missing folder (H 125, 1083). Each settled by a page, or stopped by name.
4. `STOP "text"`: H 225 (message KCCC2003R-I and the literal on stderr, a request for input). **Refused by name in this slice** ("not yet"), row.
5. Valid forms refused without a row: USE ON INPUT/OUTPUT/I-O/EXTEND, INITIALIZE of a group with DEPENDING ON; keys without value or NOT_YET: first-declarative, same-area, into-with-varying, string-subscripts, ord-and-char: look first whether S settles each; LOCK MODE, OPEN WITH LOCK, status 93 (H 190 to 195): "not yet" by name. List every key left without a value.
6. The commits: a rule file for lines 1 to 6 (rows with `yes`), HIT-001, 022, 125 in the line where they can run.
7. Words: HIT-102 (empty before the first space), length-of-record (only the places in the header and what the length counts are untold), abbreviated-not cites X 564 item 4.
8. Rows: -0 and 7n with SIGN LEADING and SEPARATE; HIT-036 both ways round, told in section 3 and the guide; HIT-085 java `no`.
Outside: LOCK MODE in the HITACHI grammar: into T1181.

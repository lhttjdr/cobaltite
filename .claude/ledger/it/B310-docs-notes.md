# Delivery 310: notes for the docs check

- docs/using/program-names.md (en, zh, ja): the row "translation is refused" for a LINKAGE record with an address is untrue: T1135 makes it run in Java.
- docs/using/other-results.md: the row on DISPLAY without a sign (T1291); the Twofiles example is with T1309 (branch t1310-309).
- Joins and their hints: it/B310.md, "For the join": VERSION 59; types.rs T1309's side; parser.rs T1306 and T1331 both; *_cases.txt block by block; T1385 with T1268: two lines of differences.tsv.
- T1228 with T1207 and T1273 conflicts with T1135 (Cobol.java) and T1279 (performs.rs): next delivery unless settled.

# T1172 review points: report groups qualified by their report-name

P1 Is the root corrected (`chain()` in resolve.rs gives the report of a group), or only GENERATE? USE BEFORE REPORTING, UPON and sum counters go by the same function (REPORT-034, 036, 037).
P2 `files_of_report` in dataflow.rs looks for the bare name and takes the first report: does `GENERATE D1 OF R2` write the file of R2 in graph, lint and check (REPORT-040)?
P3 Both reports are tried, also the SECOND one of the source; a row with R1 only passes with a rule that ignores the qualifier.
P4 A wrong qualifier is refused, not ignored: report without that group, a file, the group itself, an item of WORKING-STORAGE named D1 (REPORT-031).
P5 GENERATE of a group that is no DETAIL, with a qualifier, keeps the message "is not a DETAIL" (REPORT-033); `GENERATE R1` and `GENERATE D1` give the same output and the same IR as before.
P6 UPON with a qualifier of another report is refused with the words of the page, "the same report" (REPORT-035), not silently 0.
P7 GnuCOBOL: cobc 3.2 refuses OF with a report-name in all three places and takes `S OF FT`. Is the condition the dialect, is it stated once, and does it not catch IBM or ISO (REPORT-038, 039)?
P8 The new shape of the node in GENERATE and UPON: does every reader still find the name (`only`, `target_in`, `named`, `addends`, `children_named("dataName")` in dataflow.rs, Java)? A search for `dataName` below these two nodes is shown.
P9 `UPON D1 D2 OF R1 D3`: several names, one qualified; RESET behind it still parses. `SUM A UPON D1 SUM B UPON D2 OF R1` too.
P10 Golden full ran for the grammar change; the syntax diagrams are written anew; `ReportWriterStatements.stage` still passes.
P11 run, compiled and Java compare the two files F and G byte for byte, not only the display.
P12 The guide `report-totals.md` or the compatibility table names the new form in en, zh and ja; no page still says that GENERATE takes only a bare name.

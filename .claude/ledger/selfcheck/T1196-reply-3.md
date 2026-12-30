# T1196, round 3, tip bb453a063
registers.rs has the order of PERFORM as main: no in_perform, no exception for VARYING. DFL-957, 958, 970 to 987 are out of the tables, reserved for T1245 in row-ids.md. A line under Known limits of design/format-lint.md.
or_insert stays in both places: DFL-988 (BY read behind the statements; main is right) turns red without it in uses.rs. return_code.rs has no row, as main is not right for a varied RETURN-CODE; without or_insert the graph loses an edge main has (control3.log).

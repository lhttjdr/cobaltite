# T1161 review points: CALLS only to a program which the caller can name

P1 One function decides: CALLS, PASSES, `ambiguous`, `not_found` and `linkage_memory` go by the same answer; no second filter beside `Scopes`. T1017 can use it as it is.
P2 The nearest scope wins, not only "can be named": OUTER with its own INN and a separate INN gets one edge, not ambiguous (GRF-097, 098; HRLHLHPDF804). `can_name` alone leaves two.
P3 Two separate programs of one name stay ambiguous (GRF-101, GRF-032); two contained ones in two files are not (GRF-098).
P4 COMMON: beside it, below it, inside it, with and without RECURSIVE (GRF-099, 100). GnuCOBOL finds itself always (`is_seen_inside`, measured): a row for GC.
P5 The expected edges are compared with what `run` calls in the same test, not only with our output.
P6 A CALL that loses its target gets `not-found` in the unit AND in the manifest, and a Program with found false; the id does not clash with a program that is there (`missing_id`, GRF-092, 093).
P7 A library routine, an MQ call and a routine of the compiler are asked for after the scope: a contained program of another file with such a name no longer hides them.
P8 A name in an item with several values, one of which cannot be named: the others stay joined (GRF-103).
P9 CICS LINK and XCTL, and RUNS of a transaction, never go to a contained program (GRF-102), also with COMMON.
P10 `--base`, `--whole-callers`, drill down and level `summary` give what a new base gives (GRF-104); does the number of the format have to rise, as the same sources give other links?
P11 LKP-172, 174, 176 and DFL-260, 354 are green without a change of their expected values.
P12 README.md of the graph export says in en, zh and ja whom a contained program is joined with; "a name which more than one program enters" is no longer the whole rule.

# T1158 slices 1 to 4 (7f4309453): RETURN of design and code: messages and guide, not the rules
C1 "give it to A" is wrong where the kinds differ (value_of_first): B COMP VALUE ZERO over PIC X(4): the VALUE moved to A gives 08464432 in silence; COMP-1; COMP VALUE 1 and POINTER VALUE NULL: refused again. MOVE as the remedy where B is no DISPLAY item or the kinds differ; a row for each kind; design table; guide (en, zh, ja).
C2 "leave VALUE out, as the storage has the first value of A" is untrue when only a part of A has a VALUE (AABB case). Say it only where the bytes of the item have a first value; else name the items of A, or MOVE.
C3 unfit_external with two faults leads to the next refusal: ask REDEFINES before the name and the level, a row; the same in slice 2 with nested groups (the items in H are still in G).
C4 Methods: the rules reach them (design says "no program of a class counts"): a valid row with EXTERNAL in a method (HRLHLHPDF409), a sentence; EXTERNAL as instance data is forbidden there and still taken: name it under not yet.
C5 The design sentence on design/probes/data-forbidden/cases.txt: no row from DAT-814 on is in it.
U1 INITIALIZE … TO VALUE: the design table and the guide ("Who is affected", en, zh, ja) say VALUE in an EXTERNAL record "had no effect"; `INITIALIZE E ALL TO VALUE` did set it (run, compiled; ir/strings.rs `given`), the same for LINKAGE and FILE items under REDEFINES. Old effect right, and what to do at the INITIALIZE, with a tested example.
Points P11 to P13 in T1158-points.md. Programs: ~/.cobaltite/scratch-moved/T1158-review/p/.

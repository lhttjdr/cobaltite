# T1145 slice 1 review points: ANY LENGTH, a parameter PIC X of a program (Micro Focus), run and compiled

Rule: the parameter has the length of its argument at each CALL. From studies/T1145.md, section 5, before design and code. Decisions 1 and 3 there come first.

P1 The length is that of the argument, not of its storage: `A` in a group with items behind it, `T (2)`, `A (2:3)`, `A (N:M)`, a literal, a BY CONTENT copy. MOVE "z" TO P must leave the neighbour behind A as it was.
P2 Two CALLs with 3, then 7, then 3 characters; two such parameters in one header; a recursive program whose inner call has another length: after it came back the outer one has its own again.
P3 Who takes 999,999,998 for the length? A list of all users of `Place::size`, `greatest_length` and `is_unbounded_group`: MOVE to several receivers, a sender which is held, STRING, UNSTRING, INSPECT CONVERTING, SORT, FUNCTION with it as argument, INITIALIZE, DISPLAY, ACCEPT, XML, SQL. Each a row or a refusal; none allocates by it (time and memory of the row are normal).
P4 LENGTH OF P, FUNCTION LENGTH (P), BYTE-LENGTH, and LENGTH OF P in a level 78, OCCURS or PICTURE constant: the first ones give the length of now, the constants are refused.
P5 Zero length: DISPLAY, MOVE to and from, comparison with SPACES, `P (1:1)`. Part beyond the length: as for an item of that length, with SSRANGE and without (design/mf-linkage-parts.md), beside the storage behind it.
P6 Releases: outermost at VC 2.1, 2.3 U2, 4.0 refused, 5.0 and 12.0 run; contained at Net Express 4.0 (check) and 2.3 U2 runs; before level 12 the grammar refuses. Outermost as first program: refused before the run. The message of a refusal names the release and a way out which was run as written.
P7 Still refused, each by name and with one message: passed on by CALL (BY REFERENCE, CONTENT, VALUE, LENGTH OF it is allowed?), RETURNING, ENTRY, PIC N, X(5), VALUE, REDEFINES of it, a parameter not in the header, a prototype. The second message "nor is it a parameter" is gone.
P8 CALL by a literal, by an item, by a pointer, from another source; with more and fewer arguments, OMITTED; from a function of the library or CICS, which pass no length: refused, not a guess.
P9 Java refuses before it writes anything, and `check --for java` says it; `check --for run,compile` is silent. DAT-260, 353 have run and compiled yes, java no with a reason; DAT-352 stays.
P10 Guide and tables (en, zh, ja): `compatibility/README.md:993` ("Not yet: ANY LENGTH"), `design/data-descriptions.md:568`, the design page of user functions; an example that runs.
P11 The hidden count is one for each call (`Program::local`): recursive program with LOCAL-STORAGE, 3, inner 7, back: 3, run and compiled. In compiled programs it is filled after `cbl_activation`.
P12 An argument with OCCURS DEPENDING ON, BY REFERENCE and BY CONTENT, by a literal and by a name in an item: refused by name. `Length::Passed` has already taken the count away where the CALL is.
P13 LENGTH OF P and FUNCTION LENGTH (P) where P was not given, after a CALL which gave it: refused, not the length of the call before.
P14 check stays silent about P (no "cut to 1 character" for MOVE to or from it), and `78 L VALUE LENGTH OF P` stays refused: the layout in the semantics is still unknown.
P15 (design review 1) BY CONTENT each form of a part: `A (2:3)`, `A (4:)`, `A (N:)`, `A (2:N)`, `E (2) (1:2)`, `G (1:2)` of an ODO group. The copy of each has the size of the whole item (calls.rs:1264), so for none of them is the length that of `place`: is it that of the sender in each, run and compiled?
P16 (design review 1) One argument for two such parameters (`CALL "S" USING A A`), and arguments which overlap: each its own length; MOVE P TO Q then is URR061 as for two PIC X(n). ACCEPT P FROM ENVIRONMENT without the variable marks the bytes of the length of now.

# T1070 review points: Java cuts the quotient of DIVIDE with REMAINDER as run does (IBM)

Rule: over 30 digits the quotient loses its first ones with the warning, and that is no size error. Only Java changes. From studies/T1070.md, before code. Pages: 6.5 Programming Guide pp. 837, 839, 840; 6.5 LR p. 347; 4.2 LR p. 352.

P1 Both ways of Java: `divide_numbers` (no phrase) and the checked one, with BY and INTO, ON and NOT ON SIZE ERROR.
P2 The four numbers of `limited_division` (runtime/src/statements.rs:448) are cut in the same order and forms: rounded quotient, exact quotient, product, difference. ROUNDED takes one digit from the places before the point.
P3 d3, d4 and d5 give in Java, byte for byte, what run gives, the warning on standard error once in a run too (another statement may have told it before).
P4 No cut is written where the PICTUREs cannot reach 30 digits: the Java of an ordinary DIVIDE is the same text as before.
P5 A real size error stays one: a quotient of up to 30 digits which does not fit, and a zero divisor. The remainder is then unchanged.
P6 Negative operands, an edited quotient, P in its PICTURE (UAR026 as it is), a COMP item whose bytes hold more than its PICTURE.
P7 Other dialects: MF, VSC2 (refused before the run), GC (all digits, NUM-342 and its neighbours), ISO, ARITH(EXTEND) (refused in Java) are untouched.
P8 Rows beside NUM-460 with run, compiled and Java; the guide "More than 30 digits on the way" names REMAINDER, en, zh, ja. The dmax question of the study is written as a known limit, not decided in silence.
P9 (feasibility) A quotient under 30 digits whose product or difference has more (P1, N4, N5 of feas-1230/b): Java warns as run; P4 asks the largest of the four numbers.
P10 (feasibility) The limit is told with `dmax` of the dividend too (P4.cbl: `SE` with REMAINDER, none without).
P11 (review 1) The guide tells every result which changes in Java, not only ON SIZE ERROR: without the phrase the remainder is another one where the decimals of quotient and divisor together are more than 30 (NUM-712: 0 before, .999994 now), and the warning is new.
P12 (review 1) NUM-712 against the table of p. 837, d > dmax: i integer and 30-i decimals. Its value is not that of the page: told as ours, or corrected in each way.

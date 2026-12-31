# T1242 code, review round 2: PASS, free for the run

Read: round1.patch only. Nothing of the new code was executed.

- Point 1: `is_number` asks `own_below`; a function which is the argument itself is still found (OWP-092-number). OWP-092 has all the forms I named, `GG (…)::Y` as a program of its own.
- Point 2: the guide says subscript or start of the part, the length with its remedy, the one-byte prototype, and IBM; the same in en, zh, ja, and it agrees with OWP-008, 018, 036 to 039.
- Point 3: `fault` reads size, length, flags and pointer; OWP-093 and 094 cover them, OWP-095 the comparison with the parameter. Told in lint.md in three languages.
- Tried with the executable of main: the programs of OWP-092 to 095 with the subscript 2, and those of 093 to 095 with FUNCTION NUMVAL (Q) too: 25 trials, output, messages and status all as the cases have them.
- The head of own_part_pairs.tsv is corrected.

Not run: OWP-092 with a function in the subscript, in each way; `GG (…)::Y` is the one to look at first, as its tree is read here and not seen.

Known and not of this task: `UPPER-CASE (GR::T (…))` with T a number is not told, as with GR::T (2), because `sole` does not know a name with `::`.

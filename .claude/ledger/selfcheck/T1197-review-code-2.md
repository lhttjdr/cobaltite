# T1197 code, review round 2: RETURN (words only; the code is right by reading)

Read: 4315c2eb7..afdd02700 (0d633e669, 6a84a586f, afdd02700), the uiadis examples of OC 4.1, BKCICIADISS018. No program of this tree was executed. With the executable of main (12:41): `lint` exits 0 and tells nothing on all 72 programs of `screen_cases.txt`; the first line which `S=` compares has that form.

## To correct

1. `told`, open from point 5 of round 1: docs/using/other-results.md:49 and zh, ja:51 still say that the run can warn "After End and Undo". Left, Right, Tab, Up and Down warn too (the guide has it now). The row also does not name the refused Enter with FULL, Clear to end after the last place, and CURSOR on a decimal point; and "cleared all lines of a field: Backtab from …" puts the examples of the moves behind the clears.
2. `told`: docs/dialects/compatibility/screens.md:72 and zh, ja:48 say "Cases SCR-001 to SCR-197"; the table goes to SCR-210. Better without the last number.
3. `claim`: design/screens.md says that Ctrl+Home, Ctrl+End and Ctrl+T start the time of TIMEOUT of GnuCOBOL again. The code does it (`typed_for_gnucobol` is asked anew with all seconds), and T1197-code.tsv tells a measurement (4.0 s, 6.5 s), but no log, no case of tools/screens and no row has it. Before this change these keys did not start it again (Ctrl+T, and Ctrl+Home in 4315c2eb7). Keep the log and give it a row with a test by the clock of screens_time_out.rs, or a `read` row which names the log.

## The 11 points of round 1

- 1 right: `is_at_end` holds for n = 0. SCR-198, 199, 200 and 15 keys in the unit test, followed by hand.
- 2 right, with the correction of the PM: `place_at` for CURSOR, Up and Down. 12.34 at the point gives 12.94; ZZZ.99 with zero gives 5.00; 99/99/99 gives 00/40/00.
- 3, 4 right: GnuCOBOL gets every key and rings; `WITHOUT_BELL` is gone; w02a to w02c for one field; a row in other-results, no totals which go stale.
- 5 in the guide right, in other-results not (above). 6, 7 right.
- 8 to 11 right: lint runs, both points in one run, one twice, `run --json`, Home with `refuse` chosen.
- SCR-116 and Home with CURSOR agree with the code.

## Note, no return

ZZZV99 with zero has no point character, so CURSOR, Up or Down on its first decimal digit is the place before the decimals (5 gives `  500`), as at the start of the ACCEPT and as on main. The page of the design could say so in half a sentence.

## For the run tomorrow

The collected command of the task file holds; corrections of 1 and 2 need only the docs tests. The pass of the code needs these three points, not the run; the run belongs to the unit loop.

## Round 3: PASS

34d5afdc7: the three points and the note are answered, in en, zh and ja. SCR-211 followed by hand: 4.0 s without a key, 2.5 + 4 = 6.5 s and one bell with one, in a field and in a screen, as `tools/screens/timeout-keys.out`. No program was executed; the run is the unit loop.

# T1217 code, slices 1 and 2, review round 2: PASS, free for the run

Read: what differs from the patch of round 1 (0723b24af). No product code but the words of UFI052 (files.toml, Unspecified.java) changed. Nothing of the new code was executed by me.

- 1, 2: compiled.md has the lead by dialect, the tables for IBM and MF, old and new with `UFI052=unguaranteed`; en, zh and ja say the same. The bytes agree with the code by hand, and the guide test runs the example with run in all three forms.
- 3, 5, 6: right.
- 4: right; the GLOBAL case is told and has FILES-1236 (java no).
- FILES-1234, 1236: the expected bytes followed by hand. FILES-1235: `compiled wrong`, told in the row, task T1259.

Binding for the commit, does not hold the run: compatibility README, row EXTERNAL (en, zh, ja): where the program without the phrase also reads the file, "run and compiled programs write the file" is only half: the run then ends at its OPEN INPUT (FILES-1206). Half a sentence.

The pass of the code is by reading; the run (pool.sh tests, controls, precheck) belongs to the unit loop.

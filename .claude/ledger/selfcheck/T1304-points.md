# T1304 review points: early checks of a merge (tooling, no product code)

From the code review of 2026-12-31 (ae14609d1d15af189). M = ~/.cobaltite/ec2/t1304/pool-merge.sh, J = tools/dev/join_check.py.

P1 The gate is green only if `gate_exit=0`, `join_check=ok` and a whole result of clippy are there; anything else is red with a text of its own.
P2 The gate is judged from a copy made after the whole transfer.
P3 The unit tests of the library and of the program of a crate both run; a selection by name of which no test ran is red.
P4 The logs of a join check are in the folder of the task.
P5 A copy of M uses pool.sh, lock, logs and times of the installed folder; only pool-lane.sh is that beside it.
P6 What is left out is told (nist, golden); a part has exit 4; what a machine says of itself is `unknown`, not `broken`; an interruption leaves no machine; check, build and clippy have a limit.

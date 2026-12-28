# Who builds where (PM)

At most 3 building tasks on a machine. A task gets its place from the PM; the next one moves up when a place is free. Finished code before new code. Kept by the PM at every report; times are those of the devbox.

## Now, until the full test of batch 291 (about 02:55)

| Machine | Tasks |
| --- | --- |
| i-066288a22ad88002b (Oracle, until 04:03) | T0906, T0911, T0897 |
| i-039d74b59e1fcab2b | precheck of batch 291 only |

T0889 needs no place: its precheck is green, it is in its second review.

## After it (about 03:15), new machines A, B, C

| Place | 1 | 2 | 3 | Next |
| --- | --- | --- | --- | --- |
| A (files) | T0859 | T0875, then T0854/T0865 | T0920 | T0794, T0926 |
| B (graph) | T0878 | T0923 with T0888 | T0915 | T0914, T0887 |
| C (Java, calls, dialects) | T0882 | T0885 | T0710 | T0884 (first commit), T0927, T0909, T0868, T0708 |
| Oracle | T0906 | T0911 | T0897 | T0907, T0912 |

T0698 (second commit) and T0877: C, as soon as a place is free. T0931 measures on B first, before its builds start: every later build gains from it.

No new task starts until the list "Next" is empty.

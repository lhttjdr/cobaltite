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

## Batches (plan of 2026-12-29 02:50)

| Batch | Contents |
| --- | --- |
| 292 | What is written: T0873, T0889, T0878, T0923, T0888, T0859, T0875, T0854, T0865, T0920, T0926, T0915, T0882, T0885, T0710, T0868, T0884, T0932; T0931 |
| 293 | What is begun: T0906, T0911, T0897, T0927, T0909, T0698 (rest), T0877, T0708, T0709, T0695, T0794, T0887, T0907, T0908, T0912, T0914, T0883 |
| 294 | T0913, T0916, T0879, T0880, T0881, T0924, T0919, T0921, T0922, T0928, T0929, T0876, T0886, T0910; beside it the audits not begun: T0892, T0893, T0895, T0896, T0898, T0900 to T0904, T0917, T0918 |
| 295 | What the audits find first; then T0504, T0587, T0627, T0651, T0665, T0669, T0683, T0739, T0758, T0789, T0816, T0849; T0598, T0614, T0694 |
| alone | T0691; T0717, T0718, T0874: each touches the whole repository, so directly after a push |

A batch does not wait for one late task: it moves to the next.

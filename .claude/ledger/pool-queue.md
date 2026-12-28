# Who builds where (PM)

At most 3 building tasks on a machine. A task gets its place from the PM; the next one moves up when a place is free. Finished code before new code. Kept by the PM at every report; times are those of the devbox.

## Now, until the full test of batch 291 (about 02:55)

| Machine | Tasks |
| --- | --- |
| i-066288a22ad88002b (Oracle, until 04:03) | T0911, T0859, T0907 (T0906 and T0897 are done) |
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

## Batches (plan of 2026-12-29 02:55)

Hours: estimate of the whole, and what is left by the progress of the tasks (agent time; reviews returned and defects which the audits find come on top).

| Batch | Contents | Whole | Left |
| --- | --- | --- | --- |
| 291 | In its full test | 13 | 0.5 |
| 292 | What is written: T0873, T0889, T0878, T0923, T0888, T0859, T0875, T0854, T0865, T0920, T0926, T0915, T0882, T0885, T0710, T0868, T0884, T0932, T0931; tables of the audits T0869, T0870, T0871, T0891, T0894, T0899 | 59 | 10 |
| 293 | What is begun: T0906, T0911, T0897, T0927, T0909, T0698 (rest), T0877, T0708, T0709, T0695, T0794, T0887, T0907, T0908, T0912, T0914, T0883, T0933, T0934, T0936, T0937 | 55 | 48 |
| 294 | T0913, T0916, T0879, T0880, T0881, T0924, T0919, T0921, T0922, T0928, T0929, T0876, T0886, T0910; audits T0892, T0893, T0895, T0896, T0898, T0900 to T0904, T0917, T0918 | 84 | 84 |
| 295 | What the audits find, first; T0504, T0587, T0627, T0651, T0665, T0669, T0683, T0739, T0758, T0789, T0816, T0849; T0598, T0614, T0694 | 23 + ? | 23 + ? |
| alone, after a push | T0691; T0717, T0718, T0874 | 12 | 12 |
| 296 | Micro Focus in Java and compiled, graph: T0925, T0654, T0664, T0680, T0714, T0747, T0790, T0804, T0642, T0625, T0502, T0726, T0727, T0729, T0748, T0563, T0671, T0740, T0778, T0742, T0750, T0751, T0791 | 30 | 30 |
| 297 | Unspecified points: T0366, T0367, T0369, T0370, T0375, T0376, T0377, T0379, T0444, T0492, T0493, T0494, T0537, T0560, T0591, T0699, T0700 | 36 | 36 |
| 298 | Java and systems: T0371, T0514, T0573, T0612, T0728, T0738, T0296, T0572, T0590, T0593, T0117, T0617, T0062, T0064, T0067 | 36 | 36 |
| 299 | Other dialects, release, CI: T0018, T0031, T0051, T0565, T0600, T0630, T0702, T0733, T0734, T0771, T0772, T0787, T0809, T0815, T0857, T0860, T0583, T0935 | 17 + 3 without estimate | 17 + ? |
| 300 to 302 | All of low priority, 63 tasks | 95 + 28 without estimate | 95 + ? |

A batch does not wait for one late task: it moves to the next.

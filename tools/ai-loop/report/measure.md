# Is reparsing the bottleneck? Measurements

Made 2026-12-21 16:59 with `/home/ubuntu/standard-85/w/t0113-reparse-measure/target/release/cobaltite`.

## One cycle in a process that stays up (`loop_phases`), medians in ms

| Corpus | Edit | Lines | Lex+COPY | Parse with kept | Cold parse | Reused | Model | Diagnostics | Graph unit |
|---|---|---|---|---|---|---|---|---|---|
| sample | open | 29.5 | 1.46 | 3.83 |  | 0.0% | 0.75 | 0.0 | 0.51 |
| sample | statement | 31.5 | 1.47 | 2.37 | 3.61 | 93.65% | 0.78 | 0.0 | 0.53 |
| sample | paragraph | 32.5 | 1.46 | 2.31 | 4.2 | 100.0% | 0.8 | 0.0 | 0.54 |
| sample | data | 34.5 | 1.48 | 2.52 | 4.3 | 84.62% | 0.86 | 0.0 | 0.56 |
| sample | copybook | 30 | 1.84 | 5.05 | 6.81 | 88.41% | 1.05 | 0.0 | 0.64 |
| 3k | open | 2997.0 | 40.3 | 320.21 |  | 0.0% | 78.84 | 0.0 | 339.66 |
| 3k | statement | 3000.0 | 38.66 | 98.04 | 307.47 | 98.2% | 83.37 | 0.0 | 334.22 |
| 3k | paragraph | 3002.0 | 39.08 | 98.72 | 304.69 | 98.21% | 83.3 | 0.0 | 324.28 |
| 3k | data | 3005.0 | 39.22 | 99.95 | 305.03 | 96.95% | 85.6 | 0.0 | 323.01 |
| 3k | copybook | 3007.0 | 39.67 | 89.69 | 309.0 | 100.0% | 83.11 | 0.0 | 315.36 |
| 3k, 16 threads | open | 2998.0 | 43.19 | 314.67 |  | 0.0% | 72.42 | 0.0 | 334.49 |
| 3k, 16 threads | statement | 3000.0 | 42.06 | 90.51 | 318.27 | 98.2% | 75.11 | 0.0 | 321.22 |
| 3k, 16 threads | paragraph | 3001.0 | 41.42 | 90.38 | 317.07 | 98.2% | 74.72 | 0.0 | 313.81 |
| 3k, 16 threads | data | 3003.0 | 41.16 | 88.98 | 315.31 | 96.93% | 75.9 | 0.0 | 311.26 |
| 3k, 16 threads | copybook | 3004.0 | 85.69 | 126.33 | 331.03 | 100.0% | 77.85 | 0.0 | 311.01 |
| 10k | open | 10002.0 | 89.47 | 974.46 |  | 0.0% | 355.49 | 0.0 | 9050.48 |
| 10k | statement | 10004.5 | 88.72 | 239.39 | 960.21 | 99.42% | 367.46 | 0.0 | 8950.06 |
| 10k | paragraph | 10007.0 | 89.52 | 239.36 | 958.99 | 99.42% | 364.54 | 0.0 | 8812.1 |
| 10k | data | 10009.5 | 89.8 | 236.13 | 960.89 | 99.01% | 368.22 | 0.0 | 8778.01 |
| 10k | copybook | 10012.0 | 88.63 | 251.68 | 961.23 | 100.0% | 371.44 | 0.0 | 8837.54 |
| 30k | open | 30010 | 244.93 | 3134.17 |  | 0.0% | 1865.07 | 0.0 | 509149.09 |
| 30k | statement | 30011.5 | 239.04 | 727.75 | 2930.09 | 99.8% | 1847.45 | 0.0 | None |
| 30k | paragraph | 30012.0 | 238.61 | 730.14 | 2921.92 | 99.8% | 1857.77 | 0.0 | None |
| 30k | data | 30013.5 | 237.8 | 739.97 | 2981.93 | 99.66% | 1870.46 | 0.0 | None |
| 30k | copybook | 30014 | 238.11 | 731.97 | 2915.43 | 100.0% | 1865.26 | 0.0 | None |

| Run | Start-up (grammars) | Threads | Files | Cycles | Wall | RSS after | Peak RSS |
|---|---|---|---|---|---|---|---|
| sample | 313.772 ms | 1 | 24 | 240 | 1941.4 ms | 86420 KB | 86420 KB |
| 3k | 319.08 ms | 1 | 16 | 256 | 163569.5 ms | 306080 KB | 332668 KB |
| 3k, 16 threads | 318.063 ms | 16 | 64 | 640 | 27383.3 ms | 1911572 KB | 1926016 KB |
| 10k | 323.673 ms | 1 | 4 | 64 | 649114.9 ms | 941944 KB | 941944 KB |
| 30k | 316.294 ms | 1 | 1 | 7 | 541191.5 ms | 2625016 KB | 5141136 KB |

## Commands, each a process (shortest of 3; peak RSS in KB)

| Corpus | Command | Seconds | Peak RSS | Exit |
|---|---|---|---|---|
| sample | check_all | 1.766 | 1587432 | 0 |
| sample | check_one | 0.711 | 89236 | 0 |
| sample | run | 0.527 | 81376 | 0 |
| sample | test | 0.385 | 80996 | 0 |
| 3k | check_one_options | 0.74 | 79000 | 0 |
| 3k | check_one | 1.08 | 92380 | 0 |
| 3k | lint_one | 1.131 | 92424 | 1 |
| 3k | check_all | 4.094 | 4473908 | 0 |
| 3k | check_one_jobs1 | 1.072 | 92168 | 0 |
| 3k | analyze | 8.159 | 1534660 | 0 |
| 3k | analyze_base | 1.757 | 237760 | 0 |
| 3k | check_parallel_1 | wall 1.094, slowest 1.093, median 1.093 | | [0] |
| 3k | check_parallel_8 | wall 1.129, slowest 1.122, median 1.1005 | | [0] |
| 3k | check_parallel_32 | wall 1.38, slowest 1.363, median 1.2585 | | [0] |
| 10k | check_one_options | 1.735 | 85080 | 0 |
| 10k | check_one | 2.074 | 99592 | 0 |
| 10k | lint_one | 2.208 | 98492 | 1 |
| 10k | check_all | 2.486 | 685160 | 0 |
| 10k | check_one_jobs1 | 2.067 | 98564 | 0 |
| 10k | analyze | 16.881 | 5331992 | 0 |
| 10k | analyze_base | 12.789 | 738240 | 0 |
| 10k | check_parallel_1 | wall 2.075, slowest 2.074, median 2.074 | | [0] |
| 10k | check_parallel_8 | wall 2.146, slowest 2.139, median 2.0975 | | [0] |
| 10k | check_parallel_32 | wall 2.308, slowest 2.291, median 2.2375 | | [0] |
| 30k | check_one_options | 5.217 | 191292 | 0 |
| 30k | check_one | 5.55 | 205632 | 0 |
| 30k | lint_one | 5.998 | 209676 | 1 |
| 30k | check_all | 5.717 | 444340 | 0 |
| 30k | check_one_jobs1 | 5.535 | 204632 | 0 |
| 30k | analyze | 533.084 | 12320128 | 0 |
| 30k | analyze_base | 529.035 | 5075184 | 0 |
| 30k | check_parallel_1 | wall 5.535, slowest 5.535, median 5.535 | | [0] |
| 30k | check_parallel_8 | wall 5.596, slowest 5.593, median 5.5595 | | [0] |
| 30k | check_parallel_32 | wall 5.757, slowest 5.747, median 5.724 | | [0] |

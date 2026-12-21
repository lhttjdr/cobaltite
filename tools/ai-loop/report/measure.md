# Is reparsing the bottleneck? Measurements

Made 2026-12-21 16:59 with `/home/ubuntu/standard-85/w/t0113-reparse-measure/target/release/cobaltite`.

## One cycle in a process that stays up (`loop_phases`), medians in ms of n samples

Cold parse and graph unit: the median of the samples in brackets (the cold parse only in the first round of each edit; the graph of the 30,000-line program only when opened, one run).

| Corpus | Edit | n | Valid | Lines | Lex+COPY | Parse with kept | Cold parse | Reused | Model | Diagnostics | Graph unit |
|---|---|---|---|---|---|---|---|---|---|---|---|
| sample | open | 24 | True | 29.5 | 1.42 | 3.42 |  | 0.0% | 0.76 | 0.0 | 0.51 (24) |
| sample | statement | 72 | True | 31.5 | 1.46 | 2.27 | 3.32 (24) | 93.44% | 0.78 | 0.0 | 0.54 (72) |
| sample | paragraph | 72 | True | 32.5 | 1.44 | 2.22 | 3.45 (24) | 100.0% | 0.79 | 0.0 | 0.56 (72) |
| sample | data | 72 | True | 34.5 | 1.45 | 2.38 | 3.47 (24) | 84.62% | 0.84 | 0.0 | 0.56 (72) |
| sample | copybook | 7 | True | 30 | 1.8 | 2.85 | 4.03 (7) | 88.89% | 1.06 | 0.0 | 0.65 (7) |
| 3k | open | 16 | True | 2997.0 | 40.3 | 320.21 |  | 0.0% | 78.84 | 0.0 | 339.66 (16) |
| 3k | statement | 80 | True | 3000.0 | 38.66 | 98.04 | 307.47 (16) | 98.2% | 83.37 | 0.0 | 334.22 (80) |
| 3k | paragraph | 80 | True | 3002.0 | 39.08 | 98.72 | 304.69 (16) | 98.21% | 83.3 | 0.0 | 324.28 (80) |
| 3k | data | 80 | True | 3005.0 | 39.22 | 99.95 | 305.03 (16) | 96.95% | 85.6 | 0.0 | 323.01 (80) |
| 3k | copybook | 10 | True | 2999.5 | 37.48 | 85.94 | 306.84 (10) | 99.74% | 78.5 | 0.0 |  |
| 3k, 16 threads | open | 64 | True | 2998.0 | 43.19 | 314.67 |  | 0.0% | 72.42 | 0.0 | 334.49 (64) |
| 3k, 16 threads | statement | 192 | True | 3000.0 | 42.06 | 90.51 | 318.27 (64) | 98.2% | 75.11 | 0.0 | 321.22 (192) |
| 3k, 16 threads | paragraph | 192 | True | 3001.0 | 41.42 | 90.38 | 317.07 (64) | 98.2% | 74.72 | 0.0 | 313.81 (192) |
| 3k, 16 threads | data | 192 | True | 3003.0 | 41.16 | 88.98 | 315.31 (64) | 96.93% | 75.9 | 0.0 | 311.26 (192) |
| 3k, 16 threads | copybook | 38 | True | 3000.0 | 67.11 | 116.0 | 334.53 (38) | 99.87% | 80.72 | 0.0 |  |
| 10k | open | 4 | True | 10002.0 | 89.47 | 974.46 |  | 0.0% | 355.49 | 0.0 | 9050.48 (4) |
| 10k | statement | 20 | True | 10004.5 | 88.72 | 239.39 | 960.21 (4) | 99.42% | 367.46 | 0.0 | 8950.06 (20) |
| 10k | paragraph | 20 | True | 10007.0 | 89.52 | 239.36 | 958.99 (4) | 99.42% | 364.54 | 0.0 | 8812.1 (20) |
| 10k | data | 20 | True | 10009.5 | 89.8 | 236.13 | 960.89 (4) | 99.01% | 368.22 | 0.0 | 8778.01 (20) |
| 10k | copybook | 4 | True | 10004.0 | 89.41 | 259.03 | 995.98 (4) | 99.96% | 378.66 | 0.0 |  |
| 30k | open | 1 | True | 30010 | 244.93 | 3134.17 |  | 0.0% | 1865.07 | 0.0 | 509149.09 (1) |
| 30k | statement | 2 | True | 30011.5 | 239.04 | 727.75 | 2930.09 (1) | 99.8% | 1847.45 | 0.0 |  |
| 30k | paragraph | 2 | True | 30012.0 | 238.61 | 730.14 | 2921.92 (1) | 99.8% | 1857.77 | 0.0 |  |
| 30k | data | 2 | True | 30013.5 | 237.8 | 739.97 | 2981.93 (1) | 99.66% | 1870.46 | 0.0 |  |
| 30k | copybook | 1 | True | 30012 | 251.15 | 821.99 | 3037.92 (1) | 100.0% | 1986.41 | 0.0 |  |

| Run | Start-up (grammars) | Threads | Files | Cycles | Wall | RSS after | Peak RSS |
|---|---|---|---|---|---|---|---|
| sample | 314.122 ms | 1 | 24 | 240 | 1825.9 ms | 85776 KB | 85776 KB |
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

## Profile of the 10,000-line program

`record -F 999 -g -o <10k corpus>/.perf.data /home/ubuntu/standard-85/w/t0113-reparse-measure/target/release/examples/loop_phases <10k corpus> --files 1 --rounds 1`, then `perf report --children --sort symbol -g none`: children %, self %, symbol.

```
56.93% 52.96% cobaltite_graph::data::build - -
56.92% 0.00% cobaltite_graph::data::reaches (inlined) - -
4.64% 4.59% <core::iter::adapters::map::Map<core::ops::range::Range<usize>, cobaltite_graph::data::reaches::{closure#4}> as core::it
4.45% 0.00% <core::ops::range::Range<usize> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::adapters::map::map_fo
3.19% 0.00% core::iter::adapters::map::map_fold::<usize, u64, (), cobaltite_graph::data::reaches::{closure#4}, core::iter::traits::i
3.02% 0.00% cobaltite_graph::data::reaches::{closure#4} (inlined) - -
0.52% 0.04% cobaltite_graph::unit - -
0.32% 0.20% <alloc::vec::Vec<u64> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<u64, core::iter::adapters::map::Map<core:
0.17% 0.00% cobaltite_graph::data::reaches::{closure#5} (inlined) - -
0.16% 0.00% <alloc::vec::Vec<u64>>::extend_trusted::<core::iter::adapters::map::Map<core::ops::range::Range<usize>, cobaltite_graph:
0.16% 0.00% core::iter::traits::iterator::Iterator::for_each::call::<u64, <alloc::vec::Vec<u64>>::extend_trusted<core::iter::adapter
0.03% 0.00% <core::iter::adapters::map::Map<core::ops::range::Range<usize>, cobaltite_graph::data::reaches::{closure#4}>>::new (inli
0.03% 0.00% <core::ops::range::Range<usize> as core::iter::traits::iterator::Iterator>::map::<u64, cobaltite_graph::data::reaches::{
0.02% 0.00% core::iter::adapters::map::map_fold::<usize, u64, (), cobaltite_graph::data::reaches::{closure#4}, core::iter::traits::i
0.01% 0.01% cobaltite_semantics::analyze_by - -
0.01% 0.00% cobaltite_graph::data::reaches::{closure#3} (inlined) - -
0.01% 0.00% <alloc::vec::Vec<u64> as alloc::vec::spec_extend::SpecExtend<u64, core::iter::adapters::map::Map<core::ops::range::Range
0.01% 0.00% <alloc::vec::Vec<u64>>::extend_trusted::<core::iter::adapters::map::Map<core::ops::range::Range<usize>, cobaltite_graph:
0.01% 0.00% <alloc::vec::Vec<u64> as alloc::vec::spec_from_iter::SpecFromIter<u64, core::iter::adapters::map::Map<core::ops::range::
0.01% 0.00% <alloc::vec::Vec<u64> as core::iter::traits::collect::FromIterator<u64>>::from_iter::<core::iter::adapters::map::Map<cor
```

Redone 2026-12-21 18:16: sample phases; copybook step of each corpus (one round, no graph); perf profile of the 10k corpus.

# 302 reds: commits reported for the rejoin (session after provider switch)

| task | branch / worktree | commit | what | tests on pool |
| --- | --- | --- | --- | --- |
| T1070, T1089 | t1070-t1089, koopa-rs-t1070-t1089 | 1ec8cc133 | gc_tabs: -XX:-UsePerfData flags | unit_test 1/1, gc_tabs 9/9 ok |
| T0377 | t0377-evidence-2, koopa-rs-t0377-evidence | 0579330e7 | rules.rs test compares only the "only assumed" lines | rules 2/2 ok on merged tree |
| T1215 | t1215-returning, koopa-rs-t1215-returning | b13830636 | flow/known.tsv: the five RETURNING programs on the known-gap line (graph gap is T1187's RIF-074) | reads 1 passed, 1254 programs; precheck ok |
| integration cases 302 (it302-wait-t1212) | it302-wait-t1212, koopa-rs-it302 | 084960c79 | -I all for Pro*COBOL INCLUDE; project `sources = ["."]` | both tests pass on pool |
| T0048 | t0048-call-reach, koopa-rs-t0048-call-reach | 45dfbcc38 | return 1 (LLVM RETURNING length, guide, rows UKC-132..134) + MQ test in.toml other-files | precheck ok, compile 102/1 pass, three_ways 86, MQ 2 passed on pool |
| T1192 | t1192-passwords 8b1731184; join t1192-join ca3947d36 | 8b1731184 / ca3947d36 | test project TOML (`sources = ["."]`, `[source] dialect = "mf", sql = "openesql"`), clippy single_range; join renewed from batch302-try2 | precheck ok; join: json 33, graph 1, interp sql 1, java sql 1, descriptions 1, core password 1 all passed |

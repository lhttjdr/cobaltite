# Language server: latency per edit. Measurements

Made 2026-12-21 18:16 with `/home/ubuntu/standard-85/w/t0148-lsp-latency/target/release/cobaltite-lsp` (`tools/ai-loop/lsp_latency.py`).

## Latency of an edit until publishDiagnostics, medians in ms

The server waits 250 ms after the last message before it analyzes (`wait`). `drop` (the version before released) happens during that wait. `parse`, `model`, `names`, `index` (the index entry: programs, calls, copies, tables, messages, call summaries) and `calls` (the call check) are of `lsp_phases` on the same versions; `other` is what the server's latency has beyond them.

| Size | Where | Line | Latency | Wait | Parse (kept) | Model | Names | Index | Calls | Other | Drop | Diagnostics |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3k | start | 7 | 730.5 | 250 | 94.5 | 87.3 | 1.2 | 287.7 | 0.1 | 12.1 | 9.7 | 30 |
| 3k | middle | 1511 | 746.1 | 250 | 95.4 | 88.0 | 1.2 | 296.7 | 0.1 | 25.2 | 9.5 | 30 |
| 3k | end | 3010 | 750.1 | 250 | 98.1 | 89.3 | 1.1 | 307.0 | 0.1 | 0.7 | 10.2 | 30 |
| 10k | start | 7 | 3718.1 | 250 | 271.7 | 422.3 | 2.8 | 2720.5 | 0.2 | 124.7 | 29.7 | 34 |
| 10k | middle | 5023 | 3844.2 | 250 | 287.0 | 451.4 | 4.2 | 3565.5 | 0.3 | -696.6 | 37.4 | 34 |
| 10k | end | 10014 | 3888.0 | 250 | 303.1 | 492.9 | 4.5 | 5475.3 | 0.3 | -3294.8 | 51.3 | 34 |
| 30k | start | 7 | 32077.5 | 250 | 810.9 | 2047.5 | 14.7 | 30515.5 | 3.4 | -1428.9 | 122.7 | 317 |
| 30k | middle | 15016 | 32183.5 | 250 | 793.6 | 2016.1 | 14.6 | 29975.4 | 3.2 | -335.8 | 105.1 | 317 |
| 30k | end | 30022 | 32551.4 | 250 | 794.3 | 2040.1 | 15.2 | 30311.2 | 1.2 | -237.9 | 110.4 | 317 |

## Open, requests, memory

| Size | Lines | Programs | Open (ms) | Background read (s) | documentSymbol | definition | hover | completion | Edit + definition at once (median ms) | RSS after open | Peak RSS (server) | Peak RSS (lsp_phases) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3k | 2998 | 8 | 1284.026 | 1.364 | 2.736 ms (1 item(s)) | 0.321 ms (1 item(s)) | 0.062 ms (error -32601: textDocument/hover is not supported) | 0.052 ms (error -32601: textDocument/completion is not supported) | 467.2 | 92904 KB | 829868 KB | 96184 KB |
| 10k | 10002 | 4 | 4449.005 | 4.778 | 3.997 ms (1 item(s)) | 0.085 ms (1 item(s)) | 0.042 ms (error -32601: textDocument/hover is not supported) | 0.036 ms (error -32601: textDocument/completion is not supported) | 3154.3 | 117680 KB | 1088788 KB | 152588 KB |
| 30k | 30010 | 2 | 29129.023 | 28.592 | 10.74 ms (1 item(s)) | 0.167 ms (1 item(s)) | 0.065 ms (error -32601: textDocument/hover is not supported) | 0.047 ms (error -32601: textDocument/completion is not supported) | 24790.8 | 274304 KB | 1579868 KB | 370056 KB |

# Language server: latency per edit. Measurements

Made 2026-12-21 19:31 with `../target/release/cobaltite-lsp` (`tools/ai-loop/lsp_latency.py`).

## Latency of an edit until publishDiagnostics, medians in ms

The server waits 250 ms after the last message before it analyzes (`wait`). `drop` (the version before released) happens during that wait. `parse`, `model`, `names`, `index` (the index entry: programs, calls, copies, tables, messages, call summaries) and `calls` (the call check) are of `lsp_phases` on the same versions; `other` is what the server's latency has beyond them.

| Size | Where | Line | Latency | Wait | Parse (kept) | Model | Names | Index | Calls | Other | Drop | Diagnostics |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3k | start | 7 | 448.7 | 250 | 92.1 | 86.4 | 1.1 | 13.5 | 0.1 | 4.0 | 8.4 | 30 |
| 3k | middle | 1509 | 452.0 | 250 | 92.8 | 87.7 | 1.2 | 13.6 | 0.1 | 7.5 | 8.5 | 30 |
| 3k | end | 3006 | 453.2 | 250 | 93.6 | 88.8 | 1.2 | 13.9 | 0.1 | 7.4 | 8.7 | 30 |
| 10k | start | 7 | 1005.7 | 250 | 266.0 | 410.8 | 3.9 | 49.9 | 0.3 | 23.9 | 27.6 | 34 |
| 10k | middle | 5021 | 980.7 | 250 | 280.9 | 441.4 | 2.9 | 62.6 | 0.3 | -26.5 | 26.4 | 34 |
| 10k | end | 10010 | 985.7 | 250 | 274.7 | 428.3 | 4.0 | 50.6 | 0.3 | -25.0 | 30.7 | 34 |
| 30k | start | 7 | 3227.8 | 250 | 831.6 | 1983.2 | 14.1 | 153.1 | 3.2 | 36.8 | 105.5 | 317 |
| 30k | middle | 15014 | 3254.6 | 250 | 766.5 | 1986.8 | 13.8 | 153.8 | 1.2 | 73.5 | 98.2 | 317 |
| 30k | end | 30018 | 3260.4 | 250 | 759.1 | 1981.3 | 13.2 | 153.7 | 1.2 | 100.2 | 102.0 | 317 |

## Open, requests, memory

| Size | Lines | Programs | Open (ms) | Background read (s) | documentSymbol | definition | hover | completion | Edit + definition at once (median ms) | RSS after open | Peak RSS (server) | Peak RSS (lsp_phases) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3k | 2998 | 8 | 1027.03 | 1.063 | 2.723 ms (1 item(s)) | 0.317 ms (1 item(s)) | 0.061 ms (error -32601: textDocument/hover is not supported) | 0.053 ms (error -32601: textDocument/completion is not supported) | 212.4 | 93580 KB | 829348 KB | 97384 KB |
| 10k | 10002 | 4 | 2073.765 | 2.167 | 1.824 ms (1 item(s)) | 0.101 ms (1 item(s)) | 0.033 ms (error -32601: textDocument/hover is not supported) | 0.036 ms (error -32601: textDocument/completion is not supported) | 753.4 | 117656 KB | 1088020 KB | 145696 KB |
| 30k | 30010 | 2 | 5824.219 | 6.536 | 11.208 ms (1 item(s)) | 0.149 ms (1 item(s)) | 0.059 ms (error -32601: textDocument/hover is not supported) | 0.045 ms (error -32601: textDocument/completion is not supported) | 2952.7 | 274244 KB | 1580792 KB | 380208 KB |

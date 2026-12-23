# Language server: latency per edit. Measurements

Made 2026-12-23 04:54 with `cobaltite-lsp` (before T0160) (`tools/ai-loop/lsp_latency.py`).

The build before T0160 always waits 250 ms; the sentence about the wait below describes the build after it.

## Latency of an edit until publishDiagnostics, medians in ms

The server waits after the last message, as long as the last analysis of the document took (50 to 250 ms), before it analyzes. `drop` (the version before released) happens during that wait. `parse`, `model`, `names`, `index` (the index entry: programs, calls, copies, tables, messages, call summaries) and `calls` (the call check) are of `lsp_phases` on the same versions; `wait and other` is what the server's latency has beyond them.

| Size | Where | Line | Latency | Parse (kept) | Model | Names | Index | Calls | Wait and other | Drop | Diagnostics |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1k | start | 7 | 345.2 | 50.8 | 29.1 | 0.7 | 5.8 | 0.1 | 258.6 | 3.2 | 170 |
| 1k | middle | 520 | 346.7 | 54.3 | 29.4 | 0.7 | 5.9 | 0.1 | 255.7 | 3.3 | 170 |
| 1k | end | 1013 | 347.5 | 51.4 | 30.0 | 0.7 | 6.0 | 0.1 | 259.4 | 3.3 | 170 |
| 3k | start | 7 | 453.7 | 105.5 | 76.4 | 1.2 | 14.0 | 0.1 | 255.3 | 9.0 | 465 |
| 3k | middle | 1509 | 455.8 | 107.5 | 78.5 | 1.2 | 14.3 | 0.1 | 256.1 | 9.3 | 465 |
| 3k | end | 3006 | 460.4 | 108.3 | 79.9 | 1.2 | 14.4 | 0.1 | 256.7 | 9.5 | 465 |
| 10k | start | 7 | 940.6 | 302.8 | 302.7 | 4.4 | 50.8 | 0.3 | 272.0 | 26.6 | 1489 |
| 10k | middle | 5021 | 969.2 | 307.5 | 329.2 | 4.7 | 55.4 | 0.3 | 292.1 | 27.2 | 1489 |
| 10k | end | 10010 | 994.7 | 332.6 | 341.3 | 4.9 | 58.5 | 0.3 | 260.1 | 32.0 | 1489 |
| 30k | start | 7 | 2530.8 | 1003.0 | 1133.4 | 19.4 | 195.9 | 3.4 | 176.6 | 120.8 | 4682 |
| 30k | middle | 15014 | 2872.1 | 1089.6 | 1267.0 | 18.3 | 219.4 | 1.4 | 240.6 | 136.4 | 4682 |
| 30k | end | 30018 | 3103.0 | 1091.8 | 1359.6 | 18.9 | 237.8 | 1.4 | 379.8 | 143.7 | 4682 |

## Typing: 8 edits in the middle, a gap apart

Latency: from the last edit to its publishDiagnostics (lowest to highest of the rounds). Wasted: the edits before the last which were analyzed and published anyway (of 7).

| Size | Gap (ms) | Latency (ms) | Wasted |
|---|---|---|---|
| 1k | 150 | 348–350 | 0, 0, 0 |
| 3k | 150 | 465–469 | 0, 0, 0 |
| 10k | 150 | 1003–1046 | 0, 0, 0 |
| 30k | 150 | 3096–3192 | 0, 0, 0 |

## Open, requests, memory

| Size | Lines | Programs | Open (ms) | Background read (s) | documentSymbol | definition | hover | completion | Edit + definition at once (median ms) | RSS after open | Peak RSS (server) | Peak RSS (lsp_phases) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1k | 1005 | 8 | 788.214 | 0.812 | 1.028 ms (1 item(s)) | 0.076 ms (1 item(s)) | 0.055 ms (1 item(s)) | 3.649 ms (1 item(s)) | 108.8 | 88904 KB | 714088 KB | 87448 KB |
| 3k | 2998 | 8 | 1039.019 | 1.113 | 1.314 ms (1 item(s)) | 0.069 ms (1 item(s)) | 0.05 ms (1 item(s)) | 2.553 ms (1 item(s)) | 222.1 | 99616 KB | 836444 KB | 100740 KB |
| 10k | 10002 | 4 | 2025.276 | 2.316 | 3.758 ms (1 item(s)) | 0.122 ms (1 item(s)) | 0.067 ms (1 item(s)) | 3.381 ms (1 item(s)) | 751.2 | 139004 KB | 1112096 KB | 169916 KB |
| 30k | 30010 | 2 | 4996.494 | 5.631 | 12.094 ms (1 item(s)) | 0.151 ms (1 item(s)) | 0.076 ms (1 item(s)) | 7.059 ms (1 item(s)) | 2747.5 | 317816 KB | 1619056 KB | 414928 KB |

## 30k again, the box quieter (load average 14-29)

| Size | Where | Line | Latency | Parse (kept) | Model | Names | Index | Calls | Wait and other | Drop | Diagnostics |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 30k | start | 7 | 2622.3 | 958.8 | 1104.1 | 16.9 | 188.1 | 3.9 | 349.2 | 116.9 | 4682 |
| 30k | middle | 15014 | 2831.3 | 1021.3 | 1208.9 | 19.1 | 215.5 | 1.9 | 374.4 | 134.8 | 4682 |
| 30k | end | 30018 | 2989.6 | 1021.1 | 1254.8 | 19.0 | 224.8 | 1.7 | 467.7 | 131.2 | 4682 |

| Size | Gap (ms) | Latency (ms) | Wasted |
|---|---|---|---|
| 30k | 150 | 3651–3982 | 0, 0, 0 |


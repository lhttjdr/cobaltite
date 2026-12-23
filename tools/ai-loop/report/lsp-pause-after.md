# Language server: latency per edit. Measurements

Made 2026-12-23 04:59 with `cobaltite-lsp` (after T0160) (`tools/ai-loop/lsp_latency.py`).

## Latency of an edit until publishDiagnostics, medians in ms

The server waits after the last message, as long as the last analysis of the document took (50 to 250 ms), before it analyzes. `drop` (the version before released) happens during that wait. `parse`, `model`, `names`, `index` (the index entry: programs, calls, copies, tables, messages, call summaries) and `calls` (the call check) are of `lsp_phases` on the same versions; `wait and other` is what the server's latency has beyond them.

| Size | Where | Line | Latency | Parse (kept) | Model | Names | Index | Calls | Wait and other | Drop | Diagnostics |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1k | start | 7 | 188.9 | 52.5 | 29.7 | 0.7 | 6.4 | 0.1 | 100.0 | 3.7 | 170 |
| 1k | middle | 520 | 202.5 | 53.4 | 30.2 | 0.7 | 6.2 | 0.1 | 99.5 | 3.7 | 170 |
| 1k | end | 1013 | 193.0 | 52.9 | 30.9 | 0.7 | 6.4 | 0.1 | 103.8 | 3.9 | 170 |
| 3k | start | 7 | 424.0 | 109.9 | 78.4 | 1.2 | 14.6 | 0.1 | 215.0 | 9.5 | 465 |
| 3k | middle | 1509 | 427.3 | 110.7 | 79.5 | 1.2 | 14.8 | 0.1 | 222.2 | 9.9 | 465 |
| 3k | end | 3006 | 440.4 | 111.0 | 81.4 | 1.2 | 15.1 | 0.2 | 232.9 | 9.9 | 465 |
| 10k | start | 7 | 986.6 | 320.1 | 324.7 | 4.7 | 56.2 | 0.3 | 281.0 | 31.2 | 1489 |
| 10k | middle | 5021 | 1039.5 | 330.4 | 413.1 | 7.4 | 77.3 | 0.3 | 165.3 | 34.8 | 1489 |
| 10k | end | 10010 | 1052.1 | 386.0 | 423.2 | 7.4 | 84.9 | 0.3 | 147.2 | 47.7 | 1489 |
| 30k | start | 7 | 2802.1 | 1103.7 | 1298.4 | 26.9 | 272.4 | 4.0 | 131.0 | 161.3 | 4682 |
| 30k | middle | 15014 | 3991.3 | 1172.8 | 1418.5 | 23.7 | 247.2 | 1.4 | 947.0 | 165.2 | 4682 |
| 30k | end | 30018 | 3619.7 | 1084.4 | 1321.6 | 18.2 | 237.1 | 1.1 | 925.7 | 136.3 | 4682 |

## Typing: 8 edits in the middle, a gap apart

Latency: from the last edit to its publishDiagnostics (lowest to highest of the rounds). Wasted: the edits before the last which were analyzed and published anyway (of 7).

| Size | Gap (ms) | Latency (ms) | Wasted |
|---|---|---|---|
| 1k | 150 | 240–294 | 5, 5, 5 |
| 3k | 150 | 443–461 | 0, 0, 0 |
| 10k | 150 | 1053–1087 | 0, 0, 0 |
| 30k | 150 | 4383–4505 | 1, 0, 1 |

## Open, requests, memory

| Size | Lines | Programs | Open (ms) | Background read (s) | documentSymbol | definition | hover | completion | Edit + definition at once (median ms) | RSS after open | Peak RSS (server) | Peak RSS (lsp_phases) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1k | 1005 | 8 | 795.364 | 0.811 | 0.91 ms (1 item(s)) | 0.067 ms (1 item(s)) | 0.062 ms (1 item(s)) | 3.036 ms (1 item(s)) | 103.2 | 88092 KB | 714136 KB | 89076 KB |
| 3k | 2998 | 8 | 1057.299 | 1.163 | 1.516 ms (1 item(s)) | 0.137 ms (1 item(s)) | 0.06 ms (1 item(s)) | 3.694 ms (1 item(s)) | 233.3 | 102400 KB | 840104 KB | 100860 KB |
| 10k | 10002 | 4 | 2081.576 | 2.319 | 4.948 ms (1 item(s)) | 0.131 ms (1 item(s)) | 0.074 ms (1 item(s)) | 4.502 ms (1 item(s)) | 781.6 | 139624 KB | 1117152 KB | 174268 KB |
| 30k | 30010 | 2 | 4975.745 | 6.042 | 11.849 ms (1 item(s)) | 0.167 ms (1 item(s)) | 0.09 ms (1 item(s)) | 4.938 ms (1 item(s)) | 3983.1 | 318104 KB | 1619740 KB | 390360 KB |

## 30k again, the box quieter (load average 14-29)

| Size | Where | Line | Latency | Parse (kept) | Model | Names | Index | Calls | Wait and other | Drop | Diagnostics |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 30k | start | 7 | 2668.7 | 1004.5 | 1129.5 | 18.4 | 188.9 | 3.5 | 314.7 | 106.1 | 4682 |
| 30k | middle | 15014 | 2839.4 | 1036.1 | 1228.0 | 19.4 | 211.7 | 1.4 | 302.4 | 126.2 | 4682 |
| 30k | end | 30018 | 2907.1 | 1050.1 | 1314.5 | 18.3 | 231.9 | 1.3 | 320.7 | 130.7 | 4682 |

| Size | Gap (ms) | Latency (ms) | Wasted |
|---|---|---|---|
| 30k | 150 | 3144–3769 | 0, 0, 0 |


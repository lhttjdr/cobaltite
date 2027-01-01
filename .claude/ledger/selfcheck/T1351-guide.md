# T1351: what the guide and the evidence have to say (guide: en, zh, ja, in the commit of the code)

| Place | Then |
| --- | --- |
| `docs/using/control-flow.md`, "Results of earlier builds and now", and `docs/using/other-results.md` | the lines below |
| `docs/using/control-flow.md`, "From the message to the remedy" | `not supported: ALTER in R, which is RECURSIVE, …` with the remedy as an example: the program of CTL-411 before and after, with `GO TO P1 P2 P3 DEPENDING ON W`, `01 W PIC 9 VALUE 1.` in LOCAL-STORAGE, and `MOVE 2 TO W` in place of the ALTER |
| `docs/dialects/compatibility/README.md`, IBM | ALTER in a program with RECURSIVE and in a method: refused (p. 317) |
| `docs/evidence/micro-focus.md` | the entry below (English only) |

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus: a program with a `LOCAL-STORAGE SECTION` which calls itself, and changes a GO TO by ALTER | The change of one call was seen by the others | Each call begins with the GO TO as written, and has its own change behind the inner call | nothing |
| Micro Focus: the same in an independent segment (50 and above) | The change was lost behind the inner call | It is there | nothing |
| Micro Focus: a method with ALTER, in `run` and compiled programs | The change stayed for the next INVOKE | Each INVOKE begins with the GO TO as written | Keep the state in an item of the object |
| IBM: ALTER in a program with `RECURSIVE`, or in a method | It ran | Refused before the run | `GO TO … DEPENDING ON` with an item of `LOCAL-STORAGE`, or an `IF` |

Not affected: a program which is called again after it came back; the change stays.

## Evidence entry

**Question:** Micro Focus, a program which is not recursive is called again: does a GO TO which ALTER changed go where ALTER sent it?

- Stays: HRLHLHPDF804 (ED 7.0 en), "on all other entries […] the state of the program […] remains unchanged from its state when last exited"; HRLHLHPDF907 excepts the ranges of PERFORM only; `lrpdf1` 4.2.3.1 of Object COBOL 4.1 and FIPS 21-2, PDF p. 522, set it to its first state only with the initial state.
- As written: `lyz1742953030681` (VC 12.0 en), HRLHLHCPRO01U958 (ED 2.1 en): "Whenever an instance of a function, method or program is activated".
- Searched on the web without a result: Bing (English, Japanese, Chinese), Yahoo! JAPAN (Japanese), DuckDuckGo (English; the page came without results). Google asked for a captcha.
- Result: the pages contradict each other; Cobaltite keeps the change. No example of a page has ALTER and a second CALL.

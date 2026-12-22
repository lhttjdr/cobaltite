---
id: T0267
title: "Names in the source encoding (MCS): queue and terminal names in cobaltite-mcs and native"
owner: runtime-engineer
priority: high (Japanese names)
size: S
estimate_h: 1.0
actual_min: 13
progress: 100
state: merged
worktree: ../koopa-rs-t0267-mcs-names
branch: t0267-mcs-names
depends: [T0264, T0265]
claims: [crates/cobaltite-mcs/src/cd.rs, native calls into cobaltite-mcs]
evidence: [T0257 audit, T0264 Notes for others]
commits: [54604857b]
updated: 2026-12-23
---

## Brief

cobaltite-mcs `cd.rs` still reads queue and terminal names lossily (UTF-8 with U+FFFD). Its functions cannot report an error, some are static, and native calls them. Make them take the source encoding and report invalid bytes as a refusal (as T0264 did for the interpreter: Objects::name_in), changing the native calls accordingly. Tests in Shift_JIS and EUC-JP, interp and native equal. Docs en/zh/ja, compatibility row.

## Time

- 2026-12-23 06:14 → 06:27 (13 min) runtime-engineer

## Log

- 2026-12-23 pm: created from T0264 Open.
- 2026-12-23 06:14 runtime-engineer: started in ../koopa-rs-t0267-mcs-names.
- 2026-12-23 06:16 evidence: atcomm (SE 4.0 SP2 classic, local reference): SYMBOLIC QUEUE/SUB-QUEUE-1..3/SOURCE/TERMINAL/DESTINATION are PIC X(12), "文字位置 1-12" → names are the bytes of the item in the source encoding; 12 bytes is the item size. MCS configuration names are ASCII only (config.rs name_of), so the non-ASCII names come only from the program and from --started-by/--started-by-terminal/COBALTITE_STARTED_BY.
- 2026-12-23 06:20 cd.rs: new `Cd { name, encoding }`; reading strict (decode_strict_with), refusal `not supported: the SYMBOLIC QUEUE of INQ: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`; writing (put_initial, received queue/source) via encode_with, refusing an unmappable character or > 12 bytes instead of cutting/writing UTF-8. All Terminals fns return Result. mcs now depends on cobaltite-core (Cargo.lock: one line). interp communication.rs and native communication.rs adapted (native: Ctx::cd_of, Ctx::named → fail).
- 2026-12-23 06:24 EC2: check --workspace --tests 0 warnings; mcs+interp+native+llvm 46 binaries 954 passed 0 failed; cli --test compile 12/12, all 265 programs, no Skipped (new cases mcs-names-shift-jis, mcs-names-euc-jp); manual_pages 2/2.
- 2026-12-23 06:26 commit 54604857b. progress 100% (all done criteria met). Note: my ec2.md "In use" line was never written (edit script needed python, absent); usage logged afterwards.

## Result

Commit 54604857b on t0267-mcs-names (from main 626fdc19d).

- cobaltite-mcs cd.rs: names in a CD area read strictly in the source encoding and written in it (`Cd { name, encoding }`); bytes of no character refused before the MCS is asked; a started/received name that the encoding lacks or that exceeds the 12 bytes of the item refused, not cut (atcomm, PIC X(12)). Terminals::{receive, received, count, send, sent, purge, switch, switched} and put_initial return Result<_, String>.
- interp communication.rs: Cd from the current program (name, source_encoding), Problem::Text. native communication.rs: Cd from CdMeta + meta.source_encoding, ctx.fail with the same text.
- Tests: mcs cd::tests names_of_a_queue_in_the_encoding_of_the_source_atcomm, names_with_bytes_of_no_character_are_refused_atcomm, names_put_in_the_encoding_of_the_source_atcomm; interp tests/communication_names_in_source_encoding.rs (3 tests, Shift_JIS + EUC-JP: queue/sub-queue/source names, refusals for QUEUE/SUB-QUEUE-1/SOURCE/TERMINAL, started terminal 端末 round trip, 14-byte and Korean refusals); cli compile cases mcs-names-shift-jis, mcs-names-euc-jp (run = compiled).
- Docs en/zh/ja: input.md (bullet replaces "Not yet: CD names"), communication.md (row "Names in the area of a CD"), compatibility.md row "Names which literals give" (MCS no longer a reason for ◐; ◐ stays for Java).
- Open:
  - Java translation of the communication module not touched (row stays ◐ for Java).
  - mcs lib.rs queue_names (--started-by, COBALTITE_STARTED_BY) still checks 12 bytes of UTF-8, so a Japanese name of 5-6 kanji (10-12 bytes in Shift_JIS) is refused there before the encoding is known; harmless (a refusal), could take the encoding later.
  - The started-by path is not in the compile harness (run gets --started-by, the program COBALTITE_STARTED_BY; the harness has no option for both); native uses the same cd::put_initial, covered by mcs unit tests.
  - EBCDIC sources: CD areas are not converted (as before).

## Notes for others
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
- 2026-12-23 06:27 pm: verified 54604857b; ready-to-merge. Open items -> T0284.
- 2026-12-23 06:55 pm: merged in batch 213 (main 4bef3684a), pushed.

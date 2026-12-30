# T1269 review points: UCA052 and UCA021, cut out of T1223 (its numbers kept)

P12 UCA052: DISPLAY, MOVE, CBL_WRITE_FILE, CALL by item BY REFERENCE and BY CONTENT, MFU_ASSERT_FAIL show the bytes from before; a buffer without a value is still not known; UCA059 beside it stays.
P13 UCA021: the remedy of the message is tried as it is written, in each way which supports the convention; for INVOKE with RETURNING and a header with 1024 the message names it only if it holds there.

## Binding for the code (review, 2026-12-30)

- MLM-116, 139, 147, 149 and 150 still expect UCA052 in design/cases/mf-library-memory.tsv: rewrite them in the same commit, with their tests (unit_test.rs:463 names the code). What MLB-020 changes is a row in run, compiled and Java: DISPLAY, MOVE and CBL_WRITE_FILE of the buffer.
- `untold_buffer` stays for UCA059 (CBL_CHECK_FILE_EXIST); its comments in byte_files.rs:76, ir library.rs:174, undefined.rs:299 change. In java library.rs:243 the place in the list is the number which CobolByteFiles.java uses: both change together.
- UCA021: the remedy was tried with run, literal and item (CALL STD "CBL_OR", CALL STD N): "or". Run it compiled before the words go in. `refused_with_1024` also answers for routines which are not of the library (DL/I, SQLLIB, MQI): try one, or give the remedy only for `libraries::executed`.
- docs: library-routines.md:262, unspecified-behaviour.md:235 and 850, inventory:688, en, zh, ja.

## Binding for the code (design review, code-reviewer, 2026-12-30)

- Evidence of UCA052: 12161 proves nothing and is no longer to be cited as a result. Its byte-count was `pic x(8) comp-x` where the routine takes 4 bytes (corrected by the vendor's staff at the end of the thread), so the count of both calls is not known or 0; the buffer was blank after the read with flags 0 too. Saved text: ~/.cobaltite/scratch-moved/points-web/arithmetic-data-run/all/12161.txt.
- What carries it: 18676, an article of the vendor's knowledge base (KB 7148, Net Express and Server Express, no release told): both calls gave 0, no data came with flags 128, and "Setting the flags to 0 resolved the no data returned in the input buffer issue", so nothing else was wrong; and the vendor's staff in 12161 (2024, Visual COBOL): flags 128 "simply returns the size of the file into the file-offset data-item". Correct docs/evidence/micro-focus.md (flags 128), design/mf-library-byte-streams.md, the source of MLB-020 and the reason in [retired]. Say that the program of 18676 is told and not shown, and that no release is named.
- UCA021: the remedy is for a CALL of a routine only; for a routine whose behaviour the page ties to 1024 (`CALL "SYSTEM"` compatible with RM/COBOL, sjz1742952238557) do not name it, if that name comes here at all.

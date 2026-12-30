# T1269 review points: UCA052 and UCA021, cut out of T1223 (its numbers kept)

P12 UCA052: DISPLAY, MOVE, CBL_WRITE_FILE, CALL by item BY REFERENCE and BY CONTENT, MFU_ASSERT_FAIL show the bytes from before; a buffer without a value is still not known; UCA059 beside it stays.
P13 UCA021: the remedy of the message is tried as it is written, in each way which supports the convention; for INVOKE with RETURNING and a header with 1024 the message names it only if it holds there.

## Binding for the code (review, 2026-12-30)

- MLM-116, 139, 147, 149 and 150 still expect UCA052 in design/cases/mf-library-memory.tsv: rewrite them in the same commit, with their tests (unit_test.rs:463 names the code). What MLB-020 changes is a row in run, compiled and Java: DISPLAY, MOVE and CBL_WRITE_FILE of the buffer.
- `untold_buffer` stays for UCA059 (CBL_CHECK_FILE_EXIST); its comments in byte_files.rs:76, ir library.rs:174, undefined.rs:299 change. In java library.rs:243 the place in the list is the number which CobolByteFiles.java uses: both change together.
- UCA021: the remedy was tried with run, literal and item (CALL STD "CBL_OR", CALL STD N): "or". Run it compiled before the words go in. `refused_with_1024` also answers for routines which are not of the library (DL/I, SQLLIB, MQI): try one, or give the remedy only for `libraries::executed`.
- docs: library-routines.md:262, unspecified-behaviour.md:235 and 850, inventory:688, en, zh, ja.

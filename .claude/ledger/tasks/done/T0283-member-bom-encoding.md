---
id: T0283
title: "Copybook encoding: a member's own byte order mark sets its encoding (GUID-8D8BB85B); LSP warns on COBALTITE_ENCODING mismatch"
owner: grammar-engineer
priority: high (Japanese; raised 2026-12-23 by the user)
size: S
estimate_h: 1.0
actual_min: 52
progress: 100
state: merged
worktree: ../koopa-rs-t0283-member-bom
branch: t0283-member-bom
depends: [T0260, T0275]
claims: [cobaltite-cobol member reading, apps/cobaltite-lsp]
evidence: [tasks/T0260-project-encoding-per-copybook.md Result; MF GUID-8D8BB85B]
commits: [09e7a4afd, 01d0bf773, 75ca15e80, 499e3a894]
finished: 2026-12-23 07:40
updated: 2026-12-23 08:42
---

## Brief

From T0260 Open: per GUID-8D8BB85B a file's byte order mark overrides SOURCE-ENCODING; a member's own UTF-8 BOM does not yet change its encoding. Implement with tests; and give the LSP the same COBALTITE_ENCODING warning the CLI has.

## Time
- 2026-12-23 06:56 → 07:16 grammar-engineer (20 min)
- 2026-12-23 07:21 → 07:40 grammar-engineer (19 min, review fixes M1 L1-L5)
- 2026-12-23 07:17 → 07:22 reviewer (5 min)
- 2026-12-23 07:43 → 07:45 grammar-engineer (2 min, CURRENCY SIGN open items)
- 2026-12-23 08:36 → 08:39 grammar-engineer (3 min, finishing: lock, tests)
- 2026-12-23 08:39 → 08:42 reviewer (3 min, re-review)

## Log

- 2026-12-23 pm: created from T0260 Open.
- 2026-12-23 06:56 grammar-engineer: started in worktree koopa-rs-t0283-member-bom from 4bef3684a.
- 2026-12-23 07:06 grammar-engineer: BOM per file in core reader (read_source_file_checked/with -> UTF-8, per-thread MARKED set), own_file_encoding by mark, bad-bytes naming, refusal message, format, LSP encoding + COBALTITE_ENCODING diagnostic; tests + docs written; to EC2. progress 60 (code+docs done, tests not run).

- 2026-12-23 07:12 grammar-engineer: bug found by own test: a stale per-thread mark made a member read again in UTF-8 after its mark was removed; fixed (member read first in the project's encoding only, InOwnEncoding::enter_to_read / cobol util project_file_encoding). EC2: check --workspace --tests 0 warnings; core/cobol/lsp all, parser source_bytes+bad_bytes, cli project_encoding+format+input+bad_bytes, rules manual_pages: all ok; -p parser/semantics/interp/project 71 binaries 1492/1492; COBALTITE_GOLDEN=full release golden 3/3. NIST not run (batch).
- 2026-12-23 07:16 grammar-engineer: committed 09e7a4afd; progress 100 (all done-criteria met). state review.

- 2026-12-23 07:22 reviewer: reviewed 09e7a4afd (read-only, no build). No crash or wrong execution found; files without a BOM unchanged (encoding_with_mark(false) = source_encoding; note_byte_order_mark returns early while MARKED empty; LastFile none-check unchanged without marks); member read first in project_file_encoding, so a removed mark is not taken. Findings:
  - M1 premise: program file with a BOM under a non-UTF-8 project is refused (non-ASCII program text) with "no manual tells what the literals of such a file are in a compilation in another encoding" and docs/input.md says "the encoding of the program is that of the project". For the program file GUID-8D8BB85B says the mark overrides SOURCE-ENCODING, i.e. the compilation is UTF-8; cobaltite-rules options.rs:272/1042 with_byte_order_mark already makes source_encoding Utf for it, while run.rs:153/198 still sets Source.encoding/utf8 from the project. Safe (executes nothing) but a gap with a wrong stated reason; fix = run the marked program as UTF-8, or reword. Copybook-under-unmarked-program refusal is sound.
  - L1 bad_bytes.rs:112 message(): bytes of a marked file are told as "no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project)" in check/run (LSP was fixed via described()); misleading. is_message() depends on that suffix.
  - L2 core util.rs note_byte_order_mark: entry kept under the path spelling used when marked; a later unmarked read by another spelling removes only that spelling + canonical, so the first spelling stays marked on that thread (long-lived LSP main thread). Tokens use canonical names, so effect limited to callers passing raw paths (MemberBytes enter/InOwnEncoding by found path).
  - L3 parser.rs:585 InOwnEncoding::enter(file).ok() swallows an error (unknown override name) and names bad bytes in the thread encoding; cannot happen for the mark itself.
  - L4 docs/input.md: UTF-16 BOM "read in the encoding of the project": under windows-1252/ISO-8859-1 X'FFFE' and NULs decode silently, no refusal; design.md asks to refuse. Pre-existing, now documented as accepted.
  - L5 project environment_disagrees message says the file "is read in <project enc>" also for a marked file read in UTF-8 (CLI and new LSP warning).
  - Tests: core, parser, cli project_encoding/format, LSP server name GUID-8D8BB85B; LSP environment test is T0260 behaviour (no page, fine). Not tested: LSP "editor reads this file as" message with a mark. Placement: new tests appended / own #[test]; edition 2021 so set_var ok. Docs en/zh/ja consistent, CJK spacing ok, no version-table row affected, todo has no BOM entry.
- 2026-12-23 07:40 grammar-engineer: review fixes committed 01d0bf773. M1: marked program file runs as UTF-8 (MarkedProgram guard in CobolParser::parse and backend GrammarParser: thread encoding UTF-8, unmarked members in the sources' encoding via cobol util set_thread_members_encoding / OwnEncoding::OfTheSources -> T0260 mixing refusal with own message; run.rs Source encoding via core program_encoding; semantics MF CURRENCY length by the file's encoding). L1: message_of_marked, is_message accepts both. L2: MARKED keyed by canonical name only, lookup canonicalizes. L3: removed the main-file InOwnEncoding .ok() (no-op for the program file). L4: UTF-16 BOM refused (core reader, format, LSP error diagnostic) unless read in that UTF-16 (mark stripped). L5: environment_disagrees names the mark. Tests (new box, cold): check 0 warnings; core/cobol/lsp/project/rules manual_pages ok; parser+semantics+interp+project+backend 80 binaries 1543/1543; cli input/bad_bytes/project_encoding/format ok; golden full 3/3. NIST not run (batch). Not merged with main d8963a744. Untested: CURRENCY length change (no dedicated test).

- 2026-12-23 07:45 grammar-engineer: 75ca15e80: MF currency string 32 bytes (HRLHLHPDF205) counted in the encoding of the literal's file via cobaltite_cobol::util::file_encoding (mark, [[override]], else sources); cobaltite-cobol now a dependency of cobaltite-semantics (Cargo.lock unchanged, --locked ok). Test currency_string_counts_bytes_of_its_file_hrlhlhpdf205_guid_8d8bb85b (marked UTF-8 copybook under SJIS, override UTF-8 under SJIS, override SJIS under UTF-8). EC2: check 0 warnings; cli project_encoding 8/8; semantics (13 binaries) + interp currency_signs ok. Open items closed.

- 2026-12-23 08:35 grammar-engineer: lock check for 75ca15e80 (new box): cargo check --locked --workspace --tests exit 0, 0 warnings; Cargo.lock sha256 identical before/after on EC2 (a lock lists dev- and normal deps of a package in one list, so moving cobaltite-cobol from dev to normal changes nothing); no cycle (cargo tree -p cobaltite-cobol -e normal has no cobaltite-semantics; cobol depends only on core and copybooks). Why: semantics needs cobaltite_cobol::util::file_encoding for the encoding of a literal's file (BOM, [[override]]). cli project_encoding 8/8 incl. currency_string_counts_bytes_of_its_file_hrlhlhpdf205_guid_8d8bb85b (override cases). No new commit needed.
- 2026-12-23 08:37 grammar-engineer (finishing): re-verified locally: Cargo.lock already lists cobaltite-cobol under cobaltite-semantics (dev and normal deps share one list), cobol deps = core, copybooks, grammars (no cycle); override test present in currency_string_counts_bytes... (cases 3 and 4). Fixed displaced doc comment in semantics build.rs (currency_string doc sat above file_encoding). Running check --locked + related tests on EC2.
- 2026-12-23 08:39 grammar-engineer (finishing): 499e3a894 (doc fix only). EC2: check --locked --workspace --tests 0 warnings, Cargo.lock sha256 unchanged; cargo tree: cobol does not depend on semantics; tests semantics+core+lsp, cli project_encoding/input/bad_bytes/format, parser source_bytes/bad_bytes, rules manual_pages: 29 binaries, 389 passed, 0 failed. Lock needs no commit. State review.

- 2026-12-23 08:41 reviewer: re-review 01d0bf773 75ca15e80 499e3a894 (read-only). Verdict: merge. M1 ok: MarkedProgram (parser.rs parse, backend GrammarParser) makes the thread UTF-8 with unmarked members in the sources' encoding (OfTheSources refusal); run.rs program_encoding feeds Source for run, compile (Native) and java (all via Reader); check tested, run tested. L1 ok (message_of_marked, is_message both). L2 ok (MARKED canonical only, lookup canonicalizes; core test). L3 ok (no .ok() left). L4 ok in reader/format/LSP. L5 ok. 75ca15e80 ok: currency_string uses cobol file_encoding of the sign's file (mark, override, sources), test covers all four cases; semantics dep moved dev->normal, lock unaffected; doc comment back above currency_string.
  - low: copy_include.rs:431/605 and sql include map any read error to "IOException while opening copybook X", so a UTF-16-marked copybook is refused without the reason naming the mark (refusal still happens).
  - low: no test for compile/java running a marked program as UTF-8 (docs claim it), nor for format refusing a UTF-16 mark.
  - doubt: semantics file_encoding reads thread state left by the parse (MARKED, FILE_ENCODINGS); correct only if semantics runs on the parse thread.
## Result
Finishing (499e3a894): Cargo.lock already correct (dev and normal deps share one list; check --locked passes); no cycle; semantics needs cobaltite_cobol::util::file_encoding at run time for [[override]] and BOM encodings (moving it to core would be the bigger change). Override case covered by currency_string_counts_bytes_of_its_file_hrlhlhpdf205_guid_8d8bb85b.
Done (09e7a4afd + review fixes 01d0bf773, branch t0283-member-bom). Since 01d0bf773 a marked program file runs as UTF-8, its unmarked copybooks stay in the sources' encoding (mixing rule), UTF-16 marks are refused; see log 07:40. A file (program, copybook, member) beginning with X'EFBBBF' is read in UTF-8 whatever the sources' encoding (core reader read_source_file_checked/with; codes recorded as UTF-8; per-thread record of marked files, cobaltite_core::util::was_read_with_byte_order_mark). It then has UTF-8 as its own encoding (cobaltite_cobol::util::own_file_encoding): columns in UTF-8 bytes, bad bytes named as UTF-8, and the T0260 rule: non-ASCII program text refused when executing under a program of another encoding (own message naming the mark; check warns) - also for the program file itself. The mark beats an [[override]]. cobaltite format keeps such files UTF-8. LSP: encoding diagnostics name the mark; COBALTITE_ENCODING mismatch with cobaltite.toml is a warning on line 1 of the document. Docs: input.md#byte-order-mark en/zh/ja; compatibility.md SOURCE-ENCODING paragraph (one clause, 3 langs; no version-table change). Not handled: UTF-16 BOMs (documented). Outside literal claims (no running task holds them): cobaltite-core util.rs, cobaltite-parser bad_bytes/parser.rs, cli format.rs + tests. NIST not run (batch). Golden expectations unchanged.

## Notes for others
- 2026-12-23 06:50 pm: raised to high (user).
- 2026-12-23 06:55 pm: dispatched from main 4bef3684a.
- 2026-12-23 07:17 pm: commit verified (trailer, clean tree); rules-reviewer dispatched.
- 2026-12-23 07:21 pm: review back; sent to the author: implement M1 (marked program runs as UTF-8, GUID-8D8BB85B), fix L1-L5 (L4: refuse UTF-16 BOM).
- 2026-12-23 07:43 pm: 01d0bf773 verified; asked to close Open (CURRENCY SIGN test, override encoding) before re-review.
- 2026-12-23 08:33 pm: 75ca15e80 moves cobaltite-cobol to dependencies of semantics without Cargo.lock; asked to fix the lock and confirm tests.
- 2026-12-23 08:36 pm: previous agent stuck since 07:45 (its background work died with the box at 07:49); stopped and a fresh runtime-engineer dispatched for the lock, the override case and the tests. Session of the previous agent closed at 07:45.
- 2026-12-23 08:39 pm: lock confirmed unchanged (check --locked passes); 499e3a894 verified; re-review sent.
- 2026-12-23 08:41 pm: re-review passed; ready for batch 216. Open items moved to T0298.
- 2026-12-23 09:07 pm: merged in batch 216 (main be2c74869, pushed).

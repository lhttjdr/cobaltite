# How the user wants work done

- **Do independent items in parallel**, and batch fixes before testing; do not waste time on test runs.
- **Progress reports (进度)** in Chinese, with percentages, actual time without downtime, and an expected finish: skill `progress`. Retrospectives compare estimate with actual so that estimates improve (`.claude/ledger/estimates.md`).
- **Every message to the user** is in Chinese and in plain words.
- **Coordination** goes through the PM agent and the work ledger `C:/Users/lhttjdr/Workspace/koopa-rs/.claude/ledger/` (see its README).
- **The project is called Cobaltite**, never "Cobalt". The folder stays `koopa-rs`: do not suggest renaming it. Before publishing, remind the user to check the EU (TMview) and Japan (J-PlatPat) trademark registers.

## This machine

- Never touch `C:\--BUNNY--`: no listing, sizing, reading or deleting. Exclude it from every scan. `C:\c` is a symlink to `C:\`, so recursive scans of `C:\` count twice.
- cobc 3.2: `C:\DevKit\msys64\ucrt64\bin\cobc.exe`, not on PATH (outside MSYS2 it needs `COB_CONFIG_DIR`). The GnuCOBOL test suite sources, `tests/testsuite.src/*.at`, are in `C:\DevKit\gnucobol-3.2_win`.

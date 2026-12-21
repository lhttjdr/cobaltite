# How the user wants work done

- **Do independent items in parallel**, and batch fixes before testing; do not waste time on test runs.
- **Progress reports (进度)** in Chinese, every time with:
  - done/total and percent, per task and overall, with the basis of the count stated;
  - actual time spent, without downtime (waiting for the user, nothing running, the machine off);
  - remaining estimate and an expected finish date, with its basis and a range while there is little history;
  - which tested commits are already in main.
  Retrospectives compare estimate with actual so that estimates improve. The PM keeps this in `.claude/ledger/estimates.md`.
- **Coordination** goes through the PM agent and the work ledger `C:/Users/lhttjdr/Workspace/koopa-rs/.claude/ledger/` (see its README).
- **The project is called Cobaltite**, never "Cobalt". The folder stays `koopa-rs`: do not suggest renaming it. Before publishing, remind the user to check the EU (TMview) and Japan (J-PlatPat) trademark registers.

## This machine

- Never touch `C:\--BUNNY--`: no listing, sizing, reading or deleting. Exclude it from every scan. `C:\c` is a symlink to `C:\`, so recursive scans of `C:\` count twice.
- cobc 3.2: `C:\DevKit\msys64\ucrt64\bin\cobc.exe`, not on PATH (outside MSYS2 it needs `COB_CONFIG_DIR`). The GnuCOBOL test suite sources, `tests/testsuite.src/*.at`, are in `C:\DevKit\gnucobol-3.2_win`.

# Priorities

In this order, unless the user says otherwise:

1. **AI develops COBOL** (since 2026-12-20). Judge new work by these needs:
   - understanding existing Micro Focus and Pro*COBOL code through the user's indexer, which calls cobaltite for CFG and data flow (DFD) JSON, incrementally (per program, keyed by hashes of source, copybooks, options and version; changed/removed lists);
   - iterative changes by agents;
   - check/run/test results fed back as JSON;
   - formatter and linter. Lint rules have ruff-like codes: 3 letters + 3 digits by theme (FLW, DAT, SQL, SCP, STY, SIZ, CPY, CIC, FIL, NAM, CAL, PRT, MET), never reused; the long name `lint.<group>.<name>` is kept; the source (ISO, MF, IBM, CICS, Oracle, check, style) is a separate attribute; config, `--rule` and suppressions take code, name or prefix.
2. **Micro Focus and Pro*COBOL**, equal. The manuals are the only evidence.
3. **Coverage** high. The DAP debugger only if the user asks.
4. Then: the rest of the PL/SQL interpreter (resumed 2026-12-21), Java translation (medium), other dialects, Micro Focus before 3.0, desktop, native.

## Task priority in the ledger (user, 2026-12-25)

- **high**: a defect with a wrong result in Micro Focus or Pro*COBOL (crash, wrong output or data, a misleading message); valid Micro Focus or Pro*COBOL code refused or misparsed (it blocks use); what the AI loop needs (item 1); anything the user names.
- **medium**: defects in other dialects; registering and migrating points no manual settles; Java parity with run; refactoring; docs.
- **low**: other dialects' work that is not a defect; speed; desktop; native.
- Inside this order the priority is computed: points 0 to 100 from consequence, met again by other tasks, reach, growth and goal (`.claude/ledger/priority.md`, user 2026-12-29); high/medium/low follow from the points.
- Judge every new task and every follow-up by this when it is created; a task found to block use or to give a wrong result moves up at once.

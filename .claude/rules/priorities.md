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

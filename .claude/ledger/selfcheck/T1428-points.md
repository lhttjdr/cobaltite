# T1428 — points (PM, 2027-01-02; tool task; from DESIGN.md 15.11.1-15.11.14 and cases PC1-PC60)

P1 Tables, ids and pieces (15.11.1): page, page_template tables and their migration numbering — consistent with the migration that slice 1g-1 brings (t1297-next); ids and piece anchors as designed.
P2 Requests of the API, in the order of their checks (15.11.2): every write request listed in the designed order, with the refusal at each check before anything is written.
P3 Permissions (15.11.3): the permission table, every cell has its case; no write a role may not do.
P4 The user's lines, versions and the way back (15.11.4): versions, the user's lines kept apart, the way back; nothing lost silently.
P5 Decisions (15.11.5) and Templates, reports, and what must not be told (15.11.6): templates as designed; secrets masked; what must not be told never appears in an answer.
P6 Pages in search, names and the tree (15.11.7): pages reachable by search, named, in the tree; a page not found says so.
P7 Comments on docs not in a page (提出修改) (15.11.8): as designed.
P8 Files at pages (15.11.9): the delta on 1g-1 (files::may_have_files) matches what 1g-1 in main offers; if 1g-1 is not in main yet, the code step waits.
P9 Export and import of pages (15.11.10): export to the ledger folder and import back, link rewriting, no duplicate on re-import.
P10 Command line (15.11.11): the pm commands for agents (write a page from stdin, append, file upload) as designed, tested.
P11 Screens (15.11.12): knowledge home, page, editor, versions, comments; read-only states; texts.
P12 Tests (15.11.13) and cases PC1-PC60 (15.11.14): each case names its test; each row has a case; refusals reached by a program at default and non-default level where applicable.
P13 Skills/agents texts (15.11.12 lists them): the code commit changes them where they say how a KPT/Scrum report is written; reading at old paths keeps working.

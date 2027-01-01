# T1444 — points (PM, 2027-01-02; tool task; from DESIGN.md 16.1-16.15 and cases PC1-PC61)

P1 Channels and threads (16.2): sprint, delivery, issue/task channels and direct to the PM; a reply opens a thread; one truth (message table), no duplicate copies.
P2 Tables and migration (16.3): the new tables and their migration number follow the migrations already in tools/pm (check the next free number against T1428's 0010 and 1g-1/2a), ids stable for the UI.
P3 Authors, mentions, SendMessage and notices (16.4): authors with the T1429 role-badge pair, human 您, server; @mention wakes/notifies the member's agent; SendMessage between agents reaches the chat through the hook (mirrored read-only); no message lost when an agent is not running.
P4 Delivery, wake, digest and the conductor contract (16.5): the user's message reaches the PM (conductor T1443) or the named member's agent; manual PM fallback works today; outbox/digest as designed.
P5 Flood control (16.6): limits, thread-only defaults, digest — an agent cannot flood a channel.
P6 Questions, decisions and --told-from (16.7): the user's words entered from the chat are recorded as the user's words in the issue (same as --told), not as the PM's.
P7 Permissions (16.8): every cell of the permission table has a case and a refusal reached by a program.
P8 Privacy (16.9): chat lives in the DB only; not exported, not in search, not in the ledger files.
P9 API and order of checks (16.10) and CLI (16.11): every request in the designed order with its refusal words; CLI commands for agents with tests.
P10 Screens (16.12): /chat with channels, threads, mentions, unread, links to issues/tasks/files; text labels in Chinese; read/unread states.
P11 Tests (16.13) and cases PC1-PC61 (16.14): each case names its test; slices chat-1/chat-2 (16.15) cut clearly, chat-1 does not depend on unmerged 2a mentions unless it carries what it needs.
P12 Skill pm-service gets its three lines in chat-1 (who posts, when, how mentions work).

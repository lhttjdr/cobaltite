-- The chat of the board (DESIGN.md, 16.3): channels, messages, mentions, read cursors, thread cursors, deliveries and edits.
CREATE TABLE chat_channel (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('sprint', 'issue', 'task', 'delivery', 'direct')),
  a TEXT NOT NULL DEFAULT '',
  b TEXT NOT NULL DEFAULT '',
  created INTEGER NOT NULL,
  first_chat INTEGER NOT NULL DEFAULT 0,
  first_entry INTEGER NOT NULL DEFAULT 0,
  thread_only INTEGER CHECK (thread_only IN (0, 1)),
  slow_seconds INTEGER CHECK (slow_seconds IS NULL OR slow_seconds >= 0),
  CHECK (kind <> 'direct' OR (a <> '' AND b <> '' AND a < b)),
  CHECK (kind = 'direct' OR (a = '' AND b = ''))
) STRICT;

CREATE TABLE chat_message (
  number INTEGER PRIMARY KEY,
  channel TEXT REFERENCES chat_channel (id),
  root INTEGER REFERENCES chat_message (number),
  entry INTEGER REFERENCES entry (number),
  at INTEGER NOT NULL,
  user TEXT REFERENCES user (id),
  agent TEXT,
  run TEXT,
  kind TEXT NOT NULL CHECK (kind IN ('message', 'sendmessage', 'decision', 'notice')),
  text TEXT NOT NULL,
  source TEXT NOT NULL CHECK (source IN ('chat', 'hook', 'server')),
  source_ref TEXT UNIQUE,
  to_label TEXT,
  edited INTEGER,
  withdrawn INTEGER,
  version INTEGER NOT NULL DEFAULT 1,
  asks TEXT,
  passed_on INTEGER,
  answers INTEGER REFERENCES chat_message (number),
  option INTEGER CHECK (option IS NULL OR option BETWEEN 0 AND 7),
  told INTEGER NOT NULL DEFAULT 0,
  hidden INTEGER NOT NULL DEFAULT 0,
  masked_ack INTEGER,
  truncated INTEGER NOT NULL DEFAULT 0,
  CHECK (root IS NULL OR entry IS NULL),
  CHECK (channel IS NOT NULL OR kind = 'sendmessage'),
  CHECK (user IS NOT NULL OR agent IS NOT NULL),
  CHECK ((kind = 'sendmessage') = (source = 'hook')),
  CHECK (kind <> 'sendmessage' OR (root IS NULL AND entry IS NULL)),
  CHECK (kind <> 'notice' OR (source = 'server' AND user = 'server')),
  CHECK (kind <> 'decision' OR (source = 'chat' AND user = 'human' AND told = 1 AND answers IS NOT NULL)),
  CHECK (kind = 'decision' OR answers IS NULL),
  CHECK (edited IS NULL OR (source = 'chat' AND kind = 'message')),
  CHECK (withdrawn IS NULL OR (source = 'chat' AND kind = 'message')),
  CHECK (asks IS NULL OR kind = 'message')
) STRICT;
CREATE INDEX chat_message_channel ON chat_message (channel, number);
CREATE INDEX chat_message_root ON chat_message (root, number);
CREATE INDEX chat_message_entry ON chat_message (entry, number);
CREATE INDEX chat_message_user ON chat_message (user, at);

CREATE TABLE chat_mention (
  number INTEGER PRIMARY KEY,
  message INTEGER NOT NULL REFERENCES chat_message (number),
  word TEXT NOT NULL,
  user TEXT REFERENCES user (id),
  role TEXT,
  given_to TEXT,
  by TEXT,
  read_at INTEGER,
  CHECK ((user IS NOT NULL) + (role IS NOT NULL) = 1)
) STRICT;
CREATE INDEX chat_mention_message ON chat_mention (message);
CREATE INDEX chat_mention_given ON chat_mention (given_to, read_at);

CREATE TABLE chat_read (
  channel TEXT NOT NULL REFERENCES chat_channel (id),
  user TEXT NOT NULL REFERENCES user (id),
  last_chat INTEGER,
  last_entry INTEGER,
  muted INTEGER NOT NULL DEFAULT 0 CHECK (muted IN (0, 1)),
  PRIMARY KEY (channel, user)
) STRICT;

CREATE TABLE chat_thread_read (
  root TEXT NOT NULL,
  user TEXT NOT NULL REFERENCES user (id),
  last_chat INTEGER NOT NULL DEFAULT 0,
  last_entry INTEGER NOT NULL DEFAULT 0,
  following INTEGER NOT NULL DEFAULT 0 CHECK (following IN (0, 1)),
  PRIMARY KEY (root, user)
) STRICT;

CREATE TABLE chat_delivery (
  number INTEGER PRIMARY KEY,
  message INTEGER NOT NULL REFERENCES chat_message (number),
  to_user TEXT NOT NULL REFERENCES user (id),
  reason TEXT NOT NULL CHECK (reason IN ('direct', 'mention', 'user', 'reply', 'answer', 'ask')),
  state TEXT NOT NULL CHECK (state IN ('pending', 'claimed', 'sent', 'seen', 'failed', 'dropped')),
  claimed_by TEXT,
  claimed_at INTEGER,
  sent_at INTEGER,
  how TEXT CHECK (how IS NULL OR how IN ('session', 'wake', 'manual')),
  seen_at INTEGER,
  tries INTEGER NOT NULL DEFAULT 0,
  why TEXT,
  created INTEGER NOT NULL,
  UNIQUE (message, to_user, reason)
) STRICT;
CREATE INDEX chat_delivery_open ON chat_delivery (state, to_user, number);

CREATE TABLE chat_edit (
  number INTEGER PRIMARY KEY,
  message INTEGER NOT NULL REFERENCES chat_message (number),
  at INTEGER NOT NULL,
  text TEXT NOT NULL
) STRICT;

-- Members (DESIGN.md, 2.1): what somebody is good at, the version of an entry, and the kind `old` for who stands in the old ledger and is
-- no member. A CHECK cannot be changed, so the table is made anew; `migrate` looks at all references afterwards.
CREATE TABLE user_new (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('human', 'agent', 'system', 'old')), -- agent: a member
  name TEXT NOT NULL UNIQUE,
  role TEXT REFERENCES role (name),
  active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
  created INTEGER NOT NULL,
  retired INTEGER,
  retire_reason TEXT,
  good_at TEXT NOT NULL DEFAULT '[]', -- JSON: ids of epics.toml
  version INTEGER NOT NULL DEFAULT 1,
  CHECK (kind <> 'agent' OR role IS NOT NULL)
) STRICT;
INSERT INTO user_new (id, kind, name, role, active, created, retired, retire_reason)
  SELECT id, kind, name, role, active, created, retired, retire_reason FROM user ORDER BY rowid;
DROP TABLE user;
ALTER TABLE user_new RENAME TO user;

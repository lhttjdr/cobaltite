-- Files at issues, tasks and deliveries, and the reports of agents (DESIGN.md, 4.9). The content lies beside the database, by its sum.
CREATE TABLE file (
  number INTEGER PRIMARY KEY,
  item TEXT REFERENCES item (id), -- null: a report of which nobody knows whose it is
  kind TEXT NOT NULL CHECK (kind IN ('report', 'log', 'patch', 'picture')),
  name TEXT NOT NULL,
  size INTEGER NOT NULL,
  sha256 TEXT NOT NULL,
  type TEXT NOT NULL,
  utf8 INTEGER NOT NULL CHECK (utf8 IN (0, 1)),
  user TEXT REFERENCES user (id),
  run TEXT REFERENCES run (id),
  at INTEGER NOT NULL, -- when it came
  made INTEGER NOT NULL, -- when it was last written where it came from
  "commit" TEXT, -- of the worktree at that time
  masked INTEGER NOT NULL DEFAULT 0, -- places in which something was taken out
  withdrawn INTEGER,
  by_hook TEXT CHECK (by_hook IN ('handback', 'stop')),
  agent TEXT, -- these three: of a report by the hook
  agent_type TEXT,
  told_at INTEGER, -- in thousandths of a second
  CHECK (kind <> 'report' OR (by_hook IS NOT NULL AND agent IS NOT NULL AND told_at IS NOT NULL)),
  CHECK (item IS NOT NULL OR kind = 'report')
) STRICT;
CREATE INDEX file_item ON file (item, number);
CREATE INDEX file_sum ON file (sha256);
CREATE UNIQUE INDEX file_told ON file (agent, by_hook, told_at) WHERE by_hook IS NOT NULL;

-- Which files counted at a hand-over.
CREATE TABLE file_counted (
  file INTEGER NOT NULL REFERENCES file (number),
  task TEXT NOT NULL REFERENCES task (item),
  round INTEGER NOT NULL,
  PRIMARY KEY (file, task, round)
) STRICT;

-- A comment with a file is the comment of a report: written by the hook, shown apart from what people say.
ALTER TABLE entry ADD COLUMN file INTEGER REFERENCES file (number);

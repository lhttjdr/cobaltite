-- 受阻 at an issue or a task (DESIGN.md, 3.3 and 4.1): why, and for whom or what. An ended one stays.
CREATE TABLE flag (
  number INTEGER PRIMARY KEY,
  item TEXT NOT NULL REFERENCES item (id),
  flag TEXT NOT NULL, -- an id of workflow.toml
  reason TEXT NOT NULL,
  on_item TEXT REFERENCES item (id),
  comment INTEGER REFERENCES entry (number),
  user TEXT REFERENCES user (id),
  words TEXT,
  by TEXT NOT NULL REFERENCES user (id),
  since INTEGER NOT NULL,
  until INTEGER,
  end_reason TEXT
) STRICT;
CREATE UNIQUE INDEX flag_open ON flag (item, flag) WHERE until IS NULL;

-- Public-surface notices (DESIGN.md, 18.2): one hand-over of a written task and the notices of its `Public surface:` block.
CREATE TABLE surface_submit (
  number INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,                -- submitted
  task TEXT NOT NULL,                 -- T1448-3
  issue TEXT NOT NULL,                -- T1448
  round INTEGER NOT NULL,             -- round of the task at this submit (for display; not unique)
  result_version INTEGER NOT NULL,    -- version of the Result section read; 0 when there is none
  result_line INTEGER NOT NULL,       -- 1-based line of the block; 0 when there is no Result section
  user TEXT NOT NULL,                 -- the author (member id); also for submit --for
  commits TEXT NOT NULL DEFAULT '[]', -- JSON: the commits named with submit --commit ([] for a Move hand-over)
  none INTEGER NOT NULL DEFAULT 0 CHECK (none IN (0, 1)),
  state TEXT NOT NULL CHECK (state IN ('pending', 'accepted', 'superseded')),
  accepted INTEGER
) STRICT;
CREATE UNIQUE INDEX surface_submit_pending ON surface_submit (task) WHERE state = 'pending';

CREATE TABLE surface_notice (
  number INTEGER PRIMARY KEY,
  submit INTEGER NOT NULL REFERENCES surface_submit (number),
  task TEXT NOT NULL,
  issue TEXT NOT NULL,
  surface TEXT NOT NULL DEFAULT '',    -- id of design/interfaces.tsv; '' when files only
  paths TEXT NOT NULL DEFAULT '[]',    -- JSON: the files of the line (with the catalog paths of surface)
  codes TEXT NOT NULL DEFAULT '[]',    -- JSON: upper-cased codes
  fronts TEXT NOT NULL DEFAULT '[]',   -- JSON: fronts in the order of 18.1
  dialects TEXT NOT NULL DEFAULT '[]', -- JSON: as written, name upper-cased
  consumers TEXT NOT NULL DEFAULT '[]',-- JSON: the surface's consumers from the catalog
  text TEXT NOT NULL                   -- the "- " line as written
) STRICT;
CREATE INDEX surface_notice_submit ON surface_notice (submit);

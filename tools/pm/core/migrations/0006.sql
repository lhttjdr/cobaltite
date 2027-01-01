-- Roles and the agents of `.claude/agents` (DESIGN.md, 2.7 and 3.3): the agent type of a role, whether it is a Claude Code
-- built-in, and the metadata read from each agent file of `main`.
ALTER TABLE role ADD COLUMN agent TEXT;
ALTER TABLE role ADD COLUMN builtin INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1));
CREATE TABLE agent (
  name TEXT PRIMARY KEY,
  path TEXT NOT NULL,
  description TEXT NOT NULL,
  tools TEXT, -- JSON list; NULL: all tools
  model TEXT, -- NULL: the model of the session
  skills TEXT NOT NULL -- JSON list
) STRICT;

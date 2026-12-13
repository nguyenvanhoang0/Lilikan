-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0002
-- Chủ: M2 · Wiki. Giá trị cũ giữ nguyên, định nghĩa và đích có sổ riêng.

CREATE TABLE wiki_attribute_defs (
  scope_id       BLOB    NOT NULL REFERENCES scopes (scope_id),
  attribute_code TEXT    NOT NULL,
  name           TEXT    NOT NULL,
  value_kind     TEXT    NOT NULL,
  ref_kind       TEXT,
  unit           TEXT,
  function_key   TEXT,
  time_varying   INTEGER NOT NULL DEFAULT 0 CHECK (time_varying IN (0, 1)),
  hidden         INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  builtin        INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  sort           INTEGER NOT NULL DEFAULT 0,
  created_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (scope_id, attribute_code),
  CHECK ((value_kind = 'ref') = (ref_kind IS NOT NULL))
) STRICT;

CREATE TABLE wiki_attribute_options (
  option_id      BLOB    PRIMARY KEY CHECK (length(option_id) = 16),
  scope_id       BLOB    NOT NULL,
  attribute_code TEXT    NOT NULL,
  name           TEXT    NOT NULL,
  sort           INTEGER NOT NULL DEFAULT 0,
  hidden         INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  builtin        INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  FOREIGN KEY (scope_id, attribute_code) REFERENCES wiki_attribute_defs (scope_id, attribute_code)
) STRICT;

CREATE TABLE wiki_attribute_refs (
  attribute_id BLOB    NOT NULL REFERENCES wiki_attributes (attribute_id),
  position     INTEGER NOT NULL,
  target_id    BLOB    NOT NULL,
  target_kind  TEXT    NOT NULL,
  PRIMARY KEY (attribute_id, position),
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind)
) STRICT;

CREATE INDEX ix_wiki_attribute_options_definition ON wiki_attribute_options (scope_id, attribute_code);
CREATE INDEX ix_wiki_attribute_refs_target ON wiki_attribute_refs (target_id, target_kind);

ALTER TABLE wiki_sections ADD COLUMN name TEXT;
ALTER TABLE wiki_sections ADD COLUMN parent_section_code TEXT
  CHECK (parent_section_code IS NULL OR parent_section_code <> section_code);
ALTER TABLE wiki_sections ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1));

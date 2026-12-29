-- P-M54: rời hệ vẫn phải trỏ đến một hệ có thật.
ALTER TABLE rel_rank_holdings RENAME TO rel_rank_holdings_old;
CREATE TABLE rel_rank_holdings (
  holding_id       BLOB    PRIMARY KEY CHECK (length(holding_id) = 16),
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  system_id        BLOB    NOT NULL REFERENCES rel_rank_systems (system_id),
  rank_id          TEXT,
  sub_no           INTEGER,
  holder_id        BLOB    NOT NULL,
  holder_kind      TEXT    NOT NULL,
  from_mode        TEXT    NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'world', 'unknown')),
  from_chapter_id  BLOB    REFERENCES chapters (chapter_id),
  from_scene_id    BLOB    REFERENCES objects (object_id),
  from_world_min   REAL,
  FOREIGN KEY (system_id, rank_id) REFERENCES rel_ranks (system_id, rank_id),
  FOREIGN KEY (holder_id, holder_kind) REFERENCES objects (object_id, kind),
  CHECK ((from_mode = 'chapter') = (from_chapter_id IS NOT NULL)),
  CHECK ((from_mode = 'scene') = (from_scene_id IS NOT NULL)),
  CHECK ((from_mode = 'world') = (from_world_min IS NOT NULL))
) STRICT;
INSERT INTO rel_rank_holdings SELECT * FROM rel_rank_holdings_old;
DROP TABLE rel_rank_holdings_old;
CREATE INDEX ix_rel_rank_holdings_holder_holderk ON rel_rank_holdings (holder_id, holder_kind);
CREATE INDEX ix_rel_rank_holdings_system_rank ON rel_rank_holdings (system_id, rank_id);
CREATE INDEX ix_rel_rank_holdings_from_scene ON rel_rank_holdings (from_scene_id);
CREATE INDEX ix_rel_rank_holdings_from_chapter ON rel_rank_holdings (from_chapter_id);
CREATE INDEX ix_rel_rank_holdings_context ON rel_rank_holdings (context_id);

CREATE UNIQUE INDEX ux_rel_rank_holdings_start ON rel_rank_holdings (
  context_id, system_id, holder_id, from_mode,
  ifnull(from_chapter_id, x''), ifnull(from_scene_id, x''), ifnull(from_world_min, -1)
);

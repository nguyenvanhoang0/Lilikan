-- Lilikan · workspace.sqlite3 · dãy m07_moc · 0002
-- Chủ: M7 · Dữ kiện theo mốc. Phiếu P-M43 (Q3, Q4).
-- Bổ sung cột biên thiếu ở moc_relation_states (neo) và moc_knowledge (sự kiện),
-- thêm ràng buộc CHECK chế độ ↔ cột cho cả ba bảng biên, và thêm line_id (trống là dòng chính).
-- Ghi chú: chế độ event đọc lần đặt đã chốt trên cùng dòng (line_id trống so với ID dòng chính); không đổi cột.
-- Không khóa ngoại từ line_id sang M5; bên gọi kiểm qua hợp đồng lich.v1 ở phiếu sau.
-- Dựng lại từng bảng trong giao dịch của bộ chạy migration; hàng cũ sai ràng buộc làm hoàn nguyên cả migration.

-- ===== 1. moc_fact_states: thêm line_id và CHECK chế độ ↔ cột cho start_ / end_
CREATE TABLE moc_fact_states_new (
  fact_id           BLOB    PRIMARY KEY CHECK (length(fact_id) = 16),
  context_id        BLOB    NOT NULL REFERENCES contexts (context_id),
  profile_id        BLOB    NOT NULL,
  profile_kind      TEXT    NOT NULL,
  attribute_code    TEXT    NOT NULL,
  value             TEXT    NOT NULL CHECK (json_valid(value)),
  start_mode        TEXT    NOT NULL CHECK (start_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown')),
  start_chapter_id  BLOB    REFERENCES chapters (chapter_id),
  start_scene_id    BLOB    REFERENCES objects (object_id),
  start_anchor_id   BLOB,
  start_binding_no  INTEGER,
  start_world_min   REAL,
  start_event_id    BLOB    REFERENCES objects (object_id),
  start_event_edge  TEXT    CHECK (start_event_edge IN ('before', 'after', 'during')),
  end_mode          TEXT    NOT NULL CHECK (end_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown', 'ongoing')),
  end_chapter_id    BLOB    REFERENCES chapters (chapter_id),
  end_scene_id      BLOB    REFERENCES objects (object_id),
  end_anchor_id     BLOB,
  end_binding_no    INTEGER,
  end_world_min     REAL,
  end_event_id      BLOB    REFERENCES objects (object_id),
  end_event_edge    TEXT    CHECK (end_event_edge IN ('before', 'after', 'during')),
  basis_code        TEXT    NOT NULL CHECK (basis_code IN ('author', 'event', 'anchor')),
  evidence_id       BLOB    REFERENCES relation_evidence (evidence_id),
  created_utc_ms    INTEGER NOT NULL,
  line_id           BLOB,
  FOREIGN KEY (profile_id, profile_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (start_anchor_id, start_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  FOREIGN KEY (end_anchor_id, end_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((start_mode = 'chapter') = (start_chapter_id IS NOT NULL)),
  CHECK ((start_mode = 'scene') = (start_scene_id IS NOT NULL)),
  CHECK ((start_mode = 'anchor') = (start_anchor_id IS NOT NULL)),
  CHECK ((start_mode = 'anchor') = (start_binding_no IS NOT NULL)),
  CHECK ((start_mode = 'world') = (start_world_min IS NOT NULL)),
  CHECK ((start_mode = 'event') = (start_event_id IS NOT NULL)),
  CHECK ((start_mode = 'event') = (start_event_edge IS NOT NULL)),
  CHECK ((end_mode = 'chapter') = (end_chapter_id IS NOT NULL)),
  CHECK ((end_mode = 'scene') = (end_scene_id IS NOT NULL)),
  CHECK ((end_mode = 'anchor') = (end_anchor_id IS NOT NULL)),
  CHECK ((end_mode = 'anchor') = (end_binding_no IS NOT NULL)),
  CHECK ((end_mode = 'world') = (end_world_min IS NOT NULL)),
  CHECK ((end_mode = 'event') = (end_event_id IS NOT NULL)),
  CHECK ((end_mode = 'event') = (end_event_edge IS NOT NULL))
) STRICT;

INSERT INTO moc_fact_states_new (
  fact_id, context_id, profile_id, profile_kind, attribute_code, value,
  start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
  start_world_min, start_event_id, start_event_edge,
  end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
  end_world_min, end_event_id, end_event_edge,
  basis_code, evidence_id, created_utc_ms, line_id
)
SELECT
  fact_id, context_id, profile_id, profile_kind, attribute_code, value,
  start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
  start_world_min, start_event_id, start_event_edge,
  end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
  end_world_min, end_event_id, end_event_edge,
  basis_code, evidence_id, created_utc_ms, NULL
FROM moc_fact_states;

DROP TABLE moc_fact_states;
ALTER TABLE moc_fact_states_new RENAME TO moc_fact_states;

CREATE INDEX ix_moc_fact_states_end_anchor_end_binding_no ON moc_fact_states (end_anchor_id, end_binding_no);
CREATE INDEX ix_moc_fact_states_start_anchor_start_binding_no ON moc_fact_states (start_anchor_id, start_binding_no);
CREATE INDEX ix_moc_fact_states_profile_profilek ON moc_fact_states (profile_id, profile_kind);
CREATE INDEX ix_moc_fact_states_evidence ON moc_fact_states (evidence_id);
CREATE INDEX ix_moc_fact_states_end_event ON moc_fact_states (end_event_id);
CREATE INDEX ix_moc_fact_states_end_scene ON moc_fact_states (end_scene_id);
CREATE INDEX ix_moc_fact_states_end_chapter ON moc_fact_states (end_chapter_id);
CREATE INDEX ix_moc_fact_states_start_event ON moc_fact_states (start_event_id);
CREATE INDEX ix_moc_fact_states_start_scene ON moc_fact_states (start_scene_id);
CREATE INDEX ix_moc_fact_states_start_chapter ON moc_fact_states (start_chapter_id);
CREATE INDEX ix_moc_fact_states_context ON moc_fact_states (context_id);
CREATE INDEX ix_moc_fact_states_context_line ON moc_fact_states (context_id, line_id);

-- ===== 2. moc_relation_states: thêm cột neo, line_id và CHECK chế độ ↔ cột cho start_ / end_
CREATE TABLE moc_relation_states_new (
  state_id          BLOB    PRIMARY KEY CHECK (length(state_id) = 16),
  context_id        BLOB    NOT NULL REFERENCES contexts (context_id),
  relation_id       BLOB    NOT NULL,
  relation_kind     TEXT    NOT NULL DEFAULT 'rel_relation' CHECK (relation_kind = 'rel_relation'),
  value             TEXT    NOT NULL CHECK (json_valid(value)),
  start_mode        TEXT    NOT NULL CHECK (start_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown')),
  start_chapter_id  BLOB    REFERENCES chapters (chapter_id),
  start_scene_id    BLOB    REFERENCES objects (object_id),
  start_anchor_id   BLOB,
  start_binding_no  INTEGER,
  start_world_min   REAL,
  start_event_id    BLOB    REFERENCES objects (object_id),
  start_event_edge  TEXT    CHECK (start_event_edge IN ('before', 'after', 'during')),
  end_mode          TEXT    NOT NULL CHECK (end_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown', 'ongoing')),
  end_chapter_id    BLOB    REFERENCES chapters (chapter_id),
  end_scene_id      BLOB    REFERENCES objects (object_id),
  end_anchor_id     BLOB,
  end_binding_no    INTEGER,
  end_world_min     REAL,
  end_event_id      BLOB    REFERENCES objects (object_id),
  end_event_edge    TEXT    CHECK (end_event_edge IN ('before', 'after', 'during')),
  evidence_id       BLOB    REFERENCES relation_evidence (evidence_id),
  line_id           BLOB,
  FOREIGN KEY (relation_id, relation_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (start_anchor_id, start_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  FOREIGN KEY (end_anchor_id, end_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((start_mode = 'chapter') = (start_chapter_id IS NOT NULL)),
  CHECK ((start_mode = 'scene') = (start_scene_id IS NOT NULL)),
  CHECK ((start_mode = 'anchor') = (start_anchor_id IS NOT NULL)),
  CHECK ((start_mode = 'anchor') = (start_binding_no IS NOT NULL)),
  CHECK ((start_mode = 'world') = (start_world_min IS NOT NULL)),
  CHECK ((start_mode = 'event') = (start_event_id IS NOT NULL)),
  CHECK ((start_mode = 'event') = (start_event_edge IS NOT NULL)),
  CHECK ((end_mode = 'chapter') = (end_chapter_id IS NOT NULL)),
  CHECK ((end_mode = 'scene') = (end_scene_id IS NOT NULL)),
  CHECK ((end_mode = 'anchor') = (end_anchor_id IS NOT NULL)),
  CHECK ((end_mode = 'anchor') = (end_binding_no IS NOT NULL)),
  CHECK ((end_mode = 'world') = (end_world_min IS NOT NULL)),
  CHECK ((end_mode = 'event') = (end_event_id IS NOT NULL)),
  CHECK ((end_mode = 'event') = (end_event_edge IS NOT NULL))
) STRICT;

INSERT INTO moc_relation_states_new (
  state_id, context_id, relation_id, relation_kind, value,
  start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
  start_world_min, start_event_id, start_event_edge,
  end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
  end_world_min, end_event_id, end_event_edge,
  evidence_id, line_id
)
SELECT
  state_id, context_id, relation_id, relation_kind, value,
  start_mode, start_chapter_id, start_scene_id, NULL, NULL,
  start_world_min, start_event_id, start_event_edge,
  end_mode, end_chapter_id, end_scene_id, NULL, NULL,
  end_world_min, end_event_id, end_event_edge,
  evidence_id, NULL
FROM moc_relation_states;

DROP TABLE moc_relation_states;
ALTER TABLE moc_relation_states_new RENAME TO moc_relation_states;

CREATE INDEX ix_moc_relation_states_end_anchor_end_binding_no ON moc_relation_states (end_anchor_id, end_binding_no);
CREATE INDEX ix_moc_relation_states_start_anchor_start_binding_no ON moc_relation_states (start_anchor_id, start_binding_no);
CREATE INDEX ix_moc_relation_states_relation_relationk ON moc_relation_states (relation_id, relation_kind);
CREATE INDEX ix_moc_relation_states_evidence ON moc_relation_states (evidence_id);
CREATE INDEX ix_moc_relation_states_end_event ON moc_relation_states (end_event_id);
CREATE INDEX ix_moc_relation_states_end_scene ON moc_relation_states (end_scene_id);
CREATE INDEX ix_moc_relation_states_end_chapter ON moc_relation_states (end_chapter_id);
CREATE INDEX ix_moc_relation_states_start_event ON moc_relation_states (start_event_id);
CREATE INDEX ix_moc_relation_states_start_scene ON moc_relation_states (start_scene_id);
CREATE INDEX ix_moc_relation_states_start_chapter ON moc_relation_states (start_chapter_id);
CREATE INDEX ix_moc_relation_states_context ON moc_relation_states (context_id);
CREATE INDEX ix_moc_relation_states_context_line ON moc_relation_states (context_id, line_id);

-- ===== 3. moc_knowledge: thêm cột sự kiện, line_id và CHECK chế độ ↔ cột cho from_
CREATE TABLE moc_knowledge_new (
  knowledge_id     BLOB PRIMARY KEY CHECK (length(knowledge_id) = 16),
  context_id       BLOB NOT NULL,
  claim_id         BLOB NOT NULL,
  knower_id        BLOB NOT NULL,
  knower_kind      TEXT NOT NULL,
  belief_code      TEXT NOT NULL CHECK (belief_code IN ('knows', 'believes', 'suspects', 'disbelieves', 'forgot', 'pretends')),
  from_mode        TEXT NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown')),
  from_chapter_id  BLOB REFERENCES chapters (chapter_id),
  from_scene_id    BLOB REFERENCES objects (object_id),
  from_anchor_id   BLOB,
  from_binding_no  INTEGER,
  from_world_min   REAL,
  from_event_id    BLOB REFERENCES objects (object_id),
  from_event_edge  TEXT CHECK (from_event_edge IN ('before', 'after', 'during')),
  evidence_id      BLOB REFERENCES relation_evidence (evidence_id),
  line_id          BLOB,
  FOREIGN KEY (context_id, claim_id) REFERENCES moc_claims (context_id, claim_id),
  FOREIGN KEY (knower_id, knower_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (from_anchor_id, from_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((from_mode = 'chapter') = (from_chapter_id IS NOT NULL)),
  CHECK ((from_mode = 'scene') = (from_scene_id IS NOT NULL)),
  CHECK ((from_mode = 'anchor') = (from_anchor_id IS NOT NULL)),
  CHECK ((from_mode = 'anchor') = (from_binding_no IS NOT NULL)),
  CHECK ((from_mode = 'world') = (from_world_min IS NOT NULL)),
  CHECK ((from_mode = 'event') = (from_event_id IS NOT NULL)),
  CHECK ((from_mode = 'event') = (from_event_edge IS NOT NULL))
) STRICT;

INSERT INTO moc_knowledge_new (
  knowledge_id, context_id, claim_id, knower_id, knower_kind, belief_code,
  from_mode, from_chapter_id, from_scene_id, from_anchor_id, from_binding_no,
  from_world_min, from_event_id, from_event_edge, evidence_id, line_id
)
SELECT
  knowledge_id, context_id, claim_id, knower_id, knower_kind, belief_code,
  from_mode, from_chapter_id, from_scene_id, from_anchor_id, from_binding_no,
  from_world_min, NULL, NULL, evidence_id, NULL
FROM moc_knowledge;

DROP TABLE moc_knowledge;
ALTER TABLE moc_knowledge_new RENAME TO moc_knowledge;

CREATE INDEX ix_moc_knowledge_from_anchor_from_binding_no ON moc_knowledge (from_anchor_id, from_binding_no);
CREATE INDEX ix_moc_knowledge_knower_knowerk ON moc_knowledge (knower_id, knower_kind);
CREATE INDEX ix_moc_knowledge_context_claim ON moc_knowledge (context_id, claim_id);
CREATE INDEX ix_moc_knowledge_evidence ON moc_knowledge (evidence_id);
CREATE INDEX ix_moc_knowledge_from_scene ON moc_knowledge (from_scene_id);
CREATE INDEX ix_moc_knowledge_from_chapter ON moc_knowledge (from_chapter_id);
CREATE INDEX ix_moc_knowledge_from_event ON moc_knowledge (from_event_id);
CREATE INDEX ix_moc_knowledge_context_line ON moc_knowledge (context_id, line_id);

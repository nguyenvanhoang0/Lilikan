-- P-M91. Bản ghi đóng mệnh đề tại một cảnh, hoặc cả Chương khi chưa chia cảnh.
-- Mệnh đề đóng trước phiếu này không có hàng ở đây: đã đóng, mọi lượt vẫn tính.
-- kind_code theo closing_kind ở [m06.prop] của danh_muc_ma.toml; app kiểm, không CHECK IN.
-- final_answers là tập đáp án cuối lúc đóng, chỉ ID, xếp tăng dần.
CREATE TABLE prop_closings (
  context_id     BLOB    NOT NULL,
  proposition_id BLOB    NOT NULL,
  chapter_id     BLOB    REFERENCES chapters (chapter_id),
  scene_id       BLOB,
  scene_kind     TEXT,
  kind_code      TEXT    NOT NULL,
  final_answers  TEXT    NOT NULL CHECK (json_valid(final_answers)),
  closed_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (context_id, proposition_id),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id),
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind),
  CHECK (chapter_id IS NOT NULL OR scene_id IS NOT NULL),
  CHECK ((scene_id IS NULL) = (scene_kind IS NULL))
) STRICT;
CREATE INDEX ix_prop_closings_chapter ON prop_closings (chapter_id);
CREATE INDEX ix_prop_closings_scene_scenek ON prop_closings (scene_id, scene_kind);

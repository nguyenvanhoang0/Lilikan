-- Lilikan · workspace.sqlite3 · dãy m05_cal · 0001
-- Chủ: M5 · Lịch và thời gian thế giới. Tiền tố: cal_. Cần Timeline; cảnh trỏ qua objects (kind = 'tl_scene').
-- Mô hình theo đặc tả 30/11 §2–3 (sáu khối lịch, mốc, mạch, thời gian đặc biệt). Hợp đồng chi tiết: D-19.
-- Mốc lưu trên thời gian thế giới (phút thế giới, REAL) nên sửa hay đổi lịch không làm cảnh dời.
-- Cột *_mark là JSON theo kiểu Moc: ['at',lich,ViTri] | ['w',phut] | ['rel',…] | ['est',…] | ['span',…] | ['order',…] | ['free',chu] | ['unk'].

-- Hai mốc gốc của Truyện: thế giới bắt đầu, người kể đứng ở đâu.
CREATE TABLE cal_story_origins (
  story_id         BLOB PRIMARY KEY REFERENCES stories (story_id),
  world_start_mark TEXT CHECK (world_start_mark IS NULL OR json_valid(world_start_mark)),
  narrator_mark    TEXT CHECK (narrator_mark IS NULL OR json_valid(narrator_mark)),
  gap_threshold_min REAL                                -- ngưỡng nhảy thời gian cho “cuối để trống”
) STRICT;

-- Lịch; ID cũng là ID đối tượng (kind = 'cal_calendar'). Khối 1 (“1”), 5 (quy đổi, neo), 6 (sống theo khu vực) ở đây và cal_regions.
CREATE TABLE cal_calendars (
  calendar_id         BLOB    PRIMARY KEY CHECK (length(calendar_id) = 16) REFERENCES objects (object_id),
  scope_id            BLOB    NOT NULL REFERENCES scopes (scope_id),
  name                TEXT    NOT NULL,
  template_code       TEXT,                     -- lịch quen làm điểm xuất phát
  edit_mode           TEXT    NOT NULL DEFAULT 'basic' CHECK (edit_mode IN ('basic', 'adv')),
  owner_id            BLOB,                     -- chủ lịch (nhân vật) nếu có
  owner_kind          TEXT,
  borrowed_from_id    BLOB    REFERENCES cal_calendars (calendar_id),
  overrides           TEXT    CHECK (overrides IS NULL OR json_valid(overrides)),
  unit_kind           TEXT    NOT NULL DEFAULT 'flow' CHECK (unit_kind IN ('flow', 'tick')),
  unit_error          REAL,
  world_min_per_unit  REAL,
  rate_segments       TEXT    CHECK (rate_segments IS NULL OR json_valid(rate_segments)),
  tick_marks          TEXT    CHECK (tick_marks IS NULL OR json_valid(tick_marks)),
  anchor              TEXT    NOT NULL CHECK (json_valid(anchor)),
  owner_states        TEXT    CHECK (owner_states IS NULL OR json_valid(owner_states)),
  display             TEXT    NOT NULL CHECK (json_valid(display)),
  created_utc_ms      INTEGER NOT NULL,
  FOREIGN KEY (owner_id, owner_kind) REFERENCES objects (object_id, kind),
  CHECK (borrowed_from_id IS NOT NULL OR world_min_per_unit IS NOT NULL OR unit_kind = 'tick')
) STRICT;

-- Khối 2 · Bậc: gom đều (nhuận tự sinh), chia bảng, theo sự kiện (niên hiệu); có bậc nhỏ hơn 1.
CREATE TABLE cal_levels (
  calendar_id     BLOB    NOT NULL REFERENCES cal_calendars (calendar_id),
  level_id        TEXT    NOT NULL,
  name            TEXT    NOT NULL,
  level_kind      TEXT    NOT NULL CHECK (level_kind IN ('one', 'even', 'table', 'event', 'sub')),
  spec            TEXT    NOT NULL CHECK (json_valid(spec)),
  parent_level_id TEXT,
  count_from      INTEGER NOT NULL DEFAULT 1 CHECK (count_from IN (0, 1)),
  astro_length    REAL,                         -- độ dài thật để trình kiểm tra đo độ trôi
  sort            INTEGER NOT NULL,
  PRIMARY KEY (calendar_id, level_id),
  FOREIGN KEY (calendar_id, parent_level_id) REFERENCES cal_levels (calendar_id, level_id)
) STRICT;

-- Khối 3 · Tên gọi: danh sách hoặc ghép hai danh sách (can chi), đếm toàn dây hoặc trong bậc cha, có lệch.
CREATE TABLE cal_namings (
  calendar_id BLOB    NOT NULL,
  naming_id   TEXT    NOT NULL,
  level_id    TEXT    NOT NULL,
  naming_kind TEXT    NOT NULL CHECK (naming_kind IN ('list', 'combo')),
  list1       TEXT    NOT NULL CHECK (json_valid(list1)),
  list2       TEXT    CHECK (list2 IS NULL OR json_valid(list2)),
  offset1     INTEGER NOT NULL DEFAULT 0,
  offset2     INTEGER NOT NULL DEFAULT 0,
  count_scope TEXT    NOT NULL DEFAULT 'global' CHECK (count_scope IN ('global', 'parent')),
  PRIMARY KEY (calendar_id, naming_id),
  FOREIGN KEY (calendar_id, level_id) REFERENCES cal_levels (calendar_id, level_id)
) STRICT;

-- Khối 4 · Bộ đếm: đếm ranh giới một bậc, có điều kiện theo trạng thái chủ lịch, đặt lại theo trạng thái hoặc bậc.
CREATE TABLE cal_counters (
  calendar_id     BLOB NOT NULL,
  counter_id      TEXT NOT NULL,
  name            TEXT NOT NULL,
  level_id        TEXT NOT NULL,
  segment         TEXT,
  condition_state TEXT,
  reset_rule      TEXT NOT NULL DEFAULT 'never',   -- never | condition | <level_id>
  PRIMARY KEY (calendar_id, counter_id),
  FOREIGN KEY (calendar_id, level_id) REFERENCES cal_levels (calendar_id, level_id)
) STRICT;

-- Khối 6 · Sống theo khu vực: mỗi khu vực một lúc bắt đầu, kết thúc. Khu vực là nơi chốn khi M3 bật, không thì là nhãn.
CREATE TABLE cal_regions (
  calendar_id  BLOB    NOT NULL REFERENCES cal_calendars (calendar_id),
  region_no    INTEGER NOT NULL,
  place_id     BLOB,
  place_kind   TEXT,
  region_label TEXT,                            -- '*' = mọi nơi
  start_mark   TEXT CHECK (start_mark IS NULL OR json_valid(start_mark)),
  end_mark     TEXT CHECK (end_mark IS NULL OR json_valid(end_mark)),
  note         TEXT,
  PRIMARY KEY (calendar_id, region_no),
  FOREIGN KEY (place_id, place_kind) REFERENCES objects (object_id, kind),
  CHECK (place_id IS NOT NULL OR region_label IS NOT NULL)
) STRICT;

-- Thời gian đặc biệt A: tốc độ theo khu vực (×100), đổi theo khúc.
CREATE TABLE cal_special_zones (
  zone_id        BLOB PRIMARY KEY CHECK (length(zone_id) = 16),
  story_id       BLOB NOT NULL REFERENCES stories (story_id),
  place_id       BLOB,
  place_kind     TEXT,
  zone_label     TEXT,
  speed          REAL NOT NULL CHECK (speed > 0),
  speed_segments TEXT CHECK (speed_segments IS NULL OR json_valid(speed_segments)),
  note           TEXT,
  FOREIGN KEY (place_id, place_kind) REFERENCES objects (object_id, kind),
  CHECK (place_id IS NOT NULL OR zone_label IS NOT NULL)
) STRICT;

-- Dòng thời gian thế giới và mạch: chính, mạch tự sinh khi kể lại, dòng mới (trùng sinh, C).
CREATE TABLE cal_world_lines (
  context_id      BLOB NOT NULL REFERENCES contexts (context_id),
  line_id         BLOB NOT NULL,
  line_kind       TEXT NOT NULL CHECK (line_kind IN ('main', 'auto', 'new', 'rebirth')),
  name            TEXT,
  from_line_id    BLOB,
  split_world_min REAL,
  PRIMARY KEY (context_id, line_id),
  FOREIGN KEY (context_id, from_line_id) REFERENCES cal_world_lines (context_id, line_id)
) STRICT;

-- Thời gian của cảnh: đầu, cuối mang độ chính xác riêng; world_min là giá trị đã giải để xếp (dựng lại được).
CREATE TABLE cal_scene_times (
  context_id      BLOB    NOT NULL REFERENCES contexts (context_id),
  scene_id        BLOB    NOT NULL,
  scene_kind      TEXT    NOT NULL DEFAULT 'tl_scene' CHECK (scene_kind = 'tl_scene'),
  line_id         BLOB,
  start_mark      TEXT    NOT NULL CHECK (json_valid(start_mark)),
  end_mark        TEXT    CHECK (end_mark IS NULL OR json_valid(end_mark)),
  start_world_min REAL,
  end_world_min   REAL,
  shown_calendar_id BLOB  REFERENCES cal_calendars (calendar_id),
  calendar_link_hidden INTEGER NOT NULL DEFAULT 0 CHECK (calendar_link_hidden IN (0, 1)),   -- TG-01: bỏ lịch giữ giá trị gốc
  place_id        BLOB,
  place_kind      TEXT,
  updated_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (context_id, scene_id),
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (context_id, line_id) REFERENCES cal_world_lines (context_id, line_id),
  FOREIGN KEY (place_id, place_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Sự kiện (TL-07); ID cũng là ID đối tượng (kind = 'cal_event').
CREATE TABLE cal_events (
  context_id BLOB NOT NULL REFERENCES contexts (context_id),
  event_id   BLOB NOT NULL REFERENCES objects (object_id),
  title      TEXT NOT NULL,
  summary    TEXT,
  PRIMARY KEY (context_id, event_id)
) STRICT;

CREATE TABLE cal_world_points (
  context_id       BLOB NOT NULL,
  line_id          BLOB NOT NULL,
  point_id         BLOB NOT NULL,
  coordinate_kind  TEXT NOT NULL CHECK (coordinate_kind IN ('world_min', 'calendar', 'relative', 'order_only')),
  world_min        REAL,
  label            TEXT,
  PRIMARY KEY (context_id, line_id, point_id),
  FOREIGN KEY (context_id, line_id) REFERENCES cal_world_lines (context_id, line_id)
) STRICT;

-- Lần đặt sự kiện lên dòng; giữ được lần thử, tra thường dùng lần chốt (TM-02).
CREATE TABLE cal_event_placements (
  placement_id      BLOB    PRIMARY KEY CHECK (length(placement_id) = 16),
  context_id        BLOB    NOT NULL,
  event_id          BLOB    NOT NULL,
  line_id           BLOB    NOT NULL,
  start_point_id    BLOB,
  end_point_id      BLOB,
  placement_code    TEXT    NOT NULL CHECK (placement_code IN ('trial', 'confirmed', 'superseded')),
  confirmed_utc_ms  INTEGER,
  FOREIGN KEY (context_id, event_id) REFERENCES cal_events (context_id, event_id),
  FOREIGN KEY (context_id, line_id, start_point_id) REFERENCES cal_world_points (context_id, line_id, point_id),
  FOREIGN KEY (context_id, line_id, end_point_id) REFERENCES cal_world_points (context_id, line_id, point_id)
) STRICT;
CREATE UNIQUE INDEX ux_cal_event_one_confirmed ON cal_event_placements (context_id, event_id, line_id) WHERE placement_code = 'confirmed';

CREATE TABLE cal_event_constraints (
  constraint_id   BLOB PRIMARY KEY CHECK (length(constraint_id) = 16),
  context_id      BLOB NOT NULL,
  left_event_id   BLOB NOT NULL,
  right_event_id  BLOB NOT NULL,
  constraint_code TEXT NOT NULL CHECK (constraint_code IN ('before', 'after', 'same_time', 'causes')),
  evidence        TEXT CHECK (evidence IS NULL OR json_valid(evidence)),
  FOREIGN KEY (context_id, left_event_id) REFERENCES cal_events (context_id, event_id),
  FOREIGN KEY (context_id, right_event_id) REFERENCES cal_events (context_id, event_id)
) STRICT;

CREATE TABLE cal_event_participants (
  participant_id BLOB PRIMARY KEY CHECK (length(participant_id) = 16),
  context_id     BLOB NOT NULL,
  event_id       BLOB NOT NULL,
  subject_id     BLOB NOT NULL,
  subject_kind   TEXT NOT NULL,
  role_code      TEXT NOT NULL,
  FOREIGN KEY (context_id, event_id) REFERENCES cal_events (context_id, event_id),
  FOREIGN KEY (subject_id, subject_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Sự kiện được kể ở cảnh nào, qua góc nhìn nào (một sự kiện nhiều lượt kể).
CREATE TABLE cal_tellings (
  telling_id    BLOB PRIMARY KEY CHECK (length(telling_id) = 16),
  context_id    BLOB NOT NULL,
  event_id      BLOB NOT NULL,
  scene_id      BLOB NOT NULL,
  scene_kind    TEXT NOT NULL DEFAULT 'tl_scene' CHECK (scene_kind = 'tl_scene'),
  scene_part_id BLOB,
  pov_id        BLOB,
  pov_kind      TEXT,
  FOREIGN KEY (context_id, event_id) REFERENCES cal_events (context_id, event_id),
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (pov_id, pov_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Sự kiện lặp = nhịp + vị trí trong nhịp + lịch. Sinh nhật, ngày giỗ lấy từ trường của hồ sơ khi Wiki bật.
CREATE TABLE cal_recurring (
  recurring_id   BLOB    PRIMARY KEY CHECK (length(recurring_id) = 16),
  story_id       BLOB    NOT NULL REFERENCES stories (story_id),
  name           TEXT    NOT NULL,
  recurring_kind TEXT    NOT NULL CHECK (recurring_kind <> '' AND recurring_kind NOT GLOB '*[^a-z0-9_]*'),  -- mã mở: [ma_mo] cal_recurring
  subject_id     BLOB,
  subject_kind   TEXT,
  place_id       BLOB,
  place_kind     TEXT,
  calendar_id    BLOB    REFERENCES cal_calendars (calendar_id),
  rhythm_level_id TEXT,
  every_n        INTEGER NOT NULL DEFAULT 1 CHECK (every_n >= 1),
  from_mark      TEXT    CHECK (from_mark IS NULL OR json_valid(from_mark)),
  position       TEXT    CHECK (position IS NULL OR json_valid(position)),
  source_attribute_code TEXT,                    -- trường của hồ sơ cấp ngày (vd. ngày sinh)
  calendar_source TEXT   NOT NULL DEFAULT 'place' CHECK (calendar_source IN ('origin', 'place')),
  on_calendar_change TEXT NOT NULL DEFAULT 'real' CHECK (on_calendar_change IN ('real', 'number')),
  on_missing_day TEXT    NOT NULL DEFAULT 'back' CHECK (on_missing_day IN ('back', 'forward', 'skip')),
  duration_days  REAL,
  FOREIGN KEY (subject_id, subject_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (place_id, place_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (calendar_id, rhythm_level_id) REFERENCES cal_levels (calendar_id, level_id)
) STRICT;

-- Du hành, lượt lặp, tầng thực tại (TL-09).
CREATE TABLE cal_travels (
  travel_id     BLOB PRIMARY KEY CHECK (length(travel_id) = 16),
  context_id    BLOB NOT NULL,
  travel_kind   TEXT NOT NULL CHECK (travel_kind IN ('travel', 'loop', 'dream_layer')),
  traveler_id   BLOB NOT NULL,
  traveler_kind TEXT NOT NULL,
  from_line_id  BLOB NOT NULL,
  from_world_min REAL,
  to_line_id    BLOB NOT NULL,
  to_world_min  REAL,
  note          TEXT,
  FOREIGN KEY (traveler_id, traveler_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (context_id, from_line_id) REFERENCES cal_world_lines (context_id, line_id),
  FOREIGN KEY (context_id, to_line_id) REFERENCES cal_world_lines (context_id, line_id)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_cal_calendars_owner_ownerk ON cal_calendars (owner_id, owner_kind);
CREATE INDEX ix_cal_calendars_borrowed_from ON cal_calendars (borrowed_from_id);
CREATE INDEX ix_cal_calendars_scope ON cal_calendars (scope_id);
CREATE INDEX ix_cal_levels_calendar_parent_level ON cal_levels (calendar_id, parent_level_id);
CREATE INDEX ix_cal_namings_calendar_level ON cal_namings (calendar_id, level_id);
CREATE INDEX ix_cal_counters_calendar_level ON cal_counters (calendar_id, level_id);
CREATE INDEX ix_cal_regions_place_placek ON cal_regions (place_id, place_kind);
CREATE INDEX ix_cal_special_zones_place_placek ON cal_special_zones (place_id, place_kind);
CREATE INDEX ix_cal_special_zones_story ON cal_special_zones (story_id);
CREATE INDEX ix_cal_world_lines_context_from_line ON cal_world_lines (context_id, from_line_id);
CREATE INDEX ix_cal_scene_times_place_placek ON cal_scene_times (place_id, place_kind);
CREATE INDEX ix_cal_scene_times_context_line ON cal_scene_times (context_id, line_id);
CREATE INDEX ix_cal_scene_times_scene_scenek ON cal_scene_times (scene_id, scene_kind);
CREATE INDEX ix_cal_scene_times_shown_calendar ON cal_scene_times (shown_calendar_id);
CREATE INDEX ix_cal_events_event ON cal_events (event_id);
CREATE INDEX ix_cal_event_placements_context_line_end_point ON cal_event_placements (context_id, line_id, end_point_id);
CREATE INDEX ix_cal_event_placements_context_line_start_point ON cal_event_placements (context_id, line_id, start_point_id);
CREATE INDEX ix_cal_event_constraints_context_right_event ON cal_event_constraints (context_id, right_event_id);
CREATE INDEX ix_cal_event_constraints_context_left_event ON cal_event_constraints (context_id, left_event_id);
CREATE INDEX ix_cal_event_participants_subject_subjectk ON cal_event_participants (subject_id, subject_kind);
CREATE INDEX ix_cal_event_participants_context_event ON cal_event_participants (context_id, event_id);
CREATE INDEX ix_cal_tellings_pov_povk ON cal_tellings (pov_id, pov_kind);
CREATE INDEX ix_cal_tellings_scene_scenek ON cal_tellings (scene_id, scene_kind);
CREATE INDEX ix_cal_tellings_context_event ON cal_tellings (context_id, event_id);
CREATE INDEX ix_cal_recurring_calendar_rhythm_level ON cal_recurring (calendar_id, rhythm_level_id);
CREATE INDEX ix_cal_recurring_place_placek ON cal_recurring (place_id, place_kind);
CREATE INDEX ix_cal_recurring_subject_subjectk ON cal_recurring (subject_id, subject_kind);
CREATE INDEX ix_cal_recurring_story ON cal_recurring (story_id);
CREATE INDEX ix_cal_travels_context_to_line ON cal_travels (context_id, to_line_id);
CREATE INDEX ix_cal_travels_context_from_line ON cal_travels (context_id, from_line_id);
CREATE INDEX ix_cal_travels_traveler_travelerk ON cal_travels (traveler_id, traveler_kind);

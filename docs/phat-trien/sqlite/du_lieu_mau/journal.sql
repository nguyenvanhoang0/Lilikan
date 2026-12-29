-- Dữ liệu mẫu tối thiểu cho journal.sqlite3: một phiên viết, quãng, số đếm, tổng ngày, chữ ở hồ sơ Wiki (N6) và mục tiêu, ghi chú (M8).
BEGIN;
INSERT INTO journal_info VALUES (1, X'0000000000000000000000000000AAAA', 1, 1);
INSERT INTO act_prefs (singleton, updated_utc_ms) VALUES (1, 1);
INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms, ended_utc_ms, local_day, tz_offset_min, rule_version, scope_id, doc_id)
 VALUES (X'000000000000000000000000000000B1', 'writing', 'editor', 1000, 1900000, '2026-12-02', 420, 1,
         X'00000000000000000000000000000010', X'00000000000000000000000000000014');
INSERT INTO act_spans VALUES (X'000000000000000000000000000000B1', 1, 1000, 600000, 590000, 420, 'editor', 'typing',
                              X'00000000000000000000000000000010', X'00000000000000000000000000000014');
INSERT INTO act_counts (session_id, batch_seq, item_no, day, txn_kind, added, removed, rule_version, doc_id, version_id) VALUES (X'000000000000000000000000000000B1', 1, 1, '2026-12-02', 'typing', 412, 37, 1, X'00000000000000000000000000000014', NULL);
INSERT INTO act_daily_totals (day, scope_kind, active_min, words_added, words_removed, words_typed, sessions, hour_hist, rule_version)
 VALUES ('2026-12-02', 'all', 31, 412, 37, 412, 1, '[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,31,0,0,0]', 1);
-- Phiên sử dụng có viết ở hồ sơ của Truyện và hồ sơ Dùng chung (N6, P-C32).
INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms, ended_utc_ms, local_day, tz_offset_min, rule_version)
 VALUES (X'000000000000000000000000000000B4', 'usage', 'editor', 1000, 2800000, '2026-12-02', 420, 1);
INSERT INTO act_wiki_counts VALUES (X'000000000000000000000000000000B4', 1, 0, '2026-12-02', 'typing', 120, 8, 1, X'00000000000000000000000000000010', X'00000000000000000000000000000014', NULL);
INSERT INTO act_wiki_counts VALUES (X'000000000000000000000000000000B4', 1, 1, '2026-12-02', 'typing', 40, 0, 1, X'', X'00000000000000000000000000000014', NULL);
INSERT INTO act_wiki_day_totals VALUES (X'000000000000000000000000000000B4', '2026-12-02', X'00000000000000000000000000000010', 480000);
INSERT INTO act_wiki_day_totals VALUES (X'000000000000000000000000000000B4', '2026-12-02', X'', NULL);
INSERT INTO journey_prefs (singleton, updated_utc_ms) VALUES (1, 1);
INSERT INTO journey_goals (goal_id, measure, scope_kind, scope_id, period_kind, state, created_utc_ms, last_written_day)
 VALUES (X'000000000000000000000000000000B2', 'words', 'story', X'00000000000000000000000000000010', 'week', 'active', 1, '2026-11-30');
INSERT INTO journey_goal_periods VALUES (X'000000000000000000000000000000B2', 1, '2026-11-30', NULL, 7000, 0);
INSERT INTO journey_session_notes (session_id, note_no, body, created_utc_ms) VALUES (X'000000000000000000000000000000B1', 1, 'Xong cảnh cầu, mai viết đoạn bà kể', 1900000);
COMMIT;

-- Dữ liệu mẫu tối thiểu cho workspace.sqlite3: một dòng trở lên ở các bảng chính của nền và mười mô-đun.
-- Dùng cho bộ kiểm (kiem_tra.py): nạp với foreign_keys = ON, rồi chạy foreign_key_check và các ca bật tắt.
-- ID dạng X'…' 16 byte; số cuối gợi tên: 01 Thư viện, 10 Truyện, 11 nhánh chính, 13 Chương 12, 14 Doc…

BEGIN;

-- ===== N1, N2: Thư viện, Truyện, nhánh
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'00000000000000000000000000000001', 'library', 'n2', X'00000000000000000000000000000001', 1, 1),
 (X'00000000000000000000000000000002', 'context', 'n2', X'00000000000000000000000000000001', 1, 1),
 (X'00000000000000000000000000000010', 'story',   'n2', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000011', 'context', 'n2', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000012', 'volume',  'n2', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000013', 'chapter', 'n2', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000014', 'doc',     'n3', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000015', 'doc_version', 'n4', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000018', 'asset',   'n2', X'00000000000000000000000000000010', 1, 1);

INSERT INTO vault_info VALUES (1, X'0000000000000000000000000000AAAA', 1, 'D:/Lilikan/Kho', 'ok', 0, 1, '0.1.0');
INSERT INTO scopes VALUES (X'00000000000000000000000000000001', 'library', 1), (X'00000000000000000000000000000010', 'story', 1);
INSERT INTO stories (story_id, title, created_utc_ms, updated_utc_ms) VALUES (X'00000000000000000000000000000010', 'Mùa gió chướng', 1, 1);
INSERT INTO contexts VALUES
 (X'00000000000000000000000000000002', X'00000000000000000000000000000001', NULL, 'library', NULL, 1),
 (X'00000000000000000000000000000011', X'00000000000000000000000000000010', NULL, 'main', 'Nhánh chính', 1);
INSERT INTO volumes (volume_id, story_id, title, sort_key, created_utc_ms) VALUES (X'00000000000000000000000000000012', X'00000000000000000000000000000010', 'Quyển 2', 'b', 1);
INSERT INTO chapter_kinds (story_id, kind_id, name, builtin) VALUES (X'00000000000000000000000000000010', 'main', 'Chương', 1),
                                                                    (X'00000000000000000000000000000010', 'side', 'Ngoại truyện', 1);
INSERT INTO chapters (chapter_id, story_id, title, created_utc_ms) VALUES (X'00000000000000000000000000000013', X'00000000000000000000000000000010', 'Cầu Bến Gió', 1);
INSERT INTO chapter_placements VALUES (X'00000000000000000000000000000011', X'00000000000000000000000000000013', X'00000000000000000000000000000010', X'00000000000000000000000000000012', 'l');
INSERT INTO chapter_status_labels VALUES (X'00000000000000000000000000000010', 'ready', 'release', 'ready', 'Sẵn sàng đăng', 1, 5);

-- ===== N3, N4: Doc, phiên bản, revision, đầu
INSERT INTO docs (doc_id, title, doc_kind, language_tag, created_utc_ms, updated_utc_ms) VALUES (X'00000000000000000000000000000014', 'Cầu Bến Gió', 'prose', 'vi', 1, 1);
INSERT INTO content_blobs VALUES ('k1', 1, '1111111111111111111111111111111111111111111111111111111111111111', 'none', 2, 2, X'7B7D');
INSERT INTO doc_versions (version_id, doc_id, version_no, label, created_utc_ms) VALUES (X'00000000000000000000000000000015', X'00000000000000000000000000000014', 1, 'v1', 1);
INSERT INTO doc_revisions (revision_id, doc_id, version_id, context_id, content_key, save_kind, saved_utc_ms) VALUES
 (X'00000000000000000000000000000016', X'00000000000000000000000000000014', X'00000000000000000000000000000015', X'00000000000000000000000000000011', 'k1', 'session_end', 2);
INSERT INTO doc_version_tips VALUES (X'00000000000000000000000000000011', X'00000000000000000000000000000014', X'00000000000000000000000000000015', X'00000000000000000000000000000016');
INSERT INTO doc_heads VALUES (X'00000000000000000000000000000011', X'00000000000000000000000000000014', X'00000000000000000000000000000015', 1, X'00000000000000000000000000000016', 2);
INSERT INTO chapter_docs VALUES (X'00000000000000000000000000000011', X'00000000000000000000000000000013', X'00000000000000000000000000000014', 'main', 0);
INSERT INTO text_anchors VALUES (X'00000000000000000000000000000017', X'00000000000000000000000000000014', X'00000000000000000000000000000011', 1, 'scene_prose', 'm04_tl', 2);
INSERT INTO anchor_revisions VALUES (X'00000000000000000000000000000017', 1, X'00000000000000000000000000000014', X'00000000000000000000000000000016', 'p1', 0, 'p3', 12, NULL, 'exact', 2);
INSERT INTO doc_pins VALUES (X'00000000000000000000000000000016', 'author_pin', 'n4', x'', 'mốc gửi góp ý', 3);
INSERT INTO work_progress VALUES (X'000000000000000000000000000000F1', X'00000000000000000000000000000011', X'00000000000000000000000000000013', 'vi', 'ready',
                                  X'00000000000000000000000000000014', X'00000000000000000000000000000016', 3, NULL);

-- ===== N2: Ảnh, Cần xử lý
INSERT INTO asset_objects VALUES ('2222222222222222222222222222222222222222222222222222222222222222', 1024, 'image/png', 'kept', 1);
INSERT INTO asset_items (asset_id, owner_scope_id, display_name, created_utc_ms) VALUES (X'00000000000000000000000000000018', X'00000000000000000000000000000010', 'Bìa', 1);
INSERT INTO asset_versions (asset_id, ver, sha256, created_utc_ms) VALUES (X'00000000000000000000000000000018', 1, '2222222222222222222222222222222222222222222222222222222222222222', 1);
INSERT INTO asset_uses (use_id, asset_id, use_kind, target_id, target_kind) VALUES (X'000000000000000000000000000000F2', X'00000000000000000000000000000018', 'cover', X'00000000000000000000000000000010', 'story');
UPDATE stories SET cover_asset_id = X'00000000000000000000000000000018' WHERE story_id = X'00000000000000000000000000000010';

-- ===== N6: cấu hình theo phạm vi
INSERT INTO module_preferences VALUES
 (X'00000000000000000000000000000010', 'story', 'm02_wiki', 'basic', 0, 1),
 (X'00000000000000000000000000000010', 'story', 'm04_tl',   'off',   0, 1),
 (X'00000000000000000000000000000012', 'volume', 'm04_tl',  'basic', 0, 1);
INSERT INTO event_consumers (consumer_key, updated_utc_ms) VALUES ('search', 1), ('m01_idea', 1), ('m02_wiki', 1), ('m04_tl', 1);

-- ===== M2 Wiki: hai hồ sơ và một nơi chốn
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'00000000000000000000000000000021', 'wiki_profile', 'm02_wiki', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000022', 'wiki_profile', 'm02_wiki', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000023', 'wiki_profile', 'm02_wiki', X'00000000000000000000000000000010', 1, 1);
INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms) VALUES
 (X'00000000000000000000000000000021', 'Hạnh', 1, 1), (X'00000000000000000000000000000022', 'Ông Sáu', 1, 1), (X'00000000000000000000000000000023', 'Bến Gió', 1, 1);
INSERT INTO wiki_profile_types VALUES (X'00000000000000000000000000000021', 'character'), (X'00000000000000000000000000000022', 'character'), (X'00000000000000000000000000000023', 'place');
INSERT INTO wiki_names VALUES (X'000000000000000000000000000000F3', X'00000000000000000000000000000022', 'vi', 'ông lái đò', 'alias', 'confirmed');
INSERT INTO wiki_attributes VALUES (X'000000000000000000000000000000F4', X'00000000000000000000000000000021', 'overview', 'role', '"nhân vật chính"', 0, 1);
INSERT INTO wiki_text_links VALUES (X'000000000000000000000000000000F5', X'00000000000000000000000000000022', X'00000000000000000000000000000011', X'00000000000000000000000000000017', 1, NULL, 'confirmed', 2);

-- ===== M1 Ý tưởng
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'00000000000000000000000000000020', 'idea', 'm01_idea', X'00000000000000000000000000000010', 1, 1);
INSERT INTO ideas (idea_id, title, status_code, created_utc_ms, updated_utc_ms) VALUES (X'00000000000000000000000000000020', 'Lá thư cha để lại', 'used', 1, 1);
INSERT INTO idea_uses (use_id, idea_id, context_id, target_id, target_kind, use_code, anchor_id, binding_no, operation_id, created_utc_ms) VALUES (X'000000000000000000000000000000F6', X'00000000000000000000000000000020', X'00000000000000000000000000000011',
                              X'00000000000000000000000000000013', 'chapter', 'used', NULL, NULL, X'000000000000000000000000000000F7', 2);
INSERT INTO wiki_adoptions (adoption_id, idea_id, profile_id, context_id, operation_id, adopted_utc_ms) VALUES
 (X'000000000000000000000000000000F8', X'00000000000000000000000000000020', X'00000000000000000000000000000021', X'00000000000000000000000000000011', X'000000000000000000000000000000F9', 3);

-- ===== M4 Timeline: một cảnh có phần neo Bản văn, Ông Sáu có mặt
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'00000000000000000000000000000026', 'tl_scene', 'm04_tl', X'00000000000000000000000000000010', 1, 1);
INSERT INTO tl_scenes (context_id, scene_id, title, planning_code, created_utc_ms) VALUES (X'00000000000000000000000000000011', X'00000000000000000000000000000026', 'Đêm trước khi đi', 'written', 2);
INSERT INTO tl_scene_parts (context_id, scene_part_id, scene_id, part_order, outline_anchor_id, outline_binding_no, prose_anchor_id, prose_binding_no) VALUES (X'00000000000000000000000000000011', X'00000000000000000000000000000027', X'00000000000000000000000000000026', 1, NULL, NULL, X'00000000000000000000000000000017', 1);
INSERT INTO tl_mentions (mention_id, context_id, subject_id, subject_kind, mention_code, scene_id) VALUES
 (X'000000000000000000000000000000FA', X'00000000000000000000000000000011', X'00000000000000000000000000000022', 'wiki_profile', 'present', X'00000000000000000000000000000026');

-- ===== M3 Quan hệ: Ông Sáu là ân nhân của Hạnh; Bến Gió nằm trong cây nơi chốn
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'00000000000000000000000000000024', 'rel_type', 'm03_rel', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000025', 'rel_relation', 'm03_rel', X'00000000000000000000000000000010', 1, 1);
INSERT INTO rel_types (type_id, scope_id, family_no, name, inverse_name, from_types, to_types, half_edge, important, created_utc_ms) VALUES
 (X'00000000000000000000000000000024', X'00000000000000000000000000000010', 7, 'kính trọng', NULL, '["character"]', '["character"]', 1, 0, 1);
INSERT INTO rel_relations (context_id, relation_id, type_id, source_id, source_kind, target_id, target_kind, created_utc_ms) VALUES
 (X'00000000000000000000000000000011', X'00000000000000000000000000000025', X'00000000000000000000000000000024',
  X'00000000000000000000000000000021', 'wiki_profile', X'00000000000000000000000000000022', 'wiki_profile', 2);
INSERT INTO rel_spans (span_id, context_id, relation_id, start_mode, start_chapter_id, end_mode) VALUES
 (X'000000000000000000000000000000FB', X'00000000000000000000000000000011', X'00000000000000000000000000000025', 'chapter', X'00000000000000000000000000000013', 'ongoing');

-- ===== M5 Lịch: một lịch, giờ cảnh, một sự kiện được kể ở cảnh
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'00000000000000000000000000000028', 'cal_calendar', 'm05_cal', X'00000000000000000000000000000010', 1, 1),
 (X'00000000000000000000000000000029', 'cal_event', 'm05_cal', X'00000000000000000000000000000010', 1, 1);
INSERT INTO cal_calendars (calendar_id, scope_id, name, template_code, world_min_per_unit, anchor, display, created_utc_ms) VALUES
 (X'00000000000000000000000000000028', X'00000000000000000000000000000010', 'Lịch bến', 'greg', 1440, '{"t":0}', '{"day":"{ngay}/{thang}"}', 1);
INSERT INTO cal_levels VALUES (X'00000000000000000000000000000028', 'ngay', 'Ngày', 'one', '{"unit":"flow"}', NULL, 1, NULL, 1),
                              (X'00000000000000000000000000000028', 'thang', 'Tháng', 'table', '{"from":"ngay","lengths":[30,29]}', 'ngay', 1, NULL, 2);
INSERT INTO cal_world_lines (context_id, line_id, line_kind, name) VALUES (X'00000000000000000000000000000011', X'000000000000000000000000000000FC', 'main', 'Dòng chính');
INSERT INTO cal_scene_times (context_id, scene_id, line_id, start_mark, start_world_min, updated_utc_ms) VALUES
 (X'00000000000000000000000000000011', X'00000000000000000000000000000026', X'000000000000000000000000000000FC', '["w", 4320]', 4320, 2);
INSERT INTO cal_events VALUES (X'00000000000000000000000000000011', X'00000000000000000000000000000029', 'Lũ về', NULL);
INSERT INTO cal_tellings (telling_id, context_id, event_id, scene_id) VALUES (X'000000000000000000000000000000FD', X'00000000000000000000000000000011', X'00000000000000000000000000000029', X'00000000000000000000000000000026');
INSERT INTO cal_world_points (context_id, line_id, point_id, coordinate_kind, world_min, label) VALUES
 (X'00000000000000000000000000000011', X'000000000000000000000000000000FC', X'000000000000000000000000000000B1', 'world_min', 2880, NULL);
INSERT INTO cal_event_placements (placement_id, context_id, event_id, line_id, start_point_id, placement_code, confirmed_utc_ms) VALUES
 (X'000000000000000000000000000000B2', X'00000000000000000000000000000011', X'00000000000000000000000000000029', X'000000000000000000000000000000FC', X'000000000000000000000000000000B1', 'confirmed', 3);

-- ===== M6 Mệnh đề: một mệnh đề có lượt ở cảnh
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'0000000000000000000000000000002A', 'prop_proposition', 'm06_prop', X'00000000000000000000000000000010', 1, 1);
INSERT INTO prop_propositions (context_id, proposition_id, question, start_scene_id, start_scene_kind, created_utc_ms) VALUES
 (X'00000000000000000000000000000011', X'0000000000000000000000000000002A', 'Ai đang giữ lá thư cha Hạnh để lại?', X'00000000000000000000000000000026', 'tl_scene', 2);
INSERT INTO prop_answers (context_id, proposition_id, answer_id, answer_version, answer_text, group_key, is_final, created_utc_ms) VALUES (X'00000000000000000000000000000011', X'0000000000000000000000000000002A', X'000000000000000000000000000000E1', 1, 'Ông Sáu', NULL, 1, 2);
INSERT INTO prop_turns (turn_id, context_id, proposition_id, chapter_id, scene_id, scene_kind, sort, leans_answer_id, leans_version) VALUES
 (X'000000000000000000000000000000E2', X'00000000000000000000000000000011', X'0000000000000000000000000000002A', X'00000000000000000000000000000013',
  X'00000000000000000000000000000026', 'tl_scene', 1, X'000000000000000000000000000000E1', 1);

-- ===== M7 Dữ kiện theo mốc: Hạnh biết điều giấu từ Chương 12
INSERT INTO moc_claims VALUES (X'00000000000000000000000000000011', X'000000000000000000000000000000E3', X'00000000000000000000000000000022', 'wiki_profile',
                               X'0000000000000000000000000000002A', 'prop_proposition', 'fact', 'true', 'canon', 'Ông Sáu giữ lá thư');
INSERT INTO moc_knowledge (knowledge_id, context_id, claim_id, knower_id, knower_kind, belief_code, from_mode, from_chapter_id) VALUES
 (X'000000000000000000000000000000E4', X'00000000000000000000000000000011', X'000000000000000000000000000000E3', X'00000000000000000000000000000021', 'wiki_profile', 'suspects', 'chapter', X'00000000000000000000000000000013');
INSERT INTO moc_fact_states (fact_id, context_id, profile_id, profile_kind, attribute_code, value, start_mode, start_chapter_id, end_mode, basis_code, created_utc_ms) VALUES
 (X'000000000000000000000000000000E5', X'00000000000000000000000000000011', X'00000000000000000000000000000021', 'wiki_profile', 'dang_o', '"Bến Gió"', 'chapter', X'00000000000000000000000000000013', 'ongoing', 'author', 3);

-- ===== M9 Đăng kỳ: một đích, một lần đăng ghim revision
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'0000000000000000000000000000002B', 'pub_target', 'm09_pub', X'00000000000000000000000000000010', 1, 1);
INSERT INTO pub_targets (target_id, story_id, name, is_default, created_utc_ms) VALUES (X'0000000000000000000000000000002B', X'00000000000000000000000000000010', 'Trang tác giả', 1, 1);
INSERT INTO pub_readiness VALUES (X'000000000000000000000000000000F1', X'0000000000000000000000000000002B');
INSERT INTO pub_records (publication_id, context_id, chapter_id, target_id, language_tag, published_utc_ms) VALUES
 (X'000000000000000000000000000000E6', X'00000000000000000000000000000011', X'00000000000000000000000000000013', X'0000000000000000000000000000002B', 'vi', 4);
INSERT INTO pub_record_revisions VALUES (X'000000000000000000000000000000E6', 1, X'00000000000000000000000000000014', X'00000000000000000000000000000016');

-- ===== M10 Đối chiếu: thuật ngữ trỏ hồ sơ
INSERT INTO tr_terms (term_id, scope_id, profile_id, profile_kind, source_lang, source_text, target_lang, target_text) VALUES
 (X'000000000000000000000000000000E7', X'00000000000000000000000000000010', X'00000000000000000000000000000023', 'wiki_profile', 'vi', 'Bến Gió', 'en', 'Wind Wharf');

-- ===== N2 Cần xử lý: một việc của Lịch (giờ cảnh thuộc M5)
INSERT INTO review_queue (item_id, scope_id, context_id, source_part, item_kind, dedupe_key, target_id, target_kind, created_utc_ms) VALUES
 (X'000000000000000000000000000000E8', X'00000000000000000000000000000010', X'00000000000000000000000000000011', 'm05_cal', 'scene_missing_time', 'scene:26',
  X'00000000000000000000000000000026', 'tl_scene', 4);

-- ===== N1 Ghi chú tại Chương: góp ý của người đọc thử, tác giả nhập tay, ghim bản đã gửi
INSERT INTO chapter_notes (note_id, context_id, chapter_id, note_kind, from_name, doc_id, revision_id, body, created_utc_ms, updated_utc_ms) VALUES
 (X'000000000000000000000000000000E9', X'00000000000000000000000000000011', X'00000000000000000000000000000013', 'feedback', 'Lan',
  X'00000000000000000000000000000014', X'00000000000000000000000000000016', 'Đoạn cầu hơi dài, cắt bớt phần tả nước', 5, 5);
INSERT INTO doc_pins VALUES (X'00000000000000000000000000000016', 'feedback', 'n1', X'000000000000000000000000000000E9', 'bản Lan đọc', 5);

-- ===== N4 (v0): hai tuyến Dạng 2 rẽ sau Chương 12, lựa chọn nhiều giá trị, điểm gộp; N1: khả năng của kho
INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) VALUES
 (X'00000000000000000000000000000040', 'context', 'n2', X'00000000000000000000000000000010', 6, 6),
 (X'00000000000000000000000000000041', 'context', 'n2', X'00000000000000000000000000000010', 6, 6);
INSERT INTO contexts VALUES
 (X'00000000000000000000000000000040', X'00000000000000000000000000000010', X'00000000000000000000000000000011', 'branch', 'Tuyến cứu Lan', 6),
 (X'00000000000000000000000000000041', X'00000000000000000000000000000010', X'00000000000000000000000000000011', 'branch', 'Tuyến bỏ đi', 6);
INSERT INTO branch_meta (context_id, branch_kind, canon_code, fork_context_id, fork_after_chapter_id, created_utc_ms) VALUES
 (X'00000000000000000000000000000040', 'route', 'canon', X'00000000000000000000000000000011', X'00000000000000000000000000000013', 6),
 (X'00000000000000000000000000000041', 'route', 'canon', X'00000000000000000000000000000011', X'00000000000000000000000000000013', 6);
INSERT INTO route_nodes (context_id, node_id, node_kind, chapter_id, title) VALUES
 (X'00000000000000000000000000000040', 'c12', 'chapter', X'00000000000000000000000000000013', 'Cầu Bến Gió'),
 (X'00000000000000000000000000000040', 'hoi', 'choice', NULL, 'Thứ tự ba câu hỏi'),
 (X'00000000000000000000000000000040', 'hop', 'scene', NULL, 'Gặp lại ở bến'),
 (X'00000000000000000000000000000041', 'hop', 'scene', NULL, 'Gặp lại ở bến');
INSERT INTO route_flags (context_id, flag_key, name, value_kind, allowed_values, default_value) VALUES
 (X'00000000000000000000000000000040', 'thu_tu', 'Thứ tự câu hỏi', 'choice', '["ABC","BCA","CAB"]', 0),
 (X'00000000000000000000000000000040', 'cuu_lan', 'Đã cứu Lan', 'bool', NULL, 0);
INSERT INTO route_edges (context_id, edge_id, from_node_id, to_node_id, choice_label, choice_kind, choice_group, sets_flag, sets_value, condition) VALUES
 (X'00000000000000000000000000000040', 'e1', 'c12', 'hoi', NULL, NULL, NULL, NULL, NULL, NULL),
 (X'00000000000000000000000000000040', 'e2', 'hoi', 'hop', 'Hỏi B trước', 'narrative', 'g_hoi', 'thu_tu', 1, NULL),
 (X'00000000000000000000000000000040', 'e3', 'hoi', 'hop', 'Hỏi C trước', 'narrative', 'g_hoi', 'thu_tu', 2, '{"all":[{"flag":"cuu_lan","eq":1}]}');
INSERT INTO route_merges (context_id, merge_id, from_node_id, target_context_id, target_node_id, state, last_check, checked_utc_ms, created_utc_ms) VALUES
 (X'00000000000000000000000000000040', 'g1', 'hop', X'00000000000000000000000000000041', 'hop', 'accepted_diff', '[{"profile":"Lan","field":"vết sẹo","note":"không ảnh hưởng cốt truyện"}]', 7, 7);
INSERT INTO vault_capabilities VALUES ('n4.route_merge', 'n4', 1, 0, 1, '0.1.0', 7);

-- ===== Danh mục và thiết lập (03/12): mã builtin theo danh_muc_ma.toml, một mã tự đặt
INSERT INTO wiki_type_catalog (scope_id, type_code, name, builtin) VALUES
 (X'00000000000000000000000000000010', 'character', 'Nhân vật', 1),
 (X'00000000000000000000000000000010', 'place', 'Địa điểm', 1),
 (X'00000000000000000000000000000010', 'vehicle', 'Thuyền bè', 0);
INSERT INTO wiki_section_catalog (scope_id, section_code, name, applies_to, feature_key, builtin, sort) VALUES
 (X'00000000000000000000000000000010', 'overview', 'Tổng quan', '["*"]', NULL, 1, 0),
 (X'00000000000000000000000000000010', 'geography', 'Vị trí và địa lý', '["place"]', 'wiki.place', 1, 10);
INSERT INTO tl_scene_types (scope_id, type_code, name, color, builtin) VALUES
 (X'00000000000000000000000000000010', 'dialogue', 'Đối thoại', '#2563EB', 1);
INSERT INTO policy_rules (target_id, target_kind, rule_code, rule_version, level, updated_utc_ms) VALUES
 (X'00000000000000000000000000000010', 'story', 'moc.absent_appears', 1, 'warn', 8);
INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms) VALUES
 (X'00000000000000000000000000000010', 'story', 'wiki.suggest', '"queue"', 8),
 (X'00000000000000000000000000000012', 'volume', 'tl.color_layer', '"presence"', 8);
INSERT INTO local_settings (setting_key, value, updated_utc_ms) VALUES ('ui.theme', '"giay_am"', 8), ('lib.page_size', '48', 8);

COMMIT;

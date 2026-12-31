# Lilikan · Thiết kế SQLite

- **Tạo lúc** 2026-12-02 15:58 (UTC+07:00)
- **Ảnh hưởng đến** [Chia nhóm lưu trữ SQLite](Lilikan-Chia-nhom-luu-tru-SQLite-2026-12-02.md) (tên bảng đã chốt theo DDL, XN-01–05 đã chốt 02/12); [ERD](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md) (đã thêm ghi chú đầu tệp; ERD thành tài liệu đọc, DDL ở thư mục [sqlite](sqlite/README.md) là nguồn chính); [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §2.1, §3, §5.5 và [10](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) §1.4 (như tài liệu Chia nhóm); [11](../hien-hanh/Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) §4, [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §3 (bên ghi lần đăng, mệnh đề, dữ kiện theo mốc); [Danh sách việc 23/11](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md) D-03, D-19, D-20 (đã có bảng và hợp đồng JSON; đã ghi chú). Cập nhật 05/12: [miền hỗ trợ](../quy-trinh/mien-ho-tro.md) của việc mở tệp (§3).
- **Bản sửa của** Không có. Viết DDL cho [Chia nhóm lưu trữ SQLite](Lilikan-Chia-nhom-luu-tru-SQLite-2026-12-02.md).

Thiết kế SQLite đầy đủ cho ứng dụng, **đóng làm DDL v0 ngày 03/12** (mục 11): năm tệp, **193 bảng** cùng một bảng FTS5, chia theo 6 phần nền và 10 mô-đun. DDL nằm ở [`sqlite/`](sqlite/README.md), mỗi tệp `.sql` là một migration của đúng một chủ; cùng thư mục có hợp đồng JSON (`json/`, `cot_json.toml`) và danh mục mã (`danh_muc_ma.toml`). Bộ kiểm `sqlite/kiem_tra.py` dựng mọi tệp, nạp dữ liệu mẫu chạm cả mười mô-đun và chạy các ca của tài liệu Chia nhóm, kiểm hợp đồng JSON và danh mục mã; lần chạy cuối (03/12, sau khi bổ sung danh mục, tham số và bộ bỏ dấu ở mục 12): **1.858 ca đạt, 0 lỗi** trên SQLite 3.53.1.

## 1. Quyết định đã chốt

| Mã | Quyết định | Ghi chú |
|---|---|---|
| XN-01 | Nhật ký cá nhân ở `journal.sqlite3` riêng | Tác giả chốt 02/12; sao lưu thành tệp riêng, không vào gói chia sẻ |
| XN-02 | Gửi đọc thử, góp ý thuộc N1 và là cách gọi khác của **ghi chú tại Chương**, do tác giả thêm thủ công | Tác giả chốt 02/12. Bảng `chapter_notes` (loại ghi chú, góp ý, đọc thử; người góp ý; bản đã gửi tùy chọn, ghim qua `doc_pins`). Không có hệ gói gửi riêng; bỏ `share_*`, `feedback_items` của ERD. Ghi chú gắn đoạn khi viết vẫn là `doc_notes` (N3); gói ngữ cảnh dịch vẫn thuộc M10 |
| XN-03 | Đổi tên bảng theo chủ mới | Tác giả chốt 02/12 theo đề xuất; bảng mô-đun mang tiền tố; xem §8 |
| XN-04 | Giữ sự kiện nền 90 ngày; bên nhận đang tắt không chặn cắt | Tác giả chốt 02/12; quá hạn thì đối chiếu toàn phần |
| XN-05 | Bảng nền không tiền tố, chủ ghi ở sổ | Tác giả chốt 02/12 theo đề xuất; `so_chu_so_huu.toml` |
| TK-01 | Mọi bảng `STRICT` | Kiểu được SQLite kiểm khi ghi |
| TK-02 | Mọi mục lưu trữ được có dòng `objects` cùng ID | Thư viện, Truyện, ngữ cảnh, Quyển, Chương, Doc, phiên bản, Ảnh, ý tưởng, hồ sơ, loại và cạnh quan hệ, cảnh, lịch, sự kiện, mệnh đề, đích đăng, hệ cấp bậc, cây kỹ năng |
| TK-03 | `objects` không xóa dòng, không đổi loại | Trigger chặn; xóa vĩnh viễn để lại `purged_stub` |
| TK-04 | Tham chiếu sang mô-đun khác dùng cặp `(id, kind)` có FK tới `objects(object_id, kind)` | FK tới sổ của nền, không tới bảng của mô-đun kia: vẫn đúng LT-03, và SQLite kiểm được đích tồn tại, đúng loại |
| TK-05 | Đích Sẵn sàng đăng chuyển sang `pub_readiness` (M9) | `work_progress` (N2) không còn cột đích, để nền không phụ thuộc M9 |
| TK-06 | `projection_pending` thay bằng con trỏ `search` trong `event_consumers`, đối chiếu với mốc `search_meta.indexed_seq` của tệp chỉ mục (P-G16) | Một cơ chế bắt kịp cho mọi bên nhận. Hai tệp không ghi bền cùng lúc nên con trỏ một mình không chứng minh chỉ mục đã có đủ: hai số lệch thì làm lại phần thiếu |

## 2. Tệp và dãy migration

| Tệp | Application ID | Dãy migration (thứ tự chạy) | Số bảng |
|---|---|---|---:|
| `workspace.sqlite3` | `LLKW` | `nen` 0001–0007, rồi `m01_idea` … `m10_tr` (trừ M8) | 168 |
| `journal.sqlite3` | `LLKJ` | `nen` (bộ ghi phiên N6), rồi `m08_journey` | 14 |
| `index.sqlite3` | `LLKI` | `nen` (N5) | 3 + FTS5 `search_postings` |
| `usage.sqlite3` | `LLKU` | `nen` (N6) | 5 |
| `diagnostics.sqlite3` | `LLKD` | `nen` (N6) | 3 |

Dãy `nen` của `workspace` chạy theo thứ tự dựng ở tài liệu Chia nhóm §5: N1 → N2 phần đầu → N3 → N4 → N2 phần sau → N1 ghi chú tại Chương → N6. Các dãy mô-đun chạy sau `nen`, thứ tự giữa chúng không quan trọng; bộ kiểm dựng lại với thứ tự ngược và so schema.

## 3. Quy ước

| Phần | Quy ước |
|---|---|
| **ID** | UUID dạng `BLOB` 16 byte, `CHECK (length(x) = 16)` ở cột khóa chính. Mã ngắn trong phạm vi một cha (bậc lịch, nút tuyến, nhãn) dùng `TEXT`. |
| **Thời điểm** | `*_utc_ms` là `INTEGER` UTC mili giây. Ngày cục bộ ở nhật ký là `TEXT` `YYYY-MM-DD` kèm độ lệch múi giờ. |
| **Thời gian thế giới** | `*_world_min` là `REAL` phút thế giới. Mốc gốc tác giả nhập ở `*_mark` (JSON kiểu `Moc` của đặc tả 30/11 §2.6); số phút là giá trị đã giải để xếp, dựng lại được. |
| **JSON** | `TEXT` kèm `CHECK (json_valid(x))`. Dùng cho giá trị có cấu trúc thay đổi theo loại (giá trị trường Wiki, đặc tả bậc lịch, luật nối hệ, bộ công cụ). |
| **Mã đóng** | `TEXT` kèm `CHECK (… IN (…))` chỉ khi tập giá trị là máy trạng thái hoặc cố định theo nghĩa (mức, vòng đời, vai trò, trạng thái). |
| **Mã mở** | Tập sẽ còn tăng (mã mô-đun, loại sự kiện, loại dùng ảnh, định dạng nhập, nút tuyến…): `CHECK` chỉ kiểm dạng chữ thường, số, gạch dưới (sự kiện thêm dấu chấm); giá trị hợp lệ ở `danh_muc_ma.toml`. Thêm mã không cần dựng lại bảng (mục 11). |
| **Cờ** | `INTEGER` 0 hoặc 1 kèm `CHECK`. |
| **Khóa ngoại** | Bật trên mọi kết nối. Khóa ghép dùng để SQLite giữ bất biến cùng Truyện, cùng Doc, cùng ngữ cảnh (vd. `chapter_placements` nối `(chapter_id, story_id)` và `(context_id, story_id)`). FK tới bảng tạo sau hoặc nối vòng dùng `DEFERRABLE INITIALLY DEFERRED`. |
| **Chỉ mục** | Mọi cột FK có chỉ mục mở đầu bằng đúng các cột đó (bộ kiểm bắt buộc). Thêm vài chỉ mục tra cứu một phần: Lưu trữ, Cần xử lý, Mở gần nhất, cắt sự kiện. |
| **Xóa dây chuyền** | `ON DELETE CASCADE` chỉ dùng trong cùng một chủ, với bảng con phụ thuộc hoàn toàn (khoảng hiệu lực của quan hệ, ảnh hưởng của mốc thử, lịch sử khung). Không có cascade xuyên chủ (LT-05). |
| **Tên** | Bảng số nhiều hoặc theo ERD; bảng mô-đun bắt đầu bằng tiền tố mô-đun; chỉ mục `ix_<bảng>_<cột>`, chỉ mục duy nhất `ux_…`. Chú thích trong tệp SQL viết tiếng Việt. |

### Kết nối

| Tệp | PRAGMA khi mở | Ghi |
|---|---|---|
| `workspace` | `foreign_keys = ON`, `journal_mode = WAL`, `synchronous = FULL`, `busy_timeout = 5000`, `trusted_schema = OFF` | Một tiến trình app giữ quyền ghi; hàng ghi tuần tự (17 §5.2) |
| `journal` | như trên, `synchronous = NORMAL` | Ghi theo lô từ bộ nhớ, ngoài giao dịch bản văn |
| `index`, `usage`, `diagnostics` | `foreign_keys = ON`, `journal_mode = WAL`, `synchronous = NORMAL` | Mất lô cuối khi ngắt điện là chấp nhận được; `index` biết mình thiếu nhờ `search_meta.indexed_seq` và tự bắt kịp (P-G16) |

Mỗi tệp đặt `application_id` ở migration đầu và `user_version` bằng phiên bản định dạng; app từ chối mở tệp có `application_id` lạ.

Khi mở (quyết định 04/12): tệp chưa có thì tạo; tệp có `application_id = 0` **và** `sqlite_schema` rỗng coi như tệp mới (vừa tạo, hoặc migration đầu đã rollback, vì `PRAGMA application_id` nằm trong giao dịch); tệp có `application_id` đúng thì chạy tiếp migration còn thiếu. Tệp có `application_id = 0` mà đã có schema, hoặc `application_id` khác, bị từ chối với `io.unreadable` (chi tiết ghi tên tệp và giá trị đọc được) và không bị ghi gì.

**Miền hỗ trợ khi mở (quyết định 05/12, MHT-02):** tệp rỗng hoặc tệp do Lilikan tạo (`journal_mode = WAL`, `application_id` đúng). Lilikan bị ngắt giữa lúc tạo tệp vẫn nằm trong miền. Tệp ngoài miền (ví dụ chế độ `DELETE` còn giao dịch dở) trả `io.unreadable` và không bị ghi gì; app không phục hồi giao dịch dở của tệp chế độ khác.

**Hàng ghi và đọc (quyết định 05/12, MHT-05).** Một tiến trình giữ một đối tượng kho cho mỗi đường dẫn; mở lần hai trong cùng tiến trình trả lại đối tượng đó, mọi kết nối dùng đường dẫn đã chuẩn hóa lúc mở. Tiến trình khác nhận `vault.locked` (cài ở P-A09, theo Nghiệm thu P-A09). Hàng ghi cấp lượt tuần tự; giao dịch chạy trên luồng gọi. `Vault::read` mở một giao dịch đọc cho cả closure, để mọi câu SQL thấy cùng một mốc. Khi mở kho, kiểm sổ migration trong `BEGIN IMMEDIATE`. Sổ có cả migration đã có bị sửa và migration lạ thì trả `internal.bug` trước `vault.format_newer`. SQLite nhúng là bản đã sửa lỗi WAL-reset (17 §5.2, P-C06).

## 4. Danh mục loại đối tượng

`objects.kind` lấy từ danh sách dưới đây; mỗi loại có đúng một bảng chi tiết.

| kind | Bảng chi tiết | Chủ |
|---|---|---|
| `library`, `story` | `scopes`, `stories` | N2 |
| `context`, `volume`, `chapter`, `asset` | `contexts`, `volumes`, `chapters`, `asset_items` | N2 |
| `doc` | `docs` | N3 |
| `doc_version` | `doc_versions` | N4 |
| `idea` | `ideas` | M1 |
| `wiki_profile` | `wiki_profiles` | M2 |
| `rel_type`, `rel_relation`, `rel_rank_system`, `rel_skill_tree` | `rel_types`, `rel_relations`, `rel_rank_systems`, `rel_skill_trees` | M3 |
| `tl_scene` | `tl_scenes` | M4 |
| `cal_calendar`, `cal_event` | `cal_calendars`, `cal_events` | M5 |
| `prop_proposition` | `prop_propositions` | M6 |
| `pub_target` | `pub_targets` | M9 |

`owner_part` ghi mã chủ (`n2`, `m04_tl`…), không đổi sau khi tạo.

## 5. Bảng theo chủ

Mô tả từng bảng và cột nằm trong chú thích của tệp SQL. Danh sách đầy đủ, kèm cách đóng gói, ở `sqlite/so_chu_so_huu.toml`.

### Phần nền

| Chủ | Bảng | Điểm chính |
|---|---|---|
| **N1 Kho và dữ liệu** · 18 | `vault_info`, `schema_migrations`, `vault_capabilities`, `objects`, `archive_ops`, `archive_op_items`, `core_events`, `event_consumers`, `provenance`, `scope_heads`, `backup_publications`, `op_jobs`, `op_attempts`, `op_item_results`, `asset_objects`, `import_receipts`, `pkg_foreign_records`, `chapter_notes` | Sổ đối tượng và vòng đời Lưu trữ; sự kiện nền và con trỏ bên nhận; việc nền, sao lưu, nhập; byte ảnh; bản ghi gói lạ; ghi chú tại Chương (gửi đọc thử, góp ý tác giả nhập tay) |
| **N2 Thư viện và cấu trúc** · 20 | `scopes`, `stories`, `contexts`, `volumes`, `chapter_kinds`, `chapters`, `chapter_placements`, `scope_shared_refs`, `chapter_status_labels`, `structure_ops`, `structure_op_items`, `doc_placements`, `chapter_docs`, `work_progress`, `asset_packs`, `asset_pack_items`, `asset_items`, `asset_versions`, `asset_uses`, `review_queue` | Một Thư viện mỗi kho, một gốc mỗi phạm vi (chỉ mục duy nhất một phần); khóa ghép cùng Truyện; Doc một vị trí chính (trigger); nhãn Chương; Ảnh có phiên bản và gói tài nguyên (`backed_up` là cột sinh); Cần xử lý chống trùng theo `(source_part, dedupe_key)` |
| **N3 Soạn thảo** · 13 | `format_role_sets`, `format_role_rules`, `docs`, `text_anchors`, `anchor_revisions`, `relation_evidence`, `doc_notes`, `local_resume_points`, `local_workspace_tabs`, `local_panes`, `local_pane_history`, `local_doc_opens`, `local_rescue_buffers` | Neo và lần gắn khóa ghép theo Doc; căn cứ trỏ đối tượng đã đăng ký; trạng thái làm việc `local_*` theo máy |
| **N4 Phiên bản và nhánh** · 14 | `content_blobs`, `doc_versions`, `doc_revisions`, `content_assets`, `doc_checkpoints`, `doc_pins`, `doc_version_tips`, `doc_heads`, `branch_meta`, `branch_fork_heads`, `route_nodes`, `route_flags`, `route_edges`, `route_merges` | Revision bất biến (trigger); `is_content_write` và `doc_heads.main_auto` cho bản chính tự động (Q-06); lý do giữ mốc ở `doc_pins`; nhánh tách loại đường đọc và tính chính thống (Q-03); tuyến có cờ nhiều giá trị, lựa chọn Dạng 1/Dạng 2 và điểm gộp |
| **N5 Tìm kiếm** · 3 + FTS5 | `search_meta`, `search_sources`, `search_postings` | `body` giữ dấu, `body_folded` bỏ dấu dựng sẵn; `source_part` để lọc nguồn của mô-đun đang tắt |
| **N6 Khung và cấu hình** · 10 + 7 + 5 + 3 | `module_preferences`, `feature_overrides`, `scope_settings`, `story_received_defaults`, `policy_rules`, `policy_exceptions`, `kit_applies`, `user_kits`, `local_settings`, `local_keybindings`; ở journal: `journal_info`, `act_prefs`, `act_sessions`, `act_spans`, `act_counts`, `act_daily_totals`; ở usage, diagnostics: thống kê dùng chức năng, chẩn đoán | Đích cấu hình là `(target_id, target_kind)` tới `objects`; bật tắt chỉ ghi hai bảng đầu (LT-02); bộ ghi phiên và tùy chọn giữ chi tiết thuộc N6 nên còn chạy khi tắt M8 (LT-10); `hour_hist` kiểm đủ 24 ô |

### Mô-đun

| Mô-đun | Bảng | Điểm chính |
|---|---|---|
| **M1 Ý tưởng** · 6 | `ideas`, `idea_tags`, `idea_tag_links`, `idea_uses`, `idea_use_milestones`, `idea_placements` | Lượt dùng theo đích có `operation_id` chống lặp; gieo, thu hoạch trỏ cảnh qua `objects` |
| **M2 Wiki** · 18 | `wiki_type_catalog`, `wiki_section_catalog`, `wiki_profiles`, `wiki_profile_types`, `wiki_sections`, `wiki_attributes`, `wiki_names`, `wiki_tags`, `wiki_tag_links`, `wiki_sources`, `wiki_citations`, `wiki_text_links`, `wiki_suggestion_marks`, `wiki_chapter_reviews`, `wiki_merges`, `wiki_redirects`, `wiki_adoptions`, `wiki_placements` | Mục Wiki theo nhãn (A15) và `feature_key` để bộ công cụ quyết định mục có trong danh sách; gộp hồ sơ có nhật ký và chuyển hướng; tiếp nhận Ý tưởng trỏ ý tưởng qua `objects` |
| **M3 Quan hệ và thế giới** · 16 | `rel_types`, `rel_relations`, `rel_spans`, `rel_route_costs`, `rel_adjacency`, `rel_rank_systems`, `rel_ranks`, `rel_rank_holdings`, `rel_rank_links`, `rel_skill_trees`, `rel_skill_nodes`, `rel_skill_prereqs`, `rel_skill_learned`, `rel_goals`, `rel_commitments`, `rel_inference_marks` | Cờ tính chất ở loại; `secret`, `is_real` cho bí mật và niềm tin sai; khoảng hiệu lực theo Chương, cảnh hoặc lịch (cột theo `*_mode`, `CHECK` đúng cột); phần suy ra không lưu, chỉ lưu quyết định |
| **M4 Timeline** · 9 | `tl_timelines`, `tl_scene_types`, `tl_lanes`, `tl_scenes`, `tl_scene_parts`, `tl_arcs`, `tl_arc_members`, `tl_mentions`, `tl_anchor_issues` | Phần cảnh có hai neo độc lập Dàn ý, Bản văn; thành viên Arc đúng một đích; Có mặt, Được nhắc trỏ hồ sơ qua `objects` |
| **M5 Lịch và thời gian thế giới** · 17 | `cal_story_origins`, `cal_calendars`, `cal_levels`, `cal_namings`, `cal_counters`, `cal_regions`, `cal_special_zones`, `cal_world_lines`, `cal_scene_times`, `cal_events`, `cal_world_points`, `cal_event_placements`, `cal_event_constraints`, `cal_event_participants`, `cal_tellings`, `cal_recurring`, `cal_travels` | Sáu khối lịch thành bảng: “1”, quy đổi, neo ở lịch; bậc, tên gọi, bộ đếm, khu vực mỗi khối một bảng; một lần đặt đã chốt mỗi sự kiện trên mỗi dòng (chỉ mục duy nhất một phần); bỏ lịch giữ giá trị gốc (`calendar_link_hidden`) |
| **M6 Mệnh đề** · 7 | `prop_propositions`, `prop_answers`, `prop_participants`, `prop_turns`, `prop_endpoints`, `prop_turn_templates`, `prop_pins` | Lượt luôn có `chapter_id` để hiện theo Chương khi Timeline tắt; đáp án có phiên bản; lượt mất cảnh có `orphan_code` |
| **M7 Dữ kiện theo mốc** · 7 | `moc_fact_states`, `moc_relation_states`, `moc_claims`, `moc_knowledge`, `moc_reveals`, `moc_trials`, `moc_trial_effects` | Biên mốc chung `*_mode` (Chương, cảnh, neo, thế giới, sự kiện, chưa biết, tiếp diễn); mỗi lớp trỏ nguồn của nó qua `objects` |
| **M8 Hành trình viết** · 7 (journal) | `journey_prefs`, `journey_goals`, `journey_goal_periods`, `journey_milestones`, `journey_pins`, `journey_session_notes`, `journey_manual_entries` | Đổi chỉ tiêu tạo kỳ mới; chuỗi ngày mặc định tắt |
| **M9 Tiến độ và đăng kỳ** · 6 | `pub_targets`, `pub_editions`, `pub_readiness`, `pub_records`, `pub_record_revisions`, `pub_schedule` | Một đích mặc định mỗi Truyện; gỡ, đăng lại là bản ghi mới trỏ bản trước; “Chưa gắn bản” là cờ |
| **M10 Đối chiếu bản dịch** · 7 | `tr_sources`, `tr_alignment_groups`, `tr_alignment_members`, `tr_reviews`, `tr_context_packages`, `tr_context_items`, `tr_terms` | Một nguồn hiệu lực mỗi phiên bản dịch và ngữ cảnh (chỉ mục duy nhất một phần); cặp mốc đã rà giữ FK tới hai revision |

## 6. Bất biến: DDL giữ và lõi giữ

| SQLite giữ bằng DDL | Lõi giữ trong giao dịch ghi |
|---|---|
| Cùng Truyện khi xếp Chương, Quyển, nhánh (khóa ghép) | Cây nhánh hợp lệ, không vòng (`parent_context_id`) |
| Doc tối đa một vị trí chính trong nhánh (trigger hai chiều) | Tạo Chương từ bản thảo đổi vị trí trong cùng giao dịch |
| Revision bất biến; tip, đầu đúng Doc và phiên bản (khóa ghép) | Bản chính tự động chọn phiên bản có lần ghi nội dung gần nhất, bỏ bản trắng |
| `objects` không xóa, không đổi loại; trạng thái lưu trữ khớp lượt lưu trữ | Lưu trữ kèm các mục con đúng phạm vi; khôi phục kiểm lại khóa nghiệp vụ |
| Đích đa kiểu tồn tại và đúng loại (`(id, kind)` → `objects`) | Đích nằm trong phạm vi được đọc (Dùng chung, quyền) |
| Biên mốc có đúng cột theo `*_mode` ở M3; cặp neo có đủ hoặc thiếu cả hai | Biên mốc ở M7 đủ cột theo `*_mode`; khoảng không chồng khi loại cấm chồng |
| Một Thư viện mỗi kho, một gốc mỗi phạm vi, một đích mặc định mỗi Truyện, một lần đặt đã chốt mỗi sự kiện, một nguồn dịch hiệu lực | Cờ tính chất quan hệ (tối đa, không vòng, cùng sống) do trình kiểm tra đọc, không chặn ghi |
| `hour_hist` 24 ô, `json_valid` mọi cột JSON | Nội dung JSON đúng hợp đồng ở `sqlite/json/` khi ghi (bộ kiểm đối chiếu dữ liệu mẫu) |

## 7. Gói, sao lưu và bật tắt

| `dong_goi` trong sổ | Số bảng | Đi đâu |
|---|---:|---|
| `pham_vi` | 150 | Bộ ghi gói của chủ, theo phạm vi Truyện, Quyển, mục Thư viện, Toàn Thư viện; vào sao lưu và gói chia sẻ |
| `may` | 8 | Ở lại máy (`local_*`) |
| `van_hanh` | 10 | Vận hành của kho; khởi tạo lại ở máy đích |
| `tep_nhat_ky` | 14 | Cả tệp `journal.sqlite3` vào bản sao lưu kho khi `act_prefs.backup_journal = 1` |
| `dung_lai` | 3 | Không sao lưu; dựng lại từ `workspace` |
| `khong` | 8 | `usage`, `diagnostics`: không sao lưu |

Ảnh của gói tài nguyên có sẵn hoặc tải về không vào sao lưu: bộ ghi gói đọc `asset_packs.backed_up`. Gói chia sẻ mặc định chỉ mang ảnh đang dùng.

Bật tắt mô-đun theo 12 nguyên tắc LT-01–12 của tài liệu Chia nhóm. Trong DDL: mọi bảng mô-đun được tạo sẵn (LT-01); bảng nền không FK tới bảng mô-đun, bảng mô-đun chỉ FK tới nền và chính nó (LT-03, bộ kiểm duyệt từng FK); vòng đời ở `objects` (LT-05); bộ ghi phiên ở N6 (LT-10); bản ghi gói lạ ở `pkg_foreign_records` (LT-11).

## 8. Khác so với ERD

| ERD | DDL | Lý do |
|---|---|---|
| Bảng Wiki Nâng cao, Timeline, sự kiện, bản dịch, lần đăng, nhật ký | Đổi tên theo tiền tố chủ mới | XN-03; danh sách ở tài liệu Chia nhóm §9 |
| `assets` | `asset_items`, `asset_versions`, `asset_uses`, `asset_packs`, `asset_pack_items` | D-12: mã cố định, phiên bản, chỗ dùng có loại, gói tài nguyên |
| `work_progress.target_id` | `pub_readiness` (M9) | TK-05 |
| `projection_pending` | con trỏ `search` và `search_meta.indexed_seq` | TK-06 |
| `timelines`, `world_points` trên một dòng chung | `tl_timelines` (M4, dòng được kể) và `cal_world_lines`, `cal_world_points` (M5, dòng thế giới, mạch, trùng sinh) | Hai trục thuộc hai chủ |
| `wiki_claims`, `wiki_knowledge`, `wiki_reveals` | `moc_claims`, `moc_knowledge`, `moc_reveals` và nhóm `prop_*` riêng | Mệnh đề (câu hỏi, lượt, đáp án) thuộc M6; ai biết theo mốc thuộc M7 |
| `share_packages`, `share_items`, `share_item_assets`, `feedback_items` | `chapter_notes` (N1) | XN-02: gửi đọc thử, góp ý là ghi chú tại Chương tác giả thêm tay |
| `doc_checkpoints` giữ lý do | `doc_pins` riêng cho lý do giữ | Một revision có nhiều lý do giữ từ nhiều chủ |
| Chưa có | `archive_ops`, `core_events`, `event_consumers`, `structure_ops`, `review_queue`, `pkg_foreign_records`, `chapter_kinds`, `chapter_status_labels`, `branch_meta`, `route_*`, `kit_applies`, `user_kits`, bảng lịch theo sáu khối, bảng cấp bậc và kỹ năng | Theo quyết định 26/11–02/12 và tài liệu Chia nhóm |

## 9. Kiểm

`python3 sqlite/kiem_tra.py` dựng năm tệp trong thư mục tạm và in kết quả; `--giu DIR` giữ lại tệp để mở xem; `--tao-so` sinh lại sổ chủ sở hữu sau khi thêm migration.

| Ca | Nội dung | Kết quả |
|---|---|---|
| KT-09 | Sổ khớp DB; tiền tố mô-đun; mọi FK hướng về nền hoặc cùng chủ; migration mô-đun chỉ tạo đối tượng trên bảng của mình | Đạt |
| Chỉ mục FK | Mọi cột FK có chỉ mục mở đầu bằng đúng các cột đó | Đạt |
| Dữ liệu mẫu | `du_lieu_mau/` chạm N1–N6 và mười mô-đun; `foreign_key_check` rỗng | Đạt |
| KT-01 | 500 lệnh bật tắt ngẫu nhiên ở Thư viện, Truyện, Quyển: schema, tập dòng mọi bảng ngoài `module_preferences`, `core_events` không đổi | Đạt |
| LT-05 | Lưu trữ rồi khôi phục Quyển kèm Chương: không bảng nào ngoài `objects`, `archive_*`, `core_events` đổi số dòng | Đạt |
| LT-12 | Xóa hoặc đổi loại dòng `objects` bị chặn | Đạt |
| Thứ tự dãy | Dựng `workspace` với các dãy mô-đun theo thứ tự ngược: schema giống, không lỗi FK | Đạt |
| Bất biến Doc | Đặt trực tiếp một Doc đã là nội dung Chương bị chặn | Đạt |
| JSON | Mọi cột JSON có hợp đồng ở `cot_json.toml`; schema ở `json/` hợp lệ; ví dụ trong schema và dữ liệu mẫu đạt schema | Đạt |
| MÃ | Mọi mã ở `danh_muc_ma.toml` qua được `CHECK` của cột; mã sai dạng bị chặn; mã dự trữ M11–M13 ghi được không cần dựng lại bảng; tiền tố dự trữ chưa bị dùng; mỗi `kind` trỏ đúng bảng và chủ; `kind` và mã mở trong dữ liệu mẫu có ở danh mục | Đạt |

Các ca KT-02–KT-08 cần lõi bắt kịp sự kiện và bộ đọc ghi gói; chúng chạy khi có mã, trên cùng dữ liệu mẫu.

## 10. Còn mở

| Việc | Ghi chú |
|---|---|
| Hợp đồng JSON còn để tự do | 27 cột ghi `tu_do` ở `cot_json.toml` (thiết lập, biên nhận, ảnh chụp đã duyệt, nhật ký gộp hồ sơ…): viết schema khi làm tính năng dùng chúng |
| Danh mục mã mở rộng | **Xong 03/12** (mục 12): nhãn và mục Wiki, loại cảnh, việc Cần xử lý, quy tắc kiểm tra, bộ công cụ đủ 13 gói theo A10, khóa thiết lập |
| Đo trên Windows | Kích thước, thời gian mở, ghi tự lưu với dữ liệu sinh theo phép tính 02/12; chỉ mục thừa hoặc thiếu theo truy vấn thật |
| Bộ bỏ dấu tiếng Việt cho `body_folded` | **Chọn xong 03/12** (mục 12.3, `bo_dau.py` phiên bản 1). Còn: đo tốc độ dựng chỉ mục trên Windows |
| Cập nhật tài liệu hiện hành | **Xong 03/12:** 10 (căn cứ và bên ghi DLK theo N1–N6, M1–M10), 11 (§2–4 theo 16 phần), 17 (§3 nhóm bảng theo DDL v0, tên bảng, phụ lục DLK); 15 §3 và ERD đã có ghi chú 02/12 |

<a id="v0"></a>

## 11. DDL v0 và chỗ trống mở rộng (03/12)

Bản này là **DDL v0**: điểm xuất phát của mã. Từ đây, mọi thay đổi là migration mới số kế tiếp trong đúng thư mục; không sửa tệp `0001`–`0007` nữa. Trước khi đóng v0 đã sửa những chỗ sẽ buộc dựng lại bảng khi phát triển tiếp.

### 11.1. Đã sửa

| Chỗ | Trước | v0 | Vì sao |
|---|---|---|---|
| `module_preferences.module_code` | `CHECK IN` 10 mô-đun | Mẫu `m[0-9][0-9]_…` | Thêm M11+ không phải dựng lại bảng (SQLite không sửa được `CHECK`) |
| `core_events.event_kind` | `CHECK IN` 9 sự kiện | Mẫu `<nhóm>.<việc>` | Mô-đun mới, tính năng mới phát sự kiện mới |
| `asset_uses.use_kind`, `import_receipts.source_kind`, `chapter_notes.note_kind`, `route_nodes.node_kind`, `tr_context_items.item_kind`, `cal_recurring.recurring_kind`, `tl_lanes.lane_kind` | `CHECK IN` cố định | Mã mở, danh mục ở `danh_muc_ma.toml [ma_mo]` | Tập sẽ tăng: ảnh tài nguyên bản đồ (`map_asset`), định dạng nhập mới, loại làn, loại sự kiện lặp |
| Mới: `vault_capabilities` (N1) | — | Khóa `<chủ>.<khả năng>`, cờ `need_to_open`, `need_to_write` | Tương thích tiến: bản app cũ mở kho đã được bản mới ghi kiểu dữ liệu mới thì biết từ chối, chỉ đọc, hay mở và giữ nguyên phần không hiểu. Bộ ghi gói mang các khóa mà gói thực sự dùng |
| `route_flags` | Cờ chỉ 0/1 | `value_kind` (`bool`, `choice`, `int`), `allowed_values` | Lựa chọn Dạng 1 nhớ lại được, ví dụ thứ tự ba câu hỏi (quyết định 23/11) |
| `route_edges` | Một điều kiện, một tác động, 0/1 | `choice_kind` (`narrative` Dạng 1, `plot` Dạng 2), `choice_group`, `condition`, `effects` (JSON) | Điều kiện ghép nhiều cờ; giữ `requires_*`, `sets_*` cho dạng đơn |
| Mới: `route_merges` (N4) | Chưa có | Điểm gộp giữa hai tuyến, `state` (`proposed`, `confirmed`, `broken`, `accepted_diff`), mục lệch lần kiểm cuối | Quy tắc gộp Dạng 2 (BS-19): lệch sau khi sửa thì báo; tác giả cho qua khi không ảnh hưởng cốt truyện |

### 11.2. Chỗ trống có sẵn

| Cần thêm | Cách làm, không đụng bảng cũ |
|---|---|
| Mô-đun mới | Thư mục `workspace/<mã>/` với migration `0001`; thêm mã vào `[phan]` và `TIEN_TO` trong `kiem_tra.py`. Mã và tiền tố giữ chỗ ở `danh_muc_ma.toml [du_tru]`: `m11_ai` (`ai_`, tiện ích AI · DLK-24), `m12_map` (`map_`, bản đồ sinh từ nơi chốn và giáp ranh), `m13_sync` (`sync_`, đồng bộ, Git hoặc remote), `x_` (thử nghiệm, không đóng gói) |
| Loại đối tượng mới | `objects.kind` không có `CHECK`: thêm dòng `[kind]` và bảng chi tiết của chủ |
| Sự kiện, mã loại mới | Thêm dòng ở `[event_kind]` hoặc `[ma_mo]` |
| Cột mới | `ALTER TABLE … ADD COLUMN` cho phép trên bảng `STRICT`; cột mới để `NULL` được hoặc có mặc định để bản cũ vẫn ghi được |
| Cấu trúc thay đổi theo loại | Cột JSON có hợp đồng ở `cot_json.toml`; 27 cột còn `tu_do` viết schema khi làm tính năng |
| Dữ liệu của mô-đun mà bản app chưa có | `pkg_foreign_records` giữ nguyên văn khi nhập gói, hiện khi bật mô-đun |
| Đồng bộ nhiều máy về sau | ID là UUID, `objects` có `created_utc_ms`, `updated_utc_ms`, sự kiện nền có thứ tự: đủ để thêm đồng hồ thay đổi theo máy bằng cột mới ở M13, không đổi khóa |

### 11.3. Quy tắc từ v0

1. Không sửa tệp migration đã có; thêm tệp số kế tiếp. Bộ kiểm giữ `checksum` ở `schema_migrations`.
2. Không thêm `CHECK IN` cho tập sẽ còn tăng; dùng mã mở và danh mục.
3. Mỗi migration đổi định dạng ghi một khóa `vault_capabilities` khi bản cũ không đọc đúng được dữ liệu mới.
4. Chạy `python3 kiem_tra.py --tao-so` rồi `python3 kiem_tra.py` trước mỗi commit chạm `sqlite/`.

<a id="hop-dong-v0"></a>

## 12. Hợp đồng dữ liệu bổ sung (03/12)

Ba phần dưới hoàn tất hợp đồng dữ liệu v0. Lõi Rust, giao diện và bộ kiểm đọc chung các tệp này; không tự đặt mã hay số trong mã nguồn.

### 12.1. Danh mục mã bổ sung · `danh_muc_ma.toml`

| Nhóm | Dùng ở | Nội dung | Nguồn |
|---|---|---|---|
| `[wiki_type]` | `wiki_type_catalog` | 7 nhãn builtin | Đặc tả 30/11 §1.2 |
| `[wiki_section]` | `wiki_section_catalog` | 18 mục: 5 dùng chung, 13 theo nhãn; mục cần tính năng ghi `feature` | Đặc tả 30/11 §1.2 |
| `[tl_scene_type]` | `tl_scene_types` | 6 loại cảnh kèm màu gợi ý (lớp tô mặc định) | DDL, quyết định 20/11 |
| `[review_item]` | `review_queue.item_kind` | 15 loại việc, mỗi loại một bên gửi, kèm mẫu `dedupe_key` | Quyết định 26/11–02/12, 17 §6 |
| `[rule]` | `policy_rules.rule_code` | 13 quy tắc kiểm tra, chủ, mức mặc định, phiên bản | Đề xuất, **duyệt 03/12** |
| `[kit_base]`, `[kit_pack_group]`, `[kit_pack]` | `bo_cong_cu.schema.json` | 4 cách viết, 13 gói trong 3 nhóm (thể loại; cấu trúc, quy mô; phát hành, ngôn ngữ); mỗi mục đủ tính năng bật sẵn và mức kiểm tra gợi ý | Bảng A10 trên canvas, chép 03/12 |
| `[setting.scope]`, `[setting.local]` | `scope_settings`, `story_received_defaults`, `local_settings` | 8 khóa theo phạm vi, 15 khóa theo máy; kiểu, mặc định, lựa chọn | Quyết định giao diện 20/11–02/12 |

Mã builtin là mặc định của app; tác giả thêm mã tự đặt ở bảng danh mục theo phạm vi, DDL không chặn. Bộ kiểm **DM** đối chiếu: nhãn, tính năng, bên gửi tồn tại; mức và kiểu hợp lệ; dữ liệu mẫu có `builtin = 1` khi và chỉ khi mã có trong danh mục; giá trị thiết lập đúng kiểu.

Sửa khi rà: dữ liệu mẫu cũ ghi việc “Cảnh chưa có giờ” do Timeline gửi; từ 26/11 giờ cảnh thuộc Lịch (`cal_scene_times`) nên bên gửi là `m05_cal`.

### 12.2. Tham số mặc định · `tham_so_mac_dinh.toml`

24 tham số trong 8 nhóm: vòng ghi, lịch sử, sự kiện nền, gói, phiên, chẩn đoán, tìm kiếm, hiệu năng. Mỗi tham số ghi giá trị, đơn vị, nguồn và trạng thái **thu** (giá trị xuất phát, đo trên Windows rồi chốt) hoặc **chot**. Phần lớn lấy từ 17 §5.3, §6.6, §7.2, §8 và XN-04. Ba giá trị mới:

| Tham số | Giá trị | Lý do |
|---|---|---|
| `luu.tu_luu_lang` | 1.500 ms | Ghi khi ngưng gõ; đủ ngắn để mất tối đa một câu khi sập, đủ dài để không ghi giữa chữ khi gõ Telex |
| `luu.tu_luu_toi_da` | 10.000 ms | Gõ liên tục không ngừng vẫn có mốc ghi |
| `goi.the_he_sao_luu` | 5 | Số thế hệ sao lưu cuối phiên giữ cho mỗi Truyện; 17 §7.3 chưa ghi số |

Bộ kiểm **TS**: đủ trường, nhịp lặng nhỏ hơn nhịp tối đa, mặc định giữ quãng viết khớp thiết lập `journal.span_retention`, phiên bản bộ phân tích khớp `bo_dau.py`.

### 12.3. Bộ bỏ dấu · `bo_dau.py`, `bo_dau_mau.json`

Đo trên SQLite 3.53.1: tokenizer `unicode61 remove_diacritics 2` bỏ được dấu thanh nhưng **không quy `đ`/`Đ` về `d`** (U+0111 không tách được bằng NFD), nên tìm “duong” không ra “Đường”. Vì vậy giữ thiết kế hai cột và bỏ dấu trước khi ghi:

| Hàm | Quy tắc phiên bản 2 | Dùng cho |
|---|---|---|
| `giu_dau` | NFC → quy hai cách đặt dấu thanh về một dạng: `òa`→`oà`, `òe`→`oè`, `ùy`→`uỳ`, trừ `u` sau `q` | Cột `body`, truy vấn có dấu |
| `bo_dau` | NFD → bỏ ký tự loại Mn → `đ`→`d`, `Đ`→`D` → chữ thường Unicode (không casefold) → NFC | Cột `body_folded`, truy vấn không dấu |
| `co_dau` | `bo_dau(q)` khác chữ thường của `giu_dau(q)` | Chọn cột: có dấu thì tìm đúng dấu, không dấu thì tìm cả hai dạng |

Tokenizer giữ `unicode61 remove_diacritics 0` cho cả hai cột. `bo_dau_mau.json` có 17 ca (chữ hoa, NFD, đ/Đ, ư/ơ, chữ Hy Lạp, ký tự ghép, chuỗi rỗng); lõi Rust phải ra đúng từng ca. Bộ kiểm **BD** chạy các ca đó và 11 lượt tìm thật trên bảng FTS5 (ví dụ “duong”, “Đường”, “đường” ra cùng đoạn; “dương” không ra “đường”). Đổi bất kỳ bước nào thì tăng `phien_ban_bo_phan_tich` và dựng lại chỉ mục.

**Phiên bản 2 (31/12, P-G16)** chỉ thêm bước quy cách đặt dấu ở `giu_dau`, để «Hòa» và «Hoà» là một; `bo_dau` không đổi. Bảng cặp và ca chuẩn dùng chung cho `bo_dau.py`, lõi Rust và giao diện ở `dat_dau_mau.json`. Lõi giữ luật phiên bản 1 để đọc chỉ mục cũ tới khi chỉ mục mới được công bố; kho chỉ đọc dùng mãi chỉ mục cũ.

### 12.4. Đã duyệt 03/12

- **13 quy tắc kiểm tra** theo đề xuất: tên, chủ, mức mặc định. Nội dung cụ thể viết khi làm mô-đun chủ; đổi nội dung thì tăng phiên bản.
- **Bộ công cụ:** chép đủ 4 cách viết và 13 gói từ bảng A10 trên canvas (bản đặc tả 30/11 chỉ ghi phần thêm của 6 gói). Mã gói theo canvas: `fan`, `tien`, `mys`, `rom`, `rpg`, `his`, `fanf`, `life`, `pov`, `series`, `short`, `serial`, `trans`.
- **Ba tham số mới** ở 12.2 nhận làm giá trị xuất phát; vẫn ở trạng thái `thu` cho đến khi đo trên Windows.

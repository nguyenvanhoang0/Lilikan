# Lilikan · Chia nhóm lưu trữ SQLite theo phần nền và mô-đun

- **Tạo lúc** 2026-12-02 15:39 (UTC+07:00)
- **Ảnh hưởng đến** [17 · Thiết kế lưu trữ](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §2.1 (thêm tệp nhật ký), §3 (bảng nhóm bảng còn theo 8 mô-đun cũ, thay bằng §3–4 của tài liệu này), §5.5 (lần đăng chuyển từ lõi dự án sang M9); [11](../hien-hanh/Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) §4 (bên ghi tiến độ, lần đăng, hiệu lực, mệnh đề); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §3 bảng “Một chủ sở hữu” (cùng các dòng trên); [ERD](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md) (đổi tên bảng theo §9, chủ sở hữu từng nhóm); [10](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) §1.4 (tệp nhật ký riêng); [Danh sách việc 23/11](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md) D-03, D-19, D-20 (hợp đồng chi tiết viết trên nhóm bảng ở đây).
- **Bản sửa của** Không có. Bổ sung cho [danh mục mô-đun 02/12](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun) và [đặc tả 01–02/12 §11](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#du-lieu).

**Phạm vi.** Đây là đề xuất chia nhóm bảng để chuẩn bị viết DDL. Tài liệu chốt ai sở hữu bảng nào, bảng nằm ở tệp nào, tham chiếu nào được phép, và cơ chế nào giữ dữ liệu đứng yên khi bật tắt mô-đun. Kiểu cột, chỉ mục và ràng buộc chi tiết viết ở bước DDL theo từng nhóm. Khi đề xuất được duyệt, cập nhật các tài liệu ở dòng **Ảnh hưởng đến**.

**Cập nhật 02/12 15:58.** XN-01–05 đã được tác giả chốt 02/12 (§12) và áp trong [Thiết kế SQLite](Lilikan-Thiet-ke-SQLite-2026-12-02.md). Tên bảng ở §3–4 khớp DDL trong thư mục [sqlite](sqlite/README.md); danh sách chính xác luôn là `sqlite/so_chu_so_huu.toml`.

**Nguồn đã đọc.** 09 (danh mục mô-đun, hợp đồng dùng chung, N1–N6), 10 §1, 11 §4–6, 12, 15 §2–3, §6, 17 §1–7, ERD §1–15, đặc tả 01–02/12 §5–11, các bảng F3, F6, F7, F8, F9, A10, A13, A16–A18 trên canvas.

## 1. Nguyên tắc để bật tắt không chạm dữ liệu

Bật tắt mô-đun đổi **hành vi**, không đổi **lưu trữ**. Bật tắt còn theo phạm vi (Quyển bật Timeline khi Truyện tắt, 17 §4.1), nên dữ liệu không thể chia theo trạng thái bật tắt. Các nguyên tắc dưới đây làm cho điều đó kiểm được bằng máy.

| Mã | Nguyên tắc | Kiểm bằng |
|---|---|---|
| **LT-01** | **Schema theo phiên bản app, không theo cấu hình.** Mọi bảng của mọi mô-đun có trong bản app được tạo khi cài hoặc nâng cấp, kể cả mô-đun chưa từng bật. Bật, tắt, đổi mức không chạy DDL, không chạy migration. | So `sqlite_master` trước và sau chuỗi bật tắt ngẫu nhiên: giống hệt. |
| **LT-02** | **Bật tắt chỉ ghi hai thứ.** Các dòng của một lượt ở `module_preferences`, `feature_overrides` (N6) và một sự kiện `scope.level_changed`. Không xóa, không sửa dòng nào khác. | Đếm thay đổi theo bảng sau lệnh bật tắt: chỉ hai bảng đó và `core_events`. |
| **LT-03** | **Khóa ngoại chỉ hướng về phần nền.** Mô-đun được đặt FK tới bảng nền và tới bảng của chính nó. Phần nền không có FK tới mô-đun. Giữa hai mô-đun chỉ dùng tham chiếu yếu, kể cả khi một bên ở cột **Cần** của bên kia (09, nguyên tắc 7). | Đọc `pragma foreign_key_list` của mọi bảng, đối chiếu sổ chủ sở hữu (§8). |
| **LT-04** | **Không thêm cột của mô-đun vào bảng nền.** Dữ liệu riêng của mô-đun về một đối tượng nền (Chương, Doc, hồ sơ) nằm trong bảng mở rộng của mô-đun, khóa bằng ID của đối tượng nền. | Duyệt migration: migration mô-đun chỉ được `CREATE`/`ALTER` bảng có tiền tố của mình. |
| **LT-05** | **Vòng đời đối tượng nằm ở nền.** Lưu trữ, khôi phục và dấu đã dọn của mọi loại mục ghi ở `objects` (N1). Lưu trữ không xóa dòng nào của mô-đun; mô-đun lọc theo vòng đời qua hợp đồng đọc. Không có `ON DELETE CASCADE` xuyên nhóm. | Lưu trữ rồi khôi phục một Quyển có dữ liệu mọi mô-đun: số dòng mỗi bảng không đổi. |
| **LT-06** | **Việc giữ toàn vẹn chạy cho mọi mô-đun đã cài, kể cả đang tắt.** Xóa vĩnh viễn, nhập gói, đóng gói, nâng cấp schema gọi bộ xử lý của từng mô-đun bất kể bật hay tắt. “Tắt” chỉ dừng hoạt động của tác giả và việc nền dẫn xuất (gợi ý, rà, chỉ mục). | Xóa vĩnh viễn một Chương khi Timeline tắt: không còn cảnh mồ côi trỏ tới Chương đó. |
| **LT-07** | **Sự kiện nền có con trỏ theo bên nhận.** Thay vì sửa chéo, nền ghi sự kiện bền; mỗi bên nhận giữ con trỏ. Mô-đun tắt thì con trỏ đứng; bật lại thì bắt kịp từ con trỏ hoặc đối chiếu lại toàn phần (§6). | Tắt Timeline, dời 5 Chương, bật lại: cảnh nhận đúng vị trí mới, không có việc Cần gắn lại thừa. |
| **LT-08** | **Bảng nền có mã mô-đun giữ dòng của mô-đun đang tắt.** Cần xử lý, chỉ mục tìm kiếm, sổ đối tượng, bản ghi gói lạ: dòng mang mã mô-đun đang tắt được giữ và ẩn khi đọc, không xóa (§7). | Tắt Wiki: Cần xử lý ẩn mục của Wiki; bật lại: mục hiện lại đủ. |
| **LT-09** | **Tính năng kết hợp có một chủ.** Bảng của tính năng kết hợp nằm trong mô-đun sở hữu (09 · Tính năng kết hợp), trỏ yếu tới mô-đun kia. Mô-đun kia tắt thì dữ liệu giữ nguyên, tính năng ẩn. | Tắt Wiki: `tl_mentions` giữ nguyên số dòng; bật lại hiện đủ Có mặt, Được nhắc. |
| **LT-10** | **Bộ ghi phiên thuộc nền.** Phiên, quãng và bộ đếm do N6 ghi, nên vẫn ghi khi tắt Hành trình viết. M8 chỉ sở hữu mục tiêu, cột mốc, ghim, ghi chú, việc ghi tay. | Tắt M8 một tuần rồi bật: biểu đồ có đủ phiên của tuần đó. |
| **LT-11** | **Gói mang dữ liệu của mọi mô-đun có dữ liệu.** Mô-đun đang tắt vẫn đóng gói. Gói có bản ghi của mô-đun mà bản app không biết thì giữ nguyên ở `pkg_foreign_records`, nhập lại khi app có mô-đun đó (09 · Phát triển độc lập). | Xuất từ máy bật Lịch, nhập vào máy tắt Lịch, bật Lịch: giờ cảnh còn đủ. |
| **LT-12** | **ID không đổi theo bật tắt.** Bật tắt không cấp ID mới, không gộp, không tách đối tượng. | Ca LT-01 kèm so tập ID mỗi bảng. |

## 2. Tệp lưu trữ

| Tệp | Chủ | Nội dung | Vào bản sao lưu kho | Vào gói chia sẻ | Dựng lại được |
|---|---|---|---|---|---|
| `workspace.sqlite3` | N1 giữ tệp; bảng theo §3–4 | Dữ liệu nghiệp vụ của nền và mười mô-đun; cấu hình nghiệp vụ theo phạm vi; trạng thái làm việc trên máy (`local_*`) | Có, trừ bảng `local_*` | Có theo phạm vi gói, trừ `local_*` | Không |
| Thư mục byte của kho (`blobs/`, `assets/`) | N1 | Blob nội dung nén theo `content_key`, byte ảnh theo SHA-256 (17 §5.4) | Có; ảnh gói tài nguyên có sẵn thì không (D-12) | Có theo phạm vi; ảnh gói chỉ mang ảnh đang dùng | Không |
| `index.sqlite3` | N5 | FTS5 và ánh xạ nguồn (ERD §13.1) | Không | Không | Có |
| `journal.sqlite3` · **đề xuất mới** | N6 (bộ ghi phiên), M8 (mục tiêu, cột mốc…) | Nhật ký cá nhân theo [đặc tả 02/12 §9](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#nhat-ky) | Có, thành tệp riêng, mặc định bật, tắt được | Không bao giờ | Không |
| `usage.sqlite3` | N6 | Thống kê dùng chức năng, đồng ý gửi, hàng gửi (đặc tả 02/12 §10–11) | Không | Không | Không (đếm lại từ 0) |
| `diagnostics.sqlite3` | N6 | Chẩn đoán kỹ thuật (17 §6.4, 14 ngày, 32 MiB) | Không | Không | Không cần |
| Thư mục tài nguyên bản đồ đã cài | N2 | Gói có sẵn và gói tải về (D-12) | Không | Chỉ ảnh đang dùng | Tải lại |

**Vì sao tách `journal.sqlite3`.** Đặc tả 02/12 chốt nhật ký vào bản sao lưu “dưới dạng tệp riêng”, tắt được, và không bao giờ đi vào gói chia sẻ. Để nhật ký ở tệp riêng thì ba điều đó thành việc chép hoặc không chép một tệp, không cần lọc bảng. Nhật ký chỉ trỏ yếu tới Doc, Truyện (ERD §11 đã dùng ID yếu), nên không mất khóa ngoại nào. Ghi phiên cũng không còn tranh hàng ghi với bản văn. Đây là thay đổi so với 17 §2.1 (bảng cục bộ trong `workspace.sqlite3`), cần duyệt ở §12.

## 3. Nhóm bảng phần nền

Phần nền luôn bật. Bảng nền dùng tên theo ERD, không tiền tố; sổ chủ sở hữu (§8) ghi chủ của từng bảng. Ký hiệu: **(mới)** là bảng chưa có tên trong ERD; tên là đề xuất.

### N1 · Kho và dữ liệu

| Bảng | Khóa chính | Vai trò |
|---|---|---|
| `vault_info` | khóa đơn | Mã kho, phiên bản định dạng, đường dẫn thư mục kho; dùng cho chuyển kho, nối lại thư mục bị dời, mở kho khác không trộn ID (KHO-03–05) **(mới)** |
| `schema_migrations` | `(owner, seq)` | Migration đã chạy: chủ (`nen`, `m01_idea`…), số thứ tự, tên, checksum, mốc chạy **(mới)** |
| `objects` | `object_id` | Đầu mút liên mô-đun và **vòng đời**: loại, phần sở hữu, phạm vi, trạng thái `active / archived / purged_stub`, lượt lưu trữ đang giữ. Chỉ đăng ký đối tượng cần được trỏ tới theo nhiều loại (17 §2.2) |
| `archive_ops`, `archive_op_items` | `op_id`; `(op_id, object_id)` | Một lượt lưu trữ, khôi phục hoặc xóa vĩnh viễn và các mục đi cùng (Quyển kèm Chương, Chương kèm cảnh), để khôi phục đúng nhóm (F7, KHO-06) **(mới)** |
| `core_events` | `seq` tăng dần | Sự kiện nền đã ghi bền (§6) **(mới)** |
| `event_consumers` | `consumer_key` | Con trỏ của từng bên nhận: `last_seq`, trạng thái `running / paused / rebuild_needed` **(mới)** |
| `provenance` | theo ERD §2.1 | Dấu nguồn của sao chép, dời, nhập |
| `op_jobs`, `op_attempts`, `op_item_results` | theo ERD §12 | Việc nền, lần thử, kết quả từng mục |
| `backup_publications`, `scope_heads` | theo ERD §12 | Mốc sao lưu đã công bố, đầu phạm vi |
| `asset_objects` | `hash` | Byte ảnh theo hash: số byte, MIME, trạng thái dọn (17 §5.4). Danh mục Ảnh thuộc N2 |
| `import_receipts` | `receipt_id` | Biên nhận nhập gói, nhập tệp .docx, .md (KHO-07) **(mới)** |
| `pkg_foreign_records` | `(package_id, module_code, record_key)` | Bản ghi trong gói của mô-đun bản app chưa biết; giữ nguyên để nhập lại (LT-11) **(mới)** |
| `chapter_notes` | `note_id` | Ghi chú tại Chương: gửi đọc thử và góp ý là cách gọi khác của mục này, tác giả thêm thủ công (XN-02, chốt 02/12) **(mới)** |

### N2 · Thư viện và cấu trúc

| Bảng | Khóa chính | Vai trò |
|---|---|---|
| `scopes`, `stories`, `contexts`, `volumes`, `chapters` | theo ERD §1 | Phạm vi, Truyện, ngữ cảnh (dòng nhánh, nhận diện), Quyển, Chương. Chi tiết nhánh ở N4 |
| `chapter_placements`, `doc_placements`, `chapter_docs` | theo ERD §1, §2.1 | Vị trí Chương, vị trí Doc, Doc cấu thành Chương (17 §2.3) |
| `scope_shared_refs` | theo ERD §2.1 | Phạm vi dùng mục Dùng chung |
| `structure_ops`, `structure_op_items` | `op_id`; `(op_id, item_no)` | Lịch sử lệnh dời, gom, đánh số; hoàn tác theo nhóm (17 §5.5, ERD §2.3) **(mới)** |
| `chapter_kinds` | `(story_id, kind_id)` | Loại Chương, `counts_in_order`, cách đánh số (đặc tả 02/12 §3.3) **(mới)** |
| `chapter_status_labels` | `(scope_id, label_id)` | Nhãn trạng thái Chương; đổi tên giữ ID (F8 §5) **(mới)** |
| `work_progress` | theo ERD §10 | Nhãn đã gán theo Chương, nhánh, ngôn ngữ, mốc. Ở nền nên chọn được khi tắt M9 (17 §4.2) |
| `asset_items`, `asset_versions`, `asset_uses` | `asset_id`; `(asset_id, ver)`; `use_id` | Mục Ảnh mã cố định → phiên bản → byte; chỗ dùng có loại (bìa, chân dung, bản đồ nơi chốn…) và chú thích (D-12). Thay cho `assets` ở ERD §4 **(mới)** |
| `asset_packs`, `asset_pack_items` | `pack_id`; `(pack_id, item_key)` | Gói tài nguyên bản đồ: nguồn, phiên bản, có sẵn hay tự tạo; quyết định có sao lưu (D-12) **(mới)** |
| `review_queue` | `item_id` | **Cần xử lý**: mã phần nguồn, loại việc, đích (tham chiếu yếu), căn cứ, trạng thái. Mô-đun gửi việc qua lệnh của N2 (§7) **(mới)** |

### N3 · Soạn thảo

| Bảng | Khóa chính | Vai trò |
|---|---|---|
| `docs` | `doc_id` | Doc: ngôn ngữ BCP 47, quy tắc đếm, bộ định dạng đang dùng (17 §5.1) |
| `text_anchors`, `anchor_revisions` | theo ERD §5 | Neo văn bản và lần gắn theo revision; mọi mô-đun neo vào đây |
| `relation_evidence` | theo ERD §5 | Căn cứ trong bản văn cho một quan hệ hoặc dữ kiện; đích là tham chiếu yếu |
| `doc_notes` | `note_id` | Ghi chú gắn đoạn (ED, F8 xóa Chương mang ghi chú theo) **(mới)** |
| `format_role_sets`, `format_role_rules` | `set_id`; `(set_id, rule_no)` | Bộ định dạng vai trò (A14) **(mới)** |
| `local_resume_points`, `local_panes`, `local_pane_history` | theo ERD §11.1 | Viết tiếp, khung, lịch sử khung; theo máy |
| `local_rescue_buffers` | `(workspace_key, pane_id)` | Bản cứu phần đệm sau ngắt (17 §5.2) **(mới)** |

### N4 · Phiên bản và nhánh

| Bảng | Khóa chính | Vai trò |
|---|---|---|
| `doc_versions`, `doc_revisions`, `content_blobs` | theo ERD §3.1 | Phiên bản, revision bất biến, blob nội dung |
| `content_assets` | theo ERD §4 | Tập ảnh xuất hiện trong mỗi blob |
| `doc_checkpoints`, `doc_pins` | theo ERD §3.1; `(revision_id, reason)` | Mốc phiên, mốc ghim kèm lý do giữ (17 §5.3) |
| `doc_version_tips`, `doc_heads` | theo ERD §3.2 | Tip theo ngữ cảnh; đầu gồm bản chính, cờ **tự động** (Q-06) và mốc đang viết |
| `branch_meta` | `context_id` | Nhánh: loại (nhánh, tuyến), chính thống hay giả định (Q-03), điểm rẽ (ngữ cảnh, revision) **(mới)** |
| `route_nodes`, `route_edges`, `route_flags` | theo tuyến | Tuyến có lựa chọn, cờ, điều kiện (A13 Dạng 2) **(mới)** |

### N5 · Tìm kiếm

| Bảng | Tệp | Vai trò |
|---|---|---|
| `search_sources`, `search_postings` | `index.sqlite3` | Theo ERD §13.1. `source_kind` mang mã phần nguồn để ẩn kết quả của mô-đun đang tắt (§7) |
| `search_meta` | `index.sqlite3` | Thế hệ chỉ mục, phiên bản bộ phân tích **(mới)** |

`projection_pending` ở ERD §13.1 được thay bằng con trỏ `search` trong `event_consumers` (§6).

### N6 · Khung và cấu hình

| Bảng | Tệp | Vai trò |
|---|---|---|
| `module_preferences`, `feature_overrides` | workspace | Mức mô-đun, tính năng theo đích cấu hình (ERD §2.2). Nơi duy nhất bật tắt ghi vào (LT-02) |
| `story_received_defaults` | workspace | Bộ mặc định Truyện đã nhận lúc tạo (ERD §2.2) **(tên mới)** |
| `policy_rules`, `policy_exceptions` | workspace | Mức kiểm tra và ngoại lệ có căn cứ (ERD §2.2) **(tên mới)** |
| `kit_applies` | workspace | Bộ công cụ đã áp theo phạm vi, để xem trước và hoàn tác một lượt (A10, CFG-21) **(mới)** |
| `user_kits` | workspace | “Bộ của tôi” ở phạm vi Thư viện (A10) **(mới)** |
| `local_settings`, `local_keybindings` | workspace | Thiết lập máy, phím tắt; theo máy **(mới)** |
| `act_sessions`, `act_spans`, `act_counts`, `act_daily_totals` | journal | Bộ ghi phiên (đổi tên từ `local_activity_*`, `local_writing_counts`, `local_daily_totals`; §9). `act_daily_totals` có `hour_hist` 24 ô |
| `usage_feature_daily`, `usage_feature_totals`, `telemetry_state`, `telemetry_outbox` | usage | Theo đặc tả 02/12 §11 |
| `diag_runs`, `diag_samples` | diagnostics | Theo ERD §13.2 |

## 4. Nhóm bảng mô-đun

Mỗi mô-đun một tiền tố; mọi bảng của mô-đun bắt đầu bằng tiền tố đó. **Trỏ yếu tới** là các mô-đun được tham chiếu bằng ID không ràng buộc. FK tới bảng nền ghi ở cột cuối.

| Mô-đun | Tiền tố | Bảng | Trỏ yếu tới | FK tới nền |
|---|---|---|---|---|
| **M1 Ý tưởng** | `idea` | `ideas`, `idea_tags`, `idea_tag_links`, `idea_uses`, `idea_use_milestones`, `idea_placements` (vị trí theo Quyển) | M4 (gieo, thu hoạch theo cảnh) | `objects`, `contexts`, `volumes`, `docs`, `text_anchors` |
| **M2 Wiki** | `wiki` | `wiki_profiles`, `wiki_profile_types` (nhãn), `wiki_sections`, `wiki_attributes`, `wiki_names` (bí danh), `wiki_tags`, `wiki_tag_links`, `wiki_sources`, `wiki_citations`, `wiki_text_links` (liên kết trong bản văn đã xác nhận), `wiki_suggestion_marks` (gợi ý đã bỏ qua), `wiki_chapter_reviews` (Duyệt Wiki sau Chương), `wiki_merges`, `wiki_redirects`, `wiki_adoptions`, `wiki_placements` | M1 (tiếp nhận ý tưởng, WIKI-05) | `objects`, `scopes`, `contexts`, `volumes`, `chapters`, `text_anchors`, `relation_evidence` |
| **M3 Quan hệ và thế giới** | `rel` | `rel_types`, `rel_relations` (hai nửa, thái độ từng nửa), `rel_spans` (khoảng hiệu lực theo Chương, cảnh hoặc lịch), `rel_rank_systems`, `rel_ranks`, `rel_rank_links` (luật nối hệ), `rel_rank_holdings` (bậc theo mốc), `rel_skill_trees`, `rel_skill_nodes`, `rel_skill_prereqs`, `rel_skill_learned`, `rel_adjacency` (giáp ranh), `rel_route_costs` (đường đi), `rel_goals`, `rel_commitments`, `rel_inference_marks` (quyết định với phần suy ra; luật suy ra nằm trong app) | M2 (hai đầu là hồ sơ), M5 (khoảng theo lịch), M4 (khoảng theo cảnh) | `objects`, `contexts`, `chapters`, `relation_evidence` |
| **M4 Timeline** | `tl` | `tl_timelines`, `tl_scenes`, `tl_scene_parts`, `tl_scene_types`, `tl_arcs`, `tl_arc_members`, `tl_lanes` (làn góc nhìn), `tl_mentions` (có mặt, được nhắc, POV; TL-04), `tl_anchor_issues` (Cần gắn lại) | M2 (`tl_mentions`) | `objects`, `contexts`, `volumes`, `chapters`, `docs`, `text_anchors` |
| **M5 Lịch và thời gian thế giới** | `cal` | `cal_story_origins`, `cal_calendars` (“1”, quy đổi, neo), `cal_levels`, `cal_namings`, `cal_counters`, `cal_regions` (khu vực dùng lịch), `cal_scene_times` (giờ đầu, cuối cảnh), `cal_world_lines`, `cal_world_points`, `cal_events`, `cal_event_placements`, `cal_event_constraints`, `cal_event_participants`, `cal_tellings` (sự kiện được kể ở cảnh), `cal_recurring` (sự kiện lặp), `cal_special_zones` (thời gian chạy khác, A17), `cal_travels` (du hành, lặp, tầng thực tại) | M4 (cảnh), M2 (người tham gia, sự kiện lặp từ hồ sơ), M3 (khu vực là nơi chốn) | `objects`, `contexts`, `chapters` |
| **M6 Mệnh đề** | `prop` | `prop_propositions`, `prop_participants`, `prop_turns` (lượt theo cảnh, hoặc theo Chương khi Timeline tắt), `prop_answers` (có phiên bản đáp án), `prop_endpoints`, `prop_turn_templates`, `prop_pins` | M2 (người tham gia), M4 (cảnh của lượt) | `objects`, `contexts`, `chapters`, `relation_evidence` |
| **M7 Dữ kiện theo mốc** | `moc` | `moc_fact_states` (trạng thái hồ sơ theo mốc), `moc_relation_states` (quan hệ tại mốc), `moc_claims` (bản chất, sự thật), `moc_knowledge` (người biết, tin sai, giả vờ), `moc_reveals` (mốc tiết lộ), `moc_trials`, `moc_trial_effects` (mốc đang thử) | M2, M4 (cần), M5 (mốc thế giới), M3 (lớp quan hệ), M6 (lớp người biết) | `objects`, `contexts`, `chapters`, `text_anchors`, `relation_evidence` |
| **M8 Hành trình viết** | `journey` | `journey_goals`, `journey_goal_periods`, `journey_milestones`, `journey_pins`, `journey_session_notes`, `journey_manual_entries`, `journey_prefs` · trong `journal.sqlite3` | M9 (đọc lần đăng) | `act_sessions` (cùng tệp) |
| **M9 Tiến độ và đăng kỳ** | `pub` | `pub_targets`, `pub_readiness` (đích của Sẵn sàng đăng), `pub_records`, `pub_record_revisions`, `pub_editions`, `pub_schedule` | — | `chapters`, `contexts`, `doc_revisions` |
| **M10 Đối chiếu bản dịch** | `tr` | `tr_sources` (quan hệ nguồn–dịch), `tr_alignment_groups`, `tr_alignment_members`, `tr_reviews` (cặp mốc đã rà), `tr_context_packages`, `tr_context_items` (gói ngữ cảnh), `tr_terms` (tên, thuật ngữ đa ngôn ngữ) | M2 (`tr_terms`), M7 (giới hạn tiết lộ của gói) | `docs`, `doc_revisions`, `chapters`, `contexts`, `text_anchors` |

**Hợp đồng chi tiết còn viết.** D-19 (lịch) viết trên nhóm `cal`, D-20 (quan hệ, cấp bậc) trên nhóm `rel`, D-03 (lượt, đáp án mệnh đề) trên nhóm `prop`. Tên bảng trong ba nhóm này là khung để viết hợp đồng, có thể tách hoặc gộp khi viết DDL miễn giữ tiền tố và LT-03.

### Khi tắt mô-đun

| Mô-đun | Khi tắt | Khi bật lại |
|---|---|---|
| M1 | Ý tưởng, lượt dùng giữ nguyên; liên kết đã ghi mở đọc được | Bắt kịp sự kiện Doc đã lưu, đối tượng lưu trữ để cập nhật trạng thái lượt dùng |
| M2 | Hồ sơ giữ nguyên; M3, M6, M7 tắt theo; `wiki_text_links` vẫn mở được hồ sơ ở chế độ đọc | Bắt kịp Doc đã lưu để rà liên kết trong bản văn; gợi ý chạy lại theo thay đổi mới |
| M3 | Quan hệ, cấp bậc giữ; hồ sơ không hiện mục Quan hệ | Bắt kịp lưu trữ, xóa hồ sơ đã xảy ra trong lúc tắt |
| M4 | Cảnh, Arc giữ; M5, M7 tắt theo; neo cảnh vẫn được N3 dời theo bản văn | Bắt kịp `structure.moved`, `doc.saved` để cập nhật phần cảnh; neo mơ hồ vào `tl_anchor_issues` |
| M5 | Giờ cảnh, lịch giữ; trục thế giới ẩn | Bắt kịp cảnh mới, cảnh đã lưu trữ |
| M6 | Mệnh đề giữ; cột công cụ không còn mục Mệnh đề | Bắt kịp cảnh bị xóa để làm nổi lượt mất cảnh (F8) |
| M7 | Bản ghi theo mốc giữ; hồ sơ mở bản tổng quan | Bắt kịp dời Chương, đổi bản chính; neo lệch vào Cần gắn lại |
| M8 | Mục tiêu, cột mốc giữ; **bộ ghi phiên N6 vẫn ghi** (LT-10) | Không cần bắt kịp: đọc thẳng `act_*` |
| M9 | Lần đăng giữ; nhãn trạng thái Chương vẫn chọn được (N2) | Không cần bắt kịp |
| M10 | Quan hệ nguồn–dịch, lượt rà giữ; hai Doc vẫn là Doc riêng mở được | Bắt kịp `doc.saved` để đánh dấu cặp mốc cần rà lại |

## 5. Tham chiếu giữa các nhóm

| Từ \ Tới | Bảng nền cùng phần | Bảng nền phần khác | Bảng mô-đun cùng mô-đun | Bảng mô-đun khác |
|---|---|---|---|---|
| **Bảng nền** | FK | FK theo thứ tự dựng (dưới) | — | **Cấm** |
| **Bảng mô-đun** | FK | FK | FK | Chỉ tham chiếu yếu |

**Thứ tự dựng phần nền.** N1 (`vault_info`, `schema_migrations`, `objects`, sự kiện, việc nền) → N2 (`scopes`, `stories`, `contexts`, `volumes`, `chapters`, nhãn, loại Chương) → N3 (`docs`, neo, căn cứ, ghi chú) → N4 (phiên bản, revision, đầu, nhánh) → N2 phần sau (`doc_placements`, `chapter_docs`, Ảnh, Cần xử lý, lịch sử cấu trúc) → N6 → N5. Phần nền chạy một dãy migration chung theo thứ tự này (§8), nên FK giữa các phần nền không tạo vòng khi dựng.

**Tham chiếu yếu** gồm `target_id` (UUID BLOB 16 byte) và `target_kind` (mã loại trong danh mục app). Khi đọc, bên trỏ hỏi `objects` để biết đích hiện diện, đang lưu trữ, đã dọn hay không có trong kho (gói chọn phần). Không dùng tham chiếu yếu cho đích bắt buộc phải mở được theo hợp đồng nếu đích đó là bảng nền: khi đó dùng FK (ERD · Cách đọc).

## 6. Sự kiện nền và bắt kịp

| Phần | Quy tắc |
|---|---|
| **Ghi** | Nền ghi sự kiện vào `core_events` trong cùng giao dịch với thay đổi gây ra nó. Chỉ ghi sự kiện nền; mô-đun không ghi sự kiện cho mô-đun khác. |
| **Danh mục tối thiểu** | `doc.saved`, `doc.main_changed`, `structure.moved` (dời, gom, đổi thứ tự, đánh số lại), `object.archived`, `object.restored`, `object.purged`, `scope.level_changed`, `asset.replaced`, `import.completed`. Mỗi mô-đun khai báo sự kiện mình nhận. |
| **Nhận** | Mỗi bên nhận (mô-đun, Tìm kiếm, bộ sao lưu) có một dòng `event_consumers`. Xử lý theo lô, ghi kết quả và `last_seq` trong cùng giao dịch. |
| **Khi tắt** | Con trỏ chuyển `paused`, không xử lý. Mô-đun tắt ở một Quyển nhưng bật ở Quyển khác vẫn chạy; khi xử lý thì bỏ qua sự kiện thuộc phạm vi đang tắt và ghi phạm vi đó vào danh sách cần đối chiếu khi bật. |
| **Khi bật lại** | Đọc từ `last_seq`. Nếu sự kiện cũ đã bị cắt, chuyển `rebuild_needed` và chạy **đối chiếu toàn phần**: mô-đun quét dữ liệu của mình so với trạng thái nền hiện tại. Mỗi mô-đun bắt buộc có bộ đối chiếu này. |
| **Giữ sự kiện** | Đề xuất giữ 90 ngày, hoặc lâu hơn đến khi mọi bên nhận đang chạy đã qua. Bên nhận đang tắt **không** chặn việc cắt, để kho không phình khi một mô-đun tắt lâu. |
| **Xóa vĩnh viễn** | Không đi qua hàng sự kiện. N1 gọi trực tiếp bộ dọn của mọi mô-đun đã cài trong cùng giao dịch, kể cả mô-đun đang tắt (LT-06). `purge` nhận danh sách bộ dọn như `restore` nhận bộ kiểm; một bộ dọn lỗi thì hoàn tác cả lượt (quyết định 05/12). |
| **Hoàn tất đối chiếu** (05/12) | N1 có API hoàn tất đối chiếu: đọc `seq` lớn nhất trong cùng giao dịch đọc mà bên nhận dùng để quét, đặt `last_seq` bằng giá trị đó và chuyển về chạy. Sự kiện phát sinh trong lúc quét được đọc lại, nên bên nhận phải xử lý lặp được. Bên nhận mới bắt đầu từ `seq` hiện tại sau lần dựng đầu, không phát lại từ 0. |
| **Lưu trữ theo lượt** (05/12) | N2 quyết định danh sách mục của lượt. N1 bỏ qua mục đã lưu trữ riêng thay vì từ chối cả lượt; khôi phục chỉ trả các mục lưu trữ trong cùng lượt. Một sự kiện mỗi lượt với `op_id` và danh sách UUID; thêm trường khi có bên nhận cần. Quyển rỗng xóa ngay đi thẳng đường xóa vĩnh viễn (`purged_stub`), vì DDL cấm xóa dòng `objects`. |

## 7. Bảng nền mang mã mô-đun

| Bảng | Khi mô-đun nguồn tắt | Khi mô-đun nguồn bật lại |
|---|---|---|
| `objects` | Dòng giữ; Lưu trữ vẫn liệt kê mục của mô-đun đó, ghi “mô-đun đang tắt”; khôi phục được (chỉ đổi vòng đời) | Mô-đun bắt kịp `object.restored` |
| `review_queue` | Việc của mô-đun ẩn khỏi Cần xử lý, không xóa, không tự đóng | Hiện lại; việc đã lỗi thời do thay đổi trong lúc tắt được mô-đun đóng khi bắt kịp |
| `search_sources` | Kết quả có `source_kind` của mô-đun bị lọc khi tra; dừng cập nhật nguồn đó | Con trỏ `search` bắt kịp nguồn của mô-đun |
| `pkg_foreign_records` | Không liên quan bật tắt; chỉ giữ bản ghi của mô-đun bản app chưa có | Nhập khi bản app có mô-đun |
| `module_preferences`, `feature_overrides` | Là nơi ghi trạng thái tắt | — |

## 8. Migration, sổ chủ sở hữu và gói

| Phần | Quy tắc |
|---|---|
| **Dãy migration** | Một dãy `nen` cho phần nền, chạy trước. Mỗi mô-đun một dãy (`m01_idea`, `m02_wiki`, `m03_rel`, `m04_tl`, `m05_cal`, `m06_prop`, `m07_moc`, `m08_journey`, `m09_pub`, `m10_tr`), chạy sau `nen`, thứ tự giữa các mô-đun không quan trọng vì không có FK chéo. `schema_migrations` ghi `(owner, seq)`. |
| **Giới hạn của migration mô-đun** | Chỉ tạo hoặc sửa bảng có tiền tố của mình; chỉ đặt FK tới bảng của mình và bảng nền; không sửa dữ liệu của bên khác. Cần thêm gì ở nền thì làm migration `nen` riêng, qua người giữ phần nền. |
| **Sổ chủ sở hữu** | Một tệp trong mã (đề xuất `storage/owners.toml`) liệt kê mọi bảng, tệp chứa, chủ, tiền tố, có đóng gói không, có sao lưu không. Bộ kiểm tự động đọc sổ này để kiểm LT-01, LT-03, LT-04. |
| **Gói** | Mỗi phần và mỗi mô-đun một bộ ghi, đọc gói có phiên bản codec riêng; bản ghi đặt theo `nen/<bảng>.jsonl`, `<mô-đun>/<bảng>.jsonl` trong thư mục gói (17 §7.2). `journal.sqlite3` đi thành tệp riêng trong bản sao lưu kho. |
| **Nâng cấp** | Theo 17 §3, §7.4: ghi phiên bản đích sau khi kiểm FK, bất biến và mở được mốc bắt buộc; giữ điểm quay lui khi đổi định dạng. |

## 9. Đổi tên so với ERD

Chưa có DDL nên đổi tên bây giờ là rẻ nhất. Bảng đổi chủ sau ngày 02/12 nhận tiền tố của chủ mới để sổ chủ sở hữu và bộ kiểm tự động đọc được.

| ERD | Đề xuất | Lý do |
|---|---|---|
| `wiki_relations` | `rel_relations` | Quan hệ thuộc M3 |
| `wiki_relation_intervals` | `moc_relation_states`; khoảng theo lịch là `rel_spans` | Quan hệ tại mốc thuộc M7; khoảng hiệu lực theo lịch là tính năng kết hợp của M3 |
| `wiki_fact_intervals` | `moc_fact_states` | Thuộc M7 |
| `wiki_claims`, `wiki_knowledge`, `wiki_reveals` | `moc_claims`, `moc_knowledge`, `moc_reveals` | Thuộc M7. Mệnh đề (câu hỏi, lượt, đáp án) là nhóm `prop` riêng của M6 |
| `timelines`, `scenes`, `scene_parts`, `arcs`, `arc_members`, `timeline_mentions`, `timeline_anchor_issues` | `tl_timelines`, `tl_scenes`, `tl_scene_parts`, `tl_arcs`, `tl_arc_members`, `tl_mentions`, `tl_anchor_issues` | Tiền tố M4 |
| `events`, `world_points`, `event_placements`, `event_participants`, `tellings` | `cal_events`, `cal_world_points`, `cal_event_placements`, `cal_event_participants`, `cal_tellings` | Sự kiện và thời gian thế giới thuộc M5 |
| `translation_sources`, `alignment_groups`, `alignment_members`, `translation_reviews` | `tr_sources`, `tr_alignment_groups`, `tr_alignment_members`, `tr_reviews` | Tiền tố M10 |
| `publication_targets`, `publication_records`, `publication_record_revisions` | `pub_targets`, `pub_records`, `pub_record_revisions` | Lần đăng thuộc M9 (09), không còn ở lõi dự án như 17 §5.5 |
| `local_activity_sessions`, `local_activity_spans`, `local_writing_counts`, `local_daily_totals` | `act_sessions`, `act_spans`, `act_counts`, `act_daily_totals` | Bộ ghi phiên thuộc N6, nằm ở `journal.sqlite3` |
| `local_goals`, `local_goal_periods`, `local_milestones`, `local_pins`, `local_session_notes`, `local_manual_entries`, `local_journal_prefs` | `journey_goals`, `journey_goal_periods`, `journey_milestones`, `journey_pins`, `journey_session_notes`, `journey_manual_entries`, `journey_prefs` | Thuộc M8 |
| `assets` | `asset_items`, `asset_versions`, `asset_uses` | Mục Ảnh có phiên bản và chỗ dùng có loại (D-12) |
| `projection_pending` | con trỏ `search` trong `event_consumers` | Dùng chung cơ chế §6 |

## 10. Ca kiểm bật tắt

Các ca chạy tự động trên kho mẫu có dữ liệu ở mọi mô-đun (bộ dữ liệu mẫu ở 15 §5). Mỗi mô-đun còn có ba bộ thử của 09 (chạy một mình, phụ thuộc tắt, kết hợp).

| Mã | Ca | Đạt khi |
|---|---|---|
| **KT-01** | Chạy 500 lệnh bật, tắt, đổi mức ngẫu nhiên ở Thư viện, Truyện, Quyển | `sqlite_master` không đổi; tập ID và số dòng mọi bảng trừ `module_preferences`, `feature_overrides`, `core_events` không đổi |
| **KT-02** | Tắt Timeline; dời, gom, đánh số lại Chương; bật lại | Phần cảnh nằm đúng Chương mới; không có `tl_anchor_issues` thừa |
| **KT-03** | Tắt Wiki; lưu trữ rồi xóa vĩnh viễn một hồ sơ đang có quan hệ, mệnh đề, bản ghi theo mốc; bật lại | Không còn tham chiếu yếu trỏ tới hồ sơ đã dọn ngoài dấu `purged_stub`; Cần xử lý có việc đúng cho từng mô-đun |
| **KT-04** | Tắt M8 một tuần viết đều; bật lại | Biểu đồ và mục tiêu có đủ phiên của tuần đó |
| **KT-05** | Xuất gói khi Lịch bật, nhập vào kho đang tắt Lịch, bật Lịch | Giờ cảnh, lịch đủ; không có bản ghi nằm lại `pkg_foreign_records` |
| **KT-06** | Nhập gói có mô-đun bản app chưa biết | Bản ghi vào `pkg_foreign_records`; phần còn lại nhập bình thường |
| **KT-07** | Tắt mô-đun lâu hơn hạn giữ sự kiện rồi bật | Con trỏ chuyển `rebuild_needed`, đối chiếu toàn phần cho kết quả giống ca bắt kịp từng sự kiện |
| **KT-08** | Quyển bật Timeline, Truyện tắt | Cảnh ở Quyển đó cập nhật; cảnh ở phạm vi tắt được đối chiếu khi bật cấp Truyện |
| **KT-09** | Bộ kiểm sổ chủ sở hữu | Mọi bảng có trong sổ; không FK nào từ nền tới mô-đun hoặc giữa hai mô-đun; migration mô-đun chỉ chạm tiền tố của mình |

## 11. Thứ tự dựng và chia việc

| Bước | Việc | Ai làm | Phụ thuộc |
|---|---|---|---|
| **S0** | Khung lưu trữ: mở kết nối (WAL, `synchronous=FULL`, FK bật), hàng ghi tuần tự, chạy dãy migration theo chủ, sổ chủ sở hữu, bộ kiểm KT-01 và KT-09 rỗng | Người giữ phần nền (làn A) | — |
| **S1** | N1: `vault_info`, `objects`, Lưu trữ, sự kiện và con trỏ, việc nền, kho byte | Làn A | S0 |
| **S2** | N2, N3, N4 theo thứ tự §5: cấu trúc, Doc, neo, phiên bản, đầu, nhánh; vòng ghi bản văn | Làn A (lõi), làn B đọc hợp đồng mở và ghi Doc | S1 |
| **S3** | N6: cấu hình theo phạm vi, `journal.sqlite3` với bộ ghi phiên, `usage.sqlite3`; N5: `index.sqlite3` và con trỏ `search` | Làn A, làn C (cấu hình, khung) | S2 |
| **S4** | Hợp đồng đọc có phiên bản và bản giả: Wiki (hồ sơ, bí danh), Timeline (cảnh, thứ tự kể), Lịch (mốc thế giới) | Người giữ từng mô-đun | S2 |
| **S5** | Mỗi mô-đun một dãy migration, bộ ghi đọc gói, bộ dọn, bộ đối chiếu toàn phần, ba bộ thử; chạy song song vì không có FK chéo | Làn D và các làn khác theo mô-đun được giao | S1–S3; mô-đun có cột Cần dùng bản giả ở S4 |

Phiếu việc mỗi nhóm bảng ghi đủ các mục 17 §3 đòi hỏi: khóa, kiểu, đơn vị, quy tắc `NULL`, mặc định, giá trị hợp lệ, phạm vi đọc, điều kiện giữ, xóa, và bản ghi được đóng gói. Thêm hai mục của tài liệu này: **sự kiện nhận** và **hành vi khi tắt, khi bật lại** (§4).

## 12. Đã xác nhận 02/12

| Mã | Câu hỏi | Đề xuất |
|---|---|---|
| **XN-01** | Nhật ký cá nhân ở `journal.sqlite3` riêng thay vì bảng cục bộ trong `workspace.sqlite3` (17 §2.1)? | Tách (§2) · **chốt 02/12** |
| **XN-02** | Gửi đọc thử, góp ý thuộc phần nào? | **Chốt 02/12:** N1; là ghi chú tại Chương do tác giả thêm thủ công (`chapter_notes`), không có hệ gói gửi riêng |
| **XN-03** | Đổi tên bảng theo §9 trước khi viết DDL? | Đổi, cập nhật ERD cùng lúc · **chốt 02/12** |
| **XN-04** | Giữ sự kiện nền 90 ngày, bên nhận đang tắt không chặn cắt? | Đồng ý; quá hạn thì đối chiếu toàn phần · **chốt 02/12**. Cách hoàn tất đối chiếu ở §6 · **chốt 05/12** |
| **XN-05** | Bảng nền giữ tên không tiền tố theo ERD, chủ ghi ở sổ chủ sở hữu? | Giữ; chỉ bảng mô-đun bắt buộc tiền tố · **chốt 02/12** |

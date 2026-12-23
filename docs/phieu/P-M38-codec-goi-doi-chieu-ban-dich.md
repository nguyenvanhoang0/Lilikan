# P-M38 · Liên kết bản dịch đi qua sao lưu và phục hồi: codec gói của M10

- **Tạo lúc** 2026-12-19 14:20 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói có liên kết bản dịch, lệnh Đối chiếu bản dịch ([P-B45](P-B45-lenh-tauri-doi-chieu-ban-dich.md), chờ phiếu này), [P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md).
- **Bản sửa của** Không có. TL kiểm 19/12: `tr_sources` (P-M25 đã gộp) không có trong phần lõi của gói và M10 chưa có codec. Vì `tr_sources` không tạo dòng `objects` riêng nên `verify_module_objects` không bắt được: sao lưu báo thành công, phục hồi mất liên kết bản dịch mà không báo. Chủ dự án đồng ý 19/12 14:14. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo báo cáo định kì 23:30–07:30 (#409), chủ dự án đồng ý 08:15. Sửa 20/12 theo mô phỏng [#438](https://github.com/nguyenvanhoang0/Lilikan/pull/438), chủ dự án đồng ý 08:46 (mục Chốt 20/12; nhập lại chuyển sang P-A45).

- **Làn** D · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A40](P-A40-loi-thieu-codec-co-ly-do.md) gộp 20/12 #463, [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) gộp 20/12 #453, [P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md) đã gộp); **Mở khóa** P-B45

## Mục lục đọc

**8 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M38`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 534 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–125 | 25–125 | 519 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 186–208 | 186–208 | 52 |
| 4 | `docs/phat-trien/sqlite/workspace/m10_tr/0001_khoi_tao.sql` | dòng 1–22 | 1–22 | 184 |
| 5 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 1–165 | 1–165 | 666 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 280–305 | 280–305 | 115 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 75–90 | 75–90 | 57 |
| 8 | `crates/lilikan-core/src/modules/m10_tr/types.rs` | dòng 1–30 | 1–30 | 96 |

## Mục tiêu

Truyện A có Chương 1 bản tiếng Việt (VI v1, v2) và bản tiếng Anh (EN v1, v2); EN v2 gắn nguồn VI v1, EN v1 gắn nguồn ngoài «Bản dịch nhóm X». Sao lưu Truyện A rồi phục hồi vào kho mới: `list_sources` trả đúng hai liên kết, cùng ID, `confirmed_utc_ms`, trạng thái `needs_review` của EN v2 như ở kho gốc. Hiện liên kết mất sau phục hồi mà sao lưu vẫn báo thành công.

## Bất biến

1. M10 cung cấp `PackageCodec` và `RestoreCodec` tên `m10_tr`, phiên bản codec 1, theo khuôn P-M34. Mỗi bản ghi là một dòng `tr_sources` tự đủ, có `"id"` (= `source_binding_id`) và `"kind"`; nạp theo nhóm sau P-A42; `load` tự xếp phụ thuộc trong nhóm.
2. Chụp mọi dòng `tr_sources` (cả `active = 0`, giữ lịch sử đổi nguồn) mà Doc dịch thuộc phạm vi gói, trong giao dịch đọc của lượt chụp. Nguồn nội bộ luôn cùng ngữ cảnh với bản dịch (`set_source` kiểm, P-M25); Doc nguồn ngoài phạm vi gói (gói chỉ chọn Doc dịch): đưa Doc đó vào `ModuleRecords.document_ids` để revision nguồn đi theo gói; nguồn ngoài (`external_source_ref`) chép nguyên JSON.
3. Nạp trong giao dịch dựng kho hoặc nhập của N1, giữ ID và thời điểm, không tự commit, kể cả khi `lang.pair` tắt. `load` kiểm Doc, phiên bản dịch và revision nguồn có trong giao dịch nạp; thiếu thì `io.unreadable` (`validate` chỉ thấy một bản ghi). Nhập lại vào kho đã có liên kết của cùng Doc dịch (quyết định theo Doc, Copy) không thuộc phiếu này: chuyển sang [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md) rồi cài cho M10 ở phiếu nối tiếp (sửa 20/12). Phiếu này làm chụp, phục hồi và nhập lần đầu (Doc dịch mới ở kho đích).
4. **Mô-đun có dữ liệu mà không có codec thì sao lưu thất bại có lý do, không bỏ qua lặng lẽ.** Codec chưa đăng ký thì `capture` của nó không chạy, nên phép kiểm nằm ở N1 (`snapshot.rs` `verify_module_objects`): `tr_sources` có dòng mà Doc dịch thuộc phạm vi gói, registry không có `m10_tr` → `io.unreadable` với `fields[] = {field: "m10_tr", reason_key: "missing_codec"}` (cùng dạng P-A40, dùng chữ ký `verify_module_objects(…, codecs)` P-A40 thêm); ghi vào Bàn giao danh sách bảng của M3, M5, M6, M7 chưa có codec để TL mở phiếu.
5. `validate` từ chối bản ghi sai hợp đồng (thiếu cả `source_revision_id` lẫn `external_source_ref`, `url: null`, trường dư) bằng `io.unreadable`. Không import mô-đun khác.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phục hồi | hai liên kết đủ, `needs_review` của EN v2 giữ |
| 2 | Đổi nguồn EN v2 hai lần rồi sao lưu | ba dòng, đúng một dòng `active = 1` |
| 3 | Xuất riêng Doc EN (gói nháp lẻ, chỉ chọn đối tượng) | Doc VI đi theo qua `document_ids`, phục hồi được nguồn |
| 4 | `lang.pair` tắt | vẫn chụp và nạp |
| 5 | Gói sửa tay bỏ revision nguồn | `io.unreadable`, không ghi |
| 6 | Bản ghi có `url: null` | `io.unreadable`, không ghi |
| 7 | Nhập gói Truyện A vào kho khác, thứ tự bản ghi đảo | nạp đủ, không lỗi khóa ngoại |
| 8 | Registry không có `m10_tr`, Truyện có liên kết | `io.unreadable` kèm `fields[]` `missing_codec` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` (codec, nạp, bộ thử); `foundation/n1_vault/package/snapshot.rs` (chỉ phép kiểm thiếu codec M10 trong `verify_module_objects`). Đăng ký codec vào registry của adapter thuộc P-B45 và P-B24; phiếu này kiểm bằng registry dựng trong bộ thử.

## Hợp đồng

Tên codec `m10_tr`, phiên bản codec 1. Không đổi lệnh, không migration. `tr_terms`, `tr_alignment_*`, `tr_reviews`, `tr_context_*` chưa có ca dùng ghi (ngoài miền P-M25): codec gặp dòng ở các bảng đó thì lượt chụp thất bại có lý do.

**Chốt 20/12** (mô phỏng [#438](https://github.com/nguyenvanhoang0/Lilikan/pull/438), chủ dự án đồng ý 08:46):

- Câu 1, 2 (quyết định nhập, Copy cho bản ghi không có dòng `objects`): mở [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md); ca nhập lại bỏ khỏi phiếu này.
- Bảng ngoài miền (`tr_terms`, `tr_alignment_*`, `tr_reviews`, `tr_context_*`): chỉ chặn khi có dòng thuộc phạm vi gói; `io.unreadable` với `fields[] = {field: "<tên bảng>", reason_key: "unsupported_table"}`.
- Phép kiểm thiếu codec M10: SQL kiểm thẳng `tr_sources` trong `verify_module_objects`; `fields[]` gộp với các mô-đun khác, sắp theo tên (P-A40).
- `external_source_ref` trong bản ghi gói là object JSON lồng nhau (`{"label", "url"?}`), `null` khi nguồn nội bộ. Nguồn thuộc Truyện khác không xảy ra (`set_source` buộc cùng ngữ cảnh).

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Codec chụp, kiểm, nạp
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Tám ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (Tiến độ «Ca đỏ theo Bảng ca» đã tick, 14 ca ở `m10_tr/tests/codec.rs`; Hà Đạt vòng 2 #478).
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #478, Hà Đạt vòng 2, xác nhận CI R2, CI 5/5, gộp `198c28d` 21/12).

## Không làm

Lệnh Tauri; giao diện; thuật ngữ, gói ngữ cảnh (P-M30); đổi ngôn ngữ Doc.

## Bàn giao

- Đã đọc: 8/8 mục P-M38, 5/5 mục `tiep-tuc`, 6/6 mục `sua-gop-y`. Đọc thêm: `import/apply/modules.rs:1–256`, `import/mod.rs:70–120`, `package/codecs.rs:125–162` (TL #478 điểm 3), `import/directory.rs:1–60`, `package/manifest.rs:64–98`, `import/tests/parent_children.rs:65–120`, `docs/phieu/P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md:1–60`.
- Đã xong: Cài `TrPackageCodec` (`m10_tr`, v1) tại `m10_tr/codec.rs` (xuất qua `m10_tr/mod.rs`), kiểm thiếu codec `m10_tr` tại `n1_vault/package/snapshot.rs`, và 14 ca thử ở `m10_tr/tests/codec.rs`. Đạt 2 điều kiện duyệt kế hoạch (ca 1, 3, 5, 6, 7, 8) và Quyết định TL #478: (1) P-A45 khai `import_parent`/`import_working_version`, `load_import` hạ `active=0` toàn bộ dòng `tr_sources` của cặp `(context_id, translated_doc_id)` khi `takes_incoming` (giữ lịch sử, không đụng ngữ cảnh khác) và cập nhật tại chỗ khi trùng ID cùng nhóm; (2) `kind` lạ trả `unsupported_table`; (4) chặn 6 bảng ngoài miền theo phạm vi (`tr_terms`, `tr_context_*` chờ P-M30). `rewrite_batch` cập nhật đúng trường `"bytes"` (trước đó nhầm `"byte_size"`).
- Bảng chưa có codec (Bất biến 4):
  - M3 (16): `rel_types`, `rel_relations`, `rel_spans`, `rel_route_costs`, `rel_adjacency`, `rel_rank_systems`, `rel_ranks`, `rel_rank_holdings`, `rel_rank_links`, `rel_skill_trees`, `rel_skill_nodes`, `rel_skill_prereqs`, `rel_skill_learned`, `rel_goals`, `rel_commitments`, `rel_inference_marks`.
  - M5 (17): `cal_story_origins`, `cal_calendars`, `cal_levels`, `cal_namings`, `cal_counters`, `cal_regions`, `cal_special_zones`, `cal_world_lines`, `cal_scene_times`, `cal_events`, `cal_world_points`, `cal_event_placements`, `cal_event_constraints`, `cal_event_participants`, `cal_tellings`, `cal_recurring`, `cal_travels`.
  - M6 (7): `prop_propositions`, `prop_answers`, `prop_participants`, `prop_turns`, `prop_endpoints`, `prop_turn_templates`, `prop_pins`.
  - M7 (7): `moc_fact_states`, `moc_relation_states`, `moc_claims`, `moc_knowledge`, `moc_reveals`, `moc_trials`, `moc_trial_effects`.
- Kiểm: Đỏ trước sửa R1 (`cargo test -p lilikan-core --lib "p_m38_reimport_deactivates_local_only_versions_within_context"` trên `7dc580c`): `FAILED` tại `active_by_id(local_v1)` (`left: 1, right: 0`); ca 6 trước khi sửa `rewrite_batch` đỏ vì `"Size does not match manifest"`. Sau sửa: `cargo fmt --check`, `cargo clippy -p lilikan-core --all-targets -- -D warnings`, `cargo test -p lilikan-core` (1107/0/1, gồm 14/14 `p_m38`; `import_package` 28/28; `rebuild_d03` 1/1; doc-test 1/1), `kiem_tra.py` 2329/0, `kiem_hop_dong.py` 282/0, `check_boundaries.py` 304/0, `check_generated_ts.py` khớp, `check_phieu_doc.py` 163/0. Chưa chạy `app/` (không chạm UI) và clippy toàn workspace (phụ thuộc GLib/Tauri trên máy này; kiểm qua CI).
- Còn mở: Duyệt vòng 2 và CI 5/5 trên #478 (lưu ý R2 trước đó là ca Tauri B34 không ổn định trên Windows runner); đăng ký adapter ở P-B45, P-B24; `tr_terms`/`tr_context_*` ở P-M30.
- Tiêu hao: không có số đo hạn mức, 3 phiên (kế hoạch + mã + sửa vòng 1).

**Câu hỏi cho chủ dự án:** Không có; xin xác nhận `verify_module_objects` chỉ kiểm `missing_codec` cho `tr_sources` (chưa kiểm `missing_record`).

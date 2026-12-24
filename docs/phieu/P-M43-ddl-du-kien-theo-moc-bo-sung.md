# P-M43 · Dữ kiện theo mốc: bổ sung DDL (cột biên thiếu, ràng buộc chế độ, dòng thế giới)

- **Tạo lúc** 2026-12-20 22:30 (UTC+07:00)
- **Ảnh hưởng đến** mọi phiếu M7 sau (9-2 đến 9-6), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), DDL `m07_moc`.
- **Bản sửa của** Không có. Phiếu 9-1 của Kế hoạch đợt 4, viết 20/12 sau khi chủ dự án chốt Q3, Q4 (22:03), theo báo cáo định kì 13:30 ngày 20/12 mục 🟠 1, 🟠 3 ([#409](https://github.com/nguyenvanhoang0/Lilikan/pull/409)). Sửa 21/12 theo báo cáo định kì 03:30: `line_id` trống là dòng chính của M5.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** 9-2 (trạng thái theo mốc) và các phiếu M7 sau

## Mục lục đọc

**4 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M43`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m07_moc/0001_khoi_tao.sql` | dòng 1–120 | 1–120 | 738 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 55–77 | 55–77 | 149 |
| 3 | `docs/phat-trien/sqlite/README.md` | dòng 20–35 | 20–35 | 241 |
| 4 | `docs/phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md` | 2. Bốn chỗ đã chốt | 20–30 | 332 |

## Mục tiêu

Sau migration `m07_moc/0002`: ghi được trạng thái quan hệ với biên theo neo, nhận thức bắt đầu từ một sự kiện, và mọi bản ghi theo mốc biết thuộc dòng thế giới nào. Hàng sai cặp chế độ ↔ cột (chế độ `anchor` mà không có neo, chế độ `chapter` mà có cả cảnh) bị SQLite từ chối. Kho có sẵn hàng hợp lệ giữ nguyên dữ liệu.

## Bất biến

1. **Cột biên thiếu (Q3):** `moc_relation_states` thêm `start_anchor_id`, `start_binding_no`, `end_anchor_id`, `end_binding_no` (khóa ngoại `anchor_revisions`); `moc_knowledge` thêm `from_event_id` (khóa ngoại `objects`) và `from_event_edge` (`before`, `after`, `during`).
2. **Ràng buộc chế độ ↔ cột** cho mọi biên của `moc_fact_states`, `moc_relation_states`, `moc_knowledge`, theo khuôn `rel_spans`: `(mode = 'chapter') = (chapter_id IS NOT NULL)`, tương tự `scene`, `world` (`world_min`), `anchor` (cả `anchor_id` và `binding_no`), `event` (`event_id`) và `(mode = 'event') = (event_edge IS NOT NULL)`.
3. **Dòng thế giới (Q4):** ba bảng thêm `line_id BLOB` (trống nghĩa là dòng `line_kind = 'main'` của ngữ cảnh ở `cal_world_lines`; `lich.v1` trả ID dòng chính để so; sửa 21/12), không khóa ngoại sang M5 (mô-đun chỉ trỏ bảng của mình và bảng nền); app kiểm qua hợp đồng `lich.v1` ở phiếu dùng. Chỉ mục cho `line_id` cùng `context_id`. Ghi chú đầu migration: chế độ `event` đọc lần đặt đã chốt trên cùng dòng (`line_id` trống so với ID dòng chính); không đổi cột.
4. **Dựng lại bảng** vì SQLite không thêm CHECK bằng `ALTER`: tạo bảng mới, chép hàng, xóa bảng cũ, đổi tên, tạo lại chỉ mục và khóa ngoại; hàng cũ vi phạm ràng buộc mới làm migration dừng có lý do (không bỏ hàng lặng lẽ). Không sửa migration `0001`.
5. Tên chế độ thế giới là `world` ở mọi bảng (Q2, đồng bộ với P-M42).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Kho có hàng hợp lệ ở ba bảng trước migration | hàng còn đủ, giá trị giữ |
| 2 | Chèn `moc_relation_states` chế độ `anchor` có neo | nhận |
| 3 | Chèn chế độ `anchor` không có neo | SQLite từ chối (CHECK) |
| 4 | Chèn chế độ `chapter` kèm `scene_id` | từ chối |
| 5 | Chèn chế độ `event` thiếu `event_edge` | từ chối |
| 6 | Chèn `moc_knowledge` bắt đầu từ sự kiện | nhận |
| 7 | `line_id` trống và có giá trị | đều nhận |
| 8 | Kho có hàng vi phạm ràng buộc mới | migration dừng có lý do, kho không đổi |
| 9 | `kiem_tra.py` sau migration | Đạt, sổ chủ khớp, khóa ngoại có chỉ mục |

## Phạm vi sửa

Migration `docs/phat-trien/sqlite/workspace/m07_moc/0002_*.sql`, mục sổ chủ sinh bằng `kiem_tra.py --tao-so`, số kỳ vọng ở `foundation/n1_vault/storage/tests.rs` (không ghi số tuyệt đối), dữ liệu mẫu của bộ kiểm nếu có hàng `moc_*` không còn hợp lệ, và bộ thử migration trong `crates/lilikan-core/src/modules/m07_facts/` (khuôn `m03_rel/tests/migration.rs`). Không mã nghiệp vụ.

## Hợp đồng

Không đổi lệnh, không đổi mã danh mục. Ba bảng giữ tên; chỉ thêm cột và ràng buộc.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; kho thật chưa có hàng `moc_*` (M7 chưa có mã) nhưng migration vẫn giữ dữ liệu.
- Ngoài miền: nghĩa nghiệp vụ của các cột (phiếu 9-2 trở đi), nhiều dòng thế giới (bước 2 của M5).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Migration, sổ chủ
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chín ca của Bảng ca đạt: ca 1–8 đỏ trước khi sửa trên `0001`, xanh sau `0002`; ca 9 (`kiem_tra.py`) là hồi quy, xanh trên cả hai lược đồ.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #498, Hà Đạt vòng 1, xác nhận CI, CI 5/5, gộp `b8b6644` 21/12).

## Không làm

Ca dùng ghi, đọc dữ kiện theo mốc (9-2); `moc_claims`, `moc_reveals`, `moc_trials` (bước 2 của M7).

## Bàn giao

- **Đã đọc 4/4.** Đọc ngoài mục lục: `m07_moc/0001_khoi_tao.sql` dòng 121–184 (chỉ mục cũ); `du_lieu_mau/workspace.sql` dòng 1–50, 125–145 và `nen/0002–0004` (fixture FK); `m03_rel/tests.rs`, `tests/migration.rs` (khuôn bộ thử); `n1_vault/storage/migration.rs` dòng 130–260 (giao dịch); `kiem_tra.py` dòng 1–125, 500–540 (`--tao-so`).
- **Đã làm:** Gộp `origin/main` (`6ca473c`, gồm PR #510). Thêm `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` (giữ `0001`, ghi chú đầu tệp đúng Quyết định TL 21/12): dựng lại `moc_fact_states`, `moc_relation_states`, `moc_knowledge`; thêm cột neo (`moc_relation_states`), sự kiện (`moc_knowledge`), `line_id BLOB` (không FK M5), đủ `CHECK` chế độ ↔ cột, chỉ mục FK mới và `ix_*_context_line` (giữ chỉ mục cũ). `kiem_tra.py --tao-so` không đổi `so_chu_so_huu.toml`; `storage/tests.rs` tính động nên không sửa.
- **Điều kiện kế hoạch:** (1) Ca 3–5 gieo đích FK hợp lệ, kiểm đúng `CHECK constraint failed` trên 5 tiền tố, đủ hai chiều thiếu cặp `anchor`/`event` và chế độ rỗng `unknown`/`ongoing`. (2) Ca 1, 8 mở kho `0001` thật; ca 8 đặt lỗi ở `moc_knowledge` (bảng thứ 3), xác nhận hoàn nguyên lược đồ, chỉ mục, dữ liệu, không có `('m07_moc', 2)` hay bảng `moc_%_new`.
- **Ca đỏ (`0001`):** `p_m43` `0 passed; 8 failed` (ca 1: `1 != 2`; ca 2: thiếu `start_anchor_id`; ca 3–5: không báo `CHECK`; ca 6: thiếu `from_event_id`; ca 7: thiếu `line_id`; ca 8: mở kho thành công).
- **Kiểm cục bộ:** `cargo fmt --check`, `cargo clippy -p lilikan-core --all-targets -- -D warnings`, `kiem_tra.py` (`2348/0`), `kiem_hop_dong.py` (`337/0`), `check_boundaries.py` (`310/0`), `check_generated_ts.py`, `check_phieu_doc.py` (`176/0`), `p_m43` (`8/8`), `n1_vault::storage` + `m03_rel`..`m10_tr` (`290/290`), `rebuild_d03` (`1/1`), `import_package` (`28/28`), doc-test (`1/1`). Lượt gộp `cargo test -p lilikan-core --lib` hết hạn 10 phút sau 1.051 ca đạt (`0` lỗi, gồm `m02_wiki::tests::lifecycle`). Chưa chạy clippy toàn workspace/`src-tauri/`, `app/` (kiểm qua CI).
- **Còn mở:** Không có câu hỏi cho TL. Chờ duyệt vòng 1 và CI.
- **Tiêu hao:** không đo được trong máy ảo · phiên 2.

# P-M43 · Dữ kiện theo mốc: bổ sung DDL (cột biên thiếu, ràng buộc chế độ, dòng thế giới)

- **Tạo lúc** 2026-12-20 22:30 (UTC+07:00)
- **Ảnh hưởng đến** mọi phiếu M7 sau (9-2 đến 9-6), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), DDL `m07_moc`.
- **Bản sửa của** Không có. Phiếu 9-1 của Kế hoạch đợt 4, viết 20/12 sau khi chủ dự án chốt Q3, Q4 (22:03), theo báo cáo định kì 13:30 ngày 20/12 mục 🟠 1, 🟠 3 ([#409](https://github.com/nguyenvanhoang0/Lilikan/pull/409)). Sửa 21/12 theo báo cáo định kì 03:30: `line_id` trống là dòng chính của M5.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Migration, sổ chủ
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chín ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ca dùng ghi, đọc dữ kiện theo mốc (9-2); `moc_claims`, `moc_reveals`, `moc_trials` (bước 2 của M7).

## Bàn giao

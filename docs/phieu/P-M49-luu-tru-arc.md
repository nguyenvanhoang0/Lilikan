# P-M49 · Lưu trữ và khôi phục Arc, đọc Arc theo Quyển

- **Tạo lúc** 2026-12-23 09:40 (UTC+07:00)
- **Ảnh hưởng đến** `tl_arcs` (migration mới của `m04_tl`), codec `m04_tl` của [P-M35](P-M35-codec-goi-timeline.md), màn [P-B70](P-B70-tab-timeline-va-cot-arc.md), lệnh `tl_arc_*` ở [P-B43](P-B43-lenh-tauri-timeline.md).
- **Bản sửa của** Không có. Thiết kế nói xóa là đưa vào Lưu trữ, lõi chưa có cách bỏ Arc. Chủ dự án đồng ý mở phiếu 23/12 09:08. Sửa 23/12 (TL) theo báo cáo định kì 09:30, chủ dự án đồng ý 14:01: cảnh nào thuộc Quyển.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** S · **Hạng** Thường · **Dấu** Schema · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M35](P-M35-codec-goi-timeline.md) (codec phải mang cột mới; [P-M20](P-M20-timeline-canh-du-kien-arc.md) đã gộp); **Mở khóa** P-B48 (dự kiến)

## Mục lục đọc

**3 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M49`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 72–97 | 72–97 | 129 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 1–185 | 1–185 | 610 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 40–112 | 40–112 | 267 |

TL thêm dòng của codec `m04_tl` khi P-M35 gộp.

## Mục tiêu

Arc «Lá thư cha để lại» gồm Chương 12, 13, 14. Tác giả xóa Arc: Timeline không còn Arc này, ba Chương giữ nguyên. Khôi phục: Arc trở lại, đủ ba thành viên, đúng tên và màu.

## Bất biến

1. **Lưu trữ không gỡ thành viên.** Chỉ đặt mốc Lưu trữ trên hàng Arc; `tl_arc_members` không đổi.
2. **Đang Lưu trữ thì không sửa được.** Đổi tên, thêm, gỡ thành viên trả `notfound.archived`, không ghi. Arc không có thật vẫn là `notfound.object`.
3. **Đọc Timeline không thấy Arc đang Lưu trữ**, cả trong danh sách Arc lẫn `arc_ids` của Chương và cảnh.
4. **Gửi lại an toàn.** Lưu trữ Arc đang Lưu trữ, khôi phục Arc đang dùng: thành công, không ghi, không đổi mốc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa hai bước | như Mục tiêu |
| 2 | Chương 13 vào Lưu trữ khi Arc đang Lưu trữ, rồi khôi phục Arc | Arc trở lại; Chương 13 vẫn ở Lưu trữ |
| 3 | Thêm thành viên vào Arc đang Lưu trữ | `notfound.archived` |
| 4 | Lưu trữ hai lần, khôi phục hai lần | thành công, mốc của lần đầu |
| 5 | `tl.lin` tắt | `module.off` cho hai hàm ghi; hàm đọc vẫn chạy |
| 6 | Arc có Chương ở Quyển 1 và Quyển 2, đọc theo Quyển 2 | có Arc, chỉ kèm thành viên của Quyển 2 |
| 7 | Arc chỉ có một cảnh đã viết ở Chương của Quyển 2; thêm một cảnh `cut` | có khi đọc theo Quyển 2, không kèm cảnh `cut` |
| 8 | Sao lưu rồi phục hồi Truyện có một Arc đang Lưu trữ | vẫn ở Lưu trữ, đủ thành viên |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m04_tl/` (một migration mới, số kế tiếp), `crates/lilikan-core/src/modules/m04_tl/` (Arc, đọc, codec, bộ thử), số kỳ vọng ở `foundation/n1_vault/storage/tests.rs`. Không lệnh Tauri.

## Hợp đồng

- Cột `tl_arcs.archived_utc_ms INTEGER` (trống là đang dùng). Migration cũ không sửa.
- `archive_arc(vault, context_id, arc_id, now)`, `restore_arc(vault, context_id, arc_id)`, `list_archived_arcs(vault, context_id)` (mới nhất trước), `list_volume_arcs(vault, context_id, volume_id)`: Arc đang dùng có ít nhất một Chương hoặc cảnh thuộc Quyển. Cảnh thuộc Quyển khi có phần (`tl_scene_parts`) trong một Chương của Quyển; chưa có phần nào thì theo `volume_id`; có phần ở hai Quyển thì thuộc cả hai. Cảnh `cut` không tính.
- Codec chụp và nạp cột mới; gói cũ không có trường này đọc thành trống.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06, MHT-13.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Migration, hàm ghi và đọc
- [ ] Codec, Bàn giao

## Nghiệm thu

- [ ] Tám ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Kho có Arc từ trước migration: mọi Arc còn và đang dùng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri (TL thêm tên lệnh khi viết P-B48); xóa vĩnh viễn Arc; thứ tự Arc; Arc tự nhận Chương chèn vào giữa.

## Bàn giao

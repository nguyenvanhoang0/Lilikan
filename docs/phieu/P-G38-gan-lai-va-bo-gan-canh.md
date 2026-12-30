# P-G38 · Gắn lại, bỏ gắn một cảnh từ vùng đang chọn, có Hoàn tác (lõi và lệnh)

- **Tạo lúc** 2026-12-30 15:50 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, cột Cảnh, Cần xử lý.
- **Bản sửa của** Không có. Tách từ ca 8 của [P-G37](P-G37-can-xu-ly-khong-mo-lai-viec-da-xong.md) theo mô phỏng [#1432](https://github.com/nguyenvanhoang0/Lilikan/pull/1432): phần này cần chống gửi lại, kiểm bản văn và Hoàn tác, đủ lớn để đứng riêng. MD-159.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G36](P-G36-canh-giu-cho-theo-hai-dau.md); **Mở khóa** [P-F67](P-F67-can-xu-ly-mo-dung-cho.md)

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G38`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/parts/issues.rs` | dòng 1–113 | 1–113 | 381 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 360–374 | 360–374 | 65 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 100–145 | 100–145 | 140 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 135–141 | 135–141 | 206 |

## Mục tiêu

Cảnh «Bến sớm» báo «Cần gắn lại». Bôi hai đoạn đúng của nó, bấm «Gắn lại»: cảnh về đúng chỗ, việc biến khỏi Cần xử lý, tóm tắt, Arc và giờ của cảnh còn nguyên. Bấm nhầm thì Hoàn tác được. Lõi đã có hàm gắn lại nhưng chưa lệnh nào gọi tới, và hàm đó chưa đóng việc.

## Bất biến

1. Gắn lại, bỏ gắn chỉ đổi chỗ của cảnh trong bản văn; không đổi tên, tóm tắt, Arc, giờ, liên kết của cảnh.
2. Gắn xong thì việc «Cần gắn lại» của cảnh đóng trong cùng giao dịch; Hoàn tác thì việc trở lại đúng như trước.
3. Hai cảnh không chồng lên nhau sau khi gắn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, một đoạn và nhiều đoạn | như Mục tiêu |
| 2 | Bỏ gắn một cảnh đang gắn; một cảnh đang «Cần gắn lại» | cảnh không còn chỗ trong bản văn, không có việc nào; vẫn ở Timeline |
| 3 | Hoàn tác ca 1, ca 2 | chỗ cũ và việc cũ trở lại; giữa chừng cảnh đã được gắn chỗ khác thì `conflict.state` |
| 4 | Vùng chọn chồng lên cảnh khác | `conflict.state`, nêu cảnh đó |
| 5 | Bản văn đã đổi so với lúc chọn | `conflict.stale` |
| 6 | Vùng ở Chương khác với chỗ cũ | gắn được, cảnh theo Chương mới như khi tạo cảnh từ vùng chọn |
| 7 | Gửi lại cùng `op_id`; cùng `op_id` khác vùng | một lượt; `conflict.state` |
| 8 | Kho chỉ đọc; Timeline tắt; cảnh ở Lưu trữ | theo luật sẵn có của lệnh cảnh |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` và bộ thử; `src-tauri/src/timeline.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh `tl_scene_relink`, `tl_scene_unlink`, `tl_scene_relink_undo`, phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- `tl_scene_relink` { `op_id`, `context_id`, `scene_id`, `role`, `revision_id`, vùng chọn } theo khuôn vùng của `tl_scene_create_from_text`; `tl_scene_unlink` { `op_id`, `context_id`, `scene_id`, `role` }. Cả hai trả cảnh sau khi đổi.
- `tl_scene_relink_undo` { `op_id`, `target_op_id` } hoàn tác cả hai lệnh trên.
- Gọi `parts::issues::relink`, `unlink` và `close_anchor_relink` sẵn có; chỗ cũ để hoàn tác lấy từ lịch sử neo.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** gắn nhiều cảnh một lượt; tự đoán chỗ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

Điền trước khi mở PR.

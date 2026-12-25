# P-A70 · Hoàn tác dời Chương không để hai Chương trùng khóa thứ tự

- **Tạo lúc** 2026-12-25 15:02 (UTC+07:00)
- **Ảnh hưởng đến** `n2_library`; phiếu nối màn gom Chương (dự kiến).
- **Bản sửa của** Không có. Câu 2 của lượt duyệt #855 ([P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md)), người duyệt đã tái hiện. Chủ dự án đồng ý 25/12 14:56. Phiếu này sửa Bất biến 4 của [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md) đúng ở ca khóa cũ đã có Chương khác giữ.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md) đã gộp #855); **Mở khóa** phiếu nối màn gom Chương (dự kiến)

## Mục lục đọc

**6 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A70`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 149–223 | 149–223 | 307 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 341–378 | 341–378 | 149 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 473–490 | 473–490 | 47 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/storage.rs` | dòng 130–166 | 130–166 | 125 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/tests/chapter_moves.rs` | dòng 88–141 | 88–141 | 218 |
| 6 | `docs/phieu/P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md` | dòng 44–54 | 44–54 | 278 |


## Mục tiêu

Truyện có Chương 1, 2, 3, 4 ngoài Quyển. Tác giả dời Chương 3 và 4 lên đầu, tạo thêm hai Chương mới (gọi là 5, 6), rồi Hoàn tác lượt dời. Mạch kể về **1, 2, 3, 5, 4, 6**: mỗi Chương trở lại đứng ngay trước Chương đã chiếm chỗ của nó, và không hai Chương nào chung khóa. Dời Chương 1 vào ngay trước Chương 5 thì nó đứng đúng giữa 3 và 5.

Hiện nay Chương 3 và 5 cùng khóa, thứ tự tùy theo ID; dời Chương 1 vào giữa hai Chương đó thì nó đứng trước cả hai mà không báo lỗi.

## Bất biến

1. **Sau hoàn tác, không Chương nào được trả về trùng khóa với Chương khác** trong cùng nhánh.
2. **Khóa cũ còn trống thì trả đúng khóa cũ**, như Bất biến 4 của P-A65. Chỉ Chương có khóa cũ đang do **Chương ngoài nhóm** giữ mới nhận khóa mới.
3. **Khóa mới đứng ngay trước Chương đang giữ khóa cũ**, không Chương nào chen giữa. Không đổi khóa của Chương ngoài nhóm.
4. **Chương đang ở Lưu trữ cũng giữ chỗ.** Khóa của nó tính là đang có người giữ, để lần khôi phục không gây trùng.
5. **Khóa do Chương trong cùng nhóm đang giữ thì coi như trống**, vì Chương đó cũng sắp rời đi.
6. Mọi điều khác của lượt hoàn tác giữ nguyên: Quyển cũ, điều kiện `conflict.state`, gửi lại cùng `op_id`, bỏ Quyển mới khi trống, lời báo mô-đun, một giao dịch.

## Bảng ca

Khóa ở ca 1 do TL chạy thử trên `a97054c`, dùng để đối chiếu.

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; mở lại kho trước khi đọc | khóa đầu `O f r x`; sau hoàn tác: 1 `O`, 2 `f`, 3 `l`, 5 `r`, 4 `u`, 6 `x` |
| 2 | Tiếp ca 1, dời Chương 1 ngay trước Chương 5 | thứ tự 2, 3, 1, 5, 4, 6 |
| 3 | Chỉ khóa cũ của Chương 3 bị giữ, khóa cũ của Chương 4 còn trống | Chương 4 về đúng khóa cũ, Chương 3 nhận khóa mới |
| 4 | Chương giữ khóa cũ đang ở Lưu trữ; hoàn tác rồi khôi phục nó | không trùng khóa; Chương được trả về đứng trước nó |
| 5 | Lượt dời làm Chương 4 nhận đúng khóa cũ của Chương 3, không có Chương nào thêm | cả hai về đúng khóa cũ |
| 6 | Hoàn tác có cấp khóa mới, gửi lại cùng `op_id` | không ghi thêm, khóa không đổi |
| 7 | Hoàn tác có cấp khóa mới cho Chương vốn ở Quyển 1 | Chương về Quyển 1, khóa mới |
| 8 | Dời Chương 3 hai lượt, thêm Chương vào chỗ giữa, hoàn tác lượt sau (cấp khóa mới), rồi hoàn tác lượt đầu | lượt đầu `conflict.state`, không ghi gì |
| 9 | Ngẫu nhiên: 200 vòng dời nhóm, thêm hoặc Lưu trữ một Chương, hoàn tác | sau mỗi vòng không hai Chương nào của nhánh trùng khóa; Chương ngoài nhóm giữ nguyên khóa |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` và `tests/chapter_moves.rs`. Không migration, không lệnh, không đổi chữ ký hàm.

## Hợp đồng

- Trong `undo_move_chapters`: đọc khóa của mọi Chương trong nhánh **không thuộc nhóm** (kể cả Lưu trữ, đọc thẳng `chapter_placements`, vì `read_chapters` bỏ qua Lưu trữ). Đặt trước các Chương có khóa cũ còn trống, **sau đó** mới đặt các Chương bị chiếm chỗ bằng `move_before` với `next` là khóa cũ. Làm ngược thứ tự này thì khóa mới có thể trùng khóa cũ của Chương chưa được trả.
- Lịch sử của lượt hoàn tác ghi khóa thật vừa đặt, `move_changes` đang đọc lại nên không phải sửa.
- Ca 8 là hệ quả đã chấp nhận: hoàn tác nhiều cấp ở ngoài miền của P-A65.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; nhóm 500 Chương trong Truyện 3.000 Chương.
- Ngoài miền: kho đã có sẵn hai Chương trùng khóa. App chưa gọi hoàn tác dời nên chưa kho nào có.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Đặt lại hai lượt trong hoàn tác
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chín ca của Bảng ca đạt; ca 1, 2, 3, 4, 7, 8, 9 đỏ trước khi sửa.
- [ ] Bộ thử của P-A65 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thêm ràng buộc duy nhất cho `sort_key`; đánh lại khóa cả nhánh; hoàn tác nhiều cấp; lệnh Tauri và giao diện.

## Bàn giao

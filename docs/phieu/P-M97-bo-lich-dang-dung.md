# P-M97 · Bỏ một lịch đang dùng mà không mất giờ của cảnh

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** lệnh Lịch [P-E39](P-E39-lenh-tauri-lich.md).
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M89](P-M89-gio-cua-canh.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M97`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 936–960 | 936–960 | 947 |
| 2 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 118–150 | 118–150 | 187 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 160–256 | 160–256 | 314 |

## Mục tiêu

Mười cảnh của Truyện ghi giờ theo lịch Âm dương. Tác giả xem trước: 10 cảnh bị ảnh hưởng. Bỏ lịch: giờ của cảnh giữ nguyên và hiện theo thời gian thế giới. Khôi phục lịch: các cảnh lại hiện theo Âm dương.

## Bất biến

1. Bỏ hay khôi phục lịch không đổi một phút thế giới nào và không đổi mốc đã nhập.
2. Bỏ lịch ẩn liên kết của đúng các hàng đang trỏ tới nó; khôi phục chỉ hiện lại các hàng do lượt bỏ đó ẩn.
3. Cả lượt trong một giao dịch, một sự kiện.
4. Lịch đang Lưu trữ không nhận mốc `at` mới.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa hai bước | như Mục tiêu |
| 2 | Gắn giờ mới bằng lịch đó sau khi xem trước | `conflict.stale` |
| 3 | Sửa giờ một cảnh sang mốc `w` khi lịch ở Lưu trữ, rồi khôi phục | cảnh đó giữ `w`, chín cảnh kia về Âm dương |
| 4 | Ghi mốc `at` vào lịch đang Lưu trữ | `notfound.archived` |
| 5 | Bỏ lịch không ai dùng | được, không hàng nào ẩn |
| 6 | Gửi lại cùng `op_id` | một lượt |
| 7 | 3.000 cảnh | một lượt ghi, số câu SQL không tăng theo số cảnh |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` và bộ thử. Dùng cột `calendar_link_hidden` đã có; không migration.

## Hợp đồng

- `preview_calendar_removal(id)`: số cảnh, sự kiện, mốc gốc đang dùng, theo loại.
- `remove_calendar(op_id, id, seen)`, `restore_calendar(op_id, id)` qua Lưu trữ của N1.
- `seen` là dấu trạng thái ở xem trước; đã đổi thì `conflict.stale`.
- Đọc giờ của cảnh khi lịch đang Lưu trữ: trả phút, `shown_calendar_id` trống.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh.
- **Ngoài miền:** quy đổi giờ sang lịch khác khi bỏ; tách lịch mượn (Nâng cao).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đủ 7 ca của Bảng ca, đỏ trước khi sửa.
- [ ] Bộ thử [P-M46](P-M46-lich-hu-cau-co-ban.md), [P-M89](P-M89-gio-cua-canh.md) đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện; xóa vĩnh viễn lịch.

## Bàn giao

Điền trước khi mở PR.

# P-M97 · Bỏ một lịch đang dùng mà không mất giờ của cảnh

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** lệnh Lịch [P-E39](P-E39-lenh-tauri-lich.md).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 8, 10, 11. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 10. TL sửa theo mô phỏng [#1091](https://github.com/nguyenvanhoang0/Lilikan/pull/1091).

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Mô phỏng** #1091 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M89](P-M89-gio-cua-canh.md); **Mở khóa** [P-E39](P-E39-lenh-tauri-lich.md)

## Mục lục đọc

**3 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M97`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 936–960 | 936–960 | 947 |
| 2 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 118–150 | 118–150 | 187 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 160–256 | 160–256 | 378 |

## Mục tiêu

Mười cảnh của Truyện ghi giờ theo lịch Âm dương. Tác giả xem trước: 10 cảnh bị ảnh hưởng. Bỏ lịch: giờ của cảnh giữ nguyên và hiện theo thời gian thế giới. Khôi phục lịch: các cảnh lại hiện theo Âm dương.

## Bất biến

1. Bỏ hay khôi phục lịch không đổi một phút thế giới nào và không đổi mốc đã nhập.
2. **Chuẩn duy nhất là `shown_calendar_id`,** lịch mà cảnh đang hiện theo; mốc nhập có thể theo lịch khác. Đếm, ẩn, hiện lại đều theo cột này. Bỏ lịch ẩn đúng các hàng đang hiện theo nó, kể cả cảnh ở Lưu trữ; khôi phục chỉ hiện lại các hàng do lượt bỏ đó ẩn.
3. Cả lượt trong một giao dịch, một `cal.calendar_changed`; N1 ghi thêm sự kiện vòng đời của nó. Phần ẩn tự nhận ra lượt đã làm khi gửi lại.
4. Lịch đang Lưu trữ không nhận mốc `at` mới (cảnh, sự kiện, mốc gốc), không nhận «hiện theo lịch này», không sửa số, đổi tên hay dựng lại được: `notfound.archived`. Vẫn đọc được: chặn ở `world_min` và ở hai hàm sửa, không ở `load_calendar`. Ghi giờ của cảnh mà mốc giữ nguyên trỏ lịch ở Lưu trữ thì liên kết vẫn ẩn; đầu giữ theo lịch ở Lưu trữ mà cuối mới theo lịch khác thì hiện theo lịch khác, khôi phục không kéo cảnh này về.
5. **Một lịch mỗi Truyện:** Truyện đang có lịch khác thì khôi phục trả `conflict.state` kèm ID lịch đó. Chặn lúc **tạo** thuộc lệnh `cal_create` ở [P-E39](P-E39-lenh-tauri-lich.md), không sửa `create_calendar`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa hai bước | như Mục tiêu |
| 2 | Gắn giờ mới bằng lịch đó sau khi xem trước; một cảnh thêm, một cảnh bớt, số đếm như cũ | `conflict.stale` cả hai |
| 3 | Sửa giờ một cảnh sang mốc `w` khi lịch ở Lưu trữ, rồi khôi phục | cảnh đó giữ `w`, chín cảnh kia về Âm dương |
| 4 | Ghi mốc `at` vào lịch đang Lưu trữ: cảnh, sự kiện, mốc gốc | `notfound.archived` cả ba |
| 5 | Bỏ lịch không ai dùng | được, không hàng nào ẩn |
| 6 | Gửi lại cùng `op_id` | một lượt |
| 7 | 3.000 cảnh | một lượt ghi, số câu SQL không tăng theo số cảnh |
| 8 | Bỏ lịch, tạo lịch mới, rồi khôi phục lịch cũ | `conflict.state` kèm ID lịch mới |
| 9 | Sửa số, đổi tên, dựng lại lịch đang Lưu trữ | `notfound.archived` |
| 10 | Lịch ở Lưu trữ, chỉ sửa giờ cuối của cảnh có đầu nhập theo lịch đó; khôi phục | lúc ở Lưu trữ vẫn hiện theo phút; sau đó hiện lại theo lịch |
| 11 | Đầu theo X ở Lưu trữ, sửa cuối theo Y; khôi phục X khi Y đã bỏ | hiện theo Y; cảnh đó không về X |
| 12 | Gửi mốc phút kèm «hiện theo X» khi X ở Lưu trữ | `notfound.archived` |
| 13 | Tắt `tl.cal` rồi xem trước, bỏ, khôi phục | đọc được; `module.off` cả hai |
| 14 | Cảnh ở Lưu trữ hiện theo X; bỏ X; khôi phục cảnh; khôi phục X | số xem trước không đếm cảnh đó; cảnh không hiện X; rồi hiện lại |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` và bộ thử. Dùng cột `calendar_link_hidden` đã có; không migration.

## Hợp đồng

- `preview_calendar_removal(id)`: số cảnh **đang dùng** hiện theo lịch đó (cảnh ở Lưu trữ vẫn bị ẩn liên kết nhưng không đếm). Sự kiện và mốc gốc chỉ có phút ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) Bất biến 2) nên không bị ảnh hưởng, không đếm.
- `remove_calendar(op_id, id, seen)`, `restore_calendar(op_id, id)` qua Lưu trữ của N1.
- `seen`: dấu băm của các cặp (cảnh, `updated_utc_ms`) đang hiện theo lịch; đã đổi thì `conflict.stale`. Đổi tên lịch không tính. Nhận ra `op_id` cũ **trước** khi so `seen`.
- Tắt `tl.cal`: bỏ, khôi phục trả `module.off`; xem trước vẫn đọc được.
- P-M98, P-M99, P-E39 cùng sửa `m05_cal/`: không làm song song.
- Đọc giờ của cảnh khi lịch đang Lưu trữ: trả phút, `shown_calendar_id` trống.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh.
- **Ngoài miền:** hoàn tác giờ của cảnh về một mốc theo lịch đã bỏ (bị từ chối theo Bất biến 4); quy đổi giờ sang lịch khác khi bỏ; tách lịch mượn (Nâng cao).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử [P-M46](P-M46-lich-hu-cau-co-ban.md), [P-M89](P-M89-gio-cua-canh.md) đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện; xóa vĩnh viễn lịch.

## Bàn giao

Điền trước khi mở PR.

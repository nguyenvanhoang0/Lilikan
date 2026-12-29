# P-M97 · Bỏ một lịch đang dùng mà không mất giờ của cảnh

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** lệnh Lịch [P-E39](P-E39-lenh-tauri-lich.md).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 8, 10, 11. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 10. TL sửa theo mô phỏng [#1091](https://github.com/nguyenvanhoang0/Lilikan/pull/1091). Vòng 2 [#1107](https://github.com/nguyenvanhoang0/Lilikan/pull/1107).

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Mô phỏng** #1107 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M89](P-M89-gio-cua-canh.md) đã gộp #1031); **Mở khóa** [P-E39](P-E39-lenh-tauri-lich.md)

## Mục lục đọc

**9 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M97`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 936–960 | 936–960 | 947 |
| 2 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 118–150 | 118–150 | 187 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 189–278 | 189–278 | 283 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 328–415 | 328–415 | 251 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/marks.rs` | dòng 97–131 | 97–131 | 123 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 70–150 | 70–150 | 314 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/events.rs` | dòng 39–50 | 39–50 | 39 |
| 8 | `crates/lilikan-core/src/modules/m05_cal/events.rs` | dòng 144–190 | 144–190 | 226 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 61–140 | 61–140 | 340 |

## Mục tiêu

Mười cảnh của Truyện ghi giờ theo lịch Âm dương. Tác giả xem trước: 10 cảnh bị ảnh hưởng. Bỏ lịch: giờ của cảnh giữ nguyên và hiện theo thời gian thế giới. Khôi phục lịch: các cảnh lại hiện theo Âm dương.

## Bất biến

1. Bỏ hay khôi phục lịch không đổi một phút thế giới nào và không đổi mốc đã nhập.
2. **Chuẩn duy nhất là `shown_calendar_id`,** lịch mà cảnh đang hiện theo; mốc nhập có thể theo lịch khác. Đếm, ẩn, hiện lại đều theo cột này. Bỏ lịch ẩn đúng các hàng đang hiện theo nó, kể cả cảnh ở Lưu trữ; khôi phục chỉ hiện lại các hàng do lượt bỏ đó ẩn.
3. Cả lượt trong một giao dịch, một `cal.calendar_changed`; N1 ghi thêm sự kiện vòng đời của nó. Phần ẩn tự nhận ra lượt đã làm khi gửi lại.
4. Lịch đang Lưu trữ không nhận mốc `at` mới (cảnh, sự kiện, mốc gốc), không nhận «hiện theo lịch này», không sửa số, đổi tên hay dựng lại được: `notfound.archived`. Vẫn đọc được: chặn ở `world_min` và ở hai hàm sửa, không ở `load_calendar`. Ghi giờ của cảnh mà mốc giữ nguyên trỏ lịch ở Lưu trữ thì liên kết vẫn ẩn; đầu giữ theo lịch ở Lưu trữ mà cuối mới theo lịch khác thì hiện theo lịch khác, khôi phục không kéo cảnh này về. Cảnh nhập bằng phút mà đang hiện theo lịch ở Lưu trữ: sửa giờ cuối, không chọn lịch khác, thì giữ cả liên kết lẫn cờ ẩn.
5. **Một lịch mỗi Truyện:** Truyện đang có lịch khác thì khôi phục trả `conflict.state` kèm ID lịch đó. Chặn lúc **tạo** thuộc lệnh `cal_create` ở [P-E39](P-E39-lenh-tauri-lich.md), không sửa `create_calendar`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa hai bước | như Mục tiêu |
| 2 | Gắn giờ mới bằng lịch đó sau khi xem trước; một cảnh thêm, một cảnh bớt, số đếm như cũ | `conflict.stale` cả hai |
| 3 | Sửa giờ một cảnh sang mốc `w` khi lịch ở Lưu trữ, rồi khôi phục | cảnh đó giữ `w`, chín cảnh kia về Âm dương |
| 4 | Ghi mốc `at` vào lịch đang Lưu trữ: cảnh, sự kiện, mốc gốc | `notfound.archived` cả ba |
| 5 | Bỏ lịch không ai dùng | được, không hàng nào ẩn |
| 6 | Gửi lại cùng `op_id`; gửi lại lượt bỏ cũ **sau khi** đã khôi phục | một lượt; lịch và cảnh giữ nguyên |
| 7 | 3.000 cảnh | một lượt ghi, số câu SQL không tăng theo số cảnh |
| 8 | Bỏ lịch, tạo lịch mới, rồi khôi phục lịch cũ | `conflict.state` kèm ID lịch mới |
| 9 | Sửa số, đổi tên, dựng lại lịch đang Lưu trữ | `notfound.archived` |
| 10 | Lịch ở Lưu trữ, chỉ sửa giờ cuối của hai cảnh: một nhập đầu theo lịch đó, một nhập bằng phút và hiện theo lịch đó; khôi phục | lúc ở Lưu trữ vẫn hiện theo phút; sau đó cả hai hiện lại theo lịch |
| 11 | Đầu theo X ở Lưu trữ, sửa cuối theo Y; khôi phục X khi Y đã bỏ | hiện theo Y; cảnh đó không về X |
| 12 | Gửi mốc phút kèm «hiện theo X» khi X ở Lưu trữ | `notfound.archived` |
| 13 | Tắt `tl.cal` rồi xem trước, bỏ, khôi phục | đọc được; `module.off` cả hai |
| 14 | Cảnh ở Lưu trữ hiện theo X; bỏ X; khôi phục cảnh; khôi phục X | số xem trước không đếm cảnh đó; cảnh không hiện X; rồi hiện lại |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` và bộ thử. Dùng cột `calendar_link_hidden` đã có; không migration.

## Hợp đồng

- `preview_calendar_removal(id)`: số cảnh **đang dùng** hiện theo lịch đó (cảnh ở Lưu trữ vẫn bị ẩn liên kết nhưng không đếm), kèm `seen`; lịch đang Lưu trữ thì `notfound.archived`. Sự kiện và mốc gốc chỉ có phút ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) Bất biến 2) nên không bị ảnh hưởng, không đếm.
- `remove_calendar(op_id, id, seen)`, `restore_calendar(op_id, id)` qua Lưu trữ của N1.
- `seen`: dấu băm của các cặp (cảnh, `updated_utc_ms`) đang hiện theo lịch; đã đổi thì `conflict.stale`. Đổi tên lịch không tính. Nhận ra `op_id` cũ **trước** khi so `seen`: N1 trả lượt gửi lại giống hệt lượt đầu, nên so trạng thái lịch trước và sau lời gọi N1; không đổi thì dừng, không ẩn, không phát sự kiện.
- Câu ghi giờ của cảnh (`store` ở `scene_times.rs`) nay luôn đặt cờ ẩn về 0: ghi đúng cờ của hàng.
- Tắt `tl.cal`: bỏ, khôi phục trả `module.off`; xem trước vẫn đọc được.
- P-M98, P-M99, P-E39 cùng sửa `m05_cal/`: không làm song song.
- Đọc giờ của cảnh khi lịch đang Lưu trữ: trả phút, `shown_calendar_id` trống.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh.
- **Ngoài miền:** gửi việc `calendar_link_hidden` vào Cần xử lý (mã có sẵn, để đợt có quy đổi: nay cảnh nào cũng có phút); hoàn tác giờ của cảnh về một mốc theo lịch đã bỏ (bị từ chối theo Bất biến 4); quy đổi giờ sang lịch khác khi bỏ; tách lịch mượn (Nâng cao).

## Tiến độ

- [x] Kế hoạch (bỏ qua theo lam-tu-dong.md mục 4, ý 5)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [x] Bộ thử [P-M46](P-M46-lich-hu-cau-co-ban.md), [P-M89](P-M89-gio-cua-canh.md) đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1124 đã duyệt Đạt.

## Không làm

Lệnh, giao diện; xóa vĩnh viễn lịch.

## Bàn giao

- **Đã đọc** 9/9. Đọc thêm: hai báo cáo mô phỏng #1091, #1107; bộ thử giả của P-M89 để dùng lại.
- **Đã xong** Ca 1 đến 14. `removal.rs` (mới): `preview_calendar_removal`, `remove_calendar`, `restore_calendar`. `marks.rs`: `calendar_in_use` thay `calendar_in_story`, chặn lịch ở Lưu trữ cho mốc của cảnh, sự kiện, mốc gốc; hai hàm ở `edit.rs` gọi cùng hàm này. `scene_times.rs`: `default_calendar` chọn lịch để hiện và cờ ẩn, `store` ghi đúng cờ.
- **Luật chọn lịch khi bên gọi không chọn** Hai mốc giữ nguyên thì giữ liên kết ẩn. Có mốc đổi thì lấy lịch đang dùng đầu tiên trong mốc đầu, mốc cuối. Không có thì giữ liên kết ẩn cũ nếu mốc đầu không đổi, rồi mới tới lịch ở Lưu trữ nằm trong mốc (ẩn).
- **Ca đỏ** 14 ca đỏ khi bỏ, khôi phục mới chỉ gọi N1 và các đường ghi còn như cũ; một ca kề của ô 11 xanh trên mã cũ. Cài thêm 8 lỗi riêng lẻ vào mã xong: lỗi nào cũng bị đúng ca của ô đó bắt. Bảng ở thân PR.
- **Số đo** Xem trước, bỏ, khôi phục tốn số câu SQL như nhau ở 3 và 3.000 cảnh.
- **Bên gọi cần biết (P-E39)** `remove_calendar` so `seen` sau lời gọi N1, vì chỉ khi đó mới biết có phải lượt gửi lại không. Nhận lỗi thì phải quay lui giao dịch; `Vault::write` đã làm vậy.
- **Kiểm** `cargo fmt`, clippy, SQLite, hợp đồng, `tools/check_*.py` đạt. `cargo test`: 3.376 ca đạt, ba ca `p_c13_round_*` của N5 đỏ vì máy chạy bằng root; chạy lại cùng tệp thử bằng người dùng thường thì xanh.
- **Câu hỏi cho TL** (đã chọn cách hẹp nhất)
  1. `seen` theo đúng Hợp đồng chỉ gồm cặp (cảnh, lúc sửa giờ). Đưa một cảnh vào Lưu trữ sau khi xem trước làm số đếm đổi mà lượt bỏ vẫn chạy. Giữ vậy có được không?
- **Câu hỏi cho chủ dự án** Không có.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức.

**Đóng phiếu (TL, 29/12):** PR #1124 đã gộp vào `main` qua PR ghép #1177. TL trả lời: giữ `seen` như Hợp đồng.

# P-M95 · Số tiếng và số phút viết theo từng ngày cho mục Sản lượng

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** mục Sản lượng của Hành trình viết ([P-B72](P-B72-hanh-trinh-viet.md), [P-B49](P-B49-noi-hanh-trinh-viet.md)).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1048](https://github.com/nguyenvanhoang0/Lilikan/pull/1048). Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. Vòng 2 [#1056](https://github.com/nguyenvanhoang0/Lilikan/pull/1056). TL sửa tiếp theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 2. Hai cách xem Sản lượng: chủ dự án chốt 29/12 07:07.

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1056 đã duyệt 29/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md), [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md), [P-B44](P-B44-lenh-tauri-hanh-trinh-viet.md) đã gộp); **Mở khóa** [P-E34](P-E34-noi-san-luong.md)

## Mục lục đọc

**8 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M95`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/sessions.rs` | dòng 60–130 | 60–130 | 310 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 327–345 | 327–345 | 275 |
| 3 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1144–1158 | 1144–1158 | 589 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 113–160 | 113–160 | 147 |
| 5 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 314–472 | 314–472 | 641 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 210–255 | 210–255 | 115 |
| 7 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 65–99 | 65–99 | 202 |
| 8 | `docs/phat-trien/sqlite/journal/nen/0002_n6_khoang_chua_do.sql` | dòng 9–24 | 9–24 | 148 |

## Mục tiêu

Tác giả viết từ 23:30 ngày 19 tới 00:30 ngày 20, thêm 150 tiếng. Lõi trả hai ngày, mỗi ngày đúng phần tiếng và phút của mình, và một phiên tính cho ngày 19. Ngày tắt ghi trả «chưa đo», không phải 0.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`; `src-tauri/src/journey.rs`, `main.rs`, `tests/journey.rs`. Không migration.

## Hợp đồng

- `Journey::output_by_day(scope, from, to, tz_offset_min, now)`: tối đa 366 ngày; `to` trước `from` hoặc quá 366 ngày: `input.invalid`. Mỗi ngày: `words`, `minutes` (mỗi số tự rỗng được khi thiếu căn cứ), `sessions`, `status`; tổng của khoảng tính ở lõi.
- Dùng chung với `read_goal_progress` phần khoảng tắt ghi và bản ghi tay (phút có cộng bản ghi tay); tách hàm, không chép. Truy vấn số đo viết theo **khoảng** (`GROUP BY day`), vì truy vấn đang có chạy một lần mỗi ngày.
- `status` nói về khoảng tắt ghi, có bốn giá trị: đo đủ, đo một phần, chưa đo, chưa tới; không có «tạm dừng» vì Sản lượng không có mục tiêu. Ngày tắt ghi **một phần** vẫn trả số đã đo kèm «đo một phần»; chỉ ngày tắt trọn mới là «chưa đo» và số rỗng. «Tắt trọn»: gộp mọi khoảng tắt ở phạm vi đang đọc và phạm vi cha, phủ hết ngày (hôm nay thì tới `now`); khoảng tắt ở phạm vi con luôn là «đo một phần». Dùng chung `tracking_gaps`, viết phép tính riêng thay cho `tracking_status`, để Mục tiêu viết không đổi.
- **Tiếng** là `SUM(added)` của `act_counts` với `txn_kind = 'typing'`. Không đọc `act_daily_totals.words_added`: cột đó cộng cả chữ dán (chạy thử gõ 4, dán 10 ra 14). Dòng có `scope_kind` trống lấy phạm vi của phiên.
- Phạm vi: cả Thư viện, Truyện, Quyển, Bản thảo độc lập (cộng mọi `scope_kind = 'standalone'`). Nhật ký không có số theo Quyển: tiếng tính từ `act_counts` theo Doc **đang** thuộc Quyển: Doc của Chương và bản thảo đặt trong Quyển (Chương dời đi thì số đi theo); khoảng tắt ghi của Quyển gồm của chính nó, của Truyện và Thư viện; Bản thảo độc lập nhận của Thư viện; phút trả rỗng «chưa có dữ liệu».
- **Phiên,** cùng một nghĩa ở mọi phạm vi: phiên đã khép có ít nhất một lượt gõ ở phạm vi đó, tính vào ngày bắt đầu. Khác số phiên ở Mục tiêu viết (đếm theo nơi phiên bắt đầu); ghi rõ ở chú thích hàm.
- Lệnh `jour_output_get` (query). M8 tắt vẫn đọc được phần đã ghi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 366 ngày, 10.000 phiên.
- **Ngoài miền:** phút theo Quyển; Mục tiêu viết thôi tính chữ dán ([P-C31](P-C31-muc-tieu-chi-tinh-chu-go.md)); chữ viết ở hồ sơ Wiki ([P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md), thêm sau, các số ở phiếu này là **Truyện thuần**); so giữa hai kỳ; theo tuần, tháng.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; phiên thiếu căn cứ thời lượng; khoảng tắt ghi ở phạm vi con.
- [ ] Ở ngày không có khoảng tắt ghi: phút khớp `read_goal_progress` cùng ngày, cùng phạm vi (Truyện, cả Thư viện). Bắt đầu ở Truyện A rồi sang gõ ở Truyện B: B có một phiên.
- [ ] Gõ 4, dán 10: `words` là 4. Tắt ghi một phút lúc 9 giờ, viết 1.200 tiếng lúc 20 giờ: 1.200, «đo một phần».
- [ ] Quyển 1 gõ 100, Quyển 2 gõ 50 trong một phiên: mỗi Quyển đúng số của mình.
- [ ] 10.000 phiên: số câu SQL không tăng theo số ngày; kỳ 7 ngày dưới 300 ms ở bản phát hành; 366 ngày chỉ ghi số đo. Gợi ý: lọc phiên qua `ix_act_sessions_day` từ hai ngày trước `from` rồi nối `act_counts`.
- [ ] Tắt ghi từ 0 giờ hôm nay, hỏi lúc 15 giờ: «chưa đo». Hai khoảng tắt nối nhau phủ trọn ngày: «chưa đo». Bản thảo đặt trực tiếp trong Quyển được tính.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-E34](P-E34-noi-san-luong.md)); mục tiêu theo kỳ.

## Bàn giao

Điền trước khi mở PR.

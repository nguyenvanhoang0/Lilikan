# P-G53 · Khoảng nhảy thời gian: Lilikan chỉ tự gắn khi chắc chắn, tác giả tự đánh dấu và tự quy ước

- **Tạo lúc** 2026-12-31 08:10 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Lịch.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 07:59 (câu 31 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)). Nguyên văn: «có thể thêm tác giả tự quy ước. skip 30 phút cũng là skip. Lilikan chỉ giúp tự động gắn khi chắc chắn đó là một khoảng bị skip thật.» Thay cách hiểu «quá N ngày là nhảy» ở A16. TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). Chủ dự án chốt 31/12 10:05, câu 40 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 1/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0530.md). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md). TL sửa 1/1 theo mô phỏng [#1892](https://github.com/nguyenvanhoang0/Lilikan/pull/1892). TL sửa 1/1 theo mô phỏng [#1901](https://github.com/nguyenvanhoang0/Lilikan/pull/1901).

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema, Hợp đồng, UI/UX · **Mô phỏng** #1901 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E40](P-E40-noi-man-lich.md), [P-G39](P-G39-thieu-gio-chi-tinh-tu-luc-bat.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G53`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/commands/origins.rs` | dòng 1–84 | 1–84 | 387 |
| 2 | `docs/thiet-ke/van-ban/A16-Lich-hu-cau.md` | dòng 225–245 | 225–245 | 196 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 625–873 | 625–873 | 835 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/origins.rs` | dòng 1–108 | 1–108 | 431 |

## Mục tiêu

Cảnh «Lời hẹn ở bến» ghi 4:00 đến 4:40, cảnh kế bắt đầu 5:10. Giữa hai cảnh Timeline ghi «30 phút sau»: đó là khoảng truyện không kể. Cảnh khác chưa ghi giờ cuối thì Lilikan không đoán; tác giả biết đó là chỗ nhảy thì tự bấm «Đánh dấu nhảy thời gian».

## Bất biến

1. **Chỉ tự gắn khi chắc chắn:** cảnh trước có giờ cuối **do tác giả ghi**, cảnh kế theo thứ tự kể có giờ đầu, và phần muộn nhất của cuối vẫn trước phần sớm nhất của đầu. Dài bao nhiêu cũng tính, 1 phút cũng vậy.
2. Thiếu một trong các điều trên thì không gắn, không hỏi, không thành việc. Ngoại lệ duy nhất là ca 3: tác giả đã tự đặt quy ước.
3. Nhãn không đổi giờ của cảnh nào, và không tính là lỗi hay việc phải làm.
4. Tác giả đánh dấu hay bỏ dấu bằng tay thì thắng phép tự gắn.
5. Quy ước của Truyện để trống sẵn; để trống thì mọi khoảng chắc chắn đều có nhãn, đã đặt thì chỉ khoảng dài hơn quy ước. Lilikan không đặt con số nào thay tác giả.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | «30 phút sau» |
| 2 | Cảnh trước chưa ghi giờ cuối; cảnh sau cách 5 ngày; chưa có quy ước | không gắn; giờ cuối tạm tính như nay, vẫn vẽ là «tạm tính» |
| 3 | Như ca 2, tác giả đặt quy ước «hơn 2 ngày là nhảy» | gắn «5 ngày sau», tính từ giờ đầu cảnh trước nên có chữ «khoảng»; không lấy giờ cảnh sau làm giờ cuối, và không mở việc thiếu giờ |
| 4 | Quy ước «30 phút», «2 canh giờ», theo bậc của lịch đang dùng | nhận mọi số lớn hơn 0; đổi hay xóa quy ước thì nhãn đổi theo |
| 4b | Có quy ước «hơn 2 ngày»; hai cảnh ghi đủ giờ, cách nhau 30 phút | không có nhãn: đã có quy ước thì chỉ khoảng dài hơn quy ước mới có. Nhãn tác giả tự đánh dấu vẫn hiện; xóa quy ước thì nhãn «30 phút sau» trở lại |
| 4c | Mở lại ô quy ước đã nhập «2 canh giờ»; đổi sang lịch khác | hiện lại đúng «2 canh giờ»; giữ độ dài, hiện thêm «khoảng … theo lịch này» |
| 5 | Cuối chỉ ghi tới «ngày 278», cảnh kế «ngày 280»; cảnh kế «ngày 278» | gắn «khoảng 1 ngày sau»; không gắn |
| 6 | Cảnh kế sớm hơn (hồi tưởng); cảnh kế là chỗ **quay về** sau hồi tưởng (P-G39 ca 10c); trùng giờ; cảnh ở dòng thời gian khác | không gắn |
| 7 | Giữa hai cảnh có Chương chưa chia cảnh | không gắn: Lilikan không biết Chương đó kể lúc nào. Chương chỉ có phần tiếp của cảnh trước ([P-K46](P-K46-canh-keo-sang-chuong-sau.md)) thì bỏ qua, vẫn gắn |
| 8 | Đánh dấu bằng tay giữa hai cảnh, kể cả hai cảnh chưa có giờ nào | nhãn «Nhảy thời gian», có ô ghi thêm chữ tùy ý («ba mùa lũ sau»); có Hoàn tác |
| 9 | «Bỏ nhãn này» ở chỗ tự gắn | không hiện nữa ở đúng chỗ đó, kể cả khi giờ đổi; ⋯ có «Để Lilikan tự xét» |
| 10 | Đã đánh dấu tay, rồi chen một cảnh vào giữa; dời cảnh; cất một trong hai cảnh | dấu gắn với cặp cảnh: không còn liền nhau thì ẩn, liền lại thì hiện |
| 11 | Tắt cả Thời gian thế giới và Lịch | nhãn tự gắn ẩn; nhãn đánh tay còn |
| 12 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gửi lại cùng `op_id`; kho chỉ đọc | dấu và quy ước giữ đủ; một kết quả; nút mờ kèm lý do |
| 13 | 3.000 cảnh | số câu SQL không theo số cảnh; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` gồm phần gói, và bộ thử; **một** migration ở `docs/phat-trien/sqlite/workspace/m05_cal/`; `src-tauri/src/calendar.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (lệnh ở Hợp đồng, phiếu cho phép), `docs/phat-trien/sqlite/danh_muc_ma.toml` (mã của dấu, phiếu cho phép); `app/src/lib/features/timeline/`, `features/world-time/`, `features/calendar/` (ô quy ước), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): bảng giữ dấu theo cặp (cảnh trước, cảnh kế).
- Lõi trả một danh sách khoảng nhảy theo mạch kể: cặp cảnh, độ dài nhỏ nhất, chắc chắn hay ước chừng, và nguồn (tự gắn, quy ước, tác giả). Màn không tự tính. So giờ bằng đúng phép so khoảng của [P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md).
- Quy ước dùng cột `gap_threshold_min` và `cal_origin_set` sẵn có; cùng migration thêm chỗ giữ số, bậc và lịch lúc nhập để hiện lại. So sánh vẫn theo phút. Lệnh mới: `cal_time_skip_set` { `op_id`, `context_id`, `before_scene_id`, `after_scene_id`, `mark` (`marked`, `hidden`, trống là tự xét), `note` }, trả thay đổi để Hoàn tác.
- Khoảng nhảy không là việc thiếu giờ: [P-G39](P-G39-thieu-gio-chi-tinh-tu-luc-bat.md) làm phần đó, cùng chỗ «quay về» và Chương chưa chia cảnh ở ca 6, 7.
- **Lệnh đọc** `cal_time_skip_list` { `context_id` }: danh sách ở trên, đọc được cả khi tắt Thời gian thế giới và Lịch (ca 11). `cal_time_skip_set` chỉ đòi Timeline; đặt quy ước vẫn đòi Thời gian thế giới như nay.
- Mã của dấu: `marked`, `hidden`; «tự xét» thì xóa hàng. Chữ ghi thêm chỉ giữ khi `marked`.
- Ca 3 tính từ **phần muộn nhất** của giờ đầu cảnh trước, như phép so đang có: chỉ gắn khi chắc chắn đã quá quy ước. Ca 10: Chương chưa chia cảnh xen vào giữa cũng là không còn liền nhau.
- Lịch dùng lúc nhập quy ước bị sửa độ dài bậc hay bị xóa: giữ số phút đã tính, hiện theo lịch đang dùng kèm «khoảng».
- Nhãn là một dòng chữ nhỏ giữa hai cảnh ở Timeline và cột Timeline, không phải thẻ; độ dài đọc theo lịch đang hiện. Trục thời gian thế giới giữ khoảng trống thật. Màn đặt quy ước theo [P-T24](P-T24-thiet-ke-man-su-kien.md) khi có, chưa có thì ở Bộ lịch, ghi Chỗ lệch với A16.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** tự nhận chỗ nhảy từ chữ trong bài («ba năm sau…»); quy ước riêng cho từng Quyển.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần 1: lõi và lệnh
- [ ] Phần 2: màn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 8 qua lệnh thật.
- [ ] Bộ thử của P-M89, P-G07, P-G39 đạt, trừ ca nêu ở Hợp đồng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Tự điền giờ cho cảnh.

## Bàn giao

Điền trước khi mở PR.

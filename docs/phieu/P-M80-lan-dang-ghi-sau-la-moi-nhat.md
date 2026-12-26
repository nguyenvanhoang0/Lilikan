# P-M80 · Hai lần đăng cùng ngày: lần ghi sau là mới nhất

- **Tạo lúc** 2026-12-25 17:50 (UTC+07:00)
- **Ảnh hưởng đến** tổng hợp Tiến độ của [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md), lệnh `pub_record_add`, codec `m09_pub`; phiếu nối màn Tiến độ (dự kiến).
- **Bản sửa của** Không có. Câu hỏi của [P-B55](P-B55-lenh-tauri-tien-do.md) (#741): màn gửi 12 giờ trưa cho mọi ngày đã qua, nên hai lần đăng của cùng ngày trùng giờ và lõi chọn theo ID, tức là ngẫu nhiên. chủ dự án đồng ý 25/12 17:46: lấy lần ghi sau. Sửa 25/12 (TL) theo mô phỏng #884, chủ dự án đồng ý 21:22: thêm hàm chọn mốc «Đã đăng», phạm vi của lần ghi, kiểu và dấu của độ lệch, kiểm miền ở codec. Sửa 26/12 (TL) theo báo cáo định kì #409 lượt 26/12 07:30, chủ dự án đồng ý 08:30: lần ghi tính chung cho mọi đích.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Mô phỏng** #884 đã duyệt 25/12 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M36](P-M36-codec-goi-tien-do-dang-ky.md), [P-M39](P-M39-tien-do-trung-gio-dang.md), [P-B55](P-B55-lenh-tauri-tien-do.md) đã gộp); **Mở khóa** phiếu nối màn Tiến độ (dự kiến)

## Mục lục đọc

**17 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M80`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 25–48 | 25–48 | 99 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 123–225 | 123–225 | 354 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 47–165 | 47–165 | 500 |
| 4 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 190–269 | 190–269 | 432 |
| 5 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 28–70 | 28–70 | 110 |
| 6 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 177–238 | 177–238 | 206 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/commands.rs` | dòng 140–160 | 140–160 | 77 |
| 8 | `crates/lilikan-core/src/modules/m09_pub/commands.rs` | dòng 318–352 | 318–352 | 98 |
| 9 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 31–54 | 31–54 | 137 |
| 10 | `app/src/lib/features/progress/RecordDialog.svelte` | dòng 50–135 | 50–135 | 265 |
| 11 | `docs/phat-trien/sqlite/README.md` | dòng 1–48 | 1–48 | 791 |
| 12 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 231–276 | 231–276 | 130 |
| 13 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 369–406 | 369–406 | 117 |
| 14 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 16–23 | 16–23 | 39 |
| 15 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 263–345 | 263–345 | 291 |
| 16 | `crates/lilikan-core/src/modules/m09_pub/codec/load.rs` | dòng 69–108 | 69–108 | 111 |
| 17 | `crates/lilikan-core/src/modules/m09_pub/commands.rs` | dòng 222–233 | 222–233 | 27 |


## Mục tiêu

Hôm qua tác giả đăng Chương 3 bản v1, rồi thấy lỗi nên đăng lại bản v2. Hôm nay ghi bù cả hai lần, chọn cùng ngày hôm qua, v1 trước v2 sau. Danh sách lần đăng xếp v2 trên v1, mốc «Đã đăng» theo v2, và «Bản cập nhật chờ đăng» không nêu Chương này. Sao lưu, phục hồi rồi đọc lại vẫn vậy.

## Bất biến

1. **Thứ tự lần đăng** trong cùng Chương, ngữ cảnh, ngôn ngữ, đích: **ngày đăng** giảm dần; cùng ngày thì **lần ghi** giảm dần; sau đó mới tới giờ đăng, độ sâu thay thế của P-M39, rồi ID. Ví dụ: ghi lúc 15:00 cho hôm nay, sau đó ghi thêm một lần cho cùng ngày này với giờ 12:00, thì lần ghi sau đứng trên.
2. **Ngày đăng là ngày địa phương lúc tác giả chọn**, không đổi khi mang kho sang múi giờ khác. Vì vậy lưu độ lệch múi giờ của ngày đó cùng lần đăng (A1.2 #107).
3. **Lần ghi tăng nghiêm ngặt.** Đồng hồ máy lùi hay hai lần ghi cùng mili giây thì lần ghi sau vẫn lớn hơn mọi lần đã có của cùng Chương, ngữ cảnh, ngôn ngữ, **ở mọi đích**. Tính riêng từng đích thì khi đồng hồ lùi, mốc «Đã đăng» (Bất biến 6, không có đích) đứng ở bản cũ.
4. **Hàng cũ không có lần ghi** đứng dưới hàng có lần ghi của cùng ngày; giữa chúng với nhau theo đúng thứ tự P-M39. Hàng cũ không có độ lệch thì ngày tính theo UTC.
5. **Đi theo gói.** Hai giá trị mới có trong sao lưu, phục hồi, nhập, Sao chép. Gói cũ thiếu chúng vẫn nhập được; nhập lại gói cũ sau khi đã nhập không sinh khác biệt giả.
6. **Một phép chọn dùng chung** cho bốn chỗ đọc như P-M39, **và** cho `confirm_latest_bound` (`records.rs`), hàm đặt mốc «Đã đăng» của N2. Hàm này hiện xếp riêng theo giờ đăng rồi ID; sót nó thì mốc đứng ở v1. Nó không lọc theo đích, vì mốc của N2 không có đích.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, ID của v1 lớn hơn và nhỏ hơn v2 | như Mục tiêu ở cả hai |
| 2 | Ví dụ của Bất biến 1 | lần ghi sau đứng trên |
| 3 | Ghi lần đăng của hôm kia **sau** lần đăng của hôm qua | hôm qua vẫn mới nhất |
| 4 | Đồng hồ lùi một giờ giữa hai lần ghi; hai lần ghi cùng mili giây | lần ghi sau mới nhất |
| 5 | Ghi ở UTC+07:00 cho 00:30 ngày 6, **rồi** ghi 23:30 ngày 5 | ngày 6 vẫn mới nhất dù ghi trước; đọc ở máy UTC cho cùng thứ tự |
| 6 | Gỡ rồi đăng lại cùng giờ, không có lần ghi (dữ liệu của P-M39) | sáu ca của P-M39 giữ nguyên |
| 7 | Hàng cũ và hàng mới cùng ngày | hàng mới đứng trên |
| 8 | Sao lưu rồi phục hồi; nhập vào kho trống; Sao chép Truyện | thứ tự như kho nguồn |
| 9 | Nhập gói chụp trước phiếu này, nhập lại lần hai | được; không mục nào phải chọn |
| 10 | Kho và gói cùng một lần đăng, khác giờ ghi | một **đích đăng** khác nhau, chọn Giữ hay Lấy cho cả đích như nay |
| 11 | Gửi lại `pub_record_add` cùng `op_id`; cùng `op_id` nhưng khác độ lệch | ID cũ, giờ ghi không đổi; `conflict.state` |
| 12 | Độ lệch ngoài −840…840 phút; ngày mai | `input.invalid` (`tz_offset_min`, `published_utc_ms`), không ghi; gói mang độ lệch ngoài miền thì `io.unreadable` |
| 13 | Migration trên kho có sẵn lần đăng | mọi hàng nguyên, đọc như ca 6 |
| 14 | Đăng v1 lên đích A, đồng hồ lùi một giờ, đăng v2 lên đích B cùng ngày | mốc «Đã đăng» của N2 theo v2 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` và bộ thử; migration `docs/phat-trien/sqlite/workspace/m09_pub/0002_*.sql`, mục sổ chủ sinh bằng `kiem_tra.py --tao-so`; bộ thử adapter và kiểu TS sinh lại. Không lệnh mới, không sửa màn.

## Hợp đồng

- `pub_records` thêm `recorded_utc_ms INTEGER`, `tz_offset_min INTEGER`, cả hai trống được. Ghi mới luôn điền cả hai. `recorded_utc_ms` là số lớn hơn giữa `now` và (lớn nhất của cùng Chương, ngữ cảnh, ngôn ngữ, ở mọi đích, tính cả lần gỡ, chỉ hàng `edition_id` trống) + 1, cộng không tràn số.
- Migration chặn miền −840…840 bằng `CHECK` (trống được). Ngày địa phương tính bằng phép chia làm tròn xuống, đúng cả với giờ trước 1970.
- `NewPublication`, `PubRecordAddReq` thêm `tz_offset_min` bắt buộc (phút cộng vào UTC để ra giờ địa phương, như `read_goal_progress`; UTC+07:00 là `+420`, **ngược dấu** `Date.getTimezoneOffset()` của JS), kiểu `i32`. Hiện chưa màn nào gọi `pub_record_add` nên không cần giữ dạng cũ.
- `Publication`, `PubRecord` trả thêm `recorded_utc_ms`, `tz_offset_min` (trống được) để màn hiện đúng ngày.
- Codec: hai khóa mới vắng thì hiểu là trống. Khi so hai bản ghi, vắng và trống là một. Giữ `codec_version: 1`: app chưa phát hành, không cần bản cũ đọc được gói mới.
- Gửi lại: so độ lệch **trước** khi kiểm miền, và không đụng `recorded_utc_ms`.
- Mốc «Đã đăng» của N2 vẫn lấy `now`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06.
- Ngoài miền: sửa ngày của lần đăng đã ghi; hai máy cùng ghi rồi mới gộp gói (theo giờ ghi của mỗi máy).

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ, DDL
- [x] Ca đỏ theo Bảng ca
- [x] Migration, ghi, thứ tự, codec
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bốn ca của Bảng ca đạt; ca 1 (một trong hai thứ tự ID), 2, 4, 5, 7, 14 đỏ trước khi sửa; ca 3, 6 là hồi quy.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nối màn Tiến độ; gỡ và đăng lại; lịch đăng.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 17/17 mục phiếu, tiếp tục 5/5, Rust 1/1, TS 1/1. Đọc thêm mẫu PR để điền, SO_HUU và danh mục để kiểm phạm vi, bộ thử M9 và adapter để dùng kho thật, codec.rs (Table::read) để giữ dạng gói cũ, activity.rs (ca đổi Doc) để xác định lỗi ngoài M9, setup_env.sh và quick_check.py để kiểm phụ thuộc và giới hạn thời gian.
- **Đã xong** 14 ca. Migration 0002 giữ hàng cũ, sổ chủ sinh lại không đổi. Bốn chỗ đọc và N2 dùng chung thứ tự. Codec v1 giữ dữ liệu qua phục hồi, nhập, Sao chép. Đã sinh kiểu TS.
  - Điều kiện 1 đạt. Tại i64::MAX, gửi lại giữ ID và giờ ghi, ghi mới trả conflict.state trước khi ghi, mốc N2 giữ nguyên.
  - Điều kiện 2 đạt. Mở lại ở UTC giữ +420 và ngày 6, 5. Cùng ngày 6, 00:15 ghi sau đứng trước 00:30. Đổi A sang B, lùi một giờ, N2 trỏ đúng revision v2 và lấy now.
- **Kiểm** Ca 1, 2, 4, 5, 7, 14 đỏ trên mã cũ. Ca 3, 6 hồi quy. M9 120/120, adapter 5/5. fmt, Clippy, SQLite, hợp đồng, mọi check_*.py, pnpm check, lint, format:check và node --test đạt. quick_check quá 900 giây ở cargo test, chạy đủ theo crate đạt (lõi 2.430, Tauri 307 chạy tuần tự, WebView2 không có ca Linux).
- **Còn mở** Ca activity.rs:517 từng thiếu quãng Doc A khi chạy đồng thời, đạt khi chạy tuần tự. Không sửa ngoài phiếu.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn. TL đã chốt trường hợp chạm trần trên #920.

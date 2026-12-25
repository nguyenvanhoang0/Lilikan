# P-M80 · Hai lần đăng cùng ngày: lần ghi sau là mới nhất

- **Tạo lúc** 2026-12-25 17:50 (UTC+07:00)
- **Ảnh hưởng đến** tổng hợp Tiến độ của [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md), lệnh `pub_record_add`, codec `m09_pub`; phiếu nối màn Tiến độ (dự kiến).
- **Bản sửa của** Không có. Câu hỏi của [P-B55](P-B55-lenh-tauri-tien-do.md) (#741): màn gửi 12 giờ trưa cho mọi ngày đã qua, nên hai lần đăng của cùng ngày trùng giờ và lõi chọn theo ID, tức là ngẫu nhiên. chủ dự án đồng ý 25/12 17:46: lấy lần ghi sau.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M36](P-M36-codec-goi-tien-do-dang-ky.md), [P-M39](P-M39-tien-do-trung-gio-dang.md), [P-B55](P-B55-lenh-tauri-tien-do.md) đã gộp); **Mở khóa** phiếu nối màn Tiến độ (dự kiến)

## Mục lục đọc

**11 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M80`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 30–50 | 30–50 | 94 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 114–215 | 114–215 | 347 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 40–140 | 40–140 | 515 |
| 4 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 195–262 | 195–262 | 391 |
| 5 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 28–70 | 28–70 | 110 |
| 6 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 185–260 | 185–260 | 255 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/commands.rs` | dòng 140–160 | 140–160 | 77 |
| 8 | `crates/lilikan-core/src/modules/m09_pub/commands.rs` | dòng 318–352 | 318–352 | 98 |
| 9 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 36–52 | 36–52 | 100 |
| 10 | `app/src/lib/features/progress/RecordDialog.svelte` | dòng 50–135 | 50–135 | 265 |
| 11 | `docs/phat-trien/sqlite/README.md` | dòng 1–48 | 1–48 | 791 |


## Mục tiêu

Hôm qua tác giả đăng Chương 3 bản v1, rồi thấy lỗi nên đăng lại bản v2. Hôm nay ghi bù cả hai lần, chọn cùng ngày hôm qua, v1 trước v2 sau. Danh sách lần đăng xếp v2 trên v1, mốc «Đã đăng» theo v2, và «Bản cập nhật chờ đăng» không nêu Chương này. Sao lưu, phục hồi rồi đọc lại vẫn vậy.

## Bất biến

1. **Thứ tự lần đăng** trong cùng Chương, ngữ cảnh, ngôn ngữ, đích: **ngày đăng** giảm dần; cùng ngày thì **lần ghi** giảm dần; sau đó mới tới giờ đăng, độ sâu thay thế của P-M39, rồi ID. Ví dụ: ghi lúc 15:00 cho hôm nay, sau đó ghi thêm một lần cho cùng ngày này với giờ 12:00, thì lần ghi sau đứng trên.
2. **Ngày đăng là ngày địa phương lúc tác giả chọn**, không đổi khi mang kho sang múi giờ khác. Vì vậy lưu độ lệch múi giờ của ngày đó cùng lần đăng (A1.2 #107).
3. **Lần ghi tăng nghiêm ngặt.** Đồng hồ máy lùi hay hai lần ghi cùng mili giây thì lần ghi sau vẫn lớn hơn mọi lần đã có của cùng khóa ở Bất biến 1.
4. **Hàng cũ không có lần ghi** đứng dưới hàng có lần ghi của cùng ngày; giữa chúng với nhau theo đúng thứ tự P-M39. Hàng cũ không có độ lệch thì ngày tính theo UTC.
5. **Đi theo gói.** Hai giá trị mới có trong sao lưu, phục hồi, nhập, Sao chép. Gói cũ thiếu chúng vẫn nhập được; nhập lại gói cũ sau khi đã nhập không sinh khác biệt giả.
6. **Một phép chọn dùng chung** cho bốn chỗ đọc như P-M39.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, ID của v1 lớn hơn và nhỏ hơn v2 | như Mục tiêu ở cả hai |
| 2 | Ví dụ của Bất biến 1 | lần ghi sau đứng trên |
| 3 | Ghi lần đăng của hôm kia **sau** lần đăng của hôm qua | hôm qua vẫn mới nhất |
| 4 | Đồng hồ lùi một giờ giữa hai lần ghi; hai lần ghi cùng mili giây | lần ghi sau mới nhất |
| 5 | Ghi ở UTC+07:00 cho 23:30 ngày 5 và 00:30 ngày 6 | hai ngày khác nhau; đọc ở máy UTC cho cùng thứ tự |
| 6 | Gỡ rồi đăng lại cùng giờ, không có lần ghi (dữ liệu của P-M39) | sáu ca của P-M39 giữ nguyên |
| 7 | Hàng cũ và hàng mới cùng ngày | hàng mới đứng trên |
| 8 | Sao lưu rồi phục hồi; nhập vào kho trống; Sao chép Truyện | thứ tự như kho nguồn |
| 9 | Nhập gói chụp trước phiếu này, nhập lại lần hai | được; không mục nào phải chọn |
| 10 | Kho và gói cùng một lần đăng, khác giờ ghi | một mục khác nhau, theo lựa chọn Giữ hay Lấy như nay |
| 11 | Gửi lại `pub_record_add` cùng `op_id`; cùng `op_id` nhưng khác độ lệch | ID cũ, giờ ghi không đổi; `conflict.state` |
| 12 | Độ lệch ngoài −840…840 phút; ngày mai | `input.invalid` (`tz_offset_min`, `published_utc_ms`), không ghi |
| 13 | Migration trên kho có sẵn lần đăng | mọi hàng nguyên, đọc như ca 6 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` và bộ thử; migration `docs/phat-trien/sqlite/workspace/m09_pub/0002_*.sql`, mục sổ chủ sinh bằng `kiem_tra.py --tao-so`; bộ thử adapter và kiểu TS sinh lại. Không lệnh mới, không sửa màn.

## Hợp đồng

- `pub_records` thêm `recorded_utc_ms INTEGER`, `tz_offset_min INTEGER`, cả hai trống được. Ghi mới luôn điền cả hai. `recorded_utc_ms` là số lớn hơn giữa `now` và (lớn nhất của cùng khóa) + 1.
- `NewPublication`, `PubRecordAddReq` thêm `tz_offset_min` bắt buộc (phút cộng vào UTC để ra giờ địa phương, như `read_goal_progress`). Hiện chưa màn nào gọi `pub_record_add` nên không cần giữ dạng cũ.
- `PubRecord` trả thêm `recorded_utc_ms`, `tz_offset_min` (trống được) để màn hiện đúng ngày.
- Codec: hai khóa mới vắng thì hiểu là trống. Khi so hai bản ghi, vắng và trống là một.
- Mốc «Đã đăng» của N2 vẫn lấy `now`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06.
- Ngoài miền: sửa ngày của lần đăng đã ghi; hai máy cùng ghi rồi mới gộp gói (theo giờ ghi của mỗi máy).

## Tiến độ

- [ ] Kế hoạch: bất biến → ca đỏ, DDL
- [ ] Ca đỏ theo Bảng ca
- [ ] Migration, ghi, thứ tự, codec
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười ba ca của Bảng ca đạt; ca 1 (một trong hai thứ tự ID), 2, 4, 5, 7 đỏ trước khi sửa; ca 3, 6 là hồi quy.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nối màn Tiến độ; gỡ và đăng lại; lịch đăng.

## Bàn giao

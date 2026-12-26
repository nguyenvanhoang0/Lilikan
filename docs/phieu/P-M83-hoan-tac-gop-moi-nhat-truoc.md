# P-M83 · Chỉ hoàn tác được lượt gộp mới nhất vào cùng một hồ sơ

- **Tạo lúc** 2026-12-25 21:27 (UTC+07:00)
- **Ảnh hưởng đến** `undo_merge` của M2; phiếu nối gộp hồ sơ (dự kiến).
- **Bản sửa của** Không có. Câu hỏi của [P-M65](P-M65-gop-ho-so-chuyen-menh-de.md) (#860), người duyệt đã chạy lại. chủ dự án đồng ý 25/12 21:22: cho hoàn tác theo thứ tự ngược, đặt phép kiểm ở lõi để mọi chỗ gọi đều đúng. Sửa 26/12 (TL) theo mô phỏng #906, chủ dự án đồng ý 08:30: chốt cách biết lượt gộp nào sau, `detail` và thứ tự kiểm.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Mô phỏng** #906 đã duyệt 26/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md), [P-M65](P-M65-gop-ho-so-chuyen-menh-de.md) đã gộp); **Mở khóa** phiếu nối gộp hồ sơ (dự kiến)

## Mục lục đọc

**8 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M83`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 72–135 | 72–135 | 198 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 204–290 | 204–290 | 314 |
| 3 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 151–166 | 151–166 | 79 |
| 4 | `crates/lilikan-core/tests/profile_merge_propositions.rs` | dòng 632–660 | 632–660 | 111 |
| 5 | `crates/lilikan-core/tests/profile_merge.rs` | dòng 358–373 | 358–373 | 50 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 135–165 | 135–165 | 62 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 348–357 | 348–357 | 33 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 168–192 | 168–192 | 51 |


## Mục tiêu

«Bà Ba» và «Bà Tư» cùng vai «biết» trong một mệnh đề. Tác giả gộp Bà Ba vào Hạnh, rồi gộp Bà Tư vào Hạnh. Hoàn tác lượt đầu trước: app từ chối và nói phải hoàn tác lượt của Bà Tư trước; không gì đổi. Hoàn tác Bà Tư rồi Bà Ba thì mọi thứ về như đầu.

Hiện nay hoàn tác lượt đầu trước vẫn chạy: Hạnh mất vai «biết» dù Bà Tư còn đang gộp trong Hạnh, không có lời báo nào, và lượt sau không hoàn tác được nữa.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | từ chối, kho không đổi; theo thứ tự ngược thì về như đầu |
| 2 | Hai lượt gộp vào hai hồ sơ khác nhau | hoàn tác thứ tự nào cũng được |
| 3 | Hai lượt gộp cùng mili giây; đồng hồ lùi giữa hai lượt | vẫn biết đúng lượt sau; `merged_utc_ms` của lượt sau lớn hơn |
| 4 | Lượt sau đã hoàn tác | hoàn tác được lượt trước |
| 5 | Gộp C vào B, rồi B vào A; hoàn tác lượt đầu trước | từ chối như hiện nay (hồ sơ đích không còn dùng) |
| 6 | Gửi lại lượt hoàn tác đã thành công, khi sau đó có lượt gộp mới vào cùng hồ sơ | thành công, không ghi |
| 7 | Hai lượt gộp không mô-đun nào có gì để chuyển | vẫn theo thứ tự ngược |
| 8 | Sao lưu, phục hồi giữa hai lượt và lúc hoàn tác; nhập gói vào kho trống, hai hồ sơ bị gộp có ID ngược thứ tự gộp | như ca 1 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` và bộ thử; thêm ca ở `crates/lilikan-core/tests/profile_merge*.rs`. Không migration, không lệnh Tauri, không mã lỗi mới.

## Hợp đồng

- `undo_merge_with_hooks`: còn lượt gộp **chưa hoàn tác**, ghi sau, có cùng `kept_profile_id` thì trả `conflict.state`, `detail` là `merge_id` phải hoàn tác trước. Kiểm trước khi gọi điểm nối nào, và sau phép kiểm «đã hoàn tác rồi».
- **Lượt nào ghi sau (TL chốt):** khi gộp, ghi `merged_utc_ms` là số lớn hơn giữa `now` và (lớn nhất của cùng `kept_profile_id`, tính cả lượt đã hoàn tác) + 1, cộng không tràn số. Lượt sau vì vậy luôn lớn hơn, và thứ tự đi theo sao lưu, gói, Sao chép mà không đổi schema hay định dạng gói. Không dùng `rowid`: nhập gói ghi lại theo ID nên đảo thứ tự. Giờ của sự kiện vẫn là `now`.
- Hai lượt cũ trùng số thì xếp tiếp theo `merge_id`.
- `detail` chỉ gồm ID dạng gạch nối, để giao diện đọc thẳng. Phép kiểm đứng sau `require_mergeable` và `require_wiki_enabled`, nên ca 5 và khi Wiki tắt vẫn trả lỗi như nay.
- Lượt đã hoàn tác lệch thứ tự từ trước phiếu này: không sửa lại.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 100 lượt gộp vào một hồ sơ.
- Ngoài miền: hoàn tác lệch thứ tự; thứ tự thật của các lượt cũ trùng `merged_utc_ms`.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phép kiểm thứ tự
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Tám ca của Bảng ca đạt; ca 1, 3, 7, 8 đỏ trước khi sửa.
- [x] Bộ thử gộp hiện có đạt; ca nào đang hoàn tác lệch thứ tự thì liệt kê ở PR trước khi đổi.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #925, duyệt vòng 1 Đạt, CI xanh, gộp `5f19dfe` 26/12)

## Không làm

Nối lệnh gộp, hộp thoại và câu chữ cho tác giả.

## Bàn giao

- **Đã đọc 12/12 mục bước + 8/8 mục phiếu**, thêm 1/1 mục Rust. Ngoài mục lục, tra SO_HUU.toml, danh mục và mẫu PR để kiểm phạm vi, lỗi, lệnh và bàn giao. Đọc quyết định #906, #917 để đối chiếu thứ tự. Xem thêm lifecycle.rs (require_mergeable, read_merge), profile.rs (giờ sự kiện), DDL core_events và helper trong package_tests.rs, profile_merge*.rs để kiểm lỗi cũ, ảnh dữ liệu và đường phục hồi, nhập gói thật.
- **Đã xong** — Mỗi đích có mốc gộp tăng dần kể cả sau hoàn tác. Gỡ sai thứ tự trả conflict.state kèm UUID lượt mới nhất còn hiệu lực trước khi gọi điểm nối. Nhật ký cũ trùng mốc phân thứ tự theo ID. Giữ giờ sự kiện, định dạng gói và hành vi gửi lại.
- **Kiểm** — Ca 1, 3, 7, 8 và biên tràn đỏ trên mã cũ, xanh sau sửa. Ca 2, 4, 5, 6 hồi quy xanh từ đầu. Không đổi kỳ vọng ca cũ. Đạt fmt, Clippy, cargo test (2.727 đạt, 7 bỏ qua), hai bộ kiểm đặc tả, mọi tools/check_*.py và ba lệnh pnpm. Máy thiếu sudo, dùng Rust và thư viện Tauri trong thư mục tạm. Đã khắc phục lỗi liên kết GTK của quick_check bằng cách nối đúng thư viện hệ thống và chạy lại cargo test đầy đủ.
- **Còn mở** — Theo dõi CI trên PR #925. Không suy đoán thứ tự thật của lượt cũ trùng mốc, không sửa lịch sử đã gỡ lệch.
- **Tiêu hao** — 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** — Khi mốc lớn nhất đã bằng i64::MAX, không còn số lớn hơn. Có đồng ý từ chối gộp bằng conflict.state và giữ nguyên kho như bộ thử không?

# P-M83 · Chỉ hoàn tác được lượt gộp mới nhất vào cùng một hồ sơ

- **Tạo lúc** 2026-12-25 21:27 (UTC+07:00)
- **Ảnh hưởng đến** `undo_merge` của M2; phiếu nối gộp hồ sơ (dự kiến).
- **Bản sửa của** Không có. Câu hỏi của [P-M65](P-M65-gop-ho-so-chuyen-menh-de.md) (#860), người duyệt đã chạy lại. chủ dự án đồng ý 25/12 21:22: cho hoàn tác theo thứ tự ngược, đặt phép kiểm ở lõi để mọi chỗ gọi đều đúng.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md), [P-M65](P-M65-gop-ho-so-chuyen-menh-de.md) đã gộp); **Mở khóa** phiếu nối gộp hồ sơ (dự kiến)

## Mục lục đọc

**5 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M83`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 72–135 | 72–135 | 198 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 204–290 | 204–290 | 314 |
| 3 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 151–166 | 151–166 | 79 |
| 4 | `crates/lilikan-core/tests/profile_merge_propositions.rs` | dòng 632–660 | 632–660 | 111 |
| 5 | `crates/lilikan-core/tests/profile_merge.rs` | dòng 358–373 | 358–373 | 50 |


## Mục tiêu

«Bà Ba» và «Bà Tư» cùng vai «biết» trong một mệnh đề. Tác giả gộp Bà Ba vào Hạnh, rồi gộp Bà Tư vào Hạnh. Hoàn tác lượt đầu trước: app từ chối và nói phải hoàn tác lượt của Bà Tư trước; không gì đổi. Hoàn tác Bà Tư rồi Bà Ba thì mọi thứ về như đầu.

Hiện nay hoàn tác lượt đầu trước vẫn chạy: Hạnh mất vai «biết» dù Bà Tư còn đang gộp trong Hạnh, không có lời báo nào, và lượt sau không hoàn tác được nữa.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | từ chối, kho không đổi; theo thứ tự ngược thì về như đầu |
| 2 | Hai lượt gộp vào hai hồ sơ khác nhau | hoàn tác thứ tự nào cũng được |
| 3 | Hai lượt gộp cùng mili giây; đồng hồ lùi giữa hai lượt | vẫn biết đúng lượt sau |
| 4 | Lượt sau đã hoàn tác | hoàn tác được lượt trước |
| 5 | Gộp C vào B, rồi B vào A; hoàn tác lượt đầu trước | từ chối như hiện nay (hồ sơ đích không còn dùng) |
| 6 | Gửi lại lượt hoàn tác đã thành công, khi sau đó có lượt gộp mới vào cùng hồ sơ | thành công, không ghi |
| 7 | Hai lượt gộp không mô-đun nào có gì để chuyển | vẫn theo thứ tự ngược |
| 8 | Sao lưu, phục hồi giữa hai lượt và lúc hoàn tác | như ca 1 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` và bộ thử; thêm ca ở `crates/lilikan-core/tests/profile_merge*.rs`. Không migration, không lệnh Tauri, không mã lỗi mới.

## Hợp đồng

- `undo_merge_with_hooks`: còn lượt gộp **chưa hoàn tác**, ghi sau, có cùng `kept_profile_id` thì trả `conflict.state`, `detail` là `merge_id` phải hoàn tác trước. Kiểm trước khi gọi điểm nối nào, và sau phép kiểm «đã hoàn tác rồi».
- Lượt nào ghi sau không được chỉ dựa vào `merged_utc_ms` (ca 3). Người làm chọn cách phân định chịu được cả phục hồi và nhập gói (ca 8), ghi lý do ở Bàn giao; cần đổi schema hay định dạng gói thì dừng, hỏi TL.
- Lượt đã hoàn tác lệch thứ tự từ trước phiếu này: không sửa lại.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 100 lượt gộp vào một hồ sơ.
- Ngoài miền: hoàn tác lệch thứ tự.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phép kiểm thứ tự
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Tám ca của Bảng ca đạt; ca 1, 3, 7, 8 đỏ trước khi sửa.
- [ ] Bộ thử gộp hiện có đạt; ca nào đang hoàn tác lệch thứ tự thì liệt kê ở PR trước khi đổi.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nối lệnh gộp, hộp thoại và câu chữ cho tác giả.

## Bàn giao

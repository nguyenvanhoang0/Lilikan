# P-M82 · Gộp hồ sơ giữ được giá trị theo mốc của quan hệ trùng

- **Tạo lúc** 2026-12-25 21:27 (UTC+07:00)
- **Ảnh hưởng đến** điểm nối gộp hồ sơ, `m03_rel`, `m07_facts`; đọc quan hệ tại mốc của [P-M68](P-M68-quan-he-tai-moc.md); 9-7.
- **Bản sửa của** Không có. Câu 1 của lượt duyệt #861, người duyệt đã chạy thử đúng ca. chủ dự án đồng ý 25/12 21:22. Bổ sung cho [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md). Sửa 26/12 (TL) theo mô phỏng #903, chủ dự án đồng ý 08:30: M6 vào phạm vi, quan hệ được giữ, thế nào là khoảng chồng nhau, nhật ký khi bước một của M7 trống.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #903 đã duyệt 26/12 · **Trạng thái** xong · **Nhận** Nam349256 (PR #932 gộp `2ec4c352`, 28/12)
- **Cần có trước** — ([P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) đã gộp #731, [P-M68](P-M68-quan-he-tai-moc.md) đã gộp #861); **Mở khóa** 9-7, phiếu nối gộp hồ sơ (dự kiến)

## Mục lục đọc

**13 mục · khoảng 3.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M82`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–28 | 1–28 | 148 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 8–95 | 8–95 | 264 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 100–185 | 100–185 | 260 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 186–225 | 186–225 | 143 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 45–276 | 45–276 | 700 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 100–150 | 100–150 | 139 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 84–132 | 84–132 | 167 |
| 8 | `docs/phat-trien/sqlite/workspace/m07_moc/0001_khoi_tao.sql` | dòng 46–67 | 46–67 | 149 |
| 9 | `docs/phieu/P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md` | dòng 34–46 | 34–46 | 550 |
| 10 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 90–118 | 90–118 | 173 |
| 11 | `crates/lilikan-core/src/modules/m06_prop/merge.rs` | dòng 440–469 | 440–469 | 93 |
| 12 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 134–197 | 134–197 | 238 |
| 13 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 219–275 | 219–275 | 177 |


## Mục tiêu

Ông Sáu và Hạnh cùng «trung thành với» Cha Hạnh, Chương 9 đến 13. Chỉ quan hệ của Ông Sáu có giá trị «cất trong áo». Gộp Ông Sáu vào Hạnh: hai quan hệ trùng nhau nên một bị Lưu trữ, và tra ở Chương 10 **vẫn** ra «cất trong áo». Hoàn tác gộp thì giá trị về lại quan hệ của Ông Sáu.

Hiện nay tra ra ô trống, không có lời báo nào; hàng giá trị còn trong kho nhưng gắn với quan hệ đã Lưu trữ.

## Bất biến

1. **Không giá trị nào bị khuất.** Quan hệ bị Lưu trữ **vì trùng** thì mọi giá trị theo mốc của nó chuyển sang quan hệ được giữ, trong cùng giao dịch gộp.
2. **Không sửa giá trị.** Chỉ đổi quan hệ mà hàng thuộc về; chữ, biên và căn cứ giữ nguyên.
3. **Trùng hẳn thì bỏ qua:** hàng có cùng giá trị và cùng khoảng với hàng sẵn có ở quan hệ được giữ thì để yên ở quan hệ cũ, như cách gộp dữ kiện của P-M57.
4. **Khác nhau thì giữ cả hai.** Hai giá trị khác nhau, cùng ngữ cảnh và cùng dòng (`line_id`), khoảng chồng nhau: đọc ra «Cần đối chiếu» theo luật sẵn có, và ID quan hệ được giữ có trong `needs_review`, không lặp. Khoảng tính nửa mở như `coverage_at` của M7, nên hai khoảng nối đuôi nhau là rời nhau. Không đủ căn cứ để biết rời nhau (Timeline tắt, mốc đã mất, biên theo sự kiện hay thời gian thế giới) thì **vẫn** đưa vào `needs_review`.
5. **Hoàn tác trả đúng hàng.** Hàng đã đổi sau khi gộp thì `conflict.state`, quay lui cả lượt, như các phần khác.
6. **Không phụ thuộc thứ tự điểm nối** mà adapter truyền. Nhật ký gộp cũ, không có phần mới, vẫn hoàn tác được.
7. Quan hệ bị Lưu trữ vì tự trỏ chính nó thì không có quan hệ được giữ: giá trị ở yên cùng quan hệ đó. Quan hệ đã ở Lưu trữ từ trước lượt gộp cũng vậy.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Cả hai quan hệ có giá trị, khoảng rời nhau (gồm Chương 9–10 và 11–13) | quan hệ được giữ có đủ hai; không vào `needs_review` |
| 3 | Cả hai có giá trị khác nhau, khoảng chồng nhau; làm lại khi Timeline tắt | «Cần đối chiếu»; có trong `needs_review` ở cả hai lần |
| 4 | Cả hai có giá trị giống hệt | một giá trị; hoàn tác đúng như đầu |
| 5 | Quan hệ không trùng, chỉ đổi đầu | giá trị đi theo quan hệ, không hàng nào bị ghi |
| 6 | Quan hệ thành tự trỏ | giá trị ở yên; khôi phục khi hoàn tác |
| 7 | Quan hệ không hướng, trùng theo chiều ngược | như ca 1 |
| 8 | Hai ngữ cảnh | mỗi ngữ cảnh một quan hệ được giữ, không lẫn |
| 9 | Đổi thứ tự điểm nối | cùng kết quả |
| 10 | Sửa giá trị vừa chuyển rồi hoàn tác | `conflict.state`, không gì đổi |
| 11 | Gộp nối tiếp A vào B, B vào C, rồi hoàn tác ngược lại | như đầu |
| 12 | Hoàn tác lượt gộp ghi trước phiếu này | như hiện nay |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/profile_merge.rs` (ngoại lệ làn TL, phiếu cho phép), `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs`, `crates/lilikan-core/src/modules/m07_facts/merge.rs`, `crates/lilikan-core/src/modules/m06_prop/merge.rs` (chỉ một dòng cho trường mới của `MergePart`), `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` và bộ thử; `crates/lilikan-core/tests/profile_merge.rs`. Không migration, không lệnh Tauri.

## Hợp đồng

- M3 biết cặp (quan hệ được giữ, quan hệ bị Lưu trữ), M7 là chủ ghi giá trị; hai mô-đun không import nhau, nên cặp này đi qua hợp đồng gộp. **Hướng TL nghiêng:** `MergePart` trả thêm danh sách cặp; điểm nối có thêm một bước thứ hai, mặc định không làm gì, chạy sau khi **mọi** phần đã xong bước một và nhận toàn bộ cặp. Người làm được chọn cách khác nếu giữ đủ Bất biến, nêu ở kế hoạch.
- Có nhiều quan hệ trùng để giữ thì ưu tiên quan hệ sẵn có của hồ sơ giữ lại, rồi tới `relation_id` nhỏ nhất; không theo thứ tự SQLite trả về.
- Bước một của M7 không có dữ kiện hồ sơ nào đổi thì trả nhật ký trống và không vào `order` (đúng ca 1). M2 phải nối nhật ký của bước hai vào `parts["m07_moc"]`, chưa có thì thêm cả vào `order`, để hoàn tác thấy nó.
- Nhật ký giữ đủ cột của `moc_relation_states`, gồm năm cột thêm ở `0002`: `start_anchor_id`, `start_binding_no`, `end_anchor_id`, `end_binding_no`, `line_id`.
- Phần nhật ký của M7 giữ dạng mảng như nay: `older_merge_log_still_undoes` phải đạt.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 200 quan hệ mỗi hồ sơ, 1.000 giá trị.
- Ngoài miền: sửa các lượt gộp đã làm trước phiếu; biên theo sự kiện, thời gian thế giới.

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ, hình dạng hợp đồng
- [x] Ca đỏ theo Bảng ca
- [x] Hợp đồng, M3, M7
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt; ca 1, 2, 3, 7, 8 đỏ trước khi sửa.
- [x] Bộ thử gộp của M2, M3, M6, M7 đạt, không sửa kỳ vọng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri và hộp gộp hồ sơ; đổi luật đọc quan hệ tại mốc.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 13/13 mục phiếu và 1/1 mục Rust. Ngoài mục lục, đã xem quyết định ở #903 và #932 để đối chiếu ca 3, SO_HUU.toml để kiểm phạm vi, mẫu PR để bàn giao. Xem thêm phần đầu M7 merge.rs, chữ ký relations_at, RelationReader và bộ thử profile_merge.rs để dùng lại biên, đường đọc và dữ liệu thử.
- **Đã xong** M3 chọn quan hệ giữ theo ngữ cảnh và thứ tự ưu tiên. M2 chuyển các cặp sau lượt đầu. M7 chỉ đổi chủ hàng, bỏ qua hàng trùng hẳn, báo một lần khi không chứng minh được hai khoảng rời nhau và kiểm đủ ảnh hàng lúc hoàn tác. Giữ dạng mảng nhật ký cũ. Đã đồng bộ main và giữ ca P-M83.
- **Kiểm** Đủ 12 ca. Chín bài đỏ trên mã cũ đã xanh, các ca 4–6 và 12 là hồi quy. Ca 3 kiểm hai hàng và đúng một ID khi Timeline tắt, bật lại tra ra «Cần đối chiếu». Bộ profile_merge đạt 66/66. Cargo fmt, Clippy, cargo test --no-fail-fast, kiểm SQLite, hợp đồng, mọi tools/check_*.py và ba lệnh pnpm đều đạt cục bộ.
- **Còn mở** Xin duyệt vòng 1. Theo TL, lỗi Windows b33_native_close_latency ngoài phiếu. Theo dõi CI trên #932.
- **Tiêu hao** 3 phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo.
- **Câu hỏi cho chủ dự án** Không còn.

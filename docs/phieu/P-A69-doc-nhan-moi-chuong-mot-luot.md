# P-A69 · Đọc nhãn mọi Chương và loại Chương của Truyện trong một lượt

- **Tạo lúc** 2026-12-25 09:40 (UTC+07:00)
- **Ảnh hưởng đến** `n2_library`; nút nhãn trên dòng Chương, trang Tiến độ, hộp Dời và Gom (phiếu nối, dự kiến).
- **Bản sửa của** Không có. Thấy khi viết [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md): `lib_progress_get` chỉ đọc một Chương, và chưa lệnh nào trả cách đánh số của loại Chương, nên màn của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) chưa có nguồn. Hoàn tác nhãn thuộc [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md). Chủ dự án đồng ý 25/12 09:36. Sửa 25/12 (TL) theo mô phỏng #845, chủ dự án đồng ý 15:37: bỏ kế thừa nhánh cha khỏi ca 8, định nghĩa bản lưu mới nhất, ghi rõ trường nào trống được.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Mô phỏng** #845 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md) đã gộp #629); **Mở khóa** nối nhãn Chương (dự kiến, sau [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md), [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md))

## Mục lục đọc

**11 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A69`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 90–181 | 90–181 | 397 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/progress_commands.rs` | dòng 62–87 | 62–87 | 68 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 430–487 | 430–487 | 160 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 185–216 | 185–216 | 135 |
| 5 | `crates/lilikan-core/src/foundation/n4_versions/relocation.rs` | dòng 15–53 | 15–53 | 159 |
| 6 | `app/src/lib/features/structure/structure.ts` | dòng 8–54 | 8–54 | 207 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/storage.rs` | dòng 62–87 | 62–87 | 102 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/write_order.rs` | dòng 9–16 | 9–16 | 36 |
| 9 | `crates/lilikan-core/src/foundation/n4_versions/create.rs` | dòng 64–103 | 64–103 | 119 |
| 10 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 47–56 | 47–56 | 65 |
| 11 | `crates/lilikan-core/src/foundation/n2_library/tests/updates.rs` | dòng 306–345 | 306–345 | 147 |


## Mục tiêu

«Mùa gió chướng» có 500 Chương. Trang Quyển gọi một lượt và biết với từng Chương: đang mang những mốc nào, ở bản lưu nào, bản lưu mới nhất là bản nào. Chương 12 có Xong nháp ở một bản cũ hơn bản mới nhất thì màn ghi được «có bản mới hơn».

## Bất biến

1. **Cùng kết quả với đọc lẻ.** Mốc của mỗi Chương bằng đúng `current_progress` với cùng nhánh và ngôn ngữ của Doc chính.
2. **Một giao dịch, số câu SQL không tăng theo số Chương.**
3. **«Bản lưu mới nhất»** là đầu bản chính theo N4 ở nhánh đó, lấy bản **có ghi nội dung** (`is_content_write = 1`) gần nhất của phiên bản chính, theo thứ tự ghi của N4. Khôi phục về đúng nội dung đang có không sinh bản mới nhất khác. Phiên bản vừa tạo từ bản khác mà chưa viết gì, và Chương chỉ có bản trắng lúc tạo, thì trống.
4. **Chỉ đọc.**

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Chương chưa có Doc; có Doc mà chưa viết chữ nào | hàng vẫn có, `latest_revision_id` trống |
| 3 | Mốc đã thu hồi, đã xác nhận lại | chỉ mốc hiện hành |
| 4 | Chương ở Lưu trữ, Chương của Quyển ở Lưu trữ | không có trong danh sách, như `lib_chapter_list` |
| 5 | Mốc ở ngôn ngữ khác Doc chính | không trả |
| 6 | Đổi bản chính sang phiên bản khác | bản mới nhất theo bản chính mới |
| 7 | Truyện có Ngoại truyện (`own_seq`) và loại không đánh số | `kinds` trả đúng cách đánh số từng loại |
| 8 | Nhánh phụ đã có vị trí Chương và đầu Doc riêng, chưa có mốc nào | `stages` trống, như `current_progress`; bản mới nhất đọc theo nhánh đó |
| 9 | 3.000 Chương, mỗi Chương 20 lần xác nhận lại | ghi số đo ở Bàn giao |
| 10 | Khôi phục về đúng nội dung đang có; tạo v2 rồi đặt làm bản chính mà chưa viết | bản mới nhất không đổi; trống |
| 11 | Bản thảo đã dời từ Thư viện vào Truyện | vẫn có bản mới nhất, dù `doc_revisions.context_id` còn là của Thư viện |
| 12 | Phiên bản chính đang ở Lưu trữ | hàng Chương vẫn có, bản mới nhất trống |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; hàm đọc theo tập ở `n4_versions` (cùng làn A, khác chủ; chỉ thêm hàm đọc). Không migration, không lệnh Tauri.

## Hợp đồng

- `story_chapter_stages(vault, { story_id, context_id }) -> { kinds, chapters }`. `context_id` trống là nhánh chính.
- `kinds: [{ kind_id, name, counts_in_order, numbering }]` xếp theo `sort`, `kind_id`.
- `chapters` theo thứ tự kể: `{ chapter_id, doc_id, language_tag, latest_revision_id, latest_saved_utc_ms, stages: Vec<ProgressRow> }`, `stages` xếp như `lib_progress_get`. `doc_id`, `language_tag`, `latest_revision_id`, `latest_saved_utc_ms` trống được. Chương không có Doc chính: cả bốn trống và `stages` trống, không đoán ngôn ngữ.
- Tìm bản mới nhất qua `doc_version_tips` và `revision_id`, **không** lọc `doc_revisions.context_id` theo nhánh (ca 11).
- Truyện hay nhánh sai trả lỗi như `story_context`. Kiểu mới **chưa** gắn `TS`, vì chưa có lệnh dùng.
- Kho không có số thứ tự của bản lưu: màn hiện giờ lưu thay cho «r5», «r7» của bản mẫu, người nối ghi Chỗ lệch.
- Tên lệnh Tauri do TL thêm vào danh mục khi viết phiếu nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04; Truyện 3.000 Chương.
- Ngoài miền: phân trang; số chữ từng Chương; nhánh phụ đọc theo nhánh cha (`current_progress`, `read_chapters` hiện cũng chỉ đọc đúng nhánh được hỏi).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Hàm đọc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt; một ca so toàn bộ kết quả với đọc lẻ trên kho mẫu.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #865, duyệt vòng 1 Đạt; CI xanh, gộp `b2344e8` 25/12)

## Không làm

Hoàn tác nhãn, dời nhiều Chương ([P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md)); lệnh Tauri và giao diện; đích đăng.

## Bàn giao

- Đã đọc: 11/11. Đọc thêm: `restore.rs`, `mod.rs` và `retention/storage.rs` của N4 (lần khôi phục không đổi nội dung nối vào đâu, mốc nào bị dọn).
- Đã xong: `story_chapter_stages` ở `n2_library/chapter_stages.rs`; hàm đọc theo tập `latest_main_writes` ở `n4_versions/latest.rs`. `current_progress` và lượt đọc cả nhánh dùng chung một câu chọn mốc hiện hành; thứ tự hiển thị dùng chung hàm với `lib_progress_get`.
- Bản mới nhất khi đầu bản chính không ghi nội dung: lấy lần ghi nội dung trước đó theo thứ tự ghi, ưu tiên lần có cùng nội dung với đầu. Nhờ vậy lần ghi của nhánh khác trên cùng phiên bản không chen vào (có ca thử).
- Kiểm: 12 bộ thử mới đạt, bộ kiểm đầy đủ ở thân PR. 11 bộ thử đỏ trên khung hàm trả rỗng; ca Truyện hay nhánh sai là hồi quy của `story_context`.
- Ca 9: 3.000 Chương, 60.000 hàng xác nhận, đọc khoảng 130 ms (bản dựng debug, Linux, ba lượt 131–138 ms). Chạy lại: `cargo test -p lilikan-core --lib reads_3000_chapters -- --ignored --nocapture`.
- Còn mở: phiếu nối thêm lệnh Tauri và `TS`.
- Tiêu hao: không đo được % hạn mức; 1 phiên.

**Câu hỏi cho chủ dự án:** Không có.

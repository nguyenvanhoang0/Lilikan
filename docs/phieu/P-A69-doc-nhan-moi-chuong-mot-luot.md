# P-A69 · Đọc nhãn mọi Chương và loại Chương của Truyện trong một lượt

- **Tạo lúc** 2026-12-25 09:40 (UTC+07:00)
- **Ảnh hưởng đến** `n2_library`; nút nhãn trên dòng Chương, trang Tiến độ, hộp Dời và Gom (phiếu nối, dự kiến).
- **Bản sửa của** Không có. Thấy khi viết [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md): `lib_progress_get` chỉ đọc một Chương, và chưa lệnh nào trả cách đánh số của loại Chương, nên màn của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) chưa có nguồn. Hoàn tác nhãn thuộc [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md). Chủ dự án đồng ý 25/12 09:36.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md) đã gộp #629); **Mở khóa** nối nhãn Chương (dự kiến, sau [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md), [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md))

## Mục lục đọc

**6 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A69`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 90–148 | 90–148 | 206 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/progress_commands.rs` | dòng 62–85 | 62–85 | 63 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 430–486 | 430–486 | 271 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 185–214 | 185–214 | 133 |
| 5 | `crates/lilikan-core/src/foundation/n4_versions/relocation.rs` | dòng 36–53 | 36–53 | 62 |
| 6 | `app/src/lib/features/structure/structure.ts` | dòng 8–54 | 8–54 | 207 |


## Mục tiêu

«Mùa gió chướng» có 500 Chương. Trang Quyển gọi một lượt và biết với từng Chương: đang mang những mốc nào, ở bản lưu nào, bản lưu mới nhất là bản nào. Chương 12 có Xong nháp ở một bản cũ hơn bản mới nhất thì màn ghi được «có bản mới hơn».

## Bất biến

1. **Cùng kết quả với đọc lẻ.** Mốc của mỗi Chương bằng đúng `current_progress` với cùng nhánh và ngôn ngữ của Doc chính.
2. **Một giao dịch, số câu SQL không tăng theo số Chương.**
3. **«Bản lưu mới nhất»** là đầu bản chính theo N4 ở nhánh đó, chỉ tính bản có ghi nội dung (`is_content_write = 1`). Chương chỉ có bản trắng lúc tạo thì trống.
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
| 8 | Nhánh phụ chưa sửa gì | theo nhánh cha, như đọc lẻ |
| 9 | 3.000 Chương, mỗi Chương 20 lần xác nhận lại | ghi số đo ở Bàn giao |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; hàm đọc ở `n4_versions` nếu chưa có bản đọc theo tập (ngoài làn A, chỉ thêm hàm đọc, phiếu cho phép). Không migration, không lệnh Tauri.

## Hợp đồng

- `story_chapter_stages(vault, { story_id, context_id }) -> { kinds, chapters }`. `context_id` trống là nhánh chính.
- `kinds: [{ kind_id, name, counts_in_order, numbering }]` theo thứ tự cố định.
- `chapters` theo thứ tự kể: `{ chapter_id, doc_id, language_tag, latest_revision_id, latest_saved_utc_ms, stages: Vec<ProgressRow> }`, `stages` xếp như `lib_progress_get`.
- Kho không có số thứ tự của bản lưu: màn hiện giờ lưu thay cho «r5», «r7» của bản mẫu, người nối ghi Chỗ lệch.
- Tên lệnh Tauri do TL thêm vào danh mục khi viết phiếu nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04; Truyện 3.000 Chương.
- Ngoài miền: phân trang; số chữ từng Chương.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Hàm đọc
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chín ca của Bảng ca đạt; một ca so toàn bộ kết quả với đọc lẻ trên kho mẫu.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hoàn tác nhãn, dời nhiều Chương ([P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md)); lệnh Tauri và giao diện; đích đăng.

## Bàn giao

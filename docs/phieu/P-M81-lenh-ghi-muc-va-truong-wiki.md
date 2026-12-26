# P-M81 · Lệnh ghi mục và trường của hồ sơ Wiki

- **Tạo lúc** 2026-12-25 17:50 (UTC+07:00)
- **Ảnh hưởng đến** adapter Wiki; phiếu nối trang soạn hồ sơ (dự kiến).
- **Bản sửa của** Không có. Phần lõi và lệnh của việc ghi hồ sơ, tách khỏi [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) để mỗi phiếu cỡ M. Mười tên lệnh đã có trong danh mục (#871), chưa lệnh nào nối; chủ dự án đồng ý 25/12 17:46. Sửa 25/12 (TL) theo mô phỏng #888, chủ dự án đồng ý 21:22: tách sáu lệnh theo hồ sơ và bốn lệnh theo phạm vi, công thức ID, so tên bằng `fold_accents`.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #888 đã duyệt 25/12 · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** — ([P-B42](P-B42-lenh-tauri-wiki.md), [P-M73](P-M73-lenh-doc-wiki-day-du.md) đã gộp); **Mở khóa** phiếu nối trang soạn hồ sơ (dự kiến)

## Mục lục đọc

**15 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M81`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 78–206 | 78–206 | 515 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 50–150 | 50–150 | 439 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 68–135 | 68–135 | 262 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 196–320 | 196–320 | 473 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 350–375 | 350–375 | 104 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 88–133 | 88–133 | 123 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 68–150 | 68–150 | 384 |
| 8 | `src-tauri/src/wiki.rs` | dòng 1–56 | 1–56 | 133 |
| 9 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 97–108 | 97–108 | 410 |
| 10 | `docs/phieu/P-B42-lenh-tauri-wiki.md` | dòng 28–60 | 28–60 | 485 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 195–223 | 195–223 | 94 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 276–308 | 276–308 | 73 |
| 13 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 164–169 | 164–169 | 15 |
| 14 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 186–200 | 186–200 | 71 |
| 15 | `docs/phat-trien/sqlite/workspace/m02_wiki/0002_dinh_nghia_truong.sql` | dòng 4–44 | 4–44 | 207 |


## Mục tiêu

Qua lệnh thật: thêm mục «Tính cách và động cơ» vào hồ sơ Hạnh, tạo mục con «Nỗi sợ», điền trường «Vai trò» bằng một lựa chọn vừa thêm, trường «Người thân» trỏ tới Ông Sáu; tạo trường tự đặt «Bài hát hay ngâm». Đọc lại bằng `wiki_profile_get` thấy đủ, đúng thứ tự. Xóa giá trị «Vai trò» thì trường trống. Gửi lại bất kỳ lệnh nào vì hết hạn chờ không tạo thứ thứ hai.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (`commands.rs`, tách tệp khi cần; `section.rs`, `value.rs`, `definition.rs`: chống trùng, vị trí, xóa giá trị) và bộ thử; `src-tauri/src/wiki.rs`, `main.rs` và bộ thử adapter (ngoài làn D, phiếu cho phép); kiểu TS sinh lại. Không migration, không thêm tên lệnh.

## Hợp đồng

- **Mười lệnh:** `wiki_section_add`, `wiki_section_create`, `wiki_section_move`, `wiki_section_rename`, `wiki_section_hidden_set`, `wiki_attribute_set`, `wiki_definition_list`, `wiki_definition_create`, `wiki_option_list`, `wiki_option_add`. Kiểu Req, Res riêng trong lớp lệnh, theo khuôn P-B42. `wiki_profile_merge`, `wiki_merge_undo` **không** thuộc phiếu này.
- **Hai nhóm.** Sáu lệnh `wiki_section_*`, `wiki_attribute_set` nhận `profile_id`, dùng `editable_head` và `finish_edit` như các lệnh hồ sơ. Bốn lệnh `wiki_definition_*`, `wiki_option_*` nhận `scope_id`: hai lệnh ghi chỉ kiểm Wiki có bật; không đổi `updated_utc_ms`, không phát `wiki.profile_changed`, không xét hồ sơ ở Lưu trữ hay đã gộp.
- **Chống trùng theo `op_id`** cho bốn lệnh tạo, không thêm cột:
  - `wiki_section_create`: mã mục con là `u_` cộng 12 ký tự hex suy ra cố định từ `op_id` (thay `Uuid::new_v4`). Đã có mục con đó với cùng cha và tên thì trả mã cũ; khác thì `conflict.state`.
  - `wiki_option_add`: ID tùy chọn là `op_id`. Đã có với cùng trường và tên thì trả ID cũ; khác thì `conflict.state`.
  - `wiki_definition_create`: mã trường là `u_` cộng 12 ký tự hex từ `op_id`, bên gọi chỉ gửi tên, kiểu, đơn vị và các tùy chọn. ID tùy chọn là UUID v5 của `op_id` và vị trí. Mặc định `time_varying = false`, xếp cuối. Gửi lại đúng nội dung thì trả mã cũ.
  - `wiki_section_add`: lặp lại giữ mục hiện có, như lõi.
- **Tên trống** (sau khi bỏ khoảng trắng) của mục con, trường, tùy chọn: `input.invalid`. Tên trùng (bỏ khoảng trắng hai đầu rồi so bằng `n5_search::fold_accents` như bí danh; tính cả dòng đang ẩn, và trùng nhau trong chính danh sách tùy chọn gửi lên) trong cùng cha, cùng phạm vi, cùng trường: `conflict.state`, `detail` là mã hoặc ID đang có, không ghi.
- **Vị trí:** `position` trống thì xếp cuối trong cùng cha hoặc cùng mục, lõi tự tính trong giao dịch. `wiki_section_move` nhận `parent_code` và `position` trống được; dời chỗ trong cùng cha cũng được. Các mục sau được đánh lại số liền nhau trong cùng giao dịch.
- **`wiki_attribute_set`:** `Req` có cả `op_id` lẫn `attribute_id` (bên gọi giữ `attribute_id` qua các lần sửa, xóa). `attribute_id` đang thuộc hồ sơ khác thì `conflict.state`. `value` trống là **xóa hàng** của trường ở hồ sơ, kèm đích tham chiếu của nó, qua `record_ref_replacement` khi có; ID không có thì thành công, không ghi. Có `value` thì như `set_attribute`, gồm `input.invalid` khi sai kiểu hoặc tùy chọn đang ẩn. Mục của trường chưa có trên trang thì trả `input.invalid` (`section_code`), không tự thêm.
- **Sự kiện và lần sửa** (sáu lệnh theo hồ sơ): mỗi lượt đổi dữ liệu cập nhật `updated_utc_ms` của hồ sơ và phát `wiki.profile_changed` một lần, đúng cách các lệnh hồ sơ đang làm; lượt không đổi gì thì không. Hàm nào hiện chưa làm thì sửa trong phiếu này.
- **Hồ sơ ở Lưu trữ:** lệnh ghi theo hồ sơ trả `notfound.archived`. Hồ sơ đã gộp: ghi vào hồ sơ giữ lại, như `rename_profile`. Wiki tắt: `module.off`; hai lệnh `_list` vẫn đọc.
- **Hồ sơ Dùng chung:** trường và tùy chọn thuộc phạm vi của hồ sơ (Thư viện), không thuộc Truyện đang mở.
- `wiki_definition_list` trả cả trường đang ẩn kèm cờ, và mục gợi ý của trường có sẵn (`suggested_section`).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 200 trường mỗi hồ sơ.
- Ngoài miền: bỏ hẳn mục khỏi trang; ẩn trường cho cả Truyện, đổi kiểu trường (chưa có tên lệnh); nội dung viết liền của hồ sơ; giá trị theo mốc.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Lõi: chống trùng, vị trí, xóa giá trị, sự kiện
- [x] Mười lệnh ở adapter
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu qua IPC, mở lại kho giữa các bước.
- [x] Bốn lệnh tạo: gửi lại cùng `op_id` cho cùng kết quả, không hàng thứ hai, không sự kiện thứ hai; cùng `op_id` khác nội dung trả `conflict.state`.
- [x] Xóa giá trị kiểu tham chiếu rồi đặt lại: `count_ref_uses` về đúng số; lượt gộp hồ sơ ghi trước đó xử lý như khi thay giá trị.
- [x] Dời mục con lên đầu, xuống cuối, sang cha khác; thứ tự đọc lại đúng, không hai mục cùng vị trí trong một cha.
- [x] Tên trống, tên trùng; hồ sơ ở Lưu trữ, đã gộp, Dùng chung; Wiki tắt.
- [x] Theo P-M34, sao lưu rồi phục hồi giữ mục con, định nghĩa, giá trị và tùy chọn «Phụ» đang dùng. Tùy chọn «Chính» chưa chọn và định nghĩa chưa dùng thuộc phiếu từ điển riêng.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn soạn hồ sơ; gộp hồ sơ (chờ [P-M65](P-M65-gop-ho-so-chuyen-menh-de.md), vì adapter phải đăng ký đủ điểm nối của Quan hệ, Mệnh đề, Dữ kiện).

## Bàn giao

- **Đã đọc** 12/12 mục bước + 15/15 mục phiếu, Rust 1/1, TS 1/1. Đọc thêm SO_HUU, danh mục, lỗi, mẫu PR để đối chiếu. Tra chữ ký và đoạn liên quan trong catalog, profile, section, value, definition, edit của M2 và bộ thử để nối lệnh, giữ tương thích. Tra core_events, ideas để nhận diện lượt gửi lại, package/capture, records, load và bộ thử Tauri để xác định dữ liệu đi theo gói.
- **Đã xong** Mười lệnh và kiểu TS, ghi theo hồ sơ hoặc phạm vi. Cùng giao dịch kiểm tên, sắp thứ tự, xử lý tham chiếu, cập nhật hồ sơ và phát sự kiện khi thay đổi. Kiểm qua IPC, mở lại kho và phục hồi trường có giá trị.
- **Kiểm** Có ca đỏ ở lõi và IPC. Bộ đầy đủ đạt cục bộ, cargo test 2.758 đạt, 7 bỏ qua. Sau khi bổ sung kiểm đổi mã mục lúc gửi lại, kiểm riêng 29/29 ca IPC Wiki, fmt và Clippy đạt. Các kiểm Python và ba lệnh pnpm đạt. setup_env thiếu sudo, dùng môi trường Lilikan sẵn có. quick_check hết giờ, đã kiểm riêng.
- **Còn mở** Theo dõi CI trên PR #919. Không sửa bộ đóng gói.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Gói hiện chỉ mang định nghĩa và tùy chọn gắn với giá trị. Đã tái hiện mất trường chưa dùng khi phục hồi. Có tách phiếu lưu toàn bộ từ điển không? Mục gốc nhận diện theo mã, phát hiện đổi sang mã chưa có bằng sự kiện còn lưu của lượt ghi. Nếu lượt đầu giữ mục đã có thì không có sự kiện để đối chiếu. Có cần phân biệt trường hợp này không? Mặc định vị trí từ 0, vượt cuối thì nối cuối. ID tùy chọn đầu dùng UUID v5 với tên là vị trí thập phân từ 0. «Vai trò» là trường lựa chọn tự tạo vì role có sẵn là chữ.

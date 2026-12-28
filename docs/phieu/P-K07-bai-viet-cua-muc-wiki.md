# P-K07 · Bài viết của từng mục hồ sơ Wiki: mỗi mục một Doc

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** trang soạn hồ sơ ([P-E31](P-E31-noi-trang-soan-ho-so.md)); sao lưu.
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 1 (TL 29/12). A15 §4 đã chốt «một Doc nhỏ cho mỗi mục lớn của hồ sơ, có revision như bản thảo», nhưng kho chưa có chỗ lưu. 

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Schema · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp); **Mở khóa** [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K07`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 28–62 | 28–62 | 181 |
| 2 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 144–158 | 144–158 | 325 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 103–200 | 103–200 | 303 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 1–55 | 1–55 | 211 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 265–422 | 265–422 | 462 |

## Mục tiêu

Hồ sơ Ông Sáu có mục Tiểu sử và mục Bí mật. Viết hai đoạn ở Tiểu sử, một đoạn ở Bí mật: hai bài riêng, mỗi bài có revision, mở lại kho còn đủ. Bỏ mục Bí mật rồi thêm lại: bài cũ còn nguyên.

## Bất biến

1. **Mỗi (hồ sơ, mục) tối đa một Doc,** loại `body`. Mục chưa viết thì không có Doc.
2. **Chủ Doc là hồ sơ.** Ngữ cảnh: `main` của Truyện chứa hồ sơ; hồ sơ Dùng chung thì ngữ cảnh Thư viện. Ví dụ hồ sơ Dùng chung mở từ hai Truyện vẫn là một bài.
3. **Bỏ mục chỉ ẩn** (A15): Doc và chữ giữ nguyên. Đổi thứ tự mục không đụng Doc.
4. **Vòng đời đi theo hồ sơ** như nội dung ý đi theo ý: hồ sơ vào Lưu trữ thì không lưu được bài; khôi phục thì lưu lại được.
5. **Không lẫn với bản văn:** Doc này không vào danh sách Chương, bản thảo, không vào số tiếng của Truyện, không vào Viết tiếp; Tìm kiếm xử lý như nội dung ý tưởng.
6. **Tạo một lần.** Hai lượt tạo cùng mục: lượt sau nhận Doc đã có. Gửi lại cùng `op_id`: kết quả cũ.
7. Chỉ mục lớn có bài; mục con do tác giả tự thêm (`create_subsection`) cũng tính là mục, mỗi mục con một Doc.
8. `wiki_profiles.body_doc_id` (một Doc cho cả hồ sơ) để trống, không dùng; không xóa cột.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu |
| 2 | Tạo bài cho mục chưa thêm vào hồ sơ; mục lạ | `input.invalid`, trường `section_code` |
| 3 | Tạo hai lần khác `op_id`; gửi lại cùng `op_id` | cùng một Doc |
| 4 | Bỏ mục, thêm lại; dời mục lên xuống | bài còn, đúng mục |
| 5 | Hồ sơ vào Lưu trữ khi bài đang mở; khôi phục | lưu trả `notfound.archived`; lưu được |
| 6 | Hồ sơ Dùng chung mở từ hai Truyện | một Doc |
| 7 | Đếm tiếng Truyện, danh sách Chương, Viết tiếp sau khi viết 1.000 tiếng ở hồ sơ | không đổi |
| 8 | Tắt `wiki.prof`: tạo; đọc | `module.off`; theo luật đọc hồ sơ sẵn có |
| 9 | Kho cũ có hồ sơ, mục | migration giữ nguyên từng hàng |
| 10 | Có bài viết mà sao lưu | từ chối, nêu lý do, tới khi có P-K08 (không bỏ qua lặng lẽ) |
| 11 | Hồ sơ 18 mục | số câu SQL khi đọc không tăng theo số mục |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m02_wiki/` (một migration mới) và tệp sinh, tệp mẫu đi kèm; `crates/lilikan-core/src/modules/m02_wiki/` và bộ thử. N3 chỉ gọi qua API công khai (`body`); cần sửa N3 thì dừng, nêu ở kế hoạch. Không lệnh Tauri.

## Hợp đồng

- Migration thêm `body_doc_id BLOB REFERENCES docs (doc_id)` vào `wiki_sections`, kèm chỉ mục duy nhất khi có giá trị.
- `create_section_body(vault, op_id, profile_id, section_code, now)` trả `doc_id`; Doc rỗng, revision đầu do N3 cấp. Lưu chữ về sau đi đường `ed_doc_save` có sẵn.
- Đọc hồ sơ trả thêm `body_doc_id` ở từng mục.
- Gộp hồ sơ, Sao chép Truyện, sao lưu ở [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md). Trong lúc chờ: gộp hai hồ sơ mà bên nguồn có bài thì `conflict.state`, không làm mất chữ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hồ sơ 18 mục, bài 20.000 tiếng.
- **Ngoài miền:** chữ gán vào trường (gạch liền, gạch đứt); mục viết tại chỗ và Tách thành hồ sơ riêng; ảnh trong bài.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử M1, M2, N3 sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; lệnh; codec.

## Bàn giao

Điền trước khi mở PR.

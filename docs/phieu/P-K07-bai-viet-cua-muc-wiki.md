# P-K07 · Bài viết của từng mục hồ sơ Wiki: mỗi mục một Doc

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** trang soạn hồ sơ ([P-E31](P-E31-noi-trang-soan-ho-so.md)); sao lưu.
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 1 (TL 29/12). A15 §4 đã chốt «một Doc nhỏ cho mỗi mục lớn của hồ sơ, có revision như bản thảo», nhưng kho chưa có chỗ lưu. TL sửa theo mô phỏng [#1067](https://github.com/nguyenvanhoang0/Lilikan/pull/1067) và [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 1, 3, 4, 10. 

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Schema · **Mô phỏng** #1067 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp); **Mở khóa** [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md)

## Mục lục đọc

**9 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K07`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 28–62 | 28–62 | 181 |
| 2 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 144–158 | 144–158 | 325 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 103–200 | 103–200 | 303 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 1–55 | 1–55 | 211 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 149–300 | 149–300 | 467 |
| 6 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 131–131 | 131–131 | 94 |
| 7 | `crates/lilikan-core/src/modules/m01_idea/lifecycle.rs` | dòng 19–47 | 19–47 | 142 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 153–169 | 153–169 | 77 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 463–520 | 463–520 | 252 |

## Mục tiêu

Hồ sơ Ông Sáu có mục «Tổng quan», «Tính cách và động cơ» và mục nhỏ tự đặt «Bí mật». Viết ở cả ba: ba bài riêng, mỗi bài có revision, mở lại kho còn đủ. Bỏ mục «Tính cách và động cơ» rồi thêm lại: bài cũ còn nguyên.

## Bất biến

1. **Mỗi (hồ sơ, mục) tối đa một Doc,** loại `body`. Mục chưa viết thì không có Doc.
2. **Chủ Doc là hồ sơ.** Ngữ cảnh: `main` của Truyện chứa hồ sơ; hồ sơ Dùng chung thì ngữ cảnh Thư viện. Ví dụ hồ sơ Dùng chung mở từ hai Truyện vẫn là một bài.
3. **Bỏ mục chỉ ẩn** (A15): Doc và chữ giữ nguyên; thêm lại mục đã ẩn thì hiện lại. Ẩn, hiện, dời được **cả mục lớn** (nay chỉ mục nhỏ làm được, mục lớn trả `notfound.object`). Đổi thứ tự mục không đụng Doc.
4. **Vòng đời đi theo hồ sơ** như nội dung ý đi theo ý: lượt Lưu trữ gồm hồ sơ và mọi bài của nó, kể cả bài của mục đang ẩn; `restore_profile` nhận đúng tập đó; xóa vĩnh viễn thì bài đi cùng, không còn Doc mồ côi. Hồ sơ ở Lưu trữ thì không lưu được bài.
5. **Không lẫn với bản văn:** Doc này không vào danh sách Chương, bản thảo, không vào Viết tiếp và danh sách mở gần nhất: `n3_editor/resume.rs` bỏ qua Doc loại `body`, kể cả khi mở ở khung chính (chỉ khung chính có quyền sửa nên màn không né được). Số tiếng, phút của Truyện: [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) lo ở adapter.
6. **Tạo một lần.** Hai lượt tạo cùng mục: lượt sau nhận Doc đã có. Gửi lại cùng `op_id`: kết quả cũ; cùng `op_id` cho mục khác: `conflict.state` (N3 lấy `op_id` làm ID Doc nên phải kiểm trước).
7. **Mục nhỏ tự tạo cũng có bài,** mỗi mục một Doc (A15, «Mục Wiki trên thanh công cụ»). «Mục con» ở A15 §4 là thứ khác: một dòng trong trường danh sách như Năng lực, không có bài.
8. `wiki_profiles.body_doc_id` (một Doc cho cả hồ sơ) để trống, không dùng; không xóa cột.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu |
| 2 | Tạo bài cho mục chưa thêm vào hồ sơ; mục lạ | `input.invalid`, trường `section_code` |
| 3 | Tạo hai lần khác `op_id`; gửi lại cùng `op_id` | cùng một Doc |
| 4 | Bỏ mục lớn rồi thêm lại; dời mục lớn, mục nhỏ lên xuống | bài còn, đúng mục |
| 5 | Hồ sơ vào Lưu trữ khi bài đang mở; khôi phục hồ sơ có ba bài, một bài của mục đang ẩn | lưu trả `notfound.archived`; khôi phục đủ ba bài, lưu được |
| 6 | Hồ sơ Dùng chung mở từ hai Truyện | một Doc |
| 7 | Mở bài ở khung chính, gõ, rồi hỏi Viết tiếp và danh sách mở gần nhất | không có bài của hồ sơ; vẫn dẫn về Chương trước đó |
| 8 | Tắt `wiki.prof`: tạo; đọc | `module.off`; theo luật đọc hồ sơ sẵn có |
| 9 | Kho cũ có hồ sơ, mục | migration giữ nguyên từng hàng |
| 10 | Có bài viết mà sao lưu | từ chối, nêu lý do, tới khi có P-K08 (không bỏ qua lặng lẽ) |
| 11 | Hồ sơ 18 mục | số câu SQL khi đọc không tăng theo số mục |
| 12 | Cùng `op_id`, mục khác | `conflict.state`, không có Doc mồ côi |
| 13 | Sao chép một hồ sơ Dùng chung có bài; gộp khi nguồn có bài | `conflict.state` cả hai |
| 14 | Xóa vĩnh viễn hồ sơ (bộ thử) | không còn Doc của bài |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m02_wiki/` (một migration mới) và tệp sinh, tệp mẫu đi kèm; `crates/lilikan-core/src/modules/m02_wiki/` (gồm `section.rs`, `profile.rs`, `lifecycle/`, `copy.rs`, `shared_stamp.rs`) và bộ thử; `n3_editor/resume.rs` chỉ để bỏ qua Doc `body` (phiếu cho phép). Phần khác của N3 chỉ gọi qua API công khai. Không lệnh Tauri.

## Hợp đồng

- Migration thêm `body_doc_id BLOB REFERENCES docs (doc_id)` vào `wiki_sections`, kèm chỉ mục duy nhất khi có giá trị.
- `create_section_body(vault, op_id, profile_id, section_code, now)` trả `doc_id`; Doc rỗng, revision đầu do N3 cấp. Lưu chữ về sau đi đường `ed_doc_save` có sẵn.
- `ProfileSection` của lõi có thêm `body_doc_id`; `Res` của lệnh đọc để P-K08.
- `set_subsection_hidden`, `move_subsection` nhận cả mục lớn; hai lệnh `wiki_section_hidden_set`, `wiki_section_move` đã có tên nên không thêm lệnh. `add_catalog_section` với mục đang ẩn thì hiện lại.
- Dấu thay đổi của hồ sơ Dùng chung (`shared_stamp.rs`) xét cả bài của mục.
- Gộp hồ sơ, Sao chép Truyện, sao lưu ở [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md). Trong lúc chờ: gộp hai hồ sơ mà bên nguồn có bài, hoặc sao chép một hồ sơ Dùng chung có bài vào Truyện, thì `conflict.state`; sao lưu thì mã sẵn có mà codec Wiki trả cho hồ sơ không đọc được, nêu hồ sơ và mục. Không đường nào bỏ chữ lặng lẽ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hồ sơ 18 mục, bài 20.000 tiếng.
- **Ngoài miền:** tìm chữ nằm trong bài của hồ sơ (bộ chiếu Wiki chỉ có tên, bí danh; phiếu sau); chữ gán vào trường (gạch liền, gạch đứt); mục viết tại chỗ và Tách thành hồ sơ riêng; ảnh trong bài.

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

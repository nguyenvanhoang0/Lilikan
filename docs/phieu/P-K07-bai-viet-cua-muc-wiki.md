# P-K07 · Bài viết của từng mục hồ sơ Wiki: mỗi mục một Doc

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** trang soạn hồ sơ ([P-E31](P-E31-noi-trang-soan-ho-so.md)); sao lưu.
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 1 (TL 29/12). A15 §4 đã chốt «một Doc nhỏ cho mỗi mục lớn của hồ sơ, có revision như bản thảo», nhưng kho chưa có chỗ lưu. TL sửa theo mô phỏng [#1067](https://github.com/nguyenvanhoang0/Lilikan/pull/1067) và [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 1, 3, 4, 10. Vòng 2 [#1077](https://github.com/nguyenvanhoang0/Lilikan/pull/1077): TL chốt nốt, không cần vòng nữa. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 7.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Schema · **Mô phỏng** #1077 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp); **Mở khóa** [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md)

## Mục lục đọc

**13 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K07`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 28–62 | 28–62 | 181 |
| 2 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 144–158 | 144–158 | 325 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 103–201 | 103–201 | 320 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 1–60 | 1–60 | 262 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 149–300 | 149–300 | 523 |
| 6 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 131–131 | 131–131 | 94 |
| 7 | `crates/lilikan-core/src/modules/m01_idea/lifecycle.rs` | dòng 19–47 | 19–47 | 142 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 153–169 | 153–169 | 92 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 463–520 | 463–520 | 293 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 152–196 | 152–196 | 197 |
| 11 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 665–712 | 665–712 | 223 |
| 12 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 73–82 | 73–82 | 70 |
| 13 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 192–215 | 192–215 | 72 |

## Mục tiêu

Hồ sơ Ông Sáu có mục «Tổng quan», «Tính cách và động cơ» và mục nhỏ tự đặt «Bí mật». Viết ở cả ba: ba bài riêng, mỗi bài có revision, mở lại kho còn đủ. Bỏ mục «Tính cách và động cơ» rồi thêm lại: bài cũ còn nguyên.

## Bất biến

1. **Mỗi (hồ sơ, mục) tối đa một Doc,** loại `body`. Mục chưa viết thì không có Doc.
2. **Chủ Doc là hồ sơ.** Ngữ cảnh: `main` của Truyện chứa hồ sơ; hồ sơ Dùng chung thì ngữ cảnh Thư viện. Ví dụ hồ sơ Dùng chung mở từ hai Truyện vẫn là một bài.
3. **Bỏ mục chỉ ẩn** (A15): Doc và chữ giữ nguyên; thêm lại mục đã ẩn thì hiện lại. Ẩn, hiện, dời được **cả mục lớn** (nay chỉ mục nhỏ làm được, mục lớn trả `notfound.object`). Thêm lại thì mục về vị trí cũ, không theo `position` gửi lên. Ẩn mục lớn không đổi cờ của mục nhỏ bên trong, nhưng `list_sections(false)` bỏ mục nhỏ có cha đang ẩn. Đổi thứ tự mục không đụng Doc; dời mục lớn không xáo vị trí mục nhỏ.
4. **Vòng đời đi theo hồ sơ** như nội dung ý đi theo ý: lượt Lưu trữ gồm hồ sơ và mọi bài của nó, kể cả bài của mục đang ẩn; `restore_profile` nhận đúng tập đó; xóa vĩnh viễn thì bài đi cùng, không còn Doc mồ côi. Hồ sơ ở Lưu trữ thì không lưu được bài.
5. **Không lẫn với bản văn:** Doc này không vào danh sách Chương, bản thảo, không vào Viết tiếp và danh sách mở gần nhất, không thành một dòng riêng ở trang Lưu trữ. `n3_editor/resume.rs` **không ghi** lần mở, khung chính và điểm cấp không gian cho Doc loại `body` (mỗi không gian chỉ có một hàng, lọc lúc đọc thì đã mất Chương trước đó); điểm cấp Doc vẫn ghi để mở lại đúng con trỏ. Áp kể cả khi mở ở khung chính (chỉ khung chính có quyền sửa nên màn không né được). Số tiếng, phút của Truyện: [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) lo ở adapter.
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
| 5 | Hồ sơ vào Lưu trữ khi bài đang mở; khôi phục hồ sơ có ba bài, một bài của mục đang ẩn | trang Lưu trữ có đúng một hàng cho hồ sơ, `counts` không tính bài; lưu trả `notfound.archived`; khôi phục đủ ba bài, lưu được |
| 6 | Hồ sơ Dùng chung mở từ hai Truyện | một Doc |
| 7 | Mở bài ở khung chính, gõ, rồi hỏi Viết tiếp và danh sách mở gần nhất | không có bài của hồ sơ; vẫn dẫn về Chương trước đó |
| 8 | Tắt `wiki.prof`: tạo; đọc | `module.off`; theo luật đọc hồ sơ sẵn có |
| 9 | Kho cũ có hồ sơ, mục | migration giữ nguyên từng hàng |
| 10 | Có bài viết mà sao lưu | từ chối, nêu lý do, tới khi có P-K08 (không bỏ qua lặng lẽ) |
| 11 | Hồ sơ 18 mục | số câu SQL khi đọc không tăng theo số mục |
| 12 | Cùng `op_id`, mục khác | `conflict.state`, không có Doc mồ côi |
| 13 | Sao chép hồ sơ có bài, nguồn ở Thư viện và ở Truyện khác; gộp khi nguồn có bài | `conflict.state` cả ba |
| 14 | Xóa vĩnh viễn hồ sơ (bộ thử) | Doc của mọi bài là `purged_stub`, đọc và lưu trả `notfound.*`, như Ý tưởng |
| 15 | Lưu trữ một ý tưởng có nội dung, mở trang Lưu trữ | một hàng cho ý, không có hàng bản thảo không tên |
| 16 | Ẩn mục lớn có hai mục nhỏ, một mục đã ẩn từ trước; hiện lại | cả ba không hiện; hiện lại thì mục ẩn từ trước vẫn ẩn |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m02_wiki/` (một migration mới; [P-M94](P-M94-dua-y-tuong-vao-wiki.md) cũng thêm ở đây, bên gộp sau lấy `main` và đổi sang số kế tiếp) và tệp sinh, tệp mẫu đi kèm; `crates/lilikan-core/src/modules/m02_wiki/` (gồm `section.rs`, `profile.rs`, `lifecycle/`, `copy.rs`, `shared_stamp.rs`) và bộ thử; `n3_editor/resume.rs` chỉ để bỏ qua Doc `body`; `n2_library/archive_list.rs` chỉ để bỏ Doc loại `body` khỏi danh sách **và** số đếm, chữa luôn lỗi sẵn có của Ý tưởng (phiếu cho phép cả hai). Phần khác của N3 chỉ gọi qua API công khai. Không lệnh Tauri.

## Hợp đồng

- Migration thêm `body_doc_id BLOB REFERENCES docs (doc_id)` vào `wiki_sections`, kèm chỉ mục duy nhất khi có giá trị.
- `create_section_body(vault, op_id, profile_id, section_code, now)` trả `doc_id`; Doc rỗng, revision đầu do N3 cấp. Lưu chữ về sau đi đường `ed_doc_save` có sẵn.
- `ProfileSection` của lõi có thêm `body_doc_id`; `Res` của lệnh đọc để P-K08.
- `set_subsection_hidden` nhận cả mục lớn. Dời mục lớn đi đường chung `section::change` với `Change::Move(None)`, tức `wiki_section_move` để trống `parent_code`; mục lớn mà gửi `parent_code` thì `input.invalid`; `move_subsection` giữ chữ ký. Hai lệnh `wiki_section_hidden_set`, `wiki_section_move` đã có tên nên không thêm lệnh. `add_catalog_section` với mục đang ẩn thì hiện lại.
- Dấu thay đổi của hồ sơ Dùng chung (`shared_stamp.rs`) xét cả bài của mục.
- Gộp hồ sơ, Sao chép Truyện, sao lưu ở [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md). Trong lúc chờ: gộp hai hồ sơ mà bên nguồn có bài, hoặc sao chép một hồ sơ có bài vào Truyện (nguồn là Thư viện **hay** Truyện khác), thì `conflict.state`; sao lưu thì `io.unreadable`, nêu hồ sơ và mục, đặt ở `collect_dependencies` (đặt ở `read_profile` thì lượt nhập vào kho có bài cũng hỏng). Không đường nào bỏ chữ lặng lẽ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hồ sơ 18 mục, bài 20.000 tiếng.
- **Ngoài miền:** xóa hẳn chữ của Doc đã xóa vĩnh viễn khỏi tệp kho (việc chung của N3, N4); tìm chữ nằm trong bài của hồ sơ (bộ chiếu Wiki chỉ có tên, bí danh; phiếu sau); chữ gán vào trường (gạch liền, gạch đứt); mục viết tại chỗ và Tách thành hồ sơ riêng; ảnh trong bài.

## Tiến độ

- [x] Kế hoạch (phiên tự động viết mã ngay, bảng ca ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa (ca 9, 11 là hồi quy, xanh trên mã cũ).
- [x] Bộ thử M1, M2, N3 sẵn có đạt, không sửa kỳ vọng (trừ số migration mới nhất của M2, 3 thành 4).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1113 đã duyệt Đạt.

## Không làm

Giao diện; lệnh; codec.

## Bàn giao

- **Đã đọc** 13/13. Đọc thêm: `profile.rs`, `lifecycle.rs`, `lifecycle/purge.rs`, `copy.rs`, `shared_stamp.rs`, `package/capture.rs` (đều là chỗ sửa), `n1_vault/archive.rs` (tập của lượt Lưu trữ), `n3_editor/mod.rs` `create_doc` (cách nhận lại `op_id`), `n5_search/query.rs` (bài có lọt vào kết quả tìm không).
- **Đã xong** 16 ca. Mỗi mục có tối đa một bài, giữ nguyên qua bỏ, thêm lại, dời và mở lại kho. Mục lớn ẩn, hiện, dời được. Lưu trữ, khôi phục, xóa vĩnh viễn mang theo mọi bài, kể cả bài của mục đang ẩn. Trang Lưu trữ còn một hàng cho mỗi hồ sơ, mỗi ý tưởng. Mở bài không làm mất Chương đang viết.
- **Thêm ngoài Bảng ca** Lượt thêm mục gửi lại muộn, sau khi tác giả đã bỏ mục, không hiện mục trở lại.
- **Kiểm** Bộ đầy đủ đạt trên cây đã lấy `main`, trừ ba ca `p_c13` về tệp chỉ đọc do chạy bằng root; người dùng thường thì đạt 8/8. Bảng ca, bộ thử và lỗi gài ở thân PR #1113. Không có ca Người kiểm.
- **Chạm ngoài phạm vi** `m01_idea/tests/m17.rs`: chỉ thêm bộ thử ca 15.
- **Cần biết khi gộp** Kho có bài thì **mọi lượt sao lưu của Truyện hay Thư viện chứa hồ sơ đó bị từ chối** tới khi có [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md). Chưa có lệnh nào tạo bài nên tác giả chưa gặp. Dấu thay đổi của hồ sơ Dùng chung đổi công thức, nên Truyện dùng hồ sơ đó sao lưu lại một lần. [P-M94](P-M94-dua-y-tuong-vao-wiki.md) cũng thêm migration: PR này dùng `0004`, bên gộp sau đổi số.
- **Còn mở** P-K08 mở sao lưu và sao chép, [P-K09](P-K09-gop-ho-so-co-bai-viet.md) mở gộp.
- **Tiêu hao** Một phiên tự động, không đo được % hạn mức.

**Câu hỏi cho TL**

1. N5 đưa mọi Doc vào chỉ mục, nên chữ trong bài có thể ra ở tìm trong bản văn dưới dạng Doc không tên (đọc mã, chưa chạy thử). Đã tra: Miền hỗ trợ của phiếu để việc tìm chữ trong bài ra ngoài; P-K08 không nói. Có cần phiếu N5 bỏ Doc `body` khỏi tìm trong bản văn không?
2. Mục đang ẩn vẫn tạo được bài, vì phiếu chỉ cấm mục chưa thêm. Đúng ý không?
3. Dời mục lớn đếm vị trí cả mục đang ẩn, giống mục nhỏ hiện nay. Màn chỉ hiện mục không ẩn thì phải tự đổi vị trí.

**Đóng phiếu (TL, 29/12):** PR #1113 đã gộp vào `main` qua PR ghép #1143. TL trả lời: bài của mục không được ra ở tìm trong bản văn, [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) nhận; mục đang ẩn tạo được bài là đúng ý; vị trí đếm cả mục ẩn, màn tự đổi.

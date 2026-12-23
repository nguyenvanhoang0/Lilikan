# P-A51 · Danh sách bản thảo và Tạo Chương từ bản thảo trong Truyện (lõi)

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md), [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md), [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md); `lenh_nen_v0.toml` (`lib_draft_list` thêm 22/12, `lib_draft_to_chapter` đã có tên).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02, UX-12 của PR #532 (rà soát app 21/12 20:44, #521).

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-A49](P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md) đã gộp 22/12 #554, tên bản thảo, cùng thư mục N2; [P-A29](P-A29-tao-hoac-mo-lai-muc-trong.md), [P-A30](P-A30-them-ban-thao-trong-quyen.md) đã gộp); **Mở khóa** [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md), [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A51`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/draft_placement.rs` | toàn tệp | 1–121 | 398 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 115–240 | 115–240 | 390 |
| 3 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 1–40 | 1–40 | 284 |
| 4 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 100–126 | 100–126 | 145 |
| 5 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | 3 · Bản thảo: đưa vào Truyện và tạo Chương | 110–139 | 234 |

## Mục tiêu

Truyện «Mùa gió chướng» có 12 Chương, Quyển 2 giữ bản thảo «Cảnh đoàn tụ». Danh sách bản thảo của Quyển 2 trả đúng mục này. Tạo Chương từ nó sau Chương 12: có Chương 13 tên «Cảnh đoàn tụ», dùng đúng Doc cũ (cùng `doc_id`, cùng lịch sử, cùng điểm Viết tiếp), và bản thảo không còn trong danh sách.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; kiểu TS sinh lại. Đọc nội dung Doc qua hàm sẵn có của N3, N4, không truy vấn bảng của họ để ghi.

## Hợp đồng

- **`lib_draft_list`** (query): Req `{ context_id, volume_id?, offset?, limit? }`. `context_id` của Thư viện trả Bản thảo độc lập. Của Truyện: có `volume_id` thì trả bản thảo đặt trong Quyển đó, vắng thì trả bản thảo đặt thẳng ở Truyện. Res `{ drafts, total }`; mỗi mục gồm `doc_id`, `title`, `first_line` (dòng chữ đầu, tối đa 80 ký tự, trống nếu Doc trắng), `updated_utc_ms`. Mới sửa trước.
- Chỉ gồm Doc loại `prose` còn hoạt động, không thuộc `chapter_docs` của ngữ cảnh, kể cả Doc cũ không có dòng `doc_placements` (`draft_sort_key` đã xét trường hợp này). Doc thân (`body`), dàn ý, tư liệu không vào.
- **`lib_draft_to_chapter`** (mutation): Req `{ op_id, context_id, doc_id, volume_id?, after_chapter_id? }`; `op_id` là ID Chương mới; Res `{ chapter_id }`. `context_id` phải là ngữ cảnh chính của một Truyện; ngữ cảnh Thư viện trả `input.invalid` (`context_id`), vì phải dời vào Truyện trước ([P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md)).
- Vị trí: vắng `after_chapter_id` thì đặt sau Chương cuối của chỗ chứa đã chọn. Có thì Chương đó phải cùng chỗ chứa.
- Trong một giao dịch: tạo Chương (tên lấy `docs.title`, trống thì để trống), bỏ dòng `doc_placements`, thêm `chapter_docs` vai `main`, đặt `docs.title` trống theo quy ước P-A49, ghi `structure_ops` loại `chapter_from_doc` kèm trước và sau, phát `structure.created`.
- Giữ nguyên ID Doc, mọi revision, neo, liên kết và điểm Viết tiếp. Số thứ tự các Chương sau tự đổi theo cách tính hiện có; không ghi lại từng Chương.
- Gửi lại cùng `op_id` trả cùng Chương; `op_id` đã dùng cho việc khác, hoặc Doc đã là nội dung Chương khác: `conflict.state`.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06, MHT-12.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Danh sách bản thảo
- [x] Tạo Chương từ bản thảo
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, đọc lại sau khi mở lại kho; lịch sử và điểm Viết tiếp của Doc không đổi.
- [x] Danh sách của Thư viện, của Truyện và của Quyển 2 không lẫn nhau; Doc của Chương và Doc thân Wiki không xuất hiện.
- [x] Tạo Chương chèn sau Chương 5: Chương 6–12 cũ đọc ra 7–13, chỉ có một lượt `structure_ops`.
- [x] Gửi lại cùng `op_id`: một Chương, một sự kiện.
- [x] Ngữ cảnh Thư viện, Quyển của Truyện khác, `after_chapter_id` khác chỗ chứa: `input.invalid` đúng trường, không ghi.
- [x] Tìm kiếm chữ trong bản thảo sau khi thành Chương: kết quả hiện tên Chương 13.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dời bản thảo giữa hai phạm vi ([P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md)); hoàn tác tạo Chương; Sao chép; lệnh Tauri và giao diện ([P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md), [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)).

## Bàn giao

- **Đã đọc 12/12 mục bước + 5/5 mục phiếu**, ma-rust 1/1, ma-ts 1/1, sửa góp ý 6/6. Đọc thêm duyet-pr.md §1 theo quyết định TL về B17. Đọc thêm các dòng sở hữu, danh mục, lỗi và lệnh để đối chiếu hợp đồng, mẫu PR để bàn giao. Xem phần tạo Doc trong N3 và `chapter.rs` để dùng chung đường tạo Chương, `story.rs` để lấy cỡ trang, `structure.rs` để ghi lịch sử, `storage/mod.rs` để kiểm ảnh chụp giao dịch. Xem `n3_editor/rename.rs` vì hàm cũ tự mở giao dịch. Xem phần khởi tạo chỉ mục trong `n5_search/index.rs`, `tests.rs` vì ca tìm kiếm cần kho có ID.
- **Đã xong** — N2 liệt kê Bản thảo theo chỗ chứa, lấy dòng đầu từ revision đang làm việc qua N4. Tạo Chương dùng Doc gốc, ghi vị trí trước và sau, chống lặp theo lượt. Chủ dự án cho phép thêm hàm N3 trong `rename.rs` để xóa tên Doc cùng giao dịch. Đã sinh kiểu TS và cập nhật cầu nối.
- **Kiểm** — 7/7 ca P-A51 đạt. Ca hồi quy `cargo test -p lilikan-core --lib rejects_reused_operation_for_another_eligible_draft` xanh trên mã cũ, đỏ khi bỏ so ID Doc ở bản sao thử. Mã cũ thiếu API, đã chạy đỏ qua lớp nối tạm với hàm vị trí và tạo Chương cũ. Kiểm lại riêng tìm kiếm trên `513510b0` với kho có ID. Đạt fmt, clippy, `cargo test --no-fail-fast` (1.796 đạt, 4 bỏ qua), hai bộ kiểm đặc tả, mọi `tools/check_*.py`, pnpm check, lint, format:check.
- **Còn mở** — Không còn (PR #582, Hà Đạt vòng 2, CI 5/5, gộp `dbff21f` 22/12). P-A52 dời bản thảo độc lập, P-B59 và P-B60 nối giao diện.
- **Tiêu hao** — 2 phiên. Không có số đo hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** — Không còn. TL chốt dùng cỡ trang Thư viện khi thiếu `limit`, cùng mốc sửa thì xếp ID Doc tăng dần. Khi thiếu mốc chèn, đặt sau Chương cuối cùng chỗ chứa. Nếu chỗ chứa trống thì đặt cuối Truyện và giữ Quyển đã chọn.

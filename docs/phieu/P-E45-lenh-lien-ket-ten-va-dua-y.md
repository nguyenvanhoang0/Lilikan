# P-E45 · Lệnh Tauri xác nhận tên trong bản văn và đưa ý vào Wiki

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Ý tưởng, Kiểm tra.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md); **Mở khóa** [P-E46](P-E46-dua-y-vao-wiki-tren-man.md), [P-E47](P-E47-ten-wiki-trong-vung-viet.md)

## Mục lục đọc

**4 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E45`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/wiki.rs` | dòng 1–182 | 1–182 | 417 |
| 2 | `src-tauri/src/editor.rs` | dòng 1–120 | 1–120 | 471 |
| 3 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 62–89 | 62–89 | 547 |
| 4 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 69–89 | 69–89 | 437 |

## Mục tiêu

Cửa sổ thật xác nhận «Ông Sáu» ở Chương 12, gõ thêm phía trước rồi lưu: đọc lại liên kết vẫn đúng chữ. Đưa một câu của ý vào hồ sơ, đọc từ ý thấy hồ sơ đã nhận.

## Phạm vi sửa

`src-tauri/src/wiki.rs`, `editor.rs`, `state.rs` (đăng ký điểm nối lưu của Wiki cạnh của Timeline), bộ thử adapter; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`, gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- `wiki_text_link_list`, `wiki_text_link_decide`, `wiki_text_link_relink`, `wiki_idea_adopt`, `wiki_idea_adoption_list`.
- Điểm nối lưu chạy cho mọi Doc, kể cả khi Wiki tắt; lỗi ở điểm nối làm hỏng lượt lưu thì tác giả thấy lỗi lưu như thường, chữ còn trong khung.
- Thêm điểm nối không làm chậm lưu: ghi số đo trước, sau với Chương 20.000 tiếng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12.
- **Ngoài miền:** ứng viên tên tự động ([P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md)).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu qua đường lưu thật của app.
- [ ] Hai điểm nối (Timeline, Wiki) cùng chạy trong một giao dịch.
- [ ] Các ca `ed_doc_save` cũ đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.

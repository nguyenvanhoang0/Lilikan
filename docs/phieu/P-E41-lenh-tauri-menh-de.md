# P-E41 · Lệnh Tauri của Mệnh đề

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Mệnh đề.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M86](P-M86-codec-goi-menh-de.md), [P-M91](P-M91-dong-menh-de-va-goi-y-dong.md) ([P-M40](P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md), [P-M41](P-M41-menh-de-luot.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md) đã gộp); **Mở khóa** [P-E42](P-E42-noi-man-menh-de.md)

## Mục lục đọc

**4 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E41`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/wiki.rs` | dòng 1–90 | 1–90 | 211 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 120–451 | 120–451 | 1.184 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 400–577 | 400–577 | 762 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 80–135 | 80–135 | 227 |

## Mục tiêu

Cửa sổ thật tạo «Ai làm vỡ chậu cây?», thêm lượt chứng kiến và lượt nói, đọc bảng câu trả lời, xem gợi ý đóng, đóng rồi mở lại.

## Phạm vi sửa

`src-tauri/src/proposition.rs` (mới), `main.rs`; `library.rs`, `timeline.rs`, `import_export.rs` và tệp chứa lệnh bật tắt công cụ: chỉ để nối điểm nối nêu ở Hợp đồng; bộ thử adapter; `crates/lilikan-core/src/modules/m06_prop/` thêm kiểu Req, Res và hàm tạo trọn bộ ở Hợp đồng; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`, gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- Mệnh đề: `prop_list`, `prop_get`, `prop_create`, `prop_question_set`, `prop_archive`, `prop_restore`.
- Đáp án và người: `prop_answer_add`, `prop_answer_revise`, `prop_answer_final_set`, `prop_participant_add`, `prop_participant_remove`.
- Lượt: `prop_turn_list`, `prop_turn_create`, `prop_turn_update`, `prop_turn_hidden_set`, `prop_orphan_hidden_set`.
- Bảng và điểm đóng: `prop_table_get`, `prop_closing_get`, `prop_close`, `prop_reopen`, `prop_closing_keep`, `prop_closing_restore` (Hoàn tác, theo `restore_closing` của P-M91).
- **Điểm nối của mô-đun:** đăng ký `PropositionPlaces` của [P-M70](P-M70-luot-menh-de-mat-canh.md) ở mọi lệnh dời, Lưu trữ, khôi phục Chương, Quyển, cảnh; gọi hàm xét lại khi bật lại công tắc và sau khi nhập gói. Phiếu lệnh nào của M5, M6, M7 gộp trước thì dựng **một** danh sách điểm nối chung ở adapter, phiếu sau thêm vào đó.
- Tạo mệnh đề kèm đáp án, người tham gia và lượt đầu trong **một** lệnh, một giao dịch: lõi có thêm một hàm tạo trọn bộ, tách phần làm việc trong giao dịch của `create_proposition` và `create_turn` (nay mỗi hàm tự mở giao dịch); hai hàm cũ giữ chữ ký và hành vi. Trùng câu hỏi: `conflict.state`, ID mệnh đề đã có ở `detail`, để màn mở mệnh đề đó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.000 mệnh đề, 200 lượt.
- **Ngoài miền:** nhập hàng loạt.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi lệnh một ca qua IPC thật; gửi lại `op_id`; Wiki tắt, Timeline tắt.
- [ ] Tạo hỏng giữa chừng: không có mệnh đề thiếu đáp án. Lượt đầu sai: không có mệnh đề nào.
- [ ] Xóa, Lưu trữ cảnh qua IPC thật: lượt của cảnh thành lượt mất cảnh; khôi phục thì về.
- [ ] Bảng 100 người, 200 lượt: ghi thời gian và cỡ JSON.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.

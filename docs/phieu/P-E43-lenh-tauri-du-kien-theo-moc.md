# P-E43 · Lệnh Tauri của Dữ kiện theo mốc

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Wiki × Timeline.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K06](P-K06-sua-va-hoan-tac-du-kien-theo-moc.md), [P-M85](P-M85-codec-goi-du-kien-theo-moc.md) ([P-M47](P-M47-trang-thai-theo-moc.md), [P-M58](P-M58-lich-su-thay-doi-du-kien.md), [P-M63](P-M63-giu-ban-ghi-da-go.md) đã gộp); **Mở khóa** [P-E44](P-E44-noi-wiki-x-timeline.md)

## Mục lục đọc

**4 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E43`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/wiki.rs` | dòng 1–90 | 1–90 | 211 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 200–347 | 200–347 | 458 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 330–403 | 330–403 | 277 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/history.rs` | dòng 1–115 | 1–115 | 359 |

## Mục tiêu

Cửa sổ thật ghi «nghề của Ông Sáu là giữ đèn từ Chương 12», tra tại Chương 11 và 13, xem lịch sử, gỡ bản ghi rồi lấy lại.

## Phạm vi sửa

`src-tauri/src/facts.rs` (mới), `main.rs`; `library.rs`, `timeline.rs`, `import_export.rs` và tệp chứa lệnh bật tắt công cụ: chỉ để nối điểm nối nêu ở Hợp đồng; bộ thử adapter; `crates/lilikan-core/src/modules/m07_facts/` thêm kiểu Req, Res và một hàm đọc cả lưới; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`, gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`; riêng `moc_fact_update` dựa vào giá trị đã xem, khác thì `conflict.stale`. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- Ghi: `moc_fact_record`, `moc_fact_update`, `moc_fact_remove`, `moc_fact_restore`, `moc_fact_undo` (hoàn tác lượt ghi). `update` và `undo` theo hàm của [P-K06](P-K06-sua-va-hoan-tac-du-kien-theo-moc.md).
- **Điểm nối của mô-đun:** đăng ký `FactsShift` của [P-M69](P-M69-doi-moc-anh-huong-du-kien.md) ở mọi lệnh dời, Lưu trữ, khôi phục Chương, Quyển, cảnh; gọi hàm xét lại khi bật lại công tắc và sau khi nhập gói. Phiếu lệnh nào của M5, M6, M7 gộp trước thì dựng **một** danh sách điểm nối chung ở adapter, phiếu sau thêm vào đó.
- Đọc: `moc_state_get`, `moc_history_list`, `moc_grid_get`.
- `moc_grid_get`: tối đa 100 hồ sơ, 300 Chương mỗi lượt; trả các băng giá trị đã gộp, kèm «Chưa xác định», «Cần đối chiếu» và lý do, để màn không tự tính.
- Kiểu giá trị theo từ điển trường của M2; sai kiểu `input.invalid` nêu trường.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** biên theo phút, sự kiện, đoạn văn ([P-K01](P-K01-du-kien-theo-moc-the-gioi.md), [P-K02](P-K02-du-kien-theo-doan-van.md)).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi lệnh một ca qua IPC thật.
- [ ] Dời, Lưu trữ Chương làm mốc qua IPC thật: việc của dữ kiện mở, đóng theo.
- [ ] Lưới khớp `state_at` ở mọi ô, so bằng bộ thử.
- [ ] 100 hồ sơ × 300 Chương: số câu SQL không tăng theo số ô; ghi số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.

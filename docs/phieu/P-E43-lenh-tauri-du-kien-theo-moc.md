# P-E43 · Lệnh Tauri của Dữ kiện theo mốc

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Wiki × Timeline.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Điểm nối chuyển sang [P-A84](P-A84-diem-noi-chung-cua-lenh.md) 29/12 theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080). TL sửa theo mô phỏng [#1174](https://github.com/nguyenvanhoang0/Lilikan/pull/1174) 29/12. [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 8; [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 5. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 2 (TL 29/12).

- **Làn** B · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1174 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K13](P-K13-doc-tu-dien-truong-qua-wiki-v1.md), [P-A84](P-A84-diem-noi-chung-cua-lenh.md), [P-M85](P-M85-codec-goi-du-kien-theo-moc.md) ([P-M47](P-M47-trang-thai-theo-moc.md), [P-M58](P-M58-lich-su-thay-doi-du-kien.md), [P-M63](P-M63-giu-ban-ghi-da-go.md) đã gộp) ([P-K06](P-K06-sua-va-hoan-tac-du-kien-theo-moc.md) đã gộp #1070); **Mở khóa** [P-E44](P-E44-noi-wiki-x-timeline.md)

## Mục lục đọc

**8 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E43`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/wiki.rs` | dòng 1–90 | 1–90 | 211 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 204–351 | 204–351 | 458 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 396–496 | 396–496 | 418 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/history.rs` | dòng 1–115 | 1–115 | 359 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/change.rs` | dòng 1–196 | 1–196 | 834 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 180–290 | 180–290 | 372 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 14–59 | 14–59 | 155 |
| 8 | `docs/quy-trinh/mien-ho-tro.md` | dòng 30–36 | 30–36 | 1.143 |

## Mục tiêu

Cửa sổ thật ghi «nghề của Ông Sáu là giữ đèn từ Chương 12», tra tại Chương 11 và 13, xem lịch sử, gỡ bản ghi rồi lấy lại.

## Phạm vi sửa

`src-tauri/src/facts.rs` (mới), `main.rs`; tệp điểm nối chung của P-A84; bộ thử adapter; `crates/lilikan-core/src/modules/m07_facts/` thêm kiểu Req, Res và một hàm đọc cả lưới; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`. Lệnh **tạo** chỉ có `moc_fact_record`: gửi lại cùng `op_id` trả ID cũ kèm **thay đổi trống** (đúng P-K06), khác nội dung `conflict.state`; màn đọc lại hồ sơ và báo «Đã ghi. Không hoàn tác được lượt này». Lệnh **đặt giá trị** (`update`, `remove`, `restore`, `undo`): áp lại cùng giá trị là thành công, xét **trước** `seen`, theo MHT-06; không dựng sổ biên nhận, màn giữ trạng thái đọc được trước khi ghi để Hoàn tác. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`. `moc_fact_update` so giá trị đã xem, khác thì `conflict.stale`.
- Ghi: `moc_fact_record`, `moc_fact_update`, `moc_fact_remove`, `moc_fact_restore`, `moc_fact_undo` (hoàn tác lượt ghi). `record`, `update` trả `FactChange` để Hoàn tác, theo hàm của [P-K06](P-K06-sua-va-hoan-tac-du-kien-theo-moc.md). `moc_fact_record`: `end` trống thì gọi `record_from` (cắt bản ghi trước), có `end`, kể cả «còn tiếp diễn», thì `record_span` (khoảng độc lập); ghi rõ khác biệt trong mô tả lệnh.
- Hồ sơ Dùng chung chưa ghi được theo Chương của một Truyện, như lõi hôm nay: `input.invalid` ở hồ sơ, màn nói rõ (TL 29/12).
- **Điểm nối của mô-đun:** [P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã nối `FactsShift` của [P-M69](P-M69-doi-moc-anh-huong-du-kien.md). Phiếu này chỉ thêm ca thử qua IPC. Không sửa N2, M4.
- Đọc: `moc_state_get` (Chương hoặc cảnh, và pha trước, tại, sau), `moc_history_list` (nhận «kèm bản ghi đã gỡ»), `moc_grid_get`.
- `moc_grid_get`: `Req` có Chương đầu, Chương cuối (tối đa 300) và danh sách hồ sơ (tối đa 100). **Danh sách trống** nghĩa là các hồ sơ có bản ghi, xếp theo tên, phân trang 100. ID thiếu, ở Truyện khác hay Dùng chung trả ở `missing`, không làm hỏng cả lượt.
  - **Băng tính theo đơn vị kể (cảnh),** kèm bảng Chương nào ứng với đơn vị nào: `state_at` tại một Chương chỉ xét cảnh đầu, nên giá trị đổi giữa Chương sẽ bị giấu.
  - Mỗi băng: trạng thái, giá trị, lý do, `fact_ids`, còn tiếp diễn hay không. Bản ghi bắt đầu trước Chương đầu của cửa sổ vẫn tính.
- **Kiểm kiểu lúc ghi** ở M7 bằng `attribute_definitions` của [P-K13](P-K13-doc-tu-dien-truong-qua-wiki-v1.md): chữ và ngày là chuỗi; số là số; tùy chọn là chuỗi ID; tham chiếu là `{"t":"ref"}` với một hồ sơ. Sai kiểu, tùy chọn của trường khác: `input.invalid` nêu trường. Tham chiếu xét theo **giá trị gửi lên**: một hồ sơ thì nhận, từ hai hồ sơ thì `input.invalid` (P-M47 để ngoài miền). Mã trường không có: ghi mới thì từ chối ở `attribute_code`; đọc và hoàn tác vẫn chạy.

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
- [ ] Lưới khớp `state_at` ở mọi **đơn vị kể**, dữ liệu thử có Chương nhiều cảnh và giá trị đổi giữa Chương; bản ghi đã gỡ không vào lưới.
- [ ] Sai kiểu, tùy chọn của trường khác, mã trường lạ. Ghi có cắt bản ghi trước, mất phản hồi, gửi lại.
- [ ] 100 hồ sơ × 300 Chương: số câu SQL không tăng theo số ô; ghi số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.

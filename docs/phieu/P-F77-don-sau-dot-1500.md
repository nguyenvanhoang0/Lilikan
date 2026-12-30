# P-F77 · Dọn lỗi nhỏ sau đợt gộp #1500: Bảng lệnh khi đọc hồ sơ lỗi, việc «Cần gắn lại» sót, chỗ cũ của cảnh nhập từ gói

- **Tạo lúc** 2026-12-31 00:25 (UTC+07:00)
- **Ảnh hưởng đến** Bảng lệnh, khung hồ sơ Wiki, Cần xử lý, Quyển, bộ thử.
- **Bản sửa của** Không có. Không có. Các mục Nên sửa và câu ở Bàn giao của [#1401](https://github.com/nguyenvanhoang0/Lilikan/pull/1401), [#1433](https://github.com/nguyenvanhoang0/Lilikan/pull/1433), [#1434](https://github.com/nguyenvanhoang0/Lilikan/pull/1434), [#1458](https://github.com/nguyenvanhoang0/Lilikan/pull/1458), [#1475](https://github.com/nguyenvanhoang0/Lilikan/pull/1475), [#1476](https://github.com/nguyenvanhoang0/Lilikan/pull/1476), [#1473](https://github.com/nguyenvanhoang0/Lilikan/pull/1473).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F77`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 92–132 | 92–132 | 209 |
| 2 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 395–440 | 395–440 | 108 |
| 3 | `app/src/lib/features/wiki-browse/WikiProfileView.svelte` | dòng 48–130 | 48–130 | 330 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 175–290 | 175–290 | 368 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/exchange/incoming.rs` | dòng 150–245 | 150–245 | 333 |
| 6 | `crates/lilikan-core/src/foundation/n4_versions/tests/compare_pasted.rs` | dòng 335–350 | 335–350 | 78 |

## Mục tiêu

Mở Bảng lệnh, gõ tên một nhân vật đúng lúc đọc hồ sơ hỏng: chỉ thấy lỗi và nút thử lại, không kèm câu «Không có kết quả khớp». Khôi phục lại Chương làm mốc của một dữ kiện thì việc «Cần gắn lại» của nó tự hết.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Bảng lệnh: đọc hồ sơ Wiki lỗi, đã có hàng từ danh sách khác hay chưa đều có thể hiện «Không có kết quả khớp» cạnh lỗi | có lỗi thì chỉ hiện lỗi và «Thử lại»; hàng đã đọc được vẫn còn |
| 2 | Khung hồ sơ: hai lượt `readFeatures` chạy chồng, câu trả lời của Truyện trước về sau thì thắng | chỉ lượt hỏi cuối được ghi; ca thử giữ lượt đầu chậm hơn lượt sau |
| 3 | Dữ kiện mất Chương mốc khi Timeline tắt, có một biên là cảnh: Chương trở lại mà việc «Cần gắn lại» vẫn mở | nguyên nhân cũ là Chương thì xét riêng phần Chương và đóng; nguyên nhân là cảnh thì chờ Timeline bật, không đoán |
| 4 | Dữ kiện của hồ sơ Dùng chung thiếu đích: ghi việc mà không có lý do | áp Bất biến 1 của P-G37 cho cả Dùng chung, ghi lý do; sửa ca của P-A37 theo |
| 5 | Nhập gói dời cảnh sang Quyển khác, rồi «Lấy lại cả Quyển»: chỗ cũ ghi trước lượt nhập vẫn được dùng | chỗ ghi ở Timeline khi nhập gói cũng gọi `invalidate_volume_undo_placement`, như Ý tưởng và Wiki đang làm |
| 6 | `wiki_idea_adoption_list` trả hồ sơ, không trả mục đã nhận ý | trả thêm mục nhận (`null` khi mục đã bỏ), để màn mở đúng chỗ |
| 7 | Dữ liệu mẫu của So sánh (`compare.sample.ts`) còn ghép đoạn theo thứ tự | khớp cách ghép theo chữ của lõi sau P-G18 |
| 8 | Ca «row 3» thứ nhất của `studio-tab-states.spec.js` đỏ chập chờn trên Windows: khung «Hai» cuộn xuống 1.471 thay vì đứng ở 0 | tìm vì sao khung cuộn. Lỗi thật thì sửa mã; do bộ thử thì chờ đúng dấu hiệu. Chạy 40 lượt không đỏ |

**Chỉ thêm ca thử, mã đang đúng:**

| # | Ca |
|---|---|
| 9 | Hoàn tác v3: điểm Viết tiếp đang ở v3 trở về v2 (`rename_undo.rs`) |
| 10 | So sánh `["Đi."]` với `["Đi!", "Đi."]`: «Đi.» đứng nguyên, «Đi!» là đoạn thêm; một cặp gần ngưỡng 0,5 chỉ khác chữ hoa |
| 11 | Câu của ý dời chỗ trong cùng một đoạn vẫn nối đúng hồ sơ (`src-tauri/src/tests/wiki/adoption.rs`) |
| 12 | Xem trước gộp hồ sơ khi có quan hệ đang ở Lưu trữ: `archived_relations` lớn hơn 0 |

## Phạm vi sửa

`app/src/lib/features/` (`command-palette/`, `wiki-browse/`, `versions/compare.sample.ts`), `app/tests/`; `crates/lilikan-core/src/modules/` (`m07_facts/`, `m04_tl/exchange/`, `m02_wiki/commands/adoption.rs`), `foundation/n4_versions/tests/`; `src-tauri/src/tests/wiki/`; dòng `wiki_idea_adoption_list` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` và kiểu TS sinh lại.

## Hợp đồng

- Mỗi hàng một ca thử. Hàng nào vướng thì để lại, ghi ở Bàn giao, không giữ các hàng khác.
- Hàng 6 chỉ thêm trường, không đổi trường cũ.
- Hàng 5: gọi hàm của N2 trong cùng giao dịch, Timeline không tự ghi bảng của N2.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-10; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** đổi cách tìm của Bảng lệnh; đổi định dạng gói.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca, hàng 1 đến 8
- [ ] Lõi và lệnh: hàng 3, 4, 5, 6
- [ ] Màn và bộ thử: hàng 1, 2, 7, 8
- [ ] Ca thêm: hàng 9 đến 12
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca; hàng 1 đến 5 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của Bảng lệnh, khung hồ sơ, Cần xử lý.

## Bàn giao

Điền trước khi mở PR.

## Bàn giao

Điền trước khi mở PR.

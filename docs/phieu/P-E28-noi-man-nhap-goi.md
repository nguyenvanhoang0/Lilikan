# P-E28 · Nhập gói có xem trước và chọn cách xử lý trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Cài đặt › Dữ liệu.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 10. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 2, 8. TL sửa theo mô phỏng [#1164](https://github.com/nguyenvanhoang0/Lilikan/pull/1164) 29/12.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1164 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) #956, [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) đã gộp) ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E28`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/ImportPackage.svelte` | dòng 1–90 | 1–90 | 328 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 38–42 | 38–42 | 344 |
| 3 | `app/src/lib/features/transfer/transfer.ts` | dòng 1–41 | 1–41 | 243 |
| 4 | `app/src/lib/features/transfer/transfer.ts` | dòng 89–150 | 89–150 | 274 |
| 5 | `src-tauri/src/import_export.rs` | dòng 156–340 | 156–340 | 447 |
| 6 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 160–202 | 160–202 | 394 |
| 7 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 230–274 | 230–274 | 514 |
| 8 | `app/src/lib/features/transfer/export-session.ts` | dòng 1–90 | 1–90 | 388 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/package/conflicts.rs` | dòng 30–64 | 30–64 | 120 |

## Mục tiêu

Tác giả chọn một gói `.zip` xuất từ máy khác. Xem trước nói gói có 1 Truyện, 12 Chương, 3 hồ sơ trùng, kèm tên và hai mốc sửa. Chọn «Nhận từ gói» cho hai mục, «Giữ trong kho» cho một, nhập xong thấy đúng.

## Phạm vi sửa

`app/src/lib/features/transfer/`, `app/src/lib/bridge/`, `app/tests/transfer.spec.js`; lõi: xem trước trả thêm số **theo loại** `{ kind, new, same, different, collides }` ở `n1_vault/import/items.rs`, và danh sách trường lệch kiểu ở `m02_wiki/package/conflicts.rs`; `src-tauri/src/import_export.rs` và bộ thử (`Ready` thêm trường, hộp chọn); bộ thử ở `crates/lilikan-core/tests/import_package/`; tệp sinh (phiếu cho phép).

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md); bản mẫu đổi ID có đuôi `-sample`, giữ bộ thử trên dữ liệu mẫu. Giữ cách hiện; các hàm ghi đổi sang chờ lõi trả lời, hộp ở lại khi lỗi. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- **Hộp chọn mở đúng một lần:** `Ready` trả `package_path`; Nhập gửi lại đúng đường dẫn đó, tên tệp trên màn lấy từ đó. Hộp chọn nhận tệp `.zip` **và thư mục gói**: app nay chỉ xuất ra thư mục, lõi đã đọc được cả hai.
- **`op_id`:** Chạy lại sau khi hủy hay hết hạn chờ thì cùng `op_id`; đổi lựa chọn hoặc xem trước lại thì `op_id` mới, vì lõi gắn `op_id` với bộ quyết định. Đổi kho khi đang xem trước thì bỏ kết quả.
- Lệnh: `vault_import_preview`, `vault_import`, `vault_job_status`, `vault_job_cancel`. Xem trước đủ số, tên, mốc sửa theo [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Ba lựa chọn cho từng mục và cho cả nhóm; lựa chọn lõi không cho thì mờ kèm lý do (`copy_blocked`, và lý do không lấy được của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md)). Sao chép cả Truyện theo [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md).
- **Trường lệch kiểu** (P-A64): hồ sơ ở máy và ở gói cùng một trường nhưng khác kiểu thì lõi dừng cả lượt nhập, kể cả khi chọn Giữ. Lõi đã có danh sách `conflicts` ([P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md)) nhưng chưa đưa ra kết quả của lệnh: `VaultImportPreviewRes::Ready` trả thêm danh sách đó, dạng `{ module, field_code, field_label, local_kind, incoming_kind, reason_key }`, tên trường lấy ở máy. Màn nêu tên từng trường, khóa nút Nhập, và khuyên: đổi kiểu trường ở một máy cho khớp rồi xuất gói lại. («Phục hồi thành kho riêng» chưa dùng được: lệnh phục hồi không đọc `.zip`.) Không suy từ nút Lấy bị tắt.
- Đóng thẻ việc nền không hủy việc; hủy là nút riêng. **Hủy giữa chừng giữ phần đã ghi,** như lõi, bản thiết kế và [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md): thẻ nói «Mục đã nhập xong vẫn giữ» và có Chạy lại.
- **Kho đổi sau khi xem trước:** lõi chỉ dừng với mục mô-đun mới khác; Chương, Truyện thì ghi phần còn lại và liệt kê ở `unresolved_items` của biên nhận. Xong việc thì đọc danh sách đó, trừ mục xung đột định danh đã báo trước; còn mục nào thì nêu số và mời xem trước lại.
- Số ở thẻ khi xong tính từ xem trước và lựa chọn; không dùng `item_count` (đếm từng bản ghi).
- «Tạo bản sao cả Truyện» là một nút ở bước xem trước, có cả khi «Không có gì mới»: bản thiết kế chưa vẽ, ghi Chỗ lệch.
- Gói hỏng, gói mới hơn app, thiếu chỗ trống: mỗi loại một câu theo `loi.toml`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; gói 2 GB, 500 mục khác nhau (mức của P-A64).
- **Ngoài miền:** xuất một Truyện thành một tệp `.zip` ([P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md), [P-E69](P-E69-nut-xuat-goi-mot-truyen.md)); phục hồi từ `.zip`; nhập `.docx`, `.md`, `.txt`; nhập từ thư mục mạng.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu với thư mục gói do app xuất và với chính thư mục đó nén lại; nhập lại lần hai không nhân đôi. Hộp chọn mở đúng một lần.
- [ ] Hủy sau lô đầu, Chạy lại: xong đủ, không nhập lại từ đầu. Hủy, đổi một lựa chọn rồi Nhập: được.
- [ ] Sửa một Chương sau khi xem trước rồi Nhập: màn nói Chương đó chưa xử lý. Áp «Nhận từ gói» cho tất cả khi có mục bị chặn: mục bị chặn giữ nguyên.
- [ ] 500 mục khác nhau: danh sách không vẽ hết một lượt. Số theo loại bằng số thật sau khi nhập.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi định dạng gói; nhập tệp rời.

## Bàn giao

Điền trước khi mở PR.

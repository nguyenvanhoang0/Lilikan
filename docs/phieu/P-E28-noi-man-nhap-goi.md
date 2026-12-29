# P-E28 · Nhập gói có xem trước và chọn cách xử lý trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Cài đặt › Dữ liệu.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 10. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 2, 8.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) #956, [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) đã gộp) ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E28`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/ImportPackage.svelte` | dòng 1–90 | 1–90 | 328 |
| 2 | `app/src/lib/features/transfer/transfer.ts` | dòng 1–80 | 1–80 | 396 |
| 3 | `src-tauri/src/import_export.rs` | dòng 1–120 | 1–120 | 287 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 38–42 | 38–42 | 344 |
| 5 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 70–148 | 70–148 | 597 |

## Mục tiêu

Tác giả chọn một gói `.zip` xuất từ máy khác. Xem trước nói gói có 1 Truyện, 12 Chương, 3 hồ sơ trùng, kèm tên và hai mốc sửa. Chọn «Lấy bản gói» cho hai mục, «Giữ bản máy» cho một, nhập xong thấy đúng.

## Phạm vi sửa

`app/src/lib/features/transfer/`, `app/src/lib/bridge/`, `app/tests/transfer.spec.js`; lõi: xem trước trả thêm số **theo loại** `{ kind, new, same, different }` ở `n1_vault/import/`, và danh sách trường lệch kiểu, kèm tệp sinh (phiếu cho phép).

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh: `vault_import_preview`, `vault_import`, `vault_job_status`, `vault_job_cancel`. Xem trước đủ số, tên, mốc sửa theo [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Ba lựa chọn cho từng mục và cho cả nhóm; lựa chọn lõi không cho thì mờ kèm lý do (`copy_blocked`, và lý do không lấy được của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md)). Sao chép cả Truyện theo [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md).
- **Trường lệch kiểu** (P-A64): hồ sơ ở máy và ở gói cùng một trường nhưng khác kiểu thì lõi dừng cả lượt nhập, kể cả khi chọn Giữ. Lõi đã có danh sách `conflicts` ([P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md)) nhưng chưa đưa ra kết quả của lệnh: `VaultImportPreviewRes::Ready` trả thêm danh sách đó, hai kiểu là hai trường riêng thay cho chuỗi ở `detail`. Màn nêu tên từng trường, khóa nút Nhập, và chỉ lối ra: «Phục hồi gói thành một kho riêng để xem». Không suy từ nút Lấy bị tắt.
- Đóng thẻ việc nền không hủy việc; hủy là nút riêng. Kho đổi sau khi xem trước: lõi báo thì xem trước lại, giữ lựa chọn còn khớp.
- Gói hỏng, gói mới hơn app, thiếu chỗ trống: mỗi loại một câu theo `loi.toml`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; gói 2 GB, 500 mục khác nhau (mức của P-A64).
- **Ngoài miền:** nhập `.docx`, `.md`, `.txt`; nhập từ thư mục mạng.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu với gói do app xuất; nhập lại lần hai không nhân đôi.
- [ ] Hủy giữa chừng: kho như trước.
- [ ] 500 mục khác nhau: danh sách không vẽ hết một lượt. Số theo loại bằng số thật sau khi nhập.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi định dạng gói; nhập tệp rời.

## Bàn giao

Điền trước khi mở PR.

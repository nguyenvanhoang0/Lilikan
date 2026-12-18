# P-A36 · Nhập gói ZIP đi hết đường vùng tạm và ghi

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** `vault_import` (P-B24 nối adapter), hộp chọn ZIP của P-B24.
- **Bản sửa của** Không có. Tách từ Chặn B2 của PR #279 (P-B24) theo quyết định TL 18/12 (issuecomment trên #279).

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** — ([P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md), [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), [P-A28](P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md) đã gộp); **Mở khóa** ca ZIP của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md)

## Mục lục đọc

**4 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A36`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md` | Bất biến | 31–37 | 257 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/staging.rs` | dòng 163–198 | 163–198 | 116 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 85–105 | 85–105 | 77 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/archive.rs` | dòng 64–112 | 64–112 | 208 |

## Mục tiêu

Gói ZIP đã qua xem trước thì nhập được: cùng tệp `goi.zip` hợp lệ đi qua `vault_import_preview` rồi `vault_import`, dữ liệu đọc được sau commit; gửi lại cùng `job_id` (MHT-06) không tạo bản ghi trùng. Hiện bước dựng vùng tạm chỉ nhận thư mục (`staging.rs` gọi `check_directory`) nên ZIP qua xem trước nhưng hỏng ở bước nhập.

## Bất biến

1. Vùng tạm của ZIP dựng từ đúng các mục bộ kiểm P-A28 đã duyệt: cùng kiểm đường dẫn, manifest, hash và giới hạn `[goi] giai_nen_*`; không giải nén mục nào chưa qua kiểm.
2. Mọi bước sau vùng tạm (hòa giải, ghi, biên nhận, thử lại, hủy, dọn) giống hệt gói thư mục; N1 lo vùng tạm, hủy và gửi lại, adapter chỉ chuyển yêu cầu và trạng thái.
3. Sau khi vùng tạm đã công bố hoặc việc đã Done, gửi lại cùng `job_id` đối chiếu SHA-256 của byte gốc `manifest.json` và giữ kiểm quyết định của P-A26. Chỉ mở manifest trong ZIP, dùng lại vùng tạm đã xác thực, không ghi trùng; sau Done trả cùng biên nhận. ZIP nén lại có cùng byte manifest vẫn là cùng gói. Manifest đổi trả `conflict.state`.
4. Hủy giữa lúc giải nén để lại kho như trước lượt; vùng tạm dở bị dọn theo P-A26.

## Bảng ca

| # | Gói | Ngắt hoặc thao tác | Được |
|---|---|---|---|
| 1 | ZIP hợp lệ 2 Chương | — | xem trước rồi nhập, đọc lại đủ 2 Chương |
| 2 | Cùng ZIP | gửi lại cùng `job_id` sau Done | cùng biên nhận, 0 bản ghi mới |
| 3 | Cùng ZIP | ngắt sau khi giải nén xong, trước ghi; gửi lại | không giải nén lại, ghi một lần |
| 4 | ZIP có mục `../x` | — | từ chối như P-A28, không tạo vùng tạm |
| 5 | ZIP vượt tỷ lệ nén | — | từ chối như P-A28 |
| 6 | Cùng ZIP | hủy giữa giải nén | kho như trước, vùng tạm dọn |
| 7 | Gói thư mục (hồi quy) | — | như trước, không đổi |
| 8 | Thay `goi.zip` bằng gói khác | gửi lại cùng `job_id` trước ghi và sau Done | `conflict.state`, vùng tạm hoặc biên nhận cũ giữ nguyên, 0 bản ghi mới |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (staging, archive) và bộ thử. Không sửa `src-tauri/`.

## Hợp đồng

Không đổi lệnh và mã lỗi. Không thêm tham số.

## Miền hỗ trợ

MHT-02, MHT-06, MHT-13.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Vùng tạm từ ZIP, gửi lại và hủy
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Tám ca của Bảng ca đạt. Ca 7 hồi quy chạy xanh trên mã cũ, bảy ca ZIP báo đỏ.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Adapter và hộp chọn (P-B24); định dạng tệp rời .docx, .md, .txt.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu + 1/1 mục Rust. Đọc thêm phần nội dung công việc của P-A36, quyết định B2 ở PR #279 và PR TL #375 để xác định phạm vi N1 và lượt nối IPC. Đối chiếu P-A26 (Bất biến, Bảng ca, Bàn giao), các đoạn liên quan trong `import/{staging,archive,apply,resume}.rs`, `import/apply/receipts.rs`, bộ thử ZIP và gửi lại, cùng hạ tầng điểm ngắt và lỗi tệp để đặt biên ca đỏ. Tra mẫu PR, phần Bàn giao và Phiếu Cơ chế của `phieu-viec.md`, quyền sở hữu N1 và các dòng danh mục về nhập gói để kiểm quy trình và hợp đồng.
- **Đã xong** Nhận phiếu ở `1dbdd9b`; đã nộp [kế hoạch bảy ca trên PR nháp #379](https://github.com/nguyenvanhoang0/Lilikan/pull/379#issuecomment-7829835047).
- **Kiểm** Cổng `bat-dau` đạt trên `main` tại `4f2a94a`. Ca đỏ và bộ kiểm đầy đủ thuộc phiên viết mã.
- **Còn mở** Chờ «Xác nhận kế hoạch» trước ca đỏ và triển khai. P-B24 kiểm IPC sau khi P-A36 lên `main`.
- **Tiêu hao** 1 phiên. Môi trường không cung cấp số đo hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Khi gửi lại cùng `job_id` sau khi dọn vùng tạm, đề xuất nhận diện cùng ZIP bằng dấu byte nén. ZIP được đóng nén lại dù giữ nguyên manifest được xem là nguồn khác. TL xác nhận cách hiểu này?

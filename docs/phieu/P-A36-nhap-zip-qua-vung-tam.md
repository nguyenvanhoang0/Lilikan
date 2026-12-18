# P-A36 · Nhập gói ZIP đi hết đường vùng tạm và ghi

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** `vault_import` (P-B24 nối adapter), hộp chọn ZIP của P-B24.
- **Bản sửa của** Không có. Tách từ Chặn B2 của PR #279 (P-B24) theo quyết định TL 18/12 (issuecomment trên #279).

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** Codex (@nguyenvanhoang0)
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
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Tám ca của Bảng ca đạt. Ca 7 hồi quy chạy xanh trên mã cũ, bảy ca ZIP báo đỏ.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Adapter và hộp chọn (P-B24); định dạng tệp rời .docx, .md, .txt.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu + 5/5 mục tiếp tục + 4/4 mục phiếu + 1/1 mục Rust. Đọc thêm Bất biến và Bảng ca của P-A36, P-A26, quyết định tách ở #279/#375 và quyết định cùng điều kiện duyệt trên #379. Đối chiếu mục tự duyệt, mẫu PR, quyền sở hữu và danh mục để kiểm phạm vi và hợp đồng. Đọc các đoạn liên quan trong `import/`, `package/reader.rs`, hạ tầng điểm ngắt và tạo Chương để xác định biên thử và bộ đọc dùng chung. Đối chiếu đoạn gọi tiến trình con của hai bộ thử hồi phục và dấu Wiki để kiểm lỗi lần chạy nhanh.
- **Đã xong** Commit `f23d6a4`: ZIP hợp lệ nhập được qua N1. P-A28 kiểm tên mục, manifest, hash và trần trước khi dựng bản riêng. Vùng tạm và căn cứ nguồn theo `job_id` công bố cùng lúc, dùng lại được trước khi gắn căn cứ yêu cầu P-A26. Gửi lại chỉ đọc manifest. Sau Done trả biên nhận cũ. Manifest đổi xung đột ở cả hai biên. Hủy trong lúc đọc hoặc chép dọn lượt dở, giữ dữ liệu trước lượt.
- **Kiểm** Bảy ca ZIP đỏ trên mã cũ, ca 7 hồi quy xanh. Tám ca nghiệm thu và 46 ca nhập đạt sau sửa. Fmt, Clippy, 1.051 ca Rust (3 bỏ qua theo bộ thử), SQLite 2.318 ca, hợp đồng 224 ca, mọi `tools/check_*.py` và ba lệnh pnpm đạt. CI theo PR.
- **Còn mở** Lượt nối P-B24 dùng `stage_import_package_with_cancel` và kiểm ZIP qua IPC sau khi P-A36 lên `main`.
- **Tiêu hao** 2 phiên. Môi trường không cung cấp số đo hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Không có.

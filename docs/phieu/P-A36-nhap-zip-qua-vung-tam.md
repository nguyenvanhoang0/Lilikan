# P-A36 · Nhập gói ZIP đi hết đường vùng tạm và ghi

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** `vault_import` (P-B24 nối adapter), hộp chọn ZIP của P-B24.
- **Bản sửa của** Không có. Tách từ Chặn B2 của PR #279 (P-B24) theo quyết định TL 18/12 (issuecomment trên #279).

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** — ([P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md), [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), [P-A28](P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md) đã gộp); **Mở khóa** ca ZIP của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md)

## Mục lục đọc

**4 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A36`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md` | Bất biến | 31–37 | 257 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/staging.rs` | dòng 163–198 | 163–198 | 116 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 85–105 | 85–105 | 77 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/archive.rs` | dòng 67–130 | 67–130 | 267 |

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
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Adapter và hộp chọn (P-B24); định dạng tệp rời .docx, .md, .txt.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 4/4 mục phiếu. Đọc báo cáo vòng 1, các quyết định chủ dự án và kiểm góp ý gắn dòng trên #379. Đọc thêm P-A23 (Đã chốt, Bất biến), P-A26 (ca dọn và thử lại), `ImportProof::finish`, bộ ánh xạ I/O và hạ tầng thử để xác định quyền dọn và biên thử lại. Xem đoạn bộ thử lưu ảnh để đối chiếu lỗi mở lại kho khi chạy toàn bộ.
- **Đã xong** Commit `2615b53` sửa hai Chặn. Với Done, đối chiếu manifest với biên nhận đã lưu rồi xác thực căn cứ yêu cầu trước khi dọn tiếp, kể cả khi dấu nguồn trong vùng tạm đã bị xóa. Vùng tạm chờ ghi vẫn cần dấu nguồn. Đọc ZIP khi staging dùng ánh xạ và ngân sách P-A23. Hai đường dùng chung bộ đọc danh sách codec từ biên nhận. Đã cập nhật dòng và số chữ trong mục lục P-A36.
- **Kiểm** `cargo test --locked -p lilikan-core --lib review_b` đỏ trên mã trước sửa vì thiếu dấu nguồn sau dọn dở, ánh xạ nhầm lỗi quyền và bỏ qua điểm tiêm khóa chia sẻ. Các hồi quy và ca kề bên đã xanh. Fmt, Clippy, 1.054 ca Rust (3 bỏ qua theo bộ thử), SQLite 2.319 ca, hợp đồng 225 ca, mọi `tools/check_*.py` và ba lệnh pnpm đạt. Lượt Rust đầy đủ chạy lại với 4 luồng sau khi ca lưu ảnh gặp `vault.locked`. Mục lục P-A36 hết cảnh báo. CI theo PR.
- **Đã gộp** PR #379 (`6ce2e05`), lethihaha Đạt vòng 2 trên `8bb95e4`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50298670701).
- **Còn mở** P-B24 nối cờ hủy và kiểm ZIP qua IPC sau khi P-A36 lên `main`.
- **Tiêu hao** 3 phiên. Môi trường không cung cấp số đo hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Không có.

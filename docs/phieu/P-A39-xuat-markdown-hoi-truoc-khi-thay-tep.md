# P-A39 · Xuất Markdown hỏi trước khi thay tệp đã có

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** [P-A19](P-A19-xuat-chuong-markdown.md) (đã xong), lệnh `vault_export` của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md), [P-B51](P-B51-sao-chep-va-xuat-chuong-tu-soan-thao.md), màn xuất của B4.
- **Bản sửa của** [P-A19](P-A19-xuat-chuong-markdown.md). Lượt kiểm 16:30 18/12 (🔴): lõi so băm rồi `fs::rename` đè tệp cùng tên, mất phần tác giả sửa ngoài Lilikan. Chủ dự án chốt 22:23: hỏi trước khi thay.

- **Làn** A · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** P-B51

## Mục lục đọc

**2 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A39`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A19-xuat-chuong-markdown.md` | Bất biến | 43–52 | 358 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/files.rs` | dòng 120–215 | 120–215 | 260 |

## Mục tiêu

Lõi đã không thay tệp khác nội dung (`verify_file` ở `export/files.rs` trả `conflict.state` «Export path is occupied»), nên mục 🔴 lượt 16:30 là báo nhầm (Sửa 19/12 theo lượt kiểm 22:30 và 07:30, chủ dự án đồng ý 08:14). Phần thiếu: xuất ba Chương, tệp 2 đã sửa ngoài Lilikan; hiện tệp 1 đã ghi rồi mới dừng ở tệp 2 và giao diện không biết tên tệp nào trùng. Sau phiếu này: kiểm cả ba trước khi ghi, không ghi gì, trả danh sách tệp trùng; gửi lại với cờ thay thì thay.

## Bất biến

1. Tệp đích đã có, khác nội dung và không do chính `job_id` này ghi: không ghi tệp nào, trả `conflict.state` với `fields[]`, mỗi tệp một mục `{field: <tên tệp>, reason_key: "exists"}` (`detail` chỉ là chuỗi chẩn đoán). Kiểm toàn bộ tệp của lượt trước khi ghi tệp đầu tiên.
2. Cờ `replace_existing: bool` (mặc định false) nằm trong Req của `vault_export`, gửi lại bằng `job_id` mới (cùng `job_id` là thử lại, Bất biến 3). Có cờ thì thay đúng các tệp trùng, vẫn qua tệp tạm và đổi tên.
3. Thử lại cùng `job_id` (Bất biến 4 của P-A19) giữ nguyên: tệp do chính lượt này ghi thì dùng lại, không hỏi.
4. Tệp có sẵn trùng băm với nội dung sắp ghi: coi như đã đúng, không hỏi.

## Bảng ca

| # | Thư mục đích | Được |
|---|---|---|
| 1 | Có `003-Chương 3.md` đã sửa | `conflict.state`, tệp giữ nguyên |
| 2 | Như ca 1, gửi lại có cờ thay | tệp thay bằng bản mới |
| 3 | Có tệp trùng băm | không hỏi, coi như xong |
| 4 | Ngắt sau tệp 2 của 3, chạy lại cùng `job_id` | không hỏi, ghi tệp 3 (hồi quy P-A19) |
| 5 | Ba tệp, tệp 2 trùng tên đã sửa | không ghi tệp nào, `fields[]` có tệp 2 |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/` và bộ thử.

## Hợp đồng

Mã lỗi có sẵn `conflict.state`; không thêm mã. Trường `replace_existing` ghi ở `lenh_nen_v0.toml` (TL 19/12); adapter P-B24 truyền trường này. Giao diện hỏi «Thay tệp cũ?» ở P-B51 và màn xuất.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Kiểm trùng trước khi ghi, cờ thay
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Năm ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 3 và 4 là hồi quy, xanh trên mã cũ).
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tự đặt tên mới cho tệp; giao diện; adapter.

## Bàn giao

- **Đã đọc 12/12 mục bước + 2/2 mục phiếu**, thêm 5/5 mục `tiep-tuc` và 1/1 mục `ma-rust`. Đọc thêm quyết định TL ở #400 và bản chốt ở #402. Đối chiếu `SO_HUU.toml`, mẫu PR, `phieu-viec.md` phần Bàn giao và Cơ chế, `duyet-pr.md` mục 1–6 và phần Cơ chế/L3 ở mục 7 để kiểm quy trình. Tra `vault_export` và `conflict.state` trong hợp đồng. Xem đoạn liên quan ở `export/{mod,files,snapshot,tests}.rs`, `jobs.rs`, `common/error.rs`, `common/breakpoint/registry.rs` và ca cấu trúc lỗi ở `import/tests.rs` để đối chiếu luồng, điểm ngắt và kiểu lỗi. Xem lệnh thiết lập, kiểm nhanh và CI để chạy đúng môi trường.
- **Đã xong** Lõi kiểm cả lượt trước khi ghi, trả mọi tên trùng qua `fields[]`; ID mới có `replace_existing: true` mới cấp quyền thay. Job lưu từ trước mặc định false. Commit mã `5c10c94`.
- **Kiểm** Ba ca bảng đỏ trên mã cũ, hai ca hồi quy xanh. Bộ thử xuất xanh 34/34. Kiểm nhanh, Rust fmt/clippy/test, SQLite, hợp đồng, mọi `tools/check_*.py` và app check/lint/format đều đạt. Dùng môi trường Lilikan có sẵn trong workspace sau khi script thiết lập dừng ở cache mặc định chỉ đọc. CI Linux/Windows xem phần Checks của PR #400.
- **Còn mở** P-B24 truyền cờ ở adapter. P-A39 mở khóa P-B51.
- **Tiêu hao** Số phiên 2. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo.

**Câu hỏi cho chủ dự án**

- Khi tệp thay đổi từ lúc tác giả thấy báo trùng đến lúc gửi ID xác nhận mới, có cần phía gọi gắn xác nhận với lần báo trùng cụ thể không? Lõi kiểm băm trong lượt mới và kiểm lại sát lúc công bố. Cần chốt riêng nếu phải bảo vệ khi tiến trình ngoài thay đích đồng thời với đổi tên.

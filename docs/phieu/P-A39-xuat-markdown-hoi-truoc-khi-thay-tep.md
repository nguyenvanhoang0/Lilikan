# P-A39 · Xuất Markdown hỏi trước khi thay tệp đã có

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** [P-A19](P-A19-xuat-chuong-markdown.md) (đã xong), lệnh `vault_export` của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md), [P-B51](P-B51-sao-chep-va-xuat-chuong-tu-soan-thao.md), màn xuất của B4.
- **Bản sửa của** [P-A19](P-A19-xuat-chuong-markdown.md). Lượt kiểm 16:30 18/12 (🔴): lõi so băm rồi `fs::rename` đè tệp cùng tên, mất phần tác giả sửa ngoài Lilikan. Chủ dự án chốt 22:23: hỏi trước khi thay.

- **Làn** A · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** P-B51

## Mục lục đọc

**2 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A39`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A19-xuat-chuong-markdown.md` | Bất biến | 43–52 | 358 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/files.rs` | dòng 141–254 | 141–254 | 310 |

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
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #400, CI 5/5, gộp 74bea38 19/12).

## Không làm

Tự đặt tên mới cho tệp; giao diện; adapter.

## Bàn giao

- **Đã đọc 12/12 mục bước + 2/2 mục phiếu**, thêm 5/5 mục `tiep-tuc`, 6/6 mục `sua-gop-y` và 1/1 mục `ma-rust`. Đọc quyết định #402, báo cáo của Hà và quyết định TL vòng 1 trên #400. Xem thêm đoạn khai báo đang sửa trên `main`, `duyet-pr.md` phần Cơ chế/L3, `jobs.rs`, `export/snapshot.rs` và bộ điểm ngắt để xác định biên cam kết SQLite, quyền thay bền và ca tái hiện.
- **Đã xong** Tiền kiểm cả lượt trả tên trùng qua `fields[]`. Mục xuất của ID xác nhận mới giữ tên và băm đích đã duyệt trước khi công bố. Cùng ID dùng lại quyền đã lưu. Đích khác kết quả chỉ được thay khi băm khớp quyền đã lưu. Xung đột giữ byte tác giả và tiến độ đã commit. Mục cũ thiếu băm thay không có quyền thay. Commit mã `8614293`.
- **Kiểm** `cargo test --locked --offline -p lilikan-core foundation::n1_vault::export::` đỏ B1a–B1c trên `286c7e9`, xanh 39/39 sau sửa. Ca tệp đổi sau khi ghi tạm và ca tiếp tục khi tệp 2 giữ nguyên đều xanh. Kiểm nhanh, Rust fmt/clippy/test, SQLite, hợp đồng, mọi `tools/check_*.py` và app check/lint/format đạt cục bộ. Kết quả CI trên PR #400.
- **Còn mở** Phần nối xác nhận ở P-B24/P-B51 chờ TL chốt trường tham chiếu lần báo trùng. TL yêu cầu cập nhật kế hoạch theo #402. Kế hoạch cập nhật được đăng trước khi viết mã theo yêu cầu tiếp tục của chủ dự án. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/400#issuecomment-7858905963) · [Kế hoạch cập nhật](https://github.com/nguyenvanhoang0/Lilikan/pull/400#issuecomment-7858969458)
- **Tiêu hao** Số phiên 3. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh chưa có số đo.

**Câu hỏi cho chủ dự án**

- Chờ PR TL chốt trường gắn ID xác nhận với đích, danh sách và phiên bản trong lần báo trùng. Lõi hiện chốt băm khi nhận ID mới và kiểm lại sau khi ghi tệp tạm. Bảo đảm cho tiến trình ngoài chen giữa lần kiểm cuối và đổi tên cần phiếu hệ tệp riêng nếu được đưa vào phạm vi.

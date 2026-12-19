# P-A39 · Xuất Markdown hỏi trước khi thay tệp đã có

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** [P-A19](P-A19-xuat-chuong-markdown.md) (đã xong), lệnh `vault_export` của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md), [P-B51](P-B51-sao-chep-va-xuat-chuong-tu-soan-thao.md), màn xuất của B4.
- **Bản sửa của** [P-A19](P-A19-xuat-chuong-markdown.md). Lượt kiểm 16:30 18/12 (🔴): lõi so băm rồi `fs::rename` đè tệp cùng tên, mất phần tác giả sửa ngoài Lilikan. Chủ dự án chốt 22:23: hỏi trước khi thay.

- **Làn** A · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** P-B51

## Mục lục đọc

**2 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A39`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A19-xuat-chuong-markdown.md` | Bất biến | 43–52 | 358 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/files.rs` | dòng 120–215 | 120–215 | 260 |

## Mục tiêu

Xuất Chương 3 ra `003-Chương 3.md`, sửa tệp đó bằng Notepad, xuất lại vào cùng thư mục: lõi không ghi gì và trả `conflict.state` kèm tên tệp; gửi lại cùng yêu cầu với cờ cho phép thay thì mới thay.

## Bất biến

1. Tệp đích đã có mà không do chính `job_id` này công bố trước đó (băm khác băm lượt này đã ghi): không ghi, trả `conflict.state`, `detail.files` liệt kê tên tệp trùng. Kiểm toàn bộ tệp của lượt trước khi ghi tệp đầu tiên.
2. Yêu cầu mang cờ cho phép thay (tên trường người làm chọn, ghi vào `lenh_nen_v0.toml` qua TL) thì thay đúng các tệp đó, vẫn qua tệp tạm và đổi tên.
3. Thử lại cùng `job_id` (Bất biến 4 của P-A19) giữ nguyên: tệp do chính lượt này ghi thì dùng lại, không hỏi.
4. Tệp có sẵn trùng băm với nội dung sắp ghi: coi như đã đúng, không hỏi.

## Bảng ca

| # | Thư mục đích | Được |
|---|---|---|
| 1 | Có `003-Chương 3.md` đã sửa | `conflict.state`, tệp giữ nguyên |
| 2 | Như ca 1, gửi lại có cờ thay | tệp thay bằng bản mới |
| 3 | Có tệp trùng băm | không hỏi, coi như xong |
| 4 | Ngắt sau tệp 2 của 3, chạy lại cùng `job_id` | không hỏi, ghi tệp 3 (hồi quy P-A19) |
| 5 | Ba tệp, tệp 2 trùng tên đã sửa | không ghi tệp nào, `detail.files` có tệp 2 |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/` và bộ thử. Tên trường cờ thay: TL ghi vào `lenh_nen_v0.toml` khi duyệt kế hoạch.

## Hợp đồng

Mã lỗi có sẵn `conflict.state`; không thêm mã. Giao diện hỏi «Thay tệp cũ?» ở P-B51 và màn xuất.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Kiểm trùng trước khi ghi, cờ thay
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Năm ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 4 là hồi quy).
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tự đặt tên mới cho tệp; giao diện; adapter.

## Bàn giao

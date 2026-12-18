# P-A35 · Thế hệ sao lưu trả giờ công bố

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** `vault_backup_list` (P-B24 nối adapter, P-B28 dùng), màn B4 của [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md).
- **Bản sửa của** Không có. Tách từ dòng Cần chốt (a) của P-B26, chủ dự án chốt 18/12.

- **Làn** A · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-B28](P-B28-noi-man-sao-luu-lenh-that.md)

## Mục lục đọc

**3 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A35`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 86–123 | 86–123 | 191 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 60–87 | 60–87 | 82 |
| 3 | `docs/phieu/P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md` | Miền hỗ trợ › khối Đã chốt 18/12 | 61–69 | 220 |

## Mục tiêu

Mỗi thế hệ trong kết quả đọc trạng thái sao lưu mang giờ công bố đã ghi bền: thế hệ công bố lúc 1.765.000.000.000 ms trả đúng số đó, kể cả sau khi mở lại kho.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` (kiểu và bộ thử). Không sửa `src-tauri/` (P-B24, P-B28 nối).

## Hợp đồng

- `BackupGeneration` thêm `published_utc_ms: i64`, lấy từ `Publication.published_utc_ms` đã ghi khi công bố. Không đọc giờ hệ tệp, không tính lại.
- Mọi đường trả `BackupGeneration` (đọc trạng thái, lượt sao lưu vừa chạy, gửi lại cùng việc) trả cùng giá trị cho cùng thế hệ.
- Không đổi định dạng tệp công bố, không migration.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-05). Thế hệ do bản Lilikan cũ công bố mà thiếu giờ: ngoài miền (mọi bản đã có trường này từ P-A16).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Thêm trường và nối mọi đường trả
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai thế hệ công bố ở 1.000 và 2.000 ms (đồng hồ thử P-A14): đọc trạng thái trả theo thứ tự công bố với đúng hai giờ đó.
- [x] Đóng rồi mở lại kho: giờ của từng thế hệ không đổi.
- [x] Lượt sao lưu trả thế hệ vừa công bố và lượt gửi lại cùng việc trả cùng `published_utc_ms`.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Số Truyện trong thế hệ (bỏ ở v0); hiển thị giờ (P-B26); adapter (P-B24, P-B28).

## Bàn giao

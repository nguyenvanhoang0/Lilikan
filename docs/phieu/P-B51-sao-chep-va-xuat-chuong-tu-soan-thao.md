# P-B51 · Sao chép toàn Chương và xuất Markdown từ Soạn thảo

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** menu ⋯ của Chương trong Soạn thảo, cầu `app/src/lib/bridge/`; dùng lõi xuất của [P-A19](P-A19-xuat-chuong-markdown.md) qua lệnh `vault_export` của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md).
- **Bản sửa của** Không có. Tách từ dự kiến P-B25 (18/12), phần ED-07.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md), [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) (thẻ việc nền dùng chung); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B51`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | 2. Danh mục yêu cầu Writing Studio › dòng ED-07 | 32–32 | 90 |
| 2 | `docs/phieu/P-A19-xuat-chuong-markdown.md` | Cách biểu diễn (đã chốt 12/12, TL; chủ dự án có thể đổi trước khi giao) | 25–42 | 378 |
| 3 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 204–230 | 204–230 | 143 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | Thẻ việc nền | 231–254 | 164 |

## Mục tiêu

Từ Chương đang mở, tác giả sao chép cả Chương ra clipboard (Markdown theo cách biểu diễn của P-A19, hoặc văn bản thuần) trong 2 thao tác, và xuất Chương ra tệp `.md` UTF-8 trong 3 thao tác; mở tệp xuất bằng trình soạn thảo khác thấy đúng chữ, dấu phân cảnh và chữ nghiêng.

## Phạm vi sửa

`app/src/app/` (menu ⋯ và Bảng lệnh của Soạn thảo), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`.

## Hợp đồng

- Xuất gọi `vault_export` với phạm vi một Chương; tiến độ và lỗi dùng thẻ việc nền của P-B26. Không thêm lệnh.
- Sao chép dựng chuỗi ở giao diện từ nội dung đã lưu của Chương theo đúng quy tắc biểu diễn của P-A19 (cùng ca mẫu), không gọi lõi. Có thay đổi chưa lưu thì chờ lượt lưu xong rồi mới sao chép.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-06).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Sao chép Markdown và văn bản thuần
- [ ] Xuất qua `vault_export`
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chương mẫu của P-A19 (tiêu đề, dấu phân cảnh, ngắt dòng cứng, chữ NFD): chuỗi sao chép Markdown trùng byte với tệp lõi P-A19 xuất cho cùng revision.
- [ ] Sao chép văn bản thuần: không còn ký hiệu Markdown, ranh giới đoạn là một dòng trống.
- [ ] Đang có thay đổi chưa lưu: lệnh sao chép chờ lượt lưu và chép bản vừa lưu.
- [ ] Xuất: thẻ việc nền hiện tiến độ; hủy hộp chọn thì không gọi lệnh.
- [ ] **Người kiểm:** trên Windows, xuất một Chương thật và mở tệp bằng Notepad, dán bản sao chép vào Word.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Xuất Word, EPUB, PDF; xuất nhiều Chương (màn xuất của B4); gõ và dán (P-B25).

## Bàn giao

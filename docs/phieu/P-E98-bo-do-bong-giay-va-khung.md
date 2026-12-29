# P-E98 · Trang giấy và khung chỉ có viền, bỏ đổ bóng

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, thanh công cụ.
- **Bản sửa của** Không có. TL viết 29/12 theo A1.2 #120 (chủ dự án chốt 29/12, chép vào repo ở [#849](https://github.com/nguyenvanhoang0/Lilikan/pull/849)). Màn đã dựng theo bản cũ.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thẳng · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E98`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/token/tokens.css` | dòng 312–405 | 312–405 | 321 |
| 2 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 160–178 | 160–178 | 36 |
| 3 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 134–134 | 134–134 | 51 |
| 4 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 130–130 | 130–130 | 78 |

## Mục tiêu

Mở Soạn thảo ở sáu chủ đề: trang giấy và các khung tách nhau bằng viền 1 px, không còn quầng bóng. Bìa Truyện, bìa Quyển, ảnh, menu, hộp thoại, thông báo vẫn có bóng.

## Phạm vi sửa

`app/src/lib/ui/token/tokens.css`, `app/src/lib/features/studio-tabs/DocFrame.svelte`, `app/src/lib/ui/token/Tokens.catalog.svelte`, bộ thử liên quan, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- `--shadow-paper` và `--shadow-chrome` là `none` ở mọi chủ đề và kiểu trình bày, **trừ** Bàn nổi. App chưa có kiểu Bàn nổi thì bỏ hẳn hai biến và chỗ dùng.
- Giữ `--shadow-overlay`, `--shadow-thumb`, `--shadow-cover`, `--shadow-cover-hover`. Bóng khi rê ở thẻ Kệ giữ, vì A0 bản mới còn vẽ.
- Bỏ bóng xong mà viền không đủ tách ở chủ đề nào (tương phản viền với nền dưới 3:1) thì ghi số đo ở Bàn giao, không tự đổi màu.

## Miền hỗ trợ

- Trong miền: sáu chủ đề và Tương phản cao; 1.100 và 1.440 px.
- **Ngoài miền:** làm kiểu Bàn nổi.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đo `box-shadow` của trang giấy, khung chính, khung phụ, thanh ở sáu chủ đề: `none`. Menu, hộp, thông báo, bìa không đổi.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi màu, bo góc, khoảng cách.

## Bàn giao

Điền trước khi mở PR.

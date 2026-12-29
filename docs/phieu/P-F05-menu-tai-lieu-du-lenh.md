# P-F05 · ⋯ của tài liệu trong Soạn thảo có đổi tên, tìm, phiên bản, tiến độ, chuyển Quyển, lưu trữ

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md), HD-41. Nay menu chỉ có ba mục mang chữ ra ngoài.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F03](P-F03-don-soan-thao-sau-doi-chieu.md), [P-E25](P-E25-noi-cot-phien-ban.md), [P-E33](P-E33-luu-tru-tu-trang-truyen.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F05`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/StudioPage.svelte` | dòng 656–760 | 656–760 | 303 |
| 2 | `app/src/lib/features/structure/live-moves.ts` | dòng 1–80 | 1–80 | 382 |
| 3 | `app/src/lib/features/structure/MoveDialog.svelte` | dòng 1–60 | 1–60 | 261 |
| 4 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 1934–1935 | 1934–1935 | 83 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4431–4447 | 4431–4447 | 552 |

## Mục tiêu

Đang viết Chương 12, bấm ⋯ › «Chuyển sang Quyển khác…», chọn Quyển 2 rồi viết tiếp, không phải về trang Truyện. Cùng menu có Đổi tên, Tìm và thay, Phiên bản…, Tiến độ Chương…, Lưu trữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Chương: đủ các mục trên, theo thứ tự của A0 | như Mục tiêu |
| 2 | Bản thảo | không có mục chỉ của Chương |
| 3 | Chuyển Quyển khi còn chữ chưa lưu; Hoàn tác | lưu xong mới dời; con trỏ, chỗ cuộn giữ nguyên |
| 4 | Lưu trữ Chương đang mở | theo luật kết phiên và đóng tab của P-E33 |
| 5 | Tiến độ tắt; kho chỉ đọc; khung không giữ quyền sửa | ẩn; mờ kèm lý do |
| 6 | Chương vừa bị dời ở nơi khác | đọc lại trước khi mở hộp |

## Phạm vi sửa

`app/src/app/StudioPage.svelte`, `app/src/lib/features/structure/` (mở hộp Dời từ ngoài trang), `app/src/lib/features/archive/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Mọi mục dùng lại màn và lệnh sẵn có. Ngôn ngữ của Doc, lịch sử mở và sửa chưa có màn: không vẽ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi thứ tự Chương trong cùng Quyển.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh mới ở lõi.

## Bàn giao

Điền trước khi mở PR.

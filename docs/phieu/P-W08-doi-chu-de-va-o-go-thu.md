# P-W08 · Đổi năm chủ đề và ô gõ thử ngay trên trang

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web.

- **Làn** W · **Bước** Web đợt 1 (1b) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-W01](P-W01-khung-web.md); **Mở khóa** [P-W12](P-W12-ra-hoan-thien.md)

## Mục lục đọc

**4 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W08`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 44–48 | 44–48 | 119 |
| 2 | `docs/web/README.md` | dòng 52–55 | 52–55 | 84 |
| 3 | `docs/web/README.md` | dòng 59–67 | 59–67 | 104 |
| 4 | `app/src/lib/ui/token/tokens.css` | dòng 82–230 | 82–230 | 425 |

## Mục tiêu

Khách bấm «Giấy ấm», cả trang và khung viết đổi màu. Họ gõ «Đêm ấy gió chướng về sớm» bằng Telex, thấy số tiếng tăng, đổi phông, và cảm được app trước khi tải.

## Phạm vi sửa

Kho `Lilikan-web`. Không sửa kho `Lilikan`.

## Hợp đồng

- Hai thành phần Svelte: bộ đổi chủ đề (đầu trang và trang chủ dùng chung một trạng thái) và ô gõ thử.
- Ô gõ là vùng nhập thuần của trình duyệt, không đưa Tiptap vào. Có: đổi phông, cỡ chữ, chế độ tập trung, đếm tiếng như app.
- **Chữ khách gõ không rời máy và không lưu lại**; nói rõ ngay dưới ô.
- Đếm tiếng: theo tiếng cách nhau bằng khoảng trắng, dấu câu không tính. Ví dụ «Đêm ấy, gió về.» là 4.
- Mỗi thành phần chỉ tải khi gần tới màn hình.

## Miền hỗ trợ

- Trong miền: Chrome, Edge, Firefox, Safari bản hiện hành; 360–1.920 px; chuột, chạm, bàn phím; năm chủ đề; Telex, VNI của Unikey và bàn phím điện thoại.
- **Ngoài miền:** lưu bài, xuất tệp, định dạng chữ.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Gõ Telex, VNI nhanh không mất dấu, không nhảy con trỏ; dán 10.000 tiếng không treo.
- [ ] Đổi chủ đề bằng bàn phím và trình đọc màn hình đọc được tên chủ đề đang chọn.
- [ ] Không có yêu cầu mạng nào khi gõ, kiểm bằng bộ thử.
- [ ] Hai thành phần cộng lại dưới 30 KB đã nén.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.
- [ ] **Người kiểm:** gõ thử bằng Unikey trên Windows và một điện thoại.

## Không làm

Trình soạn thảo đầy đủ.

## Bàn giao

Điền trước khi mở PR.

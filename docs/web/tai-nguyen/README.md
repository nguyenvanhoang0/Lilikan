# Tài nguyên dùng chung cho web

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** các phiếu web [P-W01](../../phieu/P-W01-khung-web.md) đến [P-W13](../../phieu/P-W13-dua-len-mang.md).
- **Bản sửa của** Không có. Lệnh chủ dự án 29/12 07:15: chuẩn bị tài nguyên cho web.

Dùng thẳng, không phải tìm trong app. Không sửa tay các tệp sinh; muốn đổi thì chạy `python3 docs/web/tai-nguyen/dung.py` từ gốc kho.

| Tệp | Dùng khi |
|---|---|
| `mau-sac.css` (sinh) | Biến màu năm chủ đề. Chưa chọn thì theo máy khách; chọn thì đặt `data-chu-de` ở thẻ `html`: `sang`, `giay_am`, `nga`, `dong_co`, `dark` |
| `phong-nhung.css` (sinh) | Hai phông nhúng sẵn, khoảng 180 KB, cho mẫu một tệp (P-W02, P-W03, P-W04). Dán nguyên vào thẻ `style` |
| `phong.css` (sinh), `phong/` | Hai phông dạng tệp rời cho kho web (P-W01), kèm hai giấy phép OFL |
| [`truyen-mau.md`](truyen-mau.md) | Chữ của «Mùa gió chướng»: bốn Chương ngắn, nhân vật, câu dùng cho hiệu ứng |
| [`tinh-nang.md`](tinh-nang.md) | Được nói gì, chưa được nói gì về app |
| `../logo-sang.svg`, `../logo-toi.svg` | Dấu bản đủ, từ trên 24 px |
| `../logo-sang-nho.svg`, `../logo-toi-nho.svg` | Dấu bản nhỏ, chỉ dùng đúng 16 px, không co giãn |

## Phông

- `Source Serif 4`: độ đậm 200 đến 900, có nghiêng (bản nhúng không có nghiêng). `Be Vietnam Pro`: 400 và 600. Cần độ đậm khác thì hỏi TL.
- Chỉ có bộ chữ Latin và tiếng Việt. Ký tự ngoài hai bộ này sẽ rơi về phông của máy.
- Nguồn: Source Serif 4 chép từ app; Be Vietnam Pro từ gói npm `@fontsource/be-vietnam-pro` 6.0.1. Cả hai theo SIL OFL 1.1, giữ kèm tệp giấy phép khi phát hành.

## Tương phản đo được

Chữ thường cần từ 4,5. Ô **đậm** là cặp không được dùng cho chữ thường.

| Chủ đề | Chữ / nền | Chữ phụ / nền | Chữ phụ / đang chọn | Nhấn / nền | Chữ trên nút nhấn | Màu ấm / nền | Màu ấm / đang chọn |
|---|---|---|---|---|---|---|---|
| Sáng | 12,6 | 5,6 | 5,0 | 6,7 | 7,3 | 4,8 | **4,3** |
| Giấy ấm | 11,3 | 5,3 | 4,7 | 6,0 | 6,9 | 4,6 | **4,1** |
| Ngà | 11,7 | 5,0 | 4,5 | 5,7 | 6,1 | 5,7 | 5,2 |
| Đồng cỏ | 11,9 | 5,4 | 4,9 | 5,4 | 6,1 | 5,4 | 4,8 |
| Tối | 13,8 | 7,8 | 5,4 | 9,7 | 9,7 | 8,1 | 5,6 |

`--color-line` chỉ để kẻ trang trí. Viền nút, ô nhập dùng `--color-control-line`.

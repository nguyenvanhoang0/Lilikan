# P-W01 · Khung web chạy được, có bộ kiểm và dùng chung màu với app

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web.

- **Làn** W · **Bước** Web đợt 1 (1a) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-W07](P-W07-trang-chu.md), [P-W08](P-W08-doi-chu-de-va-o-go-thu.md), [P-W09](P-W09-trang-tinh-nang-va-hoi-dap.md), [P-W10](P-W10-trang-tai-va-huong-dan.md), [P-W11](P-W11-trang-du-lieu-lien-he-giay-phep.md)

## Mục lục đọc

**7 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W01`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 9–11 | 9–11 | 81 |
| 2 | `docs/web/README.md` | dòng 15–25 | 15–25 | 112 |
| 3 | `docs/web/README.md` | dòng 29–32 | 29–32 | 106 |
| 4 | `docs/web/README.md` | dòng 44–48 | 44–48 | 119 |
| 5 | `docs/web/README.md` | dòng 52–55 | 52–55 | 84 |
| 6 | `docs/web/README.md` | dòng 59–67 | 59–67 | 104 |
| 7 | `app/src/lib/ui/token/tokens.css` | dòng 1–110 | 1–110 | 484 |

## Mục tiêu

Người mới tải kho web về, chạy hai lệnh là mở được trang với đầu trang, chân trang, năm chủ đề và một trang mẫu mỗi loại. CI báo đỏ khi trang vượt mức dung lượng.

## Phạm vi sửa

Kho `Lilikan-web`. Không sửa kho `Lilikan`. **Cần chủ dự án tạo kho này trước**; chưa có kho thì dừng và báo.

## Hợp đồng

- Astro 7, Svelte 5, TypeScript, pnpm; phiên bản khóa trong tệp khóa. Cấu hình cho Cloudflare Workers dạng tệp tĩnh, chưa đưa lên.
- Bố cục: `src/pages/`, `src/components/`, `src/content/` (Markdown), `src/styles/`, `public/`. Đường tiếng Việt ở `/`, chừa `/en/`.
- `scripts/sync-tokens`: đọc `tokens.css` của app ở một commit ghi rõ, sinh tệp biến màu cho năm chủ đề. CI báo khi tệp sinh bị sửa tay.
- Khung trang: đầu trang (dấu, Tính năng, Tải, Hỏi đáp, đổi chủ đề), chân trang, liên kết nhảy tới nội dung, 404. Chủ đề áp trước khi vẽ, không nháy trắng.
- Phông tự đặt: Source Serif 4, Be Vietnam Pro; chỉ bộ chữ Latin và tiếng Việt, kèm giấy phép.
- Bộ kiểm: `check`, `lint`, `build`, `test` (Playwright), kiểm dung lượng theo quy tắc web §7, kiểm liên kết chết. CI chạy trên mỗi PR.
- `AGENTS.md` của kho web dẫn về quy tắc web và ghi các lệnh.

## Miền hỗ trợ

- Trong miền: Chrome, Edge, Firefox, Safari bản hiện hành; 360–1.920 px; chuột, chạm, bàn phím; năm chủ đề.
- **Ngoài miền:** máy chủ, cơ sở dữ liệu, trang quản trị.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Tải kho mới, cài và dựng thành công trên máy sạch.
- [ ] Năm chủ đề đúng màu của app, so bằng bộ thử; theo máy khách khi chưa chọn; tắt JavaScript vẫn đọc được.
- [ ] Dấu tiếng Việt chồng («ộ», «ữ», «ẵ») hiện đúng ở cả hai phông.
- [ ] Thử thêm 60 KB JavaScript vào trang chủ thì CI đỏ.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.

## Không làm

Nội dung thật, hiệu ứng, đưa lên mạng.

## Bàn giao

Điền trước khi mở PR.

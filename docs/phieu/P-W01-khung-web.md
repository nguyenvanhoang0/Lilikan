# P-W01 · Khung web chạy được, có bộ kiểm và dùng chung màu với app

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 7, 8, 12. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 9.

- **Làn** W · **Bước** Web đợt 1 (1a) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-W07](P-W07-trang-chu.md), [P-W08](P-W08-doi-chu-de-va-o-go-thu.md), [P-W09](P-W09-trang-tinh-nang-va-hoi-dap.md), [P-W10](P-W10-trang-tai-va-huong-dan.md), [P-W11](P-W11-trang-du-lieu-lien-he-giay-phep.md)

## Mục lục đọc

**7 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W01`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 9–11 | 9–11 | 95 |
| 2 | `docs/web/README.md` | dòng 15–25 | 15–25 | 112 |
| 3 | `docs/web/README.md` | dòng 29–33 | 29–33 | 133 |
| 4 | `docs/web/README.md` | dòng 45–49 | 45–49 | 163 |
| 5 | `docs/web/README.md` | dòng 53–56 | 53–56 | 84 |
| 6 | `docs/web/README.md` | dòng 60–68 | 60–68 | 105 |
| 7 | `app/src/lib/ui/token/tokens.css` | dòng 102–255 | 102–255 | 390 |

## Mục tiêu

Người mới tải kho web về, chạy hai lệnh là mở được trang với đầu trang, chân trang, năm chủ đề và một trang mẫu mỗi loại. CI báo đỏ khi trang vượt mức dung lượng.

## Phạm vi sửa

Kho web `nguyenvanhoang0/lilikan-` (đã tạo 29/12). Không sửa kho `Lilikan`. Không có quyền ghi thì dừng và báo.

`main` đã có commit khởi đầu (`4fb09d5`, chép từ `docs/web/khoi-dau/`). Dấu gạch ngang ở cuối là một phần của tên kho. Mọi thay đổi đi qua PR.

## Hợp đồng

- Astro 7, Svelte 5, TypeScript, pnpm; phiên bản khóa trong tệp khóa. Cấu hình cho Cloudflare Workers dạng tệp tĩnh, chưa đưa lên.
- Bố cục: `src/pages/`, `src/components/`, `src/content/` (Markdown), `src/styles/`, `public/`. Đường tiếng Việt ở `/`, chừa `/en/`.
- `scripts/sync-tokens`: đọc `tokens.css` của app ở một commit ghi rõ, sinh tệp biến màu cho năm chủ đề. CI báo khi tệp sinh bị sửa tay. App chưa có `--color-control-line` (viền nút, ô nhập): lấy năm giá trị ở `docs/web/tai-nguyen/mau-sac.css`. Tập lệnh giữ danh sách biến bắt buộc, thiếu biến nào thì báo lỗi.
- Khung trang: đầu trang (dấu, Tính năng, Tải, Hỏi đáp, đổi chủ đề), chân trang, liên kết nhảy tới nội dung, 404. Chủ đề áp trước khi vẽ, không nháy trắng.
- **Bộ đổi chủ đề làm trọn ở đây** bằng mã thường, không Svelte, tối đa 2 KB, có nhớ lựa chọn; P-W08 dùng lại.
- **Chính sách bảo mật nội dung** đặt ngay từ phiếu này: chỉ tài nguyên cùng tên miền, đoạn mã chèn sẵn (áp chủ đề, phần của Astro) cho bằng mã băm. Bộ thử chạy với chính sách đó.
- Phông tự đặt: chép `docs/web/tai-nguyen/phong/` và `phong.css`, kèm hai giấy phép. Bảng màu đối chiếu với `docs/web/tai-nguyen/mau-sac.css`.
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

- [ ] Tệp màu sinh ra đủ mọi biến của `mau-sac.css`; bỏ thử một biến thì tập lệnh báo lỗi.
- [ ] Tải kho mới, cài và dựng thành công trên máy sạch.
- [ ] Năm chủ đề đúng màu của app, so bằng bộ thử; theo máy khách khi chưa chọn; tắt JavaScript vẫn đọc được.
- [ ] Dấu tiếng Việt chồng («ộ», «ữ», «ẵ») hiện đúng ở cả hai phông.
- [ ] Không trang nào vi phạm chính sách bảo mật nội dung, kiểm bằng bộ thử ở bảng điều khiển trình duyệt.
- [ ] Thử thêm 60 KB JavaScript vào trang chủ thì CI đỏ.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.

## Không làm

Nội dung thật, hiệu ứng, đưa lên mạng.

## Bàn giao

Điền trước khi mở PR.

# P-W07 · Trang chủ theo mẫu được chọn

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. **Bản đầu:** TL ghi mẫu được chọn trước khi mở. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 9, 13.

- **Làn** W · **Bước** Web đợt 1 (1b) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-W01](P-W01-khung-web.md), [P-W05](P-W05-noi-dung-tieng-viet.md), [P-W06](P-W06-anh-man-hinh-that.md) ([P-W02](P-W02-mau-trang-chu-ke-sach.md) đã gộp #1103) ([P-W04](P-W04-mau-trang-chu-mot-buoi-toi.md) đã gộp #1102) ([P-W03](P-W03-mau-trang-chu-trang-viet.md) đã gộp #1099); **Mở khóa** [P-W08](P-W08-doi-chu-de-va-o-go-thu.md), [P-W09](P-W09-trang-tinh-nang-va-hoi-dap.md), [P-W12](P-W12-ra-hoan-thien.md)

## Mục lục đọc

**5 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W07`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 9–11 | 9–11 | 95 |
| 2 | `docs/web/README.md` | dòng 37–41 | 37–41 | 172 |
| 3 | `docs/web/README.md` | dòng 45–49 | 45–49 | 163 |
| 4 | `docs/web/README.md` | dòng 53–56 | 53–56 | 84 |
| 5 | `docs/web/README.md` | dòng 60–68 | 60–68 | 105 |

## Mục tiêu

Người viết truyện mở trang chủ trên điện thoại, trong một phút hiểu Lilikan là gì, thấy app thật, và biết bấm vào đâu để tải hay xem thêm.

## Phạm vi sửa

Kho web `lilikan-`. Không sửa kho `Lilikan`.

## Hợp đồng

- Theo **mẫu chủ dự án chọn** (ghi ở đây trước khi mở phiếu), ở đợt 1 hoặc [đợt 2 theo thể loại](https://github.com/nguyenvanhoang0/lilikan-/tree/main/thiet-ke), kèm phần ghép từ mẫu khác nếu có. Chữ từ [P-W05](P-W05-noi-dung-tieng-viet.md), ảnh từ [P-W06](P-W06-anh-man-hinh-that.md).
- Dựng thành các thành phần Astro nhỏ; chỉ phần cần bấm mới là Svelte.
- Ảnh app đổi theo chủ đề đang chọn, tải đúng một chủ đề, có cỡ cho điện thoại, giữ chỗ trước để trang không giật.
- Chừa đúng khung cho ô gõ thử của [P-W08](P-W08-doi-chu-de-va-o-go-thu.md), có hình tĩnh trong lúc chờ.
- Nút tải theo trạng thái ở [P-W10](P-W10-trang-tai-va-huong-dan.md): chưa có bộ cài thì ghi «Sắp có bản thử» và dẫn sang trang Tải.
- Chuyển động làm bằng CSS; trình duyệt không hỗ trợ thì hiện tĩnh.

## Miền hỗ trợ

- Trong miền: Chrome, Edge, Firefox, Safari bản hiện hành; 360–1.920 px; chuột, chạm, bàn phím; năm chủ đề.
- **Ngoài miền:** thử nghiệm nhiều phiên bản; tiếng Anh.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Đạt quy tắc web §7 ở trang chủ.
- [ ] Tắt JavaScript, giảm chuyển động, mạng chậm: đọc đủ, bấm được nút tải.
- [ ] Ca Playwright đo: 360, 768, 1.440 px không cuộn ngang; câu giới thiệu «Một không gian sáng tác biết ghi nhớ.» và nút tải thấy ngay.
- [ ] Ảnh so với mẫu; chỗ khác có lý do ở thân PR.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.
- [ ] **Người kiểm:** chủ dự án xem trên máy và điện thoại thật.

## Không làm

Ô gõ thử ([P-W08](P-W08-doi-chu-de-va-o-go-thu.md)).

## Bàn giao

Điền trước khi mở PR.

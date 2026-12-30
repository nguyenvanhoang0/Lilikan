# P-F67 · Cần xử lý: mỗi việc nói rõ chuyện gì, mở đúng chỗ, gắn lại được cảnh, lọc theo Quyển

- **Tạo lúc** 2026-12-30 14:55 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý, cột Timeline, trang hồ sơ.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 14:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1416-can-xu-ly.md), MD-158 đến MD-160, MD-162 (phần màn).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G36](P-G36-canh-giu-cho-theo-hai-dau.md), [P-G37](P-G37-can-xu-ly-khong-mo-lai-viec-da-xong.md), [P-G38](P-G38-gan-lai-va-bo-gan-canh.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F67`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/review-queue/live-row.ts` | dòng 1–93 | 1–93 | 328 |
| 2 | `app/src/lib/features/review-queue/LiveQueue.svelte` | dòng 1–150 | 1–150 | 594 |
| 3 | `app/src/lib/features/review-queue/live-list.ts` | dòng 1–80 | 1–80 | 330 |
| 4 | `app/src/lib/features/review-queue/RelinkDialog.svelte` | dòng 1–150 | 1–150 | 466 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 140–160 | 140–160 | 211 |

## Mục tiêu

Mở Cần xử lý, lọc Quyển 2: «Chương 12 · Bến sớm · mất chỗ gắn», bấm «Gắn lại…», chọn đoạn, xong. Dòng dưới: «Hạnh · Nơi ở: khoảng này nay kết thúc trước khi bắt đầu», bấm «Mở hồ sơ». Nay ba dòng về Hạnh giống hệt nhau, không dòng nào có nút.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Cảnh mất chỗ | nút «Gắn lại…» mở hộp chọn đoạn đã dựng ở P-B81; xong thì hàng rời danh sách, có Hoàn tác. Cùng lối đó ở cảnh «Cần gắn lại» trong cột Timeline |
| 3 | Việc của hồ sơ; của cảnh; của Chương, Quyển, bản thảo | mở trang hồ sơ; mở Timeline đúng cảnh; như nay |
| 4 | Đích đã vào Lưu trữ | nút mở trang Lưu trữ |
| 5 | Cảnh, ý chưa có tên | dòng đầu hoặc «Cảnh chưa đặt tên», không hiện tên Truyện |
| 6 | Ô lọc Quyển (dropdown), kèm «Ngoài Quyển» | nhớ theo Truyện; số ở thanh trạng thái vẫn tính cả Truyện |
| 7 | «Đánh dấu xong» và «Bỏ qua» | dòng phụ trong menu: «đã sửa xong» và «không cần sửa, đừng nhắc nữa» |
| 8 | Quay lại từ nơi đã mở | đúng hàng, đúng bộ lọc |
| 9 | Kho chỉ đọc; công cụ tắt | mở được, nút ghi mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/review-queue/`, `app/src/lib/features/scene-forms/` (lối vào ở cảnh), `app/src/lib/bridge/`, `app/src/app/` (nơi đến), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Câu lý do ở `review-queue/vi.json`, theo mã của lõi; không hiện mã, không hiện ID.
- Cảnh thiếu giờ do [P-E40](P-E40-noi-man-lich.md) nối, mệnh đề do [P-E42](P-E42-noi-man-menh-de.md): dùng chung bảng nơi đến ở đây.
- [P-F14](P-F14-cot-cong-cu-va-cot-timeline.md) (#1425) đang sửa cột Timeline: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** ghi lý do khi bỏ qua; ghi chú của tác giả trong danh sách này.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 và 2 đi được chỉ bằng bàn phím.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của hàng ngoài dòng phụ và nút.

## Bàn giao

Điền trước khi mở PR.

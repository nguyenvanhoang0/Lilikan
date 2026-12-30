# P-F44 · Khép phiên viết thì luôn có mốc cuối phiên, kể cả khi mọi chữ đã tự lưu

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Lịch sử bản văn, Soạn thảo.
- **Bản sửa của** Không có. Câu 2 của [#1262](https://github.com/nguyenvanhoang0/Lilikan/pull/1262) (P-E25): `Autosave.flush` không gửi gì khi hết chữ mới, nên phiên đã tự lưu xong thì khép mà không có mốc, trái A13 «cuối mỗi phiên có sửa». TL sửa 30/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0630.md), mục 6.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E25](P-E25-noi-cot-phien-ban.md) đã gộp #1262) ([P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) đã gộp #1324); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F44`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/autosave.ts` | dòng 153–386 | 153–386 | 1.012 |
| 2 | `app/src/lib/workspace/writing-session.ts` | dòng 382–472 | 382–472 | 429 |
| 3 | `src-tauri/src/editor.rs` | dòng 213–262 | 213–262 | 223 |
| 4 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | dòng 1–60 | 1–60 | 709 |

## Mục tiêu

Viết hai tiếng ở Chương 12, dừng vài giây rồi sang Chương khác. Cột Phiên bản có mốc «Cuối phiên 21:40» của buổi đó. Nay chỉ có mốc khi rời đúng lúc còn chữ chưa kịp tự lưu, nên phần lớn buổi viết không có mốc nào, và dọn lịch sử sau đó bỏ mất.

## Bất biến

1. Phiên **có sửa** thì khép có đúng một mốc cuối phiên, mang nội dung bản cuối.
2. Phiên không sửa gì thì không tạo mốc, không tạo revision, **không gắn mốc cho bản của phiên trước**.
3. Không chụp hai mốc cho cùng một bản; gửi lại cùng `op_id` vẫn một mốc.
4. Khép phiên không chậm hơn thấy được, không đổi điểm Viết tiếp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; chuyển Chương, về Thư viện, đóng cửa sổ | mỗi lối một mốc |
| 2 | Chỉ mở đọc; gõ rồi Hoàn tác hết trong lúc chưa lưu | không mốc |
| 3 | Rời khi còn chữ chưa lưu | như nay, một mốc |
| 4 | Lưu lỗi lúc khép | theo cổng kết phiên và nhịp của [P-E93](P-E93-tu-thu-lai-khi-luu-loi.md); lưu được thì có mốc |
| 5 | Mất phản hồi, gửi lại; app sập giữa phiên rồi mở lại | một mốc; không tạo mốc giả cho phiên bị sập |
| 5b | Tối qua app sập, bản cuối chưa có mốc; hôm nay chỉ mở đọc, hoặc gõ rồi Hoàn tác hết | không gửi gì; bản tối qua không thành «Cuối phiên» với giờ hôm nay |
| 6 | Khôi phục phiên bản (P-E25) | vẫn đúng một mốc trước khi khôi phục |
| 7 | Sao lưu cuối phiên của P-B61, bản đếm chữ của Hành trình viết | không chạy thêm lượt, không đếm trùng |

## Phạm vi sửa

`app/src/lib/workspace/` và bộ thử; bộ thử adapter ở `src-tauri/src/tests/` (chỉ thêm ca); `app/tests/`. Không lệnh mới.

## Hợp đồng

- Lõi đã nhận lượt `session_end` không đổi chữ: không tạo revision, ghi mốc cho bản đang có nếu bản đó chưa có mốc. Phần thiếu chỉ ở giao diện.
- **Luật gửi:** chỉ gửi lượt chốt khi phiên này đã có ít nhất một lượt lưu ra revision mới, hoặc còn chữ khác bản đã lưu. Gõ rồi Hoàn tác về đúng bản đã lưu thì không gửi.
- P-A92 xóa dấu so sánh theo lượt này: [P-G17](P-G17-don-worker-tim-va-sao-luu.md) sửa để mốc không có chữ mới thì không xóa.
- Bỏ phần vá riêng ở Khôi phục của P-E25 nếu đường chung đã đủ.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06; Telex, VNI.
- **Ngoài miền:** số mốc giữ lại.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa, qua lệnh thật.
- [ ] Bộ thử phiên viết, chuyển quyền, đóng cửa sổ, sao lưu cuối phiên đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn Phiên bản.

## Bàn giao

Điền trước khi mở PR.

# P-E34 · Mục Sản lượng của Hành trình viết trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Hai cách xem tách sang [P-E54](P-E54-san-luong-hai-cach-xem.md) (chủ dự án chốt 29/12 07:07). TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 8. TL sửa theo mô phỏng [#1170](https://github.com/nguyenvanhoang0/Lilikan/pull/1170) 29/12. [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 3. Chủ dự án chốt 29/12 16:04: ngày tắt ghi mà không có số là «Chưa đo», lõi làm ở [P-K15](P-K15-ngay-tat-ghi-la-chua-do.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1170 đã duyệt 29/12 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K15](P-K15-ngay-tat-ghi-la-chua-do.md) ([P-B49](P-B49-noi-hanh-trinh-viet.md) đã gộp) ([P-M95](P-M95-so-tieng-theo-ngay.md) đã gộp #1125); **Mở khóa** [P-E54](P-E54-san-luong-hai-cach-xem.md)

## Mục lục đọc

**6 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E34`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/journey/OutputView.svelte` | dòng 1–90 | 1–90 | 262 |
| 2 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 85–336 | 85–336 | 673 |
| 3 | `app/src/lib/features/journey/Journal.svelte` | dòng 26–138 | 26–138 | 386 |
| 4 | `app/src/lib/features/journey/journey.ts` | dòng 143–272 | 143–272 | 550 |
| 5 | `app/src/lib/features/journey/Stats.svelte` | dòng 1–19 | 1–19 | 55 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 317–331 | 317–331 | 306 |

## Mục tiêu

Tác giả mở Hành trình viết › Sản lượng, chọn tuần này: 1.250 tiếng, 95 phút, 4 phiên và bảy hàng ngày. Hai ngày tắt ghi hiện «Chưa đo».

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/lib/bridge/`, `app/tests/journey.spec.js`, `app/tests/live-journey.spec.js` (ca đang đòi đúng 2 mục thành 3). Không sửa lõi.

## Hợp đồng

- Màn đã đăng ký từ [P-B49](P-B49-noi-hanh-trinh-viet.md): phiếu này **mở mục Sản lượng ở màn thật** (nay bị cắt ở `JourneyPage.svelte`); Tiến độ vẫn ẩn. Mục này chỉ đọc.
- Sản lượng có **lượt đọc riêng**, mã lượt riêng; đang tải, lỗi có Thử lại nằm trong mục, mục Phiên không bị ảnh hưởng.
- Mỗi ngày một hàng bấm được, kể cả các ngày chưa đo liền nhau. Nút «Tùy chọn nhật ký…» ẩn ở màn thật vì chưa có nơi mở (Chỗ lệch).
- Đọc `jour_output_get` ([P-M95](P-M95-so-tieng-theo-ngay.md)); tổng lấy từ lõi, không cộng ở giao diện.
- Bốn nghĩa tách nhau: 0, «Chưa đo», «Đo một phần» (vẫn hiện số đã đo, kể cả 0), và **ngày chưa tới**: giữ hàng, để trống, không ghi «Chưa đo», không vào câu kể ngày tắt ghi. Số phút trống ở **mọi** phạm vi đều hiện «Chưa có dữ liệu», không hiện 0; phút làm tròn khi hiện.
- Phần giải thích thêm: «Số phiên tính mọi phiên có gõ ở phạm vi này, nên có thể khác số hàng ở mục Phiên.»
- Đổi phạm vi, kỳ, và cả sau lỗi rồi Thử lại, thì giữ mục đang mở. Bấm một ngày mở mục Phiên lọc đúng ngày đó, có dòng «Đang xem 20/11» kèm nút «Xem cả kỳ»; đổi kỳ hoặc phạm vi thì tự bỏ lọc. Danh sách trống mà ngày có tiếng: «Chữ của ngày này thuộc phiên bắt đầu ở ngày hoặc nơi khác.»; ngày không có tiếng: «Ngày này không có phiên viết.»

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** cách xem gồm cả Wiki ([P-E54](P-E54-san-luong-hai-cach-xem.md)); xuất số liệu; so hai kỳ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Số ở màn khớp lệnh ở ba phạm vi.
- [ ] Đổi kỳ rồi đổi phạm vi nhanh nhiều lần: chỉ kết quả của lần cuối hiện.
- [ ] Xem tuần này vào thứ Ba: năm ngày sau để trống. Phiên 23:30 tới 0:30, bấm ngày sau: có câu báo. Quyển có tiếng, phút trống: không hiện 0. «Đo một phần» có số và bằng 0.
- [ ] Sản lượng đọc lỗi: mục Phiên vẫn đọc được; Thử lại vẫn ở Sản lượng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Mục Tiến độ của Hành trình viết.

## Bàn giao

Điền trước khi mở PR.

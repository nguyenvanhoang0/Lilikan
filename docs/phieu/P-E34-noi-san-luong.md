# P-E34 · Mục Sản lượng của Hành trình viết trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Hai cách xem tách sang [P-E54](P-E54-san-luong-hai-cach-xem.md) (chủ dự án chốt 29/12 07:07). TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 8.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M95](P-M95-so-tieng-theo-ngay.md) ([P-B49](P-B49-noi-hanh-trinh-viet.md) đã gộp); **Mở khóa** [P-E54](P-E54-san-luong-hai-cach-xem.md)

## Mục lục đọc

**3 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E34`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/journey/OutputView.svelte` | dòng 1–90 | 1–90 | 262 |
| 2 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 1–80 | 1–80 | 257 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 325–350 | 325–350 | 426 |

## Mục tiêu

Tác giả mở Hành trình viết › Sản lượng, chọn tuần này: 1.250 tiếng, 95 phút, 4 phiên và bảy cột ngày. Hai ngày tắt ghi hiện «Chưa đo».

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/lib/bridge/`, `app/tests/journey.spec.js`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Đọc `jour_output_get` ([P-M95](P-M95-so-tieng-theo-ngay.md)); tổng lấy từ lõi, không cộng ở giao diện.
- Ba nghĩa tách nhau: 0, «Chưa đo», «Đo một phần» (vẫn hiện số đã đo). Phạm vi Quyển chưa có số phút: hiện «Chưa có dữ liệu», không hiện 0.
- Đổi phạm vi, kỳ thì giữ mục đang mở. Bấm một ngày mở mục Phiên lọc đúng ngày đó; ngày không có phiên thì có câu nói rõ, không để trống.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** cách xem gồm cả Wiki ([P-E54](P-E54-san-luong-hai-cach-xem.md)); xuất số liệu; so hai kỳ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Số ở màn khớp lệnh ở ba phạm vi.
- [ ] Đổi kỳ nhanh nhiều lần: chỉ kết quả của lần cuối hiện.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Mục Tiến độ của Hành trình viết.

## Bàn giao

Điền trước khi mở PR.

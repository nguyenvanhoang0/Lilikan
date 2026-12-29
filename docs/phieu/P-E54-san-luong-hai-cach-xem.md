# P-E54 · Sản lượng xem hai cách: Truyện, hoặc Truyện và Wiki

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 07:07. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 8. [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md), mục 10.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E34](P-E34-noi-san-luong.md), [P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E54`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/journey/OutputView.svelte` | dòng 1–75 | 1–75 | 223 |
| 2 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 1–80 | 1–80 | 258 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 309–326 | 309–326 | 406 |

## Mục tiêu

Tác giả mở Sản lượng tuần này: 5.200 tiếng, 210 phút. Bấm «Truyện và Wiki»: 6.100 tiếng, 260 phút, kèm dòng «Trong đó 900 tiếng, 50 phút ở hồ sơ Wiki». Bấm «Truyện» thì về số cũ.

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/journey.spec.js`. Không sửa lõi.

## Hợp đồng

- Phần giải thích ghi thêm: phiên viết ở Wiki đang mở thì phút của nó được cộng sau khi khép.
- Nút đoạn hai mục **«Truyện»** (mặc định) và **«Truyện và Wiki»**, cùng hàng với Kỳ, chỉ ở mục Sản lượng. Dùng nút đoạn sẵn có của Kỳ. A26 chưa vẽ nút này: ghi Chỗ lệch.
- Số lấy từ `jour_output_get` với `include_wiki`; giao diện không tự cộng.
- Dòng «Trong đó … ở hồ sơ Wiki» chỉ hiện ở cách thứ hai; bằng 0 thì ghi «Chưa viết ở hồ sơ Wiki trong kỳ này».
- Số phiên giống nhau ở hai cách, có một câu ở phần giải thích: «Số phiên chỉ tính phiên viết Truyện.»
- Bấm một ngày chỉ viết ở hồ sơ: mục Phiên hiện «Ngày này chỉ viết ở hồ sơ Wiki, không có phiên viết Truyện.», không để trống.
- Phạm vi Quyển, Bản thảo độc lập: ẩn nút đoạn, vì hồ sơ không thuộc hai phạm vi đó. Đổi lại phạm vi Truyện thì về lựa chọn trước.
- Nhớ lựa chọn trong lần mở app. Wiki tắt mà vẫn có số cũ thì vẫn xem được.
- Ở phạm vi một Truyện, phần giải thích có câu «Hồ sơ Dùng chung chỉ tính ở Cả Thư viện».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xem riêng Wiki; mục tiêu viết theo Wiki.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ngày có 300 tiếng ở hồ sơ và không có phiên: bấm cột, thấy câu trên.
- [ ] Đi hết Mục tiêu bằng chuột và bằng bàn phím.
- [ ] Đổi cách xem nhanh khi lệnh trước chưa về: chỉ kết quả của lần cuối hiện.
- [ ] «Chưa đo», «Đo một phần» giữ nguyên nghĩa ở cả hai cách.
- [ ] Đổi Truyện sang Quyển rồi quay lại.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi mục Phiên, Tiến độ, Cột mốc.

## Bàn giao

Điền trước khi mở PR.

# P-F51 · Mục tiêu viết theo kỳ: tiếng, phút, phiên, Chương; ngày, tuần, tháng; tạm nghỉ

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết, thanh trạng thái.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0713-muc-tieu-hanh-trinh.md), MD-112, MD-114. Phiếu «Mục tiêu theo kỳ» P-E07 nhắc là dự kiến. Mười một lệnh `jour_goal_*` và lõi P-M29, P-M75 đã đủ. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 6, 7, 14.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 6.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F51`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A27-Muc-tieu-theo-ky.md` | dòng 1–207 | 1–207 | 3.406 |
| 2 | `app/src/lib/features/journey/DailyGoal.svelte` | dòng 1–267 | 1–267 | 911 |
| 3 | `app/src/lib/features/journey/GoalDialog.svelte` | dòng 1–210 | 1–210 | 590 |
| 4 | `app/src/lib/features/journey/goals.ts` | dòng 1–76 | 1–76 | 366 |
| 5 | `docs/phieu/P-E07-noi-muc-tieu-viet.md` | dòng 24–70 | 24–70 | 908 |

## Mục tiêu

Chỉ viết hai buổi cuối tuần: đặt «3.000 tiếng mỗi tuần», năm ngày trong tuần không còn thấy «0 trên 800». Đang sửa bản thảo: đặt «10 giờ mỗi tuần». Đi vắng một tuần: bấm «Tạm dừng», quay lại bấm «Tiếp tục», tuần nghỉ không bị tính là hụt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Đo theo tiếng, phút, phiên, Chương; kỳ ngày, tuần, tháng | đúng bốn cách đo, ba kỳ của lõi; tổng của kỳ lấy từ lõi, riêng thanh trạng thái được cộng các ngày đã đo trong kỳ nếu lõi chưa trả sẵn |
| 2b | Mục tiêu theo phút, theo phiên khi buổi viết còn đang mở | nay lõi chỉ tính phiên đã khép: màn ghi «Buổi đang viết được cộng sau khi kết thúc» |
| 3 | Phạm vi một Truyện, mọi Truyện, bản thảo độc lập | chữ ở bản thảo rời có mục tiêu «mọi Truyện» để vào |
| 4 | Nhiều mục tiêu; ghim, xếp thứ tự; bỏ rồi lấy lại | theo A27; mục ghim đầu tiên hiện ở thanh trạng thái khi bật, **cả mục tiêu tuần**: «1.200 / 3.000 tiếng tuần này». A27 chỉ cho mục tiêu ngày: ghi Chỗ lệch |
| 5 | Đổi chỉ tiêu giữa kỳ | kỳ đã qua giữ chỉ tiêu cũ |
| 6 | Đặt xong, về viết | thông báo có «Hiện khi viết», bấm thì bật mục ở thanh trạng thái; mặc định vẫn tắt |
| 7 | Mức Cơ bản | chỉ số tiếng mỗi ngày, như nay, **tới khi chủ dự án chốt** có thêm phút và tuần hay không |
| 8 | Tắt ghi nhật ký; ngày «Chưa đo» | nói rõ, không ghi hụt |
| 9 | Mất phản hồi, gửi lại; kho chỉ đọc | một mục tiêu; mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/lib/features/resume/`, `app/src/app/today-goal.ts`, `app/src/app/pick-goal.ts` (mục ở thanh trạng thái), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Không câu chê, không màu đỏ, không đếm chuỗi bị đứt.
- Mục tiêu đang có của tác giả giữ nguyên, hiện như một mục tiêu theo ngày.
- Danh sách Phiên ở tab Hành trình viết đọc lại mỗi lần tab hiện ra, kể cả trong cùng ngày (câu hỏi 1 của #1413).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** chuỗi ngày viết; nhắc nhở; xem theo năm.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách đếm.

## Bàn giao

Điền trước khi mở PR.

# P-F57 · Ghi lần đăng: chọn đúng bản hôm đó, sửa được, ghi nhiều Chương một lượt, đổi nơi đăng

- **Tạo lúc** 2026-12-30 08:55 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 8:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0815-tien-do-dang.md), MD-116, MD-117, MD-120, MD-121, MD-125. Lệnh đổi tên, đặt mặc định nơi đăng có sẵn, chưa màn nào gọi. TL sửa 30/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0930.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G22](P-G22-lan-dang-dung-ban-va-sua-duoc.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F57`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/progress/RecordDialog.svelte` | dòng 30–240 | 30–240 | 633 |
| 2 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 1–317 | 1–317 | 998 |
| 3 | `app/src/lib/features/progress/progress-write.ts` | dòng 1–134 | 1–134 | 431 |
| 4 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 695–730 | 695–730 | 84 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 111–133 | 111–133 | 101 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 293–301 | 293–301 | 169 |

## Mục tiêu

Ngày 05 ghi lần đăng của tối 01/12: đổi ngày thì hộp tự chọn «v1, 01/12 21:40». Chọn nhầm Chương 13: ⋯ ở hàng đó có «Sửa…» và «Bỏ lần ghi nhầm…». Đưa 32 Chương đã đăng từ trước vào Lilikan bằng một lần ghi, không phải bấm gần trăm lần.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ngày 01/12 ở Mục tiêu | ô bản kê mốc kèm giờ, mới nhất trước; đổi ngày thì chọn sẵn mốc gần nhất trước hết ngày đó; tác giả đã tự chọn thì không đổi nữa |
| 2 | Chọn bản đã sửa sau ngày đăng | một câu «Bản này sửa sau ngày 01/12», vẫn cho ghi |
| 3 | ⋯ ở hàng Lần đăng | «Mở bản v1», «Sửa ngày, liên kết, bản…», «Bỏ lần ghi nhầm…» (hỏi lại, có Hoàn tác) |
| 4 | «Ghi nhiều Chương đã đăng…» | từ Chương đến Chương, một nơi, một ngày chung hoặc ngày đầu kèm nhịp; xem trước danh sách kèm bản được chọn cho từng Chương; Chương không có bản nào trước ngày đó thì để trống ô bản, phải chọn mới ghi được (chờ câu «Chưa rõ bản»); Chương đã có lần đăng thì xem trước đã bỏ ra và nêu tên; Hoàn tác cả lượt |
| 5 | «Nơi đăng…» ở đầu trang | đổi tên, thêm nơi mới, đặt mặc định; lần cũ giữ nơi cũ. Đổi nơi mặc định khi còn Chương sẵn sàng ở nơi cũ: hỏi một lần có chuyển chúng sang nơi mới không |
| 6 | Mất phản hồi, gửi lại; lỗi | theo hàng gửi của [P-E09](P-E09-noi-trang-tien-do.md); chữ và lựa chọn còn |
| 7 | Kho chỉ đọc; Đăng kỳ tắt | mờ kèm lý do; như nay |

## Phạm vi sửa

`app/src/lib/features/progress/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ghi lần đăng vẫn chỉ vào nơi mặc định, tới khi chủ dự án chốt có cho nhiều nơi cùng lúc không. «Chưa rõ bản» cũng chờ chốt.
- Bỏ câu «Ngày lịch đến hạn không tự thành Đã đăng.»: app chưa có lịch đăng.
- Mở hộp từ Soạn thảo với Chương đang viết là việc của [P-F05](P-F05-menu-tai-lieu-du-lenh.md): hộp nhận sẵn Chương như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** lịch đăng; gỡ và đăng lại; nhập danh sách từ tệp.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 qua lệnh thật.
- [ ] **Người kiểm:** ca 1 trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Con số ở đầu trang (P-F56).

## Bàn giao

Điền trước khi mở PR.

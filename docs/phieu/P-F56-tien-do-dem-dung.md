# P-F56 · Tiến độ: 48 Chương đã biên tập thì ghi 48; kho tách Chương mới với bản cập nhật

- **Tạo lúc** 2026-12-30 08:55 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ, trang Quyển.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 8:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0815-tien-do-dang.md), MD-118, MD-119, MD-122, MD-123. TL sửa 30/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0930.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G22](P-G22-lan-dang-dung-ban-va-sua-duoc.md), [P-F18](P-F18-trang-truyen-co-tab.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F56`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/progress/progress.ts` | dòng 127–147 | 127–147 | 80 |
| 2 | `app/src/lib/features/progress/progress.ts` | dòng 217–443 | 217–443 | 870 |
| 3 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 370–430 | 370–430 | 165 |
| 4 | `app/src/lib/features/structure/stages.ts` | dòng 1–128 | 1–128 | 592 |
| 5 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1198–1204 | 1198–1204 | 390 |
| 6 | `docs/phieu/P-M37-tien-do-dem-theo-muc-da-dat.md` | dòng 20–60 | 20–60 | 551 |

## Mục tiêu

60 Chương xong nháp, 48 đã biên tập, 32 đã đăng, 16 sẵn sàng: đầu trang ghi «60 xong nháp · 48 đã biên tập · 32 đã đăng · 16 trong kho». Nay ghi «12 Xong nháp · 0 Đã biên tập», nên tưởng nhãn đã đặt bị mất. Có năm bản cập nhật chờ: kho ghi «Chưa đăng · 16» và «Bản cập nhật · 5», không phải «21 mục».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca 60, 48, 32, 16 của đặc tả 09 | đúng câu ở Mục tiêu; mức có số 0 thì bỏ |
| 2 | Bộ lọc Nhãn | vẫn lọc theo nhãn đang hiện; số cạnh từng nhãn khớp số hàng ra |
| 3 | Chương đã đăng v1, v2 sẵn sàng | ở Theo Chương ghi «Đã đăng v1 · v2 chờ đăng»; ở Kho nằm nhóm «Bản cập nhật» |
| 4 | Đã biên tập rồi đặt lại «Đang viết» | trang Truyện, trang Quyển, Tiến độ cùng ghi «Đang viết»; không tính vào đã biên tập |
| 5 | Đã đăng rồi đặt «Xong nháp» cho bản mới | nhãn «Xong nháp» kèm dấu «Đã đăng» ở cả ba trang |
| 6 | Chương có chữ, chưa đặt nhãn | «Đang viết» ở cả ba trang; Chương trống là «Dự kiến» |
| 7 | Quyển có Chương đã đăng vào Lưu trữ | Lần đăng vẫn có hàng đó kèm «Đang ở Lưu trữ», liên kết còn bấm được; đầu trang «33 đã đăng, 1 ở Lưu trữ» |

## Phạm vi sửa

`app/src/lib/features/progress/`, `app/src/lib/features/structure/stages.ts` và chỗ hiện nhãn ở trang Truyện, trang Quyển; `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Mức của một Chương là mức **cao hơn** giữa nhãn hiện hành và lần đăng: Chương có lần đăng còn hiệu lực được tính là đã biên tập dù nhãn thấp hơn.
- Trang Truyện, trang Quyển lấy nhãn và dấu từ cùng lượt đọc `pub_story_progress_get`, không tự ghép.
- Đếm theo nhãn hiện hành **từ mức đó trở lên**; «đã đăng» đếm theo lần đăng, không theo nhãn. Một hàm dùng chung cho đầu trang và bộ thử.
- Nhãn, dấu đã đăng, cờ bản cập nhật lấy từ lượt đọc của P-G22; giao diện không tự suy lại.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhiều ngôn ngữ, nhiều nơi đăng cùng lúc.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 7 đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ghi, sửa lần đăng (P-F57).

## Bàn giao

Điền trước khi mở PR.

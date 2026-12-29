# P-E79 · Hết nháy: ảnh bìa không tải lại, «Đang tải…» không chớp

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** mọi màn dùng `LoadingState`, ảnh bìa.
- **Bản sửa của** Không có. Chủ dự án báo 29/12 18:28: «app bị nháy ở nhiều nơi». TL đo từng khung hình trên `main` ngày 29/12, Chromium 1.440 × 900, dữ liệu mẫu, mỗi lệnh trễ 25 ms; chưa đo trên Windows. **Làm sớm.**

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E80](P-E80-mo-man-mot-nhip.md)

## Mục lục đọc

**4 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E79`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoredImage.svelte` | dòng 1–82 | 1–82 | 281 |
| 2 | `app/src/lib/features/library/CoverField.svelte` | dòng 30–96 | 30–96 | 206 |
| 3 | `app/src/lib/ui/basic/LoadingState.svelte` | dòng 1–31 | 1–31 | 101 |
| 4 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 283–325 | 283–325 | 138 |

## Mục tiêu

Truyện có ảnh bìa. Đổi trạng thái Chương 3 sang «Đã xong»: chỉ chữ trên nhãn đổi, bìa đứng yên. Bấm tab Wiki: nội dung hiện ra mà không chớp chữ «Đang tải…». Nay mỗi lần đổi trạng thái, tạo Quyển hay dời Chương, bìa biến mất chừng 30 ms rồi hiện lại; mở màn nào cũng thấy «Đang tải…» lóe lên 20 đến 130 ms.

## Nguyên nhân đã tìm ra

1. **Ảnh bìa:** `StoredImage` đọc ảnh trong một `$effect` phụ thuộc trực tiếp vào `assetId`. Đọc lại Truyện thì cả đối tượng `loaded` là mới, effect chạy lại dù ID ảnh vẫn thế: thu hồi ảnh, đọc lại từ kho, giải mã lại. TL thử bọc `assetId`, `mime` bằng `$derived`: ảnh đứng yên, số lượt đọc lại từ 1 xuống 0.
2. **«Đang tải…»:** `LoadingState` hiện ngay khi gắn, trong khi lệnh trả lời sau vài chục ms.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Truyện có bìa: đổi trạng thái Chương, tạo Quyển, dời Chương, Hoàn tác | ảnh bìa có mặt ở **mọi** khung hình; 0 lượt đọc lại ảnh |
| 2 | Bìa Quyển ở kiểu Cột và Lưới, làm như ca 1 | như ca 1 |
| 3 | Đổi sang ảnh khác | ảnh cũ ở lại tới khi ảnh mới giải mã xong, rồi thay một lượt |
| 4 | Bỏ bìa; đọc ảnh mới lỗi | về bìa mặc định, không giữ ảnh cũ |
| 5 | Thẻ Kệ ra khỏi tầm nhìn rồi vào lại | như nay: thu hồi rồi đọc lại, không rò URL đối tượng |
| 6 | Lệnh trả sau 25 ms, 150 ms | không khung hình nào thấy «Đang tải…» |
| 7 | Lệnh trả sau 400 ms, 3 giây | «Đang tải…» hiện sau khoảng 200 ms, không đẩy nội dung quanh nó |
| 8 | Đổi trạng thái Chương | menu đóng là nhãn mới hiện ngay; ghi lỗi thì nhãn cũ trở lại kèm báo lỗi như nay |

## Phạm vi sửa

`app/src/lib/features/library/StoredImage.svelte`, `app/src/lib/ui/basic/LoadingState.svelte`, `app/src/lib/features/structure/` (chỉ phần hiện nhãn); bộ thử ở `app/tests/`, kèm một tệp dùng chung `app/tests/support/` để ghi từng khung hình.

## Hợp đồng

- Độ trễ của `LoadingState` đặt ở **một chỗ**, dùng cho mọi màn, không thêm tham số ở nơi gọi. Trong lúc chờ vẫn giữ chỗ (ẩn bằng `visibility`), để lúc hiện không đẩy trang.
- Trình đọc màn hình: chỉ báo «Đang tải…» khi chữ thật sự hiện. Vùng có `aria-busy` giữ như nay.
- Nút bấm đang bận, `Spinner` trong nút và thẻ việc nền không thuộc phiếu này.
- Nhãn hiện trước là **hình**, không phải kết quả: trong lúc chờ, nút khóa như nay; đọc lại xong thì lấy theo lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** gom nhiều lượt đọc của một trang ([P-E80](P-E80-mo-man-mot-nhip.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, ca 1, 2, 3, 6, 8 đỏ trước khi sửa. Ca 1, 6 đếm bằng `requestAnimationFrame`, không bằng ảnh chụp đầu và cuối.
- [ ] Bộ thử sẵn có đợi chữ «Đang tải…»: sửa cách đợi, giữ điều được kiểm; kể tên từng ca ở Bàn giao.
- [ ] **Người kiểm:** trên Windows với kho thật, làm ca 1 và mở lần lượt sáu tab của Thư viện.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hiệu ứng chuyển cảnh; đổi hình của «Đang tải…».

## Bàn giao

Điền trước khi mở PR.

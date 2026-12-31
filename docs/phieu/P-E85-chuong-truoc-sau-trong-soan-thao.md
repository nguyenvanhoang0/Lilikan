# P-E85 · Viết xong một Chương thì sang Chương kế ngay trong Soạn thảo

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md), nửa đầu MD-09; 16 §Duyệt nhanh trong Soạn thảo. TL sửa 30/12 theo [đối chiếu mục đích 11:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1112-cai-dat.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md).

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1139) ([P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) đã gộp #1296); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E85`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/StudioPage.svelte` | dòng 724–756 | 724–756 | 113 |
| 2 | `app/src/lib/features/library/story-reader.svelte.ts` | dòng 100–126 | 100–126 | 113 |
| 3 | `docs/hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md` | dòng 147–154 | 147–154 | 201 |

## Mục tiêu

Viết xong Chương 3, cuộn tới cuối bài có «Chương mới»: bấm là sang Chương 4 trống, gõ được ngay. Người đọc rà từ Chương 1 bấm «Chương sau» ở cuối mỗi Chương. Nay phải ra trang Truyện, kéo xuống, bấm rồi vào lại.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Cuối Chương 3 là Chương cuối | «Chương mới»: tạo Chương 4 cùng Quyển với Chương 3, mở ở khung Chính, con trỏ sẵn |
| 2 | Chương 3 không phải Chương cuối | «Chương sau · Chương 4», và «Chương trước» |
| 3 | Chương 3 cuối Quyển 1, còn Quyển 2 | «Chương sau» là Chương đầu Quyển 2 |
| 4 | Còn chữ chưa lưu; lưu lỗi | lưu xong mới sang; lỗi thì ở lại, chữ còn |
| 5 | Bấm «Chương mới» hai lần nhanh, mất phản hồi rồi thử lại | một Chương |
| 6 | Chỉ sang Chương khác để đọc | điểm Viết tiếp không đổi |
| 7 | Bản thảo ngoài mạch; kho chỉ đọc | không có hàng này; có Trước, Sau, không có «Chương mới» |
| 8 | Chương kế vừa bị dời hay Lưu trữ ở nơi khác | đọc lại thứ tự lúc bấm, sang đúng Chương đang có |
| 9 | Đang viết Chương 12 ở khung Chính, đọc Chương 3 ở khung phụ, bấm «Chương sau» hay Alt+PageDown | khung phụ sang Chương 4; Chương 12 không đổi |
| 10 | Chương 3 ở khung Chính, Chương 4 đang mở ở khung phụ; bấm «Chương sau» ở khung Chính | chuyển tới khung phụ; không khung nào đổi vai trò |
| 11 | Khung phụ đang giữ quyền sửa Chương 3, bấm «Chương sau» | lưu, khép phiên cũ, sang Chương 4 và gõ được ngay |
| 12 | Khung đang xem một bản cũ | không có hàng này |

## Phạm vi sửa

`app/src/app/StudioPage.svelte`, `DocPane.svelte` (chân giấy), `app/src/lib/features/command-palette/` (hai lệnh Chương trước, Chương sau, Chương mới), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Thêm `app/src/lib/features/settings-general/shortcuts.ts`.

## Hợp đồng

- Hàng này nằm **dưới** chữ cuối bài, trong vùng cuộn, không chiếm chỗ khi đang viết giữa bài; không đè thanh trạng thái.
- Tạo Chương dùng đúng đường của trang Truyện, giữ `op_id` khi thử lại.
- **Mở ở đâu:** Chương trước, Chương sau mở ngay trong khung đang đứng, giữ vai trò của khung, gồm cả quyền sửa; chỉ «Chương mới» mở ở khung Chính.
- Phím đặt sẵn **Alt+PageUp**, **Alt+PageDown** cho Chương trước, Chương sau, bắt ở `StudioPage.svelte` theo khung đang có con trỏ; `shortcuts.ts` chỉ là bảng phím hiện ở Cài đặt, thêm dòng ở đó nữa: app chưa cho tác giả tự gán phím (MD-142).
- Thiết kế chưa vẽ hàng này: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Trước, Sau theo bộ lọc của danh sách nguồn; Wiki và Ý tưởng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đi được chỉ bằng bàn phím.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đọc liền nhiều Chương trong một trang cuộn.

## Bàn giao

Điền trước khi mở PR.

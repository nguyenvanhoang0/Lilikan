# P-F69 · Phiên bản và So sánh: đủ rộng để đọc, phím chạy ngay, mỗi hàng nói sửa lần cuối lúc nào

- **Tạo lúc** 2026-12-30 17:00 (UTC+07:00)
- **Ảnh hưởng đến** Cột Phiên bản, So sánh, khung bản cũ.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 16:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1610-phien-ban.md), HD-215 đến HD-223.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E25](P-E25-noi-cot-phien-ban.md), [P-B82](P-B82-cot-phien-ban-va-so-sanh.md) đã gộp); **Mở khóa** [P-F46](P-F46-cot-phien-ban-luot-hai.md)

## Mục lục đọc

**10 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F69`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/versions/VersionCompare.svelte` | dòng 1–120 | 1–120 | 497 |
| 2 | `app/src/lib/features/versions/VersionsPanel.svelte` | dòng 120–260 | 120–260 | 264 |
| 3 | `app/src/lib/features/versions/RevisionFrame.svelte` | dòng 1–90 | 1–90 | 361 |
| 4 | `app/src/lib/features/versions/labels.ts` | dòng 1–42 | 1–42 | 155 |
| 5 | `app/src/lib/features/versions/return-focus.ts` | dòng 1–23 | 1–23 | 130 |
| 6 | `app/src/lib/features/versions/SetMainDialog.svelte` | dòng 1–123 | 1–123 | 313 |
| 7 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 555–625 | 555–625 | 344 |
| 8 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 180–215 | 180–215 | 123 |
| 9 | `app/src/app/StudioPage.svelte` | dòng 850–900 | 850–900 | 180 |
| 10 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 170–260 | 170–260 | 1.355 |

## Mục tiêu

Màn hình 1.900 px, Chương 12 có v1 và v2. Bấm So sánh: hai bản đứng cạnh nhau, mỗi dòng đủ chữ để đọc, bấm → là sang chỗ khác kế tiếp. Nay mỗi bản còn chừng ba tiếng một dòng, và → không chạy cho tới khi bấm Tab.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Từ 1.600 đến 1.900 px, So sánh chen vào khung Phụ, mỗi bản 90 đến 150 px chữ | mỗi bản sẽ còn dưới 320 px chữ thì mở ở tab mới; đủ thì ở khung Phụ. Tính theo **hai cột trong một khung**, trước khi mở |
| 2 | 1.100 px đã là tab mới mà mỗi bản khoảng 160 px | thu cột công cụ khi vào So sánh, trả lại khi rời |
| 3 | Mở So sánh rồi bấm ← → không chạy ở Soạn thảo thật | chạy ngay, cả khi mở bằng phím |
| 4 | Khung bản cũ có hai dòng đầu, hai nút đóng, hai tên («Tài liệu», «Khung Phụ») | một dòng đầu: tên bản, «Chỉ đọc», các lệnh, một nút đóng. Vai là Phụ; đứng một mình trong tab thì không gọi là «Khung Phụ» |
| 5 | Một phiên bản, có ba mốc: «Chưa có mốc để so sánh» nằm trên «Các mốc (3)» | «Mới có một phiên bản. Mở «Các mốc» để đọc lại bản trước.»; kho chỉ đọc thì không khuyên lưu |
| 6 | Mỗi hàng chỉ có giờ tạo | thêm «Sửa lần cuối 14:35», lấy từ mốc cuối mà `ver_list` đã trả; bản chưa sửa gì thì không thêm |
| 7 | Đóng So sánh hay khung bản cũ thì focus rơi về `body` | về đúng nút của hàng đã mở, ở mọi bề rộng |
| 8 | Ba nút của một hàng xếp thành ba dòng ở bề rộng mặc định | «Mở ở khung Phụ» và «So sánh» chung một dòng; 676 px thấy ít nhất ba phiên bản |
| 9 | Hộp Đặt làm bản chính mở với focus ở ×, Enter là đóng | focus ở nút chính, Enter là đặt; hộp Khôi phục focus ở «Hủy» |
| 10 | Mốc chỉ có ngày giờ tới phút, ba lượt trong một phút giống hệt; mở ra thì đầu khung ghi như mở cả v1 | «v1.3 · 09:08», cùng một tên ở danh sách, tên tab và đầu khung |
| 11 | 60 phiên bản; kho chỉ đọc; lỗi so sánh | như nay |

## Phạm vi sửa

`app/src/lib/features/versions/`, `app/src/lib/features/studio-tabs/` (chỗ quyết định mở ở đâu, chỗ trả focus), `app/src/app/StudioPage.svelte` (vai của khung, thu cột), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ngưỡng 320 px là hằng có tên, cạnh các ngưỡng khung ở `studio-tabs/`.
- Hàng 3: Soạn thảo đưa focus về thân khung sau khi trang tự nhận focus. Để khung có mốc nhận focus ở phần So sánh; ca thử chạy trên Soạn thảo thật (`versions-live.spec.js`).
- Hàng 9 sửa ở hai hộp này, không sửa `Dialog.svelte` (#1384 đang sửa).
- Hàng 10: số mốc tính theo thứ tự lõi trả trong từng phiên bản; không thêm trường.
- Số tiếng của từng phiên bản (A13) cần lõi trả thêm: để ngoài.
- #1425, #1435 đang sửa Soạn thảo: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100, 1.440, 1.600, 1.900 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** bản đồ phiên bản, nhánh; ngày đăng, đổi tên ([P-F46](P-F46-cot-phien-ban-luot-hai.md)); chữ «bản chính» ([P-F47](P-F47-ban-chinh-mot-nghia.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca; hàng 1, 3, 7 có ca Playwright đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

So sánh ba bản.

## Bàn giao

Điền trước khi mở PR.

# P-E84 · Đặt Chương bất kỳ cạnh Chương đang viết

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo nhiều khung, Mở nhanh.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md), MD-07. TL sửa theo mô phỏng [#1218](https://github.com/nguyenvanhoang0/Lilikan/pull/1218) 29/12. TL sửa theo mô phỏng [#1233](https://github.com/nguyenvanhoang0/Lilikan/pull/1233) 29/12.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1233 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1139); **Mở khóa** [P-E68](P-E68-soan-thao-nho-bo-cuc.md)

## Mục lục đọc

**13 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E84`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/StudioPage.svelte` | dòng 461–493 | 461–493 | 155 |
| 2 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 554–581 | 554–581 | 54 |
| 3 | `docs/phieu/P-B96-bang-lenh-va-mo-nhanh-that.md` | dòng 44–56 | 44–56 | 597 |
| 4 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 337–359 | 337–359 | 137 |
| 5 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 521–601 | 521–601 | 416 |
| 6 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 69–95 | 69–95 | 120 |
| 7 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 222–244 | 222–244 | 58 |
| 8 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 123–135 | 123–135 | 74 |
| 9 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 193–226 | 193–226 | 140 |
| 10 | `app/src/lib/features/command-palette/StudioPalette.svelte` | dòng 90–100 | 90–100 | 27 |
| 11 | `docs/phieu/P-B99-hai-khung-phu-khi-du-cho.md` | dòng 51–63 | 51–63 | 321 |
| 12 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 126–126 | 126–126 | 174 |
| 13 | `app/src/app/StudioPage.svelte` | dòng 879–960 | 879–960 | 398 |

## Mục tiêu

Đang viết Chương 80, chọn Hai cột, bấm «Chọn Chương khác…» ở ô trống, gõ «12», Enter: Chương 12 nằm bên cạnh, chỉ đọc; Chương 80 vẫn sửa được. Focus sang khung mới; Shift+F6 về Chương 80 thì con trỏ ở đúng chỗ cũ. Nay ô trống chỉ mời Chương 79 và 81; muốn có Chương 12 phải đi vòng bảy lần bấm.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Mở nhanh (Ctrl+P), chọn Chương 12, **Ctrl+Enter** | mở ở khung phụ; đang một khung thì chuyển sang Hai cột |
| 3 | Cửa sổ quá hẹp cho Hai cột | theo luật hỏi của P-B99, không âm thầm thay khung Chính |
| 4 | Chương 12 đang mở ở khung khác | focus tới khung đó, không mở hai lần |
| 5 | Khung phụ đang có Chương 79 | theo [P-B99](P-B99-hai-khung-phu-khi-du-cho.md): đủ chỗ thì thêm khung thứ ba, Chương 79 còn nguyên; không đủ thì hỏi |
| 6 | Chỉ có một khung phụ và nó đang giữ quyền sửa | không bao giờ bị thay: đủ chỗ thì mở thêm; không đủ thì hỏi, nút Thay mờ kèm lý do. Không có lượt lưu nào |
| 7 | Bản thảo độc lập ở khung Chính | danh sách là bản thảo của Thư viện, như Mở nhanh |

## Phạm vi sửa

`app/src/app/StudioPage.svelte`, `app/src/lib/features/studio-tabs/`, `app/src/lib/features/command-palette/` (chữ mới ở `vi.json` của hai thư mục này), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Cả hai lối gọi `StudioTabs.requestFrame`; không thêm luật chỗ đặt. Mở nhanh gọi từ ô trống thì Enter và Ctrl+Enter như nhau, không ghi gợi ý phím. Ctrl+Enter trên dòng lệnh thì như Enter. Bấm khi danh sách còn đang đọc thì nhớ cả Ctrl.
- Khung Chính là bản thảo độc lập thì nút ghi «Chọn bài khác…».
- Khung Chính đang mở kết quả Tìm kiếm mà chọn đúng Chương đó bằng Ctrl+Enter: chỉ đưa focus tới khung, không rời kết quả. Ctrl+Enter trên một Chương ở Bảng lệnh cũng mở khung phụ.
- Danh sách, cách tìm và cách ghi nhãn lấy nguyên từ Mở nhanh của P-B96; không dựng hộp chọn thứ hai.
- Dòng gợi ý phím ở Mở nhanh thêm «Ctrl+Enter mở ở khung phụ».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Wiki, Ý tưởng, Timeline ở khung ([P-E49](P-E49-cong-cu-o-khung-phu.md)); bảng «Tài liệu» trên cột công cụ.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 7 đỏ trước khi sửa; ca 1 đi được chỉ bằng bàn phím, ở 1.440 px (ở 1.100 px cột công cụ đang mở thì không đủ Hai cột, chỉ kiểm ca 3).
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1261 đã duyệt Đạt.

## Không làm

Nhớ bố cục qua lần mở app.

## Bàn giao

- **Đã đọc:** 13/13. Đọc thêm `StudioTabs.svelte`, `CommandPalette.svelte`, `FrameArea.svelte` ngoài các dòng đã chỉ (phiếu sửa đúng các tệp này), `command-palette/live.ts` (ca 7).
- **Đã xong:** ô trống có nút «Chọn Chương khác…» (bản thảo cấp Thư viện ở khung Chính thì «Chọn bài khác…»), mở đúng khung Mở nhanh; ở lối này Enter và Ctrl+Enter đều mở khung phụ, không có gợi ý phím. Ctrl+Enter ở Mở nhanh và Bảng lệnh mở khung phụ; trên dòng lệnh thì như Enter. Cả hai lối gọi `StudioTabs.requestFrame`, không thêm luật chỗ đặt.
- **Bộ thử:** ở `studio-palette.spec.js`, một ca ở `search-b29.spec.js` (kết quả Tìm kiếm). Cả 12 ca đỏ trên mã cũ, xanh sau khi sửa: ca 1; ca 2 và 4; ca 3; ca 5 và 6, mỗi ca đủ chỗ và không đủ chỗ; ca 7; Ctrl+Enter lúc đang đọc danh sách; Bảng lệnh; quên dấu «mở từ ô trống» khi đổi sang Bảng lệnh; kết quả Tìm kiếm. Ca 3, 5, 6 đỏ ở bước Ctrl+Enter vì mã cũ chưa có lối này; luật hỏi và luật thay là của P-B99, đã có ca riêng.
- **Kiểm:** kết quả bộ đầy đủ ở thân PR #1261. Ảnh: `app/tests/screenshots/P-E84/`.
- **Chỗ lệch bản sao:** A0 `1798520565-0dc5` chỉ vẽ các nút «Mở …» ở ô trống; nút mới dùng cùng kiểu, đứng cuối. Phần hình ở [nợ hình](../phat-trien/no-hinh/P-E84.md).
- **Còn mở:** Người kiểm xem hình trên Windows. #1235 cũng sửa `StudioPage.svelte`, bên gộp sau lấy `main`.
- **Tiêu hao:** 1 phiên; không đọc được % hạn mức.

**Câu hỏi cho TL:**

1. Dòng gợi ý «Ctrl+Enter mở ở khung phụ» chỉ hiện ở Mở nhanh như phiếu ghi, không hiện ở Bảng lệnh dù phím cũng chạy ở đó. Giữ vậy không?
2. Không còn bản chính thì nút vẫn ghi «Chọn Chương khác…», danh sách chỉ có Viết tiếp và Gần đây (luật của P-B96). Giữ vậy không?
3. Lỗi có sẵn, ngoài phiếu: mở Mở nhanh làm vùng khung thấp đi 16 px, vì khối đo rỗng của `CommandPalette` ăn một khoảng `gap` của trang. Có cần phiếu sửa hình không?

**Đóng phiếu (TL, 30/12):** PR #1261 đã gộp vào `main` qua PR ghép #1325. TL trả lời: câu 3 và ca đo Ctrl+Enter ở vùng cao 528 đến 543 px giao [P-F01](P-F01-bam-giay-trong-la-viet-duoc.md).

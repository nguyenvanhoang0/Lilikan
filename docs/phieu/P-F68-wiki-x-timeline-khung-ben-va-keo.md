# P-F68 · Wiki × Timeline: khung Tại mốc đứng cạnh lưới, kéo được, xem riêng một Quyển, Enter là ghi

- **Tạo lúc** 2026-12-30 15:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki × Timeline (màn mẫu).
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 15:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1509-du-kien-moc.md), HD-206 đến HD-214. Sửa trên màn mẫu, trước khi [P-E44](P-E44-noi-wiki-x-timeline.md) nối lệnh thật và giữ nguyên cách hiện. TL sửa 30/12 theo mô phỏng [#1444](https://github.com/nguyenvanhoang0/Lilikan/pull/1444). TL chốt 30/12 theo mô phỏng vòng 2 [#1452](https://github.com/nguyenvanhoang0/Lilikan/pull/1452). TL sửa 30/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1630.md).

- **Làn** B · **Bước** Đợt 4 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1452 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-E24](P-E24-man-wiki-x-timeline.md) đã gộp); **Mở khóa** [P-E44](P-E44-noi-wiki-x-timeline.md)

## Mục lục đọc

**11 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F68`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/facts-timeline/FactsTimeline.svelte` | dòng 215–350 | 215–350 | 234 |
| 2 | `app/src/lib/features/facts-timeline/FactsGrid.svelte` | dòng 20–60 | 20–60 | 182 |
| 3 | `app/src/lib/features/facts-timeline/FactsGrid.svelte` | dòng 255–400 | 255–400 | 301 |
| 4 | `app/src/lib/features/facts-timeline/AtPanel.svelte` | dòng 100–150 | 100–150 | 105 |
| 5 | `app/src/lib/features/facts-timeline/FactDialog.svelte` | dòng 130–264 | 130–264 | 234 |
| 6 | `docs/thiet-ke/van-ban/A5-Wiki-x-Timeline.md` | dòng 85–140 | 85–140 | 1.055 |
| 7 | `app/src/lib/features/facts-timeline/FactsTimeline.svelte` | dòng 26–60 | 26–60 | 174 |
| 8 | `app/src/lib/features/facts-timeline/FactsTimeline.svelte` | dòng 149–192 | 149–192 | 133 |
| 9 | `app/src/lib/ui/basic/Button.svelte` | dòng 12–63 | 12–63 | 185 |
| 10 | `app/src/lib/features/relations/AddRelationDialog.svelte` | dòng 121–266 | 121–266 | 284 |
| 11 | `app/src/lib/features/facts-timeline/FactsTimelineSample.svelte` | dòng 20–111 | 20–111 | 236 |

## Mục tiêu

Truyện 300 Chương: chọn Quyển 2, kéo lưới bằng chuột tới Chương 26, bấm ô «Nghề» của Ông Sáu. Khung Tại mốc mở ngay bên phải, lưới vẫn còn đó. Bấm «Biến chuyển sau» thì thấy luôn số Chương nơi giá trị đổi. Nay khung nằm dưới lưới, mở ra là hàng số Chương trôi khỏi màn hình.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở khung Tại mốc ở 1.440 px | cột phải 370 px, tự cuộn; lưới co phần còn lại; trang không tự cuộn |
| 2 | Cùng việc đó khi lưới còn dưới 700 px (cửa sổ 1.100 px); cả ô ở **Chương cuối** | khung phủ lên mép phải của lưới, lưới thêm khoảng trống bên phải bằng bề rộng khung; ô đang chọn luôn ra khỏi phần bị phủ |
| 3 | «Biến chuyển trước», «sau» | cột của Chương vừa tới và ô đang chọn đều nằm trong khung nhìn |
| 4 | Kéo ở ô trống, băng giá trị, hàng đầu | lưới dời theo, không bôi đen chữ; bấm tại chỗ thì vẫn chọn ô |
| 5 | Ô «Phạm vi»: Cả Truyện, từng Quyển, «Chương ngoài Quyển» khi Truyện có | chỉ hiện Chương của Quyển đó, băng bắt đầu từ trước có dấu nối sang trái; nhớ trong phiên |
| 5b | Đang xem riêng Quyển 2, mà biến chuyển kế hay Chương vừa gõ nằm ở Quyển 3 | Phạm vi sang Quyển 3 rồi tới, kèm một dòng «Đã sang Quyển 3» |
| 6 | Ô nhảy tới Chương | gõ «150», Enter: tới Chương 150, giữ hồ sơ đang chọn; nhận cả tên Chương, vì Chương ngoài Quyển không có số |
| 7 | Hộp «Ghi từ Chương này»: gõ giá trị, Enter | ghi; đang ghép Telex thì không gửi |
| 8 | Mở hộp Ghi, hộp Sửa; Hoàn tác sau khi gỡ | con trỏ ở ô Giá trị; focus về tiêu đề khung, không về `body` |
| 9 | Timeline tắt; dữ kiện theo mốc tắt | giữ tiêu đề và câu lý do, thêm nút mở Bộ công cụ đúng dòng |
| 10 | Trường chỉ có một bản ghi | một dòng giá trị kèm hiệu lực, dưới là «Sửa…», «Gỡ»; nhiều bản ghi thì liệt kê như nay |
| 11 | Rê băng | «chài lưới · từ Chương 1 đến trước Chương 18 · Tác giả xác lập» |
| 12 | Màn là tab trong Soạn thảo | bỏ đường dẫn và tiêu đề lớn, «Lớp Trạng thái» lên cạnh ô Hồ sơ; còn `h1` ẩn cho trình đọc màn hình |
| 13 | 100 hồ sơ, 300 Chương | kéo và cuộn mượt như nay |

## Phạm vi sửa

`app/src/lib/features/facts-timeline/`, `app/src/lib/ui/basic/Button.svelte` (thêm thuộc tính tùy chọn `form`), `app/src/lib/features/relations/AddRelationDialog.svelte` (nối nút «Lưu» cùng cách; Enter trong ô lọc của `Picker` giữ như nay), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ca 7: ô lọc của `Picker` làm biểu mẫu có hai ô chữ, nên trình duyệt không gửi khi bấm Enter. Nối nút «Ghi» với biểu mẫu bằng `type="submit"` và `form`; thêm ca thử Enter thường.
- Kéo quá 4 px mới tính là kéo; phần kéo viết gọn trong `FactsGrid.svelte` theo cách của bảng Mệnh đề (`AnswerBoard.svelte`); không tách phần chung, không sửa các màn khác.
- Đường dẫn và tiêu đề ở tab: theo `docs/thiet-ke/README.md` dòng 109 và A1.2 #119, thay khung trang của A25 mà P-E24 đã theo.
- Cột «Gọn» (chia đều theo khung) để đợt 6.
- Ca 8: `FactDialog.svelte` tự đặt con trỏ vào ô Giá trị sau `tick()`, không sửa `Dialog.svelte` (#1384 đang sửa). Hoàn tác chạy ở màn mẫu, ngoài `FactsTimeline`: thêm cách báo để khung nhận lại focus.
- Ca 9: thuộc tính tùy chọn `onopentools`, như `TimelineTab.svelte`; không truyền thì không hiện nút.
- Ca 11: ô nằm trên băng nên chú giải đặt ở ô; chữ «Tác giả xác lập» lấy từ `vi.json`.
- Ca 12: dạng tab là mặc định, không thêm chế độ thứ hai.
- Màn mẫu truyền một hàm mẫu cho `onopentools` (báo bằng thông báo nổi) để thử được ca 9.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** lệnh thật (P-E44); trục Xảy ra, lớp Quan hệ, Người biết.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 7 có ca Playwright đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi bốn cách hiện của lưới.

## Bàn giao

Điền trước khi mở PR.

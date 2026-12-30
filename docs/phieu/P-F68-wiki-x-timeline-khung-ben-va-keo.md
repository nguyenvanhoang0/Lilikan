# P-F68 · Wiki × Timeline: khung Tại mốc đứng cạnh lưới, kéo được, xem riêng một Quyển, Enter là ghi

- **Tạo lúc** 2026-12-30 15:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki × Timeline (màn mẫu).
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 15:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1509-du-kien-moc.md), HD-206 đến HD-214. Sửa trên màn mẫu, trước khi [P-E44](P-E44-noi-wiki-x-timeline.md) nối lệnh thật và giữ nguyên cách hiện. TL sửa 30/12 theo mô phỏng [#1444](https://github.com/nguyenvanhoang0/Lilikan/pull/1444). TL chốt 30/12 theo mô phỏng vòng 2 [#1452](https://github.com/nguyenvanhoang0/Lilikan/pull/1452). TL sửa 30/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1630.md).

- **Làn** B · **Bước** Đợt 4 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1452 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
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

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4, 7 có ca Playwright đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1477 đã duyệt Đạt.

## Không làm

Đổi bốn cách hiện của lưới.

## Bàn giao

- **Đã đọc:** 11/11. Đọc thêm `sample.ts`, `labels.ts`; `AnswerBoard.svelte` (cách kéo); `modal.ts`, `Toast.svelte` (focus); HD-206 đến HD-214; #1444, #1452.
- **Đã xong:** 13 hàng của Bảng ca, xem ở `#/p/facts-timeline`. Ảnh ở `app/tests/screenshots/P-F68/`.
- **Kiểm:** `facts-timeline-panel.spec.js` mới, tên ca theo số hàng. Trên mã cũ mọi hàng đều đỏ; hàng 13 chỉ đỏ ở phần kéo, phần số ô được vẽ là hồi quy. Ca focus sau Hoàn tác đỏ trên mã cũ vì chưa có nút «Gỡ», nên đã thử thêm: bỏ `keepFocus()` thì ca đỏ đúng ở focus. Hai ca xanh trên mã cũ là hồi quy: Enter trong ô lọc của `Picker`, và kéo thanh cuộn của lưới. Cuộn 120 bước ở 100 hồ sơ, 300 Chương: trung vị 16,5–16,8 ms mỗi khung hình, mã cũ 16,6–16,7 ms. Chạy bằng Chromium 1243, không phải bản 1255 của gói.
- **Sửa theo duyệt vòng 1:** bất biến «lệnh nào đưa tới một ô thì ô đó nằm trong khung nhìn, dù lưới vừa bị kéo đi xa». `FactsGrid.svelte` nay cuộn tới ô ở mọi lượt nhảy và mọi phím (`arrive()`), không chỉ khi số hàng hay số cột đổi; đổi phạm vi cũng cuộn khi cột giữ nguyên. Năm ca mới, đỏ ở `expectClear` trên mã trước khi sửa: gõ lại Chương đang chọn, Quyển 2 sang Quyển 3 cùng cột, chọn Quyển 1 và Quyển 2 từ Cả Truyện, phím Home tại cột đầu.
- **Đổi kỳ vọng ở `facts-timeline.spec.js`:** lệnh của bản ghi duy nhất là nút thay cho menu ⋯; hai câu «công cụ tắt» nay đứng cùng tiêu đề và nút.
- **Cho P-E44:** `FactBoard` có `story_id` thay `story`, `ColumnGroup` có `volume_id`; truyền `onopentools`, và gọi `keepFocus()` của `FactsTimeline` sau khi hoàn tác.
- **Còn mở:** phần hình ở [nợ hình](../phat-trien/no-hinh/P-F68.md). Chưa thử Telex, VNI thật trên Windows.
- **Tiêu hao:** 2 phiên; không đo được số chính xác.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Phạm vi xem | nhóm nút khi ít Quyển; cột ngoài phạm vi thu còn 12 px | dropdown; chỉ hiện Chương của phạm vi | phiếu chốt |
| Ô «Tới Chương», dấu ◂ | không có | có | phiếu chốt |
| Khung Tại mốc ở chỗ hẹp | luôn là cột phải | phủ mép phải của lưới | phiếu chốt |

**Câu hỏi cho TL**

1. Mở bằng địa chỉ có `?chapter=` ngoài phạm vi đã nhớ thì phạm vi theo Chương đó, không hiện câu «Đã sang». Đồng ý không?
2. Bản ghi «Chưa xác định» khóa ô Giá trị, nên hộp Sửa đặt focus ở ô đánh dấu. Đồng ý không?
3. Gõ một số không có Chương nào mang thì báo không thấy, không dò số đó trong tên Chương. Đồng ý không?
4. Hai nút Biến chuyển khi hết chỗ đi thì mờ mà vẫn giữ focus (`atLimit`), phiếu không nêu. Giữ không?

**Đóng phiếu (TL, 30/12):** PR #1477 đã gộp vào `main` qua PR ghép #1560. Câu ở Bàn giao đã trả lời ở PR.

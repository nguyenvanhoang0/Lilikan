# P-B99 · Soạn thảo: chỉ mở hai khung phụ khi đủ chỗ, không đủ thì hỏi

- **Tạo lúc** 2026-12-24 23:50 (UTC+07:00)
- **Ảnh hưởng đến** mọi lối mở khung phụ: hồ sơ Wiki, bản dịch ([P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md)), Kiểm tra ([P-B98](P-B98-kiem-tra-trong-luc-viet.md)); [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md).
- **Bản sửa của** Không có. A1.2 #116 (thiết kế 24/12, PR #804). Chủ dự án chốt 24/12 23:42: mỗi khung xếp chồng cao ít nhất 240 px. Sửa 25/12 (TL) theo mô phỏng #814, chủ dự án đồng ý 08:26: ví dụ theo kích thước vùng khung, hai câu khác nhau khi thiếu ngang và thiếu cao, hỏi cả khi mở khung phụ đầu tiên.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #814 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) đã gộp); **Mở khóa** phiếu nối các lối mở khung phụ (dự kiến)

## Mục lục đọc

**10 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B99`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 126–126 | 126–126 | 174 |
| 2 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 48–185 | 48–185 | 626 |
| 3 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 246–285 | 246–285 | 156 |
| 4 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 317–384 | 317–384 | 361 |
| 5 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 195–235 | 195–235 | 212 |
| 6 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 28–80 | 28–80 | 192 |
| 7 | `app/src/lib/features/studio-tabs/StudioSample.svelte` | dòng 1–49 | 1–49 | 235 |
| 8 | `app/src/lib/ui/overlay/Dialog.svelte` | dòng 1–60 | 1–60 | 323 |
| 9 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 134–143 | 134–143 | 24 |
| 10 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 293–325 | 293–325 | 72 |


## Mục tiêu

Cửa sổ 1.440 × 900, đang viết Chương 12 cạnh Chương 11. Mở thêm «Ghi chép về Bến Gió»: đủ chỗ, bố cục thành Một lớn hai chồng, ba khung cùng thấy. Ở cửa sổ 1.280 × 600 (vùng khung khoảng 1.127 × 471), mở cùng bản đó: không khung nào bị ép nhỏ; một hộp hỏi «Mở ở tab mới», «Thay khung phụ đang mở» hay «Thôi». Ở cửa sổ 1.024 × 768 (vùng khung 871 px), chưa có khung phụ nào, mở bản đầu tiên cũng hỏi.

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/tests/studio-tabs.spec.js`, `docs/phat-trien/no-hinh/P-B99.md` (mới). Không chạm vỏ, `StudioPage.svelte`, `Dialog.svelte`.

## Thiết kế

A1.2 #116; A0 chưa vẽ hộp này. Dùng `Dialog` chung, ba nút, nút chính «Mở ở tab mới». Phần hình vào nợ hình.

## Hợp đồng

- **Một cửa vào:** `StudioTabs` có hàm `requestFrame(doc)` cho mọi lối mở khung phụ; ô trống trong bố cục cũng gọi hàm này. `StudioSample` nhận `?open=<docId>` trên địa chỉ để thử, không thêm nút trên màn: chạy sau khi vùng khung đã có kích thước, một lần cho mỗi giá trị, cả khi đổi địa chỉ trên màn đang mở; ID lạ thì bỏ qua.
- **Đủ chỗ** đo trên vùng khung (sau thanh điều hướng và cột công cụ), kể cả lề và khe của kiểu đang chọn: khung lớn nhất ≥ 560 px, khung khác ≥ 320 px, mỗi khung **xếp chồng** cao ≥ 240 px. Hàm thuần ở `layout.ts`, dùng chung hằng `LARGE_MIN`, `SMALL_MIN`, thêm `STACK_MIN = 240`. Ngưỡng của vùng khung, đo ở mô phỏng:

  | Kiểu | Hai cột | Một lớn hai chồng | Ba cột |
  |---|---|---|---|
  | Có khe | rộng 928 | rộng 928, cao 528 | rộng 1.264 |
  | Liền khung | rộng 881 | rộng 881, cao 481 | rộng 1.202 |

  Cửa sổ 1.100 × 900 cho vùng khung 947 × 771, nên **vẫn đủ** Một lớn hai chồng.
- **Thứ tự khi mở một khung nữa:**
  1. Bản đó đang mở ở đâu thì tới đó, không hỏi.
  2. Chưa có khung phụ: đủ chỗ cho Hai cột thì đổi sang Hai cột và mở (việc mới: `openFrame` hiện không đổi bố cục, bản mới thành tab con); không đủ thì **hỏi** (chủ dự án chốt 25/12).
  3. Đã có một khung phụ: giữ bố cục đang chọn nếu nó có ba ô và đủ chỗ; không thì thử Một lớn hai chồng, rồi Ba cột. Có bố cục đủ chỗ thì đổi và mở, kể cả khi tác giả đang chọn Một khung với hai khung.
  4. Không bố cục nào đủ chỗ, hoặc tab đã có ba khung: hỏi.
- **Tab đang xem là một màn** (Timeline, Tìm kiếm): mở ở tab giữ bản chính rồi chuyển tới đó; không có bản chính thì mở tab mới.
- **Hộp hỏi:** tiêu đề «Không đủ chỗ để mở thêm khung». Câu theo lý do:
  - thiếu bề ngang cho Hai cột: «Vùng viết hiện tại không đủ rộng cho khung phụ.»;
  - chỉ không đủ cho khung phụ thứ hai: «Vùng viết hiện tại chỉ đủ một khung phụ cạnh khung viết.»;
  - tab đã đủ ba khung: «Tab này đã có đủ ba khung.»
  - «Mở ở tab mới»: tab mới một khung, chỉ đọc, quyền sửa ở nguyên chỗ cũ.
  - «Thay khung phụ đang mở»: thay khung phụ mở gần nhất (số thứ tự cấp ID lớn nhất, không theo vị trí), đúng ô của nó, focus vào khung mới; **không** thay khung chính hay khung đang giữ quyền sửa; không có khung nào thay được thì nút mờ, có lý do («Chưa có khung phụ nào để thay.», «Khung phụ này đang được sửa.»).
  - «Thôi», Esc, ×: không đổi gì, focus về chỗ gọi; gọi bằng địa chỉ thì về khung đang sửa.
- **Hộp đang mở mà cửa sổ rộng ra:** hộp giữ nguyên, bấm nút nào làm việc nấy; không tự mở.
- **Thu nhỏ khi đang có hai khung phụ:** như P-B63, khung thừa thành tab con, không đóng, không hỏi. Bố cục xếp chồng nay cũng rơi về Hai cột khi thiếu **chiều cao** (`effectiveLayout` nhận cả hai chiều); đủ chỗ trở lại thì trở lại bố cục đã chọn.
- Kéo khe hàng không làm khung nào thấp hơn 240 px; mức 20 % cũ chỉ còn dùng khi cao hơn mức này.

## Miền hỗ trợ

- Trong miền: cửa sổ từ 1.024 px; Có khe và Liền khung; thu phóng 100–200 %; chuột và bàn phím.
- Ngoài miền: nhiều cửa sổ; nhớ lựa chọn cho lần sau; thứ tự thay khung do tác giả đặt.

## Tiến độ

- [x] Hàm đủ chỗ và bộ thử Node
- [x] Một cửa vào, hộp hỏi
- [x] Chiều cao, kéo khe, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, ở cả hai kiểu khung; đúng câu theo từng lý do.
- [x] Đang chọn Một khung với hai khung, mở bản thứ ba ở cửa sổ rộng: thành Một lớn hai chồng. Đang ở tab Timeline, mở khung phụ: tới tab có bản chính.
- [x] Hàm đủ chỗ: đúng ngưỡng bề ngang và chiều cao thì đủ, thiếu 1 px thì không, ở Có khe và Liền khung.
- [x] Cửa sổ rộng nhưng thấp: bỏ qua Một lớn hai chồng, chọn Ba cột khi đủ ngang; không thì hỏi.
- [x] «Mở ở tab mới»: khung viết giữ chữ đang gõ, Ctrl+Z, vị trí cuộn; quyền sửa không đổi.
- [x] «Thay»: khung phụ cũ đóng, khung chính và khung đang sửa còn nguyên. Khung phụ duy nhất đang giữ quyền sửa: nút mờ.
- [x] «Thôi» và Esc: không đổi tab, khung, bố cục; focus về chỗ gọi.
- [x] Mở lại bản đang mở ở tab khác: tới tab đó, không hộp nào.
- [x] Đang ba khung xếp chồng, hạ chiều cao: về Hai cột có tab con, không mất khung; nâng lại thì như cũ.
- [x] Kéo khe hàng bằng chuột và phím: dừng ở 240 px.
- [x] Ca của P-B63 đạt; chỉ được đổi kỳ vọng `stacked_rows_keep_one_fifth_of_divisible_height`, `row_grip_stops_at_one_fifth_for_mouse_and_keys` và lời gọi `effectiveLayout` (thêm chiều cao).
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #841, duyệt vòng 1 Đạt, CI xanh ở `69f2553`, gộp `a9b53bb` 25/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Nối hồ sơ Wiki, bản dịch, Kiểm tra vào `requestFrame` (phiếu nối); Doc thật ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) dùng lại hàm này, bên gộp sau lấy `main`).

## Bàn giao

- **Đã đọc:** 10/10. Đọc thêm `StudioTabs.svelte`, `tabs.ts`, `layout.ts`, `FrameArea.svelte` (phiếu sửa đúng các tệp này) và `ui/overlay/modal.ts` (thứ tự trả tiêu điểm khi hộp đóng).
- **Đã xong:** `requestFrame(doc)` ở `StudioTabs` là cửa vào chung, ô trống cũng gọi hàm này. Quyết định mở, đổi bố cục hay hỏi nằm ở hàm thuần `planFrame`; đủ chỗ ở `layoutFits`. Bố cục xếp chồng về Hai cột khi vùng khung quá thấp; khe hàng dừng ở 240 px.
- **Cho phiếu nối:** `doc` phải có trong `documents`. Gọi từ nút thì để mặc định, «Thôi» trả tiêu điểm về nút đó; chưa có nút gọi thật nên mới thử qua địa chỉ.
- **Kiểm:** 12 ca Node và 22 ca Playwright đỏ trên mã cũ, nay xanh. Hai ca 20 % của P-B63 đổi kỳ vọng nên đổi tên theo mức 240 px. Kết quả bộ đầy đủ: thân PR #841. Ảnh: `app/screenshots/P-B99/`.
- **Chỗ lệch bản sao:** A0 chưa vẽ hộp này. Khung tạm theo A1.2 `1798123671-83e7`; phần hình ở [nợ hình](../phat-trien/no-hinh/P-B99.md).
- **Còn mở:** Người kiểm xem hình trên Windows. P-B95 (#834) cũng sửa `tabs.ts`, bên gộp sau lấy `main`.
- **Tiêu hao:** 1 phiên; không đọc được % hạn mức.

**Câu hỏi cho chủ dự án:**

1. Tab có một khung mà bố cục đang chọn còn ô trống (ví dụ Ba cột): phiếu ghi đổi sang Hai cột. Tôi giữ bố cục đang chọn, vì đổi thì bấm ô trống ở Ba cột sẽ mất một cột và hỏng ca của P-B63. Có đúng ý không?
2. Bản mẫu có thêm Chương 10 để thử ca tab đủ ba khung, nên ô trống ở màn mẫu có thể hiện thêm «Mở Chương 10». Chấp nhận được không?

**Trả lời (chủ dự án 25/12 14:56).** Câu 1: giữ bố cục đang chọn khi còn ô trống. Câu 2: chấp nhận Chương 10 trong dữ liệu mẫu.

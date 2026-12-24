# P-B99 · Soạn thảo: chỉ mở hai khung phụ khi đủ chỗ, không đủ thì hỏi

- **Tạo lúc** 2026-12-24 23:50 (UTC+07:00)
- **Ảnh hưởng đến** mọi lối mở khung phụ: hồ sơ Wiki, bản dịch ([P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md)), Kiểm tra ([P-B98](P-B98-kiem-tra-trong-luc-viet.md)); [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md).
- **Bản sửa của** Không có. A1.2 #116 (thiết kế 24/12, PR #804). Chủ dự án chốt 24/12 23:42: mỗi khung xếp chồng cao ít nhất 240 px.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) đã gộp); **Mở khóa** phiếu nối các lối mở khung phụ (dự kiến)

## Mục lục đọc

**8 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B99`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 126–126 | 126–126 | 174 |
| 2 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 48–185 | 48–185 | 626 |
| 3 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 246–285 | 246–285 | 156 |
| 4 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 317–384 | 317–384 | 361 |
| 5 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 195–235 | 195–235 | 212 |
| 6 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 28–80 | 28–80 | 192 |
| 7 | `app/src/lib/features/studio-tabs/StudioSample.svelte` | dòng 1–49 | 1–49 | 211 |
| 8 | `app/src/lib/ui/overlay/Dialog.svelte` | dòng 1–60 | 1–60 | 323 |


## Mục tiêu

Cửa sổ 1.440 × 900, đang viết Chương 12 cạnh Chương 11. Mở thêm «Ghi chép về Bến Gió»: đủ chỗ, bố cục thành Một lớn hai chồng, ba khung cùng thấy. Ở cửa sổ 1.100 px, mở cùng bản đó: không khung nào bị ép hẹp; một hộp hỏi «Mở ở tab mới», «Thay khung phụ đang mở» hay «Thôi».

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/tests/studio-tabs.spec.js`, `docs/phat-trien/no-hinh/P-B99.md` (mới). Không chạm vỏ, `StudioPage.svelte`, `Dialog.svelte`.

## Thiết kế

A1.2 #116; A0 chưa vẽ hộp này. Dùng `Dialog` chung, ba nút, nút chính «Mở ở tab mới». Phần hình vào nợ hình.

## Hợp đồng

- **Một cửa vào:** `StudioTabs` có hàm `requestFrame(doc)` cho mọi lối mở khung phụ; ô trống trong bố cục cũng gọi hàm này. `StudioSample` nhận `?open=<docId>` trên địa chỉ để thử, không thêm nút trên màn.
- **Đủ chỗ** đo trên vùng khung (sau thanh điều hướng và cột công cụ), kể cả lề và khe của kiểu đang chọn: khung lớn nhất ≥ 560 px, khung khác ≥ 320 px, mỗi khung **xếp chồng** cao ≥ 240 px. Hàm thuần ở `layout.ts`, dùng chung hằng `LARGE_MIN`, `SMALL_MIN`, thêm `STACK_MIN = 240`.
- **Thứ tự khi mở một khung nữa:**
  1. Bản đó đang mở ở đâu thì tới đó, không hỏi.
  2. Chưa có khung phụ: mở như nay (Một khung thành Hai cột).
  3. Đã có một khung phụ: giữ bố cục đang chọn nếu nó có ba ô và đủ chỗ; không thì thử Một lớn hai chồng, rồi Ba cột. Có bố cục đủ chỗ thì đổi và mở.
  4. Không bố cục nào đủ chỗ, hoặc tab đã có ba khung: hỏi.
- **Hộp hỏi:** tiêu đề «Không đủ chỗ cho hai khung phụ», câu «Màn hình hiện tại chỉ đủ một khung phụ cạnh khung viết.»; tab đã đủ ba khung thì «Tab này đã có đủ ba khung.»
  - «Mở ở tab mới»: tab mới một khung, chỉ đọc, quyền sửa ở nguyên chỗ cũ.
  - «Thay khung phụ đang mở»: thay khung phụ mở gần nhất, **không** thay khung chính hay khung đang giữ quyền sửa; không có khung nào thay được thì nút mờ, có lý do.
  - «Thôi», Esc, ×: không đổi gì, focus về chỗ gọi.
- **Hộp đang mở mà cửa sổ rộng ra:** hộp giữ nguyên, bấm nút nào làm việc nấy; không tự mở.
- **Thu nhỏ khi đang có hai khung phụ:** như P-B63, khung thừa thành tab con, không đóng, không hỏi. Bố cục xếp chồng nay cũng rơi về Hai cột khi thiếu **chiều cao** (`effectiveLayout` nhận cả hai chiều); đủ chỗ trở lại thì trở lại bố cục đã chọn.
- Kéo khe hàng không làm khung nào thấp hơn 240 px; mức 20 % cũ chỉ còn dùng khi cao hơn mức này.

## Miền hỗ trợ

- Trong miền: cửa sổ từ 1.024 px; Có khe và Liền khung; thu phóng 100–200 %; chuột và bàn phím.
- Ngoài miền: nhiều cửa sổ; nhớ lựa chọn cho lần sau; thứ tự thay khung do tác giả đặt.

## Tiến độ

- [ ] Hàm đủ chỗ và bộ thử Node
- [ ] Một cửa vào, hộp hỏi
- [ ] Chiều cao, kéo khe, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, ở cả hai kiểu khung.
- [ ] Hàm đủ chỗ: đúng ngưỡng bề ngang và chiều cao thì đủ, thiếu 1 px thì không, ở Có khe và Liền khung.
- [ ] Cửa sổ rộng nhưng thấp: bỏ qua Một lớn hai chồng, chọn Ba cột khi đủ ngang; không thì hỏi.
- [ ] «Mở ở tab mới»: khung viết giữ chữ đang gõ, Ctrl+Z, vị trí cuộn; quyền sửa không đổi.
- [ ] «Thay»: khung phụ cũ đóng, khung chính và khung đang sửa còn nguyên. Khung phụ duy nhất đang giữ quyền sửa: nút mờ.
- [ ] «Thôi» và Esc: không đổi tab, khung, bố cục; focus về chỗ gọi.
- [ ] Mở lại bản đang mở ở tab khác: tới tab đó, không hộp nào.
- [ ] Đang ba khung xếp chồng, hạ chiều cao: về Hai cột có tab con, không mất khung; nâng lại thì như cũ.
- [ ] Kéo khe hàng bằng chuột và phím: dừng ở 240 px.
- [ ] Ca của P-B63 đạt; ca nào đổi kỳ vọng vì mức 240 px thì nêu từng ca ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Nối hồ sơ Wiki, bản dịch, Kiểm tra vào `requestFrame` (phiếu nối); Doc thật ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) dùng lại hàm này, bên gộp sau lấy `main`).

## Bàn giao

# Đối chiếu giao diện · Ghi ý nhanh, Duyệt nhanh (mẫu) · 30/12/2026 07:10 (UTC+07:00)

- **Main** 5e33d7e9459863ad6deab7a20ca2eb933bce4ed2
- **Chuẩn dùng** theo bản sao: A26 mục 1 (Duyệt nhanh, hộp Gắn nơi dùng), mục 2 (ô ghi ý, Ý tưởng cạnh bản văn), 4, 7; A1.1 mục 6. M03b là bảng nguồn cũ, thua A26, nên không lấy thanh tiến độ, thẻ 720 px và dòng «Thẻ trước» của nó làm chuẩn. Canvas gốc đang ở `1798562687-fc68`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, ba màn mẫu `#/p/idea-triage`, `#/p/idea-quick`, `#/p/idea-panel`, và bảng Ý tưởng trong cột của `#/p/tool-rail`.
  - Ảnh ở 1440 × 900 và 1100 × 900, Sáng và Tối; giả lập Tương phản cao; đo viền ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Tình huống: bình thường, lần đầu, chỉ đọc, kho bận, kho khóa, Ý tưởng tắt, hoàn tác bị từ chối (ý đã đổi, ý đã mất).
  - Duyệt hết 12 thẻ bằng phím, hoàn tác, dừng ở thẻ 5 rồi Tiếp tục, hộp chọn phạm vi; ô ghi ý ở giữa bài và ở dòng cuối cửa sổ cao 560 px; menu «Thêm công cụ», ⋯ của ý, hộp Gắn nơi dùng. Tab, Shift+Tab, Enter, Esc, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; gõ Telex thật; cửa sổ lớn của bảng Ý tưởng. Màn mẫu không dựng «đang tải», «nhiều mục», «không khớp lọc»: ba tình huống đó hiện y như bình thường.
- **Tóm tắt** Lệch đáng sửa nhất: đang ở ô ghi ý mà bấm Tab thì con trỏ mất, ô kẹt trên bài và Esc không đóng được. 🔴 0 · 🟠 2 · 🟡 5.

## Sai lệch

«A26», «A1.1» là bản chữ ở `docs/thiet-ke/van-ban/`; «A26 HTML» là `docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`. Tệp app nằm ở `app/src/lib/features/idea-capture/` nếu không ghi khác. Mỗi mục đều thấy ở ít nhất hai lần mở màn. Các màn này mới chạy trên dữ liệu mẫu: P-E29 (`san_sang`) và P-E61 (đang tạm giữ) sẽ nối, nên sửa luôn trong hai phiếu đó.

### HD-140 · 🟠 · Bấm Tab trong ô ghi ý: con trỏ mất, ô kẹt lại, Esc không đóng

- **Thiết kế** A26 dòng 273: «Enter lưu, Esc bỏ». P-B69 chốt thêm: bấm ra ngoài ô thì ô đóng và giữ chữ.
- **App** Gõ «dở» rồi Tab: focus về `body`, ô vẫn nổi trên bài. Gõ tiếp «abc» thì chữ không vào ô, cũng không vào bài. Bấm Esc, ô vẫn mở. Tab lần nữa thì focus sang «Thư viện» ở thanh điều hướng, ô vẫn mở. Shift+Tab thì đúng: ô đóng, con trỏ về vùng viết.
- **Nguyên nhân** `IdeaQuickSample.svelte:104–109` chỉ đóng khi biết focus đi đâu. Ô là phần tử nhận focus cuối trang, nên Tab đưa focus ra ngoài và `relatedTarget` rỗng. Esc chỉ được nghe ở chính ô nhập (`QuickIdea.svelte`).
- **Cách thấy lại** `#/p/idea-quick`, bấm vào bài, Ctrl+Shift+I, gõ vài chữ, Tab, Esc.
- **Đề xuất** Tab trong ô thì đóng, giữ chữ và trả con trỏ về vùng viết, như Shift+Tab. Thêm một ca vào Nghiệm thu của P-E29, vì P-E29 lấy tệp này làm khuôn.
- **Phiếu đã dựng** P-B69.

### HD-141 · 🟠 · Kho bận: chấm thẻ không có phản ứng gì, và P-E61 chưa nói lỗi ghi hiện ở đâu

- **Thiết kế** A1.1 dòng 170: «Kho đang bận. Thử lại sau giây lát.» và Thử lại **tại chỗ**, «Chưa có gì bị đổi».
- **App** `?state=busy`: Giữ, Để sau, Lưu trữ trông như bấm được. Bấm G hoặc A, hoặc bấm chuột vào Giữ: thẻ đứng yên, nội dung màn không đổi một ký tự, không có thông báo. Dải «Kho đang bận» đã đứng sẵn ở trên từ trước nên không cho biết lần bấm vừa rồi không được ghi. Hàm chấm (`sample.ts:332`) không trả kết quả, và `IdeaTriage.svelte:60–65` không có chỗ nhận lỗi.
- **Phiếu** P-E61 ghi «các hàm ghi đổi sang trả kết quả sau, nút khóa khi đang chờ» nhưng không nêu khi ghi lỗi thì thẻ, câu báo và phím ra sao. HD-130 là cùng loại lỗi ở trang Ý tưởng.
- **Đề xuất** Thêm vào P-E61: chấm lỗi thì thẻ ở nguyên, câu báo và «Thử lại» hiện ngay ở thẻ (dùng lại khối của câu từ chối hoàn tác), focus ở lại thẻ, Thử lại dùng cùng `op_id`.
- **Phiếu đã dựng** P-B69.

### HD-142 · 🟡 · «Gắn vào Chương…» luôn mở ra một hộp không gắn được

- **Thiết kế** A26 không có lệnh này trong bảng cạnh bản văn; P-B69 thêm, với đích chọn sẵn là Chương đang mở.
- **App** Bảng mặc định lọc «Gắn với bản thảo này», nên ý nào hiện ra cũng đã gắn với Chương đang mở. Thử cả bốn ý: hộp mở với Chương 12 chọn sẵn, ghi «Ý đã gắn với đích này.», nút «Gắn» mờ. Nguyên nhân: `IdeaPanel.svelte:107` luôn chọn Chương đang mở.
- **Sau P-E29** Còn gặp nhiều hơn, vì ý ghi mới cũng được gắn sẵn. Hộp thật (`features/ideas/AttachDialog.svelte`) cũng bỏ qua đích đã gắn, nên nút «Gắn» vẫn mờ.
- **Đề xuất** Ý đã gắn với Chương đang mở thì mở hộp mà không chọn sẵn đích, và gọi lệnh là «Gắn nơi dùng…» như trang Ý tưởng. Chưa gắn thì giữ như nay.
- **Phiếu đã dựng** P-B69; sửa ở P-E29.

### HD-143 · 🟡 · Viền nút chấm và khung «Chưa có ý» nhạt

- **Thiết kế** A26 HTML dòng 49 và 379: `.btn` và `.emp2` viền `--ctl`. A1.1 dòng 8: viền điều khiển từ 3 : 1.
- **App** Bốn nút chấm dùng `--color-line` (`TriageAction.svelte:43`):

| | Sáng | Ngà | Đồng cỏ | Giấy ấm | Tối |
|---|---|---|---|---|---|
| Viền nút so với nền nút | 1,35 | 1,28 | 1,32 | 1,34 | 1,62 |
| Viền nút so với nền trang | 1,24 | 1,24 | 1,22 | 1,22 | 1,87 |

  Khung «Chưa có ý gắn với Chương này.» (`IdeaPanel.svelte:319`) đạt 1,35 ở Sáng, 1,62 ở Tối. Các nút dùng `Button` ngay cạnh đã đúng (3,86 và 4,83).
- **Lý do sót** P-E55 đã đổi `Button`, `MenuButton`, `Dropdown`; nút riêng này không nằm trong phạm vi của phiếu.
- **Đề xuất** Đổi hai chỗ sang `--color-control-line`, lúc nút mờ thì giữ màu cũ. Gộp vào P-E61 (nút) và P-E29 (khung).
- **Phiếu đã dựng** P-B69.

### HD-144 · 🟡 · Bấm «Thử lại» xong con trỏ về `body`

- **Thiết kế** Cùng luật đã nhận ở HD-64, HD-75, HD-135: nút biến mất thì focus về chỗ làm việc tiếp.
- **App** Duyệt nhanh và bảng Ý tưởng đều mất focus sau «Thử lại» (`IdeaTriageSample.svelte:90`, `IdeaPanelSample.svelte:33`). Ở Duyệt nhanh, phím G bấm ngay sau đó không ăn. Ô ghi ý ở con trỏ thì đúng: focus về ô.
- **Đề xuất** Duyệt nhanh về thẻ, bảng về ô ghi ý. Thêm vào P-E61 và P-E29.
- **Phiếu đã dựng** P-B69.

### HD-145 · 🟡 · Đường dẫn không nêu Truyện đang duyệt

- **Thiết kế** A26 HTML dòng 533: «Mùa gió chướng › Ý tưởng › Duyệt nhanh».
- **App** Luôn là «Thư viện › Ý tưởng › Duyệt nhanh» (`vi.json:51`, `IdeaTriageSample.svelte:79`), kể cả khi duyệt ý của «Mùa gió chướng». Tên Truyện chỉ có ở dòng nhỏ bên dưới.
- **Đề xuất** Duyệt ý của Truyện thì ghi tên Truyện, của Thư viện thì giữ như nay. Làm ở P-E61, khớp với tab Ý tưởng ở trang Truyện của P-F41.
- **Phiếu đã dựng** P-B69.

### HD-146 · 🟡 · Ghi ý ở con trỏ xong, app thật sẽ không có dấu hiệu nào là đã lưu

- **Thiết kế** A26 dòng 273 và 454: ô đóng, «Ý tưởng 14 → 15» ở thanh trạng thái.
- **App** Màn mẫu làm đúng (17 → 18) nhờ có chân trang riêng. Thanh trạng thái thật không có số Ý tưởng: P-E26 bỏ mục này vì chưa có nguồn số liệu, và P-B76 để tắt sẵn. P-E29 không nói sau khi lưu thì báo bằng gì, nên lưu xong chỉ thấy ô biến mất, giống hệt lúc bấm Esc.
- **Đề xuất** P-E29 hiện thông báo ngắn như bảng Ý tưởng đang làm: «Đã ghi ý vào Mùa gió chướng.» kèm «Xem ý vừa ghi», không lấy focus khỏi bài. Nên ghi lại vào A26, vì số ở thanh trạng thái tắt sẵn.
- **Phiếu đã dựng** P-B69.

## Đã khớp

- **Duyệt nhanh, thẻ và hàng nút:** đủ phần tử, đúng thứ tự và chữ của A26; thẻ rộng 619 px (thiết kế 620), bo 14 px, viền focus 2 px cách 2 px; dòng «Mùa gió chướng · thứ tự lúc bắt đầu · 1 / 12» đúng chữ.
- **Phím:** G, S, →, A, Ctrl+Z đúng, kể cả Ctrl+Z ở màn hết lượt; hoàn tác trả đúng thẻ; phím chỉ nhận khi focus ở thẻ, như A26 và P-B69.
- **Lượt dở:** dừng ở thẻ 5, có «Đã lưu vị trí duyệt.», mở lại hỏi Tiếp tục hay Bắt đầu lại, Enter vào đúng thẻ 5.
- **Hoàn tác bị từ chối:** hai câu và hai nút đúng Quyết định TL 23/12.
- **Ô ghi ý:** rộng 322 px (thiết kế 320), ô nhập cao 32 px viền màu nhấn, «Enter lưu · Esc bỏ», «Nhập ít nhất một chữ.» ngay tại ô; không che dòng đang gõ, lật lên ở dòng cuối. Lưu xong gõ tiếp thì chữ vào đúng chỗ cũ; bấm ra ngoài giữ chữ, Esc bỏ chữ.
- **Bảng Ý tưởng:** bốn phạm vi đúng chữ và thứ tự; đứng vừa cột 280 px; «Mở trong Thư viện» ở đáy cột, sát phải; đóng hộp hay menu thì focus về ⋯ của ý.
- **Tình huống:** lần đầu, chỉ đọc, tắt đúng câu; chỉ đọc thì mọi nút ghi mờ, vẫn xem được thẻ. Chữ phụ đạt từ 5,02 : 1 ở cả năm chủ đề.
- **1.100 px và Tương phản cao:** không cuộn ngang; thẻ, nút, ô ghi ý còn viền rõ.
- **Nợ hình của P-B69** (`Lilikan-No-hinh.md` dòng 42, «chưa duyệt»): thẻ, màn hết lượt, khung chọn phạm vi, lượt dở, ô ghi ý, bảng, hộp Gắn nơi dùng nay đã xem trên Chromium, khớp trừ các mục ở trên.

**Không ghi là lệch:** tên ý 15 px, chữ gợi ý «Ghi một dòng», menu «Thêm công cụ» chỉ có một lệnh, nút Hoàn tác ở màn hết lượt (P-B69 đã ghi Chỗ lệch); «Mở ý đầy đủ» chưa mở gì (P-E61 nhận); Bỏ qua mờ ở kho chỉ đọc (TL 24/12); tiêu đề 40 px (cỡ chung của mọi trang); nền hồng của dải báo (HD-127, P-F42); câu gợi ý và danh sách đích của hộp Gắn mẫu (P-E29 thay bằng hộp thật).

## Mục cũ của màn này

Lần soát đầu, không có mục cũ. TL đã trả lời báo cáo 6:10: HD-130 đến HD-138 vào P-F45, HD-139 để sau bản đầu; đã chép vào sổ.

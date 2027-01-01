# Đối chiếu giao diện · Bộ công cụ (lượt hai) · 01/01/2027 17:08 (UTC+07:00)

- **Main** 514df1d85acb80610dff74a8335552f5cb17af71
- **Chuẩn dùng** theo bản sao: A22 mục 1, 4, 6, 7 (HTML và bản chữ), A10, A1.1 mục 6. T2 không đọc lại: lượt trước đã ghi là bảng về thanh soạn thảo. Canvas gốc (bản `1798789218-99a6`) không đọc được nội dung ở phiên này: máy chủ đòi công cụ `read_shared_artifact`, phiên không có.
- **Vì sao soát lại** từ lượt 30/12 22:10, P-F78 Phần 1 đổi đầu trang, lúc đang tải và lúc lỗi của màn này (#1716); Bảng lệnh có thêm lối mở Bộ công cụ.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Màn thật `#/p/toolset?story=…` ở phạm vi Truyện, Quyển; «Mặc định cho Truyện mới» mở từ ⋯ của Thư viện; `&focus=m04_tl`. Mở từ trang Truyện và từ Bảng lệnh ở Soạn thảo.
  - Hộp xem trước: bật Mệnh đề, tắt Wiki ở Truyện và ở Quyển, đổi mức Ý tưởng, đổi cách viết, thêm gói Tiên hiệp; xem trước lỗi, áp lỗi, cấu hình đã đổi. Áp rồi Hoàn tác. Danh sách Gói.
  - Đang tải và đọc lỗi, ở lượt đọc Truyện, lượt đọc cấu hình và lượt đọc khi đổi phạm vi; Truyện đã mất; kho chỉ đọc.
  - Cỡ 1440 × 900 và 1100 × 900, thêm 840 px ở phạm vi Quyển. Năm chủ đề (Sáng, Tối, Ngà, Đồng cỏ, Giấy ấm) và Tương phản cao giả lập (`forced-colors`) ở 1100 px, chỉ ở trạng thái thường.
  - Bàn phím: Tab qua danh sách, mũi tên ở nút mức, Space, Enter, Esc, chỗ focus về.
- **Cách dựng tình huống** lỗi, lượt đọc bị giữ và «cấu hình đã đổi» dùng móc lỗi của bộ lệnh mẫu, không phải lõi thật.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; kho thật; Telex ở ô lọc gói; Truyện từ hai Quyển trở lên; màn mẫu `#/p/toolset-sample`; lối mở từ Hành trình viết khi tính năng tắt.
- **Tóm tắt** Lệch đáng sửa nhất: đổi sang Quyển lúc máy chậm thì màn vẫn hiện công tắc của Truyện, không có dấu đang tải. 🔴 0 · 🟠 1 · 🟡 2. Trong bảy mục cũ: một đã sửa, sáu còn chờ phiếu (một mục đã sửa một nửa).

## Sai lệch

Mục nào cũng thấy ở ít nhất hai lần mở app riêng. Tệp app nằm ở `app/src/lib/features/toolset/`, trừ khi ghi khác.

### HD-479 · 🟠 · Đổi phạm vi: lúc chờ và lúc lỗi, màn vẫn nói về phạm vi cũ

- **Thiết kế** A1.1 bản chữ dòng 167: đang tải thì hiện hàng chờ, giữ tiêu đề và thanh công cụ, có `aria-busy`. A22 HTML dòng 563: dòng dưới tiêu đề nói về đúng phạm vi đang chọn.
- **App** Quyển đã tắt riêng Wiki, Truyện đang bật. Từ Truyện bấm sang Quyển, giữ lượt đọc 3 giây:
  - Nút đoạn đã sáng ở Quyển, nhưng danh sách vẫn là của Truyện: Wiki **bật**, «4 / 10 đang bật», không nhãn «Khác Truyện». Đọc xong mới thành tắt.
  - Không có «Đang tải…», không có `aria-busy`. Dấu duy nhất là công tắc mờ 50%, giống hệt kho chỉ đọc.
  - Dòng dưới tiêu đề vẫn là «Truyện Mùa gió chướng · Theo mặc định lúc tạo Truyện».
  - Lượt đọc đó lỗi `db.busy`: danh sách nhường chỗ cho thẻ lỗi, nhưng tiêu đề và dòng dưới vẫn của phạm vi cũ. Chọn «Mặc định cho Truyện mới» thì tiêu đề vẫn là «Bộ công cụ», kèm cách viết của Truyện.
- **Vì sao** (đọc mã) `loading` chỉ đúng ở lần đọc đầu (`ToolsetPage.svelte`, `tools === null`); tiêu đề và dòng dưới tính theo `shownScope`, không theo `scope`.
- **Cách thấy lại** Ở Quyển tắt Wiki, Áp, về Truyện. Giữ hoặc đặt lỗi cho các lượt `cfgToolsGet` kế tiếp rồi bấm sang Quyển.
- **Đề xuất** Khi `scope` khác `shownScope`: tiêu đề theo phạm vi mới, dòng dưới để trống, chỗ danh sách hiện «Đang tải…» (trễ 200 ms như P-E79) và có `aria-busy`. Nên vào P-F62 hàng 14: hàng đó mới nói đầu trang, chưa nói danh sách và chưa kể ca đổi phạm vi. Cùng loại HD-08.
- **Phiếu đã dựng** P-B84, P-E04, P-F78.

### HD-480 · 🟡 · Mở từ Soạn thảo: nút về ghi tên Truyện nhưng đưa về Chương

- **Thiết kế** A22 HTML dòng 575: nút về mang tên nơi đã mở: từ trang Truyện là «Mùa gió chướng», từ cột Timeline là «Cột Timeline», từ Soạn thảo là tên Chương («Chương 12»).
- **App** Ở Chương «Cầu Bến Gió», mở Bảng lệnh, chọn «Mở Bộ công cụ của Truyện này»: nút về ghi «Mùa gió chướng». Bấm thì về đúng Chương đó ở Soạn thảo. Chỗ về đúng, nhãn sai: `StoryToolset.svelte` chỉ biết Truyện, Thư viện và cột Timeline.
- **Cách thấy lại** Mở một Chương, Ctrl+Shift+P, gõ «cong cu», Enter, đọc nút đầu trang rồi bấm.
- **Đề xuất** Nhãn lấy theo nơi sẽ về, hoặc dùng «Quay lại» đã có sẵn khi không biết nơi mở. Nên vào P-F62 hàng 10: hàng đó thêm nút ở cột công cụ nên sẽ gặp cùng lỗi, và mới nói chỗ về, chưa nói nhãn.
- **Phiếu đã dựng** P-E04.

### HD-481 · 🟡 · Áp gặp «Cấu hình đã thay đổi»: focus rơi ra `body`

- **Thiết kế** A1.1 dòng 174, A22 bảng «Tình huống của màn này»: có dải báo, «Tải lại», nút Áp mờ tới khi xem lại. App đủ cả ba. Bản sao không vẽ chỗ focus của ca này; A22 mục 7 chỉ nói Esc về điều khiển gốc.
- **App** Nút «Áp thay đổi» mờ đi ngay lúc đang giữ focus nên focus về `body`, dù hộp còn mở. Từ đó phải Tab ba lần mới tới «Tải lại». Bấm bằng chuột hay Enter đều vậy. Áp gặp lỗi khác (`db.busy`) thì focus vẫn ở nút Áp.
- **Cách thấy lại** Bấm công tắc Wiki, đặt lỗi `conflict.stale` cho lượt `cfgToolsChange` kế tiếp, bấm Áp, rồi Tab.
- **Đề xuất** Dải báo hiện thì đưa focus vào «Tải lại». Nên vào P-F62.
- **Phiếu đã dựng** P-B84, P-E04.

## Đã khớp

- **Danh sách:** mười công cụ đúng thứ tự, biểu tượng, tên, câu mô tả; số đang bật đúng ở từng phạm vi.
- **Đang tải, đọc lỗi lần đầu:** nút về và tiêu đề đứng yên (tiêu đề luôn ở y 145), «Đang tải…» đúng chỗ danh sách, «Thử lại» xong focus về tiêu đề. Truyện đã mất vẫn có nút «Quay lại».
- **Xem trước:** mọi thay đổi đã thử đều mở hộp; tắt Wiki nêu Quan hệ tắt theo và dòng Giữ; Esc về đúng điều khiển; xem trước lỗi có «Thử lại»; áp lỗi thì hộp còn, áp lại được.
- **Áp, hoàn tác:** focus về đúng công tắc hoặc ô đã bấm.
- **Lối gắn cảnh:** dải nhắc, hàng Timeline được đánh dấu và nhận focus.
- **Lối ở Thư viện:** «Bộ công cụ cho Truyện mới» nay nằm trong ⋯, đúng như P-E73.
- **Bố cục:** không cuộn ngang ở 1440, 1100, 840 px; tiêu đề 30 px, nút về cao 28 px, ô biểu tượng 30 px như A22.
- **Nợ hình đã xem:** P-F78, phần Bộ công cụ: khớp ở lần đọc đầu; ca đổi phạm vi lệch (HD-479). Năm chủ đề ở 1100 px, trạng thái thường: khớp.

**Thấy nhưng không ghi thành mục:**

- Tương phản cao: công tắc bật và tắt vẫn giống hệt nhau. Đã có HD-125, P-F42 nhận.
- Gói Tiên hiệp bật ba công cụ ở «Nâng cao» mà xem trước không nói thêm gì: P-F62 hàng 1, 2, 3.
- Bảng lệnh mở Bộ công cụ ở phạm vi Truyện, A22 vẽ ở Quyển đang viết: P-F62 hàng 10 đã chọn Truyện đang viết.

## Mục cũ của màn này

| Mục | Nay | Ghi chú |
|---|---|---|
| HD-266 | còn một nửa, chờ P-F62 hàng 14 | đang tải đã hết câu «Theo mặc định lúc tạo Truyện»; đọc cấu hình lỗi vẫn còn câu đó, và chưa có «Chưa có gì bị đổi.» |
| HD-267 | còn, chờ P-F62 hàng 13 | về trang Truyện: focus ở khung trang, phải Tab 5 lần; về Thư viện: cũng ở khung trang; Esc đứng yên |
| HD-268 | còn, chờ P-F33 hàng 11 | tiêu đề vẫn «Lilikan» |
| HD-269 | còn, chờ P-F62 hàng 15 | «1 mục đổi riêng», hai nhãn «Khác Truyện» |
| HD-270 | còn, chờ P-F42 | viền ô Gói khi khóa vẫn `rgb(119,133,125)`, ô Cách viết `rgba(32,48,42,.16)` |
| HD-271 | đã sửa (P-F78, #1716) | khung còn ở cả hai lượt đọc; focus về tiêu đề |
| HD-272 | còn, chờ P-F62 hàng 16 | một Quyển thì nút đoạn vẫn không có chữ «Phạm vi» |

# Đối chiếu giao diện · Cần xử lý · 02/01/2027 08:08 (UTC+07:00) · lượt ba

- **Main** 52a5903638413ce482c9b75818d0213bcefc09ca
- **Chuẩn dùng** theo bản sao: A26 mục 1, 4, 6, 7; A1.1 mục 6 «Tình huống chung». A26 và A20 trong repo không đổi từ lượt trước. Không đọc được nội dung canvas gốc ở phiên này (công cụ đòi người dùng cho phép); canvas ở bản `1798811808-2416`, mới hơn bản sao.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu. Lượt này xem phần mã đã đổi: lúc đang tải và lúc đọc lỗi (P-F78), loại việc mới của quan hệ (P-G13).
  - 1.440 × 900 Sáng và 1.100 × 900 Tối: 12 và 24 việc đủ loại, đang tải, đọc lỗi. Ở 1.440 px: kho chỉ đọc, hết việc, tắt công cụ Quan hệ, đọc lỗi khi Tương phản cao (giả lập `forced-colors`).
  - Bộ lọc đã chọn từ trước rồi đổi tab, quay lại lúc đang tải và lúc đọc lỗi; đổi bộ lọc trong lúc lỗi; «Bỏ lọc» trong lúc tải; «Thử lại»; ghi xong thì đọc lại lỗi; ghi lỗi ở việc thứ 20 trong 24.
  - Tab, Enter, Esc, mũi tên ở menu ⋯; Hoàn tác; hai ô lọc. Tương phản chữ ở năm chủ đề, lúc lỗi và lúc đủ việc.
  - Màn mẫu: Đang tải, Kho đang bận, Kho chỉ đọc ở 1.100 px Tối.
  - Danh sách việc, công cụ bật tắt và lỗi là dữ liệu đặt vào lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật (hình của việc quan hệ dựng từ `payload` mà lõi ghi, đọc ở mã); gõ Telex thật; 840 px; hộp Gắn lại và lối vào từ thanh trạng thái (mã của phần này không đổi từ lượt trước).
- **Tóm tắt** Lệch đáng sửa nhất: dời Chương làm hở nhiều quan hệ của một hồ sơ thì Cần xử lý có nhiều dòng giống hệt nhau, chưa phiếu nào nói phải nêu quan hệ nào. 🔴 0 · 🟠 1 · 🟡 1.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/review-queue/` nếu không ghi khác. «A26» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`.

### HD-541 · 🟠 · Việc của quan hệ không nói là quan hệ nào: nhiều dòng giống hệt nhau

- **Thiết kế** A26 dòng 275: việc của Wiki × Timeline ghi đúng chuyện, «Mốc ông Sáu rời bến không khớp», kèm nút «Xem mâu thuẫn». Mục tiêu của P-G13: «Dời Chương 9 làm mất khoảng Ông Sáu đang giữ Lá thư».
- **App** Mọi việc loại này đều ghi «Dời mốc ảnh hưởng đến quan hệ», dòng phụ là tên hồ sơ («Lá thư», «Hạnh»), nhãn «Chờ rà soát», không nút mở (`kinds.ts:6`, `vi.json:38`). Hai quan hệ của Lá thư, một bị hở, một trùng người giữ, ra hai dòng như nhau từng chữ; tên đọc cho trình đọc màn hình của hai nút ⋯ cũng trùng.
- **Hại** Hạnh có «đang ở», «sở hữu», «là bạn» cùng bị động tới thì có ba dòng «Hạnh». Tác giả không biết phải sửa quan hệ nào, cũng không biết dòng nào vừa đánh dấu xong.
- **Cách thấy lại** Đặt ba việc `rel_shift_impact` vào lệnh mẫu, hai việc cùng đích. Đã xem hai lần: 1.440 px Sáng, 1.100 px Tối.
- **Phiếu** P-F67 (sẵn sàng) lo câu lý do và nút «Mở hồ sơ», nhưng viết trước khi P-G13 gộp nên chưa kể loại này. P-G77 ca 9 (đang chờ) thêm Chương và lý do. Chưa phiếu nào nêu **tên loại quan hệ và đầu kia**. Việc của dữ kiện không vướng, vì lõi đã trả tên thuộc tính ở `record_label`.
- **Đề xuất**
  - P-G77 ca 9: `record_label` của việc quan hệ là tên loại kèm đầu kia, ví dụ «Ông Sáu đang giữ».
  - P-F67: thêm một ca, dòng đầu là «Lá thư · Ông Sáu đang giữ: từ Chương 10 đến 13 không ai giữ». Đổi chữ «Dời mốc» thành «Dời Chương» khi lượt dời là của Chương, vì tác giả không dời mốc nào.
- **Phiếu đã dựng** P-G13 (lõi, câu dịch); màn P-E10, P-F78.

### HD-542 · 🟡 · Đang lọc theo nguồn mà ô lọc ghi «Nguồn: Chưa chọn» lúc tải và lúc đọc lỗi

- **Thiết kế** A1.1 dòng 167: đang tải thì giữ thanh công cụ. P-F78 ca 4: giữ ô lọc.
- **App**
  - Chọn «Wiki × Timeline», sang tab Quyển và Chương rồi quay lại: ô ghi «Chưa chọn» tới khi đọc xong. Nút rộng 156 px rồi thành 184 px, nên ô «Tình trạng» nhảy từ x 360 sang 388, «Bỏ lọc» từ 538 sang 565. Lệnh trả sau 60 ms vẫn thấy.
  - Đọc lỗi thì «Chưa chọn» đứng yên đó, cạnh nút «Bỏ lọc»; mở ô ra chỉ có «Mọi nguồn». «Thử lại» thành công thì về «Wiki × Timeline» với 5 việc.
- **Hại** Tác giả tưởng bộ lọc đã mất, chọn lại thì không có nguồn cũ để chọn. Trước P-F78 ô lọc ẩn lúc này nên không lộ.
- **Vì sao** Danh sách nguồn lấy từ kết quả đọc (`LiveQueue.svelte:54`), còn nguồn đã nhớ được lấy lại ngay khi mở (`LiveQueue.svelte:64`). Ô không thấy giá trị trong danh sách thì ghi «Chưa chọn».
- **Cách thấy lại** Như trên, giữ hoặc cho lỗi lệnh `libReviewList` trước khi quay lại tab. Đã xem hai lần: 1.440 px Sáng, 1.100 px Tối, mỗi cỡ cả lúc tải và lúc lỗi.
- **Đề xuất** Khi chưa có kết quả đọc, thêm nguồn đang chọn vào danh sách. Nên vào P-F67 cạnh ca 8, 22, vì phiếu đó sửa chính chỗ này.
- **Phiếu đã dựng** P-F78.

## Đã khớp

- **Đang tải (P-F78 ca 4)** Hai ô lọc đứng sẵn ở y 518, mờ; số việc ẩn; vùng danh sách có `aria-busy`. Đọc xong ô lọc vẫn ở y 518, chiều cao không đổi.
- **Đọc lỗi** Dải lỗi và «Thử lại» nằm dưới ô lọc, có «Danh sách chưa đọc xong; chưa có gì bị đổi.» như A26. Đổi Nguồn bằng bàn phím lúc lỗi thì focus ở lại ô lọc.
- **Ghi xong rồi đọc lại lỗi** Dải chỉ ghi «Kho đang bận», không nói «chưa có gì bị đổi»; Hoàn tác vẫn còn.
- **Bỏ lọc lúc đang tải** Bấm được và ra đúng 12 việc, kết quả cũ tới sau không đè lên.
- **Tắt công cụ Quan hệ** Ba việc quan hệ ẩn, dải ghi «3 việc đang ẩn»; các việc khác còn nguyên.
- **Menu ⋯** Enter mở, Esc về đúng nút; lệnh xong thì focus sang việc kế; Hoàn tác đưa hàng về chỗ cũ và focus về hàng đó.
- **Tương phản** Lúc lỗi từ 5,20 : 1 trở lên ở năm chủ đề. Lúc đủ việc như lượt trước: thấp nhất là nhãn tình trạng, 4,45 : 1 ở Giấy ấm, cột này sẽ bỏ theo A26.
- **Nợ hình đã xem trên Chromium** P-F78, phần Cần xử lý: khung lúc tải và lúc lỗi khớp, trừ HD-542. Chưa xem trên WebView2. P-E10 như lượt trước.

## Không ghi là lệch

- Lúc tải chỉ có vòng chờ, không có 3 đến 5 hàng chờ hay tiêu đề cột như A1.1: P-F78 chốt không sửa `LoadingState`, và tiêu đề cột sẽ bỏ ở P-F67.
- «Thử lại», «Bỏ lọc» đưa focus về tiêu đề ẩn 1 × 1 px: đã chốt ở P-F18, như lượt trước.
- Bỏ qua hay đánh dấu xong bằng bàn phím thì trình duyệt ghi `state_unsafe_mutation` ở `ui/overlay/icon-tip.svelte.ts:23`. Cùng lỗi với HD-528, P-F54 ca 20c sẽ sửa cho mọi nút. Ở màn này không thấy nhãn kẹt, lệnh vẫn chạy đúng. Nên thêm màn này vào ca thử của P-F54.
- Bảng có nút ở mỗi hàng, phân trang, câu lý do, nút mở hồ sơ: P-F67.

## Mục cũ của màn này

- **HD-241** còn. Ghi lỗi ở việc thứ 20 trong 24: dải lỗi ở y −513, focus sang việc kế. Chờ P-F67 ca 10, 11.
- **HD-242** TL đã chọn: tìm và nhóm vào P-F67; phần còn lại để ngoài.
- **HD-243** còn: dải không nêu tên công cụ, không có nút. Chờ P-F67 ca 12.
- **HD-244** đã sửa (P-F78): ô lọc còn lúc tải và lúc lỗi, có `aria-busy`, số cũ không hiện.
- **HD-245** còn: nút vẫn là «Về Thư viện». Chờ P-F67 ca 13.
- **HD-246** còn: thông báo vẫn là «Đã đóng việc.», «Đã bỏ qua việc.» Chờ P-F67 ca 14.
- **HD-429** còn theo mã: `LiveQueue.svelte:64` vẫn lấy lại bộ lọc đã nhớ dù vào từ đâu. Lượt này không bấm lại từ thanh trạng thái. Chờ P-F67 ca 22.
- **HD-430** còn: «Hai hồ sơ có thể trùng nhau» vẫn ghi «Kiểm tra». Chờ P-F67 ca 23.

# Đối chiếu giao diện · Kiểm tra trong lúc viết, lượt hai · 01/01/2027 08:10 (UTC+07:00)

- **Main** 2d5e3243e856afa1fedaceaa714cb9dd946bd2fe
- **Chuẩn dùng** theo bản sao: A0 (`.ck`, `ckBody`, `ckSecs`), A24 mục 3 (cửa sổ lớn), A1.1 mục 6, A1.2 #115 và #118. Các bảng này không đổi từ lượt trước. Không thử mở canvas gốc ở lượt này.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium có sẵn của máy. Trọng tâm là **cột thật** trong Soạn thảo (P-E27, nay đã ở `main`), lượt trước chưa chạy được.
  - Chương 18 đến 20 đoạn có ba hồ sơ Wiki; Chương chưa có chữ; bản nháp; hai khung ở 1.900 px.
  - 1.440 px Sáng và Tối, 1.100 px Sáng, Tương phản cao giả lập; cột 240, 280 và 420 px.
  - Cửa sổ lớn, «Sắp xếp và ẩn», hộp hỏi phạm vi, «Đã bỏ qua», mở hồ sơ.
  - Đang tải; đọc điều đã bỏ qua lỗi; đọc tên Wiki lỗi; «Bỏ qua» lỗi; ghi cách sắp xếp lỗi; kho chỉ đọc.
  - Phím: Tab hết cột, Enter, Esc, chỗ focus về.
  - Màn mẫu `#/p/writing-checks-page`: 1.440 px Sáng, 1.100 px Tối.
- **Chạy thêm** nhánh của #1724 (P-F79, còn nháp, commit `c901dd402`) cho bốn mục mới dưới đây: cả bốn vẫn còn ở đó.
- **Chưa xem** Windows/WebView2; gõ Telex thật; nội dung trang hồ sơ sau khi bấm «Mở» (hồ sơ do tôi dựng thẳng vào kho mẫu, trang báo không tìm thấy; không kết luận gì từ đó); lỗi đọc cách sắp xếp (`cfgLocalGet`).
- **Tóm tắt** Lệch đáng sửa nhất: trong cửa sổ lớn, bấm một dòng thì cửa sổ đóng mà trang không tô, không cuộn. 🔴 0 · 🟠 2 · 🟡 2.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/writing-checks/`. Phiếu đã dựng: P-E27 (cột thật), P-B64 (cửa sổ lớn).

### HD-445 · 🟠 · Cửa sổ lớn: bấm một dòng thì cửa sổ đóng, trang không tô gì

- **Thiết kế** A24 mục 3 và dòng 240 (bản chữ): mọi bảng của cột có «Mở cửa sổ lớn». A0 HTML dòng 4249, 4258: bấm dòng thì tới chỗ đó và tô các chỗ trùng.
- **App** Thử ba dòng «nhìn» × 4, «Hạnh · 7 chỗ khớp tên», «Câu 51 tiếng»: cửa sổ đóng, 0 chỗ được tô, trang đứng yên, focus về `body`. Bấm «nhìn» × 4 ở cột thì tô đủ 4 chỗ.
- **Vì sao** `goTo` (`LiveWritingChecks.svelte:101` đến `108`) chờ cửa sổ đóng rồi mới tô. Lúc đó bảng trong cửa sổ đã bị gỡ và `marker` thành `undefined` (dòng 90), nên lệnh tô bị bỏ qua.
- **Kèm theo** Đang tô ở cột mà mở cửa sổ lớn thì chỗ tô mất luôn, đóng lại cũng không trở về.
- **Cách thấy lại** Soạn thảo › Kiểm tra › ⋯ › Mở cửa sổ lớn › bấm một dòng bất kỳ.
- **Đề xuất** Để bảng ở cột nhận việc tô sau khi cửa sổ đóng, và đưa focus về đúng dòng đó ở cột. Nên vào P-F79: #1724 vẫn còn lỗi này, dù Bàn giao ghi cột và cửa sổ lớn cùng thấy một dòng. P-F79 Phần 2 ca 3 mới kể thẻ cảnh của Timeline.

### HD-446 · 🟠 · «Bỏ qua» lỗi khi đã cuộn xuống: không thấy câu báo

- **Thiết kế** A1.1 mục 6, «Kho đang bận»: câu báo và Thử lại **tại chỗ**.
- **App** Thẻ lỗi luôn nằm ở đầu cột (`WritingChecks.svelte:515`). Cuộn tới mục «Độ dài câu và đoạn», bấm «Bỏ qua» một dòng khi kho bận: dòng mất rồi hiện lại, thẻ lỗi ở y từ -417 đến -281 trong khi cột bắt đầu ở y 96. Không có thông báo nổi, vì app coi là cột đang hiện lỗi (`check-book.ts:233`). Focus sang dòng kế («Hạnh»).
- **Hại** Tác giả thấy bấm mà như không ăn, không biết có nút Thử lại ở trên.
- **Cách thấy lại** Cho `edCheckDismissalAdd` trả `db.busy`, cuộn cột xuống, bấm «Bỏ qua» ở dòng «4 câu liền mở đầu “Cô”».
- **Đề xuất** Hiện câu lỗi và Thử lại ngay dưới dòng vừa bấm; dòng không còn thì mới lên đầu cột. Cùng loại HD-247, HD-424. Nên vào P-F79 cạnh ca 12.

### HD-447 · 🟡 · Kho chỉ đọc: «Sắp xếp và ẩn» vẫn bấm được rồi báo lỗi không lý do

- **Thiết kế** A1.1 mục 6, «Kho chỉ đọc»: nút ghi, sửa, xóa mờ đi.
- **App** «Bỏ qua» đã mờ đúng, nhưng 14 trên 16 điều khiển của «Sắp xếp và ẩn» vẫn sáng; hai cái mờ chỉ là ↑ đầu và ↓ cuối. Bấm thì cột đổi theo, rồi hiện thẻ đỏ «Chưa nhớ được cách sắp xếp cột Kiểm tra.», không nói vì kho chỉ đọc, không có cách đóng. Đóng rồi mở lại cột, thẻ vẫn còn. Lõi ghi khóa này vào kho (`configuration/local.rs:145`) nên kho thật cũng sẽ từ chối; tôi chưa thử trên kho thật.
- **Cách thấy lại** Soạn thảo với `?vault=read-only`, Kiểm tra › Sắp xếp và ẩn › tắt «Câu và đoạn dài».
- **Đề xuất** Cho đổi trong phiên và không báo lỗi, vì tác giả vẫn cần ẩn bớt khi đọc; hoặc làm mờ kèm lý do như «Bỏ qua». Nên vào P-F79.

### HD-448 · 🟡 · Đọc lỗi: câu báo không nói thiếu gì, lỗi một phần làm mất cả cột

- **Thiết kế** A1.1 mục 6, «Kho đang bận»: Thử lại tại chỗ, «Chưa có gì bị đổi.»
- **App**
  - Đọc tên Wiki lỗi: thẻ chỉ ghi «Kho đang bận. Thử lại sau giây lát.», mục Từ khóa Wiki biến mất mà không có lời nào. Thẻ dính sát nút «Sắp xếp và ẩn», khoảng cách 0 px (thẻ hết ở y 210, nút bắt đầu ở 210).
  - Đọc điều đã bỏ qua lỗi: cả cột chỉ còn thẻ lỗi, mất luôn Lượng chữ, là phần không cần dữ liệu đó (`LiveWritingChecks.svelte:148`).
  - Bấm Thử lại bằng phím khi đọc điều đã bỏ qua lỗi, được hay hỏng thì focus đều về `body`.
- **Cách thấy lại** Cho `wikiProfileList` hoặc `edCheckDismissalList` trả `db.busy` rồi mở cột.
- **Đề xuất** Giữ tiêu đề mục Từ khóa Wiki và đặt lỗi trong mục đó; giữ Lượng chữ khi chưa đọc được điều đã bỏ qua; Thử lại xong thì focus về «Sắp xếp và ẩn»; thêm khoảng cách 16 px như giữa các mục. P-F78 sửa sáu màn khác, chưa kể cột này. Nên vào P-F79.

## Đã khớp

- **Bốn mục** Đúng tên, thứ tự, số đếm, năm dòng rồi «Xem thêm N» trên bản văn thật; Chương chưa có chữ ghi «Chưa có chữ để kiểm tra.» và «—».
- **Tô ở cột** Từ lặp, câu dài, câu cùng mở đầu, tên Wiki đều tô đủ số chỗ; focus ở lại dòng; Esc thôi tô và cột vẫn mở.
- **Hai khung** Kết quả theo khung đang sửa, tô đúng khung đó.
- **Bỏ qua** Chương có ba phạm vi, bản nháp có hai; danh sách «Đã bỏ qua · 1» ở cuối; Esc ở hộp hỏi về nút «Bỏ qua».
- **Cỡ** 240 và 420 px không cuộn ngang; 1.100 px cột đứng cạnh trang, không che chữ đang tô.
- **Cửa sổ lớn** Xếp hai cột như A0 vẽ cho khung rộng; Esc đóng thì focus về nút ⋯.
- **Nợ hình P-E27 đã xem trên Chromium** Cột trên ray thật, chữ được tô, bốn công tắc: khớp ở Sáng, Tối, 1.100 và 1.440 px. Tương phản cao: chữ tô rõ, còn mất chấm hồ sơ (HD-284). Dòng lỗi kèm Thử lại: lệch, HD-446 và HD-448. Chưa xem bốn chủ đề còn lại trên cột thật và WebView2.

## Không ghi là lệch

- Dòng từ lặp có thêm dòng chữ bên cạnh nên cao 83 px ở cột 280 px: P-E27 đã chốt.
- Tắt «Từ lặp gần nhau» thì mục trống không lời: P-F79 ca 16.
- Cửa sổ lớn rộng 640 px, A24 vẽ 760 px: P-B64 đã chốt.
- Đang tải chỉ có «Đang tải…», chưa giữ nút «Sắp xếp và ẩn» như A1.1 mục 6: nhỏ, nên làm cùng HD-448.

## Mục cũ của màn này

Cả bảy còn trên `main`. P-F79 đang làm ở #1724, chưa gộp.

| Mã | Trên `main` |
|---|---|
| HD-279 | còn: cột thật tô đủ rồi dừng ở chỗ đầu, bấm lại là hết tô |
| HD-280 | còn: cột thật không có «Dự kiến … tiếng», không có lối sang Cần xử lý. #1724 đã có phần đầu, phần sau chờ P-F67 |
| HD-281 | còn, chờ P-E49 |
| HD-282 | còn: dòng đang tô nền trong suốt khi rời chuột, không có chú giải |
| HD-283 | còn: chấm một màu, không có đoạn |
| HD-284 | còn: viền «Sắp xếp và ẩn» vẫn là `--color-line`; Tương phản cao vẫn mất chấm |
| HD-285 | còn: 12,5 px và 12 px; số 15 px; cách mục 16 px |

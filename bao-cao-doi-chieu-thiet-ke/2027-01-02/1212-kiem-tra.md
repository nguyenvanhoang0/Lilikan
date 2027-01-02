# Đối chiếu giao diện · Kiểm tra trong lúc viết · 02/01/2027 12:12 (UTC+07:00) · lượt ba

- **Main** 6124f41ffdc374cb27245d660bc6dbeee54f19ee
- **Chuẩn dùng** theo bản sao: A0 (`.ck`, `ckBody`, `ckSecs`, HTML dòng 398 đến 429, 2170, 4241 đến 4275), A1.1 mục 6, A1.2 #115. Các bảng này không đổi từ lượt hai. Canvas gốc không đọc được ở phiên này.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu. Trọng tâm là phần mới gộp: đi từng chỗ (P-F79), xếp theo độ gần và «còn N nơi khác» (P-G95).
  - Cột thật trong Soạn thảo: Chương 15 đoạn có bốn hồ sơ Wiki; 29 đoạn có 24 dòng từ lặp; cụm từ dài; bài có Tiêu đề 1; bài hai tiếng; bài vừa xóa hết chữ.
  - 1.440 px Sáng và Tối, 1.100 px Sáng, Tương phản cao giả lập; hai khung ở 1.900 px với bản cũ v1 ở khung Phụ.
  - Cửa sổ lớn, «Sắp xếp và ẩn» (kể cả ẩn hết), hộp hỏi phạm vi, «Đã bỏ qua», Xem thêm và Thu gọn.
  - Kho chỉ đọc; «Bỏ qua» lỗi vì kho bận, kho khóa, kho chỉ đọc; đọc tên Wiki và điều đã bỏ qua lỗi vì kho khóa.
  - Phím: Tab từ «Sắp xếp và ẩn» tới mục độ dài, Enter, Esc, chỗ focus về; sửa một chỗ khi đang đi rồi Ctrl+Z.
  - Màn mẫu `#/p/writing-checks-page`: bình thường, đang tải, kho bận, kho khóa; cột 240 và 420 px.
- **Chưa xem** Windows/WebView2; gõ Telex thật; ba chủ đề Ngà, Đồng cỏ, Giấy ấm trên cột thật (chỉ đo viền một chỗ); bài tiếng Anh; mục «Độ dài» ở thanh trạng thái (HD-332); kết quả theo khung nào khi hai bản khác chữ (v1 và v2 tôi dựng cùng chữ).
- **Tóm tắt** Không có lệch nặng. Đáng sửa nhất: bấm «Thu gọn» thì cả mục vừa xem trôi khỏi khung nhìn. 🔴 0 · 🟠 0 · 🟡 4. Tám mục cũ đã sửa, hai mục mới sửa một nửa.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/writing-checks/`. Phiếu đã dựng: P-E27, P-F79, P-G95. Cả bốn mục đã thấy ít nhất hai lần.

### HD-552 · 🟡 · «Thu gọn»: mục vừa xem trôi lên trên, nút đang giữ focus nằm ngoài khung nhìn

- **Thiết kế** A0 HTML dòng 2170, 4264: «Xem thêm N» và «Thu gọn» là một nút ở cuối mục, bấm để đóng bớt dòng tại chỗ.
- **App** Mục Từ lặp có 24 dòng. Bấm «Thu gọn» ở cuối: nút thành «Xem thêm 19» nằm ở y 46 đến 74, trong khi vùng cuộn của cột bắt đầu ở y 96; đầu mục ở y −369. Cột hiện mục kế tiếp, không thấy gì của mục vừa thu. Bấm chuột, Tab rồi Enter, ở 1.100 và 1.440 px đều vậy. Focus vẫn ở nút nhưng không nhìn thấy (`WritingChecks.svelte:979`).
- **Cách thấy lại** Chương có trên 15 dòng từ lặp › «Xem thêm» › cuộn xuống cuối mục › «Thu gọn».
- **Đề xuất** Thu xong thì cuộn cho nút, hoặc đầu mục, vào khung nhìn. Chưa phiếu nào nhận; nên vào P-C50 cạnh hàng 25.

### HD-553 · 🟡 · Hồ sơ chưa gắn nhãn: dòng phụ bắt đầu bằng dấu chấm, «· đoạn 1–15»

- **Thiết kế** A0 HTML dòng 4259: dòng phụ là «loại · chỗ nhắc».
- **App** Tạo hồ sơ «Hạnh» ở «Hồ sơ mới», không chọn nhãn nào (app cho phép), rồi mở cột: «Hạnh · 6 chỗ khớp tên», dưới là «· đoạn 1–15». Chuỗi `writing_checks.wiki.mention_detail` luôn ghi «{kind} · …» (`vi.json:108`, `WritingChecks.svelte:523`), còn `kind` rỗng khi hồ sơ không có nhãn (`live-checks.ts:104`). Dòng chờ gắn (`vi.json:113`) viết cùng kiểu.
- **Đề xuất** Không có nhãn thì chỉ ghi «đoạn 1–15». Nên vào P-C50 cạnh hàng 25.

### HD-554 · 🟡 · Tương phản cao: dòng chỉ có một chỗ đang tô mà cột không có dấu

- **Thiết kế** P-F79 ca 3: dòng đang tô có nền chọn. A0 không vẽ Tương phản cao.
- **App** Chromium giả lập: bấm «Câu 53 tiếng» hoặc «Lá thư gấp tư · 1 chỗ khớp tên», bỏ chuột và focus ra, rồi so ảnh dòng đó lúc đang tô với lúc không tô: giống hệt từng điểm ảnh. Nền chọn (`CheckRow.svelte:198`) bị chế độ này bỏ. Dòng nhiều chỗ thì còn biết nhờ «1 / 4».
- **Đề xuất** Thêm `outline` `Highlight` cho `.go[aria-pressed="true"]` ở `forced-colors` (khối đã có ở dòng 245). Cùng loại HD-348, HD-535; nên vào P-C50 hàng 24.

### HD-555 · 🟡 · Kho bị khóa: cột chỉ có «Thử lại», không có «Mở lại kho»

- **Thiết kế** A1.1 dòng 172, «Kho bị khóa»: thay nội dung bằng «Kho đang bị một chương trình khác giữ.» và Mở lại kho.
- **App** Cho `wikiProfileList` và `edCheckDismissalList` trả `vault.locked` rồi mở cột: hai thẻ lỗi, mỗi thẻ một nút «Thử lại» (`WritingChecks.svelte:926`, `995`). «Bỏ qua» lỗi vì kho khóa cũng vậy (`786`). Giữ Lượng chữ trong lúc đó là hợp lý, không cần thay cả cột.
- **Đề xuất** Cùng loại HD-462, HD-523: P-G68 hàng 12 dời `LoadError` xuống `app/src/lib/ui/` cho hai màn dùng; thêm cột Kiểm tra vào hàng đó.

## Đã khớp

- **Bốn mục** Đúng tên, thứ tự, năm dòng rồi «Xem thêm N», hồ sơ sáu dòng; số đoạn không tính tiêu đề, khớp thanh trạng thái («Đoạn 8 / 8»).
- **Đi từng chỗ** «1 / 4» và ‹ › dưới dòng; sửa một chỗ thì «còn 3 chỗ», dòng ở lại; Esc ở cột hay ở bài đều thôi tô.
- **Bỏ qua** Ba phạm vi; xong thì focus sang dòng kế; «Báo lại» đưa focus về đúng dòng; Esc ở hộp hỏi về nút «Bỏ qua», không đóng cửa sổ lớn.
- **Cửa sổ lớn** Hai cột, đi từng chỗ được ngay trong cửa sổ, Esc lần đầu thôi tô, lần hai đóng cửa sổ, focus về ⋯.
- **Số đo** ở 1.100 px Sáng: tên dòng 14 px đậm, dòng phụ 12 px, thanh dự kiến cao 4 px, nút «Sắp xếp và ẩn» cao 28 px, các mục cách nhau 16 px; cột 247 px không cuộn ngang.
- **Nợ hình đã xem trên Chromium**
  - P-F79: «1 / 8» và ‹ ›, «còn 3 chỗ», thanh «Dự kiến», tên hai nhóm từ lặp, thẻ lỗi dưới dòng và trong mục: khớp phiếu ở Sáng. Chỗ đang đứng tô đậm hơn: khớp ở Sáng; Tương phản cao: thấy chỗ tô. Chưa xem: «Đã sửa hết», gạch chân chính tả, cột Timeline.
  - P-G95: «còn 1 nơi khác trong Chương» và thứ tự theo độ gần: khớp phiếu. Chưa xem: «Xong chỗ này · còn 2 nơi», bản thảo ngoài Truyện.

## Không ghi là lệch

- Xếp từ lặp theo độ gần, A0 xếp theo số lần: P-G95 ca 1. **Nên sửa thiết kế.** A0 cũng nên vẽ thêm «1 / 8» và ‹ ›.
- Hoàn tác sau khi sửa một chỗ: dòng về «× 4» mà lượt đi vẫn «còn 3 chỗ». P-F79 ca 2 chốt chữ gõ thêm không tự vào lượt đang đi; bấm lại dòng hai lần là đủ bốn.
- Viền số «4» ở Từ khóa Wiki dùng `--color-line`, A0 dùng `--ctl` (dòng 413): số vẫn đọc rõ, viền chỉ để trang trí.
- «Đọc khoảng N phút», «đang chọn N tiếng»: P-B98 đã ghi ở Chỗ lệch. «Đổi ngưỡng…»: đợt 6.

## Mục cũ của màn này

| Mã | Trên `main` |
|---|---|
| HD-279 | đã sửa: ‹ › đi đủ các chỗ |
| HD-280 | một nửa: có «Dự kiến 2.000 tiếng · 18 %». **Dòng «3 việc của Chương này ở Cần xử lý» chưa có và không còn phiếu nào nhận:** P-F79 ca 5 để lại cho bên gộp sau rồi đóng; P-F67 hàng 16 chỉ tả nơi đến, Phạm vi của nó không có `writing-checks/`. Nên thêm một ca vào P-F67 |
| HD-281 | còn, chờ P-E49 |
| HD-282 | đã sửa: dòng đang tô có nền và chú giải; riêng Tương phản cao xem HD-554 |
| HD-283 | một nửa: có số đoạn; chấm vẫn một màu. P-F79 chờ token màu của P-F42 rồi đã đóng; P-F42 hàng 6 làm token, không kể chấm ở cột này. Nên thêm vào P-F42 |
| HD-284 | đã sửa: viền `rgb(119, 133, 125)`; Tương phản cao còn thanh và chấm |
| HD-285 | đã sửa: 14 px và 12 px |
| HD-445 | đã sửa: thử ba dòng, tô đủ 3, 6, 1 chỗ, focus ở đúng dòng |
| HD-446 | đã sửa: thẻ lỗi ngay dưới dòng, trong khung nhìn |
| HD-447 | đã sửa: đổi được trong phiên, không thẻ lỗi, không lượt ghi nào |
| HD-448 | đã sửa: lỗi nằm trong đúng mục, Lượng chữ còn |

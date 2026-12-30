# Đối chiếu giao diện · Trang Quyển (lượt hai) · 31/12/2026 05:09 (UTC+07:00)

- **Main** a1783a56931d5e6a5d1b210201c01240994c03ef
- **Chuẩn dùng** theo bản sao: A21 mục 1 và mục 8 (bản `1798614438-7b78`, 30/12), A20 mục 1, A1.2 #119 đến #121. Lượt này không mở canvas gốc.
- **Vì sao soát lại** từ lượt 29/12 19:10, trang có thêm Lưu trữ Chương, bản thảo, cả Quyển (P-E33) và dòng «Ngoài Quyển» xen giữa (P-F06); A21 đổi sang danh sách và trang đọc.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu do phiên tự đặt (3 Quyển; Quyển 2 có 10 Chương, 2 bản thảo, một Chương ngoài Quyển xen giữa):
  - Sáng ở 1440 × 900 và 1100 × 900; Tối ở 1440 × 900 và 1100 × 900; giả lập Tương phản cao ở 1440 × 900. Ngà, Đồng cỏ, Giấy ấm chỉ chụp, không soi.
  - Tình huống: đủ dữ liệu, Quyển trống, Quyển chưa đặt tên, đang tải, lỗi đọc trang, chỉ đọc, 24 Quyển ở hộp Dời, đọc lỗi và đang đọc ở hộp Lưu trữ, ghi lỗi khi lưu trữ Quyển.
  - Đã mở: ⋯ của Quyển và của Chương; hộp Lưu trữ Quyển, Lưu trữ Chương, Xóa Quyển trống; Hoàn tác của Quyển, Chương, bản thảo; hộp Dời hai bước; Lên và kéo qua dòng «Ngoài Quyển»; trang Quyển sau khi lưu trữ, rồi Lùi, tải lại, khôi phục.
  - Bàn phím: Enter mở ⋯ và chọn lệnh, Esc ở menu và hộp, Tab tới dòng «Ngoài Quyển», F2 ở tên Chương, Enter ở «Thử lại».
- **Chưa xem** Windows/WebView2; Tương phản cao thật của Windows; bìa có ảnh thật; Lưu trữ khi Chương đang mở ở khung khác; hộp Tạo Chương từ bản thảo và menu nhãn (đã xem lượt trước, mã phần đó không soi lại).
- **Tóm tắt** Lệch đáng sửa nhất: lưu trữ Quyển rồi bấm «Xem trong Lưu trữ» và Lùi, trang Quyển báo «Có thể nó đã bị xóa», trong khi Quyển vẫn ở Lưu trữ. 🔴 0 · 🟠 1 · 🟡 3.

## Sai lệch

### HD-307 · 🟠 · Quyển đang ở Lưu trữ mà trang báo «Có thể nó đã bị xóa»

- **Thiết kế** A20 (bản chữ dòng 276; HTML dòng 835): trang Quyển hiện «Quyển 3 đang ở Lưu trữ.», câu nói Quyển và mục đi kèm khôi phục cùng nhau, nút «Xem trong Lưu trữ».
- **App** Khối đó chỉ hiện ngay sau lúc bấm Lưu trữ. Rời trang rồi quay lại, hoặc tải lại, thì trang ghi tiêu đề «Quyển» và khối lỗi «Không tìm thấy mục này. Có thể nó đã bị xóa.», không có lối sang Lưu trữ. Trạng thái chỉ nằm trong biến của trang (`VolumePage.svelte:133`); mọi Quyển không có trong Truyện đều thành lỗi không tìm thấy (dòng 91, 101).
- **Tác hại** Lối gặp dễ nhất là nút của chính khối đó: bấm «Xem trong Lưu trữ», xem xong bấm Lùi. Tác giả vừa cất 10 Chương thì đọc câu nói chúng có thể đã bị xóa.
- **Cách thấy lại** Trang Quyển 2 › ⋯ › Lưu trữ cả Quyển… › Lưu trữ › «Xem trong Lưu trữ» › Lùi. Thử bốn lần: Lùi từ nút của trang, Lùi từ nút ở thông báo, Lùi từ trang Truyện, và tải lại; cả bốn như nhau. Khôi phục ở trang Lưu trữ rồi Lùi thì trang hiện đúng.
- **Kèm theo** Ngay cả lúc khối hiện đúng, liên kết về ghi «← Truyện» thay vì «← Mùa gió chướng», và tiêu đề chỉ còn «Quyển 2», mất tên «Gió chướng».
- **Đề xuất** Khi Truyện đọc được mà không có Quyển này, hỏi `vault_archive_list` trước khi báo lỗi: thấy thì hiện khối «đang ở Lưu trữ», không thấy mới báo không tìm thấy. Giữ tên Truyện ở liên kết về. Hợp với P-A95, phiếu đang mở lại đúng khối này.
- **Phiếu đã dựng** P-E33. P-A95, P-E91 không nhắc tới.

### HD-308 · 🟡 · «Thử lại» trong hộp Lưu trữ: đọc xong thì mất focus

- **Thiết kế** Bảng không có dòng riêng. Đối chiếu với cách hộp này tự làm: mở ra thì focus ở «Hủy» (`PreviewDialog.svelte:91`), «Xem trước lại» xong cũng về «Hủy» (dòng 87).
- **App** Đọc số mục đi kèm lỗi, bấm «Thử lại» bằng Enter: hộp hiện đủ nội dung nhưng focus rơi về `body`, trình đọc màn hình không đọc gì. Tab một lần thì tới «Hủy», Esc vẫn đóng hộp. Nút nằm ở `LiveArchive.svelte:291–295`.
- **Cách thấy lại** Đặt `lilikanSample.faults = [{ command: "vaultArchivePreview", code: "db.busy" }]`, lưu trữ Chương 12 hoặc cả Quyển, bấm «Thử lại». Hai hộp như nhau.
- **Đề xuất** Đọc xong thì gọi lại bước đưa focus về «Hủy». Cùng loại với HD-255 (P-F65) và HD-289 (P-F58, P-F59).
- **Phiếu đã dựng** P-E33.

### HD-309 · 🟡 · ⋯ của Chương không có «Đổi tên…»

- **Thiết kế** A21 mục 8 (bản chữ dòng 269; HTML dòng 469) và A20 (bản chữ, menu Chương ở trang Quyển 2): Mở, Mở ở khung Phụ, **Đổi tên…**, Dời…, Lên, Xuống, Lưu trữ.
- **App** Menu có Mở, Dời…, Lên, Xuống, Lưu trữ (`ChapterRows.svelte:124–170`). Đổi tên chỉ có bút hiện khi rê chuột và F2 trên tên; câu gợi ý trên danh sách không nhắc hai lối này.
- **Vì sao ghi lúc này** Ở kiểu danh sách mới, dòng chỉ để chọn, nút và ⋯ chỉ ở trang đọc (A1.2 #121). Bút trên dòng sẽ mất, nên «Đổi tên…» trong ⋯ thành lối chính.
- **Cách thấy lại** Bấm ⋯ của một Chương ở trang Quyển, hoặc của Chương ngoài Quyển ở trang Truyện.
- **Đề xuất** Ghi thêm vào ca «Mở ở khung Phụ» của P-E82 (ca 14) và P-E91: có «Đổi tên…» và F2.
- **Phiếu đã dựng** P-E02, P-B79. P-E91 chỉ thêm «Đổi tên» ở ⋯ của **Quyển**.

### HD-310 · 🟡 · Tương phản cao: ô bìa mất khung, không biết là nút

- **Thiết kế** Không vẽ riêng. Đối chiếu theo miền hỗ trợ của P-F42, phiếu đang gom các chỗ mất hình ở Tương phản cao.
- **App** Ô bìa chỉ phân biệt bằng nền (`CoverField.svelte:133`, `border: 0` dòng 135). Bật `forced-colors` thì nền thành trắng, viền 0 px: vùng 216 × 324 px trống trơn, giữa có chữ «Thêm ảnh bìa…» đứng một mình. Focus vẫn có viền 2 px. Nút khác trên trang đều còn viền.
- **Cách thấy lại** Playwright `forcedColors: "active"`, trang Quyển chưa có bìa. Trang Truyện dùng cùng thành phần.
- **Đề xuất** Thêm một hàng vào P-F42: ô bìa có viền `ButtonText` 1 px khi `forced-colors`.
- **Phiếu đã dựng** P-B58.

## Đã khớp

- **Lưu trữ cả Quyển:** hộp rộng 560 px; tiêu đề, đường dẫn, hai dòng Chương 10 và Bản thảo của Quyển 2, nút «Lưu trữ 13 mục»; focus ở «Hủy», Esc về ⋯. Xong thì focus ở «Xem trong Lưu trữ»; Hoàn tác đưa Quyển về và focus về ⋯.
- **Lưu trữ Chương:** có mục đi kèm thì mở hộp (2 bản thảo, 3 ghi chú, 4 phiên bản), không có thì cất ngay. Focus sang dòng kế; Hoàn tác về đúng số và đúng dòng.
- **Bản thảo:** cất ngay, focus sang dòng còn lại, Hoàn tác về đúng dòng.
- **Quyển trống:** hộp nói rõ là xóa hẳn, nút đỏ «Xóa Quyển», không có lối sang Lưu trữ; Hoàn tác được. Khớp chốt của P-E33; P-A95 sẽ bỏ hộp này.
- **Lỗi:** đọc lỗi thì nút Lưu trữ mờ, có Thử lại; ghi lỗi thì hộp giữ nguyên, Thử lại xong đi tiếp đúng.
- **Dòng «Ngoài Quyển»:** đúng số 10, mở được bằng chuột và bàn phím, không tính vào «10 Chương»; dòng đầu khối ghi «Chương 7–9, 11–17». Lên và kéo qua dòng này có xem trước «11 → 10», đường chèn «Sau Chương 10 · Về lại bến», Hoàn tác đúng.
- **Hộp Dời với 24 Quyển:** có ô lọc, focus vào ô lọc, mỗi Quyển kèm số Chương.
- 1100 px không cuộn ngang.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-E33: ⋯ đầu trang, hai hộp, Quyển trống, đang tải, lỗi đọc, lỗi ghi: khớp. Khối «Quyển đang ở Lưu trữ» lệch (HD-307). Hộp Quyển đã xem ở Sáng 1440 px và Tối 1100 px; các chủ đề khác chưa xem hộp.
- P-F06: dòng mờ ở trang Quyển đọc rõ ở Sáng, Tối; Ngà, Đồng cỏ, Giấy ấm chỉ chụp.
- P-E02, P-E11: đã xem thêm ở Tương phản cao giả lập, dòng và nút nhãn còn đủ viền.

**Thấy nhưng không ghi thành mục:**

- Câu «Cảnh neo vào các Chương này chuyển sang Neo cần gắn lại»: P-A95 sửa. Ô «Cho hồ sơ, ý tưởng, cảnh dự kiến đi theo Quyển» và «Xóa Quyển»: P-A95. Phím Delete ở dòng Chương chưa làm gì: HD-250, P-A95.
- Chỉ đọc: ⋯ của Chương ghi «Kho chỉ đọc» dưới lệnh mờ, ⋯ của Quyển thì không. P-E91 phần 2 đã ghi «mờ kèm lý do».
- Dải khung và tên cửa sổ chỉ ghi «Thư viện»: P-B23, P-E91 ca 3. Khối lỗi có bóng: HD-302, P-F42. «Đang tải…»: P-E79.
- Dòng bản thảo cao 37 px với nút 32 px: P-F08 dựng lại danh sách này.

## Mục cũ của màn này

Mười mục đều do P-E91 nhận; phiếu đang chờ P-T25, P-F73, P-E82, P-A96. A21 bản 30/12 làm vài mục đổi đích, ghi ở đây để TL dùng khi viết lại phiếu:

| Mã | Nay | A21 bản 30/12 muốn gì |
|---|---|---|
| HD-24 | còn | nút «Viết tiếp» ở trang đọc của Chương đang viết, không ở đầu trang |
| HD-25 | còn | số nằm ngay trong tên: «Quyển 2 · Gió chướng», không phải dòng riêng «Quyển 2 · Mùa gió chướng» như P-E91 ghi |
| HD-26 | còn | vẫn ba tab Chương, Bản thảo, Tiến độ |
| HD-27 | còn | dải chỉ đọc dưới đầu trang |
| HD-28 | còn | A20 vẽ «Quyển chưa có Chương» kèm một câu chỉ bước tiếp |
| HD-29 | còn | một dòng cạnh tên: Chương, đã viết, số tiếng, bản thảo; bìa còn 62 × 84 px |
| HD-30 | sửa một phần | đã có ⋯ với «Lưu trữ cả Quyển…» (P-E33); Đổi tên, bìa, Quyển trước, sau, Xuất Markdown còn thiếu |
| HD-31 | còn | dòng tối thiểu 38 px, tên Chương 16,5 px chữ có chân; P-E91 còn ghi 46 px và 13,5 px |
| HD-32 | còn | bấm một lần là xem, bấm đúp hoặc Enter mới mở; ca 4 của P-E91 («bấm giữa dòng là mở») cần sửa |
| HD-33 | còn | «Thử lại» xong focus vẫn về `body` |

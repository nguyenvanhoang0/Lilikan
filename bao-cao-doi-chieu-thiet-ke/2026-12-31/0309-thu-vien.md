# Đối chiếu giao diện · Thư viện: kệ Truyện · 31/12/2026 03:09 (UTC+07:00)

- **Main** 1e6e2a2ad2017f28a3e69274846be9ed27ed6515
- **Chuẩn dùng** theo bản sao: B1, A0, A1.1 §6, A1.2 (#119 đến #121), A24, B4. Phiên này không đọc được nội dung canvas gốc; canvas đang ở bản `1798646454-75b0`, mới hơn bản sao (`1798614438-7b78`), nên bảng có thể đã đổi.
- **Lượt thứ hai của màn này.** HD-01 đến HD-12 đã vào P-E73, phiếu chưa xong. Lượt này xem phần đổi từ 29/12: thẻ Viết tiếp (P-E26), nút «Bộ công cụ cho Truyện mới» (P-E04), hai câu sao lưu mới (P-E94, P-E75), viền và bóng khi rê (P-E15).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với dữ liệu mẫu:
  - Cỡ: 1440 × 900 và 1100 × 900; thêm 1100 × 600.
  - Chủ đề: Sáng và Tối; năm chủ đề và Tương phản cao cho phần đầu trang có thẻ Viết tiếp (Tương phản cao không có dòng sao lưu).
  - Tình huống: 25 Truyện, kho rỗng, lỗi đọc (`db.busy`, `vault.locked`), chỉ đọc, đang đọc trang 2, thẻ Viết tiếp cho Chương, cho bản thảo, đang đọc, lỗi đọc; sao lưu lỗi; thư mục kho bị đồng bộ.
  - Đã mở: «Bộ công cụ cho Truyện mới» (kể cả khi chỉ đọc), «Viết tiếp», trang Truyện rồi quay lại.
  - Bàn phím: Tab từ tiêu đề tới Kệ, Enter ở «Viết tiếp» và «Trang sau», Ctrl+N.
- **Chưa xem** Windows/WebView2, lõi thật, bìa có ảnh thật. Không mở lại hộp «Đưa vào Truyện» và ô «Mỗi trang»; nội dung từng tab dưới Kệ là màn khác.
- **Tóm tắt** Lệch đáng sửa nhất: P-E73 đang được nhận làm (#1564) nhưng chưa nói «Bộ công cụ cho Truyện mới» và thẻ Viết tiếp về đâu khi xếp lại đầu trang. 🔴 0 · 🟠 3 · 🟡 1.

## Sai lệch

### HD-299 · 🟠 · «Bộ công cụ cho Truyện mới» đứng ở hàng nút đầu trang, P-E73 chưa xếp chỗ

- **Thiết kế** B1 (HTML dòng 156–160): hàng nút chỉ có «Viết tiếp», «Tạo nháp», ⋯. A0 (HTML dòng 4632): mặc định cho Truyện mới nằm ở Cài đặt › Soạn thảo.
- **App** `LibraryPage.svelte:250` và `:398`: nút thứ ba, rộng 216 px, rộng nhất hàng («+ Tạo nháp» 109 px, «Truyện mới» 110 px). Kho rỗng cũng có nút này cạnh «Tạo nháp» (dòng 298).
- **Cách thấy lại** `#/library` và `?sample=empty#/library`.
- **Đề xuất** Lối vào từ Thư viện đã chốt ở P-E04, nên không tính là lệch; điều còn thiếu là chỗ đặt. Phần 3 của P-E73 kể hàng nút và menu ⋯ mà không nhắc nút này: người làm có thể để nó lại hàng đầu, hoặc bỏ mất lối vào. Thêm một câu vào P-E73: đưa vào ⋯, tên giữ nguyên; kho rỗng cũng vậy hoặc giữ nút phụ. P-F62 hàng 11 thêm lối thứ hai ở Cài đặt, đúng ý A0.
- **Phiếu đã dựng** P-E04.

### HD-300 · 🟠 · Thẻ Viết tiếp cao 90 px đẩy Kệ xuống; P-E73 chưa nói giữ hay bỏ thẻ

- **Thiết kế** B1 (HTML dòng 155): một dòng «Viết tiếp · Chương 12 · Cầu Bến Gió» ngay dưới tiêu đề, nút «Viết tiếp» ở hàng tiêu đề. A1.2, mục 2, «Khối Viết tiếp»: cách mặc định là một dòng. A24 bản 30/12 đã bỏ mẫu thẻ, chỉ còn CSS `.vt-card` (dòng 357).
- **App** `LiveResumeCard.svelte`, `ResumeCard.svelte`: thẻ 1116 × 90 px dưới hàng nút. Ở 1440 × 900, hàng thẻ Kệ bắt đầu ở y 342 (không có thẻ là 228; B1 là 151). Có thêm dòng sao lưu thì ở y 424, gần nửa cửa sổ. Lúc này trang có hai nút chính cùng màu đậm: «Truyện mới» và «Viết tiếp».
- **Cách thấy lại** `#/library`, tạo Truyện, thêm Chương, gõ một câu, chờ lưu, về Thư viện.
- **Đề xuất** P-E73 đưa nút «Viết tiếp» lên hàng tiêu đề nhưng không nói thẻ còn hay không; giữ cả hai thì một trang có hai nút «Viết tiếp». Ghi rõ trong P-E73: bỏ thẻ ở Thư viện, thay bằng một dòng dưới tiêu đề gồm Truyện, Chương; phần «v1 · sửa …» để ở `title` của dòng đó. Câu lỗi đọc điểm (P-E26) và câu khi máy chưa có điểm (P-E70) cần chỗ mới. P-F20 hàng 6 trả focus về thẻ, sửa theo.
- **Phiếu đã dựng** P-E26, P-B76.

### HD-301 · 🟠 · «Sao lưu lỗi» trông y như dòng nhắc thường

- **Thiết kế** B4 §1 (HTML dòng 380, 182–186): «trạng thái luôn có chữ và hình dạng, không chỉ màu»; khối lỗi có viền và nền màu lỗi, ô vuông dấu «!», chữ đậm, `role="status"`.
- **App** `LibraryPage.svelte:258–262` dùng chung khung với «Chưa có bản sao lưu.»: nền giấy, viền `rgba(32, 48, 42, 0.16)`, chữ 16 px màu chữ thường, không biểu tượng, không `role`. Cùng lỗi đó, thanh trạng thái ở Soạn thảo có chấm và chữ `rgb(168, 58, 42)`.
- **Cách thấy lại** Đặt `lilikanSample` và nơi lưu mẫu như `app/tests/backup-failure.spec.js`, gọi `lilikanSample.settleBackup` với một lỗi, về Thư viện.
- **Đề xuất** Cho riêng câu lỗi viền `--color-error`, nền `--color-error-bg`, biểu tượng cảnh báo sẵn có của `ErrorState`, và `role="status"`. Câu nhắc thường giữ như nay. Làm cùng P-E73, vì phiếu đó sửa đúng tệp này. Nợ hình P-E94 đã ghi «chưa có mẫu riêng»; B4 có mẫu dùng được.
- **Phiếu đã dựng** P-E94.

### HD-302 · 🟡 · Khối lỗi nằm trong trang có bóng như hộp nổi

- **Thiết kế** A1.2 #120: khung nằm trong bố cục chỉ có viền 1 px; bóng chỉ cho lớp nổi (menu, thông báo, hộp thoại).
- **App** `ui/basic/ErrorState.svelte:136`, kiểu `toast`, đặt `--shadow-overlay` trong khi khối là `position: static`. Đo ở thẻ Viết tiếp lỗi đọc: 394 × 92 px, bóng `0 18px 50px`, nổi hơn mọi thẻ quanh nó. Có 32 tệp giao diện dùng `ErrorState`.
- **Cách thấy lại** Như HD-300, nhưng trước khi về Thư viện đặt lỗi `edResumeGet`, `db.busy`. Hoặc `?sample=error#/library`.
- **Đề xuất** Bỏ bóng ở `ErrorState`; `shell/Toast.svelte` có bóng riêng nên không đổi. P-F01 chỉ bỏ bóng của trang giấy, P-E28 chỉ sửa khung của `transfer/` (HD-265); gộp vào P-F42 là gọn nhất.
- **Phiếu đã dựng** P-B06.

## Đã khớp

- Thẻ Kệ khi rê: viền `rgb(119, 133, 125)`, bóng `0 8px 20px` đậm 0,1, đúng A0 (HTML dòng 750).
- Thẻ Viết tiếp: tên Truyện, Chương, bản đúng; bản thảo chưa tên lấy dòng đầu; Enter mở đúng Chương, con trỏ ở vùng viết; chữ rõ ở năm chủ đề và Tương phản cao; không tràn ở 1100 px.
- Quay lại từ trang Truyện: focus về đúng thẻ. Thẻ ở hàng dưới giữ nguyên y 333.
- Thứ tự Tab đi đúng thứ tự nhìn thấy: Tạo nháp, Truyện mới, Bộ công cụ, Viết tiếp, thẻ Kệ.
- Kho rỗng: tiêu đề có chân 32 px, câu giải thích và nút chính đúng; Sáng ở 1440 px, Tối ở 1100 px.
- Câu «Thư mục kho đang được OneDrive hoặc Dropbox đồng bộ…»: ở 1100 px xuống hai dòng, hai nút không vỡ hàng.
- Chỉ đọc: «Bộ công cụ cho Truyện mới» vẫn mở để xem, có câu chỉ đọc.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-E15: thẻ Kệ khi rê khớp ở Sáng.
- P-E26: thẻ Viết tiếp trên Kệ (Chương, bản thảo) hiện đúng; chỗ đứng lệch (HD-300).
- P-E94: dòng «Sao lưu lỗi · <tên>» lệch (HD-301).
- P-E75: câu ở dòng nhắc khớp chữ của phiếu; bản sao không có hình để so.
- P-E04: nút ở Thư viện có mặt; chỗ đứng chờ quyết (HD-299).

**Không ghi là lệch vì đã có phiếu:** Kệ tụt 114 px khi thẻ Viết tiếp về trễ, cả lúc vừa quay lại từ trang Truyện (P-E79); mất focus sau «Thử lại» ở thẻ (P-F20).

**Ghi thêm cho P-E73, không thành mục:** ở Tương phản cao, bìa chưa có ảnh mất hẳn, thẻ chỉ còn khung trống với tên ở cuối. Bảng không vẽ trường hợp này; nên có viền cho bìa khi làm lại thẻ.

## Mục cũ của màn này

Tất cả còn, chờ P-E73 (#1564 mới nhận phiếu, chưa có mã):

- HD-01, HD-02, HD-04, HD-05: còn, thấy lại trên ảnh. HD-04 nay thêm nút thứ ba (HD-299).
- HD-03: còn. «Tạo nháp» khóa, «Truyện mới» vẫn bấm được, không có dải.
- HD-06, HD-07: còn. Lưu trữ đứng trước Timeline; dải tab `position: static`.
- HD-08: còn. Nhãn «Trang 2 / 2» khi vẫn là 24 thẻ trang 1, không có `aria-busy`.
- HD-09: còn. «Trang sau» bằng Enter tới trang cuối thì focus về `BODY`.
- HD-10: còn. Hộp chỉ có «Đóng».
- HD-11, HD-12: còn. Tên thẻ 16 px; lưới 1116 px ở cửa sổ 1440 px.

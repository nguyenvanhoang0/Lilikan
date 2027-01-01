# Đối chiếu giao diện · Trang Truyện (lượt ba) · 01/01/2027 11:11 (UTC+07:00)

- **Main** b47a0d3dbdbbadb4588c29348e71e7e0667b9b5f
- **Chuẩn dùng** theo bản sao: A21 mục 2, 5 và 9, A26 mục 1, B2, A1.2 #119 đến #121; đặc tả Lilikan-16 và Lilikan-09. Phiên này không đọc được nội dung canvas gốc; canvas đang ở bản `1798709977-b9b2`, mới hơn bản sao (`1798614438-7b78`), nên bảng có thể đã đổi.
- **Vì sao soát lại** từ lượt 31/12 04:11, màn có thêm P-A96 (Chương mới đứng cuối Quyển, «+ Quyển mới…» luôn có, Quyển gom đứng đúng chỗ kể), P-F63 (dải khung ghi tên Truyện) và một phần P-G75, P-E73.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu do phiên tự đặt (2 Quyển gồm 6 và 25 Chương, 3 Chương ngoài Quyển, 3 bản thảo):
  - Cỡ: 1440 × 900, 1100 × 900; thêm 1920 × 900 và 1440 × 3000.
  - Chủ đề: Sáng, Tối; Ngà, Đồng cỏ, Giấy ấm chỉ chụp ở tab đầu.
  - Tình huống: đủ dữ liệu, Truyện trống, tên và mô tả dài, đang tải, lỗi đọc lần đầu, lỗi đọc lại sau khi ghi, lỗi tạo Chương và tạo Quyển, lỗi đọc nhãn, lỗi đọc bản thảo, kho bị khóa, không tìm thấy, chỉ đọc.
  - Đã mở: ba tab, ⋯ và nhãn của Chương, hộp Dời (đã dời vào Quyển mới), Gom (Quyển có sẵn và Quyển mới, Hoàn tác), Lên, bước 1 của «Tạo Chương từ bản thảo…», Lưu trữ bản thảo và Hoàn tác, Quyển mới ở Cột và Lưới, kiểu Lưới.
  - Bàn phím: 26 lần Tab đầu; Enter mở Chương; mũi tên, Enter ở menu nhãn; chỗ focus sau mỗi hộp và sau khi quay lại.
- **Chưa xem** Windows/WebView2, lõi thật, Tương phản cao, bìa có ảnh thật, kéo thả, bộ gõ thật, hộp Lưu trữ của Chương có mục đi kèm, ý đi theo bản thảo (P-G75). Nội dung hai tab Cần xử lý, Tiến độ có lượt riêng.
- **Tóm tắt** Lệch đáng sửa nhất: mở một Chương rồi bấm «←» thì trang Truyện nhảy về đầu, mất chỗ đang đứng. 🔴 0 · 🟠 3 · 🟡 1.

## Sai lệch

### HD-459 · 🟠 · Bấm «←» từ Chương về thì trang Truyện, trang Quyển nhảy lên đầu

- **Thiết kế** Lilikan-16 dòng 91 («Quay lại cấp trang»): với danh sách thì khôi phục «mục đang chọn và vị trí cuộn và điểm tập trung bàn phím»; dòng 264 là ca kiểm.
- **App** Nút «←» của Soạn thảo là liên kết thường (`StudioPage.svelte:1474–1482`, `2429–2432`), nên tạo mục lịch sử mới. `page-scroll.ts:48–62` nhớ chỗ cuộn theo mục lịch sử, vì vậy chỉ phím Lùi về đúng chỗ.

| Mở rồi về | Chỗ cuộn trước | Sau «←» | Sau Lùi |
|---|---|---|---|
| Trang Truyện, Chương 20, 1440 px | 1.149 | 0; Chương 20 ở y 1.608, ngoài khung nhìn | 1.149 |
| Trang Truyện, Chương 30, 1100 px | không đo | 0; Chương 30 ở y 1.948 | không đo |
| Trang Quyển 2, Chương 30, 1440 px | không đo | 0; Chương 30 ở y 1.654 | không đo |

  Cả hai lối đều đặt focus vào vùng cuộn, không vào Chương vừa mở: Tab kế tiếp là «← Thư viện». Kệ ở Thư viện thì đúng: quay lại là focus vào thẻ Truyện vừa mở. Quyển đang gập cũng mở lại khi về bằng «←».
- **Cách thấy lại** Trang Truyện có hơn 20 Chương, cuộn tới Chương 20, bấm tên Chương, bấm «←» ở đầu hàng tab.
- **Đề xuất** Dùng lại cách của Kệ (`ShelfReturn`, P-B03) cho hai trang: «←» về đúng chỗ cuộn, focus vào Chương vừa viết. Khi có khung danh sách mới thì chọn sẵn Chương đó. Nên thêm một ca vào P-E82 và P-E91.
- **Phiếu đã dựng** P-B03, P-E18 (nhớ chỗ cuộn), P-F63 (nút «←»).

### HD-460 · 🟠 · Ghi xong mà đọc lại lỗi thì cả trang Truyện biến mất

- **Thiết kế** A26 mục 1 (bản chữ dòng 37 đến 39; HTML dòng 601): đọc lỗi thì đầu trang và hàng tab còn nguyên, lỗi nằm trong vùng danh sách, ghi «Danh sách chưa đọc xong; chưa có gì bị đổi.» và «Thử lại».
- **App** `StoryPage.svelte:465`: có lỗi ở tab đầu thì thay cả đầu trang, hàng tab và danh sách bằng tiêu đề «Truyện» và một thẻ lỗi, dù `reader.loaded` vẫn giữ bản đã đọc (`story-reader.svelte.ts`, `refresh`). Gom 3 Chương rồi lượt đọc lại gặp kho bận: trang chỉ còn «Truyện · Kho đang bận» cạnh thông báo «Đã gom 3 Chương vào Quyển 2», nên dễ tưởng Truyện hỏng. Focus về `body`; bấm «Thử lại» thì trang về đầu, focus vẫn ở `body`. Tạo Quyển mới cũng vậy.
- **Cách thấy lại** Cho `libStoryGet` lượt thứ hai trả `db.busy` (móc `lilikanSample.faults`), bấm «Quyển mới» hoặc gom Chương.
- **Đề xuất** Đã có dữ liệu thì giữ trang và báo bằng thông báo nổi có «Thử lại», như P-F54 ca 6 làm cho Wiki. Lần đọc đầu lỗi thì giữ như nay. Câu «chưa có gì bị đổi» chỉ đúng khi chưa ghi gì, không dùng ở ca này. Nên vào P-E82; phần focus sau «Thử lại» đã có ở P-E91 ca 6.
- **Phiếu đã dựng** P-E02, P-F18.

### HD-461 · 🟠 · Gom vào Quyển mới làm các Quyển khác đổi số mà bước xem trước không nói

- **Thiết kế** A21 mục 5 (bản chữ dòng 210): «Mọi thay đổi cấu trúc thấy trước hệ quả». Ca «Gom với Quyển mới» (dòng 287) vẽ Quyển mới là Quyển 3, đứng cuối, nên không Quyển nào đổi số. P-A96 chốt khác: Quyển mới đứng theo chỗ kể; bảng chưa vẽ trường hợp này.
- **App** Truyện có «Quyển 1 · Mùa nước đổ», «Quyển 2 · Gió trở mùa»; gom ba Chương đầu vào «+ Quyển mới…». Bước 2 ghi «Vị trí: Quyển 1 mới, giữ chỗ kể» và «Không Chương nào khác đổi số.» Áp xong: «Quyển 1 · chưa đặt tên», «Quyển 2 · Mùa nước đổ», «Quyển 3 · Gió trở mùa». Thông báo cũng chỉ ghi «Đã gom 3 Chương vào Quyển 1 mới.» Số đã tính sẵn ở `GatherDialog.svelte:63–64` nhưng chỉ dùng cho tên Quyển mới. Hoàn tác thì trả lại đúng.
- **Cách thấy lại** Truyện có hai Quyển và vài Chương ngoài Quyển đứng trước Quyển 1, «Gom vào Quyển…», chọn «+ Quyển mới…», «Tiếp». Thử hai bộ dữ liệu, kết quả như nhau.
- **Đề xuất** Thêm một dòng ở bước 2 khi có Quyển đổi số, ví dụ «2 Quyển sau đổi số: Quyển 1 → 2, Quyển 2 → 3». **Nên sửa cả thiết kế** A21 mục 2 và dòng 287 theo P-A96.
- **Phiếu đã dựng** P-A96, P-E11.

### HD-462 · 🟡 · Kho bị chương trình khác giữ: trang Truyện, trang Quyển không có «Mở lại kho»

- **Thiết kế** A26 mục 1 (bản chữ dòng 40 đến 42): «Kho đang bị một chương trình khác giữ.», «Đóng chương trình đó rồi mở lại kho.», nút «Mở lại kho».
- **App** Hộp «Không mở được trang này» chỉ có «Đóng»; đóng xong thẻ lỗi có «Thử lại», không có câu chỉ cách. Thư viện đã có «Mở lại kho» (HD-10, P-E73) qua `onreopen` của `LoadError.svelte`, nhưng chỉ `LibraryPage` truyền hàm này.
- **Cách thấy lại** `?sample=error&code=vault.locked` ở địa chỉ trang Truyện, rồi trang Quyển. Chỉ thử trên cầu mẫu.
- **Đề xuất** Truyền `onreopen` cho hai trang, thêm câu chỉ cách. Nên vào P-E82, P-E91.
- **Phiếu đã dựng** P-B03, P-E73.

## Đã khớp

- **Gom, Dời, Lên:** đúng hai bước, riêng Lên, Xuống một bước; câu chữ như A21. «+ Quyển mới…» luôn có trong danh sách. Gom vào Quyển 2 mở được «25 Chương khác đổi số». Dòng rời danh sách thì focus về tiêu đề khối; Hoàn tác gom thì về nút «Gom vào Quyển…».
- **Chương mới cuối Quyển 1:** ra Chương 8, thông báo «Đã tạo Chương 8. 27 chương sau đổi số.», con trỏ vào vùng viết.
- **Quyển mới:** ô tên mở ngay, cuộn tới nơi, Enter lưu thì focus vào dòng Quyển; Hoàn tác về tiêu đề «Quyển».
- **Nhãn Chương:** sáu nhãn, hai nhãn đăng mờ kèm lý do như P-B79; đổi xong focus ở lại nhãn, có Hoàn tác.
- **Lỗi từng phần:** đọc nhãn lỗi hoặc đọc bản thảo lỗi thì chỉ phần đó báo, có «Thử lại»; lỗi tạo Chương hiện đúng Quyển vừa bấm.
- **Dải khung:** ghi «Mùa gió chướng», hai tab kia ghi «Thư viện · Mùa gió chướng», như P-F63 đã chốt. 1100 px không cuộn ngang ở tab đầu.

**Nợ hình nay đã xem** (Chromium, chưa thay cho lượt duyệt trên Windows):

- P-A96: «+ Quyển mới…» trong hộp Gom, hộp Dời và thông báo đổi số đã xem ở Sáng, 1440 px, khớp kiểu có sẵn; phần xem trước thiếu như HD-461.
- P-F18, P-F06, P-E33: như lượt 31/12, không thấy đổi.

**Thấy nhưng không ghi thành mục:**

- Ô tên Quyển mới ở kiểu Lưới cao 17 px, cách «0 Chương» 2 px; không bảng nào vẽ ô này.
- Lỗi tạo Chương ở một Quyển vẫn còn sau khi làm việc khác thành công trên trang; cùng loại HD-455.
- Cửa sổ 1920 px: nội dung vẫn rộng 1.116 px; đã có ở P-E82 ca 14c.

## Mục cũ của màn này

| Mã | Nay | Ghi chú |
|---|---|---|
| HD-13, HD-15, HD-16, HD-17, HD-18, HD-19, HD-20 | còn | P-E82, đang chờ P-T25 |
| HD-14 | sửa một phần | còn Wiki, Ý tưởng; P-F41 nhận được ngay |
| HD-21 | còn | vẫn không có `aria-busy`; P-E79 |
| HD-22, HD-23 | còn | bìa 216 × 324 px; «24 chữ» |
| HD-33 | còn, cả ở trang này | «Thử lại» đọc được rồi mà focus vẫn ở `body`; P-E91 ca 6 |
| HD-303 | còn | hàng tab ở y 457 trên cả ba tab; P-E82 ca 11 |
| HD-304 | còn | hàng tab vẫn cuộn mất; không đo lại cú nhảy khi đổi tab; P-E82 ca 12 |
| HD-305 | còn | tên và mô tả dài ở 1100 px: bìa 216 × 455 px |
| HD-306 | còn | ⋯ của Chương: Mở, Dời…, Lên, Xuống, Lưu trữ; P-E82 ca 14 |

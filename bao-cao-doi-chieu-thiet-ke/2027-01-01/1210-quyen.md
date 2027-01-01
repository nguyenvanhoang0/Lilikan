# Đối chiếu giao diện · Trang Quyển (lượt ba) · 01/01/2027 12:10 (UTC+07:00)

- **Main** c1c6b2fafbbde4fa2a959cf191c3b27ed65c851f
- **Chuẩn dùng** theo bản sao: A21 mục 1, 5, 7, 8, 9 (bản `1798614438-7b78`), A20 mục 7, B3, A1.2 #119 đến #121. Phiên này không đọc được nội dung canvas gốc (công cụ đòi người dùng xác nhận).
- **Vì sao soát lại** từ lượt 31/12 05:09, trang có thêm P-A96 (Chương mới đứng cuối Quyển, «+ Quyển mới…» luôn có trong hộp Dời), P-F63 (dải khung ghi «Truyện · Quyển») và câu trống mới của khối Bản thảo (P-F70).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu, dữ liệu do phiên tự đặt (Quyển 2 có 25 Chương, 2 bản thảo; thêm bộ 24 Quyển):
  - Cỡ: 1440 × 900, 1100 × 900; thêm 1920, 760 và 1440 × 1080.
  - Chủ đề: Sáng, Tối; Tương phản cao giả lập; Ngà, Đồng cỏ, Giấy ấm chỉ chụp và đo, không soi ảnh.
  - Tình huống: đủ dữ liệu, Quyển trống, Quyển chưa đặt tên, tên dài, Chương ngoài Quyển xen giữa, 24 Quyển, đang tải, kho bận, kho bị khóa, chỉ đọc, đọc lại lỗi sau khi ghi, lỗi tạo Chương, vị trí kể đã đổi.
  - Đã mở: ⋯ của Quyển và của Chương, chuột phải, Shift+F10, menu nhãn, hộp Dời (Quyển có sẵn, Quyển mới, ngoài Quyển; Hoàn tác), Lên, kéo thả, «Chương mới», «+ Bản thảo», «Tạo Chương từ bản thảo…», hộp bìa, hộp Lưu trữ Quyển, lưu trữ một Chương.
  - Bàn phím: 24 lần Tab đầu, F2 đổi tên Chương, mũi tên và Enter ở menu nhãn, Enter ở «Thử lại», chỗ focus sau mỗi hộp.
- **Chưa xem** Windows/WebView2, lõi thật, bộ gõ thật, bìa có ảnh thật (kho mẫu không có ảnh), ý đi theo bản thảo (P-G75), «Hiện thêm» của bản thảo.
- **Tóm tắt** Không có lệch mới nặng. Đáng sửa nhất trong phần mới: dời một Chương ra khỏi Quyển thì trang nhảy về đầu, mất chỗ đang đứng. 🔴 0 · 🟠 0 · 🟡 2. Mười bảy mục cũ vẫn còn, đều đã có phiếu.

## Sai lệch

### HD-463 · 🟡 · Dời Chương ra khỏi Quyển thì trang nhảy về đầu; nên sửa thiết kế

- **Thiết kế** Hai bảng nói khác nhau. A21 mục 5 (bản chữ dòng 222): «xong việc focus theo ID ở chỗ mới, hoặc tiêu đề khối nếu dòng đã rời danh sách». A20 mục 7 (bản chữ dòng 275), cho Xóa Chương ở cùng danh sách: «xong sang hàng kế».
- **App** Làm đúng A21: focus về tiêu đề «Chương» ở đầu danh sách (`ChapterPanel.svelte:160–162`, `LiveChapters.svelte:449`), nên trang cuộn theo.

| Việc với Chương 24 | Chỗ cuộn trước | Sau | Focus sau |
|---|---|---|---|
| Dời ra ngoài Quyển, 1440 px | 985 | 3 | tiêu đề «Chương» |
| Dời sang Quyển 3, 1100 px | 985 | 3 | tiêu đề «Chương» |
| Lưu trữ, 1440 px | 984 | 984 | ⋯ của dòng kế |

  Sau khi dời, dòng kế (Chương 25 cũ) từ y 494 xuống y 1.423, ngoài khung nhìn. Dời ba Chương cuối của một Quyển dài thì phải cuộn lại từ đầu ba lần.
- **Cách thấy lại** Trang Quyển 2 có 25 Chương, cuộn tới Chương 24, ⋯ › Dời… › Quyển khác › Tiếp › Dời Chương. Thử thêm với Chương 20 sang Quyển mới, kết quả như nhau.
- **Đề xuất** Sửa A21 dòng 222 theo A20: dòng đã rời danh sách thì focus sang dòng kế, hết dòng mới về tiêu đề khối. Cách làm đã có sẵn ở Lưu trữ. Nên ghi vào Phần 3 của P-E91 (dời nhiều Chương) để hai lối giống nhau; trang Truyện không đổi, vì ở đó Chương vẫn còn trên trang (P-E82 ca 9).
- **Phiếu đã dựng** P-B79, P-E02.

### HD-464 · 🟡 · Danh sách chọn Quyển mở cao quá, che cả đầu hộp và dải khung

- **Thiết kế** A21, `.dd-menu` (HTML dòng 30): cao tối đa 340 px, phần dư cuộn bên trong. Tình huống «Nhiều dữ liệu» (bản chữ dòng 205) là 24 Quyển.
- **App** Danh sách cao hết chỗ trống phía trên ô chọn. Với 24 Quyển:

| Cửa sổ | Khung danh sách | Che |
|---|---|---|
| 1440 × 900 | y 8, 426 × 466 px | tên hộp, dòng bước, ô Truyện, một đoạn dải khung |
| 1440 × 1080 | y 8, 426 × 556 px | như trên |

  Ở 1100 px, có Quyển tên 79 ký tự, danh sách rộng thêm (phần rộng là HD-239) nên phủ cả nút Ẩn và Phóng to của cửa sổ. `placement.ts:58–63` chỉ giới hạn theo cửa sổ với lề 8 px.
- **Cách thấy lại** Truyện có 24 Quyển, trang Quyển bất kỳ, ⋯ của Chương › Dời… › bấm ô Quyển.
- **Đề xuất** Giới hạn 340 px trong `Dropdown` dùng chung, và không đặt lớp nổi lên dải khung 36 px. Nên vào P-F42 hàng 6c, hàng này mới chỉ giới hạn bề rộng 420 px.
- **Phiếu đã dựng** P-B07 (`Dropdown`), P-B79 (hộp Dời).

## Đã khớp

- **Chương mới:** từ Quyển 1 ra Chương 7, đứng cuối Quyển 1, thông báo «Đã tạo Chương 7. 28 chương sau đổi số.»; quay lại rồi bấm lần nữa thì mở lại Chương trống đó, không tạo thêm.
- **Hộp Dời:** hai bước, câu chữ như A21; «+ Quyển mới…» luôn có, lọc được bằng ô lọc khi có 24 Quyển; Hoàn tác trả Chương về, bỏ Quyển mới, focus về ⋯ của Chương.
- **Vị trí đã đổi:** dải báo, «Dời Chương» mờ, có «Xem trước lại».
- **Lên, kéo thả:** hộp thứ tự kể nêu đủ dòng đổi số; đường chèn «Sau Chương 12 · Cầu Bến Gió»; Esc về ⋯.
- **Nhãn:** sáu nhãn, đổi xong focus ở lại nhãn, có Hoàn tác.
- **Dải khung và tên cửa sổ:** «Mùa gió chướng · Gió chướng», đổi ngay khi đổi tên Quyển. Khác A21 («Thư viện · … · Quyển 2») nhưng P-F63 và TL (30/12) đã chốt, cả chữ «Chưa đặt tên» khi Quyển không có tên.
- **Câu trống của Bản thảo:** «Chưa có bài nào để ngoài Chương.» như P-F70 ca 8.
- Không cuộn ngang ở 760, 1100, 1440, 1920 px. Tab theo đúng thứ tự nhìn.

**Nợ hình nay đã xem** (Chromium, chưa thay cho lượt duyệt trên Windows):

- P-A96: «+ Quyển mới…» ở hộp Dời và thông báo đổi số, Sáng 1440 px: khớp kiểu có sẵn.
- P-E02: danh sách Chương, hộp Dời khi vị trí đổi; Tương phản cao giả lập còn đủ viền. Chiều cao danh sách chọn lệch (HD-464).
- P-F06: dòng «Ngoài Quyển» xen giữa ở Sáng 1100 px: khớp.

**Thấy nhưng không ghi thành mục:**

- Ô Quyển, Vị trí lặp nhãn («Quyển» rồi «Quyển: Quyển 1…»): chỗ lệch P-B79 đã ghi.
- «Tạo Chương từ bản thảo» chưa có Hoàn tác: P-G44.
- Cửa sổ 1920 px nội dung dừng ở 1.116 px: P-E91 ca 9.

## Mục cũ của màn này

| Mã | Nay | Ghi chú |
|---|---|---|
| HD-24, HD-26, HD-28, HD-29, HD-30, HD-31, HD-32 | còn | P-E91, P-E82 (phần «Viết tiếp», mô tả); đang chờ P-T25. Tên Chương 16 px gạch chân, dòng cao 53 px, bìa 216 × 324 px như cũ |
| HD-25 | còn | dải khung nay có tên Quyển, không có số; trang cũng chưa có số |
| HD-27 | còn | chỉ đọc: chưa có dải báo, vẫn câu nhỏ cạnh «+ Bản thảo» |
| HD-33 | còn | «Thử lại» đọc được rồi mà focus ở `body` |
| HD-307 | còn | Lưu trữ Quyển › «Xem trong Lưu trữ» › Lùi: vẫn «Có thể nó đã bị xóa.»; P-A95 nhận được ngay |
| HD-308 | còn | P-A95 |
| HD-309 | còn | ⋯ của Chương: Mở, Dời…, Lên, Xuống, Lưu trữ; P-E82 ca 14 |
| HD-310 | còn | ô bìa không viền ở Tương phản cao; P-F42 |
| HD-459 | còn ở trang này | mở Chương 28 rồi bấm «←»: cuộn 1.114 → 0; P-E91 hàng 10 |
| HD-460 | còn ở trang này | dời xong mà đọc lại lỗi: cả trang chỉ còn «Quyển» và thẻ lỗi; P-E91 hàng 10 |
| HD-462 | còn ở trang này | kho bị khóa chỉ có «Thử lại»; P-E91 hàng 10 |

# Đối chiếu giao diện · Wiki: danh sách và trang hồ sơ (lượt ba) · 02/01/2027 02:13 (UTC+07:00)

- **Main** 5919d978045d55e7b514b2a2363179e47037493f
- **Chuẩn dùng** theo bản sao: A9 mục 3; A11 mục 3, 4; A15 mục 1, 2; A28 mục 5, 6. Phiên này không đọc được canvas gốc (canvas thuộc tổ chức khác, phiên không có lệnh đọc).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu. Trọng tâm là phần mới từ 31/12 18:10: hàng «Tag» và bộ lọc Tag (P-F17), dòng «Nguồn:» (P-K20), dòng «Tên theo ngôn ngữ» và hộp Thêm mở từ hồ sơ (P-F76 Phần 2).
  - 1440 × 900 Sáng, 1100 × 900 Sáng và Tối, 1100 × 700 (menu tag). Viền nút «Thêm…» đo ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối. Tương phản cao giả lập bằng `forcedColors`.
  - Tình huống: đủ dữ liệu, kho rỗng, kho bận (danh sách, nguồn, tên theo ngôn ngữ, gắn tag), đọc nguồn chậm, chỉ đọc, Wiki tắt, hồ sơ ở Lưu trữ, Dùng chung trong danh sách, Truyện chưa đặt tên, 47 tag, 20 tag một hồ sơ, tên tag 108 ký tự.
  - Đã mở: menu «Thêm tag…», hộp «Tạo tag», bộ lọc Tag, hộp «Thêm thuật ngữ», trang Thuật ngữ từ một dòng tên, hồ sơ ở khung bên của Soạn thảo.
  - Bàn phím: Tab cả trang, Enter, Esc, End, gõ chữ trong menu, chỗ con trỏ về khi đóng hộp, bỏ tag, Hoàn tác, Thử lại.
- **Chưa xem** Windows/WebView2; Telex thật; lõi thật; bấm «Nguồn» tới bài; danh sách đang tải; lối «Tìm trong Wiki» bấm từ Tìm kiếm (chỉ mở thẳng `?q=`).
- **Tóm tắt** Đáng sửa nhất: bấm một tag ở hồ sơ thì ra một trang không tiêu đề, không hàng tab, không nút về (HD-516). 🔴 0 · 🟠 4 · 🟡 2. Mục cũ còn nguyên vì P-F54 `san_sang`, chưa ai nhận.

## Sai lệch

Số dòng của A11, A28 là bản chữ ở `docs/thiet-ke/van-ban/`. Tệp app ở `app/src/lib/features/wiki-browse/` nếu không ghi khác. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

### HD-516 · 🟠 · Bấm một tag ở hồ sơ: ra trang Wiki trơ, không tab, không nút về hồ sơ

- **Thiết kế** Wiki là một tab của Thư viện; P-F97 ca 7b đã chốt các lối mở Wiki phải vào Thư viện ở đúng tab, có tiêu đề và hàng tab. Hợp đồng P-F17 ghi bấm tag thì «về danh sách đã lọc».
- **App** Thư viện › Wiki › Hạnh, bấm viên tag «Phe Bến Gió»: địa chỉ thành `#/p/wiki`, lọc đúng một hồ sơ, nhưng 0 tab, 0 tiêu đề `h1`, 0 nút «Quay lại». Con trỏ ở khung trang, không ở danh sách hay ô lọc. Muốn về Hạnh thì phải bấm lại hàng của Hạnh.
- **Nguyên nhân** `WikiProfileView.svelte:274–284` mở màn riêng `wiki`, cùng đường với lệnh «Mở Wiki» (HD-441).
- **Cách thấy lại** Thư viện › Wiki › một hồ sơ, «Thêm tag…» › «Tạo tag mới…», rồi bấm chữ trên viên tag. Thấy ở Sáng 1440 (chuột) và Tối 1100 (bàn phím).
- **Đề xuất** Thêm lối này vào P-F97 ca 7b: mở Thư viện ở tab Wiki đã lọc, Lùi thì về hồ sơ. Hàng 16 của P-F94 (gõ «#tag» ở Bảng lệnh) sẽ dùng cùng đích, nên sửa một chỗ. Chưa phiếu nào kể lối này.
- **Phiếu đã dựng** P-F17.

### HD-517 · 🟠 · Hồ sơ của Truyện chưa đặt tên: chỗ ghi tên Truyện để trắng

- **Thiết kế** Không bảng nào vẽ ca này cho Wiki. B1 dòng 24 ghi «Chưa đặt tên» cho nháp; app đã có câu «Truyện chưa đặt tên» ở Thư viện và ở tiêu đề cửa sổ.
- **App** «+ Tạo Truyện» cho ra Truyện chưa có tên, nên đây là ca đầu tiên tác giả mới gặp. Bốn chỗ trắng:
  - hàng ở danh sách: cột nơi chứa trống;
  - Tổng quan: «Phạm vi» không có gì bên phải, cả ở trang và ở khung bên Soạn thảo;
  - trang tạo: nút ghi «Thuộc về:» rồi trống;
  - danh sách của nút đó có một dòng trắng giữa «Dùng chung» và «Mùa gió chướng».
- **Nguyên nhân** `live.ts:44` chỉ thay khi tên là `null`; tên của Truyện mới là chuỗi rỗng. `labels.ts:9–13` in thẳng.
- **Cách thấy lại** «+ Tạo Truyện», rồi mở `#/p/wiki-new`. Hàng và trang: một hồ sơ thuộc Truyện đó.
- **Đề xuất** Một hàm tên Truyện dùng chung, trống thì «Truyện chưa đặt tên». Cùng loại HD-234, HD-416. Chưa có phiếu cho Wiki; nên vào P-F54.
- **Phiếu đã dựng** P-B65, P-E05.

### HD-518 · 🟠 · «Thêm tag…» là một menu dài không có ô lọc, «Tạo tag mới…» nằm ngoài khung nhìn

- **Thiết kế** A11 dòng 82: menu trên 7 lựa chọn có ô lọc ở đầu. Dòng 14 lấy chính «Thẻ» làm ví dụ cho popover có ô lọc, 320 × tối đa 420 px. Mục 4: không khớp thì đề xuất «tạo mới đúng tên đang gõ».
- **App** Truyện có 47 tag: nội dung menu cao 1.449 px, thấy khoảng 20 mục, không ô lọc. Gõ «nhóm số 3» chỉ nhảy theo từng chữ rồi dừng ở «Cần tả thêm». Với 30 tag ở cửa sổ cao 700 px, «Tạo tag mới…» ở y 1.179, phải cuộn mới thấy. Bộ lọc Tag ở danh sách, cùng bộ tên đó, lại có ô «Gõ để lọc…» và gõ thì ra đúng.
- **Về chốt cũ** P-F17 chọn «menu các tag đang có, cuối menu là Tạo tag mới…» theo Ý tưởng, nhưng không nói gì về ô lọc, và đặt 100 tag trong miền. Đây không phải đòi bỏ lựa chọn đó.
- **Cách thấy lại** 40 hồ sơ, mỗi hồ sơ một tag, mở hồ sơ khác, «Thêm tag…». Thấy ở Sáng 1440 × 900 và 1100 × 700.
- **Đề xuất** Dùng lối có ô lọc của `Dropdown`; đang gõ tên chưa có thì dòng cuối là «Tạo tag «…»», gắn luôn, bớt được hộp thứ hai. Từ 7 tag trở xuống giữ như nay. Menu của Ý tưởng dùng cùng thành phần (`IdeaDetail.svelte:221`, chưa chạy thử lượt này), nên sửa cả hai. Chưa có phiếu; nên vào P-F54 hoặc P-F45.
- **Phiếu đã dựng** P-F17 (`ProfileTags.svelte:89`).

### HD-519 · 🟠 · Thêm tên theo ngôn ngữ: con trỏ vào «Ngôn ngữ gốc», không vào ô để gõ

- **Thiết kế** A28 dòng 148: «Hộp mở, focus Gốc». Dòng 124: khi Gốc đã điền sẵn thì việc còn lại là «gõ Đích, Enter».
- **App** Mở từ hồ sơ (Chợ Nổi, Bà Tư, Kiếm Tâm): con trỏ ở dropdown «Ngôn ngữ gốc». Thứ tự Tab là Ngôn ngữ gốc, Ngôn ngữ đích, Gốc, Đích, nên phải Tab ba lần mới gõ được tên. Mở cùng hộp từ màn Thuật ngữ thì con trỏ vào một ô nhập, như ý định ghi ở mã («tác giả cần gõ ngay», `translation-terms/TermDialog.svelte:175–178`).
- **Cách thấy lại** `?terms=design#/p/wiki-profile?id=…066`, «Thêm…». Bốn lần mở đều vậy.
- **Đề xuất** Gốc đã điền sẵn thì con trỏ vào thẳng Đích; chưa điền thì vào Gốc như A28. Chưa có phiếu; nên vào P-F54 Phần 2.
- **Phiếu đã dựng** P-F76 (Phần 2).

### HD-520 · 🟡 · «Thử lại» ở dòng Nguồn và Tên theo ngôn ngữ xong thì con trỏ về `body`

- **Thiết kế** A11 mục 4 «Bàn phím đầy đủ»: trả con trỏ về nút đã mở. Hàng 6 của P-F54 đã chốt cho chính trang này: đọc xong thì về tiêu đề.
- **App** Kho bận ở `wikiCitationList` hoặc `trTermList`: bấm «Thử lại», đọc được, nút biến mất và con trỏ về `body`. Thấy ở cả hai dòng, Sáng và Tối (`ProfileSources.svelte:50`, `LanguageNames.svelte:76`).
- **Đề xuất** Về tên hồ sơ, hoặc về mục đầu của dòng vừa đọc. Nên vào hàng 6 của P-F54, vì hàng đó viết trước khi có hai dòng này.
- **Phiếu đã dựng** P-K20, P-F76.

### HD-521 · 🟡 · Năm chỗ nhỏ ở đầu hồ sơ

| Chỗ | Nên | App |
|---|---|---|
| Dòng «Nguồn:» đọc sau | không đẩy nội dung, như P-E79 | hiện sau khi trang đã vẽ: hàng Tag và mọi thẻ tụt 30 px (y 199 thành 229) |
| Mép trái hai dòng liền nhau | thẳng nhau | «Nguồn:» ở x 192, «Tag» ở x 204; chữ 14 px và 12,5 px |
| «Thêm tag…» khi chỉ đọc hay Wiki tắt | cùng nút, mờ đi | đổi sang nút khác cỡ: rộng 93 thành 110 px, chữ 12,5 thành 14 px đậm hơn |
| Viền nút «Thêm…» của Tên theo ngôn ngữ | từ 3 : 1, như P-E55 chốt cho nút phụ | nét đứt 1,29 đến 1,35 : 1 ở bốn chủ đề sáng, 1,60 : 1 ở Tối |
| Viên tag ở Tương phản cao | thấy ranh giới từng viên | nền bị hệ thống bỏ, không có viền: chỉ còn chữ rời và dấu × |

- **Đề xuất** Nhớ nguồn theo phiên hoặc vẽ cùng lượt với trang; hai dòng dùng chung lề và cỡ chữ; nút mờ giữ kiểu của `MenuButton`; hai viền dùng màu viền nút. Nên vào P-F54 hàng 18.
- **Phiếu đã dựng** P-K20, P-F17, P-F76.

## Đã khớp

- **Tag:** hàng ngay dưới tên như hợp đồng; viên 24 px, nút × vùng bấm 24 × 24 px; tag của hồ sơ đã gộp mờ, ghi «từ hồ sơ đã gộp», không có nút bỏ. Bỏ tag có Hoàn tác, con trỏ về chữ «Tag». Gắn lỗi có thông báo kèm «Thử lại», con trỏ về «Thêm tag…». Hai mươi tag, tên dài xuống dòng gọn ở 1.100 px.
- **Hộp «Tạo tag»:** con trỏ vào ô tên, rộng 420 px, bo 14 px, Esc về «Thêm tag…».
- **Bộ lọc Tag:** chỉ hiện khi có tag, «Bến Gió» và «bến gió» là một mục, có ô lọc.
- **Nguồn:** bốn dạng (đoạn, đoạn đã đổi, ở Lưu trữ, một ý tưởng) đọc rõ; dẫn được thì gạch chân, không thì là chữ.
- **Tên theo ngôn ngữ:** mỗi cách dịch một dòng, kèm trạng thái; bấm thì mở đúng mục ở Thuật ngữ, «Quay lại» về hồ sơ, con trỏ vào tên. «Chưa có», hồ sơ ở Lưu trữ, chỉ đọc đều có chữ giải thích. Hộp Thêm đóng thì con trỏ về «Thêm…»; tên khác ở Wiki có sẵn để bấm.
- **Khung bên của Soạn thảo:** Nguồn và Tag là chữ, không có nút, đúng bàn giao P-K20, P-F17.
- **Nợ hình** đã xem trên Chromium. P-F17: khớp, trừ HD-516, HD-518, HD-521. P-F76 Phần 2: khớp, trừ HD-519 đến HD-521. P-K20: khớp, trừ HD-520, HD-521. Cả ba chưa xem trên WebView2 và chưa đủ sáu chủ đề.
- **Đã có phiếu hay đã chốt, không ghi:** «Nguồn» mới mở Chương, chưa nhảy tới đoạn (P-F29); gắn, gỡ nguồn (P-F53); bỏ tag của hồ sơ đã gộp (P-K22 ca 7c); màu tag, trang quản lý tag (ngoài miền P-F17); mở đúng mục thay vì tab lọc theo hồ sơ (nợ hình P-F76).

## Mục cũ của màn này

P-F54 chưa làm nên gần như mọi mục của hai lượt trước còn nguyên.

- **Đo lại, còn:** HD-147, HD-148, HD-150 (không khớp vẫn không có «Bỏ lọc», Esc giữ chữ), HD-151 (hàng đầu của trang 2 ở y −461), HD-154, ngày xuống hai dòng và dấu Lưu trữ của HD-156, HD-376, HD-377, HD-378, HD-381, viền «Soạn» của HD-382 (chỉ nhìn ảnh).
- **HD-155 đã sửa** (P-K20): dòng nơi chứa nay là «Phạm vi», «Nguồn:» chỉ còn nghĩa căn cứ. Hàng 9 của P-F54 còn đòi chữ «Thuộc về: …»; TL nên bỏ hàng đó hoặc chọn một chữ.
- **Chưa đo lại:** HD-149, HD-152, HD-153, HD-375, HD-379, HD-380.

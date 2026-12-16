# P-T12 · Cài đặt còn lại

[Mẫu HTML tự chứa](../mau/P-T12/cai-dat.html). Dải trên cùng mở các trạng thái của mẫu và thử sáu chế độ màu. Dữ liệu mẫu là tạm. B4 cung cấp các lối gọi danh mục mặc định và lịch sử; ở đây vẽ màn đích của hai lối gọi đó. Cài đặt của Truyện/Quyển hiện có đi qua Công cụ và kiểm tra, theo P-T11.

## 1. Danh mục Cài đặt và Bộ định dạng vai trò

### Màn Cài đặt và kết quả tìm

1. **Màn** · Chung và kết quả tìm, P10b, phạm vi máy, ứng dụng hoặc Truyện mới theo hàng. [Chung](../mau/P-T12/cai-dat.html?man=general).
2. **Lối vào và lối ra** · Cài đặt trên thanh điều hướng hoặc Ctrl+, (1), mở Chung. Cả hai đặt focus vào ô tìm. Gõ tên, mô tả, giá trị hoặc phím (thao tác 2), kết quả hiện hàng gốc và hiện nhóm. Nếu ô đã mở, bấm ô đang ngoài focus rồi gõ cũng ≤2. Chọn giá trị là thao tác thay đổi riêng. Xóa truy vấn giữ focus ô tìm; Esc khi có truy vấn xóa truy vấn, Esc tiếp hoặc “Trở lại Chương 12” (1) về đúng nơi gọi, giữ tab, vị trí cuộn, lựa chọn và focus. Các ô tìm đều nhường phím cho bộ gõ đang ghép.
3. **Bố cục** · Thanh trái là nhóm; bên phải theo thứ tự tiêu đề, tìm, kết quả hoặc các hàng. Hàng gồm nhãn, mô tả một câu, phạm vi nếu khác mặc định trên máy, giá trị, ↺ khi đã đổi. Nhãn phạm vi ở kết quả theo hàng gốc. Mục đọc giữ kiểu hàng và giá trị chữ. Điều khiển đổi ngay, không có nút Lưu. 1100 px giữ hai cột, cuộn nội dung dọc.
4. **Tái dùng** · Navbar, TextField, Button, Switch, Checkbox, Dropdown và mẫu dòng A1.1. **Mới** · Kết quả tìm cài đặt đổi tại chỗ. Kết quả thiết lập trong B4 trỏ sang phần tương ứng; những hàng đó xuất hiện dưới dạng tên và đường dẫn trong mẫu, thao tác đích thuộc B4.
5. **Bảng tương tác** · Dùng các hàng “Quay lại”, “Nhóm”, “Tìm”, “Thiết lập”, “Đặt lại”, “Hoàn tác” ở bảng chung.
6. **Phím mới** · Không thêm. Ctrl+, đã có trong §A6, A1.2 #11.
7. **Trạng thái** · Bình thường “Đã lưu trên máy”; lần đầu “Bạn đang dùng các giá trị mặc định”; tìm trống “Không tìm thấy cài đặt. Thử tên khác hoặc xóa từ tìm”; tải “Đang cập nhật kết quả…”; lỗi giữ giá trị cũ, báo “Chưa lưu được” và Thử lại; kho khóa hoặc chỉ đọc vẫn chỉnh được thiết lập máy, giữ quyền đọc các hàng theo kho; ẩn mục đã tắt và nêu “Cần …” tại thiết lập phụ thuộc còn hiện. Tên dài xuống dòng; kết quả dài cuộn trong nội dung. Sáu chế độ màu dùng cùng token và focus.
8. **Chỉ số** · Chung và Tìm trong bảng F4 ở cuối. Tìm và thấy một hàng trong 2 thao tác. 0 lối cụt, ít nhất 24 px.
9. **Đối chiếu dữ liệu** · Ngôn ngữ, chủ đề, cỡ thanh, thanh cuộn và giá trị biểu diễn lấy từ `danh_muc_ma.toml` [setting.local], đọc/ghi bằng `cfg_local_get`/`cfg_local_set`. Tên/mô tả lấy danh mục dịch, không đọc dữ liệu người viết. Cần chốt nguồn danh mục cho ngày/số, múi giờ, chuyển động, tên nhóm kết quả B4 và chữ của các tùy chọn chưa có khóa.

| Phạm vi P10b | Hàng hoặc nơi đọc |
|---|---|
| Giao diện | Chung (ngôn ngữ giao diện, ngày và số, múi giờ, chủ đề, chuyển động, thanh cuộn); Thanh (điều hướng, trạng thái); Giao diện › Soạn thảo (lệnh ghim, thứ tự cột, bố cục tab/khung); Giao diện › Thư viện (kiểu xem, số mục mỗi trang). Kiểu trình bày vùng viết nằm ở Soạn thảo › Vùng viết theo A1.2 #6. |
| Soạn thảo | Vùng viết (phông, cỡ, giãn, chiều rộng, chế độ mở, giấy/lề/chân trang, tự lưu, dấu ngoặc/ba chấm, chính tả, đơn vị đếm, mục tiêu Chương); màn Bộ định dạng vai trò riêng. |
| Phím tắt và Trợ giúp | Phím tắt; Trợ giúp (cập nhật, thống kê ẩn danh, trợ giúp ngoại tuyến, giấy phép). Chưa có đầu nhận thống kê thì chú thích chỉ đọc. Phiếu này vẽ hai màn đọc ngoại tuyến. |
| Truyện mới | Bộ khởi đầu, mức, quy tắc rà, ngôn ngữ tài liệu đặt tại B4/P-T11; mở màn chỉnh thẻ Wiki và loại cảnh từ lối gọi đã có. |
| Vận hành | Kho/chuyển kho, sao lưu, ghi hoạt động, chỉ mục khi rảnh thuộc B4. Mẫu này bổ sung lối xem lịch sử và hộp xuất từ lối gọi hiện có. |

### Màn Bộ định dạng vai trò

1. **Màn** · A14/A1.2 hàng ghép 18, mặc định cho Truyện mới. [Mẫu](../mau/P-T12/cai-dat.html?man=roles).
2. **Lối vào và lối ra** · Cài đặt › Soạn thảo › Bộ định dạng vai trò (3), hoặc tìm tên (2 để thấy, 3 để mở). Esc về nhóm Soạn thảo và focus hàng Bộ định dạng (1); khi mở từ kết quả tìm thì giữ truy vấn. Từ cấu hình Truyện/bản thảo và bản dịch dùng cùng mẫu theo phạm vi do nơi gọi cung cấp, không đổi giá trị mặc định của Truyện mới.
3. **Bố cục** · Chọn bộ trên cùng, chọn từ bốn bộ A14 và “Tự đặt”. Bảng ký hiệu có Bật, Ký hiệu, Nhận diện khi, Vai trò, Trong mẫu; chi tiết ngoặc kép thu dưới bảng. Đoạn thử bên phải. Vai trò tự đặt có tên và nhóm; vai trò gốc giữ nhóm. 1100 px giữ cột, bảng cuộn nội bộ. 11 ký hiệu lấy từ A14; gạch nối, giờ, km/h và * đơn lẻ đi qua luật loại trừ. Gán tay ưu tiên bao ngoài rồi tới ký hiệu bên trong.
4. **Tái dùng** · A14, TextField, Checkbox, Dropdown, A11 Dialog. **Mới** · Bảng thử bộ định dạng vai trò dành cho mặc định và cấu hình Truyện.
5. **Bảng tương tác** · Các hàng “Thiết lập”, “Quay lại”, “Hoàn tác”, “Thu gọn”, “Đoạn thử”, “Vai trò”.

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Đoạn thử, Vì sao?, Câu thoại/Trong câu | Đặt con trỏ; bấm vùng hoặc Vì sao? đọc luật; bấm câu trả lời thử · — · — · — | Chữ luật hiện khi rê/focus vùng thử | Tab tới vùng và nút, Enter mở luật/áp lựa chọn | Tỉ lệ và luật ở cùng khối, tiêu chí chưa chắc hiện cạnh đoạn | Toast Hoàn tác khi đổi cách phân loại mẫu |
| Thêm vai trò, tên, nhóm | Mở form, gõ tên, chọn nhóm, Áp dụng · — · — · — | Focus tên khi mở, trả về nút khi đóng | Tab, Enter áp dụng khi tên hợp lệ, Esc hủy | Tên trùng báo dưới ô, vai trò xuất hiện sau khi áp | Hoàn tác cả lần thêm |
| Chọn bộ hoặc sửa luật | Chọn bộ, đổi công tắc, vai trò hoặc ngưỡng · — · — · — | Thấy nhóm và luật đang chọn | Tab, ↑↓ và Enter tại menu, Space tại công tắc | Tính lại tại chỗ; sửa bộ hiện thành Tự đặt. Giữ nhãn gán tay và câu trả lời đã chốt | Hoàn tác cả lần đổi bộ hoặc từng thay đổi |

6. **Phím mới** · Không thêm. §A6; Enter, Esc, mũi tên nhường Telex/VNI khi ghép.
7. **Trạng thái** · “Chưa có vai trò tự đặt”, “Chưa có kết quả thử”, “Đang tính lại…”, “Không tính lại được. Thử lại”; vẫn thấy quy tắc/đoạn thử khi chỉ đọc, cho thử văn bản mà không ghi kho. Khi Kiểm tra tắt không hiện lối từ vùng viết tới kết quả. Đủ vai trò dài nhờ dropdown cuộn. Sáu chế độ màu như Chung.
8. **Chỉ số** · A14 ký hiệu và xem trước có hai mốc F4 riêng, xem bảng đo. Mở trong 3, 0 lối cụt.
9. **Đối chiếu dữ liệu** · A14 §§1–6 quy định bộ, vai trò, mức ưu tiên, phân nhóm, và trường hợp “chưa chắc”. Cần chốt khóa cấu hình và phiên bản quy tắc, quyền ghi đè theo bản thảo/bản dịch, nguồn mốc ngưỡng mặc định và hợp đồng trả kết quả theo vùng. Các số trong mẫu là dữ liệu thị giác tạm.

## 2. Thành phần văn bản

1. **Màn** · Kiểm tra › Thành phần văn bản, A14, phạm vi Doc và revision đang mở. [Mẫu](../mau/P-T12/cai-dat.html?man=text).
2. **Lối vào và lối ra** · Cột công cụ › Kiểm tra › Thành phần văn bản (3). Trở lại Kiểm tra hoặc Esc (1), trả focus dòng Thành phần văn bản; Đến đoạn (1) đưa focus đến neo đúng bản đang xem, F6 quay vòng vùng.
3. **Bố cục** · Khung Kiểm tra, tỉ lệ/độ phủ phía trên, danh sách cần xem phía dưới. Tên bản và trạng thái đọc cạnh tiêu đề. Màn hẹp khung bám cạnh trong không gian Soạn thảo; dòng cần xem xếp dọc.
4. **Tái dùng** · A14 phần 4, Tabs, Button, Dropdown, EmptyState, mẫu khung trượt A11.
5. **Bảng tương tác** · Thêm vào bảng chung:

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Vì sao?, Đến đoạn | Mở luật cạnh vùng hoặc chuyển focus tới neo · — · — · — | Cùng chú thích vai trò và luật | Tab, Enter; Esc đóng giải thích; F6 giữa các vùng | Tô vùng và dùng đúng revision. Neo mất thì hiện Cần gắn lại, giữ khung hiện tại | — |
| Gán vai trò | Mở bộ chọn, áp cho vùng · — · — · — | Focus mục đang chọn, về nút khi đóng | ↑↓, Enter, Esc và Tab theo bộ chọn | Tính lại hai mẫu số; lỗi giữ nhãn trước, báo lỗi tại vùng | Hoàn tác lượt gán |
| Tô vai trò khi rà | Bật/tắt tô ngay trong vùng viết · — · — · — | Chú giải chữ đi cùng màu | Space/Enter trên nút | Đổi trạng thái và tên hành động; tài liệu nguồn giữ nguyên | Bấm lại |

6. **Phím mới** · Không thêm, §A6 và quy tắc bộ gõ chung.
7. **Trạng thái** · “Chưa có kết quả. Gán vai trò cho một đoạn để bắt đầu”; lọc “Không có vùng cần xem”; “Đang cập nhật”, ghi revision cũ cho tới khi kết quả mới sẵn; “Chưa tính lại được. Thử lại”; chỉ đọc mở xem luật/neo và ẩn gán; tắt Kiểm tra thì ẩn lối; đông vùng cuộn có tên tiếng Việt dài. Sáu chế độ màu.
8. **Chỉ số** · Bảng F4 ở cuối. Luồng vào 3, 0 lối cụt.
9. **Đối chiếu dữ liệu** · 09 354–362: tỉ lệ chia trên phần đã phân loại. Độ phủ chia trên toàn phần thuộc phạm vi, bỏ ghi chú tác giả. Cơ bản tính nhãn đã gán; Nâng cao mới gợi ý. Cần chốt trường neo đoạn con, kết quả theo revision, tên hợp đồng đọc, và mã lỗi đặc thù.

## 3. Thẻ Wiki và loại cảnh mặc định

1. **Màn** · Danh mục mặc định, hai mặt Thẻ Wiki / Loại cảnh, phạm vi Truyện mới. [Mẫu](../mau/P-T12/cai-dat.html?man=tags).
2. **Lối vào và lối ra** · Từ nơi gọi trong B4 theo danh mục (4 từ thanh điều hướng), hoặc Cài đặt › gõ tìm › Mở (3). Nút nhóm đổi mặt (1). Đóng hoặc Esc (1) về hàng đã gọi, giữ truy vấn. Tên danh mục tra ngay được khi dùng ô tìm (2).
3. **Bố cục** · Hai nút đoạn. Bốn cột Tên, Màu, Hiển thị, Thao tác. Tên gốc đọc được, chỉ đổi màu hoặc ẩn với thẻ Wiki gốc; mục tự đặt có đổi tên và bỏ. Một nút chính Thêm…; cuộn dọc.
4. **Tái dùng** · T4 §§2–3, Dropdown, TextField, Button, Switch. **Mới** · Bảng sửa danh mục mặc định dùng chung cho hai mặt.
5. **Bảng tương tác** · “Thiết lập”, “Quay lại”, “Hoàn tác” dùng chung.

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Nhóm, màu, hiện | Đổi nhóm/giá trị · — · — · — | Vẫn hiện giá trị chữ; focus theo hàng | Space hoặc Enter, ↑↓ trong dropdown | Áp ngay, lỗi màu thiếu tương phản ở hàng | Quay lại giá trị trước |
| Thêm/Đổi tên, Tên, Áp dụng/Hủy | Mở form và áp · — · — · — | Focus tên, rồi trả về nút mở | Enter áp tên hợp lệ, Tab tới Hủy, Esc đóng | “Nhập tên khác với các tên đã có” giữ chữ | Hoàn tác lần thêm hoặc đổi |
| Bỏ mục tự đặt | Bấm Bỏ · — · — · — | Hiện với rê và focus cùng hàng | Tab rồi Enter | Mất dòng mặc định và hiện toast Hoàn tác. Truyện hiện có giữ cấu hình | Khôi phục dòng ở vị trí cũ |

6. **Phím mới** · Không thêm, §A6.
7. **Trạng thái** · “Chưa có mục tự đặt”; lọc “Không có mục khớp”; “Đang tải danh mục…”; lỗi giữ danh mục và mở Thử lại; chỉ đọc vẫn xem, ẩn thêm/sửa; Wiki hoặc Timeline tắt ẩn mặt tương ứng; tên dài xuống dòng; sáu chế độ màu.
8. **Chỉ số** · Xem đo F4 ở cuối. Tìm thấy hàng trong 2, mở thẳng trong 3, 0 lối cụt.
9. **Đối chiếu dữ liệu** · P10b 46, T4 19–33 và danh mục `[wiki_type]`, `[tl_scene_type]` cho tên gốc; mặc định Thư viện theo 17 §4.1. Cần chốt nguồn chính xác cho danh mục mặc định tùy chỉnh, bộ màu và cách loại bỏ loại cảnh gốc. Mẫu giữ loại gốc, sửa màu hoặc ẩn.

## 4. Rút mô tả Thư viện, Soạn thảo và Thanh

| Phần đặc tả | Thư viện | Giao diện › Soạn thảo | Thanh |
|---|---|---|---|
| 1. Màn | [Thư viện](../mau/P-T12/cai-dat.html?man=library), dữ liệu máy | [Tab, khung, cột](../mau/P-T12/cai-dat.html?man=studio), dữ liệu máy | [Điều hướng và trạng thái](../mau/P-T12/cai-dat.html?man=bars), dữ liệu máy |
| 2. Lối vào/ra | Cài đặt › Thư viện (2), Esc (1) về nơi gọi | Cài đặt › Giao diện › Soạn thảo (3 nếu tính bấm nhóm Giao diện), Esc (1) về nơi gọi | Cài đặt › Giao diện › Thanh (3), Esc (1) về nơi gọi |
| 3. Bố cục | Kiểu xem, số mục/trang, sắp xếp. Một câu mỗi hàng | Tab/khung trước, lệnh ghim và cột công cụ sau. Câu dài đưa vào chú thích trên nút | Thanh điều hướng và thanh trạng thái hai khối. Kiểu thanh đi theo chủ đề |
| 4. Tái dùng | Dòng A1.1, Dropdown | Dòng A1.1, Switch và Dropdown; ứng dụng tái dùng điều khiển ray | Dòng A1.1, Checkbox, Dropdown. Thanh lấy token theo A1.2 #87 |
| 5. Tương tác | Quay lại, Tìm, Nhóm, Thiết lập, Đặt lại, Hoàn tác (bảng chung) | Như Thư viện; thứ tự cột sửa tại ray hiện có | Như Thư viện; Checkbox cho từng mục trên thanh trạng thái |
| 6. Phím mới | Không, §A6 | Không, §A6, tổ hợp khung theo L3 | Không, §A6 |
| 7. Trạng thái | Mặc định, không khớp tìm, đang cập nhật, lỗi, kho chỉ đọc không chặn tùy chọn máy, nhóm theo mô-đun ẩn, tên dài xuống dòng, sáu chủ đề | Như Thư viện; cột đã tắt ẩn khỏi danh sách đang dùng | Như Thư viện; thanh trạng thái ẩn giữ hiển thị lỗi lưu theo N7 |
| 8. Chỉ số | 36/1.683 → F4 | 37/1.510 → F4 | 41/1.255 → F4 |
| 9. Dữ liệu | `lib.page_size`, mặc định 24 theo danh mục; cần chốt khóa kiểu xem/sắp xếp | `ed.quick_open_target`, `ed.frame_actions`, `ed.restore_tabs`; cần chốt khóa ghim, bố cục, thứ tự | `ui.navbar_size`; cần chốt khóa vị trí và mục thanh trạng thái. Kiểu thanh dùng chủ đề |

## 5. Lịch sử hoạt động chỉ đọc và xuất nhật ký

1. **Màn** · [Lịch sử](../mau/P-T12/cai-dat.html?man=history) theo phạm vi đang xem. “Xuất nhật ký…” mở hộp vừa theo A11, phạm vi mặc định nhật ký cá nhân trên máy. Đây là màn đích từ B4, không sửa nhóm gọi.
2. **Lối vào và lối ra** · Cài đặt › Dữ liệu › Hoạt động › Xem lịch sử (4 theo A0), hoặc Cài đặt › gõ “lịch sử hoạt động” › Mở (3). Xuất mở ở hàng gốc hoặc kết quả tìm (3), hay trong lịch sử (+1). Đóng/Hoàn tất về đúng hàng đã gọi; Esc hủy trước khi ghi.
3. **Bố cục** · Chế độ Chỉ đọc có phạm vi, khoảng chưa đo, bộ lọc và bảng Thời gian/Hoạt động/Trạng thái, giữ ngay cả khi tắt theo dõi. Hộp xuất có phạm vi, danh mục dữ liệu, nơi lưu và phản hồi tại chỗ. Chọn nơi lưu qua hộp Windows. Nếu đích trùng tệp, xác nhận của hộp hệ thống ghi rõ tệp bị ghi đè và đặt Hủy làm mặc định.
4. **Tái dùng** · SelectableList theo hàng đọc, TextField, Dialog, thẻ việc nền và bảng lỗi B4 231–275.
5. **Bảng tương tác** · Thêm vào bảng chung:

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Lọc lịch sử | Focus rồi nhập · — · — · — | Thấy câu lọc và khoảng chưa đo | Tab đến ô, Esc xóa lọc khi đang lọc | Danh sách lọc ngay; không có nút sửa hoặc xóa hàng | Xóa lọc |
| Xuất, chọn nơi lưu, chạy, Hủy | Mở hộp, chọn đích, Xuất hoặc Hủy · — · — · — | Focus nơi lưu, về nút gọi khi đóng | Tab, Enter trên nút an toàn, Esc hủy; Enter không chọn ghi đè | Tiến độ trong hộp, kết quả ở trạng thái và hàng; lỗi tệp dùng câu B4. Chọn khác nếu lỗi quyền/ổ đầy | Hủy trước khi ghi; xác nhận ghi đè nếu cần |

6. **Phím mới** · Không thêm, §A6.
7. **Trạng thái** · “Chưa có hoạt động được ghi”, “Không có hoạt động khớp”, “Đang xuất nhật ký…”, `io.permission` “Máy không cho phép đọc hoặc ghi tệp này” và Chọn thư mục khác, `io.disk_full` theo B4. Chỉ đọc/ghi hoạt động tắt vẫn xem dữ liệu có quyền, hiện “Khoảng chưa đo”; kho khóa thì lỗi và Thử lại. Nhiều phiên cuộn danh sách, sáu chế độ màu.
8. **Chỉ số** · Lịch sử và hộp xuất ở F4. Đường hiếm qua Dữ liệu 4 có đường tìm 3. Số bước xác nhận hệ thống và chọn tệp là thao tác xuất sau khi mở màn.
9. **Đối chiếu dữ liệu** · `journal.enabled`, `journal.span_retention`, `journal.in_backup`, `[n6.journal]`, F9 §§3–4 mô tả dữ liệu. Cần chốt lệnh xuất, định dạng tệp, quyền xuất ở kho chỉ đọc, đích đường dẫn và nguồn đọc khoảng chưa đo; mẫu chỉ mô phỏng xuất.

## 6. Trợ giúp ngoại tuyến và giấy phép

| Phần đặc tả | Trợ giúp và bài ngoại tuyến | Danh sách giấy phép |
|---|---|---|
| 1. Màn | [Trợ giúp](../mau/P-T12/cai-dat.html?man=help), [bài ngoại tuyến](../mau/P-T12/cai-dat.html?man=offline), phạm vi ứng dụng | [Giấy phép](../mau/P-T12/cai-dat.html?man=license), phạm vi ứng dụng |
| 2. Lối vào/ra | Cài đặt › Trợ giúp (2), › Trợ giúp ngoại tuyến (3). Esc về mục gọi (1) | Cài đặt › Trợ giúp › Danh sách giấy phép (3). Esc về hàng giấy phép và giữ focus (1) |
| 3. Bố cục | Trang nhóm, rồi ô lọc, chủ đề và bài đọc | Ô Lọc theo tên, chọn tên, điều khoản cùng khung. 1100 px tự xuống hàng |
| 4. Tái dùng | TextField, SelectableList, mẫu cửa sổ A11 nếu gọi từ lệnh | TextField, SelectableList, mẫu đọc cùng khung |
| 5. Tương tác | Quay lại, Nhóm, Lọc nội trang, Mục đọc | Quay lại, Lọc nội trang, Mục đọc |
| 6. Phím mới | Không, §A6 | Không, §A6 |
| 7. Trạng thái | “Chưa có bài trợ giúp”, “Không có chủ đề khớp”, “Đang mở bài…”, lỗi đọc kèm Quay lại. Đọc độc lập khi kho khóa/mô-đun tắt; bài dài cuộn, sáu chủ đề | “Chưa có danh sách giấy phép”, “Không có tên nào khớp”, “Đang mở giấy phép…”, lỗi đọc kèm Quay lại. Kho khóa vẫn đọc từ gói. Tên dài xuống dòng, sáu chủ đề |
| 8. Chỉ số | F4, tối đa 3 tới nội dung, 0 lối cụt | F4, tối đa 3 tới danh sách, 0 lối cụt |
| 9. Dữ liệu | Cần chốt nguồn bộ trợ giúp bản phát hành và điều khoản cập nhật | Cần chốt nguồn tên, phiên bản và văn bản giấy phép đi kèm bản phát hành |

## 7. Thanh cuộn và kiểu thanh điều hướng

Áp đủ chín phần của màn Chung. Hàng “Thanh cuộn” có Gọn, Hiện khi rê, Ẩn. Lưu `ui.scrollbar` với `thin`, `hover`, `hide`; mặc định `thin`. “Hiện khi rê” hiện khi focus trong vùng cuộn. “Ẩn” vẫn cuộn qua con lăn và bàn phím. Tooltip ↺ ghi “Mặc định: Gọn”. Sáng và Tối dùng thanh đậm; Giấy ấm, Ngà, Đồng cỏ dùng thanh nhạt; Tương phản Windows dùng màu hệ thống. Dòng giải thích ở nhóm Thanh. Kiểu thanh lấy từ chủ đề, không có điều khiển riêng.

## 8. Phím tắt

1. **Màn** · [Phím tắt](../mau/P-T12/cai-dat.html?man=keys), P10b/L3, phạm vi máy.
2. **Lối vào và lối ra** · Cài đặt › Phím tắt (2); thấy qua ô tìm trong 2 thao tác. Khi gán xong, hủy hoặc Esc, focus về nút Đổi/Gán ở dòng. Esc từ danh mục về màn đã gọi Cài đặt (1).
3. **Bố cục** · Bốn nhóm Điều hướng, Tab và khung, Định dạng, Viết và công cụ. Bộ lọc Cần chú ý. Bốn cột Lệnh, Phím, Kiểm với bộ gõ và Thao tác. Capture mở một hộp, không lồng hộp; hiển thị xung đột ngay trong đó.
4. **Tái dùng** · Tabs, Checkbox, TextField, Dialog, EmptyState.
5. **Bảng tương tác** · Dùng Quay lại, Tìm, Nhóm, Lọc nội trang, Hoàn tác và bảng sau.

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Cần chú ý | Lọc dòng chưa gán/chưa kiểm hoặc có cảnh báo · — · — · — | Focus và nhãn trạng thái | Space | Mở kết quả tại chỗ, trống thì hướng dẫn bỏ lọc | Tắt bộ lọc |
| Đổi/Gán, Nhấn tổ hợp | Mở capture và ghi nhận tổ hợp · — · — · — | Focus capture, không chiếm phím khi bộ gõ ghép | Tổ hợp đã nhả, Tab chọn nút, Esc hủy | Cảnh báo lệnh đang trùng. Trùng phím hệ thống/bộ gõ thì từ chối; trùng lệnh thì chọn tổ hợp khác trong mẫu | — |
| Dùng phím/Bỏ phím/Đặt lại | Áp ngay · — · — · — | Nút trả focus về hàng lệnh | Enter/Space trên nút | Hàng đổi giá trị; “Chưa kiểm” với gán riêng; ghi máy kèm Hoàn tác | Khôi phục tổ hợp trước |

6. **Phím mới** · Không thêm, đối chiếu §A6. Phải có Ctrl+, (Cài đặt), Ctrl+Shift+F (Tìm toàn kho); Ctrl+Shift+P (Bảng lệnh), Ctrl+K (Liên kết). Nhóm Tab/khung theo L3 có Ctrl+T, Ctrl+W, Ctrl+Tab, Ctrl+1…9, Ctrl+\, Ctrl+Shift+M, Ctrl+Shift+E, F6, Shift+F6. Khi Telex/VNI ghép, ưu tiên Esc, Enter, mũi tên cho bộ gõ; từ chối AltGr, phím đổi bộ gõ và Alt + chữ truy cập menu.
7. **Trạng thái** · “Không có phím cần chú ý trong nhóm này”, “Đang tải danh mục phím…”, “Chưa lưu được. Thử lại”, chỉ đọc vẫn tra phím. Lệnh mô-đun tắt ẩn khỏi nhóm đang sử dụng. Nhiều lệnh cuộn theo nhóm và kết quả tìm. Sáu chế độ màu.
8. **Chỉ số** · Danh mục và hộp gán trong F4, 2 thao tác vào danh mục, 0 lối cụt.
9. **Đối chiếu dữ liệu** · Tên/phím mặc định từ L3 §10, §A6 và A1.2 #11/#17/#83. Cần chốt nơi lưu gán riêng, nguồn kết quả nghiệm thu bộ gõ và cách xử lý khi muốn thay thế phím của lệnh khác.

## Bảng tương tác dùng chung

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Quay lại | Về nơi gọi · — · — · — | Chú thích nơi sẽ về, focus về đích | Enter/Space, Esc | Giữ lựa chọn và vị trí cuộn | — |
| Nhóm | Mở nhóm · — · — · — | Nhóm đang mở có dấu chọn và chữ | Tab và Enter/Space | Tiêu đề/nhóm đổi, giữ focus ổn định | Chọn nhóm trước |
| Tìm | Focus và nhập · — · — · — | Vòng focus, placeholder khi trống | Gõ; Tab qua kết quả; Esc xóa tìm | Kết quả hiện ngay, báo rỗng tại chỗ | Xóa truy vấn |
| Thiết lập | Chọn/gạt/tăng giảm/mở · — · — · — | Giá trị luôn thấy, vòng focus, chú thích ngắn | Tab, Space/Enter, ↑↓ tại dropdown | Áp ngay, đang ghi tại hàng; giá trị cũ nếu ghi lỗi | Hoàn tác nếu ghi xong, hoặc đổi lại |
| Đặt lại hàng/nhóm | Bấm ↺ hoặc Đặt lại N mục · — · — · — | Chú thích mặc định ở rê/focus | Enter/Space | Đổi về mặc định; đặt lại nhiều hiện danh sách và số sẽ đổi trước khi áp | Hoàn tác một lần cho cả nhóm |
| Thu gọn | Mở/đóng chi tiết · — · — · — | Vòng focus và dấu mở | Enter/Space | Nội dung hiện tại chỗ | Đóng lại |
| Lọc nội trang | Nhập lọc · — · — · — | Focus ô lọc | Tab, nhập, Esc xóa lọc | Báo số hoặc thông báo không khớp | Xóa lọc |
| Mục đọc | Mở bài/điều khoản cùng khung · — · — · — | Focus tiêu đề nội dung; mục chọn có dấu | Enter/Space mở, Tab đọc liên kết hợp lệ | Hiện nội dung cục bộ; lỗi có Quay lại | — |
| Hoàn tác, Thử lại | Bấm nút tương ứng · — · — · — | Cùng nút khi rê/focus | Enter/Space | Khôi phục giá trị hoặc đọc/ghi lại; toast chỉ cho việc đã xong và có thể đảo | — |

## Thay đổi đề nghị cho F1, F2, F4 và F5

F1 thêm điểm từ Cài đặt đến màn tìm, Trợ giúp ngoại tuyến và Giấy phép. Nối Soạn thảo đến Bộ định dạng vai trò; Kiểm tra đến Thành phần văn bản. Hàng mặc định và Hoạt động tại B4 dẫn tới màn đích của phiếu. F2 cập nhật:

| Chức năng | Lối ngắn nhất, số thao tác để tới đích |
|---|---|
| Tìm một thiết lập | Cài đặt hoặc Ctrl+, › nhập tên/mô tả (2 đến hàng). Điều khiển áp ngay ở kết quả |
| Bộ định dạng vai trò | Cài đặt › Soạn thảo › Bộ định dạng vai trò (3) |
| Thành phần văn bản | Cột công cụ › Kiểm tra › Thành phần văn bản (3) |
| Thẻ Wiki, loại cảnh; lịch sử; xuất | Cài đặt hoặc Ctrl+, › nhập tên › Mở/Xuất (3) |
| Trợ giúp ngoại tuyến, giấy phép | Cài đặt › Trợ giúp › mục tương ứng (3) |
| Thanh cuộn; phím tắt | Cài đặt › Chung › điều khiển (hàng có ngay, 2 khi đổi); Cài đặt › Phím tắt (2) |

F4 đo ở 1440 × 900, mỗi hộp mở tính riêng. Ô trống trước là F4 chưa có hàng tương ứng. Đếm chữ thấy trong khung, gồm giá trị hiện tại và tên cột, bỏ dải điều khiển bản mẫu. Lối hiếm và các thao tác thay đổi tách khỏi số bước tới màn.

| Màn | Điều khiển/ký tự trước → sau |
|---|---|
| Chung | 35/1.020 → 21/653 |
| Kết quả cho “thanh cuon” | — → 13/315 |
| Thư viện | 36/1.683 → 17/422 |
| Giao diện › Soạn thảo | 37/1.510 → 19/645 |
| Thanh | 41/1.255 → 18/547 |
| Vùng viết | 34/1.053 → 33/927 |
| Bộ định dạng vai trò | A14 ký hiệu 35/1.988, xem trước 51/1.540 → 28/827 |
| Thành phần văn bản | — → 15/516 |
| Thẻ Wiki và loại cảnh | — → 26/495 |
| Lịch sử | Màn gọi Hoạt động 25/709; màn đọc chưa đo → 13/446 |
| Xuất nhật ký | — → 4/189 |
| Trợ giúp | 21/972 → 12/451 |
| Trợ giúp ngoại tuyến | — → 15/399 |
| Giấy phép | — → 14/427 |
| Phím tắt | 34/1.040 → 24/741 (Tab và khung) |
| Hộp gán phím | — → 4/64 |

F5 N9 cập nhật nhãn **Đã vẽ mẫu** cho danh mục, A14, Thành phần văn bản, thẻ Wiki/loại cảnh, ba màn rút chữ, lịch sử và xuất, trợ giúp/giấy phép, thanh cuộn và phím. Nối từng hàng vào mục 1–8 của tài liệu này để P-T21/TL chép vào canvas.

Đích bấm nhỏ nhất đo được 26 px (nhãn hộp kiểm A14); tối đa bốn cỡ chữ. Khung mở mục Ngoặc kép có 32 điều khiển và 1.017 ký tự.

## Đoạn tra bổ sung

- `tra-cuu-thiet-ke.md` §A1–A7 (9–112), §B (115–168), §C1 (172–204), §D (227–234); PR đăng ký #293, #298.
- Bản chữ `van-ban/`: P10b 8–68; A14 8–54; A1.1 7–41, 82–124; A1.2 quyết định 6–15, 18, 83, 87 và 176–204; L3 95–147; A11 9–22, 78–99; T4 15–34; Trang-thai 7–30; F1 17–67, F2 16–29, F4 15–48, F9 58–78; B4 255–272 để dùng chữ lỗi.
- `A0-Trang-tong.md` 231–264 để xác nhận ô tìm và nút lịch sử/xuất, vì P10b liệt kê chức năng và F4 chỉ có số đo. Dòng dữ liệu F2 HTML 999 và F4 HTML 1026 lọc tên theo phạm vi; A14 HTML 968 lấy tên bốn bộ và 11 ký hiệu mà bản chữ chưa xuất bảng. Phiên bản bản sao trên main tại `ed383b7`.
- Đặc tả 16 183–201, 09 346–365 và 559–577, 17 124–159. `danh_muc_ma.toml` [wiki_type], [tl_scene_type], [setting.scope], [setting.local], [n6.journal]; `lenh_nen_v0.toml` 67–74; `loi.toml` [ma], dòng 20–31.

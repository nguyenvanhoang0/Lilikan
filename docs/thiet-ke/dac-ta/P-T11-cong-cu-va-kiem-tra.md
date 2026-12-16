# P-T11 · Bộ công cụ, Công cụ và kiểm tra

Mẫu tĩnh của N3 theo thứ tự Việc cần vẽ. Các liên kết trong mẫu mở lát cắt trạng thái để chủ dự án xem ngoại tuyến. Phần dưới khung dùng để chuyển lát cắt và thử chủ đề. Tên, trích đoạn và số lượng trong mẫu là dữ liệu tạm.

Nền tham chiếu là bản chép canvas `1797408574-7b73` trên `main` tại `ed383b7`. Mẫu dùng màu, thứ tự đọc và điều khiển của A1.1, A11, A12, T2, T4. Chọn Sáng, Giấy ấm, Ngà, Đồng cỏ hoặc Tối dưới từng mẫu. Tương phản cao ở đây có mẫu minh họa và dùng màu hệ thống trong `forced-colors`. Việc nghiệm thu Telex, VNI, màu hệ thống và DPI trên Windows thuộc lượt dựng.

## Quy ước cho các màn

- Một lần bấm hoặc một phím tắt là một thao tác theo F2. Số ghi «tại» bắt đầu từ màn đã mở. Số F2 bắt đầu từ thanh điều hướng hoặc phím tắt dùng tại màn đang có ngữ cảnh. Nếu phải nhập truy vấn hoặc chọn Quyển khác, tính thêm thao tác.
- Cỡ chữ đếm phần giao diện, bỏ chữ bản văn. Đếm cả thanh điều hướng, dải tiêu đề và chân trạng thái của lát cắt. Đo các lát cắt ở 1440 × 900. Nút, hàng nhãn của hộp kiểm và nút chọn có vùng bấm tối thiểu 28 px × 28 px. Mô tả dài hiện bằng chú thích có thể đọc khi rê hoặc focus. Tên tiếng Việt dài xuống dòng ở tiêu đề, rút bằng dấu ba chấm trong hàng hẹp và có tên đầy đủ khi focus.
- Cửa sổ A11 mở vào trường tìm hay trường nhập đầu tiên. Với hộp xem trước, focus vào tiêu đề hoặc phần đọc trước nút áp. Tab ở trong hộp, Esc đóng. Nếu hộp thay thế một hộp khác, giữ đích gọi ban đầu và trả focus khi đóng. Nếu đích đã biến mất, trả focus theo màn 06. Tab, menu, hàng điều hướng và công tắc dùng mẫu bàn phím sẵn có của thành phần tương ứng. Không hành động theo Esc, Enter hay mũi tên trong lúc IME đang ghép chữ. Chốt phần nhập trước khi đổi quyền sửa, ẩn khung hoặc ghi neo.
- Trong Bảng tương tác, thứ tự chuột là bấm · nhấp đôi · chuột phải · kéo. «—» là không có hành động riêng. Hàng theo tập áp dụng cho từng điều khiển trong tập. Điều hướng không sinh bước hoàn tác. Phản hồi đọc từ vùng trạng thái khi cập nhật và giữ được khi toast biến mất.
- Nguồn lỗi dùng danh mục lỗi hiện hành. Cho `db.busy` hiện «Kho đang bận. Thử lại để tải cấu hình.» tại khối đang đọc. Cho `vault.read_only` hiện «Kho chỉ mở đọc.» và giữ thao tác tra cứu. Nếu đã mất quyền truy cập kho vì `vault.locked`, đưa về hộp lỗi kho «Kho đang được dùng. Đóng chương trình đang mở kho rồi thử lại.» theo mẫu cửa sổ kho. Với `db.disk_full`, giữ bộ đệm và dùng câu «Chưa lưu được. Phần bạn đang viết vẫn được giữ lại trên màn hình.» của Trang-thai. Với `conflict.stale` giữ vùng sửa, dùng bản hiện tại sau khi giải quyết xung đột và tính lại xem trước. Cần chốt ánh xạ khóa dịch trước khi dựng. [Danh mục lỗi](../../phat-trien/hop-dong/loi.toml) · [Trang-thai](../van-ban/Trang-thai.md)

## 01 · Công cụ và kiểm tra

**1. Màn** — A10 · Công cụ và kiểm tra, phạm vi Truyện và Quyển. Cùng cấu trúc cho Truyện mới và mặc định Thư viện. [Quyển](../mau/P-T11/01-cong-cu-va-kiem-tra.html#quyen) · [Truyện](../mau/P-T11/01-cong-cu-va-kiem-tra.html#truyen) · [Mặc định](../mau/P-T11/01-cong-cu-va-kiem-tra.html#mac-dinh)

**2. Lối vào và lối ra**

| Nơi gọi | Thao tác đến đích |
|---|---|
| Truyện hoặc Quyển đang xem › Công cụ và kiểm tra | 1 tại trang. Đường Thư viện từ thanh điều hướng là 3 đến Truyện hoặc 4 đến Quyển. |
| Đang viết trong Quyển › Bảng lệnh › Bộ công cụ của Quyển | 2. Mở thẳng A10 của Quyển chứa Chương đang viết. |
| Công cụ nâng cao › Mở Công cụ và kiểm tra | 1 trong hộp, 3 từ thanh điều hướng Soạn thảo. Đưa focus vào mục Bộ công cụ của Quyển. |
| Gắn đầu, cuối cảnh › Xem mức Timeline | 1 trong bảng gắn cảnh. Đi đến hàng Timeline của Quyển, giữ Chương, cảnh và vùng chọn khi trở lại. |
| Mô-đun chưa bật › Xem cách bật | 1 trong hộp Công cụ nâng cao hoặc tại lời giải thích có đích cụ thể. Đi đến hàng mô-đun trong Tinh chỉnh với đúng phạm vi. |
| Truyện mới › Bộ công cụ | 1 tại Truyện mới. Dùng mặc định đã nhận. Cần chốt điểm mời mở sau lệnh tạo Truyện rỗng. |
| Cài đặt › Dữ liệu › Mặc định cho Truyện mới | 3 từ thanh điều hướng. |

Quay lại hoặc Esc mất 1 thao tác và trả focus về lối gọi. Nếu đang dự thảo đổi bộ, giữ bản áp cũ đến khi bấm Áp. Hủy lượt xem trước quay về bản dự thảo. Sau áp, quay lại đích giữ đúng Chương, nhánh, phiên bản, vị trí cuộn và vùng chọn còn hợp lệ.

**3. Bố cục** — Trang trong khung nội dung. Đầu trang có phạm vi và đường về. Tiếp theo là mục Bộ công cụ, Tinh chỉnh, Mức kiểm tra, Cột công cụ. Bộ công cụ có cách viết và gói đang bật phía trái, lối tới Tinh chỉnh và Bộ công cụ của tôi bên phải. Danh sách đầy đủ 13 gói chỉ hiện khi mở Chọn gói. Quyển kế thừa hiển thị bản tóm tắt và lối mở bản Truyện. Diễn giải nguồn và lối Theo Truyện đặt ngay ở giá trị riêng của Quyển. Mức kiểm tra là mục riêng, có 4 giá trị và diễn giải lưu, quyền và liên kết. Ở 1100 px, các khối và nút cuối vẫn trong khung.

**4. Thành phần tái dùng** — Navbar, Tabs, Button, Checkbox, Dropdown, EmptyState, LoadingState, ErrorState. A12 P6 cho cách viết và mức kiểm tra, A10 cho thứ tự cấu hình, A11 cho Xem trước tác động. **Thành phần mới** là lối mở cấu hình tại đúng mục, dùng lại từ Truyện/Quyển, Công cụ nâng cao, Gắn cảnh, Timeline, Wiki × Timeline. Thuộc A10, đi đến mục và phạm vi cụ thể thay vì chỉ đi đến đầu trang.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Thư viện, Soạn thảo, Tìm kiếm, Cài đặt | Mở vùng tương ứng · — · — · — | Tên và vùng hiện hành | Tab, Enter | Đổi vùng, giữ đích hiện hành | — |
| Bảng lệnh trong điều hướng | Mở danh sách theo ngữ cảnh · — · — · — | Hiện Ctrl+Shift+P | Enter hoặc Ctrl+Shift+P | Focus vào tìm | — |
| Về Truyện, Về Quyển, Quay lại | Trở về nơi gọi · — · — · — | Tên đích đầy đủ | Enter, Esc | Giữ vị trí, trả focus | — |
| Bộ công cụ, Tinh chỉnh, Mức kiểm tra, Cột công cụ | Mở mục cùng đích · — · — · — | Gạch dưới mục chọn, vòng focus | Tab đến nhóm, mũi tên chọn mục, Enter | Vẫn thấy tên phạm vi | — |
| Cách viết, Mức kiểm tra và từng giá trị | Mở, chọn · — · — · — | Hiện mô tả giá trị | Enter/Space mở, ↑↓, Enter chọn, Esc hủy | Tại chỗ, giá trị dự thảo | Hủy dự thảo hoặc hoàn tác lượt áp |
| Chọn gói và từng hộp kiểm gói | Mở danh sách, chọn nhiều · — · — · — | Tên, mô tả gói | Enter mở, Space hộp kiểm | Đổi danh sách gói đang chọn, giữ chỉnh tay | Hủy dự thảo hoặc hoàn tác lượt áp |
| Mở tinh chỉnh, Tinh chỉnh Quyển, Mở bộ công cụ của Truyện, Mở mức của Truyện, Chỉnh riêng Quyển | Mở mục và phạm vi ghi trên nút · — · — · — | Đích đầy đủ | Enter | Tại chỗ, tiêu đề đúng đích | — |
| Chọn bộ đã lưu, Lưu thành bộ của tôi | Mở màn 03b · — · — · — | Giữ tên Truyện/Thư viện trong hộp | Enter | Focus vào tìm hoặc tên bộ | Theo màn 03b |
| Xem trước tác động | Mở màn 07 · — · — · — | Nêu đích áp | Enter | Các nhóm Bật/Tắt/Đổi/Giữ; chưa ghi | Sau áp, Hoàn tác một lượt |
| Thử lại | Đọc lại cùng phạm vi · — · — · — | — | Enter | Tải tại chỗ, giữ đích | — |

**6. Phím mới** — Không. Dùng Bảng lệnh Ctrl+Shift+P đã có, tra §A6.

**7. Trạng thái**

| Ca | Chữ và hành động |
|---|---|
| Bình thường | «Bộ công cụ theo Truyện» ở Quyển kế thừa hoặc «Tinh chỉnh từng công cụ» ở Truyện. |
| Trống lần đầu | «Chưa bật gói nào.» Mở Chọn gói, lấy mặc định hiện hành khi tạo. |
| Trống sau lọc | Lọc ở Tinh chỉnh theo 03a, «Không có mô-đun khớp.» |
| Đang tải, việc nền | «Đang đọc bộ công cụ…»; tiến độ rà sau áp ở 07. |
| Lỗi | «Chưa đọc được bộ công cụ.» và Thử lại với `db.busy`. |
| Chỉ đọc/kho khóa | «Kho chỉ mở đọc.» Chỉ có tóm tắt và lối xem. Kho khóa theo quy ước chung. |
| Mô-đun tắt | Trang còn mở để cấu hình. Lối sử dụng mô-đun tắt theo 06. |
| Nhiều dữ liệu/tên dài | Truyện tên dài ở lát cắt Ten-dai, danh sách đủ gói ở Cac-goi, giữ mỗi mục trong cùng khung. Sáu chế độ màu theo quy ước chung. |

**8. Chỉ số** — F4 A10 trước 2,8 màn, tổng 76 điều khiển và 5.779 ký tự, quy đổi 29 điều khiển và 2.229 ký tự/màn. Sau, lát cắt Quyển 11/363, Truyện 16/427 và mở danh sách gói 28/691. Bộ công cụ Quyển 4–5 → 2 qua Bảng lệnh. Ba lối cụt → 0 trong thiết kế. Đường Thư viện › Truyện › Quyển › Công cụ và kiểm tra vẫn là 4, có đường 2 qua Bảng lệnh.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Tên Truyện, Quyển và phạm vi | `stories.title`, `volumes.title` và quan hệ Truyện–Quyển. |
| Mức hiệu lực, Theo Truyện/Khác Truyện | `cfg_scope_get`, `module_preferences.target_id/target_kind/level`, dòng riêng nếu có; `feature_overrides` cho chỉnh tính năng. |
| Cách viết, gói, mức kiểm tra | A10 cho nhãn và tổ hợp mẫu. `kit_applies.kit`, `policy_rules.level`, `story_received_defaults`. Áp bộ qua `cfg_kit_apply`. |
| Cần chốt | Danh mục cách viết/gói, khóa lưu, hình dạng `kit`, nguồn giải thích gói/chỉnh tay và lệnh riêng cho mức kiểm tra. Thiết lập Truyện mới là tùy chọn sau tạo nếu TL giữ `lib_story_create` tạo rỗng ngay. |

## 02 · Bộ công cụ Quyển và lối đổi mức trong tab

**1. Màn** — Lát cắt đầu tab Timeline, Wiki × Timeline, và Bảng lệnh. Phạm vi đổi là Truyện hiện có. Dòng Bộ công cụ của Quyển dùng Quyển chứa Chương đang sửa. [Timeline](../mau/P-T11/02-doi-muc-trong-tab.html#timeline) · [Wiki × Timeline](../mau/P-T11/02-doi-muc-trong-tab.html#wiki-moc) · [Bảng lệnh](../mau/P-T11/02-doi-muc-trong-tab.html#bang-lenh)

**2. Lối vào và lối ra** — Bật Timeline Nâng cao trong Truyện đang viết bằng Ctrl+Shift+P (1) › kết quả Bật Timeline Nâng cao hiện sẵn trong nhóm của Truyện (2) › Bật Timeline Nâng cao trong xem trước (3). Có thể bấm Bảng lệnh ở thanh trong lát cắt. Từ Timeline đã mở, Đổi mức › Áp là 2. Chọn Ngang hoặc Làn thêm 1 tại tab. Từ Wiki × Timeline đã mở, Đổi mức (1) đưa đến ba hàng liên quan của Truyện, chọn mức của một hàng (2), áp (3 tại tab). Qua Bảng lệnh › Đổi mức Wiki × Timeline là 2 đến cấu hình. Từ thanh điều hướng khi tab chưa mở, Soạn thảo › ＋ tab › Wiki × Timeline › Đổi mức là 4 đến cấu hình, có đường 2 qua Bảng lệnh. Khi xong hoặc Esc, trả focus về nút Đổi mức hay đích gọi Bảng lệnh. Giữ tab, chọn lọc, mốc và vị trí trước đó nếu còn hiệu lực.

**3. Bố cục** — Nút Đổi mức cạnh nhãn phạm vi, đầu tab. Timeline Cơ bản giữ Ngang và Làn ở trạng thái mờ kèm lý do «Cần Timeline Nâng cao» theo A1.2 #25. Nút Đổi mức dẫn tới xem trước; khi Nâng cao, Ngang và Làn chuyển sang khả dụng. Wiki × Timeline chỉ vẽ đầu tab và dòng khả dụng. Điều kiện tối thiểu của từng lớp lấy theo A5, 09, 17. Nếu Dữ kiện theo mốc tắt, lối của mô-đun ở 06 được ẩn; khi cả Wiki và Timeline khả dụng, phần Có mặt/Được nhắc Cơ bản có thể hiện ở nơi đã được A5 bố trí. Mức riêng của Quyển vẫn đi theo từng cột; không thêm điều khiển cấu hình ở từng ô lưới.

**4. Thành phần tái dùng** — A11 Bảng lệnh, Button, Tabs, tiêu đề phạm vi A5. **Thành phần mới** là lối mở cấu hình tại đúng mục của 01. Nội dung Timeline và nội dung tra theo mốc để các phiếu mô-đun vẽ.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Thanh điều hướng, Bảng lệnh | Như 01 · — · — · — | Như 01 | Như 01 | Giữ ngữ cảnh Truyện và Quyển | — |
| Đổi mức ở Timeline | Mở xem trước mức đối diện của Truyện · — · — · — | Chú thích tên Truyện và mức đích | Enter | Không đổi mức khi mới mở | Theo 07 |
| Đổi mức ở Wiki × Timeline | Mở Tinh chỉnh Truyện tại nhóm Wiki, Timeline, Dữ kiện theo mốc · — · — · — | Nêu phạm vi Truyện | Enter | Focus hàng cần bật, giữ tab nguồn | Theo 07 |
| Ngang, Làn, Dọc | Đổi cách xem Timeline nếu khả dụng · — · — · — | Hiện lựa chọn hiện tại hoặc lý do cần Nâng cao | ↑↓ hoặc ←→ theo nhóm, Enter | Giữ Truyện, chọn lọc và Chương | — |
| Trường Tìm lệnh | Focus/gõ · — · — · — | Hiện truy vấn | Gõ, ↑↓ đi tới kết quả, Esc đóng | Lọc kết quả theo lệnh và đích hợp lệ | Xóa truy vấn |
| Bật Timeline Nâng cao; Đổi mức Wiki × Timeline; Bộ công cụ của Quyển; Công cụ nâng cao; Gắn đầu, cuối cảnh | Mở đích ghi trên kết quả · — · — · — | Tên đích và phạm vi | ↑↓, Enter | Kết quả bật Timeline mở 07 với mức chọn sẵn; các kết quả còn lại lần lượt mở 03a, 01, 04a và 04b | Theo màn đích |
| Công cụ và kiểm tra (tab trống), Soạn thảo, Đóng | Mở cấu hình, trở lại tab hoặc đóng · — · — · — | Đích đầy đủ | Enter, Esc cho Đóng | Về đúng focus | — |

**6. Phím mới** — Không. Ctrl+Shift+P, Esc và phím A11 tra §A6.

**7. Trạng thái** — «Timeline · Cơ bản» hoặc Nâng cao với các dạng xem đủ điều kiện. Trống «Chưa có Chương trong Timeline.» Lọc rỗng trong Bảng lệnh «Không có lệnh phù hợp.» và xóa truy vấn. «Đang đọc cấu hình của Truyện…» giữ tab đang đọc; rà nền ở 07. `db.busy` cho Thử lại tại đầu tab. «Kho chỉ mở đọc.» cho phép đổi kiểu xem đã khả dụng. Mô-đun tắt thì bỏ mục sử dụng khỏi ＋ tab/Bảng lệnh, giữ lệnh cấu hình có đích. Truyện dài dùng phạm vi một dòng và chú thích; 500 Chương và nội dung lưới được đo ở phiếu mô-đun. Cả sáu chế độ màu dùng chung như 01.

**8. Chỉ số** — Bật Timeline Nâng cao 5 → 3 và áp cho Truyện đang viết. Wiki × Timeline 4 → 2 đến cấu hình qua Bảng lệnh. Tab đầy đủ F4 trước 55/1.756 (Timeline), 91/1.775 (Wiki × Timeline). Lát cắt điều hướng sau ≤12/397. Số đo toàn tab để P-T14/P-T17 chốt theo bố cục nội dung của họ.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Tên Truyện, Quyển, mức | Tên theo 01. Mức và đích theo `cfg_scope_get`. |
| Ngang, Làn và phân bổ | `tl.multi` và `tl.series` trong danh mục mã. |
| Lớp theo mốc | A5 và `wiki.time`, `moc.know` trong danh mục mã. |
| Cần chốt | Nguồn ngữ cảnh Bảng lệnh và đường dẫn giữ focus. Tên trong kết quả là chữ UI. |

## 03a · Tinh chỉnh và ẩn hiện nút cột

**1. Màn** — A10 · Tinh chỉnh từng công cụ và Cột công cụ trong Soạn thảo. Truyện, Quyển, mặc định Thư viện và tùy chọn hiển thị tại máy. [Danh mục](../mau/P-T11/03a-tinh-chinh.html#mo-dun) · [Theo Quyển](../mau/P-T11/03a-tinh-chinh.html#mo-dun-quyen) · [Cột](../mau/P-T11/03a-tinh-chinh.html#cot)

**2. Lối vào và lối ra** — A10 › Tinh chỉnh hoặc Cột công cụ là 1 tại A10. Lối gắn cảnh và mô-đun thiếu vào thẳng hàng (1 tại nguồn). Ray › Thêm tới tùy chọn cột là 1 tại ray. Tinh chỉnh công tắc đơn không gây tác động nhiều mục là 1 tại hàng, có Hoàn tác nếu ghi xong. Đổi Nâng cao hoặc tắt có dữ liệu, phụ thuộc là công tắc/mức › Áp, 2 tại hàng. Esc/Quay lại trả focus về nút gọi hoặc hàng còn tồn tại sau áp.

**3. Bố cục** — Tìm mô-đun, danh sách 10 hàng theo thứ tự 09, nền luôn có nằm ngoài danh sách công tắc. Mỗi hàng có tên, mô tả một dòng, nguồn/kế thừa, mức và công tắc Bật/Tắt. Chỉ hàng có chỉnh mức riêng của Quyển mới có Khác Truyện và lối Theo Truyện. Mô tả dài gồm cả phụ thuộc và nguồn gói ở chú thích rê/focus. Khi bật mức một hàng, giữ chỉnh tay hợp lệ đã có; đặt lại riêng mục đó mới bỏ chỉnh tay. Mục mức chưa có trong đợt giao ẩn lối sử dụng theo 06. Tùy chọn cột chỉ liệt kê mô-đun khả dụng. Công tắc ở đây đổi hiển thị, theo thứ tự đã có trên máy, giữ hai lớp cấu hình nghiệp vụ và hiển thị. Khi mô-đun tắt, giữ tùy chọn máy và không hiện hàng của nó trong cột hay danh sách thao tác.

**4. Thành phần tái dùng** — Switch, Button, TextField, SelectableList, Tabs, EmptyState, A12 P1/P11, T4 ray, A11 Xem trước. **Thành phần mới** là hàng mô-đun theo phạm vi. Hàng thêm nguồn hiệu lực, mức, phụ thuộc và Theo Truyện trên cùng mẫu Switch. Dùng trong Tinh chỉnh Truyện, Quyển và mặc định Truyện mới.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Điều hướng, mục A10, Về Truyện/Về Quyển | Như 01 · — · — · — | Như 01 | Như 01 | Phạm vi hiệu lực ghi ở đầu trang | — |
| Tìm mô-đun và Bỏ lọc | Nhập hoặc xóa tìm · — · — · — | Tên trường | Gõ, Tab, Enter cho Bỏ lọc | Giữ nguyên cấu hình, cập nhật danh sách | Xóa truy vấn |
| Từng công tắc Bật/Tắt | Đề nghị đổi khả dụng · — · — · — | Hiện lý do và phụ thuộc | Space hoặc Enter | Thay đổi đơn giản lưu tại chỗ sau kiểm quyền, nguồn và việc đang chạy; tác động nhiều mục qua 07 | Hoàn tác lượt áp nếu đã ghi |
| Mức Cơ bản/Nâng cao của từng mô-đun khả dụng | Chọn mức đích · — · — · — | Tên mô-đun, mức hiện tại/đích | Tab, Enter hoặc phím của P1 | Bật Nâng cao luôn qua xem trước; hạ có dữ liệu/việc phụ thuộc qua 07 | Hoàn tác lượt áp |
| Theo Truyện ở mục Khác Truyện; Đặt lại chỉnh tay ở mục tự chỉnh | Bỏ override đúng mục · — · — · — | Cho thấy mức sẽ kế thừa | Enter | Xem trước nếu mức khả dụng đổi; cập nhật nguồn khi áp | Khôi phục mức và nguồn trước |
| Từng công tắc ở Cột công cụ; Dùng mặc định | Đổi hiển thị trên máy · — · — · — | Giữ tên, Bật/Tắt, đích | Tab, Space/Enter | Cột cập nhật tại chỗ, có lối bật lại | Hoàn tác hiển thị, giữ mức mô-đun |
| Về Soạn thảo, Hoàn tác | Về tab cũ hoặc hoàn tác · — · — · — | Tên đích | Enter | Nếu nút cũ đã ẩn, focus mục ray kế tiếp theo 06 | Hoàn tác một lượt |
| Sắp xếp ray sẵn có trong T4 | Chọn nút lên/xuống · — · mở cùng menu ⋯ nếu có · kéo đổi thứ tự | Hiện nút phụ khi rê hoặc focus | Menu ⋯, ↑/↓ hoặc nút Lên/Xuống | Đổi thứ tự trên máy, bỏ qua hàng bị ẩn | Hoàn tác thứ tự |

**6. Phím mới** — Không. Switch chuẩn, Tab/Space/Enter và phím ray T4, tra §A6.

**7. Trạng thái** — «Theo Truyện»/«Khác Truyện» ở mức tương ứng. «Chưa có mục cột tùy chỉnh.» và Dùng mặc định ở lần đầu nếu cần. «Không có mô-đun khớp.» và Bỏ lọc. Đang đọc/lỗi/chỉ đọc dùng cùng khối 01 nhưng giữ hàng đang focus khi tải lại. «Gắn đầu, cuối cảnh cần Timeline Nâng cao.» tới đúng hàng. Tắt mô-đun gốc thì các hàng phụ thuộc đổi nguồn và mức theo đồ thị; giữ lệnh cấu hình cho nhóm đã giao. 300 hồ sơ và 500 Chương chỉ ảnh hưởng phần tác động, danh mục vẫn 10 hàng. Áp năm chủ đề và Tương phản cao của 01.

**8. Chỉ số** — A10 trước 76/5.779 toàn trang. Tinh chỉnh sau tối đa 25/828 trong mỗi vị trí nhìn 1440 × 900. Cột 17/346 ở trạng thái có Hoàn tác. Tinh chỉnh từ A10 1 và bật/tắt từ hàng 1–2. Số chi tiết của cột trước chưa có ở F4, không suy ra từ toàn trang.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Tên và mức, tính năng, phụ thuộc | Danh mục 09, ma trận 17, `danh_muc_ma.toml` [phan], [mo_dun_can], [feature]. |
| Cơ bản, Nâng cao, Bật/Tắt, Theo Truyện | `cfg_scope_get`, `module_preferences.level` và target, `feature_overrides`, `cfg_module_set`. |
| Hiển thị ray, thứ tự ray | T4 và `cfg_local_get`/`cfg_local_set` với `local_settings`. |
| Cần chốt | Các khóa thiết lập hiển thị/thứ tự ray, bộ trả nguồn theo gói/chỉnh tay, và thao tác bỏ override lưu cho triển khai. |

## 03b · Bộ công cụ của tôi

**1. Màn** — A10/F3 · Hộp danh sách và hộp Lưu thành bộ của tôi. Lưu tại Thư viện. Có thể lấy bộ đã lưu cho Truyện hoặc làm mặc định. [Danh sách](../mau/P-T11/03b-bo-cua-toi.html#bo-cua-toi) · [Lưu](../mau/P-T11/03b-bo-cua-toi.html#luu)

**2. Lối vào và lối ra** — A10 › Chọn bộ đã lưu (1), chọn hàng (2), Xem trước (đã mở tại bước 2) › Áp (3 tại A10). Lưu thành bộ của tôi (1) › nhập tên › Lưu (2 bấm, thêm một lượt nhập). Có thể mở Lưu từ đáy danh sách (thêm 1). Esc hoặc Hủy/Đóng trả focus về nút mở ở A10. Sau lưu, focus hàng mới và nêu «Đã lưu bộ trong Thư viện». Xem trước bộ đã chọn thay hộp danh sách, Esc trở về hàng đã chọn.

**3. Bố cục** — Cửa sổ A11, danh sách có ô tìm và một hàng bấm cho mỗi bộ, tên và một dòng về cách viết/gói. Lưu dùng một trường tên và tóm tắt bộ hiệu lực đang xem. Lưu tạo một bản dùng lại của cấu hình, không chứa nội dung truyện; áp qua 07 tại đúng đích. Trước khi tạo đường sửa/xóa cần chủ dự án chốt hành vi F3. Ứng với danh sách lớn dùng cửa sổ lớn A11, lọc theo tên, không nén thành nút nhỏ.

**4. Thành phần tái dùng** — Dialog, Picker, SelectableList, TextField, EmptyState, Button. **Thành phần mới** là mẫu Bộ công cụ của tôi, dùng ở Thư viện, A10 Truyện và mặc định Truyện mới. Khác bộ chọn A11 ở chỗ hàng lấy một bộ hoàn chỉnh để đưa sang xem trước tại phạm vi đang chọn.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Tìm bộ, Bỏ lọc | Nhập hoặc xóa lọc · — · — · — | Hiện tên trường | Gõ, ↑↓ đến danh sách, Enter bỏ lọc | Kết quả cập nhật tại chỗ | Xóa truy vấn |
| Từng hàng bộ | Mở xem trước bộ ở phạm vi gọi · có thể mở · — · — | Tên đầy đủ và tóm tắt | ↑↓, Enter | Phân nhóm ở 07; trạng thái chưa áp | Theo 07 nếu đã áp |
| Lưu bộ hiện tại | Chuyển sang hộp nhập tên · — · — · — | Nêu Thư viện là nơi lưu | Enter | Focus vào Tên bộ | Hủy trước ghi |
| Ô Tên bộ và Lưu bộ | Focus/ghi tên, lưu · — · — · — | Lỗi dưới trường | Gõ với IME, Tab, Enter sau khi kết thúc ghép chữ | Báo lỗi tại trường hoặc «Đã lưu bộ trong Thư viện» trong danh sách | Chờ chốt lệnh bù/xóa bộ |
| Đóng/Hủy | Về đích gọi · — · — · — | — | Esc/Enter | Giữ chọn trước đó | — |

**6. Phím mới** — Không. Phím nhập liệu, danh sách và hộp A11 theo §A6.

**7. Trạng thái** — «Bộ đã lưu trong Thư viện». Lần đầu «Chưa lưu bộ công cụ nào.» Lọc «Không có bộ công cụ khớp.» «Đang lưu bộ công cụ…» giữ tên và trạng thái nút. `input.invalid` với tên trống hiện «Nhập tên cho bộ công cụ.»; kho bận giữ tên và cho thử lại. «Kho chỉ mở đọc.» còn xem danh sách. Khi bộ chứa mô-đun tắt ở đích, chỉ nêu thay đổi hợp lệ trong 07. Tên bộ dài xuống dòng, danh sách dài theo A11. Năm chủ đề và Tương phản cao theo 01.

**8. Chỉ số** — F3 chưa có màn CRUD để so. Mẫu sau tối đa 9 điều khiển/289 ký tự, nút cao ≥34 px. Dùng bộ từ A10 3 thao tác, tạo tên cần nhập chữ.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Tên, mô tả, tóm tắt bộ | `user_kits.kit_id/name/description/kit/created_utc_ms`. |
| Bộ đã áp | `kit_applies.kit` và `cfg_kit_apply`. |
| Cần chốt | Hợp đồng liệt kê/lưu bộ, chuẩn tên trùng, cách đặt tên mặc định và vòng đời sửa/xóa. Mẫu nhập tên thủ công, để trống báo lỗi. |

## 04a · Công cụ nâng cao

**1. Màn** — A0/T2/T4 · Công cụ nâng cao, theo Quyển đang viết, Truyện nếu không có Quyển và bản thảo độc lập. [Mức đang dùng](../mau/P-T11/04a-cong-cu-nang-cao.html#cong-cu) · [Xem Nâng cao](../mau/P-T11/04a-cong-cu-nang-cao.html#xem-nang-cao)

**2. Lối vào và lối ra** — Soạn thảo › Công cụ nâng cao ở cuối ray 2 từ thanh điều hướng, hoặc Bảng lệnh › Công cụ nâng cao 2. Từ hộp, Mở Công cụ và kiểm tra 1 đến 01. Xem cách bật 1 đến 03a ở đúng hàng và đích. Với đích có nội dung khả dụng, bấm thẻ mở thẳng cột hoặc Tìm–thay. Esc/Đóng trả về nút gọi và không xóa trạng thái editor. Khi bước sang 01/03a, trở lại hộp và thẻ đã chọn nếu còn; sau đó Esc đến vùng viết.

**3. Bố cục** — Cửa sổ lớn A11; ở 1100 px chiếm khung nội dung. Tiêu đề và đích, bộ chọn 2 mức xem, lưới 3 cột và chân. Mỗi thẻ có tên, đúng một dòng mô tả theo mức đang xem, nhãn mức hiệu lực và tối đa một hành động. Phần mô tả mức kia chỉ ở chú thích. Lối trực tiếp của mô-đun tắt bị ẩn, thẻ cấu hình có «Xem cách bật» do còn đích thật. Tính năng để sau không hiện nút, giữ thông tin Đối chiếu chỉ khi phạm vi giao có ích cho tra cứu. Thẻ Tiện ích AI của bản cũ thuộc N13 nên không đưa vào mẫu.

**4. Thành phần tái dùng** — Dialog, Button, Tabs/segmented P1, thẻ A0, thứ tự cột T4. **Thành phần mới** là lối mở cấu hình tại đúng mục của 01 dùng lại cho các thẻ có nguồn tắt.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Bộ chọn Cơ bản và Nâng cao | Đổi mức đang xem · — · — · — | Diễn giải đọc xem trước | Mũi tên, Space/Enter | Đổi đúng dòng mô tả, «Đang xem mức Nâng cao.» khi xem trước | Quay mức xem, cấu hình chưa đổi |
| Thẻ Dàn ý và cảnh, Wiki tham chiếu | Mở cột nếu có; khi thiếu mức/mô-đun mở 03a đúng hàng · — · — · — | Dòng mức kia và đích khi focus | Tab, Enter | Focus đích. Không toast giữ chỗ | Theo 07 nếu áp |
| Thẻ Bản thảo phụ, Ghi chú, Kiểm tra và thống kê, Phiên bản, Tìm–thay | Mở cột hay điều khiển sẵn có · — · — · — | Giải thích mức kia | Tab, Enter | Khép hộp, mở đích, giữ focus hợp lệ | Theo chức năng đích |
| Đối chiếu bản dịch trước đợt giao | — · — · — · — | Nếu thẻ thông tin được giữ, đọc «Theo đợt giao» | — | Không có đích giả | — |
| Mở Công cụ và kiểm tra, Đóng | Mở A10 hoặc về nguồn · — · — · — | Scope ở tiêu đề | Enter, Esc để đóng | Trả focus về ray/đích gọi | — |

**6. Phím mới** — Không. Dùng phím ray và Bảng lệnh đã có, kiểm §A6.

**7. Trạng thái** — «Cơ bản»/«Nâng cao» theo đích, «Mô-đun đang tắt», «Theo đợt giao». Bản thảo độc lập «Chưa có phạm vi Truyện hoặc Quyển.» chỉ dùng lệnh nền. Không có lọc trong hộp nên không sinh trạng thái lọc rỗng. «Đang đọc công cụ của Quyển…» giữ tiêu đề, lỗi `db.busy` dùng Thử lại tại hộp. «Kho chỉ mở đọc.» còn các đích tra cứu. Danh mục thẻ không tăng theo Chương/hồ sơ. Tên phạm vi dài xuống dòng. Năm chủ đề và Tương phản cao theo 01.

**8. Chỉ số** — F4 94 điều khiển, 2.686 ký tự, 15 cỡ chữ → 15, tối đa 731 ký tự, 3 cỡ chữ của lát cắt. N12 đã chốt thu về tối đa 4 cỡ chữ. Mở hộp 3 → 2. Mỗi thẻ một đích bấm và một dòng mô tả.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Tên và mô tả của thẻ | A0, T2/T4 và danh mục mô-đun. |
| Mức, khả dụng, đợt giao | `cfg_scope_get` và danh mục phiên bản. |
| Cần chốt | Hợp đồng trả nguyên nhân thiếu mức và lịch đợt giao ở danh mục thẻ, điều kiện hiện thẻ Đối chiếu khi phát hành. |

## 04b · Gắn đầu, cuối cảnh vào đoạn

**1. Màn** — Soạn thảo · Gắn đầu, cuối cảnh, phạm vi Chương/Doc trong Quyển hoặc Truyện, đúng ngữ cảnh nhánh. [Vùng chọn](../mau/P-T11/04b-gan-canh.html#chon) · [Cần mức cao hơn](../mau/P-T11/04b-gan-canh.html#thieu) · [Đã gắn](../mau/P-T11/04b-gan-canh.html#da-gan)

**2. Lối vào và lối ra** — Tại vùng viết có lựa chọn, thanh nổi Cảnh hoặc menu chuột phải › Gắn đầu, cuối cảnh (1 qua thanh nổi, 2 qua menu) › Gắn vào Bản văn (2 hoặc 3 tại vùng viết nếu đã chọn cảnh). Chưa có cảnh chọn 1 thêm tại hộp. Đường phụ qua Ctrl+Shift+P › Gắn đầu, cuối cảnh theo vùng đang chọn, rồi chọn cảnh và gắn, tối đa 4 khi chưa có cảnh. Ray Timeline › Gắn cảnh là đường tương đương khi chọn phần cảnh. Nếu mở được Timeline Cơ bản, lời giải thích dẫn tới đúng Timeline của Quyển (1). Esc đóng hộp chọn về phần gắn; quay lại/hủy phần gắn giữ vùng chọn; gắn xong focus vào đầu đoạn đã gắn, bảng ray vẫn mở.

**3. Bố cục** — Lát cắt vùng viết với hai đoạn đã chọn và bảng cột. Bảng có phạm vi, cảnh hoặc phần cảnh đã chọn, hai biên Đầu cảnh/Cuối cảnh và nút ghi. Hai biên cùng Doc/revision, đầu bao gồm, cuối loại trừ. Nếu chọn theo đoạn cuối bao gồm, đặt biên sau ký tự cuối đoạn. Ghi vào neo Bản văn của phần cảnh đã chọn; neo Dàn ý độc lập. Không hỗ trợ kéo biên ở lát cắt này. Có đường «Chọn lại đoạn» và chọn bằng Shift với phím điều hướng. Nếu biên mơ hồ, cho chọn lại hoặc dẫn Cần gắn lại vào đúng vai trò nguồn.

**4. Thành phần tái dùng** — Ray T4, thanh nổi T2, A11 Picker, A3 xem trước tác động khi nhiều mục; hiển thị vùng chọn sẵn có trong editor. **Thành phần mới** là điểm đặt đầu và cuối cảnh từ vùng chọn, tái dùng ở thanh nổi và cột Timeline, đối chiếu P-T17.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Vùng viết, biên đầu/cuối | Đặt con trỏ · chọn chữ mặc định · menu cùng lệnh Cảnh · kéo chọn vùng | Viền và chữ ở biên, giữ vùng chọn khi chuyển focus | Shift + phím điều hướng, Shift+F10 mở menu; nhường IME | Tô vùng chọn và trích hai biên | Đây là vùng chọn, chưa ghi |
| Cảnh trên thanh nổi, mục tương ứng của menu, Gắn cảnh của cột | Mở phần gắn theo lựa chọn · — · chuột phải cùng mục nếu có ⋯ · — | Hiện phạm vi, lý do thiếu mức | Enter/Space, Esc để hủy | Focus cảnh hoặc nút gắn; nếu Cơ bản dẫn đến 03a | — |
| Cảnh hiện tại, ô tìm cảnh và từng hàng | Mở chọn, lọc, chọn cảnh · mở hàng · — · — | Tên cảnh, phần cảnh, Quyển | Enter/Space, ↑↓, Enter và Esc A11 | Chọn một phần cảnh, đóng hộp | Chọn lại trước ghi |
| Chọn lại đoạn, Về vùng viết, Về khung đang sửa | Về đúng Doc/khung · — · — · — | Tên Doc và quyền sửa | Enter | Giữ cảnh và biên trước đó đến khi chọn mới | — |
| Gắn vào Bản văn | Ghi hai biên · — · — · — | Nêu đích Bản văn | Enter sau khi hết ghép chữ | Viền biên + toast «Đã gắn đầu, cuối cảnh» có Hoàn tác. Ghi một lượt | Hoàn tác lượt gắn khi đích còn hợp lệ |
| Xem mức Timeline, Thử lại/Chọn lại, Hoàn tác | Đến đúng hàng, xử lý hoặc trả neo trước · — · — · — | Hiện rõ lý do | Tab, Enter | Giữ bản sửa nếu lưu sai; trả vị trí cũ sau hoàn tác | Một lượt cho thao tác gắn |

**6. Phím mới** — Không. T4 chưa gán phím tạo/gắn cảnh từ vùng chọn. Giữ Ctrl+Z cho editor hiện có. **Cần chốt** hoàn tác liên mô-đun có đi vào cùng chồng Ctrl+Z hay dùng Hoàn tác riêng. Mẫu dùng nút Hoàn tác rõ đích.

**7. Trạng thái** — «Gắn đầu, cuối cảnh» ở vùng chọn hợp lệ. «Chưa có đoạn để gắn.» khi trống. «Không có cảnh khớp.» khi lọc. «Đang gắn cảnh…» ở cột; giữ đoạn được chọn. `conflict.stale` «Bản văn đã đổi.» và Chọn lại đoạn sau xử lý xung đột. `conflict.edit_rights` «Khung này chỉ đọc.» và về khung giữ quyền sửa. «Gắn đầu, cuối cảnh cần Timeline Nâng cao.» khi Cơ bản. Timeline tắt ẩn lệnh mới; liên kết cũ dẫn cấu hình với ngữ cảnh và vẫn giữ bản văn. Nhiều cảnh dùng Picker; các đoạn dài cuộn trong khung. Chủ đề theo 01.

**8. Chỉ số** — F2 3 thao tác đến một phần/lối cụt → 2 tại vùng viết nếu đã chọn cảnh qua thanh nổi; 3 nếu thêm lượt chọn cảnh. F4 cột Timeline cũ 59/1.523 cho cả Studio. Lát cắt sau tối đa 9/540, cỡ chữ giao diện ≤4, không đo lại các khối Soạn thảo ngoài phần gắn.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Tên cảnh và thứ tự phần | `timeline.v1.scene_get`, `tl_scenes.title`, `tl_scene_parts.part_order`. |
| Hai biên Bản văn hoặc Dàn ý | `tl_scene_parts.prose_anchor_id/prose_binding_no`, `outline_anchor_id/outline_binding_no` độc lập; `anchor_revisions`, ID đoạn và Unicode scalar theo 17 §6.1. |
| Quyền và lỗi bản mới | `ed_doc_open` quyền sửa, Doc và rev; 17 §6.1, `conflict.stale` và `conflict.edit_rights`. |
| Cần chốt | Lệnh chọn/ghi/hoàn tác phần cảnh, cách chọn khi một cảnh có nhiều phần cùng Doc và cách báo lỗi khi hai biên ở hai Doc. Ghi hẹp vào phần đã chọn trong cùng Doc. |

## 05 · Hộp Bộ công cụ ở trang Truyện và Quyển

**1. Màn** — B2/B3 · Tóm tắt A10, phạm vi Truyện hoặc Quyển. Hộp Công cụ nâng cao dùng lại 04a. [Hộp Truyện](../mau/P-T11/05-tom-tat-bo-cong-cu.html#bo-truyen) · [Hộp Quyển](../mau/P-T11/05-tom-tat-bo-cong-cu.html#bo-quyen)

**2. Lối vào và lối ra** — Thư viện › Truyện › chip Bộ công cụ là 3, một bấm tại trang. Mục trong menu ⋯ 4 từ thanh điều hướng, dẫn cùng hộp. Quyển có lối F2 qua Bảng lệnh 2 đến A10. Trong hộp, Công cụ và kiểm tra 1 đến A10 tại đúng phạm vi. Đóng/Esc trả focus về chip hay menu gọi, giữ vị trí trang.

**3. Bố cục** — Hộp vừa A11 cho tóm tắt, hai trường chỉ đọc Cách viết và Gói đang bật. Quyển có nhãn Theo Truyện khi kế thừa. Danh sách đầy đủ, công tắc và xem trước nằm trong 01, không đặt lặp theo hàng.

**4. Thành phần tái dùng** — Dialog, Button, nhãn phạm vi B2/B3 và bố cục hai hàng của A3. **Thành phần mới** dùng lối mở cấu hình tại đúng mục của 01, không thêm biến thể hộp.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Chip Bộ công cụ và mục Bộ công cụ… trong ⋯ | Mở hộp · — · mở cùng menu nếu ở menu ngữ cảnh trang · — | Tên cách viết hoặc Theo Truyện | Enter, Space, Shift+F10 cho menu sẵn có | Focus Đóng hoặc đầu hộp | — |
| Công cụ và kiểm tra trên trang hoặc trong hộp | Mở A10 · — · — · — | Đích Truyện/Quyển | Enter | Khép hộp nếu có rồi mở A10 | — |
| Đóng, Quay lại nơi gọi | Trở về · — · — · — | Đích đầy đủ | Enter/Esc | Focus trở lại chip hoặc mục menu nguồn | — |

**6. Phím mới** — Không. Phím hộp A11, tra §A6.

**7. Trạng thái** — «Kết hợp» hoặc «Theo Truyện». «Chưa có gói đang bật.» ở tóm tắt rỗng. Không có lọc. «Đang đọc bộ công cụ…», lỗi `db.busy` và Thử lại dùng khối 01 trong hộp. «Kho chỉ mở đọc.» giữ hai trường xem. Tắt mô-đun hoặc mức không sinh gói ma trong tóm tắt; danh sách phản ánh gói hiệu lực, chỉnh tay xem ở A10. Tên gói dài cuộn hộp nếu vượt khung. Chủ đề theo 01.

**8. Chỉ số** — F4 51/1.803 và 11 cỡ chữ → tối đa 7/187, 3 cỡ chữ trong hộp. Đường mở hộp Truyện 3 → 3. Mở trực tiếp A10 từ trang thêm 1 tại trang.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Tên Truyện/Quyển | `stories.title`, `volumes.title`. |
| Cách viết và gói đang bật | Bộ hiệu lực theo 01. |
| Cần chốt | Nguồn đọc cách viết, gói hiệu lực và tình trạng đã chỉnh của bộ để xác định chữ Theo Truyện chính xác. |

## 06 · A0 đọc bộ công cụ và ẩn lối vào

**1. Màn** — Lát cắt điều hướng và Soạn thảo theo cấu hình hiệu lực. Thư viện, Truyện, Quyển và Chương. [Mô-đun bật](../mau/P-T11/06-loi-vao-theo-pham-vi.html#bat) · [Mô-đun tắt](../mau/P-T11/06-loi-vao-theo-pham-vi.html#tat) · [Đọc cấu hình](../mau/P-T11/06-loi-vao-theo-pham-vi.html#dang-tai)

**2. Lối vào và lối ra** — Soạn thảo từ thanh điều hướng 1. Nút ray của mô-đun được giao mở cột 1 tại ray hoặc F6 đến ray rồi Enter trên mục chọn. Escape ở cột về ray/vùng viết theo T4. Khi lối gọi đã ẩn, focus nút ray kế tiếp còn hiện; nếu không có, focus lại vùng viết đúng Doc. Nếu đang mở một tab toàn không gian của mô-đun vừa tắt, khép đích đã tắt sau khi bảo toàn bản đang sửa; giữ đường về đích còn khả dụng. Liên kết lưu từ trước khi tắt đi tới giải thích tại chỗ với cấu hình đúng phạm vi.

**3. Bố cục** — Giữ khung A0 và thứ tự T4. Đọc mức hiệu lực theo Truyện→Quyển trước khi đưa lệnh vào thanh, ray, thanh nổi, context menu, ＋ tab và Bảng lệnh. Thư viện tôn trọng các đích còn bật của chính phạm vi đang duyệt. Ẩn trực tiếp lối sử dụng mô-đun tắt, không tạo khoảng trắng dành chỗ. Khi chức năng Nâng cao thuộc mô-đun Cơ bản, cho phép đích xem mức có giải thích như 04b. Không gỡ lựa chọn xem dữ liệu nền hoặc liên kết lịch sử còn đọc được theo 09/17. Máy có thể giấu riêng nút cột đã bật; tùy chọn đó không đổi khả dụng ở Bảng lệnh hay tab. Chức năng N13 không có nút mới.

**4. Thành phần tái dùng** — Navbar, ray T4, MenuList/ContextMenu, thanh nổi và Bảng lệnh. **Thành phần mới** dùng lối mở cấu hình theo mục của 01 cho liên kết cũ/đích thiếu. Không sửa A0 ở phiếu này.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Từng nút còn khả dụng trên ray | Mở/thu bảng · — · — · kéo theo T4 | Tên đích và huy hiệu nếu có việc cần làm | ↑↓/Enter, F6, Esc, Ctrl+Shift+L; đổi thứ tự không kéo dùng nút Lên/Xuống | Bảng mở theo tab, thứ tự vẫn ổn định | Hoàn tác thứ tự |
| Từng lối mô-đun khả dụng ở thanh, tab và Bảng lệnh | Mở đúng đích · mở nếu lối danh sách hỗ trợ · menu cùng ⋯ · — | Cấp khả dụng và tên Quyển | Enter/menu theo T2/A11 | Mở chính vào đúng phạm vi kế thừa | — |
| Thêm, Công cụ nâng cao, lối Công cụ và kiểm tra | Mở 03a, 04a, 01 theo đích · — · — · — | Chỉ dẫn phạm vi | Enter | Mở màn thật; tùy chọn cột dùng ở máy | Theo màn đích |
| Thử lại khi mất cấu hình | Đọc lại hiệu lực · — · — · — | Nêu lý do thất bại | Enter | Không lóe lối mô-đun khi chưa biết mức | — |
| Lối đã ẩn | — · — · — · — | Rời thứ tự Tab và thứ tự ray | — | Lối cấu hình và việc nền còn áp theo 17 | Hoàn tác lượt áp ở 07 |

**6. Phím mới** — Không. F6, ↑↓, Enter, Esc và Ctrl+Shift+L theo T4 và §A6.

**7. Trạng thái** — «Đã lưu trên máy» khi bình thường. «Bản thảo độc lập» khi không có Truyện/Quyển. Không thêm bộ lọc ray; kết quả lệnh rỗng dùng 02. «Đang đọc công cụ của Truyện…» chưa công bố mục chưa chắc mức. Lỗi `db.busy` «Chưa đọc được công cụ của Truyện.» có Thử lại. «Kho chỉ mở đọc.» giữ đích đọc. Khi vừa tắt, «Timeline đã tắt ở Quyển này.» tại lối đang dùng, bỏ lối sử dụng từ thanh và menu. Ca 500 Chương minh họa cửa sổ nhìn thấy với các tên dài; ca 300 hồ sơ được nêu ở 07 và không làm tăng số nút ray. Sáu chế độ màu theo 01.

**8. Chỉ số** — Trước chưa có phép đo riêng cho việc lọc lối vào theo cấu hình ở A0. Sau 14/319 khi bật, 13/389 khi tắt gồm thông báo tại chỗ, tối đa 24/1.174 ở lát cắt danh sách tên dài. Vào đích thường dùng 1 từ ray và 0 lối cụt do mô-đun tắt.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Lối hiện/ẩn và lý do | `cfg_scope_get`, danh mục mã và phụ thuộc. |
| Quyền Doc và phần đã ghi | `ed_doc_open` và 17 §4.4. |
| Cần chốt | Tín hiệu cập nhật hiệu lực cho tab khác, quy tắc focus thay thế qua các khung và khóa tùy chỉnh ray trên máy. |

## 07 · Xem trước đổi mức an toàn

**1. Màn** — A11/A10 · Xem trước tác động và phản hồi sau áp, Truyện/Quyển/mặc định Truyện mới. [Bật Nâng cao](../mau/P-T11/07-xem-truoc-tac-dong.html#bat) · [Hạ mức](../mau/P-T11/07-xem-truoc-tac-dong.html#ha) · [Tắt phụ thuộc](../mau/P-T11/07b-cac-ca-tac-dong.html#tat-timeline) · [Theo Truyện](../mau/P-T11/07b-cac-ca-tac-dong.html#theo-truyen)

**2. Lối vào và lối ra** — Từ A10/Tinh chỉnh chọn đổi bộ, giảm mức có tác động, công tắc đụng phụ thuộc, hoặc bật Nâng cao (1) › Áp (2). Từ Bảng lệnh theo 02 (3). Cấu hình chỉ xuất bản sau ghi bền. Hủy/Esc 1, trả focus đúng nút nguồn và giữ cấu hình hiệu lực cũ. Sau áp trở về cùng đích và cập nhật tại chỗ; nếu đích vừa bị ẩn dùng điểm về 06. Mặc định cho Truyện mới áp vào bộ mặc định, không đụng các Truyện hiện có hay mở công việc rà trên chúng.

**3. Bố cục** — Hộp Xem trước tác động A11, 640 px, tiêu đề đích, động từ thật. Nhóm Bật/Tắt/Đổi/Giữ chỉ hiện khi có việc liên quan. Số lượng có căn cứ, ví dụ hồ sơ Wiki còn giữ, phần cảnh và neo còn giữ, số Quyển kế thừa đổi. Không có số thì diễn giải phần bị ẩn theo tên nhóm và phạm vi. Khi bật Nâng cao có ba lựa chọn rà theo 17 §4.4, mặc định Rà dần trong nền. Đích Bật/Tắt/Áp nêu việc cụ thể. Không có hộp xác nhận thứ hai cho thao tác hoàn tác được.

**4. Thành phần tái dùng** — Dialog/Button, Xem trước tác động và nhóm Bật/Tắt/Đổi/Giữ của A11, thanh việc nền B4, toast `--color-toast`. **Thành phần mới** là biến thể Xem trước đổi mức mô-đun. Bổ sung lối bị ẩn, phụ thuộc, dữ liệu giữ lại và lựa chọn rà cho A10, Timeline, Wiki × Timeline và Công cụ nâng cao.

**5. Bảng tương tác**

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Rà dần trong nền, Rà phạm vi này ngay, Chỉ rà thay đổi mới | Chọn một · — · — · — | Diễn giải nguồn và độ phủ sẽ có | Tab đến nhóm, mũi tên/Space | Tại chỗ, cập nhật lựa chọn chưa áp | Đổi lại lựa chọn |
| Hủy | Khép xem trước · — · — · — | Đích trở về | Escape/Enter | Không ghi, giữ cấu hình đang dùng | — |
| Bật, Tắt, Về Cơ bản, Áp bộ công cụ, Áp mức kiểm tra, Dùng mức theo Truyện, Lưu mặc định | Ghi đúng lượt đã xem · — · — · — | Hiện động từ và phạm vi | Tab đến nút, Enter | Kiểm quyền, nguồn và sai khác lượt xem; chốt IME, lưu Doc nếu cần. Thành công mới cập nhật mức và lối vào. Tiến độ tại khối, toast có Hoàn tác | Theo lượt áp cuối của đích, có kiểm tra thay đổi sau lượt |
| Hoàn tác ở toast và Hoàn tác lượt áp trong A10 | Phục hồi cấu hình và nguồn trước · — · — · — | Nêu đích và lượt | Enter | «Đã hoàn tác lượt áp.» Ghi bền mới phục hồi hiển thị. Nếu đích đổi tiếp, giữ hiện trạng và tính lại | Một lượt qua lịch sử áp |
| Tạm dừng, Tiếp tục rà | Dừng ở biên lô, tiếp tục từ dấu nguồn · — · — · — | Phạm vi và tình trạng độ phủ | Tab, Enter | «Đã tạm dừng rà ở lô đã ghi.» Không chiếm vùng viết | Tiếp tục theo cùng dấu |
| Thử lưu lại, Xem trước lại, Về vùng viết | Thử lưu, đọc lại tác động hoặc về Doc · — · — · — | Báo nguồn đổi và hành động cần làm | Tab, Enter, Esc | Giữ Doc, quyền sửa, vị trí và cấu hình trước khi lưu thành công | — |

Khi tắt hoặc hạ, dừng việc mới của khả năng bị ẩn, lõi vẫn ghi dấu nguồn. Xem trước cho cả mô-đun phụ thuộc và Quyển kế thừa. Bật lại bắt kịp từ mốc đã xử lý; nếu chưa đối chiếu được, dựng lại hay đưa Cần gắn lại theo 17. Rà phạm vi ngay không chuyển quyền sửa. Khi hoàn tác, giữ dữ liệu hợp lệ đã phát sinh và chạy quy tắc bắt kịp tương ứng. Nếu phát hiện nguồn đổi sau khi tính, giữ lượt xem trước chỉ để đọc và yêu cầu tải lại; tránh ghi thay đổi dựa vào số cũ.

**6. Phím mới** — Không. A11 Tab/Esc/Enter theo §A6 và quy tắc IME. Không ép Enter vào nút áp khi mở.

**7. Trạng thái** — «Bật Timeline Nâng cao» ở xem trước. Chưa có dữ liệu «Chưa có dữ liệu cần rà.» và ẩn lựa chọn rà. Không lọc trong hộp. «Đang rà thay đổi trong nền…» và Tạm dừng. «Chưa lưu được. Phần bạn đang viết vẫn được giữ lại trên màn hình.» hoặc «Cấu hình hoặc dữ liệu liên quan vừa thay đổi.» với việc làm tiếp. «Kho chỉ mở đọc.» cho xem tác động, ẩn Áp. Khi tắt, nêu rõ lối ẩn và mô-đun tắt theo, cộng phần dữ liệu giữ. Với 300 hồ sơ/500 Chương, nêu tổng và nhóm thay đổi; không liệt kê mọi bản ghi. Năm chủ đề và Tương phản cao theo 01.

**8. Chỉ số** — F6 chưa có khung áp cho Truyện đang viết. Sau tối đa 10 điều khiển/409 ký tự tại xem trước, 3 cỡ chữ. Đích công tắc/áp tại A10 2 thao tác với xem trước. Không có hộp xác nhận dư, không có toast cụt.

**9. Bảng đối chiếu dữ liệu**

| Chữ, số hoặc trạng thái | Nguồn |
|---|---|
| Mức trước/sau, mô-đun phụ thuộc, Quyển theo Truyện | `cfg_scope_get`, `module_preferences`, `feature_overrides`, [mo_dun_can], 17 §4.4. |
| Hồ sơ, cảnh và Chương bị ẩn/giữ | `wiki_profiles`, `tl_scenes`, `tl_scene_parts`, `lib_chapter_list`; đếm thuộc đúng đích và phụ thuộc trước khi bật/tắt. |
| Ghi thay đổi và hoàn tác | `cfg_module_set`, `cfg_kit_apply`, `kit_applies.prev_apply_id/undone_utc_ms`; lượt đổi phát `scope.level_changed` theo DDL. |
| Cần chốt | Hợp đồng lấy số tác động, phiên bản nguồn để xác nhận lượt xem, trường việc nền/tham số rà và lệnh hoàn tác mức đơn. Dùng tên nhóm mà không kèm số nếu nguồn chưa trả được. |

[Đối chiếu F1–F6 và A1.2](P-T11-doi-chieu-canvas.md)

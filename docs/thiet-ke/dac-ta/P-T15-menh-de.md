# P-T15 · Mệnh đề

[Mẫu HTML tự chứa](../mau/P-T15/menh-de.html). Dữ liệu trong mẫu là tạm. Từ cùng một mẫu có thể mở [ô cột công cụ](../mau/P-T15/menh-de.html?man=editor), [danh sách](../mau/P-T15/menh-de.html?man=list) và [bảng đầy đủ](../mau/P-T15/menh-de.html?man=board). Bảng đầy đủ là màn đích P-T21 sẽ ghép vào A0. Luồng lọc là bộ lọc tham gia và mốc của A8. Tìm mệnh đề thuộc P-T07.

## 1. Tab Mệnh đề và ô ở cột công cụ

| Phần đặc tả | Ô cột công cụ Soạn thảo | Tab Mệnh đề · danh sách |
|---|---|---|
| 1. Màn | Cột công cụ trong Chương, xem Chương này hoặc Cả Truyện | Tab toàn không gian, phạm vi Truyện, tại mốc từ nơi gọi, A8 §2 |
| 2. Lối vào/ra | Cột công cụ › Mệnh đề (2). Chọn một hàng (3 từ thanh điều hướng) mở bảng đúng mốc. Esc thu ô, focus nút ray (1) | Soạn thảo › ＋ tab › Mệnh đề (3). Từ ô Mệnh đề bấm Tab Mệnh đề (3 tính cả vào ô). Esc/đóng tab (1), về đúng bản thảo và focus lần trước; từ bảng quay về giữ mốc, lọc, cuộn và hàng đã chọn |
| 3. Bố cục | Theo T4, cột 360 px co giãn 300–480 px; ở vùng viết hẹp dùng lớp phủ. Phạm vi, hàng đang hoạt động, Thêm, nút mở tab | Một dải thẻ trạng thái, bộ lọc thu gọn, làn theo mốc. Bấm thanh mệnh đề để mở bảng đầy đủ. Không có cảnh xen giữa không có lượt. Các mục không khớp mờ trên làn, trừ khi không còn mục nào, hiện trạng thái trống |
| 4. Tái dùng | Tabs, Button, SelectableList, T4, A0 214–218 | Tabs, Dropdown, mẫu bộ lọc A12 F1/F3/F7, làn A8/A1.2 #66. **Mới** · Hàng người và lịch sử theo lượt dùng chung cho bảng đích từ hai nơi |
| 5. Tương tác | Dùng “Ray và tab”, “Phạm vi”, “Hàng mệnh đề”, “Thêm mệnh đề” | Dùng “Ray và tab”, “Thẻ và bộ lọc”, “Hàng mệnh đề”, “Thêm mệnh đề” |
| 6. Phím mới | Không thêm, §A6. F6, ↑↓, Enter và Esc theo T4 | Không thêm, §A6. Ctrl+Tab và Ctrl+W theo L3. Nhường phím khi bộ gõ đang ghép |
| 7. Trạng thái | “Chương này chưa có lượt của mệnh đề nào. Chọn Cả Truyện để xem hết”; bản thảo độc lập giải thích cần Truyện; đang tải, lỗi thử lại, chỉ đọc, mô-đun tắt ẩn ô; hàng tên dài xuống dòng; năm chủ đề và chế độ Tương phản cao | “Chưa có mệnh đề” và Thêm; “Không có mệnh đề khớp bộ lọc” và Xóa lọc; đang tải, lỗi thử lại, chỉ đọc, kho khóa, mô-đun tắt ẩn lối; nhiều mệnh đề cuộn theo làn; năm chủ đề và chế độ Tương phản cao |
| 8. Chỉ số | F2 2 thao tác tới ô, 3 tới bảng từ hàng. F4 trước chưa tách ô, đo ở bảng cuối | F2 3 → 3, F4 ở cuối. Nền cuộn hai chiều, 0 lối cụt |
| 9. Dữ liệu | `prop_propositions.question/status/start_chapter_id/start_scene_id`, `prop_turns.chapter_id/scene_id`; cần chốt nguồn danh sách đang hoạt động theo mốc | Cùng trường và danh mục lọc A8 §2. Cần chốt nguồn tư cách tham gia, số đếm theo thẻ và nguồn nhớ bộ lọc theo Truyện |

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Ray, tab, ＋ tab, Tab Mệnh đề và Quay lại | Mở/thu, mở tab hoặc quay lại · — · — · — | Nhãn và trạng thái tab, focus về nút/hàng đã gọi | F6, ↑↓ trên ray, Enter, Esc. Ctrl+Tab, Ctrl+W với tab | Giữ bản đang viết, trả đúng mốc. Mô-đun tắt ẩn mục ＋ và ray | — |
| Phạm vi | Chọn Chương này/Cả Truyện · — · — · — | Nhãn phạm vi luôn thấy | Tab, ↑↓, Enter | Đổi danh sách, giữ câu hỏi nếu còn hợp lệ | Chọn lại |
| Thẻ và bộ lọc | Bấm thẻ, mở Bộ lọc, chọn nhóm/điều kiện, xóa lọc · — · — · — | Hiện số đang áp; mục mờ còn đọc được | Tab, Space/Enter; ↑↓ trong bộ chọn | Trong nhóm là hoặc, giữa nhóm là và; Nhân vật có Bất kỳ/Tất cả; nhóm bị tắt thì bỏ điều kiện của nhóm. Xóa lọc trả làn đầy đủ | Đổi lại lọc |
| Hàng mệnh đề/làn | Bấm mở đúng mốc · nhấp đôi mở cùng đích · — · kéo nền trống để cuộn | Tiêu đề dài đọc đủ khi rê hoặc focus; nút phụ chỉ hiện khi cùng trạng thái | Tab, Enter mở. Cuộn qua thanh cuộn, con lăn, Shift+con lăn và phím trong vùng | Giữ lịch sử mốc và vị trí của làn; mục mờ vẫn mở được | — |
| Thêm mệnh đề | Mở form A8 · — · — · — | Focus câu hỏi | Enter/Space | Đi vào form, không dùng toast giữ chỗ | Esc/Hủy |

## 2. Bảng mệnh đề đầy đủ, A8 và A1.2 hàng ghép 13

1. **Màn** · Tab toàn không gian trong Truyện; chọn mệnh đề và mốc cụ thể. Dùng bảng riêng A8 trước, áp quy tắc chọn theo hàng từ N7. [Bảng đích](../mau/P-T15/menh-de.html?man=board).
2. **Lối vào và lối ra** · Cột công cụ › Mệnh đề › hàng (3); Soạn thảo › ＋ tab › Mệnh đề › hàng (4), dùng lối cột công cụ cho việc thường dùng. Esc (1) về đúng cột công cụ hoặc danh sách gọi, giữ mốc và focus hàng. Đến mốc (1) mở Chương/cảnh, dùng tab Mệnh đề để quay lại đúng lựa chọn. Phím đóng tab về bản thảo trước.
3. **Bố cục** · Câu hỏi và trạng thái trên toàn bề ngang. Bảng người × lượt bên trái, tiêu đề người và mốc giữ khi cuộn. Khung bên phải có Lịch sử, Đáp án, Điểm kết thúc. Chọn cả hàng, các ô chỉ hiện ✓, ×, ?, —; câu chữ giải nghĩa nằm ở chú thích và lịch sử khi focus/chọn. Mở lượt sau kéo theo các lượt trước; thu một lượt thì lượt đó và sau nó co thành cột hẹp. Lượt là cảnh có sự việc, bỏ cảnh xen giữa. Nếu Timeline tắt, nhóm lượt theo Chương mà giữ neo cảnh để bật lại; Chương chưa chia cảnh tính cả Chương là một lượt. 1100 px giữ khung bên và cuộn bảng ngang/dọc, không ép chữ.
4. **Tái dùng** · SelectableList (roving focus), Tabs, Button, A8 §§1–3, A11 và tooltip chữ theo mẫu app. **Mới** · Hàng người và lịch sử theo lượt, đăng ký §D. Khác N7 ở nút mốc và lịch sử có lượt/điểm kết thúc.
5. **Bảng tương tác** · Ngoài “Ray và tab”, “Thêm mệnh đề”:

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Hàng người, ô dữ liệu | Bấm vùng bất kỳ chọn cả người · — · — · — | Cùng chú giải ở rê và khi focus hàng; lịch sử luôn đọc được | ↑↓ chuyển focus và chọn, Enter chọn hàng đang focus, Tab sang lịch sử | Cột bên đổi người, giữ mốc và cuộn bảng; ô không có tab stop | Chọn hàng trước |
| Tiêu đề mốc và Thu từ lượt này | Bấm mốc mở/đổi mốc; Thu gọn lượt này và các lượt sau · — · — · kéo trên nền bảng | Chú thích mở lượt/xem mốc; ring ở mốc chọn | Tab giữa mốc, Enter/Space; phím điều hướng trên vùng cuộn, thanh cuộn thay kéo | Bảng và lịch sử đồng thời đổi mốc. Lượt cảnh xen giữa không xuất hiện | Mở/thu lại |
| Lịch sử, Đáp án, Điểm kết thúc | Chọn khung bên hoặc bấm Đến mốc · — · — · — | Focus và trạng thái được chọn | ↑↓ hoặc Tab giữa nút nhóm, Enter, Esc về hàng trước nếu vừa vào từ bảng | Mở panel cùng màn. Đến mốc mở đúng Chương/cảnh, không đổi mệnh đề đang chọn | — |
| Ai biết điều này?, người tham gia | Mở bộ chọn, chọn người · — · — · — | Focus ô lọc, trả về nút mở | Tab, ↑↓, Enter, Esc theo bộ chọn | Danh sách nhóm “Đã chọn/Có mặt” và “Toàn Truyện”; ghi nhận chỉ sau thao tác áp | Hoàn tác khi thực sự thêm người |
| Đóng/Mở lại mệnh đề; chọn lý do | Bấm chọn lý do và áp tại mốc · — · — · — | Chữ lý do và dấu ■/▸ đọc khi focus | Tab, Enter/Space; Enter không bấm thao tác nguy hiểm | Điểm kết thúc ■, nêu “Cần mở lại” khi điều kiện gốc đổi; chỉ tác giả đóng. Xem trước nếu có nhiều lượt sau mốc bị loại | Hoàn tác trạng thái trước |
| Lượt mất cảnh: Gắn lại, Ẩn | Mở dropdown mốc hoặc ẩn · — · — · — | Vạch, nhãn Cảnh gốc đã bị xóa | Tab, ↑↓ chọn mốc, Enter, Esc | Gắn lại lấy mốc mới, ẩn khỏi tính; giữ lịch sử và hiển thị lựa chọn khôi phục | Hoàn tác |

6. **Phím mới** · Không thêm. ↑↓ và Enter dùng cục bộ khi focus vùng hàng, không bắt khi Telex/VNI đang ghép và không đổi nhiệm vụ trên ray; §A6.
7. **Trạng thái** · “Chưa có mệnh đề”, “Chưa có lượt. Thêm lượt”, “Không có mệnh đề khớp bộ lọc”, “Đang tải mệnh đề…”, kho bận “Kho đang bận. Thử lại.” (`db.busy`, câu thiết kế); kho khóa “Kho đang bị một chương trình khác giữ” (`vault.locked`); chỉ đọc ẩn ghi, giữ lịch sử và Đến mốc; Wiki/Mệnh đề tắt ẩn tab và ray; Timeline tắt hiển thị Chương; 300 hồ sơ và tên tiếng Việt dài có cuộn, tên đầy đủ ở tiêu đề lịch sử. Năm chủ đề và Tương phản cao có palette chữ/ký hiệu và viền focus.
8. **Chỉ số** · N7 ghi 58 → 40 điều khiển của tab chọn hàng. F4 cũ ghi 54/1.161 của tab và 30/2.359 của A8. Giữ số gốc riêng theo từng khảo sát; F4 mới ở cuối. Đích A8 ≤2.000, mục tiêu chung ≤1.200, 0 lối cụt.
9. **Đối chiếu dữ liệu** · `prop_propositions.question/status/closed_reason`, `prop_turns.chapter_id/scene_id/sort/hidden/orphan_code`, `prop_answers.answer_text/is_final`, `prop_participants.subject_id/subject_kind/role_code`, `prop_endpoints.endpoint_turn_id/state`. `prop_turns.orphan_code` phân biệt mất/cảnh dời. Trạng thái “biết đúng/tin sai” và bản chất/vỏ bọc/lộ mốc lấy từ M7 nếu khả dụng; không suy từ trạng thái tham gia. Khi thiếu nguồn, chỉ hiện lượt tác giả đã ghi và trạng thái chưa có kết quả. Cần chốt payload chi tiết lịch sử theo người/mốc và chính sách đọc M7.

## 3. Tạo mệnh đề, sửa lượt, xóa đáp án

### Màn tạo mệnh đề

1. **Màn** · Hộp vừa A8 §4 / A3 F27, phạm vi Truyện.
2. **Lối vào và lối ra** · Cột công cụ › Mệnh đề › Thêm (3); từ bảng/danh sách bấm Thêm (1). Tạo xong mở câu hỏi mới đúng mốc bắt đầu, focus tiêu đề. Hủy/Esc (1) trả về nút mở và giữ tab/mốc; ưu tiên đóng dropdown mở trước hộp.
3. **Bố cục** · Ba tầng A3. Câu hỏi và đáp án, cảnh bắt đầu và người có mặt, tùy chọn mẫu/gắn hồ sơ/ghi chú. Cảnh mặc định theo con trỏ hoặc Chương, có Nền. Chưa rõ tích hợp, mỗi đáp án được đánh dấu cuối độc lập; bỏ trống cờ cuối thì để mệnh đề mở. Gắn theo mẫu + đối tượng; gõ trùng câu hỏi tự viết thì chặn. Chọn mẫu Khác vẫn cần đối tượng.
4. **Tái dùng** · Dialog, TextField, Checkbox, Button, Dropdown P-B39, A8 §§4–5, A3.
5. **Bảng tương tác** · Dùng “Dropdown hồ sơ”, “Đóng hộp”, “Áp dụng” ở bảng cuối.

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Câu hỏi, đáp án đang gõ | Focus, sửa, thêm đáp án · — · — · — | Focus câu hỏi khi mở; sau khi thêm giữ ô đáp án | Enter ở đáp án thêm chip; Enter ở câu hỏi tạo khi hợp lệ và bộ gõ đã chốt | Báo trùng dưới ô; đề nghị mở mục trùng thay tạo | Xóa đáp án nháp trước khi tạo |
| Chip đáp án cuối, Bỏ đáp án nháp | Chọn cờ cuối hoặc bỏ chip · — · — · — | Nhãn trạng thái chữ và focus cờ | Space/Enter | Giá trị cập nhật trong form, Chưa rõ giữ nguyên | Chọn lại/thêm lại trong form |
| Mốc bắt đầu, mẫu, ghi chú | Chọn/gõ · — · — · — | Thấy ngữ cảnh chương và dấu mục tùy chọn | Tab, ↑↓, Enter, Esc theo bộ chọn | Đổi ngữ cảnh dải lượt; nhãn mẫu tự ráp được sửa, giữ nhận diện mẫu+đối tượng | Đổi lại |

6. **Phím mới** · Không thêm, §A6. Enter tại ô đáp án chỉ nhận khi hết phiên ghép.
7. **Trạng thái** · “Nhập câu hỏi và ít nhất một đáp án”, “Không có hồ sơ khớp”, “Đang tạo…”, “Đã có mệnh đề trùng câu hỏi. Mở mệnh đề đã có” (`input.invalid`, chờ khóa chữ), kho khóa/chỉ đọc hay mô-đun tắt thì ẩn nút tạo; hồ sơ nhiều cuộn trong dropdown, năm chủ đề và chế độ Tương phản cao.
8. **Chỉ số** · Mở trong 3 từ cột công cụ; form và dropdown có số riêng trong F4.
9. **Đối chiếu dữ liệu** · `prop_propositions.question/start_chapter_id/start_scene_id`, `prop_answers.answer_text/is_final/group_key`, `prop_participants.subject_id`. Cần chốt trường mẫu+đối tượng, ghi chú, người “Độc giả” và “Nền” vì DDL hiện cần ít nhất một neo Chương hoặc cảnh. UI cần đích sẵn khi báo trùng.

### Màn sửa hoặc thêm lượt

1. **Màn** · Hộp vừa tại mệnh đề đã chọn và mốc; thủ pháp layout A8 §1.
2. **Lối vào và lối ra** · Từ bảng tại mốc, Sửa lượt hoặc Thêm lượt (1); Bảng lệnh trong ngữ cảnh mệnh đề (Ctrl+Shift+P, gõ nhãn, Enter = 3). Xong về lịch sử tại mốc đã sửa, focus nút Sửa lượt. Esc (1) đóng dropdown đang mở trước, rồi đóng hộp và trả focus nút gọi.
3. **Bố cục** · Mốc và loại trước; Người nói, Người nhận và Gắn với xếp cạnh nhau nếu đủ chỗ, từng dropdown neo vào nút có lọc và nhóm. Đáp án, phản ứng người nghe và ngụ ý (tùy loại) ở dưới. Dropdown cuộn kết quả, không mở cửa sổ giữa màn; phiếu áp ngoại lệ rõ ràng cho P-B39 dù bảng A11 cũ đề cập cửa sổ vừa.
4. **Tái dùng** · Dropdown P-B39 (lọc, nhóm), Dialog, TextField, Button, mẫu A8.
5. **Bảng tương tác** · Dùng “Dropdown hồ sơ”, “Đóng hộp”, “Áp dụng” ở bảng sau, “Mốc bắt đầu” theo form tạo.

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Loại lượt, mốc, đáp án, phản ứng, ngụ ý | Chọn/gõ tại trường, nhập đáp án ngụ ý khi có · — · — · — | Cùng nhãn nơi focus, diễn giải lựa chọn | Tab, ↑↓, Enter; ô ghi chú Enter xuống dòng | Cảnh thay đổi thì cập nhật mốc; thuộc tính không hợp loại giữ trước khi áp, báo trường cần chọn | Hoàn tác cả lượt sau khi áp |
| Người nói / Người nhận / Gắn với | Bấm mở dropdown và chọn · — · — · — | Focus ô lọc; nhóm Đang chọn/Có mặt/Gần đây ở đầu; nhóm Toàn Truyện sau | ↑↓ đến kết quả; Enter chọn; nếu chọn nhiều, Space bật mục, Enter xác nhận nhóm, Tab tới nút Xong; Esc trả về nút | Mục chọn hiện lại trên nhãn; giữ form ngoài dropdown và không chuyển ngữ cảnh | Bỏ/chọn lại trước áp |

6. **Phím mới** · Không thêm, §A6. Ctrl+Shift+P là Bảng lệnh hiện có; không chiếm phím ghép.
7. **Trạng thái** · “Chọn người nói và người nhận”, “Không có hồ sơ khớp”, “Đang lưu lượt…”, giữ form khi `input.invalid` hoặc `db.busy`; bản chỉ đọc giữ nội dung xem, ẩn sửa; Wiki/Mệnh đề tắt ẩn lối, Timeline tắt chọn Chương; 300 hồ sơ và tên dài cuộn; năm chủ đề và chế độ Tương phản cao.
8. **Chỉ số** · Bảng F4 ở cuối. Từ ngữ cảnh đang mở, 1 thao tác tới hộp; ít nhất 24 px.
9. **Đối chiếu dữ liệu** · `prop_turns.chapter_id/scene_id/implication/leans_answer_id/leans_version` và `prop_answers` cho đáp án. Cần chốt trường người nói, người nhận, kiểu và sự việc bên trong lượt, đối tượng Gắn với, phản ứng, tham chiếu đáp án ngụ ý, cách nhóm/ghép các lượt khi không có Timeline. Mẫu chọn một người để kiểm focus; đặc tả cho phép tập người khi hợp đồng hỗ trợ.

### Màn xem trước xóa đáp án

1. **Màn** · Hộp xem trước A11, đáp án bên trong mệnh đề.
2. **Lối vào và lối ra** · Từ bảng: Đáp án › Xóa ở dòng (2); từ ngữ cảnh mệnh đề dùng Bảng lệnh › gõ “Xóa đáp án” › Enter (3), chọn đáp án trong khung xem trước. Đóng/Hủy trở về hàng đã gọi. Gỡ xong focus hàng liền kề (hoặc tiêu đề danh sách); Hoàn tác phục hồi đáp án, thứ tự và focus.
3. **Bố cục** · Tên đáp án trước, nhóm “Có lượt dùng”, “Đáp án cuối” và số lượng tác động dưới. Nếu có tham chiếu thì chặn gỡ, hiện Xem lượt để đi tới đích có thể sửa; nếu là đáp án cuối thì trở về dòng để đổi lựa chọn cuối trước. “Chưa rõ” không đưa vào danh sách có thể xóa. Cách hẹp trong mẫu: gỡ đáp án không tham chiếu và không phải đáp án cuối, lưu phiên bản cũ để có thể hoàn tác. Cách sẽ chốt nếu cần xóa vĩnh viễn: mô tả chính xác dữ liệu mất, xác nhận riêng sau xem trước; Enter mặc định không xác nhận.
4. **Tái dùng** · A11 xem trước, A3 F24, Dialog, Button. **Mới** · Xem trước tác động xóa đáp án trong lượt và danh sách đáp án.
5. **Bảng tương tác** · Dùng “Đóng hộp” và các hàng sau.

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Xóa ở hàng đáp án | Bấm mở xem trước · — · — · — | Nút phụ lộ cả khi focus hàng; tên đáp án có trong tên truy cập | Tab đến nút, Enter mở | Liệt kê đáp án sẽ gỡ, tham chiếu giữ nguyên | — |
| Xem lượt hoặc về đáp án cuối | Bấm nhảy đến lượt/đóng hộp trở về đáp án · — · — · — | Tới lượt tương ứng, focus Sửa lượt | Tab, Enter, Esc | Chưa xóa gì; cập nhật xem trước khi quay lại | — |
| Gỡ đáp án, Hoàn tác | Bấm Gỡ; nếu hợp lệ hiện Hoàn tác trong toast · — · — · — | Sau gỡ focus nơi có thể tiếp tục; focus toast vẫn đọc được | Tab, Enter/Space; Esc hủy | Cập nhật danh sách và phần liên quan trong cùng lần, giữ những lượt cũ | Phục hồi đúng `answer_id` và phiên bản |
| Xác nhận nếu có xóa vĩnh viễn | Bấm nút chính nêu đúng đối tượng · — · — · — | Focus Hủy, trạng thái nút nguy hiểm | Esc/Enter mặc định hủy hoặc giữ hộp; bấm có chủ ý để xác nhận | Nêu tác động sau xác nhận, cập nhật khung tại chỗ | — |

6. **Phím mới** · Không thêm, §A6.
7. **Trạng thái** · “Không có lượt dùng đáp án này”, “Có lượt đang dùng đáp án này”, “Đáp án này đang là đáp án cuối”, “Đang cập nhật…”, lưu lỗi giữ trạng thái cũ, xem trước lại nếu tham chiếu đổi. Chỉ đọc/mô-đun tắt ẩn xóa; nhiều lượt tham chiếu hiện số và danh sách cuộn; năm chủ đề và chế độ Tương phản cao.
8. **Chỉ số** · 2 từ bảng hoặc 3 qua Bảng lệnh trong ngữ cảnh. Đo ở F4. Không có nút gỡ khi bị chặn.
9. **Đối chiếu dữ liệu** · D-03 và khóa ngoại từ `prop_turns.leans_answer_id/leans_version` sang `prop_answers.answer_id/answer_version`. Cần chốt các nguồn tham chiếu ngoài M6, gỡ mềm, thời hạn/điểm ghi hoàn tác, ảnh hưởng nếu gỡ đáp án cuối và có cho phép chuyển tham chiếu hàng loạt không. Mẫu đặt chặn khi còn tham chiếu.

### Bảng chung cho các hộp

| Phần tử | Chuột bấm · đôi · phải · kéo | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Dropdown hồ sơ | Mở, gõ, chọn · — · — · — | Ô lọc focus khi mở, chuột ra ngoài trả trigger; tên dài có chú thích đầy đủ | ↑↓, Space/Enter, Tab, Esc; giữ phím cho bộ gõ khi ghép | Kết quả nhóm, không khớp có câu tại chỗ. Danh sách dài cuộn, hộp chính vẫn cùng cấp | Đổi lựa chọn trước khi áp |
| Đóng hộp, Hủy | Bấm đóng · — · — · — | Focus trả nút gọi | Esc đóng dropdown trước, sau đó đóng hộp; Tab trong hộp | Bỏ thay đổi chưa áp, đưa về ngữ cảnh trước | — |
| Áp dụng, Tạo, Thêm lượt | Bấm nút chính · — · — · — | Focus đầu lỗi hoặc tiêu đề nơi tới | Enter/Space; Enter lúc bộ gõ ghép nhường bộ gõ | Lỗi giữ form; thành công cập nhật đích và toast nếu hoàn tác được | Hoàn tác một lần cho cả giao dịch |

## Thay đổi đề nghị cho F1, F2, F3, F4 và F5

F1 nối Soạn thảo › ＋ tab › Mệnh đề và ô Mệnh đề của cột công cụ về cùng bảng đầy đủ. F2 cập nhật hai hàng A8:

| Chức năng | Trước → sau |
|---|---|
| w6 · Tab Mệnh đề | 3 → 3 qua ＋ tab. Qua ô cột công cụ vẫn 2 đến danh sách ngắn |
| wk6 · Bảng đầy đủ | 4 và lối chưa có → 3 qua ô Mệnh đề › hàng; 4 qua tab danh sách |
| Tạo, sửa lượt, xóa đáp án | Tạo 3 qua ô Mệnh đề; sửa/thêm 1 từ bảng hoặc 3 qua Bảng lệnh đang có ngữ cảnh; xem trước xóa 2 từ bảng hoặc 3 qua Bảng lệnh |

F3 hàng Mệnh đề: Tạo mở form A8; Xem nối bảng; Sửa gồm sửa/thêm lượt; Xóa là gỡ đáp án không tham chiếu có tác động đã xem; Hoàn tác trở lại trong mẫu, nguồn lưu cần chốt.

F4 đo lại trên Chromium ở 1440 × 900. Đếm điều khiển trong lát cắt đang hiện, kể cả từng hàng chọn người; hộp nổi tính riêng. Số ký tự lấy từ chữ của lát cắt sau khi gộp khoảng trắng. Các nút chủ đề, trạng thái và Đặt lại của trang tài liệu nằm ngoài số đo. Số trước lấy từ F4 và N7.

| Màn | Điều khiển/ký tự trước → sau |
|---|---|
| Ô cột công cụ | — → 8/314 |
| Danh sách tab, lọc mở khi cần | Tab trước N7 54/1.161 → 16/399; 26/755 khi mở lọc |
| Bảng đầy đủ/khung lịch sử | A8 30/2.359 → 19/500 |
| Đáp án | — → 19/431 |
| Điểm kết thúc | — → 18/527 |
| Hộp tạo | Lối cũ ra toast → 8/220 |
| Hộp sửa lượt | — → 11/334; 16/390 khi mở một dropdown |
| Xem trước xóa | — → 2/107 |

F5 N5 ghi **Đã vẽ mẫu** cho Tab Mệnh đề (giữ N7), bảng đầy đủ A8 và tạo/sửa lượt/xóa đáp án. Đưa các mục tên trên vào lần ghép P-T21; A1.2 hàng ghép 13 tham chiếu màn đích theo 09 M6.

Đích bấm nhỏ nhất đo được 32 px. Số cao nhất trong các lát cắt đo là 26 điều khiển và 755 ký tự khi mở bộ lọc. Ở mẫu nhiều dữ liệu, các hàng và các nút trong dropdown cuộn trong vùng của chúng.

## Đoạn tra bổ sung

- `thiet-ke-man.md` §8.2, §8.5, §11.4 ô 6; `bang/A10-Bo-cong-cu.dc.html` khối kiểu trong `<helmet>`, đầu trang và mục 1 để đối chiếu khuôn.
- `tra-cuu-thiet-ke.md` §A1–A7 9–112, §B 115–168, §C1 172–204, §D 227–234 và PR #293/#297/#298.
- Bản chữ `van-ban/`: F5 52–65; A8 22–148; A12 24–25, 36–64; T4 8–52; A11 9–22, 78–99; A1.2 38–39, 49–50, 65–71, 77 và 157; A3 556–583; F1 17–67, F2 16–29, F3 21–35, F4 15–48, Trang-thai 7–30. F2 HTML 999, F3 HTML 1020, F4 HTML 1026 lọc các hàng Mệnh đề.
- `A0-Trang-tong.md` 214–218 để xác nhận lối trong cột công cụ và trạng thái Chương trống của A0; A8 mô tả bảng riêng, F5 N7 mô tả cách chọn hàng. Bản sao trên main tại `ed383b7`.
- 09 987–1014; D-03/D-15 theo danh sách việc 23/11 dòng 121, 133; `sqlite/workspace/m06_prop/0001_khoi_tao.sql` 1–97, `loi.toml` 20–31.

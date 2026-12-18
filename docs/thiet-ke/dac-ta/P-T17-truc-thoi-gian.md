# Lilikan · Đọc và đối chiếu các mạch trên trục thời gian

Mẫu dùng dữ liệu tạm của Truyện «Mùa gió chướng» và Chương 12 «Cầu Bến Gió». [Lát cắt trên trục](../mau/P-T17/timeline-va-thoi-gian.html#truc).

## 1. Màn

**Timeline theo thời gian thế giới**, ở Truyện và phạm vi Quyển đang xem nếu có. Đây là phần mở rộng TL‑09 của trục A16 §4/A17 §3 cho nhánh, vòng lặp, tầng thực tại và điểm đi–đến. Các lối xuất hiện khi Timeline và Lịch đáp ứng mức Nâng cao theo 09 M4 §2 và M5 §1. Trạng thái đọc vẫn dùng mốc chốt trong 17 §6.1.

## 2. Lối vào và lối ra

| Từ đâu | Đi tới đâu | Thao tác | Quay lại, focus |
|---|---|---:|---|
| Tab Timeline | Chọn trục Thời gian thế giới. Nếu các mạch đã dùng được, chọn mạch ở Hiện mạch | 1 tới trục khi tùy chọn đang thấy; tối đa 3 tới mạch | Quay lại về trục trước, giữ Quyển, vị trí kể đang chọn và trạng thái cuộn |
| Trục đang xem | Chọn dấu, cảnh hoặc cụm để xem căn cứ | 1; thêm 1 để chọn thành viên trong cụm | Esc về dấu/cụm; khi cuộn giữ đích đang đọc |
| Khung đọc chuyến đi | Chọn đầu còn lại; từ đó có thể quay về đầu trước bằng cùng nút | 1 | Đưa điểm tương ứng vào giữa khung nếu ở ngoài tầm, focus vào điểm đó. Chọn lần nữa đi ngược cặp |
| Mốc rẽ | Mở Nhánh theo A13 §5 trong cùng phạm vi | 1 từ khung đọc | Hủy hoặc Quay lại về dấu điểm rẽ, giữ mốc và nhánh đang xem |
| Cảnh/mốc đang thiếu căn cứ | Mở cảnh hoặc việc Cần gắn lại của nguồn | 1 từ chi tiết | Hủy về mục cũ; khi đã xử lý làm mới đúng cảnh/mốc |

Từ thanh điều hướng, đến Timeline của Truyện theo F2 t1 mất 2 thao tác. Bảng lệnh mở **Thời gian thế giới** theo Truyện đang xem bằng Ctrl+Shift+P và Enter sau khi gõ lọc. Nếu mức chưa đủ, dùng lối xem trước theo T11 §2 tại tab. Khi mô-đun Timeline tắt, T11 giữ lối Công cụ và kiểm tra và ẩn lối thực thi.

## 3. Bố cục

1. Trên đầu trục giữ lựa chọn trục và **Khoảng cách** của A17, thêm bộ chọn đơn **Hiện mạch** theo A12 vì có hơn ba lựa chọn.
2. Trục ngang giữ thứ tự thời gian thế giới. Mỗi làn có tên và dạng đường biên riêng, cùng vạch thời điểm khi đã có ánh xạ. Làn nền là nhánh đang xem. Làn phụ chỉ hiện theo lựa chọn và dữ liệu của phạm vi. **Mốc trong tầng** dùng làn riêng; chỉ căn vào thời gian thế giới khi có căn cứ quy đổi. Nếu chỉ biết cảnh nào kể giấc mơ, hiện tên cảnh/Chương trong làn và giữ mốc tầng ở phần chưa quy đổi.
3. Khung đọc tại điểm cho tên mạch/nhánh, năm hoặc quan hệ tương đối, tên cảnh và vị trí kể, căn cứ. Với chuyển thời gian, hiện cả **Theo năm** (160 rồi 220) và **Theo Hạnh** (đi năm 220 rồi đến năm 160). Ở 1100 px, khung đọc nằm dưới trục. Lưới trục cuộn hai chiều bên trong vùng riêng.
4. Chuyến khứ hồi có hai cặp đi–đến nếu cả hai chuyến được ghi. Cặp đầu mút đọc theo quan hệ đã xác nhận. Đường dẫn thể hiện hướng di chuyển, không là một đoạn thời lượng. Ký hiệu có nhãn **Đi**, **Đến**, **Điểm rẽ**, **Đặt lại**. Màu giúp phân biệt làn cùng với chữ, nét và hình.
5. Điểm cùng làn sát dưới 24 px ở tỷ lệ đang xem dùng một đích đại diện theo N12. Chọn cụm mở danh sách theo mốc, rồi theo thứ tự kể khi cùng mốc. Mỗi thành viên còn mở được bằng hàng tối thiểu 24 px. Các điểm khác ngữ cảnh không bị gộp thành một thời điểm: chúng giữ làn, dòng hoặc lượt riêng. Các cặp đi–đến vẫn đọc được trong khung chi tiết kể cả khi một đầu nằm trong cụm hay ngoài tầm.

## 4. Thành phần tái dùng

| Thành phần | Nguồn | Dùng cho |
|---|---|---|
| Nút, hàng, bộ chọn | §A2–3, Button, SelectableList, A12 Dropdown | Chọn lớp, mức khoảng cách, thành viên cụm và cặp đi–đến |
| Khung chi tiết, menu, xem trước | A11 §3–4 và A3, §A4–5 | Đọc chi tiết, menu cảnh, xem mốc thử/chốt theo luồng sẵn có |
| Điểm rẽ và luồng mở nhánh | A13 §5, mốc sơ đồ A13 theo §D | Nhánh có điểm rẽ; luồng ghi vẫn ở A13 |
| Trục, làn lịch và con trỏ theo giờ thế giới | A16 §1, §4; A17 §2–3; F5 N12 | Nền, cấu hình, khung cuộn, nhãn và nhóm chấm |
| **Mới** Dấu nhánh, lượt lặp, tầng thực tại và cặp đi–đến | [Mẫu §7](../mau/P-T17/timeline-va-thoi-gian.html#truc), đăng ký §D | Làn trục thế giới và đối chiếu các mạch; thêm quan hệ đọc theo cặp, tên lượt, mốc đặt lại và giới hạn quy đổi giữa các tầng |

## 5. Bảng tương tác

| Phần tử | Chuột: bấm · nhấp đôi · phải · kéo | Rê và focus | Bàn phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| Nền trục | Bấm nền bỏ xem nhanh · — · — · kéo nền để tịnh tiến hai chiều. Có thanh cuộn dọc/ngang. Bánh xe cuộn dọc, Shift+bánh xe cuộn ngang, Ctrl+bánh xe đổi khoảng cách quanh con trỏ | Nền có chỉ báo kéo; viền khi focus vùng. Phép phóng áp dụng khi con trỏ ở trong trục | Khi focus nền: ↑↓/←→ dịch theo hướng, Page Up/Down cuộn theo khung; tới bộ chọn Khoảng cách bằng Tab, chọn nấc nhỏ/vừa/lớn bằng phím | Cuộn và phóng chỉ đổi khung nhìn, giữ con trỏ mốc đang đọc. Tại mép trục, tác giả có thể đưa con trỏ ra ngoài vùng để cuộn trang. | — |
| Hiện mạch, Khoảng cách | Bấm và chọn · — · — · — | Nhãn nêu loại mạch hoặc khoảng cách; gợi lý do khi thiếu nguồn | Tab và phím bộ chọn A12, Esc đóng | Lọc làn giữ người, mốc, dòng nếu còn hợp lệ; đích bị ẩn thì focus về bộ chọn, đọc «Đang xem theo…» | — |
| Cảnh và điểm gần nhau | Bấm đặt điểm đọc hoặc mở danh sách cụm · mở cảnh · menu cảnh nếu có · — | Tên cảnh, mốc, làn và loại quan hệ bằng chữ; cả khi rê lẫn focus | Tab tới dấu; Enter/Space chọn. Trong danh sách dùng ↑↓, Enter mở thành viên, Esc trả focus về cụm | Chi tiết hiện tại chỗ, dấu được chọn có viền. Tên dài đọc đủ ở khung chi tiết. | — |
| Điểm đi/đến | Bấm một đầu để đọc cặp · mở cảnh ở đầu đã chọn · menu cảnh nếu có · — | Nêu Đi/Đến, nơi, mốc tuyệt đối/tương đối và làn. Hai đầu cùng được làm nổi khi chọn một đầu | Enter/Space chọn; Tab tới nút Điểm còn lại, Enter đưa điểm đó vào khung. Nếu đầu kia nằm trong cụm, mở danh sách và focus thành viên | Hiện hai thứ tự và nút đến đầu còn lại. Thiếu đích hiện «Chưa gắn điểm đến» trong chi tiết, có lối mở cảnh nguồn | — |
| Điểm rẽ | Bấm đọc phạm vi · mở nhánh qua A13 · cùng menu nếu có · — | Tên nhánh gốc, nhánh mới, mốc rẽ và chính thống/giả định | Enter/Space; Esc về dấu; Quay lại giữ chọn | A13 xử lý mở, tạo và xem phạm vi kế thừa. Lát cắt đọc dữ liệu nhánh đang chọn | Theo A13 và 09 M4 §3 khi áp thay đổi |
| Mốc đặt lại và lần lặp tương ứng | Bấm chọn lượt, dùng hàng tương ứng trong chi tiết để so · — · — · — | Tên lượt, mốc đặt lại, sự kiện và căn cứ | Tab đến hàng, Enter mở lượt đó; Esc về lượt trước | Liệt kê lượt có căn cứ; thiếu liên kết thì hiện «Chưa nối với lượt khác» và vẫn xem được sự kiện nguồn | — |
| Điểm trong tầng thực tại | Bấm đọc tầng và cảnh kể · mở cảnh nguồn · menu cảnh nếu có · — | Nêu tầng, mốc trong tầng, mức đã quy đổi và hệ quả xác nhận | Enter/Space mở; Esc về dấu | Các hệ quả chỉ đi qua tầng nếu được xác nhận. Việc chưa có căn cứ có lối về cảnh hoặc Cần gắn lại | — |
| Ghi quan hệ thời gian · đề xuất | Bấm ⋯ của sự kiện và chọn loại thao tác → form dùng chung A3, hoặc A13 cho rẽ nhánh · — · cùng menu sự kiện · — | Đọc tên sự kiện, mạch và mốc đang làm | Shift+F10 mở menu, ↑↓ chọn, Enter mở; Esc về mốc. Giữ focus gần trường bị lỗi | Dùng trường tối thiểu bên dưới. Sửa ngữ cảnh của nhiều bản ghi cần xem trước. Lưu xong mở lại lát cắt ở mốc đang sửa. | Hoàn tác một lần cho nhóm đã áp. |
| Mốc đang thử · A17/09 | Chọn để đối chiếu, xem ảnh hưởng trước khi dùng Chốt vị trí · — · dùng cùng menu của mốc · kéo theo luồng mốc thử đã có hoặc dùng lối xem trước | Viền đứt và chữ «Đang thử» | Tab đến mốc, Xem ảnh hưởng và Chốt vị trí; Esc giữ mốc đang chốt nếu chưa áp | Xem tác động khi đổi các cảnh, bản ghi, mốc độc lập hoặc quan hệ. Chốt áp các mục đã xác nhận trong một lần; việc còn vướng vào Cần xử lý. | Hoàn tác nhóm theo 09 M4 §3, kiểm các mục đã đổi sau lần chốt |

Cử chỉ kéo nền khác với kéo mốc. Kéo trên dấu không tự ghi mốc. Bản HTML dùng vùng cuộn gốc để mô phỏng vị trí, bộ chọn Khoảng cách và các nút đọc điểm. Quy tắc kéo nền, Ctrl+bánh xe, focus cụm và ghi mốc thuộc đặc tả cho phiếu dựng.

### Trường tối thiểu khi ghi

| Lối vào ở mốc | Trường và kiểm tra |
|---|---|
| Rẽ nhánh… | Mở A13. Lấy nhánh gốc và điểm rẽ từ ngữ cảnh, chọn nhánh mới và phạm vi trước khi áp. Nhánh mới kế thừa dữ liệu tới điểm rẽ theo 09 M4 §3. |
| Ghi lượt lặp… | Chọn dòng và lượt, mốc đặt lại, các sự kiện của lượt. Chỉ nối sự kiện với lượt khác khi tác giả chọn căn cứ tương ứng. Việc trùng mốc tuyệt đối giữa các lượt vẫn hợp lệ. |
| Gắn tầng thực tại… | Chọn tầng và cảnh đang kể; chọn hệ quả qua tầng nếu đã xác nhận. Mốc theo tầng được giữ riêng nếu chưa có căn cứ quy đổi. Chỉ thay tầng của sự kiện được chọn, các bản ghi liên quan cần rà hiện trong xem trước. |
| Nối điểm đi và đến… | Mốc đang chọn điền sẵn một đầu; chọn vai trò Đi/Đến, đầu còn lại và người đi. Cần cả hai đầu hợp lệ trong phạm vi đã chọn để ghi. Mốc đến có thể sớm hơn mốc đi. Không tự chuyển các neo độc lập theo liên kết này. |

Tên các lối trên là chữ giao diện đề xuất. Các mục ghi chỉ xuất hiện khi đã có hợp đồng cho loại quan hệ và tác giả có quyền sửa. Lát cắt ưu tiên phần đọc để kiểm đồng thời các mạch trên trục.

## 6. Phím mới

Không gán tổ hợp toàn cục mới. Đã đối chiếu tra cứu §A6, P10b §3 và phím vùng của T4, A11. ↑↓/←→ và Page Up/Down chỉ có nghĩa cuộn khi focus ở nền trục. Chọn khoảng cách qua bộ chọn A12. Bảng lệnh dùng Ctrl+Shift+P sẵn có. Khi Telex/VNI đang ghép, Esc, Enter và mũi tên nhường cho bộ gõ trước khi chuyển vùng, đóng lớp hay áp tác vụ.

## 7. Trạng thái

| Trạng thái | Chữ và lối tiếp |
|---|---|
| Bình thường | «Hành trình của Hạnh» đọc được cả thứ tự năm và thứ tự Hạnh trải qua. |
| Lần đầu | «Mạch này chưa có thời gian đặc biệt.» Cho về A17 nếu đủ mức và quyền. Khi chưa định được mốc, vào nhóm «Chưa đặt được lên trục». |
| Lọc trống | «Không có mốc nào khớp với mạch đang xem.» Cho chọn Tất cả mạch, giữ điểm đang xem nếu còn hợp lệ. |
| Đang tải | «Đang tải các mạch…» ngay ở vùng trục, giữ tiêu đề và lối Quay lại. |
| Lỗi | «Mốc này đang ở Lưu trữ.» dùng ngữ nghĩa `notfound.archived`; mở Lưu trữ hoặc quay lại mốc gần nhất. Khi mất neo, «Cần gắn lại» giữ cảnh nguồn và căn cứ cũ. |
| Chỉ đọc, kho khóa | «Kho đang mở chỉ đọc.» giữ các đường xem. Với `vault.locked`, dùng hộp kho khóa chung và Thử lại sau khi kho được giải phóng. |
| Thiếu mô-đun/mức | Khi thiếu mức, giữ Thứ tự kể và lối Bật Ngang, Làn theo T11. Khi tắt mô-đun ẩn các điểm mở trục thế giới và lớp TL‑09, giữ lối cấu hình. |
| Nhiều dữ liệu | Thử 500 Chương, tên tiếng Việt dài và nhiều sự kiện trùng vị trí. Giữ cuộn trong trục, cụm không chồng đích, danh sách dài vẫn dùng bàn phím. |
| Năm chủ đề và Tương phản cao | Dùng token A1.1/A1.2 và màu hệ thống Windows. Dấu Đi/Đến, làn có chữ và hình, viền focus thấy ở từng chủ đề. |

## 8. Chỉ số

- Trước: A17 §1–3 có lịch, mạch kể lại và trùng sinh. F4 đo khung Các lịch trên trục của A17 là 61 điều khiển và 1.603 ký tự sau quy đổi. TL‑09 chưa có khung trước, số của A17 phục vụ đối chiếu bối cảnh.
- Sau: xem [số đo lát cắt](../mau/P-T17/timeline-va-thoi-gian.html#so-do). Mở một dấu trong 1 thao tác, một thành viên cụm trong 2 thao tác. Đọc và sang điểm còn lại trong 2 thao tác. Đích hiển thị từ 24 px, tối đa bốn cỡ chữ, khung đọc xuống dưới ở 1100 px.
- Khi ghép vào A17/A0, đo lại toàn khung 1440 × 900 theo F4, từng trạng thái bộ chọn, chi tiết và cụm. Kiểm cả trường hợp hàng chi tiết nhiều mạch và nhãn dài. Không để mục nào chỉ dẫn tới thông báo chờ bước sau.

## 9. Bảng đối chiếu dữ liệu

| Chữ/số trên trục | Nguồn đã mô tả | Cần chốt với chủ dự án |
|---|---|---|
| Cầu Bến Gió, Hạnh qua cầu, Chương 12 | `tl_scenes.title`, vị trí kể từ `tl_scene_parts`, `anchor_revisions` và thứ tự Chương hiện hành (17 §6.1, 09 M4 §1) | — |
| Năm 160, năm 220 | Mốc thế giới theo 09 M5 §2–4. Tên, bậc và mốc hiển thị theo cơ chế lịch A16 §7 | Hợp đồng đọc mốc thế giới/vị trí quy đổi, kể cả mốc tương đối và mốc dự kiến. |
| Đi, đến, trải nghiệm của Hạnh | 09 M5 §4 giữ mốc đi, đến và quan hệ du hành. Thứ tự trải nghiệm đọc quan hệ, thứ tự năm đọc mốc thế giới | Hợp đồng ghép cặp điểm, người đi, trạng thái thiếu đích. Lát cắt chỉ chọn và đọc quan hệ đã ghi. |
| Điểm rẽ, Nhánh chính, Nhánh giả định | 09 M4 §3 và M5 §4; A13 §5; nhánh gốc, nhánh mới và phạm vi chính thống/giả định | Hợp đồng ánh xạ điểm rẽ từ vị trí kể sang mốc thế giới. Trường thiếu mốc hiện theo vị trí kể. |
| Lượt 1, Lượt 2, Đặt lại | 09 M5 §4: dòng, lượt, mốc đặt lại, sự kiện và liên kết lần tương ứng | Hợp đồng xác định lượt tương ứng. Cần căn cứ tác giả trước khi liên kết. |
| Giấc mơ, Tiếng đò, Hạnh nhớ tiếng đò | 09 M5 §4: tầng của sự kiện, cảnh đang kể và hệ quả xác nhận; 09 M7 §2: trạng thái phân dòng/tầng | Hợp đồng đọc tầng/hệ quả và quy tắc quy đổi giữa tầng. Khi thiếu giữ trục cục bộ và cảnh nguồn. |
| Có mặt/Được nhắc, Được kể, Được biết | 09 M4 §4, M7 §3, 17 §6.1. Timeline sở hữu diễn biến, Wiki giữ điều đã biết và giới hạn tiết lộ | Tra đọc theo mốc chốt, nhánh, người nhận và quyền trước khi hiện chữ hoặc số đếm. |
| 2 cảnh trong cụm | Số phần tử đã đủ điều kiện hiện trong một cụm tại tỷ lệ đang xem | Đây là giá trị suy ra khi vẽ, không phải trường lưu hay số cố định. |

### Quyết định hẹp để dựng mẫu

Dùng nhánh có sẵn, lớp xem và các liên kết đã có căn cứ. Quyết định về tạo/sửa quan hệ thời gian trong cùng khung để chủ dự án chốt cùng hợp đồng đọc/ghi. Khi hợp đồng cho phép ghi, dùng form chung A3/A17 và luồng xem trước của Timeline, giữ ba ngữ cảnh tự sự độc lập.

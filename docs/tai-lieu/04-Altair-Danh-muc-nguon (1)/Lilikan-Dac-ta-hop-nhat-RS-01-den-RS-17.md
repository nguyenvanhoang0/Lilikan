# Lilikan · Đặc tả hợp nhất RS-01 đến RS-17

**Ngày 18/11/2026**

Bản này hợp nhất các quyết định đã chốt trong trao đổi và bổ sung phương án triển khai cho các điểm còn mở trong bản rà soát. Khi tra một mã RS, áp dụng quy tắc ở đây cho các điểm đã được xử lý. Những lựa chọn bổ sung có tác động đến trải nghiệm và cách đo được nêu trong mục 7.

## 1. Soạn thảo, khung phụ và Viết tiếp

| Mã | Quy tắc áp dụng |
|---|---|
| **RS-01 · Quyền sửa** | Mỗi không gian sáng tác có tối đa một khung được sửa. Các cửa sổ mở cùng không gian chia sẻ quyền này. Lưu, tự lưu và hoàn tác trỏ đúng nhánh, Doc và phiên bản. Khi chuyển quyền, hoàn tất lượt nhập đang diễn ra và lưu. Nếu lưu lỗi, giữ khung và phần đang sửa để tác giả thử lại. Khung khóa vẫn cho đọc, tìm, cuộn và sao chép. Mở khóa qua nút hoặc phím tắt cấu hình được. Vùng nhận thao tác nhấp nhiều lần cần kiểm thử với thao tác chọn chữ. |
| **RS-02 · Hai khung phụ** | Hai khung phụ có cùng khả năng và lịch sử mở riêng. Tối đa một khung phụ giữ vai trò linh hoạt để nhận lần mở tham chiếu nhanh tiếp theo. Chuyển vai trò giữ nguyên nội dung, vị trí đọc, lịch sử và quyền sửa ở khung hiện tại. **Quay lại** phục hồi mục vừa mở ở đúng khung. Lần đầu mở Soạn thảo dùng một khung. Lệnh Đối chiếu mở hai khung khi đã chọn bản đối chiếu. Khung thứ ba mở theo nhu cầu. Triển khai hai khung trước và thêm khung thứ ba trên cùng cơ chế. |
| **RS-03 · Viết tiếp** | Mở bản thảo tại phiên bản mới nhất trong nhánh theo mặc định. Nếu tác giả đã chọn bản chính, dùng đúng bản đó. Mở bản cũ để đọc chỉ cập nhật lịch sử đọc. Khi lùi về bản cũ để viết tiếp, lần sửa được lưu thành công đầu tiên tạo phiên bản lớn kế tiếp, ví dụ `v5 · phát triển từ v3`, đồng thời ghi chính xác mốc nguồn như `v3.2`. Bản mới trở thành bản chính khi lưu thành công. Mốc theo phiên giữ dạng `v5.1`, `v5.2`. |

**Ba đích mở lại.** Quay lại của khung lấy tài liệu, phiên bản và vị trí đọc từ lịch sử riêng của khung. Viết tiếp trên một bản thảo mở bản chính và khôi phục vị trí viết tương ứng trong nhánh, nếu có. Viết tiếp ở cấp không gian ưu tiên bản thảo vừa sửa và lưu, kể cả khung phụ, rồi áp dụng quy tắc mở bản chính của bản thảo đó. Nếu chưa có lần sửa được lưu, ưu tiên bản ở khung chính. Bản đã đăng luôn mở đúng mốc đã ghim theo RS-15.

**Mở nhanh khi đang sửa.** Nếu khung linh hoạt cũng đang nắm quyền sửa, lưu thành công rồi mới thay nội dung. Tham chiếu mới mở ở trạng thái khóa. Khung phụ đang ẩn có thể hiện lại để nhận tham chiếu nhanh, vẫn theo quy tắc khóa của RS-17.

## 2. Chương, cảnh, sự kiện, Wiki và Ý tưởng

| Mã | Quy tắc áp dụng |
|---|---|
| **RS-04 · Cảnh và sự kiện** | Sự kiện ghi việc xảy ra trong thế giới truyện. Cảnh ghi phần bản thảo kể diễn biến. Tham gia sự kiện, xuất hiện trong cảnh và được nhắc là các quan hệ riêng. Một sự kiện có thể được kể qua nhiều cảnh. Một cảnh có thể gồm nhiều phần qua nhiều chương. |
| **RS-05 · Định danh và neo cảnh** | Chương giữ ID khi đổi số hoặc chuyển quyển. Bản gốc và bản dịch là các Doc riêng liên kết với cùng chương. Wiki và Ý tưởng cũng dùng hợp đồng Doc cho định danh, lưu, mở và phiên bản, đồng thời giữ cấu trúc dữ liệu riêng. Cảnh và sự kiện có ID riêng trong Timeline. Bản ghi đang dùng được tìm theo nhánh và ID, còn bản lịch sử trỏ thêm đúng mốc nội dung. |
| **RS-06 · Nơi ghi** | Wiki sở hữu thuộc tính và trạng thái. Timeline sở hữu cảnh, sự kiện, quá trình và lý do. Soạn thảo lưu bản văn và mở Wiki từ tên hoặc bí danh khớp. Khớp nhiều hồ sơ thì cho tác giả chọn. Tìm kiếm đọc và lập chỉ mục từ các nguồn. Các thao tác xác nhận quan hệ đi qua mô-đun sở hữu quan hệ, kể cả khi nút xác nhận nằm ở Soạn thảo. Hai lần xác nhận cùng nhánh, loại quan hệ, nguồn và đích dùng chung một liên kết; các căn cứ khác nhau có thể cùng gắn vào liên kết đó. |
| **RS-07 · Dấu vết sử dụng** | Ý tưởng có bốn nhãn đã chốt. Nếu vừa dùng trực tiếp vừa đưa vào Wiki, thẻ hiện **Đã sử dụng** và chi tiết giữ cả hai đường. Nếu chỉ đưa một phần vào Wiki, ghi rõ phần đã đưa. Wiki hiện **Đã sử dụng** hoặc **Chưa sử dụng**, nâng cao cho xem chương và cảnh. Chỉ tính liên kết hoặc nơi dùng đã xác nhận. Chi tiết phân biệt **Đã từng dùng** với **Đang được tham chiếu**. |
| **RS-14 · Dùng chung và rẽ nhánh** | Khi đưa Wiki, Ý tưởng hoặc Timeline dùng chung vào một truyện để sử dụng và chỉnh trạng thái, mặc định tạo bản sao riêng, giữ đường về bản gốc. Tham chiếu chung đã có vẫn mở về đúng mục. Tác giả chọn **Tạo bản sao cho truyện** trước khi chỉnh riêng mục đang dùng chung. Khi rẽ nhánh, các mục đã dùng đến điểm rẽ có phiên bản riêng kế thừa đúng trạng thái tại mốc đó. Các mục chưa dùng có thể mang sang theo lựa chọn trong bước xem trước. |

### Neo và tách chương

- Neo của từng phần cảnh lưu Doc, nhánh, phiên bản và hai đoạn biên. Phạm vi gồm cả đoạn đầu và cuối, có thể chồng lên phạm vi của cảnh khác.
- Khi thao tác sửa văn bản chạm vùng gắn cảnh, tạm gỡ neo của các phần bị chạm, giữ ID cảnh và lưu ngay hai câu biên của neo cũ cùng trạng thái chờ. Khi đóng bản thảo, tự gắn lại nếu hai câu biên còn nguyên và xác định được một cặp đúng thứ tự. Nếu còn mơ hồ, nhắc gán lại. Nếu app đã thoát hoặc tác giả để sau, đưa những neo còn thiếu vào Backlog. Chỉ áp dụng cho cảnh từng được gắn.
- Tách chương chuyển văn bản và neo mà Lilikan xác định được sang chương đích. Cảnh dàn ý được chọn trong bước xem trước. Khi điểm ngắt đi qua một cảnh, tác giả chọn **Giữ cùng cảnh ở hai chương** hoặc **Tách thành hai cảnh**. Chia, gộp hay gán lại thành công kết thúc nhắc việc của neo cũ. Hoàn tác thao tác tách khôi phục văn bản, vị trí các cảnh và neo tương ứng.
- Khi rẽ nhánh giữa một cảnh, nhánh mới kế thừa phần đã có đến điểm rẽ. Cảnh được đánh dấu **Chưa kết thúc tại điểm rẽ**. Các liên kết trỏ quá điểm rẽ được liệt kê để tác giả chọn mang sang như kế hoạch hoặc để lại. Nếu cần dùng dữ kiện đi cùng bản văn cũ mà lịch sử thiếu mốc tương ứng, yêu cầu chọn mốc trước khi xác nhận mục đó.

## 3. Trạng thái theo mốc, dời sự kiện và tiết lộ

| Mã | Quy tắc áp dụng |
|---|---|
| **RS-08 · Hiệu lực** | Cùng nhánh và dòng thời gian, khoảng hiệu lực tính mốc đầu và loại mốc cuối. Khi chuyển giao hoàn tất, trạng thái mới bắt đầu có hiệu lực. Cho tra trước hoặc sau một biến chuyển. Khoảng ngày người dùng chọn tính cả ngày cuối, được xử lý tới trước đầu ngày kế tiếp. Dùng mốc tương đối khi đủ thứ tự để kết luận. Phân biệt trạng thái tiếp diễn do tác giả xác nhận, chưa đủ dữ kiện và đã hết hiệu lực. |
| **RS-09 · Giá trị cùng khớp** | Trả tất cả giá trị được phép cùng tồn tại. Nếu hai giá trị loại trừ nhau chồng mốc và thiếu căn cứ thay thế, hiện **Cần đối chiếu**. Tác giả chọn kết quả. Wiki quản lý **Sở hữu** và **Người đang giữ** theo từng món đã định danh. Đồng sở hữu có thể được tác giả xác nhận. Vai trò và số lượng của vật phẩm ghi riêng. Bộ nhiều món có thể có hồ sơ nhóm và hồ sơ từng món cần theo dõi. |
| **RS-10 · Dời sự kiện** | Dời vị trí kể và dời mốc thế giới là hai thao tác riêng. Mốc đang thử được lưu riêng để quay lại, chỉ dùng trong phần xem trước. Khi bấm **Chốt vị trí**, tính lại vùng ảnh hưởng nếu dữ liệu nguồn đã đổi và cho xác nhận lại phần thay đổi. Sau khi xác nhận, áp dụng mốc sự kiện và các mốc Wiki đã chọn đi theo trong một lần. Mốc đặt độc lập giữ giá trị và vào danh sách rà nếu có khả năng mâu thuẫn. Bản thảo được đưa vào danh sách rà để tác giả tự sửa. Nếu diễn biến đổi lớn, gợi ý rẽ nhánh trước phần đầu tiên cần viết khác. Hoàn tác áp dụng cho nhóm thay đổi đã chốt; phần có chỉnh sửa tiếp theo cần xem lại trước khi hoàn tác. |
| **RS-13 · Tiết lộ** | Wiki gốc giữ sự thật có thể bổ sung dần, mức chưa lộ, lộ một phần hoặc đã lộ, phần đã lộ, từng nhân vật hiểu sai và các nơi đề cập hoặc tiết lộ. Trạng thái tiết lộ và nhận thức đổi ở cuối cảnh theo thứ tự kể. Vị trí xảy ra trong thế giới dùng cho hiệu lực của sự kiện và trạng thái. Mỗi chế độ đọc dùng đúng nhánh và phạm vi tác giả đã chọn. |

**Tìm kiếm theo cảnh.** Hiện trạng thái Wiki tại cuối cảnh theo RS-08. Với cảnh nhiều chương, dùng điểm kết thúc phần cuối. Nếu chưa xác định được mốc hoặc có dữ liệu xung đột, hiện nhãn tương ứng và vẫn cho truy cập văn bản khả dụng. **Xem cả sự kiện** mở Timeline. **Xem mạch kể** mở cảnh trước, cảnh khớp và cảnh sau. Trong chế độ giới hạn tiết lộ, lọc dữ kiện trước khi tạo nhãn, đoạn trích, bí danh, gợi ý, số kết quả và tệp xuất. Nếu phạm vi dừng giữa một cảnh, chỉ mở phần văn bản trong phạm vi và áp dụng các trạng thái tiết lộ đã chốt tới mốc đó.

## 4. Phiên và số liệu

| Mã | Quy tắc áp dụng |
|---|---|
| **RS-11 · Nơi hiển thị** | Soạn thảo đo bản đang mở. Thư viện tổng hợp các bản chính theo nhánh. Hành trình viết hiển thị hoạt động và tiến độ theo phiên, ngày hoặc kỳ. Cùng chỉ số, cùng mốc nội dung và cùng phạm vi thì dùng cùng kết quả. |
| **RS-12 · Phiên và chữ** | Một phiên có thể sửa nhiều Doc hoặc nhánh và thuộc ngày bắt đầu phiên. Giữ ngày và múi giờ đã ghi tại lúc bắt đầu. Kết thúc phiên khi app đóng, khi đồng bộ do tác giả khởi động hoàn tất hoặc khi tác giả lưu một mốc chỉnh sửa lớn. Tự lưu và đồng bộ nền chạy trong phiên. Mỗi hoạt động có định danh riêng để tính một lần ở tổng toàn Thư viện. Khi chuyển bản thảo, truyện hoặc quyển tiếp quản số liệu theo ID hiện có. Chi tiết giữ phạm vi tại thời điểm ghi. Sao chép hoặc rẽ nhánh giữ nguồn gốc, hoạt động mới được ghi từ lúc thao tác trong bản sao hoặc nhánh mới. |

**Giới hạn thử nghiệm.** Dùng mặc định thử **4 giờ theo thời gian trôi qua**. Khi chạm giới hạn, chốt phiên đang có và mở phiên tiếp theo ở thao tác làm việc kế tiếp. Thời lượng viết chỉ tính thời gian hoạt động, có thể ngắn hơn thời lượng phiên. Đây là tham số thử nghiệm có thể chỉnh.

**Chữ viết và chữ dán.** Đếm chữ mới tác giả nhập trong Lilikan vào chỉ số **Từ viết mới**. Ghi riêng lượt dán nội bộ, dán ngoài hoặc chưa rõ nguồn, số từ mỗi lượt, đích và trạng thái giữ nguyên, đã sửa hoặc đã bỏ. Với nội dung truyện đã viết trước, tác giả có thể gắn nhãn nhập cho phần dán, nhập tệp hoặc phần gõ lại. Chữ mới bổ sung trong vùng đã dán được tính theo thao tác viết mới. Chữ dán, chữ khôi phục và chữ được phục hồi bởi hoàn tác giữ loại hoạt động tương ứng. Lịch sử thao tác và độ dài hiện tại có thể khác vì độ dài hiện tại chỉ tính nội dung còn trong bản.

## 5. Mốc ghim, góp ý và phát hành

| Mã | Quy tắc áp dụng |
|---|---|
| **RS-15 · Bản đã dùng** | Ghim nội dung được dùng cho lượt rà, bản dịch, điểm rẽ, gói xuất, lần gửi góp ý, lần đăng hay xuất bản. Các mốc được tham chiếu được giữ khi rút gọn lịch sử. Mở từ lịch sử để xem đúng bản hoặc gói đã duyệt. Nếu tác giả chưa biết mốc của bản đăng thủ công, cho ghi lịch sử với **Chưa xác định bản đã đăng**. Có thể gắn lại khi tìm được bản. Góp ý ghi nơi nhận và mốc gốc; bản sửa sau ghi nơi góp ý được xử lý. |
| **RS-16 · Tiến độ** | Đếm riêng theo nhánh, ngôn ngữ và nơi đăng. Một chương đếm một lần trong từng phạm vi dù đã cập nhật nhiều lần. Kho chương là chương sẵn sàng chưa đăng chính thức. Bản thay thế đã sẵn sàng có nhãn cập nhật chờ đăng. Bản xin góp ý và lần xuất tệp được theo dõi trong lịch sử tương ứng. Chỉ số đăng chính thức dựa trên lần đăng có xác nhận của tác giả. |

Gói xuất đã ghim mở lại đúng dữ liệu ở lần xuất. Tìm kiếm hiện tại và gói mới áp dụng giới hạn tiết lộ và khả dụng tại lúc tạo. Với lịch sử đăng đã xác nhận nhưng chưa rõ mốc nội dung, tiến độ vẫn đếm sự kiện đăng chính thức; mục mở bản đã đăng hiển thị tình trạng chưa xác định cho đến khi tác giả gắn mốc.

## 6. RS-17 · Ẩn, tắt và giữ dữ liệu

Khi ẩn khung đang sửa, lưu rồi trả quyền sửa về khung đã sửa ngay trước đó nếu khung này đang hiển thị và tài liệu cho ghi. Nếu thiếu khung phù hợp, tất cả ở trạng thái khóa. Khi hiện lại khung, khôi phục đúng tài liệu, phiên bản và vị trí đọc. Khung đã khóa giữ trạng thái khóa. Lỗi lưu giữ khung cũ và dữ liệu đang sửa.

Hồ sơ Wiki đã từng sử dụng được quản lý bằng **Ẩn**, có bản xem nơi đã dùng và cảnh báo ảnh hưởng. Sau khi ẩn, hồ sơ nằm ngoài kết quả quét bản thảo, Timeline và danh sách quan hệ Wiki thông thường. Tác giả có thể xem hoặc hiện lại ở khu vực mục ẩn. Trạng thái ẩn giữ nguyên dữ liệu, liên kết đã xác nhận và bằng chứng sử dụng, kể cả khi rẽ nhánh.

Tắt một tính năng dừng hành vi mới của tính năng đó. Dữ liệu và liên kết đã tạo được giữ. Nếu tắt làm đóng một giao diện đang sửa, lưu trước theo quy trình chuyển quyền. Với đích thực sự bị thiếu, giữ tham chiếu và hiển thị đích đã biết gần nhất cùng thao tác **Tìm lại** hoặc **Gán lại** phù hợp. Lịch sử cũ tiếp tục trỏ đúng mốc đã dùng.

## 7. Lựa chọn bổ sung trong lần hợp nhất

| Quyết định bổ sung | Lý do và mức áp dụng |
|---|---|
| **Đối chiếu hai khung mặc định, khung ba mở theo nhu cầu** | Cung cấp một cặp để đối chiếu và dùng chung luật quyền sửa từ đầu. |
| **Viết tiếp ở cấp không gian theo bản thảo vừa lưu, đặt tên v5 khi lùi v3** | Xác định rõ đích ở cấp không gian và giữ dễ đọc các mốc theo phiên. |
| **Dùng Doc chung cho Wiki và Ý tưởng, còn cảnh và sự kiện giữ ID riêng** | Dùng chung cơ chế mở, lưu và lịch sử; mỗi mô-đun vẫn quyết định dữ liệu nghiệp vụ của mình. |
| **Khoảng hiệu lực gồm đầu, loại cuối** | Giải quyết đúng mốc chuyển giao và giữ cách tra khoảng thống nhất. |
| **Bản sao riêng khi đưa dữ liệu chung vào truyện để chỉnh trạng thái** | Xác định phạm vi của lần sửa và vẫn giữ đường truy về bản gốc. |
| **Phiên tối đa thử nghiệm 4 giờ và tổng từ mới theo hoạt động viết** | Có cấu hình khởi đầu để thử phiên dài, qua nửa đêm hoặc nhập truyện cũ. |
| **Cho ghi lần đăng chưa xác định đúng mốc văn bản** | Giữ tiến độ có căn cứ, đồng thời chỉ ra bản nào còn thiếu để tác giả gắn sau. |

Các tham số cần kiểm thử là giới hạn phiên, thao tác nhấp mở khóa và cách hiện ba khung trên màn hình hẹp. Các quy tắc sản phẩm ở trên đã có phương án áp dụng. Bộ đặc tả tám mô-đun cần được đồng bộ về thuật ngữ và quy tắc giữa các mô-đun trước khi nghiệm thu phần mềm.

## 8. Ca nghiệm thu tích hợp

| Ca | Mã liên quan | Kết quả cần đạt |
|---|---|---|
| Mở nhanh Wiki trong khung linh hoạt đang sửa, lưu bị lỗi | RS-01, RS-02, RS-17 | Nội dung đang sửa còn nguyên và khung vẫn giữ quyền. Sau khi lưu thành công, Wiki mở ở trạng thái khóa. |
| Sửa ở khung phụ, lùi từ v4 về v3, tạo bản mới và mở bản đã đăng | RS-02, RS-03, RS-11, RS-15, RS-16 | Quay lại mở đúng lịch sử khung. Viết tiếp mở v5 từ đúng nguồn. Thư viện đo bản chính. Lịch sử mở đúng bản đã đăng. |
| Hai cảnh chồng đoạn, sau đó tách chương đi qua một cảnh | RS-04, RS-05, RS-06, RS-07 | Khớp chữ chỉ ghi ở đoạn. Tác giả chọn giữ cùng cảnh hoặc tách cảnh. Các neo biết chính xác được cập nhật. |
| Sửa mất neo, thoát trước nhắc việc, mở lại rồi gộp cảnh | RS-05, RS-17 | Phục hồi được tham chiếu duy nhất hoặc có việc gán lại. Sau khi gộp thành công, nhắc việc cũ được khép. |
| Rẽ nhánh ở cuối Chương 20, giữa một cảnh tiết lộ ở Chương 21 | RS-05, RS-08, RS-13, RS-14 | Nhánh mới giữ phần cảnh có tại mốc rẽ, mức tiết lộ vẫn theo cuối cảnh đã xác nhận. Chế độ giới hạn tới Chương 20 giữ đúng phạm vi. |
| Dời mốc trao kiếm ba lần rồi mới chốt, có mốc sở hữu đặt độc lập | RS-06, RS-08, RS-09, RS-10 | Chỉ có một lần áp dụng các mốc được xác nhận đi theo. Trạng thái sở hữu độc lập được giữ. Giá trị chồng mốc hiện để tác giả rà. |
| Ẩn Wiki đã từng dùng sau khi xuất gói | RS-07, RS-13, RS-14, RS-15, RS-17 | Quét và Timeline thông thường ẩn hồ sơ. Lịch sử dùng còn nguyên. Gói đã ghim mở đúng bản cũ; gói mới áp dụng bộ lọc hiện tại. |
| Phiên qua nửa đêm, dán nội bộ và nhập từ ngoài, sau đó chuyển bản thảo | RS-11, RS-12, RS-14 | Số liệu thuộc ngày đầu phiên, phân loại đúng hoạt động, quyển tiếp quản bản thảo và tổng Thư viện chỉ tính mỗi hoạt động một lần. |
| Cùng chương có bản đọc thử, bản Việt đã đăng và bản Anh chờ đăng | RS-15, RS-16 | Xem đúng từng bản theo nơi đăng. Đọc thử nằm trong lịch sử góp ý. Kho và số đã đăng theo đúng nhánh, ngôn ngữ và nơi. |

## Tài liệu đối chiếu

- [Rà soát 17 vấn đề RS](https://chatgpt.com/library?file_id=libfile_6244224ecb6c81919ba9b5d3b74f3bd4&account_id=personal)
- [Tổng hợp và rà soát 8 mô-đun](https://chatgpt.com/library?file_id=libfile_0fda61d38da4819189235db3d14da1c9&account_id=personal)
- [Bộ đặc tả 8 mô-đun](https://chatgpt.com/library?file_id=libfile_c8fc18b0c00c8191a4f29a9a82ded41c&account_id=personal)
- [Phiên làm việc, phiên bản, nhánh truyện và khóa ghi](https://chatgpt.com/library?file_id=libfile_86e8c5bf1070819181f7c5dfd1410cc0&account_id=personal)

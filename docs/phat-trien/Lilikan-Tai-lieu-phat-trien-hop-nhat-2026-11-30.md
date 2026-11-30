# Lilikan · Tài liệu phát triển hợp nhất đến 30/11/2026

- **Tạo lúc** 2026-11-30 23:02 (UTC+07:00)
- **Ảnh hưởng đến** [Mục lục phát triển](README.md) về nguồn tra cứu, [danh sách việc](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md) về trạng thái sau 30/11 và [biên bản 19](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) mục X–XI về cách tra quyết định theo ngày. Bảng ở §6 chỉ rõ các mục cần đối chiếu khi cập nhật bộ hiện hành.
- **Bản sửa của** Không có. Đây là bản tổng hợp mới từ `main` và ba nhánh tài liệu.

Windows V1 và các đợt giao theo [bộ hiện hành](../hien-hanh/README.md). Tài liệu này dùng để tra quyết định thiết kế, khác biệt giữa các bản và phần còn chờ. “Đã chốt” ghi quyết định nghiệp vụ hoặc giao diện. Trạng thái ghép canvas, triển khai và nghiệm thu được ghi riêng theo mã công việc.

## 1. Thứ tự tài liệu

Các mốc dưới đây là giờ địa phương Việt Nam (UTC+07:00). Với cùng một vấn đề, dùng quyết định có ngày mới hơn nếu tài liệu xác nhận đã chốt. Ngày commit dùng để truy vết bản Git; ngày tạo ghi trong tài liệu dùng để xếp trình tự nội dung.

| Mốc nội dung | Bản đã đối chiếu | Cách dùng |
|---|---|---|
| 20–21/11 | [Tài liệu hiện hành 00–19](../hien-hanh/README.md), [rà soát UI/UX 21/11](Lilikan-Ra-soat-UI-UX-va-nguyen-tac-thiet-ke-2026-11-21.md) | Nền phạm vi V1, dữ liệu, thiết kế màn và tiêu chí kiểm. |
| 22/11 20:36 | [Nhánh rà soát 22/11](https://github.com/nguyenvanhoang0/Lilikan/blob/ebb8346ea405d99d3ba797c8e0195e5e474bb2a6/docs/phat-trien/Lilikan-Ra-soat-tai-lieu-loi-thoi-va-thieu-2026-11-22.md) | 5 điểm lỗi thời hoặc mâu thuẫn, 9 nhóm thiếu và 4 nhóm bảng canvas cần xem lại. [Bản trên main](https://github.com/nguyenvanhoang0/Lilikan/blob/b42dd762df39f58e8487303c5f2b1b1c01a9af93/docs/phat-trien/Lilikan-Ra-soat-tai-lieu-loi-thoi-va-thieu-2026-11-22.md) có thêm kết quả 23/11 22:07 và dẫn tới quyết định 24/11. |
| 23/11 08:43–22:07 | [A1](Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md), [đặc tả BS/TT lúc 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/b0c48b9af0ee2623d55c360549926f0158aec930/docs/phat-trien/Lilikan-Dac-ta-du-lieu-va-trang-thai-con-thieu-2026-11-23.md), [đối chiếu lúc 20:53](Lilikan-Doi-chieu-dac-ta-du-lieu-voi-repo-2026-11-23.md), [đặc tả màn lúc 21:10](Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md) | BS-01–25 và TT-01–20 là nguồn đề xuất. Tra trạng thái từng mã ở báo cáo đối chiếu và các quyết định đến 30/11. |
| 24/11 09:10–09:31 | [Tổng hợp 21–24/11](Lilikan-Tong-hop-thao-luan-va-quyet-dinh-2026-11-21-24.md), [biên bản 19 mục X](https://github.com/nguyenvanhoang0/Lilikan/blob/b42dd762df39f58e8487303c5f2b1b1c01a9af93/docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24) | `main` đồng bộ quyết định và việc còn mở. Nhánh `docs/ban-nhap-2026-11-24` lưu bản nháp cũ, được commit lên Git lúc **30/11 22:49**. Dùng nhánh này để đọc bản BS/TT và truy khác biệt, theo trạng thái ở §2–3. |
| 25–30/11, đặc tả tạo lúc 30/11 22:40 | [Đặc tả A10/A15–A18](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md), [biên bản mục XI](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-30) | Nhánh `docs/dac-ta-2026-11-30` chứa thiết kế mới và dự thảo cập nhật 02, 09, 10, 16, Hồ sơ sáng tác, 19 và backlog. Tra lược đồ, bảng chi tiết và trạng thái ghép theo §4–6. |

## 2. Khác biệt đã xử lý khi tổng hợp

| Chủ đề | Bản cũ hoặc điểm lệch | Kết quả đối chiếu |
|---|---|---|
| Mở gần nhất | Rà soát 22/11 ghi áp dụng mọi danh sách. Nháp 24/11 ghi bản thảo, gồm Chương. P01 trên `main` có quy tắc khung chính, còn P04 và D-16 vẫn nêu xác nhận phạm vi cách xếp tại danh sách Chương. | Quyết định 64 ghi phạm vi **danh sách bản thảo**, gồm Chương và bản thảo trong Truyện/Quyển hoặc độc lập. Chỉ tính mở thành công ở khung chính. Phạm vi và vị trí hiển thị cụ thể trong A0 còn ở P04/D-16. |
| Quyển đầu và đánh số | BS-05 ban đầu nêu gom Chương khi tạo Quyển đầu. Tóm tắt nháp có câu Chương cũ chuyển sang Chương ngoài Quyển và Chương mới lấy số cuối + 1. | Quyết định 61 trên `main` giữ vị trí Chương khi thêm Quyển trống. Gom là lệnh riêng. Số hiển thị theo chính sách của Truyện, mặc định còn Q-01. |
| Nhãn Chương | Nháp P02 ghi bộ mặc định Dự kiến, Đang viết, Xong nháp. `main` V-24 còn xác nhận ba nhãn mặc định và ca thiếu nhãn bật phía trước. | Dùng sáu nhãn và cơ chế bật theo Truyện đã chốt. Ba nhãn trong nháp là phương án để đối chiếu ở V-24. |
| Gộp tuyến Dạng 2 | Bản trước chỉ so phần nội dung chung phía sau còn dùng. | BS-19 ngày 24/11 so toàn bộ hồ sơ và mệnh đề tại hai đầu nối. Các điều kiện chi tiết ở §3. |
| Thành phần văn bản | Thiết kế cũ xếp một phần phân tích thành phần vào phần mở rộng. | Ngày 24/11 chốt tỷ lệ và độ phủ ở Kiểm tra Cơ bản. Gợi ý vai trò tự động ở Nâng cao. Bộ ký hiệu A14 còn việc ghép theo D-11/V-06. |
| Mệnh đề và hồ sơ Wiki | 22/11 ghi mệnh đề là bản ghi riêng, với bố cục hồ sơ cũ dựa trên A9. A15 vẫn dẫn lối “Cột Wiki › + Hồ sơ”, trong khi quyết định 26/11 thay mục Wiki trùng Tài liệu trong cột công cụ bằng Mệnh đề. | Giữ bản ghi mệnh đề độc lập theo A8/DLK-12. Dùng A15 cho soạn hồ sơ, A18 cho quan hệ. Khi ghép A0, đối chiếu lối tạo từ cột Wiki với quyết định thay mục trong cột công cụ. Hai lối từ Thư viện và thanh nổi đã ghi rõ. |
| Timeline và lịch | Thiết kế trước xếp lịch hư cấu phức tạp vào phần có thể gác lại. | A16 đưa lịch hư cấu vào thiết kế: TL-10 ở đợt 3, TL-11/12 ở đợt 4 theo bản 09 của nhánh 30/11. Giữ sáu kiểu trình bày P07 và ba ngữ cảnh thời gian thế giới, vị trí kể, phần đã tiết lộ. |
| Bộ công cụ | Các tài liệu nền còn mô tả ba preset. A10 cũ có 24 tính năng tùy chọn và đặt quan hệ theo mốc ở Nâng cao. | A10 ngày 30/11 ghi 29 tính năng tùy chọn, đưa Quan hệ trực tiếp và gia phả vào Cơ bản. Việc thay preset và đồng bộ lưu trữ theo D-05/D-21. |

Báo cáo 22/11 còn giữ giá trị khi rà lịch sử thiết kế. Đến 23–24/11, 09/16 đã ghi Kệ, nguồn Wiki, phạm vi Timeline và đường mở; 03 đã ghi bốn chế độ viết và thanh nổi; 09/10/11 thống nhất mệnh đề riêng; 09/P07 đã dẫn sáu kiểu trình bày. Kiểm tra tab/khung, phím tắt, luồng duyệt Wiki và icon theo V/F/C/D của [backlog 23–24/11](https://github.com/nguyenvanhoang0/Lilikan/blob/b42dd762df39f58e8487303c5f2b1b1c01a9af93/docs/phat-trien/Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md). Khi dọn canvas, đọc A7 với A9/A15/A18 theo chức năng, kiểm nhãn M04 và M03/M06/M07/M08, dùng px ở P10b (14–26, mặc định 18). Ngưỡng thử A11 trên `main` là 8–29 mục cho popover, 30–150 cho cửa sổ vừa.

## 3. Quyết định nền đến 24/11

- **Mở lại và Viết tiếp.** Bản thảo nhớ các đích khung phụ hợp lệ, vai trò và bố cục theo máy. Mở lại khôi phục các khung đi cùng bản thảo; nếu chưa có thì mở một khung. Mở để đọc ở khung phụ hoặc tham chiếu có lịch sử đọc riêng. Viết tiếp của không gian theo lần sửa đã ghi bền gần nhất, kể cả ở khung phụ. [09 và DLK-17](../hien-hanh/README.md) · [quyết định 64](https://github.com/nguyenvanhoang0/Lilikan/blob/b42dd762df39f58e8487303c5f2b1b1c01a9af93/docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24).
- **Tạo mới, Quyển và Chương.** Tạo mục trống rồi mở ngay, dùng nhãn giữ chỗ cho tên/mô tả. Trang Quyển có cấu hình riêng theo khả năng kế thừa. **Thêm Quyển** luôn tạo trống. **Gom Chương vào Quyển…** chọn từng Chương ngoài Quyển, bỏ chọn sẵn ngoại truyện, loại Bản thảo chưa thành Chương khỏi danh sách. Khi ghép giao dịch nhóm, kiểm xem trước thứ tự, ảnh hưởng neo và hoàn tác cả lượt. [Quyết định 61](https://github.com/nguyenvanhoang0/Lilikan/blob/b42dd762df39f58e8487303c5f2b1b1c01a9af93/docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24).
- **Nhãn Chương.** Trục tiến độ có Dự kiến, Đang viết. Trục xác nhận có Xong nháp, Đã biên tập, Sẵn sàng đăng theo đích và Đã đăng từ lần đăng thực tế. Tác giả bật tập nhãn theo Truyện, Quyển dùng cùng tập. Tắt nhãn giữ dữ kiện xác nhận và lịch sử đăng. Bộ lọc dùng nhãn bật và mục Bản thảo. [Quyết định 62](https://github.com/nguyenvanhoang0/Lilikan/blob/b42dd762df39f58e8487303c5f2b1b1c01a9af93/docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24).
- **Duyệt nhanh.** Trước/sau giữ phạm vi, truy vấn, bộ lọc và thứ tự danh sách nguồn, kể cả qua trang. Về danh sách phục hồi mục và trang; lệnh tắt ở biên. Đang sửa thì cần chốt IME và lưu thành công. A0 có mẫu cho Chương. Wiki P06 và Ý tưởng còn ghép và nghiệm thu V-23. [Đặc tả P01](Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md).
- **Truyện có lựa chọn.** Dạng 1 đổi đường kể rồi trở về điểm chung. Dạng 2 giữ hậu quả theo tuyến và có thể gộp khi đối chiếu toàn bộ hồ sơ/mệnh đề ở hai đầu nối. Yếu tố có căn cứ đã biến mất hoặc hết hiệu lực được xem là khớp. Thiếu dữ kiện đưa ra rà. Tác giả sửa từng sai khác hoặc cho qua khi không ảnh hưởng cốt truyện. Giữ lịch sử theo tuyến, báo nếu nội dung chung về sau đọc giá trị đã được cho qua. Hợp đồng còn theo V-08/D-07/D-18 và Q-03/Q-04. [Đối chiếu BS-19](Lilikan-Doi-chieu-dac-ta-du-lieu-voi-repo-2026-11-23.md).

## 4. Thiết kế 25–30/11

### 4.1. Soạn hồ sơ Wiki và mệnh đề

Tạo hồ sơ mở tab **Wiki** trong Soạn thảo với trang trống, ô tên và **Mục Wiki**. Phạm vi là Truyện, Quyển hoặc Dùng chung. Tạo từ vùng chọn lấy chữ làm tên và đoạn làm căn cứ. Hồ sơ có thể gắn nhiều nhãn trong bảy nhãn: Nhân vật, Sinh vật, Vật phẩm, Địa điểm, Tổ chức, Thuật ngữ, Hệ thống/quy tắc.

**Mục Wiki** dùng để gắn nhãn, điều hướng và chọn mục. Mục chia theo phần dùng chung, theo nhãn đã gắn và nhãn khác. Bỏ mục hoặc tắt tính năng chỉ ẩn phần tương ứng, giữ giá trị và bài viết. **Bản thảo** gán trường trong văn xuôi và **Điền trường** sửa theo ô trên cùng dữ liệu. Nhớ cách soạn lần cuối, thứ tự mục và khung. Chuyển mục qua khung phụ giữ một bản nội dung; đóng khung đưa mục về đúng vị trí. Trích dẫn dùng dữ liệu nguồn; sửa hồ sơ Dùng chung ảnh hưởng các Truyện sử dụng, có lệnh sao chép để sửa riêng. [A15 và danh sách mục](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a15).

Ngày 26/11, mục **Mệnh đề** trong cột công cụ Soạn thảo hiển thị mệnh đề đang mở và nút thêm. Tạo mệnh đề chọn cảnh bắt đầu hoặc cả Chương nếu chưa chia cảnh, nhập câu hỏi, một hay nhiều đáp án cuối và người tham gia. Mỗi cảnh là một lượt. Mệnh đề có ID riêng và liên kết hồ sơ, cảnh, sự kiện; quy tắc lượt, ngụ ý và điểm kết thúc theo A8/R01–R25. [Quyết định 26/11](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#quyet-dinh).

### 4.2. Lịch, Timeline và thời gian đặc biệt

| Phần | Quy tắc |
|---|---|
| Lịch hư cấu | Sáu khối là “1” (đơn vị gốc), bậc, tên gọi, bộ đếm, quy đổi và neo, thời kỳ dùng theo khu vực. Cơ bản chỉnh mẫu quen thuộc; Nâng cao cấu hình sáu khối trên cùng một mô hình. Nhiều lịch hiển thị thành các làn trên cùng trục thời gian thế giới. |
| Mốc cảnh | Mốc đầu/cuối có độ chính xác riêng: tuyệt đối, tương đối, ước lượng, khoảng, thứ tự, chữ tự do hoặc chưa biết. Mốc chính xác bám thời gian thế giới khi đổi lịch. Cuối trống lấy đầu cảnh sau theo thứ tự kể nếu hợp lệ. Thiếu mốc sau, hồi tưởng hoặc nhảy quá ngưỡng thì để trống và đưa vào Việc cần làm. |
| Cách đọc Timeline | Trục là thời gian thế giới. Số trên chấm là thứ tự kể của cảnh hoặc Chương chưa chia cảnh. Phần kể lại đưa lên làn trên. Truyện giữ hai mốc: thế giới bắt đầu và vị trí thời gian của người kể. Mốc đã chốt dùng để tra trạng thái; mốc đang thử giữ riêng. |
| Sự kiện lặp | Lưu nhịp, vị trí trong nhịp và lịch. Sinh nhật, ngày giỗ lấy từ Wiki; lễ hội có khu vực. Khi đổi lịch, chọn giữ ngày thật hoặc giữ con số. Nếu lịch thiếu ngày, chọn lùi, tiến hoặc bỏ. |
| Thời gian đặc biệt | Tốc độ chạy khác thuộc khu vực và có thể đổi theo từng đoạn; đơn vị đếm khác thuộc lịch; trùng sinh thuộc mạch kể mới. Wiki tách dòng cũ và mới, tuổi thân xác và tuổi đã trải. |
| Kiểm tra | Rà độ trôi, bậc dài hơn bậc cha, vòng neo, neo ước lượng, cuối trước đầu, mốc dùng lịch đã hết hiệu lực và bộ đếm có điều kiện. Việc thiếu thời gian vào Truyện › Cần xử lý và cột Timeline. |

Chi tiết cấu trúc `Lich`, `Bac`, `Moc`, `Mach` và `SuKienLap` là mô hình thiết kế đang chờ hợp đồng lưu trữ D-19. [A16 và lược đồ](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a16) · [A17](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a17).

### 4.3. Quan hệ Wiki × Wiki

Lưu loại và quan hệ gốc theo ID, hai đầu, hướng, phạm vi và khoảng hiệu lực. Phân 16 họ vào ba tầng. **Cấu trúc** gồm cấp bậc, gia đình/tông môn, nguồn gốc/kế thừa, vị trí/cấu thành, điều kiện/phụ thuộc, cùng một. **Xã hội** gồm vai vế, vai trò/trách nhiệm, quyền hạn/kiểm soát, thành viên/phe phái, hợp tác/đối đầu, sở hữu/cầm giữ/năng lực, cam kết/nghĩa vụ. **Nội tâm** gồm thái độ/tình cảm, tri thức/nhận định, mục tiêu/ý định.

- **Nền móng, suy ra, lai.** Tính vai vế, kế nhiệm, cấp trên và cai quản từ quan hệ gốc, hiện chuỗi lý do. Với họ lai, khai báo của tác giả được ưu tiên. Cấp bậc chỉ so trong cùng hệ; luật nối hai hệ phải do tác giả ghi. Cấp tổ chức là hệ riêng. Kỹ năng thuộc nhiều cây lấy màu cây đang xem, màu lai dùng ở xem tổng.
- **Năm cách xem.** Mạng quan hệ, phả hệ, cấp bậc, cây kỹ năng và nơi chốn dùng chung trục mốc. Cơ bản của mạng dùng góc nhìn tác giả và quan hệ trực tiếp của hồ sơ đang chọn. Nâng cao thêm góc nhìn nhân vật, P1/P2 và xem tổng thể, bí mật theo người biết, niềm tin sai và suy luận. Phả hệ Cơ bản vẫn tính xưng hô. Cấp bậc lớn, cây tổng và cây nơi chốn có phần Cơ bản; bậc con, sư môn, cai quản lan xuống và đường đi thuộc phần mở rộng.
- **Thái độ và kiểm tra.** Mỗi phía có một nửa cạnh và có thể mang nhiều thái độ. A18 đang đặt ở Cơ bản; mức cuối còn Q-09. Cơ bản rà vòng, tối đa, đời sống và điều kiện học; Nâng cao thêm luật nối hệ, di chuyển, dùng kỹ năng trước mốc học, bí mật và ngoại lệ theo ngữ cảnh.
- **Bản đồ và Ảnh.** Ngày 28/11 chốt lấy dữ liệu giáp theo hướng, vùng trung tâm và địa hình ngăn cách làm đầu vào bản đồ. Ngày 29/11 chốt dùng mục Ảnh làm kho tài sản bản đồ tự thêm, lưu trên máy, gói tài sản riêng theo người dùng. Ý tưởng tải gói sau này từ trang Lilikan và thiết kế chi tiết theo V-28, V-29, D-12.

[A18 · Loại quan hệ, cờ kiểm tra, quy tắc suy ra và lược đồ](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a18).

### 4.4. Bộ công cụ A10

Một **Cách viết** kết hợp các **gói xếp lớp**, phần tự chỉnh và mức kiểm tra. Danh mục có 8 mô-đun, 13 gói và 29 tính năng tùy chọn; hai tính năng lõi luôn bật. Mục chưa giao ghi “đợt sau”; lưu lựa chọn theo mã tính năng. Bộ công cụ xác định mục nào có thể chọn trong Wiki. Hồ sơ mới vẫn bắt đầu từ trang trống.

| Mức | Phần mới hoặc đổi |
|---|---|
| Cơ bản | Hồ sơ và mục chọn theo nhãn; Quan hệ trực tiếp và gia phả; Lịch hư cấu. |
| Nâng cao | Quan hệ nâng cao; Nơi chốn (cai quản, đường đi); Hệ cấp bậc, cây kỹ năng, chỉ số theo khả năng nâng cao; Nhiều lịch và sự kiện lặp; Thời gian đặc biệt. |

Cách viết Kết hợp thêm Quan hệ trực tiếp. Lập kế hoạch thêm Quan hệ trực tiếp, Quan hệ nâng cao và Lịch hư cấu. A10 cập nhật sáu nhóm gói thể loại: Huyền huyễn/Fantasy/Khoa học viễn tưởng; Tiên hiệp/Tu chân/Võ hiệp; Trinh thám/Bí ẩn/Kinh dị; Ngôn tình/Tình cảm; LitRPG/Hệ thống/Game; Lịch sử/Dã sử. LitRPG giữ chức năng và đổi mô tả. Chi tiết tính năng theo từng gói, mức và điều kiện kế thừa theo A10/BS-07/08. [A10 · Danh mục thay đổi](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a10).

## 5. Hợp đồng và việc còn mở

| Chủ đề | Quyết định hoặc ghép còn lại |
|---|---|
| Thư viện, cấu trúc, trạng thái Chương | BS-01–06, TT-01–07 và BS-25/TT-20 giữ danh sách dữ liệu và trạng thái. Q-01 chốt mặc định đánh số, Q-02 chốt cách xử lý Chương trống. V-02/D-01 kiểm dời nhóm, xem trước và hoàn tác. V-24 kiểm bộ nhãn mặc định và cách hiện khi thiếu nhãn bật phía trước. D-16/V-23 kiểm vị trí sắp xếp và duyệt theo danh sách. |
| Cấu hình theo Truyện/Quyển | BS-07/08 và TT-08/09. Q-08 chốt vòng đời gợi ý gói theo thể loại. V-05/D-05/D-21 cập nhật preset, thứ tự gói, kế thừa theo khóa, lựa chọn cố định của tác giả và danh mục A10. |
| Phiên bản, bản dịch, đích đăng | BS-09–13 và TT-10–14. Q-06 xác định “mới nhất” của bản chính tự động. D-04 rà tập lý do giữ mốc và ID revision. D-08 kiểm trạng thái theo cặp mốc nguồn–dịch và hai cách cập nhật bản dịch. D-09 kiểm xác nhận sẵn sàng và lần đăng theo đích. |
| Nhánh, tuyến và điều kiện | BS-14–20 và TT-15–18. V-08/D-07/D-18 triển khai theo quy tắc gộp ở §3. Q-03/Q-04 chốt phạm vi tuyến và nhánh giả định, cùng ca kiểm cấu trúc và cờ. |
| Kiểm tra, mệnh đề, Ảnh, mục Wiki | BS-21–24 và TT-19. V-06/D-11 ghép bộ ký hiệu. V-13/D-03/D-15 bổ sung lượt và luồng A8. V-25 ghép A15 vào A0 và xác nhận Q-10 về thu gọn mục đã thêm nhưng trống. V-27 ghép A18 vào A0/A9, xác nhận Q-09. V-28/V-29 và D-12 còn thiết kế bản đồ và kho tài sản. |
| Timeline và quan hệ | V-26 ghép A16/A17 vào Timeline và cột công cụ. D-19 chốt DLK-10 và ca nâng cấp khi đổi lịch. D-20 chốt DLK-08/11, luật nối hệ và cách nhập tập quan hệ cũ. |

Q-07 đã chốt ngày 24/11. Q-05 chỉ còn quyết định về lịch sử commit nhánh rà soát; báo cáo đã có trên `main`. Xem đầy đủ [bảng BS/TT gốc](https://github.com/nguyenvanhoang0/Lilikan/blob/b0c48b9af0ee2623d55c360549926f0158aec930/docs/phat-trien/Lilikan-Dac-ta-du-lieu-va-trang-thai-con-thieu-2026-11-23.md), [kết quả đối chiếu theo mã](Lilikan-Doi-chieu-dac-ta-du-lieu-voi-repo-2026-11-23.md) và [backlog cập nhật 30/11](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md).

## 6. Nơi cập nhật khi đồng bộ bộ hiện hành

| Hồ sơ | Phần đối chiếu trên nhánh 30/11 |
|---|---|
| [02 · Thuộc tính và quan hệ](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/hien-hanh/Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md) | §7 lịch; §9 họ quan hệ và liên hệ với mệnh đề. |
| [09 · Đặc tả tám mô-đun](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) | WIKI-10–14, TL-10–12, mức thiết kế, phạm vi đợt 3/4 và ca kiểm. |
| [10 · Dữ liệu cần lưu](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) | DLK-07/08/10/11/18. Lược đồ thiết kế là đầu vào D-19–21. |
| [16 · Điều hướng](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) | Đường tạo và mở Wiki (P04/P06), sơ đồ quan hệ, lịch và Việc cần làm (P07, Truyện). |
| [18 · Hồ sơ sáng tác](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md) | §3.3 danh mục A10; thay preset theo D-05/D-21. |
| [19 · Biên bản](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-30) | Giữ quyết định 24/11 ở mục X; bổ sung quyết định 26–30/11 ở mục XI. |
| [Backlog](https://github.com/nguyenvanhoang0/Lilikan/blob/cb14e204cb3bff8be3588ed4d99899a29e2a3c70/docs/phat-trien/Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md) | Q-09/10, V-25–29 và D-19–21; cập nhật trạng thái từng mục khi ghép hoặc nghiệm thu. |

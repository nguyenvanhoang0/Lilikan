# Lilikan · Rà soát đồng bộ và trùng lặp tài liệu

- **Tạo lúc** 2026-11-20 14:55 (UTC+07:00)
- **Ảnh hưởng đến**
  - [ERD tạm hoãn](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md) §3, §6–7 và §11 về đích Viết tiếp, quan hệ theo Quyển và nguồn neo của phần cảnh.
  - [09 · Đặc tả tám mô-đun](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) về Viết tiếp, hành vi mô-đun và phạm vi V1. [16 · Bản đồ trang và điều hướng](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) về công cụ theo Quyển, điểm vào và phạm vi giao diện.
  - [17 · Thiết kế lưu trữ](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §2, §4–7 về phạm vi dữ liệu, cấu hình, Viết tiếp, neo và cách ghi TT-02. [05 · Chỉ số sử dụng và hiệu năng](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md) để đối chiếu định nghĩa TT-02.
  - [04 · Đa ngôn ngữ và đối chiếu bản dịch](../hien-hanh/Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md) §1 và [13 · Kế hoạch phát triển](../hien-hanh/Lilikan-13-Ke-hoach-phat-trien.md) §2 về mốc giao Windows V1 và đối chiếu Việt–Anh.
  - [Danh sách vấn đề chưa xử lý](../hien-hanh/Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md) §4 về C08-MR và C09-UX. [18 · Hồ sơ sáng tác](../hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md) §3, §6–7, §11 và [Hướng xử lý vấn đề tồn đọng](../hien-hanh/Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md) về preset, cấu hình và các ca sử dụng.
  - [10 · Dữ liệu và trạng thái cần lưu](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) và [11 · Phân loại dữ liệu và trạng thái](../hien-hanh/Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) về ranh giới giữa danh mục DLK, bên ghi và hợp đồng lưu trữ. [14 · Phân rã công việc](../hien-hanh/Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md) và [15 · Kế hoạch theo mô-đun](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) về phụ thuộc và thứ tự giao tính năng.
- **Bản sửa của** Không có. Đây là báo cáo rà soát độc lập.
- **Trạng thái** Ảnh chụp rà soát 20/11. [Kết quả xử lý cùng ngày](Lilikan-Ket-qua-xu-ly-ton-dong-2026-11-20.md) ghi sáu mục đã đồng bộ và phần còn chờ nghiệm thu.

Đợt rà soát kiểm 23 tài liệu và 2 README tại commit [`2acf244`](https://github.com/nguyenvanhoang0/Lilikan/commit/2acf2441a84d7188685b844c8aa1466ee0fbadda). Các liên kết trong báo cáo trỏ theo cấu trúc tại [`3474406`](https://github.com/nguyenvanhoang0/Lilikan/commit/3474406caec7ae9052bded5efb16f5179c980129), sau khi ERD được chuyển sang `docs/tam-hoan/`.

Đối chiếu những thay đổi sau đợt rà và các ca còn chờ bản chạy trong [biên bản xử lý](Lilikan-Ket-qua-xu-ly-ton-dong-2026-11-20.md).

## Các điểm chưa đồng bộ

### 1. Ý tưởng, Wiki và Timeline theo Quyển · Cao

16 §3 có điểm vào và bộ lọc theo Quyển, kể cả khi Quyển chưa có Chương. 17 §2 giữ quyền sở hữu ở Truyện cha và cho từng mô-đun ghi vị trí hoặc quan hệ theo Quyển. ERD đã thể hiện `volume_id` cho Doc và Chương, còn bảng Ý tưởng, hồ sơ Wiki và cảnh dự kiến chưa thể hiện quan hệ tương ứng.

Khi mở lại ERD, bổ sung quan hệ cho dữ liệu được tổ chức theo Quyển và đường đọc dữ liệu Truyện cha, sử dụng cùng quy tắc quyền trong 17. Ca đối chiếu dùng hai Quyển chưa có Chương trong cùng một Truyện. Mỗi Quyển có dữ liệu riêng và mở được mục được phép dùng chung từ Truyện cha. [16 §3](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) · [17 §2](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [ERD §6–7](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md)

### 2. Phần cảnh chưa phân bổ vào bản văn · Cao

17 §6.1 mô tả `scene_parts` có thứ tự kế hoạch, neo dàn ý và neo văn bản khi có bản viết. ERD §7.1 mô tả một cặp neo đầu/cuối cùng Doc và revision. Biểu diễn này chưa rõ khi một phần mới có trong dàn ý hoặc đồng thời giữ neo dàn ý và neo bản văn.

Khi mở lại ERD, mô tả hai vai trò neo và điều kiện tồn tại của từng vai trò. Ca đối chiếu bắt đầu bằng phần cảnh có neo dàn ý, sau đó gắn đoạn bản văn và kiểm tra cả hai nguồn còn truy được theo vai trò tương ứng. [17 §6.1](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [ERD §7.1](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md)

### 3. Thứ tự chọn bản khi Viết tiếp · Cao

09 dùng điểm Viết tiếp đã lưu cho Doc và dùng đích mở thông thường khi thiếu điểm. 17 §5 mô tả trên máy mới dùng điểm cục bộ nếu có, sau đó dùng bản chính hoặc đích dự phòng. ERD §3 bắt đầu từ `doc_heads.working_revision_id` rồi kiểm neo và vị trí cục bộ. Khi bản chính là v3, bản đang viết là v5 và máy mới chưa có điểm cục bộ, hai cách đọc có thể chọn hai bản khác nhau.

Thống nhất thứ tự cho Viết tiếp trong Doc, Viết tiếp cấp không gian và đường dự phòng trên máy mới. Ca đối chiếu dùng cùng bản sao lưu trên máy có điểm cục bộ hợp lệ, máy có điểm cục bộ không còn hợp lệ và máy trống. Ghi rõ bản nào được mở và khi nào dùng vị trí mặc định. [09 · Mở tài liệu và Viết tiếp](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu) · [17 §5](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [ERD §3 và §11](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md)

### 4. Mốc giao đối chiếu Việt–Anh · Vừa

04 §1 đặt viết, đối chiếu và xuất chương Việt–Anh chung dưới mốc ra mắt. 13 §2 mô tả Windows V1 dùng một khung, có giao diện Việt–Anh và kiểm soạn, xuất nội dung xen hệ chữ. Đối chiếu bản dịch theo chương hoặc cảnh thuộc đợt sau.

Tách câu mở đầu 04 theo phạm vi trong 13. Khi rà điều kiện giao V1, đối chiếu riêng các ca nhập, lưu, tìm và xuất nội dung xen hệ chữ với ca đối chiếu bản dịch của đợt sau. [04 §1](../hien-hanh/Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md) · [13 §2](../hien-hanh/Lilikan-13-Ke-hoach-phat-trien.md) · [09 · Soạn thảo](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-02)

### 5. Backlog C08-MR và C09-UX còn câu hỏi đã có phương án · Vừa

C08-MR vẫn hỏi về ghi lần đăng thủ công và phân biệt đăng công khai với gửi đọc thử hoặc biên tập. C09-UX vẫn hỏi hành vi P09 khi tắt ghi và khả năng dùng lịch đăng. 09 và 17 đã mô tả phương án cơ bản cho các luồng này.

Cập nhật phần chi tiết backlog để dẫn về phương án hiện có và theo dõi riêng câu hỏi còn mở. Giữ phần nghiệm thu UI và các quyết định mở rộng về nhiều kênh, edition, gỡ hoặc đăng lại, tích hợp nền tảng. Việc đã có phương án và việc đã qua nghiệm thu cần có trạng thái riêng. [Backlog §4](../hien-hanh/Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md) · [09 · Tiến độ và đăng tải](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#tien-do-phat-hanh) · [17 §5.5](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

### 6. Mẫu số của TT-02 · Vừa

05 mô tả tính trên lượt tìm trả ít nhất một kết quả. 17 dùng nhóm lượt có kết quả và quan sát được kết cục, với cửa sổ thử 60 giây app ở trước. Một lượt mất tín hiệu giữa chừng có thể làm hai cách tính cho tỷ lệ khác nhau.

Cần thống nhất mẫu số, điều kiện xác định kết cục và cách báo lượt chưa đủ quan sát. Dùng một bộ thử có lượt mở kết quả, lượt đủ quan sát nhưng không mở và lượt mất tín hiệu để kiểm cách đếm trước khi áp dụng vào báo cáo. [05 · TT-02](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md) · [17 §6 · Lượt tìm](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

## Phần nội dung lặp

Không phát hiện tệp nào trùng nguyên nội dung. Các cụm dưới đây có thể rút bằng cách giữ định nghĩa ở một nơi và liên kết từ các tài liệu sử dụng.

| Tài liệu | Phần lặp | Nơi giữ nội dung chính đề xuất |
| --- | --- | --- |
| [18](../hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md) và [Hướng xử lý tồn đọng](../hien-hanh/Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md) | Ba preset Viết tự do, Lập kế hoạch, Kết hợp và các bước xem trước, hoàn tác | 18 §3 và §7 giữ bảng preset. Tài liệu đề xuất giữ lý do và ca thử. |
| [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md), [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md), [18](../hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md) và [Hướng xử lý tồn đọng](../hien-hanh/Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md) | Kế thừa cấu hình Truyện và Quyển, `OFF/RECORD/WARN/CONFIRM` và rà sau khi bật Nâng cao | 17 giữ cách tính và lưu cấu hình. 09 giữ hành vi mô-đun. 18 giữ tình huống của tác giả. |
| [10](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md), [11](../hien-hanh/Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md), [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) và [ERD](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md) | Vị trí Doc, bên ghi dữ liệu, cấu hình nghiệp vụ, bản đã đăng và phạm vi phục hồi | 10 giữ danh mục DLK, 11 giữ bên ghi và đọc, 17 giữ hợp đồng lưu trữ, ERD giữ quan hệ và khóa khi được mở lại. |
| [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md), [13](../hien-hanh/Lilikan-13-Ke-hoach-phat-trien.md), [14](../hien-hanh/Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md), [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md), [16](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) và [18](../hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md) | Phạm vi Windows V1 và thứ tự giao tính năng | 13 giữ phạm vi phát hành. 14 và 15 giữ đầu việc và phụ thuộc. 16 giữ điểm vào giao diện. |

## Kết quả đối chiếu và thứ tự xử lý đề xuất

- **Đã đồng bộ ở mức tài liệu** gồm ranh giới giao dịch K01, vị trí Doc chưa thành Chương, cấu hình Truyện và Quyển trong ERD, cùng quan hệ ghim nhiều revision cho một lần đăng. [Xem đợt cập nhật tài liệu](https://github.com/nguyenvanhoang0/Lilikan/commit/54f311b81e519904e84c42e6d8e9cdfcc24f71a7).
- **Liên kết nội bộ** trong đợt rà không phát hiện đường dẫn tới thư mục lưu trữ hoặc tệp Excel đã xóa khỏi Git. 17 vẫn dẫn chiếu bảng Excel ngoài repo ở ba chỗ để truy vết số liệu kiểm kê. [17 §8 và tài liệu đối chiếu](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)
- **Thứ tự đề xuất** xử lý quan hệ theo Quyển và phần cảnh khi mở lại ERD, rồi thống nhất thứ tự Viết tiếp. Tiếp theo đồng bộ mốc đối chiếu Việt–Anh, chi tiết backlog và mẫu số TT-02. Rút phần lặp sau khi đã xác định tài liệu giữ từng định nghĩa.

# Lilikan · Kết quả xử lý tồn đọng trong repo

- **Tạo lúc** 2026-11-20 15:11 (UTC+07:00)
- **Ảnh hưởng đến**
  - [09 · Đặc tả tám mô-đun](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) về đích Viết tiếp, RS-03 và hành vi khi cấu hình theo Quyển. [16 · Điều hướng](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) về đường vào và vị trí dự phòng.
  - [17 · Lưu trữ](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §2.4, §5.1, §6.1, §6.5 và §9 về vị trí Quyển, neo và ca kiểm. [ERD tạm hoãn](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md) §3, §5–7, §11, §15 về quan hệ và khóa logic.
  - [04 · Đa ngôn ngữ](../hien-hanh/Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md) §1, [05 · Chỉ số](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md#tt-02-mau-so) và [13 · Phát hành](../hien-hanh/Lilikan-13-Ke-hoach-phat-trien.md) về phạm vi Việt–Anh và phép đo tìm kiếm.
  - [10 · Danh mục DLK](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md), [11 · Bên ghi và đọc](../hien-hanh/Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) và [15 · Đầu việc mô-đun](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) về dữ liệu nguồn, nghiệm thu theo đợt và tiến độ.
  - [18 · Hồ sơ sáng tác](../hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md), [Backlog](../hien-hanh/Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md), [Phương án ban đầu](../hien-hanh/Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md), [mục lục hiện hành](../hien-hanh/README.md) và [mục lục phát triển](README.md) về nguồn định nghĩa và việc còn làm. [Báo cáo rà soát](Lilikan-Ra-soat-dong-bo-va-trung-lap-tai-lieu-2026-11-20.md) dẫn tới kết quả.
- **Bản sửa của** [Rà soát đồng bộ và trùng lặp tại 1032275](https://github.com/nguyenvanhoang0/Lilikan/blob/1032275aa4c7a5e8b774fccf6fdaf74136633b39/docs/phat-trien/Lilikan-Ra-soat-dong-bo-va-trung-lap-tai-lieu-2026-11-20.md), phần kết quả xử lý và theo dõi.
- **Trạng thái** Đã đồng bộ tài liệu. Kiểm triển khai, tải và hành vi trên bản Windows theo mốc phát hành.

Tiến độ thiết kế màn và đề xuất dữ liệu sau mốc này theo [danh sách việc 23/11](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md).

Căn cứ đợt 20/11 là `main` tại [1032275](https://github.com/nguyenvanhoang0/Lilikan/commit/1032275aa4c7a5e8b774fccf6fdaf74136633b39) và sáu phát hiện của đợt rà ngay trước đó. Repo ở mốc này gồm hồ sơ dự án. Ca kiểm chức năng dưới đây mô tả kết quả cần đạt khi triển khai.

## Sáu điểm đã xử lý

| Mục | Quyết định áp dụng | Nơi tra và điều kiện còn kiểm |
|---|---|---|
| 1 · Công cụ theo Quyển | Ý tưởng và Wiki có vị trí theo đối tượng/nhánh. Cảnh có vị trí lập kế hoạch theo Quyển. Truyện cha giữ quyền sở hữu và đường đọc. | [17 §2.4](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#vi-tri-cong-cu-theo-quyen). Kiểm hai Quyển có 0 Chapter, nguồn chung, quyền đọc và nhập lại. |
| 2 · Phần cảnh | Mỗi phần có hai vai trò độc lập là Dàn ý và Bản văn. Cả hai cùng truy được theo lần gắn. Vị trí kể đi qua neo Bản văn. | [17 §6.1](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#neo-va-phan-canh), ERD §7.1 và DLK-09. Kiểm phân bổ, tách, mất neo và gắn lại đúng vai trò. |
| 3 · Viết tiếp | Giữ hành vi của 09. Ưu tiên đích cục bộ hợp lệ. Thiếu hoặc mất đích trong Doc dùng Mở thông thường. Chỉ mất neo thì giữ bản và đổi vị trí. Đầu làm việc trong gói vẫn mở được từ phiên bản. | [09 · Thứ tự mở](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu), RS-03 và KT-17. Kiểm máy hiện tại và máy mới. |
| 4 · Việt–Anh ở V1 | V1 dùng giao diện Việt–Anh và một khung viết. Kiểm lưu, tìm và xuất Markdown với nội dung xen hệ chữ. Đối chiếu theo chương/cảnh và gói ngữ cảnh đi đợt sau. | [04 §1](../hien-hanh/Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md), [13 §2](../hien-hanh/Lilikan-13-Ke-hoach-phat-trien.md). Kiểm riêng hai đợt theo khả năng đã giao. |
| 5 · Backlog phát hành/tiến độ | C08-MR và C09-UX dẫn tới hành vi đã thiết kế. Cập nhật cả 20 mã theo việc thực sự còn làm. Điều kiện giao P02/P03/P04 độc lập với ghi Hành trình viết. | [Backlog](../hien-hanh/Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md), [15 Bước 9](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md). Kiểm quyền, UI, ghi lần đăng và phần mở rộng nhiều đích. |
| 6 · TT-02 | Mẫu số gồm lượt có kết quả dùng được và có kết cục quan sát. Báo nhóm thiếu quan sát và độ phủ riêng. | [05 · Mẫu số](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md#tt-02-mau-so), 17 §6.5 và KT-27. Đo cửa sổ quan sát trên bản chạy. |

ERD tiếp tục có trạng thái **Tạm hoãn**. Các quan hệ trong sơ đồ dùng để đối chiếu hợp đồng logic và kiểm khóa khi mở lại thiết kế vật lý.

## Nơi giữ định nghĩa

| Cụm nội dung | Nguồn chính |
|---|---|
| Preset | 18 giữ bảng mẫu và thao tác đổi. Phương án ban đầu giữ lý do và bộ ca nghiên cứu. |
| Cấu hình và rà nội dung | 17 giữ điều kiện tính và lưu. 09 giữ phản hồi của mô-đun, 16 giữ đường vào và 18 giữ tình huống sử dụng. |
| Định danh và dữ liệu | 10 giữ mã DLK, 11 giữ bên ghi/đọc, 17 giữ hợp đồng nguồn, ERD tạm hoãn minh họa khóa. |
| Mốc giao | 13 giữ phạm vi Windows V1. 14–15 giữ phụ thuộc và thứ tự công việc. 05 định nghĩa chỉ số. |

Các hồ sơ phương án và rà soát có đường dẫn tới bản đang dùng để truy nguyên quyết định. [Mục lục hiện hành](../hien-hanh/README.md)

## Ca đối chiếu cần chạy

| Ca | Kết quả mong đợi |
|---|---|
| Hai Quyển 0 Chapter | Mỗi Quyển mở mục đã xếp của nó, nguồn Truyện cha đúng quyền và cùng ID gốc. Gói giữ vị trí theo nhánh. |
| Dàn ý rồi gắn Bản văn ở Doc khác | Hai lần gắn truy được. Bản văn quyết định vị trí kể. Gắn lại từng vai trò giữ căn cứ lần gắn gốc. |
| Bản chính v3, đang viết v5, đã gửi v3.2 | Máy có điểm hợp lệ mở v5. Hỏng neo dùng vị trí gần nhất hợp lệ hoặc đầu Doc trên v5. Điểm thiếu hoặc hết hiệu lực trong Doc dùng v3. V5 và v3.2 mở lại đúng từ phiên bản và lịch sử gửi. |
| Bản đã đăng và tắt Hành trình viết | Tiến độ sửa từ Truyện, Quyển hoặc Soạn thảo theo quyền. Bản đã đăng giữ revision. Đọc thử và xuất tệp truy đúng luồng. |
| TT-02 với ba lượt có kết quả | Một lượt mở hai mục, một lượt rời chưa dùng, một lượt mất tín hiệu. Mẫu số 2, tử số 1, độ phủ 2/3 và một lượt thiếu quan sát. |

## Phần còn cần bản chạy hoặc quyết định giao

- **T01 và T02** chốt DDL, migration, cứu đệm, giữ lịch sử và tham số sao lưu theo bản Windows. Kiểm khởi động, tìm tiếng Việt ở tải lớn, phục hồi khi ngắt và chi phí số đo.
- **C04, C05, B04 và O02** thử preset, độ phủ, cảnh báo và tác vụ nền với dữ liệu lớn và người dùng thật.
- **C08-MR** nghiệm thu ghi thủ công ở đích mặc định. Chọn nhiều đích, edition và thao tác công bố mở rộng theo nhu cầu và ca sử dụng.
- **B05** thử phục hồi nhiều Truyện, tham chiếu Dùng chung và tài nguyên cùng một mốc trước khi giao công cụ Toàn Thư viện.

Danh sách theo từng mã và điều kiện bàn giao nằm ở [Backlog](../hien-hanh/Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md).

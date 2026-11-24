# Lilikan · Tổng hợp thảo luận và quyết định 21–24/11

- **Tạo lúc** 2026-11-24 09:10 (UTC+07:00)
- **Ảnh hưởng đến** Không có thay đổi trực tiếp. Đây là mục lục gom các phần đã thảo luận, kèm nơi ghi trên canvas và trong repo:
  - [Đặc tả các màn đã chốt và ma trận](Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md)
  - [Đặc tả dữ liệu và trạng thái còn thiếu](https://chatgpt.com/library?file_id=libfile_f6013979735c8191b3751669fbd469a1&account_id=personal)
  - [Đối chiếu đặc tả dữ liệu với repo](Lilikan-Doi-chieu-dac-ta-du-lieu-voi-repo-2026-11-23.md)
  - [Danh sách việc chưa làm](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md)
  - [Tổng hợp quyết định 19 · mục X](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24)
- **Bản sửa của** Không có.

Gom các chủ đề đã trao đổi từ 21/11 đến 24/11 về thiết kế UI/UX Lilikan. Mỗi chủ đề ghi điều đã chốt, nơi thể hiện trên canvas *Lilikan · Thiết kế UI/UX* (bản `1795485790-a514`), nơi ghi trong repo và phần còn mở.

## 1. Quyết định ngày 24/11

| Chủ đề | Đã chốt | Canvas | Repo |
|---|---|---|---|
| Quyển và Chương ngoài Quyển | Truyện gồm Chương trong Quyển, Chương ngoài Quyển và Bản thảo chưa thành Chương. **Thêm Quyển** luôn tạo Quyển trống, kể cả Quyển đầu; Chương đang nằm ngoài Quyển giữ nguyên vị trí. **Gom Chương vào Quyển…** là lệnh riêng, chọn từng Chương (ngoại truyện bỏ chọn sẵn, bản thảo không có trong danh sách), chọn Quyển đích hoặc Quyển mới, đánh số lại | A0 · trang Truyện, menu ⋯ · A1.2 quyết định 61 | Đặc tả màn P02 · BS-05 · Đối chiếu BS-05 · 19 mục X · Q-07 |
| Gộp tuyến Dạng 2 | So toàn bộ hồ sơ ở hai đầu nối; yếu tố đã biến mất tính là khớp. Mọi dòng khác nhau, trạng thái hồ sơ hay mệnh đề, do tác giả sửa hoặc cho qua nếu không ảnh hưởng cốt truyện. Ví dụ tài sản 1.000 và 100 vàng của Lão Tư, bị giết ngay đầu Ch.15. Lịch sử giữ riêng theo tuyến. Nội dung chung đọc tới dòng đã cho qua thì Lilikan báo | A13 · Cốt truyện lựa chọn, bảng gộp | BS-19 · Đối chiếu BS-19 · 19 mục X |
| Thành phần văn bản | Tỷ lệ và độ phủ là chức năng Cơ bản của Kiểm tra. Gợi ý vai trò tự động thuộc Nâng cao | A0 · cột Kiểm tra, Công cụ nâng cao · A1.2 quyết định 63 | Đặc tả màn P04 · BS-21 · 19 mục X |
| Nhãn trạng thái Chương | Một bộ 6 nhãn, hai trục: Dự kiến, Đang viết · Xong nháp, Đã biên tập, Sẵn sàng đăng, Đã đăng. Tác giả bật theo Truyện, thường 2–3 nhãn, mặc định 3. Nhãn tắt hiện theo nhãn bật gần nhất phía trước; dữ kiện giữ nguyên. Bộ lọc chỉ hiện nhãn đang dùng; “Nháp” trong bộ lọc đổi thành Bản thảo | A0 · ⋯ › Nhãn trạng thái Chương, danh sách Chương · A1.2 quyết định 62 | Đặc tả màn P01/P02 · BS-06 · 19 mục X · V-24 |
| Ảnh trong Thư viện | Tài liệu đã có nền ảnh nhúng và tài nguyên. Tác giả sẽ bổ sung đặc tả danh mục Ảnh | A0 đã có nhóm Ảnh | D-12 · BS-23 |
| Duyệt nhanh | Cần cho Wiki (P06) và Ý tưởng, ngoài Chương | A0 mới có cho Chương | V-23 |
| Mở gần nhất | Chỉ có ở danh sách bản thảo, chỉ tính lần mở ở khung chính. Mỗi bản thảo nhớ các khung phụ đang mở cùng nó và bố cục; mở lại bản thảo thì mở lại các khung phụ đó | A0 · danh sách Chương “mở lại kèm n khung phụ” · A1.2 quyết định 64 | 16 Mở và quay lại · 09 LIB-08 · 10 DLK-17 · BS-25 · 19 mục X |

## 2. Chủ đề 21–23/11

| Chủ đề | Đã chốt | Canvas | Repo |
|---|---|---|---|
| Truyện kiểu game | Hai dạng lựa chọn. **Dạng 1** đổi cách kể, kết quả không đổi, được nhắc lại (ví dụ chọn thứ tự ba câu hỏi). **Dạng 2** đổi cốt truyện vĩnh viễn, có tuyến và kết thúc, gộp lại khi hồ sơ khớp (cập nhật 24/11 ở §1) | A13 · Cốt truyện lựa chọn: cấp cảnh và cấp Chương | BS-15–20 · D-18 |
| Sắp xếp canvas | Trang tổng chia nhóm: bản ghép và lộ trình (A0, A1.2) · Dùng chung (A1.1, A12, A11, A3, A4) · Mục lớn Wiki và Timeline (A9, A5, A8, A7, A6) · Mục lớn Soạn thảo, phiên bản và nhánh (A10, A14, A13) | canvas · trang tổng | Đặc tả màn §3 |
| Luồng mở | Rà các trang, mục chưa có luồng mở; sáu lối mở và lối dự phòng | A13 · Luồng mở | V-01, V-19 |
| Tạo mới | Không dùng biểu mẫu. Tạo là có ngay mục trống và mở luôn: Truyện với bìa mặc định, “Đặt tên truyện”, “Thêm mô tả”; Quyển có trang riêng giống trang Truyện; Chương mới mở Soạn thảo ngay. Số hiển thị theo chính sách đánh số của Truyện (Q-01 còn mở) | A0 · P02, P03 | Đặc tả màn P02/P03 · BS-01–04 · C-01 · V-03 |
| Thể loại và bộ công cụ | Chọn bộ công cụ khi chọn thể loại hoặc qua chip riêng. Bộ công cụ = Cách viết (4) + gói (13). Quyển có thẻ thể loại riêng và bộ công cụ kế thừa hoặc khác Truyện | A0 · popover thể loại, chip Bộ công cụ | BS-07–08 · Đối chiếu BS-07/08 · D-05 · Q-08 |
| Dữ liệu và trạng thái còn thiếu | Danh sách 25 mục BS và 20 trạng thái TT so với thiết kế | — | Đặc tả dữ liệu · Đối chiếu với repo |
| Việc chưa làm | Gom quyết định chờ chốt, việc thiết kế, thu gọn khối, bảng cũ, sửa tài liệu, repo | A1.2 · lộ trình | Danh sách việc chưa làm |
| Đặc tả màn và ma trận | Đặc tả các màn trong A0 và các màn chốt trên bảng riêng; ma trận mục lớn × nơi hiện, thao tác, mức, tình trạng | A0, A3–A14 | Đặc tả màn và ma trận |
| Đối chiếu tài liệu repo với thiết kế | Quyết định mới và việc còn mở được ghi ở §1 và §3 | — | Biên bản 19 · mục X và backlog |

Trong lần đồng bộ vào repo, A11 dùng ngưỡng thử **8–29** cho popover và **30–150** cho cửa sổ vừa. Ma trận dùng 09/16 cho Hành trình viết và A13, 09/16 cho Ngôn ngữ & đối chiếu. Mã mô-đun M08/M07 vẫn dùng để chỉ từng mô-đun.

## 3. Còn mở

| Mã | Việc | Nguồn |
|---|---|---|
| Q-01 | Đánh số Chương mặc định: liên tục cả Truyện hay mỗi Quyển từ 1 | Danh sách việc §1 |
| Q-02 | Chương trống để lâu: giữ hay gợi ý dọn | Danh sách việc §1 |
| Q-03, Q-04 | Phạm vi Tuyến; gộp có cho nhánh giả định không | Danh sách việc §1 |
| Q-06, Q-08 | Bản chính tự động và vòng đời gợi ý gói theo thể loại | Danh sách việc §1 |
| D-12 | Phần Ảnh trong tài liệu hiện hành, tác giả bổ sung | Danh sách việc §3 |
| V-23, V-24 | Ghép/nghiệm thu Duyệt nhanh cho Wiki và Ý tưởng. Xác định ba nhãn mặc định cho Truyện mới và cách hiện khi thiếu nhãn bật phía trước | Danh sách việc §2.2 |
| Vị trí Mở gần nhất | Xác nhận phạm vi cách xếp trong danh sách Chương. Mẫu A0 đã có lệnh mở lại kèm khung phụ ở đó. | Quyết định 64 · Đối chiếu repo |

## Cách đối chiếu

Gom từ trao đổi 21–24/11, bảng quyết định A1.2 (1–64), các bảng A0, A13 trên canvas và các tài liệu liệt kê ở đầu. Mã Q, V, D theo danh sách việc chưa làm; mã BS, TT theo đặc tả dữ liệu.

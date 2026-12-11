# Lilikan · Các nhóm ca biên lớn và việc làm trước

- **Tạo lúc** 2026-12-08 22:00 (UTC+07:00)
- **Ảnh hưởng đến** [phieu-viec.md](../quy-trinh/phieu-viec.md) mục Phiếu Cơ chế (dấu Cơ chế dẫn tới các nhóm ở đây); [mien-ho-tro.md](../quy-trinh/mien-ho-tro.md) (mỗi nhóm cần dòng MHT trước phiếu đầu tiên); [Trạng thái điều phối](Lilikan-Trang-thai-dieu-phoi.md) (việc làm trước theo đợt); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4 bước 3 (dòng "Mất quyền ghi/đầy ổ", xem nhóm N4).
- **Bản sửa của** Không có.

Tổng kết đợt đầu chỉ ra rằng phần lớn vòng sửa rơi vào thời gian, thứ tự và ngắt giữa chừng. Cùng tính chất đó có ở nhiều chỗ khác: **đầu vào hoặc cách xen kẽ sự kiện có không gian rất lớn**, nên người duyệt luôn tìm được ca biên mới, cho tới khi có một bất biến chung kèm bảng ca. Tài liệu này liệt kê các nhóm như vậy (tám nhóm từ bản tổng hợp ngày 08/12, thêm năm nhóm), đánh dấu nơi gặp ở các đợt sau và việc phải làm trước.

Dấu **Cơ chế** của phiếu ([phieu-viec.md](../quy-trinh/phieu-viec.md)) áp cho mọi phiếu thuộc một nhóm dưới đây. Phiếu ghi mã nhóm ở dòng đầu, ví dụ `**Dấu** Cơ chế (N1, N4)`.

## Các nhóm

| Mã | Nhóm | Ví dụ ca biên | Đã gặp | Đợt gặp chính |
|---|---|---|---|---|
| N0 | **Thời gian, thứ tự, ngắt, gửi lại** | Lùi giờ, ngủ máy, phản hồi muộn, ngắt giữa hai bước | P-A01, P-B05, P-B10, P-B14, P-C03 | Mọi đợt |
| N1 | **Nhiều bản sao của cùng dữ liệu** | Năm tệp SQLite và chỉ mục FTS lệch sau ngắt, khôi phục mốc, đổi bản chính; sao lưu chụp năm tệp không cùng thời điểm; xóa ảnh khi revision cũ còn trỏ; bộ đếm cộng dồn lệch đếm lại | C08 | 2 |
| N2 | **Cây và đánh số** | Đánh số Chương khi chèn, xóa, kéo thả, Lưu trữ rồi bỏ; hai thao tác chồng nhau; gửi lại `op_id` sau đánh số lại; xóa vĩnh viễn kéo nhiều lớp (Truyện → … → chỉ mục → nhật ký) | P-A03 | 2, 3 |
| N3 | **Văn bản Unicode và tiếng Việt** | NFC/NFD, dấu chồng, emoji ghép ZWJ, khoảng trắng không ngắt; vị trí theo UTF-16, byte hay grapheme; IME đang soạn khi lưu, đóng, đổi tab; tìm cụm vắt qua ranh giới đoạn | A09-5 (surrogate) | 2 |
| N4 | **Hệ tệp Windows** | Đường dẫn quá 260 ký tự, tên có dấu, không phân biệt hoa thường, symlink, junction; kho trong OneDrive, Dropbox; diệt virus khóa tệp lúc đổi tên hay checkpoint; rút USB; đĩa đầy, tệp chỉ đọc | C4 (thư mục kho bị dời) | 2 |
| N5 | **Lịch và thời gian trong truyện** | Lịch hư cấu, âm lịch, nhiều lịch; sự kiện tương đối, khoảng mờ, đồng thời; hồi tưởng (thứ tự kể khác thứ tự xảy ra) | P-D02 (5 vòng vì miền số) | 3, 4 |
| N6 | **Nhiều khung, cửa sổ, tab** | Một Doc ở hai khung: lưu chồng `expected_rev`, hai điểm Viết tiếp; đóng tab khi tab khác đang lưu; hoàn tác vượt ranh giới lưu hay khôi phục mốc | Cổng kết phiên (P-B10) | 5 |
| N7 | **Việc nền và kho lớn** | Dựng FTS, dọn lịch sử, sao lưu chen với thao tác; giữ hàng ghi lâu; hủy, chạy lại sau ngắt; nghìn Chương, Doc hàng trăm nghìn tiếng | C04-B1 (~23 giây) | 2, 5 |
| N8 | **Nâng phiên bản và dữ liệu cũ** | Migration trên kho bản cũ tạo, dừng giữa migration; mở kho mới bằng app cũ; mã danh mục, quy tắc đếm đổi theo thời gian | MHT-02 | Mọi đợt |
| **N9** | **Nhập, xuất định dạng ngoài** (thêm) | `.docx`, `.md`, `.txt` có định dạng lạ, ảnh nhúng, đoạn rất dài; bảng mã cũ TCVN3, VNI-Windows ([03](../hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md) mục bộ gõ và bảng mã cũ), UTF-16 có BOM; nhập lặp không nhân đôi; xuất rồi nhập lại phải giữ nội dung | Chưa | 2 |
| **N10** | **Tham chiếu chéo và neo** (thêm) | Neo Timeline vào đoạn bị tách, gộp, xóa (Cần gắn lại); tên Wiki đổi, gộp hai hồ sơ; Mệnh đề mất cảnh; đối chiếu bản dịch khi một bên sửa | Chưa | 3, 4 |
| **N11** | **Bật tắt mô-đun và phạm vi cấu hình** (thêm) | Ba bộ thử của mỗi mô-đun (một mình, phụ thuộc tắt, kết hợp); thiết lập kế thừa Thư viện → Truyện → Quyển; tắt rồi bật lại giữ dữ liệu | P-C02 (4 vòng) | 3, 4 |
| **N12** | **Giới hạn tiết lộ và phạm vi xem** (thêm) | Dữ kiện theo mốc: giới hạn áp trước đoạn trích, bí danh, số kết quả; tìm kiếm không làm lộ thông tin sau mốc | Chưa | 4 |
| **N13** | **Cài đặt, cập nhật, môi trường chạy** (thêm) | WebView2 thiếu, cũ, sập (P-B16); cập nhật app giữa phiên; hai bản chạy cùng lúc (P-B17); nhiều tài khoản Windows; DPI, cửa sổ hẹp 760 px | P-B16, P-B17 (08/12) | 2, 5 |

Năm nhóm thêm có cùng dấu hiệu như tám nhóm gốc: một nguồn dữ liệu nhiều cách đọc, hay một thao tác nhiều cách xen kẽ. N9 và N13 gặp ngay ở đợt 2.

## Hiệu chỉnh so với bản tổng hợp gốc

- **N4, đĩa đầy và tệp chỉ đọc không phải "ngoài miền" theo tài liệu.** [mien-ho-tro.md](../quy-trinh/mien-ho-tro.md) chưa có dòng nào nói về chúng, trong khi [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4 bước 3 lại đòi "mất quyền ghi/đầy ổ giữ trạng thái và bản hoàn chỉnh phù hợp". Đây là chỗ đặc tả và miền chưa khớp; phải chốt bằng một dòng MHT trước phiếu đầu tiên của N4.
- **N7 có hai phần khác loại.** Việc nền chen với thao tác là bài toán đúng sai (bảng ca). Kho lớn là bài toán hiệu năng: cần ngân sách đo (ví dụ tìm trên 20 triệu từ, p95 dưới 200 ms) và bộ kho lớn mẫu, không phải bảng ca.
- **IME đang soạn dở** thuộc cả N3 và N0 (đóng, lưu chen giữa lúc soạn). Bảng ca của N3 phải có cột "đang soạn IME".
- **N5 và N10 nối nhau.** Lịch đổi làm cảnh dời, cảnh dời làm neo cần gắn lại. Bất biến của hai nhóm viết cùng lúc.

## Việc làm trước cho mỗi nhóm

Mỗi nhóm cần ba thứ **trước phiếu đầu tiên của nhóm**, như cách bất biến 8–11 của nhật ký đã làm cho N0:

1. **Bảng bất biến và bảng ca của nhóm**, đặt ở tài liệu sở hữu hành vi (17, 09…). Phiếu của nhóm dẫn tới bảng đó trong Mục lục đọc, không viết lại.
2. **Dòng MHT** nói rõ trong và ngoài miền. Ví dụ phải chốt: OneDrive và đĩa đầy (N4); v0 có lịch hư cấu, âm lịch không (N5); TCVN3, VNI-Windows có nhập ở v0 không (N9); WebView2 thiếu thì báo hay tự cài (N13).
3. **Hạ tầng thử dùng chung:**

| Hạ tầng | Nhóm dùng | Phiếu |
|---|---|---|
| Đồng hồ và điểm ngắt điều khiển được | N0, N1, N6, N7 | P-A14 (Rust), P-B19 (giao diện) |
| Hệ tệp giả lập lỗi: khóa, đầy, chậm, chỉ đọc, đường dẫn dài | N1, N4, N7 | P-A21 (dự kiến, 11/12) |
| Bộ chuỗi Unicode mẫu, như `bo_dau_mau.json` | N3, N9 | P-D05 (dự kiến, 11/12) |
| Bộ tệp ngoài mẫu: `.docx`, `.md`, `.txt`, TCVN3, VNI-Windows, UTF-16 BOM | N9 | chưa có |
| Bộ kho lớn mẫu và bộ đo hiệu năng | N7 | chưa có |
| Kho cũ mẫu theo từng phiên bản schema | N8 | chưa có |

## Thứ tự làm trước theo đợt

| Đợt | Nhóm phải có bất biến, MHT và hạ tầng trước khi viết phiếu | Lý do |
|---|---|---|
| 2 (bước 5–6) | **N1** (sao lưu, chỉ mục), N3, **N4**, N7, N8, N9, N13 | N1 dễ mất dữ liệu nhất; N4, N9, N13 là chỗ tác giả thật gặp ngay khi dùng beta |
| 3 (7A–7F) | N2, N10, N11, **N5** phần Timeline | Neo Timeline (N10) và bật tắt mô-đun (N11) đi cùng mọi mô-đun |
| 4 (8A–8C, 9) | **N5** phần Lịch, N10, N12 | N5 có thể khó hơn N0; N12 liên quan sai nội dung truyện |
| 5 (bước 10, phát hành) | N6, N7 phần hiệu năng, N13 phần cài đặt | Khung phụ là N6 trọn vẹn |

N1 và N5 cần thiết kế bất biến sớm nhất: vừa khó, vừa dẫn tới mất dữ liệu hoặc sai nội dung truyện.

**Quyết định 11/12 cho đợt 2:** N7, N8, N9 không viết bảng bất biến đầy đủ; mỗi nhóm một dòng MHT (trong, ngoài miền ở v0) ở phiếu chạm tới nó. Chi tiết và người ghi ở [kế hoạch chia lại 11–14/12](Lilikan-Ke-hoach-chia-lai-11-12.md#việc-tiên-quyết-trước-phiếu-đợt-2-quyết-định-1112-1027-chủ-dự-án).

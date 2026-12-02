# Lilikan · Việc còn mở và chờ nghiệm thu

**Ngày tổng hợp và đối chiếu** 20/11/2026

Backlog theo dõi phần còn cần chốt, triển khai hoặc kiểm chứng. Mỗi mã giữ căn cứ đã có để bàn giao đúng phần còn việc. [Biên bản xử lý và ca nghiệm thu](../phat-trien/Lilikan-Ket-qua-xu-ly-ton-dong-2026-11-20.md)

Các mục dưới đây là backlog nghiệm thu từ 20/11. Công việc phát sinh trong thiết kế UI và rà dữ liệu ngày 23/11 theo [Danh sách việc chưa làm](../phat-trien/Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md).

## 0. Phạm vi và nguyên tắc đọc

Tổng hợp từ:

1. [19 · Quyết định đã chốt](Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) giữ căn cứ cho các quyết định nghiệp vụ.
2. Bản hợp nhất [09 · Mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md), [16 · Điều hướng](Lilikan-16-Ban-do-trang-va-dieu-huong.md), [17 · Lưu trữ](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) và [18 · Hồ sơ sáng tác](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md) ghi phần đã có thiết kế.
3. [Hướng xử lý tồn đọng](Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md) giữ các phương án và ca đề xuất.

Phạm vi gồm thiết kế đang dùng và các việc mở phát hiện khi đối chiếu hồ sơ. Phạm vi phát hành chưa chia (02/12); xem [13](Lilikan-13-Ke-hoach-phat-trien.md).

**Cách đọc trạng thái**

- **Đã có thiết kế** nghĩa là đã có hành vi, hợp đồng logic hoặc điểm vào để đối chiếu.
- **Chờ chốt, thiết kế chi tiết hoặc DDL** ghi phần còn cần quyết định hoặc biểu diễn trước khi triển khai.
- **Chờ đo hoặc nghiệm thu** cần bằng chứng trên bản chạy và tập thử tương ứng.

**Ưu tiên gợi ý** (không thay lộ trình phát hành): **Nền** = cần quyết định trước DDL/hợp đồng nền hoặc sửa code phụ thuộc; **Trước tích hợp** = trước khi nối các mô-đun tương ứng; **Sau nền** = có thể để đợt sau; **Đo** = chốt qua bản thử.

---

## 1. Trạng thái thiết kế và phần còn mở

| Mã | Nhóm | Việc còn lại | Trạng thái | Mốc |
|---|---|---|---|---|
| **C03-T** | Cấu hình | Kiểm khóa, quyền, ngoại lệ và xuất/nhập với giá trị cấp cha khác nhau | Đã có thiết kế logic · Chờ DDL và thử | Nền |
| **C04** | Cấu hình | Thử ba mẫu, mức phù hợp và đổi mẫu trên Truyện/Quyển có tùy chỉnh | Đã có mẫu thử · Chờ thử với tác giả | Trước tích hợp |
| **C05** | Cấu hình | Chốt các quy tắc thực cung cấp, ngưỡng cảnh báo và độ phủ theo dữ liệu | Đã có hợp đồng · Chờ thuật toán/kiểm tải | Nền, kiểm theo đợt |
| **C07** | Cấu trúc | Triển khai dời nhóm, thử lỗi/đồng thời/hoàn tác và vùng tác động | Đã có giao dịch/lịch sử logic · Chờ triển khai | Nền hợp đồng, dời nhóm sau nền |
| **C08-MR** | Phát hành | Thử ghi thủ công theo đúng bản. Chọn phạm vi nhiều kênh/edition và gỡ, đăng lại theo nhu cầu | Đã có thiết kế cốt lõi · Chờ nghiệm thu và mở rộng | Sau nền |
| **C09-UX** | Tiến độ | Thử quyền, đường vào, quay lại từ P02/P03/P04 và thống kê bật/tắt | Đã có thiết kế · Chờ kiểm UI và dữ liệu | Trước tích hợp |
| **C01-D** | Cấu trúc | DDL, migration kho cũ, kiểm một vị trí Doc chính theo ngữ cảnh | Đã có quan hệ logic · Chờ DDL | Nền |
| **C02-D** | Tái sử dụng | Kiểm kéo thả, menu, clipboard, đổi quyền và mở neo trích dẫn | Đã có thiết kế ba lệnh · Chờ thử | Trước tích hợp |
| **C06-D** | Timeline | Thử phân bổ, giữ nguồn Dàn ý/Bản văn, mất neo và hoàn tác | Đã có hợp đồng neo · Chờ triển khai | Trước tích hợp |
| **B01** | Mô-đun | Tích hợp mã công cụ, cấu hình và policy ở các mô-đun được giao | Đã có hợp đồng logic · Chờ tích hợp | Nền hợp đồng |
| **B02** | Điều hướng | Thử cấu hình, độ phủ, thiếu nguồn và đường vào Cần xử lý | Đã có điểm vào · Chờ kiểm UI | Sau C03-T/C05 |
| **B03** | Tài liệu | Dựng danh mục tư liệu, thử Doc/ảnh độc lập và mở ảnh nhúng | Đã có phạm vi và điểm vào · Chờ triển khai | Trước tích hợp |
| **B04** | Trải nghiệm | Đo rà lại và tạm dừng trên kho cũ có dữ liệu lớn | Đã có luồng · Chờ thử tải và UX | Sau C05 |
| **B05** | Sao lưu | Thử phục hồi kho nhiều Truyện/Dùng chung/cấu hình ở đúng mốc | Đã có thiết kế · Chờ triển khai và kiểm tải | Sau nền |
| **K01** | Hạ tầng | Thử ngắt giữa commit nguồn/FTS, thử lại và kết quả cũ | Đã đồng bộ đặc tả · Chờ thử | Khi FTS chạy |
| **O01** | Phạm vi | Thử tạo và mở thế giới, hai Quyển 0 Chương và nguồn Dùng chung | Đã có phương án · Chờ kiểm tình huống | Theo mô-đun |
| **O02** | Gợi ý | Thử tín hiệu, nhịp và mức độ làm phiền với tác giả | Đã có phương án thử · Chờ dữ liệu sử dụng | Sau nền |
| **O03** | Phát hành | Khóa đợt giao theo luồng có đủ tính năng và ca nghiệm thu | Đã có ranh giới trong 13 · Chờ quyết định phát hành | Trước khóa đợt |
| **T01** | Hạ tầng | DDL/migration, retention, cứu đệm, tham số gói và chẩn đoán | Chờ triển khai và đo | Nền và theo đợt |
| **T02** | Chất lượng | Nghiệm thu Windows, tải, phục hồi và chất lượng số đo | Chờ bản chạy | Trước beta/phát hành |

---

## 2. Cấu hình thích ứng và bộ kiểm tra

### C03-T — Thừa kế cấu hình đa cấp

**Thiết kế hiện hành.** Truyện giữ bộ mặc định đã nhận. Quyển kế thừa và chọn mức riêng từng khóa. Doc/Chapter có ngoại lệ kèm căn cứ. Máy và phiên giữ lựa chọn cục bộ. [17 §4.1](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi)

**Còn cần làm.** Khóa vật lý và migration, kiểm quyền đọc nguồn chung và cạnh tranh khi đổi cấu hình. Thử xuất/nhập một Quyển sang Truyện có mặc định khác và dời Doc có ngoại lệ theo nguồn đang dùng.

### C04 — Preset và hồ sơ sáng tác

**Thiết kế hiện hành.** Ba mẫu thử, bảng ánh xạ, đổi mẫu có xem trước, giữ tùy chỉnh theo mặc định và hoàn tác theo lượt. [18 §3, §7](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md)

**Còn cần làm.** Thử tên, lựa chọn mặc định và độ phù hợp với người viết tự do, người lập kế hoạch, người kết hợp. Kiểm khả năng bỏ qua, áp mẫu ở Quyển và phục hồi tùy chỉnh.

### C05 — Policy, validation coverage và tác động

**Thiết kế hiện hành.** Kiểm tra tùy chọn có policy `OFF/RECORD/WARN/CONFIRM`, dấu nguồn và kết luận theo căn cứ. Bảo vệ bắt buộc do lõi áp. [17 · Quy tắc và độ phủ](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#ra-noi-dung-va-do-phu)

**Còn cần làm.** Chọn bộ quy tắc thực giao với từng mô-đun. Thử ngưỡng theo độ chắc, số quan hệ và vùng tác động, thiếu nguồn, kết quả lỗi thời, ngoại lệ và rà lại sau tạm dừng. Đo trên kho lớn trong lúc tác giả đang viết.

---

## 3. Cấu trúc sáng tác, di chuyển, cảnh và trích dẫn

### C01-D — Nháp ở Story/Volume chưa phải Chapter

**Thiết kế hiện hành.** `doc_placements` đặt Doc trực tiếp theo ngữ cảnh. `chapter_docs` ghi Doc cấu thành Chương. Dời giữ ID và tạo Chương là lệnh riêng. [17 §2.3](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

**Còn cần làm.** DDL, migration vị trí cũ, đúng chủ sở hữu khi dời, danh sách phụ tham chiếu cùng Doc và hoàn tác giao dịch tạo Chương khi lỗi.

### C02-D — Quy tắc Dời/Cắt, Sao chép, Liên kết trích dẫn

**Thiết kế hiện hành.** Dời giữ ID, sao cấp ID và dấu nguồn, trích đoạn giữ revision và neo. Tham chiếu Doc thường mở bản chính. [09 · Thư viện](Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-01) · [17 §2.3](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

**Còn cần làm.** Thử lối kéo/thả, menu và clipboard. Kiểm nguồn sửa, xóa, dời, đổi quyền, mất neo và mở lại revision đã ghim. Kiểm lịch sử và hoàn tác của từng lệnh.

### C06-D — Cảnh/dàn ý độc lập và phân bổ vào chương

**Thiết kế hiện hành.** Cảnh có ID trước Doc/Chapter. Phần cảnh có vai trò neo Dàn ý và Bản văn, với vị trí kể lấy từ Bản văn. Cảnh giữ ID khi tách phần. [09 · Timeline](Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-05) · [17 §6.1](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#neo-va-phan-canh)

**Còn cần làm.** Thử 20 cảnh trước Chương, phân bổ một phần qua nhiều Doc/Chương, cảnh chồng đoạn, mất neo và gắn lại từng vai trò. Kiểm hoàn tác, phần chưa phân bổ và mốc tiết lộ/hồ sơ lịch sử sau đổi thứ tự kể.

### C07 — Di chuyển nhiều chương/cảnh trong một thao tác

**Thiết kế hiện hành.** Nhóm liền hoặc rời trong cùng Truyện/nhánh giữ thứ tự tương đối. Lõi ghi cả nhóm và lịch sử trước–sau trong một giao dịch có chống lặp. Dời Chapter qua Truyện thuộc đợt xử lý dự án. [17 §5.5](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

**Còn cần làm.** Khóa dữ liệu và kiểm lại vùng ảnh hưởng khi có thay đổi sau xem trước. Thử lỗi giữa giao dịch, thử lại và hoàn tác/làm lại một lượt. Kiểm Arc/Scene, neo, mốc thế giới và bản đã đăng. Đo chi phí khi dời nhóm lớn.

---

## 4. Tiến độ, phát hành và Hành trình viết

### C08-MR — Quản lý bản phát hành ngoài trạng thái Đã đăng

**Thiết kế hiện hành.** Tác giả ghi thủ công cho đích mặc định. Đăng công khai gắn Chapter/Version/Revision và đích. Xuất tệp, chia sẻ đọc thử hoặc gửi biên tập có bản ghi riêng. Lần đã xác nhận mà thiếu mốc có trạng thái chờ gắn bản. [09 · Tiến độ tác phẩm](Lilikan-09-Dac-ta-8-mo-dun.md#tien-do-phat-hanh) · [17 §5.5](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

**Còn cần làm.** Nghiệm thu v2 đã đăng/v3 đang sửa và ghi lần đăng gặp thiếu revision hoặc nhiều Doc. Chọn khi nào giao nhiều kênh, edition, mốc gỡ/đăng lại, thay bản, đối chiếu tiêu đề/thứ tự công khai và tích hợp nền tảng. Các mở rộng được chọn sau khi có nhu cầu cùng ca thử theo nhánh, ngôn ngữ và đích.

### C09-UX — Hành trình viết khi tắt

**Thiết kế hiện hành.** P09 ẩn điểm vào ở phạm vi tắt theo dõi và chỉ đọc tiến độ. P10 mở lịch sử cá nhân để đọc/xuất/xóa. Lõi dừng ghi hoạt động mới theo phạm vi, các khoảng tắt được báo chưa đo. P02/P03/P04 tiếp tục cho thao tác tiến độ theo quyền. Lịch dự kiến thuộc Tiến độ khi tính năng đã giao. [16 · Điều hướng](Lilikan-16-Ban-do-trang-va-dieu-huong.md) · [09 · Tiến độ](Lilikan-09-Dac-ta-8-mo-dun.md#tien-do-phat-hanh)

**Còn cần làm.** Thử đường vào/quay lại, chọn đúng revision, giữ vị trí, quyền sửa và tiến độ sau tắt/bật. Kiểm khép phiên đang ghi, dữ liệu cũ, xuất/xóa riêng và lịch dự kiến khi tắt theo dõi.

---

## 5. Phần bổ sung B01–B05

| Mã | Nguồn thiết kế | Việc còn lại |
|---|---|---|
| **B01** | [17 §4.1, §6.7](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) | Tích hợp registry, policy, mã phiên bản và độ phủ qua các mô-đun dùng chung. |
| **B02** | [16 · Công cụ và kiểm tra](Lilikan-16-Ban-do-trang-va-dieu-huong.md) | Kiểm thao tác theo Truyện/Quyển, lý do thiếu nguồn và việc quay về từ Cần xử lý. |
| **B03** | [16 · Bản thảo và Tư liệu](Lilikan-16-Ban-do-trang-va-dieu-huong.md) | Dựng danh sách, thử Doc/tư liệu/ảnh độc lập và vị trí ảnh nhúng. |
| **B04** | [17 §4, §6.7](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) | Thử ba chế độ rà, dấu chưa rà, quét tiếp và độ trễ trong kho đã có dữ liệu. |
| **B05** | [17 §7](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) | Dựng/đọc gói Toàn Thư viện, thử nhiều Truyện, dữ liệu Dùng chung, cấu hình, dung lượng và phục hồi tại cùng mốc. |

---

## 6. Câu kỹ thuật cảnh báo và các việc nghiệm thu

### K01 — Giao dịch SQLite và chỉ mục FTS

**Trạng thái hiện tại** · Đã đồng bộ đặc tả, chờ nghiệm thu.

09 và 17 xác định nội dung, dấu nguồn và yêu cầu cập nhật dẫn xuất cùng commit ở `workspace.sqlite3`. Tác vụ FTS ghi `index.sqlite3` riêng, kiểm thế hệ khi công bố kết quả. Ca còn mở kiểm ngắt trước/sau từng commit, kết quả lỗi thời và thử lại không nhân việc. [09 · Hạ tầng P0](Lilikan-09-Dac-ta-8-mo-dun.md#lo-trinh-ha-tang-bo-do) · [17 §6.2](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

### T01 — Hợp đồng DDL, migration và các tham số lưu trữ
**Trạng thái:** CHỜ THIẾT KẾ CHI TIẾT / CHỜ ĐO (không phải xung đột mới).

Nguồn lưu trữ §3, §5–8, §10 còn yêu cầu chốt DDL từng mô-đun; schema/các version của JSON Doc, SQLite, gói, codec; điểm quay lui migration; tuổi thọ bản cứu đệm; số mốc và ngân sách lịch sử; kích cỡ lô sao lưu; giới hạn chẩn đoán; nhập gói cũ; crash ở biên công bố ảnh/gói; bao phủ theo phạm vi và nguồn dùng chung. Các con số thử nghiệm trong tài liệu **chưa phải chuẩn nghiệm thu cuối**.

### T02 — Đo Windows và nghiệm thu thực tế
**Trạng thái:** CHỜ NGHIỆM THU.

Kiểm mở/Viết tiếp, FTS tiếng Việt, tải tới 10.000–20.000 Doc/20 triệu từ, nhập/xuất theo mốc, khôi phục khi ngắt, lỗi ghi, tài nguyên ảnh, quyền sửa đa khung, độ phủ 05, retention và chi phí đo trên bản build Windows. Thêm ca duyệt Thư viện và quay lại, Duyệt nhanh Studio, bàn phím và phông dự phòng theo [16](Lilikan-16-Ban-do-trang-va-dieu-huong.md#ca-kiểm-điều-hướng), [04](Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md#phong-chu) và [15](Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md#các-ca-chống-tái-diễn-cần-giữ). Phải đo trước khi tuyên bố đạt các ngưỡng 2 giây mở nguội hoặc p95 200 ms tìm kiếm. Nguồn tham chiếu: thiết kế lưu trữ §8.2–8.3, §9–10; 09 §Hợp đồng hạ tầng.

---

## 7. Các khoảng mở khác đã xuất hiện trong tài liệu nguồn

Các mục dưới đây là **vấn đề chưa được quyết định đầy đủ**, không phải đề xuất thêm mô-đun mới.

### O01 — Dự án chỉ worldbuilding, không có chương
Thiết kế dùng Truyện có 0 Chương cho thế giới có quyền sở hữu riêng. Quyển có thể chứa cảnh dự kiến. Kho dùng cho nhiều Truyện có thể dùng phạm vi Dùng chung và tham chiếu theo quyền. Còn thử điểm khởi tạo và khả năng tra cứu khi chưa có bản văn. [17 §2.3](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [18 · Hồ sơ sáng tác](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md)

### O02 — Gợi ý bật chức năng theo tình huống

**Thiết kế hiện hành.** Gợi ý theo ngữ cảnh sử dụng, cho Để sau hoặc Bỏ gợi ý này, áp cấu hình khi tác giả xác nhận. [18 §7](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md)

**Còn cần làm.** Kiểm tín hiệu phù hợp, thời gian nhắc lại, hành vi từ chối và cảm nhận gián đoạn với tác giả thật. Giữ mốc thử riêng với mặc định đã nghiệm thu.

### O03 — Khóa phạm vi MVP và thời điểm ghép các đề xuất mới

**Thiết kế hiện hành.** Phạm vi phát hành chưa chia (02/12). 17 giữ hợp đồng phải thiết kế sớm. 14–15 giữ phụ thuộc và thứ tự công việc. [13 · Kế hoạch phát triển](Lilikan-13-Ke-hoach-phat-trien.md) · [17 §10](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

**Còn cần làm.** Kiểm luồng đã chạy và kết quả nghiệm thu trước khi chia phạm vi. Chốt khả năng nhập tệp Markdown/TXT rời (L08), gồm định dạng và bước chọn đích. Nhập và phục hồi gói dự án trước khi dùng với bản thảo thật. Mẫu nhiều khung, bố cục hai trang, nhiều mức tập trung và phím tắt cụ thể còn chờ thử. Nhiều đích, rà nâng cao và Toàn Thư viện đi theo mô-đun và dữ liệu thử tương ứng. [Ma trận luồng](../phat-trien/ma-tran/Lilikan-Ma-tran-luong-su-dung-2026-11-20.xlsx) · [Hồ sơ UI](../phat-trien/ma-tran/Lilikan-Ho-so-giao-dien-va-ma-tran-dieu-huong-2026-11-20.md)

---

## 8. Thứ tự triển khai và nghiệm thu

- **Nền.** DDL và migration của vị trí Doc, cấu hình, lưu bền, lịch sử dời và gói theo phạm vi. Kiểm K01 khi FTS hoạt động.
- **Tích hợp.** Bản thảo/tư liệu, các điểm vào Truyện–Quyển, phần cảnh, dời nhóm, tiến độ/lần đăng và rà theo phạm vi. Mỗi luồng bám ca đã nêu theo mã.
- **Đo và mở rộng.** Chốt ngưỡng T01–T02, thử preset/gợi ý và chọn các khả năng phát hành mở rộng qua dữ liệu tác giả.

Mỗi lần cập nhật ghi mã, tài liệu có thẩm quyền, phần đã xử lý, ca thử và điều kiện còn phải đạt. Mốc thực tế theo kế hoạch 13–15.

---

## 9. Những điều đã chốt và cố ý không đưa vào backlog

- **M01–M04:** phân tách cấu hình dự án/cục bộ; neo theo mapping; tiết lộ theo neo chính xác; policy tùy chọn không tắt bảo vệ bắt buộc.
- **C01:** Doc thuộc Story/Volume chưa thành Chapter là hợp lệ.
- **C02:** tác giả chọn Dời/Cắt, Sao chép, Liên kết trích dẫn.
- **C03:** Volume có năng lực công cụ tương đương Story, nhưng do Story cha quản lý; có thể là ngoại truyện/truyện nhỏ/kết tuyến nhân vật.
- **C06:** Scene/dàn ý Timeline không bắt buộc gắn Doc/Chapter.
- **C08:** Đã đăng gắn Chapter/Version/Revision, không gắn vị trí; có thể đăng không tuần tự.
- **C09:** trạng thái chương/phát hành không do Hành trình viết sở hữu.
- **C10:** tắt tìm kiếm toàn kho không tắt tìm và lọc nội bộ.

Các mục còn mở trong file này chỉ là **chi tiết hoặc mở rộng chưa giải quyết** của những nguyên tắc trên, không phải đề nghị mở lại các quyết định đã xác nhận.

---

**Tài liệu liên kết:** `Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`. Cặp tài liệu *Đã chốt* + *Chưa xử lý* là hai danh sách bổ sung, dùng cùng hệ mã nhưng khác trạng thái.

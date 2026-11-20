# Lilikan · Danh mục vấn đề chưa xử lý và chờ quyết định

**Ngày tổng hợp:** 20/11/2026  
**Trạng thái:** Backlog đối chiếu — **không phải bản phê duyệt thiết kế hoặc danh sách công việc đã đưa vào sprint**.  
**Mục đích:** Gom các vấn đề còn mở sau phiên hiệu đính bốn tài liệu và sau khi chốt C03, C08, C09; tránh làm lại nội dung đã xác nhận hoặc biến phương án đề xuất thành quyết định.

## 0. Phạm vi và nguyên tắc đọc

Tổng hợp từ:

1. [19 · Quyết định đã chốt](Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) giữ căn cứ cho các quyết định nghiệp vụ.
2. Bản hợp nhất [09 · Mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md), [16 · Điều hướng](Lilikan-16-Ban-do-trang-va-dieu-huong.md), [17 · Lưu trữ](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) và [18 · Hồ sơ sáng tác](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md) ghi phần đã có thiết kế.
3. [Hướng xử lý tồn đọng](Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md) giữ các phương án và ca đề xuất.

**Không mở rộng thành cuộc kiểm toán toàn dự án.** Các phần ở cuối tài liệu gồm những khoảng trống còn nêu trong bốn nguồn trên; chúng không khẳng định mọi tài liệu 01–16 đã được kiểm tra hết. Không suy ra một lựa chọn đã được phê duyệt chỉ vì nó có tên bảng, gợi ý hoặc bài thử trong nguồn.

**Cách đọc trạng thái**

- **Đã có thiết kế** nghĩa là đã có hành vi, hợp đồng logic hoặc điểm vào để đối chiếu.
- **Chờ chốt, thiết kế chi tiết hoặc DDL** ghi phần còn cần quyết định hoặc biểu diễn trước khi triển khai.
- **Chờ đo hoặc nghiệm thu** cần bằng chứng trên bản chạy và tập thử tương ứng.

**Ưu tiên gợi ý** (không thay lộ trình phát hành): **Nền** = cần quyết định trước DDL/hợp đồng nền hoặc sửa code phụ thuộc; **Trước tích hợp** = trước khi nối các mô-đun tương ứng; **Sau nền** = có thể để đợt sau; **Đo** = chốt qua bản thử.

---

## 1. Trạng thái thiết kế và phần còn mở

| Mã | Nhóm | Vấn đề còn mở | Trạng thái | Mốc đề nghị |
|---|---|---|---|---|
| **C03-T** | Cấu hình | Thừa kế/ghi đè Library → Story → Volume; ngoại lệ Document/Chapter/Session | Đã có thiết kế logic · Chờ DDL/duyệt chi tiết | Nền |
| **C04** | Cấu hình | Bộ Preset/hồ sơ sáng tác, ánh xạ chức năng và cách đổi hồ sơ | Đã có mẫu đề xuất · Chờ kiểm với tác giả | Trước tích hợp |
| **C05** | Cấu hình | Policy OFF/RECORD/WARN/CONFIRM, độ phủ, bằng chứng và kiểm tra lại | Đã có hợp đồng đề xuất · Chờ thuật toán và ca thử | Nền hợp đồng; thuật toán sau |
| **C07** | Cấu trúc | Di chuyển hàng loạt chương/cảnh, giao dịch, lịch sử và undo nhóm | Đã có thiết kế giao dịch/lịch sử · Chờ triển khai | Nền hợp đồng nếu lưu lịch sử |
| **C08-MR** | Phát hành | Quản lý nhiều kênh/edition, bản sửa đã đăng, thứ tự mục lục công khai khi thực sự cần | Ghi thủ công đã có thiết kế · Mở rộng chờ quyết định | Sau nền |
| **C09-UX** | Tiến độ | Vị trí thao tác trạng thái chương và hành vi P09 khi Hành trình viết tắt | Đã có điểm vào và hành vi đọc · Chờ kiểm UI/đo | Trước tích hợp |
| **C01-D** | Cấu trúc | DDL/quan hệ tổ chức Doc dưới Story/Volume chưa là Chapter | Đã có vị trí Doc trong thiết kế và ERD · Chờ DDL | Nền |
| **C02-D** | Tái sử dụng | Mặc định giao diện Dời/Cắt–Sao chép–Trích dẫn, độ hạt và nguồn đổi | Đã có thiết kế ba lệnh · Chờ kiểm chi tiết | Trước tích hợp |
| **C06-D** | Timeline | Phân đoạn/cắt cảnh–dàn ý độc lập vào Doc/Chapter, neo qua nhiều chương | Đã có thiết kế phần cảnh và neo · Chờ triển khai | Trước tích hợp |
| **B01** | Mô-đun | Hợp đồng chung hồ sơ công cụ + chính sách kiểm tra | Đã có hợp đồng logic · Chờ tích hợp | Nền/Trước tích hợp |
| **B02** | Điều hướng | Lối cấu hình theo Truyện/Quyển, xem giới hạn và trạng thái rà | Đã có điểm vào · Chờ triển khai và kiểm UI | Sau hợp đồng C03/C05 |
| **B03** | Tài liệu | Trang/phạm vi cho tư liệu, bách khoa, ảnh độc lập, nháp phi chương | Đã có điểm vào và phạm vi · Chờ triển khai | Trước tích hợp |
| **B04** | Trải nghiệm | Luồng bật nâng cao trên kho có dữ liệu cũ và hàng đợi rà liên mô-đun | Đã có luồng rà đề xuất · Chờ kiểm tải và trải nghiệm | Sau C05 |
| **B05** | Sao lưu | Gói phục hồi **toàn bộ Thư viện** nhiều truyện và dữ liệu chung | Đã có thiết kế gói và lối vào · Giao sau nền | Nền hợp đồng gói; giao diện sau |
| **K01** | Hạ tầng | Biên giao dịch nguồn và chỉ mục FTS | Đã đồng bộ 09/17 · Chờ kiểm ngắt và thử lại | Trước triển khai FTS |
| **O01** | Phạm vi | Worldbuilding chỉ có dữ liệu chung: Story không Chapter hay collection cấp Library | Đã có phương án Truyện 0 Chương · Chờ kiểm tình huống | Trước mô hình Library/Volume cuối |
| **O02** | Gợi ý | Khi nào gợi ý bật công cụ; tần suất, từ chối, chống phiền | Đã có phương án · Chờ thử với tác giả | Sau nền |
| **O03** | Phát hành | Ranh giới phần phải thiết kế nền từ đầu với phần triển khai hậu V1 | Đã có mốc trong thiết kế · Chờ khóa phạm vi giao | Trước khóa sprint |
| **T01** | Hạ tầng | DDL/migration/retention/cứu đệm và tham số lưu/gói/chẩn đoán | Chờ đo/thiết kế chi tiết | Nền + Đo |
| **T02** | Chất lượng | Bộ thử Windows, ngưỡng hiệu năng, crash, sao lưu, truy vấn, độ phủ đo | Chờ nghiệm thu | Trước beta/phát hành |

> **Cập nhật quan trọng so với biên bản đầu:** C03 không còn là câu hỏi “Quyển có giống Truyện không?” — điều này **đã chốt**. C08 không còn là câu hỏi “Đã đăng có gắn với vị trí không?” — câu trả lời là **không**. C09 không còn là câu hỏi “Đã đăng thuộc Hành trình viết không?” — câu trả lời là **không**. Chỉ các nhánh hậu tố **-T / -MR / -UX** còn mở.

---

## 2. Cấu hình thích ứng và bộ kiểm tra

### C03-T — Thừa kế cấu hình đa cấp
**Trạng thái hiện tại** · Đã có thiết kế logic. Truyện giữ mặc định đã nhận, Quyển ghi đè theo từng khóa. Cần chốt khóa vật lý, migration, quyền và ca xuất/nhập giữa hai Truyện. [17 §4.1 và §7](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [ERD §2.2 · tạm hoãn](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md)

**Đã chốt, không thảo luận lại:** Quyển là đơn vị sáng tác có khả năng công cụ tương đương Truyện, nhưng do Truyện cha quản lý; có thể có nháp, Timeline, Wiki, Ý tưởng, tiến độ riêng; cấu hình nghiệp vụ dự án phải được sao lưu cùng dữ liệu.

**Cần chốt:**
1. Những loại cài đặt nào kế thừa từ Library sang Story rồi Volume: mức mô-đun, feature, chính sách kiểm tra, khả năng hiện/ẩn?
2. Volume có thể đổi **mức mô-đun** hay chỉ policy/hiển thị? Khi nguồn Wiki/Timeline chung bị tắt ở một quyển, được phép đọc dữ liệu chung theo điều kiện nào?
3. Document/Chapter có cho ngoại lệ cục bộ hay chỉ ghi lý do bỏ qua một quy tắc cụ thể? Session được tạm ẩn thông báo đến đâu?
4. Cách tính **giá trị hiệu lực**, thứ tự ưu tiên override, hiển thị nguồn thừa kế, xử lý lệch khi một cảnh liên kết nhiều quyển.
5. Dời Doc sang quyển khác: giữ override đã xác nhận hay tính lại theo nơi mới? Khi xuất riêng một quyển/truyện cần đóng gói những giá trị kế thừa nào?

**Phương án đang được đề nghị, chưa duyệt:** Library → Story → Volume, chỉ lưu giá trị khác cấp cha; ngoại lệ Document/Chapter hạn chế theo quy tắc có lý do; Session không thay chính sách bền. **Không áp dụng mặc định trước khi chốt.**

**Đầu ra cần có:** ma trận `loại cấu hình × cấp áp dụng`, thuật toán resolution/ưu tiên, hợp đồng lưu/nhập, ca kiểm chuyển nơi và hai quyển dùng cùng nguồn.

### C04 — Preset và hồ sơ sáng tác
**Trạng thái hiện tại** · Đã có ba mẫu đề xuất và luồng xem trước/hoàn tác. Cần kiểm ánh xạ và trải nghiệm đổi mẫu với tác giả. [18 §3 và §7](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md)

**Chưa chốt:** tên/số preset cuối cùng; mỗi preset thay đổi visibility, module level và policy nào; trải nghiệm khi tạo Truyện/Quyển; chuyển preset có ghi đè tùy chỉnh đã đặt không; có cho trộn nhóm tác giả và khôi phục cấu hình trước không.

Các tên **Viết tự do / Lập kế hoạch / Kết hợp** trong tài liệu hồ sơ là **đề xuất**, không tự coi là danh sách cuối. Preset không được xóa dữ liệu, đổi ID hoặc tự chuyển Doc thành Chapter.

**Đầu ra sau này:** bảng preset → feature/cấu hình mặc định, quy tắc chuyển và nghiệm thu.

### C05 — Policy, validation coverage và tác động
**Trạng thái hiện tại** · Đã có hợp đồng policy và độ phủ ở mức thiết kế. Cần chốt bộ kiểm theo mô-đun, ngưỡng và ca biết nguồn đã đổi. [17 §6.7](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

**Đã chốt:** kiểm tra nội dung tùy chọn tách khỏi bảo vệ dữ liệu bắt buộc (M04); không có dữ liệu ≠ không có lỗi; tắt tính năng không xóa kết quả/lịch sử.

**Chưa chốt:**
1. Rule registry, điều kiện nguồn, phạm vi chạy và cấp độ `OFF/RECORD/WARN/CONFIRM` theo loại quy tắc.
2. Ngưỡng cảnh báo/xác nhận dựa trên mức chắc chắn, số quan hệ, vùng ảnh hưởng và thao tác thực tế.
3. Các trạng thái coverage: chưa có nguồn, chưa quét, hợp lệ trong phạm vi, nghi ngờ, xung đột, ngoại lệ được tác giả chấp nhận; điều kiện kết quả trở nên lỗi thời.
4. Quét nền lần đầu trên kho lớn, tạm dừng/tiếp tục, retry, đồng bộ dấu nguồn; giới hạn không cản trở phiên viết.
5. Xung đột giữa policy cấp Story/Volume/ngoại lệ và cách hiển thị giải thích “vì sao bị cảnh báo”.

**Đầu ra:** RuleDefinition/RulePolicy/ValidationRun/Result hoặc mô hình tương đương **sau đối chiếu bảng hiện có**, luồng xử lý và ma trận ca thử. Tên bảng hiện chỉ là ví dụ, chưa là DDL.

---

## 3. Cấu trúc sáng tác, di chuyển, cảnh và trích dẫn

### C01-D — Nháp ở Story/Volume chưa phải Chapter
**Trạng thái hiện tại** · Đã có vị trí trực tiếp `doc_placements`, quan hệ cấu thành Chương và bất biến một vị trí chính theo nhánh. Cần kiểm DDL, kho cũ và giao dịch chuyển đổi. [17 §2.3](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [ERD §2 · tạm hoãn](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md)

Cần mô tả bảng quan hệ tổ chức Doc ở Story hoặc Volume không qua `chapter_docs`, thứ tự hiển thị, quyền sở hữu, trường hợp một Doc tham gia nhiều bộ sưu tập, chuyển từ nháp sang Chapter theo lệnh riêng và ranh giới chuyển chủ sở hữu với chỉ gắn/đặt chỗ. Tránh tự tạo chương khi đưa nháp vào truyện.

### C02-D — Quy tắc Dời/Cắt, Sao chép, Liên kết trích dẫn
**Trạng thái hiện tại** · Đã có hợp đồng Dời/Cắt, Sao chép và Liên kết trích dẫn. Còn kiểm trải nghiệm, thay đổi quyền, nguồn mất hoặc đổi và các ca mở lại revision ghim. [17 §2.3](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

Cần thiết kế: mặc định/điểm chọn thao tác trong kéo thả, menu, clipboard; một Doc/đoạn/cảnh có thể được trích ở độ hạt nào; lưu `source_revision` hay luôn trỏ đầu mới; khi nguồn sửa/xóa/dời/đổi quyền thì trích dẫn ra sao; cách hiển thị liên kết hỏng; lịch sử và undo cho từng kiểu. **Giữ nguyên ba ý nghĩa đã chốt:** dời giữ ID; bản sao độc lập có ID mới và nguồn gốc; liên kết không nhân bản nội dung.

### C06-D — Cảnh/dàn ý độc lập và phân bổ vào chương
**Trạng thái hiện tại** · Đã có thiết kế Scene độc lập, nhiều phần neo và giữ Scene ID khi tách văn bản. Còn kiểm phân bổ, mất neo, giao dịch và hoàn tác. [09 · Timeline](Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-05) · [17 §6.1](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

Cần chọn mô hình cảnh/`scene_parts` và neo để: tạo 20 cảnh khi 0 Chapter/Doc; một dàn ý dài được cắt thành nhiều chương; cảnh trải hai hay nhiều chương; nhiều cảnh chồng đoạn; đoạn dàn ý chưa phân bổ vẫn ở Timeline; chia/gộp Doc không làm mất cảnh; đổi thứ tự kể không đổi chronology. Xác định tác động của các thao tác đến mốc tiết lộ và căn cứ lịch sử.

### C07 — Di chuyển nhiều chương/cảnh trong một thao tác
**Trạng thái hiện tại** · Đã có thiết kế lệnh dời nhóm trong cùng Truyện và nhánh, lịch sử trước–sau, chống lặp và hoàn tác. Còn chốt DDL, triển khai và thử xung đột sau khi xem trước. Dời Chương qua Truyện thuộc đợt xử lý dự án. [17 §5.5](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

Cần chốt chọn nhóm rời rạc hay liên tiếp, có thể vượt Volume/Story hay không, giữ thứ tự nội bộ hay do người dùng chọn, giao dịch nguyên tử và rollback, một bước undo/redo, ảnh hưởng Arc/Scene/neo/đã đăng, log thay đổi cấu trúc hoặc snapshot theo mốc, khóa thao tác đồng thời và hiệu năng vùng ảnh hưởng. **Không tự chuyển sự kiện Timeline khi đổi vị trí Chapter.**

---

## 4. Tiến độ, phát hành và Hành trình viết

### C08-MR — Quản lý bản phát hành ngoài trạng thái Đã đăng
**Trạng thái:** Chỉ còn phần mở rộng · Chờ chốt nhu cầu.

**Đã chốt:** “Đã đăng” gắn với **Chapter + Version/Revision**, không với thứ tự/Chapter number; có thể Chương 8 đã đăng còn Chương 7 chưa; đảo mục lục nội bộ không sửa bản đăng; trạng thái không thuộc Hành trình viết.

**Còn mở:**
1. Có quản lý nhiều kênh (Royal Road, kênh khác), edition và ngôn ngữ riêng từ giai đoạn nào?
2. Phân biệt **đăng công khai**, **gửi độc giả đọc thử** và **chia sẻ cho biên tập viên** ra sao? Những tình huống này có thể cần bản ghi khác nhau, không mặc nhiên gộp vào “Đã đăng”.
3. Gỡ đăng, đăng lại, thay revision đã đăng, đổi tựa, đổi số hiển thị và một Chapter có các bản công bố khác nhau theo kênh.
4. Chỉ khi thực sự cần đối chiếu mục lục trên kênh công bố: có lưu vị trí từng lần đăng, log thay đổi hay snapshot ở mốc quan trọng? **Không dùng mục lục công khai làm nguồn chân lý cho nhãn Đã đăng.**
5. Tác giả tự ghi lần đăng hay có cơ chế tích hợp nền tảng trong tương lai?

**Đầu ra:** định nghĩa các loại publication/share record, luồng cập nhật công khai, ca thử một Chapter đăng nhiều kênh và v2 đã đăng/v3 chưa đăng. Không có quyết định bắt buộc xây lịch sử đầy đủ mục lục công khai trong V1.

### C09-UX — Hành trình viết khi tắt
**Trạng thái hiện tại** · Thiết kế để lõi dự án ghi tiến độ qua P02/P03/P04, P09 đọc và dẫn tới nguồn. Còn thử điểm vào khi theo dõi tắt và quy tắc đo trên bản chạy. [16 · Điều hướng](Lilikan-16-Ban-do-trang-va-dieu-huong.md)

**Đã chốt:** trạng thái Xong nháp/Đã biên tập/Sẵn sàng đăng/Đã đăng thuộc nghiệp vụ Chapter/Version; **Hành trình viết chỉ đọc để tổng hợp**, không sở hữu nhãn Đã đăng. Tắt Hành trình viết không xóa/khóa các trạng thái đó.

**Cần chốt:**
1. Khi tắt Hành trình viết, P09 ẩn hoàn toàn, mở đọc lịch sử, hay hiện một trang tối giản?
2. Chỗ thao tác tiến độ/chọn version/ghi lần đăng ở P02/P03/P04, không phụ thuộc P09; đường quay lại và quyền sửa.
3. Dừng những loại đo nào (thời lượng gõ, phiên, mục tiêu, thói quen)? Dữ liệu đã có được giữ/xóa/xuất riêng thế nào? Không tự dựng thời gian chưa từng đo.
4. Có cho dùng tính năng lịch đăng mà không bật thống kê cá nhân không? Tách tiến độ tác phẩm và theo dõi hành trình đến mức nào?

**Đầu ra:** bảng module OFF → tính năng còn dùng, sơ đồ điều hướng cập nhật, quy tắc dữ liệu cục bộ và bài thử bật/tắt.

---

## 5. Phần bổ sung B01–B05

| Mã | Việc sẽ bổ sung | Điều kiện cần trước | Tài liệu/đích bị ảnh hưởng |
|---|---|---|---|
| **B01** | Hợp đồng WorkProfile/FeatureDefinition/FeatureOverride và Policy/coverage dùng chung; loại bỏ trùng giữa registry và lõi | C03-T, C04, C05 | Thiết kế lưu trữ, 09, ERD/registry khi mở lại |
| **B02** | Lối vào cấu hình theo Truyện/Quyển, lý do chức năng tắt/thiếu nguồn, mức phủ rà và “Cần xử lý” | C03-T, C05 | 16 P02/P03/P10 và trang phụ |
| **B03** | Danh mục/trang phụ cho bản thảo phi chương, dàn ý, bách khoa, ghi chú nghiên cứu, ảnh/tài nguyên độc lập; phân biệt ảnh nhúng trong Doc với ảnh thuộc bộ sưu tập | C01-D, C02-D | 09 Thư viện/Soạn thảo, 16 P01–P04, lưu trữ |
| **B04** | Luồng bật Nâng cao khi đã có dữ liệu: giải thích ảnh hưởng, chọn quét cũ/quét dần/chỉ kiểm tra mới, không gắn nhãn hợp lệ giả, hàng đợi rà đa mô-đun | C05, C03-T | 09, 16, lưu trữ/trạng thái |
| **B05** | Hợp đồng gói **toàn Thư viện** gồm nhiều Truyện, các bản thảo độc lập, đối tượng Dùng chung, tham chiếu chéo và cấu hình nghiệp vụ; phân biệt gói toàn thư viện với gói từng truyện hiện có | C03-T, C01-D, hợp đồng sao lưu | Thiết kế lưu trữ §7; 16 P01/P10 |

16 đã mô tả điểm vào cấu hình và tư liệu. 17 đã có hợp đồng logic về cấu hình, rà nền và gói Toàn Thư viện. Nền Windows V1 tự sao lưu Truyện hoặc mục cấp Thư viện. Công cụ phục hồi Toàn Thư viện nhiều Truyện đi theo đợt sau và cần thử tải, khôi phục cùng mốc trên kho trống. [16 · Điểm vào](Lilikan-16-Ban-do-trang-va-dieu-huong.md) · [17 §4, §6 và §7](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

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

Kiểm mở/Viết tiếp, FTS tiếng Việt, tải tới 10.000–20.000 Doc/20 triệu từ, nhập/xuất theo mốc, khôi phục khi ngắt, lỗi ghi, tài nguyên ảnh, quyền sửa đa khung, độ phủ 05, retention và chi phí đo trên bản build Windows. Phải đo trước khi tuyên bố đạt các ngưỡng 2 giây mở nguội hoặc p95 200 ms tìm kiếm. Nguồn tham chiếu: thiết kế lưu trữ §8.2–8.3, §9–10; 09 §Hợp đồng hạ tầng.

---

## 7. Các khoảng mở khác đã xuất hiện trong tài liệu nguồn

Các mục dưới đây là **vấn đề chưa được quyết định đầy đủ**, không phải đề xuất thêm mô-đun mới.

### O01 — Dự án chỉ worldbuilding, không có chương
Thiết kế dùng Truyện có 0 Chương cho thế giới có quyền sở hữu riêng. Quyển có thể chứa cảnh dự kiến. Kho dùng cho nhiều Truyện có thể dùng phạm vi Dùng chung và tham chiếu theo quyền. Còn thử điểm khởi tạo và khả năng tra cứu khi chưa có bản văn. [17 §2.3](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [18 · Hồ sơ sáng tác](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md)

### O02 — Gợi ý bật chức năng theo tình huống
Hồ sơ §7 và §14 mới đề xuất gợi ý khi có nhiều nháp/quan hệ/có bản đã đăng. Cần chọn điều kiện kích hoạt, cách nhớ việc từ chối, mức không làm phiền, thu thập tín hiệu cục bộ và đánh giá với tác giả thật. Không tự đổi cấu hình khi chỉ thấy dữ liệu nhiều lên.

### O03 — Khóa phạm vi MVP và thời điểm ghép các đề xuất mới
Hồ sơ §11, §14 và lưu trữ §10 phân biệt nền V1 với mở rộng. Cần thống nhất các yêu cầu phải **thiết kế schema sẵn** nhưng có thể **chưa triển khai UI/logic**, đặc biệt Volume như đơn vị sáng tác, nháp trong Story, policy registry, publication revision và lịch sử cấu trúc. Các đề xuất P0/P1 của Hồ sơ không mặc nhiên thay kế hoạch 13–15.

---

## 8. Thứ tự xử lý để hạn chế nợ kỹ thuật

**Đợt A — Chốt hợp đồng nền trước khi đóng ERD/DDL:** `C01-D → C03-T → (phần tối thiểu C05) → C07 về log lịch sử tối thiểu → B05 phạm vi gói`. Nghiệm thu K01 khi FTS hoạt động. Các mục này tác động tới ID, quyền ghi, đối tượng/quan hệ, sao lưu hoặc khả năng kiểm tra lại.

**Đợt B — Chốt chức năng và điểm vào trước khi nối các mô-đun:** `C02-D, C06-D, C09-UX, B03, B02, B04` theo các phụ thuộc tương ứng; hoàn thiện luồng thao tác mà không tạo logic riêng cho mỗi trang.

**Đợt C — Quyết định khi có bản chạy và nhu cầu xác thực:** `C04`, phần phân tích sâu của `C05`, `C08-MR`, `O01–O03`, các tham số `T01–T02`. Mốc thực tế cần ghép lại kế hoạch phát triển 13–15, không coi thứ tự trong bảng này là lịch phát hành đã duyệt.

### Mẫu thông tin cho mỗi lần chốt sau

Khi giải quyết một mục, ghi tối thiểu: **mã vấn đề · câu hỏi · phương án chọn · phạm vi ảnh hưởng · chủ sở hữu dữ liệu/lệnh · ca biên · bài thử · tài liệu cần đồng bộ · trạng thái**. Nếu chỉ chốt nguyên tắc, giữ các hạng mục triển khai dưới cùng mã với hậu tố rõ ràng thay vì đóng toàn bộ vấn đề.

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

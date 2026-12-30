# Lilikan · Tổng hợp các quyết định đã xử lý và chốt

**Ngày chốt:** 20/11/2026  
**Trạng thái:** Biên bản quyết định hợp nhất — chỉ ghi các nội dung đã được xác nhận trong các cuộc trao đổi và các xung đột đã được hiệu đính.  
**Phạm vi đối chiếu:**

- `Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`
- `Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md`
- `Lilikan-09-Dac-ta-8-mo-dun.md`
- `Lilikan-16-Ban-do-trang-va-dieu-huong.md`
- Biên bản hiệu đính ngày 20/11/2026 và các xác nhận tiếp theo về Quyển, Chapter/Version và Hành trình viết.

> **Nguyên tắc đọc:** “Đã chốt” là quyết định nghiệp vụ/kiến trúc ở phạm vi được nêu. Nó không có nghĩa schema chi tiết, UI, thuật toán tối ưu, ưu tiên triển khai hay mọi trường hợp biên đã được nghiệm thu. Những phần chưa chốt được chỉ rõ tại cuối tài liệu, **không tự nâng thành quyết định**.

---

Biên bản lưu quyết định tại thời điểm chốt ngày 20/11. Trạng thái thiết kế sau khi hợp nhất được theo dõi ở [danh sách vấn đề còn mở](Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md). Bốn bản 09, 16, 17 và 18 là nơi tra hành vi và cách biểu diễn mới nhất theo từng phạm vi.

## I. Danh mục nhanh

| Mã | Quyết định đã chốt | Trạng thái |
|---|---|---|
| M01 | Tách cấu hình nghiệp vụ đi theo dự án khỏi cấu hình hiển thị theo máy | Đã hiệu đính |
| M02 | Giữ neo cảnh theo ánh xạ thay đổi và ID đoạn; không gỡ neo máy móc | Đã hiệu đính |
| M03 | Mốc tiết lộ ưu tiên đoạn/phần cảnh chính xác, cuối cảnh là dự phòng | Đã hiệu đính |
| M04 | Policy tùy chọn không thể tắt bảo vệ an toàn dữ liệu và thay đổi bản công bố thực tế | Đã hiệu đính |
| C01 | Document thuộc Truyện hoặc Quyển nhưng chưa phải Chapter là đối tượng hợp lệ | Đã chốt |
| C02 | Người dùng được chọn Dời/Cắt, Sao chép hoặc Liên kết trích dẫn | Đã chốt |
| C03 | Quyển có năng lực công cụ tương đương Truyện, nhưng do Truyện cha quản lý | **Mới chốt** |
| C06 | Timeline có cảnh/dàn ý độc lập, không cần Chapter hoặc Doc | Đã chốt |
| C08 | Nhãn “Đã đăng” đi theo Chapter/Version, không đi theo vị trí kể | **Mới chốt** |
| C09 | Trạng thái tiến độ/phát hành của chương không thuộc Hành trình viết | **Mới chốt nguyên tắc sở hữu** |
| C10 | Tắt Tìm kiếm toàn kho không tắt tìm kiếm/chức năng lọc nội bộ | Đã chốt |

---

## II. Bốn mâu thuẫn đã xử lý (M01–M04)

### M01 — Cấu hình dự án và cấu hình cục bộ là hai loại dữ liệu

**Quy tắc chốt:**

1. Những quyết định nghiệp vụ cần mang theo tác phẩm — ví dụ chính sách kiểm tra của truyện, cấu hình nghiệp vụ theo phạm vi và ngoại lệ đã được xác nhận — phải được bảo toàn khi sao lưu, xuất và nhập dự án.
2. Những sở thích hiển thị/vận hành mang tính cá nhân của máy — ví dụ vị trí thanh công cụ, kích thước khung, bố cục, vị trí cửa sổ — có thể giữ cục bộ và không bắt buộc áp sang thiết bị khác.
3. Một gói dự án không được làm mất hoặc âm thầm đổi ý nghĩa những quy tắc nghiệp vụ đã đi cùng dữ liệu.
4. **Chưa chốt** schema, luật ưu tiên ghi đè và danh sách chính xác mọi thiết lập ở từng cấp.

**Hệ quả:** Không dùng một trường `enabled` duy nhất để thay cho toàn bộ các chiều *hiển thị*, *kích hoạt tính năng*, *chính sách kiểm tra* và *an toàn dữ liệu*.

### M02 — Neo văn bản/cảnh được giữ khi còn ánh xạ được

**Quy tắc chốt:**

1. Khi người viết chỉnh sửa văn bản đã gắn cảnh, ưu tiên cập nhật neo bằng ánh xạ thay đổi của editor và ID đoạn ổn định.
2. Có thể dùng dấu nội dung và các câu/biên lân cận để đối chiếu khi ánh xạ trực tiếp chưa đủ chắc chắn.
3. Không tự động gỡ neo chỉ vì đoạn chứa cảnh vừa được sửa.
4. Nếu không còn đích xác định, hoặc có nhiều vị trí hợp lý, giữ căn cứ lịch sử và tạo trạng thái **Cần gắn lại**; không tự xác nhận vị trí phỏng đoán.

**Hệ quả:** Việc sửa câu chữ bình thường không được tạo hàng loạt cảnh báo neo hỏng khi quan hệ vẫn xác định được.

### M03 — Mốc tiết lộ có thể nằm giữa cảnh

**Quy tắc chốt (theo thứ tự ưu tiên):**

1. Neo tiết lộ ở đoạn hoặc vùng văn bản cụ thể đã xác nhận.
2. Neo tại phần cảnh có vị trí chính xác đã xác nhận.
3. Biên kết thúc cảnh, **chỉ khi** nguồn chỉ xác định ở cấp cảnh và biết được biên kết thúc thực tế.
4. Nếu không xác định được mốc đáng tin cậy, trả trạng thái thiếu/không chắc chắn; không tự coi toàn cảnh đã tiết lộ ngay từ đầu hoặc mặc định cuối cảnh trong mọi tình huống.

**Hệ quả:** Một cảnh trải hai chương có thể tiết lộ sự thật ở giữa cảnh, độc lập với thời gian xảy ra của sự kiện trong thế giới truyện.

### M04 — Kiểm tra nghiệp vụ bắt buộc tách khỏi policy sáng tác tùy chọn

**Quy tắc chốt:**

- `OFF / RECORD / WARN / CONFIRM` là các mức dự kiến dành cho **quy tắc kiểm tra nội dung sáng tác tùy chọn**. Cách cấu hình chi tiết các mức còn được thiết kế sau.
- Không thể dùng `OFF` để vô hiệu hóa ghi bền, toàn vẹn tham chiếu, quyền sửa, phục hồi giao dịch hoặc xác nhận bắt buộc khi thao tác **thực sự sửa/thay thế dữ liệu đã công bố**.
- Đổi thứ tự kể **nội bộ** không tự sửa nội dung hay vị trí trên nền tảng công bố, nên không được đồng nhất thao tác này với việc thay đổi một bản công bố thực tế.
- Không tự động sửa hàng loạt sự kiện, mốc thế giới hoặc dữ kiện Wiki chỉ vì Chapter đổi vị trí kể.

---

## III. Các quyết định về đơn vị sáng tác và tổ chức

### C01 — Document có thể thuộc Truyện/Quyển mà chưa là Chapter

**Quy tắc chốt:** Một bản thảo có thể thuộc trực tiếp Truyện hoặc Quyển mà chưa được tổ chức thành chương. Đây là một dạng tài liệu hợp lệ, không phải lỗi cấu trúc và cũng không phải “chương chưa hoàn thành” theo mặc định.

Cần phân biệt tối thiểu:

| Loại | Thuộc đâu | Có bắt buộc Chapter? |
|---|---|---|
| Bản thảo độc lập | Thư viện, chưa thuộc truyện | Không |
| Bản thảo thuộc truyện | Story | Không |
| Bản thảo thuộc quyển | Volume thuộc Story | Không |
| Chương ngoài quyển | Story | **Có Chapter ID**, không cần Volume |
| Chương trong quyển | Volume thuộc Story | **Có Chapter ID** |

**Ca điển hình:** Truyện A có 40 bản nháp và Truyện B có 30 bản nháp. Các danh sách phải tách đúng dự án; không buộc 70 bản nháp chuyển thành 70 chương. Sau này tác giả mới chọn tạo Chapter, chia/gộp hoặc gắn tài liệu vào chương.

### C02 — Ba thao tác tổ chức/tái sử dụng do tác giả chọn

| Lệnh | Ý nghĩa đã chốt | ID và nội dung nguồn |
|---|---|---|
| **Dời/Cắt** | Chuyển đối tượng đến phạm vi/nơi tổ chức mới | Giữ ID, nội dung, lịch sử; đánh giá liên kết bị ảnh hưởng |
| **Sao chép** | Tạo bản độc lập để phát triển riêng | Bản mới có ID mới và dấu nguồn; bản cũ giữ nguyên |
| **Liên kết trích dẫn** | Tạo tham chiếu tới nguồn hoặc đoạn nguồn | Không dời và không nhân bản nội dung nguồn |

**Quy tắc chung:** Không suy ra loại thao tác chỉ từ việc thả tài liệu vào một vùng tổ chức. Khi cần tạo chương, phải có lựa chọn hoặc lệnh tạo Chapter riêng. Quy tắc chi tiết về vùng trích dẫn, bản nguồn đổi và thao tác mặc định chưa chốt.

### C03 — Quyển tương đương Truyện về năng lực công cụ, nhưng nằm dưới Truyện

**Quyết định mới được xác nhận:**

1. **Volume là một đơn vị sáng tác đầy đủ về mặt chức năng**: có thể tổ chức bản thảo, chương, cảnh/dàn ý, Wiki, Timeline, Ý tưởng, tiến độ và các công cụ tương ứng khi khả dụng.
2. **Volume không phải Story độc lập về mặt quản lý**: Story cha sở hữu quan hệ tổ chức các quyển và là điểm tập hợp nội dung/căn cứ dùng chung.
3. Một quyển có thể là phần chính, ngoại truyện, truyện ngắn nằm trong truyện dài, hoặc phần riêng hoàn tất kết cục/tuyến phát triển của nhân vật khi câu chuyện chính vẫn chưa kết thúc.
4. Quyển không bắt buộc phải có Chapter ngay lúc tạo. Nó có thể bắt đầu bằng nháp, cảnh/dàn ý hay Timeline.
5. Kết thúc một quyển hoặc một tuyến nhân vật **không tự động kết thúc Story cha**; các quyển có thể có tiến độ nội dung/phát hành khác nhau.
6. Dữ kiện dùng chung (chẳng hạn nhân vật hay sự kiện đi xuyên các quyển) không bị nhân bản chỉ vì mỗi Volume có lối làm việc riêng.

**Hệ quả thiết kế đã rút ra:** Thư viện/Truyện/Quyển cần lối vào công cụ theo đúng ngữ cảnh; Volume có thể có lựa chọn công cụ hoặc quy tắc riêng. **Chưa chốt** chi tiết cơ chế thừa kế và ghi đè `Library → Story → Volume`, danh sách tính năng được ghi đè, hay việc cho Document/Chapter có ngoại lệ riêng.

**Ví dụ:** Một Story gồm Quyển 1 (truyện chính, đã hoàn tất), Quyển 2 (đang viết), một Quyển ngoại truyện độc lập và một Quyển kết thúc tuyến nhân vật A. Cả bốn thuộc cùng Story; chúng không bắt buộc cùng trạng thái hoàn thành hay cùng nhóm công cụ đang hiển thị.

---

## IV. Quyết định về Timeline và Tìm kiếm

### C06 — Cảnh/dàn ý Timeline không phụ thuộc vào Chương

**Quy tắc chốt:**

- Tác giả có thể tạo cảnh hoặc một chuỗi dàn ý lớn trên Timeline khi chưa tạo Chapter và thậm chí chưa có Doc văn bản tương ứng.
- Có thể nhìn Timeline/dàn ý khi viết; đến điểm cắt phù hợp, tác giả chủ động chia hoặc phân bổ phần nội dung đã viết vào Chapter.
- Phần dàn ý còn lại giữ nguyên để tiếp tục cho các chương sau; không ép mỗi cảnh tương ứng một chương.
- Cảnh có ID riêng; việc gắn vào một hoặc nhiều Chapter/Doc về sau không tự biến cảnh thành sự kiện chronology, cũng không tự đổi thời gian trong thế giới truyện.

**Lưu ý:** UI cắt chương, di chuyển nhóm chương/cảnh, giao dịch và undo nâng cao sẽ được thiết kế riêng; ở đây mới chốt năng lực và quan hệ độc lập.

### C10 — Tìm kiếm toàn kho và tìm kiếm bên trong công cụ là hai lớp

**Quy tắc chốt:** Khi mô-đun Tìm kiếm toàn kho ở mức Tắt, các chức năng tìm–thay trong Document và tìm/lọc danh sách của Ý tưởng, Wiki, Timeline vẫn có thể hoạt động theo phạm vi và khả năng của chính mô-đun sở hữu.

**Hệ quả:** Không đặt các thao tác tra cứu nội bộ bắt buộc phụ thuộc vào việc bật FTS toàn kho. Các cách triển khai bộ lọc/chỉ mục nội bộ vẫn là quyết định kỹ thuật ở phiên sau.

---

## V. Quyết định về tiến độ và phát hành

### C08 — “Đã đăng” đi theo Chapter/Version, không đi theo vị trí

**Quyết định mới được xác nhận:**

1. Nhãn **Đã đăng** được gắn với **Chapter và phiên bản cụ thể** của chương đó (và mốc nội dung tương ứng khi cần truy nguyên), **không gắn với số thứ tự hiện tại**.
2. Chapter 8 có thể đã đăng để tìm độc giả đọc thử, trong khi Chapter 7 chưa đăng. Không bắt buộc đăng tuần tự.
3. Khi đổi vị trí kể hoặc chuyển Chapter sang quyển khác, việc đó **không làm mất, chuyển sang chương khác hoặc tự sửa nhãn Đã đăng** của Chapter/Version.
4. Một Chapter có thể có phiên bản đã đăng và phiên bản khác đang biên tập. Phần tổng quan Chapter có thể biểu diễn “có phiên bản đã đăng”, trong khi chi tiết chỉ rõ phiên bản nào.
5. Việc tác giả đổi vị trí trong mục lục Lilikan **không có nghĩa** vị trí hoặc nội dung trên nền tảng đăng bên ngoài đã được sửa.

**Ví dụ:**

| Chapter ID (tượng trưng) | Tên hiển thị | Version | Tình trạng |
|---|---|---|---|
| `chap-a` | Chương 7 | v1 | Chưa đăng |
| `chap-b` | Chương 8 | v2 | Đã đăng |
| `chap-b` | Chương 8 | v3 | Đang sửa, không mặc nhiên là bản đã đăng |

Đưa `chap-b` lên trước `chap-a` chỉ đổi vị trí kể nội bộ. Bản đã đăng của `chap-b` vẫn là v2.

**Ranh giới:** Nhật ký lịch sử mục lục **công khai theo từng nền tảng**, gỡ/đăng lại, nhiều edition và quy tắc ghi một lần chia sẻ với beta reader vẫn là chủ đề thiết kế bổ sung; **không phải điều kiện để biết một Chapter/Version đã đăng hay chưa**.

### C09 — Trạng thái chương là dữ liệu nội dung, không phải Hành trình viết

**Quyết định mới được xác nhận:**

- **Xong nháp**, **Đã biên tập**, **Sẵn sàng đăng**, **Đã đăng** và bản ghi/phiên bản phát hành tương ứng thuộc tiến độ hoặc dữ liệu nghiệp vụ của **Chapter/Version**.
- **Hành trình viết** là nơi theo dõi phiên làm việc, thời gian, thói quen, lượng viết theo thời gian, mục tiêu và cột mốc cá nhân; nó có thể **đọc** trạng thái chương để tổng hợp, nhưng không **sở hữu** trạng thái Đã đăng.
- Không được đồng nhất việc tắt theo dõi hành trình cá nhân với việc xóa hay vô hiệu hóa dữ liệu trạng thái nghiệp vụ của Chapter/Version.
- Việc hiển thị hay chỉnh sửa trạng thái Chapter/Version phải có lối thuộc phạm vi tác phẩm/chương, không phụ thuộc duy nhất vào màn hình Hành trình viết.

**Lưu ý:** Cách cụ thể P09 ẩn/hiện khi tắt, phần đo nào dừng, những lối thao tác sẽ đặt tại P02/P03/P04 và cách tính lại số liệu khi bật Hành trình viết là thiết kế UI/triển khai sẽ hoàn thiện sau; không được xem là đã chốt chi tiết ở đây.

---

## VI. Những điểm chung đã giữ nhất quán

Các quyết định trên tiếp tục giữ những bất biến đã có trong bộ đặc tả:

1. ID đối tượng ổn định, số chương và vị trí không làm ID.
2. Nội dung, quan hệ và lịch sử không bị xóa chỉ vì tắt mô-đun hoặc ẩn công cụ.
3. Thời gian **xảy ra**, thứ tự **được kể** và mức **được biết/tiết lộ** là các ngữ cảnh riêng.
4. Việc sắp xếp Chapter trong mục lục không tự thay đổi Event chronology hay nội dung bản đã đăng.
5. Một gói phục hồi phải giữ các dữ liệu nghiệp vụ nằm trong phạm vi đã công bố, kể cả dữ liệu của tính năng đang tắt.
6. Các mô-đun tùy chọn không được làm mất khả năng viết, lưu và phục hồi nháp cơ bản.

---

## VII. Bài thử tối thiểu rút ra từ các quyết định đã chốt

| Mã thử | Đầu vào / thao tác | Kết quả cần có |
|---|---|---|
| AC-01 | Story A có 40 Doc chưa là Chapter; Story B có 30 Doc | Hai danh sách không lẫn; không tự sinh Chapter |
| AC-02 | Dời Doc từ Thư viện vào Volume | Giữ Doc ID và lịch sử, chưa cần tạo Chapter |
| AC-03 | Sao chép Doc vào Story khác | ID bản mới khác, lưu dấu nguồn; bản gốc không đổi |
| AC-04 | Tạo liên kết trích dẫn tới Doc/đoạn | Nguồn không bị di chuyển hoặc nhân bản |
| AC-05 | Volume ngoại truyện chỉ có dàn ý và cảnh, không Chapter | Volume hoạt động được trong Story cha |
| AC-06 | Timeline có 20 cảnh, 0 Chapter; người dùng tạo 3 Chapter và gắn một số cảnh | Những cảnh còn lại giữ nguyên, không tự phân bổ |
| AC-07 | Sửa chữ ở cảnh đã neo mà mapping vẫn chính xác | Neo giữ nguyên tính hợp lệ, không báo Cần gắn lại sai |
| AC-08 | Bí mật được tiết lộ giữa cảnh trải qua 2 Chapter | Mốc tiết lộ xác định theo neo đoạn/phần cảnh có căn cứ |
| AC-09 | Policy nội dung OFF, thực hiện lệnh sửa trực tiếp bản đã công bố | Các biện pháp an toàn/xác nhận bắt buộc vẫn áp dụng |
| AC-10 | Chapter 8/v2 Đã đăng; Chapter 7 chưa đăng; đảo vị trí hai Chapter | Cờ phát hành của Chapter 8/v2 không đổi; Chapter 7 vẫn chưa đăng |
| AC-11 | Chapter 8/v2 đã đăng, tạo/sửa v3 | v3 không tự nhận nhãn đã đăng của v2 |
| AC-12 | Tắt Hành trình viết | Trạng thái Xong nháp/Đã biên tập/Đã đăng đã lưu của Chapter/Version vẫn còn và truy được |
| AC-13 | Tắt Tìm kiếm toàn kho | Tìm–thay trong Doc và lọc nội bộ Wiki/Ý tưởng vẫn hoạt động |
| AC-14 | Sao lưu/nhập sang máy có bố cục UI khác | Bảo toàn cấu hình nghiệp vụ trong gói; không ép sao chép bố cục máy nguồn |

**Chú ý:** Các ca thử này là tiêu chí nghiệp vụ rút từ quyết định; chưa thay thế bộ test hiệu năng, crash/recovery hoặc nghiệm thu schema chi tiết.

---

## VIII. Những phần không được xem là đã chốt trong tài liệu này

Để tránh “sẹo” khi chuyển giữa các phiên thiết kế, các chủ đề sau **không được suy ra từ những quyết định vừa nêu**:

| Mã / nhóm | Trạng thái hiện tại |
|---|---|
| **C03 phần kỹ thuật** | Chưa chốt chính sách thừa kế/override cụ thể theo Library → Story → Volume → Document/Chapter/Session, thứ tự ưu tiên và cách xử lý xung đột |
| **C04** | Xác nhận sẽ có preset/hồ sơ sử dụng, **chưa chốt** danh sách preset cuối, ánh xạ và quy trình chuyển preset |
| **C05** | Xác nhận hướng có policy/độ phủ kiểm tra, **chưa chốt** schema, ngưỡng, cách quét, thuật toán và mức chi tiết |
| **C07** | Di chuyển nhiều chương, giao dịch nguyên tử, lịch sử cấu trúc và undo nhóm sẽ bổ sung trong phiên sau |
| **C08 phần mở rộng** | Lịch sử thứ tự mục lục *đã công bố* trên từng nền tảng, edition, gỡ/đăng lại và snapshot mục lục chưa được duyệt |
| **C09 phần UI** | Quy tắc ẩn/hiện P09 và các công cụ tiến độ, chính sách thu thập/khôi phục số liệu cá nhân khi tắt Hành trình viết chưa chốt chi tiết |
| **B01–B05** | Năm nhóm bổ sung đặc tả/điều hướng/sao lưu tiếp tục để phiên sau |
| **K01** | Biên bản ban đầu ghi cảnh báo về giao dịch chỉ mục. 09 và 17 đã cập nhật ranh giới giữa giao dịch nghiệp vụ và kho FTS. Còn nghiệm thu ngắt và thử lại. [Theo dõi K01](Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md#k01--giao-dịch-sqlite-và-chỉ-mục-fts) |

---

## IX. Vị trí phản ánh quyết định vào tài liệu

| Tài liệu | Các mục đã hoặc cần phản ánh |
|---|---|
| **Hồ sơ sáng tác và cấu hình theo giai đoạn** | M01–M04; C01/C02/C06/C10; bổ sung C03 về quyển, C08 về trạng thái Chapter/Version, C09 về ranh giới Hành trình viết |
| **Thiết kế hợp nhất lưu trữ và sao lưu** | M01; M02/M03 giữ theo §6.1; M04; C01/C02/C06; sau này chốt lưu cấu hình Volume, tiến độ/phát hành theo Chapter/Version |
| **09 · Đặc tả mô-đun** | Thư viện: C01/C02/C03; Timeline: M02/C06; Wiki: M03; Hành trình viết và tiến độ: C08/C09; tìm nội bộ: C10 |
| **16 · Bản đồ trang và điều hướng** | P02/P03: nháp trong truyện/quyển, Volume như đơn vị sáng tác có công cụ; P07: Timeline độc lập; P04/P05/P06: tìm nội bộ; lối tra/đổi trạng thái Chapter/Version không phụ thuộc P09 |

Bộ hiệu đính ban đầu phản ánh M01–M04, C01, C02, C06 và C10. Bốn bản hợp nhất tiếp theo đã đưa C03, C08 và C09 vào đặc tả, hướng dẫn điều hướng, lưu trữ và hồ sơ sáng tác. Phạm vi kỹ thuật chi tiết và trạng thái còn mở tra ở [backlog](Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md).

---

**Kết luận chốt:** Quyển là đơn vị sáng tác đủ năng lực nhưng nằm dưới Truyện; bản thảo có thể thuộc Truyện/Quyển mà chưa thành Chương; tác giả chọn Dời/Cắt, Sao chép hoặc Trích dẫn; Timeline không phụ thuộc việc có chương; trạng thái Đã đăng theo Chapter/Version, không theo vị trí hay Hành trình viết. Bốn xung đột M01–M04 đã có hướng xử lý nhất quán. Các cơ chế cấu hình và phát hành chuyên sâu được để mở rõ ràng, không tự chốt thay tác giả.

## X. Thiết kế và quyết định ngày 23–24/11/2026

### Đã ghi ngày 23/11

| Chủ đề | Quyết định thiết kế | Nguồn |
|---|---|---|
| Khung chung | Bốn mục điều hướng. Trợ giúp ở Cài đặt. Có ô Sao lưu trên thanh trạng thái và lối tới Kho và sao lưu. | [A1.1–A1.2](../phat-trien/Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md) |
| Thư viện | Kệ mặc định. Mở gần nhất là cách xếp theo phạm vi cập nhật ngày 24/11. Wiki lọc nguồn Riêng / Dùng chung, Timeline dùng chung ở Độc lập. | [A1.2 · 12–16, 31](../phat-trien/Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md#21--đã-làm-sạch-ở-bước-này) |
| Soạn thảo | Bốn chế độ viết, thanh nổi theo vùng chọn, một quyền sửa. Bố cục nhiều khung là Nâng cao của Soạn thảo. | [P04](../phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md#24-p04--soạn-thảo) |
| Hồ sơ Wiki và mệnh đề | Hồ sơ đầy đủ ở P06, dạng tham chiếu trong Studio. Mệnh đề có ID riêng ở Wiki Nâng cao. | [P06](../phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md#32-p06--chi-tiết-wiki) · [A1.2 · 38–50](../phat-trien/Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md#21--đã-làm-sạch-ở-bước-này) |
| Timeline | Kiểu trình bày và trục thời gian là hai lựa chọn riêng. Điều kiện xem theo mức và bước giao. | [P07](../phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md#33-p07--timeline) |

Phạm vi giao theo 13–15. Các chi tiết lưu trữ, quyền, đánh số, bộ công cụ và tuyến còn mở theo [danh sách việc 23/11](../phat-trien/Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md).

<a id="quyet-dinh-2026-11-24"></a>

### Đã chốt ngày 24/11

| Chủ đề | Quyết định |
|---|---|
| Quyển và Chương ngoài Quyển · A1.2 #61, BS-05 | **Thêm Quyển** luôn tạo Quyển trống và giữ vị trí Chương đang có. **Gom Chương vào Quyển…** là lệnh riêng cho Chương ngoài Quyển. Chọn từng Chương và Quyển đích hoặc Quyển mới. Ngoại truyện mặc định bỏ chọn. Danh sách chỉ gồm Chương. Xem trước ảnh hưởng, đánh số lại theo chính sách và hoàn tác cả lượt. |
| Gộp tuyến Dạng 2 · BS-19 | So toàn bộ hồ sơ và mệnh đề ở hai đầu nối. Yếu tố được xác nhận đã biến mất và hết hiệu lực tại đầu nối được tính là khớp. Thiếu căn cứ cần rà riêng. Tác giả sửa hoặc cho qua từng khác biệt khi nó phù hợp với phần truyện chung. Giữ lịch sử riêng từng tuyến, mốc đối chiếu và căn cứ cho qua. Nếu nội dung chung về sau dùng dữ kiện đã cho qua, báo lại để tác giả rà. |
| Thành phần văn bản · A1.2 #63 | Tỷ lệ và độ phủ từ nhãn đã gán thuộc Kiểm tra Cơ bản. Gợi ý vai trò tự động thuộc Nâng cao. |
| Nhãn Chương · A1.2 #62, V-24 | Sáu nhãn theo hai trục: **Dự kiến / Đang viết** và **Xong nháp / Đã biên tập / Sẵn sàng đăng / Đã đăng**. Truyện chọn nhãn bật, mặc định ba nhãn. Khi nhãn gốc tắt, dùng nhãn bật gần nhất phía trước trong cùng trục nếu có. Bộ lọc chỉ liệt kê nhãn đang dùng. Dữ kiện nghiệp vụ giữ nguyên. Bộ lọc loại mục dùng **Bản thảo**. |
| Mở gần nhất · A1.2 #64 | Cách xếp ở danh sách bản thảo, tính lần mở thành công trong khung chính. Khi có nhiều khung, mở lại bản thảo khôi phục bố cục và các khung phụ hợp lệ đi cùng Doc đó trên máy. **Viết tiếp** và lịch sử đọc của từng khung có hợp đồng riêng. |
| Duyệt nhanh · V-23 | Có cho Chương, Wiki và Ý tưởng. Wiki mở từ danh sách ngoài Studio duyệt ở P06. Ý tưởng duyệt theo danh sách nguồn trong Studio khi hỗ trợ. Chấm Giữ, Để sau, Lưu trữ cho ý làm ngay trên danh sách ý bằng G, S, A (chốt 30/12, thay màn từng thẻ; 09 IDEA-08). |

Ba nhãn mặc định cụ thể, cách hiện khi thiếu nhãn bật phía trước, phạm vi sắp xếp Mở gần nhất ở danh sách Chương, đánh số mặc định, phạm vi Tuyến và gộp nhánh giả định vẫn cần xác nhận. Danh mục Ảnh theo D-12. Đánh số, Tuyến, gộp nhánh giả định và danh mục Ảnh đã chốt ngày 02/12 ([mục XII](#quyet-dinh-2026-12-02)). Phạm vi giao đọc theo 13–15. [Tổng hợp 21–24/11](../phat-trien/Lilikan-Tong-hop-thao-luan-va-quyet-dinh-2026-11-21-24.md) · [Danh sách việc](../phat-trien/Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md).

<a id="quyet-dinh-2026-11-30"></a>

## XI. Thiết kế và quyết định ngày 26–30/11/2026

| Chủ đề | Quyết định | Nguồn |
|---|---|---|
| Mệnh đề trong cột công cụ · 26/11 | Mục Wiki ở cột công cụ Soạn thảo trùng Tài liệu nên bỏ; mục **Mệnh đề** thay vào, liệt kê mệnh đề đang mở và có nút thêm. Thêm mệnh đề: chọn cảnh bắt đầu (cả Chương nếu chưa chia cảnh), mỗi cảnh một lượt, câu hỏi, đáp án cuối (được nhiều), người tham gia | A8 · [đặc tả 30/11 §6](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#quyet-dinh) |
| Lịch hư cấu · 26/11 | Có lịch hư cấu. Cảnh có đầu và cuối; cuối trống lấy đầu cảnh sau; cảnh sau cũng chưa có thì để trống và vào Việc cần làm. Lịch dựng từ sáu khối; Cơ bản và Nâng cao sửa cùng một mô hình | A16 · [09 TL-10, TL-11](Lilikan-09-Dac-ta-8-mo-dun.md#lich-hu-cau) |
| Timeline theo thời gian thế giới · 26/11 | Trục là thời gian trong thế giới, số trên chấm là thứ tự kể. Một khoảng được kể lại thì hiện ở dòng riêng phía trên | A16 |
| Thời gian đặc biệt | Thời gian chạy khác thuộc khu vực, đơn vị đếm khác thuộc lịch, trùng sinh là mạch kể mới | A17 · 09 TL-12 |
| Quan hệ Wiki × Wiki · 27–30/11 | 16 họ trong ba tầng; lưu nền móng, tính phần suy ra kèm lý do; họ lai thì khai báo thắng. Thái độ là hai nửa cạnh. Cấp bậc chỉ so trong cùng hệ, cấp tổ chức là hệ riêng. Mạng có xem tổng thể và xem theo nhân vật (P0, P1, P2). Kỹ năng nhiều cây mang màu cây đang xem. Cơ bản không có góc nhìn, không có P2, chỉ quan hệ trực tiếp với hồ sơ đang chọn | A18 · [09 WIKI-11–14](Lilikan-09-Dac-ta-8-mo-dun.md#quan-he-wiki) |
| Bản đồ · 28/11 | Lilikan đọc dữ liệu để sinh bản đồ: tác giả ghi vùng giáp vùng theo hướng nào, vùng trung tâm, địa hình ngăn cách; ứng dụng suy phần còn lại. Thiết kế sau | V-28 |
| Ảnh và tài sản bản đồ · 29/11 | Mục Ảnh làm kho ảnh tài sản bản đồ, người dùng tự thêm; ảnh lưu trên máy; gói tài sản không chia sẻ giữa người dùng; trang web Lilikan về sau có thể có gói mới | V-29 · D-12 |
| Tạo hồ sơ Wiki · 30/11 | Trang soạn thảo trống; tác giả mở Mục Wiki và chọn mục cần dùng. Mục chia theo nhãn: dùng chung cho mọi hồ sơ, hoặc riêng cho nhân vật, địa điểm, vật phẩm… | A15 · 09 WIKI-10 |
| Bộ công cụ · 30/11 | 29 tính năng tùy chọn; Quan hệ trực tiếp là Cơ bản; thêm Quan hệ nâng cao, Nơi chốn, Lịch hư cấu, Nhiều lịch, Thời gian đặc biệt; sáu gói thể loại cập nhật | A10 · [Hồ sơ sáng tác §3.3](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md#33-đặc-thù-nội-dung-không-đồng-nghĩa-phương-pháp) |

Còn chờ xác nhận: thái độ hai nửa cạnh ở Cơ bản hay Nâng cao (Q-09), thu gọn mục trống trong hồ sơ (Q-10). Cả hai đã chốt ngày 02/12 ([mục XII](#quyet-dinh-2026-12-02)). Lưu trữ chi tiết theo D-19, D-20, D-21. [Đặc tả 30/11](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md) · [Danh sách việc](../phat-trien/Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md).

<a id="quyet-dinh-2026-12-02"></a>

## XII. Thiết kế và quyết định ngày 01–02/12/2026

| Chủ đề | Quyết định | Nguồn |
|---|---|---|
| Bộ chọn và vùng canvas · 01/12 | Chọn một từ 4 lựa chọn trở lên dùng menu đổ xuống; 2–3 lựa chọn dùng nút đoạn. Mọi biểu đồ, sơ đồ, bảng, lưới cuộn ngang dọc và kéo được, giữ cỡ thật | A1.2 #70–71 · [đặc tả 02/12 §1](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quy-tac-giao-dien) |
| Xóa Quyển · 02/12 | Quyển trống xóa ngay. Quyển có nội dung: mọi thứ về cấp Truyện, giữ ID, dữ liệu, liên kết; Chương hiện đúng chỗ cũ thành Chương ngoài Quyển; mốc gọi theo biên Quyển đổi thành biên Chương; mức Nâng cao riêng của Quyển chỉ ẩn dữ liệu. Hoàn tác theo lệnh cấu trúc | F7 · [§3.1](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quyen-va-danh-so) |
| Lưu trữ cả Quyển · 02/12 | Rời mạch truyện, giữ khóa thứ tự để khôi phục đúng chỗ; sự kiện giữ trên trục thế giới, mốc tiết lộ mất hiệu lực; dữ kiện phía sau dựa vào Quyển vào Cần đối chiếu, không tự sửa; thử trước bằng nhánh; xóa vĩnh viễn chỉ từ Lưu trữ | F7 · [§3.2](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quyen-va-danh-so) |
| Đánh số Chương · 02/12 (Q-01) | Theo cấp Truyện, theo thứ tự kể; Chương ngoài Quyển có thể nằm giữa các Chương của một Quyển. Mỗi loại Chương chọn tính hay không tính vào thứ tự kể và số theo dãy chính, dãy riêng hoặc không số | F7, F8 · [§3.3](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quyen-va-danh-so) |
| Gộp hồ sơ trùng · 02/12 | Độ khớp 100 điểm; từ 70 đề xuất, dưới 40 cảnh báo. Đích giữ ID, hồ sơ bị gộp thành chuyển hướng và bí danh; trường mâu thuẫn để tác giả chọn; liệt kê mọi nơi đang dùng trước khi gộp; Hoàn tác trả lại cả hai | F7 · [§4](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#gop-ho-so) |
| Kho · 02/12 | Bản làm việc SQLite đi kèm ứng dụng; thư mục kho là bộ tệp. Chuyển trong ứng dụng chạy bình thường; thư mục bị dời bên ngoài thì chỉ chỗ mới (lập lại chỉ mục) hoặc dựng lại từ bản làm việc; mở kho khác chỉ đọc hoặc thêm thành Thư viện mới | F7 · [§5](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#kho) |
| Xóa Chương, gỡ quan hệ, bỏ lịch · 02/12 | Lượt mệnh đề ở cảnh bị xóa làm nổi ở trang Mệnh đề, có tùy chọn ẩn luôn. Gỡ quan hệ hiện cả hai chiều trước khi gỡ. Bỏ lịch: kiểm ảnh hưởng, nhắc xử lý, ẩn liên kết (khôi phục được) | F8 · [§6](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#ca-du-lieu) |
| Câu hỏi mở · 02/12 | Q-02, Q-03, Q-04, Q-06, Q-08, Q-09, Q-10 đã giải; bản chính tự động là bản có lần ghi nội dung gần nhất trong cùng nhánh | A1.2 #81–82 · [§7](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo) |
| Phím tắt, lối vào Quan hệ · 02/12 | Ctrl+K Liên kết, Ctrl+P Mở nhanh, Ctrl+Shift+P Bảng lệnh (gộp Công cụ nâng cao). Quan hệ: tab trong hồ sơ, ＋ tab › Quan hệ, mục Sơ đồ quan hệ ở trang Wiki | A1.2 #83 · [§7](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo) |
| Ảnh · 02/12 (D-12) | Thư mục Tài nguyên bản đồ riêng trong Ảnh; gói có sẵn và gói tải không sao lưu, ảnh người dùng tải lên có; chia sẻ mặc định chỉ mang ảnh đang dùng; nhập ảnh xóa GPS, EXIF; SVG chuyển ảnh thường | A1.2 #84 · [§8](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#anh) |
| Nhật ký cá nhân · 02/12 | Vào bản sao lưu kho thành tệp riêng, không theo gói chia sẻ. Quãng viết chi tiết giữ 12 tháng (chọn được) rồi gộp theo ngày kèm phân bố 24 giờ; hiện dung lượng cạnh tùy chọn. Chuỗi ngày viết là tùy chọn, mặc định tắt | F9 · A1.2 #85 · [§9](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#nhat-ky) |
| Thống kê dùng chức năng · 02/12 | Ghi số lần mở, dùng thành công trên máy, không sao lưu, không dùng để gợi ý. Thư viện chức năng cho người dùng xem số lần dùng và chức năng chưa khám phá. Về sau gửi về trang quản lý khi người dùng đồng ý, chỉ mã chức năng và con số; trước khi có trang quản lý chỉ ghi trên máy | F9 · A1.2 #86 · [§10](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#thong-ke) |
| Chia lại mô-đun, gỡ phạm vi V1 · 02/12 | Gỡ mọi phần gán tính năng vào V1, beta, đợt sau; phạm vi phát hành chia lại sau. Tám mô-đun cũ thành 6 phần nền (Kho và dữ liệu, Thư viện và cấu trúc, Soạn thảo, Phiên bản và nhánh, Tìm kiếm, Khung và cấu hình) và 10 mô-đun (Ý tưởng, Wiki, Quan hệ và thế giới, Timeline, Lịch và thời gian thế giới, Mệnh đề, Dữ kiện theo mốc, Hành trình viết, Tiến độ và đăng kỳ, Đối chiếu bản dịch). Mỗi mô-đun phát triển và chạy độc lập trừ phụ thuộc khai báo; tắt mô-đun gốc thì mô-đun phụ thuộc tắt theo, dữ liệu giữ; tính năng kết hợp thuộc một mô-đun sở hữu | [09 · Danh mục mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun) |

| Bộ UI chung sau duyệt P-B02 · 05/12 | Chủ đề dùng bộ hẹp `sys`, `giay_am`, `dark`; các chủ đề khác của L3 §8 làm ở phiếu sau, mã Sáng thêm khi cần. Catalog cho xem thử mọi kiểu trình bày; quy tắc tự chuyển (Tương phản Windows, dưới 1.024 px, Bàn nổi từ 1.280 px) thuộc phiếu vỏ. Thang khoảng cách 4–72 px và chiều rộng tối đa 1.180 px của catalog thành giá trị chung cho P-B06, P-B07. Catalog ở `/#/catalog`, chỉ bản dev. Cửa sổ hẹp dùng để kiểm thành phần và lớp nổi là 760 px bề rộng (dưới ngưỡng 840 px của L3). Đóng gói Source Serif 4 là tiêu chí của phiếu đóng gói Windows. | [Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md) · PR #26 |
| Thành phần, lớp phủ và cấu trúc sau duyệt đợt 3 · 06/12 | Câu lỗi mặc định theo khóa `loi.<code>`, nơi gọi ghi đè bằng câu theo ngữ cảnh. Phím theo vai trò ARIA: ô chọn nhận Space, công tắc nhận Space và Enter, nút nhận cả hai. Tab đang chọn biến mất thì `Tabs` chọn tab kề (bên phải, hết thì bên trái) và báo lại bên gọi; hết tab thì không còn điểm dừng Tab. Dropdown: Tab đóng, giữ giá trị cũ, đi tiếp; phím đang được bộ gõ xử lý không đóng hay chọn. Ô lọc và nhảy chữ đầu của bộ chọn dùng `bo_dau.py` v1 (P-B09). Kệ mặc định theo khóa Kệ đã lưu. Chi tiết Truyện có `genre` và `word_count`, v0 trả `null` (chưa có nguồn). Lưu trữ cả Quyển v0 chỉ ở nhánh chính. Tạo Truyện, Quyển, Chương, Doc ghi sự kiện `structure.created`, `doc.created`. Lớp nổi (sau duyệt vòng 3 P-B07): không tháo giới hạn chiều cao của phần tử cuộn khi đang mở, chiều cao nội dung đọc bằng `scrollHeight`; sau mọi lần đặt lại vị trí, mục đang trỏ nằm trong vùng nhìn thấy (`scrollIntoView({block: "nearest"})`); `scrollTop` chỉ đổi do người dùng hoặc bước đó. Nút neo cuộn hẳn ra ngoài: lớp nổi bám mép, vẫn mở. Bộ chọn có ô lọc (từ 8 mục): phím chữ chỉ nhập vào ô lọc; nhảy chữ đầu chỉ ở danh sách không có ô lọc (ngoại lệ của A11 §3, sau duyệt P-B09). Bỏ dấu phía giao diện (`foldVi`) bảo đảm khớp `bo_dau.py` v1 trên bộ `bo_dau_mau.json`; chữ ngoài bộ mẫu theo bảng Unicode của từng runtime, ngoài miền. Vỏ ứng dụng (sau duyệt P-B03): cận dưới bề rộng cửa sổ nghiệm thu là 760 px như thành phần và lớp phủ; Kệ phân trang 12/24/48, mặc định 24. Hai bất biến của vỏ (07/12, Dừng vá vòng 3 P-B03): bộ chọn cỡ trang luôn đúng tập {12, 24, 48}, mặc định từ `lib.page_size`; mọi mục điều hướng có vùng bấm ít nhất 40 × 40 px ở mọi cỡ (L3 §2), kiểm qua các mốc 760, 839, 840, 1.280 px | [Xử lý duyệt đợt 3](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md) |

Còn mở: mức mặc định của bản mẫu A0; Q-05; hợp đồng lưu trữ D-19, D-20, D-03; ghép F7–F9 vào A0; trang quản lý thống kê. [Đặc tả 02/12](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md) · [Danh sách việc](../phat-trien/Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md).

# Lilikan · 15 · Kế hoạch phát triển theo mô-đun

**Đề xuất tổ chức mã nguồn, trình tự triển khai và bàn giao theo phiên · 19/11/2026**

Mục tiêu là phát triển từng chức năng trong phạm vi rõ, giữ UI nhất quán và kiểm soát thay đổi qua nhiều phiên. Một việc thông thường có thể bắt đầu bằng bản đồ dự án, phần đặc tả mô-đun và phiếu việc đang làm. Hợp đồng chia sẻ giúp xác định lúc nào cần đọc hoặc sửa thêm bên sử dụng.

Kế hoạch đối chiếu sáu tài liệu 09–14 đang đính kèm và các đoạn tìm lại từ cuộc trao đổi “Ổn định Altair”. Phần hội thoại tìm lại có các quyết định của người dùng và tóm tắt liên quan, mức bao phủ giới hạn ở các đoạn đã truy xuất. Trạng thái mã nguồn và nợ kỹ thuật hiện hữu cần được kiểm kê ở Bước 0 khi thực hiện.

## 1. Các quyết định được giữ và điểm cần bổ sung

| Căn cứ | Nội dung áp dụng |
| --- | --- |
| “Ổn định Altair” | Các phiên tự lấp chỗ trống, cố đưa nhiều chức năng lên giao diện và vá nối tiếp là nguyên nhân đã được người dùng nêu. Trình tự mong muốn là dữ liệu mẫu → vỏ hoàn chỉnh → trạng thái → đấu logic. Logic tuân theo vị trí và luồng của vỏ. |
| “Ổn định Altair” và hồ sơ 09–10 | Document có định danh ổn định. Chuyển bản thảo vào truyện giữ định danh và lịch sử. Kho cục bộ phục vụ viết. Git có đợt tích hợp riêng. |
| Hồ sơ 10 | SQLite giữ bản làm việc. Bộ tệp dự án độc lập giữ một mốc đã ghi bền, cập nhật cuối phiên hoặc tạo bù đầu phiên sau. Nhập bộ tệp có kiểm tra, vùng tạm và xử lý khác biệt. |
| Hồ sơ 11 | Một bên sở hữu quyền ghi cho mỗi nhóm dữ liệu. Bên khác đọc hoặc gửi lệnh. Mức cơ bản tự quản và hợp đồng chia sẻ cơ bản được xây trước luồng nâng cao cần nhiều nguồn. |
| Hồ sơ 12 | Windows 11 x64. Tauri 2, Svelte 5/TypeScript/Vite, Rust, Tiptap 3/ProseMirror, SQLite/FTS5 qua rusqlite. Lõi nghiệp vụ có thể dùng độc lập với Tauri. |
| Hồ sơ 13–14 và 09 | Phạm vi phát hành chưa chia (02/12). Phần nền N1–N6 và mười mô-đun ở [09](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun) phát triển và chạy độc lập, trừ phụ thuộc đã khai báo. |

**Bổ sung của kế hoạch này** — Quyền sở hữu mã, hợp đồng gọi giữa mô-đun, bộ UI và dữ liệu mẫu dùng chung, cách nối từng luồng, phạm vi đọc theo việc, kiểm phụ thuộc tự động và điều kiện kết thúc phiên.

Vỏ hoàn chỉnh được dựng cho các màn hình và trạng thái đã đặc tả bằng cùng các thành phần sẽ dùng trong app. Các bước UI mới phải có dữ liệu biểu diễn được và hành vi được ghi nhận. Màn hình nghiệp vụ của Wiki, Ý tưởng hoặc Timeline có điểm vào riêng. Writing Studio mở nội dung liên quan qua khung tham chiếu theo hợp đồng của nó.

## 2. Cấu trúc mã nguồn đề xuất

Tổ chức một ứng dụng có mô-đun, với lõi Rust và lớp Svelte. Bắt đầu bằng các thư mục có ranh giới kiểm được. Tách thành package hoặc crate riêng khi đã có lý do về build, tái sử dụng hoặc phân phối.

Các đường dẫn dưới đây là bố cục đề xuất khi khởi tạo hoặc sắp xếp repo.

| Vùng mã | Trách nhiệm | Quan hệ được sử dụng |
| --- | --- | --- |
| **Giao diện — app** | Khởi chạy, route, navbar/menu, vùng đặt màn hình, đăng ký mô-đun và bố cục cấp ứng dụng | Gọi các điểm vào công khai của mô-đun |
| **Giao diện — ui** | Design tokens, nút, trường nhập, dialog, menu, danh sách, tab, trạng thái rỗng/lỗi/đang tải, focus và hỗ trợ bàn phím | Dữ liệu trình bày và callback được khai báo |
| **Giao diện — editor** | Tiptap/ProseMirror, extension, cấu trúc bản văn, vùng chọn, IME, undo/redo, thao tác đọc/sửa của một Doc | Hợp đồng Doc và dịch vụ lưu được truyền vào |
| **Giao diện — workspace** | Các khung, vai trò khung, lịch sử đọc, điểm Viết tiếp, đích lệnh, bố cục và chuyển quyền sửa | Editor và bộ giao diện nội dung được đăng ký |
| **Giao diện — features/library, ideas, wiki, timeline, search, comparison, journey** | Màn hình, trạng thái cục bộ, ca dùng và API riêng của mô-đun | UI chung, bridge và hợp đồng công khai đã khai báo |
| **Giao diện — bridge** | Các lời gọi Tauri có kiểu dữ liệu, đổi lỗi kỹ thuật thành kết quả chuẩn cho UI | Hợp đồng được sinh từ nguồn đã chọn, adapter Tauri |
| **Rust — domain** | Quy tắc ID, dự án/chương/Doc, revision, snapshot và dữ liệu do từng mô-đun sở hữu | Kiểu dữ liệu và các quy tắc nghiệp vụ |
| **Rust — application** | Lệnh, truy vấn, quyền ghi, phạm vi, kiểm revision, điều phối giao dịch | Domain và cổng lưu trữ cần cho ca dùng |
| **Rust — storage** | SQLite, repository thuộc từng miền, schema/migration, tài nguyên, trạng thái việc nền | Hợp đồng nghiệp vụ và lớp lưu vật lý |
| **Rust — project_io** | Bộ tệp có phiên bản, chụp mốc, sao lưu, nhập/cập nhật, kiểm liên kết, ánh xạ sao chép | Truy cập qua lớp dữ liệu và giao dịch được xác định |
| **Rust — search, activity, diagnostics** | Chỉ mục, sự kiện hoạt động, bộ đo và truy vấn số liệu theo trách nhiệm riêng | Đọc nguồn qua hợp đồng và nhận việc cần xử lý |
| **Rust — integrations** | Ca dùng phối hợp nhiều chủ sở hữu, ví dụ duyệt Ý tưởng vào Wiki hoặc tách chương có neo cảnh | API nghiệp vụ của các bên, cùng một cơ chế giao dịch |
| **Tauri adapter** | Xác thực đầu vào, cầu nối lệnh, cửa sổ, hộp chọn tệp và tích hợp hệ điều hành | Lõi Rust và API nền tảng |
| **Website** | Giới thiệu, tải, giao dịch và hỗ trợ theo gói bán | Hợp đồng phát hành/license nếu có, cùng tài nguyên nhận diện phù hợp |

Editor là một thành phần dùng lại. Soạn thảo kết hợp editor với workspace để thành Writing Studio. Wiki và Ý tưởng có thể dùng editor cho phần nội dung của mình, còn trạng thái nghiệp vụ do mô-đun tương ứng quản lý.

Bridge và handler được chia theo nhóm lệnh của bên sở hữu. Điểm đăng ký chỉ lắp các handler. Mỗi handler chuyển vào ca dùng tương ứng để giữ vỏ và cầu nối ngắn.

### Quy tắc phụ thuộc

1. Mô-đun gọi API công khai của bên sở hữu. Kiểm import để giới hạn truy cập vào thành phần nội bộ, store và repository của mô-đun khác.
2. Lõi Rust độc lập với Tauri. Tích hợp chọn tệp, đường dẫn hệ điều hành và cửa sổ được đặt ở adapter.
3. UI gửi lệnh nghiệp vụ và nhận kết quả. SQL, chuyển schema và quy tắc phục hồi tập trung ở lõi dữ liệu.
4. Thành phần dùng chung chỉ giữ những kiểu, hành vi hoặc UI thực sự được dùng chung. Quy tắc Wiki, Timeline hoặc Ý tưởng ở đúng chủ sở hữu.
5. Trạng thái toàn ứng dụng giữ ngữ cảnh phiên, phạm vi đang mở và đăng ký mô-đun. Danh sách, bộ lọc, trạng thái form và logic chuyên môn thuộc vùng tương ứng.
6. Điểm đăng ký mô-đun nằm tại chỗ lắp ghép của app. Khi thêm mô-đun, cập nhật điểm này cùng phần việc tích hợp đã nêu trong phiếu.

Phụ thuộc được kiểm theo đồ thị. Vòng gọi giữa mô-đun được giải bằng một ca dùng điều phối hoặc bằng dữ liệu đọc đã định nghĩa, tùy tính chất thao tác.

## 3. Hợp đồng tối thiểu cần làm trước

| Hợp đồng | Chủ sở hữu | Nội dung tối thiểu và điều kiện đạt |
| --- | --- | --- |
| **Định danh và phạm vi** | Lõi dự án/tài liệu | Phân biệt Thư viện, Truyện, Quyển, Chương, Doc, phiên bản và revision. Kiểm một vị trí chính của Doc trong mỗi nhánh qua Doc trực tiếp hoặc quan hệ Chương. Tạo Chương từ bản thảo là lệnh riêng. Đổi tên/dời giữ ID. Bản sao có ID mới và dấu nguồn. Tên và đường dẫn hiển thị được dựng từ ID. |
| **Mở tài liệu** | Kho tài liệu và workspace | Đích theo Doc, nhánh khi có, phiên bản/mốc và neo. Phân biệt Mở thông thường, Viết tiếp, đọc tham chiếu và bản đã ghim theo 09. Trả trạng thái thiếu nguồn hoặc vị trí dự phòng khi cần. |
| **Ghi nội dung** | Kho tài liệu | Đích ghi rõ, revision dự kiến, quyền ghi phù hợp, ID thao tác, snapshot kết quả và lỗi có thể xử lý. Sự kiện nội dung đã lưu phát sinh sau ghi bền. |
| **Quyền sửa** | Bộ điều phối workspace trong lõi | Mỗi không gian có một quyền sửa. Khung là một bên giữ quyền. Chuyển quyền có bước chốt IME, ghi thành công và kiểm lại trạng thái. Rust kiểm quyền và revision của lệnh liên quan. |
| **Hoạt động và số đo** | Activity/diagnostics | Mã sự kiện, Doc/mốc theo mục đích, mã thao tác/lần thử, thời lượng, kết quả và phiên bản quy tắc. Lịch sử mở/sửa, phiên sáng tác và chẩn đoán có nguồn riêng. |
| **Việc nền** | Lõi điều phối việc nền | Dữ liệu nguồn đã lưu, việc cần cập nhật, mã công việc, mốc nguồn, trạng thái và cách thử lại sau ngắt. Chỉ mục có thể dựng lại. |
| **Bộ tệp dự án** | Project IO | Phiên bản định dạng, kê khai, ID, snapshot nhất quán, nội dung có cấu trúc, quan hệ, mốc và tài nguyên. Nhập vào vùng tạm. Giữ bộ hoàn chỉnh trước đó khi lượt sao lưu mới lỗi. |
| **UI và khả năng mô-đun** | Vỏ/UI chung, cùng API của mô-đun | Điểm vào màn hình, biểu diễn trong khung, lệnh được hỗ trợ, trạng thái khả dụng và thành phần dùng chung. Phân biệt đang tải, rỗng, lỗi, khóa, ẩn, tắt và cần xử lý. |

Nguồn kiểu dữ liệu đi qua Rust–TypeScript được chọn một lần. Đề xuất sinh kiểu TypeScript và tài liệu trường từ định nghĩa hợp đồng của lõi. Kiểm lệch kiểu trong chuỗi build. Đặc tả nghiệp vụ dẫn về 09–11 theo từng phần. Vị trí Doc, kế thừa cấu hình, biên giao dịch, mốc đăng và bộ tệp theo [17 · Thiết kế lưu trữ hợp nhất](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md).

Bước 1 xác định bất biến cho vị trí Doc/Chapter, cấu hình, dấu nguồn, lịch sử cấu trúc, mốc phát hành và loại gói Toàn Thư viện. Triển khai schema theo dữ liệu từng phần nền và mô-đun cần. Bản ghi cảnh, hiệu lực Wiki, nhánh, lượt lặp hoặc quyền AI được bổ sung cùng bước sử dụng chúng, theo hợp đồng và migration của bên sở hữu.

### Một chủ sở hữu cho mỗi loại thay đổi

> **Cập nhật 02/12/2026.** Chủ từng bảng SQLite theo [Thiết kế SQLite §5](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md); bảng dưới đã chỉnh theo đó.

| Dữ liệu/lệnh | Bên ghi | Bên sử dụng |
| --- | --- | --- |
| Cấu trúc truyện, quyển, chương, vị trí và thứ tự chương | Lõi dự án qua Thư viện | Timeline, Studio, Tìm kiếm |
| Nội dung Doc, revision, phiên bản, bản chính, snapshot và tài nguyên | Kho tài liệu theo lệnh của chủ nội dung | Các mô-đun đọc đúng mốc theo mục đích |
| Vòng đời Ý tưởng và trạng thái sử dụng theo từng đích | Ý tưởng | Thư viện, Studio, Wiki, Timeline qua API |
| Hồ sơ, bí danh và quan hệ Wiki | Wiki | Studio, Timeline, Tìm kiếm, Đối chiếu |
| Mệnh đề | Mệnh đề (M6) | Wiki, Mốc thời gian, Tìm kiếm |
| Hiệu lực theo mốc, ai biết đến đâu, phần đã lộ | Dữ kiện theo mốc (M7) | Wiki, Studio, Đối chiếu |
| Cảnh, phần cảnh, neo cảnh, Arc, Có mặt/Được nhắc, sự kiện và mốc | Timeline | Studio báo thay đổi văn bản. Các bên còn lại đọc hoặc gửi yêu cầu xác nhận |
| Quan hệ nguồn–dịch, lượt rà và gói ngữ cảnh | Ngôn ngữ & đối chiếu | Workspace mở bản, kho giữ mốc, Wiki/Timeline cung cấp ngữ cảnh |
| Ghi chú phiên, mục tiêu và cột mốc | Hành trình viết | Thư viện đọc bản tóm tắt. Bộ đếm cung cấp hoạt động đã ghi |
| Nhãn tiến độ Chương | Lõi dự án (nền N2) | Truyện, Quyển và Soạn thảo gọi lệnh tiến độ. Hành trình viết đọc và dẫn tới nguồn |
| Đích đăng và lần đăng | Tiến độ và đăng kỳ (M9) | Thư viện, Hành trình viết đọc |
| Ghi chú tại Chương (gửi đọc thử, góp ý) | Kho và dữ liệu (nền N1) | Soạn thảo, Thư viện |
| Phiên, số chữ, thời lượng | Bộ ghi phiên (nền N6, `journal.sqlite3`) | Hành trình viết, Thư viện |
| Thiết lập nghiệp vụ Truyện/Quyển và ngoại lệ có căn cứ | Lõi cấu hình | Mô-đun đọc giá trị hiệu lực. Gói chuyển mang cấu hình theo phạm vi |
| Chỉ mục, ánh xạ truy vấn và kết quả tìm | Tìm kiếm | Các màn hình gọi tra cứu, mở kết quả ở chủ sở hữu |

Tính độc lập nằm ở quyền ghi và hợp đồng. Một thao tác nghiệp vụ cần hai mô-đun vẫn được phát triển thành một việc tích hợp có phạm vi rõ.

## 4. Thứ tự phát triển thành các bước có thể nghiệm thu

Mỗi bước có thể chia thành nhiều phiên nhỏ. Chia theo kết quả quan sát được và phạm vi sửa, giữ bản tích hợp có thể chạy sau từng phiên.

| Bước | Công việc và kết quả bàn giao | Phạm vi mã chính | Cần có trước | Nghiệm thu để kết thúc bước |
| --- | --- | --- | --- | --- |
| **0 · Đường cơ sở** | Kiểm repo, nhánh/commit hiện tại, mã đang dùng, nguồn tài liệu, lockfile, dữ liệu cũ cần hỗ trợ. Lập bản đồ mã và bảng chủ sở hữu | Cấu hình dự án, bản đồ/phiếu việc, nền build | Tài liệu 09–14 và quyền truy cập repo khi triển khai | Dựng lại được điểm xuất phát hoặc xác định rõ repo mới. Mỗi phần có trạng thái và đầu việc kế tiếp |
| **1 · Hợp đồng nền** | ID/Doc/Chapter, revision, snapshot, quyền sửa, đích mở, bộ tệp và sự kiện tối thiểu. Chuẩn bị mẫu bản thảo độc lập, chương ngoài quyển, chương trong quyển | Hợp đồng, schema v0, dữ liệu mẫu và ca kiểm | Bước 0 | Kiểu và dữ liệu mẫu được kiểm. Nguồn lưu, sao lưu, dữ liệu local và dữ liệu dẫn xuất xác định rõ |
| **2 · Vỏ và bộ UI** | Navbar/menu, Thư viện, chi tiết truyện/quyển, Studio, các điểm vào mô-đun. Dựng bố cục, trạng thái và catalog thành phần bằng dữ liệu mẫu | UI chung, vỏ, UI mô-đun và bộ dữ liệu mẫu | Bước 1 cho phần dữ liệu. Bắt đầu bố cục sớm khi luồng đã rõ | Hai đường vào vùng viết, các chế độ tập trung, vị trí công cụ và trạng thái lỗi/khóa/rỗng đã có mẫu thống nhất |
| **3 · Kho và editor tối thiểu** | SQLite, revision, nội dung Tiptap có cấu trúc, tài nguyên cơ bản, chọn nơi lưu, mở kho và lỗi kho. Lõi ghi bền, bộ ghi chẩn đoán, hàng đợi chỉ mục tối thiểu | Document/project storage, editor, bridge, adapter tệp và diagnostics | Bước 1. Chạy cùng Bước 2 | Gõ tiếng Việt, lưu/mở và thử ngắt đúng mốc. Mất quyền ghi/đầy ổ giữ trạng thái và bản hoàn chỉnh phù hợp |
| **4 · Đấu luồng viết** | Thư viện → mở nháp → viết → ghi SQLite → đóng → Viết tiếp → xếp vào truyện. Đấu trạng thái UI và hoạt động thật | Library, workspace, document API và adapter các màn hình này | Các phần cần của Bước 2–3 | Giữ ID, lịch sử, con trỏ hợp lệ. Phân biệt mở thành công, đọc tham chiếu, lưu nội dung và đổi vị trí. SD-02/HP-01/DL-03/04/09/HP-10/ĐO-01 đã ghi đúng |
| **5 · Sao lưu và chuyển dự án** | Chụp bộ tệp, sao lưu cuối phiên/tạo bù đầu phiên, nhập/cập nhật có xem trước và dựng lại SQLite trống. Xuất chương Markdown | Project IO, jobs, UI của các lệnh nhập/xuất/sao lưu | Bước 3–4, hợp đồng bộ tệp từ Bước 1 | Vòng SQLite → bộ tệp → SQLite trống giữ nội dung, ID, revision/mốc, quan hệ và tài nguyên. Ngắt sao lưu giữ bộ trước. Nhập lặp không nhân đôi |
| **6 · Tìm ngoại tuyến và hoàn thiện phần nền** | FTS5, cập nhật sau ghi, tìm có dấu/không dấu, mở đúng bản/đoạn, khôi phục và dựng lại chỉ mục. Hoàn thiện luồng editor/Việt–Anh theo phạm vi 13 | Search, projector từ Doc, điều hướng kết quả và UI tương ứng | Bước 3–5 | Mẫu truy vấn có đáp án, đúng phạm vi sau dời Doc, báo đang cập nhật. Chương thật qua gõ/dán/undo/lưu/xuất. Có ứng viên beta theo 13–14 |
| **7A · M1 Ý tưởng** | Nội dung, tag, vị trí theo phạm vi, vòng đời, danh sách và liên kết theo đích | Ideas, migration và dữ liệu mẫu | Doc/kho từ Bước 3, UI từ Bước 2. [17 · Vị trí Quyển](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#vi-tri-cong-cu-theo-quyen) | Tạo ý ngoài Truyện hoặc thuộc Quyển khi 0 Chapter. Đóng/mở giữ vị trí. Một ý dùng ở hai đích giữ trạng thái riêng. Phần «thuộc Quyển»: lõi đã có, lệnh và màn ở đợt 6 |
| **7B · M2 Wiki** | Hồ sơ, tên/bí danh, loại, thuộc tính nền, ẩn/khôi phục và sao chép/tham chiếu theo phạm vi | Wiki, migration và dữ liệu mẫu | Như 7A | Tạo hồ sơ ở Quyển khi chưa có Chương/Timeline. Truy mục Truyện cha theo quyền. Đổi tên giữ ID, sửa bản sao độc lập |
| **7C · M4 Timeline** | Cảnh dự kiến theo Truyện/Quyển, Arc, nhiều phần cảnh với neo Dàn ý/Bản văn và Cần xử lý | Timeline, bộ xử lý neo và adapter thay đổi | Thư viện/Doc có vị trí, đoạn và revision ổn định. [17 · Neo và phần cảnh](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#neo-va-phan-canh) | Cảnh có trước Doc. Gắn Bản văn giữ neo Dàn ý. Sửa/dời/tách giữ ID cảnh hoặc tạo đúng việc theo vai trò neo. Mốc thế giới đi theo lệnh riêng |
| **7D · M8 Hành trình viết** | P09 đọc phiên, cột mốc, mục tiêu từ bộ ghi cá nhân của phần nền (chuỗi ngày: đợt 6) | Journey, read model từ nhật ký cá nhân | Bước 4 (bộ ghi phiên) | Tắt rồi bật lại giữ lịch sử; phiên qua nửa đêm: số phiên theo ngày bắt đầu, chữ và phút chia ở nửa đêm; mục tiêu tạm dừng và đổi chỉ tiêu giữ kỳ cũ |
| **7E · M9 Tiến độ và đăng kỳ** | Lần đăng, đích, kho Chương chờ đăng theo đúng Chapter, revision, nhánh, ngôn ngữ | Lệnh của lõi dự án, read model tiến độ, đường vào theo Chương | Bước 4 và nhãn trạng thái Chương của phần nền | Ca 60/48/32 tính 16 Chương trong kho từ xác nhận sẵn sàng và đúng nhánh/ngôn ngữ/đích (tới hết đợt 5 chỉ tính bản gốc; lần đăng theo từng ngôn ngữ ở đợt 6). Tắt M9 vẫn chọn được nhãn, không kèm đích |
| **7F · M10 Đối chiếu bản dịch** | Doc nguồn/đích, bản chính, mốc ghim, hai bản mở tay, tên Wiki, lượt rà và gói thủ công. Ánh xạ cảnh khi đã có nền | Comparison, adapter khung và use case xuất | Kho Doc/phiên bản của phần nền. Mở cạnh nhau dùng khung phụ ở bước 10; trước đó mở hai bản bằng tab. Wiki, Dữ kiện theo mốc chỉ khi dùng tên, giới hạn tiết lộ | EN v2 dựa VI v1 vẫn mở đúng. Sửa trong cùng tên phiên bản làm phiếu rà nhận đúng chênh lệch. Gói giữ nội dung đã duyệt |
| **8A · M3 Quan hệ và thế giới** | Quan hệ trực tiếp, gia phả, thang bậc, nơi chốn, năm sơ đồ, phần suy ra, gỡ quan hệ hai chiều | Relations, migration và dữ liệu mẫu | Hợp đồng đọc hồ sơ của 7B | Ca thử WIKI-11–14 theo đặc tả 30/11 §4 (WIKI-12, mức Nâng cao: đợt 6). Tắt Wiki rồi bật lại giữ quan hệ. Gộp hai hồ sơ chuyển đúng quan hệ |
| **8B · M5 Lịch và thời gian thế giới** | Lịch từ mẫu, giờ đầu và cuối cảnh, trục thế giới, sự kiện; nhiều lịch, sự kiện lặp, thời gian đặc biệt, du hành ở Nâng cao | Calendar/world time, migration và dữ liệu mẫu | Hợp đồng đọc cảnh của 7C | Đợt 4 (bước 1): sửa con số của lịch, cảnh không dời; tắt Timeline rồi bật lại không lệch mốc. Bước 2, sau đợt 4: đổi lịch của một khu vực giữa truyện, cảnh không dời; ca 220 → 160 cho thứ tự lịch và thứ tự trải nghiệm riêng |
| **8C · M6 Mệnh đề** | Mệnh đề, lượt theo cảnh hoặc Chương, đáp án, người tham gia, điểm kết thúc, làm nổi lượt mất cảnh | Propositions, migration và dữ liệu mẫu | Hợp đồng đọc hồ sơ của 7B. Cảnh của 7C nếu có | Tạo mệnh đề khi chưa có Timeline, lượt theo Chương; bật Timeline thì lượt về cảnh. Xóa cảnh làm nổi đúng lượt |
| **9 · M7 Dữ kiện theo mốc** | Mốc đang thử/đã chốt (dòng thế giới đơn ở 8B), Wiki theo khoảng hiệu lực, nhận thức/tiết lộ và tra theo mốc | Timeline/Wiki, truy vấn ngữ cảnh, search projector và tích hợp gói | Hợp đồng đọc của 7B, 7C; mốc thế giới của 8B nếu có | Đợt 4 (bước 1): giữ đúng Sở hữu/Đang giữ. Bước 2, sau đợt 4: dời mốc nhiều lần rồi chốt một lần; giới hạn tiết lộ áp dụng trước đoạn trích, bí danh và số kết quả |
| **10 · Khung phụ và tính năng kết hợp** | Một khung phụ trước, sau đó khung thứ ba khi có nhu cầu. Đăng ký giao diện Wiki/Ý tưởng/Timeline. Duyệt Ý tưởng vào Wiki và xác nhận liên kết | Workspace, giao diện công khai của các bên, integrations và ca thử liên kết | Bước 4 và mô-đun tham gia ở 7 | Một quyền sửa qua nhiều cửa sổ, đúng đích undo/tìm–thay/lưu. Lưu lỗi giữ khung. Duyệt lại thao tác cũ giữ một kết quả nhất quán (gửi lại cùng `op_id`; kiểm ở [P-C30](../phieu/P-C30-nghiem-thu-ung-vien-beta.md)) |
| **11 · Mở rộng** | Nhánh/vòng lặp, định dạng bổ sung, nền tảng mới, Git/remote hoặc AI theo quyết định sản phẩm | Mô-đun/chặng tích hợp đã chọn | Luồng nguồn có hợp đồng và bộ thử | Giữ ca cũ, thêm migration và ca tương thích của phạm vi mới. AI ghi qua lệnh đã có, xem trước và xác nhận theo 09 |

**Nối màn đợt 3 vào app thật (25/12)** — Các màn dựng ở đợt 3 chạy trên dữ liệu mẫu; mỗi nhóm cần một phiếu nối.

| Nhóm màn | Phiếu nối | Lõi phải có trước |
|---|---|---|
| Tab và khung, Bảng lệnh, xuất Markdown, Kiểm tra | P-B95, P-B96, P-B97; nối Kiểm tra P-E27 (lõi P-A78) | P-B95 đã gộp; kho chỉ đọc thì «Bỏ qua» mờ như «Gắn» |
| Tạo Quyển, dời Chương | P-E02, P-E08 (số Chương báo trước, Quyển còn lại) | — |
| Gom Chương, nhãn Chương | P-E11 | — |
| Xóa, Lưu trữ, khôi phục | P-E20 (trang Lưu trữ); lưu trữ từ trang Truyện P-E33 | P-A74 (ba lệnh), màn P-B80, P-A66 đã gộp. Lưu trữ cả Quyển: lõi đang ghi cùng một số cho các Chương đi cùng (ví dụ 4, 5, 6 thành 4, 4, 4); chủ dự án chốt 28/12 19:41: hiện đúng số từng Chương (4, 5, 6); phiếu nối sửa phần tính số ở lõi |
| Cài đặt giao diện | P-E03; nhóm Soạn thảo (phông, cỡ chữ, độ dài Chương dự kiến) P-E57 | khóa cho sáu thiết lập còn lại và phím (TL); bộ danh sách của Thư viện cần thêm cột ở lõi (P-B78) |
| Cảnh ở nơi viết, danh sách Timeline | P-B48, P-E01 | — |
| Tab Timeline và Arc | P-E19 (trang riêng; vào tab Soạn thảo sau P-B95) | — |
| Cột Phiên bản | P-E25 | P-B56 (năm lệnh), P-A76 (`ver_compare` bỏ qua việc cấp ID đoạn, trả vị trí đoạn không đổi) |
| Viết tiếp (dải báo, thanh trạng thái; màn P-B76) | P-E26 | P-B95 đã gộp. Viết tiếp theo khung đang sửa, không theo bản chính. Sửa cách chọn câu: có `lost_version_id` thì là mất phiên bản, kể cả khi mở từ khung dự phòng; `notfound.object` không nói «đang ở Lưu trữ», không có «Xem trong Lưu trữ»; không có gì để mở thì không hiện dải |
| Bộ công cụ (bật tắt mô-đun) | P-E04 | P-C25 (P-C24, P-C26, P-C27 đã gộp) |
| Ý tưởng | P-B46 (ghi, sửa, thẻ) | P-E06 (nơi dùng, đổi tên và bỏ thẻ); Ghi ý nhanh, Duyệt nhanh P-E29; ca tìm trong danh sách kiểm sau P-B54, P-B87 |
| Wiki | P-B47 (đọc), P-E05 (tạo, đổi tên, Lưu trữ) | P-M77 cho bí danh đã gộp; P-M81 cho trang soạn; trang soạn P-E31; gộp hồ sơ P-E30 (lõi P-M82 đã gộp); khi trang Tìm kiếm hiện hồ sơ thì trả lại câu nhắc tìm theo tên; Wiki ở trang Quyển P-F41, Phần 2 |
| Hành trình viết | P-B49 (Phiên, Cột mốc) | P-E07 (Mục tiêu viết); Sản lượng: lõi P-M95, màn P-E34 |
| Cần xử lý | P-E10 | — |
| Tiến độ | P-E09 | — |
| Nhập gói | P-E28 | P-A64, P-A75; P-M79 đã gộp; P-M88 (Lấy bản gói cho hồ sơ Wiki, ý tưởng; sau P-A75; nhận thêm mục Nên sửa còn lại của P-M79 về hồ sơ đã gộp) |
| Đối chiếu bản dịch | P-B50; P-E12 (Thuật ngữ) | P-B95 (khung thật), P-B56 đã gộp (`ver_list`); P-E12 không chờ phiếu nào, trừ bước người kiểm (P-E04); Chuẩn bị chương và gói ngữ cảnh P-E35; ánh xạ cảnh (NDO-05, Nâng cao) để sau đợt 4 |

**Mốc giao sản phẩm** — Chưa chia. Bước 0–6 dựng phần nền; bước 7–9 dựng mô-đun theo đồ thị phụ thuộc ở 09; mỗi mô-đun nghiệm thu ở ba bộ thử: chạy một mình, phụ thuộc tắt, kết hợp. Bản nào gồm mô-đun nào sẽ chia sau.

**Làm đồng thời** — Bước 2 và 3 tiến hành cùng nhau sau phần hợp đồng liên quan. Các bước 7A–7F chạy song song khi phần nền đã đủ. 8A, 8C bắt đầu khi hợp đồng đọc của Wiki đã chốt, 8B khi hợp đồng đọc của Timeline đã chốt; có thể dựng trên bản giả của hợp đồng. Tính năng kết hợp làm ở bước 10 theo từng cặp.

## 5. Cách giữ UI nhất quán qua các phiên

| Thành phần | Nơi quản lý | Cách thay đổi |
| --- | --- | --- |
| Màu, cỡ chữ UI, khoảng cách, viền, bán kính, kích thước điều khiển | Tokens của UI chung | Sửa token, kiểm catalog và màn hình chịu ảnh hưởng |
| Nút, menu, dialog, ô tìm, trường nhập, tab, thông báo và điều hướng bàn phím | Các component công khai của UI chung | Dùng biến thể đã khai báo. Bổ sung biến thể tại chủ sở hữu khi có nhu cầu thực |
| Navbar, menu trên, vùng nội dung và khe công cụ | Vỏ app | Mô-đun đăng ký điểm vào và nội dung đúng vị trí |
| Thanh công cụ định dạng, vùng chọn, editor | Thành phần editor | Cùng bộ lệnh editor dùng ở Studio, Wiki hoặc Ý tưởng theo khả năng đã cấp |
| Bố cục khung, thanh tiêu đề/khóa, lịch sử Quay lại, focus và đích phím tắt | Workspace | Mỗi nội dung cung cấp giao diện đọc/sửa của mình. Vỏ khung thực hiện cùng một quy tắc |
| Danh sách, form và thao tác chuyên môn | UI mô-đun | Dùng các thành phần chung. CSS và state chuyên môn đặt trong mô-đun |
| Cụm từ trạng thái dùng nhiều nơi | Từ vựng/trạng thái và bản dịch dùng chung | Dẫn cùng mã trạng thái, hiển thị theo ngữ cảnh. Giữ phân biệt chưa có dữ liệu và giá trị 0 |

Khi dùng các thành phần chung để rà mẫu màn hình, áp dụng các tiêu chí sau.

- Đặt hướng dẫn ngắn cạnh chỗ cần. Dùng khoảng cách, tiêu đề và đường phân cách để thể hiện nhóm, hạn chế lồng thẻ qua nhiều tầng.
- Chọn kiểu điều khiển theo việc cần làm. Phân biệt tiêu đề, tìm kiếm, trường chọn giá trị và vùng soạn thảo. Thu gọn thiết lập nâng cao và báo khi nó đang áp dụng.
- Dùng biểu tượng quen thuộc cho tác vụ ngắn, có tên truy cập và chú giải khi rê chuột hoặc nhận focus. Giữ nhãn rõ cho hành động khó đoán hoặc có tác động lớn.
- Giữ chức năng ở trang sở hữu. Dùng tên mục, liên kết và menu ngữ cảnh để mở trực tiếp. Chuột và bàn phím đều đi được qua luồng, đóng menu hoặc hộp thoại trả focus về nơi mở.
- Tách phông UI và vùng viết. Kiểm theo hệ chữ, ngôn ngữ và tỷ lệ hiển thị. [04 · Phông chữ](Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md#phong-chu)

Các tiêu chí dùng trong rà mẫu và nghiệm thu khi tính năng được giao. [Rà soát UI/UX](../phat-trien/Lilikan-Ra-soat-UI-UX-va-nguyen-tac-thiet-ke-2026-11-21.md) · [16 · Bản đồ điều hướng](Lilikan-16-Ban-do-trang-va-dieu-huong.md)

### Bộ dữ liệu mẫu để dựng vỏ

Chuẩn bị một bộ mẫu theo hợp đồng thật, gồm đủ bản thảo độc lập, chương ngoài quyển, chương trong quyển, tên dài, văn bản Việt–Anh, Unicode tổ hợp, tài nguyên, một mục Dùng chung có tham chiếu và các tình huống thiếu dữ liệu. Mỗi mô-đun bổ sung dữ liệu riêng của mình vào cùng cách nạp mẫu.

Catalog UI thể hiện các trạng thái cần thử của thành phần. Gallery màn hình thể hiện bố cục thường, cửa sổ hẹp, tập trung, đang tải, rỗng, lỗi lưu, chỉ đọc/khóa và cần xử lý theo tính năng. Cùng dữ liệu, locale và cấu hình hiển thị được dùng để so trước/sau.

Đây là nơi kiểm vỏ, trạng thái và việc lắp component trước khi nối logic thật. App nhận khả năng đã có từ cấu hình đăng ký. Trạng thái khả dụng và hành động của màn hình có định nghĩa rõ trong phiếu việc.

### Khi đấu dây

1. UI mô-đun nhận dữ liệu và trạng thái từ một adapter theo hợp đồng.
2. Bản nạp mẫu và adapter thật cùng trả một kiểu kết quả. Chuyển sang nguồn thật tại đúng điểm lắp ghép.
3. Nút gọi một ca dùng có tên, nhận thành công/lỗi/xung đột và cập nhật trạng thái theo kết quả đó.
4. Khi API có trạng thái chưa được vỏ biểu diễn, cập nhật trạng thái và mẫu UI liên quan trong cùng việc tích hợp.
5. Khi hành vi thực tế cần thay đổi luồng, ghi quyết định và sửa phần đặc tả sở hữu hành vi. Việc chỉnh UI có chủ đích và phạm vi đã biết.

Mỗi lần sửa component chung, kiểm lại gallery đại diện gồm Thư viện, Studio và mô-đun tiêu thụ biến thể đó. Các selector toàn cục được rà để giữ phạm vi CSS đúng chủ sở hữu. Đổi theme đi qua tokens, còn bố cục chuyên biệt ở component tương ứng.

## 6. Đảm bảo dữ liệu, sự kiện và tích hợp có thể phục hồi

### Ghi, cập nhật và đo

Giao dịch `workspace.sqlite3` giữ nội dung, revision, dấu nguồn và yêu cầu cập nhật dẫn xuất. Tác vụ FTS ghi `index.sqlite3` riêng và kiểm thế hệ nguồn theo hồ sơ 17. Các sự kiện nghiệp vụ cần phục hồi sau ngắt có ID và nơi ghi bền. Khi nhật ký hoạt động hoặc chỉ mục nằm ở kho tách biệt, xử lý từ hàng đợi đã ghi cùng giao dịch nguồn, có khóa chống trùng khi thử lại.

Chẩn đoán hiệu năng có thể được ghi theo lô. Lỗi kho chẩn đoán được cô lập khỏi thao tác lưu bản thảo. Báo dữ liệu thiếu khi không ghi đủ, giữ mã lỗi và kết quả tối thiểu phù hợp. Việc đo độ bền vẫn đối chiếu bằng ca ngắt và đọc lại nguồn.

| Loại dữ liệu | Nguồn quyết định | Nơi tiêu thụ |
| --- | --- | --- |
| Nội dung và mốc ghi | Kho tài liệu | Editor, backup, chỉ mục và các bên đọc nội dung |
| Mở thành công, lưu có thay đổi, đổi vị trí | Sự kiện hoạt động theo hợp đồng 09 | Mở gần nhất, Viết tiếp, lịch sử cá nhân và bộ đếm theo mục đích |
| Thời lượng, retry, lỗi và nhóm cấu hình | Diagnostics local | Kết quả QA, gói chẩn đoán được xem trước |
| Sản lượng/phiên và công thức phân tích | Bộ đếm/phân tích với phiên bản quy tắc | Hành trình, Thư viện và Studio theo bản đang xem/bản chính/hoạt động |

Bộ ghi có từ Bước 3–4. Bảng Hành trình (7D) hoặc số tổng hợp Thư viện đọc dữ liệu này theo đúng phạm vi. Thêm bảng hiển thị có thể thực hiện trong một mô-đun khi hợp đồng đọc đã đủ.

### Các ca dùng nhiều chủ sở hữu

| Ca dùng | Phần phối hợp | Bảo đảm sau lỗi hoặc thử lại |
| --- | --- | --- |
| Duyệt Ý tưởng vào Wiki | Lấy phần được chọn, xác nhận Wiki đích, tạo/bổ sung dữ kiện và liên kết nguồn, ghi lượt tiếp nhận | Ghi các phần liên quan bằng một giao dịch khi cùng SQLite, hoặc trạng thái thao tác bền có điểm hoàn tất rõ nếu có tác vụ ngoài. Cùng mã thao tác dùng lại cùng kết quả |
| Tách chương có cảnh | Thay cấu trúc chương/Doc, di chuyển văn bản, cập nhật phần cảnh/neo, giữ mốc lịch sử | Xem trước ghim revision nguồn. Khi nguồn đổi, cập nhật xem trước. Ghi nhất quán và hoàn tác nhóm theo điều kiện phần dữ liệu chưa bị thay tiếp |
| Chốt dời mốc thế giới | Timeline xác lập mốc, Wiki cập nhật các dữ kiện được xác nhận đi theo, lập mục cần rà | Bản đang thử lưu riêng. Tra bình thường dùng bản chốt. Ghi quyết định chốt và các bên tham gia cùng một ca dùng |
| Sao chép hoặc nhập dự án | Ánh xạ ID, nội dung, quan hệ, mốc, tài nguyên, schema và dữ liệu mô-đun | Kiểm đủ dữ liệu cần nhận trước khi công bố dự án. Ánh xạ và mã nhập được giữ khi thử lại |
| Xuất gói ngữ cảnh | Ghim đúng mốc, lấy mục đã duyệt, lọc phạm vi và dựng nội dung cuối | Xem trước và gói xuất dùng cùng tập dữ liệu đã chọn. Bản xuất lịch sử mở đúng nội dung đã ghim |

Ca dùng điều phối gọi các quy tắc nghiệp vụ do từng bên sở hữu qua cùng ngữ cảnh giao dịch. Phần UI khung tham chiếu cũng gọi API của chủ nội dung. Mọi điểm vào của cùng thao tác dùng lại ca dùng đó để giữ quy tắc, thử lại và hoàn tác nhất quán.

### Schema, sao lưu và tính tương thích

- Schema SQLite, định dạng bộ tệp và phiên bản hợp đồng ngoài tiến trình có phiên bản riêng khi cần. Migration đã giao người dùng giữ nguyên nội dung lịch sử, thay đổi mới thêm migration tiếp.
- Gói dự án và quá trình nhập giữ dữ liệu mô-đun theo phạm vi đã công bố. Tắt UI của Wiki hoặc Timeline vẫn giữ dữ liệu và lịch sử của chúng. Exporter dựa trên schema và danh mục loại bản ghi được hỗ trợ, độc lập với trạng thái màn hình có mở hay không.
- Mỗi mô-đun bổ sung migration, phần dữ liệu của nó trong bộ tệp, ca sao lưu/phục hồi và dữ liệu mẫu cùng tính năng. Kho bảo toàn phần tử chưa hỗ trợ theo chính sách đọc an toàn của 10. Định dạng vượt khả năng được nhận diện trước bước ghi vào kho đang dùng.
- Dọn dữ liệu và tài nguyên xét cả snapshot, mốc đã rà, gói đã xuất, nguồn tham chiếu và lịch sử còn phải mở lại. Chỉ mục và cache có thể dựng lại theo nguồn.
- Sao lưu chụp một mốc nhất quán, công bố bộ mới khi đã kiểm xong. Tạo bù chạy sau khi đã đưa người dùng về vùng viết. Lượt ghi phát sinh sau mốc chụp tiếp tục được đánh dấu chờ cho lượt sau theo 10.

## 7. Tài liệu ngắn cho từng bước và từng phiên

### Nơi ghi sự thật của dự án

| Nội dung | Nguồn chính đề xuất | Cách tránh lệch giữa các nơi |
| --- | --- | --- |
| Phạm vi sản phẩm ban đầu, mô-đun và quyết định đã chốt | Bản 09–14 được đối chiếu tại Bước 0 | Giữ ID/mục nguồn, ngày và phạm vi. Chỉ mở phần liên quan khi triển khai hoặc xem lại quyết định |
| Kiểu dữ liệu/hợp đồng thực thi | Định nghĩa công khai trong lõi và schema tương ứng | Sinh kiểu bridge và tài liệu trường, kiểm lệch trong build |
| Ranh giới và hành vi đang thực hiện của mô-đun | SPEC ngắn ở mô-đun | Ghi bên sở hữu, API, nguồn nghiệp vụ, trạng thái và tiêu chí. Dẫn tới hợp đồng thay vì chép lại kiểu ở nhiều tệp |
| Tình trạng hiện tại và đầu việc kế | Một bản đồ dự án ngắn | Mỗi khả năng có trạng thái, mã việc, commit và bằng chứng. Kết quả chi tiết nằm ở đúng phiếu hoặc báo cáo |
| Quyết định mới thay một quyết định cũ | Một mục quyết định tại nơi sở hữu, được bản đồ dự án dẫn tới | Nêu quyết định bị thay, nơi bị tác động và phạm vi áp dụng. Tái sinh bản trích theo bước khi cần |
| Kết quả từng lần kiểm | Báo cáo của build/việc | Phiếu việc dẫn đến bằng chứng. Tài liệu tổng quan chỉ hiện trạng thái đã xác nhận |

Đề xuất root có AGENTS.md ngắn cho cách bắt đầu, vị trí bản đồ và các ranh giới cần giữ. Sau lần đọc hướng dẫn repo, một phiên thường dùng ba mục.

1. **Bản đồ dự án** để biết commit, stack hiện tại, mô-đun, quyết định đang hiệu lực và chỗ đặt mã.
2. **SPEC của mô-đun đang làm** với đúng phần nghiệp vụ từ 09–14.
3. **Phiếu việc** chứa mục tiêu, ca dùng, phạm vi sửa, hợp đồng liên quan, dữ liệu mẫu và lệnh kiểm.

Các đoạn trích hợp đồng có thể gom vào phiếu hoặc sinh thành bản đọc ngắn, kèm đường dẫn và phiên bản nguồn. Quy mô ba mục là mục tiêu sử dụng thông thường. Khi thay hợp đồng, migration hoặc thành phần UI chung, mở thêm danh sách bên dùng và bộ thử tương ứng.

### Phiếu việc tối thiểu

| Trường | Nội dung cần có |
| --- | --- |
| Mục tiêu | Một kết quả có thể quan sát |
| Căn cứ | Mã nghiệp vụ/RS/DLK, phần SPEC và commit xuất phát |
| Bên sở hữu | Mô-đun chịu trách nhiệm và các bên thực sự phối hợp |
| Phạm vi | Tệp hoặc vùng dự kiến sửa, điểm tích hợp có sẵn |
| Hợp đồng | Đầu vào, kết quả, lỗi, trạng thái, revision và tác động nếu thay đổi |
| UI | Mẫu màn hình, component/biến thể, bàn phím và dữ liệu thử |
| Dữ liệu | Migration/định dạng tệp khi có, nguồn ghi và cách phục hồi |
| Phép đo | Sự kiện hiện có cần dùng hoặc sự kiện cần bổ sung |
| Nghiệm thu | Ca trọng yếu, hồi quy cần chạy, cấu hình và kết quả dự kiến |
| Bàn giao | Commit, kiểm đã chạy, phần còn mở và bước kế tiếp |

Phiếu cho một việc sửa bộ lọc Wiki có thể dẫn đúng SPEC Wiki, API truy vấn và gallery danh sách. Một việc chốt dời mốc sẽ mở cả hợp đồng Timeline–Wiki và ca tương ứng. Số tài liệu đọc tăng theo phạm vi nghiệp vụ thực tế.

## 8. Quy trình mỗi phiên để giảm phần dư và sửa chồng

| Thời điểm | Việc thực hiện | Kết quả |
| --- | --- | --- |
| Bắt đầu | Kiểm nhánh/commit mới nhất, thay đổi đang có và trạng thái build. Đọc bản đồ, SPEC và phiếu việc | Điểm xuất phát và phạm vi hiện tại rõ ràng |
| Trước sửa | Xác định component, kiểu, lệnh và logic có sẵn để dùng lại. Lập danh sách vùng chạm và consumer nếu có đổi hợp đồng | Kế hoạch sửa gọn theo chủ sở hữu |
| Trong phiên | Thực hiện một thay đổi theo ca dùng, nối UI vào trạng thái thật và bổ sung phần đo/kiểm cần cho thay đổi | Có kết quả từng phần kiểm được |
| Khi gặp chỗ chưa đặc tả | Ghi phần thiếu, đối chiếu nguồn liên quan và quyết định theo phạm vi đã được giao. Cập nhật đúng nguồn quyết định khi đã giải quyết | Ý nghĩa nghiệp vụ có căn cứ. Phần chưa xác định tiếp tục có trạng thái rõ |
| Trước kết thúc | Rà diff, mã chết, biến thể component trùng, CSS chồng, đường gọi cũ, mock và phần cấu hình tạm | Một đường thực thi rõ cho hành vi mới |
| Xác nhận | Chạy kiểm biên mô-đun, kiểu/build và ca rủi ro liên quan. Đối chiếu vỏ/ảnh mẫu nếu UI đổi | Bằng chứng phù hợp với phần đã sửa |
| Bàn giao | Ghi trạng thái, quyết định, lệnh kiểm/kết quả, commit và việc kế. Gom thay đổi thành commit/PR có mục tiêu cụ thể | Phiên sau bắt đầu từ trạng thái đã xác nhận |

Các nhánh công việc bắt đầu từ điểm tích hợp mới nhất có liên quan và được cập nhật khi cần. Chuyển thay đổi qua review/cherry-pick có đối chiếu nguồn, đặc biệt khi cùng sửa contract hoặc schema.

### Cách xử lý phần tạm thời

- Adapter mẫu dùng cho catalog/kiểm thử có vị trí và mục đích riêng. Khi nối API thật, gỡ đường mẫu khỏi luồng thực tế tương ứng.
- Nhánh tương thích dữ liệu cũ có phiên bản hỗ trợ, ca kiểm và thời điểm rà lại. Ghi lý do phải giữ.
- Việc phải để lại có mã, nơi sở hữu, ảnh hưởng và việc xử lý tiếp theo. Gắn vào bước cần hoàn thành nó. Tránh một TODO chung không thể quyết định khi nào đóng.
- Khi cần đổi thiết kế đã chọn, cập nhật hợp đồng, consumer liên quan và ca thử trong một thay đổi có phạm vi được liệt kê. Sau khi hoàn tất chuyển đổi, dọn đường cũ và cấu hình thử còn dư.
- Bản hướng dẫn và trạng thái trong repo cập nhật cùng thay đổi tác động đến chúng. Thông tin chỉ dùng để kể lại phiên chuyển vào lịch sử của việc, giữ phần hướng dẫn hiện hành ngắn.

## 9. Các kiểm tra tự động cần có và lúc áp dụng

| Kiểm tra | Có từ | Phát hiện rủi ro cụ thể |
| --- | --- | --- |
| **Biên phụ thuộc** | Khi có các thư mục mô-đun ở Bước 1–3 | Import xuyên nội bộ, vòng phụ thuộc, UI đi thẳng vào SQL, domain dùng Tauri và mô-đun gắn logic vào vỏ |
| **Kiểu hợp đồng và build** | Bridge đầu tiên ở Bước 3 | Rust và TypeScript dùng trường hoặc trạng thái khác nhau. Một module đổi API mà consumer chưa theo |
| **Ghi/khôi phục và revision** | Bước 3–4 | Báo lưu khi chưa đủ điều kiện, ghi nhầm phiên bản, đè thay đổi mới, mất phần đang sửa khi chuyển quyền/lưu lỗi |
| **Bộ tệp và migration** | Bước 5 và mỗi lần thêm loại dữ liệu | Bỏ sót dữ liệu mô-đun, mất ID/mốc/tài nguyên, nhập lại nhân đôi, bộ sao lưu mới lỗi làm mất bộ trước |
| **UI đại diện** | Bước 2 và khi đổi phần liên quan | Bố cục lệch, component trùng, nhãn dài tràn, focus/phím tắt sai, thay component chung làm hỏng nơi khác |
| **Ca độc lập và tích hợp** | Khi mở từng mô-đun ở Bước 7–10 | Mô-đun không cần phụ thuộc mà vẫn đòi mô-đun khác mới mở được (ví dụ Wiki đòi Timeline), bộ đếm phải có màn hình Journey mới chạy, tắt mô-đun gốc làm mất dữ liệu của mô-đun phụ thuộc, một quyền sửa bị nhân đôi, thao tác hai bên chỉ lưu được một nửa |
| **Hiệu năng và hệ đo** | Đường cơ sở từ Bước 3, so ở mốc tích hợp | Khởi động chờ quét toàn kho, một lần gõ kéo nhiều mô-đun chạy, sự kiện lặp/mất và số liệu lệch phiên bản |

Mỗi thay đổi chạy bộ kiểm gần phần sửa, cùng các kiểm nền mà build cần. Đổi hợp đồng hoặc schema mở rộng kiểm tới consumer và các phiên bản dữ liệu được hỗ trợ. Kiểm toàn luồng trước ứng viên beta/phát hành. Chọn ca hồi quy theo lỗi cụ thể đã gặp và những rủi ro trong RS.

### Các ca chống tái diễn cần giữ

| Nhóm | Ca đại diện |
| --- | --- |
| **Thư viện ↔ Studio** | Mở thất bại giữ lịch sử dùng cho Mở gần nhất. Đọc tham chiếu giữ điểm Viết tiếp. Chuyển nháp vào Truyện giữ ID. Duyệt trước/sau theo danh sách nguồn, quay lại giữ trang, bộ lọc và vị trí. [16 · Ca kiểm điều hướng](Lilikan-16-Ban-do-trang-va-dieu-huong.md#ca-kiểm-điều-hướng) |
| **Lưu và sao lưu** | Ngắt trước/sau xác nhận lưu, ngắt khi tạo bộ tệp, tạo bù trong lúc tác giả viết tiếp, nhập bộ tệp cũ vào kho mới hơn |
| **Khung và quyền sửa** | Hai cửa sổ cùng không gian, chuyển quyền khi IME đang tổ hợp, lỗi lưu khi ẩn/đóng, undo và tìm–thay tác động đúng đích. Chỉ báo Đã lưu sau khi tác vụ ghi bền trả thành công. |
| **Bàn phím và hiển thị** | Đóng hộp thoại trả focus về nơi mở. Thử vùng chọn, phông dự phòng, nhãn dài, cửa sổ hẹp và các tỷ lệ Windows theo 04. |
| **Ý tưởng/Wiki độc lập** | Chưa có chương hoặc Timeline vẫn tạo và mở lại được. Gắn một ý ở hai đích. Đổi bí danh giữ các tham chiếu ID |
| **Timeline/neo** | Cảnh có hai phần ở hai chương, các cảnh chồng đoạn, sửa mất neo, tách chương rồi hoàn tác |
| **Nguồn–dịch/mốc ghim** | Bản chính, bản Viết tiếp và bản đã gửi khác nhau. Sửa cùng tên phiên bản vẫn phát hiện cần rà |
| **Hiệu lực/tiết lộ** | Sở hữu khác Đang giữ, mốc đang thử khác đã chốt, giới hạn giữa cảnh lọc cả bí danh/đoạn trích/số kết quả |
| **Bộ đếm** | Phiên qua nửa đêm, dán/undo/gõ IME, một phiên nhiều Doc, chuyển Doc không nhân đôi hoạt động |

Giữ ánh xạ ca này về RS-01–17, KT-ED, KT-NN và DLK ở tài liệu nguồn. Dùng [cổng nghiệm thu của kế hoạch 13](Lilikan-13-Ke-hoach-phat-trien.md#4-nghiệm-thu-và-đo-lường) để chọn nhóm ca theo đợt. Tập trung viết kiểm thử cho quy tắc, biên hợp đồng và lỗi mà một màn hình chạy thử bình thường dễ bỏ sót.

### Theo dõi nợ kỹ thuật bằng dấu hiệu kiểm được

- **Phạm vi sửa mỗi việc** ghi số miền nghiệp vụ và thành phần chung bị chạm. Nhiều miền cùng đổi ở việc vốn cục bộ là tín hiệu cần xem lại ranh giới.
- **Số bên ghi cùng dữ liệu** đối chiếu bảng sở hữu. Một kiểu dữ liệu có một đường nghiệp vụ chịu trách nhiệm ghi.
- **Vòng phụ thuộc và đường truy cập nội bộ** được báo bởi kiểm biên. Xử lý tại điểm phát sinh.
- **Biến thể UI hoặc CSS toàn cục mới** đi kèm lý do và mẫu đại diện. Rà trường hợp có thể dùng lại component hiện có.
- **Phần tạm còn tồn tại** có mã việc, điều kiện dọn và bước kế hoạch phải giải quyết. Báo phần đến hạn trước khi mở tiếp luồng phụ thuộc.
- **Chênh lệch số đo theo build** giữ cùng dữ liệu, cấu hình máy và cách đếm. Mục tiêu hiệu năng theo 12, ngưỡng mẫu báo cáo theo 05. Phiên bản bộ đếm đi cùng lịch sử.

Các dấu hiệu trên dùng để quyết định việc dọn hoặc chỉnh thiết kế. Chúng bổ sung cho kiểm chức năng và khả năng phục hồi của bản thảo.

## 10. Ví dụ phạm vi sửa dự kiến

| Yêu cầu | Vùng sửa chính | Các bên được cập nhật qua hợp đồng |
| --- | --- | --- |
| Đổi bộ lọc hoặc cách sắp danh sách Wiki | Wiki UI và truy vấn thuộc Wiki | Thư viện/Studio tiếp tục dùng cùng API tên và hồ sơ |
| Thêm trường nền cho vật phẩm | Wiki, migration và phần dữ liệu Wiki trong bộ tệp | Consumer chỉ mở rộng khi thực sự dùng trường mới. Snapshot và phục hồi được kiểm theo loại dữ liệu |
| Đổi thứ tự truyện/quyển/chương | Lõi dự án và Thư viện | Timeline và breadcrumb đọc thứ tự từ cùng nguồn |
| Thêm trạng thái duyệt thẻ Ý tưởng | Ideas và dữ liệu/lịch sử tương ứng | Liên kết dùng của Wiki/Studio theo API đã có |
| Chỉnh quy tắc đếm tiếng Việt | Bộ đếm và phiên bản quy tắc, dữ liệu đối chiếu | Editor, Thư viện, Journey đọc cùng kết quả và nhãn đơn vị |
| Thêm kết quả Wiki vào tìm | Search adapter/projector theo hợp đồng Wiki, đăng ký nguồn tìm | UI tìm nhận loại kết quả có khai báo, mở hồ sơ qua định danh |
| Mở Wiki ở khung phụ | Đăng ký bộ giao diện nội dung Wiki vào workspace | Thanh tiêu đề, khóa, focus và lịch sử dùng cùng khung chuẩn |
| Thay kích thước nút toàn app | UI tokens/component và gallery đại diện | Màn hình dùng component nhận cùng thay đổi |
| Tách chương có neo cảnh | Một việc integrations, nghiệp vụ Project/Doc và Timeline | Giao dịch, lịch sử và bộ thử chung cho chính thao tác này |

Số tệp thay đổi phụ thuộc việc cụ thể. Một việc cục bộ có thể sửa nhiều tệp trong cùng mô-đun, gồm logic, UI, migration và ca kiểm của nó. Với thay đổi hợp đồng dùng chung, danh sách consumer được xác định trước và chuyển đổi đầy đủ trong phạm vi được hỗ trợ.

## 11. Website, giấy tờ và các việc chạy cùng

| Trong lúc phát triển | Việc ngoài luồng app | Điểm phối hợp |
| --- | --- | --- |
| Bước 0–3 | Rà tên/quyền mã và dependency, chủ thể dự án, mẫu thử có quyền, nội dung trang giới thiệu và tuyển người thử | Chuyển kết quả về đúng việc chọn thành phần/thiết kế luồng dữ liệu |
| Bước 4–6 | Hướng dẫn, trang tải, hỗ trợ, mô tả dữ liệu rời máy, bản cài/phụ thuộc được kiểm theo 07 và 12 | Hợp đồng phát hành gồm phiên bản, artifact, hệ điều hành, trạng thái hỗ trợ và thông tin tải |
| Beta và thử bán | Chính sách thử, giá, kênh bán, người bán, điều khoản, chứng từ, hỗ trợ/hoàn tiền | Website và app dùng cùng hợp đồng quyền dùng. Thử giao dịch tại môi trường phù hợp theo 14 |
| Trước mở bán | Trọn vòng mua, nhận quyền, đổi máy, hoàn tiền, khôi phục và đọc/xuất khi license có vấn đề | Tách trạng thái quyền dùng khỏi dữ liệu sáng tác, theo chính sách đã chọn |
| Mở rộng mô-đun hoặc nền tảng | Nội dung giới thiệu, giấy phép thành phần mới, trợ giúp, dữ liệu và nghĩa vụ tương ứng | Chỉ nối những khả năng đã có trong bản giao qua hợp đồng phát hành |

Website có chu kỳ phát triển riêng. Nó có thể chia sẻ nhận diện và kiểu dữ liệu phát hành, trong khi UI tác nghiệp và logic viết nằm trong app. Lịch theo hồ sơ 13 là kịch bản nguồn lực. Trình tự kỹ thuật trong tài liệu này được chia tiếp thành phiếu việc có đầu ra.

## 12. Những việc mở đầu khi triển khai

1. **Bước 0** xác định repo, nhánh/commit, baseline build và phần được tái sử dụng. Đối chiếu hiện trạng với 09–14. Ghi các khoảng chưa có bằng chứng.
2. **Bước 1** lập bảng chủ sở hữu, hợp đồng Doc–Chapter–revision/snapshot, đích mở, quyền sửa, bộ tệp và các sự kiện dùng ở luồng đầu.
3. Mở đồng thời **Bước 2 và 3**. UI dùng cùng dữ liệu mẫu, Tiptap dùng cùng mẫu Unicode, Rust thực hiện đúng hợp đồng ghi. Lắp kiểm biên và build từ đầu.
4. **Bước 4** là mốc chứng minh đầu tiên. Người dùng mở nháp, viết, lưu, đóng, Viết tiếp rồi xếp vào truyện với cùng ID. Ghi số đo và kết quả ngắt.
5. Hoàn thành **Bước 5–6** trước khi dùng với bản thảo thật. Khi nền ổn, chọn phiếu cho từng mô-đun theo đồ thị phụ thuộc ở 09.

Một phiếu triển khai nhỏ có thể là “lưu nháp theo revision và mở lại đúng bản” hoặc “hiện trạng thái sao lưu lỗi bằng component chuẩn”. Mỗi phiếu ghi vùng sửa dự kiến và tiêu chí riêng. Bước lớn giữ mục tiêu tích hợp, còn phiên làm việc xử lý phiếu có thể bàn giao.

## 13. Nguồn và phạm vi áp dụng

| Nguồn hiện tại | Vai trò |
| --- | --- |
| [09 · Đặc tả mô-đun](https://chatgpt.com/library?file_id=libfile_7c0f0320950481919c71ce5b200a3033&account_id=personal) | Hành vi mô-đun, hợp đồng chung, ST-01–04 và RS-01–17 |
| [10 · Dữ liệu và trạng thái cần lưu](https://chatgpt.com/library?file_id=libfile_82888a48960c81918325020069402e73&account_id=personal) | SQLite, bộ tệp, sao lưu theo phiên, ID, snapshot, DLK-01–24 và ca nhập/phục hồi |
| [11 · Phân loại dữ liệu và trạng thái](https://chatgpt.com/library?file_id=libfile_f014612270e4819185f3bfeaa5f0ee6c&account_id=personal) | Mức cơ bản/nâng cao, chủ sở hữu và các ca tự quản |
| [12 · Công nghệ và lộ trình nền tảng](https://chatgpt.com/library?file_id=libfile_f40dc7c33d9c81919b3b027520193083&account_id=personal) | Stack đã chốt, lõi Rust dùng lại, Windows và mục tiêu nghiệm thu |
| [13 · Kế hoạch phát triển](https://chatgpt.com/library?file_id=libfile_d9bc8cde34288191ac6b7f9908243bdb&account_id=personal) | Phạm vi phát hành (chưa chia), beta, thị trường và nguồn lực |
| [14 · Phân rã công việc](https://chatgpt.com/library?file_id=libfile_7a34819974a0819192bb3c72bfc1343c&account_id=personal) | PT/WEB/NP, phụ thuộc công việc và mốc phát hành |
| Cuộc trao đổi “Ổn định Altair”, các đoạn ngày 06/11/2026 được tìm lại | Yêu cầu vỏ hoàn chỉnh, dữ liệu mẫu, trạng thái trước đấu dây, giới hạn logic/UI và cách bắt đầu phiên từ mã mới nhất |

Quyết định công nghệ và lưu trữ áp dụng theo các bản 10–12 ngày 19/11/2026. Chi tiết bố cục thư mục, API, bộ kiểm và quy trình phiếu việc ở đây là đề xuất kỹ thuật. Tên cấu trúc và lịch được chốt theo repo khi thực hiện Bước 0. Tài liệu này cung cấp đường triển khai và cách kiểm nợ kỹ thuật, các kết quả mã nguồn cần có báo cáo thực tế theo từng bước.

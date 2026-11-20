# Lilikan · 17 · Thiết kế lưu trữ SQLite và bộ tệp sao lưu

**Đề xuất thiết kế · 19/11/2026**

SQLite giữ bản làm việc của Lilikan. Mỗi bộ tệp sao lưu dựng lại được **một phạm vi sáng tác tại một mốc đã lưu**, gồm cả các bản văn cũ còn cần để mở nguồn dịch, góp ý hoặc bản đã đăng. Cùng một ID được dùng trong SQLite, bộ tệp và lệnh mở của các mô-đun.

Thiết kế này cụ thể hóa danh mục DLK-01–24 thành nhóm bảng, khóa, quyền ghi, quy tắc chọn dữ liệu để sao lưu và ca kiểm thử. Tên bảng, bố trí tệp, cách lưu ảnh và quy tắc giữ thế hệ sao lưu là các đề xuất triển khai. Phạm vi Windows V1 theo tài liệu 12.

## 1. Quyết định kiến trúc

| Thành phần | Cấu trúc đề xuất | Trách nhiệm |
| --- | --- | --- |
| Kho làm việc | Một `workspace.sqlite3` trên máy cho một Thư viện Lilikan | Chứa các truyện, bản thảo rời và mục Dùng chung. Một giao dịch có thể chuyển bản thảo vào truyện hoặc duyệt Ý tưởng vào Wiki mà vẫn giữ ID và các liên kết liên quan. |
| Dữ liệu trên máy | Các nhóm bảng `local_*`, `op_*`, `search_*` và `cache_*` trong cùng SQLite | Tách quyền ghi và quy tắc đóng gói ở cấp nhóm bảng. Giữ Viết tiếp, Gần đây, lịch sử khung, Hành trình viết cá nhân, hàng đợi và chỉ mục. |
| Tài nguyên V1 | Siêu dữ liệu trong `assets`, nội dung nhị phân trong `asset_blobs` của SQLite | Một giao dịch có thể lưu ảnh cùng mốc bản văn. BLOB đọc theo nhu cầu, siêu dữ liệu và truy vấn danh sách tách khỏi byte ảnh. Gói tệp xuất ảnh thành tệp riêng. |
| Bộ tệp dự án | Thư mục UTF-8 có kê khai, chia theo nhóm bản ghi. Có thể đóng ZIP để chuyển máy | Dựng SQLite mới từ nội dung, ID, quan hệ, mốc và tài nguyên nằm trong phạm vi kê khai. |
| Lõi Rust | Dịch vụ dự án, tài liệu, sao lưu và truy vấn qua `rusqlite` | Vỏ Tauri và từng mô-đun gửi lệnh nghiệp vụ vào lõi. Chủ sở hữu dữ liệu chịu trách nhiệm xác thực và ghi. Cùng mô hình lõi dùng được trên desktop và mobile. |

Thư viện có thể chứa nhiều truyện trong một kho SQLite. **Đơn vị sao lưu là phạm vi nội dung**, nên chuyển một truyện chỉ cần bộ tệp của truyện đó và các phụ thuộc được chọn. Tài nguyên đặt trong SQLite ở V1 để giảm số tình huống giao dịch phải phối hợp với hệ tệp. Chi phí dung lượng, lưu và xuất ảnh cần đo trên tập dữ liệu thật. Có thể đổi cách giữ byte ảnh khi cần, qua cùng hợp đồng `asset_id`, mã băm, tham chiếu và định dạng gói.

## 2. Phân loại dữ liệu và phạm vi

### 2.1. Ba câu hỏi độc lập khi thêm bản ghi

| Trục | Giá trị | Ví dụ |
| --- | --- | --- |
| Mức tính năng | **Cơ bản** hoặc **Nâng cao** của mô-đun. Mốc triển khai Windows V1 được ghi riêng | Quan hệ bản dịch thuộc mức cơ bản của Đối chiếu. Windows V1 cần sẵn lớp Doc và mốc, còn luồng Đối chiếu vào đợt của mô-đun. |
| Cách mô-đun sử dụng | **Tự quản** khi mô-đun tạo, sửa, mở được qua lõi. **Chia sẻ liên mô-đun** khi mô-đun khác đọc hoặc gửi lệnh qua hợp đồng | Wiki tự quản hồ sơ. Thư viện đọc nhãn và ID, Timeline gắn ID hồ sơ, Soạn thảo gửi lệnh xác nhận cho bên sở hữu quan hệ. |
| Nơi sở hữu | **Cấp Thư viện** hoặc **thuộc truyện**. Nhánh, quyển và chương thể hiện ngữ cảnh hoặc vị trí theo loại bản ghi | Bản thảo rời thuộc Thư viện. Một Wiki Dùng chung vẫn thuộc Thư viện khi được hai truyện tham chiếu. Chương ngoài quyển vẫn thuộc truyện. |

Tình trạng xuất hiện trong giao diện là một chiều riêng. **Ẩn** điều chỉnh thấy và tìm. **Khóa** điều chỉnh quyền sửa khung. **Tắt** dừng tác vụ mới của tính năng. **Lưu trữ** đổi vòng đời bản ghi. Mỗi thao tác giữ ID và các dấu vết lịch sử theo hợp đồng của bản ghi.

### 2.2. Sở hữu, tham chiếu và sao chép

| Tình huống | Cách lưu | Kết quả |
| --- | --- | --- |
| Bản thảo độc lập | `docs.owner_scope_id` trỏ phạm vi Thư viện. Doc có đầu làm việc riêng | Có thể viết, tìm, Viết tiếp và sao lưu trước khi có truyện. |
| Chương ngoài quyển | Chương thuộc truyện. `chapter_placements.volume_id = NULL` trong nhánh đang xét | Có thứ tự kể trong truyện. Bản gốc và từng bản dịch có Doc riêng. |
| Chương trong quyển | Vị trí của chương mang `volume_id`, khóa sắp xếp và nhánh | Đổi quyển giữ ID chương và Doc. Vị trí của quyển/chương do lõi dự án ghi. |
| Hồ sơ, ý tưởng hoặc Timeline Dùng chung | Bản gốc ở phạm vi Thư viện. Mỗi truyện dùng một `shared_refs` có ngữ cảnh nhánh nếu cần | Cùng ID gốc. Thư viện đọc danh sách nơi tham chiếu. Khi sửa bản gốc, xem phạm vi ảnh hưởng trước. |
| Xếp bản thảo rời vào truyện | Một giao dịch chuyển quyền sở hữu, tiếp nhận mốc và phiên bản làm việc vào nhánh đích, tạo hoặc gắn chương, cập nhật phạm vi chỉ mục | Giữ ID Doc, các mốc, ID đoạn còn hợp lệ và lịch sử theo Doc. Bản ghi hoạt động vẫn giữ phạm vi ở thời điểm viết. Liên kết theo Doc còn dùng được. |
| Tạo bản sao để chỉnh riêng | Cấp ID mới cho đối tượng và các bản ghi thực sự được nhân bản. Ghi `provenance` và ánh xạ các đích nội bộ | Bản sao có lịch sử riêng. Tác giả chọn các tham chiếu Dùng chung tiếp tục trỏ bản gốc. |
| Rẽ nhánh | Tạo `branch_id`, ghim điểm rẽ, ghi các đầu nội dung và trạng thái kế thừa tại đúng điểm đó | Có thể giữ cùng ID logic cho đối tượng kế thừa. Lần sửa sau dùng dữ liệu của nhánh mới. Dữ kiện sau điểm rẽ đi theo lựa chọn mang sang dưới dạng kế hoạch. |

Các liên kết sử dụng có **phạm vi nghiệp vụ của quan hệ**. Ví dụ cùng một ý tưởng cấp Thư viện có thể mang liên kết do truyện A và truyện B ghi, mỗi liên kết có trạng thái riêng. Khi Ý tưởng chung gắn vào Doc rời rồi Doc được xếp vào A, lõi chuyển ngữ cảnh của lượt gắn theo đích. Lệnh chuyển xem trước các liên kết xung đột phạm vi và giữ dấu vết của vị trí cũ. Liên kết trực tiếp từ dữ liệu riêng của A sang B cần thao tác rõ ràng như tạo bản sao hoặc đưa mục phù hợp về Dùng chung.

### 2.3. Vị trí lưu và phạm vi sao lưu

| Lớp | Nội dung | Có trong gói dự án đầy đủ |
| --- | --- | --- |
| Dữ liệu sáng tác | Doc, chương, Wiki, ý tưởng, Timeline, nguồn, neo, nhánh, mốc đã ghim, tiến độ tác phẩm, bản ghi gửi và đăng, tài nguyên | Có, theo phạm vi và độ phủ phụ thuộc của gói. |
| Trạng thái nghiệp vụ cần tiếp tục | Bản chính, mốc làm việc đã ghi bền, quyết định của tác giả, việc **Cần xử lý** do neo mất, mốc **Đang thử** được lưu như dữ liệu nháp | Có. Việc mất neo đi cùng căn cứ. Mốc đang thử mang trạng thái nháp và tra cứu thường dùng mốc đã chốt. |
| Trạng thái làm việc cá nhân | Điểm Viết tiếp, con trỏ, cuộn, Gần đây, bố cục, Khóa, cấu hình máy, vị trí duyệt ý và hàng đợi thẻ | Giữ trên máy. Khi nhập gói vào máy mới, lệnh mở ưu tiên bản chính rồi dùng bản lưu phù hợp trong nhánh nếu chưa đặt bản chính. Mốc làm việc có thể chọn mở trong lịch sử. |
| Hành trình viết cá nhân | Phiên, lượng nhập, ghi chú riêng, mục tiêu, nhật ký thủ công và cột mốc cá nhân | Giữ trên máy. Có thể bổ sung gói cá nhân riêng theo lựa chọn tác giả. Các mốc tiến độ và lần đăng của tác phẩm đi trong gói dự án. |
| Vận hành và dẫn xuất | Lượt nhập và thử lại, tiến độ sao lưu, sự kiện nội bộ, FTS5, cache, số tổng hợp, chẩn đoán kỹ thuật | Hàng đợi, nhật ký và chỉ mục tác vụ được dựng hoặc khởi tạo theo máy. Kê khai gói có mốc chụp và thông tin toàn vẹn cần cho lần nhập. |

## 3. Mô hình SQLite

Tên bảng dưới đây là hợp đồng logic. Các cột chính nhằm xác định khóa, quyền ghi và cách truy vấn. Migration, khóa vật lý và chỉ mục được chốt khi đưa từng nhóm vào triển khai.

### 3.1. Khóa định danh, nội dung và tổ chức truyện

| Bảng | Khóa và trường chính | Quy tắc |
| --- | --- | --- |
| `scopes`, `stories` | `scope_id`, loại thư viện/truyện, `story_id`; truyện có tên, mô tả, thể loại, vòng đời, `cover_asset_id` | Một phạm vi cấp Thư viện trong mỗi kho. Một phạm vi sở hữu cho mỗi truyện. |
| `branches`, `branch_forks` | `branch_id`, `story_id`, `parent_branch_id`, `fork_id`, phạm vi canon, trạng thái. Điểm rẽ giữ mốc kể, đầu nội dung và căn cứ kế thừa | Tạo nhánh chính mặc định khi tạo truyện, kể cả trước khi có giao diện rẽ nhánh. Mục độc lập dùng ngữ cảnh cấp Thư viện. Khi có rẽ nhánh, lưu dữ kiện kế thừa tại điểm rẽ để nhánh mới mở được sau khi nhánh gốc tiếp tục sửa. |
| `volumes`, `chapters` | `volume_id` hoặc `chapter_id`, `story_id`, loại, siêu dữ liệu tổ chức | ID là danh tính. Chương có thể chứa nhiều Doc thuộc các vai trò hoặc ngôn ngữ khác nhau. |
| `volume_placements`, `chapter_placements` | `(branch_id, volume_id)` hoặc `(branch_id, chapter_id)`, `volume_id` tùy chọn ở chương, `sort_key`, trạng thái | Đích và nhánh cùng truyện. Sắp xếp bằng khóa thứ tự ổn định và ID phụ để phá hòa. Đổi vị trí trong giao dịch. |
| `docs`, `chapter_docs` | `doc_id`, `owner_scope_id`, vai trò, tựa, ngôn ngữ BCP 47, vòng đời; `chapter_docs` nối `(branch_id, chapter_id, doc_id)` với vai trò | Doc tồn tại độc lập. Ý tưởng và phần văn Wiki dùng cơ chế Doc theo thành phần. Quan hệ chương–Doc có hiệu lực trong nhánh, kể cả bản dịch. |
| `doc_versions` | `version_id`, `doc_id`, số phiên bản, nhãn, `source_revision_id`, thời điểm | Số duy nhất trong Doc, tên đổi được. Phiên bản mới dùng đúng mốc nguồn của cùng Doc. Bản dịch giữ nguồn dịch qua bảng riêng. |
| `doc_revisions`, `content_blobs` | `revision_id`, `doc_id`, `version_id`, `parent_revision_id` nếu còn giữ, `content_hash`, `schema_version`, thời điểm; blob cấu trúc bất biến | Mỗi lần lưu thực sự thay đổi tạo mốc kỹ thuật. Ghi toàn bộ cấu trúc của một Doc cho mốc có thể mở lại. Dùng chung byte khi nội dung và schema giống nhau. Trình soạn thảo giữ nguyên văn bản và dấu. |
| `doc_version_tips`, `doc_heads` | Một tip theo `(branch_id, doc_id, version_id)`; mỗi Doc theo ngữ cảnh có `main_version_id`, `working_revision_id`, `last_saved_at` | Bản chính đọc tip của phiên bản đã chọn trong ngữ cảnh. Khi chưa chọn, dùng phiên bản mới nhất của ngữ cảnh. Hoạt động ở nhánh khác giữ tip độc lập. |
| `doc_checkpoints`, `revision_pins` | `checkpoint_id`, `revision_id`, loại mốc, thời điểm; pin có mốc, loại nghiệp vụ, ID nguồn tham chiếu | Mốc cuối phiên chỉ về lần lưu chính xác và có thể hiện như v3.2. Mốc tác giả ghim, nguồn tạo phiên bản cần mở lại, nguồn dịch, lượt rà, rẽ nhánh, chia sẻ và đăng có lý do giữ riêng. |
| `assets`, `asset_blobs`, `revision_assets` | `asset_id`, phạm vi, tên hiển thị, MIME, kích thước, `blob_sha256`; byte BLOB theo hash; bảng nối tài nguyên với mốc | ID tài nguyên khác hash byte. Ảnh có mô tả và kích thước trình bày theo vị trí chèn. Bìa, Hồ sơ Wiki, mốc cũ và gói đã xuất giữ tham chiếu tài nguyên tương ứng. |

**Mở đúng bản.** Ví dụ v3 là bản chính, v5 là bản đang viết và mốc v3.2 đã gửi góp ý. Mở thường và tìm mặc định dùng v3. Viết tiếp trên máy dùng v5 và vị trí cục bộ hợp lệ. Lịch sử gửi mở đúng v3.2. Nếu tác giả viết tiếp từ v3.2 sau khi đã có v4, lần sửa đầu tạo v5 với nguồn v3.2. Khi tác giả đặt bản chính mới, cập nhật điểm Viết tiếp của Doc theo hợp đồng 09. Khôi phục nội dung cũ tạo mốc mới với dấu nguồn.

| Tham chiếu cần kiểm | Ràng buộc nghiệp vụ |
| --- | --- |
| `doc_revisions(doc_id, version_id)` → `doc_versions(doc_id, version_id)` | Revision thuộc đúng Doc của phiên bản. Mốc nguồn tạo phiên bản thuộc cùng Doc. |
| `doc_version_tips(branch_id, doc_id, version_id)` → revision | Revision tip thuộc đúng cặp Doc–phiên bản. Có một tip cho mỗi cặp ở mỗi ngữ cảnh. |
| `doc_heads` → bản chính và mốc làm việc | Bản chính trỏ tới một phiên bản có tip ở ngữ cảnh đang mở. Mốc làm việc thuộc Doc đó và là mốc khả dụng trong ngữ cảnh. |
| `doc_checkpoints`, `revision_pins`, `revision_assets` → revision | Mốc được ghim hoặc còn được phục hồi phải mở được đúng payload và tài nguyên đi cùng. |

**Định dạng nội dung.** Mỗi mốc có cây JSON UTF-8 theo tập node/mark Lilikan hỗ trợ trên ProseMirror, cùng phiên bản schema nội dung. Đoạn có ID ổn định trong lịch sử Doc nếu giữ nguyên danh tính đoạn. Mỗi mốc có thể mở độc lập, gồm cả xuống dòng chủ ý, bảng, ảnh, trích dẫn, ký hiệu và phân cảnh. ID ảnh được ghi trong cây và bảng nối được tạo cùng giao dịch. Node của bản mới hơn chỉ mở theo khả năng đọc an toàn và phải giữ nguyên payload khi chuyển tiếp.

**Rút gọn lịch sử.** Luôn giữ các head, tip và mốc cuối phiên thuộc lịch sử được hỗ trợ, cùng toàn bộ mốc đang có pin. Vết nguồn cần đi kèm mỗi mốc đã giữ. Với lần lưu kỹ thuật đủ điều kiện dọn, liên kết cha kỹ thuật đã hết hạn có thể được biểu diễn bằng dấu lịch sử. Nguồn của phiên bản, rẽ nhánh hoặc nghiệp vụ cần mở lại dùng pin. Dọn blob từ tập tham chiếu còn sống trong cả kho, kể cả ảnh chỉ xuất hiện ở một bản đã gửi. Ngưỡng thời gian lưu các lần lưu kỹ thuật là tham số cần đo, khóa sau khi có tập bản văn dài.

### 3.2. Tham chiếu giữa các mô-đun và neo văn bản

| Bảng | Khóa và nội dung | Bên ghi |
| --- | --- | --- |
| `object_catalog` | UUID dùng liên mô-đun, loại, phạm vi sở hữu, tình trạng `present`, `archived` hoặc `external_missing`. Có khóa duy nhất `(object_id, kind)` cho tham chiếu có loại | Lõi qua dịch vụ mô-đun. Bảng chuyên biệt giữ nội dung chính. Mục ngoài gói chỉ có bản ghi tham chiếu tối thiểu. |
| `shared_refs`, `provenance` | Phạm vi/nhánh dùng, ID đích Dùng chung, loại tham chiếu; nguồn sao chép, nhập, duyệt hoặc phiên bản | Lõi và mô-đun theo lệnh sở hữu. Nguồn gốc giữ ID và mốc nếu có. |
| `text_anchors`, `anchor_revisions` | ID neo, vai trò, `doc_id`, `version_id`, `revision_id`, nhánh, ID đoạn, biên, quy ước offset, hai câu biên/trích dẫn và văn cảnh; trạng thái và mốc gắn lại | Dịch vụ neo của lõi ghi theo lệnh của mô-đun sở hữu. Anchor đã ghim mở mốc gốc. Anchor đang dùng có lịch sử gắn lại. |
| `relation_evidence` | `evidence_id`, liên kết đã xác nhận, đối tượng nguồn, mốc hoặc neo, vai trò căn cứ | Mô-đun sở hữu liên kết. Một quan hệ có thể có nhiều căn cứ. |
| `timeline_anchor_issues` | `issue_id`, `branch_id`, Doc, phiên bản, cảnh, phần cảnh, neo cũ, tình trạng xử lý và kết quả gắn lại/chia/gộp | Timeline ghi khi Soạn thảo báo chỉnh chạm vùng neo. Khóa nghiệp vụ theo nhánh–Doc–phiên bản–cảnh–phần cảnh để thử lại an toàn. |

Biên nội dung trao đổi lưu **chỉ số Unicode scalar trong đoạn**, khoảng văn bản tính đầu và loại cuối. Lớp editor chuyển giữa chỉ số này với vị trí ProseMirror/UTF-16. Biên cảnh phủ trọn các đoạn được chọn nên đoạn cuối vẫn thuộc cảnh. Khi chỉnh chạm neo cảnh, giữ neo cũ, đánh dấu Cần xử lý và thử nhận lại bằng hai câu biên theo đúng thứ tự. Trường hợp có nhiều điểm khớp chờ tác giả xác nhận. Các loại neo khác do mô-đun sở hữu quyết định quy tắc gắn lại. Việc có ý nghĩa nghiệp vụ nằm trong gói dự án, còn tác vụ chạy nền xử lý nó lưu trên máy.

### 3.3. Mô-đun, mức và bên ghi

| Mô-đun | Cơ bản · tự quản và phần chia sẻ | Nâng cao · tự quản và phần chia sẻ |
| --- | --- | --- |
| **01 · Thư viện** | Lõi dự án ghi `stories`, vị trí quyển/chương, `shared_refs`. Thư viện đọc đầu Doc, điểm Viết tiếp, Gần đây và nhãn mục Dùng chung. | Bố cục bảng tổng quan lưu cục bộ. Đọc tiến độ, đếm chữ, phiên, phân tích và độ phủ qua dịch vụ dùng chung, theo đúng phạm vi và phiên bản. |
| **02 · Soạn thảo** | Lõi Doc ghi nội dung, mốc, tài nguyên, ngôn ngữ và nhãn đoạn thủ công. Vỏ ghi trạng thái khung và Viết tiếp. Nhận dữ kiện Wiki/Timeline qua ID, phát lệnh xác nhận và thông báo sửa chạm neo. | `local_panes` giữ nhiều khung, vị trí và lịch sử từng khung. `cache_text_analysis` lưu kết quả theo mốc và phiên bản bộ phân tích. Wiki/Ý tưởng/Timeline tiếp tục ghi dữ liệu do mình sở hữu khi chỉnh từ khung phụ. |
| **03 · Ý tưởng** | `ideas(idea_id, doc_id, owner_scope_id, lifecycle)`, `tags`, `idea_tags`. `idea_uses(idea_id, consumer_scope_id, branch_id, target_kind, target_id, usage_state, ...)` giữ một trạng thái cho mỗi đích. Hàng đợi thẻ và vị trí duyệt giữ cục bộ. | Ưu tiên và biến thể lưu ở Ý tưởng. `idea_use_milestones` ghi gieo/thu hoạch, cảnh/đoạn và nguồn theo nhánh. Đọc `wiki_adoptions` để tính đường sử dụng qua Wiki cùng lượt dùng trực tiếp. |
| **04 · Wiki** | `wiki_profiles(profile_id, doc_id, owner_scope_id, lifecycle, visibility)`, `wiki_profile_types`, `wiki_names`, `wiki_attributes`, `wiki_relations`, `wiki_adoptions`. Wiki ghi tên và dữ kiện đã duyệt, liên kết nguồn từ Ý tưởng hoặc Doc. | `wiki_fact_intervals`, `wiki_relation_intervals`, `wiki_claims`, `wiki_beliefs`, `wiki_reveals`. Wiki ghi hiệu lực/tri thức/tiết lộ, đọc mốc đã chốt từ Timeline. |
| **05 · Timeline** | `timelines`, `scenes`, `scene_parts`, `arcs`, `arc_members`, `timeline_mentions`. Cảnh dự kiến tạo được khi thiếu bản văn. Timeline đọc thứ tự chương và ID Wiki khi có. | `world_tracks`, `world_points`, `events`, `event_placements`, `event_constraints`, `event_participants`, `tellings`, `scene_povs` và `timeline_review_items`. Ghi chốt, xem ảnh hưởng, nối mốc với Wiki. Theo dõi lượt lặp, tầng, du hành và nhánh khi tính năng tương ứng được triển khai. |
| **06 · Tìm kiếm** | `search_sources`, `search_fts`, `op_index_jobs`, `local_search_settings`. Đọc bản chính theo phạm vi, bản lưu mới nhất khi chưa đặt bản chính, và tên/bí danh được phép. | Đọc cảnh, POV, Arc, hiện diện, quan hệ Wiki và khoảng hiệu lực. Chỉ mục và kết quả lưu tạm gắn đúng mức truy cập, phiên bản nguồn và quy tắc. Truy vấn gọi dịch vụ dữ kiện thay vì ghi vào kho sáng tác. |
| **07 · Ngôn ngữ & đối chiếu** | `translation_sources` nối từng phiên bản dịch đến Doc/phiên bản/mốc nguồn. Đọc BCP 47 của Doc, tên Wiki đã duyệt và trạng thái hai khung độc lập. | `alignment_groups`, `alignment_members`, `translation_reviews`, `share_packages`, `share_items`, `feedback_items`. Ghim nguồn–đích, ánh xạ tách/gộp và giữ phần ngữ cảnh được duyệt cố định theo người nhận. |
| **08 · Hành trình viết** | `local_writing_sessions`, `local_activity_spans`, `local_session_notes`, `local_milestones`. Kho hoạt động cung cấp dữ liệu từ Soạn thảo. Thư viện đọc tóm tắt cục bộ. | `local_goals`, `local_goal_periods`, `local_manual_activity`. Hai mô-đun đọc `work_progress`, `publication_targets`, `publication_records` do lõi dự án giữ. Tiến độ tác phẩm đóng gói được, chi tiết nhật ký theo máy. |

**Khi mô-đun chưa có.** Bản thảo, Viết tiếp, tìm văn bản và sao lưu dùng được với lõi. Ý tưởng có thể tạo khi chưa có Doc đích. Wiki cơ bản tạo và tra hồ sơ trước cả chương lẫn Timeline. Timeline cơ bản tạo cảnh khi chưa có Wiki hoặc bản văn. Đối chiếu đọc hai bản riêng khi chưa có ánh xạ. Hành trình viết nhận dữ liệu khi bộ đếm được bật. Lõi quyết định lúc sao lưu từ vòng đời phiên làm việc.

### 3.4. Ràng buộc và giao dịch

- UUID chuẩn sinh cục bộ là khóa trao đổi trên tất cả nền tảng. Số chạy, tựa, vị trí và đường dẫn phục vụ hiển thị. Bảo đảm `chapter_placements` cùng truyện với nhánh và quyển. Bảo đảm một revision thuộc đúng Doc và phiên bản bằng khóa ngoại ghép hoặc cơ chế tương đương được kiểm trong giao dịch. Mục cấp Thư viện có khóa duy nhất riêng cho trường hợp nhánh rỗng, cùng quy tắc chống trùng cho các bảng có nhánh tùy chọn.
- Liên kết kiểu cụ thể dùng khóa ngoại đến bảng chuyên biệt. Liên kết nhiều loại dùng `(object_id, kind)` trong danh mục và kiểm loại đầu mút, phạm vi, điều kiện khả dụng. Chỉ nhận trạng thái thiếu cho tham chiếu tùy chọn hoặc được kê khai ngoài phạm vi. Chủ sở hữu, phiên bản–Doc, nội dung và ảnh bắt buộc phải hiện diện để xác nhận gói đầy đủ.
- Quan hệ xác nhận dùng khóa nghiệp vụ theo phạm vi, nhánh, loại, nguồn và đích. Quan hệ có ngữ cảnh thời gian hoặc lượt riêng bổ sung phân biệt ngữ cảnh phù hợp. Bằng chứng gắn nhiều vào cùng quan hệ. Với Ý tưởng, hai lượt có vị trí neo khác nhau có thể giữ hai liên kết. Một lượt gắn lại cùng vị trí dùng liên kết hiện có.
- Một giao dịch nghiệp vụ ghi bản ghi chính, thay đổi phạm vi, các mốc ghim, thao tác xác nhận liên mô-đun, tác vụ chỉ mục và khóa chống trùng nếu lệnh có các thành phần đó. Các ca như duyệt Ý tưởng thành Wiki, tách chương, dời mốc thế giới và nhập cập nhật dùng `op_attempts` với `operation_id` ổn định. Kiểm lại đầu dữ liệu đã xem trước khi commit. Hoàn tác ghi lần thay đổi mới và kiểm các mục đã đổi sau thao tác gốc.
- Mỗi không gian sáng tác có tối đa một quyền sửa hoạt động, cấp lại qua lõi khi khởi động. Các cửa sổ cùng tiến trình dùng chung cơ chế điều phối, nhiều tiến trình mở cùng kho cần cơ chế một tiến trình sở hữu quyền ghi của app. Giữ `base_revision_id` của bản sửa, kiểm trước khi lưu để phát hiện xung đột. Chuyển khung đợi lưu thành công, giữ phần đang sửa nếu lỗi.
- Dùng SQLite cục bộ với WAL, bật `foreign_keys=ON` trên mọi kết nối, đặt chính sách ghi bền `synchronous=FULL` cho kết nối ghi, hàng ghi tuần tự và retry có giới hạn. Ghi mốc, cập nhật Viết tiếp khi phù hợp và đánh dấu chỉ mục trong cùng giao dịch. Báo **Đã lưu trên máy** sau commit thành công. Đóng gói SQLite đã nhận bản sửa WAL phù hợp trước khi phát hành. [SQLite WAL](https://sqlite.org/wal.html) · [SQLite Foreign Keys](https://sqlite.org/foreignkeys.html) · [PRAGMA synchronous](https://sqlite.org/pragma.html#pragma_synchronous)

## 4. Các quan hệ cần giữ ở mức nâng cao

### 4.1. Xảy ra, được kể, được biết

| Trục | Cấu trúc chính | Quy tắc tra |
| --- | --- | --- |
| **Xảy ra trong thế giới** | `events` giữ ID sự kiện. `event_placements` giữ mốc hoặc khoảng, nhánh, dòng và trạng thái thử/chốt. `event_constraints` giữ trước/sau/đồng thời và độ chắc chắn. `world_points` hỗ trợ thời gian tương đối hoặc lịch hư cấu | Tra mốc đã chốt. Hai mốc có thể chưa đủ căn cứ để so thứ tự. Nhân quả dùng quan hệ riêng. Bổ sung lượt, tầng và thứ tự trải nghiệm khi triển khai vòng lặp hoặc du hành. |
| **Được kể** | `scene_parts(scene_id, branch_id, part_order, start_anchor_id, end_anchor_id)` nối cảnh với từng Doc. `tellings` nối cảnh hoặc phần cảnh với sự kiện và POV. `arc_members` nối nhiều–nhiều với cảnh/chương | Một sự kiện có nhiều lần kể. Một cảnh có nhiều phần qua nhiều chương và có thể chồng đoạn. Dời cảnh cập nhật vị trí kể và phạm vi tiết lộ. Vị trí kể được tính từ nhánh, thứ tự chương và đoạn, thay vì ghi số chương vào bản ghi thế giới. |
| **Được biết** | `wiki_claims` giữ mệnh đề, loại thông tin, phạm vi canon và mức xác thực. `wiki_beliefs` giữ người biết/tin, nguồn và thời điểm. `wiki_reveals` giữ phần cụ thể được lộ, đối tượng nhận, cảnh/đoạn, mốc có hiệu lực trong thứ tự kể | Có thể ghi bản chất/vỏ bọc khi chưa có cảnh tiết lộ. Lập mốc theo cuối cảnh theo mặc định của đặc tả, giữ các phần thông tin đã thực sự lộ ở mốc sớm hơn khi tác giả đã ghi và xác nhận. Giới hạn giữa cảnh hai chương vẫn loại phần chưa lộ. |

```mermaid
flowchart TD
  E["Sự kiện"] -->|"đặt tại"| T["Mốc thế giới"]
  C["Cảnh và phần cảnh"] -->|"thuật lại"| E
  C -->|"xếp vào"| N["Thứ tự kể"]
  C -->|"tiết lộ"| Q["Mệnh đề Wiki"]
  Q -->|"được biết hoặc tin"| K["Tri thức theo người"]
```

**Giữ riêng dữ kiện theo cấp.** `timeline_mentions` phân biệt **Có mặt** và **Được nhắc**, có đích chương hoặc cảnh. `event_participants` ghi người tham gia sự kiện. Suy ra danh sách cấp chương từ liên kết ở chương và các phần cảnh tương ứng. Tìm cảnh theo người có mặt cần căn cứ ở cấp cảnh. Với cảnh qua hai chương, dữ kiện cấp cảnh chưa chỉ rõ phần được hiển thị là căn cứ theo cảnh. Có thể ghi rõ phần hoặc neo để truy đúng chương chứa đoạn tương ứng.

### 4.2. Wiki theo mốc và kiểu dữ liệu

- Hồ sơ dùng bảng đa loại. Một thanh kiếm có ý thức giữ **một** ID hồ sơ với hai loại được gắn. Có thể lập hồ sơ cả bộ và từng món cần theo dõi, nối bằng quan hệ thành phần. Tên thật, bí danh và tên theo ngôn ngữ, người dùng hoặc mốc giữ trong `wiki_names`. Tên trùng trả ứng viên theo ID.
- Thuộc tính nền dùng mã thuộc tính và kiểu giá trị, gồm văn bản, số, lựa chọn hoặc ID đối tượng. Trường dùng để truy vấn hoặc kiểm toàn vẹn có cột/bảng riêng. Văn bản tự do và thuộc tính chưa chuẩn hóa có thể dùng Doc hoặc phần mở rộng JSON có phiên bản. Những chi tiết về giọng kể, tiềm văn bản và chức năng cảnh từ tài liệu 02 mở thành dữ liệu có cấu trúc khi có luồng ghi và tra thực tế.
- `wiki_fact_intervals` lưu chủ thể, khóa thuộc tính, giá trị, nhánh/dòng, dạng biên và căn cứ. `wiki_relation_intervals` lưu tương tự theo quan hệ có hướng. Mỗi biên ghi loại **đã biết**, **tiếp diễn đã xác nhận** hoặc **chưa xác định** tùy phía, kèm mốc/quan hệ so với sự kiện nếu có. Khoảng xác định dùng `[bắt đầu, kết thúc)`. Khi tra **trước/sau**, chọn rõ phía của mốc chuyển giao. **Sở hữu**, **đang giữ** và **sử dụng** có mã quan hệ riêng. Chồng mốc của giá trị loại trừ nhau trả Cần đối chiếu kèm nguồn. Chồng mốc của giá trị có thể đồng tồn tại trả các giá trị hợp lệ.
- Mốc bám sự kiện có chế độ theo sự kiện đã xác nhận. Khi chốt dời, Timeline ghi mốc mới và các cập nhật hoặc việc cần rà trong một giao dịch. Wiki đổi kết quả theo mốc đã chốt qua tham chiếu. Mốc đặt độc lập giữ giá trị người dùng đã xác lập và tạo việc rà nếu bị ảnh hưởng. Mốc thử được lưu riêng để tiếp tục chỉnh.
- Tìm tại mốc, có lúc trong khoảng và suốt khoảng dùng đúng nhánh/dòng/lượt/tầng và chứng cứ. Chỗ thiếu dữ liệu hoặc thứ tự chưa suy ra được trả **Chưa xác định**. Trạng thái **Cần gắn lại** giữ nguyên mốc, nguồn và ngữ cảnh đã biết. Số không, chưa có dữ liệu, chờ duyệt và thiếu nguồn dùng mã riêng.

### 4.3. Bản dịch, chia sẻ và đăng

| Bản ghi | Mốc cần giữ | Quy tắc |
| --- | --- | --- |
| `translation_sources` | Phiên bản dịch, Doc/phiên bản/revision nguồn thực sự dùng | Có thể mở hai bản khi thiếu ánh xạ. Báo **Thiếu bản nguồn** nếu mốc nguồn ngoài gói hoặc tạm thời chưa mở được. |
| `alignment_groups`, `alignment_members`, `translation_reviews` | Các thành viên hai phía theo neo/cảnh, cả hai revision lúc rà, phạm vi, tác giả xác nhận | Cho phép tách/gộp đoạn. **Đã rà** là xác nhận. **Cần rà** được tính theo thay đổi của cặp mốc, kể cả lần lưu mới trong cùng phiên bản có tên. |
| `share_packages`, `share_items` | Mốc Doc xuất, phạm vi, đối tượng nhận, giới hạn tiết lộ, bản nội dung/ngữ cảnh đã duyệt và tài nguyên tương ứng | Xem trước và xuất dùng cùng dữ liệu đã chốt. Lưu ảnh chụp phần ngữ cảnh đã duyệt để mở lại đúng kể cả sau khi Wiki đổi tên hoặc bị ẩn. Khi thiếu mốc tiết lộ, tác giả duyệt đích danh ngữ cảnh đưa vào gói. |
| `work_progress`, `publication_records`, `feedback_items` | Chương, nhánh, ngôn ngữ, đích khi áp dụng, mốc nội dung và lúc xác nhận. Góp ý giữ mốc nhận và mốc xử lý | Đã đăng có căn cứ từ bản ghi đăng chính thức. Xuất và gửi đọc thử có bản ghi riêng. Có thể ghi lần đăng đã xác nhận với trạng thái **Chưa xác định bản đã đăng** rồi gắn mốc sau. |

Giới hạn tiết lộ và khả năng hiển thị được thực thi trước khi tạo nhãn, bí danh, đoạn trích, gợi ý, số lượng kết quả và siêu dữ liệu xuất. Gói sao lưu cá nhân theo phạm vi dự án giữ dữ liệu tác giả có quyền mang theo. **Gói chia sẻ theo người nhận** là sản phẩm xuất riêng với phạm vi tiết lộ được duyệt.

## 5. Định dạng bộ tệp sao lưu

### 5.1. Các loại gói

| Loại | Phạm vi | Mục đích |
| --- | --- | --- |
| `project` | Một truyện, nội dung thuộc truyện, các nhánh thuộc phạm vi và các mục Dùng chung cần thiết | Sao lưu theo phiên và xuất thủ công để chuyển hoặc phục hồi truyện. |
| `library_items` | Bản thảo độc lập, Ý tưởng/Wiki/Timeline cấp Thư viện và các bản ghi đi cùng | Sao lưu nội dung trước khi nó được xếp vào một truyện. Lõi theo dõi thay đổi ở phạm vi này và tự chụp khi đóng phạm vi hoặc tạo bù khi mở app. |
| `selection` | Một phần của truyện, hoặc các mục được chọn trong Thư viện | Xuất có xem trước. Kê khai đối tượng đi theo, phần còn thiếu và giới hạn của gói. Đích phụ thuộc có thể được mang theo hoặc đánh dấu ngoài phạm vi nếu hợp đồng cho phép. |

Xuất thủ công cả truyện dùng cùng cấu trúc `project` và ghi sự kiện xuất riêng. Gói đọc thử theo người nhận, Markdown rời và gói chuyển cơ sở dữ liệu cá nhân có luồng riêng. Chúng có mức toàn vẹn và phạm vi dữ liệu khác nhau.

### 5.2. Cây tệp và ánh xạ

```text
project-backup/
  manifest.json
  records/
    core/
      scopes.jsonl
      stories.jsonl
      branches.jsonl
      volumes.jsonl
      chapters.jsonl
      placements.jsonl
    documents/
      docs.jsonl
      versions.jsonl
      revisions.jsonl
      heads.jsonl
      checkpoints.jsonl
      pins.jsonl
    links/
      shared-refs.jsonl
      anchors.jsonl
      evidence.jsonl
      provenance.jsonl
      external-refs.jsonl
    ideas/
    wiki/
    timeline/
    language/
    progress/
    assets.jsonl
  content/
    <doc-id>/
      <revision-id>.json
  assets/
    <sha256>
  readable/
    <doc-id>.md
```

- `manifest.json` kê khai `format_version`, phiên bản schema nguồn để chẩn đoán, phiên bản nội dung và khả năng đọc tối thiểu, `package_id`, loại gói, ID phạm vi/truyện, các mô-đun có dữ liệu, thời điểm UTC và mốc SQLite được chụp. Kê khai các tệp bắt buộc hoặc tùy chọn, byte, SHA-256 và loại bản ghi. Mỗi đường dẫn tương đối có đúng một mục kê khai. Kê khai hash của các tệp dữ liệu. Chính kê khai được kiểm theo schema và các quy tắc đối chiếu nhất quán.
- `records/` chứa từng dòng JSON UTF-8 cho bản ghi nghiệp vụ, theo schema trao đổi công khai và tên trường ổn định. Liên hệ dùng UUID, thứ tự dùng khóa tổ chức, thời gian hệ thống dùng UTC. Múi giờ nghiệp vụ xuất hiện ở bản ghi cần giữ ngày/giờ gốc. Xuất quy mô lớn theo luồng, chia phần theo tên có trong manifest khi một nhóm quá lớn.
- `content/` có một tệp JSON có cấu trúc cho mỗi revision được kê khai. Mỗi bản ghi revision trỏ đúng đường dẫn và hash. Doc có một bản ghi siêu dữ liệu và đủ phiên bản, đầu làm việc, bản chính, mốc cuối phiên được giữ, các mốc ghim và những mốc còn trong lịch sử kỹ thuật được hỗ trợ phục hồi. Nhập giữ nguyên ID và nội dung của mốc.
- `assets/` giữ đúng byte gốc và đặt tên theo SHA-256. `assets.jsonl` nối ID tài nguyên đến hash, MIME, tên và các thuộc tính nghiệp vụ. Gói có một tệp byte cho nhiều ID dùng cùng ảnh. Kiểm mọi ảnh được tham chiếu bởi văn bản còn phục hồi, bìa, Wiki hoặc gói đã xuất.
- `external-refs.jsonl` giữ ID, loại đích, mốc cần mở và lý do ngoài phạm vi. Nhãn gợi nhớ chỉ đi theo khi được phép. Đích thiếu, được kê khai hợp lệ, giữ liên kết để gắn lại sau. Một tệp bắt buộc bị thiếu hoặc sai hash được báo là lỗi toàn vẹn.
- `readable/` có thể kèm Markdown sinh từ bản cấu trúc, để đọc nhanh hoặc trích dẫn. Nội dung nhập phục hồi lấy từ JSON cấu trúc. Thay đổi Markdown rời dùng luồng nhập riêng.

**Ví dụ đường dẫn và bản ghi.** Doc `018f5f4c-4800-7000-8000-000000000101` có một mốc cần giữ ở `content/018f5f4c-4800-7000-8000-000000000101/018f5f4c-4800-7000-8000-000000000301.json`. Phần tương ứng trong `records/documents/revisions.jsonl` là một dòng như sau. Kê khai lưu hash và số byte của tệp. Các tệp bản ghi đầu Doc, mốc ghim và tài nguyên dùng cùng các ID này để nối lại dữ liệu.

```json
{"revision_id":"018f5f4c-4800-7000-8000-000000000301","doc_id":"018f5f4c-4800-7000-8000-000000000101","version_id":"018f5f4c-4800-7000-8000-000000000201","content_schema_version":1,"content_file":"content/018f5f4c-4800-7000-8000-000000000101/018f5f4c-4800-7000-8000-000000000301.json"}
```

### 5.3. Độ phủ của gói và mục Dùng chung

1. Lấy tập gốc từ phạm vi được chọn. Với gói truyện đầy đủ, gồm cả các nhánh, đầu, mốc cần giữ và trạng thái dự án theo tính năng có dữ liệu.
2. Duyệt phụ thuộc theo chiều tham chiếu từ tập gốc, có tập ID/mốc đã thăm. Bao gồm tài nguyên, nguồn phiên bản, mốc ghim, các mục Dùng chung thực sự được tham chiếu và phụ thuộc cần để mở chúng ở phạm vi được phép.
3. Khi gói mang theo một hồ sơ Dùng chung, giữ ID và trạng thái của phần được lấy tại mốc chụp. Các lượt dùng của truyện khác nằm ở phạm vi của truyện đó. Chỉ mang liên kết và dữ kiện được phép cho phạm vi đang đóng gói. Nếu phần bắt buộc nằm ngoài quyền đóng gói, báo phần thiếu và yêu cầu giải quyết trước khi công bố là gói đầy đủ.
4. Với gói chọn một phần, xem trước các đích bên ngoài. Cho thêm mục có quyền, hoặc lưu đích dưới dạng tham chiếu ngoài phạm vi nếu luồng vẫn có thể mở hợp lệ. Khi đưa mục Dùng chung vào thư viện khác, ánh xạ trường sở hữu cấp Thư viện sang phạm vi Thư viện của máy đích. ID mục gốc được giữ.
5. Ghi `coverage` trong kê khai, gồm mốc phạm vi gốc, fingerprint của phụ thuộc cùng revision đã lấy và phiên bản chính sách đóng gói. Khi truyện chưa đổi nhưng một Wiki Dùng chung đã đổi, backup so vết phiên bản phụ thuộc để nhận ra dự án cần chụp lại. Thay đổi ngoài tập phụ thuộc có thể bỏ qua.

## 6. Tự sao lưu, phục hồi và nhập lại

### 6.1. Cách chụp và công bố mốc

| Bước | Trách nhiệm |
| --- | --- |
| **1 · Xác nhận điều kiện** | Cuối phiên lưu thành công rồi kiểm mốc phạm vi và độ phủ. Khi mở lại, cho sửa được trước rồi chạy kiểm và tạo bù trong nền. Sao lưu cả phạm vi cấp Thư viện khi phát hiện nháp rời hoặc mục dùng chung đã đổi. |
| **2 · Chụp nhất quán** | Trong một giao dịch đọc nhất quán, đọc mốc ghi bền, tập đi theo và các revision cần thiết. Dùng cùng ảnh chụp để xuất tất cả bản ghi và asset. Với kho lớn, có thể chụp SQLite tạm bằng Online Backup API rồi lấy mốc và dữ liệu từ chính bản chụp đó để tránh giữ phiên đọc nguồn trong suốt thời gian xuất và kiểm gói. [SQLite Online Backup API](https://sqlite.org/backup.html) |
| **3 · Dựng và kiểm** | Dựng gói ở vùng tạm cùng bên đích. Xác thực schema, ID, kiểu quan hệ, mốc, tệp bắt buộc, kích thước và hash. Đóng/đồng bộ tệp theo cơ chế nền tảng và kiểm thử việc công bố khi mất điện hoặc bị buộc đóng. |
| **4 · Công bố thế hệ** | Chỉ công bố sau khi kiểm thành công. Tạo thế hệ riêng, đánh dấu hoàn tất qua thao tác công bố trên cùng hệ tệp và cập nhật chỉ dấu hiện hành bằng cơ chế thay thế được nghiệm thu trên Windows. Giữ ít nhất bản hợp lệ trước đó trong đề xuất V1. Khi chỉ dấu thiếu hoặc hỏng, duyệt các thế hệ đã công bố và xác thực toàn vẹn trước khi chọn. |
| **5 · Cập nhật trạng thái** | `op_backup_runs` giữ ID lần chụp, đích, `coverage`, kết quả, thời điểm. Cập nhật mốc **Đã sao lưu đến…** sau khi công bố. Nếu app chết giữa công bố và ghi trạng thái, đầu phiên đọc kê khai thế hệ đã công bố để hòa giải. Phần chỉnh sau ảnh chụp vẫn chờ sao lưu tiếp. |

**Mốc ghi bền.** Một bộ đếm tăng đơn điệu trong SQLite được cập nhật cùng giao dịch dữ liệu sáng tác. `scope_heads` ghi mốc cuối của từng phạm vi. Khi lệnh chạm nhiều phạm vi, cập nhật tất cả trong cùng lần ghi. Các phụ thuộc Dùng chung và tài nguyên cũng có dấu thay đổi để kiểm đủ độ phủ. Sau khi nhập sang kho khác, mốc gốc của gói dùng để truy vết. So khác biệt dựa trên ID và dữ liệu, vì số mốc ở hai kho có ý nghĩa trong từng kho.

**Cạnh tranh và lỗi.** Mỗi phạm vi có tối đa một lượt sao lưu đang chạy. Cuối phiên nếu đã có lượt tạo bù, xét lại độ phủ sau khi lượt đó kết thúc và chụp tiếp nếu cần. Khi đích đổi, thiếu dung lượng hoặc ghi lỗi, giữ mốc SQLite và thế hệ hoàn chỉnh gần nhất. Lưu trạng thái Chờ/Đang sao lưu/Sao lưu lỗi để thử lại. Phiên thống kê của Hành trình viết có thể tách theo ngưỡng nghỉ riêng. Dấu **Đã xuất** của lượt thủ công và trạng thái đồng bộ khi có đều dùng đích và mốc riêng.

### 6.2. Nhập gói và xử lý xung đột

1. **Kiểm tra trước khi ghi.** Nhận thư mục hoặc ZIP. Kiểm phiên bản, phạm vi, giới hạn tài nguyên cần giải nén, đường dẫn tương đối và các tệp trong kê khai. Từ chối đường dẫn thoát thư mục, liên kết hệ tệp và đích trùng theo quy tắc tên trên máy. Kiểm ID, khóa, trạng thái bắt buộc, mốc ghim và phụ thuộc. Hiện trước phần thiếu hoặc xung đột. Tương thích định dạng được quyết định bằng schema gói và tính năng có trong gói.
2. **Dựng ở vùng tạm.** Đọc các bản ghi, giữ ID, nạp đối tượng và nội dung trước, sau đó nạp liên kết. Đối chiếu tài nguyên, nguồn dịch, thứ tự và mốc ghim. Kiểm ràng buộc khóa ngoại và kiểm tra nghiệp vụ. Với kho trống, dùng kho đã qua kiểm tra để nhận dự án. Với Thư viện đã có, ghi dữ liệu đã kiểm vào kho đang mở trong giao dịch nhập.
3. **Xử lý ID trùng.** Cùng ID và cùng dữ liệu thì tái sử dụng. Cùng ID nhưng khác nội dung hoặc vị trí thì hiển thị khác biệt và cho giữ SQLite, nhận gói hoặc tạo bản sao. Đề nghị quyết định riêng cho đích Dùng chung đang được nhiều truyện sử dụng. Bất biến nội dung của `revision_id` được giữ. Nếu cùng revision ID mà byte khác, xử lý là xung đột định danh hoặc lỗi toàn vẹn. Khi chấp nhận chỉnh sửa bên ngoài, tạo revision mới qua luồng cập nhật có xem trước và xem lại các mốc ghim.
4. **Chống lặp.** Lưu `import_operation_id`, dấu nhận diện gói, lựa chọn và ánh xạ ID với lần ghi. Thử lại cùng thao tác dùng lại ánh xạ. Gói giống hệt nhập lại dưới dạng cập nhật dùng ID hiện có. Một lệnh tạo bản sao mới có chủ đích tạo lượt nhập khác. Bản sao toàn phạm vi đổi các đích trỏ nội bộ và giữ tham chiếu ngoài theo lựa chọn.
5. **Mở và dựng chỉ mục.** Sau nhập, mở nội dung đã kiểm tra, khởi tạo trạng thái cục bộ theo máy và đưa tác vụ dựng chỉ mục vào hàng đợi. Gói nguồn còn nguyên để thử lại nếu lượt nhập bị ngắt.

Chỉnh tệp bằng công cụ ngoài được đưa vào qua lệnh nhập hoặc cập nhật có xem trước. Với gói đã chỉnh, trình nhập phân biệt sửa có chủ đích với gói sai toàn vẹn. Tác giả xác nhận các mục thay đổi, hệ thống xác thực lại cấu trúc, ID, đích, ảnh và các phần tử được hỗ trợ trước khi ghi. Bản sao lưu đã đóng dấu toàn vẹn được giữ nguyên để phục hồi.

**Nâng cấp định dạng.** Theo dõi riêng phiên bản SQLite, schema từng loại nội dung và phiên bản bộ tệp. Migration SQLite chạy theo thứ tự và ghi kết quả cùng giao dịch phù hợp. Kiểm ràng buộc sau chuyển. Bộ đọc gói cũ chuyển từ schema trao đổi tương ứng sang mô hình hiện hành trước khi nhập. Với gói có tính năng bắt buộc mà app chưa hiểu, yêu cầu bản app tương thích để nhập đầy đủ. Nếu hỗ trợ đọc một phần, giữ nguyên nguồn và báo phần chưa đọc được.

## 7. Cục bộ, vận hành và chỉ mục

| Nhóm bảng | Trường tối thiểu | Hành vi |
| --- | --- | --- |
| `local_resume_points`, `local_panes`, `local_pane_history` | Không gian, nhánh, Doc, phiên bản/mốc, vị trí viết hoặc đọc, vai trò khung, trạng thái khóa và vị trí Quay lại | Điểm theo Doc và theo không gian lưu riêng. Mở đọc tham chiếu chỉ cập nhật lịch sử phù hợp. Mở lại kiểm quyền sửa và khả dụng của neo. |
| `local_activity_events` | ID sự kiện, khóa chống trùng, loại, thời gian, Doc/nhánh, phiên bản và mốc nếu có | Phân biệt mở thành công, lưu có đổi nội dung và đổi vị trí. Tải trước, mở lỗi và ghi lại nội dung giống hệt giữ nguyên thống kê liên quan. |
| `local_settings`, `local_writing_*` | Thiết lập máy và bố cục. Phiên, ngày/múi giờ gốc, khoảng và đơn vị đếm, loại thao tác, mốc nội dung và phạm vi lúc ghi | Phiên nhiều khung giữ một ID. Các báo cáo dùng phiên bản quy tắc đếm. Giữ phạm vi tại lúc viết trong chi tiết, tổng hợp theo ID Doc vào vị trí hiện tại khi thích hợp. |
| `op_attempts`, `op_recovery`, `op_index_jobs`, `op_backup_runs`, `schema_migrations` | Mã thao tác/lượt thử, nguồn–đích, phiên bản, điều kiện trước, trạng thái và mã lỗi | Phục hồi về mốc đã commit. Nếu có cơ chế giữ phần sửa đang chờ, mở dưới dạng bản phục hồi có base revision để so với mốc đã lưu. Việc nền chạy lại an toàn sau khi mở. |
| `search_sources`, `search_fts`, `cache_*` | Nguồn, revision, phạm vi, ID đoạn, ánh xạ về nguyên văn, phiên bản quy tắc | Dựng lại từ dữ liệu gốc. Hàng đợi có thế hệ mục tiêu, chỉ công bố chỉ mục nếu nguồn còn đúng. Khi nguồn, quyền hoặc bản chính đổi, xác thực lại trước khi sinh kết quả. |
| `local_diagnostics` | Phiên bản app/OS, mã tác vụ/lỗi đã làm sạch, thời lượng, quy mô dữ liệu, phiên bản phép đo | Chẩn đoán dùng mã và số đếm. Nội dung bản thảo, clipboard, truy vấn nguyên văn, tên riêng và đường dẫn giữ ngoài hợp đồng đo. |

FTS5 lập chỉ mục theo phân đoạn và dùng các trường tìm có dấu và không dấu. Cấu hình tokenizer `unicode61 remove_diacritics 0` cho phép giữ khác biệt dấu ở trường nguyên dấu. Khóa không dấu được sinh ở lớp Rust, gồm chuẩn hóa Unicode và quy đổi đ/Đ. Giữ ánh xạ về nguyên văn để tô đúng đoạn. Chế độ có dấu là mặc định. Khi tìm không dấu, ưu tiên kết quả khớp dấu. Quyền thấy kết quả lấy từ dữ liệu nghiệp vụ còn hiệu lực, kể cả lúc hàng đợi chưa cập nhật. Với giới hạn tiết lộ, chỗ khớp phải nằm trong phần được phép xem trước khi tạo nhãn, đoạn trích và thống kê. Các chỉ mục nâng cao theo cảnh, quan hệ và hiệu lực phụ thuộc dữ kiện được mô-đun xác nhận. [SQLite FTS5](https://sqlite.org/fts5.html)

Chỉ mục quan hệ ưu tiên các khóa truy vấn thực tế như `(story_id, branch_id, sort_key)`, `(doc_id, version_id, saved_at)`, `(branch_id, relation_kind, target_id)`, phạm vi sở hữu và các đầu mút Wiki theo nhánh/dòng. Tải đầu Doc và vùng làm việc cần thiết khi mở. Chạy cập nhật chỉ mục và phân tích trong nền. Đo trên máy chuẩn của tài liệu 12, gồm mục tiêu khởi động nguội đến lúc viết trong 2 giây và p95 tìm đến nhóm kết quả đầu trong 200 ms trên khoảng 20.000 Doc và 20 triệu từ đã lập chỉ mục.

## 8. Thứ tự triển khai và nghiệm thu

| Đợt | Hợp đồng cần khóa | Điều kiện qua đợt |
| --- | --- | --- |
| **Windows V1 · Nền** | ID, phạm vi, truyện/quyển/chương, Doc/phiên bản/revision, mốc, ảnh theo tính năng hỗ trợ, lưu một khung, Viết tiếp, phục hồi, FTS5, gói và sao lưu | Viết nháp rời, ngắt lúc lưu, mở Viết tiếp, xếp vào truyện giữ ID, sao lưu và dựng kho mới. Thử cả sao lưu nháp ở cấp Thư viện trước khi xếp truyện. Đo trên đoạn tiếng Việt, chương dài và tập lớn. |
| **Mô-đun cơ bản** | Ý tưởng/Wiki độc lập, Timeline kể, neo, sử dụng theo đích, dữ kiện đã xác nhận, phiên cá nhân | Tạo ý, Wiki và cảnh khi chưa có chương. Hai đích sử dụng giữ trạng thái khác nhau. Xác nhận lặp có một quan hệ, nhiều căn cứ. Một cảnh qua hai chương giữ ID khi tách/chuyển. |
| **Liên kết, đối chiếu và trao đổi** | Duyệt ý vào Wiki, nguồn dịch, rà theo mốc, tiến độ, gói duyệt và lần đăng | Nguồn dịch v1 được sửa trong cùng phiên bản. Lượt rà gốc vẫn mở đúng và bản cần rà được nhận diện. Bản đã đăng v1 và bản cập nhật v2 giữ riêng theo ngôn ngữ và nơi đăng. |
| **Nâng cao theo mốc** | Dòng thế giới, hiệu lực Wiki, tìm cảnh/khoảng, tiết lộ và tri thức | Một trận chiến có hai lần kể. Dời cảnh giữ mốc thế giới. Trả thanh kiếm đổi người giữ ở đúng biên. Giới hạn giữa cảnh hai chương chỉ cho thấy dữ kiện đã được xác nhận lộ đến mốc đó. |
| **Mở rộng** | Nhánh và điểm rẽ, lượt lặp, tầng, lịch sử phức tạp, nhập hàng loạt, Git/đồng bộ, AI theo đợt riêng | Rẽ giữa cảnh giữ phần được kế thừa và trạng thái tại điểm rẽ. Vòng lặp cùng ngày vẫn tra đúng lượt. AI chỉ đi qua quyền, phạm vi, phiên bản đích và thao tác duyệt trước khi ghi. |

### Ca kiểm phục hồi bắt buộc

| Ca | Đối chiếu sau thao tác |
| --- | --- |
| Ngắt trước và sau commit SQLite | Trước commit mở lại mốc đã xác nhận trước đó. Sau commit mở đúng mốc mới và tác vụ chỉ mục còn xử lý được. |
| Ngắt trong khi dựng hoặc vừa công bố gói | Bản hợp lệ trước đó còn nhập được. Sau mở lại, đối chiếu kê khai và tạo bù đến mốc cần thiết. |
| Tạo bù trong lúc tiếp tục viết | Gói phản ánh cùng một mốc chụp. Revision mới hơn được ghi bền và vẫn hiện chờ sao lưu. |
| SQLite → gói → SQLite mới | So bộ ID, cấu trúc bản văn, quan hệ, mốc đầu/ghim, tài nguyên và dấu nguồn. Kiểm mở được bản chính, bản làm việc và các đích đã gửi như đặc tả. |
| Mục Dùng chung đổi sau lần sao lưu | Các truyện phụ thuộc được đánh dấu có thay đổi để chụp lại. Gói của A mang đúng mục chung cần dùng và phạm vi của A. |
| Bản sao, nhập lặp, gián đoạn và trùng ID | Tái dùng cùng dữ liệu. Lần thử lại giữ ánh xạ. Xem trước cập nhật vào SQLite đang có trước khi áp dụng lựa chọn. |
| Kho khác phiên bản và khác nền tảng | Nâng cấp có thể thử lại nếu ngắt. Gói duy trì được khả năng đọc hợp lệ, hồ sơ cục bộ vẫn theo máy. Trước khi mở nền tảng tiếp theo, thử vòng chuyển qua hai nền tảng theo tài liệu 12. |

## Phụ lục · Đối chiếu danh mục DLK-01–24

| Mã | Nhóm lưu hoặc đích trao đổi |
| --- | --- |
| DLK-01 | `scopes`, `stories`, `volumes`, `chapters`, `*_placements` · Gói dự án |
| DLK-02 | `docs`, `content_blobs` · Nội dung JSON theo mốc |
| DLK-03 | `doc_versions`, `doc_revisions`, `doc_heads`, `doc_version_tips`, `doc_checkpoints`, `revision_pins` · Gói dự án |
| DLK-04 | `assets`, `asset_blobs`, `revision_assets` · Siêu dữ liệu và tệp ảnh |
| DLK-05 | `ideas`, `idea_uses`, `tags`, `wiki_adoptions` · Gói dự án theo phạm vi |
| DLK-06 | Doc ghi chú/dàn ý, tham chiếu đích, bản ghi quyết định và việc rà khi mô-đun hỗ trợ · Gói dự án |
| DLK-07 | `wiki_profiles`, `wiki_profile_types`, `wiki_names`, `wiki_attributes` · Gói dự án |
| DLK-08 | `wiki_relations`, quan hệ Timeline, `text_anchors`, `relation_evidence` · Gói dự án |
| DLK-09 | `scenes`, `scene_parts`, `arcs`, `arc_members`, `timeline_anchor_issues` · Gói dự án |
| DLK-10 | `world_tracks`, `world_points`, `event_placements`, `event_constraints`, `tellings` · Gói dự án |
| DLK-11 | `wiki_fact_intervals`, `wiki_relation_intervals` · Gói dự án |
| DLK-12 | `wiki_claims`, `wiki_beliefs`, `wiki_reveals` · Gói dự án, xuất theo người nhận có giới hạn riêng |
| DLK-13 | `provenance`, `branches`, tham chiếu điểm rẽ, dòng/lượt/tầng · Gói dự án |
| DLK-14 | BCP 47 trên Doc/đoạn, `translation_sources`, `translation_reviews`, ánh xạ và tên đã duyệt · Gói dự án |
| DLK-15 | `work_progress`, `publication_targets`, `publication_records` · Gói dự án |
| DLK-16 | `share_packages`, `share_items`, `feedback_items` · Gói dự án giữ mốc, gói chia sẻ giữ phần đã duyệt |
| DLK-17 | `local_resume_points`, `local_activity_events`, `local_panes` · Cục bộ |
| DLK-18 | `local_settings` và cấu hình xem từng mô-đun · Cục bộ. Quy ước đã xác nhận của truyện đi cùng truyện |
| DLK-19 | `local_writing_sessions`, `local_activity_spans`, ghi chú, mục tiêu và lịch sử kỳ · Cá nhân cục bộ |
| DLK-20 | `op_attempts`, `op_recovery`, `op_index_jobs`, mốc giao dịch · Vận hành |
| DLK-21 | `op_backup_runs`, mã lượt nhập, lịch sử migration và manifest gói · Vận hành và trao đổi |
| DLK-22 | `search_fts`, `search_sources`, `cache_text_analysis` · Dựng lại. Nhãn thủ công đi cùng Doc |
| DLK-23 | `local_diagnostics` · Kỹ thuật cục bộ |
| DLK-24 | Tiện ích AI theo đợt riêng. Đề xuất áp dụng đi qua lệnh sở hữu với văn bản và mốc đích. Quyền công cụ, cấu hình kết nối và chính sách giữ hội thoại được thiết kế trong đợt tích hợp |

### Tài liệu nền

- [02 · Thuộc tính và quan hệ trong truyện](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal)
- [09 · Đặc tả tám mô-đun](https://chatgpt.com/library?file_id=libfile_7c0f0320950481919c71ce5b200a3033&account_id=personal)
- [10 · Dữ liệu và trạng thái cần lưu](https://chatgpt.com/library?file_id=libfile_82888a48960c81918325020069402e73&account_id=personal)
- [11 · Phân loại dữ liệu và trạng thái](https://chatgpt.com/library?file_id=libfile_f014612270e4819185f3bfeaa5f0ee6c&account_id=personal)
- [12 · Công nghệ và lộ trình nền tảng](https://chatgpt.com/library?file_id=libfile_f40dc7c33d9c81919b3b027520193083&account_id=personal)

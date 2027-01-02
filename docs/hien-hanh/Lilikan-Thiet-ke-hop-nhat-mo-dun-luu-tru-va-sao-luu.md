# Lilikan · Thiết kế hợp nhất mô-đun, lưu trữ và sao lưu

**Bản hợp nhất ngày 20/11/2026**

Mỗi Thư viện dùng một kho SQLite nghiệp vụ và một kho tài nguyên theo hash. Tám mô-đun dùng chung định danh, quyền và giao dịch của lõi. Chỉ mục và chẩn đoán có kho riêng. Các chế độ Tắt, Cơ bản và Nâng cao xác định lệnh và tác vụ khả dụng tại từng phạm vi. Gói phục hồi lấy dữ liệu có thẩm quyền theo mốc và phạm vi đã chọn. [Biên bản quyết định 20/11](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Phương án xử lý 20 mục](https://chatgpt.com/library?file_id=libfile_92c3fa33f1248191840a0177906870ab&account_id=personal)

Các nhóm bảng mô tả hợp đồng DDL. Migration, thời hạn giữ, kích thước lô và ngưỡng hiệu năng đi qua bộ kiểm Windows trước khi phát hành. Hợp đồng đo dùng lại đầu Doc, điểm Viết tiếp, dấu chỉ mục và biên nhận. §8 giữ căn cứ từ kiểm kê và chỉ số 05.

## 1. Quyết định thiết kế

| Phần | Thiết kế đề xuất |
| --- | --- |
| **Nguồn dữ liệu** | `workspace.sqlite3` giữ dữ liệu nghiệp vụ, cấu hình cục bộ cần lưu và trạng thái phục hồi. Lõi Rust là nơi điều phối ghi. |
| **Dữ liệu dựng lại** | `index.sqlite3` chứa FTS5, ánh xạ kết quả và cache được chọn. App tạo kho này khi cần. Có thể dựng lại từ SQLite nghiệp vụ. |
| **Chẩn đoán kỹ thuật** | `diagnostics.sqlite3` là kho tùy chọn ở vùng dữ liệu ứng dụng trên máy. Nhận số liệu theo lô, có giới hạn giữ. Lưu bản thảo, mở lại và phục hồi dùng các mốc nghiệp vụ trong `workspace.sqlite3`. |
| **Nội dung và ảnh** | Văn bản theo mốc lưu dưới dạng JSON có cấu trúc, nén độc lập và dùng lại khi cùng nội dung. SQLite giữ ID tài nguyên và hash. Hệ tệp giữ byte ảnh bất biến theo hash. |
| **Lịch sử** | Bản chính, bản đang viết và mốc đã ghim có đích riêng. Lịch sử tự lưu và mốc phiên tự động có chính sách giới hạn. Mốc nghiệp vụ còn được tham chiếu được bảo toàn. |
| **Sao lưu** | Nền giao gói Truyện hoặc mục cấp Thư viện. Định dạng dùng chung cho gói Toàn Thư viện. Mỗi revision có ID và hash. Blob và ảnh trùng nội dung được ghi một lần. |
| **Cấu hình** | Truyện nhận bộ mặc định Thư viện lúc tạo. Quyển kế thừa Truyện và có thể chọn mức riêng. Lưu lựa chọn nghiệp vụ cùng phạm vi gói. Lõi kiểm quyền, nguồn và mức theo từng lệnh. |
| **Phát hành** | Phạm vi chưa chia (02/12). Phần nền và mô-đun theo [09](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun); mỗi mô-đun có nhóm bảng, bộ đọc, ghi gói và migration riêng, khóa ngoại chỉ tới bảng nền. |

## 2. Phân lớp dữ liệu và phạm vi

### 2.1. Nơi giữ và phạm vi đóng gói

| Loại | Nơi giữ | Ví dụ | Trong gói dự án |
| --- | --- | --- | --- |
| **Nghiệp vụ có thẩm quyền** | SQLite nghiệp vụ và kho byte tài nguyên | Doc, Chương, Wiki, Timeline, Ý tưởng, liên kết, neo, cấu hình nghiệp vụ theo phạm vi, ngoại lệ có căn cứ, tiến độ, lần đăng và nội dung đã gửi | Có, theo phạm vi và lịch sử được kê khai. Gói phục hồi mang cả byte cần mở trong phạm vi. |
| **Làm việc cục bộ** | Bảng cục bộ trong `workspace.sqlite3` | Viết tiếp, lịch sử mở, bố cục, hiển thị, điều khiển vận hành trên máy | Theo máy. Tùy chọn cá nhân có thể chuyển qua gói riêng khi có tính năng. |
| **Nhật ký tác giả** | Tệp riêng `journal.sqlite3` (cập nhật 02/12): bộ ghi phiên thuộc nền N6, bảng `journey_*` thuộc Hành trình viết | Phiên, số chữ, thời lượng, mục tiêu và ghi thủ công | Theo máy, sao lưu thành tệp riêng, không vào gói chia sẻ. Tác giả có thể xuất riêng phần lịch sử của mình. |
| **Vận hành có thể phục hồi** | Bảng cục bộ do lõi sở hữu trong `workspace.sqlite3` | Mốc ghi bền, độ phủ sao lưu, biên nhận nhập, công việc cần bắt kịp | Khởi tạo ở máy đích. Kê khai gói mang mốc đã chụp và thông tin toàn vẹn. |
| **Điều phối khi đang chạy** | Lõi Rust và editor, theo đúng trách nhiệm | Quyền sửa khung, trạng thái nhập IME, lượt tìm, tiến trình tác vụ đang giữ tài nguyên | Khởi tạo khi mở. Quyền sửa được cấp lại sau kiểm tra đích. |
| **Dẫn xuất** | Tính khi cần hoặc cache theo mốc nguồn | FTS, nhãn “Cần rà”, kho chương, mức tiết lộ tại mốc đang xem, số tổng hợp | Dựng lại. Xác nhận rà và phần nội dung đã duyệt để gửi là bản ghi nghiệp vụ. |
| **Chẩn đoán kỹ thuật** | Bộ nhớ và `diagnostics.sqlite3` nếu ghi nhận được bật | Mốc sẵn sàng, mã kết quả, thời lượng, số mục, mã lỗi cho phép | Theo máy. Gói báo lỗi có phạm vi tự chọn và xem trước riêng. |
| **Kê khai và trao đổi gói** | Manifest, bản ghi trao đổi và dữ liệu tạm của bộ xuất | Phiên bản định dạng, phạm vi, mốc chụp và hash lô | Sinh theo từng gói từ dữ liệu được phép mang đi. |

**Cơ bản/Nâng cao**, **tự quản/chia sẻ**, **phạm vi sở hữu** và **loại dữ liệu cần lưu** là các đặc tính độc lập. Ví dụ, hồ sơ Wiki Cơ bản được Wiki tự quản. Timeline có thể đọc ID hồ sơ. Hồ sơ đó có thể thuộc truyện A hoặc thuộc mục Dùng chung của Thư viện. Trạng thái chi tiết theo mốc là khả năng Nâng cao.

### 2.2. Định danh, phạm vi và dữ liệu Dùng chung

| Quy tắc | Cách áp dụng |
| --- | --- |
| **ID duy nhất và ổn định** | Dùng UUID chuẩn khi trao đổi. Lưu UUID dưới dạng BLOB 16 byte ở SQLite, kiểm độ dài tại biên. Các bảng nhiều liên kết dùng khóa ghép có ý nghĩa nghiệp vụ. Số chương, tựa và đường dẫn phục vụ tổ chức và hiển thị. |
| **Phạm vi sở hữu** | `scopes` có một phạm vi Thư viện và một phạm vi cho mỗi Truyện. Truyện dùng ID phạm vi Truyện. Quyển thuộc Truyện cha và có thể tổ chức Doc, Chương, Wiki, Timeline và Ý tưởng theo Quyển. Vị trí hoặc quan hệ của từng mô-đun giữ Quyển nếu cần. Bản thảo độc lập và Dùng chung có thể thuộc Thư viện. |
| **Ngữ cảnh của bản ghi** | `contexts` có một ngữ cảnh Thư viện và một ngữ cảnh cho mỗi nhánh của một Truyện. Truyện mới có nhánh chính. Khóa nghiệp vụ phân biệt nhánh dùng `context_id`. Quyển là nút tổ chức và cấu hình dưới Truyện. Bố cục cửa sổ theo không gian làm việc trên máy. |
| **Đầu mút liên mô-đun** | `objects` chỉ đăng ký những đối tượng cần được tham chiếu theo nhiều loại. Giữ ID, loại, chủ sở hữu và tình trạng bản ghi hiện diện/thiếu ngoài phạm vi/dấu đối tượng đã dọn khi cần. Bảng mô-đun giữ nội dung và vòng đời của nó. Trường sở hữu được suy qua `objects` hoặc đối tượng cha. Mốc, đoạn và tác vụ dùng khóa chuyên biệt. |
| **Tham chiếu Dùng chung** | `scope_shared_refs` ghi quan hệ của phạm vi dùng với bản gốc. Nhiều liên kết nghiệp vụ có thể dùng cùng đích, mỗi liên kết giữ ý nghĩa và căn cứ riêng. Quyền thấy dữ liệu được kiểm theo phạm vi dùng và tình trạng của bản gốc. |
| **Dời, sao chép và rẽ** | Dời giữ ID và lịch sử. Bản sao độc lập có ID mới và ghi nguồn. Nhánh giữ ID đối tượng khi kế thừa cùng đối tượng, với đầu nội dung và trạng thái riêng. |

Một ý tưởng chung có thể **Đã dùng ở A** và **Dự định dùng ở B**. Quan hệ sử dụng mang phạm vi tiêu thụ. Mức vòng đời của ý và tình trạng khả dụng của đích đọc từ các bản ghi sở hữu tương ứng. Khi chuyển một bản thảo rời vào truyện, cập nhật nơi sở hữu và các liên kết hiện hành hợp lệ trong một giao dịch. Lịch sử giữ lại ngữ cảnh tại lúc tác giả thực hiện công việc.

### 2.3. Vị trí Doc và lệnh tái sử dụng

| Quan hệ | Khóa và bất biến nghiệp vụ |
|---|---|
| `doc_placements` | `(context_id, doc_id)`, phạm vi, `volume_id` nếu có và khóa sắp xếp. Dùng cho bản thảo và tư liệu Doc đặt trực tiếp tại Thư viện, Truyện hoặc Quyển |
| `chapter_placements` | `(context_id, chapter_id)`, Truyện, Quyển tùy chọn và khóa thứ tự kể |
| `chapter_docs` | Quan hệ theo ngữ cảnh, Chapter và Doc với vai trò, thứ tự. Một Doc cấu thành tối đa một Chapter trong nhánh. Một Chapter có thể gồm nhiều Doc và ngôn ngữ |
| Tag, bộ lọc, liên kết | Doc có thể hiện ở nhiều danh sách, với cùng ID. Danh mục xếp tay khi được giao dùng quan hệ thành viên nhiều–nhiều |
| Tư liệu và ảnh | Doc dùng kiểu hoặc tag theo ngữ cảnh. Ảnh độc lập dùng quan hệ tổ chức tài nguyên. Ảnh nhúng giữ vị trí và tham chiếu trong revision của Doc |

Thêm Quyển tạo bản ghi Quyển dưới Truyện cha và giữ vị trí của các Chương hiện có. Gom Chương ngoài Quyển vào Quyển đã có hoặc Quyển mới dùng cùng giao dịch dời nhóm ở §5.5. Nếu tạo Quyển mới trong lệnh gom, việc tạo và dời cùng thuộc một lượt ghi và hoàn tác.

Lõi dự án kiểm một vị trí chính qua hai đường Doc trực tiếp và Doc trong Chương. Ràng buộc khóa ghép kiểm Quyển, nhánh và chủ sở hữu cùng Truyện phù hợp. Lõi Doc quản lý nội dung. Khi **Tạo chương từ bản thảo**, lõi tạo Chapter, ghi vị trí và quan hệ `chapter_docs`, giữ chính Doc và revision trong cùng giao dịch. Làm mới đầu, vị trí Viết tiếp và dấu nguồn theo quan hệ đã ghi. Nhập kho cũ lấy vị trí từ cấu trúc hiện có. Nếu có nhiều vị trí chính cạnh tranh, giữ dữ liệu và đưa mục vào ca rà chuyển đổi.

**Dời/Cắt** cập nhật vị trí, giữ ID và lịch sử. Khi đổi chủ sở hữu, kiểm quyền và quan hệ của nơi đi, đến rồi ghi dấu nguồn hai bên. Nếu Doc còn vị trí chính phải giữ ở nhánh của Truyện nguồn, dùng Sao chép hoặc Tham chiếu. **Sao chép** cấp ID mới, tạo đầu từ revision đã chọn và ghi dấu nguồn. **Liên kết trích dẫn** giữ đầu mút, loại và ngữ cảnh. Tham chiếu toàn Doc mặc định mở bản chính hiện hành. Tác giả có thể ghim revision. Trích vùng văn bản ghim revision và neo. Tham chiếu cả cảnh dùng Scene ID. Trích nguyên văn của cảnh dùng phần có neo. Nguồn đã lưu trữ mở qua lịch sử theo quyền, đầu mút thiếu có trạng thái và lối chọn nguồn.

Một dự án thế giới có quyền sở hữu riêng dùng Truyện có 0 Chapter. Cảnh dự kiến có thể nằm trong Quyển của Truyện đó. Kho dữ liệu dành cho nhiều Truyện dùng phạm vi Dùng chung, với quan hệ tham chiếu đúng quyền. Khi dọn một tài nguyên khỏi danh mục, kho tài nguyên xét mọi lần nhúng, lần đăng và mốc ghim trước khi dọn byte.

<a id="vi-tri-cong-cu-theo-quyen"></a>

### 2.4. Vị trí Ý tưởng, Wiki và cảnh dự kiến theo Quyển

| Đối tượng | Quan hệ logic | Khi chưa xếp Quyển |
|---|---|---|
| Ý tưởng hoặc hồ sơ Wiki của Truyện | Vị trí tùy chọn theo `(context_id, idea_id)` hoặc `(context_id, profile_id)`, trỏ tới `volume_id` | Được duyệt ở phạm vi gốc theo quyền. Bản ghi cũ thiếu vị trí Quyển đi theo đường này |
| Cảnh dự kiến | `scenes(context_id, scene_id)` có `volume_id` tùy chọn cho vị trí lập kế hoạch | Nhóm cảnh dự kiến thuộc ngữ cảnh Truyện hoặc Thư viện, kể cả khi chưa có bản văn |

Ý tưởng và Wiki giữ ID và phạm vi sở hữu trong `objects`. Cảnh lấy Truyện cha từ ngữ cảnh. Chỉ xếp Quyển khi ngữ cảnh, Quyển và chủ sở hữu của mục cùng một Truyện. Kiểm các điều kiện cùng lệnh ghi và khi nhập. Lõi dự án cung cấp quan hệ cha, quyền và ngữ cảnh. Mô-đun sở hữu ghi vị trí của đối tượng.

Danh sách tại Quyển lấy mục đặt ở Quyển và nguồn Truyện cha được phép đọc theo phạm vi hoặc liên kết. Mục dùng chung cấp Thư viện đi qua quan hệ và quyền của `scope_shared_refs`. Kết quả giữ ID gốc và hiện nguồn. Quan hệ dùng ý tưởng, liên kết Wiki và neo đoạn là dữ kiện riêng. Cảnh dự kiến có vị trí lập kế hoạch độc lập với Chương. Nếu phần cảnh được kể ở Quyển khác, lối đọc từ phần cảnh cho biết Quyển nơi đoạn văn được kể. Gói sao lưu lấy vị trí cùng ID, ngữ cảnh và phụ thuộc trong phạm vi đã chọn.

## 3. Ranh giới mô-đun và nhóm bảng

> **Cập nhật 03/12/2026.** Bảng dưới theo sáu phần nền và mười mô-đun, tên bảng theo DDL v0. Danh sách đầy đủ, chủ và cách đóng gói từng bảng ở [Thiết kế SQLite §5](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) và `sqlite/so_chu_so_huu.toml`; DDL ở [`docs/phat-trien/sqlite/`](../phat-trien/sqlite/README.md) là nguồn chính. Bảng mô-đun mang tiền tố mô-đun; bảng nền giữ tên không tiền tố. Bảng theo 8 mô-đun cũ còn xem được ở lịch sử Git của tệp này.

Lõi dùng chung có các dịch vụ dự án, Doc, quan hệ định danh, neo, quyền sửa, nhập–xuất, sao lưu và điều phối tác vụ. Mô-đun gọi lệnh nghiệp vụ và lấy dữ liệu qua hợp đồng đọc có nêu phạm vi, ngữ cảnh, mốc và quyền. Chỉ chủ sở hữu bảng hoặc dịch vụ được giao trách nhiệm ghi mới thay đổi dữ liệu. Với lệnh liên mô-đun, lõi điều phối các bộ ghi trong cùng giao dịch SQLite nghiệp vụ.

Mỗi mô-đun khai báo mã khả năng ổn định, migration, loại bản ghi đóng gói, lệnh, nguồn phụ thuộc và tác vụ dẫn xuất. Tiện ích xuất hiện theo mức đã chọn và khả năng thực tế của từng chức năng. Migration chạy theo phiên bản mã phần mềm. Bật, hạ mức hay tắt trong cùng phiên bản sử dụng cùng bộ bảng.

Trước khi triển khai một nhóm bảng, chủ sở hữu khai báo khóa, kiểu, đơn vị, quy tắc `NULL`, mặc định, giá trị hợp lệ, phạm vi đọc, điều kiện giữ/xóa và các bản ghi được đóng gói. Phiên bản SQLite của ứng dụng, phiên bản schema DB, codec mô-đun trong gói, schema cây Doc và quy tắc đo có vòng đời riêng. Mỗi bước nâng cấp ghi phiên bản đích sau khi kiểm khóa ngoại, bất biến nghiệp vụ và khả năng mở các mốc bắt buộc. Với bước có thay đổi định dạng, lưu một điểm quay lui có thể mở bằng bản app đã công bố. Mục 7.4 quy định biên công bố và kiểm ngắt giữa chừng.

| Phần | Bên ghi và nhóm bảng chính | Tự quản và chia sẻ |
| --- | --- | --- |
| **N1 · Kho và dữ liệu** | `vault_info`, `schema_migrations`, `vault_capabilities`, `objects`, `archive_ops`, `core_events`, `event_consumers`, `provenance`, việc nền `op_*`, sao lưu `backup_publications`, `scope_heads`, byte ảnh `asset_objects`, `import_receipts`, `pkg_foreign_records`, `chapter_notes`. | Sổ đối tượng và vòng đời Lưu trữ cho mọi phần. Sự kiện nền ghi cùng giao dịch; mỗi bên nhận có con trỏ. Giữ nguyên bản ghi gói của mô-đun chưa bật. |
| **N2 · Thư viện và cấu trúc** | `scopes`, `stories`, `contexts`, `volumes`, `chapter_kinds`, `chapters`, `chapter_placements`, `doc_placements`, `chapter_docs`, `scope_shared_refs`, `structure_ops`, `work_progress`, `chapter_status_labels`, Ảnh `asset_items`, `asset_versions`, `asset_uses`, `asset_packs`, hàng đợi `review_queue`. | Cung cấp cấu trúc, thứ tự kể, đánh số theo Truyện, vị trí Doc và nhãn tiến độ. Tùy chọn duyệt thuộc máy. |
| **N3 · Soạn thảo** | `docs`, `format_role_sets`, `text_anchors`, `anchor_revisions`, `relation_evidence`, `doc_notes`, trạng thái làm việc `local_*`. | Viết ở cấu hình tối giản. Phát tín hiệu lưu chính thức và vùng sửa. Gửi lệnh tổ chức tới N2, lệnh Wiki hoặc Timeline tới bên sở hữu. |
| **N4 · Phiên bản và nhánh** | `content_blobs`, `doc_versions`, `doc_revisions`, `doc_checkpoints`, `doc_pins`, `doc_heads`, `branch_meta`, `route_nodes`, `route_flags`, `route_edges`, `route_merges`. | Revision bất biến, bản chính tự động hoặc tự đặt, mốc ghim. Nhánh và tuyến ở Nâng cao. |
| **N5 · Tìm kiếm** | Kho `index.sqlite3`: `search_meta`, `search_sources`, `search_postings` và bảng FTS5. | Đọc văn bản đã lưu; nguồn khác do mô-đun đăng ký. Kết quả trả ID, mốc và vị trí. Dựng lại được. |
| **N6 · Khung và cấu hình** | `module_preferences`, `feature_overrides`, `scope_settings`, `policy_rules`, `kit_applies`, `user_kits`, `local_settings`, `local_keybindings`; bộ ghi phiên `act_*` ở `journal.sqlite3`; `usage.sqlite3`, `diagnostics.sqlite3`. | Bật tắt chỉ ghi cấu hình và một sự kiện. Bộ ghi phiên chạy cả khi tắt Hành trình viết. |
| **M1 · Ý tưởng** | `ideas`, `idea_tags`, `idea_tag_links`, `idea_uses`, `idea_use_milestones`, `idea_placements`. Nội dung dài dùng Doc. | Ý tưởng tạo trước khi có đích. Lượt dùng theo đích, nhánh và mốc gieo–thu hoạch. |
| **M2 · Wiki** | `wiki_profiles`, `wiki_profile_types`, `wiki_sections`, `wiki_attributes`, `wiki_names`, `wiki_sources`, `wiki_citations`, `wiki_text_links`, `wiki_suggestion_marks`, `wiki_chapter_reviews`, `wiki_merges`, `wiki_redirects`, `wiki_adoptions`, `wiki_placements` và danh mục loại, mục. | Hồ sơ nền tự quản. Trả tên, bí danh, thuật ngữ đã duyệt cho bên đọc. |
| **M3 · Quan hệ và thế giới** | `rel_types`, `rel_relations`, `rel_spans`, nơi chốn `rel_adjacency`, `rel_route_costs`, cấp bậc `rel_rank_*`, kỹ năng `rel_skill_*`, `rel_goals`, `rel_commitments`, `rel_inference_marks`. | Cần Wiki. Phần suy ra không lưu, chỉ lưu quyết định. |
| **M4 · Timeline** | `tl_timelines`, `tl_scene_types`, `tl_lanes`, `tl_scenes`, `tl_scene_parts`, `tl_arcs`, `tl_arc_members`, `tl_mentions`, `tl_anchor_issues`. | Có thể lập cảnh chỉ với dàn ý. Đọc ID Doc, thứ tự chương và ID Wiki khi có. |
| **M5 · Lịch và thời gian thế giới** | `cal_calendars`, `cal_levels`, `cal_namings`, `cal_counters`, `cal_regions`, `cal_world_lines`, `cal_scene_times`, `cal_events`, `cal_world_points`, `cal_event_placements`, `cal_tellings`, `cal_recurring`, `cal_travels` và các bảng còn lại của nhóm. | Cần Timeline. Bỏ lịch giữ giá trị gốc, ẩn liên kết. |
| **M6 · Mệnh đề** | `prop_propositions`, `prop_answers`, `prop_participants`, `prop_turns`, `prop_endpoints`, `prop_turn_templates`, `prop_pins`. | Cần Wiki. Lượt luôn có Chương; lượt mất cảnh được đánh dấu. |
| **M7 · Dữ kiện theo mốc** | `moc_fact_states`, `moc_relation_states`, `moc_claims`, `moc_knowledge`, `moc_reveals`, `moc_trials`, `moc_trial_effects`. | Cần Wiki và Timeline. Trả hiệu lực và phạm vi tiết lộ cho Tìm kiếm và gói đối chiếu. |
| **M8 · Hành trình viết** | Ở `journal.sqlite3`: `journey_prefs`, `journey_goals`, `journey_goal_periods`, `journey_milestones`, `journey_pins`, `journey_session_notes`, `journey_manual_entries`. | Đọc phiên từ bộ ghi phiên (N6), tiến độ từ N2 và M9. |
| **M9 · Tiến độ và đăng kỳ** | `pub_targets`, `pub_editions`, `pub_readiness`, `pub_records`, `pub_record_revisions`, `pub_schedule`. | Lần đăng ghim đúng revision tác giả xác nhận. |
| **M10 · Đối chiếu bản dịch** | `tr_sources`, `tr_alignment_groups`, `tr_alignment_members`, `tr_reviews`, `tr_context_packages`, `tr_context_items`, `tr_terms`. | Đọc hai Doc độc lập. Ghi mốc nguồn thực sự dùng và cặp mốc đã rà. |

### Quy tắc cho cấu trúc và liên kết

- Các vị trí và liên kết cấu thành theo §2.3. Bản gốc và bản dịch là các Doc riêng có mã BCP 47. Mỗi vai trò xuất, đăng hoặc mở đọc trỏ đúng Doc và revision thích hợp.
- Các liên kết cố định kiểu dùng khóa ngoại chuyên biệt. Liên kết nhiều kiểu kiểm cặp `(object_id, kind)`, phạm vi và khả năng mở đích. Một liên kết chính thức có thể có nhiều căn cứ. Dùng khóa nghiệp vụ theo phạm vi, nhánh, nguồn, loại và đích. Ý tưởng có thể có nhiều lượt khác vị trí theo quy tắc của nó.
- Việc lõi duyệt Ý tưởng vào Wiki ghi phần đã duyệt, liên kết nguồn và kết quả thao tác trong cùng giao dịch. Tách chương, chuyển Doc vào truyện và chốt mốc cũng kiểm lại đầu nguồn rồi ghi một lần. Khi có thử lại, dùng mã thao tác ổn định và đọc kết quả đã commit.
- Gợi ý tự động được sinh theo dữ liệu đang xem. Xác nhận của tác giả mới tạo quan hệ chính thức. Tag, nhãn đoạn thủ công và các quyết định có ý nghĩa nghiệp vụ thuộc dữ liệu nguồn.
- Lưu trữ hoặc xóa mềm giữ ID, mốc và căn cứ. Danh sách đang dùng và các phép tra áp dụng cả vòng đời lẫn quyền. Gỡ liên kết hiện hành đi qua mô-đun sở hữu, giữ căn cứ lịch sử còn được ghim. Khôi phục kiểm lại phạm vi, quyền và khóa nghiệp vụ trước khi đưa đối tượng về luồng đang dùng. Dọn vật lý sau khi hết điều kiện giữ áp dụng cùng quy tắc với Doc và ảnh ở mục 5. Đầu mút cần nhận ra từ lịch sử hoặc gói chọn phần có thể giữ dấu tối thiểu với ID và loại.

## 4. Cấu hình và chuyển mức

<a id="thiet-lap-theo-pham-vi"></a>

### 4.1. Thiết lập nghiệp vụ, giá trị hiệu lực và tùy chọn máy

Danh mục trong ứng dụng khai mã tính năng, mô-đun, cấp hỗ trợ, mức tối thiểu, lệnh và nguồn bắt buộc. Quy tắc tùy chọn khai mã và phiên bản, đối tượng áp dụng, dữ liệu và bằng chứng cần có. Tận dụng `module_preferences` và `feature_overrides` cho giá trị nghiệp vụ, với khóa phạm vi hoặc Quyển theo loại thiết lập. Policy ghi theo mã quy tắc. Preset cung cấp mặc định ban đầu và lưu phiên bản đã áp để xem trước và hoàn tác. DDL vật lý theo mô-đun cần dùng.

| Cấp | Cách tính và nơi lưu |
|---|---|
| Thư viện | Mặc định hiện hành dùng ở cấp Thư viện và cấp một bộ đã nhận cho Truyện mới |
| Truyện | Lấy bộ đã nhận rồi áp lựa chọn riêng. Áp lại mặc định Thư viện qua xem trước. Đóng gói bộ đã nhận và lựa chọn |
| Quyển | Kế thừa giá trị hiệu lực của Truyện rồi áp lựa chọn của Quyển theo từng khóa. Được nâng/hạ/tắt hoặc bật công cụ khi bản app hỗ trợ. Gói Quyển mang giá trị cha cần để phục hồi đúng hành vi |
| Doc/Chapter | Áp cấu hình tại vị trí tổ chức trong nhánh. Ngoại lệ kiểm tra giữ quy tắc, đối tượng, ngữ cảnh, căn cứ và lý do |
| Máy và phiên | Bố cục, Viết tiếp, hiển thị, thu thập hoạt động cá nhân và chế độ tập trung ở dữ liệu cục bộ. Hoãn lời nhắc theo phiên khi tác giả chọn |

**Quyết định 06/12 (sau duyệt P-C02, làm rõ sau duyệt vòng 2 và 3).** Quyển xếp lớp bộ công cụ chỉ ghi các khóa bộ đó thực sự đặt; khóa vắng tiếp tục kế thừa Truyện. Bỏ một gói thì tính lại từ các nguồn còn hiệu lực, gồm lựa chọn tác giả đã ghim. "Theo cấp trên" của một khóa là giá trị `inherit` trong lệnh đặt mức hiện có: lõi xóa dòng tại phạm vi đó. Thư viện chưa đặt mặc định thì đọc như đang áp Kết hợp, không ghi dòng nào (sửa 25/12 theo A1.2 #88, P-C24; trước đó là chỉ có mức lõi, mọi mô-đun tùy chọn tắt).

- **Phiên bản danh mục bộ công cụ.** v0 chỉ có một danh mục bộ công cụ, nên lần áp đọc lại từ `base/packs/man/pol` đã lưu theo danh mục đang chạy là đủ; không lưu phiên bản hay kết quả đã áp. Khi danh mục có bản 2, phiếu TL thêm cột phiên bản vào `kit_applies` (dòng cũ nhận 1) trước khi đổi danh mục.
- **Bộ đếm mặc định Thư viện.** `defaults_version` là bộ đếm lần đổi mặc định Thư viện, lưu ở `scope_settings` tại đích Thư viện với khóa `cfg.defaults_version` (chủ N6, `danh_muc_ma.toml` [setting.scope]). Thiếu dòng là 0. N6 tăng 1 trong cùng giao dịch với mỗi lần đổi mặc định Thư viện; Truyện mới chụp giá trị hiện tại. Khóa chỉ có nghĩa ở Thư viện, không kế thừa xuống Truyện hay Quyển, không hiện trong cài đặt.
- **Tính năng và mức mô-đun.** Bất biến (17 §4.1, A10 §3 "kết quả là hợp các tính năng"):
  1. Đơn vị lựa chọn là tính năng (`feature_key`). Giá trị một tính năng tại một đích lấy theo thứ tự: lựa chọn ghim tại đích, bộ công cụ áp tại đích (cách viết, gói, tự chỉnh), kế thừa cấp trên, mặc định (tắt, trừ tính năng mức lõi). Ở **Truyện**, cách viết đã áp thay hẳn phần tính năng và mức nhận từ Thư viện lúc tạo: khóa mà bộ không đặt thì tắt, không lùi về bản chụp (chủ dự án chốt 25/12, P-C25). Ở Quyển, khóa vắng vẫn kế thừa Truyện.
  2. Mức mô-đun hiệu lực được suy ra: cao nhất trong mức ghim của mô-đun và mức tối thiểu (`muc` trong danh mục) của các tính năng đang bật thuộc mô-đun; cộng mức Cơ bản cho mô-đun gốc khi một mô-đun phụ thuộc đang bật.
  3. Nâng mức gián tiếp (do bộ công cụ cần một tính năng, do ghim một tính năng, do phụ thuộc) không bật thêm tính năng nào khác của mô-đun đó.
  4. Ghim mô-đun ở mức X là lựa chọn của tác giả cho mọi tính năng của mô-đun có mức ≤ X mà chưa có lựa chọn riêng ở cùng đích.
  5. Ghim tắt mô-đun tắt mọi tính năng của nó, và mô-đun phụ thuộc tắt theo; lựa chọn tính năng đã lưu giữ nguyên để bật lại.
  6. Ở Quyển, chỉ các khóa do nguồn tại Quyển đặt mới khác Truyện; mọi khóa khác kế thừa Truyện từng khóa, kể cả khi bộ công cụ ở Quyển nâng mức mô-đun.
  7. Dòng `module_preferences` hay `feature_overrides` có `pinned = 0` là giá trị do bộ công cụ hoặc mặc định ghi ra, không phải lựa chọn của tác giả: mức mô-đun ở dòng đó chỉ là sàn, tính năng được ghim nâng được lên (bất biến 2, 3). Chỉ dòng `pinned = 1` là lựa chọn của tác giả theo bất biến 4, 5; ghim Tắt chặn tính năng và mô-đun phụ thuộc, bỏ ghim thì các lựa chọn tính năng đã lưu có hiệu lực lại. `inherit` xóa dòng tại đích (thêm sau duyệt vòng 3 P-C02, ca C02-6).
  Ví dụ: Truyện áp `free` không gói; Quyển áp `free` + `pov` → Quyển bật `tl.multi`, Timeline ở Nâng cao, còn `tl.series`, `tl.cal` theo Truyện. Ghim `wiki.prof` rồi bỏ gói `life` → `wiki.prof` bật, Wiki ở Cơ bản, `wiki.cite` theo các nguồn còn lại.

Thiếu giá trị riêng nghĩa là kế thừa. Giữ lựa chọn mà tác giả chủ động cố định. Khi dời Doc, tính lại ở đích. Ngoại lệ cũ chỉ áp nếu khớp phạm vi, ngữ cảnh và căn cứ còn hiệu lực. Cảnh qua nhiều Quyển xét mức can thiệp đủ căn cứ mạnh nhất của các phần thực sự bị tác động. Cấu hình quyết định lệnh được thực hiện, còn lõi kiểm quyền, toàn vẹn, ghi bền và xác nhận thay đổi bản công bố theo thao tác. Tài liệu nghiệp vụ đi cùng gói, cấu hình máy đích điều khiển bố cục và thao tác cá nhân.

| Mức | Hành vi tại phạm vi dùng |
|---|---|
| Tắt | Dừng lệnh mới và việc nền của khả năng. Tới biên an toàn với việc đang chạy. Liên kết hợp lệ mở dữ kiện đã lưu theo quyền |
| Cơ bản | Mở luồng tối thiểu và đọc nguồn Dùng chung đủ điều kiện |
| Nâng cao | Mở phần nâng cao đã chọn và có nguồn cần thiết |

Một Quyển có thể bật Timeline trong khi Truyện tắt Timeline ở cấp Truyện. Quyển tắt Wiki vẫn có thể mở căn cứ đã ghi qua liên kết hợp lệ. Lệnh ghi, gợi ý và phép tra nâng cao xét mức tại chính nơi thực thi. Lệnh sửa gốc Dùng chung kiểm theo nguồn. Wiki tra người giữ kiếm ở mốc thế giới cần Timeline khả dụng trong ngữ cảnh tiêu thụ và mốc đã chốt. P02/P03 hiện giá trị, nguồn và lý do thiếu khả dụng. Tìm văn bản toàn kho, tìm–thay trong Doc và lọc nội bộ có đường đọc riêng. [Hồ sơ sáng tác §3, §6–9](https://chatgpt.com/library?file_id=libfile_558d0762fcb0819189a8c9441466634d&account_id=personal)

### 4.2. Ma trận mô-đun

**Theo danh mục 02/12.** Tắt một mô-đun dừng hoạt động mới, giữ dữ liệu và liên kết đã ghi; mô-đun cần nó tắt theo.

| Mô-đun | Tắt | Cơ bản | Nâng cao |
| --- | --- | --- | --- |
| Ý tưởng | Dừng ghi, duyệt, lượt dùng mới | Ghi, thẻ, vòng đời, lượt dùng theo đích | Gieo, thu hoạch, rà nâng cao |
| Wiki | Dừng chỉnh và gợi ý; Quan hệ, Mệnh đề, Dữ kiện theo mốc tắt theo | Hồ sơ, mục theo nhãn, bí danh, liên kết, gộp | Canon nguồn, hồ sơ dùng chung |
| Quan hệ và thế giới | Dừng ghi quan hệ mới | Quan hệ trực tiếp, gia phả, thang bậc lớn, cây nằm trong | Góc nhìn, P2, sư môn, cai quản, đường đi, suy ra |
| Timeline | Dừng lập cảnh và tác vụ mới; Lịch, Dữ kiện theo mốc tắt theo | Thứ tự kể, Arc, cảnh, neo | Làn góc nhìn, theo đối tượng, phân bổ |
| Lịch và thời gian thế giới | Dừng gắn giờ và lịch mới; giá trị giữ trên thời gian thế giới | Một lịch từ mẫu, giờ cảnh, trục thế giới | Nhiều lịch, sự kiện lặp, thời gian đặc biệt, du hành |
| Mệnh đề | Dừng mệnh đề và lượt mới | Mệnh đề, lượt, đáp án, người tham gia | Điểm kết thúc theo luật, mẫu lượt |
| Dữ kiện theo mốc | Dừng ghi bản ghi theo mốc; hồ sơ mở bản tổng quan | Trạng thái, quan hệ tại mốc | Bản chất, ai biết, tiết lộ, mốc đang thử |
| Hành trình viết | Dừng hiển thị; bộ ghi cá nhân theo thiết lập ở N6 | Phiên, ghi chú, cột mốc | Mục tiêu, xu hướng, chuỗi ngày |
| Tiến độ và đăng kỳ | Dừng ghi lần đăng; nhãn Chương vẫn chọn được | Lần đăng ở một hay nhiều đích, kho chờ đăng theo đích | Edition, lịch đăng |
| Đối chiếu bản dịch | Dừng đối chiếu, rà và gói mới | Mở hai bản, liên kết bản dịch | Ánh xạ, rà theo mốc, gói ngữ cảnh |

Bảng số dưới đây là kiểm kê ban đầu theo 8 mô-đun cũ, giữ để đối chiếu tải.

Các số là nhóm hành vi theo bộ kiểm kê ban đầu, phục vụ đối chiếu tải khi tổ hợp đã đủ tính năng. Hợp đồng hiện hành lấy theo các cột hành vi và ranh giới dữ liệu §3–4.

| Mô-đun | Tắt | Cơ bản | Nâng cao đầy đủ |
| --- | --- | --- | --- |
| Thư viện | Duy trì Cơ bản | **5** · Mở và tổ chức tác phẩm, bản thảo rời, Mở gần nhất | **6** · Tổng quan theo dữ liệu khả dụng |
| Soạn thảo | Duy trì Cơ bản | **11** · Viết, lưu, Viết tiếp, hoàn tác, tìm–thay trong Doc. Hai khung khi Đối chiếu Cơ bản yêu cầu | **14** · Thêm khung thứ ba, phân tích, rà biên tập và lịch sử chi tiết |
| Ý tưởng | **0** · Dừng ghi/duyệt/lượt dùng mới qua mô-đun | **5** · Ghi, tag, vòng đời và lượt dùng theo đích | **6** · Thêm gieo–thu hoạch và lối rà nâng cao |
| Wiki | **0** · Dừng chỉnh qua mô-đun và gợi ý tự động | **3** · Hồ sơ, bí danh, quan hệ, nguồn và thuật ngữ | **9** · Hiệu lực, bản chất, tri thức và tiết lộ |
| Timeline | **0** · Dừng lập lịch và tác vụ Timeline mới | **4** · Thứ tự kể, Arc, cảnh, neo | **9** · Sự kiện, thời gian thế giới, mốc thử/chốt, rà tác động và nhánh trong phạm vi đã thiết kế |
| Tìm kiếm | **0** · Dừng tìm toàn kho và cập nhật FTS theo phạm vi tắt | **3** · Tìm văn bản đã lưu và mở đúng đích | **3** · Thêm tra cảnh, quan hệ và khoảng, dùng cùng các nhóm trạng thái tìm kiếm |
| Ngôn ngữ và đối chiếu | **0** · Dừng đối chiếu, rà và tạo gói ngữ cảnh mới | **1** · Mở hai bản, cuộn độc lập, giữ nguồn | **5** · Ánh xạ, rà theo mốc, chia sẻ và góp ý |
| Hành trình viết | **0** · Dừng ghi cá nhân, lịch sử cục bộ vẫn đọc được | **6** · Phiên, ghi chú, cột mốc và đọc tổng hợp tiến độ | **9** · Mục tiêu, xu hướng và tổng hợp theo nhánh/đích khi có |
| Lõi dùng chung | Luôn hoạt động | **11** · Tính một lần | **11** · Dùng lại cùng lõi |

### 4.3. Các tổ hợp và phụ thuộc

| Cấu hình | Tổng nhóm |
| --- | ---: |
| Tối giản với Thư viện và Soạn thảo Cơ bản | **27** |
| Tối giản có Tìm kiếm Cơ bản | **30** |
| Tám mô-đun Cơ bản | **49** |
| Soạn và tự rà, thêm khung mở rộng và rà bản thảo | **52** |
| Dịch và gửi biên tập, thêm rà dịch, chia sẻ và góp ý | **53** |
| Đăng truyện kỳ, thêm gieo–thu hoạch, mục tiêu/tổng quan và đăng kỳ | **54** |
| Chia sẻ chương theo giới hạn tiết lộ | **55** |
| Thế giới nhiều nhánh, thêm thời gian, hiệu lực, bản chất/tiết lộ và nhánh | **60** |
| Tám mô-đun Nâng cao đầy đủ | **72** |

Năm tổ hợp mẫu tính từ 49 nhóm Cơ bản. Phần nâng cao gồm khung mở rộng (+1), rà bản thảo (+2), gieo–thu hoạch (+1), thời gian thế giới (+4), Wiki theo hiệu lực (+3), bản chất/tiết lộ (+4), nhánh và kế thừa cảnh (+1), rà dịch (+2), chia sẻ/góp ý (+2), mục tiêu/tổng quan (+3) và đăng kỳ (+1). Hai phần Wiki cùng dùng một nhóm ngữ cảnh xem, nên hợp lại có **23 nhóm bổ sung**. Tra theo mốc thế giới cần cả phần Thời gian thế giới. Lọc tiết lộ dùng vị trí kể và dữ kiện Wiki được xác nhận. Gói thủ công vẫn có lối xuất với ngữ cảnh được tác giả duyệt đích danh.

Mốc tham chiếu của kiểm kê ban đầu là **23 nhóm nền** (theo 8 mô-đun cũ). Cấu hình 27–72 là các tổ hợp có đủ mô-đun theo bộ kiểm kê đó. Phạm vi giao dùng §10. Dung lượng và hiệu năng được đo lại theo bản ghi, mốc và tài nguyên thực tế.

### 4.4. Đổi mức an toàn

1. Khi hạ hoặc tắt, kiểm khung đang sửa và lệnh đang chạy. Hoàn tất nhập liệu và ghi bền nếu cần. Nếu nguồn đổi hoặc ghi lỗi, giữ phần đang sửa và quyền tại đích cũ cho đến khi xử lý xong.
2. Dừng việc mới của khả năng đã tắt. Lõi vẫn ghi thay đổi nguồn cần thiết, như mốc Doc, việc chuyển phạm vi và việc dời thứ tự kể. Các ghi nhận ngắn này giúp bật lại sau mà giữ được trạng thái.
3. Khi bật lại, đối chiếu đầu đang dùng với mốc gần nhất đã xử lý. Bắt kịp phần thay đổi theo phạm vi, dựng lại nếu không còn chỉ mục hoặc không thể đối chiếu. Lịch sử đã rà hoặc đã xuất tiếp tục mở đúng mốc đã ghim.
4. Khi bật Nâng cao, xem trước dữ liệu, nguồn và thao tác sẽ thay đổi. Mặc định rà dần trong nền khi Studio sẵn sàng. Cho rà phạm vi đã chọn ngay hoặc chỉ rà thay đổi mới. Cấp lô tạm dừng và tiếp tục theo dấu nguồn. §6.7 quy định độ phủ và việc công bố kết quả.
5. Gói phục hồi mang cấu hình nghiệp vụ và dữ liệu tính năng trong phạm vi, kể cả đang tắt. Máy đích áp tùy chọn hiển thị và nhật ký riêng. Khi nhập Quyển vào Truyện có cấu hình khác, xem trước giá trị kế thừa và cho giữ tương đương ở Quyển hoặc dùng Truyện đích.

## 5. Ghi bền, lịch sử và tài nguyên

### 5.1. Khóa và bản ghi cần thiết

| Nhóm bảng | Khóa hoặc trường chính | Ràng buộc |
| --- | --- | --- |
| `docs`, `doc_versions` | `doc_id`, vai trò, ngôn ngữ; `version_id`, `doc_id`, nhãn, số, mốc nguồn nếu có | Doc có thể đứng độc lập. Khóa số phiên bản nằm trong Doc. Tên hiển thị thay được. Mốc nguồn tạo phiên bản có thể mở lại. |
| `doc_revisions`, `content_blobs` | `revision_id`, `doc_id`, `version_id`, dấu mốc trước, `content_key`, thời điểm ghi. Blob giữ schema, hash, codec và số byte | Revision bất biến và đúng cặp Doc/phiên bản. Dùng khóa ngoại ghép cho cặp đó. Dấu nguồn của lần tự lưu kỹ thuật có thể còn dưới dạng ID lịch sử sau khi payload cũ được dọn. |
| `doc_version_tips`, `doc_heads` | Tip theo `(context_id, doc_id, version_id)`. Head theo `(context_id, doc_id)`, giữ phiên bản bản chính được chọn và mốc đang viết | Một tip hợp lệ cho một phiên bản trong một ngữ cảnh. Bản chính chọn tip của phiên bản. Bản viết tiếp trỏ đúng mốc. Nhánh khác giữ đầu riêng. |
| `doc_checkpoints`, liên kết ghim | Mốc đầu/cuối phiên được giữ, mốc tác giả ghim và lý do. Nguồn dịch, góp ý, lượt rà, điểm rẽ, lần gửi hoặc đăng trỏ tới đúng revision | Bản ghi sở hữu một xác nhận được giữ làm căn cứ duy nhất. Tập các revision được bảo vệ tính từ những tham chiếu này và các đầu hiện tại. |
| `asset_items`, `asset_versions`, `asset_uses`, `asset_objects`, `content_assets` | `asset_id`, chủ sở hữu, tên, phiên bản, MIME, hash, loại chỗ dùng; hash, byte; tập asset ID xuất hiện trong mỗi nội dung | Asset ID gắn với byte bất biến. Thay file tạo asset ID mới. Dùng cùng byte theo hash. Nhiều revision dùng cùng blob chia sẻ tập tham chiếu ảnh của blob. Bìa và ảnh ngoài Doc tham chiếu theo nghiệp vụ của chúng. |

Phần vật lý nên dùng khóa ngoại đến bản ghi được bảo vệ nếu đích bắt buộc có trong kho. Với gói chọn phần, đích ngoài phạm vi được biểu diễn qua tham chiếu có loại và trạng thái thiếu được kê khai. Với đầu làm việc, nội dung bắt buộc và ảnh cần mở trong gói đầy đủ, thiếu đích là lỗi toàn vẹn.

**Đầu nội dung và điểm cục bộ.** `doc_heads` giữ bản chính và mốc làm việc đã ghi bền. Gói phục hồi bảo toàn hai đầu cùng các revision cần thiết. Điểm Viết tiếp theo Doc và không gian giữ đích và neo cục bộ. Mở thường đọc bản chính. Viết tiếp kiểm điểm cục bộ theo [09 · Mở tài liệu và Viết tiếp](Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu). Khi thiếu điểm hợp lệ, mở bản chính hoặc bản mới nhất trong nhánh theo lối dự phòng. Mốc làm việc từ gói vẫn mở được qua lịch sử phiên bản. Mốc đã rà, gửi hoặc đăng dùng revision đã ghim.

Khi tác giả xác nhận đổi bản chính, chốt phần sửa rồi cập nhật lựa chọn; chỗ viết và điểm Viết tiếp **ở yên** bản đang viết (chủ dự án chốt 31/12, đặc tả 09 «Ghi tiếp»). Khi mở, kiểm đích nội dung trước tọa độ. Điểm có đích hợp lệ nhưng hỏng neo dùng vị trí dự phòng trên cùng revision. Mở đích dự phòng hoặc không tìm được vị trí cần được ghi riêng khi đo.

Bố cục và tập khung phụ đi cùng Doc chính giữ cục bộ theo Doc và ngữ cảnh. Khôi phục kiểm đúng đích, phiên bản, quyền và mô-đun đang bật cho từng khung. Quyền ghi tạm thời vẫn do lõi cấp lại. Mở khung phụ lúc khôi phục là sự kiện đọc, còn cách xếp Mở gần nhất chỉ dùng sự kiện mở thành công ở khung chính.

### 5.2. Vòng ghi và quyền sửa

Lõi Rust là bên cấp quyền sửa của mỗi không gian sáng tác. Tối đa một khung có quyền ghi, kể cả khi các cửa sổ hiển thị phiên bản khác nhau. Editor trong WebView biết khi nào IME đang tổ hợp và báo lúc nội dung có thể chốt. Lõi biết đích ghi, `base_revision_id`, quyền và kết quả lưu. Phản hồi editor đi cùng ID khung, đích và mã quyền sửa để xử lý đúng phiên; một phản hồi đến muộn vẫn được đối chiếu với đích gốc.

| Biên | Quy tắc |
| --- | --- |
| **Nhập → chuẩn bị lưu** | Gộp thay đổi theo nhịp tự lưu. Chuyển đích, chủ động lưu và kết phiên yêu cầu chốt phần đang sửa. Sau khi có nội dung ổn định, kiểm quyền, đích và mốc gốc. |
| **Ghi SQLite** | Trong một giao dịch, ghi blob mới nếu cần, revision mới, cập nhật đầu, điểm Viết tiếp hoặc chỉ dấu tương ứng, mốc thay đổi và việc cần bắt kịp của bộ tiêu thụ đang bật. Nếu nội dung và đích vẫn tương đương, giữ mốc hiện có. |
| **Thành công hoặc lỗi** | Chỉ báo **Đã lưu trên máy** sau commit và khi tài nguyên cần mở đã có đủ. Khi lỗi hoặc mốc gốc đã đổi, giữ phần đang sửa để thử lại hoặc xử lý xung đột. Chuyển quyền và đóng khung sau khi có kết quả an toàn. Đo DL-03 theo mốc của giao dịch này. |
| **Mở sau gián đoạn** | Phục hồi mốc đã commit và đánh giá lại vị trí, quyền sửa. Khi có tính năng cứu phần đệm, bản cứu thuộc dữ liệu cục bộ được bảo vệ, giữ đích và `base_revision_id`. Hiện lựa chọn xem và áp dụng. Nếu đầu đã đổi, mở đối chiếu. Dùng thử mốc nhắc dọn sau 7 ngày. Giữ ứng viên mới nhất theo đích và mốc gốc khi thực sự thay thế đầy đủ. Chỉ dọn bản đã áp dụng, tác giả đã bỏ hoặc đã có căn cứ thay thế đầy đủ. Đo chi phí, mức tồn và khả năng mở. |

Một tiến trình app giữ quyền ghi cho một kho. Dùng hàng ghi tuần tự, khóa ngoại bật trên từng kết nối SQLite và retry có giới hạn. Đề xuất WAL cục bộ với `synchronous=FULL` cho kết nối ghi nghiệp vụ. Chọn bản SQLite đi kèm đã sửa WAL-reset và hỗ trợ công cụ lập chỉ mục được chọn. Đo lại trên Windows trước phát hành. [SQLite WAL](https://sqlite.org/wal.html) · [Khóa ngoại SQLite](https://sqlite.org/foreignkeys.html) · [PRAGMA synchronous](https://sqlite.org/pragma.html#pragma_synchronous)

**Bất biến kết phiên (07/12, sau duyệt vòng 1 P-B10, PR #81).** Đổi Chương, rời trang và đóng cửa sổ đi qua **một cổng kết phiên**:
1. Khóa vùng viết (không nhận chữ mới), lấy vị trí con trỏ, chốt `session_end` và chờ kết quả. Chỉ sau kết quả thành công mới mở Doc mới ở khung chính hoặc hủy cửa sổ.
2. Lưu lỗi, kể cả lỗi có thể thử (`retry = true`): hủy thao tác đang làm, mở lại vùng viết, giữ phần đang sửa và hiện lỗi theo `loi.toml`. Khi đóng cửa sổ mà lưu vẫn lỗi, lần yêu cầu đóng kế tiếp hiện hộp xác nhận đóng và bỏ phần chưa lưu, để tác giả không bị kẹt.
3. Vị trí ghi vào điểm Viết tiếp lấy cùng lúc với bản nội dung gửi lưu, để nội dung, revision và vị trí thuộc cùng một revision (09, quyết định 06/12).
4. Điểm Viết tiếp cấp Doc ghi khi kết phiên; điểm cấp không gian chỉ ghi khi phiên có ít nhất một lần sửa đã ghi bền (09, "Viết tiếp ở cấp không gian").
5. Trước khi hủy cửa sổ: lượt ghi điểm chưa có kết quả thì gửi lại cùng `op_id` (tối đa `[luu] gui_lai_toi_da`); mẫu SD-02 của lượt mở đang chờ được chốt (có thể `first_useful_ms = null`). Lúc khởi động, đọc điểm lỗi (mọi mã, kể cả `internal.bug` có `retry = false`) thì hiện lỗi kèm nút đọc lại, vì đọc không phải mutation, và nút «Mở Thư viện» để không bị kẹt ở màn này (30/12, P-G40; khớp 16, «chọn Doc khác»); **tự** về Thư viện chỉ khi đọc thành công với `point = null`. Mốc cũ chỉ dùng để dò chỗ con trỏ mà đọc hỏng thì mở ở đầu Doc. Mẫu SD-02 đã gửi mà chưa có phản hồi vẫn tính là đang chờ. Dấu thao tác (§6.6) đang chờ được gửi một lượt trong cổng đóng, chờ tối đa `[luu] cho_ket_qua_toi_da`, hết hạn thì bỏ; lỗi nhật ký không chặn việc đóng (08/12, B14-Q5).
6. **Ghi điểm một nguồn** (07/12 sau duyệt vòng 2 #81): điểm Viết tiếp chỉ ghi từ kết quả thành công mà vòng lưu đã chấp nhận (đã loại phản hồi trùng cùng `op_id`), kèm neo chụp lúc gửi lượt đó. Điểm cấp không gian chỉ ghi khi revision thật sự đổi; lưu không đổi nội dung (lõi trả lại `expected_rev`) không phải lần sửa bền.
7. **Trạng thái đóng ở cấp cửa sổ** (07/12 sau duyệt vòng 3 #81, Dừng vá): từ lúc có yêu cầu đóng tới khi cửa sổ bị hủy hoặc thao tác đóng bị hủy, cửa sổ ở trạng thái "đang đóng": không nhận điều hướng, không mở phiên viết mới, vùng viết bị khóa. Chỉ khi thao tác đóng bị hủy (lưu lỗi và tác giả chọn tiếp tục viết) mới mở lại. Đổi tuyến và đóng cửa sổ dùng chung một bộ điều phối kết phiên ở cấp cửa sổ; mọi việc chờ của bất biến 5 nằm trong trạng thái này. Thao tác đóng bị hủy thì mọi yêu cầu đóng đang chờ mất hiệu lực; chỉ hủy cửa sổ khi yêu cầu còn hiệu lực (bổ sung 07/12 sau duyệt vòng 4 #81, việc của [P-B13](../phieu/P-B13-huy-dong-vo-hieu-yeu-cau-cho.md); miền tạm thời trước đó hết hiệu lực khi P-B13 gộp ngày 07/12).

**Quyết định 05/12 về editor (sau duyệt P-B04, PR #28).** Editor báo nội dung cho bên lưu khi IME đã chốt, không gửi chuỗi đang tổ hợp. Đổi ngôn ngữ giao diện hoặc thiết lập thì cập nhật trên đối tượng editor đang mở, không dựng lại. Schema nút chi tiết do editor công bố là hợp đồng của `noi_dung.schema.json`; đổi tên hay cấp nút qua PR TL. Editor giữ `attrs.id` của đoạn khi nạp lại và sinh ID cho đoạn mới. Backspace và Delete cạnh dấu phân cảnh theo thiết lập `ed.scene_break_backspace` (mặc định chọn trước rồi xóa). Khi dấu phân cảnh đang chọn và không có đoạn chữ kề, editor tạo một đoạn trống để nhận chữ; đó là một thay đổi cấu trúc riêng, được báo như sửa thường. Hủy IME sau đó để lại đoạn trống là chấp nhận được (hoàn tác được); điều bị cấm vẫn là gửi chuỗi đang tổ hợp (làm rõ sau duyệt vòng 3 P-B04).

### 5.3. Cách lưu và giới hạn lịch sử

Nội dung một mốc là cây ProseMirror JSON UTF-8 theo schema đã công bố. Codec quy định thứ tự khóa và cách mã hóa giá trị ổn định để các thiết bị kiểm cùng hash. Giữ nguyên Unicode người viết, ngắt đoạn, thứ tự phần tử, định dạng, ID đoạn và tham chiếu ảnh. Đoạn giữ ID qua các mốc khi vẫn là cùng đoạn, và giữ ID riêng trong phạm vi Doc. Định danh nội dung là cặp **phiên bản schema + SHA-256 của byte JSON UTF-8 ổn định chưa nén**. Nén lossless từng blob bằng codec `zstd` ở mức mặc định của thư viện, hoặc `none`, đúng tập codec của DDL v0 (quyết định 06/12, thay đề xuất thử zlib mức 3). Byte ổn định v0: JSON UTF-8 khóa sắp theo thứ tự byte, số viết như `serde_json` với `float_roundtrip`, định danh `1:<sha256 hex>`. Cây sâu quá giới hạn đệ quy mặc định của `serde_json` (128) nằm ngoài miền nội dung, trả `input.invalid`. Bộ đọc kiểm codec, byte giải nén và hash. Mỗi mốc còn giữ đọc được trực tiếp từ blob của nó. Chia cây thành khối dùng chung là phương án tối ưu sau khi đo tải, đi qua cùng hợp đồng mốc và hash có phiên bản.

| Hạng mốc | Chính sách đề xuất |
| --- | --- |
| **Đầu hiện hành, tip của phiên bản được giữ, mốc ghim nghiệp vụ** | Bảo vệ cho đến khi lệnh có thẩm quyền gỡ lý do giữ và hết tham chiếu cần mở. Gồm mốc tác giả ghim, nguồn của phiên bản cần truy hồi, điểm rẽ, căn cứ neo bắt buộc, lượt rà, góp ý, bản đã gửi hoặc đăng. |
| **Tự lưu kỹ thuật gần đây** | Thử giữ tối đa **12 mốc kỹ thuật mỗi ngữ cảnh/Doc/phiên bản trong 24 giờ gần nhất** ngoài các đầu và mốc được bảo vệ. Giữ cục bộ để cứu phiên và hoàn tác trong phạm vi đã công bố. |
| **Mốc 10 phút trong ngày** | Trong 24 giờ gần nhất, mỗi 10 phút có viết thì giữ **bản sau cùng** của 10 phút đó, tính trên mọi bản của ngữ cảnh/Doc/phiên bản, kể cả bản đầu và cuối phiên. Mốc cuối phiên gắn vào bản được giữ thì ở lại cùng. Quá 24 giờ thì theo luật mốc phiên. |
| **Mốc phiên tự động** | Thử giữ một phiên tiêu biểu mỗi ngày trong 30 ngày, một phiên mỗi tuần cho các ngày 31–180, sau đó một phiên mỗi tháng, không có hạn (chủ dự án chốt 1/1/2027, [P-G70](../phieu/P-G70-don-lich-su-chay-that.md)). Giữ mốc đầu và cuối của phiên được chọn khi có. Tác giả có thể ghim mốc cần giữ lâu hơn. |
| **Ngân sách lịch sử tự động** | Thử **512 MiB mỗi Thư viện** cho byte blob nén mà lịch sử tự động là lý do giữ duy nhất. Khi vượt, bỏ theo thứ tự: mốc 10 phút cũ nhất, rồi mốc phiên cũ nhất, sau cùng mới tới các mốc tự lưu kỹ thuật; báo mức sử dụng. Ngân sách áp cho lịch sử có thể dọn. |

Các mốc số lượng và dung lượng là **tham số thử nghiệm**, cần đo để chốt. Gói tự động giữ đầu hiện hành, các mốc được bảo vệ và mốc phiên nằm trong phạm vi gói. Lịch sử tự lưu kỹ thuật ngắn hạn mặc định ở máy. Xuất thủ công có thể chọn mang thêm lịch sử kỹ thuật còn đủ dữ liệu. Phạm vi lịch sử phải hiển thị trước khi xuất và khi phục hồi.

Tính tập giữ từ tham chiếu nghiệp vụ thật. Nhật ký mở, log phân tích, dấu tiến độ chỉ mục và dấu mốc trước của tự lưu được phép giữ ID yếu phục vụ chẩn đoán hoặc số liệu. Sau khi hết đủ điều kiện dọn, bỏ revision và blob chỉ còn được lịch sử có thể dọn giữ. Dãy thời gian hoặc cache có thể tính lại. Dọn trang và thu dung lượng tệp là hai việc riêng. Chạy bảo trì phù hợp với dung lượng trống, ngoài đường lưu bản thảo. Với `VACUUM`, dự trù có thể cần thêm tới hai lần kích thước kho theo hướng dẫn SQLite. [SQLite VACUUM](https://sqlite.org/lang_vacuum.html)

**Mốc trong ngày ([P-E95](../phieu/P-E95-lay-lai-doan-vua-xoa-trong-ngay.md)).** `ver_list` trả thêm `last_day`: mốc 10 phút và 12 lần tự lưu cuối, chọn bằng đúng hàm của lượt dọn, nên cột Phiên bản không kê mốc sắp bị bỏ. Bản nào sau cùng xét theo thứ tự ghi. Đồng hồ lùi để lại mốc mang giờ tương lai: tới 24 giờ phía trước vẫn giữ từng khung, xa hơn thì dồn vào một khung.

**Quyết định 07/12 (sau duyệt vòng 1 P-A08).**
- **Kỳ giữ mốc phiên.** Ngày tính theo UTC; tuần theo ISO, bắt đầu thứ Hai. Lý do: `doc_checkpoints` chỉ lưu UTC, độ lệch múi giờ chỉ ở nhật ký (MHT-04); ranh giới ngày chỉ ảnh hưởng việc chọn mốc tiêu biểu, không hiện cho tác giả. Ghép đầu và cuối phiên trong cùng ngữ cảnh, Doc và phiên bản. Khi UTC trùng hoặc lùi, chọn và ghép theo thứ tự ghi bền của revision (`write_seq`, P-A38; `rowid` không giữ được qua sao lưu và phục hồi), rồi theo `rowid` của mốc khi hai mốc cùng một revision, như Mở gần nhất (A09-4). Không thêm dữ liệu nhận diện phiên.
- **`ver_compare`.** Kết quả có bốn nhóm: `added`, `removed`, `changed`, `moved`. Mỗi mục mang `paragraph_id` và vị trí trước, sau (nếu có). Đoạn có ở cả hai mốc mà không thuộc dãy con tăng dài nhất của thứ tự ID chung là `moved`; một đoạn có thể vừa `moved` vừa `changed`. Các mục xếp theo vị trí ở mốc mới, đoạn bị bỏ xếp theo vị trí ở mốc cũ. Kiểu sinh qua ts-rs. Bổ sung 28/12 ([P-A76](../phieu/P-A76-so-sanh-hai-moc-bo-qua-id-doan.md)): đoạn chỉ khác vì được cấp ID không tính là `changed`; thêm nhóm thứ năm `unchanged`, chỉ có vị trí trước và sau.

### 5.4. Giao dịch an toàn với tệp ảnh

- Khi nhập ảnh, đọc theo luồng và tính SHA-256. Ghi tệp tạm trong vùng tài nguyên của kho. Xác thực độ dài, kiểu, hash và hoàn tất ghi tệp. Công bố tên theo hash cùng hệ tệp, rồi mới commit `asset_id` và tham chiếu SQLite. Nếu hash đã có, dùng lại file sau khi xác nhận có đủ byte. Tên tệp do người dùng đặt thuộc metadata hiển thị. Từ lúc công bố tên hash tới khi commit hoặc hủy, bộ điều phối giữ hash mới để tác vụ dọn bỏ qua. Nhập từ gói dùng cùng quy tắc.
- Các liên kết mới và dọn ảnh dùng cùng cơ chế điều phối ghi. Dọn đánh dấu ứng viên sau khi kiểm mọi Doc, mốc, bìa, hồ sơ, gói đã gửi và lượt sao lưu còn giữ. Chỉ xóa byte khi không còn đích hợp lệ và không có lượt đọc đang giữ. Dọn tệp mồ côi sau ngắt theo quy tắc riêng của vùng tạm và kho hash.
- Ngắt giữa lúc công bố ảnh và commit có thể để dư tệp hợp lệ chờ dọn. Khi mốc đã commit, phải mở được tài nguyên đã được xác nhận ghi bền. Xác thực trình tự flush và công bố trên Windows bằng ngắt thử. Nếu bộ lưu phát hiện byte bắt buộc bị thiếu, báo đích bị thiếu và yêu cầu phục hồi trước khi công bố gói đầy đủ.
- Nếu có kho thử cũ dùng BLOB ảnh, chuyển qua lệnh nâng cấp có kiểm hash và giữ byte cũ tới khi giao dịch đổi đích thành công. Đọc BLOB cũ theo luồng trên bảng có rowid nếu cần dùng API incremental BLOB. [SQLite incremental BLOB I/O](https://sqlite.org/c3ref/blob_open.html)

### 5.5. Lịch sử lệnh cấu trúc và mốc tiến độ

Lệnh dời một mục ở nền ghi mã lệnh chống lặp, nhánh, các mục bị chạm, vị trí trước–sau và ngữ cảnh. Ghi cả đích theo khóa và mục lân cận đủ để đặt lại thứ tự. Cùng hợp đồng dùng cho nhóm liền hoặc rời trong một Truyện/nhánh. Nhóm giữ thứ tự tương đối theo vị trí kể tại lúc chuẩn bị. Bản xem trước có đầu nguồn, vùng phụ thuộc và cấu hình đã dùng. Lõi kiểm lại khi áp dụng rồi ghi thay đổi, lịch sử, dấu nguồn và biên nhận trong một giao dịch nghiệp vụ. Có lỗi thì hủy giao dịch. Hoàn tác hoặc làm lại kiểm xung đột rồi ghi trọn thao tác, ghim revision văn bản khi cần phục hồi cắt/gộp. Lệnh dời cả Chapter qua Truyện thuộc đợt xử lý dự án.

Gom Chương vào Quyển dùng danh sách Chương ngoài Quyển được tác giả chọn. Ngoại truyện mặc định bỏ chọn và bản thảo chưa thành Chương nằm ngoài tập đầu vào. Tính số Chương hiện hành sau khi cập nhật vị trí kể, giữ ID, mốc công bố và lịch sử đã ghim. Hoàn tác theo nhóm qua cùng lệnh cấu trúc.

`work_progress` do lõi dự án (nền N2) sở hữu; nơi đăng và lần đăng (`pub_targets`, `pub_records`, `pub_record_revisions`; tên cũ `publication_*`) do mô-đun Tiến độ và đăng kỳ (M9) sở hữu, cập nhật 02/12. Xác nhận hoặc thu hồi Xong nháp, Đã biên tập, Sẵn sàng đăng gắn Chapter, nhánh, ngôn ngữ, Version/Revision và đích khi dùng. Lần đăng công khai lưu đúng bản tác giả xác nhận. Nếu một chương có nhiều Doc được đăng, ghim danh sách revision theo thứ tự. Ghi lần đã xác nhận chưa gắn mốc như lịch sử Chapter, sau đó cho gắn revision. Lõi tính nhãn **Đã đăng** của bản theo mốc chính xác, và kho chương từ xác nhận sẵn sàng ở đích. Gửi đọc thử hoặc nhận góp ý là ghi chú tại Chương (`chapter_notes`, nền N1) do tác giả thêm thủ công; bản đã gửi được ghim qua `doc_pins`. Xuất tệp dùng biên nhận xuất và mốc được xuất.

Mức Cơ bản của mô-đun Tiến độ và đăng kỳ ghi thủ công cho một hay nhiều đích của Truyện, đặt tên được, một đích là mặc định (chủ dự án chốt 31/12, P-G64). Edition, lịch đăng và nhật ký gỡ/đăng lại thuộc mức Nâng cao. Khi hỗ trợ gỡ hoặc thay bản, một sự kiện mới giữ liên hệ đến bản trước. Lịch sử giữ được đúng revision và trạng thái công khai tại đích. Đổi thứ tự hoặc Quyển của Chapter dùng vị trí kể. Lệnh thực sự sửa công bố yêu cầu tác giả xác nhận đúng đích/revision.

## 6. Neo, truy vấn nâng cao và dữ liệu dựng lại

<a id="neo-va-phan-canh"></a>

### 6.1. Neo văn bản và ba trục tự sự

Neo dùng ID đoạn và offset Unicode scalar trong đoạn. Lớp editor dùng bản đồ vùng thay đổi từ ProseMirror để xác định các đoạn hoặc neo bị chạm. Quy đổi vị trí editor sang offset bền khi ghi biên. Neo gốc và trích dẫn được giữ khi chạm biên hoặc kết quả mơ hồ. Chỉ xác nhận lại khi có đủ căn cứ hoặc tác giả quyết định. Neo dùng làm căn cứ lịch sử trỏ đúng revision cần mở. Neo làm việc có thể kiểm theo ID đoạn, vùng và dấu nội dung. [ProseMirror · Mapping](https://github.com/ProseMirror/website/blob/master/markdown/guide/transform.md)

`tl_scenes` định danh độc lập với Doc và Chapter. `tl_scene_parts` giữ ID phần, thứ tự kế hoạch và hai tham chiếu độc lập, một cho neo **Dàn ý** và một cho neo **Bản văn**. Mỗi vai trò có thể thiếu hoặc trỏ đầy đủ tới một lần gắn `(anchor_id, binding_no)`. Lần gắn chứa cả hai biên cùng Doc/revision trong ngữ cảnh hợp lệ, với offset Unicode scalar, đầu bao gồm và cuối loại trừ. Hai vai trò có thể dùng Doc hoặc revision khác nhau. Khi nhập biên theo đoạn cuối bao gồm, đặt biên sau ký tự cuối đoạn.

Phần chỉ có neo Dàn ý hoặc chưa có neo vẫn xuất hiện trong Chưa phân bổ. Khi có neo Bản văn, vị trí kể đọc từ quan hệ hiện hành của Doc đó. Cảnh có thể trải nhiều Doc và chồng đoạn với cảnh khác. Tách văn bản có thể tạo phần mới và giữ Scene ID. Khi một neo cần gắn lại, giữ lần gắn gốc và vai trò để xử lý đúng nguồn. Căn cứ lịch sử đọc lần gắn đã ghim. [Vị trí lập kế hoạch theo Quyển](#vi-tri-cong-cu-theo-quyen)

Thử neo làm việc qua bản đồ chỉnh sửa và ID đoạn trước, rồi so dấu vùng hoặc hai biên câu trong Doc và ngữ cảnh hợp lệ. Có thể tự dùng vị trí mới khi ánh xạ còn chính xác hoặc hai biên cho một vị trí duy nhất đủ căn cứ. Mơ hồ hoặc đứt biên tạo việc **Cần gắn lại** kèm mốc gốc. Riêng **cảnh** là vùng có hai đầu: sửa chữ bên trong không làm mất; mất một đầu mà cảnh còn đoạn khác thì co về đoạn còn lại; chỉ Cần gắn lại khi không còn đoạn nào ([P-G36](../phieu/P-G36-canh-giu-cho-theo-hai-dau.md), theo chốt 20/11). Neo lịch sử tiếp tục mở mốc đã được xác nhận.

Tắt Timeline hay rà tự động dừng công việc mới của phần đó. Lõi vẫn ghi Doc đã thay đổi và dấu nguồn cần để đối chiếu sau. Khi bật lại, xử lý những Doc có đầu khác mốc đã kiểm. Nếu nhiều lần sửa đã qua và thông tin biên chưa đủ để xác nhận an toàn, mở việc **Cần gắn lại**. Toàn bộ lịch sử thao tác gõ có thể được rút gọn theo chính sách giữ mốc.

| Trục | Bên ghi và nguồn cần giữ |
| --- | --- |
| **Xảy ra** | Timeline ghi sự kiện, dòng, mốc thử/chốt, điều kiện và thứ tự tương đối. Mốc thử không đổi kết quả tra thường. Khi chốt, các biên đã chọn đi theo sự kiện đọc mốc mới. Mốc độc lập tiếp tục giữ giá trị và có thể phát sinh việc rà. |
| **Được kể** | Lõi dự án giữ vị trí chương, Timeline giữ phần cảnh và lần kể. Một cảnh có thể qua nhiều Doc, chồng phần với cảnh khác. Một sự kiện có nhiều lần kể hoặc POV. Vị trí kể dựa trên thứ tự hiện hành và các neo. |
| **Được biết** | Wiki ghi mệnh đề, phạm vi chính thống, dữ kiện từng người biết hoặc tin, phần được tiết lộ và mốc kể. Mức được phép biết tính theo người nhận và giới hạn kể. Căn cứ tiết lộ có thể xác định tới phần cảnh hoặc đoạn. |

Timeline phân biệt **Có mặt**, **Được nhắc** và **Tham gia sự kiện**. Wiki dùng quan hệ riêng cho **Sở hữu**, **Đang giữ** và **Sử dụng**. Khoảng hiệu lực xác định dùng `[bắt đầu, kết thúc)`. Biên chưa biết và biên tiếp diễn có nghĩa riêng. Giá trị có thể cùng đúng được trả cùng nhau. Hai giá trị loại trừ chồng mốc trả **Cần đối chiếu** và căn cứ. Tra trước/sau chuyển giao có kết quả theo phía đã chọn.

Chỉ ghi thay đổi và khoảng có dữ kiện. Ví dụ, 70 nhân vật thay đổi cùng một thuộc tính 20 lần thì có khoảng 1.400 lần biến chuyển và các giá trị đầu tiên cần theo dõi. Tra ở chương bất kỳ dùng khoảng hiệu lực, nhánh/dòng và căn cứ. Các trường từ danh mục thuộc tính truyện được kích hoạt theo nghiệp vụ. Hồ sơ có thể mang nhiều loại, một thanh kiếm có ý thức vẫn một ID.

Khi tra hoặc xuất có giới hạn tiết lộ, kiểm vị trí kể và quyền người nhận trước khi làm nhãn, bí danh, đoạn trích, tổng số và siêu dữ liệu. Chỉ tra thời gian thế giới nếu phần được yêu cầu thực sự cần hiệu lực. Khi dữ kiện chưa đủ, gói thủ công chỉ dùng bản văn đã chọn và ngữ cảnh tác giả duyệt đích danh. Gói đã gửi giữ nguyên phần đã duyệt và mốc liên quan để có thể mở lại.

Mốc tiết lộ ưu tiên neo đoạn/vùng chính xác, sau đó là phần cảnh có vị trí xác nhận. Với dữ kiện chỉ gắn ở cấp cảnh, dùng biên cuối cảnh khi biên đó xác định được trong thứ tự kể hiện hành. Cảnh kéo qua nhiều chương dùng phần cuối thực sự khi chỉ có dữ kiện cấp cảnh. Nếu mốc còn thiếu hoặc mơ hồ, áp dụng duyệt đích danh. Tại điểm rẽ giữa cảnh, kế thừa điểm tiết lộ đã được xác nhận đến điểm rẽ. Tra cứu, gợi ý và xuất dùng cùng quy tắc này.

### 6.2. Kho chỉ mục tách khỏi kho nghiệp vụ

`workspace.sqlite3` giữ mốc thay đổi tăng đơn điệu, cập nhật theo giao dịch dữ liệu. Mỗi đầu nguồn có dấu thay đổi hoặc được đọc từ bản ghi nghiệp vụ sở hữu nó. So sánh được các đích cũ, mới, đã dời hoặc đã mất từ đầu nguồn và danh sách chỉ mục. Yêu cầu của bộ tiêu thụ đang bật được gộp theo đích và thế hệ trong cùng giao dịch `workspace.sqlite3`. FTS ghi `index.sqlite3` riêng. Chỉ báo Đã lưu trên máy theo giao dịch nghiệp vụ và tính mở được của tài nguyên bắt buộc.

| Bản ghi | Thuộc tính và hành vi |
| --- | --- |
| `scope_heads` và dấu nguồn | Mỗi phạm vi có `commit_seq` gần nhất. Dời Doc cập nhật cả phạm vi đi và đến. Mục Dùng chung có dấu thay đổi để dự án phụ thuộc nhận ra thay đổi. |
| Con trỏ bên nhận `event_consumers` (thay `projection_pending`) | Khóa theo loại bộ tiêu thụ, đích và ngữ cảnh cần thiết. Giữ thế hệ mục tiêu mới nhất và điều kiện thử lại. Nhiều lần lưu gộp vào một đích chờ. Công việc có thể dựng lại chỉ cần dấu nguồn và đích cần bắt kịp. |
| `search_sources` | Giữ ID nguồn, mốc hoặc dấu nguồn, ID đoạn hoặc vùng, phiên bản quy tắc và rowid FTS. Dùng rowid cục bộ để nối với FTS. |
| `search_postings` | FTS5 lưu token và thông tin vị trí cần thiết. Hướng đích: dùng `contentless_delete=1` và đọc lại bản gốc từ nguồn để hiện đoạn trích. **v0 chưa làm** (16/12): `index/0001_n5_tim_kiem.sql` tạo FTS5 thường lưu `body`, `body_folded` và `query.rs` đọc thẳng `body`; hai việc này chờ một phiếu N5 có mã (P-C11 hẹn, chưa viết). Hai trường tìm có dấu và không dấu dùng khóa Unicode phù hợp. |
| Cache phân tích và tra cứu | Dùng lại kết quả theo revision, phiên bản quy tắc, đơn vị và phạm vi. Chỉ thêm cache khi có lợi sau đo. Trong phép tra tự sự, dùng dấu đầu dữ kiện Wiki, Timeline, thứ tự kể và giới hạn người nhận. |

Quy tắc xuất bản kết quả giữa hai SQLite dùng **kiểm phiên bản và chạy lại an toàn**. Tác vụ đọc đầu nguồn và tính ngoài giao dịch ghi nghiệp vụ. Khi ghi sang kho chỉ mục, ghi tập kết quả cùng dấu nguồn. Cập nhật điều kiện hoàn tất ở kho nghiệp vụ khi đúng thế hệ mục tiêu. Nếu app chết giữa hai bước hoặc trong lúc có mốc mới, so lại dấu nguồn rồi thử lại. Trong kho chỉ mục, lượt cũ chỉ được công bố nếu chưa có thế hệ mới hơn cho cùng đích. Trong kho nghiệp vụ, chỉ hoàn tất đích còn khớp thế hệ đã nhận. Quyền đọc, neo và phạm vi hiện hành được kiểm trên cùng ngữ cảnh đọc trước khi sinh đoạn trích, xếp hạng và số kết quả, kể cả khi chỉ mục đang cập nhật. SQLite WAL hỗ trợ tính nguyên tử theo từng cơ sở dữ liệu được đính kèm. Thiết kế này để kho nghiệp vụ tự commit và kho chỉ mục bắt kịp qua dấu nguồn. [SQLite WAL](https://sqlite.org/wal.html) · [SQLite FTS5](https://sqlite.org/fts5.html#contentless_delete_tables)

Với tiếng Việt, giữ nguyên bản văn. Dùng NFC trên khóa có dấu của cả đoạn lập chỉ mục và truy vấn, với tokenizer giữ dấu, ví dụ `unicode61 remove_diacritics 0`. Trường không dấu sinh ở Rust, gồm xử lý đ/Đ. Gắn phiên bản quy tắc vào chỉ mục và dựng lại khi đổi quy tắc. Tìm có dấu là mặc định. Khi tìm không dấu, ưu tiên kết quả khớp dấu như đặc tả 12. Kết quả hiển thị ánh xạ lại offset của đoạn gốc. Chỉ lập mặc định cho bản chính hoặc đích được luồng tìm chỉ định. Tra bản cũ theo yêu cầu. Khi Tìm kiếm tắt, giữ dấu nguồn có sẵn trong nghiệp vụ. Khi bật lại, đối chiếu đầu với chỉ mục và xử lý cả Doc chuyển phạm vi hoặc biến mất.

**Quyết định 06/12 (sau duyệt vòng 1 P-C04).**
- **Căn cước kho của N5.** N5 chỉ khởi động sau khi `vault_open` đã có ID kho ở `vault_info` (P-A09); `search_meta.vault_id` luôn là ID kho thật. Không có giai đoạn ID tạm hay quy tắc chuyển ID. Chỉ mục mang ID kho khác ID đang mở thì dựng lại.
- **Tắt tìm theo phạm vi.** v0 không có: `search.all` là tính năng mức lõi, con trỏ `search` là một con trỏ chung của kho. Lưu trạng thái tắt theo phạm vi và bù mốc khi bật lại để đợt sau, kèm mở một phiếu và đổi danh mục.
- **Giao dịch.** Như đoạn trên: N5 đọc snapshot và tính chỉ mục ngoài giao dịch ghi Workspace; giao dịch Workspace chỉ dùng ngắn để xác nhận mốc và tiến con trỏ.

### 6.3. Tối giản trạng thái và nhật ký

| Đầu vào cần lưu | Kết quả tính từ đầu vào |
| --- | --- |
| Ý tưởng và lượt dùng theo đích, tiếp nhận ở Wiki | Chưa dùng, đã dùng, đã đưa vào Wiki và các nhãn theo nhánh |
| Bản ghi nguồn dịch và cặp mốc đã rà | Cần rà, khả dụng bản nguồn, đoạn có thay đổi |
| Xác nhận tiến độ và lần đăng chính thức | Kho chương, bản cập nhật chờ đăng, tiến độ theo đích |
| Khoảng hiệu lực, lần kể và dữ kiện tiết lộ | Trạng thái Wiki tại mốc, dữ kiện được phép xem |
| Mốc ghi bền và độ phủ gói đã công bố | Đã lưu trên máy, đã sao lưu tới mốc nào, còn dữ liệu chờ sao lưu |
| Đầu nguồn và dấu chỉ mục | Đang cập nhật, kết quả đúng phiên bản, tình trạng cần dựng lại |

Một trạng thái được lưu khi nó mang xác nhận, làm căn cứ phục hồi hoặc còn cần cho một phép đo sau khi khép lượt. Trạng thái chỉ mục, điều kiện tra, khả dụng mô-đun và các nhãn chờ có thể tính từ đầu nguồn và cấu hình. Các pha **khả dụng, bật, mở, dùng thành công, dùng lại** của SD-04 được tính riêng theo quyền, thiết lập và hành động đã biết của từng chức năng. Mẫu số được chọn theo câu hỏi, ví dụ tỷ lệ bật tính trên các trường hợp có quyền bật.

### 6.4. Bản ghi vận hành và kho chẩn đoán cục bộ

| Bên ghi và bản ghi | Khóa, trường tối thiểu và vòng đời |
| --- | --- |
| **Lõi Doc · đầu và mốc lưu hiện có** | `doc_heads`, `doc_revisions`, `scope_heads` và tín hiệu xác nhận commit là căn cứ mở lại. Viết tiếp đọc đích và vị trí cục bộ của DLK-17. Mốc đo thay đổi, bắt đầu lưu và phản hồi được ghép thành một mẫu theo lượt trong bộ nhớ. |
| **Lõi nhập/xuất và phục hồi · `op_jobs`, `op_attempts`** | `job_id` ổn định cho cùng yêu cầu, `attempt_id` riêng mỗi lần thực thi. Tác vụ giữ loại, phạm vi, định dạng, mốc yêu cầu, pha để tiếp tục, số mục, kết quả cuối và biên nhận cần cho chống lặp. Lần thử giữ mã lỗi, kết quả và mốc có nghĩa với loại việc. Chỉ giữ bền biên nhận và tiến độ cần hòa giải hoặc thử lại. Tự lưu thường lấy đầu Doc và tín hiệu commit làm nguồn. |
| **Lõi nhập/xuất từng phần · `op_item_results`** | Chỉ tạo bản ghi khi luồng cần nhớ từng mục để tiếp tục hoặc đối chiếu kết quả. Khóa `(job_id, item_key)` giữ kết quả hiệu lực và đích đã tạo. Ghi cùng giao dịch tạo đích hoặc từ biên nhận đầu ra đã công bố. Gói nhập nguyên tử dùng một biên nhận của tác vụ. |
| **Lõi sao lưu · `backup_publications`** | Theo ID thế hệ, phạm vi và mốc nguồn. Ghi độ phủ công bố, thời điểm, căn cứ manifest và đích của các lần kiểm đọc, thử dựng lại. Kết quả kiểm lấy từ `op_attempts` của đúng thế hệ. Dọn lịch sử lần thử theo vòng đời gói và nhu cầu phục hồi. |
| **Nhật ký của tác giả · `local_*`** | Có phiên bản quy tắc, dữ liệu theo phiên và tổng hợp ngày. Ghi mới theo thiết lập của Hành trình viết tại phạm vi hiện hành. Dữ liệu theo truyện hoặc Doc chỉ gắn ID nội bộ khi tác giả chọn thống kê theo đích. Xem mục 6.6. |
| **Chẩn đoán · `diag_runs`, `diag_samples`** | `diag_runs` giữ ID ngẫu nhiên của tiến trình app, loại khởi chạy, phiên bản app/nền tảng, các mốc sẵn sàng và kết quả quan sát. `diag_samples` giữ một mẫu theo lượt hoặc phép kiểm đủ điều kiện, khóa `(sample_kind, sample_id)`, phiên đo, phiên bản hợp đồng và các số hợp lệ. Bộ ghi của mỗi loại kiểm trường, đơn vị, kết quả, kích thước và mã lỗi theo danh mục cho phép. |
| **Thống kê dùng chức năng · `usage.sqlite3`** | Theo máy, ở vùng dữ liệu ứng dụng, tách khỏi kho chẩn đoán vì vòng đời khác. `usage_feature_daily` khóa `(day, feature_key, entry_key)` với số lần mở và dùng thành công; `usage_feature_totals` theo `feature_key` với lần đầu, lần cuối, tổng dùng thành công; `telemetry_state` giữ mã cài đặt ngẫu nhiên và trạng thái đồng ý; `telemetry_outbox` giữ lô chờ gửi. Ghi theo lô ngoài giao dịch nghiệp vụ. Theo ngày 12 tháng rồi gộp theo tháng. Không sao lưu, không dùng để gợi ý. Gửi chỉ khi người dùng đồng ý và đã có trang quản lý ([đặc tả 02/12 §10–11](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#thong-ke)). |

Mốc lịch lưu dạng số nguyên UTC mili giây. Đo thời lượng trong cùng tiến trình bằng đồng hồ đơn điệu, với quãng ngủ hoặc rời ứng dụng được xử lý theo từng chỉ số. Thời lượng và số mục là số nguyên không âm. Chênh lệch ròng có dấu. `NULL` chỉ phần thiếu căn cứ, còn `0` là giá trị đã quan sát. Kết quả có mã ổn định và bộ giá trị riêng theo loại phép đo. Giữ `event_schema_version` cho cách đọc mẫu và `metric_rule_version` cho cách tính, để biết khi nào có thể gộp lịch sử.

Các tác vụ dài dùng các mốc yêu cầu → vào hàng đợi → lần thử bắt đầu → kết quả đầu dùng được → lần thử kết thúc. Chỉ ghi mốc có nghĩa và đã quan sát. Dùng lại ID tác vụ/lần thử ở phía vận hành để ghép mốc. Kho chẩn đoán nhận mã mẫu ngẫu nhiên và bản tóm tắt đã ghép. Trường chưa biết để trống, có thể tính riêng thời gian chờ, thời gian chạy và thời gian tới kết quả đầu cho các lượt đủ mốc. Đó là đầu vào của HP-03 và DL-01.

Kho chẩn đoán có hàng đợi giới hạn và ghi theo cụm ngoài giao dịch nghiệp vụ. Phép đo dùng cùng mã mẫu khi ghi lại một lô để loại trùng. Khi hàng đợi đầy, kho hết chỗ hoặc gặp lỗi, đánh dấu khoảng ghi nhận thiếu nếu có thể và tiếp tục lệnh nghiệp vụ theo kết quả thật. Thử giữ mẫu chi tiết tối đa **14 ngày, ngân sách 32 MiB cho kho chẩn đoán trên máy tính cả WAL**. Đo chi phí trước khi chốt. Hạn chế ghi khi đạt ngân sách, dọn theo lô ngoài lúc viết, và đo cả dung lượng đỉnh khi bảo trì. Số liệu còn bằng chứng sau dọn mới dùng để báo lịch sử. Tùy chọn bật, dừng, xóa chẩn đoán có hiệu lực riêng với nhật ký tác giả.

**Quyết định 05/12 (sau duyệt đợt 2, [xử lý](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md)).**

- Kho chẩn đoán và `usage.sqlite3` mở ở vùng dữ liệu ứng dụng theo máy, ngoài đường mở kho. Lỗi của hai tệp này không chặn mở hay ghi kho (P-A10).
- HP-01 giữ ba mốc thành ba dòng và `ready_ms` theo DDL v0. Adapter cấp mốc khởi động tiến trình. P-C05 phân nhóm lúc mở tiến trình; nhóm "trở lại sau ngủ" cần tín hiệu hệ điều hành và thuộc P-B05.
- SD-02: luồng Viết tiếp ghép mốc trong bộ nhớ rồi gửi một mẫu hoàn chỉnh (đường mở, mốc yêu cầu, tới lúc sửa được, tới hành động có ích đầu nếu quan sát được, kết quả). SD-09 thuộc phiếu đo sau.
- Đổi tùy chọn bật chẩn đoán có hiệu lực ngay cho mẫu mới. `accepted` mô tả đúng yêu cầu được gửi.
- Khi đạt ngân sách: ngừng nhận mẫu mới và đánh dấu thiếu, rồi dọn theo lô ngoài lúc viết. Dọn mẫu theo tuổi của mẫu; dòng phiên chỉ xóa khi không còn mẫu tham chiếu.

Danh mục đo kỹ thuật gồm phiên bản, loại tác vụ, kích cỡ theo nhóm, kết quả, thời lượng, số mục và mã lỗi đã làm sạch. Văn bản, đoạn dán, chuỗi phím, truy vấn và hash truy vấn, ID nghiệp vụ, tên riêng, tên tệp, URL cá nhân, đường dẫn và lỗi thô chỉ nằm ở luồng có thẩm quyền sử dụng chúng. Chẩn đoán theo lượt tìm giữ mã tạm trong bộ nhớ rồi ghi kết quả đã rút gọn. Gói báo lỗi tự nguyện tạo từ danh mục cho phép, giới hạn theo lỗi và có xem trước, dùng ID mới trong gói khi cần nối mẫu. Nhật ký theo tác phẩm có đường xuất riêng. Số liệu xử lý trên máy. Nghiên cứu tự nguyện có mẫu, đơn vị, thời hạn và cơ chế rút đồng ý riêng theo 05 §4.

### 6.5. Điểm đo và kết quả theo luồng

| Chỉ số | Hợp đồng nguồn, điều kiện và kết quả |
| --- | --- |
| **HP-01, HP-10 · Phiên chạy app** | Một ID mỗi tiến trình ứng dụng chính, dùng chung cho các cửa sổ. Ghi mốc chạy, cửa sổ đầu, Thư viện thao tác được và Doc tiếp tục có thể sửa. Phân nhóm lạnh, ấm và trở lại sau ngủ. Chốt kết quả **Không sự cố**, **Crash**, **Treo phải đóng** hoặc **Chưa rõ**. Chỉ phân loại sự cố khi có tín hiệu đáng tin cậy từ app, hệ thống hoặc ca thử. Thiếu dấu kết thúc được báo riêng. Tỷ lệ HP-10 dùng các phiên đã kết thúc và có kết quả. |
| **SD-02, SD-09 · Viết tiếp** | Mỗi lượt phục hồi giữ mã tạm, mốc yêu cầu, đường mở tự động/thủ công và đích kỳ vọng từ DLK-17 tại lúc yêu cầu. SD-02 đếm khớp Doc trên các lượt đủ ngữ cảnh. Trên các lượt mở đúng Doc và có neo để so, đếm đúng vị trí. Báo riêng thiếu ngữ cảnh, mở đích dự phòng, lỗi mở, vị trí mặc định và thiếu neo. Ghi tới lúc Doc có thể sửa và tới hành động có ích đầu nếu quan sát được. SD-09 thử theo dõi **30 giây app ở trước** sau khi mở đúng Doc. Tính đổi chủ động sang Doc khác trước hành động có ích đầu, khép quan sát khi đủ thời gian hoặc đã rõ kết cục. Mở đối chiếu, điều hướng tự động và mở đích đã yêu cầu nằm ngoài phép thử này. Báo thiếu quan sát riêng. |
| **TT-01, TT-02 · Lượt tìm** | Một lượt theo lần gửi hoặc truy vấn khi gõ đã chốt. Giữ mốc gửi, mốc trả kết quả đầu dùng được, số kết quả đã qua lọc và trạng thái chỉ mục. TT-01 xét lượt trả lời khi chỉ mục sẵn sàng cho ngữ cảnh. TT-02 gắn hành động mở/dùng với mã tạm của lượt, chỉ đếm một lần. Tách kết cục đã dùng, kết thúc đủ quan sát mà chưa dùng và thiếu quan sát. Báo số lượt hợp lệ cùng độ phủ theo [05 · Mẫu số TT-02](Lilikan-05-Chi-so-su-dung-va-hieu-nang.md#tt-02-mau-so). |
| **TT-03, TT-12, TT-13 · Ngữ cảnh và đúng nguồn** | TT-03 đếm đích mở thành công từ Soạn thảo theo loại Wiki, Timeline hoặc tham chiếu. TT-12 kiểm đúng ID/neo trong top 1 và top 5 bằng bộ truy vấn có đáp án. TT-13 đo từ xác nhận lưu bền đến khi chỉ mục đang phục vụ có thể trả đúng revision hoặc phản ánh lần xóa. Ghép theo đích, mốc và thế hệ mục tiêu. Báo riêng lỗi, hết thời gian và mốc bị thay trước khi truy xuất được. |
| **DL-03 · Ghi bền** | Với một đợt gộp nhiều thay đổi, lấy mốc đủ điều kiện sớm nhất thuộc đúng phần được xác nhận trong revision đó. Đo thay đổi → xác nhận và bắt đầu lần thử → kết thúc. Khi thử lại, giữ mốc thay đổi của phần còn chờ và thêm ID lần thử. Chỉ xác nhận mốc có giao dịch nghiệp vụ hoàn tất theo mục 5.2. Phần còn chờ và lỗi chưa được giải quyết có nhóm riêng. |
| **DL-04, DL-09 · Phục hồi và toàn vẹn** | DL-04 ghi số lần có đích phục hồi hợp lệ, lần thử, thời gian mở lại đến khi sửa được và kết quả đối chiếu trong phạm vi. Đích gồm Doc, revision, cấu trúc, dữ kiện và tài nguyên bắt buộc. DL-09 so bản từng được xác nhận với revision, hash, cấu trúc và byte khi mở lại sau ngắt. Kết quả **Khớp**, **Có bằng chứng mất/hỏng/ghi đè ngoài ý muốn**, hoặc **Nghi ngờ**. Báo số mục có căn cứ, số mục đã khôi phục và phần chưa từng được xác nhận ở nhóm riêng. Trong ca ngắt, bộ thử giữ mốc đã nhận xác nhận ngoài tiến trình app để so được cả khi kho hoặc log bị mất. |
| **DL-01, DL-02 · Tác vụ nhập/xuất** | Phân biệt pha tác vụ, kết quả lần thử và kết quả cuối của một `job_id`. Nhập 100 mục, ngắt sau 70 và chạy tiếp vẫn một tác vụ, hai lần thử. Đếm mục đã hoàn thành theo khóa mục, giữ yêu cầu, thành công, bỏ qua và thất bại. Khi biết đủ danh sách, các kết quả theo mục phải đối soát được với yêu cầu, kể cả phần chưa rõ. Kết quả cuối gồm **Đầy đủ**, **Một phần**, **Hủy**, **Hết thời gian**, **Lỗi**, **Chưa đủ thông tin**. Chỉ đạt đầy đủ khi các mục bắt buộc đã commit hoặc đã công bố và kiểm được. Khi còn có thể thử lại tự động hoặc đang hòa giải đầu ra, giữ pha đang xử lý. |
| **DL-05 · Kiểm gói** | Đọc tuổi từ thế hệ hợp lệ đã công bố. Ghi riêng khả năng đọc và toàn vẹn gói, lần thử dựng lại vào kho tạm, và kết quả **Chưa thử**, **Đạt** hoặc **Lỗi** của phép dựng lại. Dùng đúng ID thế hệ và thời gian phép thử. Mở lại nháp sau sự cố đo tại DL-04. |
| **ĐO-01 · Hệ đo** | So cùng phiên bản, máy, dữ liệu và tác vụ khi bật và dừng ghi nhận. Đo CPU, I/O, byte kho và các tệp kèm, độ trễ, số sự kiện mất/trùng khi ngắt hoặc thử lại, và lệch bộ đếm theo cùng quy tắc. Dùng bộ thử hoặc nguồn nghiệp vụ làm căn cứ đối chiếu. Báo mức thiếu quan sát trước khi tổng hợp. |

### 6.6. Phiên và bộ đếm của tác giả

| Phạm vi | Ranh giới và cách lưu |
| --- | --- |
| **Phiên chạy app** | Mở đến khi tiến trình kết thúc. Tổng thời gian cửa sổ tồn tại và tổng thời gian có cửa sổ Lilikan ở trước có thể tính riêng. Quãng nền được nhận diện từ tín hiệu của Lilikan. |
| **Phiên sử dụng** | Bắt đầu ở hành động có ích đầu trong Lilikan. Đóng, ngủ hoặc thử quá **15 phút** rảnh thì khép phiên theo mốc hoạt động cuối đã biết. Phiên thủ công dùng mốc tác giả chọn. Mốc thiếu được ghi là ước lượng. |
| **Phiên viết và quãng viết** | Gắn vào phiên sử dụng khi có dữ kiện. Giữ phạm vi tại lúc làm, ngày và múi giờ gốc, nguồn tự đo hoặc tự nhập. Thử tách phiên thống kê ở thao tác kế tiếp sau **4 giờ**. Thời gian viết tích cực dùng cặp thao tác đủ điều kiện trong cùng Doc cách nhau tối đa **3 phút**, tác giả chỉnh được từ 1 đến 10 phút (chủ dự án chốt 1/1/2027, [P-G98](../phieu/P-G98-ngung-tay-bao-lau-thi-thoi-tinh.md)). Cụm gõ dùng ngưỡng **5 giây**, cùng Doc và có ít nhất hai mốc gõ đã chốt có khoảng thời gian dương. |
| **Sao lưu theo phiên làm việc** | Lõi dùng kết phiên sau khi lưu thành công, đóng dự án và mở lại để quyết định thời điểm chụp ở mục 7.3. Nhật ký cá nhân và các ngưỡng đo có vòng đời riêng. |

Tác giả chọn ghi hoạt động trên máy. Khi tắt tại phạm vi đang làm, khép quãng tại mốc quan sát cuối. Dừng ghi phiên, quãng gõ, bộ đếm theo phiên, thói quen và cập nhật mục tiêu phụ thuộc hoạt động. Bật lại bắt đầu từ thao tác đủ điều kiện mới. Khoảng tắt được ghi là chưa đo. P10 có lối xem, xuất và xóa lịch sử. Tiến độ tác phẩm, Viết tiếp, Gần đây, sao lưu và chẩn đoán dùng dữ liệu và điều khiển riêng.

Tích lũy các khoảng trong bộ nhớ rồi ghi theo lô. `local_activity_sessions` giữ ID phiên, loại, mốc, quy tắc, phạm vi và lý do chốt. `local_activity_spans` giữ khoảng có căn cứ theo khóa phiên và số thứ tự, khu vực, loại hoạt động, thời lượng đo được, các biên UTC và múi giờ/độ lệch để gom ngày. Có thể tính lại theo múi giờ tác giả chọn trong phần còn đủ biên. `local_writing_counts` giữ số thêm/bỏ đã gộp theo phiên, phần ngày hoặc phạm vi cần báo, loại giao dịch và quy tắc đếm. Dùng khóa lô ổn định khi ghi lại. Tổng hợp ngày do N6 giữ (`act_daily_totals` thuộc `n6` theo `so_chu_so_huu.toml`, quyết định 05/12); Hành trình viết đọc và báo cáo từ các bản ghi đủ độ phủ. Khi đã gộp mất thời điểm gốc, giữ quy tắc và múi giờ của số tổng hợp. Khi Doc chuyển truyện, báo cáo theo cấu trúc hiện hành có thể theo ID Doc, còn chi tiết giữ phạm vi lúc viết. Tổng toàn Thư viện tính một lần mỗi hoạt động. ID Doc và mốc dùng cho báo cáo có thể là tham chiếu yếu, theo chính sách giữ mốc của mục 5.3.

**Thời hạn và sao lưu nhật ký (02/12).** Quãng viết chi tiết (`local_activity_spans`) giữ theo lựa chọn của tác giả, mặc định 12 tháng (chọn 3 tháng, 12 tháng hoặc giữ hết), rồi gộp vào `local_daily_totals` kèm `hour_hist` 24 ô để biểu đồ thói quen theo giờ còn sau khi gộp. Phiên và tổng ngày giữ mãi. Nhật ký cá nhân vào bản sao lưu kho thành tệp riêng, mặc định bật; gói chia sẻ không mang theo. Phép đo trên SQLite: 1,1–5,1 KB mỗi phiên khi 100–500 thay đổi được gộp thành quãng, 2,4–54 MB mỗi năm; không ghi từng thay đổi. Bảng mục tiêu, cột mốc, ghi chú phiên, việc ghi tay và tùy chọn nhật ký theo [đặc tả 02/12 §9, §11](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#nhat-ky).

Các khung nhìn thấy có thể cộng thời gian hiển thị song song. Thời gian tương tác tính theo hợp các khoảng, quy về khu vực tương tác gần nhất của cửa sổ đang hoạt động. Tách khoảng khi chuyển vùng, khóa/ngủ hoặc đổi đồng hồ. Tác vụ nền dùng đồng hồ của tác vụ. Đếm số phiên theo ngày bắt đầu. Khi báo thời lượng theo ngày, chia ở nửa đêm trong múi giờ báo cáo và giữ cùng ID phiên. Số viết theo ngày dùng quy ước đã công bố cho chỉ số đó. Việc phân loại viết mới hay biên tập dựa trên thao tác, chế độ đã biết hoặc lựa chọn của tác giả.

Đếm văn bản sau giao dịch đã áp dụng và đã hoàn tất IME. Tách gõ trực tiếp, dán, nhập file, thay thế, xóa, chuyển nội bộ, hoàn tác và làm lại. Với dán, giữ nguồn nội bộ/ngoài/chưa rõ khi có căn cứ và đọc tình trạng sử dụng từ Soạn thảo khi luồng theo dõi được bật. Tính ký tự thêm và bỏ từ phần thay đổi thực tế, tính cả biên cụm Unicode bị chạm. So lại lượng tăng ròng với chênh lệch đầu–cuối trong cùng Doc và theo cùng quy tắc. Dời trong một Doc có đổi ròng bằng 0, còn dời xuyên Doc được đối soát theo hai bên. **120 gõ + 50 dán − 30 xóa = 140 ký tự tăng ròng.** Tốc độ gõ của các lượt đủ điều kiện chỉ dùng ký tự gõ và phút của chính các lượt đó. Báo trung vị các phiên đủ mẫu. Nếu dùng tỷ lệ gộp theo 09, ghi rõ đó là tổng ký tự đủ điều kiện chia tổng phút đủ điều kiện. Hai cách báo cùng dùng một tử số và mẫu số theo từng phiên.

TG-10 giữ `count_rule_version` cho từng kết quả. **Ký tự** là cụm người dùng nhìn thấy theo UAX #29, gồm khoảng trắng hiển thị trong dòng theo quy tắc đếm bản 1, bỏ xuống dòng. **Tiếng** theo đơn vị chữ, tách dấu câu và gạch nối, loại đơn vị chỉ gồm số/ký hiệu hoặc emoji, cố định ca chữ viết tắt và văn bản trộn ngôn ngữ. **Từ ước tính** dùng bộ tách đã có bộ đáp án và phiên bản. NFC/NFD tương đương cho cùng số đếm với bản Unicode nguồn được bảo toàn. Đơn vị đếm, offset neo và định dạng bản văn dùng hợp đồng riêng. Khi đổi quy tắc, đánh dấu phiên bản và chỉ tính lại phần còn văn bản hoặc mốc đối chiếu phù hợp. [05 · Quy tắc tính và dữ liệu cục bộ](https://chatgpt.com/library?file_id=libfile_7cdfdd4471e88191b3389200ff4e1add&account_id=personal)

**Quyết định 05/12 về phiên và bộ đếm (sau duyệt đợt 2, [xử lý](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md)).** Thời gian theo [MHT-04](../quy-trinh/mien-ho-tro.md).

- Ngưỡng "sau 4 giờ" là `>`. Cặp gõ qua biên được tính trọn vào phiên cũ; thao tác gây tách mở phiên mới.
- Đổi Doc thì sang quãng mới. Doc đổi Truyện giữa phiên thì dòng đếm mang phạm vi của giao dịch.
- Khi bộ ghi khởi động, khép mọi phiên còn mở theo dấu vết bền cuối và đánh dấu là ước lượng.
- Bộ ghi không đọc cấu hình. Bên nối tín hiệu đọc `journal.enabled` hiệu lực qua N6 (P-C02) và truyền cùng từng tín hiệu.
- **Tùy chọn ghi theo phạm vi (quyết định 06/12, sau duyệt P-C02).** Cấp Thư viện là dòng `journal.enabled` ở `local_settings`; lựa chọn riêng của Truyện hoặc Quyển ở `local_scope_settings` (workspace 0008, chủ N6). Giá trị hiệu lực tại một đích: dòng của Quyển, nếu thiếu thì của Truyện, rồi Thư viện, rồi mặc định danh mục (`true`). Đặt giá trị `null` qua lệnh đặt cục bộ là xóa dòng, trở về kế thừa. Bất biến: (1) mỗi khóa có tối đa một dòng mỗi đích; (2) đọc trả cả giá trị và cấp nguồn (`volume`, `story`, `library`, `default`); (3) v0 chỉ `journal.enabled` được lưu theo phạm vi, khóa khác trả `input.invalid`; (4) dòng của đích đã xóa vĩnh viễn bị bỏ qua khi đọc, không có khóa ngoại; (5) đổi giá trị ở Truyện không chạm dòng của Quyển con; (6) dữ liệu cục bộ, không vào gói chia sẻ. `act_prefs.recording_enabled` không phải nguồn của giá trị hiệu lực.
- Gộp quãng vào tổng ngày: chia phút nguyên theo phần dư lớn nhất trong ngày, để tổng 24 ô `hour_hist` bằng `active_min`. Ngày là ngày địa phương lúc thao tác. Giữ `rule_version` của hàng. Phân bổ là gần đúng: chia theo tỉ lệ UTC của quãng là đủ, mỗi ngày lệch tối đa 1 phút giữa các ô; không cắt quãng theo giờ (làm rõ sau duyệt vòng 2).
- Hạn 3/12 tháng tính từ đầu ngày địa phương, lùi về ngày cuối của tháng đích khi tháng ngắn hơn.
- Số từ theo ngày dùng ngày địa phương lúc thao tác (quy ước công bố cho chỉ số này).
- Cặp viết tích cực ở quy tắc bản 1 gồm gõ và xóa; thêm loại khác bằng `rule_version` mới.
- Mã nguồn, vùng, loại hoạt động và lý do chốt khai ở `danh_muc_ma.toml` mục N6.
- **Dấu thao tác và quy tắc đếm bản 1 (quyết định 08/12, P-B14).** Kênh gửi ở Hợp đồng giao tiếp §2 (`cfg_activity_mark`). Bất biến:
  1. Mỗi giao dịch đã chốt của editor (sau IME) cho đúng một dấu; giao dịch không đổi văn bản (chỉ đổi vùng chọn, định dạng) không cho dấu.
  2. Phân loại theo **siêu dữ liệu của giao dịch editor** (sự kiện dán, thả, cắt; meta hoàn tác/làm lại của lịch sử; lệnh xóa), không so chuỗi trước/sau; nhập liệu không có dấu hiệu khác là `typing` (08/12 sau duyệt vòng 1 #93, C1). Phím Enter tách khối là `typing`; chèn dấu phân cảnh hay đổi kiểu khối bằng lệnh là thao tác cấu trúc, không cho dấu (B14-Q4). Ánh xạ loại bản 1: gõ trực tiếp và thay vùng chọn bằng gõ → `typing`; dán, thả kéo → `paste`; lệnh Thay, Thay tất cả với chữ thay khác rỗng cũng → `paste`, rỗng → `delete` (chủ dự án chốt 29/12: thay hàng loạt không phải chữ gõ; ngày đã ghi giữ nguyên); xóa, cắt → `delete`; nhập tệp → `import`; hoàn tác và làm lại → `undo`. Tách nguồn dán (nội bộ/ngoài) và "chuyển nội bộ" để cho bản quy tắc sau.
  3. Đơn vị đếm bản 1 là **tiếng**: chuỗi dài nhất gồm chữ cái và dấu kết hợp (Unicode L, M), có thể kèm chữ số và dấu nháy đơn (U+0027 hoặc U+2019, B14-Q3) giữa hai chữ cái; tách ở khoảng trắng, dấu câu, gạch nối; bỏ chuỗi chỉ gồm số. Đếm trên dạng NFC. Ký tự (UAX #29) và từ ước tính để cho bản quy tắc sau.
  4. Số thêm/bỏ của một giao dịch theo **đổi ròng của vùng chạm**: vùng đổi nới tới biên tiếng bao quanh ở văn bản trước và sau; `n0`, `n1` là số tiếng của vùng đó trước và sau; `added = max(n1 − n0, 0)`, `removed = max(n0 − n1, 0)`. Gõ thêm chữ trong một tiếng cho 0/0; thay một tiếng bằng một tiếng cho 0/0.
  5. Dòng đếm chỉ sinh từ dấu thật; không ghi dòng giữ chỗ. Không có dòng nghĩa là chưa đo hoặc không thao tác; `0` chỉ xuất hiện khi đã quan sát được giao dịch không đổi số tiếng. Khoảng tắt ghi vẫn ở `act_unmeasured`.
  6. Phạm vi dòng đếm bản 1: Doc trong Chương → `story` của Truyện; bản thảo độc lập → `standalone`. Lựa chọn "chỉ thống kê toàn Thư viện" (`all`) chưa có ở v0; thêm qua `journal.*` của danh mục khi cần.
  7. Phiên viết, quãng viết tích cực và cụm gõ sinh từ các dấu này qua `record_edit` (N6 có sẵn), theo `[phien] cap_thao_tac_tich_cuc`, `cum_go`, `tach_phien_viet`.
  8. **Sắp xếp và kẹp (08/12 sau duyệt vòng 1 #93, B14-Q1, C4, C5).** Dấu tới sau tín hiệu lưu và tick của cùng quãng, nên adapter giữ dấu, tín hiệu hoạt động và tick trong cửa sổ `[phien] cua_so_sap_xep` rồi phát cho bộ ghi theo mốc đơn điệu. Dấu tới trễ hơn cửa sổ thì kẹp vào mốc đã phát cuối (sai lệch đã công bố, chỉ khi IPC lỗi nhiều lần). Tín hiệu vòng đời (mở kho, thiết lập ghi, đóng kho) **không vào cửa sổ**: phát ngay sau khi xả các mục giữ có mốc sớm hơn. Kẹp theo đồng hồ đơn điệu; ranh giới `clock_changed` đặt lại sàn UTC. Tiến trình bị ngắt thì mất tối đa phần đang giữ. Làm rõ 08/12 sau duyệt vòng 2 #93: (a) **ranh giới** `sleep` và `clock_changed` là mục của dòng sắp xếp, đặt tại mốc đơn điệu của tick phát hiện; dấu đến muộn được xếp trước hay sau ranh giới theo mốc của chính nó, nên không cặp viết tích cực nào nối qua ranh giới (R2-01); (b) **mọi ranh giới đặt lại sàn UTC**; lý do chốt (`sleep` ưu tiên khi cả hai điều kiện cùng đúng) tách khỏi việc đổi miền UTC (C4b); (c) chỉ **mở kho và đóng kho** (kèm thiết lập ghi lúc mở) đi thẳng; thiết lập ghi đổi khi chuyển Doc là mục của dòng sắp xếp tại mốc của nó, để dấu của Doc trước đến muộn vẫn mang mốc thật (B14-Q6).
  9. Hoàn tác và làm lại cho dấu `undo` khi giao dịch đổi chữ hoặc tách/gộp khối; giao dịch hoàn tác chỉ gỡ hay chèn dấu phân cảnh, đổi kiểu khối thì không cho dấu (08/12, sau duyệt vòng 2 #93).
  10. **Miền đồng hồ (08/12, Dừng vá vòng 3 #93, R3-01).** Adapter giữ danh sách **mốc neo** `(mốc đơn điệu bắt đầu, UTC tại mốc đó, độ lệch múi giờ)`. Tick phát hiện thay đổi thì mở mốc neo mới tại chính tick đó; ba loại thay đổi: UTC nhảy so với đơn điệu (`clock_changed`), tick đến trễ quá nhịp cộng ngưỡng (`sleep`), đổi riêng độ lệch múi giờ (cắt quãng, giữ ID phiên theo quyết định bổ sung P-M29). Mỗi dấu và mỗi tín hiệu lấy giờ lịch từ mốc neo cuối cùng bắt đầu không muộn hơn nó theo đơn điệu: UTC = UTC của mốc neo + (đơn điệu của nó − đơn điệu của mốc neo), độ lệch = độ lệch của mốc neo; không suy giờ lịch từ lúc nhận. Mỗi điểm bắt đầu mốc neo là một ranh giới của dòng sắp xếp (bất biến 8), nên ngày địa phương và cặp viết tích cực không vượt qua nó. Thay đổi tính từ tick phát hiện: sai lệch tối đa một `[phien] nhip_quan_sat` (đã công bố). Mốc neo cũ hơn `cua_so_sap_xep` so với mốc đã phát cuối thì bỏ. Bảng ca chung: {đổi UTC tới, đổi UTC lùi, ngủ, ngủ kèm đổi UTC, đổi riêng múi giờ} × {lô có dấu một phía, lô có dấu hai phía ranh giới}, mỗi ca kiểm số đếm theo ngày và không có quãng nối qua ranh giới. Chỉ tick của worker phát hiện ranh giới và mở mốc neo; mốc nhận của lô IPC chỉ dùng để quy mốc dấu (08/12 sau duyệt vòng 4 #93, R4-01, việc của [P-B15](../phieu/P-B15-phat-hien-ranh-gioi-theo-tick.md)). **Miền tạm thời, hết hiệu lực khi P-B15 gộp (08/12, PR #98)**: đồng hồ hoặc múi giờ đổi trong lúc một lô IPC đã lấy mốc nhận nhưng chưa vào worker là ngoài miền.
  11. **Thứ tự xử lý của worker (08/12 sau duyệt vòng 1 #98).** (a) Mốc mở kho là mốc neo khởi tạo; worker chỉ tạo tick sau khi đã nhận `Opened`. (b) Khi tick đến hạn, worker rút hết tín hiệu đang có sẵn trong kênh trước rồi mới tạo tick; tick không phát mục nào và không nâng sàn trước một mục có mốc sớm hơn đang chờ. (c) Cờ ghi, Doc đang mở và trạng thái đóng mà tick dùng là trạng thái sau mọi tín hiệu có mốc không muộn hơn tick; sau `Closed` không còn tick. Ca bắt buộc: worker bận quá hạn nhịp trong khi tín hiệu (`Opened`, lô dấu, `Closed`, đổi Doc) đã nằm sẵn trong kênh. (d) Phép thử ngủ (tick trễ quá `nhip_quan_sat + lech_ranh_gioi`) đo giữa **hai tick liên tiếp**; tick đầu so với lúc bắt đầu nhịp (khi xử lý `Opened`), không so với mốc mở kho. Mốc mở kho vẫn là neo để so UTC và múi giờ (08/12 sau duyệt vòng 2 #98, C5).
- Khoảng chưa đo lưu ở `act_unmeasured` (mốc đầu, mốc cuối rỗng khi đang tắt, độ lệch, lý do, phạm vi theo chuỗi cấu hình), đọc được cả khi kho chưa có phiên. Dòng đếm `act_counts` mang phạm vi lúc làm. Migration `journal/nen/0002` (C03-4, C03-6).
- **Làm rõ sau duyệt vòng 3 P-C03:** khi tác giả thống kê theo đích, mọi dòng đếm mới ghi rõ `scope_kind`/`scope_id` (`story` hoặc `standalone`). `NULL` nghĩa là **toàn Thư viện, không gắn đích**. Quy ước này thay nghĩa "theo phạm vi của phiên" trong chú thích của tệp 0002; chưa có dữ liệu cũ nên không cần chuyển đổi. Mốc cuối của khoảng chưa đo bằng mốc đầu cộng thời gian trôi theo đồng hồ đơn điệu trong cùng tiến trình (MHT-04); đồng hồ đổi trong lúc tắt ghi không tách khoảng. Khoảng nối qua nhiều tiến trình có mốc cuối ước lượng.
- **Khoảng chưa đo theo vòng đời kho (làm rõ sau duyệt vòng 4 P-C03).** Đóng kho là ranh giới vòng đời của bộ ghi, như với phiên. Bất biến:
  1. Mỗi lần mở kho có tối đa một khoảng chưa đo đang mở cho mỗi phạm vi.
  2. Đóng kho khép mọi khoảng đang mở tại mốc đóng: mốc cuối = mốc đầu + thời gian trôi theo đồng hồ đơn điệu của lần mở kho đó.
  3. Mở lại kho khi phạm vi vẫn tắt ghi thì mở **khoảng mới** tại mốc mở lại (`gap_id` mới); không mang mốc đơn điệu qua lần đóng.
  4. Trong một lần mở kho, đồng hồ lịch đổi không tách khoảng; thời gian trôi tính theo đồng hồ đơn điệu.
  5. Kho bị ngắt mà không kịp đóng: lần mở sau khép khoảng còn mở theo dấu vết bền cuối và đánh dấu ước lượng, như phiên (C03-5). Cần thêm cột ở journal 0003; làm ở [P-C07](../phieu/P-C07-phuc-hoi-khoang-chua-do.md).
  6. Mốc cuối không bao giờ nhỏ hơn mốc đầu. Khoảng dài 0 hợp lệ ở hai ca: tắt và bật trong cùng một mili giây; hoặc khoảng khép theo bất biến 5 mà chỉ còn mốc đầu bền (`end_estimated = 1`). Ca thứ hai thêm 06/12 sau duyệt P-C07.
  7. Chỉ phục hồi dấu vết đã ghi bền: ngắt trước khi dòng mở khoảng được ghi bền thì không có khoảng nào (ngoài miền đo được). Mốc quan sát bền (`last_seen_utc_ms`) cập nhật ở mỗi lần `flush` khi khoảng còn mở; lần mở kho sau khép tại `COALESCE(last_seen_utc_ms, start_utc_ms)` với `end_estimated = 1` (journal 0003, P-C07).
  8. Hàng đã khép trước journal 0003 có `end_estimated = 0`, nghĩa là "không có dấu ước lượng đã lưu", không khẳng định mốc cuối đo chính xác. Không thêm trạng thái "chưa biết": 0002 chưa phát hành nên không có dữ liệu thật cần phân biệt.
  Ví dụ: tắt 10:00, đóng kho 10:02, đồng hồ lùi, mở lại 09:03 khi vẫn tắt, bật 09:04 → hai khoảng 10:00–10:02 và 09:03–09:04.

<a id="ra-noi-dung-va-do-phu"></a>

### 6.7. Rà nội dung theo nguồn và độ phủ

| Bản ghi hoặc kết quả | Hợp đồng |
|---|---|
| Định nghĩa và policy | Mã/phiên bản quy tắc, nguồn và phạm vi, lựa chọn `OFF`, `RECORD`, `WARN`, `CONFIRM`. Quy tắc tùy chọn thực hiện theo quyền và dữ liệu hiện có. Quy tắc bảo vệ dữ liệu của lõi áp ở từng lệnh |
| Dấu rà | Mã/phiên bản quy tắc, ngữ cảnh, mốc và dấu đầu phụ thuộc đã dùng, tập được kiểm và căn cứ có thể mở |
| Độ phủ | Ghi số ứng viên, số đủ nguồn, phần chưa rà, đang rà, đã rà theo mốc, cần rà lại. Pha tạm dừng/lỗi thuộc tác vụ |
| Kết luận và ngoại lệ | Phù hợp trong phạm vi, cần xem xét, mâu thuẫn có căn cứ hoặc đã chấp nhận. Xác nhận có lý do, phạm vi và dấu tập căn cứ để dùng lại khi còn hiệu lực |

Gộp việc theo bộ tiêu thụ, đích và ngữ cảnh. Ưu tiên vùng đang dùng khi Studio đã sẵn sàng. Dừng ở biên lô. Công bố khi đầu nguồn và cấu hình liên quan còn khớp. Khi thay đổi nguồn hoặc quy tắc, đánh dấu phần bị ảnh hưởng. Tác vụ có thể lặp an toàn. Cần xử lý đọc việc của từng mô-đun. Lệnh sửa hoặc xác nhận đi qua bên sở hữu. Kết quả quan sát cũ còn mở trong lịch sử khi phù hợp.

<a id="unicode-va-tieng-viet"></a>

### 6.8. Văn bản Unicode và tiếng Việt: bất biến và bảng ca

Áp dụng cho nhóm ca biên N3 trong miền v0. Các vị trí tính từ 0. Vùng `[đầu, cuối)` gồm biên đầu và loại biên cuối. Trong các ví dụ, `\uXXXX` chỉ điểm mã tương ứng, hoặc đơn vị UTF-16 ở ca surrogate lẻ.

#### Bất biến

| Quy tắc | Đầu vào → kết quả |
| --- | --- |
| **Bản văn gốc.** Lưu và mở lại giữ từng byte UTF-8 của các trường chữ đã được editor chốt. NFC là dạng tổ hợp chuẩn tắc có dựng sẵn khi có thể. NFD là dạng phân rã chuẩn tắc. Hai dạng tương đương vẫn là hai chuỗi gốc khác nhau (P-A04). | Lưu và mở `ếX` → 4 byte gốc. Lưu và mở `e\u0302\u0301X` → 6 byte gốc. |
| **Khóa tìm.** Với FTS5, `body` giữ dấu bằng NFC. `body_folded` dùng `bo_dau.py` phiên bản 1 trên cả nguồn và truy vấn theo thứ tự tách NFD, bỏ dấu kết hợp loại `Mn`, đổi đ/Đ thành d/D, chuyển chữ thường rồi đưa về NFC. Truy vấn có dấu tra `body`, truy vấn không dấu tra `body_folded`. TT-12 kiểm cùng ID đích và neo gốc khi đổi NFC ↔ NFD của truy vấn. | Kho có một đoạn `e\u0302\u0301X` → 1 kết quả cho mỗi truy vấn `ếX`, `e\u0302\u0301X` và `ex`, 0 kết quả cho `ềX`. Cả ba kết quả trúng đều mở đúng đoạn 6 byte. |
| **Vị trí và ánh xạ.** Offset trong editor/ProseMirror đếm đơn vị mã UTF-16 trong chữ, có thể là hai đơn vị cho một điểm mã. Khi ghi neo, quy đổi sang số giá trị Unicode scalar của đoạn gốc (§6.1). Một scalar là một điểm mã hợp lệ ngoài dải surrogate. Biên byte từ bộ tách token SQLite/FTS5 tính trên UTF-8 của chính chuỗi mà nó đọc. Tô sáng và thay phải ánh xạ về đoạn và revision gốc. Neo đã ghim luôn đọc revision đã ghi. | Trong `e\u0302\u0301X`, `X` có vùng scalar và UTF-16 `[3,4)`, vùng byte gốc `[5,6)`. Trong khóa NFC, `X` ở vị trí scalar 1 và byte 3. Thay `X` thành `Y` → `e\u0302\u0301Y`, vẫn 6 byte. |
| **Cụm ký tự.** Đếm ký tự và xác định biên con trỏ/xóa theo cụm ký tự mở rộng của UAX #29, tức đơn vị ký tự người dùng thấy. Tính khoảng trắng trong dòng, gồm NBSP U+00A0, NNBSP U+202F và khoảng trắng dạng chữ số U+2007. Bỏ dấu xuống dòng khỏi số ký tự. ZWJ U+200D nối các phần của emoji ghép. | `e\u0302\u0301👩‍💻\u00A0X` → 19 byte UTF-8, 8 scalar, 10 đơn vị UTF-16 và 4 cụm. `X` bắt đầu tại byte 18, scalar 7, đơn vị UTF-16 thứ 9 và cụm thứ 3, tính từ 0. |
| **Biên tìm cụm.** Một cụm tìm chính xác phải nằm trong một đoạn. Ghép các đoạn chữ liền nhau trong cùng đoạn theo thứ tự gốc ngay cả khi đổi nhãn định dạng (ví dụ chuyển từ thường sang đậm). Biên định dạng tự nó không chèn dấu cách. | Một đoạn `ế ` + **X** → 1 kết quả cho `ế X`. Hai đoạn riêng `ế` và `X` → 0 kết quả. Một đoạn `ế` + **X** → 1 kết quả cho `ếX`, 0 kết quả cho `ế X`. |
| **Đầu vào lỗi.** Surrogate lẻ là đơn vị UTF-16 cao hoặc thấp thiếu nửa cặp. Từ chối toàn bộ lượt nhập có surrogate lẻ hoặc ký tự điều khiển loại `Cc`, trước khi thay đổi bản văn. Cho phép tab U+0009 trong chữ. LF, CRLF và CR của văn bản thuần khi dán tạo ranh giới đoạn. Giữ ZWJ và dấu định hướng hợp lệ theo ED-03. Dữ liệu Unicode sai tới lệnh ghi được xử lý theo quy tắc `input.invalid` của P-A04. | Trên bản `X` dài 1 byte, dán `Y\uD800` hoặc `Y\u0000` → bản vẫn là `X`, thêm 0 ký tự. Dán `A\u0009B\u000D\u000AC` vào bản rỗng → 2 đoạn, đoạn đầu còn tab. |
| **Dán.** Sau khi tách cấu trúc và lọc định dạng Clipboard theo ED-03, giữ nguyên byte UTF-8 của phần chữ được nhận. Giữ dấu tổ hợp, khoảng trắng không ngắt và ZWJ. **Đã chốt 11/12:** không đổi phần chữ được dán sang NFC, giữ nguyên byte. | Dán `e\u0302\u0301X` vào đoạn rỗng → bản văn có 6 byte, khóa có dấu `ếX` có 4 byte. |
| **Đang soạn IME.** IME là bộ gõ theo tổ hợp. Chữ tạm trong vùng soạn chưa là thay đổi đã chốt. Yêu cầu lưu chụp bản đã chốt tại lúc lưu. Yêu cầu đóng hoặc đổi tab chờ kết thúc tổ hợp, ghi bền mọi phần đã chốt rồi mới rời Doc. Khi bộ gõ chốt, nhận đúng một lần. Khi bộ gõ hủy, bỏ phần tạm. Ghi bền khi đóng hoặc đổi tab thất bại thì giữ Doc và phần sửa chưa ghi để tác giả xử lý lỗi, không rời Doc. | Bản đã chốt là `X `, đang soạn chữ tạm `e`. Lưu lúc này → `X ` (2 byte). Yêu cầu đóng hoặc đổi tab rồi chốt `ế` → lưu `X ế` (5 byte) trước khi rời. Nếu bộ gõ hủy → lưu `X ` (2 byte) trước khi rời. |

Tham chiếu [P-A04](../phieu/P-A04-vong-ghi-ban-van.md#miền-hỗ-trợ), [bộ bỏ dấu phiên bản 1](../phat-trien/sqlite/bo_dau.py), [TT-12](Lilikan-05-Chi-so-su-dung-va-hieu-nang.md), [ED-03 và ED-04](Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md), [UAX #29](https://www.unicode.org/reports/tr29/) và [P-B04](../phieu/P-B04-editor-toi-thieu.md#bàn-giao).

#### Bảng ca

Mỗi cột thử trên một Doc riêng. Nạp mẫu qua lượt nhập đã chốt trừ hai cột cuối. Cột surrogate thử dán `Y\uD800` vào bản đã lưu `X`. Cột IME bắt đầu từ bản đã lưu `X `, sau đó chạy riêng với Telex và VNI trên Windows để đưa `e` vào vùng soạn tạm. Riêng ca đóng và đổi tab, đưa yêu cầu vào khi còn chữ tạm, kiểm Doc vẫn mở rồi mới cho bộ gõ chốt `ế`. Ca lưu, đóng và đổi tab so byte ở lần mở lại. Ca tìm đọc bản đã lưu sau khi chỉ mục bắt kịp revision đó. Ca neo chọn `X` trên bản gốc rồi đọc lại vùng scalar đã lưu, riêng cột IME thử đặt neo vào chữ tạm.

| Thao tác | NFC `ếX` | NFD `e\u0302\u0301X` | Hỗn hợp `ấe\u0302\u0301X` | ZWJ `👩‍💻X` | Khoảng trắng không ngắt `ế\u00A0X\u202FY\u2007Z` | Surrogate lẻ | Đang soạn IME |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Lưu | Giữ 4 byte gốc. | Giữ 6 byte gốc. | Giữ 9 byte gốc. | Giữ 12 byte gốc. | Giữ 14 byte gốc. | Bản mở lại là `X`. | Bản mở lại là `X ` (2 byte). |
| Đóng | Bản mở lại giữ 4 byte. | Bản mở lại giữ 6 byte. | Bản mở lại giữ 9 byte. | Bản mở lại giữ 12 byte. | Bản mở lại giữ 14 byte. | Bản mở lại là `X`. | Đóng sau khi ghi bền `X ế` (5 byte). |
| Đổi tab | Tab cũ mở lại giữ 4 byte. | Tab cũ mở lại giữ 6 byte. | Tab cũ mở lại giữ 9 byte. | Tab cũ mở lại giữ 12 byte. | Tab cũ mở lại giữ 14 byte. | Tab cũ mở lại là `X`. | Đổi tab sau khi ghi bền `X ế` (5 byte) của tab cũ. |
| Tìm | `e\u0302\u0301X` trả 1 kết quả. | `ếX` trả 1 kết quả. | `ấếX` trả 1 kết quả. | `X` trả 1 kết quả. | Cụm `ế X Y Z` trả 1 kết quả. | `Y` trả 0 kết quả. | `e` trả 0 kết quả. |
| Đếm ký tự | 2 cụm. | 2 cụm. | 3 cụm. | 2 cụm. | 7 cụm. | 1 cụm. | 2 cụm đã chốt. |
| Neo | Vùng `X` là `[1,2)`. | Vùng `X` là `[3,4)`. | Vùng `X` là `[4,5)`. | Vùng `X` là `[3,4)`. | Vùng `X` là `[2,3)`. | Vùng `X` vẫn là `[0,1)`. | Không tạo neo cho `e` tạm. |
| Hiển thị | `ếX` đọc đúng. | `e\u0302\u0301X` đọc như `ếX`. | Đọc đúng `ấếX`. | `👩‍💻` hiển thị liền thành một emoji. | Cả ba khoảng trắng giữ liên kết giữa hai ký tự kề. | Chỉ hiện `X`. | Thấy `e` trong vùng soạn của bộ gõ. |
| Hiển thị dấu chồng trên WebView2 Windows | ấ ầ ắ ằ ế ề ố ồ và Ấ Ầ Ắ Ằ Ế Ề Ố Ồ dạng NFC, dấu nằm trên chữ theo ca 6 P-B31. | Cùng 16 chữ dạng NFD, dấu nằm trên chữ theo ca 6 P-B31. | Ngoài đầu vào hàng này. | Ngoài đầu vào hàng này. | Ngoài đầu vào hàng này. | Ngoài đầu vào hàng này. | Ngoài đầu vào hàng này. |

**Ca kề bổ sung (duyệt vòng 1, 11/12).** Mỗi ca là một bộ thử riêng, so byte ở lần mở lại.

| Ca | Đầu vào | Kết quả |
| --- | --- | --- |
| Hủy tổ hợp rồi đóng | Bản đã chốt `X `, đang soạn `e` bằng Telex rồi VNI. Đưa yêu cầu đóng, kiểm Doc vẫn mở, rồi bộ gõ hủy. | Ghi bền `X ` (2 byte) trước khi rời. Mở lại → 2 byte. |
| Hủy tổ hợp rồi đổi tab | Cùng đầu vào, thay yêu cầu đóng bằng đổi tab. | Tab cũ ghi bền `X ` (2 byte) trước khi rời. Mở lại → 2 byte. |
| Dán ký tự điều khiển | Bản đã lưu `X`, dán `Y\u0000`. | Từ chối cả lượt, bản vẫn `X` (1 byte), không thêm ký tự. |
| Dán tab và CRLF | Bản rỗng, dán `A\u0009B\u000D\u000AC`. | 2 đoạn: `A\u0009B` và `C`. Tab được giữ, CRLF thành một ranh giới đoạn. |

Hàng dấu chồng dùng bộ chuỗi mẫu [P-D05](../phieu/P-D05-bo-chuoi-unicode-mau.md). Hàng này dẫn tới **Gõ trực tiếp và dán dạng NFD trên WebView2 Windows** (ca 6 P-B31, chờ người kiểm) và **Đo bề rộng NFC và NFD, 16 chữ và câu mẫu** (ca 3 P-B31). [Nghiệm thu P-B31](../phieu/P-B31-phong-chu-viet-dau-chong.md#nghiệm-thu)

### 6.9. Neo tự động, cấp tổng hợp và quan hệ chưa xác định

Áp dụng cho nhóm ca biên N10 (tham chiếu chéo và neo) ở các phiếu M2, M3, M4 khi viết. Nguồn: [báo cáo Wiki linh hoạt ngoài phiếu, 14/12](../phat-trien/Lilikan-Bao-cao-Wiki-linh-hoat-thao-luan-ngoai-phieu-2026-12-14.md) (Nam, Benny), [báo cáo tìm kiếm và khai thác dữ liệu, 14/12](../phat-trien/Lilikan-Bao-cao-Tim-kiem-va-khai-thac-du-lieu-thao-luan-ngoai-phieu-2026-12-14.md) và nhận xét TL; chủ dự án chốt đưa các mục dùng được ngay vào đây ngày 14/12. **Không đổi DDL v0 hay hợp đồng đọc đã có**; chỗ cần cột hoặc mã mới ghi rõ là việc của phiếu mô-đun tương ứng. Công thức tính toán, chuyển hoặc so sánh định nghĩa giữa hai truyện, mở rộng ngoại lệ và xác nhận neo hàng loạt **chưa vào hợp đồng** (xem Ngoài hợp đồng v0).

| Quy tắc | Đầu vào → kết quả |
| --- | --- |
| **Ba cấp tách nhau.** Cấp quét là đoạn: bộ nhận diện chỉ chạy lại trên đoạn bị chạm. Cấp ngữ nghĩa là cảnh khi Timeline bật, là Chương khi Timeline tắt (khớp ràng buộc `chapter_id` hoặc `scene_id` của `tl_mentions`). Cấp hiển thị và phạm vi tìm do tác giả chọn độc lập: đoạn, cảnh, Chương, Quyển, Truyện. | A có mặt ở cảnh S2 (Chương 5, Quyển 1). Lọc theo S2, Chương 5, Quyển 1, Truyện đều thấy A. Lọc theo S3, cùng Chương 5, không thấy A. |
| **Tổng hợp lên cấp cha là chiếu dẫn xuất, không lưu bản thứ hai.** Kết quả «A có mặt ở Chương, Quyển, Truyện» do N5 dựng từ neo đã xác nhận (`tl_mentions` của M4 cho Có mặt, Được nhắc, Góc nhìn; `wiki_text_links` của M2 cho liên kết tên trong văn bản). Không có bảng riêng cho cấp cha. Không suy ngược từ Chương xuống mọi cảnh của nó. | Dời cảnh S2 sang Chương 6 → sau lần cập nhật chỉ mục kế tiếp, A có mặt ở Chương 6 và không còn ở Chương 5. Xóa neo xác nhận cuối cùng của A → A hết hiện ở các cấp, hồ sơ A giữ nguyên. |
| **Ứng viên tách khỏi neo đã xác nhận.** Bộ nhận diện chỉ tạo ứng viên (`suggested` ở `tl_mentions`, gợi ý ở `wiki_suggestion_marks`). Chỉ tác giả xác nhận mới thành `confirmed` (`confirm_code` của `wiki_text_links`, `tl_mentions`). Không có tự xác nhận. Tác giả nhận được một lần mọi chỗ khớp chắc của **một** hồ sơ trong Chương đang mở, xem từng câu trước khi ghi, có Hoàn tác; không có nút nhận cho mọi hồ sơ (chủ dự án chốt 2/1). Mọi số đếm «xuất hiện», mọi lọc theo cấp chỉ tính `confirmed`; từ chối giữ dạng `rejected` để không gợi ý lại. | Bản thảo 3.000 từ có «Alex» 12 lần → 12 ứng viên, 0 lần xuất hiện cho tới khi tác giả xác nhận. Xác nhận 5, từ chối 1 → 5 lần xuất hiện, 6 ứng viên còn lại. |
| **Neo mơ hồ không tính là đã xác nhận.** Tên khớp nhiều hồ sơ thì xếp ứng viên theo ngữ cảnh (cảnh, đoạn kề, hồ sơ đã xác nhận trong cảnh), không chọn theo thứ tự tạo. Giao diện có thể hiện số ổn định (Alex #1, Alex #2); định danh thật là ID. | Hai hồ sơ tên «Alex», đoạn chỉ có «Alex» → 2 ứng viên, 0 có mặt. Tác giả chọn Alex #2 → 1 có mặt cho Alex #2, Alex #1 không đổi. |
| **Bốn khái niệm khác nhau.** Có mặt, Được nhắc, Góc nhìn (`present`, `mentioned`, `pov`) và khớp chữ không dùng lẫn. Hai người cùng Chương không suy ra cùng cảnh. Kết quả truy ngược được tới neo, mốc, nhánh và nguồn, và nói rõ đã xác nhận hay là ứng viên. | B có mặt ở S1 và C có mặt ở S4, cùng Chương 2 → lọc theo Chương 2 thấy cả hai, lọc «cùng cảnh với B» không thấy C. |
| **Lịch quét theo đoạn.** Quét đoạn bị chạm khi tác giả ngừng gõ một khoảng, khi dán, khi đổi thẻ hoặc khi đóng; không quét toàn văn mỗi phím. Tìm lúc còn đoạn chờ quét thì báo «đang cập nhật» (bất biến sẵn có của N5), không báo thiếu. Khoảng chờ là tham số (đề nghị 5 phút), thêm vào `tham_so_mac_dinh.toml` khi phiếu quét tự động được viết, không đặt số trong mã. Quy mô đề nghị kiểm: bản thảo 2.000 đến 20.000 từ. | Gõ 3 đoạn rồi ngừng → sau khoảng chờ, 3 đoạn được quét, đoạn khác không. Tìm ngay sau khi dán 1 đoạn → kết quả kèm «đang cập nhật». |
| **Đổi tên Wiki có tùy chọn thay văn bản.** Chỉ thay ở các neo đã xác nhận của đúng hồ sơ, có xem trước phạm vi, giữ bí danh cũ nếu tác giả chọn, kiểm neo lỗi thời và hoàn tác được. Đổi tên trong cốt truyện (thêm bí danh, mốc đổi tên) khác sửa tên hồi tố. | Đổi «Alex #2» thành «Minh» với 5 neo xác nhận → xem trước 5 vị trí; thay hết thì Alex #1 giữ nguyên chữ. Hoàn tác trả đúng 5 vị trí. |
| **«Không xác định» là trạng thái tri thức, không phải loại quan hệ.** Không tạo bản ghi cho mọi cặp. Chỉ lưu cho cặp được chọn hoặc cần rà soát. Phân biệt **chưa duyệt** (không có dòng nào) với **đã duyệt, chưa xác định** (có dòng đánh dấu). Mặc định ẩn; hiện khi chọn cặp hoặc khi sửa. Chỉ nhắc lại khi có bằng chứng mới. Không suy P2 biết P3 chỉ vì cả hai biết P1. Cần một giá trị đánh dấu mới ở `rel_inference_marks.decision` (nay có `accepted`, `dismissed`, `exception`): thêm bằng migration `m03_rel/0003` và mã ở `danh_muc_ma.toml`, không `CHECK IN` cho tập còn tăng; việc của phiếu M3. | 12 nhân vật, tác giả chọn cặp (P2, P3) và đánh dấu chưa xác định → 1 dòng. Không có dòng nào cho 65 cặp còn lại. Thêm cảnh P2, P3 đồng hiện → cặp này được nhắc lại 1 lần. |
| **Đồng hiện là ứng viên rà soát, không phải bằng chứng quan hệ.** Bước rà quan hệ sau nhận diện chỉ đưa cặp đồng hiện mới hoặc đổi. Quan hệ qua thư từ hoặc lời nhắc ngoài cảnh vẫn tạo được bằng tay. Xác nhận của tác giả mới tạo quan hệ chính thức (§3). | 12 nhân vật, sáu cảnh ABCD, EFG, ABH, IJ, CDEK, AHL: 66 cặp toàn chương, 19 cặp đồng hiện khác nhau → rà 19 cặp (giảm 71%), 0 quan hệ tự tạo. |
| **Ý tưởng chỉ có gợi ý tên Wiki dẫn xuất.** Nội dung ý tưởng là Doc nên quét được ở cấp đoạn, nhưng ý tưởng không có Chương hay cảnh nên không có cấp ngữ nghĩa và không tạo neo đã xác nhận (không `tl_mentions`, không `wiki_text_links` tự động). Gợi ý hiện lúc xem, dùng tên và bí danh lấy qua hợp đồng đọc `wiki.v1` (Ý tưởng không import Wiki); không lưu bảng mới; «bỏ qua» và «để sau» dùng `wiki_suggestion_marks`. Tác giả tạo hồ sơ từ vùng chọn như ở Soạn thảo hoặc mở nhanh hồ sơ đã có. Tìm ý tưởng theo tên hồ sơ dùng chỉ mục tìm kiếm có sẵn kèm mở rộng bí danh. | Ý tưởng «Benny gặp Oder tại một ngôi làng bỏ hoang», Benny đã có hồ sơ, Oder chưa → hiện Benny mở được hồ sơ, Oder gợi ý tạo hồ sơ; 0 neo được ghi, 0 dòng đổi ở Wiki. |
| **Mục Wiki động lấy ngược từ quan hệ, một chủ ghi.** Danh sách thành viên, sư đồ, chủ sở hữu, kỹ năng, trạng thái là truy vấn trên quan hệ của M3 với hồ sơ đang mở làm tham số; không lưu danh sách thứ hai. Ba loại «cha con» khác nhau, không dùng chung một cây: mục con trong hồ sơ (P-M02, một cấp), cấu trúc thế giới (M3), cấp xuất hiện trong truyện (M4). Hồ sơ con theo mẫu để sau. | Thanh Vân Tông có 8 thành viên hiện tại, 3 từng thuộc → danh sách lọc «hiện tại» trả 8. Gỡ một quan hệ thành viên → danh sách đổi theo, không có bảng nào cần sửa tay. |
| **Bốn cấp của truy vấn.** *Phạm vi tìm* là vùng dữ liệu được tìm (Thư viện, Truyện, Quyển, Chương). *Cấp dữ kiện* là nơi thông tin được ghi (neo ở đoạn hay cảnh, quan hệ ở hồ sơ). *Cấp khớp* là nơi mọi điều kiện phải cùng thỏa. *Cấp kết quả* là đơn vị được trả về hoặc đếm. Bốn cấp độc lập; kết quả nêu rõ cả bốn. Không suy hai người đã gặp nhau từ việc cùng ở một Chương. | Benny ở cảnh 1, Oder ở cảnh 2, cùng một Chương: tìm Chương có cả hai → khớp; tìm cảnh có cả hai → 0 kết quả. |
| **Số đếm và tổng hợp.** Áp cho chỉ số số và bảng tra hai chiều của v0 (P-T04) và mọi số hiện ở kết quả tìm. Đếm duy nhất theo ID, không theo số lần xuất hiện. Phép tỷ lệ ghi rõ mẫu số và không cộng các nhóm chồng lấn thành một tổng. Thiếu dữ kiện không bằng 0: trung bình chỉ tính các giá trị có và nêu số hồ sơ chưa có. Bí mật lọc trước khi đếm nên số, nhóm và biểu đồ không lộ phần ẩn. Chỉ cộng các giá trị cùng đơn vị. | Tổ chức A có 8 thành viên, B có 5, 3 người thuộc cả hai → tổng hồ sơ duy nhất 10, không phải 13. 5 nhân vật, tuổi biết ở 3 → trung bình trên 3, ghi «2 chưa có dữ kiện». 8 thành viên, 1 là gián điệp chưa lộ ở mốc đang xem → đếm 7, không có dòng «1 ẩn». |
| **Chỉ mục Wiki động không phụ thuộc công tắc Tìm kiếm toàn kho.** Mục Wiki động (dòng trên) là truy vấn có cấu trúc trên quan hệ, không đi qua chỉ mục chữ FTS5. Tắt Tìm kiếm toàn kho dừng P08 và công việc FTS, không đổi kết quả của chỉ mục Wiki. Một truy vấn dùng chung cho hai nơi thì định nghĩa nằm ở tầng đọc, không ở màn Tìm. | Tắt Tìm kiếm toàn kho → mục Thành viên của Thanh Vân Tông vẫn trả 8. |
| **Tên gọi «Ghim».** Ghim revision (`doc_pins`) và cột mốc ghim của M8 là hai nghĩa đã có. Chức năng hiện kết quả truy vấn ở nơi đang viết gọi là **Mục theo dõi**, chưa làm ở v0 (xem Ngoài hợp đồng v0). Không đặt tên bảng, mã hay khóa chữ dùng «ghim» cho nghĩa này. | Mục theo dõi «Tiền của Benny» không phải một dòng ở `doc_pins`. |

#### Ngoài hợp đồng v0

Công thức và chỉ số tính toán (v0 dừng ở chỉ số số và bảng tra hai chiều đã chốt ở P-T04; công thức chỉ làm sau khi kiểm chứng nhu cầu bằng thử Doc, Excel so với Lilikan trên mẫu, và nếu làm thì chỉ tính ra giá trị gợi ý, không ghi vào dữ liệu hồ sơ); chuyển hoặc so sánh định nghĩa giữa hai truyện (chỉ cấu hình, định nghĩa trường, loại quan hệ, mẫu truy vấn; làm sau, cùng đợt với gói A10); mở rộng đánh dấu ngoại lệ ngoài bản 30/11 (chờ mô-đun quy tắc); xác nhận neo hàng loạt; lưu truy vấn, truy vấn có tham số và gói lọc; thống kê, biểu đồ và ma trận trên kết quả tìm; Mục theo dõi động trong khung phụ; quan hệ mang số lượng (khoản nợ, phần tài sản giữ hộ: v0 thử bằng hồ sơ loại tự tạo, không đổi DDL). Các hướng này giữ ở [báo cáo tìm kiếm và khai thác dữ liệu](../phat-trien/Lilikan-Bao-cao-Tim-kiem-va-khai-thac-du-lieu-thao-luan-ngoai-phieu-2026-12-14.md), chưa có phiếu.

### 6.10. Tạo-hoặc-mở lại mục trống

Áp dụng cho lệnh Thêm Truyện, Quyển, Bản thảo (độc lập, trực tiếp trong Truyện hoặc Quyển) và Chương, thuộc nhóm ca biên N2 (cây và đánh số) và N6 (nhiều cửa sổ). Nguồn: chủ dự án chốt ngày 15/12 (tạo mục mà chưa viết gì rồi thoát thì vẫn giữ; bấm Thêm thì mở lại mục đã tạo mà còn trống, không tạo thêm). **Không đổi DDL v0**: «trống» là trạng thái dẫn xuất, không có cột cờ. Wiki, Ý tưởng và Timeline có cách tạo riêng (WIKI-10 tạo trang trống ở Soạn thảo) và nằm ngoài mục này.

| Quy tắc | Đầu vào → kết quả |
| --- | --- |
| **Giữ mục trống.** Không thao tác tự động nào xóa hay lưu trữ mục trống: thoát, đóng cửa sổ, đóng rồi mở lại kho, dọn lịch sử, phục hồi, nhập gói. Chỉ lệnh xóa hoặc lưu trữ do tác giả gọi mới bỏ nó. | Tạo Quyển, không viết gì, đóng ứng dụng, mở lại → Quyển vẫn ở đó. |
| **«Trống» là trạng thái dẫn xuất.** *Truyện:* tên `''`, chưa mô tả, bìa, thể loại; mọi đối tượng thuộc phạm vi chỉ gồm chính Truyện và ngữ cảnh gốc; chưa có thiết lập riêng, mức mô-đun, tính năng, quy tắc riêng hay lịch sử áp bộ (kể cả đã hoàn tác), không tính bản chụp mặc định; chưa lưu trữ. *Quyển:* tên `''`, chưa bìa, không có Chương nào và không có Bản thảo nào đặt trong Quyển, chưa lưu trữ, không rời mạch. *Bản thảo:* tên `''`; mọi revision chỉ có khoảng trắng và đoạn trống; chưa có phiên bản nào ngoài phiên bản đầu, ghi chú, neo, ghim, tham chiếu từ mô-đun khác; chưa lưu trữ. *Chương:* tên `''` và Doc chính trống theo quy tắc Bản thảo; chỉ có đúng một Doc (Doc chính); không có ghi chú Chương; không có mốc tiến độ nào khác `planned` còn hiệu lực; chưa đổi loại hay nhãn khỏi mặc định; chưa lưu trữ (`lifecycle = 'active'`, `presence = 'present'`), không rời mạch (`detached = 0`), và Quyển chứa nó, nếu có, cũng chưa lưu trữ, không rời mạch. | Quyển đặt tên «Phần 1» mà chưa có Chương → không còn trống. Quyển tên `''` chỉ có một Bản thảo trắng, chưa có Chương → không trống, Thêm Quyển tạo Quyển mới. Bản thảo gõ «a» rồi xóa hết → không còn trống, vì một revision đã có chữ. Bản thảo chỉ có hai dấu cách → vẫn trống. |
| **Một mục trống mỗi loại, mỗi chỗ chứa.** Chỗ chứa: Thư viện (Truyện, Bản thảo độc lập); một Truyện (Quyển, Bản thảo trực tiếp, Chương ngoài Quyển); một Quyển (Bản thảo, Chương). | Truyện A có một Quyển trống, Truyện B không có → Thêm Quyển ở A mở Quyển trống đó, ở B tạo Quyển mới. |
| **Thêm là tạo-hoặc-mở lại, trong một giao dịch.** Lệnh tạo kiểm và tạo cùng giao dịch ghi (một chủ ghi). Có mục trống cùng loại ở đúng chỗ chứa thì trả ID mục đó kèm `reused = true`; không ghi dòng mới, không phát `structure.created` hay `doc.created`, không tiêu số Chương, không đổi `updated_utc_ms`. Ngoại lệ duy nhất của «không ghi dòng mới» là khi mở lại Truyện trống, nếu tập khóa, giá trị hoặc phiên bản khác mặc định Thư viện hiện hành thì thay bản chụp trong cùng giao dịch như khi tạo mới. Chưa có thì tạo như cũ với `reused = false`. **Riêng Chương:** chỉ nhận lại Chương trống khi nó là Chương cuối của Quyển được chọn, không chọn Quyển thì là Chương cuối của mạch và nằm ngoài Quyển, vì Thêm Chương đặt Chương mới sau Chương cuối của Quyển được chọn, không chọn Quyển thì sau Chương cuối của mạch. Quyển chưa có Chương (Chương ở Lưu trữ không tính) thì theo thứ tự Quyển: sau Chương cuối của Quyển gần nhất phía trước đã có Chương, không có thì ngay trước Chương đầu của Quyển gần nhất phía sau, mọi Quyển đều trống thì cuối mạch (P-G74); Chương trống ở chỗ khác không được nhận, Thêm tạo Chương mới ở cuối Quyển được chọn, không chọn Quyển thì ở cuối mạch. | Bấm Thêm Quyển hai lần liền → lần hai trả cùng ID, `reused = true`. Hai cửa sổ cùng bấm Thêm Quyển → một Quyển, một bên `reused = true`. |
| **Gửi lại cùng `op_id` trả đúng kết quả lần đầu**, kể cả khi mục đã được viết hay đổi tên ở giữa, và không tạo thêm mục. Giữ nguyên `reused` của lần đầu. **Giới hạn:** N2 chỉ nhận ra lần gửi lại qua dòng đối tượng có ID bằng `op_id`, nên quy tắc này chỉ bảo đảm cho lệnh đã *tạo mới*. Lệnh đã *mở lại* không để dấu vết nào (không thêm dòng sổ, không đổi DDL): gửi lại chạy lại phép kiểm; mục còn trống thì trả cùng mục với `reused = true`, mục đã được viết thì tạo mục mới với `reused = false`. Với Bản thảo, lần gửi lại so loại, ngữ cảnh và chỗ chứa (Quyển hay đặt trực tiếp trong Truyện), không so tên và ngôn ngữ vì hai giá trị này đổi được sau khi tạo. Chỗ chứa khác lần đầu → `conflict.state`, xét trước khi kiểm đích mới; `input.invalid` chỉ dành cho yêu cầu có đích sai (Quyển thuộc Truyện khác, hay Thư viện kèm Quyển). | Lần đầu tạo mới, tác giả viết vào Doc, gửi lại cùng `op_id` → cùng ID, `reused = false`, không Doc thứ hai. Lần đầu mở lại Quyển trống, tác giả viết vào đó, gửi lại cùng `op_id` → một Quyển mới, `reused = false`. Lần đầu tạo Bản thảo ở Quyển Q1, gửi lại cùng `op_id` nhưng Q2 → `conflict.state`, không Doc nào mới. |
| **Nghiêng về tạo mới khi không chắc.** Không bao giờ mở lại một mục đang có nội dung như mục trống. Điều kiện «trống» thiếu một vế thì coi là không trống. | Truyện không có Quyển nhưng có một hồ sơ Wiki thuộc phạm vi của nó → không trống, Thêm Truyện tạo mới. |
| **Nhiều mục trống có sẵn (dữ liệu cũ, gói nhập) thì mở mục tạo gần nhất**, hòa thì theo khóa thứ tự; không dọn, không gộp. Chương không theo quy tắc này mà theo quy tắc Chương cuối ở dòng «Thêm». | Ba Quyển trống cũ trong một Truyện → Thêm mở Quyển tạo sau cùng, hai Quyển kia giữ nguyên. |
| **Chỉ lệnh Thêm dùng quy tắc này.** Nhân đôi, sao chép, dời, nhập gói và dựng lại tạo hoặc nạp đúng mục được yêu cầu, kể cả mục trống. | Nhập gói có một Quyển trống → Quyển đó vào kho nguyên; Thêm Quyển sau đó mở chính Quyển ấy. |
| **Giao diện báo mở lại.** Khi `reused = true`, giao diện mở mục và báo nhẹ «Đã mở lại … còn trống»; chữ qua `t()`. Làm ở phiếu giao diện riêng sau phiếu lõi. | Bấm Thêm Quyển khi có Quyển trống → Quyển trống mở ra kèm một dòng báo, không tạo thêm. |

## 7. Bộ tệp sao lưu và nhập lại

### 7.1. Các phạm vi và gói trao đổi

| Loại | Nội dung |
| --- | --- |
| **Truyện đầy đủ** | Một Truyện với các Quyển, các nhánh, nội dung, cấu hình nghiệp vụ, mốc phải giữ, byte cần mở và mục Dùng chung cần thiết theo quyền. |
| **Mục cấp Thư viện** | Bản thảo độc lập và dữ liệu cấp Thư viện như ý tưởng, Wiki hoặc Timeline chung theo phạm vi đã chọn. |
| **Toàn Thư viện** | Mọi Truyện, Quyển, nhánh, nháp độc lập, Dùng chung, liên kết nội bộ/chéo hợp lệ và cấu hình nghiệp vụ của kho tại một mốc ghi bền. Mỗi ID và mỗi byte theo hash đi một lần. Kê khai đích vốn ở ngoài kho. |
| **Phần được chọn** | Mục ghim hoặc phạm vi nhỏ do tác giả chọn. Xem trước các đích đi theo và các tham chiếu được phép giữ dưới dạng ngoài gói. |
| **Nhật ký cá nhân** | Tệp riêng trong bản sao lưu kho khi tác giả bật (mặc định bật). Không đi theo gói Truyện, gói chia sẻ hay xuất. Phục hồi kho trên máy mới nhận lại nhật ký ([đặc tả 02/12 §9](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#nhat-ky)). |
| **Gói chia sẻ theo người nhận** | Bản xuất riêng từ một tập nội dung đã duyệt. Mốc kể, đối tượng nhận và quyền áp dụng theo gói. Dữ liệu dự án đầy đủ dùng luồng phục hồi riêng. |

Với gói dự án, bắt đầu từ đối tượng thuộc phạm vi, duyệt phụ thuộc theo chiều tham chiếu và gộp đích lặp. Mỗi mục Dùng chung cần thiết giữ đúng ID và mốc được chụp. Giữ những liên kết của truyện đang xuất. Các quan hệ ngược và dữ liệu riêng của truyện khác chỉ xuất hiện khi chúng thực sự thuộc phạm vi mà tác giả đã chọn phù hợp.

Bản ghi xuất, chia sẻ đã xác nhận và lần đăng thuộc dữ liệu dự án. Gói giữ mốc và căn cứ được phép mang theo. Bộ mặc định nghiệp vụ đã nhận, lựa chọn Truyện/Quyển, ngoại lệ đã xác nhận và phiên bản cấu hình đi theo gói. Trong gói chọn Quyển, kê khai các giá trị cấp cha đang dùng để đối chiếu và xem trước khi nhập. Viết tiếp, hiển thị, bố cục, biên nhận vận hành trên máy, nhật ký cá nhân, chẩn đoán, FTS và cache có vòng đời cục bộ. Khi có Git, đưa các tệp trao đổi đã chọn vào vùng theo dõi.

**Xuất theo chương.** Chốt phạm vi, thứ tự `chapter_placements`, vai trò Doc, ngôn ngữ và `revision_id` cụ thể trước khi chuyển đổi. Tác vụ giữ mốc và byte ảnh cần đọc tới khi kết thúc, kể cả khi tác giả đổi bản chính trong lúc xuất. Định dạng đích và số mục có kết quả nằm trong tác vụ DL-02. Lần chia sẻ/đăng đã xác nhận giữ mốc và phạm vi theo nghiệp vụ. Markdown UTF-8 dùng ở nền. Với DOCX, PDF, HTML hoặc EPUB khi phát hành, mỗi bộ chuyển đổi công bố phần cấu trúc hỗ trợ và phần đổi do định dạng. DL-12 kiểm thứ tự, tiêu đề, Unicode, ảnh, bảng, chú thích, liên kết và bố cục đã cam kết theo từng đường đi. Gói có ngữ cảnh giữ giới hạn người nhận ở mục 6.1. [09 · Soạn thảo và xuất bản thảo](https://chatgpt.com/library?file_id=libfile_38997bd6c64081918382f346ce097e3d&account_id=personal)

### 7.2. Định dạng gói theo lô

Đề xuất **định dạng gói phiên bản 2** với các bảng trao đổi dạng JSON Lines UTF-8. Gói đọc bằng công cụ thông thường. Thư mục là dạng làm việc của sao lưu, có thể đóng ZIP khi cần gửi hoặc chuyển máy.

```text
manifest.json
records/
  core/000001.jsonl
  documents/000001.jsonl
  modules/
    ideas/000001.jsonl
    wiki/000001.jsonl
    timeline/000001.jsonl
  references/000001.jsonl
  assets/000001.jsonl
content/
  000001.jsonl
  000002.jsonl
assets/
  <prefix>/<sha256>
readable/
  <doc-id>.md
```

| Thành phần | Hợp đồng |
| --- | --- |
| `manifest.json` | `format_version`, ID gói, loại gói, phạm vi, thời điểm UTC, mốc chụp, phiên bản chính sách và cấu hình, mức lịch sử, các đầu mút ngoài phạm vi có lý do và dữ liệu mô-đun trong gói. Ghi đường dẫn, loại, số byte và SHA-256 mỗi lô hoặc tệp ảnh. Ghi yêu cầu phiên bản đọc theo dữ liệu hiện diện. |
| `records/` | Bản ghi định danh, quan hệ, phiên bản, đầu, neo và căn cứ. Giữ kiểu bản ghi, phiên bản codec trao đổi và ID ổn định. Bản ghi revision chứa khóa nội dung. Danh sách đích ngoài gói ghi ID và loại để gắn lại sau. |
| `content/` | Mỗi dòng chứa một blob JSON chưa nén, schema và hash. Mỗi khóa nội dung có một bản ghi trong gói. Mọi revision trỏ đến đúng khóa của nó. Dùng quy tắc byte ổn định của nội dung khi kiểm hash. |
| `assets/` | Giữ byte đúng theo hash. Bản ghi tài nguyên ánh xạ các asset ID đến hash được dùng. Chia thư mục theo phần đầu của hash để giới hạn số file mỗi thư mục. Với gói v2 mới (P-A24), bản ghi `asset` thêm `version_created_utc_ms` cho phiên bản hiện hành và giữ `created_utc_ms` là giờ tạo mục. Bản ghi `asset_version` giữ giờ tạo phiên bản và thêm `mime` của hash đó. Cả hai mang `first_seen_utc_ms` từ sổ byte theo đúng hash. Định danh bản ghi và phiên bản định dạng gói giữ nguyên. |
| `readable/` | Markdown đọc nhanh có thể chọn xuất. Gói sao lưu không có thư mục này: bộ Markdown của nơi lưu nằm ngoài gói (§7.3, [P-A94](../phieu/P-A94-markdown-trong-noi-sao-luu.md)). Nội dung cấu trúc trong `content/` là nguồn dựng lại revision. Nhập Markdown rời tạo hoặc cập nhật Doc qua luồng có xem trước. |

Thử giới hạn **16 MiB chưa nén hoặc 512 bản ghi mỗi lô**, cắt tại biên bản ghi. Một bản ghi hợp lệ lớn hơn ngưỡng lô được ghi riêng theo giới hạn đọc đã công bố của định dạng. Việc tách lô cũng áp dụng cho danh mục quan hệ và phụ thuộc lớn. Nếu đóng ZIP, thử gói lớn và ZIP64 trên Windows, kiểm đường dẫn, số mục, giới hạn mỗi tệp của ổ đích và ngân sách giải nén.

**Gói thư viện của mô-đun (Wiki, 12/12).** Gói chuyên đề (thuật ngữ, tính cách, bộ phận cơ thể…) đi qua cùng định dạng gói phiên bản 2, codec mô-đun `wiki` ở `records/modules/wiki/`. Mỗi gói có **ID nguồn phát hành** (ai phát hành), **phiên bản phát hành** và mỗi mục có **ID mục cố định**; ba thứ này tách khỏi `format_version` và phiên bản codec. Đối chiếu theo (ID nguồn phát hành, ID gói, ID mục); cùng danh tính và phiên bản mà khác nội dung thì báo xung đột ở bước xem trước. Nạp vào Dùng chung, Truyện tham chiếu qua `scope_shared_refs`; sửa trong Truyện tạo bản riêng với ID mới. Cập nhật mặc định giữ mục đã sửa tại đích. Lượt đầu chỉ nhận gói do dự án phát hành. Gói rút một mục thì giữ mục đó khi còn được dùng ở đâu đó, ngược lại ẩn. Tính ảnh hưởng của lượt cập nhật theo tham chiếu hiện hành, không theo danh sách Truyện từng nạp gói.

Ví dụ tối thiểu của một revision trong lô bản ghi Doc. Dòng trong lô nội dung dùng cùng `content_key` và cây văn bản định danh bên dưới. Manifest thực tế kiểm hash cả hai lô.

```json
{"kind":"doc_revision","id":"018f5f4c-4800-7000-8000-000000000301","doc_id":"018f5f4c-4800-7000-8000-000000000101","version_id":"018f5f4c-4800-7000-8000-000000000201","content_key":"1:3741f9e37fbf717c70a27b7c80f6ed092c10d35c36be15059c8c945bf5f10fa8"}
```

```json
{"content_key":"1:3741f9e37fbf717c70a27b7c80f6ed092c10d35c36be15059c8c945bf5f10fa8","tree":{"content":[{"attrs":{"id":"018f5f4c-4800-7000-8000-000000000401"},"content":[{"text":"Ren trả kiếm.","type":"text"}],"type":"paragraph"}],"type":"doc"}}
```

### 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh

1. **Bắt đầu từ mốc đã ghi bền.** Khi kết phiên làm việc, hoàn tất lưu rồi xét độ phủ. Đầu phiên tiếp theo, mở Viết tiếp trước và tạo bù trong nền nếu thiếu gói hợp lệ. Vẫn ở trang viết mà ngừng gõ `sao_luu_khi_ngung` phút, tính từ lượt lưu bền sau cùng, thì cũng sao lưu phần vừa viết, mỗi lần ngừng một lượt (chủ dự án chốt 29/12, [P-E97](../phieu/P-E97-tu-sao-luu-khi-ngung-go.md)). Sao lưu áp dụng cả cho bản thảo rời và dữ liệu Thư viện. Phiên thống kê cá nhân có vòng đời riêng.
2. **Chụp phần có thể thay đổi.** Mở lượt bảo vệ dữ liệu bất biến qua bộ điều phối trước khi lấy ảnh chụp. Trong một giao dịch đọc nhất quán, chụp metadata, các quan hệ, đầu, tập mốc và danh sách hash tài nguyên cần đi. Chép metadata sang vùng tạm theo phạm vi. Sau đó kết thúc giao dịch đọc kho gốc.
3. **Sao chép phần bất biến theo luồng.** Đọc các blob văn bản theo lô và các file ảnh cần thiết. Lượt sao lưu có quyền giữ qua bộ điều phối để GC hoãn xóa phần đang dùng. Có thể dùng một lượt bảo vệ GC trong tiến trình và dựng lại từ đầu lượt bị ngắt. Sau khi đã lấy đủ byte vào vùng tạm, trả quyền giữ rồi kiểm gói. Thiết kế mặc định chụp theo phạm vi, phù hợp khi một truyện nhỏ nằm trong kho có nhiều truyện.
4. **Xác thực và công bố.** Kiểm ID, phiên bản, đồ thị tham chiếu, dữ liệu bắt buộc và hash lô/tài nguyên. Đóng gói ở vùng tạm cùng bên đích, công bố thế hệ hoàn chỉnh rồi cập nhật chỉ dấu hiện hành. Giữ thế hệ hiện tại và ít nhất một thế hệ hợp lệ liền trước. Khi một Truyện hoặc mục Thư viện quá `the_he_sao_luu` thế hệ thì bỏ trước bản tự động cũ nhất có bản tự động kế tiếp cùng ngày của lượt lưu, không có thì bỏ bản cũ nhất (30/12, [P-G15](../phieu/P-G15-ngung-go-chi-giu-ban-moi-nhat-trong-ngay.md)). Nếu chỉ dấu lỗi, xác thực các thế hệ đã công bố trước khi chọn.
5. **Ghi độ phủ thành công.** Độ phủ gồm ID kho nguồn, phạm vi, mốc đã chụp, dấu phụ thuộc đã lấy và phiên bản chính sách. Tác vụ mở lại hòa giải theo ID thế hệ và manifest nếu app chết giữa công bố và cập nhật trạng thái. Thay đổi sau mốc đã chụp tiếp tục chờ lần sau. Nếu Wiki Dùng chung thay đổi, so dấu phụ thuộc để chụp lại cả khi truyện chưa ghi thêm. Kiểm đọc và thử dựng lại ghi kết quả theo đúng thế hệ của DL-05.

Mỗi phạm vi chỉ có một lượt sao lưu đang chạy. Mặc định chạy một lượt sao lưu tự động mỗi kho tại một thời điểm để kiểm soát I/O. Thử thiếu dung lượng riêng cho ổ có SQLite và ổ đích. Dung lượng đỉnh tính cả WAL, vùng tạm, gói mới và các thế hệ còn giữ. Lần lưu SQLite thành công có thể đi cùng trạng thái **Chờ sao lưu** hoặc **Sao lưu lỗi**.

Gói Toàn Thư viện dùng cùng quy trình, với một ảnh chụp metadata ở cấp kho cho tất cả phạm vi. Kiểm đủ hai đầu của liên kết nội bộ và mọi byte bắt buộc trước công bố. Gói được tạo theo lệnh ở P01 khi giao tính năng, và **tự động theo nhịp** sau khi gói từng Truyện đã xong (29/12, [P-A92](../phieu/P-A92-tu-sao-luu-ca-thu-vien.md)), vì phục hồi ở máy khác cần gói này. Khi rời trang viết hoặc mở kho, hàng sao lưu tự động hết việc thì hỏi nhịp: nơi lưu đang dùng chưa có gói Toàn Thư viện, hoặc gói gần nhất cũ hơn `nhip_sao_luu_toan_thu_vien`, thì tạo gói mang đủ lịch sử. Nội dung không đổi thì giữ gói cũ, không thêm thế hệ. Lượt tác giả bấm tay được chạy trước; lượt tự động dừng và làm lại ở lần sau. Gói tự động giữ `the_he_toan_thu_vien` thế hệ, đếm riêng với gói tạo tay. Sao lưu cuối phiên áp phạm vi Truyện hoặc mục Thư viện. Chưa chọn nơi lưu riêng thì dùng thư mục kho (chủ dự án chốt 29/12, [P-E75](../phieu/P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md)). P10 dẫn đến trạng thái và độ phủ.

**Đọc được khi không có Lilikan** ([P-A94](../phieu/P-A94-markdown-trong-noi-sao-luu.md)). Cạnh các gói, ngay trong `backup/`, mỗi kho có `Đọc trước - <tên thư mục kho>.txt` (đây là gì, phục hồi thế nào, bản mới nhất của từng mục ở thư mục nào; không có chữ của bản thảo) và `Đọc bằng Markdown - <tên thư mục kho>/` với đúng một bộ Markdown theo thế hệ hiện hành của từng Truyện và bản thảo độc lập. Hai thứ này chỉ để người đọc: nằm ngoài thư mục thế hệ và băm của gói, phục hồi không đọc tới, ghi lỗi thì lượt sao lưu vẫn thành công. Tệp kê `.lilikan.json` ghi mã kho, thế hệ đang theo và tổng kiểm từng tệp: app chỉ thay hay xóa tệp còn đúng tổng kiểm, tệp tác giả đã đặt hoặc sửa thì giữ và bản mới lấy tên khác. Lượt dùng lại gói cũ vẫn dựng lại bộ này khi nó chưa theo thế hệ hiện hành. Lượt Toàn Thư viện không ghi bộ thứ hai, chỉ dọn tệp của mục không còn.

Hạn chế thời gian giữ giao dịch đọc trên kho nghiệp vụ để checkpoint WAL bắt kịp. Có thể dùng SQLite Online Backup API cho điểm quay lui cục bộ khi nâng cấp. Điểm quay lui giữ SQLite, byte tài nguyên tương ứng và cùng mức bảo vệ của kho gốc. Gói dự án và gói báo lỗi đi qua các luồng xuất của chúng. Dùng theo điều kiện dung lượng và tải ghi đã đo. [SQLite WAL](https://sqlite.org/wal.html) · [SQLite Online Backup API](https://sqlite.org/backup.html)

### 7.4. Nhập, sao chép và tương thích

1. **Kiểm tra và xem trước.** Kiểm format, codec mô-đun, đường dẫn tương đối, giới hạn giải nén, bản ghi bắt buộc, ID, khóa và hash. Hiện phạm vi, mốc và đích còn thiếu. Gói đầy đủ chỉ đạt khi đầu, mốc cần mở và tài nguyên bắt buộc đều hợp lệ.
2. **Dựng ở vùng tạm.** Nạp ID, nội dung và cấu trúc trước. Nạp quan hệ và kiểm tham chiếu sau. Kiểm mốc, tài nguyên, khóa ngoại và bất biến nghiệp vụ. Với kho đã có, staging chuẩn bị dữ kiện và byte trước, sau đó đưa bản ghi vào kho đích qua giao dịch đã kiểm điều kiện cập nhật. Gói nguồn sẵn cho thử lại sau gián đoạn.
3. **Xử lý trùng và xung đột.** Cùng ID và dữ liệu thì dùng lại. Cùng ID với dữ liệu khác thì xem trước và chọn giữ SQLite, nhận thay đổi hợp lệ hoặc tạo bản sao. Cho thấy các truyện đang dùng khi đích là Dùng chung. Cùng ID revision với payload khác là xung đột định danh. Sửa nội dung tạo revision mới. Khi sao chép, đổi ID ở đúng phạm vi và ánh xạ các đích nội bộ.
4. **Thử lại an toàn.** Cùng `job_id`, dấu nhận diện gói và quyết định đã lưu dùng lại ánh xạ. Ghi biên nhận cùng giao dịch nhập. Với nhập từng phần đã cho phép, đối soát biên nhận từng mục trước khi chạy tiếp. Xuất ra hệ tệp kiểm dấu nhận diện đầu ra đã công bố trước khi thử lại. Nhập lại gói giống hệt ở chế độ cập nhật tái sử dụng ID. Tạo bản sao có chủ đích là lượt mới.
5. **Mở và làm mới.** Tiếp nhận đầy đủ dữ liệu được app hỗ trợ kể cả khi mô-đun đang tắt. Khởi tạo trạng thái trên máy theo thiết lập hiện hành. Đưa chỉ mục và phép tra vào luồng dựng lại tương ứng.

**Phục hồi Toàn Thư viện.** Dựng kho mới ở vùng tạm, kiểm ID và đối soát hash, cấu hình, đầu/mốc và quyền đọc trước khi đưa vào danh sách chọn kho. Dùng cùng ID và mốc theo manifest; phục hồi cạnh kho gốc trên cùng máy thì mã kho là mã mới. Nhập vào kho đã có là luồng hợp nhất riêng có xem trước khi được giao. Đích ngoài kho được giữ theo kê khai. Thiếu căn cứ hay byte bắt buộc trong phạm vi làm lượt xác thực thất bại.

Phiên bản schema SQLite, schema cây nội dung và định dạng gói được theo dõi riêng. Với bộ tệp cũ có một JSON theo mốc, bộ đọc tương thích có thể chuyển qua khóa nội dung và lô sau kiểm toàn vẹn, cùng ID revision và đối tượng. Với phiên bản chưa hiểu dữ liệu bắt buộc, báo bản app cần dùng. Nếu tác giả chọn nhập phần hỗ trợ, mô tả phạm vi phần được nhập và giữ nguồn gốc nguyên vẹn. Gói đã bị chỉnh ngoài đi qua luồng cập nhật có xem trước và xác thực lại.

DL-13 kiểm từng phiên bản nguồn được công bố hỗ trợ. Trước bước có thể đổi định dạng, kiểm điểm quay lui và dung lượng tạm. Bước có dữ liệu ngoài SQLite công bố từ vùng tạm, giữ nguồn cũ đến khi kiểm được kho đích. Chỉ cho phép ghi bằng schema mới sau khi kiểm dữ liệu bắt buộc, khóa và mở đúng đầu/mốc. Sau ngắt, hòa giải theo bước đã commit và điểm quay lui thực tế. Kiểm mở lại bằng bản app đích và phục hồi bằng đường quay lui đã công bố.

**Chỗ kho và kho khác (02/12).** Chuyển kho trong ứng dụng chép bộ tệp sang chỗ mới, kiểm từng tệp theo hash rồi mới đổi đích; lỗi thì giữ chỗ cũ. Khi mở không thấy thư mục kho: chỉ chỗ mới (kiểm mã kho trong kê khai, nối lại, lập lại chỉ mục; bộ tệp có sửa từ bên ngoài đi qua luồng nhập có xem trước) hoặc dựng lại bộ tệp từ bản làm việc; để sau thì vẫn viết, sao lưu tạm dừng. Mở kho khác chỉ đọc hoặc thêm thành Thư viện mới với `workspace.sqlite3` riêng; không trộn ID giữa các Thư viện ([đặc tả 02/12 §5](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#kho)).

<a id="bat-bien-n1-n4"></a>

### 7.5. Nhiều bản sao dữ liệu và hệ tệp Windows: bất biến và bảng ca

[N1 và N4](../phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md) ở mục này là nhóm ca biên. **Bản hoàn chỉnh** của bản làm việc là trạng thái nghiệp vụ đã commit có đủ revision và byte bắt buộc để mở. Bản hoàn chỉnh của bộ tệp sao lưu là một thế hệ đã công bố, có kê khai hợp lệ và đủ byte theo hash trong phạm vi. **Công bố** là bước đưa đầu ra đã xác thực từ vùng tạm cùng hệ tệp vào tên đích có thể được chọn. Một chỉ dấu hiện hành chỉ trỏ tới thế hệ đã công bố. **Độ phủ** ghi thế hệ đã thực sự sao lưu được theo phạm vi, mốc nguồn, dấu phụ thuộc và phiên bản chính sách.

#### N1 · Nhiều bản sao dữ liệu

**Bản chính** là tip (revision ở đầu) của phiên bản được chọn trong ngữ cảnh. **Đầu làm việc** là revision đã ghi bền dùng để viết tiếp. **Mốc nhất quán** của gói dự án là `commit_seq` cùng các dấu phạm vi và phụ thuộc lấy từ một giao dịch đọc của Workspace. Metadata, revision và danh sách hash bắt buộc cùng lấy từ giao dịch đó. **Lượt giữ** là quyền bảo vệ các blob và byte bất biến đã chụp tới khi lấy đủ byte theo §7.3. **Số lịch sử đã chốt** là số đã lưu cho một kỳ và phạm vi cùng phiên bản quy tắc đã dùng. Nhật ký kèm bản sao lưu kho, nếu bật, có ảnh chụp SQLite nhất quán riêng và nằm ngoài gói chia sẻ.

| Bất biến | Ví dụ đầu vào → kết quả |
|---|---|
| `workspace.sqlite3` và byte bắt buộc theo hash là căn cứ để mở bản làm việc. Khi mở lại, chỉ nhận giao dịch nghiệp vụ đã commit theo WAL và khôi phục đầu, mốc, việc chờ từ đó. Thiếu byte bắt buộc thì báo đích thiếu và yêu cầu phục hồi; gói đầy đủ chưa được công bố. | Workspace đã commit mốc 41, index còn 40, chẩn đoán chỉ tới 39 → mở mốc 41 nếu đủ byte; thiếu 1 ảnh bắt buộc → báo đúng đích thiếu. |
| `index.sqlite3` chứa FTS5 và dấu nguồn, có thể dựng lại. Khi mở lại, đối chiếu ID kho, dấu nguồn ở Workspace và con trỏ bên nhận theo §6.2; cập nhật đích lệch, xóa mục của đích đã mất, dựng lại chỉ mục sai ID kho. Công bố kết quả và dấu nguồn cùng giao dịch Index; chỉ xác nhận hoàn tất ở Workspace cho đúng thế hệ, và giữ công việc mới hơn. | Index đã công bố 41, con trỏ còn chờ 41, Workspace đã có yêu cầu 42 → vẫn xử lý 42; xác nhận cho 41 không xóa việc 42. |
| `journal.sqlite3` có nguồn riêng là phiên, quãng và số đếm cá nhân đã ghi. Khi mở lại, giữ các bản ghi bền theo WAL và khép khoảng dở theo §6.6. Dữ liệu chưa ghi bền không được suy từ revision hay từ log. | Nhật ký có dấu quan sát bền lúc 10:02, app ngắt lúc 10:04 → lần mở lại khép khoảng tại 10:02, gắn ước lượng; đầu Doc đã commit sau 10:02 vẫn được mở. |
| `usage.sqlite3` theo máy giữ thống kê dùng chức năng. Khi mở lại, tiếp tục từ lô bền của chính tệp này; một lô thiếu không được điền từ nhật ký, chẩn đoán hoặc nghiệp vụ. Lỗi Usage không chặn mở hay ghi kho. | Lô bền có 12 lượt, mất lô kế có 2 lượt khi ngắt điện → số có căn cứ vẫn là 12; Workspace mở theo mốc của nó. |
| `diagnostics.sqlite3` theo máy giữ mẫu chẩn đoán. Khi mở lại, tiếp tục từ mẫu bền, ghi nhận khoảng thiếu nếu có căn cứ; lỗi kho này không chặn mở hay ghi nghiệp vụ. | Còn mẫu 8, mẫu 9 chưa commit → chỉ có căn cứ báo mẫu 8; Doc đã lưu ở mốc 41 vẫn mở. |
| Sao lưu chỉ công bố sau khi chụp metadata tại một mốc nhất quán, lấy đủ blob/ảnh dưới lượt giữ và xác thực toàn bộ gói. Sao lưu thu thập byte ngoài giao dịch đọc nguồn từ tập đã chụp. Chỉ dấu và độ phủ cập nhật sau công bố. Mở lại mà thấy thế hệ đã công bố chưa có độ phủ thì xác thực kê khai và hòa giải đúng ID thế hệ; giữ thế hệ hợp lệ liền trước. | Chụp mốc 41 gồm 3 ảnh, lúc chép ảnh phát sinh mốc 42 → gói đủ 3 ảnh chỉ phủ 41. Ngắt sau 2 ảnh → thế hệ cũ 40 vẫn hiện hành. Ngắt sau công bố 41 trước cập nhật chỉ dấu → xác thực 41 rồi ghi độ phủ 41 đúng một lần. |
| Khôi phục mốc có nội dung khác tạo revision mới trong phiên bản đang viết từ nội dung revision nguồn, giữ lịch sử gốc. Kiểm đủ byte tài nguyên trước commit; ghi revision, đầu làm việc, điểm Viết tiếp và công việc bắt kịp đã phát sinh cùng giao dịch Workspace. Nếu nguồn lập chỉ mục đổi, Index bắt kịp sau commit. | Đang viết mốc 12, khôi phục nội dung mốc 7 thành mốc 13 → trước commit mở mốc 12; sau commit mở mốc 13 với nội dung và ảnh của mốc 7, các mốc 7 và 12 vẫn mở được theo lịch sử. |
| Đổi bản chính chốt phần đang sửa trước, rồi ghi lựa chọn và việc bắt kịp của nguồn đổi trong một giao dịch Workspace; điểm Viết tiếp ở yên (dòng 235). Sau commit, dấu nguồn hiện hành quyết định quyền hiện kết quả tìm và điều kiện bắt kịp. | Bản chính phiên bản 1, tip 12; chọn phiên bản 2, tip 20 → ngắt trước commit đổi thì bản chính vẫn là 1 và phần sửa đã chốt vẫn còn; ngắt sau commit thì mở bản chính tại 20 dù Index còn tip 12. |
| Dọn ảnh chỉ xóa byte sau khi kiểm không còn tham chiếu cần mở hoặc lượt giữ, dưới cùng bộ điều phối với tạo tham chiếu. Ảnh mồ côi là byte đã công bố theo hash nhưng không có tham chiếu cần mở hoặc lượt giữ; xét dọn ở lượt dọn sau khi đối chiếu trạng thái bền. Tệp tạm sau ngắt được dọn theo quy tắc vùng tạm §5.4. | 1 revision cũ còn trỏ đến ảnh và 0 lượt giữ → giữ ảnh. Khi còn 0 tham chiếu nhưng có 1 lượt sao lưu giữ ảnh → vẫn giữ. Sau khi trả lượt giữ cuối → lượt dọn kế có thể xóa ảnh. |
| Số cộng dồn dẫn xuất được so với đếm lại từ đúng mốc, phạm vi, đơn vị và phiên bản quy tắc. Lệch bất kỳ đơn vị nào thì dựng lại phần dẫn xuất còn đủ dữ kiện và chỉ công bố cho nguồn còn khớp. Giữ các bản ghi gốc và số lịch sử đã chốt theo quy tắc ghi nhận của chúng. Khi đã gộp mất dữ kiện gốc, số đã chốt là căn cứ lịch sử, kể cả khi một quy tắc mới cho số khác. | Mốc 41 đếm lại được 120 ký tự, cache cùng quy tắc ghi 119 → dựng lại cache thành 120. Ngày trước đã chốt 300 ký tự và đã gộp mất dữ kiện gốc → lịch sử vẫn ghi 300 theo quy tắc cũ. |

##### Bảng ca N1

Mỗi ô là một ca riêng, bắt đầu từ một bản hoàn chỉnh. «Trước ghi» là trước lần ghi bền đầu tiên của thao tác; ca đổi bản chính bắt đầu khi phần sửa đã được chốt. «Giữa các tệp» chỉ ranh giới giữa giao dịch hoặc thao tác tệp thật. Nếu thao tác chỉ ghi một SQLite thì dùng biên trước commit của tệp đó. «Sau ghi, chưa đóng dấu» là sau tác dụng bền, trước bước xác nhận riêng nếu có; với dấu cùng giao dịch thì dùng biên sau commit, trước trả kết quả. Lần mở sau đọc lại tệp từ đĩa, kể cả WAL. Ca ngắt xác nhận đã chạm đúng biên và mở lại mà không chạy bước dọn của lượt bị ngắt.

[P-A14](../phieu/P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md) có điểm `vault.after_tmp_write` cho đường ghi ảnh: ngắt tại đó, tệp tạm đã có byte, tên hash và tham chiếu SQLite mới chưa có. Các biên khác dưới đây mô tả thứ tự quan sát được; thử ở biên giao dịch hoặc tiến trình tương ứng. Với ô có **P-A21**, tiêm lỗi hệ tệp tại thao tác tệp của đường đó và xác nhận điểm đã chạm. Khóa giao dịch SQLite dùng kết nối thử giữ khóa thật. Cột tiến trình khác cho tiến trình A giữ kho, tiến trình B cố mở cùng kho để chạy thao tác; MHT-05 từ chối B trước mọi lần ghi.

| Thao tác và dữ kiện đầu | Ngắt trước ghi | Ngắt giữa các tệp | Ngắt sau ghi, chưa đóng dấu | Tiến trình khác đang ghi | Tệp bị khóa |
|---|---|---|---|---|---|
| Sao lưu mốc 41; hiện hành là thế hệ 40 | 40 vẫn hiện hành; độ phủ vẫn 40. | Ngắt khi đã lấy 2 trong 3 ảnh vào vùng tạm; mở lại chỉ chọn được 40. | Ngắt sau công bố đủ thế hệ 41, trước cập nhật chỉ dấu và độ phủ; mở lại xác thực 41, chọn 41, ghi độ phủ một lần, giữ 40. | B nhận `vault.locked`; A vẫn giữ quyền ghi, B không tạo thêm gói. | Khóa đường đổi tên của thế hệ 41 hết ngân sách thử lại (**P-A21**); 40 vẫn hiện hành, độ phủ vẫn 40. |
| Khôi phục mốc 7 vào phiên bản chính đang viết ở mốc 12; nội dung khác nhau, Index đã bắt kịp 12 | Đầu làm việc vẫn 12; chưa có mốc 13 hoặc việc bắt kịp từ lượt này. | Ngắt sau commit Workspace, trước ghi Index; mở lại thấy mốc 13, các byte của 7 mở được và Index bắt kịp 13 từ việc còn chờ. | Ngắt sau commit dữ liệu Index ở 13, trước xác nhận ở Workspace; mở lại hoàn tất đúng việc 13, mỗi đoạn chỉ có một mục chỉ mục của 13. | B nhận `vault.locked`; lịch sử chỉ có thay đổi do A ghi. | Khóa giao dịch ghi trên Workspace tới hết thời gian chờ; trả `db.busy`, đầu vẫn 12 và không có revision 13. |
| Đổi bản chính từ phiên bản 1 tip 12 sang phiên bản 2 tip 20; điểm không gian đang trỏ Doc và nhánh đó | Vẫn mở bản chính tip 12 và giữ điểm Viết tiếp trước lượt đổi. | Ngắt sau commit Workspace, trước commit Index; mở bản chính tại tip 20, điểm Viết tiếp ở yên như trước lượt đổi, kết quả cũ của tip 12 không được hiện như bản chính. | Ngắt sau commit Index cho tip 20, trước xác nhận bên nhận; mở lại tại 20 và hoàn tất đúng thế hệ của tip 20 một lần. | B nhận `vault.locked`; lựa chọn bản chính không bị B thay đổi. | Khóa giao dịch ghi trên Workspace tới hết thời gian chờ; trả `db.busy`, lựa chọn và điểm Viết tiếp trước lượt đổi còn nguyên. |
| Dọn một ảnh tại kho hash; ban đầu có 0 tham chiếu và 0 lượt giữ | Byte ảnh vẫn có; dọn lại kiểm điều kiện từ trạng thái bền. | Ngắt sau khi chọn ứng viên, trước xóa byte; mở lại vẫn có byte, lượt dọn sau kiểm tham chiếu và lượt giữ lại từ đầu. | Ngắt sau khi xóa byte, trước khi lượt dọn trả kết quả; dọn lại thấy đích đã vắng, kết thúc mà không xóa byte của đối tượng khác. | A đã commit một tham chiếu mới tới ảnh; B nhận `vault.locked` và byte ảnh còn nguyên. | Khóa xóa ảnh kéo dài (**P-A21**); ứng viên vẫn còn byte và được kiểm lại ở lượt dọn sau. |
| Đếm lại ở mốc 41, cùng quy tắc; cache 119, đếm lại 120, lịch sử đã chốt 300 | Chưa công bố 120; lần chạy lại đọc mốc 41 để tính. | Ngắt sau khi tính 120, trước commit cache; mở lại không có kết quả 120 đã công bố và phải đối chiếu lại cache. | Ngắt sau commit cache, trước trả kết quả; đọc lại 120 nếu nguồn vẫn là 41; lịch sử giữ 300. | B nhận `vault.locked`; B không thể ghi số cộng dồn đè lên lượt của A. | Khóa giao dịch ghi của tệp giữ cache tới hết thời gian chờ; cache chưa sửa và 300 vẫn là số lịch sử. |

Ca kề bên kiểm các điều kiện trước khi công bố kết quả:

| Đầu vào | Kết quả bắt buộc |
|---|---|
| Chụp Workspace ở 41 với 3 ảnh. Cùng tiến trình đó commit 42, bỏ một ảnh khỏi đầu mới trước khi sao lưu chép byte, nhật ký đã bền tới 90 và bật kèm tệp riêng. | Lượt giữ bảo vệ đủ 3 ảnh của mốc 41 đến lúc chép xong. Gói mang độ phủ 41, giữ 42 chờ sao lưu. Ảnh chụp nhật ký theo mốc đọc riêng, không thay đổi độ phủ Workspace. |
| Khôi phục mốc 7 có 1 byte ảnh bắt buộc bị thiếu; đầu làm việc đã bền ở 12. | Báo đích thiếu trước commit; không tạo mốc 13, vẫn mở đầu 12. |
| Index đã công bố thế hệ 42 trước khi lượt tính thế hệ 41 kết thúc. | Kết quả và dấu nguồn 42 còn nguyên; lượt 41 không công bố và không xác nhận thay 42. |
| Lượt lưu ảnh ngắt tại `vault.after_tmp_write` sau khi ghi 1 tệp tạm. | Xác nhận đã chạm điểm. Mở lại không có tham chiếu SQLite hay tên hash mới; lượt dọn vùng tạm xử lý đúng 1 tệp tạm. |
| Lượt lưu ảnh đã công bố 1 tệp hash mới rồi ngắt trước commit tham chiếu SQLite. | Mở lại không thấy tham chiếu mới. Lượt dọn sau đối chiếu 0 tham chiếu và 0 lượt giữ rồi xóa đúng 1 tệp mồ côi. |
| Ảnh có 1 tham chiếu từ revision cũ đã ghim và 0 lượt giữ. | Lượt dọn giữ byte ảnh. |
| Ảnh có 0 tham chiếu và 1 lượt giữ sao lưu. | Lượt dọn giữ byte ảnh. |
| Tính được 120 ở mốc 41, trước khi công bố mốc 42 đã đổi văn bản. | Không công bố 120 cho mốc 42; lần đếm lại dùng nguồn 42, giữ nguyên lịch sử. |

#### N4 · Hệ tệp Windows

Miền áp dụng tại [MHT-07 đến MHT-11](../quy-trinh/mien-ho-tro.md#mht-07). **Thư mục bộ tệp** là thư mục chứa thế hệ sao lưu và chỉ dấu theo §7.3. **Bộ tệp đã đóng** là bộ có thế hệ hiện hành hợp lệ và không còn lượt công bố đang chạy. **Bản làm việc** chứa SQLite, WAL (nhật ký ghi trước) và SHM (tệp điều phối WAL dùng chung) trên ổ cục bộ. **Đường dẫn chuẩn hóa** ở đây là đường dẫn tuyệt đối tới đích thư mục do Windows phân giải khi mở, dùng để nhận diện kho theo MHT-05. **Khóa chia sẻ tệp** là việc Windows từ chối một thao tác vì tiến trình khác đang giữ tệp với chế độ chia sẻ không tương thích.

| Bất biến | Ví dụ đầu vào → kết quả |
|---|---|
| Dùng API Windows hỗ trợ đường dẫn dài cho mọi tên đầu vào, tên làm việc và tên tạm cần thao tác. Đo chiều dài theo đơn vị UTF-16 của đường dẫn đầy đủ tới tệp. Đường dẫn trên 260 đơn vị nằm trong miền khi Windows và ổ NTFS cục bộ chấp nhận mọi thành phần và tên cần dùng. Nếu hệ tệp từ chối vì quá dài, dừng thao tác và giữ bản hoàn chỉnh trước đó. | Đích 280 đơn vị mà Windows chấp nhận, vùng tạm cùng ổ hợp lệ → mở và công bố tại đích 280 đơn vị. Đích mà Windows từ chối vì quá dài → không đổi đích hay chỉ dấu hiện hành. |
| Giữ chữ có dấu và dạng Unicode của tên theo hệ tệp. Trong thư mục NTFS có chế độ mặc định không phân biệt hoa thường, các tên cùng đích dùng chung nhận diện và hàng ghi. Phân biệt tên theo đích Windows trả về. | Hai lối `Truyện 1` và `TRUYỆN 1` cùng thư mục → 1 kho và 1 hàng ghi. `Truyen 1` là thư mục riêng → 2 kho nếu ID kho cũng khác. |
| Symlink (liên kết tượng trưng) và junction (liên kết thư mục Windows) ở lối vào được phân giải trước khi tra và giữ khóa, nếu trỏ tới cùng một thư mục cục bộ ổn định. Từ chối mở khi không phân giải được hoặc trỏ ra ngoài miền. Đích được thay trong lúc mở thuộc phần ngoài miền của MHT-05. | 1 symlink và 1 junction cùng trỏ tới một kho, thêm lối mở trực tiếp → 3 lối, 1 kho. Junction trỏ tới đích không còn tồn tại → từ chối mở trước khi ghi. |
| OneDrive và Dropbox ở mức nhận diện và cảnh báo (mặc định 11/12). Khi lối đã biết thuộc OneDrive hoặc Dropbox: cảnh báo lúc mở, từ chối dùng thư mục đó làm nơi mở hay đặt bản làm việc, đích công bố hay nguồn phục hồi cho lượt này, giữ bản hoàn chỉnh và hướng tác giả sang thư mục NTFS cục bộ. Đọc hoặc ghi trực tiếp trong thư mục đồng bộ nằm ngoài miền ở v0. Bản làm việc và WAL luôn ở ổ cục bộ ngoài thư mục đồng bộ. | Thế hệ 40 có đủ 3 ảnh trên máy, đã đồng bộ xong, thư mục thuộc OneDrive → vẫn cảnh báo, từ chối dùng bộ đó trong lượt này, giữ thế hệ 40 và độ phủ 40, gợi ý chọn thư mục cục bộ. Đang đồng bộ hoặc chỉ có 2/3 ảnh trên máy → cùng kết quả. |
| Lỗi khóa chia sẻ khi đổi tên hay checkpoint đi qua chính sách thử lại có hạn của thao tác. Đổi tên chỉ được xác nhận sau thành công. Checkpoint là bước chuyển trang đã commit từ WAL vào tệp SQLite chính. Checkpoint chưa xong vẫn giữ được commit đã xác nhận qua WAL; trước khi thử lại, kiểm trạng thái bền trên đường phục hồi thông thường. | Khóa nhả trước lần thử lại hợp lệ kế tiếp → đổi tên thành công. Khóa kéo dài hết ngân sách checkpoint, mốc 42 đã bền trong WAL → báo lỗi checkpoint, mở lại vẫn thấy mốc 42. |
| Nếu ổ bị rút khi đang ghi, dừng khi hệ điều hành báo đích mất. Sau khi gắn lại cùng ổ, xác thực danh tính và trạng thái đã ghi bền trước lượt mới. Ghi dở chưa commit hoặc chưa công bố không được nhận là bản hoàn chỉnh. Nếu đã commit hoặc công bố trước lúc ổ mất, xác thực kết quả đó khi đích trở lại. Khi ổ không đọc được thì báo thiếu và dùng đường phục hồi có bản hoàn chỉnh, nếu có. | Tệp tạm của thế hệ 41 ghi được 400/1.000 byte thì rút ổ → sau khi gắn lại cùng ổ còn nguyên byte đã ghi bền, 40 vẫn là thế hệ hiện hành. |
| Hết chỗ hoặc mất quyền ghi giữ bản hoàn chỉnh: Workspace giữ commit gần nhất cùng WAL cần để đọc lại, thư mục bộ tệp giữ thế hệ đã công bố trước đó. Nội dung chưa commit còn ở bộ đệm cứu theo §5.2 khi app còn chạy. Gói lỗi trước công bố giữ nguyên độ phủ. | Ghi mốc 42 từ 41 gặp `SQLITE_FULL` trước commit → trả `db.disk_full`, mở lại từ 41. Đích sao lưu hết chỗ khi ghi thế hệ 41 → báo `io.disk_full`, thế hệ 40 và độ phủ 40 còn nguyên. Tệp đích bị từ chối ghi → báo `io.permission`, bản hoàn chỉnh còn mở được khi có quyền đọc. |

Các số trong ví dụ là dữ kiện của ca. Ngân sách thử lại dùng giá trị đã chốt cho từng thao tác trong danh mục tham số. Mã lỗi: `io.disk_full` cho hết chỗ khi ghi tệp đích (do [P-T01](../phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md) đặt); SQLite giữ `db.busy` khi hết thời gian chờ khóa giao dịch và `db.disk_full` khi SQLite báo đầy; `io.permission` khi hệ điều hành từ chối quyền ghi. **Cần chốt ở hợp đồng bàn giao của [P-A21](../phieu/P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md), trước khi A16 và A17 dùng:** ánh xạ mã cho khóa chia sẻ kéo dài, đường dẫn quá dài và mất ổ, cùng chính sách thử lại có hạn. Hành vi dữ liệu dưới đây áp dụng cả khi mã cụ thể còn chờ.

##### Bảng ca N4

Mỗi ca dùng bản hoàn chỉnh ban đầu: Workspace đã commit mốc 41 và bộ tệp đang ở thế hệ 40 đã xác thực. «Ghi» là giao dịch Workspace dự kiến commit mốc 42. «Đổi tên» là công bố thế hệ 41 đã xác thực từ tên tạm cùng ổ. «Checkpoint» bắt đầu sau khi mốc 42 đã commit, còn trong WAL. «Sao lưu» lấy snapshot Workspace ở 41 và chỉ chốt độ phủ sau công bố. Ca mở dùng đường mở làm việc với quyền ghi. Khi một ca tác động bộ tệp thì trạng thái commit Workspace giữ nguyên theo đầu vào. Khi một ca tác động Workspace thì thế hệ 40 giữ nguyên.

Các ca đường dẫn, Unicode, alias và đồng bộ dùng Windows và đích thật. Cột OneDrive hoặc Dropbox áp dụng cho mọi trạng thái đồng bộ (đang đồng bộ, đã dừng, đủ hay thiếu byte): thao tác nhắm vào thư mục đó làm nơi mở hoặc đặt bản làm việc, hay làm đích công bố, đều bị từ chối trước khi chạm đích. Ca checkpoint ở cột này thử đường mở để checkpoint, phải bị từ chối trước checkpoint.

| Thao tác | Đường dẫn 280, được Windows chấp nhận | Tên có dấu, 2 dạng hoa thường cùng đích | Symlink và junction ổn định tới cùng đích cục bộ | OneDrive hoặc Dropbox đã nhận diện |
|---|---|---|---|---|
| Mở | Thành công, đọc mốc 41. | Hai lối mở trả cùng kho ở mốc 41. | Mở trực tiếp và qua 2 liên kết trả cùng kho ở mốc 41. | Cảnh báo và từ chối mở tại đích, giữ Workspace 41 và thế hệ 40. |
| Ghi | Commit mốc 42 qua đường dài, mở lại được 42. | Ghi qua một lối, lối còn lại thấy cùng mốc 42. | Ghi theo hàng ghi của đích, cả 3 lối thấy mốc 42. | Từ chối mở ghi tại đích đồng bộ, Workspace cục bộ vẫn ở 41. |
| Đổi tên | Công bố đủ byte tại tên đích dài, vẫn giữ thế hệ 40. | Tên đích giữ chữ có dấu; cả hai dạng chữ đọc cùng thế hệ 41, giữ thế hệ 40. | Tên đích được công bố tại cùng thư mục đã phân giải; thế hệ 40 còn đủ. | Từ chối đích trước đổi tên; thế hệ 40 còn hiện hành. |
| Checkpoint | Hoàn tất, mở lại thấy mốc 42. | Hoàn tất trên cùng tệp, hai lối đọc mốc 42. | Hoàn tất trên WAL của đích đã phân giải, ba lối đọc mốc 42. | Từ chối mở đích đồng bộ trước khi checkpoint; bản làm việc cục bộ giữ mốc 42. |
| Sao lưu | Công bố thế hệ 41, độ phủ 41, giữ 40. | Công bố một thế hệ 41 với tên giữ dấu, độ phủ 41, giữ 40. | Công bố ở đích đã phân giải, một thế hệ 41 và độ phủ 41, giữ 40. | Từ chối đích trước khi ghi, thế hệ 40 và độ phủ 40 còn nguyên. |

Ca lỗi đặt biên trước commit của SQLite hoặc trước khi tên đích của lượt công bố xuất hiện. Riêng checkpoint, biên lỗi nằm sau commit nghiệp vụ. Cột khóa kéo dài giữ khóa suốt ngân sách thử lại. Cột quyền ghi dùng đích đọc được nhưng từ chối ghi. Ca rút ổ dùng ổ có dữ liệu đã flush còn nguyên sau khi gắn lại, thực hiện trên Windows; hiện trạng trước khi gắn lại là đích chưa truy cập được.

| Thao tác | Tên quá dài bị từ chối | Khóa chia sẻ kéo dài | Rút ổ tại biên lỗi | Đĩa đầy tại biên lỗi | Từ chối quyền ghi |
|---|---|---|---|---|---|
| Mở | Từ chối trước khi ghi (**P-A21**), Workspace 41 còn nguyên. | Thử lại có hạn rồi báo lỗi khóa khi mở (**P-A21**), vẫn giữ Workspace 41. | Từ chối mở khi mất ổ; sau gắn lại, Workspace 41 còn nguyên. | Từ chối mở ghi khi SQLite báo `db.disk_full`, Workspace 41 còn nguyên. | Từ chối mở ghi với `io.permission` (**P-A21**), Workspace 41 còn nguyên. |
| Ghi | Từ chối đích ghi trước commit (**P-A21**), mở lại vẫn thấy 41. | Thử lại có hạn rồi báo lỗi khóa trước commit (**P-A21**), mở lại vẫn thấy 41. | Dừng khi mất ổ trước commit; sau gắn lại mở bản 41. | Trả `db.disk_full` khi SQLite báo đầy trước commit, mở lại bản 41. | Báo `io.permission` trước commit (**P-A21**), mở lại bản 41. |
| Đổi tên | Từ chối tên đích (**P-A21**), thế hệ 40 còn hiện hành. | Thử lại có hạn rồi báo lỗi khóa ở đổi tên (**P-A21**), thế hệ 40 còn hiện hành. | Dừng trước khi tên công bố xuất hiện; sau gắn lại, thế hệ 40 còn hiện hành. | Báo lỗi hết chỗ trước khi công bố tên (**P-A21**), thế hệ 40 còn hiện hành. | Báo `io.permission` khi đổi tên (**P-A21**), thế hệ 40 còn hiện hành. |
| Checkpoint | Từ chối mở đích để checkpoint (**P-A21**); mở bằng tên hợp lệ vẫn thấy mốc 42. | Thử lại có hạn rồi báo lỗi khóa khi checkpoint (**P-A21**); giữ WAL cần để mở mốc 42. | Dừng checkpoint khi mất ổ; sau gắn lại mở mốc 42 từ SQLite cùng WAL. | Báo `db.disk_full` khi SQLite báo đầy; mở lại mốc 42 từ SQLite cùng WAL. | Báo `io.permission` khi checkpoint (**P-A21**); mở lại mốc 42 từ SQLite cùng WAL. |
| Sao lưu | Từ chối đích trước công bố (**P-A21**), thế hệ 40 và độ phủ 40 còn nguyên. | Thử lại có hạn rồi báo lỗi khóa trước công bố (**P-A21**), thế hệ 40 và độ phủ 40 còn nguyên. | Dừng khi mất ổ trước công bố; sau gắn lại, thế hệ 40 và độ phủ 40 còn nguyên. | Báo lỗi hết chỗ sau khi ghi dở vùng tạm (**P-A21**), thế hệ 40 và độ phủ 40 còn nguyên. | Báo `io.permission` ở đích sao lưu (**P-A21**), thế hệ 40 và độ phủ 40 còn nguyên. |

Ca kề bên phân biệt lỗi thoáng qua và ranh giới bền:

| Đầu vào | Kết quả bắt buộc |
|---|---|
| Tiến trình khác giữ tệp ở lần đổi tên đầu tiên; nhả khóa trước lần thử lại hợp lệ kế tiếp (**P-A21**). | Công bố đúng một thế hệ 41 đủ byte, vẫn giữ thế hệ 40. |
| Tiến trình khác giữ tệp ở lần checkpoint đầu tiên; nhả khóa trước lần thử lại hợp lệ kế tiếp (**P-A21**). | Checkpoint hoàn tất, mở lại thấy commit 42. |
| Đích symlink hoặc junction không còn tồn tại khi mở; bản hoàn chỉnh 41 ở thư mục cũ. | Từ chối mở, không tạo kho tại đích thiếu; bản 41 không bị chạm. |
| Rút ổ sau commit 42 và trước phản hồi; gắn lại cùng ổ có dữ liệu đã flush còn nguyên. | Mở lại thấy mốc 42, không tự trả đầu về 41. |
| Thế hệ 41 đã công bố đủ byte rồi mất ổ trước cập nhật độ phủ. Gắn lại cùng ổ có dữ liệu đã flush còn nguyên. | Xác thực thế hệ 41, hòa giải độ phủ 41 đúng một lần, giữ 40. |
| Khi chốt phần sửa để bắt đầu sao lưu, ổ Workspace hết chỗ và SQLite báo đầy trước commit 42. | Báo `db.disk_full`; giữ mốc bền 41 và phần chưa lưu trong bộ đệm cứu; thế hệ 40 và độ phủ 40 còn nguyên. |

Ca **P-A21** dùng lớp giả ở thao tác tệp của ứng dụng. Với lỗi phát sinh bên trong SQLite mà lớp đó không chặn được, ca kiểm Windows gây lỗi tại tệp SQLite hoặc WAL rồi quan sát kết quả thật. Ca khóa giao dịch SQLite dùng kết nối giữ khóa; ca thư mục đang đồng bộ và rút ổ dùng Windows theo phạm vi P-A21.

## 8. Đối chiếu bản phân tích và chỉ số cần đo

| Điểm trong bản phân tích | Cách xử lý trong thiết kế hợp nhất |
| --- | --- |
| **Ảnh phình kho và ảnh chụp** | SQLite giữ metadata/hash và kho tài nguyên giữ byte. Sao lưu chụp đúng phạm vi rồi đọc ảnh theo luồng. Cần thử dung lượng đỉnh và ngắt khi nhập/dọn ảnh. |
| **Mỗi lần tự lưu giữ toàn văn** | Nén từng mốc, chia sẻ khi nội dung giống nhau, tách mốc bắt buộc và mốc tự động. Tăng dung lượng theo số mốc khác nhau và kích thước mỗi mốc. Mức 300–450 KB cho chương 20.000 từ là một giả định tải, phụ thuộc số đoạn và định dạng. |
| **FTS giữ hai bản chuỗi** | Thử giữ phần chỉ mục trong kho dựng lại và lấy nguyên văn từ nguồn. Trong mẫu đã thử, chỉ mục hai trường khoảng 139 MiB và khoảng 363 MiB khi FTS giữ thêm hai chuỗi tìm. Windows cần đo ánh xạ, thời gian dựng và truy vấn trên bộ truyện thật. |
| **Neo và truy vấn đa chiều nặng** | Cập nhật theo vùng bị sửa, tra dữ kiện theo phạm vi và mốc. Tách thời gian xảy ra, thứ tự kể và nhận thức. Cache nếu phép đo cho thấy lợi ích và có khóa phạm vi đủ chặt. |
| **Nhiều tệp nhỏ** | Gom revision theo lô đọc được, giữ hash lô và khóa nội dung. Dùng fixture có nhiều phiên bản, mốc lịch sử và ảnh. |
| **42 mục và hơn 145 giá trị** | 42 là số mục được liệt kê trong bản phân tích. Các mục bao gồm thao tác, ngưỡng đo, trường cấu hình, dữ kiện xác nhận và nhãn tính lại. Số 27/30/49/72 dùng đơn vị nhóm hành vi của tài liệu cấu hình. Schema đi từ chủ sở hữu và bất biến của bản ghi. |
| **Quá nhiều tổ hợp khung** | Rust điều phối quyền sửa, mốc gốc và giao dịch. Editor quản lý nhập liệu tổ hợp. Kiểm thử những lần chuyển quyền có lỗi, hạ mức khi đang gõ và mở lại phiên. |

Một số giá trị dễ đếm trùng cần giữ đúng nghĩa. **Khôi phục** là thao tác với vòng đời Ý tưởng. **Thiếu bản nguồn** là khả dụng của bản nguồn, có thể đi cùng lịch sử đã rà. **Đã đăng** và **Có bản cập nhật chờ đăng** có thể cùng đúng ở một đích. Ngưỡng 5 giây, 60 giây, 15 phút và 4 giờ phục vụ các phép đo và mốc chia phiên khác nhau. Canon mô tả phạm vi, độ xác thực mô tả mệnh đề trong phạm vi đó. Chính sách dùng thử hoặc giấy phép sản phẩm là quyết định phát hành riêng. [Bản phân tích đính kèm](https://chatgpt.com/library?file_id=libfile_a12cd2a34cc8819199cc3277c57d461b&account_id=personal)

### 8.1. Số kiểm kê và tác động lên schema

| Đơn vị trong bảng kiểm kê | Sáu tài liệu gốc | Bổ sung từ 05 | Cộng gộp |
| --- | ---: | ---: | ---: |
| Trường hoặc đầu vào logic | 578 | 45 | **623** |
| Trục trạng thái | 64 | 10 | **74** |
| Giá trị hoặc trường hợp có mô tả | 150 | 34 | **184** |

Trang **Trạng thái đo 05** có 11 dòng gồm 10 trục bổ sung và một trục kết quả nhập/xuất đã có được chuẩn hóa từ 3 lên 6 giá trị. Số 34 là mức tăng ròng. Trạng thái chỉ mục tiếp tục dùng trục của Tìm kiếm. Nhãn suy ra, kết quả theo lượt và trạng thái cần giữ bền được đặt ở đúng nguồn trong mục 6. Các số 623/74/184 đo độ phủ của thiết kế, còn 60 là số tên bảng được nêu ở bản thiết kế trước. Số bảng, cột và byte SQLite được chốt qua DDL và phép đo. [Bảng kiểm kê và đối chiếu chỉ số 05](https://chatgpt.com/library?file_id=libfile_9c4979d8a724819181d9c78830497d19&account_id=personal)

| Nhóm trong **Dữ liệu đo 05** | Số đầu vào | Cách sử dụng trong thiết kế |
| --- | ---: | --- |
| DLK-17 · Viết tiếp | 7 | Đích/neo lấy từ Soạn thảo. Mã lượt, mốc, kết quả và quãng quan sát thuộc lượt khôi phục. |
| DLK-19 · Phiên và bộ đếm | 7 | Dùng nguồn giao dịch và phiên. Thêm quãng/khu vực quan sát, số ký tự bỏ, phút gõ đủ điều kiện và nguồn tự nhập khi có chức năng. |
| DLK-20 · Ghi bền và phục hồi | 6 | Dùng commit, đầu, mốc bền và phép xác minh. Bổ sung mốc đo và số mục chịu ảnh hưởng có căn cứ. |
| DLK-21 · Nhập/xuất và gói | 3 | Định dạng trong tác vụ. Kiểm đọc và mốc thử dựng lại đi theo thế hệ gói. |
| DLK-22 · Tìm và sử dụng kết quả | 9 | Lượt tìm giữ trong phiên. Trạng thái chỉ mục và thời điểm truy xuất lấy từ đầu nguồn và kết quả đang phục vụ. |
| DLK-23 · Phiên app và tác vụ | 13 | Dùng mốc khởi động, lần thử và kết quả từ lớp điều phối. Kho chẩn đoán nhận kết quả rút gọn khi đủ quan sát. |

Nhóm đề xuất có hai bảng chẩn đoán, ba bảng phiên/bộ đếm triển khai cùng phần Hành trình viết tương ứng, và các bảng biên nhận/độ phủ cần cho vận hành ở mục 6.4. Bản ghi theo từng mục chỉ có với luồng cần tiếp tục từng mục. Các mã chỉ số dùng bộ quy tắc để tính từ nguồn và từ tập thử.

### 8.2. Bộ đo phát hành và các khoảng trống

| Biên phát hành | Chỉ số và nguồn nghiệm thu |
| --- | --- |
| **Nền · 7 mã** | **HP-01, SD-02, DL-03, DL-04, DL-09, HP-10, ĐO-01**. Dùng mốc sẵn sàng, Viết tiếp, xác nhận commit, đối chiếu phục hồi, kết thúc phiên app và thử hệ đo có đối chứng. |
| **Khi có Nhập/Xuất · 1 mã** | **DL-02** theo tác vụ gốc và định dạng. |
| **Khi có Tìm kiếm · 2 mã** | **TT-01, TT-02** theo lượt tìm. Kiểm **TT-12** bằng bộ truy vấn tiếng Việt có đáp án. |
| **Các điều kiện P0 khác** | **TT-03** khi mở tra ngữ cảnh, **TG-10** khi có bộ đếm, **DL-13** trước phát hành nâng cấp có đường dữ liệu cũ, **DL-06** khi có đồng bộ. **HP-06** kiểm hoàn thành nhiệm vụ và **SD-09** kiểm đổi đích sớm. |
| **P1 và P2** | Bộ đếm/phiên ở DLK-19, tìm và liên kết ở DLK-22, chẩn đoán theo tác vụ ở DLK-23 và các bản ghi nghiệp vụ tương ứng. Thêm phép đo theo chức năng đã có, ví dụ lượt dùng ý tưởng từ `idea_uses`, tiến độ từ `work_progress` và gói ngữ cảnh đã duyệt từ `tr_context_packages`. Với thời gian chuyển trạng thái, dùng xác nhận có mốc. SD-06 và phép đo theo người/thiết bị cần mẫu nghiên cứu tự nguyện. |

Hồ sơ 05 có **57 chỉ số**. Trong đó **17 mã** có ít nhất một mức P0, gồm bộ 10 ở ba hàng đầu và các điều kiện bổ sung. Bảng kiểm kê ghi nhận ở thời điểm rà soát **6 mã có căn cứ chính, 36 thiếu hợp đồng ghi nhận, 14 cần tập thử hoặc mẫu nghiên cứu, 1 theo tính năng mở rộng**. Hợp đồng tại mục 6 xử lý các điểm ghi nhận của bộ nền, phiên, tìm kiếm và kiểm gói. Chất lượng tìm kiếm, độ trung thực định dạng, thời gian chạy và phục hồi trên Windows được xác nhận bằng tập thử. [05 · Bộ chỉ số và điều kiện phát hành](https://chatgpt.com/library?file_id=libfile_7cdfdd4471e88191b3389200ff4e1add&account_id=personal) · [Bảng kiểm kê · Chỉ số 05 và Khoảng trống](https://chatgpt.com/library?file_id=libfile_9c4979d8a724819181d9c78830497d19&account_id=personal)

| Mã trong bảng **Khoảng trống** | Nơi xử lý và phần cần chốt |
| --- | --- |
| **G01–G06** | Mục 3, 5, 6.1 và 7.4 quy định chủ sở hữu, vòng đời, mốc, neo và tương thích. Đặc tả DDL mỗi mô-đun và xác nhận qua tập thử Windows trước khi phát hành. Tính năng cứu phần đệm cần chốt thời hạn giữ và ca xung đột trước khi bật. |
| **G07–G17** | Mục 6.1 chốt mốc tiết lộ ưu tiên. Từ điển kiểu thuộc tính/quan hệ, canon và sửa hồi tố, theo dõi tuyến, cảnh, nhân quả, độ phủ xác nhận, xưng hô và định hướng thuộc đặc tả Wiki, Timeline và Đối chiếu. Phép tra vắng mặt chỉ kết luận trên phạm vi đã có xác nhận phù hợp. |
| **G18–G23** | Mục 7.1 chốt nguồn theo mốc cho xuất chương. Ánh xạ DOCX/PDF/HTML/EPUB kiểm theo từng định dạng. Vòng góp ý chi tiết, gói chuyển nhật ký sang máy mới, đồng bộ/nhập lớn, AI và lịch đăng mở rộng có hợp đồng theo đợt. |
| **G24–G30** | Mục 6.4–6.6 và 8.3 quy định ranh giới phiên, đơn vị đếm, mẫu số, retry, bảo vệ dữ liệu và đo. Giá trị thử cho cửa sổ quan sát, dung lượng và thời hạn giữ được chốt sau thử tải. |

### 8.3. Mốc nghiệm thu và phép đo

| Trục | Tập thử và điều kiện |
| --- | --- |
| **Mở và tìm trên Windows** | Laptop chuẩn 8 GB, mục tiêu mở nguội tối đa 2 giây đến lúc sửa được chương gần nhất. Mục tiêu tìm văn bản p95 tối đa 200 ms tới nhóm kết quả đầu dùng được trên khoảng 20.000 Doc và 20 triệu từ đã lập chỉ mục. Đối chiếu với SD-02, HP-10 và TT-12 trên cùng bộ dữ liệu. |
| **Viết và neo** | Chương 20.000 từ, bộ gõ Telex và bộ gõ tổ hợp khác, đoạn có dấu tổ hợp/emoji, ảnh, bảng và nhiều neo chồng. Đo độ trễ thao tác khi lưu, lập chỉ mục và sao lưu nền. |
| **Metadata** | Ví dụ 250.000 quan hệ và 250.000 căn cứ. Đo bảng và chỉ mục theo nhóm, xác nhận truy vấn trả đúng phạm vi, nhánh và kiểu quan hệ. Tìm cảnh, hiệu lực và giới hạn tiết lộ dùng phép đo riêng. |
| **Tài nguyên và lịch sử** | Ví dụ 500 ảnh × 4 MiB và 100 lần sửa chương dài. Đo payload duy nhất, byte nén, mốc được giữ, WAL đỉnh, dung lượng tạm và thời gian dựng/nhập gói. |
| **Phục hồi** | Ngắt có chủ đích trước/sau commit, khi công bố ảnh, khi dựng và công bố gói. So ID, hash cấu trúc văn bản, quan hệ, tài nguyên, mốc ghim, mốc cuối phiên trong phạm vi và đích mở sau phục hồi. |
| **Ma trận và điều kiện đo** | So kho mới, khoảng 20/2.000 chương và tải lớn 10.000–20.000 Doc hoặc 20 triệu từ. Tách Windows 8/16 GB, loại ổ HDD/SSD, lạnh/ấm, trạng thái chỉ mục, chức năng, định dạng và chế độ gõ. Với trôi tài nguyên đo sau khởi động, 1 giờ, 8 giờ và qua đêm. So cùng kịch bản có/dừng ghi nhận để xác định chi phí của ĐO-01. |

Báo p95 từ **100 lượt hợp lệ mỗi nhóm** theo đề xuất của 05. Ghi số mẫu, phương pháp tính và tỷ lệ lỗi/hủy. Dưới ngưỡng, báo số mẫu, trung vị, lớn nhất và số vượt ngưỡng chờ nếu có. Mẫu lỗi hoặc thiếu quan sát được kê riêng. Các lượt lặp trên một máy dùng để đo hiệu năng của máy đó. Trong nghiên cứu tự nguyện, D0 là hành động đủ điều kiện đầu tiên, các cửa sổ `[D0 + 7 ngày, D0 + 14 ngày)` và `[D0 + 28 ngày, D0 + 35 ngày)` chỉ dùng với nhóm đủ thời hạn theo dõi. Khi công bố nhóm, thử ngưỡng **20 người hoặc thiết bị độc lập** theo đơn vị chọn và kiểm khả năng suy ra từ tổ hợp dữ liệu. [05 · Quy tắc tính và chia sẻ](https://chatgpt.com/library?file_id=libfile_7cdfdd4471e88191b3389200ff4e1add&account_id=personal)

Các số 12 mốc, 512 MiB, 16 MiB, 512 bản ghi mỗi lô và mốc nhắc dọn phần đệm 7 ngày là giá trị xuất phát để thử. Các ngưỡng 2 giây và 200 ms dùng từ lộ trình Windows. Số đo tổng hợp hoặc mô hình SQLite trong môi trường phát triển giúp so thiết kế. Việc đạt mốc Windows cần bản build Lilikan và tập thử nghiệm thu.

## 9. Ma trận nghiệm thu hợp nhất

| Ca | Thao tác | Kết quả cần đạt |
| --- | --- | --- |
| **KT-01 · Tối giản** | Tắt cả sáu mô-đun tùy chọn. Tạo nháp rời, đóng và mở | Viết, ghi bền, Viết tiếp, tìm–thay trong Doc, nhập–xuất và sao lưu hoạt động. |
| **KT-02 · Hai khung và quyền sửa** | Đối chiếu Cơ bản trong hai cửa sổ, một khung đọc một khung sửa | Mỗi khung giữ vị trí riêng. Quyền sửa duy nhất theo không gian. Không tự tạo phiên viết thứ hai. |
| **KT-03 · Hạ mức khi gõ** | Khung thứ ba đang nhập Telex. Yêu cầu hạ mức và gây lỗi ghi | Giữ phần đang nhập hoặc đã chốt và đích sửa. Chỉ chuyển quyền khi có kết quả an toàn. |
| **KT-04 · Wiki hoạt động độc lập** | Wiki Nâng cao, Timeline Tắt, ghi vỏ bọc rồi tra vật phẩm tại mốc thế giới | Hồ sơ và dữ kiện nền mở được. Phép tra hiệu lực báo nguồn cần bật. |
| **KT-05 · Timeline hoạt động độc lập** | Timeline Nâng cao, Wiki Tắt, tạo cảnh và sự kiện có tham chiếu Wiki cũ | Tạo và đọc được cảnh, sự kiện, mốc. Tham chiếu cũ mở theo quyền, gợi ý Wiki dừng. |
| **KT-06 · Neo bị chạm và bật lại** | Tắt Timeline, sửa vùng của cảnh kéo qua hai chương, tách chương và bật lại | Cảnh giữ ID. Neo map đúng hoặc có việc Cần gắn lại. Lịch sử và căn cứ cũ còn mở được. |
| **KT-07 · FTS theo phạm vi và retry** | Tắt tìm, sửa hoặc chuyển Doc, bật lại. Ngắt giữa commit chỉ mục và báo hoàn tất | Sau mở lại kết quả dùng đầu và phạm vi mới, không nhân việc cho mỗi lần gõ. Kết quả cũ bị chặn nếu sai phạm vi. |
| **KT-08 · Rà bản dịch** | Rà một cặp mốc. Tắt rà, sửa nguồn trong cùng phiên bản có tên rồi bật lại | Mở đúng cặp mốc đã rà. Đích hiện hành báo Cần rà khi đổi phần liên quan. Thiếu bản nguồn vẫn giữ lượt rà gốc. |
| **KT-09 · Giới hạn tiết lộ** | Bí mật lộ giữa chương đầu của cảnh hai chương, có bí danh chưa lộ trước đoạn đó. Rẽ nhánh giữa cảnh và thử thiếu mốc | Đúng dữ kiện trước/sau neo và tại điểm rẽ. Lọc trước nhãn, đoạn trích, tổng số và metadata. Khi thiếu mốc, dùng duyệt đích danh. |
| **KT-10 · Gói cũ** | Xuất gói, đổi bản chính, tắt Wiki và Đối chiếu rồi mở gói và góp ý | Mở đúng mốc và nội dung đã duyệt, kể cả ảnh của mốc cũ. |
| **KT-11 · Dùng chung và đổi phạm vi** | Truyện A và B dùng chung Wiki. Tắt Wiki ở A, sửa bản gốc từ phạm vi có quyền | B tiếp tục dùng hồ sơ. Liên kết ở A được bảo toàn. Gói dự án phụ thuộc nhận ra dấu nguồn mới. |
| **KT-12 · Hành trình viết và đăng kỳ** | Tắt ghi cá nhân. Chuyển chương vừa có v1 đã đăng vừa có v2 sẵn sàng sang Quyển khác. Xác nhận tiến độ từ P03/P04 | Phiên cũ đếm đúng và khoảng tắt chưa đo. Lõi ghi đúng bản và đích. P09 chỉ đọc. Bản đã đăng mở đúng revision. |
| **KT-13 · Gói dữ liệu đang tắt** | Sao lưu truyện có Wiki, Timeline và Đối chiếu đã từng dùng, hiện đang tắt. Nhập vào kho trống | Giữ dữ kiện hợp lệ, mốc, neo, ID và tài nguyên. Bật lại cập nhật phần cần tra. |
| **KT-14 · Ảnh, dọn và mốc ghim** | Buộc đóng sau khi công bố ảnh nhưng trước commit. Dọn lịch sử có ảnh chỉ xuất hiện trong gói đã gửi | Mở đúng Doc đã commit và ảnh cần giữ. Tệp mồ côi được nhận diện, mốc ghim vẫn mở được. |
| **KT-15 · Lịch sử nhiều mốc** | Ghi 100 thay đổi, có mốc tác giả ghim và mốc nguồn dịch. Hạ ngân sách giữ | Mốc kỹ thuật được dọn theo chính sách. Đầu, nguồn, mốc ghim và payload/ảnh cần mở giữ nguyên. Gói kê khai đúng phạm vi lịch sử. |
| **KT-16 · Ghi trong lúc sao lưu** | Dựng gói đang đọc blob, tiếp tục viết rồi ngắt ở hai điểm công bố | Gói hoàn chỉnh mang cùng một mốc chụp. Lần lưu mới có thể chờ lượt sao lưu sau. Bản hoàn chỉnh liền trước còn mở được. |
| **KT-17 · Bản chính khác Viết tiếp** | Bản chính v3, đang sửa v5, gửi v3.2. Thử có điểm cục bộ hợp lệ, neo vị trí hỏng, đích cục bộ hết hiệu lực và nhập gói trên máy mới | Mở thường dùng v3, mốc gửi dùng v3.2. Điểm hợp lệ mở v5 và neo hỏng chỉ đổi vị trí. Đích hết hiệu lực hoặc máy mới thiếu điểm chọn v3 theo 09. Bản v5 truy được từ danh sách phiên bản. |
| **KT-18 · Kho khác phiên bản** | Nhập bộ tệp kiểu cũ có JSON theo mốc, thử gói có mô-đun bắt buộc mới và nhập cùng gói nhiều lần | Bộ đọc cũ đã hỗ trợ dựng đúng ID và nội dung. App báo giới hạn tương thích của dữ liệu mới. Nhập lặp và thử lại giữ ánh xạ. |
| **KT-19 · Mốc thế giới và điểm rẽ** | Thử dời mốc ba lần, chốt một lần. Tra trước/sau lúc trả kiếm. Rẽ giữa cảnh | Phép tra thường đọc mốc chốt. Chỉ các biên đã xác nhận đổi theo. Phần cảnh kế thừa đúng điểm. Sở hữu, cầm giữ, sự xuất hiện và lời nhắc giữ đúng ý nghĩa. |
| **KT-20 · Xác nhận liên mô-đun** | Duyệt một phần ý vào Wiki, dùng ý trực tiếp ở hai đích và gửi lại lệnh sau ngắt | Kết quả duyệt và nguồn trong cùng giao dịch, mỗi lượt dùng giữ đích và trạng thái riêng, lần thử lại không tạo bản ghi kép. |
| **KT-21 · Tổng hợp dùng đúng nguồn** | Soạn thảo mở bản đang sửa, Thư viện dùng bản chính, Hành trình viết có hoạt động của cả hai. Thực hiện ca 60/48/32 | Phân tích gắn đúng revision. Cùng nhánh/ngôn ngữ/nơi đăng, đọc 60 xong nháp, 48 đã biên tập, 32 đã đăng và 16 còn trong kho theo các xác nhận tương ứng. |
| **KT-22 · Dời, sao chép và nhánh** | Dời bản thảo rời vào truyện, sao một hồ sơ Dùng chung và rẽ ở mốc có cảnh kéo dài | Bản dời giữ ID và lịch sử. Bản sao có ID mới, dấu nguồn và chính sách tham chiếu đúng. Nhánh đọc điểm rẽ đã ghim sau khi nhánh gốc tiếp tục sửa. |
| **KT-23 · Độ phủ và giới hạn đĩa** | Sao lưu truyện A trong kho lớn, làm thay đổi một mục Dùng chung. Thử thiếu dung lượng trên ổ đích và lô nội dung bị hỏng | Gói chỉ lấy phạm vi A và phụ thuộc được phép. Gói cũ còn phục hồi được. App phát hiện thiếu đĩa, sai hash hoặc tài nguyên trước khi công bố gói mới. |
| **KT-24 · Mở hồ sơ theo neo và căn cứ** | Gắn cùng hồ sơ hai lần khi xem cùng bí danh. Tra cảnh chồng đoạn và sự kiện chỉ được nhắc | Xác nhận lặp tái sử dụng quan hệ, có thể thêm căn cứ hợp lệ. Mở đúng đoạn theo cấp xác nhận, truy vấn chỉ đọc kho sáng tác. |
| **KT-25 · Mốc sẵn sàng và phiên app** | Mở hai cửa sổ, treo phải đóng, tạo một lần kết thúc thiếu tín hiệu rồi mở lại | Đếm theo tiến trình chính. Phân biệt cửa sổ đầu, Thư viện dùng được và Doc sửa được. Crash, treo và chưa rõ có căn cứ riêng. Mẫu số HP-10 chỉ dùng phiên kết thúc có kết quả. |
| **KT-26 · Viết tiếp và đổi hướng** | Đổi bản chính trong lúc có khung đang sửa. Thử mở đúng, thiếu ngữ cảnh, neo mặc định, dự phòng, rồi mở khung đối chiếu và chủ động đổi Doc | Viết tiếp dùng đích đã xác nhận. Kết quả Doc và vị trí, lỗi và dự phòng đi riêng. Mở khung đối chiếu nằm ngoài SD-09. Cửa sổ 30 giây chỉ tính lúc app ở trước. |
| **KT-27 · Tìm và sử dụng kết quả** | Lượt rỗng khi chỉ mục sẵn sàng, lượt đang dựng chỉ mục và ba lượt có kết quả gồm mở hai mục, rời trang chưa dùng và mất tín hiệu | Lượt rỗng hợp lệ thuộc TT-01. TT-02 là 1/2 trong ba lượt có kết quả. Hai lần mở chỉ tính một. Báo 1 lượt thiếu quan sát và độ phủ 2/3. |
| **KT-28 · Tìm đúng bản và neo tiếng Việt** | Bộ TT-12 có dấu, không dấu, sai dấu, NFC/NFD và tên gần nhau. Lưu revision mới, dời hoặc xóa Doc khi chỉ mục còn cũ | Đối chiếu ID và neo trong top 1/top 5. Chỉ ghi mốc TT-13 khi đúng phiên bản truy xuất được hoặc phép tìm đã phản ánh xóa. Giữ nhóm mốc bị thay trước khi truy xuất. |
| **KT-29 · Nhập từng phần và xuất theo mốc** | Nhập 100 mục, dừng sau 70 rồi thử lại. Xuất một chương khi đổi bản chính. Kiểm gói đầy đủ thiếu ảnh | Một tác vụ, hai lần thử, 100 mục duy nhất. Tệp chương theo đúng revision đã chốt. Gói thiếu dữ liệu bắt buộc có kết quả lỗi hoặc bị từ chối công bố theo luồng. |
| **KT-30 · Xác nhận và đối chiếu sau ngắt** | Ngắt trước/sau commit và ngay sau báo đã lưu. Giữ bằng chứng xác nhận ở bộ thử. Lặp với chẩn đoán bị dừng, lỗi hoặc đầy | Mở đúng đầu bền và byte bắt buộc. DL-03 giữ mốc qua lần thử. DL-04 ghi khả năng sửa lại. DL-09 tách mục chưa xác nhận, nghi ngờ và có bằng chứng, độc lập với kho chẩn đoán. |
| **KT-31 · Kiểm đúng thế hệ gói** | Dùng gói đọc được, gói sai hash, gói chưa dựng thử và một ca dựng kho tạm thất bại | Kết quả kiểm đọc và thử dựng tách riêng, theo đúng thế hệ. Độ phủ đã công bố và khả năng mở lại được đối chiếu với mốc nguồn. |
| **KT-32 · Phiên và Unicode** | Hai khung hiển thị chồng, khóa/ngủ, đổi múi giờ, qua nửa đêm. Đếm chuỗi Telex/VNI/IME cùng đầu ra, 120 ký tự gõ, 50 dán, 30 xóa và undo/redo | Hợp tương tác tính mỗi quãng một lần. Qua ngày chia thời lượng và giữ một ID phiên. Mẫu ba bước tăng ròng 140, tốc độ gõ lấy phần 120 đủ điều kiện. Cùng NFC/NFD cho cùng kết quả. |
| **KT-33 · Phạm vi dữ liệu khi chia sẻ** | Dùng bản thảo, tên, đường dẫn và truy vấn có chuỗi mẫu khác nhau. Kiểm gói dự án, báo lỗi và xuất nhật ký. Tạm dừng và xóa từng phần ghi nhận | Gói chỉ chứa trường được phép của luồng tương ứng, có xem trước báo lỗi. Nhật ký tác giả xuất riêng. Ghi bền, sao lưu và phục hồi vẫn chạy với trạng thái ghi nhận theo lựa chọn. |
| **KT-34 · Chi phí và độ đủ mẫu** | So có/dừng ghi nhận, phát lại lô, để đĩa thiếu chỗ và thu nhóm 99/100 mẫu hợp lệ | Đo tác động CPU/I/O/dung lượng/độ trễ và đối chiếu mất/trùng. Chỉ nhóm đủ 100 mẫu hợp lệ báo p95 theo mục 8.3. |
| **KT-35 · Ngắt khi nâng cấp** | Thử từng phiên bản nguồn được hỗ trợ. Ngắt giữa bước SQLite, bước chuyển tài nguyên và lúc mở bằng schema mới | Nâng cấp tiếp được hoặc mở lại từ điểm quay lui đã kiểm. ID, revision, quan hệ và byte bắt buộc giữ đúng qua từng đường hỗ trợ. |
| **KT-36 · Cấu hình và vị trí Quyển** | Dời Doc chưa là Chương qua hai Quyển. Xuất Quyển sang Truyện khác mặc định, rồi phục hồi | Giữ ID, vị trí và revision. Xem trước thiết lập hiệu lực và áp đúng lựa chọn |
| **KT-37 · Dời nhóm và hoàn tác** | Dời nhóm rời rạc qua Quyển, ngắt giữa thao tác và thử lại, rồi hoàn tác sau lần đổi có liên quan | Một giao dịch nghiệp vụ cho cả nhóm. Nguồn cạnh tranh buộc cập nhật xem trước. Thứ tự và mốc lịch sử truy được |
| **KT-38 · Toàn Thư viện** | Hai Truyện tham chiếu Wiki chung, có cấu hình khác nhau, ảnh ghim và một Doc rời. Ghi trong lúc chụp rồi phục hồi | Một mốc nhất quán. Đủ ID, quan hệ chéo, cấu hình và byte. Mục chung chỉ một bản. Giữ bản hoàn chỉnh liền trước |
| **KT-39 · Rà, tắt và bật lại** | Rà nền 200 cảnh với nguồn thiếu, dừng, đổi đầu Doc, bật lại | Độ phủ theo phạm vi và mốc. Kết quả cũ bị loại khi cần. Phiếu cùng căn cứ dùng lại được |

**Ca theo Quyển và phần cảnh.** Tạo hai Quyển trong một Truyện, cả hai đều có 0 Chapter. Đặt ý tưởng, hồ sơ Wiki và cảnh dự kiến riêng theo từng Quyển. Truy cùng nguồn Truyện cha theo quyền và kiểm ID gốc, nguồn hiển thị, khả năng tách danh sách và phục hồi vị trí. Với một phần cảnh, lưu neo Dàn ý trước rồi gắn neo Bản văn ở Doc khác. Kiểm cả hai mốc còn truy được và việc Cần gắn lại giữ đúng vai trò bị ảnh hưởng. Mô hình logic nằm ở §2.4 và §6.1.

Ca phục hồi chạy trên cả cấu hình cơ bản và cấu hình có dữ liệu nâng cao đang tắt. Với mỗi phần nâng cao mới, thử khả năng tự quản, thiếu nguồn và thay đổi khi đang có lịch sử. Khi mốc nền ổn, kiểm hai cửa sổ, mô phỏng lỗi ghi SQLite và thử tắt nguồn đúng lúc một tác vụ đang chuẩn bị công bố kết quả.

## 10. Thứ tự triển khai và đo lại

Thứ tự theo phụ thuộc, không theo đợt phát hành (phạm vi chưa chia, 02/12). Mô-đun theo [09](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun).

| Bước | Trọng tâm | Điều kiện trước khi mở bước phụ thuộc |
| --- | --- | --- |
| **Thiết kế nền** | Chốt quyền sở hữu/vị trí, cấu hình, mốc phát hành và neo, lịch sử dời, kiểu gói Toàn Thư viện, K01, migration, điểm lắp mô-đun và sự kiện nền | Đóng bất biến trước khi đưa vào ERD. DDL theo luồng bắt đầu dùng dữ liệu. |
| **Phần nền N1–N6** | Một khung có tab, Viết tiếp, nháp rời/Truyện/Quyển, dời từng mục, sao Doc, tạo Chương rõ đích, Lưu trữ, tìm văn bản, nhập, Markdown, gói theo phạm vi và phục hồi, bộ đếm, bộ công cụ | Chứng minh SQLite → gói → SQLite. Chạy bộ đo 7 + 1 + 2 theo luồng có mặt, HP-06, SD-09 và ĐO-01. |
| **Mô-đun không phụ thuộc** | Ý tưởng, Wiki, Timeline, Hành trình viết, Tiến độ và đăng kỳ, Đối chiếu bản dịch; mỗi mô-đun một nhóm bảng, bộ đọc, ghi gói và migration | Tạo được ý, hồ sơ và cảnh khi chưa có bản văn. Chuyển Doc giữ ID. Tắt từng mô-đun rồi bật lại và khôi phục giữ dữ liệu. |
| **Mô-đun có phụ thuộc** | Quan hệ và thế giới, Lịch và thời gian thế giới, Mệnh đề, rồi Dữ kiện theo mốc (mốc thế giới, hiệu lực, tri thức, tiết lộ) | Tắt mô-đun gốc làm mô-đun phụ thuộc tắt theo mà không mất dữ liệu; bật lại không lệch mốc. Đo chi phí, tải I/O, vùng ảnh hưởng. |
| **Tính năng kết hợp và dữ liệu lớn** | Trích dẫn, chuyển phần cảnh, dời nhóm, khung phụ, tra cảnh, gói chia sẻ, gói Toàn Thư viện | Giao dịch chịu thử lại. Mở đúng mốc, phục hồi nhiều Truyện. Bật cache theo phép đo. |
| **Mở rộng theo nhu cầu** | Đa đích/edition, nhật ký mục lục ngoài, nhánh/vòng lặp/tầng, nhập lớn, Git/đồng bộ và tích hợp AI | Định nghĩa phụ thuộc, hỗ trợ gói cũ và phục hồi theo giai đoạn. Khi có đồng bộ, nghiệm thu DL-06 riêng. |

Khi triển khai, ưu tiên chỉ mục cho truy vấn đã có đường dùng. Ví dụ vị trí chương theo `(context_id, sort_key)`, tip theo `(context_id, doc_id, version_id)`, tham chiếu theo nguồn và đích, và Wiki theo chủ thể, thuộc tính, ngữ cảnh và dòng thời gian. Đo yêu cầu tra theo khoảng trước khi bổ sung chỉ mục chuyên biệt cho khoảng. Ghi dung lượng và thời gian lập chỉ mục riêng khỏi mốc lưu nghiệp vụ.

Điều kiện phát hành gồm DL-09 đạt trên các luồng đã hỗ trợ, DL-13 đạt trên các đường nâng cấp đã công bố, Viết tiếp và tỷ lệ phiên không sự cố ổn trên cùng kịch bản, TT-12 giữ độ đúng khi tối ưu tốc độ và DL-12 đạt trên các định dạng đã cam kết. Chặn phát hành khi còn ca tái hiện làm mất dữ liệu đã xác nhận, hỏng dữ liệu bắt buộc hoặc mất khả năng mở/phục hồi dữ liệu cũ được hỗ trợ. Đặt ngân sách hồi quy cho HP-10 và ĐO-01 sau khi có số nền.

Các đầu việc còn cần chốt trên bản thử là DDL và migration từng mô-đun, nhịp tự lưu, giá trị giữ lịch sử, kích thước lô gói, thời hạn giữ chẩn đoán và việc khôi phục thế hệ sao lưu trên các hệ tệp Windows được hỗ trợ. Các quyết định về chủ sở hữu, định danh, khả năng bật/tắt, mốc có thể mở lại và nguồn phép đo là hợp đồng cho các ca nghiệm thu.

## Phụ lục · Đối chiếu DLK-01–24

Bên giữ ghi theo sáu phần nền và mười mô-đun (cập nhật 03/12).

| Mã | Bên giữ và dữ liệu cần bảo toàn |
| --- | --- |
| DLK-01 | N2 Thư viện và cấu trúc · Phạm vi, Truyện, Quyển, vị trí Doc/Chapter theo ngữ cảnh, thứ tự kể và lịch sử cấu trúc. |
| DLK-02 | N3 Soạn thảo · Unicode nguyên văn, cấu trúc, định dạng, ID đoạn và tài nguyên. |
| DLK-03 | N4 Phiên bản và nhánh · Phiên bản, revision, tip, đầu đang viết, mốc phiên và lý do giữ. |
| DLK-04 | N2 (mục Ảnh) và N1 (byte ảnh) · Asset ID, metadata, hash, byte và mọi tham chiếu cần mở. |
| DLK-05 | M1 Ý tưởng · Vòng đời và lượt dùng theo đích. Wiki ghi phần tiếp nhận. |
| DLK-06 | N3 và chủ sở hữu · Dàn ý, nguồn, quyết định tác giả, nhãn thủ công và việc rà đã xác nhận. |
| DLK-07 | M2 Wiki · Hồ sơ, đa loại, bí danh, thuộc tính, thuật ngữ và thông tin nguồn. |
| DLK-08 | M3 Quan hệ, M4 Timeline và N3 (neo, căn cứ) · Đích, loại, căn cứ, mốc và việc cần xử lý. |
| DLK-09 | M4 Timeline · Cảnh, phần cảnh, Arc, thành viên, neo và lịch sử xử lý. |
| DLK-10 | M5 Lịch và thời gian thế giới · Sự kiện, mốc/dòng, người tham gia, lần kể, thứ tự tương đối và lần chốt. |
| DLK-11 | M7 Dữ kiện theo mốc · Dữ kiện hoặc quan hệ có hiệu lực, dạng biên, căn cứ và mốc tham chiếu. |
| DLK-12 | M6 Mệnh đề và M7 Dữ kiện theo mốc · Mệnh đề, tri thức, vỏ bọc, dữ kiện tiết lộ và phạm vi. |
| DLK-13 | N1, N4 và M5 · Dấu nguồn, bản sao, nhánh, điểm rẽ, dòng/lượt/tầng (Phiên bản và nhánh, Lịch và thời gian thế giới). |
| DLK-14 | N3, M2 và M10 Đối chiếu bản dịch · BCP 47, nguồn dịch, ánh xạ, tên đã duyệt và phiếu rà. |
| DLK-15 | N2 (nhãn tiến độ) và M9 Tiến độ và đăng kỳ · Xác nhận tiến độ, đích đăng và lần đăng chính thức. |
| DLK-16 | N1 (xuất, ghi chú tại Chương) và M10 (gói ngữ cảnh) · Bản đã chia sẻ, mốc, giới hạn, nội dung đã duyệt và góp ý. |
| DLK-17 | N3 và N6 · Viết tiếp, lịch sử đọc, khung, vị trí cục bộ và quyền sửa khi chạy. Lượt SD-02/09 dùng đích và neo làm căn cứ. |
| DLK-18 | N6 Khung và cấu hình · Mặc định đã nhận, lựa chọn Truyện/Quyển, policy, ngoại lệ nghiệp vụ và phần hiển thị riêng trên máy. |
| DLK-19 | N6 (bộ ghi phiên) và M8 Hành trình viết · Phiên, quãng, số thêm/bỏ, quy tắc, mục tiêu và mốc cá nhân. Dùng cho TG-01–10 theo phần đã bật. |
| DLK-20 | N1 Kho và dữ liệu · Mốc ghi bền, dấu thay đổi, quyền phục hồi, công việc cần bắt kịp và chống lặp. Nguồn đối chiếu cho DL-03/04/09. |
| DLK-21 | N1 Kho và dữ liệu · Tác vụ, lần thử, định dạng, biên nhận, độ phủ và thế hệ gói. Nguồn DL-01/02/05 và DL-13. |
| DLK-22 | N5 Tìm kiếm · Chỉ mục, ánh xạ, phân tích và cache dựng lại được. Mã lượt trong bộ nhớ nối mốc cho TT-01/02/13. |
| DLK-23 | N6 (chẩn đoán cục bộ) · Mẫu ghi nhận đã làm sạch, phiên app, loại tác vụ, kết quả, thời lượng và phiên bản phép đo. Gói báo lỗi có phạm vi và tuổi dữ liệu riêng. |
| DLK-24 | Tiện ích AI (mở rộng, mã giữ chỗ `m11_ai`) · Lệnh, quyền, đích, mốc và xác nhận của tác giả. |

### Tài liệu đối chiếu

- Thiết kế lưu trữ đầu vào và hợp đồng định danh, Doc, lịch sử, quy tắc sao lưu. [17 · Thiết kế lưu trữ SQLite và sao lưu](https://chatgpt.com/library?file_id=libfile_aee3c7eaf9a08191b7df891aea09ebcc&account_id=personal)
- Ma trận mô-đun, tổ hợp và ca chuyển mức. [Cấu hình mô-đun và các trường hợp sử dụng](https://chatgpt.com/library?file_id=libfile_a08240df64708191880fe03a388f7dab&account_id=personal)
- Phân tích độ lớn SQLite, revision, FTS, neo, trạng thái và bộ tệp. [Bản phân tích đính kèm](https://chatgpt.com/library?file_id=libfile_a12cd2a34cc8819199cc3277c57d461b&account_id=personal)
- Hợp đồng nghiệp vụ và RS-01–17. [09 · Đặc tả mô-đun](https://chatgpt.com/library?file_id=libfile_38997bd6c64081918382f346ce097e3d&account_id=personal)
- Phạm vi lưu và DLK. [10 · Dữ liệu và trạng thái cần lưu](https://chatgpt.com/library?file_id=libfile_82888a48960c81918325020069402e73&account_id=personal) · [11 · Phân loại dữ liệu và trạng thái](https://chatgpt.com/library?file_id=libfile_f014612270e4819185f3bfeaa5f0ee6c&account_id=personal)
- Phạm vi phát hành và bộ đo Windows. [12 · Công nghệ và lộ trình nền tảng](https://chatgpt.com/library?file_id=libfile_f40dc7c33d9c81919b3b027520193083&account_id=personal)
- Thuộc tính truyện và ba trục tự sự. [02 · Thuộc tính và quan hệ trong truyện](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal)
- Từ điển chỉ số, mẫu số, phép kiểm và quyền chia sẻ. [05 · Chỉ số sử dụng và hiệu năng](https://chatgpt.com/library?file_id=libfile_7cdfdd4471e88191b3389200ff4e1add&account_id=personal)
- Đối chiếu trường, trục trạng thái, khoảng trống và nguồn đo. [Lilikan-Kiem-ke-du-lieu-va-doi-chieu-chi-so-05.xlsx](https://chatgpt.com/library?file_id=libfile_9c4979d8a724819181d9c78830497d19&account_id=personal)

- Quyết định nghiệp vụ và phạm vi xử lý tồn đọng. [Biên bản quyết định 20/11](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Phương án xử lý 20 mục](https://chatgpt.com/library?file_id=libfile_92c3fa33f1248191840a0177906870ab&account_id=personal)
